//! Google GIA cho kiem thu doi code o may chu: diem `token` HTTP loopback + nguon JWKS.
//! Khoa RSA duoi day chi sinh ra de kiem thu, khong lien quan Google, khong phai bi mat.
//! Dung chung cho `server/tests/google_exchange.rs` va `crates/rlt-account/tests/server_exchange.rs`.
#![allow(dead_code)]

use rlt_account_server::config::{GOOGLE_DESKTOP_CLIENT_ID, GOOGLE_ISSUERS};
use rlt_account_server::jwks::{Jwk, JwksCache, JwksSource, KeySet};
use rlt_account_server::util::{b64url, b64url_decode};
use ring::rand::SystemRandom;
use ring::signature::{RsaKeyPair, RSA_PKCS1_SHA256};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

const PK8_A: &str = "MIIEvgIBADANBgkqhkiG9w0BAQEFAASCBKgwggSkAgEAAoIBAQCuIgcNMY1_agQh2cdnOlevpxLcqv_0ZUuUq01LF7_Fs1O422pVkh2fVQPaWlVJj-db3j8-iEwHIIhAR09mfaD4_85XRtn7nQVgx1ein25231ZVigr3cCPh4tkL7GSzPFmbP5-Tj8w-OXwm9zY-43lJNzpNjWbG5QTPbhZu4KJjJCzjb0uyeRYMZHp0f2LW6ZgC6k1BVVfpifGbOevJZBlq6eVQC2tp8nbvmDygfN1uziheFOf2z2yQR278v_sh9M4jJFeRNYOogrL20CYwuiid4Gm7f0rSthP8vjX3klTz8_hDwrLE5zi5_9w0m4hik5dDKgA-AgmMbsto3uWBox17AgMBAAECggEACmirTj0XjbW7IIDhnAiPREcy5_Dq0uOZNH5W5PW692jkSMkI3quYzLTqwYsjzP1moYWz9xtzm_t0WY9JrkE1NZ0o6uunzRQSRbo0wVpRYpawFPXm-OqBopeKTN2pGVOysYaIlewDE_cgtj2RxwmW7ur3t7oLmjkHZBTbD26rFkzyQhXOYJ5DMiUVcUIE5F7334Z0DtID-yb5YqwHzCKZ4FK_iTMQewJ_VU983AZlRmJk2DlNcTtdWVWCEqkFp11Lfyy206sH6vDeq3Pwm0LvEnHH9oYr-3ZKOx18DsPpB43oJQMlutDySMF3bBoZ84--JFDPvmmJIskWILW9fmsnfQKBgQD1F6cSnuaS4Kwr98cCKX8p008IkXy8nmykjpWi-aSYLuhx3spgspU8arGLgCvu2JIMTxn9uzwyWBQBH6jcOMhP_Kvu3UoK10lLbgkzNGD-nZZ21VVzqXxQrZxm9ib32d9ICSMc_2dQorcGrZWp-CrCDHPThCamqUEdTA1AwU-nNwKBgQC14e5KXarmNh_o6hUQToo0x0HmVuco02Z0k0OBnt_iR-QNu2J0m4cHXUeGtvV1SHW7PPFUpjw-hP5wLCeqd-3ua3a-FmAlE2949ggQeiPiQdeg_5MuQsqgWq8-HPcwTust9qSAw7lGgVw7EszhzZhDF5vvBedPIaLrdG0gFbnV3QKBgQDc7v5fTbghrL_nPos5irijtmTnH2bnDJR43kNLT2is-pP0mdWqxzC57p-vVdHEk5tL1z5huBdydm1J-gUYx2Lin61JPFeTYDAk-8L1UoEg5GOPKY3HHn_-phF3yuqjv9WDtSDe8ehrCtKcBXwFZLz-gYUjpVvGHoqg4z6LIfcwjwKBgE94PyDZGmHqBjlDhh6Q4ow6_80_7VKGQ77t1VIec94v4TIqzNL8XZxXInh3Gnq7RU2hTCTbWXlLrMygTliKfDhvVfuqVSn9-vfUMCPa6jDi6e9bnBhbcKNt3CH8j_jYkqOLn8bvPdXTkdPx2_lRVpUCDMz8PFvz63aLcV7Sf1c1AoGBAMkNuZ0ytJ6wdej-qvPAXXJZxvBUH1cVI40Is588pGXxpQkxrdGIglgag-sDOJ1cbQnsOuvqht3WdzyuloDVjcoqqAMS8txea6ah2oYcPUmyVY7r-GXNpIHVelA1cPBafOtwBke-Lhm2dm2AWDDpNQp-tX7vhWR09Ympue6ikYYq";
const N_A: &str = "riIHDTGNf2oEIdnHZzpXr6cS3Kr_9GVLlKtNSxe_xbNTuNtqVZIdn1UD2lpVSY_nW94_PohMByCIQEdPZn2g-P_OV0bZ-50FYMdXop9udt9WVYoK93Aj4eLZC-xkszxZmz-fk4_MPjl8Jvc2PuN5STc6TY1mxuUEz24WbuCiYyQs429LsnkWDGR6dH9i1umYAupNQVVX6YnxmznryWQZaunlUAtrafJ275g8oHzdbs4oXhTn9s9skEdu_L_7IfTOIyRXkTWDqIKy9tAmMLooneBpu39K0rYT_L4195JU8_P4Q8KyxOc4uf_cNJuIYpOXQyoAPgIJjG7LaN7lgaMdew";

