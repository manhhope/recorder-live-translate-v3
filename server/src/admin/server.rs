//! May chu HTTP rieng cua dashboard (cong rieng, router rieng). Khong dung chung doc/ghi request voi `http.rs` cua app:
//! doc cookie, `Origin`, `Sec-Fetch-Site`, `X-CSRF-Token`; KHONG doc `Authorization` (dashboard khong nhan token phien cua app).
//! Nhat ky truy cap chi ghi "METHOD DUONG-DAN TRANG-THAI", khong query, khong than yeu cau.

use super::{AdminService, Principal};
use crate::service::ApiError;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

const MAX_BODY: usize = 64 * 1024;
const MAX_LINE: u64 = 8 * 1024;
const MAX_HEADERS: usize = 64;
/// So ket noi xu ly dong thoi toi da; vuot thi tra 503 `admin_unavailable` (ADR muc 15).
pub const MAX_CONNECTIONS: usize = 32;

pub struct AdminRequest {
    pub method: String,
    /// Duong dan DAY DU, gom tien to `/admin/api/v1`.
    pub path: String,
    pub query: Vec<(String, String)>,
    pub cookies: Vec<(String, String)>,
    pub origin: Option<String>,
    pub sec_fetch_site: Option<String>,
    pub csrf: Option<String>,
    /// `Tailscale-User-Login`: CHI ghi lai de truy vet, khong bao gio dung de cho phep (ADR muc 5).
    pub tailscale_user: Option<String>,
    /// Gia tri `Authorization: Bearer ...` (chi R87/R88 dung, voi token dich vu cua Javis; moi route khac bo qua).
    pub bearer: Option<String>,
    /// `Cf-Access-Jwt-Assertion` (C6): chi doc de kiem khi cau hinh Access bat.
    pub cf_access_jwt: Option<String>,
    /// Email trong `Cf-Access-Jwt-Assertion` DA XAC MINH (C6). Chi co khi lop Access bat va token hop le.
    pub access_email: Option<String>,
    /// IP nguon DA XAC MINH (C1): dia chi ket noi that, hoac `CF-Connecting-IP` khi co bat VA ket noi den tu loopback.
    /// `None` khi khong co socket (request kiem thu/noi bo).
    pub client_ip: Option<IpAddr>,
    pub body: Vec<u8>,
    pub request_id: String,
    pub params: Vec<(String, String)>,
    pub principal: Option<Principal>,
}

impl AdminRequest {
    /// Request kiem thu/noi bo (khong qua socket).
    pub fn new(method: &str, path: &str) -> AdminRequest {
        let (p, q) = match path.split_once('?') {
            Some((p, q)) => (p, q),
            None => (path, ""),
        };
        AdminRequest {
            method: method.into(),
            path: p.into(),
            query: url::form_urlencoded::parse(q.as_bytes()).into_owned().collect(),
            cookies: vec![],
            origin: None,
            sec_fetch_site: None,
            csrf: None,
            tailscale_user: None,
            bearer: None,
            cf_access_jwt: None,
            access_email: None,
            client_ip: None,
            body: vec![],
            request_id: String::new(),
            params: vec![],
            principal: None,
        }
    }

    pub fn query_param(&self, k: &str) -> Option<&str> {
        self.query.iter().find(|(a, _)| a == k).map(|(_, v)| v.as_str())
    }

    pub fn cookie(&self, k: &str) -> Option<&str> {
        self.cookies.iter().find(|(a, _)| a == k).map(|(_, v)| v.as_str())
    }
}

#[derive(Debug)]
pub struct AdminResponse {
    pub status: u16,
    pub content_type: &'static str,
    pub headers: Vec<(String, String)>,
    pub body: String,
    /// Than nhi phan co san (tai nguyen giao dien nhung trong file chay). Co gia tri thi thay `body`.
    pub static_body: Option<&'static [u8]>,
    /// Phan hoi cua giao dien tinh: dung CSP rieng co `style-src 'unsafe-inline'` (xem `ui::UI_CSP`).
    pub ui: bool,
}

