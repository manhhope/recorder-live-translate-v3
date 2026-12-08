//! Cac route DOC cua dashboard quan tri (M2): R10, R11, R12, R13, R20, R22, R23, R24, R30, R34, R40, R41, R50, R53, R60, R61,
//! R70, R72, R73, R81, R83, R90, R92, R95, R97. Khong route nao o day ghi CSDL, tru dong audit `account.view_detail` cua R12.
//!
//! Quy uoc (ADR-27 muc 14, 25): snake_case, `*_at` ISO UTC co `Z`, `*_seconds`, ngay theo UTC, thieu so lieu la `null` chu khong
//! phai 0, tai khoan da xoa chi con `account_ref`. Tien doi qua `money` (nguoi doc khong tu nhan chia voi he so micro).
//! Vai khong co `view.revenue` bi go moi khoa doanh thu o PHIA MAY CHU (`reply`), khong chi an o giao dien.

use super::audit::{record_merged, AuditAction, AuditDraft};
use super::money::micro_to_usd;
use super::perms::{Perm, Role};
use super::server::{AdminRequest, AdminResponse};
use super::{iso_utc, AdminService, Principal};
use crate::caps::{day_of, month_bounds_days, DAY};
use crate::service::{ApiError, ApiResult};
use crate::LeaseBackend;
use rusqlite::types::Value as Sql;
use rusqlite::{params, params_from_iter, Connection, OptionalExtension};
use serde_json::{json, Value};

const PAGE_DEFAULT: i64 = 20;
const PAGE_MAX: i64 = 100;
/// Gop nhat ky `account.view_detail` trong 10 phut (AC-AD03).
const VIEW_DETAIL_MERGE_SECS: i64 = 600;
const RANGE_MAX_DAYS: i64 = 400;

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

/// Tra JSON; vai khong co `view.revenue` thi go moi khoa doanh thu (gom ca long sau).
pub(super) fn reply(req: &AdminRequest, mut v: Value) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    if !p.role.allows(Perm::ViewRevenue) {
        strip_revenue(&mut v);
    }
    Ok(AdminResponse::json(200, v))
}

fn is_revenue_key(k: &str) -> bool {
    let k = k.to_ascii_lowercase();
    ["revenue", "doanh_thu", "mrr", "arpu", "paying", "paid_customers"].iter().any(|w| k.contains(w))
}

/// Go de quy moi khoa doanh thu khoi mot gia tri JSON.
pub fn strip_revenue(v: &mut Value) {
    match v {
        Value::Object(m) => {
            m.retain(|k, _| !is_revenue_key(k));
            m.values_mut().for_each(strip_revenue);
        }
        Value::Array(a) => a.iter_mut().for_each(strip_revenue),
        _ => {}
    }
}

/// micro-USD -> so thap phan USD (toi da 6 chu so le) qua `money`.
pub(super) fn usd(micro: i64) -> Value {
    num_from_text(&micro_to_usd(micro))
}

/// Chuoi so thap phan -> so JSON, khong di qua so thuc cua Rust (tien chi di qua `money`).
pub(super) fn num_from_text(s: &str) -> Value {
    serde_json::from_str::<Value>(s).ok().filter(Value::is_number).unwrap_or(Value::Null)
}

/// Chi uoc tinh (micro-USD) = lam tron (giay x don gia theo gio / 3600): `(giay * gia + 1800) / 3600`.
pub fn cost_micro(seconds: i64, price_per_hour: i64) -> i64 {
    (seconds * price_per_hour + 1800) / 3600
}

fn ratio(num: i64, den: i64) -> Value {
    if den <= 0 {
        return Value::Null;
    }
    // So nguyen 128 bit nhan 10^12 roi chia: du chinh xac cho ty le, khong dung so thuc.
    let scale = 10_i128.pow(12);
    let scaled = (num as i128).abs() * scale / den as i128;
    let sign = if num < 0 { "-" } else { "" };
    num_from_text(&format!("{sign}{}.{:012}", scaled / scale, scaled % scale))
}

pub(super) fn opt_iso(t: Option<i64>) -> Value {
    t.map(|t| json!(iso_utc(t))).unwrap_or(Value::Null)
}

fn parse_json(s: Option<String>) -> Value {
    s.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(Value::Null)
}

pub(super) fn page_params(req: &AdminRequest) -> ApiResult<(i64, i64)> {
    let num = |k: &str, default: i64| -> ApiResult<i64> {
        match req.query_param(k) {
            None => Ok(default),
            Some(s) => s.parse::<i64>().map_err(|_| invalid(k, "phai la so nguyen")),
        }
    };
    let page = num("page", 1)?;
    let size = num("page_size", PAGE_DEFAULT)?;
    if page < 1 {
        return Err(invalid("page", "page phai tu 1"));
    }
    if !(1..=PAGE_MAX).contains(&size) {
        return Err(invalid("page_size", "page_size phai tu 1 den 100"));
    }
    Ok((page, size))
}

pub(super) fn paged(items: Vec<Value>, page: i64, size: i64, total: i64) -> Value {
    json!({"items": items, "page": page, "page_size": size, "total": total})
}

/// Chuoi tim kiem/loc: toi da `max` ky tu, khong ky tu dieu khien. Rong thi coi nhu khong co.
fn text_param(req: &AdminRequest, key: &str, max: usize) -> ApiResult<Option<String>> {
    let Some(s) = req.query_param(key) else { return Ok(None) };
    let s = s.trim();
    if s.chars().any(char::is_control) {
        return Err(invalid(key, "khong duoc co ky tu dieu khien"));
    }
    if s.chars().count() > max {
        return Err(invalid(key, "qua dai"));
    }
    Ok(if s.is_empty() { None } else { Some(s.to_string()) })
}

pub(super) fn one_of(req: &AdminRequest, key: &str, allowed: &[&str]) -> ApiResult<Option<String>> {
    match req.query_param(key) {
        None | Some("") => Ok(None),
        Some(v) if allowed.contains(&v) => Ok(Some(v.to_string())),
        Some(_) => Err(invalid(key, "gia tri khong hop le")),
    }
}

pub(super) fn bool_param(req: &AdminRequest, key: &str) -> ApiResult<Option<bool>> {
    match req.query_param(key) {
        None | Some("") => Ok(None),
        Some("true") | Some("1") => Ok(Some(true)),
        Some("false") | Some("0") => Ok(Some(false)),
        Some(_) => Err(invalid(key, "phai la true hoac false")),
    }
}

/// `%q%` an toan cho LIKE ... ESCAPE '\'.
pub(super) fn like(q: &str) -> String {
    let mut out = String::from("%");
    for ch in q.to_lowercase().chars() {
        if matches!(ch, '%' | '_' | '\\') {
            out.push('\\');
        }
        out.push(ch);
    }
    out.push('%');
    out
}

/// Ngay `YYYY-MM-DD` (UTC) -> giay dau ngay. Dung SQLite de kiem tra lich, nen `2026-02-31` bi tu choi.
pub(super) fn day_param(c: &Connection, req: &AdminRequest, key: &str) -> ApiResult<Option<i64>> {
    let Some(s) = req.query_param(key).filter(|s| !s.is_empty()) else { return Ok(None) };
    let bad = || invalid(key, "ngay phai dang YYYY-MM-DD");
    if s.len() != 10 || !s.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() }) {
        return Err(bad());
    }
    let (norm, ts): (Option<String>, Option<i64>) = c.query_row("SELECT date(?1), CAST(strftime('%s', ?1) AS INTEGER)", params![s], |r| Ok((r.get(0)?, r.get(1)?)))?;
    if norm.as_deref() != Some(s) {
        return Err(bad());
    }
    ts.map(Some).ok_or_else(bad)
}

pub(super) fn backend_name(a: &AdminService) -> &'static str {
    if a.svc.cfg.lease_backend == LeaseBackend::Real {
        "real"
    } else {
        "simulated"
    }
}

/// Giay hieu luc cua cac lease BAT DAU trong `[from, to)`.
pub(super) fn usage_between(c: &Connection, from: i64, to: i64) -> ApiResult<i64> {
    Ok(c.query_row("SELECT COALESCE(SUM(eff_s), 0) FROM v_lease_eff WHERE started_at >= ?1 AND started_at < ?2", params![from, to], |r| r.get(0))?)
}

/// AC-AD11.6: so du Soniox DO OWNER NHAP TAY, kem "uoc tinh con lai" = so nhap - chi uoc tinh (don gia cao) tu ngay nhap.
/// Chua nhap so du thi `null` (khong bao gio bia con so). Luon dan nhan: day la uoc tinh, khong doc duoc tu Soniox.
fn balance_note_json(c: &Connection, sp: &Spend, now: i64) -> ApiResult<Value> {
    let Some((bal, at)) = sp.balance else { return Ok(Value::Null) };
    let spent = cost_micro(usage_between(c, at, now + 1)?, sp.high);
    Ok(json!({
        "usd": usd(bal), "noted_at": iso_utc(at),
        "est_remaining_usd": usd(bal - spent), "est_spent_since_usd": usd(spent),
        "estimate": true, "label": "uoc tinh tu so nhap tay",
    }))
}

