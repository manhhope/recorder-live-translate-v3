//! Drive: doi code va lam moi token O MAY CHU voi Google GIA (diem token loopback).
//! Khong mang that, khong Google that, khong doc file bi mat that: moi bi mat o day la chuoi thu.

#[path = "common/mock_drive_google.rs"]
mod mock_drive_google;
mod common;

use mock_drive_google::{Mock, DRIVE_CLIENT_ID, DRIVE_RIGHT_SECRET, GOOD_CODE, GOOD_REFRESH, REVOKED_REFRESH, SCOPE};
use rlt_account_server::config::Secret;
use rlt_account_server::drive_exchange::{DriveExchangeReq, DriveRefreshReq};
use rlt_account_server::http::serve;
use rlt_account_server::{ApiError, Clock, Config, Service};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

const REDIRECT: &str = "http://127.0.0.1:54321/callback";
const IP: &str = "198.51.100.7";

fn verifier() -> String {
    "v".repeat(64)
}

struct Rig {
    svc: Arc<Service>,
    mock: Mock,
}

fn rig_with(secret: Option<&str>, tweak: impl FnOnce(&mut Config)) -> Rig {
    let mock = mock_drive_google::start();
    let mut cfg = Config {
        drive_client_id: DRIVE_CLIENT_ID.into(),
        drive_client_secret: secret.and_then(Secret::new),
        google_token_url: mock.url.clone(),
        ..Config::default()
    };
    tweak(&mut cfg);
    Rig { svc: Arc::new(Service::in_memory(cfg, Clock::system())), mock }
}

fn rig(secret: Option<&str>) -> Rig {
    rig_with(secret, |_| {})
}

fn xreq(code: &str) -> DriveExchangeReq {
    DriveExchangeReq { client_id: DRIVE_CLIENT_ID.into(), code: code.into(), code_verifier: verifier(), redirect_uri: REDIRECT.into() }
}

fn rreq(token: &str) -> DriveRefreshReq {
    DriveRefreshReq { client_id: DRIVE_CLIENT_ID.into(), refresh_token: token.into() }
}

fn err(r: Result<Value, ApiError>) -> (u16, &'static str, String) {
    let e = r.expect_err("phai bi tu choi");
    (e.status, e.code, e.message)
}

// ---------------------------------------------------------------- bon ca chinh

#[test]
fn exchange_ok_sends_secret_to_google_and_returns_only_whitelisted_fields() {
    let r = rig(Some(DRIVE_RIGHT_SECRET));
    let out = r.svc.drive_exchange(IP, &xreq(GOOD_CODE)).expect("doi duoc");
    assert_eq!(out["access_token"], "ya29.GIA-ACCESS");
    assert_eq!(out["refresh_token"], GOOD_REFRESH);
    assert_eq!(out["scope"], SCOPE);
    assert!(out.get("id_token").is_none(), "id_token cua Google khong duoc chuyen cho app: {out}");
    assert!(!out.to_string().contains(DRIVE_RIGHT_SECRET));
    // May chu goi DUNG diem token voi client Drive + bi mat + code + verifier + redirect
    assert_eq!(r.mock.count(), 1);
    assert_eq!(r.mock.field(0, "grant_type"), "authorization_code");
    assert_eq!(r.mock.field(0, "client_id"), DRIVE_CLIENT_ID);
    assert_eq!(r.mock.field(0, "client_secret"), DRIVE_RIGHT_SECRET);
    assert_eq!(r.mock.field(0, "code"), GOOD_CODE);
    assert_eq!(r.mock.field(0, "code_verifier"), verifier());
    assert_eq!(r.mock.field(0, "redirect_uri"), REDIRECT);
}

