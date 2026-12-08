//! M6: chinh sach phien ban app, co tinh nang, han muc mac dinh, cong/tru gio, ghi nhan xoay khoa (R19, R42, R91, R93, R96).
//!
//! Quy tac (ADR-27 muc 14, 24, 25; spec US-AD14, US-AD18, US-AD19, US-AD13.6):
//! - Moi thay doi di qua `with_audit` (doi du lieu va dong audit cung mot giao dich), nhu cac route ghi cua M3.
//! - Khoa lac quan `expected_version`: `UPDATE ... WHERE version = ?` 0 dong thi `409 version_conflict`, khong ghi de.
//! - Phien ban so sanh bang KHOA SO (major*1.000.000 + minor*1.000 + patch), khong so sanh chuoi.
//! - Danh muc tinh nang nam trong ma (`read::FEATURES`); khoa ngoai danh muc, ke ca 4 khoa cot loi, la `not_found`.

use super::audit::{with_audit, AuditAction, AuditDraft};
use super::perms::Role;
use super::read::{num_from_text, FEATURES};
use super::server::{AdminRequest, AdminResponse};
use super::write::{
    account_id, body, int_required, invalid, ok_json, param, parse_day, principal, quota_default_row, reason, require_phrase, text, ADMIN_QUOTA_MULTIPLIER, REASON_MIN,
    TECH_DAY_MAX, TECH_MONTH_MAX,
};
use super::{iso_utc, AdminService};
use crate::caps::{month_bounds_days, DAY};
use crate::config::parse_cap_ratio;
use crate::service::{ApiError, ApiResult};
use crate::util::random_hex;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Map, Value};

/// Cum tu go de xac nhan (khop `admin-ui`).
pub const PHRASE_RAISE_REQUIRED: &str = "NÂNG BẢN TỐI THIỂU";
pub const PHRASE_LEASE_ISSUE_OFF: &str = "TẮT CẤP LEASE";

/// Khoa tinh nang phia may chu: tat la chan cap lease moi. Tat di la thao tac MUC NGUY HIEM (ADR-27 V15).
pub const FEATURE_LEASE_ISSUE: &str = "lease_issue";

const NOTE_MAX: usize = 500;
const URL_MAX: usize = 500;
const DELTA_MAX: i64 = TECH_MONTH_MAX;
const ADJUST_REASON_MIN: usize = 10;
const SECRETS: [&str; 4] = ["pepper", "google_client_secret", "drive_client_secret", "soniox_key"];
const FEATURE_DELAY_SERVER: &str = "co hieu luc trong 60 giay";
const FEATURE_DELAY_APP: &str = "co hieu luc khi app lay cau hinh lan toi (khi mo app va dinh ky toi da 15 phut)";

pub fn conflict(current: i64) -> ApiError {
    ApiError::new(409, "version_conflict", "cau hinh da bi nguoi khac doi, tai lai roi thu lai").with(json!({"current_version": current}))
}

// ---------- phien ban x.y.z ----------

/// `x.y.z` (moi phan la so thap phan khong dau, < 1000) -> khoa so. Sai dinh dang -> `None`.
pub fn version_key(s: &str) -> Option<i64> {
    let parts: Vec<&str> = s.trim().split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    let mut key = 0i64;
    for p in parts {
        if p.is_empty() || p.len() > 3 || !p.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        key = key * 1000 + p.parse::<i64>().ok()?;
    }
    Some(key)
}

fn platform_ok(p: &str) -> ApiResult<()> {
    if p == "windows" || p == "macos" {
        Ok(())
    } else {
        Err(super::write::not_found())
    }
}

fn version_field(m: &Map<String, Value>, key: &str) -> ApiResult<(String, i64)> {
    let s = text(m, key, 20)?.ok_or_else(|| invalid(key, "bat buoc, dang x.y.z"))?;
    let k = version_key(&s).ok_or_else(|| invalid(key, "phai la x.y.z, moi phan la so nguyen 0..999"))?;
    Ok((s, k))
}

struct Policy {
    latest: String,
    recommended: String,
    required: String,
    required_key: i64,
    url: Option<String>,
    note: Option<String>,
    version: i64,
}

