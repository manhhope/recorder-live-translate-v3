//! Lam sach van ban dau ra (T-D3, ADR-21 muc 2.6 va 6.1). Dung chung cho PDF, DOCX, PPTX.
//!
//! Muc tieu: van ban dua cho AI khong con ky tu dieu khien/dao chieu/khong rong, khong con chuoi Unicode Tag
//! (dung de giau chi dan vo hinh), chuan hoa NFC, va KHONG gia mao duoc dau trang `<!-- p:N -->` / `<!-- s:N -->`
//! do bo chuyen doi tu chen.

use unicode_normalization::UnicodeNormalization;

/// Ky tu bi bo hoan toan. La tap CHA cua `is_bad_char` trong `rlt-ai/src/sanitize.rs` (test doi chieu o do);
/// them: dieu khien C1, ky tu rong (zero-width, word joiner, soft hyphen), chuoi Unicode Tag.
pub fn is_removed_char(c: char) -> bool {
    match c {
        '\n' | '\t' => false,
        // C0, DEL va C1
        c if (c as u32) < 0x20 || (0x7F..=0x9F).contains(&(c as u32)) => true,
        // dao chieu van ban (Trojan Source), danh dau chieu
        '\u{202A}'..='\u{202E}'
        | '\u{2065}'..='\u{2069}'
        | '\u{200E}'
        | '\u{200F}'
        | '\u{061C}' => true,
        // BOM, rong-bang-khong, word joiner, toan tu vo hinh, soft hyphen, combining grapheme joiner, mongolian vowel sep
        '\u{FEFF}'
        | '\u{200B}'..='\u{200D}'
        | '\u{2060}'..='\u{2064}'
        | '\u{00AD}'
        | '\u{034F}'
        | '\u{180E}' => true,
        // Unicode Tag U+E0000..U+E007F (giau chi dan vo hinh)
        '\u{E0000}'..='\u{E007F}' => true,
        _ => false,
    }
}

/// Dau trang chi do bo chuyen doi sinh ra. Bo tach manh va bo xem truoc nhan bang dung khuon nay.
pub const MARKER_OPEN: &str = "<!--";

/// Lam sach MOT doan van ban (tu noi dung tai lieu, chua phai dau trang cua ta):
/// doi xuong dong ve `\n`, bo ky tu cam, NFC, thoat `<!--`, bo khoang trang cuoi dong.
pub fn clean_text(s: &str) -> String {
    let unified = s.replace("\r\n", "\n").replace('\r', "\n");
    let stripped: String = unified.chars().filter(|c| !is_removed_char(*c)).collect();
    // NFC sau khi bo ky tu vo hinh: `<!` + ZWSP + `--` thanh `<!--` roi moi bi thoat
    let nfc: String = stripped.nfc().collect();
    let escaped = nfc.replace(MARKER_OPEN, "&lt;!--");
    escaped
        .split('\n')
        .map(|l| l.trim_end_matches([' ', '\t']))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Gop dong trong: toi da 2 dong trong lien tiep (ADR: "gop dong trong > 2 lien tiep"), bo dong trong dau/cuoi.
pub fn collapse_blank_lines(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut blank_run = 0usize;
    for line in s.split('\n') {
        if line.trim().is_empty() {
            blank_run += 1;
            if blank_run <= 2 && !out.is_empty() {
                out.push('\n');
            }
        } else {
            blank_run = 0;
            out.push_str(line);
            out.push('\n');
        }
    }
    out.truncate(out.trim_end_matches('\n').len());
    out
}

/// Mot dong gon: thay moi chuoi khoang trang/xuong dong bang 1 dau cach. Dung cho tieu de, o bang, ghi chu anh.
pub fn one_line(s: &str) -> String {
    clean_text(s)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Cat theo so ky tu (khong cat giua ky tu), them `...` neu bi cat.
pub fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut t: String = s.chars().take(max).collect();
    t.push_str("...");
    t
}

/// Thoat ky tu pipe trong o bang markdown.
pub fn escape_cell(s: &str) -> String {
    one_line(s).replace('|', "\\|")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_tag_chars_bidi_zero_width_and_controls() {
        let evil = "a\u{E0049}\u{E0067}\u{E006E}b\u{202E}c\u{200B}d\u{FEFF}e\u{0007}f\u{0085}g\u{00AD}h\u{2066}i";
        assert_eq!(clean_text(evil), "abcdefghi");
    }

    #[test]
    fn keeps_newline_and_tab_and_vietnamese() {
        let s = "Nguyễn Thị Hương\tđã trình bày\nkế hoạch";
        assert_eq!(clean_text(s), s);
    }

    #[test]
    fn normalizes_to_nfc() {
        // "e" + dau mu + dau nang (tu hop) -> "ệ" mot ky tu
        let decomposed = "Vie\u{0323}\u{0302}t";
        let out = clean_text(decomposed);
        assert_eq!(out, "Việt");
        assert_eq!(out.chars().count(), 4);
    }

    #[test]
    fn cannot_forge_page_markers() {
        for evil in [
            "<!-- p:99 -->",
            "<!--",
            "<!\u{200B}-- s:3 -->",
            "<\u{202E}!-- p:1 -->",
            "x<!-- p:1 -->y",
        ] {
            let out = clean_text(evil);
            assert!(!out.contains("<!--"), "{out:?}");
            assert!(!out.lines().any(|l| l.trim() == "<!-- p:99 -->"));
        }
        assert_eq!(clean_text("<!-- p:99 -->"), "&lt;!-- p:99 -->");
    }

    #[test]
    fn crlf_and_trailing_spaces() {
        assert_eq!(clean_text("a  \r\nb\t\r\nc"), "a\nb\nc");
    }

    #[test]
    fn collapse_keeps_at_most_two_blank_lines() {
        assert_eq!(
            collapse_blank_lines("\n\na\n\n\n\n\nb\n\nc\n\n\n"),
            "a\n\n\nb\n\nc"
        );
    }

    #[test]
    fn cells_escape_pipes() {
        assert_eq!(escape_cell("a | b\nc"), "a \\| b c");
    }

    #[test]
    fn truncate_is_char_safe() {
        assert_eq!(truncate_chars("ệệệệệ", 3), "ệệệ...");
        assert_eq!(truncate_chars("ab", 3), "ab");
    }
}