#[test]
fn refresh_ok_returns_a_new_access_token() {
    let r = rig(Some(DRIVE_RIGHT_SECRET));
    let out = r.svc.drive_refresh(IP, &rreq(GOOD_REFRESH)).expect("lam moi duoc");
    assert_eq!(out["access_token"], "ya29.GIA-ACCESS");
    assert_eq!(out["expires_in"], 3599);
    assert!(out.get("id_token").is_none() && out.get("refresh_token").is_none(), "{out}");
    assert_eq!(r.mock.field(0, "grant_type"), "refresh_token");
    assert_eq!(r.mock.field(0, "refresh_token"), GOOD_REFRESH);
    assert_eq!(r.mock.field(0, "client_id"), DRIVE_CLIENT_ID);
    assert_eq!(r.mock.field(0, "client_secret"), DRIVE_RIGHT_SECRET);
}

#[test]
fn wrong_server_secret_is_a_config_error_and_never_echoed() {
    let wrong = "GIA-DRIVE-BI-MAT-SAI-0099";
    let r = rig(Some(wrong));
    for res in [r.svc.drive_exchange(IP, &xreq(GOOD_CODE)), r.svc.drive_refresh(IP, &rreq(GOOD_REFRESH))] {
        let (status, code, msg) = err(res);
        assert_eq!((status, code), (502, "idp_client_rejected"));
        assert!(!msg.contains(wrong) && !msg.contains("0099"), "{msg}");
    }
    assert_eq!(r.mock.count(), 2, "Google da duoc goi va tu choi");
}

#[test]
fn revoked_refresh_token_is_invalid_grant_and_nothing_is_echoed() {
    let r = rig(Some(DRIVE_RIGHT_SECRET));
    let (status, code, msg) = err(r.svc.drive_refresh(IP, &rreq(REVOKED_REFRESH)));
    assert_eq!((status, code), (400, "invalid_grant"));
    assert!(!msg.contains(DRIVE_RIGHT_SECRET) && !msg.contains(REVOKED_REFRESH), "{msg}");
    // code sai cung la invalid_grant, khong lap lai code hay bi mat
    let (status, code, msg) = err(r.svc.drive_exchange(IP, &xreq("4/0AMaSai")));
    assert_eq!((status, code), (400, "invalid_grant"));
    assert!(!msg.contains(DRIVE_RIGHT_SECRET) && !msg.contains("4/0AMaSai"), "{msg}");
}

// ---------------------------------------------------------------- cau hinh

#[test]
fn missing_config_refuses_without_calling_google_or_spending_quota() {
    for (secret, id) in [(None, DRIVE_CLIENT_ID), (Some(DRIVE_RIGHT_SECRET), "")] {
        let r = rig_with(secret, |c| c.drive_client_id = id.into());
        assert!(!r.svc.cfg.drive_ready());
        assert_eq!(err(r.svc.drive_exchange(IP, &xreq(GOOD_CODE))).1, "drive_not_configured");
        assert_eq!(err(r.svc.drive_refresh(IP, &rreq(GOOD_REFRESH))).1, "drive_not_configured");
        assert_eq!(r.mock.count(), 0);
    }
    // client Drive trung client dang nhap: tu choi (hai client phai rieng)
    let r = rig_with(Some(DRIVE_RIGHT_SECRET), |c| c.google_client_id = DRIVE_CLIENT_ID.into());
    assert_eq!(err(r.svc.drive_exchange(IP, &xreq(GOOD_CODE))).1, "drive_not_configured");
    // mac dinh: khong co client Drive va khong co bi mat (chu chua tao client)
    let d = Config::default();
    assert!(d.drive_client_id.is_empty() && d.drive_client_secret.is_none() && !d.drive_ready());
}

