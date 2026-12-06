//! App -> may chu tai khoan -> Google GIA: app chi gui `code` + `code_verifier` + `redirect_uri` len may chu;
//! chinh may chu doi code (kem bi mat OAuth) o diem token. Khong mang that, khong Google that.

#[path = "../../../server/tests/common/mock_google.rs"]
mod mock_google;

use mock_google::{Mint, Mock, GOOD_CODE, RIGHT_SECRET};
use reqwest::blocking::Client;
use rlt_account::{AccountClient, AccountError, AccountState, ClientConfig, LoginOutcome, Opener};
use rlt_account_server::http::{serve, ServerHandle};
use rlt_account_server::{Clock, Service};
use rlt_secrets::{InMemorySecretStore, SecretKind, SecretStore};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;

struct Rig {
    mock: Mock,
    _srv: ServerHandle,
    base: String,
    count: Arc<dyn Fn(&str) -> i64>,
}

fn rig(secret: Option<&str>) -> Rig {
    let clock = Clock::system();
    let c2 = clock.clone();
    let mock = mock_google::start(move || c2.now());
    let cfg = mock_google::config(secret, &mock.url);
    let svc = Arc::new(Service::in_memory(cfg, clock).with_jwks(mock_google::jwks()));
    let srv = serve(svc.clone(), "127.0.0.1:0", None).unwrap();
    let base = srv.url();
    let count: Arc<dyn Fn(&str) -> i64> =
        Arc::new(move |t| svc.with_db(|c| c.query_row(&format!("SELECT COUNT(*) FROM {t}"), [], |r| r.get(0)).unwrap()));
    Rig { mock, _srv: srv, base, count }
}

/// Trinh duyet gia: doc `redirect_uri`, `state`, `nonce` tu URL Google THAT, roi goi lai loopback cua app voi `code`.
fn browser(mock_nonce: Arc<std::sync::Mutex<String>>, code: &'static str) -> Opener {
    Arc::new(move |auth_url: &str| {
        let u = url::Url::parse(auth_url).unwrap();
        assert_eq!(u.host_str(), Some("accounts.google.com"), "ban that phai di den Google that");
        let q = |k: &str| u.query_pairs().find(|(a, _)| a == k).unwrap().1.into_owned();
        *mock_nonce.lock().unwrap() = q("nonce");
        let back = format!("{}?code={code}&state={}", q("redirect_uri"), q("state"));
        std::thread::spawn(move || {
            let _ = Client::new().get(back).send();
        });
        true
    })
}

fn client(r: &Rig, code: &'static str) -> (AccountClient, Arc<InMemorySecretStore>) {
    let st = Arc::new(InMemorySecretStore::new());
    let mut c = ClientConfig::new(&r.base, "dev-a", "May dev-a");
    c.login_timeout = Duration::from_secs(10);
    c.retry_delays = vec![Duration::from_millis(10); 3];
    (AccountClient::new(c, st.clone(), browser(r.mock.nonce.clone(), code)), st)
}

fn go(c: &AccountClient) -> Result<LoginOutcome, AccountError> {
    let flow = c.start_login()?;
    match c.complete_login(flow, &AtomicBool::new(false))? {
        LoginOutcome::NeedsTerms { pending, .. } => c.resume_login(pending, true, None),
        o => Ok(o),
    }
}

#[test]
fn client_sends_code_to_our_server_which_exchanges_it_with_the_secret() {
    let r = rig(Some(RIGHT_SECRET));
    let (c, st) = client(&r, GOOD_CODE);
    let out = go(&c).expect("dang nhap");
    assert!(matches!(out, LoginOutcome::SignedIn { created: true, .. }), "{out:?}");
    assert_eq!(c.state(), AccountState::SignedIn);
    assert!(st.exists(SecretKind::SessionToken).unwrap());
    assert_eq!((r.count)("account"), 1);
    // Google chi thay MOT lan doi code, kem bi mat ma chi may chu co. App khong co bi mat de gui.
    assert_eq!(r.mock.hits.lock().unwrap().len(), 1);
    assert_eq!(r.mock.secret_seen(0), RIGHT_SECRET);
    let hits = r.mock.hits.lock().unwrap();
    let get = |k: &str| hits[0].iter().find(|(a, _)| a == k).map(|(_, v)| v.clone()).unwrap_or_default();
    assert_eq!(get("code"), GOOD_CODE);
    assert!(get("redirect_uri").starts_with("http://127.0.0.1:") && get("redirect_uri").ends_with("/callback"));
    assert_eq!(get("code_verifier").len(), 64);
}

#[test]
fn wrong_code_is_denied_and_creates_no_account() {
    let r = rig(Some(RIGHT_SECRET));
    let (c, st) = client(&r, "4/0AMaSai");
    assert_eq!(go(&c).unwrap_err(), AccountError::Denied);
    assert_eq!(c.state(), AccountState::SignedOut);
    assert!(!st.exists(SecretKind::SessionToken).unwrap());
    assert_eq!((r.count)("account"), 0);
}

#[test]
fn wrong_server_secret_is_a_config_error_for_the_app_and_leaks_nothing() {
    let r = rig(Some("GOCSPX-sai-bi-mat-9999"));
    let (c, _) = client(&r, GOOD_CODE);
    let e = go(&c).unwrap_err();
    assert_eq!(e, AccountError::Config);
    assert!(!format!("{e:?} {e}").contains("9999"));
}

#[test]
fn missing_server_secret_refuses_to_start_login() {
    let r = rig(None);
    let (c, _) = client(&r, GOOD_CODE);
    assert_eq!(c.start_login().err(), Some(AccountError::Config));
    assert_eq!(r.mock.hits.lock().unwrap().len(), 0);
}

#[test]
fn token_with_wrong_audience_never_signs_the_app_in() {
    let r = rig(Some(RIGHT_SECRET));
    *r.mock.mint.lock().unwrap() = Mint::WrongAud;
    let (c, st) = client(&r, GOOD_CODE);
    assert!(matches!(go(&c), Err(AccountError::Server { status: 401, .. })));
    assert!(!st.exists(SecretKind::SessionToken).unwrap());
    assert_eq!((r.count)("account"), 0);
}
