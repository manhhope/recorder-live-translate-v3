//! M5: doanh thu UOC TINH, gia kich ban co phien ban, so cai thu cong chi them (R102..R108).
//!
//! Nguyen tac (ADR-27 muc 24, 25; spec US-AD22..25; Q-AD4 = A):
//! - Khong co truong "doanh thu thuc": moi so deu la UOC TINH (kich ban) hoac SO THU CONG do chu nhap, co nhan.
//! - Phan quyen: admin xem tong (R102, R104, R106 da che `account_ref`/`note`); chi owner xem theo nguoi (R103) va ghi (R105, R107, R108).
//! - Tien la micro-USD nguyen; mac dinh chi di qua `money` khi can chuoi USD.
//! - So cai chi them: sai thi them dong `void` dao dung dong goc (trigger CSDL ep). Khong sua, khong xoa.

use super::analytics::{data_from, day_iso, env, instant, live, Env};
use super::audit::{with_audit, AuditAction, AuditDraft};
use super::delta::{compare, pct_json, range_json, round_div};
use super::read::{invalid as bad_query, one_of, page_params, paged, principal as read_principal, reply};
use super::server::{AdminRequest, AdminResponse};
use super::write::{body, int_required, invalid, not_found, param, principal, reason, text, REASON_MIN};
use super::{iso_utc, AdminService};
use crate::caps::{day_of, days_from_civil, month_bounds_days, DAY};
use crate::service::{ApiError, ApiResult};
use crate::util::random_hex;
use rusqlite::{params, Connection, OptionalExtension, Transaction};
use serde_json::{json, Map, Value};

/// Gia ban goi toi da cho kich ban: 10.000 USD / thang (micro-USD).
pub const PRICE_MAX: i64 = 10_000_000_000;
/// Moi dong so cai toi da 10.000 USD (be hon gioi han 1.000.000 USD cua CSDL).
pub const ENTRY_MAX: i64 = 10_000_000_000;
/// `recorded_for` khong som hon so ngay nay so voi hom nay.
pub const BACKDATE_MAX_DAYS: i64 = 366;
const NOTE_MAX: usize = 200;
const REQUEST_ID_MAX: usize = 64;
const LABEL_ESTIMATE: &str = "ƯỚC TÍNH / MÔ PHỎNG";
const LABEL_MANUAL: &str = "SỐ THU CÔNG DO CHỦ NHẬP";

// ---------- thang ----------

/// `YYYY-MM` -> (so ngay dau thang). Sai dinh dang hoac nam < 1970 -> None.
fn parse_month(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() != 7 || b[4] != b'-' || !b.iter().enumerate().all(|(i, c)| i == 4 || c.is_ascii_digit()) {
        return None;
    }
    let (y, m) = (s.get(0..4)?.parse::<i64>().ok()?, s.get(5..7)?.parse::<i64>().ok()?);
    if !(1..=12).contains(&m) || y < 1970 {
        return None;
    }
    Some(days_from_civil(y, m, 1))
}

fn month_label(first_day: i64) -> String {
    day_iso(first_day * DAY)[..7].to_string()
}

/// Cac moc cua mot thang theo giay: `[start, end)`.
struct Month {
    start: i64,
    end: i64,
    days: i64,
}

fn month_of_ts(ts: i64) -> Month {
    let (s, n) = month_bounds_days(ts);
    Month { start: s * DAY, end: n * DAY, days: n - s }
}

fn month_param(req: &AdminRequest, e: &Env, from: i64) -> ApiResult<Month> {
    let cur = month_of_ts(e.now);
    let first = month_of_ts(from);
    let Some(raw) = req.query_param("month").filter(|s| !s.is_empty()) else { return Ok(cur) };
    let range = || {
        ApiError::new(400, "analytics_range_invalid", "thang ngoai pham vi co du lieu")
            .with(json!({"field": "month", "min": month_label(first.start / DAY), "max": month_label(cur.start / DAY)}))
    };
    let Some(d) = parse_month(raw) else { return Err(bad_query("month", "thang phai dang YYYY-MM")) };
    if d * DAY < first.start || d * DAY > cur.start {
        return Err(range());
    }
    Ok(month_of_ts(d * DAY))
}

// ---------- so lieu thang ----------

/// Chi phi uoc tinh va giay hieu luc cua mot thang (ngay da chot tu `metric_daily`, hom nay tu `lease`).
struct MonthCost {
    low: i64,
    high: i64,
    seconds: i64,
    days_known: i64,
}

