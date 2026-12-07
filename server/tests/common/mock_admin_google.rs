//! Google GIA cho dang nhap dashboard (code + PKCE): diem token loopback kiem tra client_id Web rieng, bi mat, redirect_uri,
//! `code` va PKCE (sha256(code_verifier) phai bang code_challenge ma may chu da gui o buoc start). Ky ID token bang khoa thu.
#![allow(dead_code)]

use crate::mock_google::sign;
use rlt_account_server::config::GOOGLE_ISSUERS;
use rlt_account_server::util::{b64url, sha256};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Mot lan goi doi code: cac cap (ten, gia tri) cua form.
pub type Form = Vec<(String, String)>;
pub type Hits = Arc<Mutex<Vec<Form>>>;

pub const ADMIN_CLIENT_ID: &str = "admin-web-gia.apps.googleusercontent.com";
pub const ADMIN_SECRET: &str = "GOCSPX-admin-gia-lap-0987654321";
pub const ADMIN_CODE: &str = "4/0AdminGoodCode";

/// Kich ban cua mot lan dang nhap: test dat truoc khi goi callback.
#[derive(Clone, Default)]
pub struct Script {
    pub email: String,
    pub nonce: String,
    pub challenge: String,
    pub redirect_uri: String,
    /// Ghi de `aud` de thu client khac.
    pub aud: Option<String>,
    pub email_verified: Option<bool>,
    pub now: i64,
    /// Co gia tri thi ky HS256 bang bi mat nay (may chu dang o che do nha cung cap gia); khong thi ky RS256 nhu Google that.
    pub hs256_secret: Option<Vec<u8>>,
}

pub struct AdminGoogle {
    pub url: String,
    pub script: Arc<Mutex<Script>>,
    pub hits: Hits,
    stop: Arc<AtomicBool>,
    addr: std::net::SocketAddr,
}

impl Drop for AdminGoogle {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = std::net::TcpStream::connect(self.addr);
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

pub fn start() -> AdminGoogle {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap();
    let script: Arc<Mutex<Script>> = Default::default();
    let hits: Hits = Default::default();
    let stop = Arc::new(AtomicBool::new(false));
    let (sc, h, st) = (script.clone(), hits.clone(), stop.clone());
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
            let sc = sc.lock().unwrap().clone();
            let verifier = get("code_verifier");
            if get("grant_type") != "authorization_code" || get("client_id") != ADMIN_CLIENT_ID || get("redirect_uri") != sc.redirect_uri {
                reply(&mut s, 400, &json!({"error": "invalid_request", "error_description": "Missing or wrong parameter"}));
            } else if get("client_secret") != ADMIN_SECRET {
                reply(&mut s, 401, &json!({"error": "invalid_client", "error_description": format!("Unauthorized: secret {} rejected", get("client_secret"))}));
            } else if get("code") != ADMIN_CODE || verifier.is_empty() || b64url(&sha256(verifier.as_bytes())) != sc.challenge {
                reply(&mut s, 400, &json!({"error": "invalid_grant", "error_description": format!("Bad Request (code {} verifier {verifier})", get("code"))}));
            } else {
                let claims = json!({
                    "iss": GOOGLE_ISSUERS[0], "aud": sc.aud.clone().unwrap_or_else(|| ADMIN_CLIENT_ID.to_string()), "sub": "sub-admin-1",
                    "email": sc.email, "email_verified": sc.email_verified.unwrap_or(true), "nonce": sc.nonce,
                    "iat": sc.now, "exp": sc.now + 3600,
                });
                let id_token = match &sc.hs256_secret { Some(k) => rlt_account_server::idtoken::mint_fake(&claims, k), None => sign(&claims) };
                reply(&mut s, 200, &json!({"id_token": id_token, "access_token": "ya29.khong-dung", "token_type": "Bearer", "expires_in": 3599}));
            }
        }
    });
    AdminGoogle { url: format!("http://{addr}/token"), script, hits, stop, addr }
}
