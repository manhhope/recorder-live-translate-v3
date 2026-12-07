//! Google GIA cho Drive: diem `token` HTTP loopback. Khong mang that, khong client that, khong bi mat that.
//! Dung chung cho `server/tests/drive_exchange.rs` va `crates/rlt-features/tests/drive_server_exchange.rs`.
#![allow(dead_code)]

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub const DRIVE_CLIENT_ID: &str = "drive-client-gia.apps.invalid";
/// Bi mat DUNG ma Google gia chap nhan (gia tri thu, khong phai bi mat that).
pub const DRIVE_RIGHT_SECRET: &str = "GIA-DRIVE-BI-MAT-DUNG-7788";
pub const GOOD_CODE: &str = "4/0ADriveGoodCode";
pub const GOOD_REFRESH: &str = "1//0gDriveGoodRefreshToken";
pub const REVOKED_REFRESH: &str = "1//0gDriveRevokedRefreshToken";
pub const SCOPE: &str = "https://www.googleapis.com/auth/drive.file";

/// Moi lan goi: danh sach (khoa, gia tri) da gui toi diem token.
pub type Hits = Vec<Vec<(String, String)>>;

pub struct Mock {
    pub url: String,
    pub hits: Arc<Mutex<Hits>>,
    /// Gia tri truong `scope` Google tra ve (None = khong tra truong nay).
    pub scope: Arc<Mutex<Option<String>>>,
    stop: Arc<AtomicBool>,
    addr: std::net::SocketAddr,
}

impl Drop for Mock {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = std::net::TcpStream::connect(self.addr);
    }
}

impl Mock {
    pub fn count(&self) -> usize {
        self.hits.lock().unwrap().len()
    }
    pub fn field(&self, i: usize, key: &str) -> String {
        self.hits.lock().unwrap()[i].iter().find(|(a, _)| a == key).map(|(_, v)| v.clone()).unwrap_or_default()
    }
}

fn read_req(s: &mut std::net::TcpStream) -> Vec<u8> {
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
            let cl: usize = head.lines().find_map(|l| l.strip_prefix("content-length:")).and_then(|v| v.trim().parse().ok()).unwrap_or(0);
            if buf.len() >= p + 4 + cl {
                break;
            }
        }
    }
    buf
}

fn reply(s: &mut std::net::TcpStream, status: u16, v: &Value) {
    let body = v.to_string();
    let _ = write!(s, "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
}

/// Google gia cho client Drive `DRIVE_CLIENT_ID` voi bi mat `DRIVE_RIGHT_SECRET`.
/// - `authorization_code`: doi `GOOD_CODE` (kem `code_verifier`) lay access + refresh token (kem ca `id_token` de thu bi bo);
/// - `refresh_token`: `GOOD_REFRESH` ok, `REVOKED_REFRESH` -> `invalid_grant`.
///
/// Khi tu choi, no CO TINH lap lai bi mat/token nhan duoc trong `error_description` de test che.
pub fn start() -> Mock {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap();
    let hits: Arc<Mutex<Hits>> = Default::default();
    let scope: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(Some(SCOPE.to_string())));
    let stop = Arc::new(AtomicBool::new(false));
    let (h, sc, st) = (hits.clone(), scope.clone(), stop.clone());
    std::thread::spawn(move || {
        for conn in l.incoming() {
            if st.load(Ordering::SeqCst) {
                break;
            }
            let Ok(mut s) = conn else { continue };
            let buf = read_req(&mut s);
            let p = buf.windows(4).position(|w| w == b"\r\n\r\n").map(|p| p + 4).unwrap_or(buf.len());
            let form: Vec<(String, String)> = url::form_urlencoded::parse(&buf[p..]).into_owned().collect();
            let get = |k: &str| form.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone()).unwrap_or_default();
            h.lock().unwrap().push(form.clone());
            let sent_secret = get("client_secret");
            let grant = get("grant_type");
            let mut tok = json!({"access_token": "ya29.GIA-ACCESS", "expires_in": 3599, "token_type": "Bearer", "id_token": "KHONG-DUOC-TRA-CHO-APP"});
            if let Some(scope) = sc.lock().unwrap().clone() {
                tok["scope"] = json!(scope);
            }
            if get("client_id") != DRIVE_CLIENT_ID || !matches!(grant.as_str(), "authorization_code" | "refresh_token") {
                reply(&mut s, 400, &json!({"error": "invalid_request", "error_description": "Missing required parameter"}));
            } else if sent_secret != DRIVE_RIGHT_SECRET {
                reply(&mut s, 401, &json!({"error": "invalid_client", "error_description": format!("Unauthorized: secret {sent_secret} rejected")}));
            } else if grant == "authorization_code" {
                if get("code") != GOOD_CODE || get("code_verifier").is_empty() {
                    reply(&mut s, 400, &json!({"error": "invalid_grant", "error_description": format!("Bad Request code {} (secret {sent_secret})", get("code"))}));
                } else {
                    tok["refresh_token"] = json!(GOOD_REFRESH);
                    reply(&mut s, 200, &tok);
                }
            } else if get("refresh_token") == GOOD_REFRESH {
                reply(&mut s, 200, &tok);
            } else {
                reply(&mut s, 400, &json!({"error": "invalid_grant", "error_description": format!("Token has been expired or revoked: {} (secret {sent_secret})", get("refresh_token"))}));
            }
        }
    });
    Mock { url: format!("http://{addr}/token"), hits, scope, stop, addr }
}
