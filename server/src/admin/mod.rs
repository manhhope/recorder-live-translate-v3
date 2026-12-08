//! Dashboard quan tri (ADR-27, M1). TACH HAN voi API app: cong rieng (`http::serve_admin`, mac dinh 127.0.0.1:8788),
//! router rieng (`/admin/api/v1/...`), cookie rieng (`rlt_admin`), khoa va vai rieng. Khong dung token phien cua app,
//! khong dung chung middleware xac thuc voi `http.rs`. Chi chung `Service` (CSDL, dong ho, pepper, JWKS).

pub mod adminlist;
pub mod alerts;
pub mod analytics;
pub mod alerts_api;
pub mod audit;
pub mod cli;
pub mod config_api;
pub mod delta;
pub mod handlers;
pub mod money;
pub mod perms;
pub mod read;
pub mod revenue;
pub mod server;
pub mod ui;
pub mod write;

use crate::config::Secret;
use crate::service::{ApiError, ApiResult, Service};
use crate::util::{ct_eq, hex, hmac_sha256};
use adminlist::AdminList;
use audit::{record, Actor, AuditAction, AuditDraft, AuditResult};
use perms::{match_pattern, validate_routes, Kind, Perm, PermSpec, Role, RouteDef};
use rusqlite::{params, Connection, OptionalExtension};
use server::{AdminRequest, AdminResponse};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicUsize;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

pub const API_PREFIX: &str = "/admin/api/v1";
pub const SESSION_COOKIE: &str = "rlt_admin";
pub const STATE_COOKIE: &str = "rlt_admin_st";
pub const DEFAULT_BIND: &str = "127.0.0.1:8788";
const GOOGLE_AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
/// Cung gia tri voi `config::GOOGLE_TOKEN_URL`; dashboard giu ban rieng de test doi diem token ma khong dung vao app.
const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";

#[derive(Clone)]
pub struct AdminConfig {
    /// Dia chi nghe. PHAI la loopback (`http::serve_admin` tu choi dia chi khac).
    pub bind: String,
    /// Origin cong khai cua dashboard (vd `https://may-chu.tailnet.ts.net:8444`), dung cho `redirect_uri` va kiem `Origin`.
    pub origin: String,
    /// OAuth client Web RIENG cua dashboard (khac client Desktop cua app; `aud` phai dung client nay).
    pub client_id: String,
    pub client_secret: Option<Secret>,
    /// Tep danh sach quan tri (JSON, quyen 600). Khong dat = dashboard tat.
    pub admins_file: Option<PathBuf>,
    pub google_auth_url: String,
    /// Diem doi `code`. Khong doc tu bien moi truong; chi kiem thu dat lai (loopback, ban debug).
    pub token_url: String,
    /// Dat co `Secure` cho cookie. Mac dinh BAT; dashboard chay sau HTTPS cua Tailscale Serve.
    pub secure_cookie: bool,
    pub idle_secs: i64,
    pub absolute_secs: i64,
    pub throttle_max: i64,
    pub throttle_window_secs: i64,
    pub throttle_lock_secs: i64,
    /// So thao tac ghi toi da moi phien moi phut.
    pub writes_per_minute: u32,
    /// Tep bi mat cua tien trinh (ten bien moi truong, duong dan) de `/health` canh bao khi quyen khac 600 (AC-AD13.3). Duong dan KHONG ra JSON.
    pub secret_files: Vec<(String, PathBuf)>,
}

impl Default for AdminConfig {
    fn default() -> Self {
        AdminConfig {
            bind: DEFAULT_BIND.into(),
            origin: String::new(),
            client_id: String::new(),
            client_secret: None,
            admins_file: None,
            google_auth_url: GOOGLE_AUTH_URL.into(),
            token_url: GOOGLE_TOKEN_URL.into(),
            secure_cookie: true,
            idle_secs: 1800,
            absolute_secs: 28800,
            throttle_max: 5,
            throttle_window_secs: 600,
            throttle_lock_secs: 600,
            writes_per_minute: 60,
            secret_files: Vec::new(),
        }
    }
}

impl std::fmt::Debug for AdminConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AdminConfig").field("bind", &self.bind).field("origin", &self.origin).field("client_secret", &self.client_secret).finish_non_exhaustive()
    }
}

