//! Cac route GHI cua dashboard quan tri (M3): R14, R15, R16, R17, R18, R18b, R21, R32, R33, R34b, R35, R36, R51, R52, R54, R55, R71.
//!
//! Quy tac chung (ADR-27 muc 5, 12, 13, 14):
//! - Moi thay doi di qua `with_audit`: doi du lieu va dong audit nam trong MOT giao dich; audit loi thi huy ca thay doi.
//! - Kiem tra o tang diu: `dispatch` da lo Origin, CSRF, vai va nhip ghi. O day chi con ly do, cum tu xac nhan, gia tri.
//! - Loi nghiep vu tra TRONG `with_audit` (nen co dong `denied`/`error` va khong doi gi); loi dau vao (400) tra TRUOC khi mo giao dich.
//! - `with_audit` giu khoa CSDL suot ham dong: KHONG goi `svc.with_db` hay khoa lai ben trong.
//! - Tien chi di qua `money`; thoi gian tinh bang giay Unix, hien thi ISO UTC.

use super::audit::{with_audit, Actor, ActorRole, AuditAction, AuditDraft};
use super::money::{micro_to_usd, usd_to_micro};
use super::perms::{Perm, Role};
use super::read::{cost_micro, spend_row, usage_between, usd};
use super::server::{AdminRequest, AdminResponse};
use super::{iso_utc, AdminService, Principal};
use crate::caps::{day_of, days_from_civil, month_bounds_days, DAY};
use crate::lease::settle;
use crate::service::{normalize_email, ApiError, ApiResult};
use crate::switches;
use crate::Service;
use rusqlite::{params, Connection, OptionalExtension, Transaction};
use serde_json::{json, Map, Value};

/// Cum tu gõ de xac nhan (khop `admin-ui`). So sanh sau khi cat khoang trang hai dau.
pub const PHRASE_REVOKE_ALL: &str = "THU HỒI TẤT CẢ";
pub const PHRASE_PAUSE_HARD: &str = "NGẮT TẤT CẢ";
pub const PHRASE_BLOCKED_OFF: &str = "TẮT BLOCKED_V1";
pub const PHRASE_BUDGET_BLOCK: &str = "CHẶN NGAY";

/// He so tran cua admin so voi mac dinh (Q-AD3 = B). Trigger CSDL ep cung gia tri nay.
pub const ADMIN_QUOTA_MULTIPLIER: i64 = 2;

/// Giai han AC-AD09.5: ngat lease chi cat o may chu, khong cat luong Soniox da cap.
pub const LEASE_TERMINATE_NOTE: &str = "Ngắt ở server; luồng Soniox đã cấp tự hết hạn tối đa khoảng 61 phút sau lúc cấp";

pub(super) const REASON_MIN: usize = 5;
const REASON_MAX: usize = 500;
const AUDIT_LEASE_LIST_MAX: usize = 50;
const EXPORT_ROWS_MAX: i64 = 50_000;
pub(super) const TECH_DAY_MAX: i64 = 86_400;
pub(super) const TECH_MONTH_MAX: i64 = 2_678_400;

// ---------- tien ich ----------

pub(super) fn invalid(field: &str, msg: &str) -> ApiError {
    ApiError::new(400, "invalid_field", msg).with(json!({"field": field}))
}

pub(super) fn not_found() -> ApiError {
    ApiError::new(404, "not_found", "khong tim thay")
}

pub(super) fn principal(req: &AdminRequest) -> ApiResult<&Principal> {
    req.principal.as_ref().ok_or_else(|| ApiError::new(401, "session_expired", "phien het han hoac bi thu hoi"))
}

pub(super) fn param(req: &AdminRequest, name: &str) -> ApiResult<String> {
    req.params.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone()).ok_or_else(not_found)
}

pub(super) fn body(req: &AdminRequest) -> ApiResult<Map<String, Value>> {
    if req.body.is_empty() {
        return Ok(Map::new());
    }
    match serde_json::from_slice::<Value>(&req.body) {
        Ok(Value::Object(m)) => Ok(m),
        _ => Err(ApiError::new(400, "invalid_json", "than yeu cau phai la mot doi tuong JSON")),
    }
}

/// Chuoi tuy chon: thieu hoac rong -> `None`; sai kieu hoac qua dai -> `invalid_field`.
pub(super) fn text(m: &Map<String, Value>, key: &str, max: usize) -> ApiResult<Option<String>> {
    match m.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() {
                Ok(None)
            } else if t.chars().count() > max {
                Err(invalid(key, "qua dai"))
            } else {
                Ok(Some(t.to_string()))
            }
        }
        Some(_) => Err(invalid(key, "phai la chuoi")),
    }
}

/// Ly do bat buoc: thieu hoac ngan hon `min` ky tu -> `400 reason_required`.
pub(super) fn reason(m: &Map<String, Value>, min: usize) -> ApiResult<String> {
    match text(m, "reason", REASON_MAX) {
        Ok(Some(r)) if r.chars().count() >= min => Ok(r),
        Ok(_) | Err(_) => Err(ApiError::new(400, "reason_required", "can ly do (toi thieu vai ky tu)").with(json!({"min_length": min}))),
    }
}

pub(super) fn require_phrase(m: &Map<String, Value>, expected: &str) -> ApiResult<()> {
    match m.get("confirm_phrase") {
        Some(Value::String(s)) if s.trim() == expected => Ok(()),
        _ => Err(ApiError::new(400, "confirm_phrase_mismatch", "cum tu xac nhan khong khop").with(json!({"expected_length": expected.chars().count()}))),
    }
}

pub(super) fn flag(m: &Map<String, Value>, key: &str, default: bool) -> ApiResult<bool> {
    match m.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(invalid(key, "phai la true hoac false")),
    }
}

/// So nguyen tuy chon (so thuc nhu 1.5 bi tu choi).
pub(super) fn int(m: &Map<String, Value>, key: &str) -> ApiResult<Option<i64>> {
    match m.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_i64().map(Some).ok_or_else(|| invalid(key, "phai la so nguyen")),
    }
}

pub(super) fn int_required(m: &Map<String, Value>, key: &str) -> ApiResult<i64> {
    int(m, key)?.ok_or_else(|| invalid(key, "bat buoc"))
}