pub(super) struct Spend {
    pub budget_day: i64,
    pub budget_month: i64,
    pub low: i64,
    pub high: i64,
    pub balance: Option<(i64, i64)>,
    pub version: i64,
}

pub(super) fn spend_row(c: &Connection) -> ApiResult<Spend> {
    Ok(c.query_row(
        "SELECT budget_day_micro_usd, budget_month_micro_usd, price_low_micro_usd_per_hour, price_high_micro_usd_per_hour, balance_note_micro_usd, balance_noted_at, version FROM spend_cap WHERE id = 1",
        [],
        |r| {
            let bal: Option<i64> = r.get(4)?;
            let at: Option<i64> = r.get(5)?;
            Ok(Spend { budget_day: r.get(0)?, budget_month: r.get(1)?, low: r.get(2)?, high: r.get(3)?, balance: bal.zip(at), version: r.get(6)? })
        },
    )?)
}

struct Windows {
    now: i64,
    day0: i64,
    day1: i64,
    month0: i64,
    month1: i64,
}

fn windows(a: &AdminService) -> Windows {
    let now = a.svc.clock.now();
    let (m0, m1) = month_bounds_days(now);
    Windows { now, day0: day_of(now) * DAY, day1: (day_of(now) + 1) * DAY, month0: m0 * DAY, month1: m1 * DAY }
}

fn cost_pair(seconds: i64, s: &Spend) -> Value {
    json!({"usd_low": usd(cost_micro(seconds, s.low)), "usd_high": usd(cost_micro(seconds, s.high)), "estimate": true})
}

// ---------- R10 tong quan ----------

pub fn overview(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let w = windows(a);
    let cfg = &a.svc.cfg;
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let count = |sql: &str, p: &[&dyn rusqlite::ToSql]| -> ApiResult<i64> { Ok(c.query_row(sql, p, |r| r.get(0))?) };
        let accounts_total = count("SELECT COUNT(*) FROM account", &[])?;
        let locked = count("SELECT COUNT(*) FROM account WHERE status = 'locked'", &[])?;
        let deleted = count("SELECT COUNT(*) FROM account_tombstone", &[])?;
        let leases_active = count("SELECT COUNT(*) FROM lease WHERE state = 'active'", &[])?;
        let capacity_full_24h = count("SELECT COUNT(*) FROM capacity_event WHERE at > ?1", &[&(w.now - 86_400)])?;
        let usage_today = usage_between(c, w.day0, w.day1)?;
        let usage_month = usage_between(c, w.month0, w.month1)?;
        let sp = spend_row(c)?;
        let (st_level, st_reason, st_at, st_auto, st_blocked): (i64, Option<String>, Option<i64>, i64, i64) = c.query_row(
            "SELECT pause_level, pause_reason, pause_set_at, pause_auto, blocked_v1 FROM service_state WHERE id = 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )?;
        let mut st = c.prepare(
            "SELECT e.id, e.level, r.title, e.opened_at FROM alert_event e JOIN alert_rule r ON r.rule_code = e.rule_code WHERE e.state = 'open'
             ORDER BY CASE e.level WHEN 'K' THEN 0 WHEN 'C' THEN 1 ELSE 2 END, e.opened_at DESC LIMIT 20",
        )?;
        let active_alerts: Vec<Value> = st
            .query_map([], |r| Ok(json!({"event_id": r.get::<_, String>(0)?, "level": r.get::<_, String>(1)?, "text": r.get::<_, String>(2)?, "since": iso_utc(r.get(3)?)})))?
            .collect::<Result<_, _>>()?;
        let new_today = count("SELECT COUNT(*) FROM account WHERE created_at >= ?1 AND created_at < ?2", &[&w.day0, &w.day1])?;
        let distinct = |from: i64| -> ApiResult<i64> {
            count("SELECT COUNT(DISTINCT account_id) FROM lease WHERE account_id IS NOT NULL AND started_at >= ?1 AND started_at < ?2", &[&from, &w.day1])
        };
        let (dau, wau, mau) = (distinct(w.day0)?, distinct(w.day0 - 6 * DAY)?, distinct(w.day0 - 29 * DAY)?);
        let mut st = c.prepare("SELECT eff_s FROM v_lease_eff WHERE started_at >= ?1 AND started_at < ?2 AND eff_s IS NOT NULL ORDER BY eff_s")?;
        let secs: Vec<i64> = st.query_map(params![w.day0, w.day1], |r| r.get(0))?.collect::<Result<_, _>>()?;
        let median = if secs.is_empty() {
            Value::Null
        } else if secs.len() % 2 == 1 {
            json!(secs[secs.len() / 2])
        } else {
            json!((secs[secs.len() / 2 - 1] + secs[secs.len() / 2]) / 2)
        };
        let sessions_today = count("SELECT COUNT(*) FROM lease WHERE started_at >= ?1 AND started_at < ?2", &[&w.day0, &w.day1])?;
        let bv = crate::switches::blocked_v1(c, cfg);
        let _ = st_blocked;
        let blocked_effective = bv.effective();
        let level_effective = crate::switches::pause_level(c, cfg);
        let (today_c, month_c) = (cost_pair(usage_today, &sp), cost_pair(usage_month, &sp));
        let hi_day = cost_micro(usage_today, sp.high);
        let hi_month = cost_micro(usage_month, sp.high);
        Ok(json!({
            "backend": backend_name(a),
            "simulated": cfg.lease_backend != LeaseBackend::Real,
            "blocked_v1": {"effective": blocked_effective, "env": bv.env, "db": bv.db, "file": bv.file},
            "service": {"level": level_effective, "db_level": st_level, "source": st_reason, "auto": st_auto != 0, "since": opt_iso(st_at)},
            "accounts": {"total": accounts_total, "locked": locked, "deleted": deleted},
            "leases_active": leases_active,
            "leases_capacity": cfg.stream_cap,
            "usage_today_seconds": usage_today,
            "usage_month_seconds": usage_month,
            "spend_today": today_c,
            "spend_month": month_c,
            "est_cost_today_usd": {"low": usd(cost_micro(usage_today, sp.low)), "high": usd(hi_day), "estimate": true},
            "est_cost_month_usd": {"low": usd(cost_micro(usage_month, sp.low)), "high": usd(hi_month), "estimate": true},
            "budget": {"day_usd": usd(sp.budget_day), "month_usd": usd(sp.budget_month), "day_ratio": ratio(hi_day, sp.budget_day), "month_ratio": ratio(hi_month, sp.budget_month)},
            "active_alerts": active_alerts,
            "customers": {
                "registered": accounts_total,
                "pending": super::analytics::pending_count(c, &cfg.allowed_emails)?,
                "new_today": new_today,
                "dau": dau, "wau": wau, "mau": mau,
                "median_session_seconds": median,
                "sessions_today": sessions_today,
                "locked": locked,
                "deleted": {"value": deleted, "source": "tombstone"},
                "leases_active": leases_active,
            },
            "capacity_full_24h": capacity_full_24h,
            "computed_at": iso_utc(w.now),
            "labels": {"source": "Giay hieu luc cua lease (provider, client bao, quan sat); chi la uoc tinh"},
        }))
    })?;
    reply(req, v)
}

// ---------- R11 danh sach tai khoan ----------

const ACCOUNT_CTE: &str = "WITH u AS (
  SELECT account_id,
         SUM(CASE WHEN started_at >= ?1 AND started_at < ?2 THEN COALESCE(eff_s, 0) ELSE 0 END) AS d,
         SUM(COALESCE(eff_s, 0)) AS m
  FROM v_lease_eff WHERE started_at >= ?3 AND started_at < ?4 AND account_id IS NOT NULL GROUP BY account_id),
x AS (
  SELECT a.id AS id, a.opaque_ref AS ref, a.email AS email, a.plan AS plan, a.status AS status, a.created_at AS created_at,
         (SELECT MAX(last_seen_at) FROM device WHERE account_id = a.id) AS last_seen,
         (SELECT COUNT(*) FROM device WHERE account_id = a.id AND revoked_at IS NULL) AS devices,
         EXISTS(SELECT 1 FROM lease WHERE account_id = a.id AND state = 'active') AS act,
         COALESCE(u.d, 0) AS ud, COALESCE(u.m, 0) AS um,
         COALESCE(CASE WHEN o.expires_at IS NULL OR o.expires_at > ?5 THEN o.cap_day_seconds END, q.cap_day_seconds) AS cd,
         COALESCE(CASE WHEN o.expires_at IS NULL OR o.expires_at > ?5 THEN o.cap_month_seconds END, q.cap_month_seconds) AS cm,
         EXISTS(SELECT 1 FROM app_allowlist WHERE email = lower(a.email)) AS inal
  FROM account a LEFT JOIN u ON u.account_id = a.id LEFT JOIN quota_override o ON o.account_id = a.id CROSS JOIN quota_default q ON q.id = 1)";

