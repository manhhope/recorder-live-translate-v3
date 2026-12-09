//! M5: tong hop theo ngay UTC, bo quet chot ngay, va hai route phan tich R100 (`/analytics/summary`), R101 (`/analytics/timeseries`).
//!
//! Nguyen tac (ADR-27 muc 24, spec A-1..A-3, A-9):
//! - Ngay la ngay UTC; lease gan vao ngay cua `started_at`. Qua khu doc tu `metric_daily` (bang gop), chi HOM NAY doc `lease`.
//! - Bo quet (`analytics_tick`, goi tu `AdminService::sweep`) chot ngay hom qua thanh `complete`/`snapshot` neu chay trong
//!   `SNAPSHOT_GRACE_SECS` sau nua dem; tre hon thi dung lai tu lease thanh `partial`/`rebuilt` (cot chup tuc thoi de NULL).
//!   Ngay da chot KHONG bao gio bi ghi de (INSERT ... ON CONFLICT DO NOTHING), nen chay lai an toan.
//! - Thieu du lieu la `null`, khong phai 0. Trung binh chi tinh ngay `complete` (bo hom nay, bo ngay thieu, bo ngay `partial`).
//! - R100 va R101 KHONG BAO GIO co truong doanh thu (ke ca owner): doanh thu chi di qua R102 (`revenue.rs`).

use super::delta::{
    compare, compare_ratio, dec, default_keys, key_def, pct_core, pct_json, pp_json, range_json, ratio_json, round_div, stickiness_bp, Cmp, KeyDef,
    Unit, KEYS, SMALL_SAMPLE_MIN,
};
use super::read::{backend_name, cost_micro, day_param, invalid, one_of, principal, reply, spend_row};
use super::server::{AdminRequest, AdminResponse};
use super::{iso_utc, AdminService};
use crate::caps::{day_of, DAY};
use crate::service::{ApiError, ApiResult};
use rusqlite::types::Value as Sql;
use rusqlite::{params, params_from_iter, Connection, TransactionBehavior};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};

/// Lease "hop le" (phien tinh DAU, trung vi): giay hieu luc toi thieu.
pub const QUAL_SECONDS: i64 = 60;
/// Bo quet chot ngay hom qua thanh `snapshot` chi khi con trong khoang nay sau nua dem UTC.
pub const SNAPSHOT_GRACE_SECS: i64 = 3_600;
/// Lease chi giu 90 ngay (spec A-9): khong chot lui qua han nay.
pub const BACKFILL_DAYS: i64 = 90;
/// Goi y cho giao dien: so lieu hom nay co the dung lai trong khoang nay (may chu khong giu bo nho dem).
const CACHE_TTL_SECONDS: i64 = 30;
const RANGES: [i64; 3] = [7, 30, 90];
const SERIES_KEYS_MAX: usize = 5;

// ---------- moi truong tinh ----------

/// Cac tham so cua mot lan tinh: dong ho, backend hien tai, don gia hien hanh (micro-USD / gio), allowlist cau hinh.
pub(super) struct Env {
    pub now: i64,
    pub backend: String,
    pub low: i64,
    pub high: i64,
    pub cfg_allow: Vec<String>,
}

pub(super) fn env(a: &AdminService, c: &Connection) -> ApiResult<Env> {
    let sp = spend_row(c)?;
    Ok(Env { now: a.svc.clock.now(), backend: backend_name(a).to_string(), low: sp.low, high: sp.high, cfg_allow: a.svc.cfg.allowed_emails.clone() })
}

fn range_invalid(field: &str, min: Value, max: Value) -> ApiError {
    ApiError::new(400, "analytics_range_invalid", "khoang thoi gian ngoai pham vi co du lieu").with(json!({"field": field, "min": min, "max": max}))
}

pub(super) fn day_iso(day0: i64) -> String {
    iso_utc(day0)[..10].to_string()
}

/// Ngay co du lieu som nhat (bo ngay `missing`); chua co thi la hom nay.
pub(super) fn data_from(c: &Connection, backend: &str, today0: i64) -> rusqlite::Result<i64> {
    let d: Option<i64> = c.query_row("SELECT MIN(day_start) FROM metric_daily WHERE backend = ?1 AND data_status <> 'missing'", params![backend], |r| r.get(0))?;
    Ok(d.map(|d| d.min(today0)).unwrap_or(today0))
}

// ---------- gia tri mot ngay ----------

/// Gia tri cac khoa cua mot ngay (hoac mot cua so). Khoa vang mat trong `m` la `null`.
#[derive(Clone, Debug, Default)]
pub(super) struct Vals {
    pub status: &'static str,
    pub m: BTreeMap<&'static str, i64>,
    pub cost_low: Option<i64>,
    pub median_n: Option<i64>,
    pub src: Option<&'static str>,
    /// Giay theo nguon (reconciled, reported, observed) de tinh ty le khi nguon tron (AC-AD21.3).
    pub mix: Option<(i64, i64, i64)>,
}

impl Vals {
    pub fn missing() -> Vals {
        Vals { status: "missing", ..Default::default() }
    }
    pub fn get(&self, key: &str) -> Option<i64> {
        self.m.get(key).copied()
    }
    fn put(&mut self, key: &'static str, v: Option<i64>) {
        if let Some(v) = v {
            self.m.insert(key, v);
        }
    }
}

