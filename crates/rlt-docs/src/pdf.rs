//! PDF -> markdown (T-D2, ADR-21 muc 2.5). Chi doc lop chu co san, KHONG OCR.
//!
//! `pdf-extract::extract_text_from_mem_by_pages` dung lai im lang o trang loi dau tien, nen o day tu lap theo trang:
//! moi trang bao `catch_unwind`, trang loi duoc dem va bo qua (canh bao `pages_failed:N`), khong lam hong ca tep.

use std::panic::{catch_unwind, AssertUnwindSafe};

use pdf_extract::{output_doc_page, Document, PlainTextOutput};

use crate::clean::{clean_text, collapse_blank_lines};
use crate::error::{DocError, Result};
use crate::limits::{Deadline, Limits};
use crate::{Output, Warning};

/// Co `N` dong lien tiep giong dong bang (nhieu cot ngan, co so) thi canh bao `tables_flattened`.
const TABLE_RUN_LINES: usize = 4;

fn is_numeric_token(t: &str) -> bool {
    t.chars().any(|c| c.is_ascii_digit()) && t.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '%' | '-' | '+' | '$' | '/'))
}

/// Dong giong hang bang: tu 3 cot tro len, token ngan, it nhat mot nua la so (van xuoi co so nhung hiem khi dat nguong nay).
/// `pdf-extract` chi ghi mot dau cach giua cac cot nen khong the dung khoang trang de nhan ra cot; day la heuristic YEU.
fn looks_like_table_line(line: &str) -> bool {
    let toks: Vec<&str> = line.split_whitespace().collect();
    toks.len() >= 3
        && toks.iter().all(|t| t.chars().count() <= 14)
        && toks.iter().filter(|t| is_numeric_token(t)).count() * 2 >= toks.len()
}

fn has_table_like_run(text: &str) -> bool {
    let mut run = 0usize;
    for line in text.lines() {
        if looks_like_table_line(line) {
            run += 1;
            if run >= TABLE_RUN_LINES {
                return true;
            }
        } else {
            run = 0;
        }
    }
    false
}

fn non_space_chars(s: &str) -> usize {
    s.chars().filter(|c| !c.is_whitespace()).count()
}

fn extract_page(doc: &Document, page_no: u32) -> Option<String> {
    let r = catch_unwind(AssertUnwindSafe(|| {
        let mut raw = String::new();
        let res = {
            let mut out = PlainTextOutput::new(&mut raw);
            output_doc_page(doc, &mut out, page_no)
        };
        res.ok().map(|_| raw)
    }));
    r.ok().flatten()
}

pub(crate) fn convert(bytes: &[u8], limits: &Limits, deadline: &Deadline) -> Result<Output> {
    let mut doc = Document::load_mem(bytes).map_err(|e| DocError::Corrupt(format!("pdf: {e}")))?;
    if doc.is_encrypted() {
        // PDF "ma hoa" nhung mat khau nguoi dung rong van mo duoc; con lai la doc_encrypted
        if doc.decrypt("").is_err() {
            return Err(DocError::Encrypted);
        }
    }
    let pages = doc.get_pages();
    if pages.is_empty() {
        return Err(DocError::Corrupt("pdf has no pages".into()));
    }
    if pages.len() > limits.max_pages {
        return Err(DocError::TooLarge(format!("pdf has {} pages (limit {})", pages.len(), limits.max_pages)));
    }
    let page_count = pages.len();

    let mut texts: Vec<(u32, String)> = Vec::with_capacity(page_count);
    let mut failed = 0usize;
    let mut total_chars = 0usize;
    let mut table_like = false;
    for &page_no in pages.keys() {
        deadline.check()?;
        match extract_page(&doc, page_no) {
            Some(raw) => {
                let text = collapse_blank_lines(&clean_text(&raw));
                total_chars += non_space_chars(&text);
                table_like |= has_table_like_run(&text);
                texts.push((page_no, text));
            }
            None => failed += 1,
        }
    }
    if failed == page_count {
        return Err(DocError::Corrupt("pdf: no page could be read".into()));
    }
    // anh quet: tong chu qua it hoac trung binh moi trang qua it (tinh tren tat ca trang, ke ca trang loi)
    if total_chars < limits.scan_min_total_chars || total_chars / page_count < limits.scan_min_avg_chars {
        return Err(DocError::EmptyText("This PDF is a scan (no text layer); OCR is not supported".into()));
    }

    let mut md = String::new();
    for (page_no, text) in &texts {
        if text.trim().is_empty() {
            continue;
        }
        md.push_str(&format!("<!-- p:{page_no} -->\n{text}\n\n"));
        if md.chars().count() > limits.max_md_chars {
            return Err(DocError::TooLarge(format!("converted text exceeds {} characters", limits.max_md_chars)));
        }
    }
    let mut warnings = Vec::new();
    if table_like {
        warnings.push(Warning::TablesFlattened);
    }
    if failed > 0 {
        warnings.push(Warning::PagesFailed(failed));
    }
    Ok(Output { markdown: md.trim_end().to_string(), page_count: Some(page_count), warnings })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_heuristic_needs_a_run_of_numeric_short_columns() {
        let table = "Ten SL Gia\nA 1 100\nB 2 200\nC 3 300\nD 4 400";
        assert!(has_table_like_run(table));
        let prose = "Day la mot doan van binh thuong\nkhong co cot nao ca\nchi co chu thoi";
        assert!(!has_table_like_run(prose));
        // van xuoi co so o dau dong khong bi tinh la bang
        let numbered = (1..=8).map(|i| format!("Page 1 line {i}: the quarterly report")).collect::<Vec<_>>().join("\n");
        assert!(!has_table_like_run(&numbered));
    }
}