/// So tien USD (chuoi hoac so JSON) -> micro-USD qua `money`.
fn money_field(m: &Map<String, Value>, key: &str) -> ApiResult<i64> {
    let t = match m.get(key) {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        _ => return Err(invalid(key, "bat buoc, la so tien USD")),
    };
    usd_to_micro(&t).map_err(|_| invalid(key, "so tien USD khong hop le (toi da 6 chu so le, khong am)"))
}

/// `YYYY-MM-DDTHH:MM:SSZ` -> giay Unix (UTC).
fn parse_iso_utc(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() != 20 || b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[13] != b':' || b[16] != b':' || b[19] != b'Z' {
        return None;
    }
    let n = |r: std::ops::Range<usize>| s.get(r)?.parse::<i64>().ok();
    let (y, mo, d, h, mi, se) = (n(0..4)?, n(5..7)?, n(8..10)?, n(11..13)?, n(14..16)?, n(17..19)?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || se > 59 || y < 1970 {
        return None;
    }
    Some(days_from_civil(y, mo, d) * DAY + h * 3600 + mi * 60 + se)
}

/// `YYYY-MM-DD` -> dau ngay UTC.
pub(super) fn parse_day(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    let (y, m, d) = (s.get(0..4)?.parse::<i64>().ok()?, s.get(5..7)?.parse::<i64>().ok()?, s.get(8..10)?.parse::<i64>().ok()?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) || y < 1970 {
        return None;
    }
    Some(days_from_civil(y, m, d) * DAY)
}

pub(super) fn ok_json(v: Value) -> ApiResult<AdminResponse> {
    Ok(AdminResponse::json(200, v))
}

pub(super) fn forbidden_role(detail: &str) -> ApiError {
    ApiError::new(403, "forbidden_role", "vai hien tai khong du quyen cho thao tac nay").with(json!({"detail": detail}))
}

pub(super) fn system_actor() -> Actor {
    Actor { email: "system@dashboard".into(), role: ActorRole::System }
}

/// Doi `account_ref` (opaque_ref) -> id noi bo. Khong co -> 404.
pub(super) fn account_id(tx: &Transaction, aref: &str) -> ApiResult<(String, String)> {
    tx.query_row("SELECT id, status FROM account WHERE opaque_ref = ?1", params![aref], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()?
        .ok_or_else(not_found)
}

/// Thu hoi moi phien app dang con hieu luc cua mot tai khoan. Tra so phien.
fn revoke_account_sessions(tx: &Transaction, account: &str, now: i64, why: &str) -> ApiResult<i64> {
    Ok(tx.execute("UPDATE session SET revoked_at = ?1, revoke_reason = ?2 WHERE account_id = ?3 AND revoked_at IS NULL", params![now, why, account])? as i64)
}

/// Ket thuc moi lease dang chay cua mot tai khoan (dong so gio nhu luc ket thuc binh thuong). Tra id lease.
fn end_account_leases(tx: &Transaction, svc: &Service, account: &str, now: i64, why: &str) -> ApiResult<Vec<String>> {
    let ids: Vec<String> = {
        let mut st = tx.prepare("SELECT id FROM lease WHERE account_id = ?1 AND state = 'active' ORDER BY started_at")?;
        let rows = st.query_map(params![account], |r| r.get(0))?;
        rows.collect::<Result<_, _>>()?
    };
    for id in &ids {
        settle(tx, &svc.cfg, id, now, why, None)?;
    }
    Ok(ids)
}

fn lease_list_detail(ids: &[String]) -> Value {
    let shown: Vec<&String> = ids.iter().take(AUDIT_LEASE_LIST_MAX).collect();
    json!({"leases_ended": ids.len(), "lease_ids": shown, "lease_ids_truncated": ids.len() > AUDIT_LEASE_LIST_MAX})
}

// ---------- R14 / R15 khoa, mo khoa tai khoan ----------

pub fn account_lock(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    let why = reason(&m, REASON_MIN)?;
    let revoke = flag(&m, "revoke_sessions", true)?;
    let end = flag(&m, "end_leases", true)?;
    let aref = param(req, "account_ref")?;
    let now = a.svc.clock.now();
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::AccountLock, |tx| {
        let (id, status) = account_id(tx, &aref)?;
        let base = AuditDraft::ok().target("account", &aref).reason(&why);
        if status == "locked" {
            return Ok((json!({"result": "noop", "leases_ended": 0, "sessions_revoked": 0}), base.noop()));
        }
        tx.execute("UPDATE account SET status = 'locked' WHERE id = ?1", params![id])?;
        let sessions = if revoke { revoke_account_sessions(tx, &id, now, "admin_lock")? } else { 0 };
        let ended = if end { end_account_leases(tx, &a.svc, &id, now, "account_locked")? } else { vec![] };
        let mut detail = lease_list_detail(&ended);
        detail["sessions_revoked"] = json!(sessions);
        detail["revoke_sessions"] = json!(revoke);
        detail["end_leases"] = json!(end);
        let draft = base.change(json!({"status": "active"}), json!({"status": "locked"})).detail(detail);
        Ok((json!({"result": "locked", "leases_ended": ended.len(), "sessions_revoked": sessions}), draft))
    })?;
    ok_json(out)
}

pub fn account_unlock(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    let why = reason(&m, REASON_MIN)?;
    let aref = param(req, "account_ref")?;
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::AccountUnlock, |tx| {
        let (id, status) = account_id(tx, &aref)?;
        let base = AuditDraft::ok().target("account", &aref).reason(&why);
        if status != "locked" {
            return Ok((json!({"result": "noop"}), base.noop()));
        }
        tx.execute("UPDATE account SET status = 'active' WHERE id = ?1", params![id])?;
        // Phien da thu hoi KHONG tu song lai: nguoi dung phai dang nhap lai.
        Ok((json!({"result": "unlocked"}), base.change(json!({"status": "locked"}), json!({"status": "active"}))))
    })?;
    ok_json(out)
}

// ---------- R16 / R17 thu hoi phien ----------