impl AdminConfig {
    /// Doc tu moi truong. Tra `Ok(None)` khi chua dat `RLT_ADMIN_USERS_FILE` (dashboard tat).
    pub fn from_env() -> Result<Option<AdminConfig>, String> {
        let env = |k: &str| std::env::var(k).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
        let Some(file) = env("RLT_ADMIN_USERS_FILE") else { return Ok(None) };
        let mut c = AdminConfig { admins_file: Some(file.into()), ..AdminConfig::default() };
        if let Some(b) = env("RLT_ADMIN_BIND") {
            c.bind = b;
        }
        if let Some(o) = env("RLT_ADMIN_ORIGIN") {
            c.origin = o.trim_end_matches('/').to_string();
        }
        if let Some(i) = env("RLT_ADMIN_GOOGLE_CLIENT_ID") {
            c.client_id = i;
        }
        c.client_secret = crate::config::read_secret_env("RLT_ADMIN_GOOGLE_CLIENT_SECRET", "RLT_ADMIN_GOOGLE_CLIENT_SECRET_FILE")?;
        for var in ["RLT_ACCOUNT_PEPPER_FILE", "RLT_GOOGLE_CLIENT_SECRET_FILE", "RLT_DRIVE_OAUTH_CLIENT_SECRET_FILE", "RLT_SONIOX_API_KEY_FILE", "RLT_ADMIN_GOOGLE_CLIENT_SECRET_FILE"] {
            if let Some(p) = env(var) {
                c.secret_files.push((var.to_string(), p.into()));
            }
        }
        Ok(Some(c))
    }

    pub fn redirect_uri(&self) -> String {
        format!("{}{API_PREFIX}/auth/google/callback", self.origin)
    }

    /// Co the dang nhap Google khong (du client, bi mat va origin).
    pub fn login_ready(&self) -> bool {
        !self.client_id.is_empty() && self.client_secret.is_some() && !self.origin.is_empty()
    }
}

/// Phien da xac thuc cua mot yeu cau.
#[derive(Debug, Clone)]
pub struct Principal {
    pub email: String,
    pub role: Role,
    pub admin_id: String,
    pub session_id: String,
    /// Gia tri cookie (de dan xuat ma CSRF); khong ghi nhat ky.
    pub token: String,
    pub idle_expires_at: i64,
    pub absolute_expires_at: i64,
}

impl Principal {
    pub fn actor(&self) -> Actor {
        Actor { email: self.email.clone(), role: self.role.actor_role() }
    }
}

pub(crate) struct LoginState {
    pub nonce: String,
    pub verifier: String,
    pub expires: i64,
}

struct ListState {
    loaded: bool,
    stamp: Option<(SystemTime, u64)>,
    list: Result<Arc<AdminList>, String>,
}

pub struct AdminService {
    pub svc: Arc<Service>,
    pub cfg: AdminConfig,
    routes: Vec<RouteDef>,
    pub(crate) login_states: Mutex<HashMap<String, LoginState>>,
    list: Mutex<ListState>,
    write_window: Mutex<HashMap<String, (i64, u32)>>,
    /// Kenh email (mac dinh chua noi: `NoEmail`) va so do he thong (mac dinh chua noi) cho bo canh bao M4.
    pub(crate) email: Mutex<Arc<dyn alerts::EmailAdapter>>,
    pub(crate) telemetry: Mutex<Arc<dyn alerts::Telemetry>>,
    /// So yeu cau R87 dang giu (long-poll); toi da 1.
    pub(crate) held_pulls: AtomicUsize,
}

fn err(status: u16, code: &'static str, msg: &str) -> ApiError {
    ApiError::new(status, code, msg)
}

/// Thoi diem UTC dang ISO 8601 ket thuc bang `Z` (ADR muc 14).
pub fn iso_utc(ts: i64) -> String {
    let days = ts.div_euclid(86400);
    let rem = ts.rem_euclid(86400);
    // Thuat toan civil_from_days (Howard Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60)
}

impl AdminService {
    /// Dung dich vu voi bang route that (`admin_routes`). Bang route sai (thieu quyen, trung, ghi thieu audit) thi tra loi:
    /// server KHONG khoi dong.
    pub fn new(svc: Arc<Service>, cfg: AdminConfig) -> Result<Arc<AdminService>, String> {
        AdminService::with_routes(svc, cfg, perms::admin_routes())
    }

