//! May chu HTTP toi gian (std::net) cho dich vu gia lap. Chi bind 127.0.0.1 theo mac dinh.
//! Nhat ky truy cap chi ghi "METHOD DUONG-DAN TRANG-THAI": khong than yeu cau, khong query (AC-B18.7, NF-9).

use crate::drive_exchange::{DriveExchangeReq, DriveRefreshReq};
use crate::google_exchange::ExchangeReq;
use crate::lease::RenewReq;
use crate::service::{ApiError, ApiResult, AuthCtx, Intent, LoginOutcome, LoginReq, Service};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

pub type LogSink = Arc<Mutex<Vec<String>>>;

pub struct Request {
    pub method: String,
    pub path: String,
    pub query: Vec<(String, String)>,
    pub bearer: Option<String>,
    pub body: Vec<u8>,
    /// Dia chi ket noi that (de gioi han tan suat); `None` khi khong biet (kiem thu goi `handle` truc tiep).
    pub peer: Option<std::net::IpAddr>,
}

pub struct Response {
    pub status: u16,
    pub content_type: &'static str,
    pub location: Option<String>,
    pub body: String,
}

fn json_resp(status: u16, v: Value) -> Response {
    Response { status, content_type: "application/json", location: None, body: v.to_string() }
}

fn err_resp(e: ApiError) -> Response {
    let mut v = json!({"error": e.code, "message": e.message});
    if let Some(Value::Object(m)) = e.extra {
        for (k, val) in m {
            v[k] = val;
        }
    }
    json_resp(e.status, v)
}

fn parse_json(body: &[u8]) -> ApiResult<Value> {
    if body.is_empty() {
        return Ok(json!({}));
    }
    serde_json::from_slice(body).map_err(|_| ApiError::new(400, "bad_json", "than yeu cau khong phai JSON"))
}

/// Than rong hoac hong coi nhu `{}` (cho `/v1/lease`, von khong can than).
fn parse_json_or_empty(body: &[u8]) -> Value {
    parse_json(body).unwrap_or_else(|_| json!({}))
}

/// So giay tich luy app bao: `reported_seconds` (ADR muc 19.6), con `elapsed_seconds` la ten cu cua cung truong.
fn reported_of(b: &Value) -> Option<i64> {
    b.get("reported_seconds").or_else(|| b.get("elapsed_seconds")).and_then(Value::as_i64)
}

fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}

fn auth(svc: &Service, r: &Request) -> ApiResult<AuthCtx> {
    let t = r.bearer.as_deref().ok_or_else(|| ApiError::new(401, "session_invalid", "thieu phien"))?;
    svc.authenticate(t)
}

fn login_req(b: &Value) -> LoginReq {
    LoginReq {
        id_token: s(b, "id_token"),
        nonce: s(b, "nonce"),
        device_id: s(b, "device_id"),
        device_name: s(b, "device_name"),
        accept_terms: b.get("accept_terms").and_then(Value::as_bool).unwrap_or(false),
        terms_version: b.get("terms_version").and_then(Value::as_str).map(String::from),
        replace_device_id: b.get("replace_device_id").and_then(Value::as_str).map(String::from),
    }
}

pub fn handle(svc: &Service, r: &Request) -> Response {
    match route(svc, r) {
        Ok(resp) => resp,
        Err(e) => err_resp(e),
    }
}

