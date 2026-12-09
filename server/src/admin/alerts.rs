//! M4: canh bao qua Zalo. Bo danh gia 23 luat, chong spam, hang doi gui tin va don hang doi (ADR `docs/adr-gui-zalo-qua-javis.md`).
//!
//! Quy tac cot loi:
//! - Server KHONG giu khoa Zalo va KHONG goi Zalo. Javis keo hang doi (R87) roi bao ket qua (R88). `ZaloAdapter` chi la hop dong
//!   cua phia Javis (va ban gia `MockZalo` de kiem thu); khong co ma gui that nao trong crate nay.
//! - KHONG luu noi dung tin. Bang `alert_outbox` chi giu so lieu (`payload_json`); chu duoc dung ra luc Javis keo (`render`).
//! - Moi lan quet (`alerts_tick`, goi tu `AdminService::sweep`): danh gia luat -> mo/cap nhat/dong su co -> loc qua cac cong chong spam
//!   -> xep hang doi, roi don hang doi (het han Javis khong tra loi, gui email du phong). Email gui NGOAI khoa CSDL.

use super::audit::{record, Actor, ActorRole, AuditAction, AuditDraft, AuditResult};
use super::money::{micro_to_usd, usd_to_micro};
use super::read::{cost_micro, spend_row, usage_between};
use super::server::AdminRequest;
use super::{AdminService, API_PREFIX};
use crate::caps::{self, day_of, month_bounds_days, DAY};
use crate::config::LeaseBackend;
use crate::service::ApiResult;
use crate::switches;
use crate::util::{hex, random_hex, sha256};
use rusqlite::{params, Connection, OptionalExtension, Transaction, TransactionBehavior};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

pub const TOKEN_PREFIX: &str = "rlts_";
/// Thoi gian giu cho mot lan keo (giay). Het han ma chua bao ket qua thi hang doi giao lai cho lan keo sau.
pub const LEASE_SECS: i64 = 120;
/// Javis khong tra loi sau chung nay giay thi coi la `javis_no_response` (AC-AD15.3 cho tin thu).
pub const NO_RESPONSE_SECS: i64 = 120;
pub const MAX_ATTEMPTS: i64 = 3;
const SUPPRESS_DEDUP_SECS: i64 = 3600;
const CAP_WINDOW_SECS: i64 = 3600;
const RULE_HITS_MAX: usize = 100;
const EMAIL_JOBS_PER_TICK: usize = 20;

// ---------- hop dong kenh (chi la giao dien; khong co ma gui that) ----------

/// Gui Zalo: la viec cua Javis, KHONG phai cua may chu nay. Chi dung trong ban gia lap (`MockZalo`, `javis_cycle`).
pub trait ZaloAdapter: Send + Sync {
    /// `Err` mang MA ngan (`zalo_send_failed`, `recipient_not_found`), khong phai noi dung loi tho.
    fn send(&self, thread_id: &str, thread_type: i64, text: &str) -> Result<(), String>;
}

/// Kenh email du phong. Mac dinh `NoEmail` (chua noi, chu se noi sau).
pub trait EmailAdapter: Send + Sync {
    fn send(&self, to: &str, subject: &str, text: &str) -> Result<(), String>;
}

/// So do he thong cho cac luat ma CSDL khong co du lieu (R-12..R-14, R-16..R-18, R-15 phan "bo quet im").
/// Moi ham tra `None` = chua noi nguon do (luat do khong duoc danh gia, su co dang mo giu nguyen).
pub trait Telemetry: Send + Sync {
    fn healthz_failures(&self) -> Option<i64> {
        None
    }
    fn sweeper_silent_secs(&self) -> Option<i64> {
        None
    }
    fn capacity_full_count(&self, _window_secs: i64) -> Option<i64> {
        None
    }
    /// (so yeu cau cap lease, so yeu cau loi) trong cua so.
    fn lease_requests(&self, _window_secs: i64) -> Option<(i64, i64)> {
        None
    }
    fn http_5xx_count(&self, _window_secs: i64) -> Option<i64> {
        None
    }
    fn disk_free_pct(&self) -> Option<i64> {
        None
    }
    fn backup_age_secs(&self) -> Option<i64> {
        None
    }
}

pub struct NoTelemetry;
impl Telemetry for NoTelemetry {}

/// Ban email mac dinh: chua cau hinh. Loi co ma co dinh `email_not_configured`.
pub struct NoEmail;
impl EmailAdapter for NoEmail {
    fn send(&self, _to: &str, _subject: &str, _text: &str) -> Result<(), String> {
        Err("email_not_configured".into())
    }
}

/// Ban gia Zalo cho kiem thu: ghi lai thay vi gui. KHONG gui that.
#[derive(Default)]
pub struct MockZalo {
    pub sent: Mutex<Vec<(String, i64, String)>>,
    /// Dat `Some(ma)` thi moi lan gui tra loi voi ma do.
    pub fail_with: Mutex<Option<String>>,
}

impl ZaloAdapter for MockZalo {
    fn send(&self, thread_id: &str, thread_type: i64, text: &str) -> Result<(), String> {
        if let Some(code) = self.fail_with.lock().unwrap_or_else(|e| e.into_inner()).clone() {
            return Err(code);
        }
        self.sent.lock().unwrap_or_else(|e| e.into_inner()).push((thread_id.into(), thread_type, text.into()));
        Ok(())
    }
}

/// Ban gia email cho kiem thu.
#[derive(Default)]
pub struct MockEmail {
    pub sent: Mutex<Vec<(String, String, String)>>,
    pub fail: std::sync::atomic::AtomicBool,
}

impl EmailAdapter for MockEmail {
    fn send(&self, to: &str, subject: &str, text: &str) -> Result<(), String> {
        if self.fail.load(std::sync::atomic::Ordering::SeqCst) {
            return Err("email_send_failed".into());
        }
        self.sent.lock().unwrap_or_else(|e| e.into_inner()).push((to.into(), subject.into(), text.into()));
        Ok(())
    }
}

/// So lieu he thong cho kiem thu (dat tay roi doc qua `Telemetry`).
#[derive(Default, Clone)]
pub struct TelemetrySnapshot {
    pub healthz_failures: Option<i64>,
    pub sweeper_silent_secs: Option<i64>,
    pub capacity_full_count: Option<i64>,
    pub lease_requests: Option<(i64, i64)>,
    pub http_5xx_count: Option<i64>,
    pub disk_free_pct: Option<i64>,
    pub backup_age_secs: Option<i64>,
}

#[derive(Default)]
pub struct StaticTelemetry(pub Mutex<TelemetrySnapshot>);

impl StaticTelemetry {
    fn snap(&self) -> TelemetrySnapshot {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

impl Telemetry for StaticTelemetry {
    fn healthz_failures(&self) -> Option<i64> {
        self.snap().healthz_failures
    }
    fn sweeper_silent_secs(&self) -> Option<i64> {
        self.snap().sweeper_silent_secs
    }
    fn capacity_full_count(&self, _w: i64) -> Option<i64> {
        self.snap().capacity_full_count
    }
    fn lease_requests(&self, _w: i64) -> Option<(i64, i64)> {
        self.snap().lease_requests
    }
    fn http_5xx_count(&self, _w: i64) -> Option<i64> {
        self.snap().http_5xx_count
    }
    fn disk_free_pct(&self) -> Option<i64> {
        self.snap().disk_free_pct
    }
    fn backup_age_secs(&self) -> Option<i64> {
        self.snap().backup_age_secs
    }
}

// ---------- token dich vu ----------

pub fn token_hash(token: &str) -> String {
    hex(&sha256(token.as_bytes()))
}

/// Tao token dich vu cho Javis: in token ro DUNG MOT LAN, luu chi ban bam SHA-256. Tra `(id, token)`.
pub fn service_token_new(c: &Connection, label: &str, now: i64) -> Result<(String, String), String> {
    let label = label.trim();
    if label.is_empty() || label.chars().count() > 60 {
        return Err("nhan phai dai 1..60 ky tu".into());
    }
    let token = format!("{TOKEN_PREFIX}{}", random_hex::<32>());
    let id = format!("svt_{}", random_hex::<4>());
    c.execute("INSERT INTO admin_service_token (id, label, token_hash, created_at) VALUES (?1, ?2, ?3, ?4)", params![id, label, token_hash(&token), now])
        .map_err(|e| format!("khong luu duoc token: {e}"))?;
    Ok((id, token))
}

/// Thu hoi token. Tra `true` neu co token chua thu hoi bi doi trang thai.
pub fn service_token_revoke(c: &Connection, id: &str, now: i64) -> Result<bool, String> {
    c.execute("UPDATE admin_service_token SET revoked_at = ?1 WHERE id = ?2 AND revoked_at IS NULL", params![now, id]).map(|n| n > 0).map_err(|e| e.to_string())
}

/// `(id, nhan, tao luc, dung lan cuoi, thu hoi luc)`: khong bao gio tra token hay ban bam.
pub type TokenRow = (String, String, i64, Option<i64>, Option<i64>);

pub fn service_token_list(c: &Connection) -> Result<Vec<TokenRow>, String> {
    let mut st = c.prepare("SELECT id, label, created_at, last_used_at, revoked_at FROM admin_service_token ORDER BY created_at, id").map_err(|e| e.to_string())?;
    let rows = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))).map_err(|e| e.to_string())?;
    rows.collect::<Result<_, _>>().map_err(|e| e.to_string())
}

