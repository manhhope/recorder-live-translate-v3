//! rlt-docs: chuyen PDF, DOCX, PPTX sang markdown HOAN TOAN tren may (ADR-21, T-D1..T-D5).
//!
//! - Khong gui tai lieu ra ngoai, khong mang, khong OCR (PDF anh quet bao loi `doc_empty_text`).
//! - Khong phu thuoc Tauri, `rlt-ai`, `rlt-store`.
//! - Moi tep la DU LIEU KHONG TIN CAY: gioi han co tep, so trang, do dai, giai nen (doc that bang `take`),
//!   han thoi gian, tu choi DTD co thuc the, khong bao gio ghi muc zip ra dia.
//! - Van ban dau ra qua `clean`: bo ky tu dieu khien/dao chieu/khong rong/Unicode Tag, NFC, khong gia duoc dau trang.

pub mod clean;
mod detect;
mod docx;
mod error;
pub mod helper;
mod limits;
mod pdf;
mod pkg;
mod pptx;
mod xml;

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc;
use std::time::Duration;

pub use detect::{detect, Format};
pub use error::{DocError, Result};
pub use limits::Limits;

use limits::Deadline;

/// Tang khi doi cach chuyen doi (de biet tai lieu da luu can chuyen lai). Luu cung ban ghi tai lieu (T-D6).
pub const CONVERTER_VERSION: u32 = 1;

/// Cam chuyen doi gap van de nhung van tra ve ket qua; luu duoi dang ma (`code()`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Warning {
    /// PDF co dang bang nhieu cot: chi giu bo cuc dong, khong dung bang (heuristic yeu, chi canh bao).
    TablesFlattened,
    /// So phan bi bo qua: binh luan, dau/cuoi trang, hop van ban, bieu do, SmartArt.
    PartsSkipped(usize),
    /// So slide an da bo.
    HiddenSlidesSkipped(usize),
    /// So trang/slide doc loi va bi bo qua.
    PagesFailed(usize),
    /// Duoi tep khong khop dinh dang that (tin noi dung, khong tin duoi tep).
    ExtensionMismatch,
}

impl Warning {
    pub fn code(&self) -> String {
        match self {
            Warning::TablesFlattened => "tables_flattened".to_string(),
            Warning::PartsSkipped(n) => format!("parts_skipped:{n}"),
            Warning::HiddenSlidesSkipped(n) => format!("hidden_slides_skipped:{n}"),
            Warning::PagesFailed(n) => format!("pages_failed:{n}"),
            Warning::ExtensionMismatch => "extension_mismatch".to_string(),
        }
    }

    pub fn from_code(code: &str) -> Option<Warning> {
        let count = |prefix: &str| {
            code.strip_prefix(prefix)
                .and_then(|n| n.parse::<usize>().ok())
        };
        match code {
            "tables_flattened" => Some(Warning::TablesFlattened),
            "extension_mismatch" => Some(Warning::ExtensionMismatch),
            _ => count("parts_skipped:")
                .map(Warning::PartsSkipped)
                .or_else(|| count("hidden_slides_skipped:").map(Warning::HiddenSlidesSkipped))
                .or_else(|| count("pages_failed:").map(Warning::PagesFailed)),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Converted {
    pub format: Format,
    pub markdown: String,
    /// So trang PDF hoac so slide PPTX; `None` voi DOCX.
    pub page_count: Option<usize>,
    pub warnings: Vec<Warning>,
    pub converter_version: u32,
}

/// Ket qua trung gian cua tung bo chuyen doi.
pub(crate) struct Output {
    pub markdown: String,
    pub page_count: Option<usize>,
    pub warnings: Vec<Warning>,
}

fn extension_matches(file_name: &str, format: Format) -> bool {
    let ext = match file_name.rsplit_once('.') {
        Some((_, e)) => e.to_ascii_lowercase(),
        None => return true,
    };
    match ext.as_str() {
        "pdf" => format == Format::Pdf,
        "docx" => format == Format::Docx,
        "pptx" => format == Format::Pptx,
        // duoi khac (txt, .bin, khong biet): khong ket luan
        _ => true,
    }
}

/// Chay `f` trong luong rieng voi han `timeout`. Qua han thi tra `Timeout` va bo luong do (thu vien PDF khong huy duoc
/// giua mot trang, xem R-D2); panic duoc bat va thanh `Corrupt`.
pub(crate) fn run_with_timeout<T, F>(timeout: Duration, f: F) -> Result<T>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T> + Send + 'static,
{
    let (tx, rx) = mpsc::channel();
    // ngan xep sau cho cac PDF long nhau
    let spawned = std::thread::Builder::new()
        .name("rlt-docs-convert".into())
        .stack_size(32 * 1024 * 1024)
        .spawn(move || {
            let r = catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| {
                Err(DocError::Corrupt("converter panicked on this file".into()))
            });
            let _ = tx.send(r);
        });
    if spawned.is_err() {
        return Err(DocError::Corrupt(
            "could not start the converter thread".into(),
        ));
    }
    match rx.recv_timeout(timeout) {
        Ok(r) => r,
        Err(mpsc::RecvTimeoutError::Timeout) => Err(DocError::Timeout),
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            Err(DocError::Corrupt("converter stopped unexpectedly".into()))
        }
    }
}

/// Chuyen mot tep PDF/DOCX/PPTX sang markdown, hoan toan tren may. `file_name` chi dung de canh bao khi duoi tep
/// khong khop; dinh dang that lay tu byte dau.
pub fn convert(bytes: &[u8], file_name: &str, limits: &Limits) -> Result<Converted> {
    if bytes.len() > limits.max_file_bytes {
        return Err(DocError::TooLarge(format!(
            "file is {} bytes (limit {})",
            bytes.len(),
            limits.max_file_bytes
        )));
    }
    let format = detect(bytes)?;
    let owned = bytes.to_vec();
    let lim = limits.clone();
    let deadline = Deadline::after(limits.timeout);
    let out = run_with_timeout(limits.timeout, move || match format {
        Format::Pdf => pdf::convert(&owned, &lim, &deadline),
        Format::Docx => docx::convert(&owned, &lim, &deadline),
        Format::Pptx => pptx::convert(&owned, &lim, &deadline),
    })?;
    let mut warnings = out.warnings;
    if !extension_matches(file_name, format) {
        warnings.push(Warning::ExtensionMismatch);
    }
    Ok(Converted {
        format,
        markdown: out.markdown,
        page_count: out.page_count,
        warnings,
        converter_version: CONVERTER_VERSION,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeout_returns_doc_timeout() {
        let r: Result<()> = run_with_timeout(Duration::from_millis(50), || {
            std::thread::sleep(Duration::from_millis(1500));
            Ok(())
        });
        assert_eq!(r.unwrap_err().code(), "doc_timeout");
    }

    #[test]
    fn panic_becomes_corrupt_not_a_crash() {
        let r: Result<()> = run_with_timeout(Duration::from_secs(5), || panic!("boom"));
        assert_eq!(r.unwrap_err().code(), "doc_corrupt");
    }

    #[test]
    fn oversize_file_is_rejected_before_parsing() {
        let limits = Limits {
            max_file_bytes: 10,
            ..Limits::default()
        };
        let err = convert(&[0u8; 11], "x.pdf", &limits).unwrap_err();
        assert_eq!(err.code(), "doc_too_large");
    }

    #[test]
    fn warning_codes_match_adr_examples() {
        assert_eq!(Warning::TablesFlattened.code(), "tables_flattened");
        assert_eq!(Warning::PartsSkipped(3).code(), "parts_skipped:3");
    }
}
