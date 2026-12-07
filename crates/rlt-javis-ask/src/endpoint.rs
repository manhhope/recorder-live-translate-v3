//! Danh sach trang cac duong duoc goi (AC-104.6, AC-113.12) va dung form gui di (AC-104.1).
//! Khong co cach dung mot duong tuy y: moi lan gui di qua `Endpoint`.

use crate::session::is_session_id_hex;

/// Bon duong duoc phep (cong `/sessions/{id}` va `/sessions/search` de ghep phien, D5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Endpoint {
    ChatStream,
    Health,
    Version,
    Sessions,
    /// `id` phai la hex 32 ky tu.
    Session(String),
    /// Chi dung cho buoc ghep du phong (D5 diem 5).
    SessionsSearch,
}

impl Endpoint {
    /// Duong (khong gom query). `None` neu `Session` mang id khong hop le.
    pub fn path(&self) -> Option<String> {
        Some(match self {
            Endpoint::ChatStream => "/chat/stream".into(),
            Endpoint::Health => "/health".into(),
            Endpoint::Version => "/version".into(),
            Endpoint::Sessions => "/sessions".into(),
            Endpoint::Session(id) if is_session_id_hex(id) => format!("/sessions/{id}"),
            Endpoint::Session(_) => return None,
            Endpoint::SessionsSearch => "/sessions/search".into(),
        })
    }

    pub fn is_post(&self) -> bool {
        matches!(self, Endpoint::ChatStream)
    }
}

/// Kiem mot duong chu (da dung xong) co nam trong danh sach trang khong. Dung lam chot cuoi truoc khi gui.
pub fn path_allowed(path: &str) -> bool {
    match path {
        "/chat/stream" | "/health" | "/version" | "/sessions" | "/sessions/search" => true,
        p => p.strip_prefix("/sessions/").is_some_and(is_session_id_hex),
    }
}

fn pct(out: &mut String, s: &str) {
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
}

/// Mot the dang `application/x-www-form-urlencoded` (Javis nhan form, spike muc 1).
/// `message`, `brain`, `session` luon co; `agent`, `project` chi khi nguoi dung dien (AC-104.1, AC-106.4).
/// `host` KHONG bao gio dat (S-T8 chua lam). `brain` gui DUNG chuoi da luu (AC-102.3).
pub fn chat_form(
    message: &str,
    brain: &str,
    session_wire: &str,
    agent: Option<&str>,
    project: Option<&str>,
) -> String {
    let mut out = String::new();
    let mut add = |k: &str, v: &str| {
        if !out.is_empty() {
            out.push('&');
        }
        out.push_str(k);
        out.push('=');
        pct(&mut out, v);
    };
    add("message", message);
    add("brain", brain);
    add("session", session_wire);
    if let Some(a) = agent.map(str::trim).filter(|s| !s.is_empty()) {
        add("agent", a);
    }
    if let Some(p) = project.map(str::trim).filter(|s| !s.is_empty()) {
        add("project", p);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode(body: &str) -> Vec<(String, String)> {
        url::form_urlencoded::parse(body.as_bytes())
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect()
    }

    #[test]
    fn only_four_families_of_paths() {
        assert_eq!(Endpoint::ChatStream.path().unwrap(), "/chat/stream");
        assert_eq!(Endpoint::Health.path().unwrap(), "/health");
        assert_eq!(Endpoint::Version.path().unwrap(), "/version");
        assert_eq!(Endpoint::Sessions.path().unwrap(), "/sessions");
        let id = "0123456789abcdef0123456789abcdef";
        assert_eq!(
            Endpoint::Session(id.into()).path().unwrap(),
            format!("/sessions/{id}")
        );
        assert!(Endpoint::Session("../../files".into()).path().is_none());
        assert!(Endpoint::Session("ABCDEF".into()).path().is_none());
        assert!(Endpoint::ChatStream.is_post() && !Endpoint::Health.is_post());
    }

    #[test]
    fn whitelist_rejects_everything_else() {
        for ok in [
            "/chat/stream",
            "/health",
            "/version",
            "/sessions",
            "/sessions/search",
            "/sessions/0123456789abcdef0123456789abcdef",
        ] {
            assert!(path_allowed(ok), "{ok}");
        }
        for bad in [
            "/files/raw",
            "/brains",
            "/projects",
            "/chat/jobs",
            "/sessions/",
            "/sessions/x",
            "/sessions/0123456789abcdef0123456789abcdef/delete",
            "/sessions/0123456789abcdef0123456789abcdef/rename",
            "/health/",
            "//chat/stream",
            "/chat/stream?x=1",
            "",
        ] {
            assert!(!path_allowed(bad), "{bad}");
        }
    }

    #[test]
    fn form_sends_required_fields_exactly_and_omits_empty_optionals() {
        let body = chat_form(
            "hi & bye = ok",
            "/Users/a b/brain/",
            "rlt-abcd1234",
            None,
            Some("  "),
        );
        let f = decode(&body);
        assert_eq!(
            f,
            vec![
                ("message".into(), "hi & bye = ok".into()),
                ("brain".into(), "/Users/a b/brain/".into()),
                ("session".into(), "rlt-abcd1234".into()),
            ]
        );
        assert!(!body.contains("host"));
    }

    #[test]
    fn form_sends_agent_and_project_only_when_filled() {
        let f = decode(&chat_form(
            "q",
            "/b",
            "rlt-abcd1234",
            Some("developer"),
            Some("proj"),
        ));
        assert!(f.contains(&("agent".into(), "developer".into())));
        assert!(f.contains(&("project".into(), "proj".into())));
    }

    #[test]
    fn form_roundtrips_unicode_newlines_and_percent() {
        let msg = "Xin chào\n100% đúng \u{1F600} </transcript>";
        let f = decode(&chat_form(msg, "/b", "rlt-abcd1234", None, None));
        assert_eq!(f[0].1, msg);
    }
}
