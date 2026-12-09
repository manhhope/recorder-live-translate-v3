//! API lease GIA LAP (R-1): `/v1/lease`, `/heartbeat`, `/renew`, `/end`, kem han muc ghi am (lop 3 chong quen tat phien).
//!
//! Khoa tra ve la KHOA GIA do may chu tu sinh, ws_url tro vao ten mien `.invalid`. Khong co dong ma nao
//! goi nha cung cap that, khong co khoa goc trong ma (ADR-26 muc 12). `blocked_v1` chan duong that.
//!
//! Do dem thanh toan (R-2, bao thu): luot bi tinh `min(reserved, max(may chu quan sat, app bao))`.
//! Het han nhip tim: tinh den `nhip cuoi + TTL`, tuc khong bao gio it hon nhung gi may chu thay.
//!
//! Han muc ngay/thang (spec US-QT07..QT10): moi nhip tim, gia han va luc dong lease deu cong PHAN CHENH cua so giay da tinh
//! (`max(may chu thay, app bao)`, tang don dieu) vao `usage_day`. Phan giu cho cua lease = `min(L_max, con lai + 60)` nen
//! cat cung khi het han muc vuot khong qua 60 giay (dung sai AC-B06.6).

use crate::caps::{self, Limits};
use crate::config::{Config, LeaseBackend};
use crate::service::{ApiError, ApiResult, AuthCtx, Service};
use crate::internal;
use crate::soniox::{self, IssueError, SonioxHttpIssuer, TempKeyIssuer, TempKeyRequest};
use crate::util::random_hex;
use rusqlite::{params, Connection, OptionalExtension, Transaction};
use serde_json::{json, Value};

const SIM_WS_URL: &str = "wss://stt.simulated.invalid/v1/stream";
/// Khoa cua `/lease` va noi lai thuong: song 60 giay (ADR muc 15.1).
const SIM_KEY_TTL: i64 = 60;
/// Khoa gia han som song `M_renew + 60` = 660 giay (ADR muc 19.1).
pub const EARLY_KEY_TTL: i64 = 660;
const SIM_REGION: &str = "sim-eu";
/// Server bao `should_renew` khi lease con khong qua 600 giay (ADR muc 19.1).
pub const SHOULD_RENEW_AT: i64 = 600;
/// Cua so gia han som: 600 giay cong toi da 30 giay jitter cua app.
const EARLY_WINDOW: i64 = 630;
/// Dung sai cat cung (AC-B06.6, AC-QT09.1).
pub const TOLERANCE: i64 = 60;
/// Lease cu het han khong qua 3600 giay thi duoc noi lai bang `resume_of_lease_id` (ADR muc 19.4).
const RESUME_WINDOW: i64 = 3600;
const MAX_REQUEST_ID: usize = 64;
const MAX_CACHED_GRANTS: usize = 4096;

/// Noi cap khoa cho mot yeu cau lease.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    /// Khoa gia `sim_...`, ws_url `.invalid`.
    Simulated,
    /// Che do test noi bo: khoa Soniox tam that cua chu.
    Internal,
}

struct LeaseRow {
    account_id: Option<String>,
    reserved: i64,
    reported: i64,
    started_at: i64,
    state: String,
    charged: i64,
    end_reason: Option<String>,
    reconnects: i64,
    accounted: i64,
    over: i64,
}

fn load(c: &Connection, id: &str) -> ApiResult<Option<LeaseRow>> {
    Ok(c
        .query_row(
            "SELECT account_id, reserved_seconds, reported_seconds, started_at, state, charged_seconds, end_reason, reconnect_count,
                    accounted_seconds, over_quota_seconds
             FROM lease WHERE id = ?1",
            params![id],
            |r| {
                Ok(LeaseRow {
                    account_id: r.get(0)?,
                    reserved: r.get(1)?,
                    reported: r.get(2)?,
                    started_at: r.get(3)?,
                    state: r.get(4)?,
                    charged: r.get(5)?,
                    end_reason: r.get(6)?,
                    reconnects: r.get(7)?,
                    accounted: r.get(8)?,
                    over: r.get(9)?,
                })
            },
        )
        .optional()?)
}

/// Cong phan chenh so giay da tinh vao `usage_day` (ngay UTC cua `at`), cap nhat `over_quota_seconds`, tra ve cac han muc
/// SAU khi cong. `acc` la tong so giay da tinh cua lease (bi ep tang don dieu).
fn progress(tx: &Transaction, cfg: &Config, l: &LeaseRow, lease_id: &str, acc: i64, at: i64, now: i64) -> ApiResult<Option<Limits>> {
    let Some(account) = &l.account_id else { return Ok(None) };
    let acc = acc.max(l.accounted);
    let delta = acc - l.accounted;
    if delta > 0 {
        tx.execute(
            "INSERT INTO usage_day (account_id, day, seconds, over_seconds) VALUES (?1,?2,?3,0)
             ON CONFLICT(account_id, day) DO UPDATE SET seconds = seconds + ?3",
            params![account, caps::day_of(at), delta],
        )?;
    }
    let lim = caps::limits(tx, cfg, account, now, Some((l.reserved, acc)))?;
    let over = lim.items.iter().map(|x| (x.used - x.total).max(0)).max().unwrap_or(0).max(l.over);
    if over > l.over {
        tx.execute(
            "INSERT INTO usage_day (account_id, day, seconds, over_seconds) VALUES (?1,?2,0,?3)
             ON CONFLICT(account_id, day) DO UPDATE SET over_seconds = over_seconds + ?3",
            params![account, caps::day_of(now), over - l.over],
        )?;
    }
    if delta > 0 || over > l.over {
        tx.execute("UPDATE lease SET accounted_seconds = ?1, over_quota_seconds = ?2 WHERE id = ?3", params![acc, over, lease_id])?;
    }
    Ok(Some(lim))
}

