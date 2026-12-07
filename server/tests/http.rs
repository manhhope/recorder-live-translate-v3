mod common;
use common::*;
use rlt_account_server::http::serve;
use rlt_account_server::util::{b64url, sha256};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

fn j(s: &str) -> Value {
    serde_json::from_str(s).unwrap()
}

/// Dang nhap day du qua HTTP voi nha cung cap gia (authorize -> token -> /v1/auth/google).
fn login_http(h: &rlt_account_server::http::ServerHandle, device: &str) -> (String, Value) {
    let n = j(&http(h.addr, "POST", "/v1/auth/nonce", None, None).1);
    let verifier = "v".repeat(50);
    let challenge = b64url(&sha256(verifier.as_bytes()));
    let redirect = "http://127.0.0.1:45678/cb";
    let url = format!(
        "/fake-google/authorize?client_id={}&redirect_uri={redirect}&response_type=code&scope=openid%20email&state=st123&nonce={}&code_challenge={challenge}&code_challenge_method=S256&prompt=select_account",
        n["client_id"].as_str().unwrap(),
        n["nonce"].as_str().unwrap()
    );
    let (st, _, loc) = http(h.addr, "GET", &url, None, None);
    assert_eq!(st, 302);
    let loc = url::Url::parse(&loc.unwrap()).unwrap();
    let code = loc.query_pairs().find(|(k, _)| k == "code").unwrap().1.into_owned();
    assert!(loc.query_pairs().any(|(k, v)| k == "state" && v == "st123"));
    let form = format!("grant_type=authorization_code&code={code}&code_verifier={verifier}&redirect_uri=http%3A%2F%2F127.0.0.1%3A45678%2Fcb");
    let (st, body, _) = http(h.addr, "POST", "/fake-google/token", None, Some(&form));
    assert_eq!(st, 200);
    let id_token = j(&body)["id_token"].as_str().unwrap().to_string();
    let b = json!({"id_token": id_token, "nonce": n["nonce"], "device_id": device, "device_name": "May thu",
                   "accept_terms": true, "terms_version": n["terms_version"]});
    let (st, body, _) = http(h.addr, "POST", "/v1/auth/google", None, Some(&b.to_string()));
    assert_eq!(st, 200, "{body}");
    let v = j(&body);
    (v["session_token"].as_str().unwrap().to_string(), v)
}

#[test]
fn full_flow_over_http_and_logs_stay_clean() {
    let (s, _) = svc();
    let log = Arc::new(Mutex::new(vec![]));
    let h = serve(s.clone(), "127.0.0.1:0", Some(log.clone())).unwrap();
    assert!(h.addr.ip().is_loopback());
    assert_eq!(http(h.addr, "GET", "/healthz", None, None).0, 200);

    let (tok, v) = login_http(&h, "dev-1");
    assert_eq!(v["status"], "ok");
    assert_eq!(v["account"]["quota"]["remaining_seconds"], 3600);
    assert_eq!(v["account"]["blocked_v1"], true);

    // khong co phien: 401
    assert_eq!(http(h.addr, "GET", "/v1/account", None, None).0, 401);
    assert_eq!(http(h.addr, "POST", "/v1/lease", Some("rltsess_sai"), None).0, 401);
    let (st, body, _) = http(h.addr, "GET", "/v1/account", Some(&tok), None);
    assert_eq!(st, 200);
    assert_eq!(j(&body)["email"], "user1@example.test");

    // lease gia: day du truong R-1
    let (st, body, _) = http(h.addr, "POST", "/v1/lease", Some(&tok), Some("{}"));
    assert_eq!(st, 200, "{body}");
    let g = j(&body);
    for k in ["ws_url", "auth", "expires_at", "max_session_seconds", "region"] {
        assert!(g.get(k).is_some(), "{k}");
    }
    let lease = g["lease_id"].as_str().unwrap();
    let (st, _, _) = http(h.addr, "POST", "/v1/lease/heartbeat", Some(&tok), Some(&json!({"lease_id": lease}).to_string()));
    assert_eq!(st, 200);
    assert_eq!(http(h.addr, "POST", "/v1/lease", Some(&tok), None).0, 409);
    let (st, _, _) = http(h.addr, "POST", "/v1/lease/end", Some(&tok), Some(&json!({"lease_id": lease}).to_string()));
    assert_eq!(st, 200);

    // dang xuat
    assert_eq!(http(h.addr, "POST", "/v1/auth/signout", Some(&tok), Some("{}")).0, 200);
    assert_eq!(http(h.addr, "GET", "/v1/account", Some(&tok), None).0, 401);

    // nhat ky: chi "METHOD DUONG-DAN TRANG-THAI", khong token, khong query, khong JWT (AC-B18.7, NF-9)
    let all = log.lock().unwrap().join("\n");
    assert!(all.contains("POST /v1/auth/google 200"));
    for bad in ["eyJ", "rltsess_", "st123", "code=", "code_verifier", "user1@example.test", "?"] {
        assert!(!all.contains(bad), "nhat ky chua {bad:?}");
    }
    assert!(!dump(&s).contains("eyJ"));
    assert_eq!(s.fake.revoke_calls(), 0);
}

