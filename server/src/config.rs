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

#[derive(Clone)]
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
    /// OAuth client ID Drive (client RIENG, khac client dang nhap). Mac dinh RONG: khong tu tao client trong ma.
    /// Dat bang `RLT_DRIVE_OAUTH_CLIENT_ID`. Rong thi `/v1/drive/*` tra 503 `drive_not_configured`.
    pub drive_client_id: String,
    /// Bi mat cua client Drive. CHI o may chu (`RLT_DRIVE_OAUTH_CLIENT_SECRET` hoac `RLT_DRIVE_OAUTH_CLIENT_SECRET_FILE`),
    /// ngoai repo; app khong bao gio giu.
    pub drive_client_secret: Option<Secret>,
    /// Gioi han `POST /v1/drive/exchange` trong 60 giay: theo IP va toan he thong.
    pub drive_exchange_per_ip_per_min: i64,
    pub drive_exchange_global_per_min: i64,
    /// Gioi han `POST /v1/drive/refresh` trong 60 giay: theo IP va toan he thong.
    pub drive_refresh_per_ip_per_min: i64,
    pub drive_refresh_global_per_min: i64,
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
    /// So nonce toi da mot dia chi IP duoc cap trong 60 giay (`POST /v1/auth/nonce`).
    pub nonce_per_ip_per_min: i64,
    /// So nonce toi da toan he thong duoc cap trong 60 giay.
    pub nonce_global_per_min: i64,
    /// Han muc ngay/thang moi tai khoan (giay, UTC) va nguong canh bao (spec chong quen tat phien, US-QT07/08/10).
    /// Day la GIA TRI MAC DINH: bang `cap_config` (doi nong, <= 60 giay) va `cap_override` (theo tai khoan) ghi de len no.
    pub cap_day_seconds: i64,
    pub cap_month_seconds: i64,
    pub cap_warn_ratio: f64,
    /// So lan cap khoa gia han (`renew`, ke ca noi lai phien) toi da moi gio moi tai khoan (ADR muc 19.2, 20 den 30).
    pub renew_per_hour: i64,
    /// So yeu cau API lease (lease, heartbeat, renew, end) toi da trong 60 giay: theo tai khoan va toan he thong.
    pub lease_api_per_min: i64,
    pub lease_api_global_per_min: i64,
    /// CHE DO TEST NOI BO. File danh sach email (mot dong mot email, chu thuong) NGOAI repo, bien `RLT_INTERNAL_ALLOWLIST_FILE`.
    /// Chi co tac dung khi backend `real` va `blocked_v1` bat: tai khoan `email_verified` nam trong file moi duoc cap lease
    /// va khoa Soniox tam that. Thieu/rong/khong doc duoc = chan tat ca. Doc lai o MOI lan hoi (xem `internal.rs`).
    pub internal_allowlist_file: Option<std::path::PathBuf>,
    /// Thu muc tep co khan cap (`pause.m1`, `pause.m2`, `blocked_v1.force`), bien `RLT_FLAG_DIR`. `None` = khong dung tep co.
    pub flag_dir: Option<std::path::PathBuf>,
    /// Han muc RIENG cho tai khoan noi bo (giay/ngay, giay/thang). `None` = dung han muc thuong. Van la han muc lop 3:
    /// thu tu uu tien cho tai khoan noi bo la ghi de theo tai khoan, roi hai bien nay, roi cau hinh nong, roi mac dinh.
    pub internal_cap_day_seconds: Option<i64>,
    pub internal_cap_month_seconds: Option<i64>,
    /// Khoa Soniox GOC cua chu (`RLT_SONIOX_API_KEY` hoac `RLT_SONIOX_API_KEY_FILE`). Chi nam trong bo nho may chu, khong
    /// bao gio gui cho app (app chi nhan khoa tam). Thieu thi che do noi bo tra 503 `internal_key_not_configured`.
    pub soniox_api_key: Option<Secret>,
    /// Cong tac cap khoa Soniox that (`RLT_SONIOX_ISSUE_ENABLED`). MAC DINH TAT: tat thi moi route lease (xin, nhip tim, gia han)
    /// cua che do noi bo tra 403 `soniox_issue_disabled`, khong goi Soniox. Chi cac gia tri 1/true/yes/on moi bat; gia tri la = tat.
    pub soniox_issue_enabled: bool,
    /// Tran cung so giay mot lease Soniox that (`RLT_SONIOX_MAX_SESSION_SECONDS`, mac dinh 600, toi da 3600). Khong gia han som them.
    pub soniox_max_session_seconds: i64,
    /// Tran so lease Soniox that dong thoi (`RLT_SONIOX_MAX_CONCURRENT_LEASES`, mac dinh 2).
    pub soniox_max_concurrent: i64,
    pub bind: String,
    /// Tin header `CF-Connecting-IP` de lay IP khach that (Cloudflare Tunnel). Dat bang `RLT_TRUST_CF_CONNECTING_IP=1`,
    /// MAC DINH TAT. Chi co hieu luc khi ket noi toi tu loopback (cloudflared cung may); `X-Forwarded-For` KHONG bao gio duoc tin.
    pub trust_cf_connecting_ip: bool,
    /// Danh sach email duoc phep dang nhap (da chuan hoa). RONG = khong han che (mac dinh, giu hanh vi cu).
    /// Dat bang `RLT_ACCOUNT_ALLOWED_EMAILS_FILE` (moi dong mot email). Dung cho giai doan thu noi bo.
    pub allowed_emails: Vec<String>,
}