/// Dong so mot lease dang chay: tinh thoi gian bao thu, tra phan giu cho, cong vao `used` va `usage_day`.
pub(crate) fn settle(tx: &Transaction, cfg: &Config, id: &str, now: i64, reason: &str, server_obs: Option<i64>) -> ApiResult<i64> {
    let l = load(tx, id)?.ok_or_else(|| ApiError::new(404, "lease_not_found", "khong co lease"))?;
    if l.state != "active" {
        return Ok(l.charged);
    }
    let obs = server_obs.unwrap_or(now - l.started_at).max(0);
    let charged = obs.max(l.reported).max(l.accounted).min(l.reserved);
    // so giay con lai duoc tinh vao ngay cua thoi diem luong that su dung (khong phai luc quet)
    let at = (l.started_at + obs).min(now);
    progress(tx, cfg, &l, id, charged, at, now)?;
    tx.execute(
        "UPDATE lease SET state = ?1, end_reason = ?2, charged_seconds = ?3, provider_seconds = reported_seconds, ended_at = ?4 WHERE id = ?5",
        params![if reason == "heartbeat_ttl" { "expired" } else { "ended" }, reason, charged, now, id],
    )?;
    if let Some(acc) = &l.account_id {
        tx.execute(
            "UPDATE quota_cycle SET used_seconds = used_seconds + ?1, reserved_seconds = MAX(0, reserved_seconds - ?2)
             WHERE account_id = ?3 AND cycle_start = (SELECT MAX(cycle_start) FROM quota_cycle WHERE account_id = ?3)",
            params![charged, l.reserved, acc],
        )?;
    }
    if reason == "heartbeat_ttl" {
        tx.execute(
            "INSERT INTO usage_adjustment (id, lease_id, delta_seconds, source, created_at) VALUES (?1,?2,?3,'ttl',?4)",
            params![random_hex::<8>(), id, charged - l.reported, now],
        )?;
    }
    Ok(charged)
}

fn sim_grant(lease_id: &str, expires_in: i64, now: i64, max_session: i64) -> Value {
    json!({
        "lease_id": lease_id,
        "ws_url": SIM_WS_URL,
        "auth": format!("sim_{}", random_hex::<20>()),
        "expires_at": now + expires_in,
        "expires_in_seconds": expires_in,
        "max_session_seconds": max_session,
        "region": SIM_REGION,
        "simulated": true,
    })
}

/// `request_id` do app sinh (UUID): chi cho phep ky tu an toan, toi da 64.
fn check_request_id(rid: Option<&str>) -> ApiResult<Option<&str>> {
    match rid.map(str::trim).filter(|s| !s.is_empty()) {
        None => Ok(None),
        Some(r) if r.len() <= MAX_REQUEST_ID && r.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') => Ok(Some(r)),
        Some(_) => Err(ApiError::new(400, "bad_request", "request_id khong hop le")),
    }
}

/// Ly do dong lease khi het phan giu cho: han muc ngay/thang hay goi.
fn quota_reason(kind: &str) -> &'static str {
    match kind {
        "day" => "cap_day",
        "month" => "cap_month",
        _ => "quota",
    }
}

fn reported_decreased(given: i64, stored: i64) -> ApiError {
    ApiError::new(422, "reported_decreased", "reported_seconds la so tich luy, khong duoc giam").with(json!({"reported_seconds": stored, "got": given}))
}

/// Tham so gia han: `request_id` (idempotent) va `resume_of_lease_id` (noi lai sau khi may chu chet).
#[derive(Debug, Default, Clone, Copy)]
pub struct RenewReq<'a> {
    pub request_id: Option<&'a str>,
    pub resume_of: Option<&'a str>,
}

