//! Lenh Tauri cua anh dan vao Hoi AI (ADR-22 QD-6, QD-7, QD-9, QD-10, US-74..79).
//!
//! - `ai_image_add` nhan THAN NHI PHAN tho (khong base64) qua `invoke`, giong `ai_doc_import`. Anh KHONG vao SQLite hay
//!   dia: chuan bi (kiem dinh dang, thu nho, nen) roi vao kho RAM `rlt_ai::images::ImageStore`.
//! - Lenh la `async` va chay phan nang trong `spawn_blocking` (AC-75.10), theo mau `capture_commit`.
//! - Loi chi la MA (`image_*`), khong bao gio kem noi dung hay duong dan anh.
//! - Dong y gui anh (`ai_image_accept_consent`) rieng voi dong y gui ban ghi va tai lieu; thu hoi chi o cua so main.

use super::AiState;
use rlt_ai::ProviderKind;
use rlt_quick::image_prep;
use rlt_quick::ocr::OcrError;
use serde::Serialize;
use tauri::ipc::{InvokeBody, Request};
use tauri::State;

fn code<T>(r: rlt_ai::Result<T>) -> Result<T, String> {
    r.map_err(|e| e.code().to_string())
}

/// Anh xa loi chuan bi anh sang ma `image_*` ma giao dien dich (khoa `ask.img.*`).
pub(crate) fn prep_code(e: &OcrError) -> &'static str {
    match e {
        OcrError::BadImage => "image_format",
        OcrError::ImageTooLarge => "image_too_big",
        _ => "image_read_failed",
    }
}

/// Ket qua them anh vao khay: chi thong tin hien thi, KHONG co byte anh goc.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ImageAdded {
    pub image_id: u64,
    pub mime: String,
    pub width: u32,
    pub height: u32,
    /// Dung luong anh se gui di (sau khi nen).
    pub bytes: usize,
    /// Anh da bi thu nho/nen lai (giao dien bao "da thu nho").
    pub resized: bool,
    /// `data:` URL anh thu nho (CSP chi cho `data:`); `None` voi JPEG lon.
    pub thumb: Option<String>,
}

#[tauri::command]
pub async fn ai_image_add(
    s: State<'_, AiState>,
    request: Request<'_>,
) -> Result<ImageAdded, String> {
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err("image_format".into());
    };
    let bytes = bytes.clone();
    let svc = s.svc.clone();
    tauri::async_runtime::spawn_blocking(move || add_blocking(&svc, &bytes))
        .await
        .unwrap_or_else(|_| Err("image_read_failed".into()))
}

pub(crate) fn add_blocking(svc: &rlt_ai::AiService, bytes: &[u8]) -> Result<ImageAdded, String> {
    let c = image_prep::prepare_chat(bytes).map_err(|e| prep_code(&e).to_string())?;
    let (mime, n, resized) = (c.prepared.mime, c.prepared.bytes.len(), c.prepared.resized);
    let image_id = code(svc.images().add(mime, c.prepared.bytes))?;
    Ok(ImageAdded {
        image_id,
        mime: mime.to_string(),
        width: c.width,
        height: c.height,
        bytes: n,
        resized,
        thumb: c.thumb,
    })
}

/// Go mot anh khoi khay (nut go). Khong co anh thi `false`, khong loi.
#[tauri::command]
pub async fn ai_image_remove(s: State<'_, AiState>, image_id: u64) -> Result<bool, String> {
    Ok(s.svc.images().remove(image_id))
}

/// Dong y gui ANH toi nha cung cap nay (rieng voi dong y gui ban ghi va tai lieu).
#[tauri::command]
pub async fn ai_image_accept_consent(
    s: State<'_, AiState>,
    provider: ProviderKind,
) -> Result<(), String> {
    code(s.svc.accept_image_consent(provider))
}

#[tauri::command]
pub async fn ai_image_revoke_consent(
    s: State<'_, AiState>,
    provider: ProviderKind,
) -> Result<(), String> {
    code(s.svc.revoke_image_consent(provider))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ma_loi_chuan_bi_anh_la_ma_image() {
        assert_eq!(prep_code(&OcrError::BadImage), "image_format");
        assert_eq!(prep_code(&OcrError::ImageTooLarge), "image_too_big");
        assert_eq!(prep_code(&OcrError::Unsupported), "image_read_failed");
    }

    fn svc() -> rlt_ai::AiService {
        let st = rlt_store::Store::open_in_memory().unwrap();
        rlt_ai::AiService::new(
            st,
            std::sync::Arc::new(rlt_secrets::InMemorySecretStore::new()),
        )
    }

    fn tiny_png() -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut e = png::Encoder::new(&mut out, 3, 2);
            e.set_color(png::ColorType::Rgb);
            e.set_depth(png::BitDepth::Eight);
            e.write_header()
                .unwrap()
                .write_image_data(&[7u8; 18])
                .unwrap();
        }
        out
    }

    #[test]
    fn them_anh_vao_kho_ram_va_tra_thong_tin_hien_thi_khong_tra_byte_goc() {
        let s = svc();
        let a = add_blocking(&s, &tiny_png()).unwrap();
        assert_eq!((a.width, a.height, a.mime.as_str()), (3, 2, "image/png"));
        assert!(
            !a.resized
                && a.thumb
                    .as_deref()
                    .unwrap()
                    .starts_with("data:image/png;base64,")
        );
        assert_eq!(s.images().len(), 1);
        let j = serde_json::to_string(&a).unwrap();
        assert!(j.contains("\"image_id\"") && !j.contains("bytes\":["));
    }

    #[test]
    fn khong_phai_anh_hoac_qua_4_anh_thi_loi_ma_va_khay_khong_doi() {
        let s = svc();
        assert_eq!(
            add_blocking(&s, b"khong phai anh").unwrap_err(),
            "image_format"
        );
        assert!(s.images().is_empty());
        for _ in 0..4 {
            add_blocking(&s, &tiny_png()).unwrap();
        }
        assert_eq!(add_blocking(&s, &tiny_png()).unwrap_err(), "image_too_many");
        assert_eq!(s.images().len(), 4);
    }
}