fn month_cost(c: &Connection, e: &Env, m: &Month) -> ApiResult<MonthCost> {
    let today0 = day_of(e.now) * DAY;
    let (low, high, secs, n): (i64, i64, i64, i64) = c.query_row(
        "SELECT COALESCE(SUM(est_cost_low_micro_usd), 0), COALESCE(SUM(est_cost_high_micro_usd), 0), COALESCE(SUM(seconds_eff), 0), COUNT(*)
         FROM metric_daily WHERE backend = ?1 AND data_status <> 'missing' AND day_start >= ?2 AND day_start < ?3 AND day_start < ?4",
        params![e.backend, m.start, m.end, today0],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
    )?;
    let mut t = MonthCost { low, high, seconds: secs, days_known: n };
    if today0 >= m.start && today0 < m.end {
        let v = live(c, e, today0, e.now, false)?;
        t.low += v.cost_low.unwrap_or(0);
        t.high += v.get("cost_micro_usd").unwrap_or(0);
        t.seconds += v.get("seconds_eff").unwrap_or(0);
        t.days_known += 1;
    }
    Ok(t)
}

struct Manual {
    receipts: i64,
    refunds: i64,
    entries: i64,
}

fn manual_month(c: &Connection, m: &Month) -> ApiResult<Manual> {
    let (r, f, n): (i64, i64, i64) = c.query_row(
        "SELECT COALESCE(SUM(CASE WHEN amount_micro_usd > 0 THEN amount_micro_usd END), 0), COALESCE(SUM(CASE WHEN amount_micro_usd < 0 THEN amount_micro_usd END), 0),
                COALESCE(SUM(kind <> 'void'), 0)
         FROM revenue_entry WHERE recorded_for >= ?1 AND recorded_for < ?2",
        params![m.start, m.end],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    Ok(Manual { receipts: r, refunds: f, entries: n })
}

struct Scenario {
    price: Option<i64>,
    version: i64,
    plan_accounts: Option<i64>,
}

fn scenario_row(c: &Connection) -> rusqlite::Result<(Option<i64>, i64)> {
    c.query_row("SELECT plan_price_micro_usd_per_month, version FROM revenue_config WHERE id = 1", [], |r| Ok((r.get(0)?, r.get(1)?)))
}

/// So tai khoan goi tra phi trong thang: hien tai (thang nay) hoac lan chup cuoi cung cua thang (thang cu).
fn plan_accounts(c: &Connection, e: &Env, m: &Month) -> ApiResult<Option<i64>> {
    if e.now >= m.start && e.now < m.end {
        return Ok(Some(instant(c, e)?.paying));
    }
    Ok(c.query_row(
        "SELECT accounts_paying FROM metric_daily WHERE backend = ?1 AND origin = 'snapshot' AND accounts_paying IS NOT NULL AND day_start >= ?2 AND day_start < ?3
         ORDER BY day_start DESC LIMIT 1",
        params![e.backend, m.start, m.end],
        |r| r.get(0),
    )
    .optional()?)
}

fn scenario(c: &Connection, e: &Env, m: &Month) -> ApiResult<Scenario> {
    let (price, version) = scenario_row(c)?;
    Ok(Scenario { price, version, plan_accounts: plan_accounts(c, e, m)? })
}

fn margin_pct(margin: i64, revenue: i64) -> Value {
    if revenue == 0 {
        return Value::Null;
    }
    pct_json(Some(round_div(margin as i128 * 1000, revenue as i128) as i64))
}

// ---------- R102 ----------

pub fn month_revenue(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let e = env(a, c)?;
        let today0 = day_of(e.now) * DAY;
        let from = data_from(c, &e.backend, today0)?;
        let m = month_param(req, &e, from)?;
        let cost = month_cost(c, &e, &m)?;
        let man = manual_month(c, &m)?;
        let sc = scenario(c, &e, &m)?;
        let scenario_rev = sc.price.zip(sc.plan_accounts).map(|(p, n)| p.saturating_mul(n));
        let net = man.receipts + man.refunds;
        let elapsed = if e.now >= m.end { m.days } else { ((e.now - m.start) / DAY + 1).clamp(0, m.days) };
        let is_current = e.now >= m.start && e.now < m.end;

        // Chi phi theo nhom: dung chi phi nguoi dung tra phi o `usage_daily_account` (hom nay them tu lease).
        let (trial, paying) = cost_by_kind(c, &e, &m, &cost)?;

        let margin_scenario = match scenario_rev {
            Some(rv) => json!({"state": "ok", "low_micro_usd": rv - cost.high, "high_micro_usd": rv - cost.low, "pct_low": margin_pct(rv - cost.high, rv), "pct_high": margin_pct(rv - cost.low, rv)}),
            None => json!({"state": "unavailable", "low_micro_usd": Value::Null, "high_micro_usd": Value::Null, "pct_low": Value::Null, "pct_high": Value::Null}),
        };
        let margin_manual = if man.entries > 0 {
            json!({"state": "ok", "low_micro_usd": net - cost.high, "high_micro_usd": net - cost.low, "pct_state": if net == 0 { "na" } else { "ok" },
                   "pct_low": margin_pct(net - cost.high, net), "pct_high": margin_pct(net - cost.low, net)})
        } else {
            json!({"state": "unavailable", "low_micro_usd": Value::Null, "high_micro_usd": Value::Null, "pct_state": "na", "pct_low": Value::Null, "pct_high": Value::Null})
        };

        let mut pre = vec![];
        if sc.price.is_none() {
            pre.push("scenario_price_not_set");
        }
        if sc.plan_accounts.is_none() {
            pre.push("no_plan_snapshot_for_month");
        }
        if man.entries == 0 {
            pre.push("no_manual_entries");
        }
        if cost.days_known < elapsed {
            pre.push("cost_days_missing");
        }
        if e.backend == "simulated" {
            pre.push("simulated_data");
        }

        let prev = vs_prev(c, &e, &m, from, cost.high, net, scenario_rev)?;
        Ok(json!({
            "month": month_label(m.start / DAY), "tz": "UTC", "simulated": e.backend == "simulated",
            "as_of_day": day_iso(e.now.min(m.end - 1) / DAY * DAY),
            "partial": {"is_partial": is_current, "days_elapsed": elapsed, "days_in_month": m.days},
            "labels": [LABEL_ESTIMATE],
            "tiers": {
                "real": {"available": false, "reason": "no_payment_source"},
                "manual": {"available": true, "label": LABEL_MANUAL, "receipts_micro_usd": man.receipts, "refunds_micro_usd": man.refunds, "net_micro_usd": net, "entries": man.entries},
                "scenario": {
                    "available": scenario_rev.is_some(), "configured": sc.price.is_some(), "label": LABEL_ESTIMATE,
                    "plan_price_micro_usd_per_month": sc.price, "plan_accounts": sc.plan_accounts,
                    "revenue_micro_usd": scenario_rev, "pack": "not_counted", "config_version": sc.version,
                },
            },
            "cost": {"estimate": true, "total": range_json(Some(cost.low), Some(cost.high)), "trial": range_json(Some(trial.0), Some(trial.1)), "paying": range_json(Some(paying.0), Some(paying.1))},
            "margin": {"scenario": margin_scenario, "manual": margin_manual, "note_code": "margin_is_estimate"},
            "vs_prev_month": prev,
            "preconditions": pre,
            "computed_at": iso_utc(e.now),
        }))
    })?;
    reply(req, v)
}

