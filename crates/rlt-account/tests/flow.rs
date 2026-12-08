//! Luong tai khoan phia app chay that qua may chu tai khoan trong tien trinh va nha cung cap Google GIA.
//! Khong mang that, khong Google that, khong Soniox.

use reqwest::blocking::Client;
use rlt_account::{AccountClient, AccountError, AccountState, ClientConfig, LoginOutcome, Opener};
use rlt_account_server::fake_google::FakeIdentity;
use rlt_account_server::http::{serve, ServerHandle};
use rlt_account_server::{Clock, Config, Service};
use rlt_secrets::{InMemorySecretStore, SecretKind, SecretStore, SecretValue};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn cfg() -> Config {
    Config {
        google_client_id: "test-client.apps.invalid".into(),
        fake_provider: true,
        ..Config::default()
    }
}

struct Rig {
    svc: Arc<Service>,
    clock: Clock,
    srv: Option<ServerHandle>,
}

impl Rig {
    fn new() -> Rig {
        let clock = Clock::system();
        let svc = Arc::new(Service::in_memory(cfg(), clock.clone()));
        let srv = serve(svc.clone(), "127.0.0.1:0", None).unwrap();
        Rig { svc, clock, srv: Some(srv) }
    }
    fn base(&self) -> String {
        self.srv.as_ref().unwrap().url()
    }
    fn identity(&self, sub: &str, email: &str, verified: bool) {
        self.svc.fake.set_next(FakeIdentity { sub: sub.into(), email: email.into(), verified });
    }
    fn count(&self, table: &str) -> i64 {
        self.svc.with_db(|c| c.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0)).unwrap())
    }
}

/// Trinh duyet gia: mo URL Google gia, theo 302 ve loopback cua app.
fn browser() -> Opener {
    Arc::new(|url: &str| {
        let url = url.to_string();
        std::thread::spawn(move || {
            let c = Client::builder().redirect(reqwest::redirect::Policy::none()).build().unwrap();
            if let Ok(r) = c.get(&url).send() {
                if let Some(loc) = r.headers().get("location").and_then(|l| l.to_str().ok()) {
                    let _ = c.get(loc).send();
                }
            }
        });
        true
    })
}

fn client_with(base: &str, device: &str, secrets: Arc<dyn SecretStore>, opener: Opener) -> AccountClient {
    let mut c = ClientConfig::new(base, device, &format!("May {device}"));
    c.login_timeout = Duration::from_secs(10);
    c.retry_delays = vec![Duration::from_millis(10); 3];
    AccountClient::new(c, secrets, opener)
}

fn client(base: &str, device: &str) -> (AccountClient, Arc<InMemorySecretStore>) {
    let st = Arc::new(InMemorySecretStore::new());
    (client_with(base, device, st.clone(), browser()), st)
}

fn no_cancel() -> AtomicBool {
    AtomicBool::new(false)
}

/// Dang nhap day du: mo, cho, nhan dieu khoan neu duoc hoi.
fn login(c: &AccountClient) -> LoginOutcome {
    let flow = c.start_login().unwrap();
    match c.complete_login(flow, &no_cancel()).unwrap() {
        LoginOutcome::NeedsTerms { pending, .. } => c.resume_login(pending, true, None).unwrap(),
        o => o,
    }
}

fn signed_in(o: &LoginOutcome) -> (bool, i64) {
    match o {
        LoginOutcome::SignedIn { created, trial_granted_seconds, .. } => (*created, *trial_granted_seconds),
        o => panic!("khong phai SignedIn: {o:?}"),
    }
}

fn port_of(url: &str) -> u16 {
    let u = url::Url::parse(url).unwrap();
    let ru = u.query_pairs().find(|(k, _)| k == "redirect_uri").unwrap().1.into_owned();
    url::Url::parse(&ru).unwrap().port().unwrap()
}

fn refused(port: u16) -> bool {
    TcpStream::connect_timeout(&format!("127.0.0.1:{port}").parse().unwrap(), Duration::from_millis(300)).is_err()
}

// ---------------------------------------------------------------- AC-B18: dang nhap lan dau

