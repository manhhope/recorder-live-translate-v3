//! Logic tai khoan: nonce, dang nhap (xac minh ID token roi bo), phien, thiet bi, han muc, xoa tai khoan.
//! Khoa tai khoan la `sub` cua Google, khong bao gio la email (AC-B18.4, AC-B19.2).

use crate::config::{Config, LeaseBackend};
use crate::idtoken;
use crate::util::{hex, hmac_sha256, random_hex, sha256, Clock};
use rusqlite::{params, Connection, OptionalExtension, Transaction};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Mutex;

/// (used_at, account_id, session_id) cua mot nonce con han.
/// (expires_at, used_at, account_id, session_id) tho tu bang auth_nonce.
type NonceRow = (i64, Option<i64>, Option<String>, Option<String>);
type NonceInfo = (Option<i64>, Option<String>, Option<String>);

#[derive(Debug, Clone)]
pub struct ApiError {
    pub status: u16,
    pub code: &'static str,
    pub message: String,
    pub extra: Option<Value>,
}

impl ApiError {
    pub fn new(status: u16, code: &'static str, message: &str) -> Self {
        ApiError { status, code, message: message.into(), extra: None }
    }
    pub fn with(mut self, extra: Value) -> Self {
        self.extra = Some(extra);
        self
    }
}

impl From<rusqlite::Error> for ApiError {
    fn from(_: rusqlite::Error) -> Self {
        // Khong lo chi tiet CSDL ra ngoai.
        ApiError::new(500, "internal", "loi noi bo")
    }
}

pub type ApiResult<T> = Result<T, ApiError>;

pub struct Service {
    pub(crate) db: Mutex<Connection>,
    pub cfg: Config,
    pub clock: Clock,
    pub fake: crate::fake_google::FakeProvider,
    /// Bo khoa Google de kiem chu ky ID token (RS256). Mac dinh la JWKS that.
    pub jwks: crate::jwks::JwksCache,
    /// So lan doi code da thu theo nonce (google_exchange). Bo nho co can, loai theo han (khong bao gio `clear`).
    pub(crate) exchange_attempts: Mutex<crate::limits::ExchangeTracker>,
    /// Gioi han tan suat cap nonce theo IP va toan cuc.
    pub(crate) nonce_limiter: Mutex<crate::limits::NonceLimiter>,
    /// Gioi han tan suat `/v1/drive/exchange` va `/v1/drive/refresh` (rieng tung duong), theo IP va toan cuc.
    pub(crate) drive_exchange_limiter: Mutex<crate::limits::NonceLimiter>,
    pub(crate) drive_refresh_limiter: Mutex<crate::limits::NonceLimiter>,
    /// Luc may chu khoi dong (giay). Dung cho an han 2 x TTL nhip tim sau khi len (ADR muc 19.2).
    pub(crate) started_at: i64,
    /// Gioi han tan suat API lease (start, heartbeat, renew, end), theo tai khoan va toan cuc.
    pub(crate) lease_api_limiter: Mutex<crate::limits::NonceLimiter>,
    /// Khoa vua cap theo `(account_id, request_id)`, CHI trong bo nho de gui lai cung khoa khi app thu lai (idempotent).
    /// Khong bao gio xuong CSDL hay nhat ky; moi muc het han cung khoa. Bi gioi han kich thuoc.
    pub(crate) grants: Mutex<HashMap<(String, String), (Value, i64)>>,
    /// Bo cap khoa Soniox tam that cho che do noi bo. `None` = tu dung khoa goc trong `cfg.soniox_api_key` (san xuat).
    /// Kiem thu dat ban gia bang `with_key_issuer`: khong goi Soniox that.
    pub(crate) key_issuer: Option<std::sync::Arc<dyn crate::soniox::TempKeyIssuer>>,
    /// Nhat ky kiem toan che do noi bo (vong gioi han). Chi chua email DA CHE (xem `internal::mask_email`), khong bao gio khoa.
    pub(crate) audit: Mutex<std::collections::VecDeque<String>>,
}