/// Mac dinh han muc ngay: 3 gio (AC-QT10.1).
pub const DEFAULT_CAP_DAY_SECONDS: i64 = 10_800;
/// Mac dinh han muc thang: 20 gio (AC-QT10.1).
pub const DEFAULT_CAP_MONTH_SECONDS: i64 = 72_000;
/// Mac dinh nguong canh bao: da dung 80% (AC-QT08.4).
pub const DEFAULT_CAP_WARN_RATIO: f64 = 0.8;

/// Han muc hop le: so nguyen khong am. Sai (am, chu, rong, so thuc) thi `None` de nguoi goi dung MAC DINH,
/// khong bao gio hieu la "khong gioi han" (AC-QT07.5, NF-QT9).
pub fn parse_cap_seconds(raw: &str) -> Option<i64> {
    raw.trim().parse::<i64>().ok().filter(|v| *v >= 0)
}

/// Ty le canh bao hop le: so thuc huu han trong (0, 1].
pub fn parse_cap_ratio(raw: &str) -> Option<f64> {
    raw.trim().parse::<f64>().ok().filter(|v| v.is_finite() && *v > 0.0 && *v <= 1.0)
}

/// `Debug` thu cong: pepper va `fake_secret` KHONG BAO GIO duoc in (chi in do dai de de chan doan).
/// Them truong moi vao `Config` thi them vao day; test `debug_cua_config_khong_lo_pepper_va_fake_secret` bat loi in nham.
impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Config")
            .field("blocked_v1", &self.blocked_v1)
            .field("lease_backend", &self.lease_backend)
            .field("pepper", &format_args!("***({} byte)", self.pepper.len()))
            .field("google_client_id", &self.google_client_id)
            .field("google_client_secret", &self.google_client_secret)
            .field("google_token_url", &self.google_token_url)
            .field("drive_client_id", &self.drive_client_id)
            .field("drive_client_secret", &self.drive_client_secret)
            .field("drive_exchange_per_ip_per_min", &self.drive_exchange_per_ip_per_min)
            .field("drive_exchange_global_per_min", &self.drive_exchange_global_per_min)
            .field("drive_refresh_per_ip_per_min", &self.drive_refresh_per_ip_per_min)
            .field("drive_refresh_global_per_min", &self.drive_refresh_global_per_min)
            .field("fake_provider", &self.fake_provider)
            .field("fake_secret", &format_args!("***({} byte)", self.fake_secret.len()))
            .field("terms_version", &self.terms_version)
            .field("trial_seconds", &self.trial_seconds)
            .field("max_devices", &self.max_devices)
            .field("session_ttl", &self.session_ttl)
            .field("session_absolute_ttl", &self.session_absolute_ttl)
            .field("nonce_ttl", &self.nonce_ttl)
            .field("heartbeat_ttl", &self.heartbeat_ttl)
            .field("lease_max_seconds", &self.lease_max_seconds)
            .field("stream_cap", &self.stream_cap)
            .field("rate_per_hour", &self.rate_per_hour)
            .field("rate_global_per_min", &self.rate_global_per_min)
            .field("nonce_per_ip_per_min", &self.nonce_per_ip_per_min)
            .field("nonce_global_per_min", &self.nonce_global_per_min)
            .field("cap_day_seconds", &self.cap_day_seconds)
            .field("cap_month_seconds", &self.cap_month_seconds)
            .field("cap_warn_ratio", &self.cap_warn_ratio)
            .field("renew_per_hour", &self.renew_per_hour)
            .field("lease_api_per_min", &self.lease_api_per_min)
            .field("lease_api_global_per_min", &self.lease_api_global_per_min)
            .field("internal_allowlist", &self.internal_allowlist_file.is_some())
            .field("flag_dir", &self.flag_dir.is_some())
            .field("internal_cap_day_seconds", &self.internal_cap_day_seconds)
            .field("internal_cap_month_seconds", &self.internal_cap_month_seconds)
            .field("soniox_api_key", &self.soniox_api_key)
            .field("soniox_issue_enabled", &self.soniox_issue_enabled)
            .field("soniox_max_session_seconds", &self.soniox_max_session_seconds)
            .field("soniox_max_concurrent", &self.soniox_max_concurrent)
            .field("bind", &self.bind)
            .field("trust_cf_connecting_ip", &self.trust_cf_connecting_ip)
            .field("allowed_emails", &format_args!("({} email)", self.allowed_emails.len()))
            .finish()
    }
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
            drive_client_id: String::new(),
            drive_client_secret: None,
            drive_exchange_per_ip_per_min: 10,
            drive_exchange_global_per_min: 60,
            drive_refresh_per_ip_per_min: 30,
            drive_refresh_global_per_min: 600,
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
            nonce_per_ip_per_min: 30,
            nonce_global_per_min: 300,
            cap_day_seconds: DEFAULT_CAP_DAY_SECONDS,
            cap_month_seconds: DEFAULT_CAP_MONTH_SECONDS,
            cap_warn_ratio: DEFAULT_CAP_WARN_RATIO,
            renew_per_hour: 30,
            lease_api_per_min: 30,
            lease_api_global_per_min: 600,
            internal_allowlist_file: None,
            flag_dir: None,
            internal_cap_day_seconds: None,
            internal_cap_month_seconds: None,
            soniox_api_key: None,
            soniox_issue_enabled: false,
            soniox_max_session_seconds: DEFAULT_SONIOX_MAX_SESSION_SECONDS,
            soniox_max_concurrent: DEFAULT_SONIOX_MAX_CONCURRENT,
            bind: "127.0.0.1:8787".into(),
            trust_cf_connecting_ip: false,
            allowed_emails: Vec::new(),
        }
    }
}