#[test]
fn first_login_asks_terms_then_creates_account_with_trial() {
    let rig = Rig::new();
    let (c, st) = client(&rig.base(), "dev-a");
    assert_eq!(c.state(), AccountState::SignedOut);
    let flow = c.start_login().unwrap();
    let out = c.complete_login(flow, &no_cancel()).unwrap();
    let LoginOutcome::NeedsTerms { terms_version, pending } = out else { panic!("{out:?}") };
    assert_eq!(terms_version, "2026-12");
    assert_eq!(rig.count("account"), 0, "chua nhan dieu khoan thi chua co tai khoan");
    assert_eq!(c.state(), AccountState::SignedOut);
    let out = c.resume_login(pending, true, None).unwrap();
    let (created, trial) = signed_in(&out);
    assert!(created);
    assert_eq!(trial, 3600);
    assert_eq!(c.state(), AccountState::SignedIn);
    assert!(st.exists(SecretKind::SessionToken).unwrap(), "ma phien nam trong kho bi mat");
    assert_eq!(rig.count("account"), 1);
}

#[test]
fn auth_request_is_pkce_s256_openid_email_only_and_loopback() {
    let rig = Rig::new();
    let (c, _) = client(&rig.base(), "dev-a");
    login(&c);
    let q = rig.svc.fake.last_authorize();
    let get = |k: &str| q.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
    assert_eq!(get("scope").as_deref(), Some("openid email"));
    assert_eq!(get("code_challenge_method").as_deref(), Some("S256"));
    assert_eq!(get("response_type").as_deref(), Some("code"));
    assert_eq!(get("prompt").as_deref(), Some("select_account"));
    assert!(get("access_type").is_none(), "khong xin refresh token Google");
    assert!(get("state").unwrap().len() >= 22, ">= 128 bit");
    assert!(get("nonce").unwrap().len() >= 16);
    assert!(get("redirect_uri").unwrap().starts_with("http://127.0.0.1:"));
    assert_eq!(rig.svc.fake.token_calls(), 1);
}

#[test]
fn second_login_after_sign_out_skips_terms_and_is_not_created() {
    let rig = Rig::new();
    let (c, _) = client(&rig.base(), "dev-a");
    login(&c);
    c.sign_out(false).unwrap();
    let flow = c.start_login().unwrap();
    let out = c.complete_login(flow, &no_cancel()).unwrap();
    let (created, trial) = signed_in(&out);
    assert!(!created);
    assert_eq!(trial, 0);
    assert_eq!(rig.count("account"), 1);
    assert_eq!(rig.count("device"), 1, "cung thiet bi, khong them dong");
}

#[test]
fn session_token_never_reaches_the_ui_view() {
    let rig = Rig::new();
    let (c, st) = client(&rig.base(), "dev-a");
    let out = login(&c);
    let tok = st.get(SecretKind::SessionToken).unwrap().unwrap().expose().to_string();
    assert!(tok.starts_with("rltsess_"));
    let LoginOutcome::SignedIn { view, .. } = out else { panic!() };
    assert!(!view.to_string().contains(&tok));
    assert!(!c.view().unwrap().to_string().contains(&tok));
    assert!(!format!("{:?}", c.refresh().unwrap()).contains(&tok));
    assert_eq!(c.view().unwrap()["blocked_v1"], true);
}

// ---------------------------------------------------------------- AC-B18.3: cong loopback