#[test]
fn only_the_configured_drive_client_id_is_accepted() {
    let r = rig(Some(DRIVE_RIGHT_SECRET));
    for other in [rlt_account_server::config::GOOGLE_DESKTOP_CLIENT_ID, "client-la.apps.googleusercontent.com", ""] {
        let mut q = xreq(GOOD_CODE);
        q.client_id = other.into();
        assert_eq!(err(r.svc.drive_exchange(IP, &q)).1, "client_not_allowed", "{other:?}");
        let mut q = rreq(GOOD_REFRESH);
        q.client_id = other.into();
        assert_eq!(err(r.svc.drive_refresh(IP, &q)).1, "client_not_allowed", "{other:?}");
    }
    assert_eq!(r.mock.count(), 0);
}

// ---------------------------------------------------------------- chong lam dung

#[test]
fn malformed_input_never_reaches_google() {
    // Gioi han toc do duoc kiem TRUOC dau vao, nen nang tran de test nay chi do viec kiem dau vao.
    let r = rig_with(Some(DRIVE_RIGHT_SECRET), |c| {
        c.drive_exchange_per_ip_per_min = 1000;
        c.drive_exchange_global_per_min = 1000;
        c.drive_refresh_per_ip_per_min = 1000;
        c.drive_refresh_global_per_min = 1000;
    });
    let mut bad = vec![];
    for uri in ["https://127.0.0.1:54321/callback", "http://evil.example:54321/callback", "http://localhost:54321/callback", "http://127.0.0.1:54321/x", ""] {
        let mut q = xreq(GOOD_CODE);
        q.redirect_uri = uri.into();
        bad.push(q);
    }
    for v in ["", "ngan", &"a".repeat(129)] {
        let mut q = xreq(GOOD_CODE); // PKCE bat buoc: thieu hoac sai verifier deu bi tu choi
        q.code_verifier = v.into();
        bad.push(q);
    }
    bad.push(xreq(""));
    bad.push(xreq(&"x".repeat(5000)));
    bad.push(xreq("co khoang trang"));
    for q in bad {
        assert_eq!(err(r.svc.drive_exchange(IP, &q)).1, "invalid_request", "{q:?}");
    }
    for t in ["", "co khoang trang", "xuong\ndong", &"t".repeat(5000)] {
        assert_eq!(err(r.svc.drive_refresh(IP, &rreq(t))).1, "invalid_request", "{t:?}");
    }
    assert_eq!(r.mock.count(), 0);
}

#[test]
fn token_with_any_scope_other_than_drive_file_is_never_returned() {
    let r = rig(Some(DRIVE_RIGHT_SECRET));
    for sc in [
        Some("https://www.googleapis.com/auth/drive".to_string()),
        Some(format!("{SCOPE} https://www.googleapis.com/auth/gmail.readonly")),
        Some("openid email".to_string()),
        Some(String::new()),
    ] {
        *r.mock.scope.lock().unwrap() = sc.clone();
        let (status, code, msg) = err(r.svc.drive_exchange(IP, &xreq(GOOD_CODE)));
        assert_eq!((status, code), (403, "scope_not_allowed"), "{sc:?}");
        assert!(!msg.contains("ya29") && !msg.contains(GOOD_REFRESH));
        assert_eq!(err(r.svc.drive_refresh(IP, &rreq(GOOD_REFRESH))).1, "scope_not_allowed", "{sc:?}");
    }
    // Dang ky thieu `scope`: doi code bi tu choi (can xac nhan pham vi); lam moi thi chap nhan de khong lam hong nguoi dung cu.
    *r.mock.scope.lock().unwrap() = None;
    assert_eq!(err(r.svc.drive_exchange(IP, &xreq(GOOD_CODE))).1, "scope_not_allowed");
    assert!(r.svc.drive_refresh(IP, &rreq(GOOD_REFRESH)).is_ok());
}