// ---------- tien ich nho ----------

fn rank(level: &str) -> i32 {
    match level {
        "K" => 2,
        "C" => 1,
        _ => 0,
    }
}

pub fn level_label(level: &str) -> &'static str {
    match level {
        "K" => "KHẨN",
        "C" => "Cảnh báo",
        _ => "Thông tin",
    }
}

fn pi(p: &Value, k: &str, d: i64) -> i64 {
    p.get(k).and_then(Value::as_i64).unwrap_or(d)
}

/// Ty le dang so thap phan (0.05, 1, 1.0) -> phan trieu (50000). Doc tu chuoi, khong qua so thuc: moi so tien/ty le o tang nay la so nguyen.
pub(super) fn ratio_ppm(v: &Value) -> Option<i64> {
    let s = match v {
        Value::Number(n) => n.to_string(),
        _ => return None,
    };
    let (int, frac) = s.split_once('.').unwrap_or((&s, ""));
    if int.is_empty() || !int.bytes().all(|b| b.is_ascii_digit()) || !frac.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mut digits: String = frac.chars().take(6).collect();
    while digits.len() < 6 {
        digits.push('0');
    }
    int.parse::<i64>().ok()?.checked_mul(PPM)?.checked_add(digits.parse::<i64>().ok()?)
}

pub(super) const PPM: i64 = 10_i64.pow(6);

fn pr(p: &Value, k: &str, default_ppm: i64) -> i64 {
    p.get(k).and_then(ratio_ppm).unwrap_or(default_ppm)
}

fn pb(p: &Value, k: &str, d: bool) -> bool {
    p.get(k).and_then(Value::as_bool).unwrap_or(d)
}

fn state_get(c: &Connection, key: &str) -> Option<i64> {
    c.query_row("SELECT value FROM alert_state WHERE key = ?1", params![key], |r| r.get(0)).optional().ok().flatten()
}

fn state_set(c: &Connection, key: &str, v: i64) {
    let _ = c.execute("INSERT INTO alert_state (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value", params![key, v]);
}

fn state_del(c: &Connection, key: &str) {
    let _ = c.execute("DELETE FROM alert_state WHERE key = ?1", params![key]);
}

/// Mui gio `digest_tz` -> do lech giay so voi UTC. Chap nhan: `UTC`, `Z`, `+07:00`, `UTC+7`, `GMT-05:30` va vai ten pho bien
/// o chau A (khong co co so mui gio day du: ten khac bi tu choi de khong gui tom tat sai gio).
pub fn tz_offset(tz: &str) -> Option<i64> {
    let t = tz.trim();
    match t {
        "UTC" | "utc" | "Z" | "GMT" => return Some(0),
        "Asia/Ho_Chi_Minh" | "Asia/Saigon" | "Asia/Bangkok" | "Asia/Jakarta" => return Some(7 * 3600),
        "Asia/Singapore" | "Asia/Shanghai" | "Asia/Hong_Kong" | "Asia/Kuala_Lumpur" => return Some(8 * 3600),
        "Asia/Tokyo" | "Asia/Seoul" => return Some(9 * 3600),
        _ => {}
    }
    let rest = t.strip_prefix("UTC").or_else(|| t.strip_prefix("GMT")).unwrap_or(t);
    let (sign, digits) = match rest.chars().next()? {
        '+' => (1, &rest[1..]),
        '-' => (-1, &rest[1..]),
        _ => return None,
    };
    let (h, m) = if let Some((h, m)) = digits.split_once(':') {
        (h.parse::<i64>().ok()?, m.parse::<i64>().ok()?)
    } else if digits.len() == 4 && digits.bytes().all(|b| b.is_ascii_digit()) {
        (digits[..2].parse().ok()?, digits[2..].parse().ok()?)
    } else {
        (digits.parse::<i64>().ok()?, 0)
    };
    if !(0..=14).contains(&h) || !(0..60).contains(&m) {
        return None;
    }
    Some(sign * (h * 3600 + m * 60))
}

fn short_code(s: &str) -> String {
    let t: String = s.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').take(40).collect();
    if t.is_empty() {
        "unknown".into()
    } else {
        t
    }
}

// ---------- tai cau hinh ----------

struct Cfg {
    cd_warn: i64,
    cd_urgent: i64,
    urgent_max: i64,
    cap: i64,
    digest_hour: i64,
    tz_off: i64,
    quiet: Option<(i64, i64)>,
}

fn load_cfg(c: &Connection) -> rusqlite::Result<Cfg> {
    c.query_row(
        "SELECT cooldown_warn_seconds, cooldown_urgent_seconds, urgent_max_per_incident, channel_cap_per_hour, digest_hour_local, digest_tz, quiet_enabled, quiet_start_hour, quiet_end_hour FROM alert_config WHERE id = 1",
        [],
        |r| {
            let tz: String = r.get(5)?;
            let quiet = if r.get::<_, i64>(6)? != 0 { r.get::<_, Option<i64>>(7)?.zip(r.get::<_, Option<i64>>(8)?) } else { None };
            Ok(Cfg { cd_warn: r.get(0)?, cd_urgent: r.get(1)?, urgent_max: r.get(2)?, cap: r.get(3)?, digest_hour: r.get(4)?, tz_off: tz_offset(&tz).unwrap_or(0), quiet })
        },
    )
}

struct Rule {
    code: String,
    level: String,
    enabled: bool,
    params: Value,
    cooldown: Option<i64>,
    snoozed_until: Option<i64>,
}

fn load_rules(c: &Connection) -> rusqlite::Result<Vec<Rule>> {
    let mut st = c.prepare("SELECT rule_code, level, enabled, params_json, cooldown_seconds, snoozed_until FROM alert_rule ORDER BY rule_code")?;
    let rows = st.query_map([], |r| {
        let pj: String = r.get(3)?;
        Ok(Rule {
            code: r.get(0)?,
            level: r.get(1)?,
            enabled: r.get::<_, i64>(2)? != 0,
            params: serde_json::from_str(&pj).unwrap_or(Value::Null),
            cooldown: r.get(4)?,
            snoozed_until: r.get(5)?,
        })
    })?;
    rows.collect()
}

#[derive(Clone)]
struct Recipient {
    id: String,
    channel: String,
    min_level: String,
}

fn load_recipients(c: &Connection) -> rusqlite::Result<Vec<Recipient>> {
    let mut st = c.prepare("SELECT id, channel, min_level FROM alert_recipient WHERE active = 1 ORDER BY created_at, id")?;
    let rows = st.query_map([], |r| {
        Ok(Recipient { id: r.get(0)?, channel: r.get(1)?, min_level: r.get(2)? })
    })?;
    rows.collect()
}

// ---------- danh gia luat ----------

struct Hit {
    subject: String,
    level: String,
    ctx: Value,
}

enum Outcome {
    Hits(Vec<Hit>),
    /// Chua biet (nguon so lieu chua noi): giu nguyen su co dang mo.
    Unknown,
}

fn hit(subject: &str, level: &str, ctx: Value) -> Hit {
    Hit { subject: subject.into(), level: level.into(), ctx }
}