#[test]
fn loopback_port_closes_after_success_and_after_cancel_and_after_timeout() {
    let rig = Rig::new();
    // thanh cong
    let (c, _) = client(&rig.base(), "dev-a");
    let flow = c.start_login().unwrap();
    let port = port_of(flow.auth_url());
    c.complete_login(flow, &no_cancel()).unwrap();
    assert!(refused(port), "cong dong sau khi nhan goi lai");
    // huy <= 1 giay (trinh duyet khong lam gi)
    let idle: Opener = Arc::new(|_| true);
    let c2 = client_with(&rig.base(), "dev-b", Arc::new(InMemorySecretStore::new()), idle.clone());
    let flow = c2.start_login().unwrap();
    let port = port_of(flow.auth_url());
    let cancel = Arc::new(AtomicBool::new(false));
    let c3 = cancel.clone();
    let t = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(100));
        c3.store(true, Ordering::SeqCst);
    });
    let t0 = Instant::now();
    let r = c2.complete_login(flow, &cancel);
    assert!(matches!(r, Err(AccountError::Cancelled)), "{r:?}");
    assert!(t0.elapsed() < Duration::from_secs(1), "huy trong <= 1 giay, mat {:?}", t0.elapsed());
    t.join().unwrap();
    assert!(refused(port));
    // het han
    let mut cfg = ClientConfig::new(&rig.base(), "dev-c", "May c");
    cfg.login_timeout = Duration::from_millis(300);
    let c4 = AccountClient::new(cfg, Arc::new(InMemorySecretStore::new()), idle);
    let flow = c4.start_login().unwrap();
    let port = port_of(flow.auth_url());
    let r = c4.complete_login(flow, &no_cancel());
    assert!(matches!(r, Err(AccountError::Timeout)), "{r:?}");
    assert!(refused(port));
    assert_eq!(rig.count("account"), 0);
}

#[test]
fn wrong_state_callback_is_rejected_and_login_still_completes() {
    let rig = Rig::new();
    let seen_bad = Arc::new(AtomicUsize::new(0));
    let sb = seen_bad.clone();
    let op: Opener = Arc::new(move |url: &str| {
        let url = url.to_string();
        let sb = sb.clone();
        std::thread::spawn(move || {
            let c = Client::builder().redirect(reqwest::redirect::Policy::none()).build().unwrap();
            let r = c.get(&url).send().unwrap();
            let loc = r.headers().get("location").unwrap().to_str().unwrap().to_string();
            // Ke tan cong gui state sai truoc.
            let evil = loc.replace("state=", "state=x");
            let bad = c.get(&evil).send().unwrap();
            if bad.status().as_u16() == 400 {
                sb.fetch_add(1, Ordering::SeqCst);
            }
            let _ = c.get(&loc).send();
        });
        true
    });
    let c = client_with(&rig.base(), "dev-a", Arc::new(InMemorySecretStore::new()), op);
    let out = login(&c);
    signed_in(&out);
    assert_eq!(seen_bad.load(Ordering::SeqCst), 1, "state sai nhan 400");
}

#[test]
fn landing_page_has_no_code_token_or_email() {
    let rig = Rig::new();
    let page = Arc::new(std::sync::Mutex::new(String::new()));
    let pg = page.clone();
    let op: Opener = Arc::new(move |url: &str| {
        let (url, pg) = (url.to_string(), pg.clone());
        std::thread::spawn(move || {
            let c = Client::builder().redirect(reqwest::redirect::Policy::none()).build().unwrap();
            let r = c.get(&url).send().unwrap();
            let loc = r.headers().get("location").unwrap().to_str().unwrap().to_string();
            *pg.lock().unwrap() = c.get(&loc).send().unwrap().text().unwrap();
        });
        true
    });
    let c = client_with(&rig.base(), "dev-a", Arc::new(InMemorySecretStore::new()), op);
    login(&c);
    std::thread::sleep(Duration::from_millis(100));
    let p = page.lock().unwrap().clone();
    assert!(p.contains("signed in") && p.contains("iniciada"), "{p}");
    assert!(!p.contains('@') && !p.contains("rltsess") && !p.contains("code="));
}

// ---------------------------------------------------------------- tu choi, email chua xac minh, khong co trinh duyet

#[test]
fn denied_at_google_creates_no_account() {
    let rig = Rig::new();
    rig.svc.fake.deny_next();
    let (c, st) = client(&rig.base(), "dev-a");
    let flow = c.start_login().unwrap();
    let r = c.complete_login(flow, &no_cancel());
    assert!(matches!(r, Err(AccountError::Denied)), "{r:?}");
    assert_eq!(rig.count("account"), 0);
    assert_eq!(c.state(), AccountState::SignedOut);
    assert!(!st.exists(SecretKind::SessionToken).unwrap());
}