impl Service {
    /// Cong vao API lease (sau xac thuc, truoc moi viec khac). Tra noi cap khoa cho yeu cau nay.
    ///
    /// - backend gia: ai cung nhan khoa gia (hanh vi cu);
    /// - backend that + `blocked_v1` TAT: duong thuong mai CHUA cai dat (501);
    /// - backend that + `blocked_v1` BAT (mac dinh): chan moi nguoi (403), TRU tai khoan noi bo, tuc la `email_verified`
    ///   VA email nam trong file `RLT_INTERNAL_ALLOWLIST_FILE` (doc lai o moi lan goi). Tai khoan noi bo nhan khoa Soniox
    ///   tam that cua chu va van chiu han muc lop 3.
    ///
    /// `log`: ghi nhat ky kiem toan (chi o `POST /v1/lease` de khong ngap nhat ky bang nhip tim cua nguoi bi chan).
    fn gate(&self, ctx: &AuthCtx, log: bool) -> ApiResult<Mode> {
        match self.cfg.lease_backend {
            LeaseBackend::Simulated => Ok(Mode::Simulated),
            LeaseBackend::Real if !self.blocked_v1_effective() => Err(ApiError::new(501, "real_backend_not_implemented", "duong cap lease that chua duoc cai dat")),
            LeaseBackend::Real => self.internal_gate(ctx, log),
        }
    }

    /// `blocked_v1` hieu luc = bien moi truong HOAC cong tac CSDL HOAC tep co (khong doc duoc thi coi la bat).
    pub(crate) fn blocked_v1_effective(&self) -> bool {
        let db = self.db.lock().unwrap();
        crate::switches::blocked_v1(&db, &self.cfg).effective()
    }

    /// Chan khi cong tac dung toan bo da dat tu muc `min_level` tro len (M1 chan lease moi, M2 chan them gia han).
    /// Doc TRONG giao dich/khoa CSDL cua nguoi goi de khong lot qua giua luc admin bam dung (ADR-27 muc 12.6).
    fn check_paused(conn: &Connection, cfg: &Config, min_level: i64) -> ApiResult<()> {
        if crate::switches::pause_level(conn, cfg) >= min_level {
            return Err(ApiError::new(503, "service_paused", "dich vu tam dung nhan phien moi, thu lai sau")
                .with(json!({"retry_after_seconds": 60, "retry_after": 60})));
        }
        Ok(())
    }

    fn internal_gate(&self, ctx: &AuthCtx, log: bool) -> ApiResult<Mode> {
        let row: Option<(String, i64)> = {
            let db = self.db.lock().unwrap();
            db.query_row("SELECT email, email_verified FROM account WHERE id = ?1", params![ctx.account_id], |r| Ok((r.get(0)?, r.get(1)?))).optional()?
        };
        let blocked = || {
            ApiError::new(
                403,
                "blocked_v1",
                "cap lease that dang bi chan (blocked_v1) cho den khi co van ban dong y cua nha cung cap (V-1)",
            )
        };
        let Some((email, verified)) = row else { return Err(blocked()) };
        let who = internal::mask_email(&self.cfg.pepper, &email);
        let deny = |reason: &str, e: ApiError| {
            if log {
                self.audit_line(format!("internal deny reason={reason} acct={who}"));
            }
            e
        };
        if verified != 1 {
            return Err(deny("email_unverified", ApiError::new(403, "email_unverified", "email chua duoc xac minh nen chua dung duoc che do test noi bo")));
        }
        if !internal::is_allowed(self.cfg.internal_allowlist_file.as_deref(), &email) {
            return Err(deny("not_listed", blocked()));
        }
        // cong tac khan cap: tat thi KHONG cap/gia han khoa Soniox that cho bat ky ai (ke ca tai khoan trong danh sach)
        if !self.cfg.soniox_issue_enabled {
            return Err(deny("issue_disabled", ApiError::new(403, "soniox_issue_disabled", "cap khoa Soniox that dang tat (RLT_SONIOX_ISSUE_ENABLED)")));
        }
        if self.key_issuer.is_none() && self.cfg.soniox_api_key.is_none() {
            return Err(deny(
                "key_missing",
                ApiError::new(503, "internal_key_not_configured", "may chu chua nap khoa Soniox cua chu (RLT_SONIOX_API_KEY_FILE)"),
            ));
        }
        if log {
            self.audit_line(format!("internal allow acct={who}"));
        }
        Ok(Mode::Internal)
    }

    /// Ghi mot dong kiem toan (email da che) ra stderr va vong nho gioi han 256 dong.
    fn audit_line(&self, line: String) {
        eprintln!("[internal] {line}");
        let mut q = self.audit.lock().unwrap();
        if q.len() >= 256 {
            q.pop_front();
        }
        q.push_back(line);
    }

    /// Tao khoa cho yeu cau: khoa gia, hoac khoa Soniox tam that (che do noi bo). Khoa that KHONG bao gio vao nhat ky/CSDL.
    fn grant_for(&self, mode: Mode, lease_id: &str, expires_in: i64, now: i64, max_session: i64) -> ApiResult<Value> {
        if mode == Mode::Simulated {
            return Ok(sim_grant(lease_id, expires_in, now, max_session));
        }
        // tran cung moi khoa Soniox that: khong bao gio xin Soniox qua soniox_max_session_seconds
        let max_session = max_session.min(self.cfg.soniox_max_session_seconds);
        let req = TempKeyRequest { client_reference_id: lease_id.to_string(), expires_in_seconds: expires_in, max_session_duration_seconds: max_session.max(1) };
        let res = match (&self.key_issuer, &self.cfg.soniox_api_key) {
            (Some(i), _) => i.issue(&req),
            (None, Some(k)) => SonioxHttpIssuer::production(k.clone()).issue(&req),
            (None, None) => Err(IssueError::NotConfigured),
        };
        let key = res.map_err(|e| match e {
            IssueError::NotConfigured => ApiError::new(503, "internal_key_not_configured", "may chu chua nap khoa Soniox cua chu"),
            IssueError::Unavailable => ApiError::new(502, "soniox_unavailable", "khong cap duoc khoa tam, thu lai sau").with(json!({"retry_after": 10})),
            IssueError::Rejected(_) => ApiError::new(502, "soniox_rejected", "Soniox tu choi yeu cau cap khoa tam (kiem tra khoa goc cua chu)"),
        })?;
        Ok(json!({
            "lease_id": lease_id,
            "ws_url": soniox::SONIOX_WS_URL,
            "auth": key,
            "expires_at": now + expires_in,
            "expires_in_seconds": expires_in,
            "max_session_seconds": max_session,
            "region": "soniox",
            "simulated": false,
            "internal": true,
        }))
    }