#[test]
fn exchange_is_rate_limited_per_ip_then_globally_and_google_is_not_called_beyond_the_limit() {
    let r = rig_with(Some(DRIVE_RIGHT_SECRET), |c| {
        c.drive_exchange_per_ip_per_min = 3;
        c.drive_exchange_global_per_min = 5;
    });
    for _ in 0..3 {
        assert!(r.svc.drive_exchange("1.1.1.1", &xreq(GOOD_CODE)).is_ok());
    }
    let (status, code, _) = err(r.svc.drive_exchange("1.1.1.1", &xreq(GOOD_CODE)));
    assert_eq!((status, code), (429, "rate_limited"));
    // IP khac van duoc cho den khi cham tran toan cuc (5)
    assert!(r.svc.drive_exchange("2.2.2.2", &xreq(GOOD_CODE)).is_ok());
    assert!(r.svc.drive_exchange("2.2.2.2", &xreq(GOOD_CODE)).is_ok());
    assert_eq!(err(r.svc.drive_exchange("3.3.3.3", &xreq(GOOD_CODE))).1, "rate_limited");
    assert_eq!(r.mock.count(), 5, "Google chi duoc goi dung bang tran toan cuc");
    // lam moi co gioi han RIENG: khong bi anh huong boi gioi han doi code
    assert!(r.svc.drive_refresh("1.1.1.1", &rreq(GOOD_REFRESH)).is_ok());
    // het cua so 60 giay thi cap lai
    r.svc.clock.advance(61);
    assert!(r.svc.drive_exchange("1.1.1.1", &xreq(GOOD_CODE)).is_ok());
}

#[test]
fn refresh_is_rate_limited_per_ip_then_globally() {
    let r = rig_with(Some(DRIVE_RIGHT_SECRET), |c| {
        c.drive_refresh_per_ip_per_min = 2;
        c.drive_refresh_global_per_min = 3;
    });
    assert!(r.svc.drive_refresh("1.1.1.1", &rreq(GOOD_REFRESH)).is_ok());
    assert!(r.svc.drive_refresh("1.1.1.1", &rreq(GOOD_REFRESH)).is_ok());
    assert_eq!(err(r.svc.drive_refresh("1.1.1.1", &rreq(GOOD_REFRESH))).1, "rate_limited");
    assert!(r.svc.drive_refresh("2.2.2.2", &rreq(GOOD_REFRESH)).is_ok());
    assert_eq!(err(r.svc.drive_refresh("3.3.3.3", &rreq(GOOD_REFRESH))).1, "rate_limited");
    assert_eq!(r.mock.count(), 3);
}

#[test]
fn rate_limit_only_counts_when_configured_and_does_not_burn_slots_on_a_missing_config() {
    let r = rig_with(None, |c| c.drive_exchange_per_ip_per_min = 1);
    for _ in 0..5 {
        assert_eq!(err(r.svc.drive_exchange(IP, &xreq(GOOD_CODE))).1, "drive_not_configured");
    }
}

#[test]
fn server_keeps_no_token_anywhere() {
    let r = rig(Some(DRIVE_RIGHT_SECRET));
    r.svc.drive_exchange(IP, &xreq(GOOD_CODE)).unwrap();
    r.svc.drive_refresh(IP, &rreq(GOOD_REFRESH)).unwrap();
    let _ = r.svc.drive_refresh(IP, &rreq(REVOKED_REFRESH));
    let dump = common::dump(&r.svc);
    for v in [GOOD_REFRESH, REVOKED_REFRESH, "ya29", GOOD_CODE, DRIVE_RIGHT_SECRET, "KHONG-DUOC-TRA"] {
        assert!(!dump.contains(v), "CSDL chua {v}");
    }
    let dbg = format!("{:?}", r.svc);
    assert!(!dbg.contains(DRIVE_RIGHT_SECRET) && !dbg.contains("GIA-DRIVE-BI-MAT"), "{dbg}");
}

// ---------------------------------------------------------------- qua HTTP

fn post(base: &str, path: &str, body: Value) -> (u16, String) {
    let resp = reqwest::blocking::Client::new().post(format!("{base}{path}")).header("Content-Type", "application/json").body(body.to_string()).send().unwrap();
    (resp.status().as_u16(), resp.text().unwrap())
}