fn policy_row(c: &Connection, platform: &str) -> ApiResult<Option<Policy>> {
    Ok(c.query_row(
        "SELECT latest_version, recommended_min_version, required_min_version, required_min_key, download_url, note, version FROM app_version_policy WHERE platform = ?1",
        params![platform],
        |r| Ok(Policy { latest: r.get(0)?, recommended: r.get(1)?, required: r.get(2)?, required_key: r.get(3)?, url: r.get(4)?, note: r.get(5)?, version: r.get(6)? }),
    )
    .optional()?)
}

fn policy_json(p: &Option<Policy>) -> Value {
    match p {
        None => Value::Null,
        Some(p) => json!({
            "latest_version": p.latest, "recommended_min_version": p.recommended, "required_min_version": p.required,
            "download_url": p.url, "note": p.note, "version": p.version,
        }),
    }
}

/// So thiet bi (thay trong 30 ngay) dang o duoi `key`; `None` khi chua thiet bi nao bao phien ban.
fn devices_below(c: &Connection, platform: &str, key: i64, now: i64) -> ApiResult<Option<i64>> {
    let seen: i64 = c.query_row("SELECT COUNT(*) FROM device_app_version WHERE platform = ?1 AND last_seen_at >= ?2", params![platform, now - 30 * DAY], |r| r.get(0))?;
    if seen == 0 {
        return Ok(None);
    }
    Ok(Some(c.query_row(
        "SELECT COUNT(*) FROM device_app_version WHERE platform = ?1 AND last_seen_at >= ?2 AND version_key < ?3",
        params![platform, now - 30 * DAY, key],
        |r| r.get(0),
    )?))
}

/// R93: dat chinh sach phien ban cho mot nen tang. Chi owner (quyen `appver.write`, kiem o `dispatch`).
pub fn app_version_put(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let platform = param(req, "platform")?;
    platform_ok(&platform)?;
    let m = body(req)?;
    let (latest, latest_k) = version_field(&m, "latest_version")?;
    let (recommended, recommended_k) = version_field(&m, "recommended_min_version")?;
    let (required, required_k) = version_field(&m, "required_min_version")?;
    if required_k > recommended_k {
        return Err(invalid("required_min_version", "phai <= recommended_min_version"));
    }
    if recommended_k > latest_k {
        return Err(invalid("recommended_min_version", "phai <= latest_version"));
    }
    let url = text(&m, "download_url", URL_MAX)?;
    if let Some(u) = &url {
        if !u.starts_with("https://") || u.len() <= "https://".len() || u.chars().any(|c| c.is_whitespace() || c.is_control()) {
            return Err(invalid("download_url", "phai la lien ket https://"));
        }
    }
    let note = text(&m, "note", NOTE_MAX)?;
    let expected = int_required(&m, "expected_version")?;
    let why = reason(&m, REASON_MIN)?;
    let now = a.svc.clock.now();
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::AppVersionUpdate, |tx| {
        let before = policy_row(tx, &platform)?;
        let cur_version = before.as_ref().map(|b| b.version).unwrap_or(0);
        if cur_version != expected {
            return Err(conflict(cur_version));
        }
        // Nang `required_min` (them thiet bi bi chan) phai go cum tu xac nhan; ban dau chua co chinh sach thi 0.0.0 la nen.
        let old_required_k = before.as_ref().map(|b| b.required_key).unwrap_or(0);
        if required_k > old_required_k {
            require_phrase(&m, PHRASE_RAISE_REQUIRED)?;
        }
        let blocked = devices_below(tx, &platform, required_k, now)?;
        let n = if before.is_some() {
            tx.execute(
                "UPDATE app_version_policy SET latest_version = ?1, recommended_min_version = ?2, required_min_version = ?3, latest_key = ?4, recommended_min_key = ?5,
                   required_min_key = ?6, download_url = ?7, note = ?8, version = version + 1, updated_at = ?9, updated_by = ?10 WHERE platform = ?11 AND version = ?12",
                params![latest, recommended, required, latest_k, recommended_k, required_k, url, note, now, p.admin_id, platform, expected],
            )?
        } else {
            tx.execute(
                "INSERT INTO app_version_policy (platform, latest_version, recommended_min_version, required_min_version, latest_key, recommended_min_key, required_min_key,
                   download_url, note, version, updated_at, updated_by) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,1,?10,?11)",
                params![platform, latest, recommended, required, latest_k, recommended_k, required_k, url, note, now, p.admin_id],
            )?
        };
        if n == 0 {
            return Err(conflict(cur_version));
        }
        let after = policy_row(tx, &platform)?;
        let draft = AuditDraft::ok()
            .target("app_version", &platform)
            .reason(&why)
            .change(policy_json(&before), policy_json(&after))
            .detail(json!({"platform": platform, "devices_blocked_estimate": blocked}));
        Ok((json!({"platform": platform, "item": policy_json(&after), "version": expected + 1, "devices_blocked_estimate": blocked}), draft))
    })?;
    ok_json(out)
}