pub fn sessions_revoke(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    let scope = text(&m, "scope", 20)?.unwrap_or_default();
    if scope != "device" && scope != "account" {
        return Err(invalid("scope", "scope phai la device hoac account"));
    }
    let device_ref = text(&m, "device_ref", 64)?;
    if scope == "device" && device_ref.is_none() {
        return Err(invalid("device_ref", "scope device can device_ref"));
    }
    let why = text(&m, "reason", REASON_MAX)?;
    let aref = param(req, "account_ref")?;
    let now = a.svc.clock.now();
    let action = if scope == "device" { AuditAction::SessionRevokeDevice } else { AuditAction::SessionRevokeAccount };
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, action, |tx| {
        let (id, _) = account_id(tx, &aref)?;
        let mut base = AuditDraft::ok().target("account", &aref);
        if let Some(w) = &why {
            base = base.reason(w);
        }
        let n = if scope == "device" {
            let dref = device_ref.clone().unwrap_or_default();
            let dev: Option<String> = tx.query_row("SELECT id FROM device WHERE id = ?1 AND account_id = ?2", params![dref, id], |r| r.get(0)).optional()?;
            let dev = dev.ok_or_else(not_found)?;
            tx.execute("UPDATE device SET revoked_at = ?1 WHERE id = ?2 AND revoked_at IS NULL", params![now, dev])?;
            tx.execute("UPDATE session SET revoked_at = ?1, revoke_reason = 'admin_revoked' WHERE device_row_id = ?2 AND revoked_at IS NULL", params![now, dev])? as i64
        } else {
            revoke_account_sessions(tx, &id, now, "admin_revoked")?
        };
        let draft = base.detail(json!({"scope": scope, "device_ref": device_ref, "sessions_revoked": n}));
        Ok((json!({"result": "ok", "sessions_revoked": n}), if n == 0 { draft.noop() } else { draft }))
    })?;
    ok_json(out)
}

pub fn sessions_revoke_all(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    let why = reason(&m, REASON_MIN)?;
    require_phrase(&m, PHRASE_REVOKE_ALL)?;
    let now = a.svc.clock.now();
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::SessionRevokeAll, |tx| {
        let n = tx.execute("UPDATE session SET revoked_at = ?1, revoke_reason = 'admin_revoke_all' WHERE revoked_at IS NULL", params![now])? as i64;
        Ok((json!({"sessions_revoked": n}), AuditDraft::ok().target("sessions", "all").reason(&why).detail(json!({"sessions_revoked": n}))))
    })?;
    ok_json(out)
}

// ---------- R18 / R18b han muc ghi de theo nguoi ----------

pub(super) struct QuotaDefault {
    pub(super) day: i64,
    pub(super) month: i64,
    pub(super) trial: i64,
    pub(super) version: i64,
}

pub(super) fn quota_default_row(c: &Connection) -> ApiResult<QuotaDefault> {
    Ok(c.query_row("SELECT cap_day_seconds, cap_month_seconds, h_trial_seconds, version FROM quota_default WHERE id = 1", [], |r| {
        Ok(QuotaDefault { day: r.get(0)?, month: r.get(1)?, trial: r.get(2)?, version: r.get(3)? })
    })?)
}

type OverrideRow = (Option<i64>, Option<i64>, Option<i64>, Option<i64>, String, i64);

fn override_json(c: &Connection, account: &str) -> ApiResult<Value> {
    let r: Option<OverrideRow> = c
        .query_row(
            "SELECT cap_day_seconds, cap_month_seconds, trial_seconds, expires_at, reason, raised FROM quota_override WHERE account_id = ?1",
            params![account],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
        )
        .optional()?;
    Ok(match r {
        None => Value::Null,
        Some((d, mo, t, e, why, raised)) => json!({
            "cap_day_seconds": d, "cap_month_seconds": mo, "trial_seconds": t, "expires_at": e.map(iso_utc), "reason": why, "raised": raised != 0,
        }),
    })
}

pub fn quota_override_set(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    let why = reason(&m, REASON_MIN)?;
    let day = int(&m, "cap_day_seconds")?;
    let month = int(&m, "cap_month_seconds")?;
    let trial = int(&m, "trial_seconds")?;
    if day.is_none() && month.is_none() && trial.is_none() {
        return Err(invalid("cap_day_seconds", "can it nhat mot trong cap_day_seconds, cap_month_seconds, trial_seconds"));
    }
    if day.is_some_and(|v| !(0..=TECH_DAY_MAX).contains(&v)) {
        return Err(invalid("cap_day_seconds", "ngoai khoang ky thuat 0 den 86400"));
    }
    if month.is_some_and(|v| !(0..=TECH_MONTH_MAX).contains(&v)) {
        return Err(invalid("cap_month_seconds", "ngoai khoang ky thuat 0 den 2678400"));
    }
    if trial.is_some_and(|v| v < 0) {
        return Err(invalid("trial_seconds", "khong duoc am"));
    }
    if let (Some(d), Some(mo)) = (day, month) {
        if mo < d {
            return Err(invalid("cap_month_seconds", "han muc thang phai >= han muc ngay"));
        }
    }
    let now = a.svc.clock.now();
    let expires = match text(&m, "expires_at", 40)? {
        None => None,
        Some(s) => {
            let t = parse_iso_utc(&s).ok_or_else(|| invalid("expires_at", "dinh dang YYYY-MM-DDTHH:MM:SSZ"))?;
            if t <= now {
                return Err(invalid("expires_at", "phai o tuong lai"));
            }
            Some(t)
        }
    };
    let aref = param(req, "account_ref")?;
    let is_admin = p.role == Role::Admin;
    let role_text = if p.role == Role::Owner { "owner" } else { "admin" };
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::QuotaOverrideSet, |tx| {
        let (id, _) = account_id(tx, &aref)?;
        let def = quota_default_row(tx)?;
        // Admin toi da gap doi mac dinh (Q-AD3 = B). Vuot thi KHONG doi gi va ghi `denied`.
        if is_admin {
            for (field, value, base) in [("cap_day_seconds", day, def.day), ("cap_month_seconds", month, def.month), ("trial_seconds", trial, def.trial)] {
                let limit = base * ADMIN_QUOTA_MULTIPLIER;
                if let Some(v) = value.filter(|v| *v > limit) {
                    return Err(ApiError::new(403, "quota_above_admin_limit", "admin chi duoc nang toi da gap doi han muc mac dinh")
                        .with(json!({"field": field, "limit": limit, "requested": v})));
                }
            }
        }
        let raised = day.is_some_and(|v| v > def.day) || month.is_some_and(|v| v > def.month) || trial.is_some_and(|v| v > def.trial);
        let before = override_json(tx, &id)?;
        tx.execute(
            "INSERT INTO quota_override (account_id, cap_day_seconds, cap_month_seconds, trial_seconds, expires_at, raised, raised_by, raised_by_role, raised_at, set_by, set_by_role, reason, created_at, updated_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?13)
             ON CONFLICT(account_id) DO UPDATE SET cap_day_seconds = excluded.cap_day_seconds, cap_month_seconds = excluded.cap_month_seconds,
               trial_seconds = excluded.trial_seconds, expires_at = excluded.expires_at, raised = excluded.raised, raised_by = excluded.raised_by,
               raised_by_role = excluded.raised_by_role, raised_at = excluded.raised_at, set_by = excluded.set_by, set_by_role = excluded.set_by_role,
               reason = excluded.reason, updated_at = excluded.updated_at",
            params![
                id, day, month, trial, expires, raised as i64,
                raised.then(|| p.admin_id.clone()), raised.then_some(role_text), raised.then_some(now),
                p.admin_id, role_text, why, now
            ],
        )?;
        let after = override_json(tx, &id)?;
        let draft = AuditDraft::ok().target("account", &aref).reason(&why).change(before, after.clone()).detail(json!({"raised": raised, "set_by_role": role_text}));
        Ok((json!({"override": after, "version": def.version}), draft))
    })?;
    ok_json(out)
}