    /// Gioi han tan suat API lease theo tai khoan (va toan cuc): chan app loi vong lap, khong chan nhip tim binh thuong.
    fn api_rate(&self, account_id: &str) -> ApiResult<()> {
        let now = self.clock.now();
        let r = self.lease_api_limiter.lock().unwrap().check(account_id, now, self.cfg.lease_api_per_min, self.cfg.lease_api_global_per_min);
        r.map_err(|_| ApiError::new(429, "rate_limited", "qua nhieu yeu cau lease").with(json!({"retry_after": 30})))
    }

    fn cache_grant(&self, account_id: &str, request_id: &str, grant: &Value, valid_until: i64, now: i64) {
        let mut m = self.grants.lock().unwrap();
        if m.len() >= MAX_CACHED_GRANTS {
            m.retain(|_, (_, until)| *until > now);
        }
        if m.len() < MAX_CACHED_GRANTS {
            m.insert((account_id.to_string(), request_id.to_string()), (grant.clone(), valid_until));
        }
    }

    fn cached_grant(&self, account_id: &str, request_id: &str, now: i64) -> Option<Value> {
        let m = self.grants.lock().unwrap();
        m.get(&(account_id.to_string(), request_id.to_string())).filter(|(_, until)| *until > now).map(|(g, _)| g.clone())
    }