pub const GOOD_CODE: &str = "4/0AGoodCodeFromGoogle";
/// Bi mat DUNG ma Google gia chap nhan (gia tri thu).
pub const RIGHT_SECRET: &str = "GOCSPX-gia-lap-dung-1234567890";

fn pair() -> RsaKeyPair {
    RsaKeyPair::from_pkcs8(&b64url_decode(PK8_A).unwrap()).expect("khoa thu hop le")
}

pub struct KeySrc;
impl JwksSource for KeySrc {
    fn fetch(&self) -> Result<KeySet, String> {
        Ok(KeySet { keys: vec![Jwk { kid: "kid-a".into(), n: b64url_decode(N_A).unwrap(), e: vec![1, 0, 1] }], max_age: Some(3600) })
    }
}

pub fn jwks() -> JwksCache {
    JwksCache::new(Box::new(KeySrc))
}

pub fn sign(claims: &Value) -> String {
    let key = pair();
    let signing = format!("{}.{}", b64url(json!({"alg": "RS256", "typ": "JWT", "kid": "kid-a"}).to_string().as_bytes()), b64url(claims.to_string().as_bytes()));
    let mut sig = vec![0u8; key.public().modulus_len()];
    key.sign(&RSA_PKCS1_SHA256, &SystemRandom::new(), signing.as_bytes(), &mut sig).expect("ky");
    format!("{signing}.{}", b64url(&sig))
}

pub fn claims(nonce: &str, now: i64) -> Value {
    json!({
        "iss": GOOGLE_ISSUERS[0], "aud": GOOGLE_DESKTOP_CLIENT_ID, "sub": "1234567890",
        "email": "chu@example.test", "email_verified": true, "nonce": nonce,
        "iat": now, "exp": now + 3600,
    })
}

/// Cach ID token sai de test xac minh sau khi doi code.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mint {
    Good,
    WrongAud,
    WrongNonce,
    EmailUnverified,
    Expired,
}

pub struct Mock {
    pub url: String,
    /// Moi lan goi: danh sach (khoa, gia tri) da gui toi diem token.
    pub hits: Arc<Mutex<Hits>>,
    /// Nonce se ghi vao ID token (test dat sau khi lay nonce tu may chu).
    pub nonce: Arc<Mutex<String>>,
    pub mint: Arc<Mutex<Mint>>,
    stop: Arc<AtomicBool>,
    addr: std::net::SocketAddr,
}

impl Drop for Mock {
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

/// Google gia: chi doi `code` neu `client_id` dung, `client_secret` = `RIGHT_SECRET`, `code` = `GOOD_CODE`.
/// Khi tu choi, no CO TINH lap lai bi mat nhan duoc trong `error_description` de test che bi mat.
pub fn start(now: impl Fn() -> i64 + Send + Sync + 'static) -> Mock {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap();
    let hits: Arc<Mutex<Hits>> = Default::default();
    let nonce: Arc<Mutex<String>> = Default::default();
    let mint = Arc::new(Mutex::new(Mint::Good));
    let stop = Arc::new(AtomicBool::new(false));
    let (h, n, m, st) = (hits.clone(), nonce.clone(), mint.clone(), stop.clone());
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
            if get("grant_type") != "authorization_code" || get("client_id") != GOOD_CLIENT_ID {
                reply(&mut s, 400, &json!({"error": "invalid_request", "error_description": "Missing required parameter"}));
            } else if sent_secret != RIGHT_SECRET {
                reply(&mut s, 401, &json!({"error": "invalid_client", "error_description": format!("Unauthorized: secret {sent_secret} rejected")}));
            } else if get("code") != GOOD_CODE || get("code_verifier").is_empty() {
                reply(&mut s, 400, &json!({"error": "invalid_grant", "error_description": format!("Bad Request (secret {sent_secret})")}));
            } else {
                let t = now();
                let nonce = n.lock().unwrap().clone();
                let mut c = claims(&nonce, t);
                match *m.lock().unwrap() {
                    Mint::Good => {}
                    Mint::WrongAud => c["aud"] = json!("client-khac.apps.googleusercontent.com"),
                    Mint::WrongNonce => c["nonce"] = json!("nonce-khac"),
                    Mint::EmailUnverified => c["email_verified"] = json!(false),
                    Mint::Expired => c["exp"] = json!(t - 10),
                }
                reply(&mut s, 200, &json!({"id_token": sign(&c), "access_token": "ya29.khong-dung", "token_type": "Bearer", "expires_in": 3599}));
            }
        }
    });
    Mock { url: format!("http://{addr}/token"), hits, nonce, mint, stop, addr }
}

pub const GOOD_CLIENT_ID: &str = GOOGLE_DESKTOP_CLIENT_ID;

/// Cau hinh may chu o duong Google THAT, tro toi Google gia (bi mat chi dat o may chu).
pub fn config(secret: Option<&str>, token_url: &str) -> rlt_account_server::Config {
    rlt_account_server::Config {
        google_client_secret: secret.and_then(rlt_account_server::config::Secret::new),
        google_token_url: token_url.into(),
        ..rlt_account_server::Config::default()
    }
}

/// Moi phan tu = cac cap (ten, gia tri) cua mot lan goi doi code.
pub type Hits = Vec<Vec<(String, String)>>;

impl Mock {
    /// Bi mat ma Google gia nhan duoc o lan goi thu `i`.
    pub fn secret_seen(&self, i: usize) -> String {
        self.hits.lock().unwrap()[i].iter().find(|(a, _)| a == "client_secret").map(|(_, v)| v.clone()).unwrap_or_default()
    }
}
