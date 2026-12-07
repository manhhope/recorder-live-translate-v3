//! Duong brain (ADR-25 D3, D4): kiem tra tuyet doi, chuan hoa de SO SANH, so voi brain may chu bao.
//! Duong gui di la DUNG chuoi nguoi dung dan (AC-102.3); chuan hoa chi dung khi so sanh. Khong goi he thong tep,
//! khong giai symlink (app khong thay may Javis).

pub const MAX_PATH_CHARS: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrainPathError {
    /// Ten ngan nhu `EMBA`, duong tuong doi, `~`: Javis se roi im lang ve brain mac dinh (AC-102.1).
    NotAbsolute,
    /// Rong, qua 500 ky tu, hoac co ky tu dieu khien.
    Invalid,
}

fn has_drive(p: &str) -> bool {
    let b = p.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/')
}

fn is_unc(p: &str) -> bool {
    p.starts_with("\\\\")
}

/// Chi nhan duong tuyet doi: bat dau bang `/`, o dia `C:\` (hoac `C:/`), hoac UNC `\\may\muc`.
pub fn validate_brain_path(path: &str) -> Result<(), BrainPathError> {
    let n = path.chars().count();
    if n == 0 || n > MAX_PATH_CHARS || path.chars().any(char::is_control) {
        return Err(BrainPathError::Invalid);
    }
    if path.trim() != path {
        return Err(BrainPathError::Invalid);
    }
    if path.starts_with('/') || has_drive(path) || is_unc(path) {
        Ok(())
    } else {
        Err(BrainPathError::NotAbsolute)
    }
}

/// Chuan hoa de so sanh: `\` thanh `/`, bo gach cheo cuoi (tru goc), duong kieu Windows (o dia, UNC) khong phan biet hoa thuong.
pub fn normalize_brain_path(path: &str) -> String {
    let windows = has_drive(path) || is_unc(path);
    let mut s = path.trim().replace('\\', "/");
    let min = if has_drive(path) { 3 } else { 1 };
    while s.len() > min && s.ends_with('/') {
        s.pop();
    }
    if windows {
        s = s.to_lowercase();
    }
    s
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrainCheck {
    /// May chu bao dung brain da chon.
    Match,
    /// May chu bao dung duong da luu o `server_path` (brain nam sau symlink, da xac nhan truoc do).
    MatchServerPath,
    /// Khac. Mang ca hai duong de UI hien cho nguoi dung quyet (tranh canh bao sai ma khong giau canh bao that).
    Mismatch { selected: String, reported: String },
}

/// So brain may chu bao voi brain da chon (va `server_path` da xac nhan o lan dau, neu co).
pub fn compare_brain(selected: &str, server_path: Option<&str>, reported: &str) -> BrainCheck {
    let r = normalize_brain_path(reported);
    if r == normalize_brain_path(selected) {
        return BrainCheck::Match;
    }
    if server_path.is_some_and(|sp| r == normalize_brain_path(sp)) {
        return BrainCheck::MatchServerPath;
    }
    BrainCheck::Mismatch {
        selected: selected.to_string(),
        reported: reported.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_names_and_relative_paths_are_rejected() {
        for bad in [
            "EMBA",
            "brains/EMBA",
            "./x",
            "../x",
            "~/brain",
            "C:",
            "C:brain",
            "1:\\x",
        ] {
            assert_eq!(
                validate_brain_path(bad),
                Err(BrainPathError::NotAbsolute),
                "{bad}"
            );
        }
    }

    #[test]
    fn absolute_paths_are_accepted() {
        for ok in [
            "/Volumes/Node/JavisOS/brains/EMBA",
            "/",
            "C:\\Users\\a\\brain",
            "C:/brain",
            "d:\\x",
            "\\\\server\\share\\brain",
        ] {
            assert_eq!(validate_brain_path(ok), Ok(()), "{ok}");
        }
    }

    #[test]
    fn empty_long_control_and_padded_are_invalid() {
        assert_eq!(validate_brain_path(""), Err(BrainPathError::Invalid));
        assert_eq!(
            validate_brain_path(&format!("/{}", "a".repeat(500))),
            Err(BrainPathError::Invalid)
        );
        assert_eq!(
            validate_brain_path(&format!("/{}", "a".repeat(499))),
            Ok(())
        );
        assert_eq!(validate_brain_path("/a\nb"), Err(BrainPathError::Invalid));
        assert_eq!(validate_brain_path("/a\0b"), Err(BrainPathError::Invalid));
        assert_eq!(validate_brain_path(" /a"), Err(BrainPathError::Invalid));
        assert_eq!(validate_brain_path("/a "), Err(BrainPathError::Invalid));
    }

    #[test]
    fn normalize_table() {
        let t = [
            ("/Volumes/Node/brains/EMBA", "/Volumes/Node/brains/EMBA"),
            ("/Volumes/Node/brains/EMBA/", "/Volumes/Node/brains/EMBA"),
            ("/Volumes/Node/brains/EMBA//", "/Volumes/Node/brains/EMBA"),
            ("/", "/"),
            ("C:\\Users\\A\\Brain\\", "c:/users/a/brain"),
            ("c:/users/a/brain", "c:/users/a/brain"),
            ("C:\\", "c:/"),
            ("\\\\Server\\Share\\Brain\\", "//server/share/brain"),
            // Unix: phan biet hoa thuong
            ("/Brains/EMBA", "/Brains/EMBA"),
        ];
        for (i, o) in t {
            assert_eq!(normalize_brain_path(i), o, "{i}");
        }
    }

    #[test]
    fn compare_matches_through_normalisation_but_unix_case_matters() {
        assert_eq!(compare_brain("/a/b", None, "/a/b/"), BrainCheck::Match);
        assert_eq!(
            compare_brain("C:\\Brains\\X", None, "c:/brains/x/"),
            BrainCheck::Match
        );
        assert!(matches!(
            compare_brain("/a/B", None, "/a/b"),
            BrainCheck::Mismatch { .. }
        ));
    }

    #[test]
    fn default_brain_fallback_is_a_mismatch_with_both_paths() {
        match compare_brain("/brains/EMBA", None, "/brains/default") {
            BrainCheck::Mismatch { selected, reported } => {
                assert_eq!(selected, "/brains/EMBA");
                assert_eq!(reported, "/brains/default");
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn symlink_brain_matches_after_first_confirmation_via_server_path() {
        assert!(matches!(
            compare_brain("/link/EMBA", None, "/real/EMBA"),
            BrainCheck::Mismatch { .. }
        ));
        assert_eq!(
            compare_brain("/link/EMBA", Some("/real/EMBA/"), "/real/EMBA"),
            BrainCheck::MatchServerPath
        );
        assert!(matches!(
            compare_brain("/link/EMBA", Some("/real/EMBA"), "/other"),
            BrainCheck::Mismatch { .. }
        ));
    }
}
