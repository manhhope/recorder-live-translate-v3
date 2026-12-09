//! Doi authorization `code` lay ID token Google O MAY CHU (POST /v1/auth/google/exchange).
//!
//! Vi sao o day: Google doi `client_secret` voi client ID Desktop. Bi mat do CHI ton tai o may chu
//! (`RLT_GOOGLE_CLIENT_SECRET` hoac `RLT_GOOGLE_CLIENT_SECRET_FILE`); app khong giu va khong goi Google de doi code.
//!
//! Quy tac bi mat:
//! - khong in, khong ghi nhat ky (nhat ky truy cap chi co "METHOD DUONG-DAN TRANG-THAI");
//! - moi thong bao loi co noi dung tu Google di qua `redact` (xoa moi lan bi mat xuat hien, ca dang ma hoa URL);
//! - thieu bi mat: tu choi ngay, KHONG goi Google va khong cap nonce (`Config::google_login_ready`).
//!
//! Sau khi nhan ID token, may chu xac minh DAY DU (RS256, iss, aud, exp, nonce, email_verified) roi moi tra ve.
//! ID token do app gui lai `/v1/auth/google` nhu truoc (dieu khoan, gioi han thiet bi, xoa tai khoan).

use crate::config::Secret;
use crate::idtoken;
use crate::limits::AttemptErr;
use crate::service::{ApiError, ApiResult, Service};
use rusqlite::{params, OptionalExtension};
use serde_json::{json, Value};
use std::time::Duration;

/// So lan doi code toi da cho mot nonce (chong dung may chu lam cong goi Google vo han).
const MAX_ATTEMPTS_PER_NONCE: u8 = 3;
pub(crate) const MAX_CODE_LEN: usize = 2048;
const MAX_UPSTREAM_BODY: usize = 64 * 1024;

#[derive(Debug, Clone)]
pub struct ExchangeReq {
    pub code: String,
    pub code_verifier: String,
    pub redirect_uri: String,
    pub nonce: String,
}

/// Xoa moi lan `secret` xuat hien trong `text` (nguyen van, dang percent-encode, dang JSON-escape).
pub fn redact(text: &str, secret: &str) -> String {
    if secret.is_empty() {
        return text.to_string();
    }
    let enc: String = url::form_urlencoded::byte_serialize(secret.as_bytes()).collect();
    let json_esc = Value::String(secret.to_string()).to_string();
    let json_esc = json_esc.trim_matches('"').to_string();
    let mut out = text.to_string();
    for needle in [secret, enc.as_str(), json_esc.as_str()] {
        if !needle.is_empty() {
            out = out.replace(needle, "[che]");
        }
    }
    out
}

/// `http://127.0.0.1:<cong>/callback` va khong gi khac (khong userinfo, query, fragment).
pub(crate) fn loopback_redirect_ok(uri: &str) -> bool {
    let Ok(u) = url::Url::parse(uri) else { return false };
    u.scheme() == "http"
        && u.host_str() == Some("127.0.0.1")
        && u.port().is_some_and(|p| p >= 1024)
        && u.path() == "/callback"
        && u.query().is_none()
        && u.fragment().is_none()
        && u.username().is_empty()
        && u.password().is_none()
}

/// RFC 7636: 43..128 ky tu `[A-Za-z0-9-._~]`.
pub(crate) fn verifier_ok(v: &str) -> bool {
    (43..=128).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~'))
}

pub(crate) fn token_url_ok(url: &str) -> bool {
    if url.starts_with("https://") {
        return true;
    }
    // Chi ban debug (kiem thu) moi duoc tro toi may loopback khong ma hoa.
    cfg!(debug_assertions) && url.starts_with("http://127.0.0.1:")
}

pub(crate) fn upstream_error(secret: &Secret, status: u16, body: &str) -> ApiError {
    let v: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    let code: String = v["error"].as_str().unwrap_or("").chars().filter(|c| c.is_ascii_lowercase() || *c == '_').take(48).collect();
    let desc = redact(v["error_description"].as_str().unwrap_or(""), secret.expose());
    let desc: String = desc.chars().filter(|c| !c.is_control()).take(160).collect();
    let desc_l = desc.to_ascii_lowercase();
    match code.as_str() {
        "invalid_grant" => ApiError::new(400, "invalid_grant", "ma dang nhap khong hop le hoac da het han"),
        // Bi mat sai (hoac Google doi bi mat ma ta khong gui): loi cau hinh may chu, KHONG phai loi nguoi dung.
        "invalid_client" | "unauthorized_client" => {
            ApiError::new(502, "idp_client_rejected", "Google tu choi client OAuth cua may chu (kiem tra cau hinh bi mat)")
        }
        _ if desc_l.contains("client_secret") => {
            ApiError::new(502, "idp_client_rejected", "Google tu choi client OAuth cua may chu (kiem tra cau hinh bi mat)")
        }
        _ => ApiError::new(502, "idp_error", &format!("Google tu choi: {status} {code} {desc}")),
    }
}