pub fn quota_override_clear(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    let why = reason(&m, REASON_MIN)?;
    let aref = param(req, "account_ref")?;
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::QuotaOverrideClear, |tx| {
        let (id, _) = account_id(tx, &aref)?;
        let before = override_json(tx, &id)?;
        let base = AuditDraft::ok().target("account", &aref).reason(&why);
        if before.is_null() {
            return Ok((json!({"result": "noop", "override": Value::Null}), base.noop()));
        }
        tx.execute("DELETE FROM quota_override WHERE account_id = ?1", params![id])?;
        Ok((json!({"result": "cleared", "override": Value::Null}), base.change(before, Value::Null)))
    })?;
    ok_json(out)
}

// ---------- R21 ngat lease ----------

pub fn lease_terminate(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    let code = text(&m, "reason_code", 20)?.unwrap_or_default();
    if !["abuse", "cost", "support", "other"].contains(&code.as_str()) {
        return Err(invalid("reason_code", "reason_code phai la abuse, cost, support hoac other"));
    }
    let note = text(&m, "note", REASON_MAX)?;
    if code == "other" && note.is_none() {
        return Err(ApiError::new(400, "reason_required", "reason_code other can ghi chu").with(json!({"min_length": 1})));
    }
    let lease_id = param(req, "lease_id")?;
    let now = a.svc.clock.now();
    let why = match &note {
        Some(n) => format!("{code}: {n}"),
        None => code.clone(),
    };
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::LeaseTerminate, |tx| {
        let row: Option<(String, Option<i64>)> = tx.query_row("SELECT state, ended_at FROM lease WHERE id = ?1", params![lease_id], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
        let (state, ended_at) = row.ok_or_else(not_found)?;
        let base = AuditDraft::ok().target("lease", &lease_id).reason(&why);
        if state != "active" {
            let at = ended_at.map(iso_utc);
            return Ok((json!({"result": "noop", "ended_at": at, "note": LEASE_TERMINATE_NOTE}), base.noop()));
        }
        settle(tx, &a.svc.cfg, &lease_id, now, "admin_terminated", None)?;
        Ok((
            json!({"result": "ok", "ended_at": iso_utc(now), "note": LEASE_TERMINATE_NOTE}),
            base.change(json!({"state": "active"}), json!({"state": "ended", "end_reason": "admin_terminated"})).detail(json!({"reason_code": code, "soniox_stream_cut": false})),
        ))
    })?;
    ok_json(out)
}

// ---------- R32 / R33 dung toan bo ----------

type PauseRow = (i64, Option<String>, i64);

fn pause_row(c: &Connection) -> ApiResult<PauseRow> {
    Ok(c.query_row("SELECT pause_level, pause_reason, pause_auto FROM service_state WHERE id = 1", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?)
}

pub fn service_pause(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    let level = int_required(&m, "level")?;
    if !(1..=3).contains(&level) {
        return Err(invalid("level", "level phai la 1, 2 hoac 3"));
    }
    let why = reason(&m, REASON_MIN)?;
    if level == 3 {
        if !p.role.allows(Perm::ServicePauseHard) {
            return Err(forbidden_role("service.pause_hard"));
        }
        require_phrase(&m, PHRASE_PAUSE_HARD)?;
    }
    let now = a.svc.clock.now();
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::ServicePause, |tx| {
        let (cur, cur_reason, cur_auto) = pause_row(tx)?;
        if level < cur {
            return Err(ApiError::new(409, "already_paused", "dich vu dang dung o muc cao hon").with(json!({"current_level": cur})));
        }
        let base = AuditDraft::ok().target("service", "pause").reason(&why);
        if level == cur {
            return Ok((json!({"level": cur, "source": cur_reason, "leases_ended": 0, "result": "noop"}), base.noop()));
        }
        // Nang muc cua mot lan dung TU DONG (cham tran chi) giu nguyen nguon: khong de "nang len roi mo lai" qua mat quy tac chi owner mo lai.
        let (src, auto): (String, i64) = match (&cur_reason, cur_auto) {
            (Some(r), 1) if cur > 0 => (r.clone(), 1),
            _ => ("manual".to_string(), 0),
        };
        let set_at = if cur == 0 { now } else { tx.query_row("SELECT COALESCE(pause_set_at, ?1) FROM service_state WHERE id = 1", params![now], |r| r.get(0))? };
        tx.execute(
            "UPDATE service_state SET pause_level = ?1, pause_reason = ?2, pause_auto = ?3, pause_set_at = ?4, pause_set_by = ?5, pause_note = ?6, updated_at = ?7 WHERE id = 1",
            params![level, src, auto, set_at, p.admin_id, why, now],
        )?;
        let mut detail = json!({"level": level});
        let mut ended = 0;
        if level == 3 {
            let ids: Vec<String> = {
                let mut st = tx.prepare("SELECT id FROM lease WHERE state = 'active' ORDER BY started_at")?;
                let rows = st.query_map([], |r| r.get(0))?;
                rows.collect::<Result<_, _>>()?
            };
            for id in &ids {
                settle(tx, &a.svc.cfg, id, now, "admin_terminated", None)?;
            }
            ended = ids.len();
            detail = lease_list_detail(&ids);
            detail["level"] = json!(3);
        }
        let draft = base.change(json!({"level": cur}), json!({"level": level, "source": src})).detail(detail);
        Ok((json!({"level": level, "source": src, "leases_ended": ended, "result": "paused"}), draft))
    })?;
    ok_json(out)
}

