//! Cau hinh may chu. `blocked_v1` BAT mac dinh (ADR-26 muc 12, dieu kien Soniox V-1).

use std::env;

/// Bi mat chi nam trong bo nho may chu: `Debug` khong bao gio in gia tri, khong co `Display`.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    pub fn new(v: impl Into<String>) -> Option<Secret> {
        let v: String = v.into();
        let v = v.trim().to_string();
        if v.is_empty() {
            None
        } else {
            Some(Secret(v))
        }
    }
    /// Chi dung de gui cho Google va de che trong thong bao loi.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(***)")
    }
}

/// Noi cap lease. Chi `Simulated` duoc cai dat: khong co ma goi nha cung cap that.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeaseBackend {
    Simulated,
    /// Duong that. Bi chan boi `blocked_v1`; khi tat co van chua cai dat (tra 501).
    Real,
}

#[derive(Clone, Debug)]
pub struct Config {
    /// Chan moi duong cap lease that. MAC DINH BAT.
    pub blocked_v1: bool,
    pub lease_backend: LeaseBackend,
    /// Muoi cho HMAC token phien va ban bam so cai (bi mat cua may chu).
    pub pepper: Vec<u8>,
    /// OAuth client ID. Mac dinh `GOOGLE_DESKTOP_CLIENT_ID`; rong thi may chu tu choi bat dau dang nhap.
    pub google_client_id: String,
    /// Bi mat OAuth cua client Desktop. CHI nam o may chu (`RLT_GOOGLE_CLIENT_SECRET` hoac `RLT_GOOGLE_CLIENT_SECRET_FILE`),
    /// app khong bao gio giu. Thieu thi duong dang nhap Google bi tu choi (503 `idp_not_configured`).
    pub google_client_secret: Option<Secret>,
    /// Diem doi `code` cua Google. Mac dinh `GOOGLE_TOKEN_URL`; KHONG doc tu bien moi truong (de khong ai chuyen
    /// huong bi mat sang may khac). Chi kiem thu dat lai duoc, va chi voi dia chi loopback.
    pub google_token_url: String,
    /// Chi hieu luc o ban debug; ban release bo qua (khong the doi huong dang nhap).
    pub fake_provider: bool,
    pub fake_secret: Vec<u8>,
    pub terms_version: String,
    pub trial_seconds: i64,
    pub max_devices: i64,
    pub session_ttl: i64,
    pub session_absolute_ttl: i64,
    pub nonce_ttl: i64,
    pub heartbeat_ttl: i64,
    pub lease_max_seconds: i64,
    pub stream_cap: i64,
    pub rate_per_hour: i64,
    pub rate_global_per_min: i64,
    pub bind: String,
}

/// OAuth client ID loai Desktop (V-6). Khong bi mat: nam trong URL dang nhap ma nguoi dung thay.
/// DUY NHAT mot noi khai bao; may chu tra no cho app qua `/v1/auth/nonce`, app khong tu giu ban sao.
pub const GOOGLE_DESKTOP_CLIENT_ID: &str = "982827538530-8lisee646evfr7bee1j6m5jnt21avsn8.apps.googleusercontent.com";

/// Diem doi authorization code lay token cua Google.
pub const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";

/// Bo khoa cong khai Google dung de kiem chu ky RS256 cua ID token (JWKS).
pub const GOOGLE_JWKS_URL: &str = "https://www.googleapis.com/oauth2/v3/certs";

pub const GOOGLE_ISSUERS: [&str; 2] = ["https://accounts.google.com", "accounts.google.com"];

impl Default for Config {
    fn default() -> Self {
        Config {
            blocked_v1: true,
            lease_backend: LeaseBackend::Simulated,
            pepper: b"dev-pepper-chi-dung-khi-kiem-thu".to_vec(),
            google_client_id: GOOGLE_DESKTOP_CLIENT_ID.into(),
            google_client_secret: None,
            google_token_url: GOOGLE_TOKEN_URL.into(),
            fake_provider: false,
            fake_secret: b"dev-fake-idp-secret".to_vec(),
            terms_version: "2026-12".into(),
            trial_seconds: 3600,
            max_devices: 5,
            session_ttl: 30 * 86_400,
            session_absolute_ttl: 90 * 86_400,
            nonce_ttl: 300,
            heartbeat_ttl: 180,
            lease_max_seconds: 3600,
            stream_cap: 10,
            rate_per_hour: 6,
            rate_global_per_min: 100,
            bind: "127.0.0.1:8787".into(),
        }
    }
}