/// Tach chi phi thang theo nhom (dung thu, tra phi) bang cach chia theo giay cua tung nhom; tong hai nhom = tong chi phi.
fn cost_by_kind(c: &Connection, e: &Env, m: &Month, total: &MonthCost) -> ApiResult<((i64, i64), (i64, i64))> {
    let per_kind = account_seconds(c, e, m)?;
    let (mut s_trial, mut s_paid) = (0i64, 0i64);
    for r in &per_kind {
        if r.plan_kind == "plan" || r.plan_kind == "pack" {
            s_paid += r.seconds;
        } else {
            s_trial += r.seconds;
        }
    }
    let share = |part: i64, whole: i64| -> (i64, i64) {
        if total.seconds <= 0 || whole <= 0 {
            return (0, 0);
        }
        let f = |t: i64| (t as i128 * part as i128 / total.seconds as i128) as i64;
        let _ = whole;
        (f(total.low), f(total.high))
    };
    let paying = share(s_paid, s_paid);
    let trial = share(s_trial, s_trial);
    Ok((trial, paying))
}

struct AcctSecs {
    account_id: String,
    plan_kind: String,
    seconds: i64,
}

/// Giay hieu luc theo tai khoan trong thang: ngay da chot tu `usage_daily_account`, hom nay tu `v_lease_eff`. Tai khoan da xoa khong co dong.
fn account_seconds(c: &Connection, e: &Env, m: &Month) -> ApiResult<Vec<AcctSecs>> {
    let today0 = day_of(e.now) * DAY;
    let mut st = c.prepare(
        "SELECT account_id, plan_kind, SUM(seconds_eff) FROM usage_daily_account WHERE backend = ?1 AND day_start >= ?2 AND day_start < ?3 AND day_start < ?4 GROUP BY account_id, plan_kind",
    )?;
    let mut rows: Vec<AcctSecs> = st
        .query_map(params![e.backend, m.start, m.end, today0], |r| Ok(AcctSecs { account_id: r.get(0)?, plan_kind: r.get(1)?, seconds: r.get(2)? }))?
        .collect::<Result<_, _>>()?;
    if today0 >= m.start && today0 < m.end {
        let mut st = c.prepare(
            "SELECT v.account_id, a.plan, SUM(COALESCE(v.eff_s, 0)) FROM v_lease_eff v JOIN account a ON a.id = v.account_id
             WHERE v.backend = ?1 AND v.account_id IS NOT NULL AND v.started_at >= ?2 AND v.started_at < ?3 GROUP BY v.account_id, a.plan",
        )?;
        let today: Vec<AcctSecs> = st
            .query_map(params![e.backend, today0, e.now + 1], |r| Ok(AcctSecs { account_id: r.get(0)?, plan_kind: r.get(1)?, seconds: r.get(2)? }))?
            .collect::<Result<_, _>>()?;
        rows.extend(today);
    }
    Ok(rows)
}