/// Chi uoc tinh (gia cao) cua ngay va thang hien tai, theo micro-USD.
pub(super) fn spend_now(c: &Connection, now: i64, high: i64) -> ApiResult<(i64, i64)> {
    let (m0, m1) = month_bounds_days(now);
    let d0 = day_of(now) * DAY;
    let day = cost_micro(usage_between(c, d0, d0 + DAY)?, high);
    let month = cost_micro(usage_between(c, m0 * DAY, m1 * DAY)?, high);
    Ok((day, month))
}

pub fn service_resume(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    let why = reason(&m, REASON_MIN)?;
    let now = a.svc.clock.now();
    let owner = p.role == Role::Owner;
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::ServiceResume, |tx| {
        let (cur, src, _auto) = pause_row(tx)?;
        let base = AuditDraft::ok().target("service", "pause").reason(&why);
        if cur == 0 {
            return Ok((json!({"level": 0, "result": "noop"}), base.noop()));
        }
        let flag_level = switches::flag_pause_level(&a.svc.cfg);
        if flag_level > 0 {
            return Err(ApiError::new(409, "flag_active", "tep co dung khan cap van con, go tep truoc").with(json!({"flag_level": flag_level})));
        }
        let budget_src = matches!(src.as_deref(), Some("budget_day") | Some("budget_month"));
        if budget_src {
            if !owner {
                return Err(forbidden_role("budget_pause_owner_only"));
            }
            let sp = spend_row(tx)?;
            let (day, month) = spend_now(tx, now, sp.high)?;
            let still = (src.as_deref() == Some("budget_day") && day >= sp.budget_day) || (src.as_deref() == Some("budget_month") && month >= sp.budget_month);
            if still {
                return Err(ApiError::new(409, "budget_cap_reached", "chi van con cham tran, nang tran truoc khi mo lai")
                    .with(json!({"source": src, "spend_day_usd": usd(day), "spend_month_usd": usd(month), "budget_day_usd": usd(sp.budget_day), "budget_month_usd": usd(sp.budget_month)})));
            }
        }
        tx.execute(
            "UPDATE service_state SET pause_level = 0, pause_reason = NULL, pause_auto = 0, pause_set_at = NULL, pause_set_by = NULL, pause_note = NULL, updated_at = ?1 WHERE id = 1",
            params![now],
        )?;
        Ok((json!({"level": 0, "result": "resumed"}), base.change(json!({"level": cur, "source": src}), json!({"level": 0}))))
    })?;
    ok_json(out)
}

/// Buoc quet nen (M3): cham 100% tran chi ngay hoac thang thi dat M1 (chan lease moi, KHONG cat phien dang chay).
/// Chi bat khi dang o muc 0 nen khong lap lai moi luot quet; chi owner mo lai (xem `service_resume`).
pub fn evaluate_budget(svc: &Service) -> ApiResult<bool> {
    let now = svc.clock.now();
    let hit = {
        let c = svc.db.lock().unwrap_or_else(|e| e.into_inner());
        budget_hit(&c, now)?
    };
    if hit.is_none() {
        return Ok(false);
    }
    with_audit(svc, &system_actor(), "budget-sweep", AuditAction::ServicePause, |tx| {
        let (cur, _, _) = pause_row(tx)?;
        let Some((src, day, month, sp)) = budget_hit(tx, now)?.filter(|_| cur == 0) else {
            return Ok((false, AuditDraft::ok().target("service", "pause").noop()));
        };
        let note = if src == "budget_day" { "cham tran chi ngay" } else { "cham tran chi thang" };
        tx.execute(
            "UPDATE service_state SET pause_level = 1, pause_reason = ?1, pause_auto = 1, pause_set_at = ?2, pause_set_by = NULL, pause_note = ?3, updated_at = ?2 WHERE id = 1",
            params![src, now, note],
        )?;
        let draft = AuditDraft::ok().target("service", "pause").reason(note).change(json!({"level": 0}), json!({"level": 1, "source": src})).detail(json!({
            "auto": true, "spend_day_usd": usd(day), "spend_month_usd": usd(month), "budget_day_usd": usd(sp.0), "budget_month_usd": usd(sp.1), "running_leases_cut": false,
        }));
        Ok((true, draft))
    })
}