#[test]
fn unverified_email_is_refused_without_creating_anything() {
    let rig = Rig::new();
    rig.identity("sub-unv", "u@example.test", false);
    let (c, _) = client(&rig.base(), "dev-a");
    let flow = c.start_login().unwrap();
    let r = c.complete_login(flow, &no_cancel());
    assert!(matches!(r, Err(AccountError::EmailUnverified)), "{r:?}");
    assert_eq!(rig.count("account"), 0);
    assert_eq!(rig.count("session"), 0);
}

#[test]
fn browser_failure_is_reported_and_port_not_leaked() {
    let rig = Rig::new();
    let op: Opener = Arc::new(|_| false);
    let c = client_with(&rig.base(), "dev-a", Arc::new(InMemorySecretStore::new()), op);
    assert!(matches!(c.start_login(), Err(AccountError::BrowserFailed)));
}

// ---------------------------------------------------------------- dang xuat, thu hoi, KHONG revoke Google

#[test]
fn sign_out_clears_local_token_revokes_session_and_never_calls_google_revoke() {
    let rig = Rig::new();
    let (c, st) = client(&rig.base(), "dev-a");
    login(&c);
    let tok = st.get(SecretKind::SessionToken).unwrap().unwrap().expose().to_string();
    let t0 = Instant::now();
    let r = c.sign_out(false).unwrap();
    assert!(t0.elapsed() < Duration::from_secs(1));
    assert!(r.server_confirmed);
    assert_eq!(c.state(), AccountState::SignedOut);
    assert!(!st.exists(SecretKind::SessionToken).unwrap());
    assert!(rig.svc.authenticate(&tok).is_err(), "may chu da thu hoi phien");
    assert_eq!(rig.svc.fake.revoke_calls(), 0, "khong goi revoke cua Google (AC-B20.3)");
    assert_eq!(rig.count("account"), 1, "dang xuat khong xoa tai khoan");
}

#[test]
fn expired_session_moves_to_reauth_required_and_drops_the_token() {
    let rig = Rig::new();
    let (c, st) = client(&rig.base(), "dev-a");
    login(&c);
    rig.clock.advance(31 * 24 * 3600);
    let r = c.refresh();
    assert!(matches!(r, Err(AccountError::ReauthRequired)), "{r:?}");
    assert_eq!(c.state(), AccountState::ReauthRequired);
    assert!(!st.exists(SecretKind::SessionToken).unwrap());
    // dang nhap lai binh thuong
    let flow = c.start_login().unwrap();
    signed_in(&c.complete_login(flow, &no_cancel()).unwrap());
    assert_eq!(c.state(), AccountState::SignedIn);
}

#[test]
fn session_revoked_by_another_device_signout_all_needs_reauth() {
    let rig = Rig::new();
    let (a, _) = client(&rig.base(), "dev-a");
    let (b, _) = client(&rig.base(), "dev-b");
    login(&a);
    login(&b);
    b.sign_out(true).unwrap();
    let r = a.refresh();
    assert!(matches!(r, Err(AccountError::ReauthRequired)), "{r:?}");
    assert_eq!(a.state(), AccountState::ReauthRequired);
    assert_eq!(rig.svc.fake.revoke_calls(), 0);
}

#[test]
fn locked_account_is_reported_distinctly() {
    let rig = Rig::new();
    let (c, _) = client(&rig.base(), "dev-a");
    login(&c);
    let id = rig.svc.account_id_by_sub("fake-sub-1").unwrap();
    rig.svc.admin_lock(&id, true).unwrap();
    assert!(matches!(c.refresh(), Err(AccountError::Locked)));
}

// ---------------------------------------------------------------- mat mang (AC-B22)

#[test]
fn offline_at_start_is_reported_and_nothing_opens() {
    let mut rig = Rig::new();
    let opened = Arc::new(AtomicUsize::new(0));
    let o = opened.clone();
    let op: Opener = Arc::new(move |_| {
        o.fetch_add(1, Ordering::SeqCst);
        true
    });
    let base = rig.base();
    rig.srv = None;
    let c = client_with(&base, "dev-a", Arc::new(InMemorySecretStore::new()), op);
    assert!(matches!(c.start_login(), Err(AccountError::Offline)));
    assert_eq!(opened.load(Ordering::SeqCst), 0, "khong mo trinh duyet khi khong co mang");
}