fn eval_rule(a: &AdminService, c: &Connection, now: i64, r: &Rule, tel: &dyn Telemetry) -> ApiResult<Outcome> {
    let p = &r.params;
    let today = day_of(now);
    let mut out: Vec<Hit> = vec![];
    match r.code.as_str() {
        "R-01" => {
            let th = pi(p, "threshold_seconds", 8640);
            let mut st = c.prepare("SELECT a.opaque_ref, u.seconds FROM usage_day u JOIN account a ON a.id = u.account_id WHERE u.day = ?1 AND u.seconds >= ?2 ORDER BY u.seconds DESC LIMIT ?3")?;
            for row in st.query_map(params![today, th, RULE_HITS_MAX as i64], |x| Ok((x.get::<_, String>(0)?, x.get::<_, i64>(1)?)))? {
                let (s, n) = row?;
                out.push(hit(&s, &r.level, json!({"seconds": n, "threshold": th})));
            }
        }
        "R-02" => {
            let th = pi(p, "threshold_seconds", 57600);
            let (m0, m1) = month_bounds_days(now);
            let mut st = c.prepare(
                "SELECT a.opaque_ref, SUM(u.seconds) AS s FROM usage_day u JOIN account a ON a.id = u.account_id WHERE u.day >= ?1 AND u.day < ?2
                 GROUP BY u.account_id HAVING s >= ?3 ORDER BY s DESC LIMIT ?4",
            )?;
            for row in st.query_map(params![m0, m1, th, RULE_HITS_MAX as i64], |x| Ok((x.get::<_, String>(0)?, x.get::<_, i64>(1)?)))? {
                let (s, n) = row?;
                out.push(hit(&s, &r.level, json!({"seconds": n, "threshold": th})));
            }
        }
        "R-03" => {
            let th = pi(p, "threshold_seconds", 2880);
            let mut st = c.prepare(
                "SELECT a.opaque_ref, q.used_seconds FROM quota_cycle q JOIN account a ON a.id = q.account_id
                 WHERE a.plan = 'trial' AND q.used_seconds >= ?1 AND q.cycle_start = (SELECT MAX(cycle_start) FROM quota_cycle WHERE account_id = q.account_id)
                 ORDER BY q.used_seconds DESC LIMIT ?2",
            )?;
            for row in st.query_map(params![th, RULE_HITS_MAX as i64], |x| Ok((x.get::<_, String>(0)?, x.get::<_, i64>(1)?)))? {
                let (s, n) = row?;
                out.push(hit(&s, &r.level, json!({"seconds": n, "threshold": th})));
            }
        }
        "R-04" => {
            let le = pi(p, "remaining_le", 0);
            let mut st = c.prepare("SELECT id, opaque_ref FROM account WHERE plan IN ('trial','plan','pack') AND EXISTS (SELECT 1 FROM quota_cycle q WHERE q.account_id = account.id)")?;
            let accounts: Vec<(String, String)> = st.query_map([], |x| Ok((x.get(0)?, x.get(1)?)))?.collect::<Result<_, _>>()?;
            for (id, oref) in accounts {
                let Ok(l) = caps::limits(c, &a.svc.cfg, &id, now, None) else { continue };
                let b = l.binding();
                if b.total > 0 && b.remaining() <= le {
                    out.push(hit(&oref, &r.level, json!({"limit": b.kind, "remaining": b.remaining(), "total": b.total})));
                    if out.len() >= RULE_HITS_MAX {
                        break;
                    }
                }
            }
        }
        "R-05" => {
            let n = pi(p, "consecutive_days", 3).max(1);
            let mut st = c.prepare("SELECT a.opaque_ref, h.day FROM cap_hit h JOIN account a ON a.id = h.account_id WHERE h.kind = 'day' AND h.day >= ?1 AND h.day <= ?2")?;
            let mut days: HashMap<String, HashSet<i64>> = HashMap::new();
            for row in st.query_map(params![today - n - 1, today], |x| Ok((x.get::<_, String>(0)?, x.get::<_, i64>(1)?)))? {
                let (s, d) = row?;
                days.entry(s).or_default().insert(d);
            }
            let mut keys: Vec<_> = days.keys().cloned().collect();
            keys.sort();
            for k in keys {
                let set = &days[&k];
                let mut d = if set.contains(&today) { today } else { today - 1 };
                let mut streak = 0;
                while set.contains(&d) {
                    streak += 1;
                    d -= 1;
                }
                if streak >= n {
                    out.push(hit(&k, &r.level, json!({"days": streak, "threshold": n})));
                }
            }
        }
        "R-06" | "R-07" | "R-08" | "R-09" => {
            let day = matches!(r.code.as_str(), "R-06" | "R-07");
            let pm = pr(p, "ratio", PPM);
            let sp = spend_row(c)?;
            let (sd, sm) = super::write::spend_now(c, now, sp.high)?;
            let (spent, budget) = if day { (sd, sp.budget_day) } else { (sm, sp.budget_month) };
            if budget > 0 && i128::from(spent) * i128::from(PPM) >= i128::from(budget) * i128::from(pm) {
                out.push(hit("system", &r.level, json!({"spent_micro": spent, "budget_micro": budget, "ratio_ppm": pm})));
            }
        }
        "R-10" => {
            let sp = spend_row(c)?;
            if let Some((bal, at)) = sp.balance {
                let est = (bal - cost_micro(usage_between(c, at, now)?, sp.high)).max(0);
                let usd_or = |k: &str, d: &str| pi(p, k, usd_to_micro(d).unwrap_or(0));
                let (warn, urgent) = (usd_or("warn_below_micro_usd", "3"), usd_or("urgent_below_micro_usd", "1"));
                if est < warn {
                    out.push(hit("system", if est < urgent { "K" } else { &r.level }, json!({"est_micro": est, "warn_micro": warn})));
                }
            }
        }
        "R-11" => {
            let n = pi(p, "streams_ge", 8);
            let active: i64 = c.query_row("SELECT COUNT(*) FROM lease WHERE state = 'active'", [], |x| x.get(0))?;
            let key = "hold:R-11";
            if active >= n {
                let since = state_get(c, key).unwrap_or_else(|| {
                    state_set(c, key, now);
                    now
                });
                if now - since >= pi(p, "for_seconds", 300) {
                    out.push(hit("system", &r.level, json!({"active": active, "threshold": n, "for_seconds": now - since})));
                }
            } else {
                state_del(c, key);
            }
        }
        "R-12" => {
            let (n, w) = (pi(p, "capacity_full_ge", 3), pi(p, "window_seconds", 600));
            let Some(cnt) = tel.capacity_full_count(w) else { return Ok(Outcome::Unknown) };
            if cnt >= n {
                out.push(hit("system", &r.level, json!({"count": cnt, "threshold": n, "window_seconds": w})));
            }
        }
        "R-13" => {
            let (pm, w, minr) = (pr(p, "error_ratio_gt", PPM / 20), pi(p, "window_seconds", 300), pi(p, "min_requests", 20));
            let Some((req, err)) = tel.lease_requests(w) else { return Ok(Outcome::Unknown) };
            if req >= minr && i128::from(err) * i128::from(PPM) > i128::from(req) * i128::from(pm) {
                out.push(hit("system", &r.level, json!({"requests": req, "errors": err, "window_seconds": w})));
            }
        }
        "R-14" => {
            let n = pi(p, "consecutive_failures", 2);
            let Some(f) = tel.healthz_failures() else { return Ok(Outcome::Unknown) };
            if f >= n {
                out.push(hit("system", &r.level, json!({"failures": f, "threshold": n})));
            }
        }
        "R-15" => {
            let stale = pi(p, "stale_after_seconds", 60);
            let mut st = c.prepare("SELECT id FROM lease WHERE state = 'active' AND COALESCE(last_heartbeat_at, started_at) < ?1 ORDER BY started_at LIMIT ?2")?;
            let cut = now - (a.svc.cfg.heartbeat_ttl + stale);
            for row in st.query_map(params![cut, 20], |x| x.get::<_, String>(0))? {
                out.push(hit(&row?, &r.level, json!({"kind": "stale_lease"})));
            }
            if let Some(silent) = tel.sweeper_silent_secs() {
                if silent > pi(p, "sweeper_silent_seconds", 45) {
                    out.push(hit("sweeper", &r.level, json!({"kind": "sweeper_silent", "silent_seconds": silent})));
                }
            }
        }
        "R-16" => {
            let (n, w) = (pi(p, "count_ge", 5), pi(p, "window_seconds", 300));
            let Some(cnt) = tel.http_5xx_count(w) else { return Ok(Outcome::Unknown) };
            if cnt >= n {
                out.push(hit("system", &r.level, json!({"count": cnt, "threshold": n, "window_seconds": w})));
            }
        }
        "R-17" => {
            let (warn, urgent) = (pi(p, "free_lt_pct_warn", 15), pi(p, "free_lt_pct_urgent", 5));
            let Some(free) = tel.disk_free_pct() else { return Ok(Outcome::Unknown) };
            if free < warn {
                out.push(hit("system", if free < urgent { "K" } else { &r.level }, json!({"free_pct": free, "warn_pct": warn})));
            }
        }
        "R-18" => {
            let max = pi(p, "max_age_seconds", 93_600);
            let Some(age) = tel.backup_age_secs() else { return Ok(Outcome::Unknown) };
            if age > max {
                out.push(hit("system", &r.level, json!({"age_seconds": age, "max_seconds": max})));
            }
        }
        "R-19" => {
            let cfg = &a.svc.cfg;
            let blocked = switches::blocked_v1(c, cfg).effective();
            let real = cfg.lease_backend == LeaseBackend::Real;
            // IdP gia (ban debug, `fake_provider`) ma lai mo chan hoac chay backend that: ai cung dang nhap duoc.
            if cfg.fake_idp_active() && (!blocked || real) {
                out.push(hit("system", "K", json!({"fake_idp": true, "blocked_v1": blocked, "backend_real": real})));
            }
            // AC-AD06.4 (R3-01): backend THAT ma blocked_v1 TAT = ban app cu duoc phep goi lease that (ton tien Soniox). Day la
            // trang thai BEN VUNG: Khan cho toi khi bat lai (hoac backend khong con that), khong chi mot tin luc tat.
            // Co BAT (an toan) thi khong phat gi.
            if real && !blocked {
                out.push(hit("blocked_v1_off", "K", json!({"blocked_v1": false, "backend_real": true})));
            }
            // AC-AD05.5: kho danh sach quan tri doc loi o lan dang nhap/goi API gan nhat: dang nhap bi tu choi (fail closed)
            // va canh bao Khan nay mo ra (GD1: banner). Het loi o lan doc sau thi tu dong dong su co.
            if a.admin_store_failed() {
                out.push(hit("admin_store", "K", json!({"admin_store_error": true})));
            }
        }
        "R-20" => {
            let (n, w) = (pi(p, "count_ge", 10), pi(p, "window_seconds", 600));
            let cnt: i64 = c.query_row("SELECT COALESCE(SUM(count), 0) FROM admin_login_failure WHERE scope = 'app' AND minute_bucket >= ?1", params![now - w - 59], |x| x.get(0))?;
            if cnt >= n {
                out.push(hit("system", &r.level, json!({"count": cnt, "threshold": n, "window_seconds": w})));
            }
        }
        "R-21" => {
            let (n, w) = (pi(p, "distinct_emails_ge", 3), pi(p, "window_seconds", 3600));
            let cnt: i64 = c.query_row(
                "SELECT COUNT(DISTINCT email_key) FROM admin_login_failure WHERE scope = 'app' AND code = 'email_not_allowed' AND minute_bucket >= ?1",
                params![now - w - 59],
                |x| x.get(0),
            )?;
            if cnt >= n {
                out.push(hit("system", &r.level, json!({"distinct_emails": cnt, "threshold": n, "window_seconds": w})));
            }
        }
        "R-22" => {
            let (n, w) = (pi(p, "count_ge", 3), pi(p, "window_seconds", 600));
            let from = now - w - 59;
            let cnt: i64 = c.query_row("SELECT COALESCE(SUM(count), 0) FROM admin_login_failure WHERE scope = 'dashboard' AND minute_bucket >= ?1", params![from], |x| x.get(0))?;
            let stranger: i64 = c.query_row("SELECT COALESCE(SUM(count), 0) FROM admin_login_failure WHERE scope = 'dashboard' AND code = 'admin_not_allowed' AND minute_bucket >= ?1", params![from], |x| x.get(0))?;
            if cnt >= n || (pb(p, "any_non_admin_email", true) && stranger > 0) {
                out.push(hit("system", &r.level, json!({"count": cnt, "non_admin_attempts": stranger, "threshold": n, "window_seconds": w})));
            }
        }
        "R-23" => {
            let (n, w) = (pi(p, "new_accounts_ge", 5), pi(p, "window_seconds", 86_400));
            let cnt: i64 = c.query_row("SELECT COUNT(*) FROM account WHERE created_at >= ?1", params![now - w], |x| x.get(0))?;
            if cnt >= n {
                out.push(hit("system", &r.level, json!({"new_accounts": cnt, "threshold": n, "window_seconds": w})));
            }
        }
        _ => {}
    }
    Ok(Outcome::Hits(out))
}