fn vs_prev(c: &Connection, e: &Env, m: &Month, from: i64, cost_high: i64, net: i64, scenario_rev: Option<i64>) -> ApiResult<Value> {
    let prev = month_of_ts(m.start - 1);
    if prev.end <= month_of_ts(from).start {
        return Ok(Value::Null);
    }
    let pc = month_cost(c, e, &prev)?;
    let pm = manual_month(c, &prev)?;
    let (price, _) = scenario_row(c)?;
    let pp = plan_accounts(c, e, &prev)?;
    let prev_rev = price.zip(pp).map(|(p, n)| p.saturating_mul(n));
    let row = |v: Option<i64>, r: Option<i64>| {
        let cmp = compare(v, r, false);
        json!({"value": v, "ref": r, "delta_micro_usd": cmp.delta, "pct": pct_json(cmp.pct), "pct_state": cmp.state})
    };
    Ok(json!({
        "month": month_label(prev.start / DAY),
        "cost_high": row(Some(cost_high), if pc.days_known > 0 { Some(pc.high) } else { None }),
        "manual_net": row(Some(net), if pm.entries > 0 { Some(pm.receipts + pm.refunds) } else { None }),
        "scenario": row(scenario_rev, prev_rev),
    }))
}

// ---------- R103 (chi owner) ----------

