//! M4: cac route canh bao co ghi (R80, R82, R84, R85, R86, R86b) va hai route cua Javis (R87 keo hang doi, R88 bao ket qua).
//!
//! - R80/R82/R84/R85/R86 di qua `with_audit` (doi du lieu va dong audit cung mot giao dich). Vai: xem `perms.rs`.
//! - R87/R88 chi nhan token dich vu (`dispatch` da xac thuc), khong phien, khong audit (Kind::Read).
//! - Khong route nao o day tra hay ghi noi dung tin, khoa Zalo hay dia chi day du vao audit.

use super::alerts::{self, ack_one, pull, tz_offset, LEASE_SECS, NO_RESPONSE_SECS};
use super::audit::{with_audit, AuditAction, AuditDraft};
use super::read::mask_address;
use super::server::{AdminRequest, AdminResponse};
use super::write::{body, flag, int, int_required, invalid, not_found, ok_json, param, principal, reason, text, REASON_MIN};
use super::{iso_utc, AdminService};
use crate::service::{ApiError, ApiResult};
use crate::util::random_hex;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Map, Value};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

const RECIPIENTS_MAX: i64 = 10;
const SNOOZE_MAX_MINUTES: i64 = 1440;
const PULL_LIMIT_MAX: i64 = 50;
const PULL_WAIT_MAX: u64 = 25;
const PULL_HELD_MAX: usize = 2;
const ACK_MAX: usize = 100;
const TESTS_PER_HOUR: i64 = 6;
const PARAM_INT_MAX: i64 = 10_i64.pow(12);
const PARAM_RATIO_MAX_PPM: i64 = 100 * alerts::PPM;

fn conflict(code: &'static str, msg: &'static str) -> ApiError {
    ApiError::new(409, code, msg)
}

fn level_code(m: &Map<String, Value>, key: &str) -> ApiResult<Option<String>> {
    match text(m, key, 1)? {
        None => Ok(None),
        Some(l) if matches!(l.as_str(), "T" | "C" | "K") => Ok(Some(l)),
        Some(_) => Err(invalid(key, "chi nhan T, C hoac K")),
    }
}

// ---------- R80: sua mot luat ----------

/// Gop tham so moi vao tham so cu: chi duoc doi gia tri cua khoa da co, cung kieu (so/bool), khong am.
fn merge_params(code: &str, old: &Value, new: &Map<String, Value>) -> ApiResult<Value> {
    let mut out = old.as_object().cloned().unwrap_or_default();
    for (k, v) in new {
        let Some(cur) = out.get(k) else { return Err(invalid("params", &format!("khong co tham so {k}"))) };
        if cur.is_boolean() {
            if !v.is_boolean() {
                return Err(invalid("params", &format!("{k} phai la true hoac false")));
            }
        } else {
            let bad = || invalid("params", &format!("{k} phai la so khong am"));
            if cur.as_i64().is_some() {
                // Tham so nguyen (giay, so luong, micro-USD): chi nhan so nguyen trong khoang.
                if !v.as_i64().is_some_and(|n| (0..=PARAM_INT_MAX).contains(&n)) {
                    return Err(if v.is_number() && v.as_i64().is_none() { invalid("params", &format!("{k} phai la so nguyen")) } else { bad() });
                }
            } else if !alerts::ratio_ppm(v).is_some_and(|n| (0..=PARAM_RATIO_MAX_PPM).contains(&n)) {
                return Err(bad());
            }
        }
        out.insert(k.clone(), v.clone());
    }
    let g = |k: &str| out.get(k).and_then(alerts::ratio_ppm);
    let pair = match code {
        "R-10" => Some(("warn_below_micro_usd", "urgent_below_micro_usd")),
        "R-17" => Some(("free_lt_pct_warn", "free_lt_pct_urgent")),
        _ => None,
    };
    if let Some((w, u)) = pair {
        if let (Some(w), Some(u)) = (g(w), g(u)) {
            // R-10 muc Khan phai thap hon muc Canh bao (it tien hon); R-17 cung vay (it dia trong hon).
            if u > w {
                return Err(invalid("params", "nguong Khan phai khong lon hon nguong Canh bao"));
            }
        }
    }
    Ok(Value::Object(out))
}