#[test]
fn fake_idp_checks_pkce_and_redirect_and_is_single_use() {
    let (s, _) = svc();
    let h = serve(s.clone(), "127.0.0.1:0", None).unwrap();
    let n = j(&http(h.addr, "POST", "/v1/auth/nonce", None, None).1);
    let nonce = n["nonce"].as_str().unwrap();
    let challenge = b64url(&sha256(b"verifier-ok"));
    let base = format!("/fake-google/authorize?client_id=test-client.apps.invalid&response_type=code&state=s&nonce={nonce}&code_challenge={challenge}&code_challenge_method=S256");
    // redirect khong phai 127.0.0.1: tu choi
    assert_eq!(http(h.addr, "GET", &format!("{base}&redirect_uri=https%3A%2F%2Fevil.example%2Fcb"), None, None).0, 400);
    assert_eq!(http(h.addr, "GET", &format!("{base}&redirect_uri=http%3A%2F%2Flocalhost%3A1%2Fcb"), None, None).0, 400);
    let (_, _, loc) = http(h.addr, "GET", &format!("{base}&redirect_uri=http%3A%2F%2F127.0.0.1%3A1%2Fcb"), None, None);
    let code = url::Url::parse(&loc.unwrap()).unwrap().query_pairs().find(|(k, _)| k == "code").unwrap().1.into_owned();
    let tok = |verifier: &str, code: &str| {
        http(h.addr, "POST", "/fake-google/token", None,
             Some(&format!("grant_type=authorization_code&code={code}&code_verifier={verifier}&redirect_uri=http%3A%2F%2F127.0.0.1%3A1%2Fcb")))
    };
    assert_eq!(tok("verifier-sai", &code).0, 400); // PKCE sai (va ma bi huy)
    assert_eq!(tok("verifier-ok", &code).0, 400); // ma da dung
    let (_, _, loc) = http(h.addr, "GET", &format!("{base}&redirect_uri=http%3A%2F%2F127.0.0.1%3A1%2Fcb"), None, None);
    let code2 = url::Url::parse(&loc.unwrap()).unwrap().query_pairs().find(|(k, _)| k == "code").unwrap().1.into_owned();
    assert_eq!(tok("verifier-ok", &code2).0, 200);
}

#[test]
fn fake_idp_routes_do_not_exist_when_flag_is_off() {
    let mut c = cfg();
    c.fake_provider = false;
    let (s, _) = svc_with(c);
    let h = serve(s, "127.0.0.1:0", None).unwrap();
    assert_eq!(http(h.addr, "GET", "/fake-google/authorize?x=1", None, None).0, 404);
    assert_eq!(http(h.addr, "POST", "/fake-google/token", None, Some("a=b")).0, 404);
}

#[test]
fn blocked_v1_over_http_returns_403_with_code() {
    let mut c = cfg();
    c.lease_backend = rlt_account_server::LeaseBackend::Real;
    let (s, _) = svc_with(c);
    let h = serve(s.clone(), "127.0.0.1:0", None).unwrap();
    let (tok, _) = login_http(&h, "dev-1");
    let (st, body, _) = http(h.addr, "POST", "/v1/lease", Some(&tok), None);
    assert_eq!(st, 403);
    assert_eq!(j(&body)["error"], "blocked_v1");
}

#[test]
fn device_limit_over_http_returns_409_with_device_list() {
    let (s, _) = svc();
    let h = serve(s, "127.0.0.1:0", None).unwrap();
    for i in 1..=5 {
        login_http(&h, &format!("dev-{i}"));
    }
    let n = j(&http(h.addr, "POST", "/v1/auth/nonce", None, None).1);
    let tok = id_token_for_http(&n);
    let b = json!({"id_token": tok, "nonce": n["nonce"], "device_id": "dev-6", "device_name": "x", "accept_terms": true, "terms_version": n["terms_version"]});
    let (st, body, _) = http(h.addr, "POST", "/v1/auth/google", None, Some(&b.to_string()));
    assert_eq!(st, 409);
    assert_eq!(j(&body)["error"], "device_limit");
    assert_eq!(j(&body)["devices"].as_array().unwrap().len(), 5);
}

fn id_token_for_http(n: &Value) -> String {
    // cung danh tinh gia mac dinh cua fake_authorize
    let mut c = cfg();
    c.google_client_id = n["client_id"].as_str().unwrap().to_string();
    rlt_account_server::idtoken::mint_fake(
        &rlt_account_server::idtoken::fake_claims(&c, "fake-sub-1", "user1@example.test", true, n["nonce"].as_str().unwrap(), now()),
        &c.fake_secret,
    )
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64
}
