//! Xac minh ID token Google o may chu (AC-B18.4, AC-B18.5), roi bo token (AC-B18.7).
//!
//! Chi phan "chu ky" phu thuoc nha cung cap:
//! - nha cung cap gia (debug): HS256 voi bi mat kiem thu;
//! - Google that: can RS256 theo JWKS cua Google. Phan nay CHUA noi (can client Desktop that, V-6):
//!   tra loi `idp_unavailable`, KHONG bao gio chap nhan token chua kiem chu ky.

use crate::config::{Config, GOOGLE_ISSUERS};
use crate::service::ApiError;
use crate::util::{b64url, b64url_decode, ct_eq, hmac_sha256};
use serde_json::{json, Value};

#[derive(Debug, Clone)]
pub struct IdClaims {
    pub sub: String,
    pub email: String,
    pub nonce: String,
}

fn bad(msg: &str) -> ApiError {
    ApiError::new(401, "invalid_token", msg)
}

/// Tao JWT HS256 cua nha cung cap gia. Chi dung trong kiem thu / dev.
pub fn mint_fake(claims: &Value, secret: &[u8]) -> String {
    let h = b64url(br#"{"alg":"HS256","typ":"JWT"}"#);
    let p = b64url(claims.to_string().as_bytes());
    let sig = b64url(&hmac_sha256(secret, format!("{h}.{p}").as_bytes()));
    format!("{h}.{p}.{sig}")
}

pub fn fake_claims(cfg: &Config, sub: &str, email: &str, verified: bool, nonce: &str, now: i64) -> Value {
    json!({
        "iss": GOOGLE_ISSUERS[0], "aud": cfg.google_client_id, "sub": sub, "email": email,
        "email_verified": verified, "nonce": nonce, "iat": now, "exp": now + 3600,
    })
}

pub fn verify(token: &str, cfg: &Config, now: i64, expected_nonce: &str) -> Result<IdClaims, ApiError> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return Err(bad("dinh dang token sai"));
    }
    let header: Value = serde_json::from_slice(&b64url_decode(parts[0]).ok_or_else(|| bad("header"))?)
        .map_err(|_| bad("header"))?;
    let alg = header.get("alg").and_then(Value::as_str).unwrap_or("");
    if cfg.fake_idp_active() {
        if alg != "HS256" {
            return Err(bad("thuat toan khong duoc chap nhan"));
        }
        let want = hmac_sha256(&cfg.fake_secret, format!("{}.{}", parts[0], parts[1]).as_bytes());
        let got = b64url_decode(parts[2]).ok_or_else(|| bad("chu ky"))?;
        if !ct_eq(&want, &got) {
            return Err(bad("chu ky sai"));
        }
    } else {
        return Err(ApiError::new(
            503,
            "idp_unavailable",
            "xac minh chu ky Google chua duoc noi (can client Desktop that, V-6)",
        ));
    }
    let claims: Value = serde_json::from_slice(&b64url_decode(parts[1]).ok_or_else(|| bad("payload"))?)
        .map_err(|_| bad("payload"))?;
    let s = |k: &str| claims.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    if !GOOGLE_ISSUERS.contains(&s("iss").as_str()) {
        return Err(bad("iss sai"));
    }
    let aud_ok = match claims.get("aud") {
        Some(Value::String(a)) => *a == cfg.google_client_id,
        Some(Value::Array(a)) => a.iter().any(|x| x.as_str() == Some(cfg.google_client_id.as_str())),
        _ => false,
    };
    if cfg.google_client_id.is_empty() || !aud_ok {
        return Err(bad("aud sai"));
    }
    match claims.get("exp").and_then(Value::as_i64) {
        Some(e) if e > now => {}
        _ => return Err(bad("token het han")),
    }
    let nonce = s("nonce");
    if nonce.is_empty() || nonce != expected_nonce {
        return Err(bad("nonce khong khop"));
    }
    let sub = s("sub");
    if sub.is_empty() || sub.len() > 255 || !sub.is_ascii() {
        return Err(bad("thieu hoac sai sub"));
    }
    let email = s("email");
    let verified = match claims.get("email_verified") {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(v)) => v == "true",
        _ => false,
    };
    if email.is_empty() || !verified {
        return Err(ApiError::new(403, "email_unverified", "email chua duoc xac minh"));
    }
    Ok(IdClaims { sub, email, nonce })
}