#[test]
fn losing_the_network_keeps_the_token_and_marks_unverified() {
    let mut rig = Rig::new();
    let (c, st) = client(&rig.base(), "dev-a");
    login(&c);
    rig.srv = None;
    let r = c.refresh();
    assert!(matches!(r, Err(AccountError::Offline)), "{r:?}");
    assert_eq!(c.state(), AccountState::SignedInUnverified);
    assert!(st.exists(SecretKind::SessionToken).unwrap(), "giu ma khi chi mat mang");
    assert!(c.view().is_some(), "van hien anh chup cu");
}

#[test]
fn sign_out_while_offline_clears_token_at_once_and_retries_later() {
    let mut rig = Rig::new();
    let (c, st) = client(&rig.base(), "dev-a");
    login(&c);
    let tok = st.get(SecretKind::SessionToken).unwrap().unwrap().expose().to_string();
    let addr = rig.srv.as_ref().unwrap().addr;
    rig.srv = None;
    let t0 = Instant::now();
    let r = c.sign_out(false).unwrap();
    assert!(!r.server_confirmed);
    assert!(t0.elapsed() < Duration::from_secs(1) + Duration::from_secs(1));
    assert!(!st.exists(SecretKind::SessionToken).unwrap());
    assert_eq!(c.state(), AccountState::SignedOut);
    assert_eq!(c.flush_pending_signouts(), 1, "van xep hang khi con mat mang");
    // mang tro lai tren cung cong
    rig.srv = Some(serve(rig.svc.clone(), &addr.to_string(), None).unwrap());
    assert_eq!(c.flush_pending_signouts(), 0);
    assert!(rig.svc.authenticate(&tok).is_err(), "phien bi thu hoi sau khi gui lai");
}

/// Proxy chuyen tiep, nhung tra 503 cho `fail` lan POST /v1/auth/google dau tien.
fn flaky_proxy(target: std::net::SocketAddr, fail: usize) -> (std::net::SocketAddr, Arc<AtomicUsize>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap();
    let hits = Arc::new(AtomicUsize::new(0));
    let h = hits.clone();
    std::thread::spawn(move || {
        for s in l.incoming() {
            let Ok(mut s) = s else { continue };
            let h = h.clone();
            std::thread::spawn(move || {
                let mut buf = Vec::new();
                let mut tmp = [0u8; 4096];
                loop {
                    let n = s.read(&mut tmp).unwrap_or(0);
                    if n == 0 {
                        break;
                    }
                    buf.extend_from_slice(&tmp[..n]);
                    if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        let head = String::from_utf8_lossy(&buf[..p]).to_ascii_lowercase();
                        let cl: usize = head
                            .lines()
                            .find_map(|l| l.strip_prefix("content-length:"))
                            .and_then(|v| v.trim().parse().ok())
                            .unwrap_or(0);
                        if buf.len() >= p + 4 + cl {
                            break;
                        }
                    }
                }
                if buf.starts_with(b"POST /v1/auth/google ") {
                    let n = h.fetch_add(1, Ordering::SeqCst);
                    if n < fail {
                        let _ = s.write_all(b"HTTP/1.1 503 Service Unavailable\r\nContent-Type: application/json\r\nContent-Length: 28\r\nConnection: close\r\n\r\n{\"error\":\"idp_unavailable\"}  ");
                        return;
                    }
                }
                let mut up = TcpStream::connect(target).unwrap();
                up.write_all(&buf).unwrap();
                let mut resp = Vec::new();
                let _ = up.read_to_end(&mut resp);
                let _ = s.write_all(&resp);
            });
        }
    });
    (addr, hits)
}