pub fn accounts_list(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let (page, size) = page_params(req)?;
    let q = text_param(req, "q", 100)?;
    let status = one_of(req, "status", &["active", "locked", "deleted"])?;
    let sort = one_of(req, "sort", &["usage_today", "usage_month", "last_seen_at", "created_at"])?;
    let dir = one_of(req, "dir", &["asc", "desc"])?.unwrap_or_else(|| "desc".into());
    let over = bool_param(req, "over")?.unwrap_or(false);
    // AC-AD14.7: loc "da dung >= N% han muc" (ngay HOAC thang), N tu 1 den 100. Han muc 0 (khong gioi han) khong bao gio khop.
    let used_ge = match req.query_param("used_ge_pct") {
        None | Some("") => None,
        Some(s) => match s.parse::<i64>() {
            Ok(n) if (1..=100).contains(&n) => Some(n),
            _ => return Err(invalid("used_ge_pct", "phai la so nguyen tu 1 den 100")),
        },
    };
    let w = windows(a);
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        if status.as_deref() == Some("deleted") {
            let (mut wh, mut p): (String, Vec<Sql>) = (String::new(), vec![]);
            if let Some(q) = &q {
                wh = " WHERE lower(opaque_ref) LIKE ?1 ESCAPE '\\'".into();
                p.push(Sql::Text(like(q)));
            }
            let total: i64 = c.query_row(&format!("SELECT COUNT(*) FROM account_tombstone{wh}"), params_from_iter(p.iter()), |r| r.get(0))?;
            let col = if sort.as_deref() == Some("created_at") { "created_at" } else { "deleted_at" };
            let sql = format!("SELECT opaque_ref, created_at, deleted_at, plan_at_delete FROM account_tombstone{wh} ORDER BY {col} {dir}, opaque_ref LIMIT {size} OFFSET {}", (page - 1) * size);
            let mut st = c.prepare(&sql)?;
            let items: Vec<Value> = st
                .query_map(params_from_iter(p.iter()), |r| {
                    Ok(json!({
                        "account_ref": r.get::<_, String>(0)?, "email": Value::Null, "plan": r.get::<_, Option<String>>(3)?, "status": "deleted",
                        "created_at": opt_iso(r.get(1)?), "deleted_at": iso_utc(r.get(2)?), "last_seen_at": Value::Null, "devices": Value::Null,
                        "has_active_lease": false, "usage_today_seconds": Value::Null, "usage_month_seconds": Value::Null,
                        "usage_ratio_day": Value::Null, "usage_ratio_month": Value::Null, "in_allowlist": Value::Null,
                    }))
                })?
                .collect::<Result<_, _>>()?;
            return Ok(paged(items, page, size, total));
        }
        let mut p: Vec<Sql> = vec![Sql::Integer(w.day0), Sql::Integer(w.day1), Sql::Integer(w.month0), Sql::Integer(w.month1), Sql::Integer(w.now)];
        let mut conds: Vec<String> = vec![];
        if let Some(q) = &q {
            p.push(Sql::Text(like(q)));
            let n = p.len();
            conds.push(format!("(lower(email) LIKE ?{n} ESCAPE '\\' OR lower(ref) LIKE ?{n} ESCAPE '\\')"));
        }
        if let Some(s) = &status {
            p.push(Sql::Text(s.clone()));
            conds.push(format!("status = ?{}", p.len()));
        }
        if over {
            conds.push("((cd > 0 AND ud >= cd) OR (cm > 0 AND um >= cm))".into());
        }
        if let Some(n) = used_ge {
            conds.push(format!("((cd > 0 AND ud * 100 >= cd * {n}) OR (cm > 0 AND um * 100 >= cm * {n}))"));
        }
        let wh = if conds.is_empty() { String::new() } else { format!(" WHERE {}", conds.join(" AND ")) };
        let total: i64 = c.query_row(&format!("{ACCOUNT_CTE} SELECT COUNT(*) FROM x{wh}"), params_from_iter(p.iter()), |r| r.get(0))?;
        let order = match sort.as_deref() {
            Some("usage_today") => format!("ud {dir}"),
            Some("usage_month") => format!("um {dir}"),
            Some("last_seen_at") => format!("last_seen IS NULL, last_seen {dir}"),
            _ => format!("created_at {dir}"),
        };
        let sql = format!(
            "{ACCOUNT_CTE} SELECT ref, email, plan, status, created_at, last_seen, devices, act, ud, um, cd, cm, inal FROM x{wh} ORDER BY {order}, id LIMIT {size} OFFSET {}",
            (page - 1) * size
        );
        let mut st = c.prepare(&sql)?;
        let items: Vec<Value> = st
            .query_map(params_from_iter(p.iter()), |r| {
                let (ud, um, cd, cm): (i64, i64, i64, i64) = (r.get(8)?, r.get(9)?, r.get(10)?, r.get(11)?);
                Ok(json!({
                    "account_ref": r.get::<_, String>(0)?, "email": r.get::<_, String>(1)?, "plan": r.get::<_, String>(2)?, "status": r.get::<_, String>(3)?,
                    "created_at": iso_utc(r.get(4)?), "last_seen_at": opt_iso(r.get(5)?), "devices": r.get::<_, i64>(6)?, "has_active_lease": r.get::<_, i64>(7)? != 0,
                    "usage_today_seconds": ud, "usage_month_seconds": um, "usage_ratio_day": ratio(ud, cd), "usage_ratio_month": ratio(um, cm),
                    "in_allowlist": r.get::<_, i64>(12)? != 0,
                }))
            })?
            .collect::<Result<_, _>>()?;
        Ok(paged(items, page, size, total))
    })?;
    reply(req, v)
}

// ---------- R12 chi tiet tai khoan ----------

fn effective_quota(c: &Connection, account_id: &str, now: i64) -> ApiResult<(Value, Value, Value)> {
    let (dd, dm, dt): (i64, i64, i64) = c.query_row("SELECT cap_day_seconds, cap_month_seconds, h_trial_seconds FROM quota_default WHERE id = 1", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
    type Ov = (Option<i64>, Option<i64>, Option<i64>, Option<i64>, String, String, i64);
    let ov: Option<Ov> = c
        .query_row(
            "SELECT cap_day_seconds, cap_month_seconds, trial_seconds, expires_at, set_by_role, reason, updated_at FROM quota_override WHERE account_id = ?1 AND (expires_at IS NULL OR expires_at > ?2)",
            params![account_id, now],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?)),
        )
        .optional()?;
    let effective = json!({
        "cap_day_seconds": ov.as_ref().and_then(|o| o.0).unwrap_or(dd),
        "cap_month_seconds": ov.as_ref().and_then(|o| o.1).unwrap_or(dm),
        "trial_seconds": ov.as_ref().and_then(|o| o.2).unwrap_or(dt),
        "source": if ov.is_some() { "override" } else { "default" },
    });
    let override_v = match &ov {
        Some(o) => json!({"cap_day_seconds": o.0, "cap_month_seconds": o.1, "trial_seconds": o.2, "expires_at": opt_iso(o.3), "set_by_role": o.4, "reason": o.5, "updated_at": iso_utc(o.6)}),
        None => Value::Null,
    };
    let admin_limit = json!({"cap_day_seconds": dd * 2, "cap_month_seconds": dm * 2, "trial_seconds": dt * 2});
    Ok((effective, override_v, admin_limit))
}