/// Tran mac dinh mot lease Soniox that (giay) va so lease Soniox that dong thoi.
pub const DEFAULT_SONIOX_MAX_SESSION_SECONDS: i64 = 600;
pub const DEFAULT_SONIOX_MAX_CONCURRENT: i64 = 2;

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
    read_secret_env("RLT_GOOGLE_CLIENT_SECRET", "RLT_GOOGLE_CLIENT_SECRET_FILE")
}

/// Cung co che cho client Drive: `RLT_DRIVE_OAUTH_CLIENT_SECRET` truoc, roi `RLT_DRIVE_OAUTH_CLIENT_SECRET_FILE`.
fn read_drive_secret() -> Result<Option<Secret>, String> {
    read_secret_env("RLT_DRIVE_OAUTH_CLIENT_SECRET", "RLT_DRIVE_OAUTH_CLIENT_SECRET_FILE")
}

/// Bien truoc, file sau. Thong bao loi chi mang TEN bien.
pub(crate) fn read_secret_env(var: &str, file_var: &str) -> Result<Option<Secret>, String> {
    if let Some(s) = env::var(var).ok().and_then(Secret::new) {
        return Ok(Some(s));
    }
    let Some(path) = env::var(file_var).ok().filter(|p| !p.trim().is_empty()) else {
        return Ok(None);
    };
    read_secret_file_named(std::path::Path::new(path.trim()), file_var).map(Some)
}

pub fn read_secret_file(path: &std::path::Path) -> Result<Secret, String> {
    read_secret_file_named(path, "RLT_GOOGLE_CLIENT_SECRET_FILE")
}