/// `Debug` thu cong: khong in CSDL, bo dem hay khoa; `cfg` da tu che pepper va fake_secret.
impl std::fmt::Debug for Service {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Service").field("cfg", &self.cfg).finish_non_exhaustive()
    }
}

#[derive(Debug, Clone)]
pub struct AuthCtx {
    pub account_id: String,
    pub device_row_id: String,
    pub session_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    Login,
    DeleteReauth,
}

#[derive(Debug, Clone)]
pub struct LoginReq {
    pub id_token: String,
    pub nonce: String,
    pub device_id: String,
    pub device_name: String,
    pub accept_terms: bool,
    pub terms_version: Option<String>,
    pub replace_device_id: Option<String>,
}

#[derive(Debug)]
pub enum LoginOutcome {
    Session { token: String, created: bool, trial_granted_seconds: i64 },
    TermsRequired { terms_version: String },
    DeviceLimit { devices: Vec<Value> },
}

pub(crate) fn normalize_email(e: &str) -> String {
    let e = e.trim().to_ascii_lowercase();
    match e.split_once('@') {
        Some((local, dom)) if dom == "gmail.com" || dom == "googlemail.com" => {
            let local = local.split('+').next().unwrap_or("").replace('.', "");
            format!("{local}@gmail.com")
        }
        _ => e,
    }
}

impl Service {
    pub fn new(cfg: Config, clock: Clock, conn: Connection) -> Service {
        Service { db: Mutex::new(conn), cfg, clock, fake: Default::default(), jwks: crate::jwks::JwksCache::google(), exchange_attempts: Default::default(), nonce_limiter: Default::default(), drive_exchange_limiter: Default::default(), drive_refresh_limiter: Default::default(), started_at: 0, lease_api_limiter: Default::default(), grants: Default::default(), key_issuer: None, audit: Default::default() }
        .stamp_start()
    }

    fn stamp_start(mut self) -> Service {
        self.started_at = self.clock.now();
        self
    }

    /// Thay nguon JWKS (kiem thu dung nguon gia, khong cham mang).
    pub fn with_jwks(mut self, jwks: crate::jwks::JwksCache) -> Service {
        self.jwks = jwks;
        self
    }

    /// Thay bo cap khoa Soniox tam (kiem thu dung ban gia).
    pub fn with_key_issuer(mut self, issuer: std::sync::Arc<dyn crate::soniox::TempKeyIssuer>) -> Service {
        self.key_issuer = Some(issuer);
        self
    }

    /// Cac dong nhat ky kiem toan che do noi bo gan day nhat (email da che).
    pub fn internal_audit_lines(&self) -> Vec<String> {
        self.audit.lock().unwrap().iter().cloned().collect()
    }

    /// Truy cap CSDL cho kiem thu va cong cu van hanh noi bo (quet bao mat, dem hang).
    pub fn with_db<R>(&self, f: impl FnOnce(&Connection) -> R) -> R {
        f(&self.db.lock().unwrap())
    }

    pub fn in_memory(cfg: Config, clock: Clock) -> Service {
        Service::new(cfg, clock, crate::db::open(None).expect("CSDL trong bo nho"))
    }

    pub(crate) fn token_hash(&self, token: &str) -> String {
        hex(&hmac_sha256(&self.cfg.pepper, token.as_bytes()))
    }

    fn ledger_hash(&self, kind: &str, value: &str) -> String {
        let mut data = self.cfg.pepper.clone();
        data.extend_from_slice(kind.as_bytes());
        data.push(0);
        data.extend_from_slice(value.as_bytes());
        hex(&sha256(&data))
    }

    // ---------- nonce ----------