pub fn account_detail(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let aref = req.params.iter().find(|(k, _)| k == "account_ref").map(|(_, v)| v.clone()).ok_or_else(not_found)?;
    let now = a.svc.clock.now();
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        type Row = (String, String, String, String, i64);
        let row: Option<Row> = c
            .query_row("SELECT id, email, status, plan, created_at FROM account WHERE opaque_ref = ?1", params![aref], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))
            .optional()?;
        let Some((id, email, status, plan, created)) = row else {
            let t: Option<(Option<i64>, i64, Option<String>)> =
                c.query_row("SELECT created_at, deleted_at, plan_at_delete FROM account_tombstone WHERE opaque_ref = ?1", params![aref], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).optional()?;
            let Some((created, deleted, plan)) = t else { return Err(not_found()) };
            let consent: Option<String> = c.query_row("SELECT soniox_consent_ref FROM service_state WHERE id = 1", [], |r| r.get(0))?;
            return Ok(json!({
                "account_ref": aref, "status": "deleted", "deleted_at": iso_utc(deleted), "email": Value::Null, "plan": plan, "created_at": opt_iso(created),
                "data_note": {"soniox_consent_ref": consent},
            }));
        };
        let devices: Vec<Value> = {
            let mut st = c.prepare("SELECT id, name, last_seen_at, revoked_at FROM device WHERE account_id = ?1 ORDER BY last_seen_at DESC LIMIT 50")?;
            let rows = st.query_map(params![id], |r| Ok(json!({"device_ref": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "last_seen_at": iso_utc(r.get(2)?), "revoked": r.get::<_, Option<i64>>(3)?.is_some()})))?;
            rows.collect::<Result<_, _>>()?
        };
        let last_seen: Option<i64> = c.query_row("SELECT MAX(last_seen_at) FROM device WHERE account_id = ?1", params![id], |r| r.get(0))?;
        let (sess_n, sess_exp): (i64, Option<i64>) = c.query_row(
            "SELECT COUNT(*), MAX(expires_at) FROM session WHERE account_id = ?1 AND revoked_at IS NULL AND expires_at > ?2 AND absolute_expires_at > ?2",
            params![id, now],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let leases: Vec<Value> = {
            let mut st = c.prepare(
                "SELECT l.id, l.started_at, l.ended_at, l.end_reason, e.eff_s, e.eff_src FROM lease l JOIN v_lease_eff e ON e.lease_id = l.id WHERE l.account_id = ?1 ORDER BY l.started_at DESC LIMIT 20",
            )?;
            let rows = st.query_map(params![id], |r| {
                Ok(json!({"lease_id": r.get::<_, String>(0)?, "started_at": iso_utc(r.get(1)?), "ended_at": opt_iso(r.get(2)?), "end_reason": r.get::<_, Option<String>>(3)?, "seconds": r.get::<_, Option<i64>>(4)?, "seconds_source": r.get::<_, Option<String>>(5)?}))
            })?;
            rows.collect::<Result<_, _>>()?
        };
        let adjustments: Vec<Value> = {
            let mut st = c.prepare(
                "SELECT j.created_at, j.delta_seconds, n.reason, j.source, u.email FROM usage_adjustment j
                 LEFT JOIN quota_adjustment_note n ON n.adjustment_id = j.id LEFT JOIN admin_user u ON u.id = n.actor_id
                 WHERE j.account_id = ?1 ORDER BY j.created_at DESC, j.id LIMIT 20",
            )?;
            let rows = st.query_map(params![id], |r| {
                Ok(json!({"at": iso_utc(r.get(0)?), "delta_seconds": r.get::<_, i64>(1)?, "reason": r.get::<_, Option<String>>(2)?, "source": r.get::<_, String>(3)?, "actor_email": r.get::<_, Option<String>>(4)?}))
            })?;
            rows.collect::<Result<_, _>>()?
        };
        let (effective, ov, _) = effective_quota(c, &id, now)?;
        Ok(json!({
            "account_ref": aref, "email": email, "status": status, "plan": plan, "created_at": iso_utc(created), "last_seen_at": opt_iso(last_seen),
            "devices": devices, "sessions_active": sess_n, "sessions_expire_at": opt_iso(sess_exp), "leases": leases, "adjustments": adjustments,
            "quota": {"cap_day_seconds": effective["cap_day_seconds"], "cap_month_seconds": effective["cap_month_seconds"], "trial_seconds": effective["trial_seconds"], "override": ov},
        }))
    })?;
    // Ghi nhat ky xem chi tiet CHI khi tai khoan ton tai (khong ghi cho ma bua), gop 10 phut.
    record_merged(&a.svc, &p.actor(), &req.request_id, AuditAction::AccountViewDetail, AuditDraft::ok().target("account", &aref), VIEW_DETAIL_MERGE_SECS)?;
    reply(req, v)
}

// ---------- R13 tong hop phien ----------

pub fn sessions_summary(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let w = windows(a);
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let n = |sql: &str, p: &[&dyn rusqlite::ToSql]| -> ApiResult<i64> { Ok(c.query_row(sql, p, |r| r.get(0))?) };
        let live = "revoked_at IS NULL AND expires_at > ?1 AND absolute_expires_at > ?1";
        Ok(json!({
            "sessions_active": n(&format!("SELECT COUNT(*) FROM session WHERE {live}"), &[&w.now])?,
            "accounts_with_session": n(&format!("SELECT COUNT(DISTINCT account_id) FROM session WHERE {live}"), &[&w.now])?,
            "sessions_created_today": n("SELECT COUNT(*) FROM session WHERE created_at >= ?1 AND created_at < ?2", &[&w.day0, &w.day1])?,
            "devices_active": n("SELECT COUNT(*) FROM device WHERE revoked_at IS NULL", &[])?,
            "devices_seen_24h": n("SELECT COUNT(*) FROM device WHERE revoked_at IS NULL AND last_seen_at >= ?1", &[&(w.now - DAY)])?,
            "leases_today": n("SELECT COUNT(*) FROM lease WHERE started_at >= ?1 AND started_at < ?2", &[&w.day0, &w.day1])?,
            "computed_at": iso_utc(w.now),
        }))
    })?;
    reply(req, v)
}

// ---------- R20 lease ----------

/// AC-AD09.2: so lan /v1/lease bi tu choi vi he thong day trong 24 gio qua (bang capacity_event, 0006).
fn count_capacity_full_24h(c: &Connection, now: i64) -> ApiResult<i64> {
    Ok(c.query_row("SELECT COUNT(*) FROM capacity_event WHERE at > ?1", params![now - 86_400], |r| r.get(0))?)
}

pub fn leases(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let (page, size) = page_params(req)?;
    let state = one_of(req, "state", &["active", "ended", "expired"])?.unwrap_or_else(|| "active".into());
    let now = a.svc.clock.now();
    let max = a.svc.cfg.stream_cap;
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let total: i64 = c.query_row("SELECT COUNT(*) FROM lease WHERE state = ?1", params![state], |r| r.get(0))?;
        let used: i64 = c.query_row("SELECT COUNT(*) FROM lease WHERE state = 'active'", [], |r| r.get(0))?;
        let mut st = c.prepare(
            "SELECT l.id, a.opaque_ref, a.email, d.id, l.started_at, l.ended_at, l.end_reason, e.eff_s, e.eff_src, l.reserved_seconds, l.last_heartbeat_at,
                    (SELECT COUNT(*) FROM lease_request q WHERE q.lease_id = l.id AND q.kind = 'renew')
             FROM lease l JOIN v_lease_eff e ON e.lease_id = l.id LEFT JOIN account a ON a.id = l.account_id
             LEFT JOIN device d ON d.account_id = l.account_id AND d.device_id = l.device_id
             WHERE l.state = ?1 ORDER BY l.started_at DESC, l.id LIMIT ?2 OFFSET ?3",
        )?;
        let items: Vec<Value> = st
            .query_map(params![state, size, (page - 1) * size], |r| {
                let started: i64 = r.get(4)?;
                let hb: Option<i64> = r.get(10)?;
                let active = state == "active";
                Ok(json!({
                    "lease_id": r.get::<_, String>(0)?, "account_ref": r.get::<_, Option<String>>(1)?, "email": r.get::<_, Option<String>>(2)?,
                    "device_ref": r.get::<_, Option<String>>(3)?, "started_at": iso_utc(started), "ended_at": opt_iso(r.get(5)?), "end_reason": r.get::<_, Option<String>>(6)?,
                    "elapsed_seconds": if active { json!(now - started) } else { Value::Null },
                    "seconds": r.get::<_, Option<i64>>(7)?, "seconds_source": r.get::<_, Option<String>>(8)?, "reserved_seconds": r.get::<_, i64>(9)?,
                    "heartbeat_age_seconds": hb.map(|h| json!((now - h).max(0))).unwrap_or(Value::Null), "renewals": r.get::<_, i64>(11)?,
                }))
            })?
            .collect::<Result<_, _>>()?;
        let mut out = paged(items, page, size, total);
        out["capacity"] = json!({"used": used, "max": max});
        out["capacity_full_24h"] = json!(count_capacity_full_24h(c, now)?);
        Ok(out)
    })?;
    reply(req, v)
}

// ---------- R22 su dung ----------

pub fn usage(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let by = one_of(req, "by", &["day", "month", "account"])?.unwrap_or_else(|| "day".into());
    let plan = one_of(req, "plan", &["trial", "plan", "pack", "none"])?;
    let w = windows(a);
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let default_from = match by.as_str() {
            "day" => w.day0 - 29 * DAY,
            "month" => month_bounds_days(w.now - 335 * DAY).0 * DAY,
            _ => w.month0,
        };
        let from = day_param(c, req, "from")?.unwrap_or(default_from);
        let to_day = day_param(c, req, "to")?.unwrap_or(w.day0);
        let to = to_day + DAY;
        if to <= from {
            return Err(invalid("to", "to phai khong som hon from"));
        }
        if (to - from) / DAY > RANGE_MAX_DAYS {
            return Err(invalid("from", "khoang thoi gian toi da 400 ngay"));
        }
        let key = match by.as_str() {
            "day" => "strftime('%Y-%m-%d', e.started_at, 'unixepoch')",
            "month" => "strftime('%Y-%m', e.started_at, 'unixepoch')",
            _ => "COALESCE(a.opaque_ref, '(deleted)')",
        };
        let mut p: Vec<Sql> = vec![Sql::Integer(from), Sql::Integer(to)];
        let mut extra = String::new();
        if let Some(pl) = &plan {
            p.push(Sql::Text(pl.clone()));
            extra = " AND a.plan = ?3".into();
        }
        let order = if by == "account" { "2 DESC, 1" } else { "1" };
        let sql = format!(
            "SELECT {key} AS k, SUM(COALESCE(e.eff_s, 0)), SUM(CASE WHEN a.plan = 'trial' THEN COALESCE(e.eff_s, 0) ELSE 0 END),
                    SUM(CASE WHEN a.plan IN ('plan', 'pack') THEN COALESCE(e.eff_s, 0) ELSE 0 END)
             FROM v_lease_eff e LEFT JOIN account a ON a.id = e.account_id
             WHERE e.started_at >= ?1 AND e.started_at < ?2{extra} GROUP BY k ORDER BY {order} LIMIT 5000"
        );
        let mut st = c.prepare(&sql)?;
        let mut total = 0i64;
        let rows: Vec<Value> = st
            .query_map(params_from_iter(p.iter()), |r| {
                let secs: i64 = r.get(1)?;
                total += secs;
                Ok(json!({"key": r.get::<_, String>(0)?, "seconds": secs, "trial_seconds": r.get::<_, i64>(2)?, "paid_seconds": r.get::<_, i64>(3)?}))
            })?
            .collect::<Result<_, _>>()?;
        Ok(json!({
            "by": by, "tz": "UTC", "from": iso_utc(from), "to": iso_utc(to), "simulated": a.svc.cfg.lease_backend != LeaseBackend::Real,
            "source_label": "Giay hieu luc cua lease (provider, client bao, quan sat), tinh theo ngay UTC luc lease bat dau",
            "rows": rows, "total_seconds": total,
        }))
    })?;
    reply(req, v)
}