fn source_label(rec: i64, rep: i64, obs: i64) -> Option<&'static str> {
    match [(rec, "reconciled"), (rep, "reported"), (obs, "observed")].iter().filter(|(n, _)| *n > 0).collect::<Vec<_>>().as_slice() {
        [] => None,
        [(_, l)] => Some(*l),
        _ => Some("mixed"),
    }
}

/// Cac cot cua `metric_daily` doc cho `closed` va ten khoa tuong ung.
const CLOSED_COLS: [(&str, &str); 19] = [
    ("accounts_total", "accounts_total"),
    ("accounts_registered", "accounts_registered"),
    ("accounts_locked", "accounts_locked"),
    ("accounts_deleted", "accounts_deleted"),
    ("dau", "dau"),
    ("wau", "wau"),
    ("mau", "mau"),
    ("accounts_new", "accounts_new"),
    ("peak_concurrent", "peak_concurrent"),
    ("leases_started", "leases_started"),
    ("leases_qual", "leases_qual"),
    ("seconds_eff", "seconds_eff"),
    ("adj_manual_seconds", "adj_manual_seconds"),
    ("session_median_seconds", "median_session_seconds"),
    ("cost_micro_usd", "est_cost_high_micro_usd"),
    ("cost_low", "est_cost_low_micro_usd"),
    ("median_n", "median_n"),
    ("data_status", "data_status"),
    ("origin", "origin"),
];

/// Doc mot ngay da chot tu `metric_daily`. Khong co dong thi `missing`.
pub(super) fn closed(c: &Connection, day0: i64, backend: &str) -> rusqlite::Result<Vals> {
    let cols: Vec<&str> = CLOSED_COLS.iter().map(|(_, col)| *col).collect();
    let sql = format!("SELECT {}, seconds_reconciled, seconds_reported, seconds_observed FROM metric_daily WHERE day_start = ?1 AND backend = ?2", cols.join(", "));
    let row = c.query_row(&sql, params![day0, backend], |r| {
        let mut nums: Vec<Option<i64>> = vec![];
        for i in 0..CLOSED_COLS.len() - 2 {
            nums.push(r.get(i)?);
        }
        let st: String = r.get(CLOSED_COLS.len() - 2)?;
        let n = CLOSED_COLS.len();
        let srcs = (r.get::<_, Option<i64>>(n)?, r.get::<_, Option<i64>>(n + 1)?, r.get::<_, Option<i64>>(n + 2)?);
        Ok((nums, st, srcs))
    });
    let (nums, st, srcs) = match row {
        Ok(x) => x,
        Err(rusqlite::Error::QueryReturnedNoRows) => return Ok(Vals::missing()),
        Err(e) => return Err(e),
    };
    let mut v = Vals { status: if st == "complete" { "complete" } else if st == "partial" { "partial" } else { "missing" }, ..Default::default() };
    for (i, (key, _)) in CLOSED_COLS.iter().enumerate().take(CLOSED_COLS.len() - 2) {
        match *key {
            "cost_low" => v.cost_low = nums[i],
            "median_n" => v.median_n = nums[i],
            k => v.put(static_key(k), nums[i]),
        }
    }
    derive(&mut v);
    v.src = source_label(srcs.0.unwrap_or(0), srcs.1.unwrap_or(0), srcs.2.unwrap_or(0));
    v.mix = Some((srcs.0.unwrap_or(0), srcs.1.unwrap_or(0), srcs.2.unwrap_or(0)));
    Ok(v)
}

fn static_key(k: &str) -> &'static str {
    KEYS.iter().map(|d| d.key).find(|n| *n == k).unwrap_or("")
}

/// Khoa suy ra tu khoa khac: ty le dau/mau va so cho (tong - dang ky).
fn derive(v: &mut Vals) {
    let st = stickiness_bp(v.get("dau"), v.get("mau"));
    v.put("stickiness", st);
    if let (Some(t), Some(r)) = (v.get("accounts_total"), v.get("accounts_registered")) {
        v.put("accounts_pending", Some((t - r).max(0)));
    }
}

/// So lieu chup tuc thoi ngay luc nay.
pub(super) struct Inst {
    pub total: i64,
    pub registered: i64,
    pub active: i64,
    pub locked: i64,
    pub deleted: i64,
    pub plan: i64,
    pub pack: i64,
    pub trial: i64,
    pub paying: i64,
    pub allowlist: i64,
    pub pending: i64,
    pub leases_active: i64,
}

/// Danh sach allowlist HIEU LUC: bang neu co dong, khong thi danh sach cau hinh (cung quy tac voi cong dang nhap).
pub(super) fn effective_allowlist(c: &Connection, cfg_allow: &[String]) -> rusqlite::Result<Vec<String>> {
    let mut st = c.prepare("SELECT email FROM app_allowlist")?;
    let rows: Vec<String> = st.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?;
    Ok(if rows.is_empty() { cfg_allow.to_vec() } else { rows })
}

/// So email trong allowlist hieu luc ma chua co tai khoan (cho dang ky).
pub(super) fn pending_count(c: &Connection, cfg_allow: &[String]) -> rusqlite::Result<i64> {
    let allow = effective_allowlist(c, cfg_allow)?;
    let mut st = c.prepare("SELECT DISTINCT lower(email) FROM account")?;
    let emails: HashSet<String> = st.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?;
    Ok(allow.iter().collect::<HashSet<_>>().iter().filter(|e| !emails.contains(e.as_str())).count() as i64)
}

