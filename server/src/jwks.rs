//! Bo khoa cong khai (JWKS) cua Google de kiem chu ky RS256 cua ID token.
//!
//! - Bo nho dem theo `Cache-Control: max-age` cua Google (kep 60 giay .. 24 gio, mac dinh 1 gio).
//! - Xoay khoa: gap `kid` la thi tai lai DUNG MOT lan (toi da 1 lan moi 60 giay de ke gui `kid` gia
//!   khong the lam may chu goi Google lien tuc); sau khi tai, khoa cu khong con trong bo se bi bo.
//! - Khong tai duoc thi KHONG dung khoa het han: tra `Unavailable` (503), khong bao gio chap nhan token.
//!
//! Nguon khoa la `JwksSource` de kiem thu thay bang nguon gia, khong cham mang.

use crate::config::GOOGLE_JWKS_URL;
use crate::util::b64url_decode;
use serde_json::Value;
use std::sync::Mutex;
use std::time::Duration;

const DEFAULT_MAX_AGE: i64 = 3600;
const MIN_MAX_AGE: i64 = 60;
const MAX_MAX_AGE: i64 = 86_400;
/// Khoang cach toi thieu giua hai lan tai de tim `kid` la.
const MIN_REFETCH: i64 = 60;
/// Sau mot lan tai loi, khong thu lai ngay.
const FAIL_COOLDOWN: i64 = 5;
const MAX_BODY: usize = 64 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Jwk {
    pub kid: String,
    /// Modulus RSA, big-endian, khong co so 0 dau.
    pub n: Vec<u8>,
    pub e: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct KeySet {
    pub keys: Vec<Jwk>,
    /// Giay, tu `Cache-Control`; `None` thi dung mac dinh.
    pub max_age: Option<i64>,
}

pub trait JwksSource: Send + Sync {
    fn fetch(&self) -> Result<KeySet, String>;
}

#[derive(Debug, PartialEq, Eq)]
pub enum KeyError {
    /// `kid` khong co trong bo khoa hien hanh cua Google.
    UnknownKid,
    /// Khong lay duoc bo khoa (mang, Google loi, noi dung sai).
    Unavailable,
}

/// Phan tich thuan JSON `{"keys":[...]}` cua Google. Bo qua khoa khong phai RSA/RS256/sig.
pub fn parse_jwks(body: &str) -> Result<Vec<Jwk>, String> {
    let v: Value = serde_json::from_str(body).map_err(|_| "JWKS khong phai JSON".to_string())?;
    let arr = v.get("keys").and_then(Value::as_array).ok_or("JWKS thieu keys")?;
    let mut out = Vec::new();
    for k in arr {
        let s = |f: &str| k.get(f).and_then(Value::as_str);
        if s("kty") != Some("RSA") || s("alg").is_some_and(|a| a != "RS256") || s("use").is_some_and(|u| u != "sig") {
            continue;
        }
        let (Some(kid), Some(n), Some(e)) = (s("kid"), s("n"), s("e")) else { continue };
        let (Some(mut n), Some(e)) = (b64url_decode(n), b64url_decode(e)) else { continue };
        while n.first() == Some(&0) {
            n.remove(0);
        }
        if kid.is_empty() || n.len() < 256 || e.is_empty() {
            continue; // RSA duoi 2048 bit khong duoc chap nhan
        }
        out.push(Jwk { kid: kid.into(), n, e });
    }
    if out.is_empty() {
        return Err("JWKS khong co khoa RS256 hop le".into());
    }
    Ok(out)
}

/// `max-age=N` trong `Cache-Control`.
pub fn parse_max_age(cache_control: &str) -> Option<i64> {
    cache_control
        .split(',')
        .map(str::trim)
        .find_map(|d| d.strip_prefix("max-age="))
        .and_then(|v| v.trim().parse::<i64>().ok())
}

/// Tai JWKS that cua Google qua HTTPS.
pub struct HttpJwks {
    url: String,
}

impl HttpJwks {
    pub fn google() -> Self {
        HttpJwks { url: GOOGLE_JWKS_URL.into() }
    }

    /// Nguon khoa khac (vd `https://<nhom>.cloudflareaccess.com/cdn-cgi/access/certs`); van chi HTTPS.
    pub fn with_url(url: &str) -> Self {
        HttpJwks { url: url.into() }
    }
}

impl JwksSource for HttpJwks {
    fn fetch(&self) -> Result<KeySet, String> {
        let client = reqwest::blocking::Client::builder()
            .connect_timeout(Duration::from_secs(4))
            .timeout(Duration::from_secs(8))
            .redirect(reqwest::redirect::Policy::none())
            .https_only(true)
            .build()
            .map_err(|_| "khong tao duoc HTTP client".to_string())?;
        let resp = client.get(&self.url).send().map_err(|_| "khong toi duoc Google".to_string())?;
        if resp.status().as_u16() != 200 {
            return Err(format!("Google tra {}", resp.status().as_u16()));
        }
        let max_age = resp
            .headers()
            .get("cache-control")
            .and_then(|h| h.to_str().ok())
            .and_then(parse_max_age);
        let bytes = resp.bytes().map_err(|_| "doc JWKS that bai".to_string())?;
        if bytes.len() > MAX_BODY {
            return Err("JWKS qua lon".into());
        }
        let body = std::str::from_utf8(&bytes).map_err(|_| "JWKS khong phai UTF-8".to_string())?;
        Ok(KeySet { keys: parse_jwks(body)?, max_age })
    }
}

#[derive(Default)]
struct State {
    keys: Vec<Jwk>,
    /// Het han luc nay (giay Unix cua dong ho dich vu). 0 = chua tai.
    expires_at: i64,
    last_fetch: i64,
    last_fail: i64,
}

pub struct JwksCache {
    source: Box<dyn JwksSource>,
    st: Mutex<State>,
}

impl JwksCache {
    pub fn new(source: Box<dyn JwksSource>) -> Self {
        JwksCache { source, st: Mutex::new(State::default()) }
    }

    /// Nguon that: JWKS cua Google.
    pub fn google() -> Self {
        Self::new(Box::new(HttpJwks::google()))
    }

    fn refresh(&self, st: &mut State, now: i64) -> Result<(), KeyError> {
        if st.last_fail != 0 && now - st.last_fail < FAIL_COOLDOWN {
            return Err(KeyError::Unavailable);
        }
        match self.source.fetch() {
            Ok(set) => {
                st.keys = set.keys;
                st.expires_at = now + set.max_age.unwrap_or(DEFAULT_MAX_AGE).clamp(MIN_MAX_AGE, MAX_MAX_AGE);
                st.last_fetch = now;
                st.last_fail = 0;
                Ok(())
            }
            Err(_) => {
                st.last_fail = now;
                Err(KeyError::Unavailable)
            }
        }
    }

    /// Tim khoa theo `kid`; tai/lam moi khi bo nho het han hoac gap `kid` la (xoay khoa).
    pub fn key(&self, kid: &str, now: i64) -> Result<Jwk, KeyError> {
        let mut st = self.st.lock().unwrap();
        let fresh = st.expires_at > now;
        if !fresh {
            self.refresh(&mut st, now)?;
        }
        if let Some(k) = st.keys.iter().find(|k| k.kid == kid) {
            return Ok(k.clone());
        }
        // `kid` la: co the Google vua xoay khoa. Tai lai mot lan neu lan tai truoc du cu.
        if now - st.last_fetch >= MIN_REFETCH {
            self.refresh(&mut st, now)?;
            if let Some(k) = st.keys.iter().find(|k| k.kid == kid) {
                return Ok(k.clone());
            }
        }
        Err(KeyError::UnknownKid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_age_parsed() {
        assert_eq!(parse_max_age("public, max-age=21000, must-revalidate, no-transform"), Some(21000));
        assert_eq!(parse_max_age("no-store"), None);
    }

    #[test]
    fn parse_skips_non_rsa_and_short_keys() {
        let n = crate::util::b64url(&[0xAB; 256]);
        let short = crate::util::b64url(&[0xAB; 128]);
        let body = format!(
            r#"{{"keys":[
              {{"kty":"RSA","alg":"RS256","use":"sig","kid":"ok","n":"{n}","e":"AQAB"}},
              {{"kty":"RSA","alg":"RS256","use":"sig","kid":"short","n":"{short}","e":"AQAB"}},
              {{"kty":"EC","kid":"ec","n":"{n}","e":"AQAB"}},
              {{"kty":"RSA","alg":"RS512","kid":"other","n":"{n}","e":"AQAB"}}
            ]}}"#
        );
        let keys = parse_jwks(&body).unwrap();
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0].kid, "ok");
        assert!(parse_jwks(r#"{"keys":[]}"#).is_err());
        assert!(parse_jwks("khong phai json").is_err());
    }
}