// ---------- R23 chi phi ----------

pub fn spend(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let w = windows(a);
    let w_now = w.now;
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let sp = spend_row(c)?;
        let (day_s, month_s) = (usage_between(c, w.day0, w.day1)?, usage_between(c, w.month0, w.month1)?);
        let mut st = c.prepare(
            "SELECT strftime('%Y-%m-%d', started_at, 'unixepoch'), SUM(COALESCE(eff_s, 0)) FROM v_lease_eff WHERE started_at >= ?1 AND started_at < ?2 GROUP BY 1 ORDER BY 1",
        )?;
        let days: Vec<Value> = st
            .query_map(params![w.month0, w.day1], |r| {
                let s: i64 = r.get(1)?;
                Ok(json!({"day": r.get::<_, String>(0)?, "seconds": s, "usd_low": usd(cost_micro(s, sp.low)), "usd_high": usd(cost_micro(s, sp.high))}))
            })?
            .collect::<Result<_, _>>()?;
        let (hi_day, hi_month) = (cost_micro(day_s, sp.high), cost_micro(month_s, sp.high));
        Ok(json!({
            "tz": "UTC", "estimate": true,
            "formula": "(giay x don gia moi gio + 1800) / 3600, lam tron nguyen micro-USD",
            "pricing": {"low_usd_per_hour": usd(sp.low), "high_usd_per_hour": usd(sp.high)},
            "today": {"seconds": day_s, "usd_low": usd(cost_micro(day_s, sp.low)), "usd_high": usd(hi_day), "estimate": true},
            "month": {"seconds": month_s, "usd_low": usd(cost_micro(month_s, sp.low)), "usd_high": usd(hi_month), "estimate": true},
            "budget": {"day_usd": usd(sp.budget_day), "month_usd": usd(sp.budget_month), "day_ratio": ratio(hi_day, sp.budget_day), "month_ratio": ratio(hi_month, sp.budget_month)},
            "balance_note": balance_note_json(c, &sp, w_now)?,
            "days": days, "computed_at": iso_utc(w.now),
        }))
    })?;
    reply(req, v)
}

// ---------- R24 suc khoe ----------

/// AC-AD13.3: chay backend THAT ma (IdP gia bat, hoac `blocked_v1` tat, hoac pepper thieu, hoac tep bi mat de quyen khac 600)
/// thi chi bao `Loi` do kem chu. Gia lap thi khong bao gi. Khong dua duong dan tep vao ket qua (AC-AD13.9): chi ten bien.
pub(crate) fn config_warnings(real: bool, fake_idp: bool, blocked_v1_effective: bool, pepper_len: usize, secret_files: &[(String, std::path::PathBuf)]) -> Vec<Value> {
    use std::os::unix::fs::PermissionsExt;
    let mut w: Vec<Value> = Vec::new();
    if !real {
        return w;
    }
    if fake_idp {
        w.push(json!({"code": "fake_idp_on", "level": "error", "text": "Backend that nhung dang bat dang nhap gia lap"}));
    }
    if !blocked_v1_effective {
        w.push(json!({"code": "blocked_v1_off", "level": "error", "text": "Backend that nhung blocked_v1 dang tat"}));
    }
    if pepper_len < 16 {
        w.push(json!({"code": "pepper_missing", "level": "error", "text": "Backend that nhung pepper thieu hoac ngan hon 16 ky tu"}));
    }
    for (var, path) in secret_files {
        match std::fs::metadata(path) {
            Ok(m) if m.permissions().mode() & 0o077 != 0 => {
                w.push(json!({"code": "secret_file_mode", "level": "error", "var": var, "text": format!("Tep bi mat cua {var} khong co quyen 600 (nhom hoac nguoi khac doc duoc)")}));
            }
            Ok(_) => {}
            Err(_) => w.push(json!({"code": "secret_file_unreadable", "level": "error", "var": var, "text": format!("Khong kiem tra duoc quyen cua tep bi mat {var}")})),
        }
    }
    w
}

pub fn health(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let cfg = &a.svc.cfg;
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        // Khong dem duoc la `null`, khong bao gio 0: cac muc nay chua co nguon do o may chu.
        let writable = c.execute_batch("BEGIN IMMEDIATE; ROLLBACK;").is_ok();
        let pages: i64 = c.query_row("PRAGMA page_count", [], |r| r.get(0))?;
        let psize: i64 = c.query_row("PRAGMA page_size", [], |r| r.get(0))?;
        let used: i64 = c.query_row("SELECT COUNT(*) FROM lease WHERE state = 'active'", [], |r| r.get(0))?;
        let set = |s: bool| if s { "set" } else { "missing" };
        let secrets = json!({
            "pepper": set(cfg.pepper.len() >= 16),
            "google_client_secret": set(cfg.google_client_secret.is_some()),
            "drive_client_secret": set(cfg.drive_client_secret.is_some()),
            "soniox_key": set(cfg.soniox_api_key.is_some()),
        });
        // AC-AD13.3: chay duong that ma con cau hinh dev/thieu bi mat/tep bi mat de quyen rong thi bao `Loi` ro rang.
        let real = cfg.lease_backend == LeaseBackend::Real;
        let blocked_effective = crate::switches::blocked_v1(c, cfg).effective();
        let mut warnings = config_warnings(real, cfg.fake_idp_active(), blocked_effective, cfg.pepper.len(), &a.cfg.secret_files);
        warnings.extend(a.cfg.public_warnings());
        Ok(json!({
            "config_warnings": warnings,
            "server_up": true, "db_writable": writable, "sweeper_last_run": Value::Null,
            "lease_streams": {"used": used, "max": cfg.stream_cap},
            "disk_free": Value::Null, "db_size": pages * psize, "log_size": Value::Null, "errors_5xx_15m": Value::Null,
            "mode": backend_name(a), "version": env!("CARGO_PKG_VERSION"), "backup_last": Value::Null,
            "secrets_status": secrets, "admin_list_ok": a.list_problem().is_none(),
            "not_measured": ["sweeper_last_run", "disk_free", "log_size", "errors_5xx_15m", "backup_last"],
            "computed_at": iso_utc(a.svc.clock.now()),
        }))
    })?;
    reply(req, v)
}

// ---------- R30 / R34 / R40 / R41 / R53 cau hinh ----------

pub fn service(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        type Row = (i64, Option<String>, Option<String>, Option<i64>, Option<String>, i64);
        let r: Row = c.query_row(
            "SELECT s.pause_level, s.pause_reason, s.pause_note, s.pause_set_at, u.email, s.pause_auto FROM service_state s LEFT JOIN admin_user u ON u.id = s.pause_set_by WHERE s.id = 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
        )?;
        Ok(json!({
            "level": r.0, "source": r.1, "reason": r.2, "since": opt_iso(r.3), "set_by": r.4, "auto": r.5 != 0,
            "db_level": r.0, "effective_level": crate::switches::pause_level(c, &a.svc.cfg),
            "flags": {"pause_m1": crate::switches::flag_pause_level(&a.svc.cfg) >= 1, "pause_m2": crate::switches::flag_pause_level(&a.svc.cfg) >= 2, "blocked_v1_force": a.svc.cfg.blocked_v1 || crate::switches::flag_blocked_force(&a.svc.cfg)},
        }))
    })?;
    reply(req, v)
}

pub fn budget(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let w_now = a.svc.clock.now();
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let sp = spend_row(c)?;
        Ok(json!({
            "day_usd": usd(sp.budget_day), "month_usd": usd(sp.budget_month),
            "pricing": {"low_usd_per_hour": usd(sp.low), "high_usd_per_hour": usd(sp.high)},
            "balance_note": balance_note_json(c, &sp, w_now)?,
            "defaults": {"day_usd": 3, "month_usd": 10}, "version": sp.version,
        }))
    })?;
    reply(req, v)
}

