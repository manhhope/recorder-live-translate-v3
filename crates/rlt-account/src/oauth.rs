//! PKCE S256 va may chu loopback `127.0.0.1` cho luong dang nhap Google (AC-B18.3).
//!
//! - Chi bind `127.0.0.1`, cong ngau nhien; nhan DUNG MOT lan goi lai co `state` dung roi dong ngay.
//! - `state` sai bi tu choi (400) va KHONG ket thuc luong; het han sau `timeout`; huy trong <= 1 giay.
//! - Trang tra ve la tinh: khong chua code, token hay email.

use crate::AccountError;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub(crate) fn b64url(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity(bytes.len() * 4 / 3 + 2);
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        out.push(T[(n >> 18 & 63) as usize] as char);
        out.push(T[(n >> 12 & 63) as usize] as char);
        if c.len() > 1 {
            out.push(T[(n >> 6 & 63) as usize] as char);
        }
        if c.len() > 2 {
            out.push(T[(n & 63) as usize] as char);
        }
    }
    out
}

/// `n` byte ngau nhien, ma hoa base64url (khong dem).
pub(crate) fn random_token(n: usize) -> Result<String, AccountError> {
    let mut b = vec![0u8; n];
    getrandom::fill(&mut b).map_err(|_| AccountError::Config)?;
    Ok(b64url(&b))
}

/// `code_challenge` = BASE64URL(SHA256(verifier)) (RFC 7636, S256).
pub fn pkce_challenge(verifier: &str) -> String {
    b64url(&Sha256::digest(verifier.as_bytes()))
}

pub(crate) fn form(pairs: &[(&str, &str)]) -> String {
    let mut s = url::form_urlencoded::Serializer::new(String::new());
    for (k, v) in pairs {
        s.append_pair(k, v);
    }
    s.finish()
}

fn respond(stream: &mut TcpStream, status: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.flush();
}

enum Hit {
    /// Goi lai hop le: `code`.
    Code(String),
    /// Nguoi dung tu choi o Google.
    Denied,
    /// Yeu cau khac (favicon, state sai...): bo qua, tiep tuc cho.
    Ignore,
}

fn handle(mut stream: TcpStream, state: &str) -> Hit {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_millis(600)));
    let mut buf = Vec::new();
    let mut chunk = [0u8; 1024];
    while !buf.windows(4).any(|w| w == b"\r\n\r\n") && buf.len() < 8192 {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
        }
    }
    let text = String::from_utf8_lossy(&buf);
    let target = text
        .lines()
        .next()
        .and_then(|l| l.strip_prefix("GET "))
        .and_then(|l| l.split(' ').next())
        .unwrap_or("");
    let Ok(u) = url::Url::parse(&format!("http://127.0.0.1{target}")) else {
        respond(&mut stream, "400 Bad Request", "");
        return Hit::Ignore;
    };
    if u.path() != "/callback" {
        respond(&mut stream, "404 Not Found", "");
        return Hit::Ignore;
    }
    let get = |k: &str| u.query_pairs().find(|(n, _)| n == k).map(|(_, v)| v.into_owned());
    if get("state").as_deref() != Some(state) {
        respond(&mut stream, "400 Bad Request", PAGE_FAIL);
        return Hit::Ignore;
    }
    if get("error").is_some() {
        respond(&mut stream, "200 OK", PAGE_FAIL);
        return Hit::Denied;
    }
    match get("code") {
        Some(c) if !c.is_empty() => {
            respond(&mut stream, "200 OK", PAGE_OK);
            Hit::Code(c)
        }
        _ => {
            respond(&mut stream, "400 Bad Request", PAGE_FAIL);
            Hit::Denied
        }
    }
}

/// Cho trinh duyet goi lai; tra `code`. Dung som voi `Cancelled` khi `cancel` bat, `Timeout` khi qua han.
pub(crate) fn wait_for_code(
    listener: &TcpListener,
    state: &str,
    timeout: Duration,
    cancel: &AtomicBool,
) -> Result<String, AccountError> {
    listener.set_nonblocking(true).map_err(|_| AccountError::Config)?;
    let deadline = Instant::now() + timeout;
    loop {
        if cancel.load(Ordering::SeqCst) {
            return Err(AccountError::Cancelled);
        }
        match listener.accept() {
            Ok((stream, _)) => match handle(stream, state) {
                Hit::Code(c) => return Ok(c),
                Hit::Denied => return Err(AccountError::Denied),
                Hit::Ignore => {}
            },
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if Instant::now() >= deadline {
                    return Err(AccountError::Timeout);
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(_) => return Err(AccountError::Config),
        }
    }
}

pub const PAGE_OK: &str = "<!doctype html><meta charset=utf-8><title>Recorder Live Translate</title><body style=\"font-family:sans-serif\"><p>You are signed in. You can close this tab and return to Recorder Live Translate.</p><p>A sess\u{e3}o foi iniciada. Pode fechar este separador e voltar ao Recorder Live Translate.</p></body>";
pub const PAGE_FAIL: &str = "<!doctype html><meta charset=utf-8><title>Recorder Live Translate</title><body style=\"font-family:sans-serif\"><p>Sign-in was cancelled. No account was created.</p><p>O in\u{ed}cio de sess\u{e3}o foi cancelado. N\u{e3}o foi criada nenhuma conta.</p></body>";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_matches_rfc7636_appendix_b() {
        assert_eq!(
            pkce_challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn random_token_is_urlsafe_and_unique() {
        let a = random_token(24).unwrap();
        let b = random_token(24).unwrap();
        assert_ne!(a, b);
        assert_eq!(a.len(), 32);
        assert!(a.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_'));
    }

    #[test]
    fn landing_pages_carry_no_secret_slot() {
        for p in [PAGE_OK, PAGE_FAIL] {
            assert!(!p.contains("code") && !p.contains("token") && !p.contains('@'));
        }
    }
}
