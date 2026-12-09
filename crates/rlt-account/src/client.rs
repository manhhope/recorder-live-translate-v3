use crate::oauth::{form, pkce_challenge, random_token, wait_for_code};
use crate::{AccountError, AccountState};
use reqwest::blocking::Client;
use rlt_secrets::{SecretKind, SecretStore, SecretValue};
use serde_json::{json, Value};
use std::net::TcpListener;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const GOOGLE_AUTH: &str = "https://accounts.google.com/o/oauth2/v2/auth";
/// Hang doi dang xuat chua gui duoc: thu lai toi da 7 ngay.
const SIGNOUT_RETRY_WINDOW: Duration = Duration::from_secs(7 * 24 * 3600);

/// Mo trinh duyet he thong; tra `false` khi that bai.
pub type Opener = Arc<dyn Fn(&str) -> bool + Send + Sync>;

#[derive(Clone)]
pub struct ClientConfig {
    /// Goc dich vu tai khoan, vd `https://account.example`.
    pub api_base: String,
    pub device_id: String,
    pub device_name: String,
    /// Nen tang (`windows` / `macos`) va phien ban app gui kem moi lease moi de may chu ap `required_min` (R93, 426).
    pub platform: String,
    pub app_version: String,
    /// Cho Google goi lai toi da (AC-B18.3: 5 phut).
    pub login_timeout: Duration,
    /// Thu lai khi dich vu tra 503 sau khi Google da chap nhan (AC-B22.3: 2, 4, 8 giay).
    pub retry_delays: Vec<Duration>,
}

impl ClientConfig {
    pub fn new(api_base: &str, device_id: &str, device_name: &str) -> Self {
        ClientConfig {
            api_base: api_base.trim_end_matches('/').into(),
            device_id: device_id.into(),
            device_name: device_name.into(),
            platform: if cfg!(target_os = "macos") { "macos" } else if cfg!(target_os = "windows") { "windows" } else { "other" }.into(),
            app_version: env!("CARGO_PKG_VERSION").into(),
            login_timeout: Duration::from_secs(300),
            retry_delays: vec![Duration::from_secs(2), Duration::from_secs(4), Duration::from_secs(8)],
        }
    }
}

/// Mot luot dang nhap dang cho Google. Giu cong loopback; tha ra la dong cong.
pub struct LoginFlow {
    auth_url: String,
    listener: TcpListener,
    verifier: String,
    state: String,
    nonce: String,
    redirect_uri: String,
}

impl LoginFlow {
    /// Trang dang nhap Google (cho nut "Mo lai trang dang nhap").
    pub fn auth_url(&self) -> &str {
        &self.auth_url
    }
}

/// ID token da lay duoc nhung may chu can them buoc (dieu khoan / thay thiet bi). Chi o bo nho.
pub struct PendingLogin {
    id_token: String,
    nonce: String,
    /// Phien ban dieu khoan may chu vua yeu cau chap nhan (rong neu chua biet).
    terms_version: String,
}

impl std::fmt::Debug for PendingLogin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PendingLogin(..)")
    }
}

#[derive(Debug)]
pub enum LoginOutcome {
    SignedIn { view: Value, created: bool, trial_granted_seconds: i64 },
    NeedsTerms { terms_version: String, pending: PendingLogin },
    DeviceLimit { devices: Value, pending: PendingLogin },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignOutResult {
    /// May chu da xac nhan thu hoi phien. `false` = da xep hang thu lai.
    pub server_confirmed: bool,
}

struct Inner {
    state: AccountState,
    view: Option<Value>,
    pending_signouts: Vec<(String, Instant)>,
}

pub struct AccountClient {
    cfg: ClientConfig,
    secrets: Arc<dyn SecretStore>,
    opener: Opener,
    http: Client,
    inner: Mutex<Inner>,
}

/// Ban phat hanh chi noi chuyen voi dich vu tai khoan qua HTTPS; HTTP thuong chi cho ban debug (kiem thu, may cuc bo).
fn api_base_allowed(base: &str, debug: bool) -> bool {
    base.starts_with("https://") || (debug && base.starts_with("http://"))
}

/// Loi tu `/v1/auth/google/exchange`. May chu khong chua bi mat trong thong bao; ta chi doc ma on dinh.
fn exchange_error(status: u16, v: &Value) -> AccountError {
    match (status, v["error"].as_str().unwrap_or("")) {
        (400, "invalid_grant") | (400, "invalid_request") => AccountError::Denied,
        (503, "idp_not_configured") | (502, "idp_client_rejected") => AccountError::Config,
        (503, _) => AccountError::ServiceDown,
        (s, _) => AccountClient::server_err(s, v),
    }
}

fn transport(e: &reqwest::Error) -> AccountError {
    if e.is_connect() || e.is_timeout() || e.is_request() {
        AccountError::Offline
    } else {
        AccountError::ServiceDown
    }
}

impl AccountClient {
    pub fn new(cfg: ClientConfig, secrets: Arc<dyn SecretStore>, opener: Opener) -> Self {
        let http = Client::builder()
            .connect_timeout(Duration::from_secs(8))
            .timeout(Duration::from_secs(20))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .expect("http client");
        let has = secrets.exists(SecretKind::SessionToken).unwrap_or(false);
        AccountClient {
            cfg,
            secrets,
            opener,
            http,
            inner: Mutex::new(Inner {
                state: if has { AccountState::SignedInUnverified } else { AccountState::SignedOut },
                view: None,
                pending_signouts: Vec::new(),
            }),
        }
    }