pub fn quota_defaults(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let r: (i64, i64, String, i64, i64) = c.query_row("SELECT cap_day_seconds, cap_month_seconds, CAST(cap_warn_ratio AS TEXT), h_trial_seconds, version FROM quota_default WHERE id = 1", [], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })?;
        Ok(json!({"cap_day_seconds": r.0, "cap_month_seconds": r.1, "cap_warn_ratio": num_from_text(&r.2), "trial_seconds": r.3, "admin_quota_multiplier": 2, "version": r.4}))
    })?;
    reply(req, v)
}

pub fn account_quota(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let aref = req.params.iter().find(|(k, _)| k == "account_ref").map(|(_, v)| v.clone()).ok_or_else(not_found)?;
    let now = a.svc.clock.now();
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let id: Option<String> = c.query_row("SELECT id FROM account WHERE opaque_ref = ?1", params![aref], |r| r.get(0)).optional()?;
        let id = id.ok_or_else(not_found)?;
        let (effective, ov, admin_limit) = effective_quota(c, &id, now)?;
        Ok(json!({"account_ref": aref, "effective": effective, "override": ov, "admin_limit": admin_limit}))
    })?;
    reply(req, v)
}

pub fn blocked_v1(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let cfg = &a.svc.cfg;
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let bv = crate::switches::blocked_v1(c, cfg);
        let effective = bv.effective();
        let real = cfg.lease_backend == LeaseBackend::Real;
        let banner = match (effective, real) {
            (true, _) => "Dang chan: khong cap lease that.",
            (false, false) => "Da mo chan nhung backend dang gia lap: chua co lease that.",
            (false, true) => "DANG MO: lease that co the duoc cap va ton tien Soniox.",
        };
        Ok(json!({"effective": effective, "env": bv.env, "db": bv.db, "file": bv.file, "backend": backend_name(a), "real_effect": real && !effective, "banner": banner}))
    })?;
    reply(req, v)
}

// ---------- R50 allowlist ----------

pub fn allowlist(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let mut st = c.prepare(
            "SELECT l.email, u.email, l.added_at, EXISTS(SELECT 1 FROM account a WHERE lower(a.email) = l.email) FROM app_allowlist l LEFT JOIN admin_user u ON u.id = l.added_by ORDER BY l.email LIMIT 1000",
        )?;
        let items: Vec<Value> = st
            .query_map([], |r| Ok(json!({"email": r.get::<_, String>(0)?, "added_by": r.get::<_, Option<String>>(1)?, "added_at": iso_utc(r.get(2)?), "has_account": r.get::<_, i64>(3)? != 0})))?
            .collect::<Result<_, _>>()?;
        Ok(json!({"items": items, "version": Value::Null}))
    })?;
    reply(req, v)
}

// ---------- R60 / R61 canh bao ----------

pub fn alert_events(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let (page, size) = page_params(req)?;
    let active = bool_param(req, "active")?;
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let wh = match active {
            Some(true) => " WHERE e.state = 'open'",
            Some(false) => " WHERE e.state = 'resolved'",
            None => "",
        };
        let total: i64 = c.query_row(&format!("SELECT COUNT(*) FROM alert_event e{wh}"), [], |r| r.get(0))?;
        let mut st = c.prepare(&format!(
            "SELECT e.id, e.rule_code, r.title, e.level, e.state, e.subject_key, e.opened_at, e.resolved_at, e.sent_count, e.suppressed_count, e.context_json,
                    EXISTS(SELECT 1 FROM alert_outbox o WHERE o.event_id = e.id AND o.kind = 'alert' AND o.is_test = 0 AND o.state = 'failed')
             FROM alert_event e JOIN alert_rule r ON r.rule_code = e.rule_code{wh} ORDER BY e.opened_at DESC, e.id LIMIT ?1 OFFSET ?2"
        ))?;
        let items: Vec<Value> = st
            .query_map(params![size, (page - 1) * size], |r| {
                Ok(json!({
                    "event_id": r.get::<_, String>(0)?, "rule_code": r.get::<_, String>(1)?, "title": r.get::<_, String>(2)?, "level": r.get::<_, String>(3)?,
                    "state": r.get::<_, String>(4)?, "subject_key": r.get::<_, String>(5)?, "opened_at": iso_utc(r.get(6)?), "resolved_at": opt_iso(r.get(7)?),
                    "sent_count": r.get::<_, i64>(8)?, "suppressed_count": r.get::<_, i64>(9)?, "context": parse_json(r.get(10)?),
                    // AC-AD15.6: tin cua su co nay that bai het luot (ca kenh chinh lan du phong) -> giao dien hien banner "khong gui duoc canh bao".
                    "delivery_failed": r.get::<_, i64>(11)? != 0,
                }))
            })?
            .collect::<Result<_, _>>()?;
        Ok(paged(items, page, size, total))
    })?;
    reply(req, v)
}

pub fn alert_rules(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let now = a.svc.clock.now();
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let mut st = c.prepare("SELECT rule_code, title, level, enabled, params_json, cooldown_seconds, snoozed_until, version, updated_at FROM alert_rule ORDER BY rule_code")?;
        let items: Vec<Value> = st
            .query_map([], |r| {
                let snooze: Option<i64> = r.get(6)?;
                Ok(json!({
                    "rule_code": r.get::<_, String>(0)?, "title": r.get::<_, String>(1)?, "level": r.get::<_, String>(2)?, "enabled": r.get::<_, i64>(3)? != 0,
                    "params": parse_json(r.get(4)?), "cooldown_seconds": r.get::<_, Option<i64>>(5)?,
                    "snoozed_until": snooze.filter(|s| *s > now).map(iso_utc), "version": r.get::<_, i64>(7)?, "updated_at": iso_utc(r.get(8)?),
                }))
            })?
            .collect::<Result<_, _>>()?;
        Ok(json!({"items": items}))
    })?;
    reply(req, v)
}

/// Che dia chi nguoi nhan: email giu ky tu dau va ten mien, ma Zalo giu 3 ky tu cuoi.
pub(super) fn mask_address(addr: &str) -> String {
    match addr.split_once('@') {
        Some((user, domain)) => format!("{}***@{domain}", user.chars().next().map(String::from).unwrap_or_default()),
        None => {
            let n = addr.chars().count();
            format!("***{}", addr.chars().skip(n.saturating_sub(3)).collect::<String>())
        }
    }
}

pub fn alert_recipients(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let owner = principal(req)?.role == Role::Owner;
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let mut st = c.prepare("SELECT id, display_name, channel, address, zalo_thread_type, min_level, fallback_channel, fallback_address, active, version FROM alert_recipient ORDER BY created_at, id")?;
        let items: Vec<Value> = st
            .query_map([], |r| {
                let addr: String = r.get(3)?;
                let fb: Option<String> = r.get(7)?;
                let show = |s: String| if owner { s } else { mask_address(&s) };
                Ok(json!({
                    "id": r.get::<_, String>(0)?, "display_name": r.get::<_, String>(1)?, "channel": r.get::<_, String>(2)?, "address": show(addr),
                    "zalo_thread_type": r.get::<_, Option<i64>>(4)?, "min_level": r.get::<_, String>(5)?, "fallback_channel": r.get::<_, Option<String>>(6)?,
                    "fallback_address": fb.map(show), "active": r.get::<_, i64>(8)? != 0, "version": r.get::<_, i64>(9)?, "address_masked": !owner,
                }))
            })?
            .collect::<Result<_, _>>()?;
        Ok(json!({"items": items}))
    })?;
    reply(req, v)
}

pub fn alert_settings(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let owner = principal(req)?.role == Role::Owner;
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let r = c.query_row(
            "SELECT cooldown_warn_seconds, cooldown_urgent_seconds, urgent_max_per_incident, channel_cap_per_hour, digest_hour_local, digest_tz, quiet_enabled, quiet_start_hour, quiet_end_hour, version, zalo_credential_ref, email_credential_ref
             FROM alert_config WHERE id = 1",
            [],
            |r| {
                Ok(json!({
                    "cooldown_warn_seconds": r.get::<_, i64>(0)?, "cooldown_urgent_seconds": r.get::<_, i64>(1)?, "urgent_max_per_incident": r.get::<_, i64>(2)?,
                    "channel_cap_per_hour": r.get::<_, i64>(3)?, "digest_hour_local": r.get::<_, i64>(4)?, "digest_tz": r.get::<_, String>(5)?,
                    "quiet": {"enabled": r.get::<_, i64>(6)? != 0, "start_hour": r.get::<_, Option<i64>>(7)?, "end_hour": r.get::<_, Option<i64>>(8)?},
                    "version": r.get::<_, i64>(9)?,
                    // Chi TEN tham chieu, khong phai gia tri; van chi owner thay (ten bien moi truong la thong tin ha tang).
                    "credential_refs": if owner { json!({"zalo": r.get::<_, Option<String>>(10)?, "email": r.get::<_, Option<String>>(11)?}) } else { Value::Null },
                }))
            },
        )?;
        let mut r = r;
        if !owner {
            if let Value::Object(m) = &mut r {
                m.remove("credential_refs");
            }
        }
        Ok(r)
    })?;
    reply(req, v)
}

