//! Google Drive: doi `code` lay token va lam moi access token O MAY CHU (`POST /v1/drive/exchange`, `POST /v1/drive/refresh`).
//!
//! Vi sao o day: client OAuth Drive (loai Desktop) van doi `client_secret` o diem token. Bi mat do CHI ton tai o may chu
//! (`RLT_DRIVE_OAUTH_CLIENT_SECRET` hoac `RLT_DRIVE_OAUTH_CLIENT_SECRET_FILE`, file ngoai repo, chmod 600), app khong giu.
//!
//! Khac dang nhap Google: nguoi dung BYOK khong co tai khoan Sayboth van dung Drive, nen hai duong nay KHONG bat dang nhap.
//! Vi vay chung tu bao ve de khong thanh "proxy mo" toi client Drive cua chu:
//! - gioi han tan suat theo IP va toan cuc (rieng tung duong, cua so 60 giay);
//! - `redirect_uri` chi la `http://127.0.0.1:<cong>/callback`, `code_verifier` PKCE (RFC 7636) bat buoc;
//! - chi nhan dung `client_id` Drive da cau hinh (khong bao gio client dang nhap), va chi tra ve token khi pham vi
//!   duoc cap dung bang `drive.file` (khong the dung client cua chu de lay token pham vi rong);
//! - KHONG luu refresh/access token (khong bang, khong bo nho dem): chi di xuyen qua, tra cho app;
//! - khong ghi nhat ky than yeu cau; thong bao loi tu Google di qua `redact` (bi mat, code, refresh token).

use crate::config::Secret;
use crate::google_exchange::{loopback_redirect_ok, verifier_ok, MAX_CODE_LEN};
use crate::limits::LimitErr;
use crate::service::{ApiError, ApiResult, Service};
use serde_json::{json, Value};
use std::sync::Mutex;

/// Pham vi DUY NHAT duoc phep (khop `rlt-features` `drive_google::SCOPE`).
pub const DRIVE_SCOPE: &str = "https://www.googleapis.com/auth/drive.file";
const MAX_REFRESH_LEN: usize = 2048;

#[derive(Debug, Clone)]
pub struct DriveExchangeReq {
    pub client_id: String,
    pub code: String,
    pub code_verifier: String,
    pub redirect_uri: String,
}

#[derive(Debug, Clone)]
pub struct DriveRefreshReq {
    pub client_id: String,
    pub refresh_token: String,
}

fn not_configured() -> ApiError {
    ApiError::new(503, "drive_not_configured", "Google Drive chua duoc cau hinh o may chu")
}

fn rate_limit(limiter: &Mutex<crate::limits::NonceLimiter>, ip: &str, now: i64, per_ip: i64, global: i64) -> ApiResult<()> {
    match limiter.lock().unwrap().check(ip, now, per_ip, global) {
        Ok(()) => Ok(()),
        Err(LimitErr::PerIp) => Err(ApiError::new(429, "rate_limited", "qua nhieu yeu cau tu dia chi nay").with(json!({"retry_after": 60}))),
        Err(LimitErr::Global) => Err(ApiError::new(429, "rate_limited", "he thong dang qua tai").with(json!({"retry_after": 30}))),
    }
}

/// Mot token/code hop le chi gom ky tu in duoc, khong rong, khong qua dai.
fn opaque_ok(v: &str, max: usize) -> bool {
    !v.is_empty() && v.len() <= max && v.chars().all(|c| !c.is_control() && !c.is_whitespace())
}

/// Tap pham vi Google tra ve chi gom dung `drive.file`.
fn scope_is_exactly_drive_file(v: &Value) -> bool {
    v["scope"].as_str().is_some_and(|s| {
        let mut it = s.split_whitespace();
        it.next() == Some(DRIVE_SCOPE) && it.next().is_none()
    })
}

/// Chi giu cac truong app can; bat cu truong la nao khac (id_token...) deu bi bo.
fn pick(v: &Value, keys: &[&str]) -> Value {
    let mut out = serde_json::Map::new();
    for k in keys {
        if !v[*k].is_null() {
            out.insert((*k).to_string(), v[*k].clone());
        }
    }
    Value::Object(out)
}

