//! Han muc ghi am o may chu (lop 3 cua tinh nang chong quen tat phien, spec US-QT07 den US-QT10).
//!
//! Mot tai khoan bi chan boi han muc NHO NHAT trong ba: goi/dung thu (`trial` hoac `plan`), thang, ngay (UTC).
//! Tai khoan noi bo (che do test, xem `internal.rs`) co the co han muc rieng trong `Config`. Gia tri mac dinh nam trong `Config`; bang `cap_config` doi nong (doc moi yeu cau, nen co hieu luc ngay, <= 60 giay),
//! bang `cap_override` ghi de theo tai khoan. Gia tri hong (am, khong phai so) roi ve MAC DINH, khong bao gio
//! "khong gioi han" (AC-QT07.5, NF-QT9). Moi lan doi deu ghi `cap_audit` (AC-QT10.4).

use crate::config::{parse_cap_ratio, parse_cap_seconds, Config};
use crate::service::{ApiError, ApiResult, Service};
use crate::util::random_hex;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};

pub const DAY: i64 = 86_400;

/// Ngay UTC (so ngay ke tu 1970-01-01) chua `ts`.
pub fn day_of(ts: i64) -> i64 {
    ts.div_euclid(DAY)
}

/// Thoi diem (giay epoch) bat dau ngay UTC ke tiep.
pub fn next_day_start(ts: i64) -> i64 {
    (day_of(ts) + 1) * DAY
}

/// So ngay ke tu 1970-01-01 cua ngay `y-m-d` (lich Gregorian, thuat toan "days_from_civil").
pub(crate) fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// (nam, thang) cua mot so ngay ke tu 1970-01-01.
fn year_month_from_days(z: i64) -> (i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m)
}

/// (ngay dau thang, ngay dau thang sau) theo UTC, dung so ngay ke tu 1970-01-01.
pub fn month_bounds_days(ts: i64) -> (i64, i64) {
    let (y, m) = year_month_from_days(day_of(ts));
    let start = days_from_civil(y, m, 1);
    let next = if m == 12 { days_from_civil(y + 1, 1, 1) } else { days_from_civil(y, m + 1, 1) };
    (start, next)
}

/// Thoi diem (giay epoch) bat dau thang UTC ke tiep.
pub fn next_month_start(ts: i64) -> i64 {
    month_bounds_days(ts).1 * DAY
}

/// Gio dung thu cap cho tai khoan MOI: gia tri dashboard dat o R42 (`cap_config.h_trial_seconds`, ghi cung giao dich voi
/// `quota_default`), roi ve `Config::trial_seconds`. Gia tri khong hop le (khong phai so nguyen >= 0) bi bo qua.
/// Chi ap cho tai khoan tao sau thoi diem doi (AC-B04.5); tai khoan co san khong bi doi hoi to.
pub(crate) fn trial_seconds_default(conn: &Connection, cfg: &Config) -> i64 {
    config_value(conn, "h_trial_seconds").and_then(|v| v.trim().parse::<i64>().ok()).filter(|v| *v >= 0).unwrap_or(cfg.trial_seconds)
}

/// Han muc hieu luc cua mot tai khoan.
#[derive(Debug, Clone, Copy)]
pub struct Caps {
    pub day: i64,
    pub month: i64,
    pub ratio: f64,
}

fn config_value(conn: &Connection, key: &str) -> Option<String> {
    conn.query_row("SELECT value FROM cap_config WHERE key = ?1", params![key], |r| r.get(0)).optional().ok().flatten()
}