fn route(svc: &Service, r: &Request) -> ApiResult<Response> {
    let ok = |v: Value| Ok(json_resp(200, v));
    match (r.method.as_str(), r.path.as_str()) {
        ("GET", "/healthz") => ok(json!({"ok": true})),
        ("POST", "/v1/auth/nonce") => match r.peer {
            Some(ip) => ok(svc.new_nonce_for(&ip.to_string())?),
            None => ok(svc.new_nonce_for("unknown")?),
        },
        ("POST", "/v1/auth/google/exchange") => {
            let b = parse_json(&r.body)?;
            ok(svc.exchange_code(&ExchangeReq {
                code: s(&b, "code"),
                code_verifier: s(&b, "code_verifier"),
                redirect_uri: s(&b, "redirect_uri"),
                nonce: s(&b, "nonce"),
            })?)
        }
        ("POST", "/v1/drive/exchange") => {
            let b = parse_json(&r.body)?;
            let ip = r.peer.map_or_else(|| "unknown".to_string(), |ip| ip.to_string());
            ok(svc.drive_exchange(
                &ip,
                &DriveExchangeReq { client_id: s(&b, "client_id"), code: s(&b, "code"), code_verifier: s(&b, "code_verifier"), redirect_uri: s(&b, "redirect_uri") },
            )?)
        }
        ("POST", "/v1/drive/refresh") => {
            let b = parse_json(&r.body)?;
            let ip = r.peer.map_or_else(|| "unknown".to_string(), |ip| ip.to_string());
            ok(svc.drive_refresh(&ip, &DriveRefreshReq { client_id: s(&b, "client_id"), refresh_token: s(&b, "refresh_token") })?)
        }
        ("POST", "/v1/auth/google") => {
            let b = parse_json(&r.body)?;
            let intent = if s(&b, "intent") == "delete_reauth" { Intent::DeleteReauth } else { Intent::Login };
            if intent == Intent::DeleteReauth {
                let ctx = auth(svc, r)?;
                return ok(svc.delete_reauth(&ctx, &s(&b, "id_token"), &s(&b, "nonce"))?);
            }
            match svc.login(&login_req(&b))? {
                LoginOutcome::Session { token, created, trial_granted_seconds } => {
                    let ctx = svc.authenticate(&token)?;
                    ok(json!({"status": "ok", "session_token": token, "created": created,
                              "trial_granted_seconds": trial_granted_seconds, "account": svc.account_view(&ctx)?}))
                }
                LoginOutcome::TermsRequired { terms_version } => ok(json!({"status": "terms_required", "terms_version": terms_version})),
                LoginOutcome::DeviceLimit { devices } => Ok(json_resp(409, json!({"error": "device_limit", "devices": devices}))),
            }
        }
        ("POST", "/v1/auth/signout") => {
            let ctx = auth(svc, r)?;
            let b = parse_json(&r.body)?;
            svc.sign_out(&ctx, b.get("all_devices").and_then(Value::as_bool).unwrap_or(false))?;
            ok(json!({"ok": true}))
        }
        ("GET", "/v1/account") => ok(svc.account_view(&auth(svc, r)?)?),
        ("POST", "/v1/account/delete") => ok(svc.delete_account(&auth(svc, r)?)?),
        ("POST", "/v1/devices/remove") => {
            let ctx = auth(svc, r)?;
            svc.remove_device(&ctx, &s(&parse_json(&r.body)?, "device_id"))?;
            ok(json!({"ok": true}))
        }
        ("POST", "/v1/lease") => {
            let ctx = auth(svc, r)?;
            let b = parse_json_or_empty(&r.body);
            ok(svc.start_lease_client(&ctx, b.get("request_id").and_then(Value::as_str), b.get("platform").and_then(Value::as_str), b.get("app_version").and_then(Value::as_str))?)
        }
        ("GET", "/v1/app/config") => {
            let ctx = auth(svc, r)?;
            let q = |k: &str| r.query.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
            let now = svc.clock.now();
            ok(svc.with_db(|c| crate::appconfig::view(c, &svc.cfg, &ctx.device_row_id, q("platform"), q("app_version"), now)))
        }
        ("POST", "/v1/lease/heartbeat") => {
            let ctx = auth(svc, r)?;
            let b = parse_json(&r.body)?;
            ok(svc.heartbeat(&ctx, &s(&b, "lease_id"), reported_of(&b))?)
        }
        ("POST", "/v1/lease/renew") => {
            let ctx = auth(svc, r)?;
            let b = parse_json(&r.body)?;
            let req = RenewReq { request_id: b.get("request_id").and_then(Value::as_str), resume_of: b.get("resume_of_lease_id").and_then(Value::as_str) };
            ok(svc.renew_with(&ctx, &s(&b, "lease_id"), req)?)
        }
        ("POST", "/v1/lease/end") => {
            let ctx = auth(svc, r)?;
            let b = parse_json(&r.body)?;
            ok(svc.end_lease(&ctx, &s(&b, "lease_id"), reported_of(&b))?)
        }
        ("GET", "/fake-google/authorize") => {
            let to = svc.fake_authorize(&r.query)?;
            Ok(Response { status: 302, content_type: "text/plain", location: Some(to), body: String::new() })
        }
        ("POST", "/fake-google/token") => {
            let form: Vec<(String, String)> = url::form_urlencoded::parse(&r.body).into_owned().collect();
            ok(svc.fake_token(&form)?)
        }
        ("POST", "/fake-google/revoke") => ok(svc.fake_revoke()?),
        _ => Err(ApiError::new(404, "not_found", "khong co duong dan nay")),
    }
}