/// Doc mot file bi mat. `var` chi la TEN bien moi truong dung trong thong bao loi; thong bao khong bao gio chua
/// duong dan hay noi dung file. Unix: nhom/nguoi khac doc duoc la loi. Noi dung bi cat khoang trang va xuong dong hai dau.
fn read_secret_file_named(path: &std::path::Path, var: &str) -> Result<Secret, String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(path)
            .map_err(|_| format!("{var}: khong doc duoc file"))?
            .permissions()
            .mode();
        if mode & 0o077 != 0 {
            return Err(format!("{var}: quyen file qua rong, hay chmod 600"));
        }
    }
    let raw = std::fs::read_to_string(path).map_err(|_| format!("{var}: khong doc duoc file"))?;
    Secret::new(raw).ok_or_else(|| format!("{var}: file rong"))
}

/// Doc danh sach email cho phep: moi dong mot email, bo dong trong va dong bat dau bang `#`. Da chi dinh file ma
/// khong doc duoc hoac khong co email nao la LOI (khong bao gio lang le roi ve "ai cung duoc"). Thong bao loi
/// chi mang ten bien, khong mang duong dan hay email.
fn read_allowed_emails(path: &std::path::Path) -> Result<Vec<String>, String> {
    let var = "RLT_ACCOUNT_ALLOWED_EMAILS_FILE";
    let raw = std::fs::read_to_string(path).map_err(|_| format!("{var}: khong doc duoc file"))?;
    let list: Vec<String> = raw
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(crate::service::normalize_email)
        .collect();
    if list.is_empty() {
        return Err(format!("{var}: file khong co email nao"));
    }
    Ok(list)
}

/// Do dai toi thieu cua pepper (byte).
pub const PEPPER_MIN_LEN: usize = 16;

/// Pepper cua may chu. QUY TAC UU TIEN: dat CA HAI `RLT_ACCOUNT_PEPPER` va `RLT_ACCOUNT_PEPPER_FILE` (khong rong) la
/// LOI cau hinh (khong nguoi nao thang), khac voi bi mat Google (bien truoc, file sau). Chi dat `_FILE`: doc file;
/// file thieu, rong, quyen qua rong (unix) hoac ngan hon 16 la LOI o MOI ban build (da chi ro file thi khong bao gio
/// lang le roi ve pepper mac dinh). Chi dat bien: giu hanh vi cu (ban debug bo qua neu ngan, ban release bat buoc >= 16).
/// Khong dat gi: `Ok(None)` (debug) hoac loi (release). Thong bao loi KHONG chua gia tri pepper.
fn resolve_pepper(env_val: Option<String>, file_path: Option<String>, release: bool) -> Result<Option<Vec<u8>>, String> {
    let file_path = file_path.filter(|p| !p.trim().is_empty());
    // Duong chi-bien: cat khoang trang hai dau TRUOC khi do do dai (giong duong file), de 16 dau cach khong qua cua.
    let env_val = env_val.map(|p| p.trim().to_string()).filter(|p| !p.is_empty());
    match (env_val, file_path) {
        (Some(_), Some(_)) => Err("RLT_ACCOUNT_PEPPER va RLT_ACCOUNT_PEPPER_FILE khong duoc dat cung luc, hay bo mot trong hai".into()),
        (None, Some(path)) => {
            let s = read_secret_file_named(std::path::Path::new(path.trim()), "RLT_ACCOUNT_PEPPER_FILE")?;
            if s.expose().len() < PEPPER_MIN_LEN {
                return Err(format!("RLT_ACCOUNT_PEPPER_FILE: pepper phai >= {PEPPER_MIN_LEN} ky tu"));
            }
            Ok(Some(s.expose().as_bytes().to_vec()))
        }
        (Some(p), None) if p.len() >= PEPPER_MIN_LEN => Ok(Some(p.into_bytes())),
        _ if !release => Ok(None),
        _ => Err(format!("RLT_ACCOUNT_PEPPER hoac RLT_ACCOUNT_PEPPER_FILE (>= {PEPPER_MIN_LEN} ky tu) la bat buoc o ban release")),
    }
}

impl Config {
    /// Co the dang nhap Google that khong (can bi mat). Nha cung cap gia (ban debug) khong can.
    pub fn google_login_ready(&self) -> bool {
        self.fake_idp_active() || self.google_client_secret.is_some()
    }

    /// Co the doi code / lam moi token Drive khong: can client ID Drive RIENG (khac client dang nhap) va bi mat.
    pub fn drive_ready(&self) -> bool {
        let id = self.drive_client_id.trim();
        !id.is_empty() && id != self.google_client_id && self.drive_client_secret.is_some()
    }