/// Nguon cham tran, chi ngay, chi thang, (tran ngay, tran thang).
type BudgetHit = (&'static str, i64, i64, (i64, i64));

/// `Some(..)` khi da cham tran.
fn budget_hit(c: &Connection, now: i64) -> ApiResult<Option<BudgetHit>> {
    let sp = spend_row(c)?;
    let (day, month) = spend_now(c, now, sp.high)?;
    let src = if day >= sp.budget_day {
        "budget_day"
    } else if month >= sp.budget_month {
        "budget_month"
    } else {
        return Ok(None);
    };
    Ok(Some((src, day, month, (sp.budget_day, sp.budget_month))))
}

// ---------- R34b / R35 / R36 tran chi, don gia, so du ----------

pub fn budget_put(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    let day = money_field(&m, "budget_day_usd")?;
    let month = money_field(&m, "budget_month_usd")?;
    let expected = int_required(&m, "expected_version")?;
    let why = reason(&m, REASON_MIN)?;
    let now = a.svc.clock.now();
    let phrase_given = m.contains_key("confirm_phrase");
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::BudgetUpdate, |tx| {
        let sp = spend_row(tx)?;
        // Tran 0 hoac khong cao hon chi da co se chan ngay o luot quet ke tiep: bat go cum tu (AC-AD12.11).
        let (sd, sm) = spend_now(tx, now, sp.high)?;
        let blocks_now = day == 0 || month == 0 || sd >= day || sm >= month;
        if blocks_now {
            let ok = matches!(m.get("confirm_phrase"), Some(Value::String(s)) if s.trim() == PHRASE_BUDGET_BLOCK);
            if !ok {
                let e = ApiError::new(400, "confirm_phrase_mismatch", "tran moi se chan dich vu ngay: can go cum tu xac nhan").with(json!({"required": true, "given": phrase_given}));
                return Err(e);
            }
        }
        let n = tx.execute(
            "UPDATE spend_cap SET budget_day_micro_usd = ?1, budget_month_micro_usd = ?2, version = version + 1, updated_at = ?3, updated_by = ?4 WHERE id = 1 AND version = ?5",
            params![day, month, now, p.admin_id, expected],
        )?;
        if n == 0 {
            return Err(ApiError::new(409, "version_conflict", "cau hinh da bi nguoi khac doi, tai lai roi thu lai").with(json!({"current_version": sp.version})));
        }
        let draft = AuditDraft::ok().target("budget", "spend_cap").reason(&why).change(
            json!({"day_usd": micro_to_usd(sp.budget_day), "month_usd": micro_to_usd(sp.budget_month)}),
            json!({"day_usd": micro_to_usd(day), "month_usd": micro_to_usd(month)}),
        );
        Ok((json!({"day_usd": usd(day), "month_usd": usd(month), "version": expected + 1}), draft))
    })?;
    ok_json(out)
}

pub fn pricing_put(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    let low = money_field(&m, "low_usd_per_hour")?;
    let high = money_field(&m, "high_usd_per_hour")?;
    if low <= 0 {
        return Err(invalid("low_usd_per_hour", "phai lon hon 0"));
    }
    if high < low {
        return Err(invalid("high_usd_per_hour", "don gia cao phai >= don gia thap"));
    }
    let expected = int_required(&m, "expected_version")?;
    let why = reason(&m, REASON_MIN)?;
    let now = a.svc.clock.now();
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::PricingUpdate, |tx| {
        let sp = spend_row(tx)?;
        let n = tx.execute(
            "UPDATE spend_cap SET price_low_micro_usd_per_hour = ?1, price_high_micro_usd_per_hour = ?2, version = version + 1, updated_at = ?3, updated_by = ?4 WHERE id = 1 AND version = ?5",
            params![low, high, now, p.admin_id, expected],
        )?;
        if n == 0 {
            return Err(ApiError::new(409, "version_conflict", "cau hinh da bi nguoi khac doi, tai lai roi thu lai").with(json!({"current_version": sp.version})));
        }
        let draft = AuditDraft::ok().target("budget", "pricing").reason(&why).change(
            json!({"low_usd_per_hour": micro_to_usd(sp.low), "high_usd_per_hour": micro_to_usd(sp.high)}),
            json!({"low_usd_per_hour": micro_to_usd(low), "high_usd_per_hour": micro_to_usd(high)}),
        );
        Ok((json!({"low_usd_per_hour": usd(low), "high_usd_per_hour": usd(high), "version": expected + 1}), draft))
    })?;
    ok_json(out)
}

pub fn balance_note_put(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    let bal = money_field(&m, "balance_usd")?;
    let as_of_text = text(&m, "as_of", 40)?.ok_or_else(|| invalid("as_of", "bat buoc"))?;
    let as_of = parse_iso_utc(&as_of_text).ok_or_else(|| invalid("as_of", "dinh dang YYYY-MM-DDTHH:MM:SSZ"))?;
    let note = text(&m, "note", REASON_MAX)?;
    let now = a.svc.clock.now();
    if as_of > now + 300 {
        return Err(invalid("as_of", "khong duoc o tuong lai"));
    }
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::BalanceNote, |tx| {
        let sp = spend_row(tx)?;
        tx.execute("UPDATE spend_cap SET balance_note_micro_usd = ?1, balance_noted_at = ?2, updated_at = ?3, updated_by = ?4 WHERE id = 1", params![bal, as_of, now, p.admin_id])?;
        let before = sp.balance.map(|(b, at)| json!({"balance_usd": micro_to_usd(b), "as_of": iso_utc(at)})).unwrap_or(Value::Null);
        let mut draft = AuditDraft::ok().target("budget", "balance_note").change(before, json!({"balance_usd": micro_to_usd(bal), "as_of": iso_utc(as_of)}));
        if let Some(n) = &note {
            draft = draft.detail(json!({"note": n}));
        }
        Ok((json!({"balance_usd": usd(bal), "as_of": iso_utc(as_of)}), draft))
    })?;
    ok_json(out)
}

// ---------- R51 / R52 allowlist ----------

fn clean_email(m: &Map<String, Value>) -> ApiResult<String> {
    let e = text(m, "email", 254)?.ok_or_else(|| invalid("email", "bat buoc"))?;
    let n = normalize_email(&e);
    let ok = n.contains('@') && !n.starts_with('@') && !n.ends_with('@') && n.matches('@').count() == 1 && !n.chars().any(|c| c.is_whitespace() || c.is_control());
    if !ok {
        return Err(invalid("email", "email khong hop le"));
    }
    Ok(n)
}