// ---------- ve chu tin (luc Javis keo; KHONG luu) ----------

fn ctx_summary(ctx: &Value) -> String {
    let Some(m) = ctx.as_object() else { return String::new() };
    let mut parts: Vec<String> = vec![];
    for (k, v) in m {
        let part = match v {
            Value::Number(n) if k.ends_with("_micro") => format!("{}_usd={}", k.trim_end_matches("_micro"), micro_to_usd(n.as_i64().unwrap_or(0))),
            Value::Number(n) => format!("{k}={n}"),
            Value::Bool(b) => format!("{k}={b}"),
            Value::String(s) => format!("{k}={}", s.chars().take(30).collect::<String>()),
            _ => continue,
        };
        parts.push(part);
    }
    parts.join(", ")
}

fn action_label(action: &str) -> &'static str {
    match action {
        "blocked_v1.disable" => "tắt chặn V1",
        "session.revoke_all" => "thu hồi mọi phiên",
        "service.pause" => "ngắt toàn bộ dịch vụ",
        _ => "thao tác nhạy cảm",
    }
}

/// Chu tin tu so lieu. Khong chua email, khoa hay dia chi: payload khong co nhung thu do va ham nay loai ky tu `@` du phong.
pub fn render(kind: &str, level: &str, payload: &Value, title: &str) -> String {
    let s = match kind {
        "test" => "[GỬI THỬ] Tin thử từ bảng quản trị RLT. Nếu bạn đọc được dòng này thì kênh cảnh báo đang hoạt động.".to_string(),
        "alert" => {
            let rule = payload.get("rule").and_then(Value::as_str).unwrap_or("?");
            let subj = payload.get("subject").and_then(Value::as_str).unwrap_or("system");
            let ctx = ctx_summary(payload.get("ctx").unwrap_or(&Value::Null));
            format!("[{}] {rule} {title} ({subj}){}", level_label(level), if ctx.is_empty() { String::new() } else { format!(": {ctx}") })
        }
        "resolved" => {
            let rule = payload.get("rule").and_then(Value::as_str).unwrap_or("?");
            let subj = payload.get("subject").and_then(Value::as_str).unwrap_or("system");
            format!("[Đã hết] {rule} {title} ({subj})")
        }
        "always_on" => {
            let act = payload.get("action").and_then(Value::as_str).unwrap_or("");
            let role = payload.get("role").and_then(Value::as_str).unwrap_or("?");
            format!("[KHẨN] Thao tác nhạy cảm: {} (vai {role}).", action_label(act))
        }
        "burst_summary" => format!("Có {} cảnh báo bị gộp do vượt giới hạn tin mỗi giờ. Xem chi tiết ở bảng quản trị.", payload.get("n").and_then(Value::as_i64).unwrap_or(0)),
        "daily_digest" => {
            let g = |k: &str| payload.get(k).and_then(Value::as_i64).unwrap_or(0);
            format!(
                "Tóm tắt ngày: {} sự cố đang mở (Khẩn {}, Cảnh báo {}, Thông tin {}). 24 giờ qua: mở mới {}, đã gửi {}, bị chặn {}.",
                g("open_k") + g("open_c") + g("open_t"),
                g("open_k"),
                g("open_c"),
                g("open_t"),
                g("opened_24h"),
                g("sent_24h"),
                g("suppressed_24h")
            )
        }
        _ => "Thông báo từ bảng quản trị RLT.".to_string(),
    };
    s.replace('@', "")
}

// ---------- chong spam ----------