impl AdminResponse {
    pub fn json(status: u16, v: Value) -> AdminResponse {
        AdminResponse { status, content_type: "application/json", headers: vec![], body: v.to_string(), static_body: None, ui: false }
    }

    pub fn redirect(location: &str) -> AdminResponse {
        AdminResponse { status: 302, content_type: "text/plain", headers: vec![("Location".into(), location.into())], body: String::new(), static_body: None, ui: false }
    }

    pub fn header(mut self, k: &str, v: &str) -> AdminResponse {
        self.headers.push((k.into(), v.into()));
        self
    }

    /// Phan hoi loi phang (ADR muc 15): `{error, message, request_id, ...extra}`.
    pub fn error(e: &ApiError, request_id: &str) -> AdminResponse {
        let mut v = json!({"error": e.code, "message": e.message, "request_id": request_id});
        if let Some(Value::Object(m)) = &e.extra {
            for (k, val) in m {
                v[k] = val.clone();
            }
        }
        let mut r = AdminResponse::json(e.status, v);
        if let Some(Value::Object(m)) = &e.extra {
            if let Some(secs) = m.get("retry_after").and_then(Value::as_i64) {
                r = r.header("Retry-After", &secs.to_string());
            }
        }
        r
    }
}

fn read_line(rd: &mut BufReader<TcpStream>) -> Option<String> {
    let mut s = String::new();
    let n = rd.by_ref().take(MAX_LINE).read_line(&mut s).ok()?;
    if n == 0 || (!s.ends_with('\n') && n as u64 >= MAX_LINE) {
        return None;
    }
    Some(s)
}

/// `trust_cf`: chi tin `CF-Connecting-IP` khi ket noi den tu loopback (cloudflared cung may) va co nay bat (C1).
pub fn read_request(stream: &TcpStream, trust_cf: bool) -> Option<AdminRequest> {
    let real_peer = stream.peer_addr().ok().map(|a| a.ip());
    let (mut cf_header, mut cf_count) = (None::<String>, 0usize);
    let mut rd = BufReader::new(stream.try_clone().ok()?);
    let line = read_line(&mut rd)?;
    let mut it = line.split_whitespace();
    let method = it.next()?.to_string();
    let target = it.next()?.to_string();
    let mut req = AdminRequest::new(&method, "/");
    let url = url::Url::parse(&format!("http://local{target}")).ok()?;
    req.path = url.path().to_string();
    req.query = url.query_pairs().into_owned().collect();
    let mut len = 0usize;
    for _ in 0..MAX_HEADERS {
        let h = read_line(&mut rd)?;
        if h == "\r\n" || h == "\n" {
            let mut body = vec![0u8; len];
            rd.read_exact(&mut body).ok()?;
            req.body = body;
            // Nhieu tieu de `CF-Connecting-IP` la dau hieu bi chen: bo het, dung dia chi ket noi that.
            let cf = if cf_count == 1 { cf_header.as_deref() } else { None };
            req.client_ip = crate::http::client_ip(real_peer, cf, trust_cf);
            return Some(req);
        }
        let Some((k, v)) = h.split_once(':') else { continue };
        let (k, v) = (k.trim().to_ascii_lowercase(), v.trim());
        match k.as_str() {
            "content-length" => {
                len = v.parse().ok()?;
                if len > MAX_BODY {
                    return None;
                }
            }
            "cookie" => {
                for part in v.split(';') {
                    if let Some((n, val)) = part.trim().split_once('=') {
                        req.cookies.push((n.trim().to_string(), val.trim().to_string()));
                    }
                }
            }
            "origin" => req.origin = Some(v.to_string()),
            "sec-fetch-site" => req.sec_fetch_site = Some(v.to_ascii_lowercase()),
            "x-csrf-token" => req.csrf = Some(v.to_string()),
            "cf-connecting-ip" => {
                cf_count += 1;
                cf_header = Some(v.to_string());
            }
            "cf-access-jwt-assertion" => req.cf_access_jwt = Some(v.chars().take(8192).collect()),
            "tailscale-user-login" => req.tailscale_user = Some(v.chars().take(254).collect()),
            // Bearer chi duoc doc de R87/R88 (token dich vu cua Javis) kiem tra; token cua app KHONG hop le o day vi dashboard
            // chi so khop ban bam voi bang `admin_service_token`.
            "authorization" => {
                if let Some(t) = v.strip_prefix("Bearer ").or_else(|| v.strip_prefix("bearer ")) {
                    req.bearer = Some(t.trim().chars().take(128).collect());
                }
            }
            _ => {}
        }
    }
    None
}