impl Service {
    fn drive_secret(&self, client_id: &str) -> ApiResult<&Secret> {
        if !self.cfg.drive_ready() {
            return Err(not_configured());
        }
        if client_id != self.cfg.drive_client_id {
            return Err(ApiError::new(400, "client_not_allowed", "client_id khong duoc phep"));
        }
        Ok(self.cfg.drive_client_secret.as_ref().expect("drive_ready da kiem"))
    }

    /// Doi `code` (PKCE, loopback) lay token Drive. Tra `access_token`, `refresh_token`, `expires_in`, `token_type`, `scope`.
    pub fn drive_exchange(&self, ip: &str, req: &DriveExchangeReq) -> ApiResult<Value> {
        // 1. Thieu cau hinh: tu choi truoc moi viec khac (khong ton luot, khong goi Google).
        if !self.cfg.drive_ready() {
            return Err(not_configured());
        }
        // 2. Gioi han tan suat theo IP va toan cuc.
        let c = &self.cfg;
        rate_limit(&self.drive_exchange_limiter, ip, self.clock.now(), c.drive_exchange_per_ip_per_min, c.drive_exchange_global_per_min)?;
        // 3. Dau vao: dung hinh dang cua luong loopback + PKCE, dung client Drive da cau hinh.
        let secret = self.drive_secret(&req.client_id)?;
        if !opaque_ok(&req.code, MAX_CODE_LEN) {
            return Err(ApiError::new(400, "invalid_request", "ma khong hop le"));
        }
        if !verifier_ok(&req.code_verifier) {
            return Err(ApiError::new(400, "invalid_request", "code_verifier khong hop le"));
        }
        if !loopback_redirect_ok(&req.redirect_uri) {
            return Err(ApiError::new(400, "invalid_request", "redirect_uri phai la http://127.0.0.1:<cong>/callback"));
        }
        // 4. Doi code o Google. Token tra ve KHONG duoc luu.
        let v = self.google_token_form(
            secret,
            &[
                ("grant_type", "authorization_code"),
                ("code", &req.code),
                ("client_id", &c.drive_client_id),
                ("redirect_uri", &req.redirect_uri),
                ("code_verifier", &req.code_verifier),
            ],
            &[&req.code, &req.code_verifier],
        )?;
        if v["access_token"].as_str().is_none_or(str::is_empty) {
            return Err(ApiError::new(502, "idp_error", "Google khong tra access_token"));
        }
        if !scope_is_exactly_drive_file(&v) {
            return Err(ApiError::new(403, "scope_not_allowed", "pham vi duoc cap khong phai drive.file"));
        }
        Ok(pick(&v, &["access_token", "refresh_token", "expires_in", "token_type", "scope"]))
    }

    /// Lam moi access token tu refresh token cua nguoi dung. Tra `access_token`, `expires_in`, `token_type`, `scope`
    /// (va `refresh_token` neu Google xoay token).
    pub fn drive_refresh(&self, ip: &str, req: &DriveRefreshReq) -> ApiResult<Value> {
        if !self.cfg.drive_ready() {
            return Err(not_configured());
        }
        let c = &self.cfg;
        rate_limit(&self.drive_refresh_limiter, ip, self.clock.now(), c.drive_refresh_per_ip_per_min, c.drive_refresh_global_per_min)?;
        let secret = self.drive_secret(&req.client_id)?;
        if !opaque_ok(&req.refresh_token, MAX_REFRESH_LEN) {
            return Err(ApiError::new(400, "invalid_request", "refresh_token khong hop le"));
        }
        let v = self.google_token_form(
            secret,
            &[("grant_type", "refresh_token"), ("refresh_token", &req.refresh_token), ("client_id", &c.drive_client_id)],
            &[&req.refresh_token],
        )?;
        if v["access_token"].as_str().is_none_or(str::is_empty) {
            return Err(ApiError::new(502, "idp_error", "Google khong tra access_token"));
        }
        // Lam moi: Google tra `scope`; co thi phai dung drive.file, vang mat thi chap nhan (khong lam hong nguoi dung cu).
        if !v["scope"].is_null() && !scope_is_exactly_drive_file(&v) {
            return Err(ApiError::new(403, "scope_not_allowed", "pham vi duoc cap khong phai drive.file"));
        }
        Ok(pick(&v, &["access_token", "refresh_token", "expires_in", "token_type", "scope"]))
    }
}