fn local_hour(now: i64, off: i64) -> i64 {
    (now + off).rem_euclid(DAY) / 3600
}

fn in_quiet(h: i64, start: i64, end: i64) -> bool {
    if start == end {
        return false;
    }
    if start < end {
        h >= start && h < end
    } else {
        h >= start || h < end
    }
}

#[allow(clippy::too_many_arguments)]
fn gate(c: &Connection, cfg: &Cfg, rule: &Rule, ev_id: &str, subject: &str, level: &str, r: &Recipient, kind: &str, escalated: bool, now: i64) -> rusqlite::Result<Option<&'static str>> {
    let alert = kind == "alert";
    if alert && rank(level) < rank(&r.min_level) {
        return Ok(Some("below_min_level"));
    }
    if rule.snoozed_until.is_some_and(|s| s > now) {
        return Ok(Some("snooze"));
    }
    if alert && level == "K" {
        let n: i64 = c.query_row(
            "SELECT COUNT(*) FROM alert_outbox WHERE event_id = ?1 AND recipient_id = ?2 AND kind = 'alert' AND level = 'K' AND is_test = 0 AND state <> 'failed'",
            params![ev_id, r.id],
            |x| x.get(0),
        )?;
        if n >= cfg.urgent_max {
            return Ok(Some("urgent_max"));
        }
    }
    if alert && !escalated {
        let last: Option<i64> = c.query_row(
            "SELECT MAX(o.created_at) FROM alert_outbox o JOIN alert_event e ON e.id = o.event_id
             WHERE e.rule_code = ?1 AND e.subject_key = ?2 AND o.recipient_id = ?3 AND o.kind = 'alert' AND o.is_test = 0 AND o.state <> 'failed'",
            params![rule.code, subject, r.id],
            |x| x.get(0),
        )?;
        let cd = rule.cooldown.unwrap_or(if level == "K" { cfg.cd_urgent } else { cfg.cd_warn });
        if last.is_some_and(|l| now - l < cd) {
            return Ok(Some("cooldown"));
        }
    }
    if alert && level != "K" {
        if let Some((s, e)) = cfg.quiet {
            if in_quiet(local_hour(now, cfg.tz_off), s, e) {
                return Ok(Some("quiet_hours"));
            }
        }
    }
    if channel_full(c, cfg, &r.id, now)? {
        return Ok(Some("channel_cap"));
    }
    Ok(None)
}

fn channel_full(c: &Connection, cfg: &Cfg, recipient: &str, now: i64) -> rusqlite::Result<bool> {
    let n: i64 = c.query_row(
        "SELECT COUNT(*) FROM alert_outbox WHERE recipient_id = ?1 AND is_test = 0 AND state <> 'failed' AND kind IN ('alert','resolved','daily_digest','burst_summary') AND created_at > ?2",
        params![recipient, now - CAP_WINDOW_SECS],
        |x| x.get(0),
    )?;
    Ok(n >= cfg.cap)
}