pub fn by_account(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let sort = one_of(req, "sort", &["cost_high", "revenue", "seconds"])?.unwrap_or_else(|| "cost_high".into());
    let (page, size) = page_params(req)?;
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let e = env(a, c)?;
        let today0 = day_of(e.now) * DAY;
        let from = data_from(c, &e.backend, today0)?;
        let m = month_param(req, &e, from)?;
        let total = month_cost(c, &e, &m)?;
        let (price, _) = scenario_row(c)?;
        let secs = account_seconds(c, &e, &m)?;
        let mut by: std::collections::BTreeMap<String, i64> = Default::default();
        for r in &secs {
            *by.entry(r.account_id.clone()).or_default() += r.seconds;
        }
        // Tai khoan co so thu cong cung duoc liet ke du khong dung dich vu.
        let mut st = c.prepare(
            "SELECT a.id FROM revenue_entry r JOIN account a ON a.opaque_ref = r.account_ref WHERE r.recorded_for >= ?1 AND r.recorded_for < ?2 GROUP BY a.id",
        )?;
        for id in st.query_map(params![m.start, m.end], |r| r.get::<_, String>(0))?.collect::<Result<Vec<_>, _>>()? {
            by.entry(id).or_default();
        }
        struct Row {
            aref: String,
            state: String,
            plan: String,
            seconds: i64,
            low: i64,
            high: i64,
            scen: Option<i64>,
            manual: i64,
        }
        let mut rows: Vec<Row> = vec![];
        for (id, seconds) in &by {
            let Some((aref, state, plan)) = c
                .query_row("SELECT opaque_ref, status, plan FROM account WHERE id = ?1", params![id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))
                .optional()?
            else {
                continue;
            };
            let manual: i64 = c.query_row(
                "SELECT COALESCE(SUM(amount_micro_usd), 0) FROM revenue_entry WHERE account_ref = ?1 AND recorded_for >= ?2 AND recorded_for < ?3",
                params![aref, m.start, m.end],
                |r| r.get(0),
            )?;
            // Chia chi phi theo ty le giay, lam tron xuong: tong cac dong + `unattributed` = tong thang.
            let share = |t: i64| if total.seconds > 0 { (t as i128 * *seconds as i128 / total.seconds as i128) as i64 } else { 0 };
            let scen = price.map(|p| if plan == "plan" && state == "active" { p } else { 0 });
            rows.push(Row { aref, state, plan, seconds: *seconds, low: share(total.low), high: share(total.high), scen, manual });
        }
        let (sum_low, sum_high, sum_secs): (i64, i64, i64) = rows.iter().fold((0, 0, 0), |a, r| (a.0 + r.low, a.1 + r.high, a.2 + r.seconds));
        match sort.as_str() {
            "revenue" => rows.sort_by(|x, y| (y.scen.unwrap_or(0) + y.manual).cmp(&(x.scen.unwrap_or(0) + x.manual)).then(x.aref.cmp(&y.aref))),
            "seconds" => rows.sort_by(|x, y| y.seconds.cmp(&x.seconds).then(x.aref.cmp(&y.aref))),
            _ => rows.sort_by(|x, y| y.high.cmp(&x.high).then(x.aref.cmp(&y.aref))),
        }
        let n = rows.len() as i64;
        let items: Vec<Value> = rows
            .iter()
            .skip(((page - 1) * size) as usize)
            .take(size as usize)
            .map(|r| {
                let short: String = r.aref.chars().take(8).collect();
                json!({
                    "account_ref": r.aref, "account_ref_short": short, "state": r.state, "plan_kind": r.plan, "seconds_eff": r.seconds,
                    "cost": range_json(Some(r.low), Some(r.high)),
                    "scenario_revenue_micro_usd": r.scen, "manual_net_micro_usd": r.manual,
                    "margin_low_micro_usd": r.scen.map(|s| s - r.high), "margin_high_micro_usd": r.scen.map(|s| s - r.low),
                })
            })
            .collect();
        let mut out = paged(items, page, size, n);
        if let Value::Object(o) = &mut out {
            o.insert("month".into(), json!(month_label(m.start / DAY)));
            o.insert("sort".into(), json!(sort));
            o.insert("labels".into(), json!([LABEL_ESTIMATE]));
            o.insert("unattributed".into(), json!({"seconds_eff": total.seconds - sum_secs, "cost": range_json(Some(total.low - sum_low), Some(total.high - sum_high))}));
            o.insert("computed_at".into(), json!(iso_utc(e.now)));
        }
        Ok(out)
    })?;
    reply(req, v)
}

// ---------- R104 / R105: gia kich ban ----------

fn config_json(c: &Connection) -> ApiResult<Value> {
    let (price, version, at, by): (Option<i64>, i64, Option<i64>, Option<String>) = c.query_row(
        "SELECT rc.plan_price_micro_usd_per_month, rc.version, rc.updated_at, u.email FROM revenue_config rc LEFT JOIN admin_user u ON u.id = rc.updated_by WHERE rc.id = 1",
        [],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
    )?;
    Ok(json!({
        "plan_price_micro_usd_per_month": price, "currency": "USD", "version": version,
        "updated_at": at.filter(|t| *t > 0).map(iso_utc), "updated_by": by,
    }))
}

pub fn config_get(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let _ = read_principal(req)?;
    let v = a.svc.with_db(config_json)?;
    reply(req, v)
}

