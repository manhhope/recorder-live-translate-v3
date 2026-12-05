//! Loi chuyen doi tai lieu. Ma loi (`code()`) khop bang 5.4 cua ADR-21; giao dien anh xa ma sang khoa i18n.
//! Thong diep KHONG chua noi dung tai lieu (chi mo ta loi), de nhat ky chan doan khong lo du lieu.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocError {
    /// Khong phai PDF/DOCX/PPTX, hoac tep OLE cu (.doc, .ppt, tep dat mat khau kieu cu).
    Unsupported(String),
    /// Vuot co tep, so trang/slide, do dai .md, hoac gioi han giai nen.
    TooLarge(String),
    /// Khong co chu (PDF anh quet, tai lieu rong). KHONG co OCR.
    EmptyText(String),
    /// PDF dat mat khau (hoac ma hoa khong ho tro).
    Encrypted,
    /// Tep hong: zip loi, XML loi, thuc the ngoai, ten muc nguy hiem, loi noi bo khi doc.
    Corrupt(String),
    /// Qua han chuyen doi.
    Timeout,
}

impl DocError {
    pub fn code(&self) -> &'static str {
        match self {
            DocError::Unsupported(_) => "doc_unsupported",
            DocError::TooLarge(_) => "doc_too_large",
            DocError::EmptyText(_) => "doc_empty_text",
            DocError::Encrypted => "doc_encrypted",
            DocError::Corrupt(_) => "doc_corrupt",
            DocError::Timeout => "doc_timeout",
        }
    }
}

impl DocError {
    /// Dung lai loi tu `code()` va thong diep (dung khi helper tra loi qua tien trinh). Ma la thi coi la loi hong.
    pub fn from_code(code: &str, message: String) -> DocError {
        match code {
            "doc_unsupported" => DocError::Unsupported(message),
            "doc_too_large" => DocError::TooLarge(message),
            "doc_empty_text" => DocError::EmptyText(message),
            "doc_encrypted" => DocError::Encrypted,
            "doc_timeout" => DocError::Timeout,
            _ => DocError::Corrupt(message),
        }
    }

    /// Phan mo ta (khong chua noi dung tai lieu) de gui qua helper.
    pub fn message(&self) -> String {
        match self {
            DocError::Unsupported(m)
            | DocError::TooLarge(m)
            | DocError::EmptyText(m)
            | DocError::Corrupt(m) => m.clone(),
            DocError::Encrypted | DocError::Timeout => String::new(),
        }
    }
}

impl fmt::Display for DocError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DocError::Unsupported(m) => write!(f, "unsupported document: {m}"),
            DocError::TooLarge(m) => write!(f, "document too large: {m}"),
            DocError::EmptyText(m) => write!(f, "document has no text: {m}"),
            DocError::Encrypted => write!(f, "document is encrypted"),
            DocError::Corrupt(m) => write!(f, "corrupt document: {m}"),
            DocError::Timeout => write!(f, "conversion timed out"),
        }
    }
}

impl std::error::Error for DocError {}

pub type Result<T> = std::result::Result<T, DocError>;
