//! Dau bam de gan su dong y voi DUNG noi nhan du lieu (AC-108.3) va dia chi LAN da xac nhan (D10).
//! Chi la dau so sanh, khong phai bi mat; khong chua token.

use sha2::{Digest, Sha256};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Dau cua dia chi LAN da xac nhan "khong ma hoa". Doi dia chi la doi dau, phai hoi lai.
pub fn lan_confirm_hash(base_url: &str) -> String {
    let mut h = Sha256::new();
    h.update(b"rlt-javis-ask/lan/v1\0");
    h.update(
        base_url
            .trim()
            .trim_end_matches('/')
            .to_ascii_lowercase()
            .as_bytes(),
    );
    hex(&h.finalize())
}

/// Dau cua cap (dia chi, duong brain da chuan hoa) tai luc dong y.
pub fn consent_dest_hash(base_url: &str, brain_path_norm: &str) -> String {
    let mut h = Sha256::new();
    h.update(b"rlt-javis-ask/dest/v1\0");
    h.update(
        base_url
            .trim()
            .trim_end_matches('/')
            .to_ascii_lowercase()
            .as_bytes(),
    );
    h.update(b"\0");
    h.update(brain_path_norm.as_bytes());
    hex(&h.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_are_64_lowercase_hex() {
        let a = lan_confirm_hash("http://192.168.1.20:8080");
        assert_eq!(a.len(), 64);
        assert!(a
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
    }

    #[test]
    fn trailing_slash_and_case_do_not_change_the_hash_but_another_address_does() {
        assert_eq!(
            lan_confirm_hash("http://192.168.1.20:8080/"),
            lan_confirm_hash("HTTP://192.168.1.20:8080")
        );
        assert_ne!(
            lan_confirm_hash("http://192.168.1.20:8080"),
            lan_confirm_hash("http://192.168.1.21:8080")
        );
    }

    #[test]
    fn dest_hash_changes_with_either_part() {
        let base = consent_dest_hash("https://j.example.com", "/b/one");
        assert_ne!(base, consent_dest_hash("https://j.example.com", "/b/two"));
        assert_ne!(base, consent_dest_hash("https://k.example.com", "/b/one"));
        assert_ne!(consent_dest_hash("a", "bc"), consent_dest_hash("ab", "c"));
    }
}