#[test]
fn http_routes_work_and_neither_log_nor_bodies_contain_secrets_or_tokens() {
    for secret in [DRIVE_RIGHT_SECRET, "GIA-DRIVE-BI-MAT-SAI-0099"] {
        let r = rig(Some(secret));
        let log: Arc<Mutex<Vec<String>>> = Default::default();
        let srv = serve(r.svc.clone(), "127.0.0.1:0", Some(log.clone())).unwrap();
        let x = |code: &str| json!({"client_id": DRIVE_CLIENT_ID, "code": code, "code_verifier": verifier(), "redirect_uri": REDIRECT});
        let f = |t: &str| json!({"client_id": DRIVE_CLIENT_ID, "refresh_token": t});
        let (s1, b1) = post(&srv.url(), "/v1/drive/exchange", x(GOOD_CODE));
        let (s2, b2) = post(&srv.url(), "/v1/drive/exchange", x("4/0AMaSai"));
        let (s3, b3) = post(&srv.url(), "/v1/drive/refresh", f(GOOD_REFRESH));
        let (s4, b4) = post(&srv.url(), "/v1/drive/refresh", f(REVOKED_REFRESH));
        if secret == DRIVE_RIGHT_SECRET {
            assert_eq!((s1, s2, s3, s4), (200, 400, 200, 400), "{b1} / {b2} / {b3} / {b4}");
            assert!(b1.contains("refresh_token") && b3.contains("access_token"));
        } else {
            assert_eq!((s1, s2, s3, s4), (502, 502, 502, 502), "{b1} / {b2} / {b3} / {b4}");
        }
        let logs = log.lock().unwrap().join("\n");
        for text in [&b2, &b4, &logs] {
            for v in [DRIVE_RIGHT_SECRET, "0099", GOOD_REFRESH, REVOKED_REFRESH, "4/0AMaSai", GOOD_CODE] {
                assert!(!text.contains(v), "lo {v}: {text}");
            }
        }
        // thanh cong tra token cua nguoi dung nhung KHONG tra bi mat
        assert!(!b1.contains(DRIVE_RIGHT_SECRET) && !b3.contains(DRIVE_RIGHT_SECRET));
        // nhat ky chi co METHOD DUONG-DAN TRANG-THAI
        assert!(log.lock().unwrap().iter().all(|l| l.starts_with("POST /v1/drive/") && l.split(' ').count() == 3), "{logs}");
    }
}

#[test]
fn http_without_config_is_503_and_over_limit_is_429() {
    let r = rig(None);
    let srv = serve(r.svc.clone(), "127.0.0.1:0", None).unwrap();
    let (s, b) = post(&srv.url(), "/v1/drive/exchange", json!({"client_id": DRIVE_CLIENT_ID, "code": GOOD_CODE, "code_verifier": verifier(), "redirect_uri": REDIRECT}));
    assert_eq!(s, 503, "{b}");
    assert!(b.contains("drive_not_configured"));
    assert_eq!(r.mock.count(), 0);

    let r = rig_with(Some(DRIVE_RIGHT_SECRET), |c| c.drive_refresh_per_ip_per_min = 2);
    let srv = serve(r.svc.clone(), "127.0.0.1:0", None).unwrap();
    let f = json!({"client_id": DRIVE_CLIENT_ID, "refresh_token": GOOD_REFRESH});
    assert_eq!(post(&srv.url(), "/v1/drive/refresh", f.clone()).0, 200);
    assert_eq!(post(&srv.url(), "/v1/drive/refresh", f.clone()).0, 200);
    let (s, b) = post(&srv.url(), "/v1/drive/refresh", f);
    assert_eq!(s, 429, "{b}");
    assert!(b.contains("rate_limited") && b.contains("retry_after"));
    assert_eq!(r.mock.count(), 2);
}
