//! Tai khoan Google cua dich vu (US-B18..B23, ADR-26). KHUNG: chua co dich vu that, chua cap khoa that, chua thu tien.
//!
//! - Ma phien chi di tu `rlt-secrets` vao `rlt-account`; KHONG co lenh nao tra ma ra giao dien.
//! - Giao dien chi nhan anh chup (email, goi, thoi gian con, danh sach may, co `blocked_v1`).
//! - Dia chi server: `RLT_ACCOUNT_API_BASE` luc build (ban debug con doc duoc luc chay); BAN PHAT HANH khong dat thi dung
//!   `DEFAULT_RELEASE_API_BASE` = https://api.tapme.space. Ban debug chua cau hinh => `configured: false`,
//!   man hinh Tai khoan hien "goi chua mo". Khong goi mang.
//! - BYOK (khoa Soniox, Gemini, OpenAI cua nguoi dung) khong lien quan: dang nhap hay khong, no van chay (R-3).

use rlt_account::{AccountClient, AccountError, AccountState, ClientConfig, LoginOutcome, Opener, PendingLogin};
use serde::Serialize;
use serde_json::Value;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use tauri::State;

type Res<T> = Result<T, String>;

/// Dia chi mac dinh cua server tai khoan o BAN PHAT HANH (Cloudflare Tunnel -> Mac mini). Doi luc build bang bien
/// `RLT_ACCOUNT_API_BASE`; ban debug khong co mac dinh (khong goi mang neu chua cau hinh).
pub const DEFAULT_RELEASE_API_BASE: &str = "https://api.tapme.space";

/// Thu tu uu tien: bien luc chay (chi ban debug) > bien luc build (`RLT_ACCOUNT_API_BASE`) > mac dinh ban phat hanh.
fn resolve_api_base(runtime: Option<String>, compiled: Option<String>, release: bool) -> Option<String> {
    let clean = |s: String| Some(s.trim().to_string()).filter(|s| !s.is_empty());
    runtime
        .and_then(clean)
        .or_else(|| compiled.and_then(clean))
        .or_else(|| release.then(|| DEFAULT_RELEASE_API_BASE.to_string()))
}

#[cfg(test)]
pub const ACCOUNT_COMMANDS: &[&str] = &[
    "account_status",
    "account_refresh",
    "account_sign_in",
    "account_sign_in_cancel",
    "account_sign_in_reopen",
    "account_open_google_permissions",
    "account_resume_login",
    "account_sign_out",
    "account_delete",
];

pub struct AccountApp {
    client: OnceLock<Option<Arc<AccountClient>>>,
    data_dir: std::path::PathBuf,
    pending: Mutex<Option<PendingLogin>>,
    auth_url: Mutex<Option<String>>,
    busy: AtomicBool,
    cancel: Arc<AtomicBool>,
}