    /// Doc tu bien moi truong. Ban release bat buoc co `RLT_ACCOUNT_PEPPER` hoac `RLT_ACCOUNT_PEPPER_FILE`.
    pub fn from_env() -> Result<Config, String> {
        let mut c = Config {
            blocked_v1: flag("RLT_ACCOUNT_BLOCKED_V1", true),
            lease_backend: match env::var("RLT_ACCOUNT_LEASE_BACKEND").as_deref() {
                Ok("real") => LeaseBackend::Real,
                _ => LeaseBackend::Simulated,
            },
            ..Config::default()
        };
        if let Some(p) = resolve_pepper(env::var("RLT_ACCOUNT_PEPPER").ok(), env::var("RLT_ACCOUNT_PEPPER_FILE").ok(), !cfg!(debug_assertions))? {
            c.pepper = p;
        }
        if let Ok(id) = env::var("RLT_GOOGLE_CLIENT_ID") {
            c.google_client_id = id;
        }
        c.google_client_secret = read_google_secret()?;
        if let Ok(id) = env::var("RLT_DRIVE_OAUTH_CLIENT_ID") {
            c.drive_client_id = id.trim().to_string();
        }
        c.drive_client_secret = read_drive_secret()?;
        c.fake_provider = flag("RLT_ACCOUNT_FAKE_IDP", false) && cfg!(debug_assertions);
        if c.fake_provider && c.google_client_id.is_empty() {
            c.google_client_id = "fake-client-id.apps.invalid".into();
        }
        c.trust_cf_connecting_ip = flag("RLT_TRUST_CF_CONNECTING_IP", false);
        if let Ok(b) = env::var("RLT_ACCOUNT_BIND") {
            c.bind = b;
        }
        // Han muc: bien thieu hoac sai thi giu mac dinh (khong bao gio "khong gioi han", AC-QT07.5).
        if let Some(v) = env::var("RLT_CAP_DAY_SECONDS").ok().and_then(|v| parse_cap_seconds(&v)) {
            c.cap_day_seconds = v;
        }
        if let Some(v) = env::var("RLT_CAP_MONTH_SECONDS").ok().and_then(|v| parse_cap_seconds(&v)) {
            c.cap_month_seconds = v;
        }
        if let Some(v) = env::var("RLT_CAP_WARN_RATIO").ok().and_then(|v| parse_cap_ratio(&v)) {
            c.cap_warn_ratio = v;
        }
        c.flag_dir = env::var("RLT_FLAG_DIR").ok().map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).map(Into::into);
        c.internal_allowlist_file = env::var("RLT_INTERNAL_ALLOWLIST_FILE").ok().map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).map(Into::into);
        c.internal_cap_day_seconds = env::var("RLT_INTERNAL_CAP_DAY_SECONDS").ok().and_then(|v| parse_cap_seconds(&v));
        c.internal_cap_month_seconds = env::var("RLT_INTERNAL_CAP_MONTH_SECONDS").ok().and_then(|v| parse_cap_seconds(&v));
        c.soniox_api_key = read_secret_env("RLT_SONIOX_API_KEY", "RLT_SONIOX_API_KEY_FILE")?;
        c.soniox_issue_enabled = env::var("RLT_SONIOX_ISSUE_ENABLED").is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on"));
        if let Some(v) = env::var("RLT_SONIOX_MAX_SESSION_SECONDS").ok().and_then(|v| v.trim().parse::<i64>().ok()).filter(|v| *v > 0) {
            c.soniox_max_session_seconds = v.min(3600);
        }
        if let Some(v) = env::var("RLT_SONIOX_MAX_CONCURRENT_LEASES").ok().and_then(|v| v.trim().parse::<i64>().ok()).filter(|v| *v > 0) {
            c.soniox_max_concurrent = v.min(10);
        }
        if let Some(path) = env::var("RLT_ACCOUNT_ALLOWED_EMAILS_FILE").ok().filter(|p| !p.trim().is_empty()) {
            c.allowed_emails = read_allowed_emails(std::path::Path::new(path.trim()))?;
        }
        Ok(c)
    }

    /// Che do test noi bo dang mo: backend that + `blocked_v1` van bat (khi `blocked_v1` tat thi duong that van la 501).
    pub fn internal_mode(&self) -> bool {
        self.lease_backend == LeaseBackend::Real && self.blocked_v1
    }

    /// Email co duoc dang nhap khong. Danh sach rong = ai cung duoc (hanh vi cu). So sanh sau khi chuan hoa.
    pub fn email_allowed(&self, email: &str) -> bool {
        self.allowed_emails.is_empty() || self.allowed_emails.contains(&crate::service::normalize_email(email))
    }

    /// Nha cung cap gia chi duoc bat khi la ban debug VA da bat co.
    pub fn fake_idp_active(&self) -> bool {
        cfg!(debug_assertions) && self.fake_provider
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::Mutex;

    /// Gia tri gia chi dung trong test; khong phai pepper that.
    const GOOD: &str = "test-pepper-0123456789-abcdef";

    /// Test dat bien moi truong chung mot tien trinh: chay noi tiep.
    static ENV_LOCK: Mutex<()> = Mutex::new(());

    /// File tam do test tu tao (chmod 600), tu xoa khi het pham vi.
    struct TmpFile(PathBuf);
    impl TmpFile {
        fn new(tag: &str, content: &str) -> TmpFile {
            let p = std::env::temp_dir().join(format!("rlt-pepper-test-{}-{tag}", std::process::id()));
            std::fs::write(&p, content).unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600)).unwrap();
            }
            TmpFile(p)
        }
        fn path(&self) -> String {
            self.0.to_string_lossy().into_owned()
        }
    }
    impl Drop for TmpFile {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    #[test]
    fn file_hop_le() {
        let f = TmpFile::new("ok", GOOD);
        assert_eq!(resolve_pepper(None, Some(f.path()), true).unwrap(), Some(GOOD.as_bytes().to_vec()));
    }

    #[test]
    fn file_co_xuong_dong_cuoi_duoc_cat() {
        for tail in ["\n", "\r\n", " \n\n"] {
            let f = TmpFile::new("nl", &format!("{GOOD}{tail}"));
            assert_eq!(resolve_pepper(None, Some(f.path()), true).unwrap(), Some(GOOD.as_bytes().to_vec()), "duoi {tail:?}");
        }
    }

    #[test]
    fn file_ngan_hon_16_bi_tu_choi_va_loi_khong_lo_gia_tri() {
        let short = "short-pep-15chr"; // 15
        assert_eq!(short.len(), 15);
        let f = TmpFile::new("short", &format!("{short}\n"));
        for release in [true, false] {
            let e = resolve_pepper(None, Some(f.path()), release).unwrap_err();
            assert!(e.contains("RLT_ACCOUNT_PEPPER_FILE") && e.contains("16"), "{e}");
            assert!(!e.contains(short), "loi lo gia tri pepper: {e}");
        }
    }

    #[test]
    fn file_thieu_bi_tu_choi_va_loi_khong_lo_duong_dan() {
        let p = std::env::temp_dir().join(format!("rlt-pepper-test-{}-khong-co", std::process::id()));
        let _ = std::fs::remove_file(&p);
        for release in [true, false] {
            let e = resolve_pepper(None, Some(p.to_string_lossy().into_owned()), release).unwrap_err();
            assert!(e.contains("RLT_ACCOUNT_PEPPER_FILE"), "{e}");
            assert!(!e.contains("khong-co"), "loi lo duong dan: {e}");
        }
    }

    #[test]
    fn file_rong_hoac_chi_khoang_trang_bi_tu_choi() {
        for (tag, content) in [("empty", ""), ("blank", "  \n\r\n\t ")] {
            let f = TmpFile::new(tag, content);
            for release in [true, false] {
                let e = resolve_pepper(None, Some(f.path()), release).unwrap_err();
                assert!(e.contains("file rong"), "{e}");
            }
        }
    }

    #[test]
    fn dat_ca_hai_bien_la_loi_va_khong_lo_gia_tri() {
        let f = TmpFile::new("both", GOOD);
        let env_pep = "env-pepper-secret-value-xyz".to_string();
        for release in [true, false] {
            let e = resolve_pepper(Some(env_pep.clone()), Some(f.path()), release).unwrap_err();
            assert!(e.contains("cung luc"), "{e}");
            assert!(!e.contains(&env_pep) && !e.contains(GOOD), "loi lo gia tri pepper: {e}");
        }
    }

    #[test]
    fn chi_dat_bien_giu_hanh_vi_cu() {
        assert_eq!(resolve_pepper(Some(GOOD.into()), None, true).unwrap(), Some(GOOD.as_bytes().to_vec()));
        assert!(resolve_pepper(Some("ngan".into()), None, true).is_err());
        assert!(resolve_pepper(None, None, true).is_err());
        assert_eq!(resolve_pepper(Some("ngan".into()), None, false).unwrap(), None);
        assert_eq!(resolve_pepper(None, None, false).unwrap(), None);
    }

    #[cfg(unix)]
    #[test]
    fn file_quyen_rong_bi_tu_choi() {
        use std::os::unix::fs::PermissionsExt;
        let f = TmpFile::new("perm", GOOD);
        std::fs::set_permissions(&f.0, std::fs::Permissions::from_mode(0o644)).unwrap();
        let e = resolve_pepper(None, Some(f.path()), true).unwrap_err();
        assert!(e.contains("chmod 600") && !e.contains(GOOD), "{e}");
    }

    /// Duong chi-bien: khoang trang hai dau bi cat va do dai do SAU khi cat.
    #[test]
    fn chi_dat_bien_duoc_cat_khoang_trang_va_do_sau_khi_cat() {
        // 16 dau cach + xuong dong: truoc day qua cua >= 16, gio phai bi tu choi o ban release.
        let spaces = format!("{}\n", " ".repeat(16));
        assert!(resolve_pepper(Some(spaces.clone()), None, true).is_err());
        assert_eq!(resolve_pepper(Some(spaces), None, false).unwrap(), None);
        // 10 ky tu that boc trong khoang trang (tong > 16): ngan sau khi cat -> tu choi.
        let padded_short = format!("   {}   ", "abcdefghij");
        assert!(padded_short.len() >= PEPPER_MIN_LEN);
        assert!(resolve_pepper(Some(padded_short), None, true).is_err());
        // pepper hop le co khoang trang hai dau: luu ban da cat.
        assert_eq!(resolve_pepper(Some(format!("  {GOOD}\r\n")), None, true).unwrap(), Some(GOOD.as_bytes().to_vec()));
        // bien chi toan khoang trang coi nhu khong dat: khong gay xung dot voi _FILE.
        let f = TmpFile::new("ws-env", GOOD);
        assert_eq!(resolve_pepper(Some("   ".into()), Some(f.path()), true).unwrap(), Some(GOOD.as_bytes().to_vec()));
    }

    /// In `{:?}` that cua `Config` roi khang dinh khong chua pepper hay fake_secret (ca dang chuoi lan dang so).
    #[test]
    fn debug_cua_config_khong_lo_pepper_va_fake_secret() {
        let cfg = Config {
            pepper: b"PEPPER-GIA-0123456789-ABCDEF".to_vec(),
            fake_secret: b"FAKE-SECRET-GIA-XYZ-987654".to_vec(),
            google_client_secret: Secret::new("BI-MAT-GOOGLE-GIA-4242"),
            ..Config::default()
        };
        for out in [format!("{cfg:?}"), format!("{cfg:#?}")] {
            for v in ["PEPPER-GIA", "0123456789-ABCDEF", "FAKE-SECRET-GIA", "XYZ-987654", "BI-MAT-GOOGLE-GIA", "4242"] {
                assert!(!out.contains(v), "Debug cua Config lo {v:?}: {out}");
            }
            let pepper_bytes = format!("{:?}", cfg.pepper);
            let fake_bytes = format!("{:?}", cfg.fake_secret);
            assert!(!out.contains(&pepper_bytes) && !out.contains(&fake_bytes), "Debug lo mang byte: {out}");
            assert!(out.contains("pepper") && out.contains("***"), "{out}");
        }
        // mac dinh cung khong lo gia tri dev
        let d = format!("{:?}", Config::default());
        assert!(!d.contains("dev-pepper") && !d.contains("dev-fake-idp"), "{d}");
    }

    /// Di qua `Config::from_env` that: file hop le vao `Config.pepper`, file rong lam `from_env` loi.
    #[test]
    fn from_env_doc_pepper_tu_file() {
        let _g = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let good = TmpFile::new("env-ok", &format!("{GOOD}\n"));
        let empty = TmpFile::new("env-empty", "");
        env::remove_var("RLT_ACCOUNT_PEPPER");
        env::set_var("RLT_ACCOUNT_PEPPER_FILE", good.path());
        let c = Config::from_env().unwrap();
        assert_eq!(c.pepper, GOOD.as_bytes());
        env::set_var("RLT_ACCOUNT_PEPPER_FILE", empty.path());
        let e = Config::from_env().unwrap_err();
        assert!(e.contains("file rong") && !e.contains(GOOD), "{e}");
        env::set_var("RLT_ACCOUNT_PEPPER", GOOD);
        let e = Config::from_env().unwrap_err();
        assert!(e.contains("cung luc") && !e.contains(GOOD), "{e}");
        env::remove_var("RLT_ACCOUNT_PEPPER_FILE");
        env::remove_var("RLT_ACCOUNT_PEPPER");
    }

    /// Di qua `Config::from_env` that cho client Drive: id + bi mat tu file; loi khong lo gia tri hay duong dan.
    #[test]
    fn from_env_doc_client_drive_tu_file_va_loi_khong_lo_gia_tri() {
        let _g = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        const SECRET: &str = "GIA-DRIVE-BI-MAT-FILE-4455";
        let good = TmpFile::new("drive-ok", &format!("{SECRET}\n"));
        let empty = TmpFile::new("drive-empty", "");
        for v in ["RLT_DRIVE_OAUTH_CLIENT_SECRET", "RLT_DRIVE_OAUTH_CLIENT_SECRET_FILE", "RLT_DRIVE_OAUTH_CLIENT_ID", "RLT_ACCOUNT_PEPPER", "RLT_ACCOUNT_PEPPER_FILE"] {
            env::remove_var(v);
        }
        // khong dat gi: may chu van chay, Drive chua cau hinh
        let c = Config::from_env().unwrap();
        assert!(!c.drive_ready() && c.drive_client_secret.is_none());
        env::set_var("RLT_DRIVE_OAUTH_CLIENT_ID", "  drive-id.apps.invalid ");
        env::set_var("RLT_DRIVE_OAUTH_CLIENT_SECRET_FILE", good.path());
        let c = Config::from_env().unwrap();
        assert_eq!(c.drive_client_id, "drive-id.apps.invalid");
        assert_eq!(c.drive_client_secret.as_ref().unwrap().expose(), SECRET);
        assert!(c.drive_ready());
        assert!(!format!("{c:?}").contains(SECRET), "Debug lo bi mat Drive");
        // bien truc tiep duoc uu tien hon file
        env::set_var("RLT_DRIVE_OAUTH_CLIENT_SECRET", "GIA-DRIVE-BIEN-1122");
        assert_eq!(Config::from_env().unwrap().drive_client_secret.unwrap().expose(), "GIA-DRIVE-BIEN-1122");
        env::remove_var("RLT_DRIVE_OAUTH_CLIENT_SECRET");
        // file rong: loi, chi nhac TEN bien
        env::set_var("RLT_DRIVE_OAUTH_CLIENT_SECRET_FILE", empty.path());
        let e = Config::from_env().unwrap_err();
        assert!(e.contains("RLT_DRIVE_OAUTH_CLIENT_SECRET_FILE") && !e.contains(&empty.path()), "{e}");
        // quyen rong: loi, khong lo gia tri/duong dan
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&good.0, std::fs::Permissions::from_mode(0o644)).unwrap();
            env::set_var("RLT_DRIVE_OAUTH_CLIENT_SECRET_FILE", good.path());
            let e = Config::from_env().unwrap_err();
            assert!(e.contains("RLT_DRIVE_OAUTH_CLIENT_SECRET_FILE") && !e.contains(SECRET) && !e.contains(&good.path()), "{e}");
        }
        for v in ["RLT_DRIVE_OAUTH_CLIENT_SECRET_FILE", "RLT_DRIVE_OAUTH_CLIENT_ID"] {
            env::remove_var(v);
        }
    }

    #[test]
    fn allowed_emails_file_is_parsed_and_fails_closed() {
        let dir = std::env::temp_dir().join(format!("rlt-allow-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ok = dir.join("ok.txt");
        std::fs::write(&ok, "# noi bo\n\n  A.B@Gmail.com \nc@example.test\n").unwrap();
        assert_eq!(read_allowed_emails(&ok).unwrap(), vec!["ab@gmail.com".to_string(), "c@example.test".to_string()]);
        let empty = dir.join("empty.txt");
        std::fs::write(&empty, "# chi co ghi chu\n\n").unwrap();
        let e = read_allowed_emails(&empty).unwrap_err();
        assert!(e.contains("RLT_ACCOUNT_ALLOWED_EMAILS_FILE") && !e.contains("rlt-allow"), "{e}");
        let e = read_allowed_emails(&dir.join("khong-co.txt")).unwrap_err();
        assert!(e.contains("RLT_ACCOUNT_ALLOWED_EMAILS_FILE") && !e.contains("rlt-allow"), "{e}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