pub(super) fn instant(c: &Connection, e: &Env) -> rusqlite::Result<Inst> {
    let count = |sql: &str| -> rusqlite::Result<i64> { c.query_row(sql, [], |r| r.get(0)) };
    let allow = effective_allowlist(c, &e.cfg_allow)?;
    let mut st = c.prepare("SELECT DISTINCT lower(email) FROM account")?;
    let emails: HashSet<String> = st.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?;
    let allow_set: HashSet<&String> = allow.iter().collect();
    let union = allow_set.iter().filter(|e| !emails.contains(e.as_str())).count() + emails.len();
    let pending = allow_set.iter().filter(|e| !emails.contains(e.as_str())).count();
    let active = count("SELECT COUNT(*) FROM account WHERE status = 'active'")?;
    let locked = count("SELECT COUNT(*) FROM account WHERE status = 'locked'")?;
    Ok(Inst {
        total: union as i64,
        registered: active + locked,
        active,
        locked,
        deleted: count("SELECT COUNT(*) FROM account_tombstone")?,
        plan: count("SELECT COUNT(*) FROM account WHERE plan = 'plan'")?,
        pack: count("SELECT COUNT(*) FROM account WHERE plan = 'pack'")?,
        trial: count("SELECT COUNT(*) FROM account WHERE plan = 'trial'")?,
        paying: count("SELECT COUNT(*) FROM account WHERE plan = 'plan' AND status = 'active'")?,
        allowlist: allow.len() as i64,
        pending: pending as i64,
        leases_active: count("SELECT COUNT(*) FROM lease WHERE state = 'active'")?,
    })
}

/// Thong ke cac lease BAT DAU trong `[from, to)` cua mot backend.
pub(super) struct Win {
    pub n: i64,
    pub qual: i64,
    pub s_eff: i64,
    pub s_rec: i64,
    pub s_rep: i64,
    pub s_obs: i64,
    pub median: Option<i64>,
    pub median_n: i64,
    pub peak: i64,
    pub dau: i64,
}

pub(super) fn window(c: &Connection, backend: &str, from: i64, to: i64) -> rusqlite::Result<Win> {
    let mut st = c.prepare(
        "SELECT v.account_id, v.state, v.eff_s, v.eff_src, v.started_at, MAX(l.started_at, COALESCE(l.ended_at, l.last_heartbeat_at, l.started_at))
         FROM v_lease_eff v JOIN lease l ON l.id = v.lease_id WHERE v.backend = ?1 AND v.started_at >= ?2 AND v.started_at < ?3",
    )?;
    type Row = (Option<String>, String, Option<i64>, Option<String>, i64, i64);
    let rows: Vec<Row> = st.query_map(params![backend, from, to], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)))?.collect::<Result<_, _>>()?;
    let mut w = Win { n: rows.len() as i64, qual: 0, s_eff: 0, s_rec: 0, s_rep: 0, s_obs: 0, median: None, median_n: 0, peak: 0, dau: 0 };
    let (mut people, mut ended, mut ev): (HashSet<&str>, Vec<i64>, Vec<(i64, i64)>) = (HashSet::new(), vec![], vec![]);
    for (acct, state, eff, src, started, end) in &rows {
        let s = eff.unwrap_or(0);
        w.s_eff += s;
        match src.as_deref() {
            Some("reconciled") => w.s_rec += s,
            Some("reported") => w.s_rep += s,
            Some("observed") => w.s_obs += s,
            _ => {}
        }
        if eff.is_some_and(|e| e >= QUAL_SECONDS) {
            w.qual += 1;
            if let Some(a) = acct {
                people.insert(a.as_str());
            }
            if state != "active" {
                ended.push(s);
            }
        }
        ev.push((*started, 1));
        ev.push((*end, -1));
    }
    w.dau = people.len() as i64;
    ended.sort_unstable();
    w.median_n = ended.len() as i64;
    w.median = match ended.len() {
        0 => None,
        n if n % 2 == 1 => Some(ended[n / 2]),
        n => Some((ended[n / 2 - 1] + ended[n / 2] + 1) / 2),
    };
    ev.sort_unstable();
    let (mut run, mut peak) = (0, 0);
    for (_, d) in &ev {
        run += d;
        peak = peak.max(run);
    }
    w.peak = if w.n > 0 { peak.max(1) } else { 0 };
    Ok(w)
}

fn distinct_qual(c: &Connection, backend: &str, from: i64, to: i64) -> rusqlite::Result<i64> {
    c.query_row(
        "SELECT COUNT(DISTINCT account_id) FROM v_lease_eff WHERE account_id IS NOT NULL AND eff_s >= ?4 AND backend = ?1 AND started_at >= ?2 AND started_at < ?3",
        params![backend, from, to, QUAL_SECONDS],
        |r| r.get(0),
    )
}

fn accounts_new(c: &Connection, from: i64, to: i64) -> rusqlite::Result<i64> {
    c.query_row(
        "SELECT (SELECT COUNT(*) FROM account WHERE created_at >= ?1 AND created_at < ?2) + (SELECT COUNT(*) FROM account_tombstone WHERE created_at >= ?1 AND created_at < ?2)",
        params![from, to],
        |r| r.get(0),
    )
}