    pub fn with_routes(svc: Arc<Service>, cfg: AdminConfig, routes: Vec<RouteDef>) -> Result<Arc<AdminService>, String> {
        validate_routes(&routes)?;
        if svc.cfg.pepper.len() < 16 {
            return Err("pepper qua ngan cho dashboard".into());
        }
        if !cfg.token_url.starts_with("https://") && !(cfg!(debug_assertions) && cfg.token_url.starts_with("http://127.0.0.1:")) {
            return Err("diem doi token cua dashboard khong hop le".into());
        }
        let a = AdminService {
            svc,
            cfg,
            routes,
            login_states: Mutex::new(HashMap::new()),
            list: Mutex::new(ListState { loaded: false, stamp: None, list: Err("chua nap".into()) }),
            write_window: Mutex::new(HashMap::new()),
            email: Mutex::new(Arc::new(alerts::NoEmail)),
            telemetry: Mutex::new(Arc::new(alerts::NoTelemetry)),
            held_pulls: AtomicUsize::new(0),
        };
        let _ = a.admin_list();
        let now0 = a.svc.clock.now();
        a.svc.with_db(|c| alerts::init_cursor(c, now0));
        Ok(Arc::new(a))
    }

    /// Ly do danh sach quan tri chua dung duoc (khong chua email), de in luc khoi dong.
    pub fn list_problem(&self) -> Option<String> {
        let _ = self.admin_list();
        self.list.lock().unwrap_or_else(|e| e.into_inner()).list.as_ref().err().cloned()
    }

    /// Danh sach quan tri hien hanh. Doc lai khi tep doi (thoi gian sua, do dai) o MOI yeu cau; sai thi 503.
    pub fn admin_list(&self) -> ApiResult<Arc<AdminList>> {
        let unavailable = || err(503, "admin_unavailable", "danh sach quan tri khong dung duoc");
        let Some(path) = self.cfg.admins_file.as_deref() else { return Err(unavailable()) };
        let stamp = adminlist::stamp(path);
        let mut st = self.list.lock().unwrap_or_else(|e| e.into_inner());
        if !st.loaded || st.stamp != stamp {
            st.loaded = true;
            st.stamp = stamp;
            st.list = adminlist::load(path).map(Arc::new);
            if let Ok(l) = &st.list {
                let now = self.svc.clock.now();
                let l = l.clone();
                self.svc.with_db(|c| sync_admin_users(c, &l, now)).map_err(|_| err(500, "internal", "loi noi bo"))?;
            }
        }
        st.list.clone().map_err(|_| unavailable())
    }

    /// Ma CSRF cua phien: dan xuat tu token, tra qua `GET /me`. Khong luu ban ro.
    pub fn csrf_token(&self, token: &str) -> String {
        hex(&hmac_sha256(&self.svc.cfg.pepper, format!("csrf|{token}").as_bytes()))
    }

    pub fn csrf_hash(&self, csrf_token: &str) -> String {
        hex(&hmac_sha256(&self.svc.cfg.pepper, csrf_token.as_bytes()))
    }

    pub(crate) fn cookie_attrs_pub(&self, max_age: i64, same_site: &str, path: &str) -> String {
        self.cookie_attrs(max_age, same_site, path)
    }

    fn cookie_attrs(&self, max_age: i64, same_site: &str, path: &str) -> String {
        format!("HttpOnly;{} SameSite={same_site}; Path={path}; Max-Age={max_age}", if self.cfg.secure_cookie { " Secure;" } else { "" })
    }

    pub fn session_cookie(&self, token: &str, max_age: i64) -> String {
        format!("{SESSION_COOKIE}={token}; {}", self.cookie_attrs(max_age, "Strict", "/admin"))
    }

    pub fn state_cookie(&self, state: &str, max_age: i64) -> String {
        format!("{STATE_COOKIE}={state}; {}", self.cookie_attrs(max_age, "Lax", &format!("{API_PREFIX}/auth")))
    }

    /// Xu ly mot yeu cau: tra phan hoi (loi cung la phan hoi phang co `request_id`).
    pub fn handle(&self, mut req: AdminRequest) -> AdminResponse {
        req.request_id = format!("req_{}", crate::util::random_hex::<6>());
        let rid = req.request_id.clone();
        match self.dispatch(&mut req) {
            Ok(r) => r,
            Err(e) => AdminResponse::error(&e, &rid),
        }
    }