    /// Dong cac lease het nhip tim hoac het phan giu cho. Goi dinh ky va truoc moi thao tac lease.
    ///
    /// An han sau khoi dong (ADR muc 19.2): trong `2 x TTL` giay dau sau khi may chu len, lease co nhip cuoi TRUOC luc
    /// may chu len khong bi dong vi TTL, vi im lang cua app co the do chinh may chu chet.
    pub fn expire_stale(&self) -> ApiResult<usize> {
        let now = self.clock.now();
        let ttl = self.cfg.heartbeat_ttl;
        let in_grace = now < self.started_at + 2 * ttl;
        let mut g = self.db.lock().unwrap();
        let tx = g.transaction()?;
        type Row = (String, Option<String>, i64, i64, Option<i64>, String);
        let rows: Vec<Row> = {
            let mut st = tx.prepare("SELECT id, account_id, reserved_seconds, started_at, last_heartbeat_at, limit_kind FROM lease WHERE state = 'active'")?;
            let v = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)))?.collect::<Result<Vec<_>, _>>()?;
            v
        };
        let mut n = 0;
        for (id, account, reserved, started, hb, kind) in rows {
            let last = hb.unwrap_or(started);
            if last + ttl < now && !(in_grace && last < self.started_at) {
                settle(&tx, &self.cfg, &id, now, "heartbeat_ttl", Some(last + ttl - started))?;
                n += 1;
            } else if now - started >= reserved {
                settle(&tx, &self.cfg, &id, now, quota_reason(&kind), Some(reserved))?;
                if let Some(a) = &account {
                    caps::record_hit(&tx, a, &kind, now)?;
                }
                n += 1;
            }
        }
        tx.commit()?;
        Ok(n)
    }

    pub fn sweep(&self) -> usize {
        self.expire_stale().unwrap_or(0)
    }

    pub fn start_lease(&self, ctx: &AuthCtx) -> ApiResult<Value> {
        self.start_lease_with(ctx, None)
    }

    /// Xin lease moi. `request_id` (neu co) lam viec xin lai cung khoa khi phan hoi bi mat (idempotent).
    pub fn start_lease_with(&self, ctx: &AuthCtx, request_id: Option<&str>) -> ApiResult<Value> {
        self.start_lease_client(ctx, request_id, None, None)
    }

    /// Nhu `start_lease_with`, them nen tang va phien ban app (neu app gui) de ghi nhan thiet bi va chan duoi `required_min` (M6).
    pub fn start_lease_client(&self, ctx: &AuthCtx, request_id: Option<&str>, platform: Option<&str>, app_version: Option<&str>) -> ApiResult<Value> {
        let mode = self.gate(ctx, true)?;
        {
            let db = self.db.lock().unwrap();
            crate::appconfig::check_new_lease(&db, &ctx.device_row_id, platform, app_version, self.clock.now())?;
        }
        let rid = check_request_id(request_id)?;
        self.api_rate(&ctx.account_id)?;
        self.expire_stale()?;
        let now = self.clock.now();
        let mut g = self.db.lock().unwrap();
        self.create_lease(&mut g, ctx, now, rid, None, mode)
    }

    /// Tao mot lease moi (xin moi hoac noi lai). Tu mo giao dich va luon commit truoc khi tra loi, ke ca loi han muc
    /// (de ghi duoc `cap_hit`).
    fn create_lease(&self, conn: &mut Connection, ctx: &AuthCtx, now: i64, rid: Option<&str>, resume_of: Option<&str>, mode: Mode) -> ApiResult<Value> {
        let tx = conn.transaction()?;
        Self::check_paused(&tx, &self.cfg, 1)?;
        if !crate::appconfig::feature_enabled(&tx, "lease_issue") {
            return Err(ApiError::new(503, "feature_disabled", "cap lease moi dang tat tam thoi").with(json!({"retry_after_seconds": 60, "retry_after": 60, "feature": "lease_issue"})));
        }
        if let Some(rid) = rid {
            let prev: Option<String> = tx
                .query_row("SELECT lease_id FROM lease_request WHERE account_id = ?1 AND request_id = ?2", params![ctx.account_id, rid], |r| r.get(0))
                .optional()?;
            if let Some(prev_id) = prev {
                let active = load(&tx, &prev_id)?.is_some_and(|l| l.state == "active");
                if let (true, Some(mut g)) = (active, self.cached_grant(&ctx.account_id, rid, now)) {
                    g["replayed"] = json!(true);
                    return Ok(g);
                }
            }
        }
        // han muc theo goi nam o hang `lease`; noi lai khong tinh vao 6 lan moi gio (ADR muc 19.4)
        let per_hour: i64 = tx.query_row(
            "SELECT COUNT(*) FROM lease WHERE account_id = ?1 AND started_at > ?2 AND resume_of IS NULL",
            params![ctx.account_id, now - 3600],
            |r| r.get(0),
        )?;
        if per_hour >= self.cfg.rate_per_hour && resume_of.is_none() {
            return Err(ApiError::new(429, "rate_limited", "qua nhieu lease trong mot gio").with(json!({"retry_after": 600})));
        }
        let per_min: i64 = tx.query_row("SELECT COUNT(*) FROM lease WHERE started_at > ?1", params![now - 60], |r| r.get(0))?;
        if per_min >= self.cfg.rate_global_per_min {
            return Err(ApiError::new(429, "rate_limited", "he thong dang qua tai").with(json!({"retry_after": 30})));
        }
        let active: Option<String> = tx
            .query_row("SELECT id FROM lease WHERE account_id = ?1 AND state = 'active'", params![ctx.account_id], |r| r.get(0))
            .optional()?;
        if let Some(id) = active {
            return Err(ApiError::new(409, "lease_active", "tai khoan dang co mot phien dang chay").with(json!({"lease_id": id})));
        }
        let lim = caps::limits(&tx, &self.cfg, &ctx.account_id, now, None)?;
        let remaining = lim.remaining();
        if remaining <= 0 {
            let b = *lim.binding();
            caps::record_hit(&tx, &ctx.account_id, b.kind, now)?;
            tx.commit()?;
            return Err(caps::cap_error(&b));
        }
        // tran dong thoi toan he thong: cap khi dang < tran - 1 (ADR muc 5, tran 10, cap o 9)
        let live: i64 = tx.query_row("SELECT COUNT(*) FROM lease WHERE state = 'active'", [], |r| r.get(0))?;
        if live >= self.cfg.stream_cap - 1 {
            // AC-AD09.2: ghi MOT dong thoi diem (khong tai khoan) de dashboard dem 24 gio; giu 30 ngay.
            tx.execute("DELETE FROM capacity_event WHERE at < ?1", params![now - 30 * 86_400])?;
            tx.execute("INSERT INTO capacity_event (at) VALUES (?1)", params![now])?;
            tx.commit()?;
            return Err(ApiError::new(503, "capacity_full", "he thong dang day, thu lai sau").with(json!({"retry_after": 30})));
        }
        if mode == Mode::Internal {
            let internal_live: i64 = tx.query_row("SELECT COUNT(*) FROM lease WHERE state = 'active' AND backend = 'internal'", [], |r| r.get(0))?;
            if internal_live >= self.cfg.soniox_max_concurrent {
                return Err(ApiError::new(503, "soniox_capacity", "da dat tran lease Soniox dong thoi, thu lai sau").with(json!({"retry_after": 30})));
            }
        }
        let by_cap = remaining + 60;
        let lease_max = if mode == Mode::Internal { self.cfg.lease_max_seconds.min(self.cfg.soniox_max_session_seconds) } else { self.cfg.lease_max_seconds };
        let reservation = by_cap.min(lease_max);
        let limit_kind = if by_cap < lease_max { lim.binding().kind } else { "lmax" };
        let opaque: String = tx.query_row("SELECT opaque_ref FROM account WHERE id = ?1", params![ctx.account_id], |r| r.get(0))?;
        // lease id cung la client_reference_id gui Soniox: lease noi bo mang tien to `internal:` de tach chi phi
        let lease_id = match mode {
            Mode::Simulated => format!("{opaque}:{}", random_hex::<8>()),
            Mode::Internal => format!("{}{opaque}:{}", soniox::INTERNAL_PREFIX, random_hex::<8>()),
        };
        let grant = self.grant_for(mode, &lease_id, SIM_KEY_TTL, now, reservation)?;
        // chi khoa gia moi co tien to luu duoc; khoa that khong bao gio duoc luu, ke ca mot phan
        let key_prefix: String = match mode {
            Mode::Simulated => grant["auth"].as_str().unwrap_or("").chars().take(8).collect(),
            Mode::Internal => "-".into(),
        };
        let (backend, usage_type) = match mode {
            Mode::Simulated => ("simulated", "simulated"),
            Mode::Internal => ("internal", soniox::INTERNAL_USAGE_TYPE),
        };
        let device_id: String = tx.query_row("SELECT device_id FROM device WHERE id = ?1", params![ctx.device_row_id], |r| r.get(0))?;
        tx.execute(
            "INSERT INTO lease (id, account_id, device_id, reserved_seconds, charged_seconds, provider_seconds, provisional_seconds,
                                reported_seconds, reconnect_count, state, backend, key_prefix, started_at, last_heartbeat_at,
                                limit_kind, resume_of, usage_type)
             VALUES (?1,?2,?3,?4,0,0,0,0,0,'active',?9,?5,?6,?6,?7,?8,?10)",
            params![lease_id, ctx.account_id, device_id, reservation, key_prefix, now, limit_kind, resume_of, backend, usage_type],
        )?;
        tx.execute(
            "UPDATE quota_cycle SET reserved_seconds = reserved_seconds + ?1
             WHERE account_id = ?2 AND cycle_start = (SELECT MAX(cycle_start) FROM quota_cycle WHERE account_id = ?2)",
            params![reservation, ctx.account_id],
        )?;
        if let Some(rid) = rid {
            tx.execute(
                "INSERT OR IGNORE INTO lease_request (account_id, request_id, kind, lease_id, reserved_added, expires_in, created_at)
                 VALUES (?1,?2,?3,?4,?5,?6,?7)",
                params![ctx.account_id, rid, if resume_of.is_some() { "resume" } else { "start" }, lease_id, reservation, SIM_KEY_TTL, now],
            )?;
        }
        tx.commit()?;
        let mut out = grant;
        out["heartbeat_interval_seconds"] = json!(60);
        out["heartbeat_ttl_seconds"] = json!(self.cfg.heartbeat_ttl);
        out["limit_kind"] = json!(limit_kind);
        out["resets_at"] = json!(lim.binding().resets_at);
        if let Some(old) = resume_of {
            out["resumed"] = json!(true);
            out["resume_of"] = json!(old);
        }
        if let Some(rid) = rid {
            self.cache_grant(&ctx.account_id, rid, &out, now + SIM_KEY_TTL, now);
        }
        Ok(out)
    }

    fn own_active(&self, tx: &Transaction, ctx: &AuthCtx, lease_id: &str) -> ApiResult<LeaseRow> {
        let l = load(tx, lease_id)?
            .filter(|l| l.account_id.as_deref() == Some(ctx.account_id.as_str()))
            .ok_or_else(|| ApiError::new(404, "lease_not_found", "khong co lease"))?;
        if l.state != "active" {
            return Err(ApiError::new(410, "lease_ended", "lease da ket thuc")
                .with(json!({"end_reason": l.end_reason, "charged_seconds": l.charged})));
        }
        Ok(l)
    }

    pub fn heartbeat(&self, ctx: &AuthCtx, lease_id: &str, reported: Option<i64>) -> ApiResult<Value> {
        self.gate(ctx, false)?;
        self.api_rate(&ctx.account_id)?;
        self.expire_stale()?;
        let now = self.clock.now();
        let mut g = self.db.lock().unwrap();
        let tx = g.transaction()?;
        let l = self.own_active(&tx, ctx, lease_id)?;
        if let Some(r) = reported {
            if r < l.reported {
                return Err(reported_decreased(r, l.reported));
            }
        }
        let elapsed = (now - l.started_at).max(0);
        let rep = reported.map_or(l.reported, |r| r.clamp(0, l.reserved)).max(l.reported);
        // so giay da tinh: max(may chu thay, app bao), tang don dieu, khong qua phan giu cho (R-2)
        let acc = elapsed.max(rep).min(l.reserved).max(l.accounted);
        tx.execute(
            "UPDATE lease SET last_heartbeat_at = ?1, reported_seconds = ?2, provisional_seconds = ?3 WHERE id = ?4",
            params![now, rep, elapsed, lease_id],
        )?;
        let lim = progress(&tx, &self.cfg, &l, lease_id, acc, now, now)?.ok_or_else(|| ApiError::new(404, "lease_not_found", "khong co lease"))?;
        let b = *lim.binding();
        let rem = b.remaining();
        let left = (l.reserved - elapsed).max(0);
        let after = rem - (l.reserved - acc);
        let mut out = json!({
            "ok": true,
            "lease_remaining_seconds": left,
            "heartbeat_ttl_seconds": self.cfg.heartbeat_ttl,
            "should_renew": left > 0 && left <= SHOULD_RENEW_AT && after > 0,
            "reported_seconds": rep,
        });
        if rem <= 0 {
            caps::record_hit(&tx, &ctx.account_id, b.kind, now)?;
        }
        // cat cung: vuot qua dung sai thi may chu dong lease (AC-QT09.1, AC-QT10.2)
        if -rem > TOLERANCE {
            let reason = quota_reason(b.kind);
            settle(&tx, &self.cfg, lease_id, now, reason, None)?;
            out["ended"] = json!(true);
            out["end_reason"] = json!(reason);
            out["lease_remaining_seconds"] = json!(0);
            out["should_renew"] = json!(false);
        }
        merge(&mut out, caps::status_fields(&lim));
        tx.commit()?;
        Ok(out)
    }

    /// Cap lai khoa gia cho CUNG lease. Khi lease sap het (con <= 630 giay) va con han muc thi day la GIA HAN SOM: giu them cho
    /// luong ke tiep va cap khoa song 660 giay. Neu khong thi chi noi lai luong hien tai, khong giu them cho.
    pub fn renew(&self, ctx: &AuthCtx, lease_id: &str) -> ApiResult<Value> {
        self.renew_with(ctx, lease_id, RenewReq::default())
    }

    pub fn renew_with(&self, ctx: &AuthCtx, lease_id: &str, req: RenewReq) -> ApiResult<Value> {
        let mode = self.gate(ctx, false)?;
        let rid = check_request_id(req.request_id)?;
        self.api_rate(&ctx.account_id)?;
        self.expire_stale()?;
        let now = self.clock.now();
        let mut g = self.db.lock().unwrap();
        Self::check_paused(&g, &self.cfg, 2)?;

        // gui lai cung request_id: tra cung khoa, khong giu cho them (ADR muc 19.1)
        if let Some(rid) = rid {
            let prev: Option<(String, i64, i64)> = g
                .query_row(
                    "SELECT lease_id, reserved_added, expires_in FROM lease_request WHERE account_id = ?1 AND request_id = ?2",
                    params![ctx.account_id, rid],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()?;
            if let Some((prev_id, added, expires_in)) = prev {
                if let Some(mut grant) = self.cached_grant(&ctx.account_id, rid, now) {
                    grant["replayed"] = json!(true);
                    return Ok(grant);
                }
                // mat bo nho (vd. may chu khoi dong lai): khoa cu khong con, cap khoa moi cho cung luot, KHONG giu cho them
                let l = load(&g, &prev_id)?
                    .filter(|l| l.account_id.as_deref() == Some(ctx.account_id.as_str()))
                    .ok_or_else(|| ApiError::new(404, "lease_not_found", "khong co lease"))?;
                if l.state != "active" {
                    return Err(ApiError::new(410, "lease_ended", "lease da ket thuc").with(json!({"end_reason": l.end_reason, "charged_seconds": l.charged})));
                }
                let left = (l.reserved - (now - l.started_at)).max(0);
                let mut out = self.grant_for(mode, &prev_id, expires_in, now, if added > 0 { added.min(left) } else { left })?;
                out["replayed"] = json!(true);
                out["reserved_added"] = json!(0);
                return Ok(out);
            }
        }

        // noi lai sau khi may chu chet: lease cu da dong thi mo lease moi, khong tinh vao 6 lan moi gio
        let target = req.resume_of.unwrap_or(lease_id);
        if let Some(old) = req.resume_of {
            let l = load(&g, old)?
                .filter(|l| l.account_id.as_deref() == Some(ctx.account_id.as_str()))
                .ok_or_else(|| ApiError::new(404, "lease_not_found", "khong co lease"))?;
            if l.state != "active" {
                let end = l.started_at + l.reserved;
                let resumable = !matches!(l.end_reason.as_deref(), Some("client") | Some("account_deleted"));
                if !resumable || now > end + RESUME_WINDOW {
                    return Err(ApiError::new(410, "lease_ended", "lease da ket thuc, khong noi lai duoc")
                        .with(json!({"end_reason": l.end_reason, "charged_seconds": l.charged, "resumable": false})));
                }
                return self.create_lease(&mut g, ctx, now, rid, Some(old), mode);
            }
        }

        let tx = g.transaction()?;
        let l = self.own_active(&tx, ctx, target)?;
        let elapsed = (now - l.started_at).max(0);
        let acc = elapsed.max(l.reported).min(l.reserved).max(l.accounted);
        let lim = progress(&tx, &self.cfg, &l, target, acc, now, now)?.ok_or_else(|| ApiError::new(404, "lease_not_found", "khong co lease"))?;
        let b = *lim.binding();
        let rem = b.remaining();
        if rem <= 0 {
            caps::record_hit(&tx, &ctx.account_id, b.kind, now)?;
            tx.commit()?;
            return Err(caps::cap_error(&b));
        }
        let renews: i64 = tx.query_row(
            "SELECT COUNT(*) FROM lease_request WHERE account_id = ?1 AND kind IN ('renew','early') AND created_at > ?2",
            params![ctx.account_id, now - 3600],
            |r| r.get(0),
        )?;
        if renews >= self.cfg.renew_per_hour {
            return Err(ApiError::new(429, "rate_limited", "qua nhieu lan gia han trong mot gio").with(json!({"retry_after": 600})));
        }
        let left = (l.reserved - elapsed).max(0);
        let after = rem - (l.reserved - acc);
        // lease Soniox that khong gia han som: tong so giay giu cho khong vuot tran cung
        let early = left <= EARLY_WINDOW && after > 0 && mode != Mode::Internal;
        let (grant, kind, added) = if early {
            // giu cho cho luong ke tiep: min(con lai - phan lease hien tai con dung duoc + 60, L_max)
            let by_cap = after + 60;
            let extra = by_cap.min(self.cfg.lease_max_seconds);
            let limit_kind = if by_cap < self.cfg.lease_max_seconds { lim.binding().kind } else { "lmax" };
            tx.execute(
                "UPDATE lease SET reserved_seconds = reserved_seconds + ?1, limit_kind = ?2, last_heartbeat_at = ?3 WHERE id = ?4",
                params![extra, limit_kind, now, target],
            )?;
            tx.execute(
                "UPDATE quota_cycle SET reserved_seconds = reserved_seconds + ?1
                 WHERE account_id = ?2 AND cycle_start = (SELECT MAX(cycle_start) FROM quota_cycle WHERE account_id = ?2)",
                params![extra, ctx.account_id],
            )?;
            let mut g = self.grant_for(mode, target, EARLY_KEY_TTL, now, extra)?;
            g["early"] = json!(true);
            (g, "early", extra)
        } else {
            tx.execute("UPDATE lease SET last_heartbeat_at = ?1, reconnect_count = reconnect_count + 1 WHERE id = ?2", params![now, target])?;
            let mut g = self.grant_for(mode, target, SIM_KEY_TTL, now, left.min(rem + 60))?;
            g["reconnect_count"] = json!(l.reconnects + 1);
            g["early"] = json!(false);
            (g, "renew", 0)
        };
        let expires_in = grant["expires_in_seconds"].as_i64().unwrap_or(SIM_KEY_TTL);
        tx.execute(
            "INSERT OR IGNORE INTO lease_request (account_id, request_id, kind, lease_id, reserved_added, expires_in, created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![ctx.account_id, rid.map_or_else(|| format!("auto-{}", random_hex::<8>()), str::to_string), kind, target, added, expires_in, now],
        )?;
        tx.commit()?;
        let mut out = grant;
        out["reserved_added"] = json!(added);
        out["resets_at"] = json!(b.resets_at);
        merge(&mut out, caps::status_fields(&lim));
        if let Some(rid) = rid {
            self.cache_grant(&ctx.account_id, rid, &out, now + expires_in, now);
        }
        Ok(out)
    }

    /// Ket thuc lease. Lap lai thi tra ket qua cu (idempotent).
    pub fn end_lease(&self, ctx: &AuthCtx, lease_id: &str, reported: Option<i64>) -> ApiResult<Value> {
        self.gate(ctx, false)?;
        self.api_rate(&ctx.account_id)?;
        self.expire_stale()?;
        let now = self.clock.now();
        let mut g = self.db.lock().unwrap();
        let tx = g.transaction()?;
        let l = load(&tx, lease_id)?
            .filter(|l| l.account_id.as_deref() == Some(ctx.account_id.as_str()))
            .ok_or_else(|| ApiError::new(404, "lease_not_found", "khong co lease"))?;
        let charged = if l.state == "active" {
            if let Some(r) = reported {
                if r < l.reported {
                    return Err(reported_decreased(r, l.reported));
                }
            }
            let rep = reported.map_or(l.reported, |r| r.clamp(0, l.reserved)).max(l.reported);
            tx.execute("UPDATE lease SET reported_seconds = ?1 WHERE id = ?2", params![rep, lease_id])?;
            settle(&tx, &self.cfg, lease_id, now, "client", None)?
        } else {
            l.charged
        };
        let lim = caps::limits(&tx, &self.cfg, &ctx.account_id, now, None)?;
        let over: i64 = tx.query_row("SELECT over_quota_seconds FROM lease WHERE id = ?1", params![lease_id], |r| r.get(0))?;
        tx.commit()?;
        let b = lim.binding();
        Ok(json!({
            "ended": true,
            "charged_seconds": charged,
            "remaining_seconds": lim.remaining().max(0),
            "cap_type": b.kind,
            "cap_total_seconds": b.total,
            "resets_at": b.resets_at,
            "over_quota_seconds": over,
        }))
    }
}

fn merge(dst: &mut Value, src: Value) {
    if let (Some(d), Value::Object(s)) = (dst.as_object_mut(), src) {
        for (k, v) in s {
            d.insert(k, v);
        }
    }
}