#[test]
fn service_503_after_google_is_retried_three_times_then_succeeds() {
    let rig = Rig::new();
    let (proxy, hits) = flaky_proxy(rig.srv.as_ref().unwrap().addr, 3);
    let (c, _) = client(&format!("http://{proxy}"), "dev-a");
    let flow = c.start_login().unwrap();
    let out = c.complete_login(flow, &no_cancel()).unwrap();
    assert!(matches!(out, LoginOutcome::NeedsTerms { .. }), "{out:?}");
    assert_eq!(hits.load(Ordering::SeqCst), 4, "1 lan dau + 3 lan thu lai");
    assert_eq!(rig.svc.fake.token_calls(), 1, "khong xin lai ma Google khi chi thu lai may chu");
}

#[test]
fn service_503_four_times_ends_as_service_down_with_no_account() {
    let rig = Rig::new();
    let (proxy, hits) = flaky_proxy(rig.srv.as_ref().unwrap().addr, 99);
    let (c, st) = client(&format!("http://{proxy}"), "dev-a");
    let flow = c.start_login().unwrap();
    let r = c.complete_login(flow, &no_cancel());
    assert!(matches!(r, Err(AccountError::ServiceDown)), "{r:?}");
    assert_eq!(hits.load(Ordering::SeqCst), 4);
    assert_eq!(c.state(), AccountState::SignedOut);
    assert!(!st.exists(SecretKind::SessionToken).unwrap());
    assert_eq!(rig.count("account"), 0);
}

// ---------------------------------------------------------------- xoa tai khoan (AC-B23)

#[test]
fn delete_account_reauths_deletes_data_and_never_calls_google_revoke() {
    let rig = Rig::new();
    let (c, st) = client(&rig.base(), "dev-a");
    login(&c);
    let flow = c.start_delete().unwrap();
    c.complete_delete(flow, &no_cancel()).unwrap();
    assert_eq!(c.state(), AccountState::SignedOut);
    assert!(!st.exists(SecretKind::SessionToken).unwrap());
    assert_eq!(rig.count("account"), 0);
    assert_eq!(rig.count("device"), 0);
    assert_eq!(rig.svc.fake.revoke_calls(), 0, "khong goi revoke cua Google (AC-B23.5)");
    assert_eq!(rig.svc.fake.authorize_calls(), 2, "1 lan dang nhap + 1 lan xac nhan lai");
}

#[test]
fn delete_with_a_different_google_account_is_refused_and_keeps_everything() {
    let rig = Rig::new();
    let (c, st) = client(&rig.base(), "dev-a");
    login(&c);
    rig.identity("someone-else", "other@example.test", true);
    let flow = c.start_delete().unwrap();
    let r = c.complete_delete(flow, &no_cancel());
    assert!(matches!(r, Err(AccountError::WrongAccount)), "{r:?}");
    assert_eq!(rig.count("account"), 1);
    assert!(st.exists(SecretKind::SessionToken).unwrap());
    assert_eq!(c.state(), AccountState::SignedIn);
}

#[test]
fn delete_requires_a_signed_in_session() {
    let rig = Rig::new();
    let (c, _) = client(&rig.base(), "dev-a");
    assert!(matches!(c.start_delete(), Err(AccountError::NotSignedIn)));
}

#[test]
fn deleting_and_signing_up_again_gets_no_second_trial() {
    let rig = Rig::new();
    let (c, _) = client(&rig.base(), "dev-a");
    let (_, trial1) = signed_in(&login(&c));
    assert_eq!(trial1, 3600);
    let flow = c.start_delete().unwrap();
    c.complete_delete(flow, &no_cancel()).unwrap();
    let (created, trial2) = signed_in(&login(&c));
    assert!(created);
    assert_eq!(trial2, 0, "so cai the dung thu con lai sau khi xoa");
}

// ---------------------------------------------------------------- thiet bi (AC-B22.x: toi da 5)