fn adj_manual(c: &Connection, from: i64, to: i64) -> rusqlite::Result<i64> {
    c.query_row("SELECT COALESCE(SUM(delta_seconds), 0) FROM usage_adjustment WHERE source = 'manual' AND created_at >= ?1 AND created_at < ?2", params![from, to], |r| r.get(0))
}

/// Tinh so lieu cua cua so `[day0, to)` tu `lease` (hom nay, hoac dung lai khung gio tham chieu). `with_instant`: them khoa chup tuc thoi.
pub(super) fn live(c: &Connection, e: &Env, day0: i64, to: i64, with_instant: bool) -> rusqlite::Result<Vals> {
    let w = window(c, &e.backend, day0, to)?;
    let mut v = Vals { status: "partial", ..Default::default() };
    v.put("leases_started", Some(w.n));
    v.put("leases_qual", Some(w.qual));
    v.put("seconds_eff", Some(w.s_eff));
    v.put("adj_manual_seconds", Some(adj_manual(c, day0, to)?));
    v.put("session_median_seconds", w.median);
    v.put("peak_concurrent", Some(w.peak));
    v.put("dau", Some(w.dau));
    v.put("wau", Some(distinct_qual(c, &e.backend, day0 - 6 * DAY, to)?));
    v.put("mau", Some(distinct_qual(c, &e.backend, day0 - 29 * DAY, to)?));
    v.put("accounts_new", Some(accounts_new(c, day0, to)?));
    v.put("cost_micro_usd", Some(cost_micro(w.s_eff, e.high)));
    v.cost_low = Some(cost_micro(w.s_eff, e.low));
    v.median_n = Some(w.median_n);
    v.src = source_label(w.s_rec, w.s_rep, w.s_obs);
    v.mix = Some((w.s_rec, w.s_rep, w.s_obs));
    if with_instant {
        let i = instant(c, e)?;
        v.put("accounts_total", Some(i.total));
        v.put("accounts_registered", Some(i.registered));
        v.put("accounts_pending", Some(i.pending));
        v.put("accounts_locked", Some(i.locked));
        v.put("accounts_deleted", Some(i.deleted));
        v.put("leases_active", Some(i.leases_active));
    }
    derive(&mut v);
    Ok(v)
}

// ---------- bo quet chot ngay ----------

/// Chot mot ngay `day0` vao `metric_daily` va `usage_daily_account`. `snapshot`: day la lan chot dung gio (co cot chup).
/// Tra so dong `metric_daily` moi them.
fn close_day(c: &Connection, e: &Env, day0: i64, snapshot: bool) -> rusqlite::Result<usize> {
    let to = day0 + DAY;
    let mut backends: Vec<String> = {
        let mut st = c.prepare("SELECT DISTINCT backend FROM lease WHERE started_at >= ?1 AND started_at < ?2")?;
        let rows: Vec<String> = st.query_map(params![day0, to], |r| r.get(0))?.collect::<Result<_, _>>()?;
        rows
    };
    if !backends.contains(&e.backend) {
        backends.push(e.backend.clone());
    }
    let first_day: i64 = c
        .query_row("SELECT MIN(day_start) FROM metric_daily WHERE data_status <> 'missing'", [], |r| r.get::<_, Option<i64>>(0))?
        .unwrap_or(day0);
    let mut added = 0;
    for b in &backends {
        let cur = *b == e.backend;
        let w = window(c, b, day0, to)?;
        let new_acc = if cur { Some(accounts_new(c, day0, to)?) } else { None };
        let evidence = w.n > 0 || new_acc.unwrap_or(0) > 0;
        let complete = snapshot && cur;
        let mut p: Vec<Sql> = vec![Sql::Integer(day0), Sql::Text(b.clone())];
        let nul = Sql::Null;
        let int = |x: i64| Sql::Integer(x);
        let opt = |x: Option<i64>| x.map(Sql::Integer).unwrap_or(Sql::Null);
        if !complete && !evidence {
            p.push(Sql::Text("missing".into()));
            p.push(Sql::Text("none".into()));
            p.extend(std::iter::repeat_n(nul.clone(), 29));
        } else {
            p.push(Sql::Text(if complete { "complete" } else { "partial" }.into()));
            p.push(Sql::Text(if complete { "snapshot" } else { "rebuilt" }.into()));
            p.extend([int(w.s_eff), int(w.s_rec), int(w.s_rep), int(w.s_obs)]);
            p.push(if cur { int(adj_manual(c, day0, to)?) } else { nul.clone() });
            p.extend([int(w.n), int(w.qual), opt(w.median), int(w.median_n), int(w.peak), int(w.dau)]);
            p.push(if day0 - 6 * DAY >= first_day { int(distinct_qual(c, b, day0 - 6 * DAY, to)?) } else { nul.clone() });
            p.push(if day0 - 29 * DAY >= first_day { int(distinct_qual(c, b, day0 - 29 * DAY, to)?) } else { nul.clone() });
            p.push(opt(new_acc));
            if complete {
                let i = instant(c, e)?;
                p.extend([i.total, i.registered, i.active, i.locked, i.deleted, i.plan, i.pack, i.trial, i.paying, i.allowlist].map(int));
            } else {
                p.extend(std::iter::repeat_n(nul.clone(), 10));
            }
            p.extend([int(e.low), int(e.high), int(cost_micro(w.s_eff, e.low)), int(cost_micro(w.s_eff, e.high)), int((b == "simulated") as i64)]);
        }
        p.push(int(e.now));
        added += c.execute(
            "INSERT INTO metric_daily (day_start, backend, data_status, origin, seconds_eff, seconds_reconciled, seconds_reported, seconds_observed, adj_manual_seconds,
                leases_started, leases_qual, median_session_seconds, median_n, peak_concurrent, dau, wau, mau, accounts_new,
                accounts_total, accounts_registered, accounts_active, accounts_locked, accounts_deleted, accounts_plan, accounts_pack, accounts_trial, accounts_paying, allowlist_total,
                price_low_micro_usd_per_hour, price_high_micro_usd_per_hour, est_cost_low_micro_usd, est_cost_high_micro_usd, simulated, computed_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29, ?30, ?31, ?32, ?33, ?34)
             ON CONFLICT (day_start, backend) DO NOTHING",
            params_from_iter(p.iter()),
        )?;
    }
    c.execute(
        "INSERT INTO usage_daily_account (day_start, account_id, backend, plan_kind, sessions, sessions_qual, seconds_eff)
         SELECT v.day_start, v.account_id, v.backend, CASE WHEN a.plan IN ('trial','plan','pack','none') THEN a.plan ELSE 'none' END,
                COUNT(*), SUM(CASE WHEN v.eff_s >= ?2 THEN 1 ELSE 0 END), SUM(COALESCE(v.eff_s, 0))
         FROM v_lease_eff v JOIN account a ON a.id = v.account_id
         WHERE v.account_id IS NOT NULL AND v.day_start = ?1 GROUP BY v.day_start, v.account_id, v.backend
         ON CONFLICT (day_start, account_id, backend) DO NOTHING",
        params![day0, QUAL_SECONDS],
    )?;
    Ok(added)
}