    fn dispatch(&self, req: &mut AdminRequest) -> ApiResult<AdminResponse> {
        // Giao dien tinh (khong can phien: HTML/JS/CSS khong chua du lieu; du lieu di qua API co xac thuc).
        if let Some(r) = ui::serve(req) {
            return Ok(r);
        }
        let rel = match req.path.strip_prefix(API_PREFIX) {
            Some(r) if r.starts_with('/') => r.to_string(),
            _ => return Err(err(404, "not_found", "khong co duong dan nay")),
        };
        let list = self.admin_list()?;
        let mut found = None;
        let mut path_known = false;
        for r in &self.routes {
            if let Some(p) = match_pattern(r.pattern, &rel) {
                path_known = true;
                if r.method == req.method {
                    found = Some((r, p));
                    break;
                }
            }
        }
        let Some((route, params)) = found else {
            return Err(if path_known { err(405, "method_not_allowed", "phuong thuc khong ho tro") } else { err(404, "not_found", "khong co duong dan nay") });
        };
        req.params = params;
        if route.perm == PermSpec::ServiceToken {
            // R87/R88: chi token dich vu cua Javis; khong phien, khong CSRF/Origin (khong co trinh duyet), khong lam gi khi sai token.
            self.authenticate_service(req)?;
            return (route.handler)(self, req);
        }
        if !matches!(req.method.as_str(), "GET" | "HEAD") {
            self.check_origin(req)?;
        }
        let perm = match route.perm {
            PermSpec::Undeclared => return Err(err(500, "internal", "loi noi bo")),
            PermSpec::Public => None,
            PermSpec::AnySession => None,
            PermSpec::Perm(p) => Some(p),
            PermSpec::ServiceToken => return Err(err(500, "internal", "loi noi bo")),
        };
        if route.perm != PermSpec::Public {
            let p = self.authenticate(req, &list)?;
            if route.kind == Kind::Write {
                self.check_csrf(req, &p)?;
            }
            if let Some(need) = perm {
                if !p.role.allows(need) {
                    if let Some(action) = route.audit {
                        let d = AuditDraft { result: AuditResult::Denied, detail: Some(serde_json::json!({"perm": need.code()})), ..AuditDraft::ok() };
                        let _ = record(&self.svc, &p.actor(), &req.request_id, action, d);
                    }
                    // ADR 24.5: ba quyen doanh thu co nhan chi tiet rieng de giao dien noi dung ly do; con lai la ma quyen.
                    let detail = match need {
                        Perm::ViewRevenue => "revenue_hidden",
                        Perm::ViewRevenueDetail => "revenue_detail_owner_only",
                        Perm::RevenueWrite => "revenue_write_owner_only",
                        other => other.code(),
                    };
                    return Err(err(403, "forbidden_role", "vai hien tai khong du quyen").with(serde_json::json!({"detail": detail})));
                }
            }
            // Han muc ghi chi tru SAU khi qua kiem quyen: yeu cau bi 403 khong tieu hao han muc va khong bi doi thanh 429.
            if route.kind == Kind::Write {
                self.check_write_rate(&p)?;
            }
            req.principal = Some(p);
        }
        (route.handler)(self, req)
    }

    /// Xac thuc token dich vu: so khop ban bam SHA-256 voi token chua thu hoi. Sai thi 401 va KHONG ghi gi.
    fn authenticate_service(&self, req: &AdminRequest) -> ApiResult<()> {
        let bad = || err(401, "service_token_invalid", "token dich vu khong hop le hoac da thu hoi");
        let tok = req.bearer.as_deref().filter(|t| t.starts_with(alerts::TOKEN_PREFIX) && t.len() <= 128).ok_or_else(bad)?;
        let h = alerts::token_hash(tok);
        let now = self.svc.clock.now();
        self.svc.with_db(|c| -> ApiResult<()> {
            let id: Option<String> = c.query_row("SELECT id FROM admin_service_token WHERE token_hash = ?1 AND revoked_at IS NULL", params![h], |r| r.get(0)).optional()?;
            let id = id.ok_or_else(bad)?;
            c.execute("UPDATE admin_service_token SET last_used_at = ?1 WHERE id = ?2", params![now, id])?;
            Ok(())
        })
    }

    pub fn set_email_adapter(&self, a: Arc<dyn alerts::EmailAdapter>) {
        *self.email.lock().unwrap_or_else(|e| e.into_inner()) = a;
    }

    pub fn set_telemetry(&self, t: Arc<dyn alerts::Telemetry>) {
        *self.telemetry.lock().unwrap_or_else(|e| e.into_inner()) = t;
    }

