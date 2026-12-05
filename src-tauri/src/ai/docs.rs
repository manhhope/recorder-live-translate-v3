//! Lenh Tauri cua tai lieu trong Hoi AI (ADR-21, T-D6, T-D9). Tai lieu la DU LIEU KHONG TIN CAY.
//!
//! - `ai_doc_import` nhan THAN NHI PHAN tho (khong dung JSON/base64): ten tep o header `x-file-name` (percent-encoded),
//!   cuoc chat tuy chon o `x-conversation-id`. Byte goc khong duoc ghi ra dia, chi ban `.md` trong `documents/`.
//! - Loi chi la MA (`doc_*`), khong bao gio kem noi dung hay duong dan. Khong lenh nao tra duong dan hay ma bam.
//! - Khong lenh nao tra khoa API (ADR-10).

use super::AiState;
use rlt_ai::{DeleteOutcome, DocStatsDto, DocumentDto, Preview, ProviderKind};
use tauri::ipc::{InvokeBody, Request};
use tauri::State;

fn code<T>(r: rlt_ai::Result<T>) -> Result<T, String> {
    r.map_err(|e| e.code().to_string())
}

/// Giai ma `%XX`; byte khong hop le thanh U+FFFD. Chi dung cho ten tep o header.
pub(crate) fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let h = std::str::from_utf8(&b[i + 1..i + 3])
                .ok()
                .and_then(|x| u8::from_str_radix(x, 16).ok());
            if let Some(v) = h {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Tach (ten tep, cuoc chat) tu header. Thieu ten thi dung "document".
pub(crate) fn parse_import_headers(
    name: Option<&str>,
    conversation: Option<&str>,
) -> (String, Option<i64>) {
    let name = name
        .map(percent_decode)
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| "document".to_string());
    let conv = conversation
        .and_then(|c| c.trim().parse::<i64>().ok())
        .filter(|c| *c > 0);
    (name, conv)
}

/// Nhap mot tep PDF/DOCX/PPTX: trung noi dung thi dung lai ban da co (`reused: true`), khong thi chuyen doi tren may.
#[tauri::command]
pub async fn ai_doc_import(
    s: State<'_, AiState>,
    request: Request<'_>,
) -> Result<DocumentDto, String> {
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err("doc_unsupported".into());
    };
    let h = request.headers();
    let get = |k: &str| h.get(k).and_then(|v| v.to_str().ok()).map(str::to_string);
    let (name, conv) = parse_import_headers(
        get("x-file-name").as_deref(),
        get("x-conversation-id").as_deref(),
    );
    let svc = s.svc.clone();
    code(svc.import_document(bytes.clone(), &name, conv).await)
}

#[tauri::command]
pub async fn ai_doc_list(s: State<'_, AiState>) -> Result<Vec<DocumentDto>, String> {
    code(s.svc.list_documents())
}

#[tauri::command]
pub async fn ai_doc_list_attached(
    s: State<'_, AiState>,
    conversation_id: i64,
) -> Result<Vec<DocumentDto>, String> {
    code(s.svc.list_attached_documents(conversation_id))
}

#[tauri::command]
pub async fn ai_doc_attach(
    s: State<'_, AiState>,
    conversation_id: i64,
    document_id: i64,
) -> Result<(), String> {
    code(s.svc.attach_document(conversation_id, document_id))
}

#[tauri::command]
pub async fn ai_doc_detach(
    s: State<'_, AiState>,
    conversation_id: i64,
    document_id: i64,
) -> Result<(), String> {
    code(s.svc.detach_document(conversation_id, document_id))
}

#[tauri::command]
pub async fn ai_doc_delete(
    s: State<'_, AiState>,
    document_id: i64,
) -> Result<DeleteOutcome, String> {
    code(s.svc.delete_document(document_id))
}

/// Xem truoc van ban da chuyen (an toan: da qua `clean`). `anchor` dang `p:3`, `s:5` hoac `h:<tieu de>`.
#[tauri::command]
pub async fn ai_doc_preview(
    s: State<'_, AiState>,
    document_id: i64,
    anchor: Option<String>,
    offset: Option<usize>,
    limit: Option<usize>,
) -> Result<Preview, String> {
    code(s.svc.preview_document(
        document_id,
        anchor.as_deref(),
        offset.unwrap_or(0),
        limit.unwrap_or(rlt_ai::doc_service::PREVIEW_MAX_CHARS),
    ))
}

/// Dong y gui TAI LIEU toi nha cung cap nay (rieng voi dong y gui ban ghi).
#[tauri::command]
pub async fn ai_doc_accept_consent(
    s: State<'_, AiState>,
    provider: ProviderKind,
) -> Result<(), String> {
    code(s.svc.accept_doc_consent(provider))
}

#[tauri::command]
pub async fn ai_doc_revoke_consent(
    s: State<'_, AiState>,
    provider: ProviderKind,
) -> Result<(), String> {
    code(s.svc.revoke_doc_consent(provider))
}

#[tauri::command]
pub async fn ai_doc_stats(s: State<'_, AiState>) -> Result<DocStatsDto, String> {
    code(s.svc.doc_stats())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_decode_giu_tieng_viet_va_chiu_duoc_chuoi_hong() {
        assert_eq!(percent_decode("B%C3%A1o%20c%C3%A1o.pdf"), "Báo cáo.pdf");
        assert_eq!(percent_decode("a%2Fb%5Cc.docx"), "a/b\\c.docx");
        assert_eq!(percent_decode("100%"), "100%");
        assert_eq!(percent_decode("x%zz"), "x%zz");
        assert_eq!(percent_decode("%"), "%");
        assert_eq!(percent_decode("ab%4"), "ab%4");
        assert_eq!(
            percent_decode("%E0%A4"),
            "\u{FFFD}",
            "byte UTF-8 cut ngang khong lam hong chuong trinh"
        );
    }

    #[test]
    fn header_ten_va_cuoc_chat() {
        assert_eq!(
            parse_import_headers(Some("a%20b.pdf"), Some("12")),
            ("a b.pdf".into(), Some(12))
        );
        assert_eq!(parse_import_headers(None, None), ("document".into(), None));
        assert_eq!(
            parse_import_headers(Some("  "), Some("abc")),
            ("document".into(), None)
        );
        assert_eq!(
            parse_import_headers(Some("x.pdf"), Some("-3")),
            ("x.pdf".into(), None)
        );
        assert_eq!(
            parse_import_headers(Some("x.pdf"), Some("0")),
            ("x.pdf".into(), None)
        );
    }

    /// Khong lenh tai lieu nao tra khoa hay duong dan (ADR-10, ADR-21 muc 8).
    #[test]
    fn khong_lenh_tai_lieu_tra_khoa_hay_duong_dan() {
        let src = include_str!("docs.rs");
        assert!(!src.contains(&["expo", "se()"].concat()));
        for banned in ["get_api_key", "read_key", "md_path", "app_data_dir"] {
            let hits = src
                .lines()
                .filter(|l| {
                    !l.trim_start().starts_with("//") && l.contains(banned) && !l.contains("banned")
                })
                .count();
            assert_eq!(hits, 0, "{banned}");
        }
    }
}