pub fn config_put(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    let price = match m.get("plan_price_micro_usd_per_month") {
        None => return Err(invalid("plan_price_micro_usd_per_month", "bat buoc (so nguyen hoac null)")),
        Some(Value::Null) => None,
        Some(v) => {
            let n = v.as_i64().ok_or_else(|| invalid("plan_price_micro_usd_per_month", "phai la so nguyen micro-USD"))?;
            if !(1..=PRICE_MAX).contains(&n) {
                return Err(ApiError::new(400, "invalid_field", "gia phai tu 1 den muc toi da").with(json!({"field": "plan_price_micro_usd_per_month", "min": 1, "max": PRICE_MAX})));
            }
            Some(n)
        }
    };
    let expected = int_required(&m, "expected_version")?;
    let why = reason(&m, REASON_MIN)?;
    let now = a.svc.clock.now();
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::RevenueScenarioUpdate, |tx| {
        let (cur, version) = scenario_row(tx)?;
        if version != expected {
            let current = config_json(tx)?;
            return Err(ApiError::new(409, "version_conflict", "gia kich ban da bi nguoi khac doi, tai lai roi thu lai").with(json!({"current": current})));
        }
        let before = json!({"plan_price_micro_usd_per_month": cur, "version": version});
        if cur == price {
            let mut o = config_json(tx)?;
            o["result"] = json!("noop");
            let draft = AuditDraft::ok().target("revenue_config", "scenario").reason(&why).change(before.clone(), before).noop();
            return Ok((o, draft));
        }
        let n = tx.execute(
            "UPDATE revenue_config SET plan_price_micro_usd_per_month = ?1, version = version + 1, updated_at = ?2, updated_by = ?3 WHERE id = 1 AND version = ?4",
            params![price, now, p.admin_id, expected],
        )?;
        if n == 0 {
            let current = config_json(tx)?;
            return Err(ApiError::new(409, "version_conflict", "gia kich ban da bi nguoi khac doi").with(json!({"current": current})));
        }
        let mut o = config_json(tx)?;
        o["result"] = json!("ok");
        let after = json!({"plan_price_micro_usd_per_month": price, "version": expected + 1});
        Ok((o, AuditDraft::ok().target("revenue_config", "scenario").reason(&why).change(before, after)))
    })?;
    Ok(AdminResponse::json(200, out))
}

// ---------- R106..R108: so cai thu cong ----------

const ENTRY_SELECT: &str = "SELECT e.id, e.kind, e.amount_micro_usd, e.recorded_for, e.account_ref, e.note, e.reason, e.actor, e.recorded_at, e.voids_entry_id,
        (SELECT v.id FROM revenue_entry v WHERE v.voids_entry_id = e.id),
        CASE WHEN e.account_ref IS NULL THEN NULL
             WHEN EXISTS (SELECT 1 FROM account a WHERE a.opaque_ref = e.account_ref AND a.status = 'active') THEN 'active'
             WHEN EXISTS (SELECT 1 FROM account a WHERE a.opaque_ref = e.account_ref) THEN 'locked'
             WHEN EXISTS (SELECT 1 FROM account_tombstone t WHERE t.opaque_ref = e.account_ref) THEN 'deleted' ELSE NULL END
        FROM revenue_entry e";

fn entry_json(r: &rusqlite::Row, redact: bool) -> rusqlite::Result<Value> {
    let aref: Option<String> = r.get(4)?;
    let note: Option<String> = r.get(5)?;
    Ok(json!({
        "entry_id": r.get::<_, String>(0)?, "kind": r.get::<_, String>(1)?, "amount_micro_usd": r.get::<_, i64>(2)?,
        "recorded_for": day_iso(r.get(3)?),
        "account_ref": if redact { Value::Null } else { json!(aref) }, "account_state": r.get::<_, Option<String>>(11)?,
        "note": if redact { Value::Null } else { json!(note) },
        "reason": r.get::<_, String>(6)?, "actor_email": r.get::<_, String>(7)?, "created_at": iso_utc(r.get(8)?),
        "voids_entry_id": r.get::<_, Option<String>>(9)?, "voided_by_entry_id": r.get::<_, Option<String>>(10)?,
    }))
}

fn load_entry(c: &Connection, id: &str, redact: bool) -> ApiResult<Option<Value>> {
    Ok(c.query_row(&format!("{ENTRY_SELECT} WHERE e.id = ?1"), params![id], |r| entry_json(r, redact)).optional()?)
}