pub fn write_response(mut stream: TcpStream, r: &AdminResponse) {
    let reason = match r.status {
        200 => "OK",
        202 => "Accepted",
        302 => "Found",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        410 => "Gone",
        422 => "Unprocessable Entity",
        429 => "Too Many Requests",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        _ => "Error",
    };
    let body: &[u8] = r.static_body.unwrap_or(r.body.as_bytes());
    let mut head = format!("HTTP/1.1 {} {reason}\r\nContent-Type: {}\r\nContent-Length: {}\r\n", r.status, r.content_type, body.len());
    for (k, v) in security_headers() {
        let v = if r.ui && k == "Content-Security-Policy" { super::ui::UI_CSP } else { v };
        head.push_str(&format!("{k}: {v}\r\n"));
    }
    for (k, v) in &r.headers {
        // Chong chen dau dong tu gia tri: header do server tao, nhung phong thu rieng lop nay.
        if !k.contains(['\r', '\n']) && !v.contains(['\r', '\n']) {
            head.push_str(&format!("{k}: {v}\r\n"));
        }
    }
    head.push_str("Connection: close\r\n\r\n");
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
}

/// Header an toan tren MOI phan hoi (ADR muc 4). Khong co CORS: khong bao gio gui `Access-Control-Allow-*`.
pub fn security_headers() -> [(&'static str, &'static str); 5] {
    [
        ("Cache-Control", "no-store"),
        ("Content-Security-Policy", "default-src 'self'; frame-ancestors 'none'"),
        ("X-Frame-Options", "DENY"),
        ("Referrer-Policy", "no-referrer"),
        ("X-Content-Type-Options", "nosniff"),
    ]
}

/// Chay vong nhan ket noi. Tra (dia chi, co dung, luong).
pub fn spawn(admin: Arc<AdminService>, listener: TcpListener, log: Option<crate::http::LogSink>) -> std::io::Result<(SocketAddr, Arc<AtomicBool>, JoinHandle<()>)> {
    let addr = listener.local_addr()?;
    let stop = Arc::new(AtomicBool::new(false));
    let stop2 = stop.clone();
    let active = Arc::new(AtomicUsize::new(0));
    let thread = std::thread::spawn(move || {
        for conn in listener.incoming() {
            if stop2.load(Ordering::SeqCst) {
                break;
            }
            let Ok(stream) = conn else { continue };
            if active.fetch_add(1, Ordering::SeqCst) >= MAX_CONNECTIONS {
                active.fetch_sub(1, Ordering::SeqCst);
                let e = ApiError::new(503, "admin_unavailable", "qua nhieu ket noi dong thoi");
                write_response(stream, &AdminResponse::error(&e, "-"));
                continue;
            }
            let (admin, log, active) = (admin.clone(), log.clone(), active.clone());
            std::thread::spawn(move || {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                if let Some(req) = read_request(&stream, admin.cfg.trust_cf_connecting_ip) {
                    let (method, path) = (req.method.clone(), req.path.clone());
                    let resp = admin.handle(req);
                    let line = format!("{method} {path} {}", resp.status);
                    match &log {
                        Some(l) => l.lock().unwrap().push(line),
                        None => println!("{line}"),
                    }
                    write_response(stream, &resp);
                }
                active.fetch_sub(1, Ordering::SeqCst);
            });
        }
    });
    Ok((addr, stop, thread))
}