impl Service {
    /// POST mot form toi diem token cua Google va tra JSON (da kiem trang thai 200). Dung chung cho dang nhap va Drive.
    /// `also_redact`: cac gia tri khac cua yeu cau (code, refresh token) cung bi che neu Google lap lai trong loi.
    pub(crate) fn google_token_form(&self, secret: &Secret, pairs: &[(&str, &str)], also_redact: &[&str]) -> ApiResult<Value> {
        google_token_post(&self.cfg.google_token_url, secret, pairs, also_redact)
    }
}

/// Nhu `Service::google_token_form` nhung diem token do nguoi goi chon (dashboard co bien rieng, khong dung chung cau hinh app).
pub(crate) fn google_token_post(token_url: &str, secret: &Secret, pairs: &[(&str, &str)], also_redact: &[&str]) -> ApiResult<Value> {
        if !token_url_ok(token_url) {
            return Err(ApiError::new(503, "idp_not_configured", "diem doi token khong hop le"));
        }
        let client = reqwest::blocking::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(15))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| ApiError::new(500, "internal", "loi noi bo"))?;
        let mut form = url::form_urlencoded::Serializer::new(String::new());
        for (k, v) in pairs {
            form.append_pair(k, v);
        }
        form.append_pair("client_secret", secret.expose());
        let resp = client
            .post(token_url)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(form.finish())
            .send()
            .map_err(|_| ApiError::new(503, "idp_unavailable", "khong toi duoc Google"))?;
        let status = resp.status().as_u16();
        let bytes = resp.bytes().map_err(|_| ApiError::new(503, "idp_unavailable", "doc tra loi cua Google that bai"))?;
        if bytes.len() > MAX_UPSTREAM_BODY {
            return Err(ApiError::new(502, "idp_error", "tra loi cua Google qua lon"));
        }
        let body = String::from_utf8_lossy(&bytes).into_owned();
        if status != 200 {
            let mut e = upstream_error(secret, status, &body);
            for v in also_redact {
                e.message = redact(&e.message, v);
            }
            return Err(e);
        }
        serde_json::from_str(&body).map_err(|_| ApiError::new(502, "idp_error", "tra loi cua Google khong phai JSON"))
}

impl Service {
    /// Gui `code` + `code_verifier` + `redirect_uri` kem `client_id` va bi mat toi Google, tra ve ID token (chua xac minh).
    fn google_token_call(&self, secret: &Secret, req: &ExchangeReq) -> ApiResult<String> {
        let v = self.google_token_form(
            secret,
            &[
                ("grant_type", "authorization_code"),
                ("code", &req.code),
                ("client_id", &self.cfg.google_client_id),
                ("redirect_uri", &req.redirect_uri),
                ("code_verifier", &req.code_verifier),
            ],
            &[],
        )?;
        v["id_token"]
            .as_str()
            .filter(|t| !t.is_empty())
            .map(String::from)
            .ok_or_else(|| ApiError::new(502, "idp_error", "Google khong tra id_token"))
    }

    /// nonce con han (do `/v1/auth/nonce` cap) va chua qua so lan thu.
    fn check_exchange_nonce(&self, nonce: &str) -> ApiResult<()> {
        let now = self.clock.now();
        let exp: Option<i64> = self
            .db
            .lock()
            .unwrap()
            .query_row("SELECT expires_at FROM auth_nonce WHERE nonce = ?1", params![nonce], |r| r.get(0))
            .optional()?;
        let expires_at = match exp {
            None => return Err(ApiError::new(400, "nonce_unknown", "nonce khong ton tai")),
            Some(e) if e <= now => return Err(ApiError::new(400, "nonce_expired", "nonce het han")),
            Some(e) => e,
        };
        let r = self.exchange_attempts.lock().unwrap().attempt(nonce, expires_at, now, MAX_ATTEMPTS_PER_NONCE);
        match r {
            Ok(()) => Ok(()),
            Err(AttemptErr::TooMany) => Err(ApiError::new(429, "too_many_attempts", "qua nhieu lan doi ma, hay dang nhap lai")),
            Err(AttemptErr::Busy) => Err(ApiError::new(503, "busy", "may chu dang ban, thu lai sau").with(json!({"retry_after": 30}))),
        }
    }

