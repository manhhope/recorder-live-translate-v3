//! Doi code o MAY CHU voi Google GIA (diem token loopback). Khong mang that, khong Google that, khong bi mat that.

#[path = "common/mock_google.rs"]
mod mock_google;

use mock_google::{Mint, Mock, GOOD_CODE, RIGHT_SECRET};
use rlt_account_server::config::{read_secret_file, Secret};
use rlt_account_server::google_exchange::{redact, ExchangeReq};
use rlt_account_server::http::serve;
use rlt_account_server::service::{LoginOutcome, LoginReq};
use rlt_account_server::{Clock, Config, Service};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

const REDIRECT: &str = "http://127.0.0.1:54321/callback";

fn verifier() -> String {
    "v".repeat(64)
}

struct Rig {
    svc: Arc<Service>,
    mock: Mock,
}

/// May chu o duong Google THAT (khong bat nha cung cap gia) tro toi Google gia.
fn rig(secret: Option<&str>) -> Rig {
    let clock = Clock::system();
    let c2 = clock.clone();
    let mock = mock_google::start(move || c2.now());
    let cfg = Config {
        google_client_secret: secret.and_then(Secret::new),
        google_token_url: mock.url.clone(),
        ..Config::default()
    };
    let svc = Arc::new(Service::in_memory(cfg, clock).with_jwks(mock_google::jwks()));
    Rig { svc, mock }
}

impl Rig {
    fn nonce(&self) -> String {
        let n = self.svc.new_nonce().expect("nonce")["nonce"].as_str().unwrap().to_string();
        *self.mock.nonce.lock().unwrap() = n.clone();
        n
    }
    fn req(&self, nonce: &str, code: &str) -> ExchangeReq {
        ExchangeReq { code: code.into(), code_verifier: verifier(), redirect_uri: REDIRECT.into(), nonce: nonce.into() }
    }
    fn hits(&self) -> usize {
        self.mock.hits.lock().unwrap().len()
    }
}

fn err(r: Result<Value, rlt_account_server::ApiError>) -> (u16, &'static str, String) {
    let e = r.expect_err("phai bi tu choi");
    (e.status, e.code, e.message)
}

// ---------------------------------------------------------------- doi thanh cong

#[test]
fn successful_exchange_sends_secret_to_google_and_returns_a_verified_token() {
    let r = rig(Some(RIGHT_SECRET));
    let n = r.nonce();
    let out = r.svc.exchange_code(&r.req(&n, GOOD_CODE)).expect("doi duoc");
    let id_token = out["id_token"].as_str().expect("co id_token").to_string();
    // May chu goi DUNG diem token voi client_id + client_secret + code + code_verifier + redirect_uri
    let hits = r.mock.hits.lock().unwrap();
    assert_eq!(hits.len(), 1);
    let get = |k: &str| hits[0].iter().find(|(a, _)| a == k).map(|(_, v)| v.clone()).unwrap_or_default();
    assert_eq!(get("grant_type"), "authorization_code");
    assert_eq!(get("client_id"), rlt_account_server::config::GOOGLE_DESKTOP_CLIENT_ID);
    assert_eq!(get("client_secret"), RIGHT_SECRET);
    assert_eq!(get("code"), GOOD_CODE);
    assert_eq!(get("code_verifier"), verifier());
    assert_eq!(get("redirect_uri"), REDIRECT);
    drop(hits);
    // Ket qua tra cho app KHONG chua bi mat va co the dung de dang nhap (xac minh lai o /v1/auth/google)
    assert!(!out.to_string().contains(RIGHT_SECRET));
    let login = r.svc.login(&LoginReq {
        id_token,
        nonce: n,
        device_id: "may-1".into(),
        device_name: "May 1".into(),
        accept_terms: true,
        terms_version: Some(r.svc.cfg.terms_version.clone()),
        replace_device_id: None,
    });
    assert!(matches!(login, Ok(LoginOutcome::Session { created: true, .. })), "{login:?}");
}

// ---------------------------------------------------------------- secret sai

#[test]
fn wrong_secret_is_a_server_config_error_and_never_echoed() {
    let wrong = "GOCSPX-sai-bi-mat-9999";
    let r = rig(Some(wrong));
    let n = r.nonce();
    let (status, code, msg) = err(r.svc.exchange_code(&r.req(&n, GOOD_CODE)));
    assert_eq!((status, code), (502, "idp_client_rejected"));
    assert_eq!(r.hits(), 1, "Google da duoc goi mot lan va tu choi");
    assert!(!msg.contains(wrong), "{msg}");
    assert!(!format!("{msg:?}").contains("9999"));
}

// ---------------------------------------------------------------- code sai

#[test]
fn wrong_code_is_invalid_grant_and_never_echoes_the_secret() {
    let r = rig(Some(RIGHT_SECRET));
    let n = r.nonce();
    let (status, code, msg) = err(r.svc.exchange_code(&r.req(&n, "4/0AMaSai")));
    assert_eq!((status, code), (400, "invalid_grant"));
    assert!(!msg.contains(RIGHT_SECRET), "{msg}");
    assert_eq!(r.hits(), 1);
}