/// Chot moi ngay con thieu den HOM QUA UTC (khong chot hom nay). Tra so dong `metric_daily` moi.
/// - Ngay cuoi (hom qua) chot `snapshot` neu con trong `SNAPSHOT_GRACE_SECS` sau nua dem; cac ngay cu hon dung lai tu lease.
/// - Chua co dong nao: bat dau tu ngay co bang chung som nhat (khong som hon 90 ngay); khong co bang chung thi khong lam gi.
pub(super) fn close_days(c: &Connection, e: &Env) -> rusqlite::Result<usize> {
    let today0 = day_of(e.now) * DAY;
    let yesterday = today0 - DAY;
    let last: Option<i64> = c.query_row("SELECT MAX(day_start) FROM metric_daily WHERE backend = ?1", params![e.backend], |r| r.get(0))?;
    let last_any: Option<i64> = c.query_row("SELECT MAX(day_start) FROM metric_daily", [], |r| r.get(0))?;
    let oldest = today0 - BACKFILL_DAYS * DAY;
    let start = match (last, last_any) {
        (Some(l), _) => l + DAY,
        (None, Some(_)) => yesterday,
        (None, None) => {
            let first: Option<i64> = c.query_row(
                "SELECT MIN(d) FROM (SELECT MIN(started_at) / 86400 * 86400 AS d FROM lease UNION ALL SELECT MIN(created_at) / 86400 * 86400 FROM account
                 UNION ALL SELECT MIN(created_at) / 86400 * 86400 FROM account_tombstone)",
                [],
                |r| r.get(0),
            )?;
            match first {
                Some(f) => f,
                None => return Ok(0),
            }
        }
    };
    let (mut day, mut added) = (start.max(oldest), 0);
    while day <= yesterday {
        let snapshot = day == yesterday && e.now - (day + DAY) <= SNAPSHOT_GRACE_SECS;
        added += close_day(c, e, day, snapshot)?;
        day += DAY;
    }
    Ok(added)
}

impl AdminService {
    /// M5: chot cac ngay UTC da qua vao bang tong hop (goi tu `sweep`, 15 giay mot lan; chay lai khong doi gi).
    pub fn analytics_tick(&self) -> usize {
        let mut conn = self.svc.db.lock().unwrap_or_else(|e| e.into_inner());
        let Ok(tx) = conn.transaction_with_behavior(TransactionBehavior::Immediate) else { return 0 };
        let Ok(e) = env(self, &tx) else { return 0 };
        match close_days(&tx, &e) {
            Ok(n) => {
                let _ = tx.commit();
                n
            }
            Err(_) => 0,
        }
    }
}

// ---------- R100 /analytics/summary ----------

/// So tham chieu cua mot khoa.
struct RefV {
    day: i64,
    v: Vals,
    kind: &'static str,
}