pub fn allowlist_add(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    let email = clean_email(&m)?;
    let why = text(&m, "reason", REASON_MAX)?;
    let now = a.svc.clock.now();
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::AllowlistAdd, |tx| {
        let mut base = AuditDraft::ok().target("allowlist", &email);
        if let Some(w) = &why {
            base = base.reason(w);
        }
        let exists: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM app_allowlist WHERE email = ?1)", params![email], |r| r.get(0))?;
        if exists {
            return Ok((json!({"result": "noop", "email": email}), base.noop()));
        }
        // Bang dang rong ma may chu dang co danh sach cau hinh: nap danh sach do truoc de them mot email khong vo tinh khoa het nguoi con lai.
        let was_empty: bool = tx.query_row("SELECT NOT EXISTS(SELECT 1 FROM app_allowlist)", [], |r| r.get(0))?;
        let mut seeded = 0;
        if was_empty {
            for e in &a.svc.cfg.allowed_emails {
                seeded += tx.execute("INSERT OR IGNORE INTO app_allowlist (email, added_by, added_at) VALUES (?1, NULL, ?2)", params![e, now])?;
            }
        }
        tx.execute("INSERT INTO app_allowlist (email, added_by, added_at) VALUES (?1, ?2, ?3)", params![email, p.admin_id, now])?;
        let draft = base.detail(json!({"seeded_from_config": seeded, "list_was_empty": was_empty}));
        Ok((json!({"result": "added", "email": email, "seeded_from_config": seeded}), draft))
    })?;
    ok_json(out)
}

pub fn allowlist_remove(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    let email = clean_email(&m)?;
    let revoke = flag(&m, "revoke_sessions", true)?;
    let end = flag(&m, "end_leases", true)?;
    let why = text(&m, "reason", REASON_MAX)?;
    let now = a.svc.clock.now();
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::AllowlistRemove, |tx| {
        // Chu khong tu go email cua chinh minh khoi allowlist (de khong tu khoa minh khoi app). Kiem TRONG `with_audit`
        // de lan thu bi tu choi van de lai mot dong nhat ky (result = error, detail.error = cannot_remove_self).
        if normalize_email(&p.email) == email {
            return Err(ApiError::new(409, "cannot_remove_self", "khong the go email cua chinh minh khoi allowlist"));
        }
        let mut base = AuditDraft::ok().target("allowlist", &email);
        if let Some(w) = &why {
            base = base.reason(w);
        }
        let exists: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM app_allowlist WHERE email = ?1)", params![email], |r| r.get(0))?;
        if !exists {
            return Err(not_found());
        }
        let count: i64 = tx.query_row("SELECT COUNT(*) FROM app_allowlist", [], |r| r.get(0))?;
        if count <= 1 {
            return Err(ApiError::new(409, "would_empty_allowlist", "khong the xoa email cuoi cung cua allowlist"));
        }
        tx.execute("DELETE FROM app_allowlist WHERE email = ?1", params![email])?;
        let ids: Vec<String> = {
            let mut st = tx.prepare("SELECT id, email FROM account")?;
            let rows = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
            rows.filter_map(Result::ok).filter(|(_, e)| normalize_email(e) == email).map(|(id, _)| id).collect()
        };
        let (mut sessions, mut ended) = (0, vec![]);
        for id in &ids {
            if revoke {
                sessions += revoke_account_sessions(tx, id, now, "allowlist_removed")?;
            }
            if end {
                ended.extend(end_account_leases(tx, &a.svc, id, now, "allowlist_removed")?);
            }
        }
        let mut detail = lease_list_detail(&ended);
        detail["sessions_revoked"] = json!(sessions);
        let draft = base.detail(detail);
        Ok((json!({"result": "removed", "email": email, "sessions_revoked": sessions, "leases_ended": ended.len()}), draft))
    })?;
    ok_json(out)
}

// ---------- R54 / R55 blocked_v1 ----------

pub fn blocked_v1_enable(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    let why = text(&m, "reason", REASON_MAX)?;
    let now = a.svc.clock.now();
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::BlockedV1Enable, |tx| {
        let cur: i64 = tx.query_row("SELECT blocked_v1 FROM service_state WHERE id = 1", [], |r| r.get(0))?;
        let mut base = AuditDraft::ok().target("service", "blocked_v1");
        if let Some(w) = &why {
            base = base.reason(w);
        }
        if cur != 0 {
            return Ok((json!({"effective": true, "result": "noop"}), base.noop()));
        }
        tx.execute("UPDATE service_state SET blocked_v1 = 1, blocked_set_at = ?1, blocked_set_by = ?2, soniox_consent_ref = NULL, updated_at = ?1 WHERE id = 1", params![now, p.admin_id])?;
        Ok((json!({"effective": true, "result": "enabled"}), base.change(json!({"db": false}), json!({"db": true}))))
    })?;
    ok_json(out)
}

pub fn blocked_v1_disable(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    let why = reason(&m, REASON_MIN)?;
    require_phrase(&m, PHRASE_BLOCKED_OFF)?;
    let consent = text(&m, "soniox_consent_ref", 200)?.filter(|s| s.chars().count() >= 3).ok_or_else(|| invalid("soniox_consent_ref", "can ma tham chieu van ban dong y Soniox (toi thieu 3 ky tu)"))?;
    let now = a.svc.clock.now();
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::BlockedV1Disable, |tx| {
        let b = switches::blocked_v1(tx, &a.svc.cfg);
        // Moi truong hoac tep co dang ep chan: dashboard khong go duoc (AC-AD06.5).
        if b.forced_outside_db() {
            return Err(ApiError::new(409, "blocked_by_environment", "moi truong hoac tep co dang ep blocked_v1 bat").with(json!({"env": b.env, "file": b.file})));
        }
        let base = AuditDraft::ok().target("service", "blocked_v1").reason(&why);
        if !b.db {
            return Ok((json!({"effective": false, "result": "noop"}), base.noop()));
        }
        tx.execute("UPDATE service_state SET blocked_v1 = 0, blocked_set_at = ?1, blocked_set_by = ?2, soniox_consent_ref = ?3, updated_at = ?1 WHERE id = 1", params![now, p.admin_id, consent])?;
        Ok((json!({"effective": false, "result": "disabled"}), base.change(json!({"db": true}), json!({"db": false})).detail(json!({"soniox_consent_ref": consent}))))
    })?;
    ok_json(out)
}

// ---------- R71 xuat audit ----------

fn csv_cell(s: &str) -> String {
    // Chong "CSV injection": o bat dau bang = + - @ hoac tab/CR bi dat dau nhay don phia truoc.
    let guarded = if s.starts_with(['=', '+', '-', '@', '\t', '\r']) { format!("'{s}") } else { s.to_string() };
    if guarded.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", guarded.replace('"', "\"\""))
    } else {
        guarded
    }
}