    /// Cap nonce cho mot yeu cau HTTP: gioi han theo IP roi toan cuc truoc, vuot thi 429 va KHONG cap.
    /// `ip` la dia chi ket noi that (sau proxy thi la dia chi proxy: dat gioi han o proxy hoac dung gioi han toan cuc).
    pub fn new_nonce_for(&self, ip: &str) -> ApiResult<Value> {
        // Cau hinh sai thi tu choi truoc, de ke gui don khong tieu hao luot cua nguoi khac.
        if self.cfg.google_client_id.is_empty() || !self.cfg.google_login_ready() {
            return self.new_nonce();
        }
        let r = self.nonce_limiter.lock().unwrap().check(ip, self.clock.now(), self.cfg.nonce_per_ip_per_min, self.cfg.nonce_global_per_min);
        match r {
            Ok(()) => self.new_nonce(),
            Err(crate::limits::LimitErr::PerIp) => {
                self.log_app_failure("rate_limited", None, ip);
                Err(ApiError::new(429, "rate_limited", "qua nhieu yeu cau nonce tu dia chi nay").with(json!({"retry_after": 60})))
            }
            Err(crate::limits::LimitErr::Global) => {
                self.log_app_failure("rate_limited", None, ip);
                Err(ApiError::new(429, "rate_limited", "he thong dang qua tai").with(json!({"retry_after": 30})))
            }
        }
    }

    /// Cap nonce KHONG gioi han tan suat: cho kiem thu va ma noi bo tin cay. Duong HTTP dung `new_nonce_for`.
    pub fn new_nonce(&self) -> ApiResult<Value> {
        if self.cfg.google_client_id.is_empty() {
            return Err(ApiError::new(503, "idp_not_configured", "chua cau hinh OAuth client (V-6)"));
        }
        // Thieu bi mat OAuth o may chu: tu choi ngay tu buoc dau, khong cap nonce.
        if !self.cfg.google_login_ready() {
            return Err(ApiError::new(503, "idp_not_configured", "dang nhap Google chua duoc cau hinh o may chu"));
        }
        let now = self.clock.now();
        let nonce = random_hex::<16>();
        let db = self.db.lock().unwrap();
        db.execute("DELETE FROM auth_nonce WHERE expires_at < ?1 - 3600", params![now])?;
        db.execute(
            "INSERT INTO auth_nonce (nonce, expires_at) VALUES (?1, ?2)",
            params![nonce, now + self.cfg.nonce_ttl],
        )?;
        let mut out = json!({
            "nonce": nonce, "expires_in": self.cfg.nonce_ttl,
            "client_id": self.cfg.google_client_id, "terms_version": self.cfg.terms_version,
        });
        if self.cfg.fake_idp_active() {
            out["fake_idp"] = json!(true);
        }
        Ok(out)
    }

    // ---------- dang nhap ----------