fn suppress(c: &Connection, ev_id: Option<&str>, r: Option<&Recipient>, kind: &str, reason: &str, now: i64) -> rusqlite::Result<()> {
    let rid = r.map(|x| x.id.as_str());
    let exists: bool = c.query_row(
        "SELECT EXISTS(SELECT 1 FROM alert_delivery WHERE event_id IS ?1 AND recipient_id IS ?2 AND kind = ?3 AND suppress_reason = ?4 AND status = 'suppressed' AND created_at > ?5)",
        params![ev_id, rid, kind, reason, now - SUPPRESS_DEDUP_SECS],
        |x| x.get(0),
    )?;
    if exists {
        return Ok(());
    }
    let channel = r.map(|x| x.channel.as_str()).unwrap_or("banner");
    c.execute(
        "INSERT INTO alert_delivery (event_id, recipient_id, kind, channel, status, suppress_reason, attempt, created_at) VALUES (?1, ?2, ?3, ?4, 'suppressed', ?5, 1, ?6)",
        params![ev_id, rid, kind, channel, reason, now],
    )?;
    if let Some(ev) = ev_id {
        c.execute("UPDATE alert_event SET suppressed_count = suppressed_count + 1 WHERE id = ?1", params![ev])?;
    }
    if reason == "channel_cap" {
        if let Some(r) = r {
            let key = format!("burst:{}", r.id);
            state_set(c, &key, state_get(c, &key).unwrap_or(0) + 1);
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn enqueue(c: &Connection, ev_id: Option<&str>, r: &Recipient, kind: &str, level: &str, payload: &Value, is_test: bool, now: i64) -> rusqlite::Result<String> {
    let id = format!("obx_{}", random_hex::<8>());
    let mut ps = payload.to_string();
    if ps.len() > 1000 {
        // Qua dai: bo phan ngu canh, giu ma luat va doi tuong (khong bao gio de CHECK do 1024 lam hong ca luot quet).
        let mut small = payload.clone();
        if let Some(m) = small.as_object_mut() {
            m.remove("ctx");
        }
        ps = small.to_string();
    }
    c.execute(
        "INSERT INTO alert_outbox (id, event_id, recipient_id, kind, level, state, attempts, is_test, payload_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5, 'pending', 0, ?6, ?7, ?8)",
        params![id, ev_id, r.id, kind, level, is_test as i64, ps, now],
    )?;
    Ok(id)
}

/// Dua mot tin cua su co qua cong chong spam cho tung nguoi nhan; qua thi xep hang doi, khong thi ghi lan bi chan.
#[allow(clippy::too_many_arguments)]
fn notify(c: &Connection, cfg: &Cfg, rule: &Rule, recipients: &[Recipient], ev_id: &str, subject: &str, level: &str, kind: &str, ctx: &Value, escalated: bool, now: i64) -> rusqlite::Result<()> {
    if recipients.is_empty() {
        return suppress(c, Some(ev_id), None, kind, "no_recipient", now);
    }
    let payload = json!({"rule": rule.code, "subject": subject, "ctx": ctx});
    for r in recipients {
        match gate(c, cfg, rule, ev_id, subject, level, r, kind, escalated, now)? {
            Some(reason) => suppress(c, Some(ev_id), Some(r), kind, reason, now)?,
            None => {
                enqueue(c, Some(ev_id), r, kind, level, &payload, false, now)?;
            }
        }
    }
    Ok(())
}

// ---------- con tro nhat ky luon-bao ----------

/// Dat con tro nhat ky luon-bao o cuoi nhat ky hien tai va dat ngay tom tat o hom nay (khong gui lai chuyen cu khi khoi dong).
pub fn init_cursor(c: &Connection, now: i64) {
    let _ = c.execute("INSERT OR IGNORE INTO alert_state (key, value) SELECT 'audit_cursor', COALESCE(MAX(id), 0) FROM admin_audit_log", []);
    let off = c.query_row("SELECT digest_tz FROM alert_config WHERE id = 1", [], |r| r.get::<_, String>(0)).ok().and_then(|t| tz_offset(&t)).unwrap_or(0);
    let _ = c.execute("INSERT OR IGNORE INTO alert_state (key, value) VALUES ('digest_day', ?1)", params![(now + off).div_euclid(DAY)]);
}

// ---------- mot luot quet ----------

struct EmailJob {
    id: String,
    to: String,
    subject: String,
    text: String,
    fallback: bool,
}

#[derive(Default)]
struct TickOut {
    jobs: Vec<EmailJob>,
    /// (id hang doi, co email du phong) cua tin THU ma Javis khong tra loi: ghi nhat ky he thong sau khi nha khoa.
    test_timeouts: Vec<(String, bool)>,
}

fn rule_title(c: &Connection, code: &str) -> String {
    c.query_row("SELECT title FROM alert_rule WHERE rule_code = ?1", params![code], |r| r.get(0)).unwrap_or_default()
}

/// Ve chu tin cho mot dong hang doi (doc tu so lieu, khong tu cot chu nao).
pub(super) fn render_row(c: &Connection, kind: &str, level: &str, payload_json: &str) -> String {
    let payload: Value = serde_json::from_str(payload_json).unwrap_or(Value::Null);
    let title = payload.get("rule").and_then(Value::as_str).map(|code| rule_title(c, code)).unwrap_or_default();
    render(kind, level, &payload, &title)
}

impl AdminService {
    /// Mot luot quet canh bao: danh gia luat, loc chong spam, xep hang doi, don hang doi, gui email du phong.
    pub fn alerts_tick(&self) {
        let now = self.svc.clock.now();
        let tel = self.telemetry.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let email = self.email.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let out = {
            let mut conn = self.svc.db.lock().unwrap_or_else(|e| e.into_inner());
            let Ok(tx) = conn.transaction_with_behavior(TransactionBehavior::Immediate) else { return };
            match self.tick_db(&tx, now, tel.as_ref()) {
                Ok(out) => {
                    if tx.commit().is_err() {
                        return;
                    }
                    out
                }
                Err(_) => return,
            }
        };
        // Ngoai khoa CSDL: gui email (co the cham) va ghi nhat ky he thong cua tin thu khong duoc tra loi.
        let results: Vec<(EmailJob, Result<(), String>)> = out
            .jobs
            .into_iter()
            .map(|j| {
                let r = email.send(&j.to, &j.subject, &j.text);
                (j, r)
            })
            .collect();
        if !results.is_empty() {
            self.apply_email_results(results, now);
        }
        for (id, fallback) in out.test_timeouts {
            let actor = Actor { email: "system@dashboard".into(), role: ActorRole::System };
            let d = AuditDraft { result: AuditResult::Error, detail: Some(json!({"error": "javis_no_response", "outbox_id": id, "email_fallback": fallback})), ..AuditDraft::ok() }.target("alert_recipient", &id);
            let _ = record(&self.svc, &actor, "alerts-tick", AuditAction::AlertTestSend, d);
        }
    }

    fn tick_db(&self, tx: &Transaction, now: i64, tel: &dyn Telemetry) -> ApiResult<TickOut> {
        let cfg = load_cfg(tx)?;
        let rules = load_rules(tx)?;
        let recipients = load_recipients(tx)?;
        self.reconcile(tx, &cfg, &rules, &recipients, now, tel)?;
        always_on(tx, &recipients, now)?;
        daily_digest(tx, &cfg, &recipients, now)?;
        burst_summaries(tx, &cfg, &recipients, now)?;
        let mut out = TickOut::default();
        sweep_outbox(tx, now, &mut out)?;
        Ok(out)
    }

    fn reconcile(&self, c: &Connection, cfg: &Cfg, rules: &[Rule], recipients: &[Recipient], now: i64, tel: &dyn Telemetry) -> ApiResult<()> {
        let by_code: HashMap<&str, &Rule> = rules.iter().map(|r| (r.code.as_str(), r)).collect();
        let mut hits: Vec<(&Rule, Hit)> = vec![];
        let mut keep: HashSet<&str> = HashSet::new();
        for r in rules.iter().filter(|r| r.enabled) {
            match eval_rule(self, c, now, r, tel) {
                Ok(Outcome::Hits(h)) => hits.extend(h.into_iter().map(|x| (r, x))),
                Ok(Outcome::Unknown) | Err(_) => {
                    keep.insert(r.code.as_str());
                }
            }
        }
        let open: Vec<(String, String, String, String)> = {
            let mut st = c.prepare("SELECT id, rule_code, subject_key, level FROM alert_event WHERE state = 'open'")?;
            let v = st.query_map([], |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?, x.get(3)?)))?.collect::<Result<_, _>>()?;
            v
        };
        let mut seen: HashSet<(String, String)> = HashSet::new();
        for (rule, h) in &hits {
            seen.insert((rule.code.clone(), h.subject.clone()));
            let mut ctx = h.ctx.to_string();
            if ctx.len() > 2000 {
                ctx = "{}".into();
            }
            let existing = open.iter().find(|(_, rc, sk, _)| *rc == rule.code && *sk == h.subject);
            let (ev_id, escalated) = match existing {
                Some((id, _, _, old)) => {
                    c.execute("UPDATE alert_event SET level = ?1, context_json = ?2 WHERE id = ?3", params![h.level, ctx, id])?;
                    (id.clone(), rank(&h.level) > rank(old))
                }
                None => {
                    let id = format!("ale_{}", random_hex::<8>());
                    c.execute(
                        "INSERT INTO alert_event (id, rule_code, subject_key, level, state, opened_at, context_json) VALUES (?1, ?2, ?3, ?4, 'open', ?5, ?6)",
                        params![id, rule.code, h.subject, h.level, now, ctx],
                    )?;
                    (id, false)
                }
            };
            notify(c, cfg, rule, recipients, &ev_id, &h.subject, &h.level, "alert", &h.ctx, escalated, now)?;
        }
        for (id, rc, sk, level) in &open {
            if seen.contains(&(rc.clone(), sk.clone())) || keep.contains(rc.as_str()) {
                continue;
            }
            let Some(rule) = by_code.get(rc.as_str()) else { continue };
            c.execute("UPDATE alert_event SET state = 'resolved', resolved_at = ?1 WHERE id = ?2", params![now, id])?;
            if !rule.enabled {
                continue;
            }
            // Thong bao "da het" chi gui cho nguoi da nhan tin bao su co nay.
            let got: HashSet<String> = {
                let mut st = c.prepare("SELECT DISTINCT recipient_id FROM alert_outbox WHERE event_id = ?1 AND kind = 'alert' AND is_test = 0 AND state <> 'failed'")?;
                let v = st.query_map(params![id], |x| x.get(0))?.collect::<Result<_, _>>()?;
                v
            };
            let payload = json!({"rule": rule.code, "subject": sk});
            for r in recipients.iter().filter(|r| got.contains(&r.id)) {
                match gate(c, cfg, rule, id, sk, level, r, "resolved", false, now)? {
                    Some(reason) => suppress(c, Some(id), Some(r), "resolved", reason, now)?,
                    None => {
                        enqueue(c, Some(id), r, "resolved", level, &payload, false, now)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Ket qua gui email: cap nhat hang doi va so nhat ky gui. Mot giao dich rieng (khong giu khoa luc goi nha cung cap).
    fn apply_email_results(&self, results: Vec<(EmailJob, Result<(), String>)>, now: i64) {
        let mut conn = self.svc.db.lock().unwrap_or_else(|e| e.into_inner());
        let Ok(tx) = conn.transaction_with_behavior(TransactionBehavior::Immediate) else { return };
        for (job, res) in results {
            let row: Option<(String, Option<String>, i64)> = tx.query_row("SELECT kind, event_id, attempts FROM alert_outbox WHERE id = ?1 AND state = 'pending'", params![job.id], |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?))).optional().ok().flatten();
            let Some((kind, ev, attempts)) = row else { continue };
            let _ = match res {
                Ok(()) => finish_sent(&tx, &job.id, &kind, ev.as_deref(), "email", attempts, now, job.fallback.then_some("email_fallback_sent")),
                Err(code) => {
                    let code = short_code(&code);
                    if job.fallback {
                        finish_failed(&tx, &job.id, &kind, ev.as_deref(), "email", attempts, now, Some("email_fallback_failed"), &code, true)
                    } else if attempts >= MAX_ATTEMPTS {
                        finish_failed(&tx, &job.id, &kind, ev.as_deref(), "email", attempts, now, None, &code, false)
                    } else {
                        tx.execute("UPDATE alert_outbox SET leased_until = ?1 WHERE id = ?2", params![now, job.id]).map(|_| ())
                    }
                }
            };
        }
        let _ = tx.commit();
    }
}

/// Danh dau hang doi da giao, ghi nhat ky gui va cap nhat dem cua su co.
#[allow(clippy::too_many_arguments)]
pub(super) fn finish_sent(c: &Connection, id: &str, kind: &str, ev: Option<&str>, channel: &str, attempts: i64, now: i64, detail: Option<&str>) -> rusqlite::Result<()> {
    c.execute(
        "UPDATE alert_outbox SET state = 'delivered', delivered_at = ?1, leased_until = NULL, detail = COALESCE(?2, detail), fallback_done = CASE WHEN ?2 IS NULL THEN fallback_done ELSE 1 END WHERE id = ?3",
        params![now, detail, id],
    )?;
    c.execute(
        "INSERT INTO alert_delivery (event_id, recipient_id, kind, channel, status, attempt, created_at) SELECT event_id, recipient_id, kind, ?1, 'sent', ?2, ?3 FROM alert_outbox WHERE id = ?4",
        params![channel, attempts.clamp(1, MAX_ATTEMPTS), now, id],
    )?;
    if let (Some(ev), "alert" | "resolved") = (ev, kind) {
        c.execute("UPDATE alert_event SET sent_count = sent_count + 1, last_sent_at = ?1 WHERE id = ?2", params![now, ev])?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(super) fn finish_failed(c: &Connection, id: &str, _kind: &str, _ev: Option<&str>, channel: &str, attempts: i64, now: i64, detail: Option<&str>, error_code: &str, fallback_done: bool) -> rusqlite::Result<()> {
    c.execute(
        "UPDATE alert_outbox SET state = 'failed', leased_until = NULL, detail = COALESCE(?1, detail), fallback_done = CASE WHEN ?2 = 1 THEN 1 ELSE fallback_done END WHERE id = ?3",
        params![detail, fallback_done as i64, id],
    )?;
    c.execute(
        "INSERT INTO alert_delivery (event_id, recipient_id, kind, channel, status, attempt, error_code, created_at) SELECT event_id, recipient_id, kind, ?1, 'failed', ?2, ?3, ?4 FROM alert_outbox WHERE id = ?5",
        params![channel, attempts.clamp(1, MAX_ATTEMPTS), error_code, now, id],
    )?;
    // AC-AD15.6 (R3-05): het luot (kenh chinh + phu) van loi -> ghi MOT dong vao nhat ky van hanh (stderr + vong dem de test),
    // khong vao log dang nhap that bai va khong vao nhat ky kiem toan. Chi co ma, khong dia chi nhan, khong noi dung tin.
    let ev: Option<String> = c.query_row("SELECT event_id FROM alert_outbox WHERE id = ?1", params![id], |x| x.get(0)).ok().flatten();
    ops_log(&format!("[alert] khong gui duoc canh bao: outbox={id} event={} kenh={channel} ma={error_code} so_lan={}", ev.as_deref().unwrap_or("-"), attempts.clamp(1, MAX_ATTEMPTS)));
    Ok(())
}

static OPS_LOG: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// Nhat ky van hanh: mot dong ra stderr (nhu cac dong `[internal]`), giu 200 dong gan nhat trong bo nho de kiem tra.
pub fn ops_log(line: &str) {
    eprintln!("{line}");
    if let Ok(mut g) = OPS_LOG.lock() {
        if g.len() >= 200 {
            g.remove(0);
        }
        g.push(line.to_string());
    }
}

/// Cac dong nhat ky van hanh gan day (dung cho test).
pub fn ops_log_recent() -> Vec<String> {
    OPS_LOG.lock().map(|g| g.clone()).unwrap_or_default()
}

// ---------- su kien luon bao, tom tat ngay, tin gop ----------

/// Thao tac nhay cam (tat chan V1, thu hoi moi phien, ngat tat ca) luon bao toi moi nguoi nhan, bo qua moi cong chong spam.
/// Nguon la nhat ky kiem toan (con tro `audit_cursor`): mot dong `ok` moi = mot tin; khong gui lai khi khoi dong lai.
fn always_on(c: &Connection, recipients: &[Recipient], now: i64) -> rusqlite::Result<()> {
    let Some(cursor) = state_get(c, "audit_cursor") else {
        init_cursor(c, now);
        return Ok(());
    };
    let rows: Vec<(i64, String, String, Option<String>)> = {
        let mut st = c.prepare("SELECT id, action, actor_role, after_json FROM admin_audit_log WHERE id > ?1 AND result = 'ok' AND action IN ('blocked_v1.disable','session.revoke_all','service.pause') ORDER BY id LIMIT 200")?;
        let v = st.query_map(params![cursor], |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?, x.get(3)?)))?.collect::<Result<_, _>>()?;
        v
    };
    let top: i64 = c.query_row("SELECT COALESCE(MAX(id), ?1) FROM admin_audit_log WHERE id > ?1 AND id <= ?2", params![cursor, rows.last().map(|r| r.0).unwrap_or(i64::MAX)], |x| x.get(0))?;
    for (_, action, role, after) in &rows {
        if action == "service.pause" {
            let hard = after.as_deref().and_then(|a| serde_json::from_str::<Value>(a).ok()).and_then(|v| v.get("level").and_then(Value::as_i64)).is_some_and(|l| l >= 3);
            if !hard {
                continue;
            }
        }
        let payload = json!({"action": action, "role": role});
        for r in recipients {
            enqueue(c, None, r, "always_on", "K", &payload, false, now)?;
        }
    }
    let new_cursor = if rows.is_empty() { c.query_row("SELECT COALESCE(MAX(id), ?1) FROM admin_audit_log", params![cursor], |x| x.get(0))? } else { top };
    if new_cursor != cursor {
        state_set(c, "audit_cursor", new_cursor);
    }
    Ok(())
}

fn daily_digest(c: &Connection, cfg: &Cfg, recipients: &[Recipient], now: i64) -> rusqlite::Result<()> {
    let local = now + cfg.tz_off;
    let day = local.div_euclid(DAY);
    let last = state_get(c, "digest_day").unwrap_or(day);
    if local.rem_euclid(DAY) / 3600 < cfg.digest_hour || day <= last {
        state_set(c, "digest_day", last);
        return Ok(());
    }
    let count = |level: &str| -> rusqlite::Result<i64> { c.query_row("SELECT COUNT(*) FROM alert_event WHERE state = 'open' AND level = ?1", params![level], |x| x.get(0)) };
    let since = now - DAY;
    let one = |sql: &str| -> rusqlite::Result<i64> { c.query_row(sql, params![since], |x| x.get(0)) };
    let payload = json!({
        "open_k": count("K")?, "open_c": count("C")?, "open_t": count("T")?,
        "opened_24h": one("SELECT COUNT(*) FROM alert_event WHERE opened_at > ?1")?,
        "sent_24h": one("SELECT COUNT(*) FROM alert_delivery WHERE status = 'sent' AND kind IN ('alert','resolved') AND created_at > ?1")?,
        "suppressed_24h": one("SELECT COUNT(*) FROM alert_delivery WHERE status = 'suppressed' AND created_at > ?1")?,
    });
    for r in recipients {
        enqueue(c, None, r, "daily_digest", "T", &payload, false, now)?;
    }
    state_set(c, "digest_day", day);
    Ok(())
}

/// Khi het bi chan vi tran tin/gio, gui MOT tin tom tat so tin da bi gop.
fn burst_summaries(c: &Connection, cfg: &Cfg, recipients: &[Recipient], now: i64) -> rusqlite::Result<()> {
    for r in recipients {
        let key = format!("burst:{}", r.id);
        let n = state_get(c, &key).unwrap_or(0);
        if n > 0 && !channel_full(c, cfg, &r.id, now)? {
            enqueue(c, None, r, "burst_summary", "T", &json!({"n": n}), false, now)?;
            state_del(c, &key);
        }
    }
    Ok(())
}

// ---------- don hang doi ----------

fn sweep_outbox(c: &Connection, now: i64, out: &mut TickOut) -> rusqlite::Result<()> {
    type Row = (String, String, String, i64, i64, Option<String>, Option<String>, String, i64, Option<String>, Option<String>, String);
    // Tin Zalo ma Javis khong tra loi het han, hoac da that bai het luot, di tiep sang email du phong neu co.
    let stale: Vec<Row> = {
        let mut st = c.prepare(
            "SELECT o.id, o.kind, o.level, o.is_test, o.attempts, o.detail, o.event_id, o.payload_json, o.fallback_done, r.fallback_channel, r.fallback_address, r.id
             FROM alert_outbox o JOIN alert_recipient r ON r.id = o.recipient_id
             WHERE o.state = 'pending' AND r.channel = 'zalo' AND (
               o.detail IS NOT NULL
               OR (o.attempts = 0 AND o.created_at <= ?1 - ?2)
               OR (o.attempts BETWEEN 1 AND 2 AND o.leased_until + ?2 <= ?1)
               OR (o.attempts >= 3 AND o.leased_until <= ?1))
             ORDER BY o.created_at LIMIT 100",
        )?;
        let v = st
            .query_map(params![now, NO_RESPONSE_SECS], |x| {
                Ok((x.get(0)?, x.get(1)?, x.get(2)?, x.get(3)?, x.get(4)?, x.get(5)?, x.get(6)?, x.get(7)?, x.get(8)?, x.get(9)?, x.get(10)?, x.get(11)?))
            })?
            .collect::<Result<_, _>>()?;
        v
    };
    for (id, kind, level, is_test, attempts, detail, ev, payload, fb_done, fb_ch, fb_addr, _rid) in stale {
        let eff = detail.clone().unwrap_or_else(|| "javis_no_response".into());
        let can_mail = fb_ch.as_deref() == Some("email") && fb_addr.is_some() && fb_done == 0;
        if is_test != 0 && eff == "javis_no_response" {
            out.test_timeouts.push((id.clone(), can_mail));
        }
        if can_mail {
            if out.jobs.len() < EMAIL_JOBS_PER_TICK {
                c.execute("UPDATE alert_outbox SET detail = COALESCE(detail, ?1), fallback_done = 1 WHERE id = ?2", params![eff, id])?;
                let text = render_row(c, &kind, &level, &payload);
                out.jobs.push(EmailJob { id, to: fb_addr.unwrap_or_default(), subject: format!("[RLT] {}", text.chars().take(60).collect::<String>()), text, fallback: true });
            }
        } else {
            finish_failed(c, &id, &kind, ev.as_deref(), "zalo", attempts, now, Some(&eff), &eff, false)?;
        }
    }
    // Nguoi nhan chinh la email: may chu tu gui (toi da 3 luot quet).
    let mail: Vec<(String, String, String, String, String, i64)> = {
        let mut st = c.prepare(
            "SELECT o.id, o.kind, o.level, o.payload_json, r.address, o.attempts FROM alert_outbox o JOIN alert_recipient r ON r.id = o.recipient_id
             WHERE o.state = 'pending' AND r.channel = 'email' AND o.attempts < ?1 AND (o.leased_until IS NULL OR o.leased_until <= ?2) ORDER BY o.created_at LIMIT ?3",
        )?;
        let v = st.query_map(params![MAX_ATTEMPTS, now, EMAIL_JOBS_PER_TICK as i64], |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?, x.get(3)?, x.get(4)?, x.get(5)?)))?.collect::<Result<_, _>>()?;
        v
    };
    for (id, kind, level, payload, addr, _) in mail {
        if out.jobs.len() >= EMAIL_JOBS_PER_TICK {
            break;
        }
        c.execute("UPDATE alert_outbox SET attempts = attempts + 1, leased_until = ?1 WHERE id = ?2", params![now + 30, id])?;
        let text = render_row(c, &kind, &level, &payload);
        out.jobs.push(EmailJob { id, to: addr, subject: format!("[RLT] {}", text.chars().take(60).collect::<String>()), text, fallback: false });
    }
    Ok(())
}

/// Lay toi da `limit` tin Zalo dang cho (chua giu cho, hoac giu cho da het han), giu cho `LEASE_SECS` va tinh them mot lan thu.
pub(super) fn pull(c: &Connection, limit: i64, now: i64) -> rusqlite::Result<Vec<Value>> {
    type PullRow = (String, String, String, String, String, Option<i64>, i64);
    let rows: Vec<PullRow> = {
        let mut st = c.prepare(
            "SELECT o.id, o.kind, o.level, o.payload_json, r.address, r.zalo_thread_type, o.attempts FROM alert_outbox o JOIN alert_recipient r ON r.id = o.recipient_id
             WHERE o.state = 'pending' AND r.channel = 'zalo' AND r.active = 1 AND o.detail IS NULL AND o.attempts < ?1 AND (o.leased_until IS NULL OR o.leased_until <= ?2)
             ORDER BY o.created_at, o.id LIMIT ?3",
        )?;
        let v = st.query_map(params![MAX_ATTEMPTS, now, limit], |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?, x.get(3)?, x.get(4)?, x.get(5)?, x.get(6)?)))?.collect::<Result<_, _>>()?;
        v
    };
    let mut items = vec![];
    for (id, kind, level, payload, thread_id, thread_type, attempts) in rows {
        c.execute("UPDATE alert_outbox SET attempts = attempts + 1, leased_until = ?1 WHERE id = ?2", params![now + LEASE_SECS, id])?;
        items.push(json!({
            "id": id, "kind": kind, "level": level, "channel": "zalo", "thread_id": thread_id, "thread_type": thread_type.unwrap_or(0),
            "text": render_row(c, &kind, &level, &payload), "attempt": attempts + 1, "test": kind == "test",
        }));
    }
    state_set(c, "last_pull", now);
    Ok(items)
}