// ---------- R70 / R72 / R73 nhat ky va dang nhap that bai ----------

pub fn audit_list(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let (page, size) = page_params(req)?;
    let actor = text_param(req, "actor", 254)?;
    let action = text_param(req, "action", 40)?;
    let subject = text_param(req, "subject", 254)?;
    let q = text_param(req, "q", 100)?;
    let result = one_of(req, "result", &["ok", "denied", "error", "noop"])?;
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let from = day_param(c, req, "from")?;
        let to = day_param(c, req, "to")?.map(|t| t + DAY);
        let mut p: Vec<Sql> = vec![];
        let mut conds: Vec<String> = vec![];
        let mut add = |cond: &str, v: Sql| {
            p.push(v);
            conds.push(cond.replace('?', &format!("?{}", p.len())));
        };
        if let Some(x) = actor {
            add("lower(actor_email) = ?", Sql::Text(x.to_lowercase()));
        }
        if let Some(x) = action {
            add("action = ?", Sql::Text(x));
        }
        if let Some(x) = subject {
            add("target_id = ?", Sql::Text(x));
        }
        if let Some(x) = result {
            add("result = ?", Sql::Text(x));
        }
        if let Some(x) = from {
            add("ts >= ?", Sql::Integer(x));
        }
        if let Some(x) = to {
            add("ts < ?", Sql::Integer(x));
        }
        if let Some(x) = q {
            p.push(Sql::Text(like(&x)));
            let n = p.len();
            conds.push(format!("(lower(actor_email) LIKE ?{n} ESCAPE '\\' OR lower(action) LIKE ?{n} ESCAPE '\\' OR lower(COALESCE(target_id,'')) LIKE ?{n} ESCAPE '\\' OR lower(COALESCE(reason,'')) LIKE ?{n} ESCAPE '\\')"));
        }
        let wh = if conds.is_empty() { String::new() } else { format!(" WHERE {}", conds.join(" AND ")) };
        let total: i64 = c.query_row(&format!("SELECT COUNT(*) FROM admin_audit_log{wh}"), params_from_iter(p.iter()), |r| r.get(0))?;
        let sql = format!(
            "SELECT id, ts, actor_email, actor_role, action, target_type, target_id, before_json, after_json, reason, result, request_id, detail_json FROM admin_audit_log{wh} ORDER BY id DESC LIMIT {size} OFFSET {}",
            (page - 1) * size
        );
        let mut st = c.prepare(&sql)?;
        let items: Vec<Value> = st
            .query_map(params_from_iter(p.iter()), |r| {
                Ok(json!({
                    "id": r.get::<_, i64>(0)?, "at": iso_utc(r.get(1)?), "actor_email": r.get::<_, String>(2)?, "actor_role": r.get::<_, String>(3)?, "action": r.get::<_, String>(4)?,
                    "target_type": r.get::<_, Option<String>>(5)?, "target_id": r.get::<_, Option<String>>(6)?, "before": parse_json(r.get(7)?), "after": parse_json(r.get(8)?),
                    "reason": r.get::<_, Option<String>>(9)?, "result": r.get::<_, String>(10)?, "request_id": r.get::<_, Option<String>>(11)?, "detail": parse_json(r.get(12)?),
                }))
            })?
            .collect::<Result<_, _>>()?;
        Ok(paged(items, page, size, total))
    })?;
    reply(req, v)
}

const FAIL_CODES: [&str; 9] = ["email_not_allowed", "admin_not_allowed", "invalid_token", "nonce_invalid", "nonce_expired", "nonce_reused", "rate_limited", "account_locked", "device_limit"];

pub fn auth_failures(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let (page, size) = page_params(req)?;
    let place = one_of(req, "place", &["app", "dashboard"])?;
    let code = one_of(req, "code", &FAIL_CODES)?;
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let from = day_param(c, req, "from")?;
        let to = day_param(c, req, "to")?.map(|t| t + DAY);
        let mut p: Vec<Sql> = vec![];
        let mut conds: Vec<String> = vec![];
        let mut add = |cond: &str, v: Sql| {
            p.push(v);
            conds.push(cond.replace('?', &format!("?{}", p.len())));
        };
        if let Some(x) = place {
            add("scope = ?", Sql::Text(x));
        }
        if let Some(x) = code {
            add("code = ?", Sql::Text(x));
        }
        if let Some(x) = from {
            add("last_at >= ?", Sql::Integer(x));
        }
        if let Some(x) = to {
            add("last_at < ?", Sql::Integer(x));
        }
        let wh = if conds.is_empty() { String::new() } else { format!(" WHERE {}", conds.join(" AND ")) };
        let total: i64 = c.query_row(&format!("SELECT COUNT(*) FROM admin_login_failure{wh}"), params_from_iter(p.iter()), |r| r.get(0))?;
        let sql = format!("SELECT scope, code, email, source, count, first_at, last_at FROM admin_login_failure{wh} ORDER BY last_at DESC, id DESC LIMIT {size} OFFSET {}", (page - 1) * size);
        let mut st = c.prepare(&sql)?;
        let items: Vec<Value> = st
            .query_map(params_from_iter(p.iter()), |r| {
                Ok(json!({
                    "place": r.get::<_, String>(0)?, "code": r.get::<_, String>(1)?, "email": r.get::<_, Option<String>>(2)?, "source": r.get::<_, String>(3)?,
                    "count": r.get::<_, i64>(4)?, "first_at": iso_utc(r.get(5)?), "last_at": iso_utc(r.get(6)?),
                }))
            })?
            .collect::<Result<_, _>>()?;
        Ok(paged(items, page, size, total))
    })?;
    reply(req, v)
}

pub fn auth_failures_hourly(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let hours = match req.query_param("hours") {
        None => 24,
        Some(s) => s.parse::<i64>().ok().filter(|h| (1..=168).contains(h)).ok_or_else(|| invalid("hours", "hours phai tu 1 den 168"))?,
    };
    let now = a.svc.clock.now();
    let end = (now / 3600 + 1) * 3600;
    let start = end - hours * 3600;
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let mut st = c.prepare("SELECT (last_at - last_at % 3600), scope, SUM(count) FROM admin_login_failure WHERE last_at >= ?1 AND last_at < ?2 GROUP BY 1, 2")?;
        let mut buckets: Vec<(i64, i64, i64)> = (0..hours).map(|i| (start + i * 3600, 0, 0)).collect();
        let rows = st.query_map(params![start, end], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?)))?;
        for row in rows {
            let (h, scope, n) = row?;
            if let Some(b) = buckets.get_mut(((h - start) / 3600) as usize) {
                if scope == "app" {
                    b.1 += n;
                } else {
                    b.2 += n;
                }
            }
        }
        let items: Vec<Value> = buckets.into_iter().map(|(h, app, dash)| json!({"hour_start": iso_utc(h), "app": app, "dashboard": dash})).collect();
        Ok(json!({"tz": "UTC", "hours": hours, "items": items}))
    })?;
    reply(req, v)
}

// ---------- R90 / R92 / R95 phien ban, tinh nang, bi mat ----------

pub fn app_versions(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let now = a.svc.clock.now();
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let mut st = c.prepare("SELECT platform, latest_version, recommended_min_version, required_min_version, download_url, note, version, updated_at FROM app_version_policy ORDER BY platform")?;
        let policies: Vec<Value> = st
            .query_map([], |r| {
                Ok(json!({
                    "platform": r.get::<_, String>(0)?, "latest_version": r.get::<_, String>(1)?, "recommended_min_version": r.get::<_, String>(2)?,
                    "required_min_version": r.get::<_, String>(3)?, "download_url": r.get::<_, Option<String>>(4)?, "note": r.get::<_, Option<String>>(5)?,
                    "version": r.get::<_, i64>(6)?, "updated_at": iso_utc(r.get(7)?),
                }))
            })?
            .collect::<Result<_, _>>()?;
        let mut st = c.prepare("SELECT platform, app_version, COUNT(*) FROM device_app_version WHERE last_seen_at >= ?1 GROUP BY platform, app_version ORDER BY platform, MAX(version_key) DESC")?;
        let distribution: Vec<Value> = st
            .query_map(params![now - 30 * DAY], |r| Ok(json!({"platform": r.get::<_, String>(0)?, "app_version": r.get::<_, String>(1)?, "devices_30d": r.get::<_, i64>(2)?})))?
            .collect::<Result<_, _>>()?;
        // ADR 24.10 muc 12: app chua gui `app_version` thi `devices_by_version` la null (khong dua so 0 gay hieu lam).
        let reporting: i64 = c.query_row("SELECT COUNT(*) FROM device_app_version WHERE last_seen_at >= ?1", params![now - 30 * DAY], |r| r.get(0))?;
        let total: i64 = c.query_row("SELECT COUNT(*) FROM device", [], |r| r.get(0))?;
        let by_version = if reporting == 0 { Value::Null } else { Value::Array(distribution.clone()) };
        Ok(json!({"policies": policies, "distribution": distribution, "devices_reporting": reporting, "devices_total": total, "devices_by_version": by_version}))
    })?;
    reply(req, v)
}