    pub fn state(&self) -> AccountState {
        self.inner.lock().unwrap().state
    }

    /// Anh chup tai khoan gan nhat lay duoc tu may chu (khong chua ma phien).
    pub fn view(&self) -> Option<Value> {
        self.inner.lock().unwrap().view.clone()
    }

    fn set(&self, state: AccountState, view: Option<Value>) {
        let mut g = self.inner.lock().unwrap();
        g.state = state;
        if view.is_some() || state == AccountState::SignedOut {
            g.view = view;
        }
    }

    fn token(&self) -> Option<String> {
        self.secrets
            .get(SecretKind::SessionToken)
            .ok()
            .flatten()
            .map(|v| v.expose().to_string())
            .filter(|t| !t.is_empty())
    }

    // ------------------------------------------------------------ HTTP toi dich vu cua ta

    fn call(&self, method: &str, path: &str, bearer: Option<&str>, body: Option<Value>) -> Result<(u16, Value), AccountError> {
        let url = format!("{}{path}", self.cfg.api_base);
        let mut rb = if method == "GET" { self.http.get(&url) } else { self.http.post(&url) };
        if let Some(t) = bearer {
            rb = rb.bearer_auth(t);
        }
        if method != "GET" {
            rb = rb
                .header("Content-Type", "application/json")
                .body(body.unwrap_or_else(|| json!({})).to_string());
        }
        let resp = rb.send().map_err(|e| transport(&e))?;
        let status = resp.status().as_u16();
        let v: Value = resp.text().ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
        Ok((status, v))
    }

    fn server_err(status: u16, v: &Value) -> AccountError {
        let code = v.get("error").and_then(Value::as_str).unwrap_or("unknown").to_string();
        match code.as_str() {
            "email_unverified" => AccountError::EmailUnverified,
            "account_locked" => AccountError::Locked,
            "wrong_account" => AccountError::WrongAccount,
            "session_invalid" | "session_expired" | "reauth_required" => AccountError::ReauthRequired,
            _ => AccountError::Server { status, code },
        }
    }

    /// Goi co ma phien. 401 phien het han: xoa ma cuc bo, chuyen `ReauthRequired`. Mat mang: giu ma, `SignedInUnverified`.
    fn authed(&self, method: &str, path: &str, body: Option<Value>) -> Result<Value, AccountError> {
        let tok = self.token().ok_or(AccountError::NotSignedIn)?;
        match self.call(method, path, Some(&tok), body) {
            Ok((200, v)) => Ok(v),
            Ok((401, _)) => {
                let _ = self.secrets.delete(SecretKind::SessionToken);
                self.set(AccountState::ReauthRequired, None);
                Err(AccountError::ReauthRequired)
            }
            Ok((s, v)) => Err(Self::server_err(s, &v)),
            Err(e) => {
                if self.state() == AccountState::SignedIn {
                    self.set(AccountState::SignedInUnverified, None);
                }
                Err(e)
            }
        }
    }