/// Ket qua cua mot muc trong R88. Tra `true` neu muc duoc chap nhan (doi trang thai), `false` neu bo qua (la, da xong, chua keo).
pub(super) fn ack_one(c: &Connection, id: &str, ok: bool, err: Option<&str>, now: i64) -> rusqlite::Result<bool> {
    type AckRow = (String, Option<String>, i64, Option<String>, Option<String>, i64);
    let row: Option<AckRow> = c
        .query_row(
            "SELECT o.kind, o.event_id, o.attempts, r.fallback_channel, r.fallback_address, o.fallback_done FROM alert_outbox o JOIN alert_recipient r ON r.id = o.recipient_id
             WHERE o.id = ?1 AND o.state = 'pending' AND r.channel = 'zalo' AND o.attempts >= 1 AND o.detail IS NULL",
            params![id],
            |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?, x.get(3)?, x.get(4)?, x.get(5)?)),
        )
        .optional()?;
    let Some((kind, ev, attempts, fb_ch, fb_addr, fb_done)) = row else { return Ok(false) };
    if ok {
        finish_sent(c, id, &kind, ev.as_deref(), "zalo", attempts, now, None)?;
        return Ok(true);
    }
    let code = match err.map(short_code).as_deref() {
        Some("recipient_not_found") => "recipient_not_found",
        _ => "zalo_send_failed",
    };
    let final_fail = code == "recipient_not_found" || attempts >= MAX_ATTEMPTS;
    if !final_fail {
        // Tha cho de lan keo ke tiep lay lai ngay (leased_until la moc cham cuoi).
        c.execute("UPDATE alert_outbox SET leased_until = ?1 WHERE id = ?2", params![now, id])?;
        return Ok(true);
    }
    let can_mail = fb_ch.as_deref() == Some("email") && fb_addr.is_some() && fb_done == 0;
    if can_mail {
        // Giu pending voi ly do; luot quet ke tiep gui email du phong roi chot ket qua.
        c.execute("UPDATE alert_outbox SET detail = ?1, leased_until = ?2 WHERE id = ?3", params![code, now, id])?;
    } else {
        finish_failed(c, id, &kind, ev.as_deref(), "zalo", attempts, now, Some(code), code, false)?;
    }
    Ok(true)
}

