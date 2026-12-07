#![allow(dead_code)]
use rlt_account_server::idtoken::{fake_claims, mint_fake};
use rlt_account_server::service::{ApiResult, LoginOutcome, LoginReq};
use rlt_account_server::{Clock, Config, Service};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;

pub fn cfg() -> Config {
    Config {
        google_client_id: "test-client.apps.invalid".into(),
        fake_provider: true,
        ..Config::default()
    }
}

pub fn svc_with(c: Config) -> (Arc<Service>, Clock) {
    let clock = Clock::system();
    (Arc::new(Service::in_memory(c, clock.clone())), clock)
}

pub fn svc() -> (Arc<Service>, Clock) {
    svc_with(cfg())
}

pub fn nonce(s: &Service) -> String {
    s.new_nonce().unwrap()["nonce"].as_str().unwrap().to_string()
}

pub fn id_token(s: &Service, sub: &str, email: &str, verified: bool, nonce: &str) -> String {
    mint_fake(&fake_claims(&s.cfg, sub, email, verified, nonce, s.clock.now()), &s.cfg.fake_secret)
}

pub fn req(s: &Service, sub: &str, email: &str, device: &str) -> LoginReq {
    let n = nonce(s);
    LoginReq {
        id_token: id_token(s, sub, email, true, &n),
        nonce: n,
        device_id: device.into(),
        device_name: format!("May {device}"),
        accept_terms: true,
        terms_version: Some(s.cfg.terms_version.clone()),
        replace_device_id: None,
    }
}

pub fn login(s: &Service, sub: &str, email: &str, device: &str) -> ApiResult<LoginOutcome> {
    s.login(&req(s, sub, email, device))
}

/// Dang nhap thanh cong, tra token phien.
pub fn token(s: &Service, sub: &str, email: &str, device: &str) -> String {
    match login(s, sub, email, device).unwrap() {
        LoginOutcome::Session { token, .. } => token,
        other => panic!("mong doi Session, nhan {other:?}"),
    }
}

pub fn ctx(s: &Service, sub: &str, email: &str, device: &str) -> rlt_account_server::service::AuthCtx {
    let t = token(s, sub, email, device);
    s.authenticate(&t).unwrap()
}

pub fn count(s: &Service, table: &str) -> i64 {
    s.with_db(|c| c.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0)).unwrap())
}

/// Toan bo noi dung CSDL dang chuoi (de quet "khong co token Google", "khong con sub").
pub fn dump(s: &Service) -> String {
    s.with_db(|c| {
        let tables: Vec<String> = c
            .prepare("SELECT name FROM sqlite_master WHERE type='table'")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(|x| x.unwrap())
            .collect();
        let mut out = String::new();
        for t in tables {
            let mut st = c.prepare(&format!("SELECT * FROM {t}")).unwrap();
            let n = st.column_count();
            let mut rows = st.query([]).unwrap();
            while let Some(r) = rows.next().unwrap() {
                for i in 0..n {
                    let v: rusqlite::types::Value = r.get(i).unwrap();
                    out.push_str(&format!("{v:?}|"));
                }
                out.push('\n');
            }
        }
        out
    })
}

pub fn http(addr: std::net::SocketAddr, method: &str, path: &str, bearer: Option<&str>, body: Option<&str>) -> (u16, String, Option<String>) {
    let mut s = TcpStream::connect(addr).unwrap();
    let b = body.unwrap_or("");
    let auth = bearer.map(|t| format!("Authorization: Bearer {t}\r\n")).unwrap_or_default();
    let ct = if path.contains("/fake-google/token") { "application/x-www-form-urlencoded" } else { "application/json" };
    let msg = format!("{method} {path} HTTP/1.1\r\nHost: x\r\n{auth}Content-Type: {ct}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{b}", b.len());
    s.write_all(msg.as_bytes()).unwrap();
    let mut raw = String::new();
    s.read_to_string(&mut raw).unwrap();
    let (head, body) = raw.split_once("\r\n\r\n").unwrap_or((&raw, ""));
    let status = head.split_whitespace().nth(1).unwrap().parse().unwrap();
    let loc = head.lines().find_map(|l| l.strip_prefix("Location: ")).map(String::from);
    (status, body.to_string(), loc)
}

/// Tat `blocked_v1` trong CSDL (da co nguoi tat va ma tham chieu) de test duong "co tat" cua backend that.
/// `blocked_v1` hieu luc = bien moi truong HOAC CSDL HOAC tep co, nen cau hinh `blocked_v1: false` chua du.
pub fn unblock_v1_in_db(s: &Service) {
    s.with_db(|c| {
        c.execute("INSERT OR IGNORE INTO admin_user (id, email, role, active, created_at, synced_at) VALUES ('au-test', 'owner@test.invalid', 'owner', 1, 1, 1)", []).unwrap();
        c.execute("UPDATE service_state SET blocked_v1 = 0, blocked_set_at = 1, blocked_set_by = 'au-test', soniox_consent_ref = 'TEST-CONSENT' WHERE id = 1", []).unwrap();
    });
}