pub fn rule_put(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let code = param(req, "rule_code")?;
    let m = body(req)?;
    let expected = int_required(&m, "expected_version")?;
    let why = reason(&m, REASON_MIN)?;
    let enabled = match m.get("enabled") {
        None | Some(Value::Null) => None,
        Some(_) => Some(flag(&m, "enabled", true)?),
    };
    let level = level_code(&m, "level")?;
    let new_params = match m.get("params") {
        None | Some(Value::Null) => None,
        Some(Value::Object(o)) => Some(o.clone()),
        Some(_) => return Err(invalid("params", "phai la mot doi tuong")),
    };
    let cooldown: Option<Option<i64>> = match m.get("cooldown_seconds") {
        None => None,
        Some(Value::Null) => Some(None),
        Some(_) => {
            let n = int_required(&m, "cooldown_seconds")?;
            if !(0..=604_800).contains(&n) {
                return Err(invalid("cooldown_seconds", "phai tu 0 den 604800"));
            }
            Some(Some(n))
        }
    };
    let now = a.svc.clock.now();
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::AlertRuleUpdate, |tx| {
        let cur: Option<(String, i64, String, Option<i64>, i64)> = tx
            .query_row("SELECT level, enabled, params_json, cooldown_seconds, version FROM alert_rule WHERE rule_code = ?1", params![code], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))
            .optional()?;
        let (old_level, old_enabled, old_params_json, old_cd, version) = cur.ok_or_else(not_found)?;
        let old_params: Value = serde_json::from_str(&old_params_json).unwrap_or(Value::Null);
        let new_enabled = enabled.unwrap_or(old_enabled != 0);
        let new_level = level.clone().unwrap_or_else(|| old_level.clone());
        if code == "R-19" && (!new_enabled || new_level != "K") {
            return Err(conflict("rule_always_on", "R-19 luon bat va luon o muc Khan, khong the tat hay ha muc"));
        }
        let merged = match &new_params {
            Some(np) => merge_params(&code, &old_params, np)?,
            None => old_params.clone(),
        };
        let new_cd = cooldown.unwrap_or(old_cd);
        let before = json!({"enabled": old_enabled != 0, "level": old_level, "params": old_params, "cooldown_seconds": old_cd});
        let after = json!({"enabled": new_enabled, "level": new_level, "params": merged, "cooldown_seconds": new_cd});
        let base = AuditDraft::ok().target("alert_rule", &code).reason(&why);
        if version != expected {
            return Err(conflict("version_conflict", "luat da bi nguoi khac doi, tai lai roi thu lai").with(json!({"current_version": version})));
        }
        if before == after {
            return Ok((json!({"result": "noop", "rule_code": code, "version": version}), base.noop()));
        }
        tx.execute(
            "UPDATE alert_rule SET enabled = ?1, level = ?2, params_json = ?3, cooldown_seconds = ?4, version = version + 1, updated_at = ?5, updated_by = ?6 WHERE rule_code = ?7 AND version = ?8",
            params![new_enabled as i64, new_level, merged.to_string(), new_cd, now, p.admin_id, code, expected],
        )?;
        Ok((json!({"result": "updated", "rule_code": code, "version": expected + 1}), base.change(before, after)))
    })?;
    ok_json(out)
}

// ---------- R85: tam hoan mot luat ----------

pub fn rule_snooze(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let code = param(req, "rule_code")?;
    let m = body(req)?;
    let minutes = int_required(&m, "duration_minutes")?;
    if minutes < 0 {
        return Err(invalid("duration_minutes", "khong duoc am"));
    }
    if minutes > SNOOZE_MAX_MINUTES {
        return Err(ApiError::new(400, "snooze_too_long", "tam hoan toi da 24 gio").with(json!({"max_minutes": SNOOZE_MAX_MINUTES})));
    }
    let why = reason(&m, REASON_MIN)?;
    let now = a.svc.clock.now();
    let until = (minutes > 0).then(|| now + minutes * 60);
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::AlertSnooze, |tx| {
        let cur: Option<Option<i64>> = tx.query_row("SELECT snoozed_until FROM alert_rule WHERE rule_code = ?1", params![code], |r| r.get(0)).optional()?;
        let old = cur.ok_or_else(not_found)?;
        if code == "R-19" {
            return Err(conflict("rule_always_on", "R-19 luon bat, khong the tam hoan"));
        }
        let old_active = old.filter(|s| *s > now);
        tx.execute("UPDATE alert_rule SET snoozed_until = ?1, snoozed_by = ?2, version = version + 1, updated_at = ?3, updated_by = ?2 WHERE rule_code = ?4", params![until, p.admin_id, now, code]).map_err(|e| {
            if e.to_string().contains("snooze") {
                ApiError::new(400, "snooze_too_long", "tam hoan toi da 24 gio").with(json!({"max_minutes": SNOOZE_MAX_MINUTES}))
            } else {
                e.into()
            }
        })?;
        let draft = AuditDraft::ok().target("alert_rule", &code).reason(&why).change(json!({"snoozed_until": old_active.map(iso_utc)}), json!({"snoozed_until": until.map(iso_utc)}));
        Ok((json!({"rule_code": code, "snoozed_until": until.map(iso_utc)}), draft))
    })?;
    ok_json(out)
}