// ---------- may khach tham chieu cua Javis (kiem thu) ----------

/// Mot vong cua Javis: keo hang doi (R87), gui qua `zalo`, bao ket qua (R88). Tra `(so tin keo duoc, so tin bao ok)`.
/// Day la tai lieu chay duoc cua giao thuc, KHONG phai ma chay that: phia that nam o Javis.
pub fn javis_cycle(admin: &AdminService, token: &str, zalo: &dyn ZaloAdapter) -> (usize, usize) {
    let mut req = AdminRequest::new("GET", &format!("{API_PREFIX}/alerts/outbox?limit=50"));
    req.bearer = Some(token.to_string());
    let resp = admin.handle(req);
    if resp.status != 200 {
        return (0, 0);
    }
    let v: Value = serde_json::from_str(&resp.body).unwrap_or(Value::Null);
    let items = v.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut results = vec![];
    let mut ok_n = 0;
    for it in &items {
        let (id, tid) = (it["id"].as_str().unwrap_or(""), it["thread_id"].as_str().unwrap_or(""));
        let r = zalo.send(tid, it["thread_type"].as_i64().unwrap_or(0), it["text"].as_str().unwrap_or(""));
        match r {
            Ok(()) => {
                ok_n += 1;
                results.push(json!({"id": id, "ok": true}));
            }
            Err(code) => results.push(json!({"id": id, "ok": false, "error": code})),
        }
    }
    if !results.is_empty() {
        let mut ack = AdminRequest::new("POST", &format!("{API_PREFIX}/alerts/outbox/ack"));
        ack.bearer = Some(token.to_string());
        ack.body = json!({"results": results}).to_string().into_bytes();
        let _ = admin.handle(ack);
    }
    (items.len(), ok_n)
}
