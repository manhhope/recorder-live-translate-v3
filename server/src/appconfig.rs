//! Phia app: doc chinh sach phien ban va co tinh nang tu CSDL (M6, ADR-27 muc 14, AC-AD18, AC-AD19).
//!
//! Chi DOC (tru `note_device`, ghi phien ban thiet bi bao len). Khong cong moi: di chung cong 8787 qua `/v1/...`.
//! Thieu chinh sach hoac app cu khong gui `app_version` thi moi thu chay nhu truoc (khong chan, khong loi).

use crate::admin::config_api::version_key;
use crate::admin::read::FEATURES;
use crate::service::{ApiError, ApiResult};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};

/// App hoi lai cau hinh toi da moi ngan nay giay (goi y, khong ep).
pub const POLL_SECONDS: i64 = 900;

pub fn platform_ok(p: &str) -> bool {
    p == "windows" || p == "macos"
}

/// Tinh nang dang bat khong. Chua co dong thi dung mac dinh trong danh muc; khoa la thi coi la tat.
pub fn feature_enabled(c: &Connection, key: &str) -> bool {
    let Some(default) = FEATURES.iter().find(|f| f.0 == key).map(|f| f.2) else { return false };
    c.query_row("SELECT enabled FROM feature_flag WHERE feature_key = ?1", params![key], |r| r.get::<_, i64>(0)).optional().ok().flatten().map_or(default, |v| v != 0)
}

struct Policy {
    latest: String,
    recommended: String,
    required: String,
    recommended_key: i64,
    required_key: i64,
    url: Option<String>,
    note: Option<String>,
}

fn policy(c: &Connection, platform: &str) -> Option<Policy> {
    c.query_row(
        "SELECT latest_version, recommended_min_version, required_min_version, recommended_min_key, required_min_key, download_url, note FROM app_version_policy WHERE platform = ?1",
        params![platform],
        |r| Ok(Policy { latest: r.get(0)?, recommended: r.get(1)?, required: r.get(2)?, recommended_key: r.get(3)?, required_key: r.get(4)?, url: r.get(5)?, note: r.get(6)? }),
    )
    .optional()
    .ok()
    .flatten()
}

/// Ghi phien ban ma thiet bi vua bao (best effort: loi ghi khong bao gio doi ket qua cua yeu cau chinh).
pub fn note_device(c: &Connection, device_row_id: &str, platform: &str, app_version: &str, key: i64, now: i64) {
    let _ = c.execute(
        "INSERT INTO device_app_version (device_row_id, platform, app_version, version_key, last_seen_at) VALUES (?1,?2,?3,?4,?5)
         ON CONFLICT(device_row_id) DO UPDATE SET platform = excluded.platform, app_version = excluded.app_version, version_key = excluded.version_key, last_seen_at = excluded.last_seen_at",
        params![device_row_id, platform, app_version, key, now],
    );
}

/// Kiem tra cho LEASE MOI (ADR 14.8: khong cat phien dang chay). App cu khong gui hai truong nay thi bo qua.
/// Phien ban hop le thi ghi nhan thiet bi; thap hon `required_min` thi `426 app_update_required`.
pub fn check_new_lease(c: &Connection, device_row_id: &str, platform: Option<&str>, app_version: Option<&str>, now: i64) -> ApiResult<()> {
    let (Some(platform), Some(app_version)) = (platform, app_version) else { return Ok(()) };
    let (true, Some(key)) = (platform_ok(platform), version_key(app_version)) else { return Ok(()) };
    note_device(c, device_row_id, platform, app_version, key, now);
    let Some(p) = policy(c, platform) else { return Ok(()) };
    if key < p.required_key {
        return Err(ApiError::new(426, "app_update_required", "can cap nhat app de tiep tuc ghi am")
            .with(json!({"required_min_version": p.required, "latest_version": p.latest, "download_url": p.url, "note": p.note})));
    }
    Ok(())
}

/// Noi dung `GET /v1/app/config`.
pub fn view(c: &Connection, cfg: &crate::config::Config, device_row_id: &str, platform: Option<&str>, app_version: Option<&str>, now: i64) -> Value {
    let paused = crate::switches::pause_level(c, cfg) >= 1;
    let mut features = serde_json::Map::new();
    for (key, _, _, _, scope) in FEATURES {
        if scope == "app" {
            features.insert(key.to_string(), json!(feature_enabled(c, key)));
        }
    }
    let mut update = json!({"state": "unknown"});
    if let Some(pf) = platform.filter(|p| platform_ok(p)) {
        let key = app_version.and_then(version_key);
        if let (Some(av), Some(k)) = (app_version, key) {
            note_device(c, device_row_id, pf, av, k, now);
        }
        if let Some(p) = policy(c, pf) {
            let state = match key {
                None => "unknown",
                Some(k) if k < p.required_key => "required",
                Some(k) if k < p.recommended_key => "recommended",
                Some(_) => "ok",
            };
            update = json!({"state": state, "latest_version": p.latest, "recommended_min_version": p.recommended, "required_min_version": p.required, "download_url": p.url, "note": p.note});
        }
    }
    json!({
        "service": {"paused": paused, "retry_after_seconds": if paused { json!(60) } else { Value::Null }},
        "update": update,
        "features": features,
        "poll_seconds": POLL_SECONDS,
    })
}