impl AccountApp {
    pub fn new(data_dir: std::path::PathBuf) -> Self {
        AccountApp {
            client: OnceLock::new(),
            data_dir,
            pending: Mutex::new(None),
            auth_url: Mutex::new(None),
            busy: AtomicBool::new(false),
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Da dang nhap va da xac minh voi may chu (che do tai khoan cua `guard`). Khong dung mang.
    pub fn is_signed_in(&self) -> bool {
        self.client().is_some_and(|c| c.state() == AccountState::SignedIn)
    }

    /// Client lease cho phien che do tai khoan. `None` khi chua cau hinh dich vu.
    pub fn lease_api(&self) -> Option<Arc<dyn rlt_account::LeaseApi>> {
        self.client().map(|c| c as Arc<dyn rlt_account::LeaseApi>)
    }

    pub(crate) fn api_base() -> Option<String> {
        let compiled = option_env!("RLT_ACCOUNT_API_BASE").map(str::to_string);
        let runtime = if cfg!(debug_assertions) { std::env::var("RLT_ACCOUNT_API_BASE").ok() } else { None };
        resolve_api_base(runtime, compiled, !cfg!(debug_assertions))
    }

    fn device_id(&self) -> String {
        let p = self.data_dir.join("account_device_id");
        if let Ok(s) = std::fs::read_to_string(&p) {
            let s = s.trim().to_string();
            if s.len() >= 16 && s.bytes().all(|b| b.is_ascii_hexdigit()) {
                return s;
            }
        }
        let mut b = [0u8; 16];
        let _ = getrandom::fill(&mut b);
        let id: String = b.iter().map(|x| format!("{x:02x}")).collect();
        let _ = std::fs::create_dir_all(&self.data_dir);
        let _ = std::fs::write(&p, &id);
        id
    }

    fn client(&self) -> Option<Arc<AccountClient>> {
        self.client
            .get_or_init(|| {
                let base = Self::api_base()?;
                let name = std::env::var("COMPUTERNAME")
                    .or_else(|_| std::env::var("HOSTNAME"))
                    .unwrap_or_else(|_| "This computer".into());
                let cfg = ClientConfig::new(&base, &self.device_id(), &name);
                let opener: Opener = Arc::new(|u: &str| rlt_platform::opener::open_uri(u));
                Some(Arc::new(AccountClient::new(cfg, crate::ai::secret_store(), opener)))
            })
            .clone()
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DeviceOut {
    pub device_id: String,
    pub name: String,
    pub current: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AccountStatusOut {
    pub configured: bool,
    pub state: String,
    pub email: Option<String>,
    pub plan: Option<String>,
    pub remaining_seconds: Option<i64>,
    /// `true` khi chua biet: cap lease that dang bi chan, goi tra phi chua mo.
    pub blocked_v1: bool,
    /// Dich vu dang tra khoa GIA (lease mo phong).
    pub simulated: bool,
    pub devices: Vec<DeviceOut>,
    /// Co mot phien cua dich vu dang chay (de hoi truoc khi dang xuat).
    pub active_lease: bool,
    pub signing_in: bool,
}

fn status_of(app: &AccountApp, c: Option<&Arc<AccountClient>>, view: Option<Value>) -> AccountStatusOut {
    let busy = app.busy.load(Ordering::SeqCst);
    let Some(c) = c else {
        return AccountStatusOut {
            configured: false,
            state: AccountState::SignedOut.as_str().into(),
            email: None,
            plan: None,
            remaining_seconds: None,
            blocked_v1: true,
            simulated: false,
            devices: vec![],
            active_lease: false,
            signing_in: false,
        };
    };
    let v = view.or_else(|| c.view());
    let get = |k: &str| v.as_ref().and_then(|v| v.get(k));
    AccountStatusOut {
        configured: true,
        state: c.state().as_str().into(),
        email: get("email").and_then(Value::as_str).map(String::from),
        plan: get("plan").and_then(Value::as_str).map(String::from),
        remaining_seconds: get("quota").and_then(|q| q.get("remaining_seconds")).and_then(Value::as_i64),
        blocked_v1: get("blocked_v1").and_then(Value::as_bool).unwrap_or(true),
        simulated: get("backend").and_then(Value::as_str) == Some("simulated"),
        devices: devices_of(get("devices")),
        active_lease: get("active_lease").and_then(Value::as_bool).unwrap_or(false),
        signing_in: busy,
    }
}

fn devices_of(v: Option<&Value>) -> Vec<DeviceOut> {
    v.and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .map(|d| DeviceOut {
                    device_id: d["device_id"].as_str().unwrap_or("").into(),
                    name: d["name"].as_str().unwrap_or("").into(),
                    current: d["current"].as_bool().unwrap_or(false),
                })
                .collect()
        })
        .unwrap_or_default()
}

fn err(e: AccountError) -> String {
    format!("account_{}", e.code())
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LoginOut {
    /// `signed_in` | `needs_terms` | `device_limit`
    pub result: String,
    pub terms_version: Option<String>,
    pub devices: Vec<DeviceOut>,
    pub created: bool,
    pub trial_granted_seconds: i64,
    pub status: AccountStatusOut,
}

struct Guard<'a>(&'a AtomicBool);
impl Drop for Guard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

fn require(app: &AccountApp) -> Res<Arc<AccountClient>> {
    app.client().ok_or_else(|| "account_not_configured".to_string())
}

fn begin(app: &AccountApp) -> Res<Guard<'_>> {
    if app.busy.swap(true, Ordering::SeqCst) {
        return Err("account_busy".into());
    }
    app.cancel.store(false, Ordering::SeqCst);
    Ok(Guard(&app.busy))
}

fn outcome(app: &AccountApp, c: &Arc<AccountClient>, o: LoginOutcome) -> LoginOut {
    let out = |result: &str, terms: Option<String>, devices: Vec<DeviceOut>, created, trial, view: Option<Value>| LoginOut {
        result: result.into(),
        terms_version: terms,
        devices,
        created,
        trial_granted_seconds: trial,
        status: status_of(app, Some(c), view),
    };
    match o {
        LoginOutcome::SignedIn { view, created, trial_granted_seconds } => {
            out("signed_in", None, vec![], created, trial_granted_seconds, Some(view))
        }
        LoginOutcome::NeedsTerms { terms_version, pending } => {
            *app.pending.lock().unwrap() = Some(pending);
            out("needs_terms", Some(terms_version), vec![], false, 0, None)
        }
        LoginOutcome::DeviceLimit { devices, pending } => {
            *app.pending.lock().unwrap() = Some(pending);
            out("device_limit", None, devices_of(Some(&devices)), false, 0, None)
        }
    }
}

// ---------------------------------------------------------------- lenh

/// Khong dung mang: chi doc trang thai da biet.
#[tauri::command]
pub fn account_status(s: State<'_, AccountApp>) -> AccountStatusOut {
    status_of(&s, s.client().as_ref(), None)
}

/// Hoi may chu anh chup moi nhat. Mat mang => giu anh chup cu, trang thai `signed_in_unverified`.
#[tauri::command]
pub async fn account_refresh(s: State<'_, AccountApp>) -> Res<AccountStatusOut> {
    let c = require(&s)?;
    if c.state() == AccountState::SignedOut {
        return Ok(status_of(&s, Some(&c), None));
    }
    let c2 = c.clone();
    let r = tauri::async_runtime::spawn_blocking(move || c2.refresh()).await.map_err(|_| "account_failed".to_string())?;
    match r {
        Ok(_) | Err(AccountError::Offline) | Err(AccountError::ReauthRequired) => Ok(status_of(&s, Some(&c), None)),
        Err(e) => Err(err(e)),
    }
}

/// Mo trinh duyet he thong, cho Google (toi da 5 phut), gui ID token cho dich vu.
#[tauri::command]
pub async fn account_sign_in(s: State<'_, AccountApp>) -> Res<LoginOut> {
    let c = require(&s)?;
    let _g = begin(&s)?;
    let c2 = c.clone();
    let flow = tauri::async_runtime::spawn_blocking(move || c2.start_login())
        .await
        .map_err(|_| "account_failed".to_string())?
        .map_err(err)?;
    *s.auth_url.lock().unwrap() = Some(flow.auth_url().to_string());
    let (c3, cancel) = (c.clone(), s.cancel.clone());
    let r = tauri::async_runtime::spawn_blocking(move || c3.complete_login(flow, &cancel))
        .await
        .map_err(|_| "account_failed".to_string());
    *s.auth_url.lock().unwrap() = None;
    Ok(outcome(&s, &c, r?.map_err(err)?))
}

/// Nut Huy: dung viec cho Google (<= 1 giay).
#[tauri::command]
pub fn account_sign_in_cancel(s: State<'_, AccountApp>) {
    s.cancel.store(true, Ordering::SeqCst);
}

/// Nut "Mo lai trang dang nhap": mo lai dung URL cua luot dang cho. Khong co luot nao thi tra `false`.
#[tauri::command]
pub fn account_sign_in_reopen(s: State<'_, AccountApp>) -> bool {
    match s.auth_url.lock().unwrap().clone() {
        Some(u) => rlt_platform::opener::open_uri(&u),
        None => false,
    }
}

/// Mo trang Google noi nguoi dung tu rut quyen cua ung dung. URL CO DINH (khong nhan tham so), Javis khong goi API revoke.
pub const GOOGLE_PERMISSIONS_URL: &str = "https://myaccount.google.com/connections";

#[tauri::command]
pub fn account_open_google_permissions() -> bool {
    rlt_platform::opener::open_uri(GOOGLE_PERMISSIONS_URL)
}

/// Tiep tuc sau `needs_terms` hoac `device_limit`. `replace_device_id`: may se bi go de nhuong cho may nay.
#[tauri::command]
pub async fn account_resume_login(
    s: State<'_, AccountApp>,
    accept_terms: bool,
    replace_device_id: Option<String>,
) -> Res<LoginOut> {
    let c = require(&s)?;
    let _g = begin(&s)?;
    let pending = s.pending.lock().unwrap().take().ok_or_else(|| "account_no_pending_login".to_string())?;
    let c2 = c.clone();
    let r = tauri::async_runtime::spawn_blocking(move || c2.resume_login(pending, accept_terms, replace_device_id.as_deref()))
        .await
        .map_err(|_| "account_failed".to_string())?;
    Ok(outcome(&s, &c, r.map_err(err)?))
}

/// Xoa ma cuc bo ngay (khong cho mang), roi bao may chu. KHONG goi Google revoke.
#[tauri::command]
pub async fn account_sign_out(s: State<'_, AccountApp>, all_devices: Option<bool>) -> Res<AccountStatusOut> {
    let c = require(&s)?;
    *s.pending.lock().unwrap() = None;
    let c2 = c.clone();
    tauri::async_runtime::spawn_blocking(move || c2.sign_out(all_devices.unwrap_or(false)))
        .await
        .map_err(|_| "account_failed".to_string())?
        .map_err(err)?;
    Ok(status_of(&s, Some(&c), None))
}

/// Xoa tai khoan: dang nhap Google lai (cung tai khoan) roi xoa phia dich vu. KHONG goi Google revoke.
#[tauri::command]
pub async fn account_delete(s: State<'_, AccountApp>) -> Res<AccountStatusOut> {
    let c = require(&s)?;
    let _g = begin(&s)?;
    let c2 = c.clone();
    let flow = tauri::async_runtime::spawn_blocking(move || c2.start_delete())
        .await
        .map_err(|_| "account_failed".to_string())?
        .map_err(err)?;
    *s.auth_url.lock().unwrap() = Some(flow.auth_url().to_string());
    let (c3, cancel) = (c.clone(), s.cancel.clone());
    let r = tauri::async_runtime::spawn_blocking(move || c3.complete_delete(flow, &cancel))
        .await
        .map_err(|_| "account_failed".to_string());
    *s.auth_url.lock().unwrap() = None;
    r?.map_err(err)?;
    Ok(status_of(&s, Some(&c), None))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> AccountApp {
        AccountApp::new(std::env::temp_dir().join(format!("rlt-acc-{}", std::process::id())))
    }

    #[test]
    fn not_configured_by_default_means_no_network_and_pending_plan() {
        let a = app();
        // Khong dat RLT_ACCOUNT_API_BASE luc build: man hinh hien "goi chua mo", khong goi mang.
        if AccountApp::api_base().is_none() {
            let st = status_of(&a, a.client().as_ref(), None);
            assert!(!st.configured);
            assert_eq!(st.state, "signed_out");
            assert!(st.blocked_v1);
            assert!(st.email.is_none());
        }
    }

    #[test]
    fn api_base_precedence_runtime_then_build_then_release_default() {
        let some = |s: &str| Some(s.to_string());
        // Ban phat hanh khong dat gi: dung mac dinh api.tapme.space.
        assert_eq!(resolve_api_base(None, None, true), some("https://api.tapme.space"));
        assert_eq!(resolve_api_base(None, some("   "), true), some("https://api.tapme.space"));
        // Bien luc build thang mac dinh.
        assert_eq!(resolve_api_base(None, some(" https://khac.example "), true), some("https://khac.example"));
        // Bien luc chay (debug) thang bien luc build.
        assert_eq!(resolve_api_base(some("http://127.0.0.1:8787"), some("https://khac.example"), false), some("http://127.0.0.1:8787"));
        // Ban debug khong co mac dinh: chua cau hinh thi khong goi mang.
        assert_eq!(resolve_api_base(None, None, false), None);
    }

    #[test]
    fn status_json_never_has_a_token_field() {
        let a = app();
        let st = status_of(&a, None, None);
        let j = serde_json::to_string(&st).unwrap();
        assert!(!j.to_lowercase().contains("token") && !j.contains("rltsess"));
    }

    #[test]
    fn command_list_is_exactly_the_account_surface() {
        assert_eq!(ACCOUNT_COMMANDS.len(), 9);
        assert!(ACCOUNT_COMMANDS.iter().all(|c| c.starts_with("account_")));
        assert!(!ACCOUNT_COMMANDS.iter().any(|c| c.contains("token") || c.contains("lease") || c.contains("revoke")));
    }

    #[test]
    fn every_account_command_is_in_the_manifest_and_main_capability_only() {
        let build = include_str!("../../build.rs");
        let main = include_str!("../../capabilities/main.json");
        for c in ACCOUNT_COMMANDS {
            assert!(build.contains(&format!("\"{c}\"")), "{c} thieu o build.rs");
            assert!(main.contains(&format!("\"allow-{}\"", c.replace('_', "-"))), "{c} thieu o main.json");
            for other in ["ask-ai", "overlay", "quick-toolbar", "quick-translate", "capture-overlay", "region-capture"] {
                let _ = other;
            }
        }
        for f in ["ask-ai", "overlay", "quick-toolbar", "quick-translate", "capture-overlay", "region-capture"] {
            let txt = std::fs::read_to_string(format!("{}/capabilities/{f}.json", env!("CARGO_MANIFEST_DIR"))).unwrap();
            assert!(!txt.contains("allow-account-"), "{f}.json khong duoc cap lenh tai khoan");
        }
    }

    #[test]
    fn device_id_is_stable_hex() {
        let a = app();
        let (x, y) = (a.device_id(), a.device_id());
        assert_eq!(x, y);
        assert!(x.len() == 32 && x.bytes().all(|b| b.is_ascii_hexdigit()));
    }

    #[test]
    fn device_list_marks_current() {
        let v: Value = serde_json::json!([{"device_id":"a","name":"A","current":true},{"device_id":"b","name":"B","current":false}]);
        let d = devices_of(Some(&v));
        assert_eq!(d.len(), 2);
        assert!(d[0].current && !d[1].current);
    }
}