/// IP dung de gioi han tan suat. Mac dinh la dia chi ket noi that. Khi `trust_cf` bat VA ket noi toi tu loopback
/// (cloudflared cung may) VA header `CF-Connecting-IP` la mot IP hop le thi dung IP do. Ket noi tu dia chi khac
/// khong bao gio duoc tin header; `X-Forwarded-For` khong bao gio duoc doc (khach tu chen duoc phan dau).
pub fn client_ip(peer: Option<std::net::IpAddr>, cf_header: Option<&str>, trust_cf: bool) -> Option<std::net::IpAddr> {
    if trust_cf && peer.is_some_and(|p| p.is_loopback()) {
        if let Some(ip) = cf_header.and_then(|h| h.trim().parse::<std::net::IpAddr>().ok()) {
            return Some(ip);
        }
    }
    peer
}

/// Khoa gioi han tan suat tu IP: IPv4-mapped IPv6 ve IPv4; IPv6 gop theo /64 (mot nguoi dung thuong co ca khoi /64,
/// doi duoc 2^64 dia chi de ne gioi han neu khong gop).
pub fn rate_key_ip(ip: std::net::IpAddr) -> std::net::IpAddr {
    match ip {
        std::net::IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => std::net::IpAddr::V4(v4),
            None => std::net::IpAddr::V6(std::net::Ipv6Addr::from(u128::from(v6) & (!0u128 << 64))),
        },
        v4 => v4,
    }
}

fn read_request(stream: &TcpStream, trust_cf: bool) -> Option<Request> {
    let real_peer = stream.peer_addr().ok().map(|a| a.ip());
    let mut cf_header: Option<String> = None;
    let mut cf_count = 0usize;
    let mut rd = BufReader::new(stream.try_clone().ok()?);
    let mut line = String::new();
    rd.read_line(&mut line).ok()?;
    let mut it = line.split_whitespace();
    let method = it.next()?.to_string();
    let target = it.next()?.to_string();
    let (mut len, mut bearer) = (0usize, None);
    loop {
        let mut h = String::new();
        if rd.read_line(&mut h).ok()? == 0 || h == "\r\n" || h == "\n" {
            break;
        }
        if let Some((k, v)) = h.split_once(':') {
            let (k, v) = (k.trim().to_ascii_lowercase(), v.trim());
            if k == "content-length" {
                len = v.parse().ok()?;
            } else if k == "authorization" {
                bearer = v.strip_prefix("Bearer ").map(String::from);
            } else if k == "cf-connecting-ip" {
                cf_count += 1;
                cf_header = Some(v.to_string());
            }
        }
    }
    if len > 64 * 1024 {
        return None;
    }
    // Tieu de lap (hon 1 dong CF-Connecting-IP) la dau hieu gia mao: bo, roi ve dia chi ket noi.
    if cf_count > 1 {
        cf_header = None;
    }
    let peer = client_ip(real_peer, cf_header.as_deref(), trust_cf).map(rate_key_ip);
    let mut body = vec![0u8; len];
    rd.read_exact(&mut body).ok()?;
    let url = url::Url::parse(&format!("http://local{target}")).ok()?;
    Some(Request {
        method,
        path: url.path().to_string(),
        query: url.query_pairs().into_owned().collect(),
        bearer,
        body,
        peer,
    })
}