/// Han muc hieu luc: ghi de theo tai khoan, roi bang cau hinh nong, roi mac dinh trong `Config`.
/// Gia tri khong hop le o tung tang bi bo qua va roi xuong tang duoi (cuoi cung la mac dinh).
pub(crate) fn caps_for(conn: &Connection, cfg: &Config, account_id: &str, now: i64) -> Caps {
    // Tang tren cung: ghi de cua dashboard (`quota_override`), con han. Hang tu nhien NULL roi xuong tang duoi.
    let dash: (Option<i64>, Option<i64>) = conn
        .query_row(
            "SELECT cap_day_seconds, cap_month_seconds FROM quota_override WHERE account_id = ?1 AND (expires_at IS NULL OR expires_at > ?2)",
            params![account_id, now],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .ok()
        .flatten()
        .unwrap_or((None, None));
    let ov: (Option<i64>, Option<i64>) = conn
        .query_row("SELECT cap_day_seconds, cap_month_seconds FROM cap_override WHERE account_id = ?1", params![account_id], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()
        .ok()
        .flatten()
        .unwrap_or((None, None));
    let ov = (dash.0.or(ov.0), dash.1.or(ov.1));
    // han muc rieng cho tai khoan noi bo: chi doc file danh sach khi co cau hinh va tai khoan co the thuoc che do noi bo
    let (int_day, int_month) = if (cfg.internal_cap_day_seconds.is_some() || cfg.internal_cap_month_seconds.is_some()) && crate::internal::account_is_internal(conn, cfg, account_id) {
        (cfg.internal_cap_day_seconds, cfg.internal_cap_month_seconds)
    } else {
        (None, None)
    };
    let day = ov.0.filter(|v| *v >= 0).or(int_day).or_else(|| config_value(conn, "cap_day_seconds").and_then(|v| parse_cap_seconds(&v))).unwrap_or(cfg.cap_day_seconds);
    let month = ov.1.filter(|v| *v >= 0).or(int_month).or_else(|| config_value(conn, "cap_month_seconds").and_then(|v| parse_cap_seconds(&v))).unwrap_or(cfg.cap_month_seconds);
    let ratio = config_value(conn, "cap_warn_ratio").and_then(|v| parse_cap_ratio(&v)).unwrap_or(cfg.cap_warn_ratio);
    Caps { day, month, ratio }
}

/// Mot han muc: `kind` la `trial`, `plan`, `month` hoac `day`.
#[derive(Debug, Clone, Copy)]
pub struct Limit {
    pub kind: &'static str,
    pub total: i64,
    pub used: i64,
    /// Thoi diem dat lai (giay epoch, UTC) cua han muc ngay/thang; `None` voi goi/dung thu.
    pub resets_at: Option<i64>,
}

impl Limit {
    pub fn remaining(&self) -> i64 {
        self.total - self.used
    }
}

/// Ba han muc cua mot tai khoan o mot thoi diem. Thu tu trong `items`: goi/dung thu, thang, ngay. Khi bang nhau thi
/// han muc dung truoc thang (thang va goi cho lau hon ngay nen la ly do huu ich hon de bao cho nguoi dung).
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub items: [Limit; 3],
    pub ratio: f64,
}

impl Limits {
    pub fn binding(&self) -> &Limit {
        let mut best = &self.items[0];
        for l in &self.items[1..] {
            if l.remaining() < best.remaining() {
                best = l;
            }
        }
        best
    }

    /// `remaining = min(goi con lai, cap_day - used_day, cap_month - used_month)` (AC-QT07.2).
    pub fn remaining(&self) -> i64 {
        self.binding().remaining()
    }
}

/// Tinh ba han muc. `own` = (phan giu cho, so giay da ghi so) cua lease dang chay cua chinh tai khoan, neu co:
/// phan giu cho cua no khong tinh la "dang chiem" ma thay bang so giay da dung that.
pub(crate) fn limits(conn: &Connection, cfg: &Config, account_id: &str, now: i64, own: Option<(i64, i64)>) -> rusqlite::Result<Limits> {
    let (total, used, reserved): (i64, i64, i64) = conn.query_row(
        "SELECT total_seconds, used_seconds, reserved_seconds FROM quota_cycle WHERE account_id = ?1 ORDER BY cycle_start DESC LIMIT 1",
        params![account_id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    let plan: String = conn.query_row("SELECT plan FROM account WHERE id = ?1", params![account_id], |r| r.get(0))?;
    let (own_reserved, own_used) = own.unwrap_or((0, 0));
    let plan_used = used + (reserved - own_reserved).max(0) + own_used;
    let caps = caps_for(conn, cfg, account_id, now);
    let day = day_of(now);
    let used_day: i64 = conn
        .query_row("SELECT seconds FROM usage_day WHERE account_id = ?1 AND day = ?2", params![account_id, day], |r| r.get(0))
        .optional()?
        .unwrap_or(0);
    let (m0, m1) = month_bounds_days(now);
    let used_month: i64 =
        conn.query_row("SELECT COALESCE(SUM(seconds), 0) FROM usage_day WHERE account_id = ?1 AND day >= ?2 AND day < ?3", params![account_id, m0, m1], |r| r.get(0))?;
    Ok(Limits {
        items: [
            Limit { kind: if plan == "trial" { "trial" } else { "plan" }, total, used: plan_used, resets_at: None },
            Limit { kind: "month", total: caps.month, used: used_month, resets_at: Some(m1 * DAY) },
            Limit { kind: "day", total: caps.day, used: used_day, resets_at: Some(next_day_start(now)) },
        ],
        ratio: caps.ratio,
    })
}

/// Loi 402 cho han muc dang chan: `quota_exhausted` (goi hoac dung thu), `cap_day` hoac `cap_month` kem `resets_at` (AC-QT07.3).
pub(crate) fn cap_error(l: &Limit) -> ApiError {
    let extra = json!({"remaining_seconds": 0, "cap_type": l.kind, "cap_total_seconds": l.total, "resets_at": l.resets_at});
    match l.kind {
        "day" => ApiError::new(402, "cap_day", "da cham han muc ngay").with(extra),
        "month" => ApiError::new(402, "cap_month", "da cham han muc thang").with(extra),
        _ => ApiError::new(402, "quota_exhausted", "het han muc").with(extra),
    }
}

/// Ghi nhan tai khoan cham tran ngay/thang vao ngay `now` (cho bao cao hang ngay). Goi/dung thu khong tinh.
pub(crate) fn record_hit(conn: &Connection, account_id: &str, kind: &str, now: i64) -> rusqlite::Result<()> {
    if kind == "day" || kind == "month" {
        conn.execute("INSERT OR IGNORE INTO cap_hit (account_id, day, kind, at) VALUES (?1,?2,?3,?4)", params![account_id, day_of(now), kind, now])?;
    }
    Ok(())
}

/// Truong tong hop them vao phan hoi (AC-QT08.4). Khong chua noi dung hop, chi so tong.
pub(crate) fn status_fields(lim: &Limits) -> Value {
    let b = lim.binding();
    let rem = b.remaining();
    let warn = b.total > 0 && (b.used as f64) >= lim.ratio * (b.total as f64) && rem > 0;
    json!({
        "remaining_seconds": rem.max(0),
        "cap_type": b.kind,
        "cap_total_seconds": b.total,
        "cap_warn": warn,
        "cap_warn5": rem > 0 && rem <= 300,
        "cap_reached": rem <= 0,
        "cap_warn_ratio": lim.ratio,
        "resets_at": b.resets_at,
    })
}

fn effective_text(conn: &Connection, cfg: &Config, key: &str) -> String {
    let c = caps_for(conn, cfg, "", 0);
    match key {
        "cap_day_seconds" => c.day.to_string(),
        "cap_month_seconds" => c.month.to_string(),
        _ => c.ratio.to_string(),
    }
}

const GLOBAL_KEYS: [&str; 3] = ["cap_day_seconds", "cap_month_seconds", "cap_warn_ratio"];

fn actor_ok(actor: &str) -> ApiResult<()> {
    if actor.trim().is_empty() || actor.len() > 64 {
        return Err(ApiError::new(400, "bad_request", "can ghi ro nguoi doi (toi da 64 ky tu)"));
    }
    Ok(())
}

impl Service {
    /// Doi han muc chung (thao tac van hanh, KHONG co duong HTTP). Gia tri sai bi tu choi o day; neu van vao CSDL bang
    /// cach khac thi luc doc se roi ve mac dinh. Co hieu luc ngay cho moi tai khoan (AC-QT10.5).
    pub fn admin_set_cap_config(&self, actor: &str, key: &str, raw: &str) -> ApiResult<()> {
        actor_ok(actor)?;
        if !GLOBAL_KEYS.contains(&key) {
            return Err(ApiError::new(400, "bad_request", "khoa cau hinh han muc khong biet"));
        }
        let ok = if key == "cap_warn_ratio" { parse_cap_ratio(raw).is_some() } else { parse_cap_seconds(raw).is_some() };
        if !ok {
            return Err(ApiError::new(400, "invalid_cap", "gia tri han muc khong hop le"));
        }
        let now = self.clock.now();
        let mut g = self.db.lock().unwrap();
        let tx = g.transaction()?;
        let old = effective_text(&tx, &self.cfg, key);
        tx.execute(
            "INSERT INTO cap_config (key, value, updated_at) VALUES (?1,?2,?3) ON CONFLICT(key) DO UPDATE SET value = ?2, updated_at = ?3",
            params![key, raw.trim(), now],
        )?;
        let new = effective_text(&tx, &self.cfg, key);
        tx.execute(
            "INSERT INTO cap_audit (id, at, actor, scope, key, old_value, new_value) VALUES (?1,?2,?3,'global',?4,?5,?6)",
            params![random_hex::<8>(), now, actor.trim(), key, old, new],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Xoa mot gia tri cau hinh chung: quay ve mac dinh trong `Config`.
    pub fn admin_clear_cap_config(&self, actor: &str, key: &str) -> ApiResult<()> {
        actor_ok(actor)?;
        if !GLOBAL_KEYS.contains(&key) {
            return Err(ApiError::new(400, "bad_request", "khoa cau hinh han muc khong biet"));
        }
        let now = self.clock.now();
        let mut g = self.db.lock().unwrap();
        let tx = g.transaction()?;
        let old = effective_text(&tx, &self.cfg, key);
        tx.execute("DELETE FROM cap_config WHERE key = ?1", params![key])?;
        let new = effective_text(&tx, &self.cfg, key);
        tx.execute(
            "INSERT INTO cap_audit (id, at, actor, scope, key, old_value, new_value) VALUES (?1,?2,?3,'global',?4,?5,?6)",
            params![random_hex::<8>(), now, actor.trim(), key, old, new],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Ghi de han muc ngay/thang cho mot tai khoan (AC-QT10.3). `None` o mot truong = bo ghi de truong do.
    pub fn admin_set_account_cap(&self, actor: &str, account_id: &str, day: Option<i64>, month: Option<i64>) -> ApiResult<()> {
        actor_ok(actor)?;
        if day.is_some_and(|v| v < 0) || month.is_some_and(|v| v < 0) {
            return Err(ApiError::new(400, "invalid_cap", "gia tri han muc khong hop le"));
        }
        let now = self.clock.now();
        let mut g = self.db.lock().unwrap();
        let tx = g.transaction()?;
        let opaque: String = tx
            .query_row("SELECT opaque_ref FROM account WHERE id = ?1", params![account_id], |r| r.get(0))
            .optional()?
            .ok_or_else(|| ApiError::new(404, "not_found", "khong co tai khoan"))?;
        let old = caps_for(&tx, &self.cfg, account_id, now);
        if day.is_none() && month.is_none() {
            tx.execute("DELETE FROM cap_override WHERE account_id = ?1", params![account_id])?;
        } else {
            tx.execute(
                "INSERT INTO cap_override (account_id, cap_day_seconds, cap_month_seconds, updated_at) VALUES (?1,?2,?3,?4)
                 ON CONFLICT(account_id) DO UPDATE SET cap_day_seconds = ?2, cap_month_seconds = ?3, updated_at = ?4",
                params![account_id, day, month, now],
            )?;
        }
        let new = caps_for(&tx, &self.cfg, account_id, now);
        for (key, o, n) in [("cap_day_seconds", old.day, new.day), ("cap_month_seconds", old.month, new.month)] {
            if o != n {
                tx.execute(
                    "INSERT INTO cap_audit (id, at, actor, scope, key, old_value, new_value) VALUES (?1,?2,?3,?4,?5,?6,?7)",
                    params![random_hex::<8>(), now, actor.trim(), opaque, key, o.to_string(), n.to_string()],
                )?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Phan bao cao hang ngay them vao AC-B04.6 (AC-QT07.6): so tai khoan cham tran ngay, cham tran thang, tong giay vuot.
    /// `day` la so ngay UTC (`caps::day_of(ts)`).
    pub fn cap_report(&self, day: i64) -> Value {
        self.with_db(|c| {
            let hits = |kind: &str| -> i64 {
                c.query_row("SELECT COUNT(DISTINCT account_id) FROM cap_hit WHERE day = ?1 AND kind = ?2", params![day, kind], |r| r.get(0)).unwrap_or(0)
            };
            let over: i64 = c.query_row("SELECT COALESCE(SUM(over_seconds), 0) FROM usage_day WHERE day = ?1", params![day], |r| r.get(0)).unwrap_or(0);
            json!({"day": day, "accounts_hit_day_cap": hits("day"), "accounts_hit_month_cap": hits("month"), "over_quota_seconds": over})
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn month_bounds_handle_year_end_and_leap_february() {
        // 2026-12-31 12:00 UTC
        let ts = days_from_civil(2026, 12, 31) * DAY + 43_200;
        assert_eq!(month_bounds_days(ts), (days_from_civil(2026, 12, 1), days_from_civil(2027, 1, 1)));
        // 2028-02-29 (nam nhuan)
        let ts = days_from_civil(2028, 2, 29) * DAY;
        assert_eq!(month_bounds_days(ts), (days_from_civil(2028, 2, 1), days_from_civil(2028, 3, 1)));
        assert_eq!(days_from_civil(2028, 3, 1) - days_from_civil(2028, 2, 1), 29);
        assert_eq!(days_from_civil(2027, 3, 1) - days_from_civil(2027, 2, 1), 28);
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(year_month_from_days(0), (1970, 1));
    }

    #[test]
    fn day_helpers_use_utc_midnight() {
        assert_eq!(day_of(0), 0);
        assert_eq!(day_of(86_399), 0);
        assert_eq!(day_of(86_400), 1);
        assert_eq!(next_day_start(86_399), 86_400);
        assert_eq!(next_day_start(86_400), 172_800);
    }
}