// ---------- R91 co tinh nang ----------

/// R91: bat/tat mot tinh nang trong danh muc. Owner va admin (ma tran dong 20); tat `lease_issue` la muc nguy hiem.
pub fn feature_set(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let key = param(req, "key")?;
    let Some((_, _, default, on_error, scope)) = FEATURES.iter().find(|f| f.0 == key).copied() else {
        return Err(super::write::not_found());
    };
    let m = body(req)?;
    let enabled = match m.get("enabled") {
        Some(Value::Bool(b)) => *b,
        _ => return Err(invalid("enabled", "bat buoc, true hoac false")),
    };
    let why = reason(&m, REASON_MIN)?;
    let danger = key == FEATURE_LEASE_ISSUE && !enabled;
    let now = a.svc.clock.now();
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::FeatureSet, |tx| {
        let before: Option<bool> = tx.query_row("SELECT enabled FROM feature_flag WHERE feature_key = ?1", params![key], |r| r.get::<_, i64>(0)).optional()?.map(|v| v != 0);
        if danger {
            require_phrase(&m, PHRASE_LEASE_ISSUE_OFF)?;
        }
        let was = before.unwrap_or(default);
        tx.execute(
            "INSERT INTO feature_flag (feature_key, enabled, reason, updated_at, updated_by) VALUES (?1,?2,?3,?4,?5)
             ON CONFLICT(feature_key) DO UPDATE SET enabled = excluded.enabled, reason = excluded.reason, updated_at = excluded.updated_at, updated_by = excluded.updated_by",
            params![key, enabled as i64, why, now, p.admin_id],
        )?;
        let draft = AuditDraft::ok()
            .target("feature", &key)
            .reason(&why)
            .change(json!({"enabled": was}), json!({"enabled": enabled}))
            .detail(json!({"feature": key, "feature_key": key, "scope": scope, "danger": danger, "set_by_role": if p.role == Role::Owner { "owner" } else { "admin" }}));
        Ok((
            json!({
                "key": key, "enabled": enabled, "on_error_default": on_error, "scope": scope, "danger": danger,
                "effective_delay_note": if scope == "server" { FEATURE_DELAY_SERVER } else { FEATURE_DELAY_APP },
            }),
            draft,
        ))
    })?;
    ok_json(out)
}

// ---------- R42 han muc mac dinh ----------