// ---------- R82: them / sua nguoi nhan ----------

fn clean_address(channel: &str, raw: &str, field: &str) -> ApiResult<String> {
    let t = raw.trim();
    let ok = match channel {
        "zalo" => !t.is_empty() && t.len() <= 64 && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'),
        _ => t.len() <= 254 && t.matches('@').count() == 1 && !t.starts_with('@') && !t.ends_with('@') && !t.chars().any(|c| c.is_whitespace() || c.is_control()),
    };
    if ok {
        Ok(t.to_string())
    } else {
        Err(invalid(field, if channel == "zalo" { "ma cuoc tro chuyen Zalo chi gom chu, so, gach duoi, gach noi (toi da 64)" } else { "email khong hop le" }))
    }
}

#[allow(clippy::too_many_arguments)]
fn recipient_view(id: &str, version: i64, name: &str, channel: &str, addr: &str, tt: Option<i64>, min: &str, fb: Option<&str>, active: bool) -> Value {
    json!({"id": id, "version": version, "display_name": name, "channel": channel, "address": mask_address(addr), "zalo_thread_type": tt, "min_level": min, "fallback_address": fb.map(mask_address), "active": active})
}

pub fn recipient_put(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    let why = reason(&m, REASON_MIN)?;
    let id = text(&m, "id", 40)?;
    let name = text(&m, "display_name", 60)?.ok_or_else(|| invalid("display_name", "bat buoc"))?;
    let channel = text(&m, "channel", 5)?.ok_or_else(|| invalid("channel", "bat buoc"))?;
    if !matches!(channel.as_str(), "zalo" | "email") {
        return Err(invalid("channel", "chi nhan zalo hoac email"));
    }
    let address = clean_address(&channel, &text(&m, "address", 254)?.ok_or_else(|| invalid("address", "bat buoc"))?, "address")?;
    let thread_type = int(&m, "zalo_thread_type")?;
    if channel == "zalo" && !matches!(thread_type, Some(0 | 1)) {
        return Err(invalid("zalo_thread_type", "can 0 (nguoi) hoac 1 (nhom) cho Zalo"));
    }
    let thread_type = if channel == "zalo" { thread_type } else { None };
    let min_level = level_code(&m, "min_level")?.unwrap_or_else(|| "C".into());
    let active = flag(&m, "active", true)?;
    let fb_channel = text(&m, "fallback_channel", 5)?;
    let fb_address = match (&fb_channel, text(&m, "fallback_address", 254)?) {
        (None, None) => None,
        (Some(c), Some(addr)) if c == "email" && channel == "zalo" => Some(clean_address("email", &addr, "fallback_address")?),
        (Some(_), Some(_)) => return Err(invalid("fallback_channel", "du phong chi la email va chi cho nguoi nhan Zalo")),
        _ => return Err(invalid("fallback_address", "kenh du phong va dia chi du phong phai di cung nhau")),
    };
    let expected = if id.is_some() { Some(int_required(&m, "expected_version")?) } else { None };
    let now = a.svc.clock.now();
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::AlertRecipientUpdate, |tx| {
        if let Some(rid) = &id {
            type CurRow = (String, String, String, Option<i64>, String, Option<String>, i64, i64);
            let cur: Option<CurRow> = tx
                .query_row(
                    "SELECT display_name, channel, address, zalo_thread_type, min_level, fallback_address, active, version FROM alert_recipient WHERE id = ?1",
                    params![rid],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?, r.get(7)?)),
                )
                .optional()?;
            let (on, oc, oa, ot, om, ofb, oact, ver) = cur.ok_or_else(not_found)?;
            if Some(ver) != expected {
                return Err(conflict("version_conflict", "nguoi nhan da bi nguoi khac doi, tai lai roi thu lai").with(json!({"current_version": ver})));
            }
            tx.execute(
                "UPDATE alert_recipient SET display_name = ?1, channel = ?2, address = ?3, zalo_thread_type = ?4, min_level = ?5, fallback_channel = ?6, fallback_address = ?7, active = ?8, version = version + 1, updated_at = ?9 WHERE id = ?10 AND version = ?11",
                params![name, channel, address, thread_type, min_level, fb_channel, fb_address, active as i64, now, rid, ver],
            )?;
            let draft = AuditDraft::ok().target("alert_recipient", rid).reason(&why).change(
                recipient_view(rid, ver, &on, &oc, &oa, ot, &om, ofb.as_deref(), oact != 0),
                recipient_view(rid, ver + 1, &name, &channel, &address, thread_type, &min_level, fb_address.as_deref(), active),
            );
            return Ok((json!({"result": "updated", "id": rid, "version": ver + 1}), draft));
        }
        let n: i64 = tx.query_row("SELECT COUNT(*) FROM alert_recipient", [], |r| r.get(0))?;
        if n >= RECIPIENTS_MAX {
            return Err(conflict("too_many_recipients", "da dat so nguoi nhan toi da").with(json!({"max": RECIPIENTS_MAX})));
        }
        let rid = format!("rcp_{}", random_hex::<6>());
        tx.execute(
            "INSERT INTO alert_recipient (id, display_name, channel, address, zalo_thread_type, min_level, fallback_channel, fallback_address, active, version, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 0, ?10, ?10)",
            params![rid, name, channel, address, thread_type, min_level, fb_channel, fb_address, active as i64, now],
        )?;
        let draft = AuditDraft::ok().target("alert_recipient", &rid).reason(&why).change(Value::Null, recipient_view(&rid, 0, &name, &channel, &address, thread_type, &min_level, fb_address.as_deref(), active));
        Ok((json!({"result": "created", "id": rid, "version": 0}), draft))
    })?;
    ok_json(out)
}

