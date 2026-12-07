//! Token chat Javis (ADR-25 D6): kiem dinh dang, so sanh khong ro ri thoi gian, che chuoi giong token.
//! Module nay KHONG luu va KHONG ghi log token.

pub const PREFIX: &str = "jvs_";
pub const MIN_LEN: usize = 20;
pub const MAX_LEN: usize = 256;
pub const MASK: &str = "jvs_***";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenError {
    /// "Not a Javis API token". 0 yeu cau mang (AC-100.4).
    Format,
}

/// Cat hai dau; phai bat dau `jvs_`, khong co khoang trang/xuong dong/ky tu dieu khien, 20..=256 ky tu.
pub fn validate_token_format(raw: &str) -> Result<String, TokenError> {
    let t = raw.trim();
    let n = t.chars().count();
    if !t.starts_with(PREFIX)
        || !(MIN_LEN..=MAX_LEN).contains(&n)
        || !t.chars().all(|c| c.is_ascii_graphic())
    {
        return Err(TokenError::Format);
    }
    Ok(t.to_string())
}

/// So bang thoi gian khong phu thuoc noi dung (AC-109.2, token Ask khac token dong bo).
pub fn tokens_equal(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut diff = (a.len() ^ b.len()) as u32;
    for i in 0..a.len().max(b.len()) {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        diff |= u32::from(x ^ y);
    }
    diff == 0
}

fn is_tok(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

/// Che moi chuoi giong token (`jvs_` kem >= 8 ky tu chu-so) va moi gia tri sau `Bearer `. Dung cho MOI chuoi
/// hien ra tu may chu hoac tu loi mang truoc khi hien hay ghi (D6 diem 7).
pub fn mask_secrets(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    loop {
        let jvs = rest.find(PREFIX);
        let bearer = rest.find("Bearer ");
        let (at, skip, kind) = match (jvs, bearer) {
            (None, None) => break,
            (Some(j), Some(b)) if b < j => (b, "Bearer ".len(), 'b'),
            (Some(j), _) => (j, PREFIX.len(), 'j'),
            (None, Some(b)) => (b, "Bearer ".len(), 'b'),
        };
        let after = &rest[at + skip..];
        let run: usize = after
            .chars()
            .take_while(|c| is_tok(*c))
            .map(char::len_utf8)
            .sum();
        let run_chars = after[..run].chars().count();
        if kind == 'j' && run_chars < 8 {
            out.push_str(&rest[..at + skip]);
            rest = after;
            continue;
        }
        if kind == 'b' && run_chars == 0 {
            out.push_str(&rest[..at + skip]);
            rest = after;
            continue;
        }
        out.push_str(&rest[..at]);
        out.push_str(if kind == 'b' { "Bearer ***" } else { MASK });
        rest = &after[run..];
    }
    out.push_str(rest);
    out
}

/// Che them chinh token dang dung (neu co) du no khong co dang `jvs_`.
pub fn scrub(text: &str, known_token: Option<&str>) -> String {
    let mut s = mask_secrets(text);
    if let Some(t) = known_token.filter(|t| t.len() >= 8) {
        s = s.replace(t, MASK);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    const CANARY: &str = "jvs_CANARY-9f3a1c77e5b24d08";

    #[test]
    fn format_accepts_canary_and_trims() {
        assert_eq!(validate_token_format(CANARY).unwrap(), CANARY);
        assert_eq!(
            validate_token_format(&format!("  {CANARY}\n")).unwrap(),
            CANARY
        );
    }

    #[test]
    fn format_rejects_abc_inner_space_short_long_and_wrong_prefix() {
        assert!(validate_token_format("abc").is_err());
        assert!(validate_token_format("jvs_ x").is_err());
        assert!(validate_token_format("jvs_CANARY 9f3a1c77e5b24d08").is_err());
        assert!(validate_token_format("jvs_short").is_err());
        assert!(validate_token_format(&format!("jvs_{}", "a".repeat(253))).is_err());
        assert!(validate_token_format(&format!("jvs_{}", "a".repeat(252))).is_ok());
        assert!(validate_token_format("sk-CANARY-9f3a1c77e5b24d08aaaa").is_err());
        assert!(validate_token_format("jvs_CANARY-9f3a1c77\u{e9}5b24d08").is_err());
        assert!(validate_token_format("").is_err());
    }

    #[test]
    fn equality_compares_whole_value() {
        assert!(tokens_equal(CANARY, CANARY));
        assert!(!tokens_equal(CANARY, "jvs_CANARY-9f3a1c77e5b24d09"));
        assert!(!tokens_equal(CANARY, &format!("{CANARY}x")));
        assert!(!tokens_equal("", CANARY));
    }

    #[test]
    fn mask_hides_token_like_strings_and_bearer_values() {
        let s = format!("bad {CANARY} then Bearer abc.def and Authorization: Bearer {CANARY}!");
        let m = mask_secrets(&s);
        assert!(!m.contains("CANARY"), "{m}");
        assert!(!m.contains("abc"), "{m}");
        assert!(m.contains(MASK));
    }

    #[test]
    fn mask_keeps_plain_text_and_short_prefix_words() {
        assert_eq!(mask_secrets("hello world"), "hello world");
        assert_eq!(mask_secrets("jvs_ab ok"), "jvs_ab ok");
        assert_eq!(mask_secrets("Bearer  x"), "Bearer  x");
        assert_eq!(mask_secrets("Bearer"), "Bearer");
    }

    #[test]
    fn scrub_masks_the_exact_known_token_even_without_prefix() {
        let s = scrub("server echoed SECRETVALUE123 back", Some("SECRETVALUE123"));
        assert!(!s.contains("SECRETVALUE123"));
    }
}
