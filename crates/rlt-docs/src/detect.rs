//! Nhan dien dinh dang theo BYTE DAU, khong tin duoi tep (ADR-21 muc 2.4).

use std::io::Cursor;

use crate::error::{DocError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Pdf,
    Docx,
    Pptx,
}

impl Format {
    pub fn as_str(&self) -> &'static str {
        match self {
            Format::Pdf => "pdf",
            Format::Docx => "docx",
            Format::Pptx => "pptx",
        }
    }
}

impl Format {
    pub fn from_name(s: &str) -> Option<Format> {
        match s {
            "pdf" => Some(Format::Pdf),
            "docx" => Some(Format::Docx),
            "pptx" => Some(Format::Pptx),
            _ => None,
        }
    }
}

const OLE_MAGIC: [u8; 4] = [0xD0, 0xCF, 0x11, 0xE0];
const ZIP_MAGIC: [u8; 4] = [b'P', b'K', 3, 4];
/// Acrobat chap nhan `%PDF-` trong 1024 byte dau (co the co rac truoc tieu de).
const PDF_WINDOW: usize = 1024;

pub fn detect(bytes: &[u8]) -> Result<Format> {
    if bytes.is_empty() {
        return Err(DocError::Corrupt("empty file".into()));
    }
    let head = &bytes[..bytes.len().min(PDF_WINDOW)];
    if head.windows(5).any(|w| w == b"%PDF-")
        && (bytes.starts_with(b"%PDF-") || !bytes.starts_with(&ZIP_MAGIC))
    {
        return Ok(Format::Pdf);
    }
    if bytes.starts_with(&OLE_MAGIC) {
        return Err(DocError::Unsupported(
            "legacy Office file (.doc/.ppt) or password-protected Office file; save it again as .docx or .pptx".into(),
        ));
    }
    if bytes.starts_with(&ZIP_MAGIC) {
        let archive = zip::ZipArchive::new(Cursor::new(bytes))
            .map_err(|e| DocError::Corrupt(format!("zip: {e}")))?;
        let has = |name: &str| {
            archive
                .file_names()
                .any(|n| matches!(n, Ok(ref n) if n == name))
        };
        if has("word/document.xml") {
            return Ok(Format::Docx);
        }
        if has("ppt/presentation.xml") {
            return Ok(Format::Pptx);
        }
        return Err(DocError::Unsupported(
            "zip archive is not a DOCX or PPTX".into(),
        ));
    }
    Err(DocError::Unsupported("not a PDF, DOCX or PPTX file".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_and_unknown() {
        assert_eq!(detect(b"").unwrap_err().code(), "doc_corrupt");
        assert_eq!(
            detect(b"hello world").unwrap_err().code(),
            "doc_unsupported"
        );
    }

    #[test]
    fn ole_is_unsupported_with_hint() {
        let mut b = vec![0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
        b.extend_from_slice(&[0u8; 64]);
        let e = detect(&b).unwrap_err();
        assert_eq!(e.code(), "doc_unsupported");
        assert!(e.to_string().contains(".docx"));
    }

    #[test]
    fn pdf_header_with_leading_junk() {
        assert_eq!(detect(b"\r\n%PDF-1.4\n").unwrap(), Format::Pdf);
        assert_eq!(detect(b"%PDF-1.7").unwrap(), Format::Pdf);
    }

    #[test]
    fn broken_zip_is_corrupt() {
        assert_eq!(
            detect(b"PK\x03\x04garbage").unwrap_err().code(),
            "doc_corrupt"
        );
    }
}