    /// Nhu `authed` nhung tra MOI trang thai (kem than loi) cho noi goi tu xu ly; 401 van xoa phien.
    pub(crate) fn authed_full(&self, method: &str, path: &str, body: Option<Value>) -> Result<(u16, Value), AccountError> {
        let tok = self.token().ok_or(AccountError::NotSignedIn)?;
        match self.call(method, path, Some(&tok), body) {
            Ok((401, _)) => {
                let _ = self.secrets.delete(SecretKind::SessionToken);
                self.set(AccountState::ReauthRequired, None);
                Err(AccountError::ReauthRequired)
            }
            Ok(r) => Ok(r),
            Err(e) => {
                if self.state() == AccountState::SignedIn {
                    self.set(AccountState::SignedInUnverified, None);
                }
                Err(e)
            }
        }
    }

    // ------------------------------------------------------------ dang nhap

    /// Buoc 1: xin nonce (kiem tra co mang, AC-B22.1), dung URL Google, bind loopback, mo trinh duyet.
    pub fn start_login(&self) -> Result<LoginFlow, AccountError> {
        if !api_base_allowed(&self.cfg.api_base, cfg!(debug_assertions)) {
            return Err(AccountError::Config);
        }
        let (status, n) = self.call("POST", "/v1/auth/nonce", None, None)?;
        if status != 200 {
            return Err(if status == 503 { AccountError::Config } else { Self::server_err(status, &n) });
        }
        let nonce = n["nonce"].as_str().ok_or(AccountError::Config)?.to_string();
        let client_id = n["client_id"].as_str().filter(|s| !s.is_empty()).ok_or(AccountError::Config)?.to_string();
        // Dia chi IdP gia chi duoc theo khi ban debug VA may chu bao `fake_idp`: ban phat hanh luon dung Google that.
        let fake = cfg!(debug_assertions) && n["fake_idp"].as_bool() == Some(true);
        let auth_ep = if fake { format!("{}/fake-google/authorize", self.cfg.api_base) } else { GOOGLE_AUTH.to_string() };
        let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(|_| AccountError::Config)?;
        let port = listener.local_addr().map_err(|_| AccountError::Config)?.port();
        let redirect_uri = format!("http://127.0.0.1:{port}/callback");
        let verifier = random_token(48)?;
        let state = random_token(24)?;
        let q = form(&[
            ("client_id", &client_id),
            ("redirect_uri", &redirect_uri),
            ("response_type", "code"),
            ("scope", "openid email"),
            ("code_challenge", &pkce_challenge(&verifier)),
            ("code_challenge_method", "S256"),
            ("state", &state),
            ("nonce", &nonce),
            ("prompt", "select_account"),
        ]);
        let auth_url = format!("{auth_ep}?{q}");
        if !(self.opener)(&auth_url) {
            return Err(AccountError::BrowserFailed);
        }
        Ok(LoginFlow { auth_url, listener, verifier, state, nonce, redirect_uri })
    }

    /// Mo lai trang dang nhap (nut `auth.google.reopen`).
    pub fn reopen(&self, flow: &LoginFlow) -> bool {
        (self.opener)(&flow.auth_url)
    }

    /// Cho Google goi lai, roi nho MAY CHU doi `code` lay ID token (app khong goi diem token cua Google va khong giu bi mat nao).
    /// Dong cong loopback ngay khi co `code`. Khong thu lai: `code` chi dung duoc mot lan.
    fn id_token_from(&self, flow: LoginFlow, cancel: &AtomicBool) -> Result<(String, String), AccountError> {
        let code = wait_for_code(&flow.listener, &flow.state, self.cfg.login_timeout, cancel)?;
        let LoginFlow { listener, verifier, nonce, redirect_uri, .. } = flow;
        drop(listener);
        let body = json!({"code": code, "code_verifier": verifier, "redirect_uri": redirect_uri, "nonce": nonce});
        let (status, v) = self.call("POST", "/v1/auth/google/exchange", None, Some(body))?;
        if status != 200 {
            return Err(exchange_error(status, &v));
        }
        let id = v["id_token"].as_str().filter(|s| !s.is_empty()).ok_or(AccountError::Denied)?;
        Ok((id.to_string(), nonce))
    }

    /// Buoc 2: cho Google, gui ID token cho may chu (thu lai 503 theo AC-B22.3), luu ma phien.
    pub fn complete_login(&self, flow: LoginFlow, cancel: &AtomicBool) -> Result<LoginOutcome, AccountError> {
        let (id_token, nonce) = self.id_token_from(flow, cancel)?;
        self.post_login(PendingLogin { id_token, nonce, terms_version: String::new() }, false, None)
    }

