//! Lenh `open_external`: mo mot lien ket Soniox (bang gia, console) hoac mot trang tai lieu `.md` cua repo phat hanh
//! (Thoa thuan cap phep, Chinh sach quyen rieng tu o man Gioi thieu) bang trinh duyet mac dinh.
//!
//! Chinh sach rat hep: chi `https`, host dung `soniox.com` hoac duoi `.soniox.com`, hoac host `github.com` voi duong dan
//! `/manhhope/recorder-live-translate-releases/blob/main/<ten>.md` (khong `..`, khong `%`, khong `?`/`#`); khong userinfo
//! (`user@`), khong dau gach nguoc, khong ky tu dieu khien/khoang trang, cong (neu co) chi 443. Moi URL khac tra ma
//! `url_not_allowed`.
//! Viec mo that su di qua `rlt_platform::opener::open_uri` (khong qua shell).

/// Tien to duong dan duoc phep tren `github.com`: chi cac tep `.md` o goc nhanh main cua repo phat hanh cong khai.
const DOC_PATH_PREFIX: &str = "/manhhope/recorder-live-translate-releases/blob/main/";

/// `path` (kem `/` dau, phan sau authority) la mot tep `.md` hop le trong repo phat hanh.
fn is_release_doc_path(path: &str) -> bool {
    path.strip_prefix(DOC_PATH_PREFIX).is_some_and(|name| {
        name.len() > 3
            && name.ends_with(".md")
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
            && !name.contains("..")
    })
}

/// Host cua mot URL da qua kiem tra (chu thuong), hoac None neu URL khong duoc phep.
pub fn allowed_host(url: &str) -> Option<String> {
    if url.is_empty()
        || url.len() > 2048
        || url
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || c == '\\')
    {
        return None;
    }
    // Luoc do khong phan biet hoa thuong; chi https.
    let rest = url
        .get(..8)
        .filter(|p| p.eq_ignore_ascii_case("https://"))?;
    let rest = &url[rest.len()..];
    let authority = rest.split(['/', '?', '#']).next()?;
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    let (host, port) = match authority.split_once(':') {
        Some((h, p)) => (h, Some(p)),
        None => (authority, None),
    };
    if port.is_some_and(|p| p != "443") {
        return None;
    }
    let host = host.to_ascii_lowercase();
    let label_ok = |l: &str| {
        !l.is_empty()
            && !l.starts_with('-')
            && !l.ends_with('-')
            && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    };
    let shape_ok = host.split('.').all(label_ok);
    let soniox = host == "soniox.com" || host.ends_with(".soniox.com");
    let doc = host == "github.com" && is_release_doc_path(&rest[authority.len()..]);
    (shape_ok && (soniox || doc)).then_some(host)
}

/// Mo lien ket Soniox trong trinh duyet. `async` de khong chan luong giao dien khi goi tien trinh `open`.
#[tauri::command]
pub async fn open_external(url: String) -> Result<(), String> {
    if allowed_host(&url).is_none() {
        return Err("url_not_allowed".into());
    }
    if rlt_platform::opener::open_uri(&url) {
        Ok(())
    } else {
        Err("open_failed".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_soniox_hosts_over_https() {
        for (u, h) in [
            ("https://soniox.com", "soniox.com"),
            ("https://soniox.com/pricing", "soniox.com"),
            ("https://console.soniox.com", "console.soniox.com"),
            (
                "https://console.soniox.com/org/keys?x=1#a",
                "console.soniox.com",
            ),
            ("HTTPS://Soniox.COM/pricing", "soniox.com"),
            ("https://docs.soniox.com:443/x", "docs.soniox.com"),
            ("https://a.b.soniox.com?q=1", "a.b.soniox.com"),
        ] {
            assert_eq!(allowed_host(u).as_deref(), Some(h), "{u}");
        }
    }

    #[test]
    fn rejects_lookalikes_schemes_and_tricks() {
        for bad in [
            "https://soniox.com.evil.com/",
            "https://evilsoniox.com/",
            "https://notsoniox.com",
            "https://soniox.com@evil.com/",
            "https://evil.com@soniox.com/",
            "https://user:pw@soniox.com/",
            "https://evil.com/?https://soniox.com",
            "https://evil.com#@soniox.com",
            "https://soniox.com\\@evil.com/",
            "https://soniox.com:8443/",
            "https://soniox.com:/",
            "https://.soniox.com/",
            "https://soniox.com./",
            "https://sub..soniox.com/",
            "https://so%6Eiox.com/",
            "http://soniox.com/",
            "ftp://soniox.com/",
            "file:///etc/passwd",
            "file://soniox.com/x",
            "javascript:alert(1)",
            "//soniox.com",
            "soniox.com",
            "https://",
            "https:///soniox.com",
            "",
            "https://soniox.com/a b",
            "https://soniox.com/\n",
            "https://soniox.com/\u{0}",
        ] {
            assert!(allowed_host(bad).is_none(), "phai chan: {bad:?}");
        }
    }

    #[test]
    fn accepts_only_release_repo_md_pages_on_github() {
        for u in [
            "https://github.com/manhhope/recorder-live-translate-releases/blob/main/EULA.md",
            "https://github.com/manhhope/recorder-live-translate-releases/blob/main/PRIVACY.md",
            "HTTPS://GitHub.com:443/manhhope/recorder-live-translate-releases/blob/main/EULA.md",
        ] {
            assert_eq!(allowed_host(u).as_deref(), Some("github.com"), "{u}");
        }
        for bad in [
            "https://github.com/",
            "https://github.com/manhhope/recorder-live-translate-releases",
            "https://github.com/manhhope/recorder-live-translate-releases/blob/main/",
            "https://github.com/manhhope/recorder-live-translate-releases/blob/main/.md",
            "https://github.com/manhhope/recorder-live-translate-releases/blob/main/EULA.txt",
            "https://github.com/manhhope/recorder-live-translate-releases/blob/main/a/b.md",
            "https://github.com/manhhope/recorder-live-translate-releases/blob/main/..md",
            "https://github.com/manhhope/recorder-live-translate-releases/blob/main/EULA.md?x=1",
            "https://github.com/manhhope/recorder-live-translate-releases/blob/main/EULA.md#a",
            "https://github.com/manhhope/recorder-live-translate-releases/blob/main/%2e%2e.md",
            "https://github.com/manhhope/recorder-live-translate-releases/releases/latest",
            "https://github.com/manhhope/recorder-live-translate-v3/blob/main/README.md",
            "https://github.com/other/recorder-live-translate-releases/blob/main/EULA.md",
            "https://gist.github.com/manhhope/recorder-live-translate-releases/blob/main/EULA.md",
            "https://github.com.evil.com/manhhope/recorder-live-translate-releases/blob/main/EULA.md",
            "http://github.com/manhhope/recorder-live-translate-releases/blob/main/EULA.md",
        ] {
            assert!(allowed_host(bad).is_none(), "phai chan: {bad:?}");
        }
    }

    #[test]
    fn rejects_overlong_url() {
        let long = format!("https://soniox.com/{}", "a".repeat(3000));
        assert!(allowed_host(&long).is_none());
    }
}