    pub fn exchange_code(&self, req: &ExchangeReq) -> ApiResult<Value> {
        // 1. Thieu bi mat: tu choi truoc moi viec khac (khong goi Google).
        if !self.cfg.google_login_ready() || self.cfg.google_client_id.is_empty() {
            return Err(ApiError::new(503, "idp_not_configured", "dang nhap Google chua duoc cau hinh o may chu"));
        }
        // 2. Dau vao: chi nhan dung hinh dang cua luong loopback + PKCE.
        if req.code.is_empty() || req.code.len() > MAX_CODE_LEN || req.code.chars().any(char::is_control) {
            return Err(ApiError::new(400, "invalid_request", "ma khong hop le"));
        }
        if !verifier_ok(&req.code_verifier) {
            return Err(ApiError::new(400, "invalid_request", "code_verifier khong hop le"));
        }
        if !loopback_redirect_ok(&req.redirect_uri) {
            return Err(ApiError::new(400, "invalid_request", "redirect_uri phai la http://127.0.0.1:<cong>/callback"));
        }
        self.check_exchange_nonce(&req.nonce)?;
        // 3. Doi code.
        let id_token = if self.cfg.fake_idp_active() {
            let form = vec![
                ("code".to_string(), req.code.clone()),
                ("redirect_uri".to_string(), req.redirect_uri.clone()),
                ("code_verifier".to_string(), req.code_verifier.clone()),
            ];
            self.fake_token(&form)?["id_token"].as_str().unwrap_or("").to_string()
        } else {
            let secret = self.cfg.google_client_secret.as_ref().expect("google_login_ready da kiem");
            self.google_token_call(secret, req)?
        };
        // 4. Xac minh day du truoc khi tra cho app. Loi nao cung duoc che bi mat.
        idtoken::verify(&id_token, &self.cfg, self.clock.now(), &req.nonce, &self.jwks).map_err(|mut e| {
            if let Some(s) = &self.cfg.google_client_secret {
                e.message = redact(&e.message, s.expose());
            }
            e
        })?;
        Ok(json!({"id_token": id_token}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn redact_removes_plain_urlencoded_and_json_forms() {
        let s = "GOCSPX-ab/c+d\"e";
        let enc: String = url::form_urlencoded::byte_serialize(s.as_bytes()).collect();
        let text = format!("plain {s} enc {enc} json {}", Value::String(s.into()));
        let out = redact(&text, s);
        assert!(!out.contains("GOCSPX"), "{out}");
        assert!(!out.contains(&enc));
    }

    #[test]
    fn unknown_google_errors_keep_only_redacted_text() {
        let secret = Secret::new("GOCSPX-xyz/1+2").unwrap();
        let body = json!({"error": "server_error", "error_description": "boom GOCSPX-xyz/1+2 and GOCSPX-xyz%2F1%2B2"}).to_string();
        let e = upstream_error(&secret, 500, &body);
        assert_eq!((e.status, e.code), (502, "idp_error"));
        assert!(!e.message.contains("GOCSPX") && !e.message.contains("xyz"), "{}", e.message);
    }

    fn flood_svc() -> Service {
        let cfg = Config { google_client_secret: Secret::new("bi-mat-gia-cho-test"), ..Config::default() };
        Service::in_memory(cfg, crate::util::Clock::system())
    }

    fn nonce_of(s: &Service) -> String {
        s.new_nonce().unwrap()["nonce"].as_str().unwrap().to_string()
    }

    /// Ke gui hang nghin nonce, moi nonce thu doi code, de day bo dem: nonce da dung het 3 luot van bi chan.
    #[test]
    fn flood_of_nonces_never_resets_the_three_attempt_limit() {
        let s = flood_svc();
        let victim = nonce_of(&s);
        for _ in 0..3 {
            s.check_exchange_nonce(&victim).unwrap();
        }
        assert_eq!(s.check_exchange_nonce(&victim).unwrap_err().code, "too_many_attempts");
        let mut busy = 0;
        for _ in 0..(crate::limits::MAX_TRACKED_NONCES + 3000) {
            let n = nonce_of(&s);
            match s.check_exchange_nonce(&n) {
                Ok(()) => {}
                Err(e) => {
                    assert_eq!(e.code, "busy", "{}", e.message);
                    busy += 1;
                }
            }
            // sau moi dot flood, nonce cu van khong duoc thu lai
            assert_eq!(s.check_exchange_nonce(&victim).unwrap_err().code, "too_many_attempts");
        }
        assert!(busy > 0, "bo dem phai day trong kich ban nay");
        assert!(s.exchange_attempts.lock().unwrap().tracked() <= crate::limits::MAX_TRACKED_NONCES);
    }

    /// Khi nonce het han, muc cua no duoc loai theo han, bo dem khong day mai.
    #[test]
    fn expired_nonces_are_evicted_by_deadline() {
        let s = flood_svc();
        for _ in 0..crate::limits::MAX_TRACKED_NONCES {
            let n = nonce_of(&s);
            s.check_exchange_nonce(&n).unwrap();
        }
        assert_eq!(s.check_exchange_nonce(&nonce_of(&s)).unwrap_err().code, "busy");
        s.clock.advance(s.cfg.nonce_ttl + 1);
        let n = nonce_of(&s);
        s.check_exchange_nonce(&n).unwrap();
        assert_eq!(s.exchange_attempts.lock().unwrap().tracked(), 1);
    }

    /// Duong HTTP-nonce: ke gui nhieu nonce thi bi 429 theo IP, roi theo toan cuc, nen khong the lam day bo dem.
    #[test]
    fn nonce_endpoint_is_rate_limited_per_ip_and_globally() {
        let s = flood_svc();
        let (per_ip, global) = (s.cfg.nonce_per_ip_per_min as usize, s.cfg.nonce_global_per_min as usize);
        for _ in 0..per_ip {
            s.new_nonce_for("9.9.9.9").unwrap();
        }
        let e = s.new_nonce_for("9.9.9.9").unwrap_err();
        assert_eq!((e.status, e.code), (429, "rate_limited"));
        // IP khac van duoc cap, den khi cham tran toan cuc
        let mut ok = per_ip;
        for i in 0..(global * 2) {
            if s.new_nonce_for(&format!("10.0.{}.{}", i / 250, i % 250)).is_ok() {
                ok += 1;
            }
        }
        assert_eq!(ok, global, "tong nonce cap trong 1 phut phai dung bang tran toan cuc");
        let e = s.new_nonce_for("203.0.113.7").unwrap_err();
        assert_eq!((e.status, e.code), (429, "rate_limited"));
        // het cua so 60 giay thi cap lai
        s.clock.advance(61);
        s.new_nonce_for("9.9.9.9").unwrap();
    }

    /// Nonce mot IP lay duoc trong 1 gio: khong the dung de dat ke gui vuot 3 luot (so nonce bi chan o nguon).
    #[test]
    fn one_ip_cannot_collect_enough_nonces_to_fill_the_tracker_within_a_ttl() {
        let s = flood_svc();
        let mut got = 0;
        for _ in 0..10_000 {
            if s.new_nonce_for("198.51.100.1").is_ok() {
                got += 1;
            }
        }
        assert_eq!(got as i64, s.cfg.nonce_per_ip_per_min);
        assert!(got < crate::limits::MAX_TRACKED_NONCES);
    }

    #[test]
    fn redirect_must_be_exact_loopback_callback() {
        assert!(loopback_redirect_ok("http://127.0.0.1:53211/callback"));
        for bad in [
            "https://127.0.0.1:53211/callback",
            "http://localhost:53211/callback",
            "http://127.0.0.1/callback",
            "http://127.0.0.1:80/callback",
            "http://127.0.0.1:53211/other",
            "http://127.0.0.1:53211/callback?x=1",
            "http://127.0.0.1:53211/callback#f",
            "http://u@127.0.0.1:53211/callback",
            "http://evil.example/callback",
            "javascript:alert(1)",
        ] {
            assert!(!loopback_redirect_ok(bad), "{bad}");
        }
    }

    #[test]
    fn verifier_shape_follows_rfc7636() {
        assert!(verifier_ok(&"a".repeat(43)));
        assert!(verifier_ok(&"A-._~9".repeat(10)));
        assert!(!verifier_ok(&"a".repeat(42)));
        assert!(!verifier_ok(&"a".repeat(129)));
        assert!(!verifier_ok(&format!("{}!", "a".repeat(50))));
    }

    #[test]
    fn plain_http_token_url_only_for_loopback_in_debug() {
        assert!(token_url_ok("https://oauth2.googleapis.com/token"));
        assert!(!token_url_ok("http://oauth2.googleapis.com/token"));
        assert!(!token_url_ok("http://evil.example/token"));
        assert_eq!(token_url_ok("http://127.0.0.1:9/token"), cfg!(debug_assertions));
    }
}