// ---------- R84: cai dat chung ----------

fn ranged(m: &Map<String, Value>, key: &str, lo: i64, hi: i64) -> ApiResult<Option<i64>> {
    match int(m, key)? {
        None => Ok(None),
        Some(n) if (lo..=hi).contains(&n) => Ok(Some(n)),
        Some(_) => Err(invalid(key, &format!("phai tu {lo} den {hi}"))),
    }
}

/// Ten tham chieu toi thong tin xac thuc: chi ten (chu, so, `_ . - :` va mot dau hai cham), khong bao gio gia tri.
fn credential_ref(v: &Value, key: &str) -> ApiResult<Option<String>> {
    match v {
        Value::Null => Ok(None),
        Value::String(s) => {
            let t = s.trim();
            let ok = !t.is_empty() && t.len() <= 60 && t.matches(':').count() <= 1 && t.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-' | ':'));
            if ok {
                Ok(Some(t.to_string()))
            } else {
                Err(invalid(key, "chi la ten tham chieu (chu, so, _ . - va toi da mot dau hai cham), khong dan gia tri bi mat"))
            }
        }
        _ => Err(invalid(key, "phai la chuoi hoac null")),
    }
}

pub fn settings_put(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    let expected = int_required(&m, "expected_version")?;
    let why = reason(&m, REASON_MIN)?;
    let warn = ranged(&m, "cooldown_warn_seconds", 0, 86_400)?;
    let urgent = ranged(&m, "cooldown_urgent_seconds", 0, 86_400)?;
    let umax = ranged(&m, "urgent_max_per_incident", 1, 20)?;
    let cap = ranged(&m, "channel_cap_per_hour", 1, 200)?;
    let dhour = ranged(&m, "digest_hour_local", 0, 23)?;
    let tz = text(&m, "digest_tz", 40)?;
    if let Some(t) = &tz {
        if tz_offset(t).is_none() {
            return Err(invalid("digest_tz", "mui gio khong nhan ra (dung UTC, +07:00, Asia/Ho_Chi_Minh...)"));
        }
    }
    let quiet = match m.get("quiet") {
        None | Some(Value::Null) => None,
        Some(Value::Object(q)) => Some((flag(q, "enabled", false)?, ranged(q, "start_hour", 0, 23)?, ranged(q, "end_hour", 0, 23)?)),
        Some(_) => return Err(invalid("quiet", "phai la mot doi tuong")),
    };
    if let Some((true, s, e)) = quiet {
        if s.is_none() || e.is_none() {
            return Err(invalid("quiet", "bat gio yen lang can start_hour va end_hour"));
        }
    }
    let creds = match m.get("credential_refs") {
        None | Some(Value::Null) => None,
        Some(Value::Object(c)) => Some((c.get("zalo").map(|v| credential_ref(v, "credential_refs.zalo")).transpose()?, c.get("email").map(|v| credential_ref(v, "credential_refs.email")).transpose()?)),
        Some(_) => return Err(invalid("credential_refs", "phai la mot doi tuong")),
    };
    let now = a.svc.clock.now();
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::AlertChannelUpdate, |tx| {
        type Cur = (i64, i64, i64, i64, i64, String, i64, Option<i64>, Option<i64>, Option<String>, Option<String>, i64);
        let c: Cur = tx.query_row(
            "SELECT cooldown_warn_seconds, cooldown_urgent_seconds, urgent_max_per_incident, channel_cap_per_hour, digest_hour_local, digest_tz, quiet_enabled, quiet_start_hour, quiet_end_hour, zalo_credential_ref, email_credential_ref, version FROM alert_config WHERE id = 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?, r.get(7)?, r.get(8)?, r.get(9)?, r.get(10)?, r.get(11)?)),
        )?;
        if c.11 != expected {
            return Err(conflict("version_conflict", "cai dat da bi nguoi khac doi, tai lai roi thu lai").with(json!({"current_version": c.11})));
        }
        let view = |w: i64, u: i64, um: i64, cp: i64, dh: i64, tzs: &str, qe: bool, qs: Option<i64>, qd: Option<i64>, z: &Option<String>, e: &Option<String>| {
            json!({"cooldown_warn_seconds": w, "cooldown_urgent_seconds": u, "urgent_max_per_incident": um, "channel_cap_per_hour": cp, "digest_hour_local": dh, "digest_tz": tzs,
                   "quiet": {"enabled": qe, "start_hour": qs, "end_hour": qd}, "credential_refs": {"zalo": z, "email": e}})
        };
        let before = view(c.0, c.1, c.2, c.3, c.4, &c.5, c.6 != 0, c.7, c.8, &c.9, &c.10);
        let (qe, qs, qd) = match quiet {
            Some((e, s, d)) => (e, s, d),
            None => (c.6 != 0, c.7, c.8),
        };
        let (z, e) = match &creds {
            Some((z, e)) => (z.clone().unwrap_or_else(|| c.9.clone()), e.clone().unwrap_or_else(|| c.10.clone())),
            None => (c.9.clone(), c.10.clone()),
        };
        let after = view(
            warn.unwrap_or(c.0),
            urgent.unwrap_or(c.1),
            umax.unwrap_or(c.2),
            cap.unwrap_or(c.3),
            dhour.unwrap_or(c.4),
            tz.as_deref().unwrap_or(&c.5),
            qe,
            qs,
            qd,
            &z,
            &e,
        );
        let base = AuditDraft::ok().target("alert_config", "settings").reason(&why);
        if before == after {
            return Ok((json!({"result": "noop", "version": c.11}), base.noop()));
        }
        tx.execute(
            "UPDATE alert_config SET cooldown_warn_seconds = ?1, cooldown_urgent_seconds = ?2, urgent_max_per_incident = ?3, channel_cap_per_hour = ?4, digest_hour_local = ?5, digest_tz = ?6,
             quiet_enabled = ?7, quiet_start_hour = ?8, quiet_end_hour = ?9, zalo_credential_ref = ?10, email_credential_ref = ?11, version = version + 1, updated_at = ?12, updated_by = ?13 WHERE id = 1 AND version = ?14",
            params![
                warn.unwrap_or(c.0),
                urgent.unwrap_or(c.1),
                umax.unwrap_or(c.2),
                cap.unwrap_or(c.3),
                dhour.unwrap_or(c.4),
                tz.as_deref().unwrap_or(&c.5),
                qe as i64,
                qs,
                qd,
                z,
                e,
                now,
                p.admin_id,
                expected
            ],
        )?;
        Ok((json!({"result": "updated", "version": expected + 1}), base.change(before, after)))
    })?;
    ok_json(out)
}