/// Danh muc tinh nang khai bao trong ma (ADR-27 AC-AD19): khoa, mo ta, mac dinh, xu ly khi loi, pham vi.
/// Bon tinh nang cot loi (`local_recording`, `byok`, `history_view`, `data_export`) khong bao gio tat tu xa.
pub const FEATURES: [(&str, &str, bool, &str, &str); 5] = [
    ("ask_ai_javis", "Hoi AI qua Javis trong app", true, "off", "app"),
    ("drive_sync", "Dong bo ban ghi sang Google Drive", true, "keep_last", "app"),
    ("meeting_detect", "Tu nhan biet cuoc hop", true, "keep_last", "app"),
    ("ai_summary", "Tom tat bang AI", true, "off", "app"),
    ("lease_issue", "Cap lease Soniox moi", true, "off", "server"),
];

pub fn features(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let mut items = vec![];
        for (key, desc, default, on_err, scope) in FEATURES {
            let row: Option<(i64, Option<String>, i64)> = c
                .query_row("SELECT enabled, reason, updated_at FROM feature_flag WHERE feature_key = ?1", params![key], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                .optional()?;
            items.push(json!({
                "feature_key": key, "description": desc, "default_value": default, "current_value": row.as_ref().map(|r| r.0 != 0).unwrap_or(default),
                "on_error_default": on_err, "scope": scope, "reason": row.as_ref().and_then(|r| r.1.clone()), "updated_at": row.as_ref().map(|r| iso_utc(r.2)),
            }));
        }
        Ok(json!({"items": items, "locked_core": ["local_recording", "byok", "history_view", "data_export"]}))
    })?;
    reply(req, v)
}

pub fn secrets_status(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let cfg = &a.svc.cfg;
    let now = a.svc.clock.now();
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let present = [
            ("pepper", cfg.pepper.len() >= 16, "RLT_ACCOUNT_PEPPER_FILE"),
            ("google_client_secret", cfg.google_client_secret.is_some(), "RLT_GOOGLE_CLIENT_SECRET_FILE"),
            ("drive_client_secret", cfg.drive_client_secret.is_some(), "RLT_DRIVE_OAUTH_CLIENT_SECRET_FILE"),
            ("soniox_key", cfg.soniox_api_key.is_some(), "RLT_SONIOX_API_KEY_FILE"),
        ];
        let mut items = vec![];
        for (name, set, var) in present {
            let rot: Option<i64> = c.query_row("SELECT MAX(rotated_on) FROM secret_rotation_note WHERE secret_name = ?1", params![name], |r| r.get(0))?;
            // AC-AD13.5: chi quyen tep dung/sai va ngay sua tep; khong bao gio gia tri, do dai hay bam. Bi mat khong tu tep thi la null.
            let meta = a.cfg.secret_files.iter().find(|(v, _)| v == var).and_then(|(_, p)| std::fs::metadata(p).ok());
            let mode_ok = meta.as_ref().map(|m| std::os::unix::fs::PermissionsExt::mode(&m.permissions()) & 0o077 == 0);
            let modified = meta.as_ref().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs() as i64);
            items.push(json!({
                "secret_name": name, "status": if set { "set" } else { "missing" },
                "file_mode_ok": mode_ok, "file_modified_on": modified.map(|t| iso_utc(t)[..10].to_string()),
                "last_rotated_on": opt_iso(rot), "rotated_days_ago": rot.map(|t| ((now - t) / DAY).max(0)),
            }));
        }
        Ok(json!({"items": items}))
    })?;
    reply(req, v)
}

// ---------- R97 danh sach quan tri ----------

pub fn admins(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let mut st = c.prepare("SELECT u.email, u.role, u.active, u.created_at, (SELECT MAX(s.created_at) FROM admin_session s WHERE s.admin_id = u.id) FROM admin_user u WHERE u.active = 1 ORDER BY u.email")?;
        let items: Vec<Value> = st
            .query_map([], |r| Ok(json!({"email": r.get::<_, String>(0)?, "role": r.get::<_, String>(1)?, "active": r.get::<_, i64>(2)? != 0, "created_at": iso_utc(r.get(3)?), "last_login_at": opt_iso(r.get(4)?)})))?
            .collect::<Result<_, _>>()?;
        Ok(json!({"items": items}))
    })?;
    reply(req, v)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn go_khoa_doanh_thu_de_quy() {
        let mut v = json!({"a": 1, "revenue_usd": 5, "x": {"mrr": 1, "keep": [{"paying": 2, "ok": 3}]}});
        strip_revenue(&mut v);
        assert_eq!(v, json!({"a": 1, "x": {"keep": [{"ok": 3}]}}));
    }

    #[test]
    fn cong_thuc_chi_uoc_tinh() {
        // 3600 giay x 240000 micro/gio = 240000; 1 giay -> (240000 + 1800) / 3600 = 67
        assert_eq!(cost_micro(3600, 240_000), 240_000);
        assert_eq!(cost_micro(1, 240_000), 67);
        assert_eq!(cost_micro(0, 240_000), 0);
    }

    #[test]
    fn che_dia_chi() {
        assert_eq!(mask_address("chu@example.test"), "c***@example.test");
        assert_eq!(mask_address("1234567890"), "***890");
    }

    #[test]
    fn like_thoat_ky_tu_dac_biet() {
        assert_eq!(like("a%b_c\\"), "%a\\%b\\_c\\\\%");
    }

    fn tep_tam(name: &str, mode: u32) -> std::path::PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let p = std::env::temp_dir().join(format!("rlt-m9-{}-{}-{name}", std::process::id(), mode));
        std::fs::write(&p, b"khong-phai-bi-mat-that").unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(mode)).unwrap();
        p
    }

    fn codes(w: &[Value]) -> Vec<String> {
        let mut c: Vec<String> = w.iter().map(|x| x["code"].as_str().unwrap().to_string()).collect();
        c.sort();
        c
    }

    /// AC-AD13.3: backend that + tep bi mat co quyen khac 600 thi bao `Loi` do; 600 thi khong bao; gia lap thi khong bao gi.
    #[test]
    fn canh_bao_tep_bi_mat_khong_chmod_600() {
        let ok = tep_tam("ok", 0o600);
        let nhom = tep_tam("nhom", 0o640);
        let moi = tep_tam("moi", 0o644);
        let ro_nhom = tep_tam("rw-nhom", 0o660);
        let files = |v: Vec<(&str, &std::path::Path)>| v.into_iter().map(|(n, p)| (n.to_string(), p.to_path_buf())).collect::<Vec<_>>();
        let sach = config_warnings(true, false, true, 32, &files(vec![("RLT_ACCOUNT_PEPPER_FILE", &ok)]));
        assert!(sach.is_empty(), "{sach:?}");
        let w = config_warnings(true, false, true, 32, &files(vec![("RLT_ACCOUNT_PEPPER_FILE", &ok), ("RLT_SONIOX_API_KEY_FILE", &nhom), ("RLT_GOOGLE_CLIENT_SECRET_FILE", &moi), ("RLT_DRIVE_OAUTH_CLIENT_SECRET_FILE", &ro_nhom)]));
        assert_eq!(codes(&w), ["secret_file_mode", "secret_file_mode", "secret_file_mode"], "{w:?}");
        assert!(w.iter().all(|x| x["level"] == "error"));
        // Loi ten bien de nguoi van hanh biet tep nao, nhung KHONG lo duong dan tep (AC-AD13.9).
        let txt = serde_json::to_string(&w).unwrap();
        assert!(txt.contains("RLT_SONIOX_API_KEY_FILE") && txt.contains("600"), "{txt}");
        assert!(!txt.contains(&std::env::temp_dir().to_string_lossy().to_string()), "lo duong dan: {txt}");
        // Gia lap thi khong bao.
        assert!(config_warnings(false, false, true, 32, &files(vec![("RLT_SONIOX_API_KEY_FILE", &nhom)])).is_empty());
        for p in [ok, nhom, moi, ro_nhom] {
            let _ = std::fs::remove_file(p);
        }
    }

    /// AC-AD13.3: pepper thieu hoac ngan o backend that bao `Loi`; day du thi khong.
    #[test]
    fn canh_bao_pepper_thieu_o_backend_that() {
        assert_eq!(codes(&config_warnings(true, false, true, 0, &[])), ["pepper_missing"]);
        assert_eq!(codes(&config_warnings(true, false, true, 15, &[])), ["pepper_missing"]);
        assert!(config_warnings(true, false, true, 16, &[]).is_empty());
        assert!(config_warnings(false, false, true, 0, &[]).is_empty(), "gia lap khong can pepper that");
    }

    /// Tep khong doc duoc (khong ton tai) khong lam `/health` hong va khong bi coi la 600.
    #[test]
    fn tep_bi_mat_khong_ton_tai_thi_bao_khong_doc_duoc() {
        let w = config_warnings(true, false, true, 32, &[("RLT_ACCOUNT_PEPPER_FILE".to_string(), std::path::PathBuf::from("/khong/ton/tai/rlt-m9"))]);
        assert_eq!(codes(&w), ["secret_file_unreadable"], "{w:?}");
    }
}