fn flag(name: &str, default: bool) -> bool {
    match env::var(name) {
        Ok(v) => !matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "false" | "no" | "off"),
        Err(_) => default,
    }
}

/// Bi mat Google: `RLT_GOOGLE_CLIENT_SECRET` truoc, roi `RLT_GOOGLE_CLIENT_SECRET_FILE` (duong dan file).
/// Khong dat gi: `Ok(None)` (may chu van chay, chi duong dang nhap Google bi tu choi). Dat file ma doc khong duoc,
/// rong, hoac (unix) nhom/nguoi khac doc duoc: loi cau hinh. Thong bao loi KHONG chua gia tri bi mat.
fn read_google_secret() -> Result<Option<Secret>, String> {
    if let Some(s) = env::var("RLT_GOOGLE_CLIENT_SECRET").ok().and_then(Secret::new) {
        return Ok(Some(s));
    }
    let Some(path) = env::var("RLT_GOOGLE_CLIENT_SECRET_FILE").ok().filter(|p| !p.trim().is_empty()) else {
        return Ok(None);
    };
    read_secret_file(std::path::Path::new(path.trim())).map(Some)
}

pub fn read_secret_file(path: &std::path::Path) -> Result<Secret, String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(path)
            .map_err(|_| "RLT_GOOGLE_CLIENT_SECRET_FILE: khong doc duoc file".to_string())?
            .permissions()
            .mode();
        if mode & 0o077 != 0 {
            return Err("RLT_GOOGLE_CLIENT_SECRET_FILE: quyen file qua rong, hay chmod 600".into());
        }
    }
    let raw = std::fs::read_to_string(path).map_err(|_| "RLT_GOOGLE_CLIENT_SECRET_FILE: khong doc duoc file".to_string())?;
    Secret::new(raw).ok_or_else(|| "RLT_GOOGLE_CLIENT_SECRET_FILE: file rong".to_string())
}

impl Config {
    /// Co the dang nhap Google that khong (can bi mat). Nha cung cap gia (ban debug) khong can.
    pub fn google_login_ready(&self) -> bool {
        self.fake_idp_active() || self.google_client_secret.is_some()
    }

    /// Doc tu bien moi truong. Ban release bat buoc co `RLT_ACCOUNT_PEPPER`.
    pub fn from_env() -> Result<Config, String> {
        let mut c = Config {
            blocked_v1: flag("RLT_ACCOUNT_BLOCKED_V1", true),
            lease_backend: match env::var("RLT_ACCOUNT_LEASE_BACKEND").as_deref() {
                Ok("real") => LeaseBackend::Real,
                _ => LeaseBackend::Simulated,
            },
            ..Config::default()
        };
        match env::var("RLT_ACCOUNT_PEPPER") {
            Ok(p) if p.len() >= 16 => c.pepper = p.into_bytes(),
            _ if cfg!(debug_assertions) => {}
            _ => return Err("RLT_ACCOUNT_PEPPER (>= 16 ky tu) la bat buoc o ban release".into()),
        }
        if let Ok(id) = env::var("RLT_GOOGLE_CLIENT_ID") {
            c.google_client_id = id;
        }
        c.google_client_secret = read_google_secret()?;
        c.fake_provider = flag("RLT_ACCOUNT_FAKE_IDP", false) && cfg!(debug_assertions);
        if c.fake_provider && c.google_client_id.is_empty() {
            c.google_client_id = "fake-client-id.apps.invalid".into();
        }
        if let Ok(b) = env::var("RLT_ACCOUNT_BIND") {
            c.bind = b;
        }
        Ok(c)
    }

    /// Nha cung cap gia chi duoc bat khi la ban debug VA da bat co.
    pub fn fake_idp_active(&self) -> bool {
        cfg!(debug_assertions) && self.fake_provider
    }
}