// ---------- R86 / R86b: gui thu ----------

pub fn test_send(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = principal(req)?;
    let m = body(req)?;
    let rid = text(&m, "recipient_id", 40)?.ok_or_else(|| invalid("recipient_id", "bat buoc"))?;
    let now = a.svc.clock.now();
    let out = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::AlertTestSend, |tx| {
        let row: Option<(String, i64)> = tx.query_row("SELECT channel, active FROM alert_recipient WHERE id = ?1", params![rid], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
        let (channel, active) = row.ok_or_else(not_found)?;
        if active == 0 {
            return Err(conflict("recipient_inactive", "nguoi nhan dang tat"));
        }
        let pending: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM alert_outbox WHERE recipient_id = ?1 AND is_test = 1 AND state = 'pending')", params![rid], |r| r.get(0))?;
        if pending {
            return Err(conflict("test_pending", "dang co mot tin thu chua xong cho nguoi nhan nay"));
        }
        let recent: i64 = tx.query_row("SELECT COUNT(*) FROM alert_outbox WHERE recipient_id = ?1 AND is_test = 1 AND created_at > ?2", params![rid, now - 3600], |r| r.get(0))?;
        if recent >= TESTS_PER_HOUR {
            return Err(ApiError::new(429, "test_rate_limited", "gui thu qua nhieu lan trong mot gio").with(json!({"max_per_hour": TESTS_PER_HOUR})));
        }
        let oid = format!("obx_{}", random_hex::<8>());
        tx.execute(
            "INSERT INTO alert_outbox (id, event_id, recipient_id, kind, level, state, attempts, is_test, payload_json, created_at) VALUES (?1, NULL, ?2, 'test', 'T', 'pending', 0, 1, '{}', ?3)",
            params![oid, rid, now],
        )?;
        let draft = AuditDraft::ok().target("alert_recipient", &rid).detail(json!({"outbox_id": oid, "channel": channel}));
        Ok((json!({"outbox_id": oid, "state": "pending", "channel": channel, "wait_seconds": NO_RESPONSE_SECS}), draft))
    })?;
    Ok(AdminResponse::json(202, out))
}