// ---------------------------------------------------------------- thieu secret

#[test]
fn missing_secret_refuses_the_google_login_path_without_calling_google() {
    let r = rig(None);
    assert!(!r.svc.cfg.google_login_ready());
    // khong cap nonce
    let e = r.svc.new_nonce().expect_err("khong cap nonce khi thieu bi mat");
    assert_eq!((e.status, e.code), (503, "idp_not_configured"));
    // doi code cung bi tu choi, ke ca khi nonce do duong khac tao ra
    let (status, code, _) = err(r.svc.exchange_code(&r.req("nonce-bat-ky", GOOD_CODE)));
    assert_eq!((status, code), (503, "idp_not_configured"));
    assert_eq!(r.hits(), 0, "khong bao gio goi Google khi thieu bi mat");
    // bi mat chi gom khoang trang cung la thieu
    assert!(Secret::new("   \n").is_none());
}

// ---------------------------------------------------------------- xac minh ID token sau khi doi

#[test]
fn id_token_from_google_is_fully_verified_before_it_is_returned() {
    for (mint, status, code) in [
        (Mint::WrongAud, 401, "invalid_token"),
        (Mint::WrongNonce, 401, "invalid_token"),
        (Mint::Expired, 401, "invalid_token"),
        (Mint::EmailUnverified, 403, "email_unverified"),
    ] {
        let r = rig(Some(RIGHT_SECRET));
        *r.mock.mint.lock().unwrap() = mint;
        let n = r.nonce();
        let (s, c, _) = err(r.svc.exchange_code(&r.req(&n, GOOD_CODE)));
        assert_eq!((s, c), (status, code), "{mint:?}");
    }
}

// ---------------------------------------------------------------- dau vao

#[test]
fn malformed_input_never_reaches_google() {
    let r = rig(Some(RIGHT_SECRET));
    let n = r.nonce();
    let mut bad = vec![];
    for uri in ["https://127.0.0.1:54321/callback", "http://evil.example:54321/callback", "http://localhost:54321/callback", "http://127.0.0.1:54321/x"] {
        let mut q = r.req(&n, GOOD_CODE);
        q.redirect_uri = uri.into();
        bad.push(q);
    }
    let mut q = r.req(&n, GOOD_CODE);
    q.code_verifier = "ngan".into();
    bad.push(q);
    bad.push(r.req(&n, ""));
    bad.push(r.req(&n, &"x".repeat(5000)));
    for q in bad {
        let (status, code, _) = err(r.svc.exchange_code(&q));
        assert_eq!((status, code), (400, "invalid_request"), "{q:?}");
    }
    let (status, code, _) = err(r.svc.exchange_code(&r.req("nonce-la", GOOD_CODE)));
    assert_eq!((status, code), (400, "nonce_unknown"));
    assert_eq!(r.hits(), 0);
}

#[test]
fn one_nonce_allows_only_three_exchange_attempts() {
    let r = rig(Some(RIGHT_SECRET));
    let n = r.nonce();
    for _ in 0..3 {
        assert_eq!(err(r.svc.exchange_code(&r.req(&n, "4/0AMaSai"))).1, "invalid_grant");
    }
    assert_eq!(err(r.svc.exchange_code(&r.req(&n, GOOD_CODE))).1, "too_many_attempts");
    assert_eq!(r.hits(), 3);
}

// ---------------------------------------------------------------- qua HTTP: dau ra va nhat ky khong lo bi mat

fn post(base: &str, body: Value) -> (u16, String) {
    let resp = reqwest::blocking::Client::new().post(format!("{base}/v1/auth/google/exchange")).header("Content-Type", "application/json").body(body.to_string()).send().unwrap();
    (resp.status().as_u16(), resp.text().unwrap())
}

#[test]
fn http_route_works_and_logs_and_bodies_never_contain_the_secret() {
    for secret in [RIGHT_SECRET, "GOCSPX-sai-bi-mat-9999"] {
        let r = rig(Some(secret));
        let log: Arc<Mutex<Vec<String>>> = Default::default();
        let srv = serve(r.svc.clone(), "127.0.0.1:0", Some(log.clone())).unwrap();
        let n = r.nonce();
        let body = |code: &str| json!({"code": code, "code_verifier": verifier(), "redirect_uri": REDIRECT, "nonce": n});
        let (s1, b1) = post(&srv.url(), body(GOOD_CODE));
        let (s2, b2) = post(&srv.url(), body("4/0AMaSai"));
        if secret == RIGHT_SECRET {
            assert_eq!(s1, 200, "{b1}");
            assert!(b1.contains("id_token"));
            assert_eq!(s2, 400, "{b2}");
        } else {
            assert_eq!((s1, s2), (502, 502), "{b1} / {b2}");
        }
        for text in [b1, b2, log.lock().unwrap().join("\n")] {
            assert!(!text.contains(secret), "lo bi mat: {text}");
            assert!(!text.contains("9999"));
        }
        // nhat ky chi co METHOD DUONG-DAN TRANG-THAI
        assert!(log.lock().unwrap().iter().all(|l| l.starts_with("POST /v1/auth/google/exchange ")));
    }
}