    fn check_origin(&self, req: &AdminRequest) -> ApiResult<()> {
        let bad = || err(403, "csrf_invalid", "Origin hoac nguon yeu cau khong hop le");
        if self.cfg.origin.is_empty() || req.origin.as_deref() != Some(self.cfg.origin.as_str()) {
            return Err(bad());
        }
        match req.sec_fetch_site.as_deref() {
            None | Some("same-origin") => Ok(()),
            _ => Err(bad()),
        }
    }

    fn check_csrf(&self, req: &AdminRequest, p: &Principal) -> ApiResult<()> {
        let expect = self.csrf_hash(&self.csrf_token(&p.token));
        let ok = req.csrf.as_deref().is_some_and(|c| ct_eq(self.csrf_hash(c).as_bytes(), expect.as_bytes()));
        if ok {
            Ok(())
        } else {
            Err(err(403, "csrf_invalid", "thieu hoac sai ma CSRF"))
        }
    }

    fn check_write_rate(&self, p: &Principal) -> ApiResult<()> {
        let now = self.svc.clock.now();
        let mut w = self.write_window.lock().unwrap_or_else(|e| e.into_inner());
        if w.len() > 1000 {
            w.retain(|_, (start, _)| now - *start < 60);
        }
        let e = w.entry(p.session_id.clone()).or_insert((now, 0));
        if now - e.0 >= 60 {
            *e = (now, 0);
        }
        if e.1 >= self.cfg.writes_per_minute {
            let retry = (60 - (now - e.0)).max(1);
            return Err(err(429, "rate_limited", "qua nhieu thao tac ghi, thu lai sau").with(serde_json::json!({"retry_after": retry})));
        }
        e.1 += 1;
        Ok(())
    }

