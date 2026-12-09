//! Xac minh ID token Google o may chu (AC-B18.4, AC-B18.5), roi bo token (AC-B18.7).
//!
//! Chi phan "chu ky" phu thuoc nha cung cap:
//! - nha cung cap gia (chi ban debug, chi khi bat co): HS256 voi bi mat kiem thu;
//! - Google that: RS256 theo JWKS cua Google (`crate::jwks`). Thuat toan phai DUNG la `RS256`:
//!   `none`, `HS256` hay bat ky gia tri nao khac deu bi tu choi (chong tan cong doi thuat toan).
//!   Chu ky duoc kiem TRUOC khi tin bat ky claim nao.

use crate::config::{Config, GOOGLE_ISSUERS};
use crate::jwks::{JwksCache, KeyError};
use crate::service::ApiError;
use crate::util::{b64url, b64url_decode, ct_eq, hmac_sha256};
use ring::signature::{RsaPublicKeyComponents, RSA_PKCS1_2048_8192_SHA256};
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

/// ID token that cua Google dai khoang 1 KB; chan dau vao qua lon truoc khi giai ma.
const MAX_TOKEN_LEN: usize = 8192;

pub fn verify(token: &str, cfg: &Config, now: i64, expected_nonce: &str, jwks: &JwksCache) -> Result<IdClaims, ApiError> {
    verify_aud(token, cfg, now, expected_nonce, jwks, &cfg.google_client_id)
}

/// Nhu `verify` nhung `aud` phai bang `expected_aud` (dashboard dung client Web rieng, app dung client Desktop).
/// Khong bao gio nho `aud` thanh danh sach chung: moi noi goi chi chap nhan DUNG client cua minh.
pub fn verify_aud(token: &str, cfg: &Config, now: i64, expected_nonce: &str, jwks: &JwksCache, expected_aud: &str) -> Result<IdClaims, ApiError> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 || token.len() > MAX_TOKEN_LEN {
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
        if alg != "RS256" {
            return Err(bad("thuat toan khong duoc chap nhan"));
        }
        let kid = header.get("kid").and_then(Value::as_str).filter(|k| !k.is_empty()).ok_or_else(|| bad("thieu kid"))?;
        let key = jwks.key(kid, now).map_err(|e| match e {
            KeyError::UnknownKid => bad("kid khong co trong bo khoa Google"),
            KeyError::Unavailable => ApiError::new(503, "idp_unavailable", "khong lay duoc bo khoa Google"),
        })?;
        let sig = b64url_decode(parts[2]).ok_or_else(|| bad("chu ky"))?;
        let signed = format!("{}.{}", parts[0], parts[1]);
        RsaPublicKeyComponents { n: key.n.as_slice(), e: key.e.as_slice() }
            .verify(&RSA_PKCS1_2048_8192_SHA256, signed.as_bytes(), &sig)
            .map_err(|_| bad("chu ky sai"))?;
    }
    let claims: Value = serde_json::from_slice(&b64url_decode(parts[1]).ok_or_else(|| bad("payload"))?)
        .map_err(|_| bad("payload"))?;
    let s = |k: &str| claims.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    if !GOOGLE_ISSUERS.contains(&s("iss").as_str()) {
        return Err(bad("iss sai"));
    }
    let aud_ok = match claims.get("aud") {
        Some(Value::String(a)) => a == expected_aud,
        Some(Value::Array(a)) => a.iter().any(|x| x.as_str() == Some(expected_aud)),
        _ => false,
    };
    if expected_aud.is_empty() || !aud_ok {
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
