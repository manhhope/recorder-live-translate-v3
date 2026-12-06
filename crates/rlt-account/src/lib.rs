//! Khach hang tai khoan Google (US-B18..B23, ADR-26 muc 4, 5, 8).
//!
//! Bat bien:
//! - Dang nhap qua TRINH DUYET HE THONG + loopback `127.0.0.1` + PKCE S256 + `state` + `nonce`. Khong WebView nhung.
//! - Pham vi chi `openid email`. Khong `access_type=offline`. ID token chi song trong bo nho de gui may chu.
//! - KHONG goi diem thu hoi (revoke) cua Google khi dang xuat hay xoa tai khoan (AC-B20.3, AC-B23.5).
//! - Ma phien chi nam trong `rlt-secrets` (`SecretKind::SessionToken`); khong bao gio tra ra giao dien.
//! - Khong co khoa Soniox, khong goi Soniox o day.

mod client;
mod oauth;

pub use client::{AccountClient, ClientConfig, LoginFlow, LoginOutcome, Opener, PendingLogin, SignOutResult};
pub use oauth::pkce_challenge;

/// Trang thai tai khoan phia app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountState {
    SignedOut,
    /// Co ma phien nhung chua xac nhan duoc voi may chu (mat mang).
    SignedInUnverified,
    SignedIn,
    /// Phien het han hoac bi thu hoi: can dang nhap lai (`auth.reauth.required`).
    ReauthRequired,
}

impl AccountState {
    pub fn as_str(self) -> &'static str {
        match self {
            AccountState::SignedOut => "signed_out",
            AccountState::SignedInUnverified => "signed_in_unverified",
            AccountState::SignedIn => "signed_in",
            AccountState::ReauthRequired => "reauth_required",
        }
    }
}

/// Loi trong luong tai khoan; `code()` la ma on dinh cho giao dien (khong chua bi mat).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccountError {
    /// Khong co mang khi bat dau (AC-B22.1).
    Offline,
    /// Qua 5 phut khong xong (AC-B18.3).
    Timeout,
    Cancelled,
    /// Nguoi dung tu choi o Google.
    Denied,
    /// Google doi `client_secret` khi doi code (client Desktop). Ta khong co bi mat: dung va bao chu du an.
    ClientSecretRequired,
    BrowserFailed,
    /// Google bao email chua xac minh (AC-B18.x, `auth.google.emailUnverified`).
    EmailUnverified,
    /// Google chap nhan nhung dich vu cua ta khong tra loi sau cac lan thu lai (AC-B22.3).
    ServiceDown,
    /// Phien khong con hieu luc.
    ReauthRequired,
    /// Xoa tai khoan nhung dang nhap lai bang tai khoan khac (AC-B23.x).
    WrongAccount,
    Locked,
    /// Chua dang nhap ma goi ham can phien.
    NotSignedIn,
    /// Loi may chu khac, mang ma on dinh cua may chu.
    Server { status: u16, code: String },
    Secret,
    /// Thieu cau hinh OAuth (V-6) hoac loi he thong cuc bo.
    Config,
}

impl AccountError {
    pub fn code(&self) -> String {
        match self {
            AccountError::Offline => "offline".into(),
            AccountError::Timeout => "timeout".into(),
            AccountError::Cancelled => "cancelled".into(),
            AccountError::Denied => "denied".into(),
            AccountError::ClientSecretRequired => "client_secret_required".into(),
            AccountError::BrowserFailed => "browser_failed".into(),
            AccountError::EmailUnverified => "email_unverified".into(),
            AccountError::ServiceDown => "service_down".into(),
            AccountError::ReauthRequired => "reauth_required".into(),
            AccountError::WrongAccount => "wrong_account".into(),
            AccountError::Locked => "account_locked".into(),
            AccountError::NotSignedIn => "not_signed_in".into(),
            AccountError::Server { code, .. } => format!("server_{code}"),
            AccountError::Secret => "secret".into(),
            AccountError::Config => "config".into(),
        }
    }
}

impl std::fmt::Display for AccountError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.code())
    }
}

impl std::error::Error for AccountError {}