    /// Tiep tuc sau `NeedsTerms` / `DeviceLimit`: dung lai ID token da giu trong bo nho.
    pub fn resume_login(&self, pending: PendingLogin, accept_terms: bool, replace_device_id: Option<&str>) -> Result<LoginOutcome, AccountError> {
        self.post_login(pending, accept_terms, replace_device_id)
    }

    fn post_login(&self, mut pending: PendingLogin, accept_terms: bool, replace: Option<&str>) -> Result<LoginOutcome, AccountError> {
        let mut body = json!({
            "id_token": pending.id_token, "nonce": pending.nonce,
            "device_id": self.cfg.device_id, "device_name": self.cfg.device_name,
            "accept_terms": accept_terms,
        });
        if accept_terms && !pending.terms_version.is_empty() {
            body["terms_version"] = json!(pending.terms_version);
        }
        if let Some(r) = replace {
            body["replace_device_id"] = json!(r);
        }
        let (status, v) = self.post_with_retry("/v1/auth/google", None, &body)?;
        match (status, v["status"].as_str()) {
            (200, Some("ok")) => {
                let tok = v["session_token"].as_str().ok_or(AccountError::Config)?;
                self.secrets.set(SecretKind::SessionToken, &SecretValue::new(tok)).map_err(|_| AccountError::Secret)?;
                let view = v["account"].clone();
                self.set(AccountState::SignedIn, Some(view.clone()));
                Ok(LoginOutcome::SignedIn {
                    view,
                    created: v["created"].as_bool().unwrap_or(false),
                    trial_granted_seconds: v["trial_granted_seconds"].as_i64().unwrap_or(0),
                })
            }
            (200, Some("terms_required")) => {
                let terms_version: String = v["terms_version"].as_str().unwrap_or("").into();
                pending.terms_version = terms_version.clone();
                Ok(LoginOutcome::NeedsTerms { terms_version, pending })
            }
            (409, _) if v["error"] == "device_limit" => Ok(LoginOutcome::DeviceLimit { devices: v["devices"].clone(), pending }),
            (s, _) => Err(Self::server_err(s, &v)),
        }
    }

    /// POST co thu lai khi dich vu tra 503 hoac mat ket noi SAU khi Google da chap nhan (AC-B22.3).
    fn post_with_retry(&self, path: &str, bearer: Option<&str>, body: &Value) -> Result<(u16, Value), AccountError> {
        let mut delays = self.cfg.retry_delays.clone().into_iter();
        loop {
            let r = self.call("POST", path, bearer, Some(body.clone()));
            let transient = matches!(&r, Ok((503, _)) | Err(_));
            if !transient {
                return r;
            }
            match delays.next() {
                Some(d) => std::thread::sleep(d),
                None => return Err(AccountError::ServiceDown),
            }
        }
    }

    // ------------------------------------------------------------ lease

    /// Xin lease moi. Luon gui `platform` + `app_version` de may chu chan duoi `required_min` bang
    /// `426 app_update_required` (loi tra ve la `AccountError::Server { status: 426, .. }`).
    pub fn start_lease(&self, request_id: &str) -> Result<Value, AccountError> {
        let body = json!({"request_id": request_id, "platform": self.cfg.platform, "app_version": self.cfg.app_version});
        self.authed("POST", "/v1/lease", Some(body))
    }

    // ------------------------------------------------------------ phien

    /// Lam moi anh chup tai khoan (hang, thiet bi, co `blocked_v1`). Mat mang: `SignedInUnverified`.
    pub fn refresh(&self) -> Result<Value, AccountError> {
        let v = self.authed("GET", "/v1/account", None)?;
        self.set(AccountState::SignedIn, Some(v.clone()));
        Ok(v)
    }

    /// Go mot thiet bi khac khoi tai khoan (de nhuong cho thiet bi thu 6).
    pub fn remove_device(&self, device_id: &str) -> Result<(), AccountError> {
        self.authed("POST", "/v1/devices/remove", Some(json!({"device_id": device_id}))).map(|_| ())
    }

    // ------------------------------------------------------------ dang xuat

