//! Anh xa ket qua mang/HTTP/luong sang ma loi cua app (ADR-25 D7, F-3) va lam sach chuoi tu may chu.
//! Ma loi la khoa i18n (`ask.jv.*`), khong phai cau chu; noi dung may chu khong bao gio di vao ma loi.

use crate::token::scrub;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AskErrorCode {
    Unauthorized,
    Forbidden,
    RateLimited,
    AgentNotFound,
    Unreachable,
    ServerError,
    Timeout,
    ConnectionLost,
    WrongBrain,
    Cancelled,
    BadResponse,
    Redirected,
    NotConfigured,
    ConsentRequired,
    Busy,
    TurnLimit,
}

impl AskErrorCode {
    /// Khop `AiError::code()` o crate `rlt-ai` cho cac ma da co; ma moi bat dau bang `javis_`.
    pub fn as_code(self) -> &'static str {
        match self {
            Self::Unauthorized => "provider_unauthorized",
            Self::Forbidden => "javis_forbidden",
            Self::RateLimited => "provider_rate_limited",
            Self::AgentNotFound => "javis_agent_not_found",
            Self::Unreachable | Self::Redirected => "provider_unreachable",
            Self::ServerError => "javis_server_error",
            Self::Timeout => "javis_timeout",
            Self::ConnectionLost => "javis_connection_lost",
            Self::WrongBrain => "javis_wrong_brain",
            Self::Cancelled => "provider_cancelled",
            Self::BadResponse => "provider_bad_response",
            Self::NotConfigured => "provider_not_configured",
            Self::ConsentRequired => "consent_required",
            Self::Busy => "javis_busy",
            Self::TurnLimit => "javis_turn_limit",
        }
    }
}

/// Ma HTTP cua `/chat/stream` (hoac cua mot GET) thanh ma loi. 3xx KHONG duoc theo (khach `redirect(none)`).
/// 400 khong thu lai va khong bao gio gui lai ma bo `agent` (F-3).
pub fn from_http_status(status: u16) -> AskErrorCode {
    match status {
        400 => AskErrorCode::AgentNotFound,
        401 => AskErrorCode::Unauthorized,
        403 => AskErrorCode::Forbidden,
        429 => AskErrorCode::RateLimited,
        300..=399 => AskErrorCode::Redirected,
        _ => AskErrorCode::Unreachable,
    }
}

/// Toi da ky tu cua mot chuoi may chu duoc phep hien ra ngoai (loi, tieu de).
pub const SERVER_TEXT_MAX_CHARS: usize = 200;

/// Chuoi tu may chu truoc khi hien: bo ky tu dieu khien, che chuoi giong token, cat 200 ky tu.
pub fn scrub_server_text(text: &str, known_token: Option<&str>) -> String {
    let flat: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let masked = scrub(flat.trim(), known_token);
    let mut out: String = masked.chars().take(SERVER_TEXT_MAX_CHARS).collect();
    if masked.chars().count() > SERVER_TEXT_MAX_CHARS {
        out.push('\u{2026}');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn http_mapping_table() {
        let t = [
            (400, "javis_agent_not_found"),
            (401, "provider_unauthorized"),
            (403, "javis_forbidden"),
            (429, "provider_rate_limited"),
            (301, "provider_unreachable"),
            (302, "provider_unreachable"),
            (307, "provider_unreachable"),
            (500, "provider_unreachable"),
            (502, "provider_unreachable"),
            (503, "provider_unreachable"),
            (404, "provider_unreachable"),
        ];
        for (s, c) in t {
            assert_eq!(from_http_status(s).as_code(), c, "{s}");
        }
    }

    #[test]
    fn codes_are_unique_except_the_documented_pairs() {
        let all = [
            AskErrorCode::Unauthorized,
            AskErrorCode::Forbidden,
            AskErrorCode::RateLimited,
            AskErrorCode::AgentNotFound,
            AskErrorCode::Unreachable,
            AskErrorCode::ServerError,
            AskErrorCode::Timeout,
            AskErrorCode::ConnectionLost,
            AskErrorCode::WrongBrain,
            AskErrorCode::Cancelled,
            AskErrorCode::BadResponse,
            AskErrorCode::NotConfigured,
            AskErrorCode::ConsentRequired,
            AskErrorCode::Busy,
            AskErrorCode::TurnLimit,
        ];
        let set: std::collections::HashSet<_> = all.iter().map(|c| c.as_code()).collect();
        assert_eq!(set.len(), all.len());
    }

    #[test]
    fn scrub_strips_controls_masks_tokens_and_caps_length() {
        let s = scrub_server_text("loi\n\u{1b}[31m jvs_SECRETSECRET12345 \u{7}", None);
        assert!(!s.contains("SECRET"), "{s}");
        assert!(!s.chars().any(char::is_control));
        let long = scrub_server_text(&"x".repeat(500), None);
        assert_eq!(long.chars().count(), SERVER_TEXT_MAX_CHARS + 1);
        assert!(long.ends_with('\u{2026}'));
        assert_eq!(
            scrub_server_text(&"y".repeat(200), None).chars().count(),
            200
        );
    }

    #[test]
    fn scrub_masks_known_token_value() {
        assert!(
            !scrub_server_text("echo TOKENVALUE99", Some("TOKENVALUE99")).contains("TOKENVALUE99")
        );
    }
}