fn error_message(code: &str) -> &'static str {
    match code {
        "javis_no_response" => "Javis không phản hồi sau 120 giây. Kiểm tra Javis đang chạy và token dịch vụ còn hiệu lực.",
        "zalo_send_failed" => "Javis đã nhận tin nhưng Zalo gửi không được.",
        "recipient_not_found" => "Zalo báo không tìm thấy cuộc trò chuyện: kiểm tra lại mã cuộc trò chuyện và loại (người hoặc nhóm).",
        "email_fallback_failed" => "Zalo không gửi được và email dự phòng cũng thất bại.",
        "email_not_configured" => "Kênh email chưa được cấu hình trên máy chủ.",
        "email_send_failed" => "Gửi email thất bại.",
        _ => "Gửi thất bại.",
    }
}

fn test_status(c: &Connection, id: &str, now: i64) -> ApiResult<Value> {
    type Row = (String, String, Option<String>, i64, i64, String);
    let row: Option<Row> = c
        .query_row(
            "SELECT o.state, r.channel, o.detail, o.created_at, o.attempts, o.recipient_id FROM alert_outbox o JOIN alert_recipient r ON r.id = o.recipient_id WHERE o.id = ?1 AND o.is_test = 1",
            params![id],
            |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?, x.get(3)?, x.get(4)?, x.get(5)?)),
        )
        .optional()?;
    let (state, channel, detail, created, attempts, rid) = row.ok_or_else(not_found)?;
    // Het han ma luot quet chua kip chot: van bao loi ro rang, khong de nguoi dung cho vo han.
    let timed_out = state == "pending" && channel == "zalo" && detail.is_none() && now - created >= NO_RESPONSE_SECS;
    let (state_out, error): (&str, Option<String>) = match (state.as_str(), detail.as_deref()) {
        ("delivered", Some("email_fallback_sent")) => ("delivered", None),
        ("delivered", _) => ("delivered", None),
        ("failed", d) => {
            let code = match d {
                Some(code) => code.to_string(),
                None => c
                    .query_row("SELECT error_code FROM alert_delivery WHERE recipient_id = ?1 AND kind = 'test' AND status = 'failed' AND created_at >= ?2 ORDER BY id DESC LIMIT 1", params![rid, created], |x| x.get::<_, Option<String>>(0))
                    .optional()?
                    .flatten()
                    .unwrap_or_else(|| "send_failed".into()),
            };
            ("failed", Some(code))
        }
        _ if timed_out => ("failed", Some("javis_no_response".into())),
        (_, Some(d)) if d != "email_fallback_sent" => ("pending", None),
        _ => ("pending", None),
    };
    let used_fallback = detail.as_deref() == Some("email_fallback_sent");
    Ok(json!({
        "outbox_id": id, "state": state_out, "channel": channel, "attempts": attempts,
        "error": error, "message": error.as_deref().map(error_message),
        "email_fallback_sent": used_fallback,
        "note": if used_fallback { Some("Zalo không phản hồi nên đã gửi qua email dự phòng") } else { None },
    }))
}

