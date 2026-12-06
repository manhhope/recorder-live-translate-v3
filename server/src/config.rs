//! Cau hinh may chu. `blocked_v1` BAT mac dinh (ADR-26 muc 12, dieu kien Soniox V-1).

use std::env;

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

impl Config {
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
