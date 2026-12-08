//! C6: kiem `Cf-Access-Jwt-Assertion` do Cloudflare Access gan vao yeu cau (lop xac thuc thu hai, truoc dang nhap Google).
//! Chi kiem chu ky RS256 bang khoa cong khai cua nhom Zero Trust, `iss`, `aud` (AUD tag cua ung dung Access), han dung va
//! lay email. Khong tin email neu chu ky sai. Loi tra ve LUON la mot thong bao chung (khong lo kiem tra nao hong).
//! Khong lay duoc bo khoa thi 503 (khong bao gio cho qua).

use super::CfAccess;
use crate::jwks::{JwksCache, KeyError};
use crate::service::{ApiError, ApiResult};
use crate::util::b64url_decode;
use ring::signature::{RsaPublicKeyComponents, RSA_PKCS1_2048_8192_SHA256};
use serde_json::Value;

const MAX_TOKEN_LEN: usize = 8192;

fn denied() -> ApiError {
    ApiError::new(403, "access_denied", "thieu hoac sai chung nhan Cloudflare Access")
}

/// Tra email (da xac minh chu ky) trong token. `None` hoac sai bat ky diem nao: 403.
pub fn verify(token: Option<&str>, cf: &CfAccess, now: i64, jwks: &JwksCache) -> ApiResult<String> {
    let token = token.filter(|t| !t.is_empty() && t.len() <= MAX_TOKEN_LEN).ok_or_else(denied)?;
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return Err(denied());
    }
    let header: Value = serde_json::from_slice(&b64url_decode(parts[0]).ok_or_else(denied)?).map_err(|_| denied())?;
    if header.get("alg").and_then(Value::as_str) != Some("RS256") {
        return Err(denied());
    }
    let kid = header.get("kid").and_then(Value::as_str).filter(|k| !k.is_empty()).ok_or_else(denied)?;
    let key = jwks.key(kid, now).map_err(|e| match e {
        KeyError::UnknownKid => denied(),
        KeyError::Unavailable => ApiError::new(503, "admin_unavailable", "khong lay duoc bo khoa Cloudflare Access"),
    })?;
    let sig = b64url_decode(parts[2]).ok_or_else(denied)?;
    RsaPublicKeyComponents { n: key.n.as_slice(), e: key.e.as_slice() }.verify(&RSA_PKCS1_2048_8192_SHA256, format!("{}.{}", parts[0], parts[1]).as_bytes(), &sig).map_err(|_| denied())?;
    let claims: Value = serde_json::from_slice(&b64url_decode(parts[1]).ok_or_else(denied)?).map_err(|_| denied())?;
    if claims.get("iss").and_then(Value::as_str) != Some(cf.issuer().as_str()) {
        return Err(denied());
    }
    let aud_ok = match claims.get("aud") {
        Some(Value::String(a)) => *a == cf.aud,
        Some(Value::Array(a)) => a.iter().any(|x| x.as_str() == Some(cf.aud.as_str())),
        _ => false,
    };
    if cf.aud.is_empty() || !aud_ok {
        return Err(denied());
    }
    match claims.get("exp").and_then(Value::as_i64) {
        Some(e) if e > now => {}
        _ => return Err(denied()),
    }
    if claims.get("nbf").and_then(Value::as_i64).is_some_and(|n| n > now + 60) {
        return Err(denied());
    }
    let email = claims.get("email").and_then(Value::as_str).filter(|e| !e.is_empty() && e.len() <= 254).ok_or_else(denied)?;
    Ok(email.to_string())
}