    /// Xoa ma cuc bo TRUOC (<= 1 giay, khong cho mang), roi bao may chu. KHONG goi Google (AC-B20.3).
    pub fn sign_out(&self, all_devices: bool) -> Result<SignOutResult, AccountError> {
        let token = self.token();
        self.secrets.delete(SecretKind::SessionToken).map_err(|_| AccountError::Secret)?;
        self.set(AccountState::SignedOut, None);
        let Some(token) = token else {
            return Ok(SignOutResult { server_confirmed: true });
        };
        let confirmed = self.send_signout(&token, all_devices);
        if !confirmed {
            self.inner.lock().unwrap().pending_signouts.push((token, Instant::now()));
        }
        Ok(SignOutResult { server_confirmed: confirmed })
    }

    fn send_signout(&self, token: &str, all: bool) -> bool {
        // 401 nghia la phien da het hieu luc phia may chu: coi nhu da xong.
        matches!(self.call("POST", "/v1/auth/signout", Some(token), Some(json!({"all_devices": all}))), Ok((200 | 401, _)))
    }

    /// Thu lai cac lan dang xuat chua gui duoc; bo cac muc qua 7 ngay. Tra so muc con ton.
    pub fn flush_pending_signouts(&self) -> usize {
        let items: Vec<(String, Instant)> = std::mem::take(&mut self.inner.lock().unwrap().pending_signouts);
        let mut keep = Vec::new();
        for (tok, at) in items {
            if at.elapsed() > SIGNOUT_RETRY_WINDOW {
                continue;
            }
            if !self.send_signout(&tok, false) {
                keep.push((tok, at));
            }
        }
        let mut g = self.inner.lock().unwrap();
        let n = keep.len();
        g.pending_signouts.extend(keep);
        n
    }

    // ------------------------------------------------------------ xoa tai khoan

    /// Buoc 1 cua xoa tai khoan: dang nhap Google lai (AC-B23).
    pub fn start_delete(&self) -> Result<LoginFlow, AccountError> {
        if self.token().is_none() {
            return Err(AccountError::NotSignedIn);
        }
        self.start_login()
    }

    /// Buoc 2: xac nhan dung tai khoan roi xoa. Khong goi revoke cua Google (AC-B23.5).
    pub fn complete_delete(&self, flow: LoginFlow, cancel: &AtomicBool) -> Result<(), AccountError> {
        let (id_token, nonce) = self.id_token_from(flow, cancel)?;
        let tok = self.token().ok_or(AccountError::NotSignedIn)?;
        let body = json!({"intent": "delete_reauth", "id_token": id_token, "nonce": nonce});
        let (status, v) = self.post_with_retry("/v1/auth/google", Some(&tok), &body)?;
        if status != 200 {
            return Err(Self::server_err(status, &v));
        }
        self.authed("POST", "/v1/account/delete", Some(json!({})))?;
        let _ = self.secrets.delete(SecretKind::SessionToken);
        self.set(AccountState::SignedOut, None);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_builds_only_talk_https() {
        assert!(api_base_allowed("https://account.example", false));
        assert!(!api_base_allowed("http://account.example", false));
        assert!(!api_base_allowed("http://127.0.0.1:8787", false));
        assert!(api_base_allowed("http://127.0.0.1:8787", true));
        assert!(!api_base_allowed("ftp://x", true));
    }

    #[test]
    fn exchange_errors_map_to_stable_codes() {
        let e = |s, c: &str| exchange_error(s, &json!({"error": c}));
        assert_eq!(e(400, "invalid_grant"), AccountError::Denied);
        assert_eq!(e(503, "idp_not_configured"), AccountError::Config);
        assert_eq!(e(502, "idp_client_rejected"), AccountError::Config);
        assert_eq!(e(503, "idp_unavailable"), AccountError::ServiceDown);
        assert_eq!(e(429, "too_many_attempts"), AccountError::Server { status: 429, code: "too_many_attempts".into() });
    }

    /// Loi that tren may chu thu nghiem: email ngoai danh sach cho phep bi tu choi 403. Ma nay phai ra den giao dien dung chu
    /// `account_server_email_not_allowed` (xem `src/lib/account-ui.ts`), neu khong nguoi dung chi thay thong bao chung.
    #[test]
    fn email_outside_test_list_keeps_a_stable_code_for_the_ui() {
        let e = AccountClient::server_err(403, &json!({"error": "email_not_allowed"}));
        assert_eq!(e, AccountError::Server { status: 403, code: "email_not_allowed".into() });
        assert_eq!(e.code(), "server_email_not_allowed");
    }
}