/// R42: doi han muc mac dinh. Ngoai bang `quota_default` con ghi sang `cap_config` (nguon `caps_for` doc o moi yeu cau) nen co hieu luc ngay.
pub fn quota_defaults_put(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    let day = int_required(&m, "cap_day_seconds")?;
    let month = int_required(&m, "cap_month_seconds")?;
    let trial = int_required(&m, "trial_seconds")?;
    if !(1..=TECH_DAY_MAX).contains(&day) {
        return Err(invalid("cap_day_seconds", "so nguyen tu 1 den 86400"));
    }
    if !(day..=TECH_MONTH_MAX).contains(&month) {
        return Err(invalid("cap_month_seconds", "phai >= cap_day_seconds va <= 2678400"));
    }
    if trial < 0 {
        return Err(invalid("trial_seconds", "khong duoc am"));
    }
    // Ty le giu dang chu so: dung chung `parse_cap_ratio` voi `caps_for`; CSDL tu ep kieu so (CAST) nen khong can doi kieu o day.
    let ratio = match m.get("cap_warn_ratio") {
        // `parse_cap_ratio` nhan ca 1.0; ADR yeu cau (0, 1) nen chi nhan dang `0.xxx`.
        Some(Value::Number(n)) if n.to_string().starts_with("0.") && parse_cap_ratio(&n.to_string()).is_some() => n.to_string(),
        _ => return Err(invalid("cap_warn_ratio", "bat buoc, so trong (0, 1)")),
    };
    // He so 2 cua admin la hang so cua trigger CSDL (Q-AD3 = B): chi nhan thieu, null hoac dung 2.
    match m.get("admin_quota_multiplier") {
        None | Some(Value::Null) => {}
        Some(v) if v.as_i64() == Some(ADMIN_QUOTA_MULTIPLIER) => {}
        Some(_) => return Err(invalid("admin_quota_multiplier", "hien chi ho tro 2 (Q-AD3 = B)")),
    }
    let expected = int_required(&m, "expected_version")?;
    let why = reason(&m, REASON_MIN)?;
    let now = a.svc.clock.now();
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::QuotaDefaultUpdate, |tx| {
        let old = quota_default_row(tx)?;
        let old_ratio: String = tx.query_row("SELECT CAST(cap_warn_ratio AS TEXT) FROM quota_default WHERE id = 1", [], |r| r.get(0))?;
        if old.version != expected {
            return Err(conflict(old.version));
        }
        let n = tx.execute(
            "UPDATE quota_default SET cap_day_seconds = ?1, cap_month_seconds = ?2, cap_warn_ratio = CAST(?3 AS REAL), h_trial_seconds = ?4, version = version + 1, updated_at = ?5, updated_by = ?6
             WHERE id = 1 AND version = ?7",
            params![day, month, ratio, trial, now, p.admin_id, expected],
        )?;
        if n == 0 {
            return Err(conflict(old.version));
        }
        for (k, v) in [("cap_day_seconds", day.to_string()), ("cap_month_seconds", month.to_string()), ("cap_warn_ratio", ratio.clone()), ("h_trial_seconds", trial.to_string())] {
            tx.execute(
                "INSERT INTO cap_config (key, value, updated_at) VALUES (?1,?2,?3) ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
                params![k, v, now],
            )?;
        }
        let draft = AuditDraft::ok().target("config", "quota_defaults").reason(&why).change(
            json!({"cap_day_seconds": old.day, "cap_month_seconds": old.month, "cap_warn_ratio": num_from_text(&old_ratio), "trial_seconds": old.trial, "version": old.version}),
            json!({"cap_day_seconds": day, "cap_month_seconds": month, "cap_warn_ratio": num_from_text(&ratio), "trial_seconds": trial, "version": expected + 1}),
        );
        Ok((
            json!({"cap_day_seconds": day, "cap_month_seconds": month, "cap_warn_ratio": num_from_text(&ratio), "trial_seconds": trial, "admin_quota_multiplier": ADMIN_QUOTA_MULTIPLIER, "version": expected + 1}),
            draft,
        ))
    })?;
    ok_json(out)
}

// ---------- R19 cong/tru gio ----------

/// R19: dieu chinh tay so gio goi cua mot tai khoan (khong phai thanh toan hay hoan tien). Luon mang `account_id`.
pub fn usage_adjust(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    let delta = int_required(&m, "delta_seconds")?;
    if delta == 0 || delta.abs() > DELTA_MAX {
        return Err(invalid("delta_seconds", "khac 0 va khong qua 2678400 giay"));
    }
    let why = reason(&m, ADJUST_REASON_MIN)?;
    let aref = param(req, "account_ref")?;
    let now = a.svc.clock.now();
    let is_admin = p.role == Role::Admin;
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::QuotaAdjust, |tx| {
        let (id, status) = account_id(tx, &aref)?;
        if status == "deleted" {
            return Err(ApiError::new(409, "account_deleted", "tai khoan da xoa"));
        }
        // Admin chi duoc cong them toi da gap doi han muc thang mac dinh trong mot thang UTC (cung nguyen tac Q-AD3 = B); tru khong gioi han.
        if is_admin && delta > 0 {
            let def = quota_default_row(tx)?;
            let limit = def.month * ADMIN_QUOTA_MULTIPLIER;
            let (m0, m1) = month_bounds_days(now);
            let added: i64 = tx.query_row(
                "SELECT COALESCE(SUM(delta_seconds), 0) FROM usage_adjustment WHERE source = 'manual' AND account_id = ?1 AND delta_seconds > 0 AND created_at >= ?2 AND created_at < ?3",
                params![id, m0 * DAY, m1 * DAY],
                |r| r.get(0),
            )?;
            if added + delta > limit {
                return Err(ApiError::new(403, "quota_above_admin_limit", "admin chi duoc cong them toi da gap doi han muc thang mac dinh moi thang")
                    .with(json!({"field": "delta_seconds", "limit": limit, "requested": added + delta})));
            }
        }
        let cycle: Option<(i64, i64)> = tx
            .query_row("SELECT cycle_start, total_seconds FROM quota_cycle WHERE account_id = ?1 ORDER BY cycle_start DESC LIMIT 1", params![id], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()?;
        let Some((cycle_start, total)) = cycle else {
            return Err(ApiError::new(409, "no_quota_cycle", "tai khoan chua co ky han muc de dieu chinh"));
        };
        let new_total = (total + delta).max(0);
        let adj_id = random_hex::<12>();
        // `lease_id` la cot NOT NULL cua so cai cu: dieu chinh tay khong gan lease nen dung gia tri gia `manual:<id>`.
        // `account_id` bat buoc (trigger `usage_adjustment_manual_needs_account` chan neu thieu).
        tx.execute(
            "INSERT INTO usage_adjustment (id, lease_id, delta_seconds, source, created_at, account_id) VALUES (?1, 'manual:' || ?1, ?2, 'manual', ?3, ?4)",
            params![adj_id, delta, now, id],
        )?;
        tx.execute("INSERT INTO quota_adjustment_note (adjustment_id, actor_id, reason) VALUES (?1,?2,?3)", params![adj_id, p.admin_id, why])?;
        tx.execute("UPDATE quota_cycle SET total_seconds = ?1 WHERE account_id = ?2 AND cycle_start = ?3", params![new_total, id, cycle_start])?;
        let draft = AuditDraft::ok()
            .target("account", &aref)
            .reason(&why)
            .change(json!({"total_seconds": total}), json!({"total_seconds": new_total}))
            .detail(json!({"adjustment_id": adj_id, "delta_seconds": delta}));
        Ok((json!({"adjustment_id": adj_id, "delta_seconds": delta, "new_total_seconds": new_total}), draft))
    })?;
    ok_json(out)
}