pub fn test_result(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let id = param(req, "outbox_id")?;
    let now = a.svc.clock.now();
    let v = a.svc.with_db(|c| test_status(c, &id, now))?;
    ok_json(v)
}

// ---------- R87 / R88: Javis keo hang doi va bao ket qua ----------

pub fn outbox_pull(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let limit = match req.query_param("limit") {
        None => 10,
        Some(s) => s.parse::<i64>().ok().filter(|n| (1..=PULL_LIMIT_MAX).contains(n)).ok_or_else(|| invalid("limit", "phai tu 1 den 50"))?,
    };
    let wait = match req.query_param("wait_seconds") {
        None => 0,
        Some(s) => s.parse::<u64>().ok().filter(|n| *n <= PULL_WAIT_MAX).ok_or_else(|| invalid("wait_seconds", "phai tu 0 den 25"))?,
    };
    let started = Instant::now();
    let mut held = false;
    let items = loop {
        let now = a.svc.clock.now();
        let got = a.svc.with_db(|c| -> ApiResult<Vec<Value>> {
            let tx = c.unchecked_transaction()?;
            let items = pull(&tx, limit, now)?;
            tx.commit()?;
            Ok(items)
        })?;
        if !got.is_empty() || wait == 0 || started.elapsed() >= Duration::from_secs(wait) {
            break got;
        }
        if !held {
            // Giu toi da vai yeu cau cho cung luc de khong can het luong xu ly; qua han thi tra ngay danh sach rong.
            if a.held_pulls.fetch_add(1, Ordering::SeqCst) >= PULL_HELD_MAX {
                a.held_pulls.fetch_sub(1, Ordering::SeqCst);
                break got;
            }
            held = true;
        }
        std::thread::sleep(Duration::from_millis(500));
    };
    if held {
        a.held_pulls.fetch_sub(1, Ordering::SeqCst);
    }
    ok_json(json!({"items": items, "lease_seconds": LEASE_SECS}))
}

pub fn outbox_ack(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let m = body(req)?;
    let list = match m.get("results") {
        Some(Value::Array(l)) if !l.is_empty() && l.len() <= ACK_MAX => l,
        _ => return Err(invalid("results", "phai la danh sach tu 1 den 100 muc")),
    };
    let mut parsed: Vec<(String, bool, Option<String>)> = vec![];
    for it in list {
        let o = it.as_object().ok_or_else(|| invalid("results", "moi muc phai la doi tuong"))?;
        let id = text(o, "id", 40)?.ok_or_else(|| invalid("results", "thieu id"))?;
        let ok = match o.get("ok") {
            Some(Value::Bool(b)) => *b,
            _ => return Err(invalid("results", "thieu ok (true hoac false)")),
        };
        parsed.push((id, ok, text(o, "error", 40)?));
    }
    let now = a.svc.clock.now();
    let (accepted, ignored) = a.svc.with_db(|c| -> ApiResult<(i64, i64)> {
        let tx = c.unchecked_transaction()?;
        let (mut yes, mut no) = (0, 0);
        for (id, ok, err) in &parsed {
            if ack_one(&tx, id, *ok, err.as_deref(), now)? {
                yes += 1;
            } else {
                no += 1;
            }
        }
        tx.commit()?;
        Ok((yes, no))
    })?;
    ok_json(json!({"accepted": accepted, "ignored": ignored}))
}