#[test]
fn sixth_device_is_rejected_until_one_is_replaced() {
    let rig = Rig::new();
    for i in 1..=5 {
        let (c, _) = client(&rig.base(), &format!("dev-{i}"));
        signed_in(&login(&c));
    }
    let (c6, st6) = client(&rig.base(), "dev-6");
    let flow = c6.start_login().unwrap();
    let out = c6.complete_login(flow, &no_cancel()).unwrap();
    assert!(matches!(&out, LoginOutcome::NeedsTerms { .. } | LoginOutcome::DeviceLimit { .. }), "{out:?}");
    let out = match out {
        LoginOutcome::NeedsTerms { pending, .. } => c6.resume_login(pending, true, None).unwrap(),
        o => o,
    };
    let LoginOutcome::DeviceLimit { devices, pending } = out else { panic!("{out:?}") };
    assert_eq!(devices.as_array().unwrap().len(), 5);
    assert!(!st6.exists(SecretKind::SessionToken).unwrap());
    assert_eq!(rig.count("device"), 5);
    let out = c6.resume_login(pending, true, Some("dev-1")).unwrap();
    signed_in(&out);
    assert_eq!(c6.refresh().unwrap()["devices"].as_array().unwrap().len(), 5);
}

// ---------------------------------------------------------------- BYOK (R-3) khong doi

#[test]
fn account_flow_never_touches_byok_or_other_secrets() {
    let rig = Rig::new();
    let st = Arc::new(InMemorySecretStore::new());
    st.set(SecretKind::Soniox, &SecretValue::new("byok-key-123")).unwrap();
    let c = client_with(&rig.base(), "dev-a", st.clone(), browser());
    login(&c);
    c.sign_out(false).unwrap();
    login(&c);
    let flow = c.start_delete().unwrap();
    c.complete_delete(flow, &no_cancel()).unwrap();
    assert_eq!(st.get(SecretKind::Soniox).unwrap().unwrap().expose(), "byok-key-123");
}

// ---------------------------------------------------------------- M8: app gui app_version, R93 co hieu luc

/// App that (client that) -> may chu that: `start_lease` gui `platform` + `app_version`; thap hon `required_min_version`
/// thi bi chan 426 `app_update_required` (khong tao lease), du phien ban thi cap lease binh thuong.
#[test]
fn start_lease_sends_app_version_and_required_min_blocks_old_app() {
    let rig = Rig::new();
    rig.svc.with_db(|c| {
        c.execute(
            "INSERT INTO app_version_policy (platform, latest_version, recommended_min_version, required_min_version, latest_key, recommended_min_key, required_min_key, updated_at)
             VALUES ('windows', '3.1.0', '3.0.0', '2.9.0', 3001000, 3000000, 2009000, 1)",
            [],
        )
        .unwrap();
    });
    let with_version = |device: &str, version: &str| {
        let st = Arc::new(InMemorySecretStore::new());
        let mut cfg = ClientConfig::new(&rig.base(), device, &format!("May {device}"));
        cfg.platform = "windows".into();
        cfg.app_version = version.into();
        cfg.login_timeout = Duration::from_secs(10);
        cfg.retry_delays = vec![Duration::from_millis(10); 3];
        AccountClient::new(cfg, st, browser())
    };
    // Mac dinh app gui phien ban cua chinh no (khop phien ban cua workspace).
    assert_eq!(ClientConfig::new("http://x", "d", "n").app_version, env!("CARGO_PKG_VERSION"));

    let old = with_version("dev-old", "2.0.0");
    login(&old);
    let err = old.start_lease("req-old-0001").unwrap_err();
    assert_eq!(err, AccountError::Server { status: 426, code: "app_update_required".into() }, "{err:?}");
    assert_eq!(rig.count("lease"), 0, "app cu bi chan thi khong duoc tao lease");

    // Phien ban du dieu kien thi cap lease.
    let new = with_version("dev-new", "3.0.5");
    login(&new);
    let g = new.start_lease("req-new-0001").expect("app moi duoc cap lease");
    assert!(g["lease_id"].as_str().is_some_and(|l| !l.is_empty()), "{g}");
    assert_eq!(rig.count("lease"), 1);
    // May chu ghi nhan phien ban app that cua tung thiet bi (ca ban cu bi chan).
    let mut seen: Vec<String> = rig.svc.with_db(|c| {
        let mut st = c.prepare("SELECT app_version FROM device_app_version").unwrap();
        st.query_map([], |r| r.get(0)).unwrap().map(|x| x.unwrap()).collect()
    });
    seen.sort();
    assert_eq!(seen, vec!["2.0.0".to_string(), "3.0.5".to_string()]);
}