pub fn entries_list(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = read_principal(req)?;
    let redact = !p.role.allows(super::perms::Perm::ViewRevenueDetail);
    let (page, size) = page_params(req)?;
    let include_voided = match req.query_param("include_voided") {
        None | Some("") | Some("true") => true,
        Some("false") => false,
        Some(_) => return Err(bad_query("include_voided", "phai la true hoac false")),
    };
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let e = env(a, c)?;
        let today0 = day_of(e.now) * DAY;
        let from = data_from(c, &e.backend, today0)?;
        let m = month_param(req, &e, from)?;
        let filt = if include_voided { "" } else { " AND NOT EXISTS (SELECT 1 FROM revenue_entry v WHERE v.voids_entry_id = e.id) AND e.kind <> 'void'" };
        let total: i64 = c.query_row(&format!("SELECT COUNT(*) FROM revenue_entry e WHERE e.recorded_for >= ?1 AND e.recorded_for < ?2{filt}"), params![m.start, m.end], |r| r.get(0))?;
        let sql = format!("{ENTRY_SELECT} WHERE e.recorded_for >= ?1 AND e.recorded_for < ?2{filt} ORDER BY e.recorded_for DESC, e.recorded_at DESC, e.id DESC LIMIT ?3 OFFSET ?4");
        let mut st = c.prepare(&sql)?;
        let items: Vec<Value> = st.query_map(params![m.start, m.end, size, (page - 1) * size], |r| entry_json(r, redact))?.collect::<Result<_, _>>()?;
        let man = manual_month(c, &m)?;
        let mut out = paged(items, page, size, total);
        if let Value::Object(o) = &mut out {
            o.insert("month".into(), json!(month_label(m.start / DAY)));
            o.insert("include_voided".into(), json!(include_voided));
            o.insert("redacted".into(), json!(redact));
            o.insert("label".into(), json!(LABEL_MANUAL));
            o.insert("totals".into(), json!({"receipts_micro_usd": man.receipts, "refunds_micro_usd": man.refunds, "net_micro_usd": man.receipts + man.refunds}));
        }
        Ok(out)
    })?;
    reply(req, v)
}

fn entry_row_json(tx: &Transaction, id: &str) -> ApiResult<Value> {
    load_entry(tx, id, false)?.ok_or_else(not_found)
}

fn parse_day_field(m: &Map<String, Value>, key: &str) -> ApiResult<i64> {
    let s = text(m, key, 10)?.ok_or_else(|| invalid(key, "bat buoc, dang YYYY-MM-DD"))?;
    let b = s.as_bytes();
    let ok = b.len() == 10 && b[4] == b'-' && b[7] == b'-' && b.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit());
    if !ok {
        return Err(invalid(key, "ngay phai dang YYYY-MM-DD"));
    }
    let (y, mo, d) = (s[0..4].parse::<i64>().unwrap_or(0), s[5..7].parse::<i64>().unwrap_or(0), s[8..10].parse::<i64>().unwrap_or(0));
    if y < 1970 || !(1..=12).contains(&mo) || !(1..=31).contains(&d) {
        return Err(invalid(key, "ngay khong hop le"));
    }
    let days = days_from_civil(y, mo, d);
    // Quay lai chuoi de bat ngay khong ton tai (vd 2026-02-31).
    if day_iso(days * DAY) != s {
        return Err(invalid(key, "ngay khong ton tai"));
    }
    Ok(days * DAY)
}