    fn load_nonce(tx: &Transaction, nonce: &str, now: i64) -> ApiResult<NonceInfo> {
        let row: Option<NonceRow> = tx
            .query_row(
                "SELECT expires_at, used_at, account_id, session_id FROM auth_nonce WHERE nonce = ?1",
                params![nonce],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()?;
        let (exp, used, acc, sess) = row.ok_or_else(|| ApiError::new(400, "nonce_unknown", "nonce khong ton tai"))?;
        if exp <= now {
            return Err(ApiError::new(400, "nonce_expired", "nonce het han"));
        }
        Ok((used, acc, sess))
    }

    fn active_devices(tx: &Transaction, account_id: &str, current: &str) -> ApiResult<Vec<Value>> {
        let mut st = tx.prepare(
            "SELECT device_id, name, last_seen_at FROM device WHERE account_id = ?1 AND revoked_at IS NULL ORDER BY last_seen_at DESC",
        )?;
        let rows = st
            .query_map(params![account_id], |r| {
                let id: String = r.get(0)?;
                Ok(json!({"device_id": id, "name": r.get::<_, String>(1)?, "last_seen_at": r.get::<_, i64>(2)?, "current": id == current}))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn login(&self, req: &LoginReq) -> ApiResult<LoginOutcome> {
        let mut verified_email: Option<String> = None;
        let out = self.login_inner(req, &mut verified_email);
        // Nhat ky dang nhap that bai (US-AD17): ghi SAU khi giao dich da dong, tot nhat co the, khong bao gio doi ket qua dang nhap.
        let code = match &out {
            Err(e) => Self::failure_code(e.code),
            Ok(LoginOutcome::DeviceLimit { .. }) => Some("device_limit"),
            Ok(_) => None,
        };
        if let Some(code) = code {
            self.log_app_failure(code, verified_email.as_deref(), "unknown");
        }
        out
    }

    /// Ma loi dang nhap cua app -> ma trong `admin_login_failure`; ma khong thuoc danh sach thi khong ghi.
    fn failure_code(code: &str) -> Option<&'static str> {
        Some(match code {
            "email_not_allowed" => "email_not_allowed",
            "account_locked" => "account_locked",
            "invalid_token" => "invalid_token",
            "nonce_unknown" => "nonce_invalid",
            "nonce_expired" => "nonce_expired",
            "nonce_used" => "nonce_reused",
            "rate_limited" => "rate_limited",
            _ => return None,
        })
    }

    /// Ghi mot dong that bai dang nhap cua app (`scope='app'`), gop theo phut. `email` CHI duoc truyen khi chu ky id_token da
    /// duoc xac minh; khong bao gio ghi id_token, code hay nonce. Loi ghi bi nuot (khong anh huong ket qua dang nhap).
    pub(crate) fn log_app_failure(&self, code: &str, email: Option<&str>, source: &str) {
        let now = self.clock.now();
        let email = email.map(normalize_email);
        let key = email.clone().unwrap_or_default();
        let db = self.db.lock().unwrap();
        let _ = db.execute(
            "INSERT INTO admin_login_failure (scope, code, email, email_key, source, minute_bucket, count, first_at, last_at)
             VALUES ('app', ?1, ?2, ?3, ?4, ?5, 1, ?6, ?6)
             ON CONFLICT(scope, code, email_key, minute_bucket) DO UPDATE SET count = count + 1, last_at = excluded.last_at",
            params![code, email, key, source, now - now % 60, now],
        );
    }

    fn login_inner(&self, req: &LoginReq, verified_email: &mut Option<String>) -> ApiResult<LoginOutcome> {
        if req.device_id.trim().is_empty() || req.device_id.len() > 64 || req.device_name.len() > 80 {
            return Err(ApiError::new(400, "bad_device", "ma hoac ten thiet bi khong hop le"));
        }
        let now = self.clock.now();
        let claims = idtoken::verify(&req.id_token, &self.cfg, now, &req.nonce, &self.jwks)?;
        *verified_email = Some(claims.email.clone());
        if !self.cfg.email_allowed(&claims.email) {
            return Err(ApiError::new(403, "email_not_allowed", "email nay chua duoc phep dung dich vu"));
        }
        let mut guard = self.db.lock().unwrap();
        let tx = guard.transaction()?;
        // Danh sach cho phep trong CSDL (dashboard sua duoc): CO dong thi chi email trong do moi vao; RONG thi chi con
        // danh sach cau hinh (hanh vi cu). Dong cuoi khong xoa duoc nen danh sach khong tu tro thanh "ai cung vao".
        let listed: Option<bool> = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM app_allowlist WHERE email = ?1) FROM (SELECT 1) WHERE EXISTS(SELECT 1 FROM app_allowlist)",
                params![normalize_email(&claims.email)],
                |r| r.get::<_, i64>(0),
            )
            .optional()?
            .map(|v| v != 0);
        if listed == Some(false) {
            return Err(ApiError::new(403, "email_not_allowed", "email nay chua duoc phep dung dich vu"));
        }
        let (used_at, nonce_acc, nonce_sess) = Self::load_nonce(&tx, &req.nonce, now)?;

        let existing: Option<(String, String)> = tx
            .query_row("SELECT id, status FROM account WHERE google_sub = ?1", params![claims.sub], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()?;

        // nonce da dung: chi cho gui lai trong 60 giay cung `sub` (AC-B22.3, idempotent)
        let mut replay_of: Option<String> = None;
        if let Some(u) = used_at {
            let same = matches!((&existing, &nonce_acc), (Some((id, _)), Some(n)) if id == n);
            if !(same && now - u <= 60) {
                return Err(ApiError::new(400, "nonce_used", "nonce da duoc dung"));
            }
            replay_of = nonce_sess;
        }

        let (account_id, created, trial) = match existing {
            Some((id, status)) => {
                if status != "active" {
                    return Err(ApiError::new(403, "account_locked", "tai khoan dang bi khoa"));
                }
                // idtoken::verify da tu choi email chua xac minh, nen toi day email luon la email da xac minh
                tx.execute("UPDATE account SET email = ?1, email_verified = 1 WHERE id = ?2", params![claims.email, id])?;
                (id, false, 0)
            }
            None => {
                if !req.accept_terms {
                    return Ok(LoginOutcome::TermsRequired { terms_version: self.cfg.terms_version.clone() });
                }
                if req.terms_version.as_deref() != Some(self.cfg.terms_version.as_str()) {
                    return Err(ApiError::new(409, "terms_version_mismatch", "phien ban dieu khoan khong khop"));
                }
                let (id, trial) = self.create_account(&tx, &claims.sub, &claims.email, &req.device_id, now)?;
                (id, true, trial)
            }
        };

        // thiet bi
        let dev: Option<(String, Option<i64>)> = tx
            .query_row(
                "SELECT id, revoked_at FROM device WHERE account_id = ?1 AND device_id = ?2",
                params![account_id, req.device_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let device_row_id = match dev {
            Some((id, None)) => {
                tx.execute("UPDATE device SET name = ?1, last_seen_at = ?2 WHERE id = ?3", params![req.device_name, now, id])?;
                id
            }
            other => {
                let active: i64 = tx.query_row(
                    "SELECT COUNT(*) FROM device WHERE account_id = ?1 AND revoked_at IS NULL",
                    params![account_id],
                    |r| r.get(0),
                )?;
                if active >= self.cfg.max_devices {
                    match &req.replace_device_id {
                        Some(rep) if Self::revoke_device(&tx, &account_id, rep, now)? => {}
                        _ => {
                            let devices = Self::active_devices(&tx, &account_id, &req.device_id)?;
                            return Ok(LoginOutcome::DeviceLimit { devices });
                        }
                    }
                }
                match other {
                    Some((id, Some(_))) => {
                        tx.execute(
                            "UPDATE device SET revoked_at = NULL, name = ?1, last_seen_at = ?2 WHERE id = ?3",
                            params![req.device_name, now, id],
                        )?;
                        id
                    }
                    _ => {
                        let id = random_hex::<12>();
                        tx.execute(
                            "INSERT INTO device (id, account_id, device_id, name, last_seen_at) VALUES (?1,?2,?3,?4,?5)",
                            params![id, account_id, req.device_id, req.device_name, now],
                        )?;
                        id
                    }
                }
            }
        };

        if let Some(old) = replay_of {
            tx.execute(
                "UPDATE session SET revoked_at = ?1, revoke_reason = 'replay' WHERE id = ?2 AND revoked_at IS NULL",
                params![now, old],
            )?;
        }
        let (token, session_id) = self.create_session(&tx, &account_id, &device_row_id, now)?;
        tx.execute(
            "UPDATE auth_nonce SET used_at = COALESCE(used_at, ?1), account_id = ?2, session_id = ?3 WHERE nonce = ?4",
            params![now, account_id, session_id, req.nonce],
        )?;
        tx.commit()?;
        Ok(LoginOutcome::Session { token, created, trial_granted_seconds: trial })
    }

    fn create_account(&self, tx: &Transaction, sub: &str, email: &str, device_id: &str, now: i64) -> ApiResult<(String, i64)> {
        let hashes = [
            ("sub", self.ledger_hash("sub", sub)),
            ("email", self.ledger_hash("email", &normalize_email(email))),
            ("device", self.ledger_hash("device", device_id)),
        ];
        let mut seen = false;
        for (_, h) in &hashes {
            let n: i64 = tx.query_row("SELECT COUNT(*) FROM trial_ledger WHERE hash = ?1", params![h], |r| r.get(0))?;
            seen |= n > 0;
        }
        for (k, h) in &hashes {
            tx.execute(
                "INSERT OR IGNORE INTO trial_ledger (hash, kind, created_at) VALUES (?1,?2,?3)",
                params![h, k, now],
            )?;
        }
        let trial = if seen { 0 } else { crate::caps::trial_seconds_default(tx, &self.cfg) };
        let id = random_hex::<12>();
        tx.execute(
            "INSERT INTO account (id, google_sub, email, opaque_ref, plan, status, terms_version, terms_accepted_at, created_at, email_verified)
             VALUES (?1,?2,?3,?4,?5,'active',?6,?7,?7,1)",
            params![id, sub, email, random_hex::<16>(), if trial > 0 { "trial" } else { "none" }, self.cfg.terms_version, now],
        )?;
        tx.execute(
            "INSERT INTO quota_cycle (account_id, cycle_start, cycle_end, total_seconds, used_seconds, reserved_seconds)
             VALUES (?1,?2,253402300799,?3,0,0)",
            params![id, now, trial],
        )?;
        Ok((id, trial))
    }

    fn create_session(&self, tx: &Transaction, account_id: &str, device_row_id: &str, now: i64) -> ApiResult<(String, String)> {
        let token = format!("rltsess_{}", random_hex::<32>());
        let id = random_hex::<12>();
        tx.execute(
            "INSERT INTO session (id, account_id, device_row_id, token_hash, created_at, expires_at, absolute_expires_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![id, account_id, device_row_id, self.token_hash(&token), now, now + self.cfg.session_ttl, now + self.cfg.session_absolute_ttl],
        )?;
        Ok((token, id))
    }

    fn revoke_device(tx: &Transaction, account_id: &str, device_id: &str, now: i64) -> ApiResult<bool> {
        let row: Option<String> = tx
            .query_row(
                "SELECT id FROM device WHERE account_id = ?1 AND device_id = ?2 AND revoked_at IS NULL",
                params![account_id, device_id],
                |r| r.get(0),
            )
            .optional()?;
        let Some(row) = row else { return Ok(false) };
        tx.execute("UPDATE device SET revoked_at = ?1 WHERE id = ?2", params![now, row])?;
        tx.execute(
            "UPDATE session SET revoked_at = ?1, revoke_reason = 'device_removed' WHERE device_row_id = ?2 AND revoked_at IS NULL",
            params![now, row],
        )?;
        Ok(true)
    }

    // ---------- xac thuc phien ----------

    pub fn authenticate(&self, token: &str) -> ApiResult<AuthCtx> {
        let now = self.clock.now();
        let db = self.db.lock().unwrap();
        let row: Option<(String, String, String, i64, i64, Option<i64>)> = db
            .query_row(
                "SELECT id, account_id, device_row_id, expires_at, absolute_expires_at, revoked_at FROM session WHERE token_hash = ?1",
                params![self.token_hash(token)],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
            )
            .optional()?;
        let (sid, acc, dev, exp, abs, revoked) = row.ok_or_else(|| ApiError::new(401, "session_invalid", "phien khong hop le"))?;
        if revoked.is_some() {
            return Err(ApiError::new(401, "session_invalid", "phien da bi thu hoi"));
        }
        if now >= exp || now >= abs {
            return Err(ApiError::new(401, "session_expired", "phien het han"));
        }
        let status: String = db.query_row("SELECT status FROM account WHERE id = ?1", params![acc], |r| r.get(0))?;
        if status != "active" {
            return Err(ApiError::new(403, "account_locked", "tai khoan dang bi khoa"));
        }
        // cuon 30 ngay, co tran tuyet doi 90 ngay
        db.execute(
            "UPDATE session SET expires_at = ?1 WHERE id = ?2",
            params![(now + self.cfg.session_ttl).min(abs), sid],
        )?;
        db.execute("UPDATE device SET last_seen_at = ?1 WHERE id = ?2", params![now, dev])?;
        Ok(AuthCtx { account_id: acc, device_row_id: dev, session_id: sid })
    }

    // ---------- tai khoan ----------

    pub fn account_view(&self, ctx: &AuthCtx) -> ApiResult<Value> {
        self.expire_stale()?;
        let now = self.clock.now();
        let db = self.db.lock().unwrap();
        let (email, plan, terms): (String, String, String) = db.query_row(
            "SELECT email, plan, terms_version FROM account WHERE id = ?1",
            params![ctx.account_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        let (total, used, reserved): (i64, i64, i64) = db.query_row(
            "SELECT total_seconds, used_seconds, reserved_seconds FROM quota_cycle WHERE account_id = ?1 ORDER BY cycle_start DESC LIMIT 1",
            params![ctx.account_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        let cur: String = db.query_row("SELECT device_id FROM device WHERE id = ?1", params![ctx.device_row_id], |r| r.get(0))?;
        let mut st = db.prepare(
            "SELECT device_id, name, last_seen_at FROM device WHERE account_id = ?1 AND revoked_at IS NULL ORDER BY last_seen_at DESC",
        )?;
        let devices = st
            .query_map(params![ctx.account_id], |r| {
                let id: String = r.get(0)?;
                Ok(json!({"device_id": id, "name": r.get::<_, String>(1)?, "last_seen_at": r.get::<_, i64>(2)?, "current": id == cur}))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let active_lease: i64 = db.query_row(
            "SELECT COUNT(*) FROM lease WHERE account_id = ?1 AND state = 'active'",
            params![ctx.account_id],
            |r| r.get(0),
        )?;
        Ok(json!({
            "email": email, "plan": plan, "terms_version": terms, "updated_at": now,
            "quota": {"total_seconds": total, "used_seconds": used, "reserved_seconds": reserved,
                      "remaining_seconds": (total - used - reserved).max(0)},
            "devices": devices, "active_lease": active_lease > 0,
            "blocked_v1": crate::switches::blocked_v1(&db, &self.cfg).effective(),
            "internal_access": crate::internal::account_is_internal(&db, &self.cfg, &ctx.account_id),
            "backend": match self.cfg.lease_backend { LeaseBackend::Simulated => "simulated", LeaseBackend::Real => "real" },
        }))
    }

    pub fn sign_out(&self, ctx: &AuthCtx, all_devices: bool) -> ApiResult<()> {
        let now = self.clock.now();
        let db = self.db.lock().unwrap();
        if all_devices {
            db.execute(
                "UPDATE session SET revoked_at = ?1, revoke_reason = 'signout_all' WHERE account_id = ?2 AND revoked_at IS NULL",
                params![now, ctx.account_id],
            )?;
        } else {
            db.execute(
                "UPDATE session SET revoked_at = ?1, revoke_reason = 'signout' WHERE id = ?2 AND revoked_at IS NULL",
                params![now, ctx.session_id],
            )?;
        }
        Ok(())
    }

    pub fn remove_device(&self, ctx: &AuthCtx, device_id: &str) -> ApiResult<()> {
        let now = self.clock.now();
        let mut g = self.db.lock().unwrap();
        let tx = g.transaction()?;
        if !Self::revoke_device(&tx, &ctx.account_id, device_id, now)? {
            return Err(ApiError::new(404, "device_not_found", "khong co thiet bi nay"));
        }
        tx.commit()?;
        Ok(())
    }

    /// Buoc dang nhap Google MOI de xoa tai khoan; `sub` phai trung tai khoan dang xoa (AC-B23.1).
    /// Khong tao phien moi va khong dung phien cu.
    pub fn delete_reauth(&self, ctx: &AuthCtx, id_token: &str, nonce: &str) -> ApiResult<Value> {
        let now = self.clock.now();
        let claims = idtoken::verify(id_token, &self.cfg, now, nonce, &self.jwks)?;
        let mut g = self.db.lock().unwrap();
        let tx = g.transaction()?;
        let (used, _, _) = Self::load_nonce(&tx, nonce, now)?;
        if used.is_some() {
            return Err(ApiError::new(400, "nonce_used", "nonce da duoc dung"));
        }
        let sub: String = tx.query_row("SELECT google_sub FROM account WHERE id = ?1", params![ctx.account_id], |r| r.get(0))?;
        if sub != claims.sub {
            return Err(ApiError::new(403, "wrong_account", "tai khoan Google khong trung tai khoan dang xoa"));
        }
        tx.execute("UPDATE auth_nonce SET used_at = ?1 WHERE nonce = ?2", params![now, nonce])?;
        tx.execute("UPDATE account SET delete_reauth_until = ?1 WHERE id = ?2", params![now + 300, ctx.account_id])?;
        tx.commit()?;
        Ok(json!({"ok": true, "expires_in": 300}))
    }

    /// Xoa tai khoan (US-B23). Giu lai duy nhat ban bam co muoi trong `trial_ledger` (AC-B23.3).
    /// Khong goi Google (AC-B23.5): may chu khong giu token Google nen khong co gi de thu hoi.
    pub fn delete_account(&self, ctx: &AuthCtx) -> ApiResult<Value> {
        self.expire_stale()?;
        let now = self.clock.now();
        let mut g = self.db.lock().unwrap();
        let tx = g.transaction()?;
        let until: Option<i64> = tx.query_row("SELECT delete_reauth_until FROM account WHERE id = ?1", params![ctx.account_id], |r| r.get(0))?;
        if until.is_none_or(|u| u < now) {
            return Err(ApiError::new(403, "reauth_required", "can dang nhap Google lai de xoa"));
        }
        // dong so cac lease dang chay roi go lien ket voi nguoi (so cai con lai an danh, AC-B15.3)
        let active: Vec<String> = {
            let mut st = tx.prepare("SELECT id FROM lease WHERE account_id = ?1 AND state = 'active'")?;
            let rows = st.query_map(params![ctx.account_id], |r| r.get(0))?.collect::<Result<Vec<_>, _>>()?;
            rows
        };
        for id in active {
            crate::lease::settle(&tx, &self.cfg, &id, now, "account_deleted", None)?;
        }
        tx.execute("UPDATE lease SET account_id = NULL, device_id = NULL WHERE account_id = ?1", params![ctx.account_id])?;
        tx.execute("DELETE FROM session WHERE account_id = ?1", params![ctx.account_id])?;
        tx.execute("DELETE FROM device WHERE account_id = ?1", params![ctx.account_id])?;
        tx.execute("DELETE FROM quota_cycle WHERE account_id = ?1", params![ctx.account_id])?;
        tx.execute("DELETE FROM auth_nonce WHERE account_id = ?1", params![ctx.account_id])?;
        for t in ["usage_day", "cap_hit", "cap_override", "lease_request"] {
            tx.execute(&format!("DELETE FROM {t} WHERE account_id = ?1"), params![ctx.account_id])?;
        }
        tx.execute("DELETE FROM account WHERE id = ?1", params![ctx.account_id])?;
        tx.commit()?;
        Ok(json!({"deleted": true}))
    }

    // ---------- thao tac quan tri (khong lo ra HTTP) ----------

    pub fn admin_lock(&self, account_id: &str, locked: bool) -> ApiResult<()> {
        let db = self.db.lock().unwrap();
        db.execute("UPDATE account SET status = ?1 WHERE id = ?2", params![if locked { "locked" } else { "active" }, account_id])?;
        Ok(())
    }

    /// Cap them gio bang tay (spec: quan tri vien cap them gio). Chi dung trong kiem thu / van hanh noi bo.
    pub fn admin_grant_seconds(&self, account_id: &str, seconds: i64) -> ApiResult<()> {
        let db = self.db.lock().unwrap();
        db.execute(
            "UPDATE quota_cycle SET total_seconds = total_seconds + ?1 WHERE account_id = ?2",
            params![seconds, account_id],
        )?;
        Ok(())
    }

    pub fn account_id_by_sub(&self, sub: &str) -> Option<String> {
        let db = self.db.lock().unwrap();
        db.query_row("SELECT id FROM account WHERE google_sub = ?1", params![sub], |r| r.get(0)).optional().ok().flatten()
    }
}