pub fn audit_export(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    if let Some(f) = text(&m, "format", 10)? {
        if f != "csv" {
            return Err(invalid("format", "chi ho tro csv"));
        }
    }
    let empty = Map::new();
    let filters = match m.get("filters") {
        None | Some(Value::Null) => &empty,
        Some(Value::Object(f)) => f,
        Some(_) => return Err(invalid("filters", "phai la doi tuong")),
    };
    let actor = text(filters, "actor", 254)?;
    let action = text(filters, "action", 40)?;
    let subject = text(filters, "subject", 254)?;
    let q = text(filters, "q", 100)?;
    let result = text(filters, "result", 10)?;
    if result.as_deref().is_some_and(|r| !["ok", "denied", "error", "noop"].contains(&r)) {
        return Err(invalid("result", "ok, denied, error hoac noop"));
    }
    let from = match text(filters, "from", 10)? {
        Some(s) => Some(parse_day(&s).ok_or_else(|| invalid("from", "dinh dang YYYY-MM-DD"))?),
        None => None,
    };
    let to = match text(filters, "to", 10)? {
        Some(s) => Some(parse_day(&s).ok_or_else(|| invalid("to", "dinh dang YYYY-MM-DD"))? + DAY),
        None => None,
    };
    let applied = json!({"actor": actor, "action": action, "subject": subject, "q": q, "result": result, "from": filters.get("from"), "to": filters.get("to")});
    let csv = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::AuditExport, |tx| {
        let mut conds: Vec<String> = vec![];
        let mut ps: Vec<rusqlite::types::Value> = vec![];
        let mut add = |c: &str, v: rusqlite::types::Value| {
            ps.push(v);
            conds.push(c.replace('?', &format!("?{}", ps.len())));
        };
        if let Some(x) = &actor {
            add("lower(actor_email) = ?", x.to_lowercase().into());
        }
        if let Some(x) = &action {
            add("action = ?", x.clone().into());
        }
        if let Some(x) = &subject {
            add("target_id = ?", x.clone().into());
        }
        if let Some(x) = &result {
            add("result = ?", x.clone().into());
        }
        if let Some(x) = from {
            add("ts >= ?", x.into());
        }
        if let Some(x) = to {
            add("ts < ?", x.into());
        }
        if let Some(x) = &q {
            ps.push(super::read::like(x).into());
            let n = ps.len();
            conds.push(format!("(lower(actor_email) LIKE ?{n} ESCAPE '\\' OR lower(action) LIKE ?{n} ESCAPE '\\' OR lower(COALESCE(target_id,'')) LIKE ?{n} ESCAPE '\\' OR lower(COALESCE(reason,'')) LIKE ?{n} ESCAPE '\\')"));
        }
        let wh = if conds.is_empty() { String::new() } else { format!(" WHERE {}", conds.join(" AND ")) };
        let sql = format!(
            "SELECT id, ts, actor_email, actor_role, action, target_type, target_id, reason, result, request_id, before_json, after_json, detail_json FROM admin_audit_log{wh} ORDER BY id DESC LIMIT {}",
            EXPORT_ROWS_MAX + 1
        );
        let mut st = tx.prepare(&sql)?;
        let mut rows = st.query(rusqlite::params_from_iter(ps.iter()))?;
        let mut out = String::from("id,at,actor_email,actor_role,action,target_type,target_id,reason,result,request_id,before,after,detail\r\n");
        let mut n: i64 = 0;
        while let Some(r) = rows.next()? {
            n += 1;
            if n > EXPORT_ROWS_MAX {
                return Err(ApiError::new(400, "invalid_field", "qua nhieu dong de xuat, thu hep bo loc").with(json!({"field": "filters", "max_rows": EXPORT_ROWS_MAX})));
            }
            let opt = |i: usize| -> rusqlite::Result<String> { Ok(r.get::<_, Option<String>>(i)?.unwrap_or_default()) };
            let cells = [
                r.get::<_, i64>(0)?.to_string(),
                iso_utc(r.get(1)?),
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                opt(5)?,
                opt(6)?,
                opt(7)?,
                r.get::<_, String>(8)?,
                opt(9)?,
                opt(10)?,
                opt(11)?,
                opt(12)?,
            ];
            out.push_str(&cells.iter().map(|c| csv_cell(c)).collect::<Vec<_>>().join(","));
            out.push_str("\r\n");
        }
        // Dong `audit.export` duoc them SAU khi doc nen khong nam trong tep vua xuat.
        Ok((out, AuditDraft::ok().target("audit", "export").detail(json!({"row_count": n, "filters": applied, "format": "csv"}))))
    })?;
    let mut r = AdminResponse::json(200, Value::Null);
    r.content_type = "text/csv; charset=utf-8";
    r.body = csv;
    Ok(r.header("Content-Disposition", "attachment; filename=\"audit.csv\"").header("Cache-Control", "no-store"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_thoi_gian_iso() {
        assert_eq!(parse_iso_utc("1970-01-02T00:00:01Z"), Some(86_401));
        assert_eq!(parse_iso_utc("2026-12-08T00:00:00Z"), parse_day("2026-12-08"));
        assert_eq!(parse_iso_utc("2026-12-08 00:00:00"), None);
        assert_eq!(parse_iso_utc("2026-13-08T00:00:00Z"), None);
    }

    #[test]
    fn csv_chong_cong_thuc_va_thoat_dau_phay() {
        assert_eq!(csv_cell("=cmd"), "'=cmd");
        assert_eq!(csv_cell("a,b"), "\"a,b\"");
        assert_eq!(csv_cell("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(csv_cell("binh thuong"), "binh thuong");
    }

    #[test]
    fn tien_chi_qua_money() {
        let m: Map<String, Value> = serde_json::from_str(r#"{"a": "3.5", "b": 3, "c": "x", "d": "1.1234567"}"#).unwrap();
        assert_eq!(money_field(&m, "a").unwrap(), usd_to_micro("3.5").unwrap());
        assert_eq!(money_field(&m, "b").unwrap(), usd_to_micro("3").unwrap());
        assert!(money_field(&m, "c").is_err());
        assert!(money_field(&m, "d").is_err());
    }
}