pub fn entry_add(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    let cid = text(&m, "client_request_id", REQUEST_ID_MAX)?.ok_or_else(|| invalid("client_request_id", "bat buoc"))?;
    let kind = match text(&m, "kind", 10)?.as_deref() {
        Some("receipt") => "receipt",
        Some("refund") => "refund",
        _ => return Err(invalid("kind", "phai la receipt hoac refund")),
    };
    let mag = int_required(&m, "amount_micro_usd")?;
    if mag <= 0 || mag > ENTRY_MAX {
        return Err(ApiError::new(400, "invalid_field", "so tien phai lon hon 0 va khong qua muc toi da").with(json!({"field": "amount_micro_usd", "min": 1, "max": ENTRY_MAX})));
    }
    let amount = if kind == "refund" { -mag } else { mag };
    let day = parse_day_field(&m, "recorded_for")?;
    let now = a.svc.clock.now();
    let today0 = day_of(now) * DAY;
    if day > today0 {
        return Err(invalid("recorded_for", "khong duoc o tuong lai"));
    }
    if day < today0 - BACKDATE_MAX_DAYS * DAY {
        return Err(invalid("recorded_for", "khong som hon 366 ngay"));
    }
    let aref = text(&m, "account_ref", 64)?;
    let note = text(&m, "note", NOTE_MAX)?;
    let why = reason(&m, REASON_MIN)?;
    let (code, out) = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::RevenueEntryAdd, |tx| {
        let existing: Option<String> = tx.query_row("SELECT id FROM revenue_entry WHERE client_request_id = ?1", params![cid], |r| r.get(0)).optional()?;
        if let Some(id) = existing {
            let entry = entry_row_json(tx, &id)?;
            let draft = AuditDraft::ok().target("revenue_entry", &id).reason(&why).noop();
            return Ok(((200u16, json!({"entry": entry, "result": "noop"})), draft));
        }
        if let Some(r) = &aref {
            let live_acc: Option<String> = tx.query_row("SELECT id FROM account WHERE opaque_ref = ?1", params![r], |x| x.get(0)).optional()?;
            if live_acc.is_none() {
                let gone: bool = tx.query_row("SELECT EXISTS (SELECT 1 FROM account_tombstone WHERE opaque_ref = ?1)", params![r], |x| x.get(0))?;
                return Err(if gone {
                    ApiError::new(409, "account_deleted", "tai khoan da bi xoa").with(json!({"field": "account_ref"}))
                } else {
                    ApiError::new(404, "not_found", "khong tim thay tai khoan").with(json!({"field": "account_ref"}))
                });
            }
        }
        let id = format!("rev_{}", random_hex::<8>());
        tx.execute(
            "INSERT INTO revenue_entry (id, client_request_id, kind, amount_micro_usd, currency, recorded_for, account_ref, note, reason, voids_entry_id, source, actor, recorded_at)
             VALUES (?1, ?2, ?3, ?4, 'USD', ?5, ?6, ?7, ?8, NULL, 'manual', ?9, ?10)",
            params![id, cid, kind, amount, day, aref, note, why, p.email, now],
        )?;
        let entry = entry_row_json(tx, &id)?;
        // Nhat ky khong giu `note` (co the chua chu thich tu do).
        let mut after = entry.clone();
        if let Value::Object(o) = &mut after {
            o.remove("note");
        }
        let draft = AuditDraft::ok().target("revenue_entry", &id).reason(&why).change(Value::Null, after);
        Ok(((201u16, json!({"entry": entry, "result": "ok"})), draft))
    })?;
    Ok(AdminResponse::json(code, out))
}

pub fn entry_void(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let id = param(req, "entry_id")?;
    let m = body(req)?;
    let why = reason(&m, REASON_MIN)?;
    let now = a.svc.clock.now();
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::RevenueEntryVoid, |tx| {
        let orig: Option<(String, i64, i64, Option<String>)> = tx
            .query_row("SELECT kind, amount_micro_usd, recorded_for, account_ref FROM revenue_entry WHERE id = ?1", params![id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .optional()?;
        let Some((kind, amount, day, aref)) = orig else { return Err(not_found()) };
        if kind == "void" {
            return Err(ApiError::new(409, "entry_is_void", "dong nay la dong dao, khong the dao lai"));
        }
        let by: Option<String> = tx.query_row("SELECT id FROM revenue_entry WHERE voids_entry_id = ?1", params![id], |r| r.get(0)).optional()?;
        if let Some(b) = by {
            return Err(ApiError::new(409, "entry_already_voided", "dong nay da duoc dao").with(json!({"voided_by_entry_id": b})));
        }
        let vid = format!("rev_{}", random_hex::<8>());
        tx.execute(
            "INSERT INTO revenue_entry (id, client_request_id, kind, amount_micro_usd, currency, recorded_for, account_ref, note, reason, voids_entry_id, source, actor, recorded_at)
             VALUES (?1, NULL, 'void', ?2, 'USD', ?3, ?4, NULL, ?5, ?6, 'manual', ?7, ?8)",
            params![vid, -amount, day, aref, why, id, p.email, now],
        )?;
        let void_entry = entry_row_json(tx, &vid)?;
        let draft = AuditDraft::ok().target("revenue_entry", &id).reason(&why).detail(json!({"void_entry_id": vid}));
        Ok((json!({"void_entry": void_entry, "original_entry_id": id, "result": "ok"}), draft))
    })?;
    Ok(AdminResponse::json(201, out))
}