    /// Xac thuc cookie `rlt_admin`. Vai lay tu DANH SACH o moi yeu cau, khong tu phien.
    fn authenticate(&self, req: &AdminRequest, list: &AdminList) -> ApiResult<Principal> {
        let expired = || err(401, "session_expired", "phien het han hoac bi thu hoi");
        let token = req.cookie(SESSION_COOKIE).filter(|t| !t.is_empty() && t.len() <= 128).ok_or_else(expired)?;
        let hash = self.svc.token_hash(token);
        let now = self.svc.clock.now();
        let idle_secs = self.cfg.idle_secs;
        type Row = (String, String, String, i64, i64, i64, Option<i64>);
        self.svc.with_db(|c| -> ApiResult<Principal> {
            let row: Option<Row> = c
                .query_row(
                    "SELECT s.id, s.admin_id, u.email, s.last_seen_at, s.idle_expires_at, s.absolute_expires_at, s.revoked_at
                     FROM admin_session s JOIN admin_user u ON u.id = s.admin_id WHERE s.token_hash = ?1",
                    params![hash],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?)),
                )
                .optional()?;
            let Some((sid, admin_id, email, last_seen, idle_exp, abs_exp, revoked)) = row else { return Err(expired()) };
            if revoked.is_some() {
                return Err(expired());
            }
            let revoke = |reason: &str| {
                let _ = c.execute("UPDATE admin_session SET revoked_at = ?1, revoke_reason = ?2 WHERE id = ?3 AND revoked_at IS NULL", params![now, reason, sid]);
            };
            if now >= abs_exp {
                revoke("absolute");
                return Err(expired());
            }
            if now >= idle_exp {
                revoke("idle");
                return Err(expired());
            }
            let Some(role) = list.role_of(&email) else {
                revoke("admin_removed");
                return Err(expired());
            };
            let mut idle_now = idle_exp;
            if now - last_seen >= 60 {
                idle_now = (now + idle_secs).min(abs_exp);
                c.execute("UPDATE admin_session SET last_seen_at = ?1, idle_expires_at = ?2 WHERE id = ?3", params![now, idle_now, sid])?;
            }
            Ok(Principal { email, role, admin_id, session_id: sid, token: token.to_string(), idle_expires_at: idle_now, absolute_expires_at: abs_exp })
        })
    }

    /// Don dep dinh ky: state dang nhap het han, phien cu, dong throttle cu.
    pub fn sweep(&self) {
        let now = self.svc.clock.now();
        self.login_states.lock().unwrap_or_else(|e| e.into_inner()).retain(|_, s| s.expires > now);
        self.svc.with_db(|c| {
            let _ = c.execute("DELETE FROM admin_session WHERE absolute_expires_at < ?1 OR (revoked_at IS NOT NULL AND revoked_at < ?1)", params![now - 86400]);
            let _ = c.execute("DELETE FROM admin_login_throttle WHERE window_start < ?1 AND (locked_until IS NULL OR locked_until < ?2)", params![now - 86400, now]);
        });
        // M3: cham tran chi 100% thi dat M1 (chan lease moi, khong cat phien dang chay).
        let _ = write::evaluate_budget(&self.svc);
        // M4: danh gia 23 luat canh bao, xep hang doi gui tin, don hang doi het han.
        self.alerts_tick();
        // M5: chot cac ngay UTC da qua vao bang tong hop (chay lai khong doi gi).
        self.analytics_tick();
    }

    // ---------- gioi han thu dang nhap (SEC-10): theo EMAIL, khong theo IP ----------

    /// Con bi khoa thi tra so giay phai doi.
    pub(crate) fn throttle_locked(&self, c: &Connection, email_key: &str, now: i64) -> Option<i64> {
        let locked: Option<Option<i64>> = c.query_row("SELECT locked_until FROM admin_login_throttle WHERE email_key = ?1", params![email_key], |r| r.get(0)).optional().ok()?;
        locked.flatten().filter(|l| *l > now).map(|l| l - now)
    }

    pub(crate) fn throttle_fail(&self, c: &Connection, email_key: &str, now: i64) {
        let row: Option<(i64, i64)> = c.query_row("SELECT window_start, fail_count FROM admin_login_throttle WHERE email_key = ?1", params![email_key], |r| Ok((r.get(0)?, r.get(1)?))).optional().ok().flatten();
        let (start, count) = match row {
            Some((s, n)) if now - s < self.cfg.throttle_window_secs => (s, n + 1),
            _ => (now, 1),
        };
        let locked: Option<i64> = (count >= self.cfg.throttle_max).then_some(now + self.cfg.throttle_lock_secs);
        let _ = c.execute(
            "INSERT INTO admin_login_throttle (email_key, window_start, fail_count, locked_until) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(email_key) DO UPDATE SET window_start = excluded.window_start, fail_count = excluded.fail_count, locked_until = excluded.locked_until",
            params![email_key, start, count, locked],
        );
    }

    pub(crate) fn throttle_clear(&self, c: &Connection, email_key: &str) {
        let _ = c.execute("DELETE FROM admin_login_throttle WHERE email_key = ?1", params![email_key]);
    }

    /// Ghi that bai dang nhap (tot nhat co the, khong lam hong luong chinh).
    pub(crate) fn log_failure(&self, c: &Connection, code: &str, email: Option<&str>, source: Option<&str>, now: i64) {
        let key = email.unwrap_or("");
        let _ = c.execute(
            "INSERT INTO admin_login_failure (scope, code, email, email_key, source, minute_bucket, count, first_at, last_at)
             VALUES ('dashboard', ?1, ?2, ?3, ?4, ?5, 1, ?6, ?6)
             ON CONFLICT(scope, code, email_key, minute_bucket) DO UPDATE SET count = count + 1, last_at = excluded.last_at",
            params![code, email, key, source.unwrap_or("unknown"), now - now % 60, now],
        );
    }
}

/// Dong bo `admin_user` theo tep: tat het roi bat lai nguoi trong tep (owner ap chot de khong vuong chi muc mot-owner);
/// phien cua nguoi bi go bi thu hoi.
fn sync_admin_users(c: &Connection, list: &AdminList, now: i64) -> rusqlite::Result<()> {
    let tx = c.unchecked_transaction()?;
    tx.execute("UPDATE admin_user SET active = 0, synced_at = ?1 WHERE active = 1", params![now])?;
    let mut ordered: Vec<&(String, Role)> = list.admins.iter().collect();
    ordered.sort_by_key(|(_, r)| *r == Role::Owner);
    for (email, role) in ordered {
        tx.execute(
            "INSERT INTO admin_user (id, email, role, active, created_at, synced_at) VALUES (?1, ?2, ?3, 1, ?4, ?4)
             ON CONFLICT(email) DO UPDATE SET role = excluded.role, active = 1, synced_at = excluded.synced_at",
            params![format!("adm_{}", crate::util::random_hex::<8>()), email, role.as_str(), now],
        )?;
    }
    tx.execute(
        "UPDATE admin_session SET revoked_at = ?1, revoke_reason = 'admin_removed'
         WHERE revoked_at IS NULL AND admin_id IN (SELECT id FROM admin_user WHERE active = 0)",
        params![now],
    )?;
    tx.commit()
}

#[allow(dead_code)]
pub(crate) fn _audit_action_marker(_: AuditAction) {}