fn parse_keys(req: &AdminRequest, max: Option<usize>, required: bool) -> ApiResult<Vec<&'static KeyDef>> {
    let raw = req.query_param("keys").map(str::trim).filter(|s| !s.is_empty());
    let Some(raw) = raw else {
        return if required { Err(invalid("keys", "can 1 den 5 khoa")) } else { Ok(default_keys()) };
    };
    let mut out: Vec<&'static KeyDef> = vec![];
    for name in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let d = key_def(name).ok_or_else(|| invalid("keys", "khoa phan tich khong hop le"))?;
        if !out.iter().any(|x| x.key == d.key) {
            out.push(d);
        }
    }
    if out.is_empty() || max.is_some_and(|m| out.len() > m) {
        return Err(invalid("keys", "can 1 den 5 khoa"));
    }
    Ok(out)
}

/// Gia tri dung de so sanh: cost lay can cao.
fn val_of(def: &KeyDef, v: &Vals) -> Option<i64> {
    v.get(def.key)
}

fn sample_of(def: &KeyDef, v: &Vals) -> Option<i64> {
    if def.key == "session_median_seconds" {
        v.median_n
    } else if def.small {
        v.get(def.key)
    } else {
        None
    }
}

fn cmp_for(def: &KeyDef, v: Option<i64>, rv: &Vals) -> Cmp {
    let r = val_of(def, rv);
    if def.unit == Unit::Ratio {
        return compare_ratio(v, r);
    }
    if def.key == "session_median_seconds" {
        let mut c = compare(v, r, false);
        if c.delta.is_some() && r != Some(0) && rv.median_n.is_some_and(|n| n < SMALL_SAMPLE_MIN) {
            c.pct = None;
            c.state = "small_sample";
        }
        return c;
    }
    compare(v, r, def.small)
}

/// Gia tri hien thi cua khoa: so, ty le, hoac `range` voi tien.
fn put_value(o: &mut serde_json::Map<String, Value>, def: &KeyDef, v: &Vals) {
    match def.unit {
        Unit::MicroUsd => {
            o.insert("range".into(), range_json(v.cost_low, val_of(def, v)));
        }
        Unit::Ratio => {
            o.insert("value".into(), ratio_json(val_of(def, v)));
        }
        _ => {
            o.insert("value".into(), val_of(def, v).map(Value::from).unwrap_or(Value::Null));
        }
    }
}

/// Nguong 5% (don vi phan muoi): duoi nguong nay mui ten la "▬ khong doi" (AC-AD23.4).
pub const FLAT_PCT_TENTHS: i64 = 50;

fn delta_json(def: &KeyDef, c: &Cmp) -> Value {
    match def.unit {
        Unit::Ratio => pp_json(c.delta),
        _ => c.delta.map(Value::from).unwrap_or(Value::Null),
    }
}

fn metric_json(def: &KeyDef, cur: &Vals, is_today: bool, r1: &RefV, r7: &RefV, partial: Option<Value>) -> Value {
    let v = val_of(def, cur);
    let mut o = serde_json::Map::new();
    o.insert("key".into(), json!(def.key));
    o.insert("unit".into(), json!(def.unit.name()));
    put_value(&mut o, def, cur);
    for (name, r) in [("ref_1d", r1), ("ref_7d", r7)] {
        let mut ro = serde_json::Map::new();
        ro.insert("day".into(), json!(day_iso(r.day)));
        put_value(&mut ro, def, &r.v);
        ro.insert("data_status".into(), json!(r.v.status));
        ro.insert("ref_kind".into(), json!(r.kind));
        o.insert(name.into(), Value::Object(ro));
    }
    let (c1, c7) = (cmp_for(def, v, &r1.v), cmp_for(def, v, &r7.v));
    let dname = |s: &str| if def.unit == Unit::MicroUsd { format!("delta_{s}_micro_usd") } else { format!("delta_{s}") };
    o.insert(dname("1d"), delta_json(def, &c1));
    o.insert(dname("7d"), delta_json(def, &c7));
    o.insert("pct_1d".into(), pct_json(c1.pct));
    o.insert("pct_7d".into(), pct_json(c7.pct));
    // AC-AD23.4 (R3-03): |pct| < 5% -> "flat" (mui ten trung tinh "▬"); tu 5% tro len moi la up/down. Khong co % (mau nho, ti le...) -> null.
    let trend = |c: &Cmp| -> Value {
        match (c.pct, c.delta) {
            (Some(p), _) if p.abs() < FLAT_PCT_TENTHS => json!("flat"),
            (Some(p), _) if p > 0 => json!("up"),
            (Some(_), _) => json!("down"),
            _ => Value::Null,
        }
    };
    o.insert("trend_1d".into(), trend(&c1));
    o.insert("trend_7d".into(), trend(&c7));
    o.insert("pct_state_1d".into(), json!(c1.state));
    o.insert("pct_state_7d".into(), json!(c7.state));
    o.insert("polarity".into(), json!(def.polarity));
    o.insert("n".into(), sample_of(def, cur).map(Value::from).unwrap_or(Value::Null));
    o.insert("small_sample_min".into(), json!(SMALL_SAMPLE_MIN));
    if def.unit == Unit::MicroUsd {
        o.insert("delta_basis".into(), json!("high"));
        // AC-AD21.4 (R3-04): dau THAP cua khoang delta (cung dau thap cua hom nay va tham chieu), vd +0,06 USD canh +0,12 USD.
        let lowd = |r: &RefV| match (cur.cost_low, r.v.cost_low) {
            (Some(a), Some(b)) => json!(a - b),
            _ => Value::Null,
        };
        o.insert("delta_low_1d_micro_usd".into(), lowd(r1));
        o.insert("delta_low_7d_micro_usd".into(), lowd(r7));
    }
    o.insert("partial".into(), if is_today && !def.instant { partial.unwrap_or(Value::Null) } else { Value::Null });
    let seconds_based = matches!(def.key, "seconds_eff" | "session_median_seconds" | "cost_micro_usd");
    o.insert("source_label".into(), if seconds_based { cur.src.map(|s| json!(s)).unwrap_or(Value::Null) } else { Value::Null });
    // AC-AD21.3: nguon tron thi kem ty le tung nguon (tong 100), de the hien "gom nhieu nguon: x% reconciled, ..." thay vi tron ngam.
    let mix = match (seconds_based, cur.src, cur.mix) {
        (true, Some("mixed"), Some((r, p, b))) if r + p + b > 0 => {
            let tot = r + p + b;
            let (pr, pp) = (r * 100 / tot, p * 100 / tot);
            json!({"reconciled_pct": pr, "reported_pct": pp, "observed_pct": 100 - pr - pp})
        }
        _ => Value::Null,
    };
    o.insert("source_mix".into(), mix);
    o.insert("data_status".into(), json!(cur.status));
    o.insert("estimate".into(), json!(def.unit == Unit::MicroUsd));
    Value::Object(o)
}

