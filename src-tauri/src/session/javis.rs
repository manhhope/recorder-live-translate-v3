//! Lenh Tauri cua dong bo Javis (US-80..86, ADR-23 muc 10).
//!
//! QUY TAC: khong lenh nao tra token. Giao dien chi biet `has_token`. Su kien `javis://status` chi di toi cua so `main`
//! va khong mang token, dia chi hay noi dung. Ba lenh nay KHONG nam trong `ask-ai.json`.

use super::records::Res;
use super::service::{log_event, SessionService};
use rlt_features::javis_sync::{self as js, Clock};
use rlt_secrets::{SecretKind, SecretStore, SecretValue};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use tauri::{Emitter, State};

pub const STATUS_EVENT: &str = "javis://status";

/// Thread dong bo duy nhat; `session` goi `wake_poke()` khi phien dung de day khoi `final` som (AC-80.8).
static WORKER: OnceLock<Arc<js::WorkerHandle>> = OnceLock::new();

pub fn wake_poke() {
    if let Some(w) = WORKER.get() {
        w.wake(js::Wake::Poke);
    }
}

#[derive(Clone)]
pub struct JavisState {
    db_path: PathBuf,
    handle: Arc<js::WorkerHandle>,
    /// "Gui ten nguoi noi": cong tac nam o giao dien (localStorage, nhu Drive), giao dien day sang qua `javis_save_config`.
    names: Arc<AtomicBool>,
    secrets: Arc<dyn SecretStore>,
    svc: Arc<SessionService>,
    client: Arc<js::ReqwestClient>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusOut {
    pub state: &'static str,
    pub pending: i64,
    pub failed: i64,
    pub waiting_network: i64,
    pub delivered: i64,
    pub last_delivered_at: Option<String>,
    pub last_error_code: Option<String>,
    pub backfill_done: i64,
    pub backfill_total: i64,
}

impl From<&js::StatusSummary> for StatusOut {
    fn from(s: &js::StatusSummary) -> Self {
        Self {
            state: s.state,
            pending: s.pending,
            failed: s.failed,
            waiting_network: s.waiting_network,
            delivered: s.delivered,
            last_delivered_at: s.last_delivered_at.clone(),
            last_error_code: s.last_error_code.clone(),
            backfill_done: s.backfill_done,
            backfill_total: s.backfill_total,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockOut {
    pub block_start: String,
    pub part: String,
    pub state: String,
    pub lines: i64,
    #[serde(rename = "final")]
    pub final_: bool,
    pub attempts: i64,
    pub last_error_code: Option<String>,
    pub last_http_status: Option<i64>,
    pub delivered_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigOut {
    pub enabled: bool,
    pub base_url: Option<String>,
    pub hook_id: Option<String>,
    pub brain_label: Option<String>,
    pub interval_sec: i64,
    pub block_minutes: i64,
    pub send_title: bool,
    pub consent_valid: bool,
    pub consent_version: &'static str,
    pub has_token: bool,
    pub status: StatusOut,
    /// Toi da 20 khoi gan nhat (khong mang noi dung).
    pub blocks: Vec<BlockOut>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigIn {
    pub base_url: Option<String>,
    pub hook_id: Option<String>,
    pub brain_label: Option<String>,
    pub interval_sec: Option<i64>,
    pub block_minutes: Option<i64>,
    pub send_title: Option<bool>,
    pub enabled: Option<bool>,
    /// Chi nhan vao, khong bao gio tra ra. `Some("")` = khong doi.
    pub token: Option<String>,
    pub clear_token: Option<bool>,
    /// Chu bam "Dong y" trong hop thoai lan dau.
    pub accept_consent: Option<bool>,
    /// Cong tac "gui ten nguoi noi" cua giao dien (khong luu DB).
    pub send_speaker_names: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionOut {
    pub ok: bool,
    pub code: String,
    pub config: Option<ConfigOut>,
}

fn open(db: &std::path::Path) -> Res<rlt_store::Store> {
    rlt_store::Store::open(db).map_err(|_| "javis.storage".to_string())
}

fn config_out(st: &JavisState, store: &rlt_store::Store) -> Res<ConfigOut> {
    let s = js::load_settings(store).map_err(|_| "javis.storage".to_string())?;
    let has_token = st.secrets.exists(SecretKind::JavisToken).unwrap_or(false);
    let sum = js::status_summary(store, s.enabled && !has_token)
        .map_err(|_| "javis.storage".to_string())?;
    let mut blocks: Vec<BlockOut> = js::list_rows(store, None)
        .map_err(|_| "javis.storage".to_string())?
        .into_iter()
        .map(|r| BlockOut {
            block_start: r.block_start,
            part: r.part,
            state: r.state,
            lines: r.line_count,
            final_: r.final_,
            attempts: r.attempts,
            last_error_code: r.last_error_code,
            last_http_status: r.last_http_status,
            delivered_at: r.delivered_at,
        })
        .collect();
    blocks.reverse();
    blocks.truncate(20);
    Ok(ConfigOut {
        enabled: s.enabled,
        base_url: s.base_url.clone(),
        hook_id: s.hook_id.clone(),
        brain_label: s.brain_label.clone(),
        interval_sec: s.interval_sec,
        block_minutes: s.block_minutes,
        send_title: s.send_title,
        consent_valid: s.consent_valid(),
        consent_version: js::CONSENT_VERSION,
        has_token,
        status: StatusOut::from(&sum),
        blocks,
    })
}

/// Khoi dong thread nen va tao state. Goi mot lan trong `setup`.
pub fn start(
    app: tauri::AppHandle,
    db_path: PathBuf,
    svc: Arc<SessionService>,
) -> Result<JavisState, String> {
    let secrets = crate::ai::secret_store();
    let names = Arc::new(AtomicBool::new(false));
    let client = Arc::new(js::ReqwestClient::new().map_err(|_| "javis.http_client".to_string())?);
    let svc2 = svc.clone();
    let app2 = app.clone();
    let cfg = js::WorkerConfig {
        db_path: db_path.clone(),
        client: client.clone(),
        secrets: secrets.clone(),
        clock: Arc::new(js::SystemClock),
        log: Arc::new(|ev: &str, kv: &[(&str, String)]| log_event(ev, kv)),
        active_sessions: Arc::new(move || svc2.active_session_id().into_iter().collect()),
        include_names: names.clone(),
        on_status: Arc::new(move |s| {
            let _ = app2.emit_to("main", STATUS_EVENT, StatusOut::from(s));
        }),
        utc_offset: None,
        idle_secs: 15,
        panic_restart_secs: 30,
    };
    let handle = Arc::new(js::spawn_worker(cfg).map_err(|_| "javis.worker".to_string())?);
    let _ = WORKER.set(handle.clone());
    Ok(JavisState {
        db_path,
        handle,
        names,
        secrets,
        svc,
        client,
    })
}

#[tauri::command]
pub fn javis_get_config(j: State<'_, JavisState>) -> Res<ConfigOut> {
    let store = open(&j.db_path)?;
    config_out(&j, &store)
}

#[tauri::command]
pub async fn javis_save_config(j: State<'_, JavisState>, input: ConfigIn) -> Res<ConfigOut> {
    let jj = j.inner().clone();
    tauri::async_runtime::spawn_blocking(move || save_blocking(&jj, input))
        .await
        .map_err(|_| "javis.worker".to_string())?
}

fn save_blocking(j: &JavisState, input: ConfigIn) -> Res<ConfigOut> {
    let store = open(&j.db_path)?;
    if let Some(n) = input.send_speaker_names {
        j.names.store(n, Ordering::Relaxed);
    }
    if input.clear_token == Some(true) {
        j.secrets
            .delete(SecretKind::JavisToken)
            .map_err(|_| "javis.keychain".to_string())?;
    }
    if let Some(t) = input
        .token
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
    {
        j.secrets
            .set(SecretKind::JavisToken, &SecretValue::new(t.to_string()))
            .map_err(|_| "javis.keychain".to_string())?;
    }
    let want_on = input.enabled;
    let base = js::ConfigInput {
        base_url: input.base_url.clone(),
        hook_id: input.hook_id.clone(),
        brain_label: input.brain_label.clone(),
        interval_sec: input.interval_sec,
        block_minutes: input.block_minutes,
        send_title: input.send_title,
        enabled: if want_on == Some(false) {
            Some(false)
        } else {
            None
        },
    };
    js::save_config(&store, &base)?;
    if input.accept_consent == Some(true) {
        js::accept_consent(&store)?;
    }
    if want_on == Some(true) {
        if !j.secrets.exists(SecretKind::JavisToken).unwrap_or(false) {
            return Err("javis.no_token".into());
        }
        let out = js::save_config(
            &store,
            &js::ConfigInput {
                enabled: Some(true),
                ..Default::default()
            },
        )?;
        if out.turned_on {
            // AC-80.9: day bu phan da ghi cua phien DANG CHAY (khong dong vao phien cu).
            if let Some(sid) = j.svc.active_session_id() {
                let cfg = js::render_cfg_from(&out.settings, j.names.load(Ordering::Relaxed), None);
                let _ = js::begin_backfill(
                    &store,
                    &sid,
                    &cfg,
                    js::SystemClock.now_epoch(),
                    out.settings.interval_sec,
                );
            }
        }
    }
    j.handle.wake(js::Wake::Poke);
    config_out(j, &store)
}

#[tauri::command]
pub async fn javis_action(j: State<'_, JavisState>, op: String) -> Res<ActionOut> {
    let jj = j.inner().clone();
    tauri::async_runtime::spawn_blocking(move || action_blocking(&jj, &op))
        .await
        .map_err(|_| "javis.worker".to_string())?
}

/// Ngat ket noi (F-02): xoa token TRUOC va LUON thu ca hai buoc, buoc DB loi khong de token nam lai trong Keychain.
/// Moi closure tra `true` khi xoa xong. Loi kho bi mat uu tien hon loi DB khi ca hai cung hong.
fn disconnect_all(delete_token: impl FnOnce() -> bool, reset_db: impl FnOnce() -> bool) -> Res<()> {
    let token_ok = delete_token();
    let db_ok = reset_db();
    if !token_ok {
        return Err("javis.keychain".to_string());
    }
    if !db_ok {
        return Err("javis.storage".to_string());
    }
    Ok(())
}

fn action_blocking(j: &JavisState, op: &str) -> Res<ActionOut> {
    let store = open(&j.db_path)?;
    match op {
        "test_connection" => {
            let s = js::load_settings(&store).map_err(|_| "javis.storage".to_string())?;
            let (Some(b), Some(h)) = (s.base_url.clone(), s.hook_id.clone()) else {
                return Ok(ActionOut {
                    ok: false,
                    code: "javis.not_configured".into(),
                    config: None,
                });
            };
            let token = match j.secrets.get(SecretKind::JavisToken) {
                Ok(Some(t)) if !t.is_empty() => t,
                _ => {
                    return Ok(ActionOut {
                        ok: false,
                        code: "javis.no_token".into(),
                        config: None,
                    })
                }
            };
            let r = js::test_connection(j.client.as_ref(), &token, &b, &h, s.consent_valid());
            log_event("javis.test_connection", &[("code", r.code.to_string())]);
            Ok(ActionOut {
                ok: r.ok,
                code: r.code.to_string(),
                config: Some(config_out(j, &store)?),
            })
        }
        "retry_now" => {
            j.handle.wake(js::Wake::RetryNow);
            Ok(ActionOut {
                ok: true,
                code: "javis.ok".into(),
                config: Some(config_out(j, &store)?),
            })
        }
        "disconnect" => {
            // Xoa hang doi + moi cot `javis_*` va token (AC-85.4). Thread nen duoc danh thuc de thay cong tac da tat.
            disconnect_all(
                || j.secrets.delete(SecretKind::JavisToken).is_ok(),
                || js::disconnect(&store).is_ok(),
            )?;
            j.handle.wake(js::Wake::Poke);
            Ok(ActionOut {
                ok: true,
                code: "javis.ok".into(),
                config: Some(config_out(j, &store)?),
            })
        }
        _ => Err("javis.bad_op".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::disconnect_all;
    use std::cell::Cell;

    #[test]
    fn disconnect_xoa_token_ke_ca_khi_buoc_db_loi() {
        let token_deleted = Cell::new(false);
        let r = disconnect_all(
            || {
                token_deleted.set(true);
                true
            },
            || false,
        );
        assert!(token_deleted.get(), "token phai bi xoa du DB loi");
        assert_eq!(r, Err("javis.storage".to_string()));
    }

    #[test]
    fn disconnect_van_xoa_db_khi_token_loi_va_bao_loi_keychain() {
        let db_reset = Cell::new(false);
        let r = disconnect_all(
            || false,
            || {
                db_reset.set(true);
                true
            },
        );
        assert!(db_reset.get());
        assert_eq!(r, Err("javis.keychain".to_string()));
    }

    #[test]
    fn disconnect_ca_hai_xong_thi_ok() {
        assert_eq!(disconnect_all(|| true, || true), Ok(()));
    }
}
