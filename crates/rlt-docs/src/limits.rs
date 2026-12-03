//! Gioi han chuyen doi (ADR-21 muc 2.6). Mac dinh la gia tri duyet o Cong 1; chinh qua `Limits`.

use std::time::{Duration, Instant};

use crate::error::{DocError, Result};

#[derive(Debug, Clone)]
pub struct Limits {
    /// Co tep toi da (byte).
    pub max_file_bytes: usize,
    /// So trang PDF hoac so slide PPTX toi da.
    pub max_pages: usize,
    /// Do dai .md toi da (ky tu Unicode).
    pub max_md_chars: usize,
    /// PDF: tong byte giai nen toi da cho cac stream FlateDecode.
    pub max_pdf_decoded_bytes: u64,
    /// Han chuyen doi.
    pub timeout: Duration,
    /// Tran bo nho heap (byte) cua tien trinh helper (xem `helper`): vuot la helper chet va ket qua la `doc_too_large`.
    /// Chi co hieu luc khi chuyen doi qua `convert_isolated`; `convert` chay trong tien trinh goi khong the ap tran nay.
    pub max_memory_bytes: u64,
    /// Zip: so muc toi da.
    pub max_zip_entries: usize,
    /// Zip: moi muc XML toi da sau giai nen (doc THAT bang `take`, khong tin kich thuoc khai bao).
    pub max_entry_bytes: u64,
    /// Zip: tong byte giai nen toi da qua moi lan doc.
    pub max_total_bytes: u64,
    /// XML: do sau long toi da.
    pub max_xml_depth: usize,
    /// XML: so nut (phan tu + doan chu) toi da trong mot phan.
    pub max_xml_nodes: usize,
    /// PDF coi la anh quet khi tong ky tu khong trang < gia tri nay.
    pub scan_min_total_chars: usize,
    /// ... hoac trung binh ky tu khong trang moi trang < gia tri nay.
    pub scan_min_avg_chars: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            max_file_bytes: 25 * 1024 * 1024,
            max_pages: 300,
            max_md_chars: 1_000_000,
            max_pdf_decoded_bytes: 64 * 1024 * 1024,
            timeout: Duration::from_secs(60),
            max_memory_bytes: 1024 * 1024 * 1024,
            max_zip_entries: 5_000,
            max_entry_bytes: 50 * 1024 * 1024,
            max_total_bytes: 200 * 1024 * 1024,
            max_xml_depth: 256,
            max_xml_nodes: 5_000_000,
            scan_min_total_chars: 200,
            scan_min_avg_chars: 20,
        }
    }
}

/// Han chot chia se giua cac buoc chuyen doi. PDF khong ngat duoc giua mot trang (thu vien khong ho tro),
/// nen han chi duoc kiem giua cac trang; xem R-D2 trong ADR-21.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Deadline(Instant);

impl Deadline {
    pub(crate) fn after(d: Duration) -> Self {
        // cong tran de khong tran Instant khi timeout rat lon
        Deadline(
            Instant::now()
                .checked_add(d)
                .unwrap_or_else(|| Instant::now() + Duration::from_secs(86_400 * 365)),
        )
    }

    pub(crate) fn check(&self) -> Result<()> {
        if Instant::now() >= self.0 {
            Err(DocError::Timeout)
        } else {
            Ok(())
        }
    }
}