pub fn summary(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let defs = parse_keys(req, None, false)?;
    let compare_mode = one_of(req, "compare", &["cutoff", "full"])?.unwrap_or_else(|| "cutoff".into());
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let e = env(a, c)?;
        let today0 = day_of(e.now) * DAY;
        let from = data_from(c, &e.backend, today0)?;
        let date = day_param(c, req, "date")?.unwrap_or(today0);
        if date < from || date > today0 {
            return Err(range_invalid("date", json!(day_iso(from)), json!(day_iso(today0))));
        }
        let is_today = date == today0;
        let cutoff = e.now - e.now % 60;
        let cur = if is_today { live(c, &e, today0, cutoff, true)? } else { closed(c, date, &e.backend)? };
        let offset = cutoff - today0;
        let mut refs: Vec<(RefV, RefV)> = vec![];
        for def in &defs {
            let mut pair = vec![];
            for back in [1, 7] {
                let rd = date - back * DAY;
                let full = closed(c, rd, &e.backend)?;
                let r = if def.key == "leases_active" {
                    // So dang chay so voi dinh dong thoi cua ngay tham chieu.
                    let mut v = Vals { status: full.status, ..Default::default() };
                    v.put("leases_active", full.get("peak_concurrent"));
                    RefV { day: rd, v, kind: "peak" }
                } else if def.instant {
                    RefV { day: rd, v: full, kind: "snapshot_end_of_day" }
                } else if is_today && compare_mode == "cutoff" {
                    // Dung lai CUNG KHUNG GIO tu lease; qua han giu lease 90 ngay thi la thieu.
                    if rd >= e.now - BACKFILL_DAYS * DAY {
                        RefV { day: rd, v: live(c, &e, rd, rd + offset, false)?, kind: "window" }
                    } else {
                        RefV { day: rd, v: Vals::missing(), kind: "window" }
                    }
                } else {
                    RefV { day: rd, v: full, kind: "window" }
                };
                pair.push(r);
            }
            let r7 = pair.pop().unwrap_or(RefV { day: date - 7 * DAY, v: Vals::missing(), kind: "window" });
            let r1 = pair.pop().unwrap_or(RefV { day: date - DAY, v: Vals::missing(), kind: "window" });
            refs.push((r1, r7));
        }
        let partial = json!({"cutoff_at": iso_utc(cutoff), "compare": compare_mode});
        let metrics: Vec<Value> = defs.iter().zip(refs.iter()).map(|(d, (r1, r7))| metric_json(d, &cur, is_today, r1, r7, Some(partial.clone()))).collect();
        Ok(json!({
            "date": day_iso(date), "tz": "UTC", "compare": compare_mode,
            "is_today": is_today, "cutoff_at": if is_today { json!(iso_utc(cutoff)) } else { Value::Null },
            "simulated": e.backend == "simulated", "data_from": day_iso(from),
            "computed_at": iso_utc(e.now), "cache_ttl_seconds": CACHE_TTL_SECONDS,
            "metrics": metrics,
            "cost": {"estimate": true, "range": range_json(cur.cost_low, cur.get("cost_micro_usd"))},
        }))
    })?;
    reply(req, v)
}

// ---------- R101 /analytics/timeseries ----------

/// Tong va so ngay de lay trung binh.
#[derive(Default, Clone, Copy)]
struct Agg {
    n: i64,
    sum: i64,
    sum_low: i64,
}

fn avg_value(def: &KeyDef, g: &Agg) -> Value {
    if g.n == 0 {
        return Value::Null;
    }
    match def.unit {
        Unit::MicroUsd => range_json(Some(round_div(g.sum_low as i128, g.n as i128) as i64), Some(round_div(g.sum as i128, g.n as i128) as i64)),
        Unit::Ratio => ratio_json(Some(round_div(g.sum as i128, g.n as i128) as i64)),
        _ => dec(round_div(g.sum as i128 * 10, g.n as i128) as i64, 1),
    }
}