fn write_response(mut stream: TcpStream, r: &Response) {
    let reason = match r.status {
        200 => "OK",
        302 => "Found",
        400 => "Bad Request",
        401 => "Unauthorized",
        402 => "Payment Required",
        403 => "Forbidden",
        404 => "Not Found",
        409 => "Conflict",
        426 => "Upgrade Required",
        410 => "Gone",
        422 => "Unprocessable Entity",
        429 => "Too Many Requests",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        _ => "Error",
    };
    let loc = r.location.as_ref().map(|l| format!("Location: {l}\r\n")).unwrap_or_default();
    let head = format!(
        "HTTP/1.1 {} {reason}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\n{loc}Connection: close\r\n\r\n",
        r.status,
        r.content_type,
        r.body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(r.body.as_bytes());
}

pub struct ServerHandle {
    pub addr: SocketAddr,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl ServerHandle {
    pub fn url(&self) -> String {
        format!("http://{}", self.addr)
    }
}

impl Drop for ServerHandle {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(self.addr);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

pub fn serve(svc: Arc<Service>, bind: &str, log: Option<LogSink>) -> std::io::Result<ServerHandle> {
    let listener = TcpListener::bind(bind)?;
    let addr = listener.local_addr()?;
    let stop = Arc::new(AtomicBool::new(false));
    let stop2 = stop.clone();
    let trust_cf = svc.cfg.trust_cf_connecting_ip;
    let thread = std::thread::spawn(move || {
        for conn in listener.incoming() {
            if stop2.load(Ordering::SeqCst) {
                break;
            }
            let Ok(stream) = conn else { continue };
            let (svc, log) = (svc.clone(), log.clone());
            std::thread::spawn(move || {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let Some(req) = read_request(&stream, trust_cf) else { return };
                let resp = handle(&svc, &req);
                let line = format!("{} {} {}", req.method, req.path, resp.status);
                match &log {
                    Some(l) => l.lock().unwrap().push(line),
                    None => println!("{line}"),
                }
                write_response(stream, &resp);
            });
        }
    });
    Ok(ServerHandle { addr, stop, thread: Some(thread) })
}

/// Cong rieng cua dashboard quan tri (mac dinh 127.0.0.1:8788): router rieng, cookie rieng, khong chung xac thuc voi `serve`.
/// CHI nhan dia chi loopback. Duong cong khai (ADR-27 muc 26) di qua cloudflared cung may toi cong nay: ket noi den
/// tu loopback, IP that cua khach nam trong `CF-Connecting-IP` (chi tin khi `RLT_ADMIN_TRUST_CF_CONNECTING_IP` bat).
pub fn serve_admin(admin: Arc<crate::admin::AdminService>, bind: &str, log: Option<LogSink>) -> std::io::Result<ServerHandle> {
    let addr: SocketAddr = bind.parse().map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidInput, "dia chi nghe cua dashboard khong hop le"))?;
    if !addr.ip().is_loopback() {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "dashboard chi duoc nghe tren loopback"));
    }
    let listener = TcpListener::bind(addr)?;
    let (addr, stop, thread) = crate::admin::server::spawn(admin, listener, log)?;
    Ok(ServerHandle { addr, stop, thread: Some(thread) })
}

#[cfg(test)]
mod client_ip_tests {
    use super::client_ip;
    use std::net::IpAddr;
    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    #[test]
    fn header_is_ignored_when_trust_is_off() {
        assert_eq!(client_ip(Some(ip("127.0.0.1")), Some("203.0.113.9"), false), Some(ip("127.0.0.1")));
    }

    #[test]
    fn header_is_used_only_from_loopback_when_trusted() {
        assert_eq!(client_ip(Some(ip("127.0.0.1")), Some(" 203.0.113.9 "), true), Some(ip("203.0.113.9")));
        assert_eq!(client_ip(Some(ip("::1")), Some("2001:db8::1"), true), Some(ip("2001:db8::1")));
        // Ket noi tu ngoai (khong phai loopback) gui header gia: bi bo qua.
        assert_eq!(client_ip(Some(ip("198.51.100.7")), Some("203.0.113.9"), true), Some(ip("198.51.100.7")));
    }

    #[test]
    fn bad_or_missing_header_falls_back_to_peer() {
        for h in [None, Some(""), Some("khong-phai-ip"), Some("1.2.3.4, 5.6.7.8"), Some("1.2.3.4:80")] {
            assert_eq!(client_ip(Some(ip("127.0.0.1")), h, true), Some(ip("127.0.0.1")), "{h:?}");
        }
        assert_eq!(client_ip(None, Some("203.0.113.9"), true), None);
    }

    #[test]
    fn rate_key_groups_ipv6_by_64_and_unmaps_v4() {
        use super::rate_key_ip;
        assert_eq!(rate_key_ip(ip("2001:db8:1:2:aaaa:bbbb:cccc:dddd")), ip("2001:db8:1:2::"));
        assert_eq!(rate_key_ip(ip("2001:db8:1:2:1::9")), ip("2001:db8:1:2::"));
        assert_ne!(rate_key_ip(ip("2001:db8:1:3::1")), ip("2001:db8:1:2::"));
        assert_eq!(rate_key_ip(ip("::ffff:203.0.113.9")), ip("203.0.113.9"));
        assert_eq!(rate_key_ip(ip("203.0.113.9")), ip("203.0.113.9"));
    }
}