#[test]
fn http_route_without_secret_is_503() {
    let r = rig(None);
    let srv = serve(r.svc.clone(), "127.0.0.1:0", None).unwrap();
    let (s, b) = post(&srv.url(), json!({"code": GOOD_CODE, "code_verifier": verifier(), "redirect_uri": REDIRECT, "nonce": "x"}));
    assert_eq!(s, 503, "{b}");
    assert!(b.contains("idp_not_configured"));
    assert_eq!(r.hits(), 0);
}

// ---------------------------------------------------------------- cau hinh bi mat

#[test]
fn secret_debug_and_config_debug_hide_the_value() {
    let s = Secret::new(RIGHT_SECRET).unwrap();
    assert!(!format!("{s:?}").contains("GOCSPX"));
    let cfg = Config { google_client_secret: Some(s), ..Config::default() };
    assert!(!format!("{cfg:?}").contains("GOCSPX"));
}

#[test]
fn secret_file_is_read_trimmed_and_errors_never_contain_the_value() {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("rlt-secret-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("s");
    std::fs::write(&f, format!("{RIGHT_SECRET}\n")).unwrap();
    std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(read_secret_file(&f).unwrap().expose(), RIGHT_SECRET);
    // quyen qua rong: tu choi, va thong bao khong chua gia tri
    std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o644)).unwrap();
    let e = read_secret_file(&f).unwrap_err();
    assert!(e.contains("chmod 600") && !e.contains("GOCSPX"), "{e}");
    // rong / khong ton tai
    let empty = dir.join("e");
    std::fs::write(&empty, "  \n").unwrap();
    std::fs::set_permissions(&empty, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert!(read_secret_file(&empty).is_err());
    assert!(read_secret_file(&dir.join("khong-co")).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn redact_hides_every_encoding_of_the_secret() {
    let s = "GOCSPX-ab/c+d=e";
    let enc: String = url::form_urlencoded::byte_serialize(s.as_bytes()).collect();
    let out = redact(&format!("a {s} b {enc} c"), s);
    assert!(!out.contains("GOCSPX") && !out.contains(&enc), "{out}");
}

#[test]
fn defaults_keep_blocked_v1_on_and_no_secret() {
    let c = Config::default();
    assert!(c.blocked_v1);
    assert!(c.google_client_secret.is_none());
    assert_eq!(c.google_token_url, "https://oauth2.googleapis.com/token");
}

// ---------------------------------------------------------------- Debug khong lo bi mat

/// In `{:?}` that cua Service (va Config trong no) roi khang dinh khong lo pepper, fake_secret hay bi mat Google.
#[test]
fn debug_of_service_and_config_never_contains_pepper_or_secrets() {
    const PEPPER: &str = "PEPPER-GIA-DEBUG-0123456789";
    const FAKE: &str = "FAKE-IDP-GIA-DEBUG-555666";
    let cfg = Config {
        pepper: PEPPER.as_bytes().to_vec(),
        fake_secret: FAKE.as_bytes().to_vec(),
        google_client_secret: Secret::new(RIGHT_SECRET),
        ..Config::default()
    };
    let svc = Service::in_memory(cfg.clone(), Clock::system());
    let (pep_bytes, fake_bytes) = (format!("{:?}", cfg.pepper), format!("{:?}", cfg.fake_secret));
    for out in [format!("{cfg:?}"), format!("{cfg:#?}"), format!("{svc:?}"), format!("{svc:#?}"), format!("{:?}", Arc::new(svc))] {
        for v in [PEPPER, "0123456789", FAKE, "555666", RIGHT_SECRET, pep_bytes.as_str(), fake_bytes.as_str()] {
            assert!(!out.contains(v), "Debug lo {v:?}: {out}");
        }
        assert!(out.contains("Config"), "{out}");
    }
}

// ---------------------------------------------------------------- gioi han tan suat qua HTTP

fn post_nonce(base: &str) -> (u16, String) {
    let resp = reqwest::blocking::Client::new().post(format!("{base}/v1/auth/nonce")).send().unwrap();
    (resp.status().as_u16(), resp.text().unwrap())
}

#[test]
fn http_nonce_route_returns_429_after_per_ip_limit() {
    let r = rig(Some(RIGHT_SECRET));
    let srv = serve(r.svc.clone(), "127.0.0.1:0", None).unwrap();
    let limit = r.svc.cfg.nonce_per_ip_per_min;
    for i in 0..limit {
        let (s, b) = post_nonce(&srv.url());
        assert_eq!(s, 200, "lan {i}: {b}");
    }
    let (s, b) = post_nonce(&srv.url());
    assert_eq!(s, 429, "{b}");
    assert!(b.contains("rate_limited") && b.contains("retry_after"), "{b}");
    assert!(!b.contains(RIGHT_SECRET));
}