fn points_for(c: &Connection, e: &Env, def: &KeyDef, from: i64, days: i64, today0: i64) -> ApiResult<(Vec<Value>, Agg)> {
    let mut out = vec![];
    let mut g = Agg::default();
    for i in 0..days {
        let day = from + i * DAY;
        let is_today = day == today0;
        let v = if is_today { live(c, e, today0, e.now, true)? } else { closed(c, day, &e.backend)? };
        let mut o = serde_json::Map::new();
        o.insert("day".into(), json!(day_iso(day)));
        put_value(&mut o, def, &v);
        o.insert("data_status".into(), json!(v.status));
        o.insert("partial".into(), json!(is_today));
        out.push(Value::Object(o));
        if !is_today && v.status == "complete" {
            if let Some(x) = val_of(def, &v) {
                g.n += 1;
                g.sum += x;
                g.sum_low += v.cost_low.unwrap_or(0);
            }
        }
    }
    Ok((out, g))
}

fn summary_json(def: &KeyDef, range: i64, cur: Agg, prev: Option<Agg>) -> Value {
    let need = (range + 1) / 2;
    let mut o = serde_json::Map::new();
    o.insert("days_complete".into(), json!(cur.n));
    let avg_key = if def.unit == Unit::MicroUsd { "avg_range" } else { "avg" };
    o.insert(avg_key.into(), avg_value(def, &cur));
    o.insert("polarity".into(), json!(def.polarity));
    let Some(prev) = prev else { return Value::Object(o) };
    o.insert("prev_days_complete".into(), json!(prev.n));
    o.insert(if def.unit == Unit::MicroUsd { "prev_avg_range" } else { "prev_avg" }.into(), avg_value(def, &prev));
    let dkey = if def.unit == Unit::MicroUsd { "delta_avg_micro_usd" } else { "delta_avg" };
    if cur.n < need || prev.n < need {
        o.insert(dkey.into(), Value::Null);
        o.insert("pct".into(), Value::Null);
        o.insert("pct_state".into(), json!("na"));
        o.insert("reason".into(), json!("insufficient_days"));
        return Value::Object(o);
    }
    // Trung binh la phan so: so sanh qua mau so chung (sa * nb) va (sb * na), nen khong sai so do lam tron trung binh.
    let (sa, sb) = (cur.sum as i128 * prev.n as i128, prev.sum as i128 * cur.n as i128);
    let den = cur.n as i128 * prev.n as i128;
    let diff = sa - sb;
    let delta = match def.unit {
        Unit::Ratio => pp_json(Some(round_div(diff, den) as i64)),
        Unit::MicroUsd => Value::from(round_div(diff, den) as i64),
        _ => dec(round_div(diff * 10, den) as i64, 1),
    };
    o.insert(dkey.into(), delta);
    let (pct, state) = if def.unit == Unit::Ratio {
        (None, "na")
    } else if def.small && sb != 0 && sb < SMALL_SAMPLE_MIN as i128 * den {
        (None, "small_sample")
    } else {
        pct_core(sa, sb)
    };
    o.insert("pct".into(), pct_json(pct));
    o.insert("pct_state".into(), json!(state));
    Value::Object(o)
}

pub fn timeseries(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let defs = parse_keys(req, Some(SERIES_KEYS_MAX), true)?;
    let range = match req.query_param("range") {
        None | Some("") => return Err(range_invalid("range", json!(RANGES[0]), json!(RANGES[2]))),
        Some(s) => s.parse::<i64>().ok().filter(|r| RANGES.contains(r)).ok_or_else(|| range_invalid("range", json!(RANGES[0]), json!(RANGES[2])))?,
    };
    let want_prev = one_of(req, "compare", &["none", "prev"])?.as_deref() == Some("prev");
    let v = a.svc.with_db(|c| -> ApiResult<Value> {
        let e = env(a, c)?;
        let today0 = day_of(e.now) * DAY;
        let from_data = data_from(c, &e.backend, today0)?;
        let to = day_param(c, req, "to")?.unwrap_or(today0);
        if to > today0 || to < from_data {
            return Err(range_invalid("to", json!(day_iso(from_data)), json!(day_iso(today0))));
        }
        let first = to - (range - 1) * DAY;
        let mut series = vec![];
        for def in &defs {
            let (points, cur) = points_for(c, &e, def, first, range, today0)?;
            let mut s = serde_json::Map::new();
            s.insert("key".into(), json!(def.key));
            s.insert("unit".into(), json!(def.unit.name()));
            s.insert("estimate".into(), json!(def.unit == Unit::MicroUsd));
            s.insert("points".into(), Value::Array(points));
            let mut prev_agg = None;
            if want_prev {
                let (pp, pg) = points_for(c, &e, def, first - range * DAY, range, today0)?;
                s.insert("prev_points".into(), Value::Array(pp));
                prev_agg = Some(pg);
            }
            s.insert("summary".into(), summary_json(def, range, cur, prev_agg));
            series.push(Value::Object(s));
        }
        Ok(json!({
            "tz": "UTC", "range": range, "from": day_iso(first), "to": day_iso(to), "data_from": day_iso(from_data),
            "simulated": e.backend == "simulated", "computed_at": iso_utc(e.now), "series": series,
        }))
    })?;
    let _ = principal(req)?;
    reply(req, v)
}