// ---------- R96 ghi nhan xoay khoa ----------

/// R96: owner ghi nhan "da xoay khoa X ngay Y". Dashboard KHONG xoay khoa; chi ghi ngay.
pub fn secret_rotation_noted(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let name = param(req, "name")?;
    if !SECRETS.contains(&name.as_str()) {
        return Err(super::write::not_found());
    }
    let m = body(req)?;
    let on_text = text(&m, "rotated_on", 20)?.ok_or_else(|| invalid("rotated_on", "bat buoc, dang YYYY-MM-DD"))?;
    let rotated_on = parse_day(&on_text).ok_or_else(|| invalid("rotated_on", "dinh dang YYYY-MM-DD"))?;
    let now = a.svc.clock.now();
    if rotated_on > now {
        return Err(invalid("rotated_on", "khong duoc o tuong lai"));
    }
    let note = text(&m, "note", 200)?;
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::SecretRotationNoted, |tx| {
        let before: Option<i64> = tx.query_row("SELECT MAX(rotated_on) FROM secret_rotation_note WHERE secret_name = ?1", params![name], |r| r.get(0))?;
        tx.execute(
            "INSERT INTO secret_rotation_note (id, secret_name, rotated_on, noted_by, noted_at) VALUES (?1,?2,?3,?4,?5)",
            params![random_hex::<12>(), name, rotated_on, p.admin_id, now],
        )?;
        let last = before.map_or(rotated_on, |b| b.max(rotated_on));
        let mut draft = AuditDraft::ok()
            .target("secret", &name)
            .change(json!({"last_rotated_on": before.map(iso_utc)}), json!({"last_rotated_on": iso_utc(last)}));
        if let Some(n) = &note {
            draft = draft.detail(json!({"note": n}));
        }
        Ok((json!({"name": name, "last_rotated_on": iso_utc(last)}), draft))
    })?;
    ok_json(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn khoa_phien_ban_so_khong_so_chuoi() {
        assert_eq!(version_key("1.2.3"), Some(1_002_003));
        // "1.10.0" > "1.9.0" khi so khoa so (so chuoi se cho ket qua nguoc lai).
        assert!(version_key("1.10.0") > version_key("1.9.0"));
        assert!("1.10.0" < "1.9.0");
    }

    #[test]
    fn dinh_dang_phien_ban_sai_bi_tu_choi() {
        for bad in ["", "1", "1.2", "1.2.3.4", "1.2.x", "a.b.c", "1..3", "-1.0.0", "1.2.1000", "1.2.3-beta", " "] {
            assert_eq!(version_key(bad), None, "{bad:?}");
        }
        assert_eq!(version_key(" 0.0.1 "), Some(1));
    }
}
