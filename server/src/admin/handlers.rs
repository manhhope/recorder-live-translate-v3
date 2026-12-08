//! Xu ly cac route dashboard M1: dang nhap Google (code + PKCE), dang xuat, `/me`.

use super::audit::{with_audit, Actor, AuditAction, AuditDraft};
use super::perms::Perm;
use super::server::{AdminRequest, AdminResponse};
use super::{iso_utc, AdminService, LoginState, API_PREFIX, SESSION_COOKIE, STATE_COOKIE};
use crate::google_exchange::google_token_post;
use crate::service::{normalize_email, ApiError, ApiResult};
use crate::util::{b64url, random_bytes, random_hex, sha256};
use rusqlite::params;
use serde_json::{json, Value};

const STATE_TTL_SECS: i64 = 300;
const MAX_PENDING_LOGINS: usize = 256;
const MAX_CODE_LEN: usize = 2048;

fn err(status: u16, code: &'static str, msg: &str) -> ApiError {
    ApiError::new(status, code, msg)
}

/// R01: bat dau dang nhap. Tao state, nonce, code_verifier (PKCE S256), roi chuyen huong sang Google.
pub fn google_start(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    a.login_ip_gate(req)?;
    if !a.cfg.login_ready() {
        return Err(err(503, "admin_unavailable", "dang nhap Google cua dashboard chua duoc cau hinh"));
    }
    let now = a.svc.clock.now();
    let state = random_hex::<16>();
    let nonce = random_hex::<16>();
    let verifier = b64url(&random_bytes::<32>());
    let challenge = b64url(&sha256(verifier.as_bytes()));
    {
        let mut m = a.login_states.lock().unwrap_or_else(|e| e.into_inner());
        m.retain(|_, s| s.expires > now);
        if m.len() >= MAX_PENDING_LOGINS {
            return Err(err(429, "rate_limited", "qua nhieu luot dang nhap dang cho").with(json!({"retry_after": 30})));
        }
        m.insert(state.clone(), LoginState { nonce: nonce.clone(), verifier, expires: now + STATE_TTL_SECS });
    }
    let mut u = url::Url::parse(&a.cfg.google_auth_url).map_err(|_| err(503, "admin_unavailable", "cau hinh dang nhap khong hop le"))?;
    u.query_pairs_mut()
        .append_pair("response_type", "code")
        .append_pair("client_id", &a.cfg.client_id)
        .append_pair("redirect_uri", &a.cfg.redirect_uri())
        .append_pair("scope", "openid email profile")
        .append_pair("state", &state)
        .append_pair("nonce", &nonce)
        .append_pair("code_challenge", &challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("prompt", "select_account");
    Ok(AdminResponse::redirect(u.as_str()).header("Set-Cookie", &a.state_cookie(&state, STATE_TTL_SECS)))
}

/// R01b: Google quay lai. Doi code lay ID token, xac minh, kiem danh sach quan tri, tao phien.
pub fn google_callback(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let now = a.svc.clock.now();
    let clear_state = a.state_cookie("", 0);
    a.login_ip_gate(req)?;
    let source = a.failure_source(req);
    let fail = |e: ApiError, code: &str, email: Option<&str>| -> ApiError {
        a.svc.with_db(|c| a.log_failure(c, code, email, source.as_deref(), now));
        a.login_ip_fail(req);
        e
    };
    if !a.cfg.login_ready() {
        return Err(err(503, "admin_unavailable", "dang nhap Google cua dashboard chua duoc cau hinh"));
    }
    let state = req.query_param("state").unwrap_or("");
    let cookie_state = req.cookie(STATE_COOKIE).unwrap_or("");
    // State dung MOT LAN: lay ra khoi bang du hop le hay khong.
    let pending = a.login_states.lock().unwrap_or_else(|e| e.into_inner()).remove(state);
    let pending = match pending {
        Some(p) if !state.is_empty() && state == cookie_state && p.expires > now => p,
        _ => return Err(fail(err(401, "state_invalid", "phien dang nhap khong hop le hoac da het han"), "nonce_invalid", None)),
    };
    if req.query_param("error").is_some() {
        return Err(fail(err(401, "invalid_token", "Google tu choi dang nhap"), "invalid_token", None));
    }
    let code = req.query_param("code").unwrap_or("");
    if code.is_empty() || code.len() > MAX_CODE_LEN {
        return Err(fail(err(401, "invalid_token", "thieu hoac sai ma uy quyen"), "invalid_token", None));
    }
    let secret = a.cfg.client_secret.as_ref().ok_or_else(|| err(503, "admin_unavailable", "thieu bi mat OAuth"))?;
    let redirect = a.cfg.redirect_uri();
    let tok = google_token_post(
        &a.cfg.token_url,
        secret,
        &[("grant_type", "authorization_code"), ("code", code), ("client_id", &a.cfg.client_id), ("redirect_uri", &redirect), ("code_verifier", &pending.verifier)],
        &[code, &pending.verifier],
    )
    .map_err(|e| {
        if e.status == 400 {
            fail(err(401, "invalid_token", "Google khong chap nhan ma uy quyen"), "invalid_token", None)
        } else {
            e
        }
    })?;
    let id_token = tok.get("id_token").and_then(Value::as_str).ok_or_else(|| fail(err(502, "idp_error", "Google khong tra id_token"), "invalid_token", None))?;
    let claims = crate::idtoken::verify_aud(id_token, &a.svc.cfg, now, &pending.nonce, &a.svc.jwks, &a.cfg.client_id).map_err(|e| {
        let code = if e.message.contains("nonce") {
            "nonce_invalid"
        } else if e.code == "email_unverified" {
            "email_unverified"
        } else {
            "invalid_token"
        };
        let public = if code == "nonce_invalid" { err(401, "nonce_invalid", "nonce khong khop") } else { e };
        fail(public, code, None)
    })?;
    let email = normalize_email(&claims.email);
    let list = a.admin_list()?;

    // Khoa tam theo EMAIL (khong theo IP): ke tan cong khong nap duoc email cua nguoi quan tri bang cach thu bua.
    if let Some(wait) = a.svc.with_db(|c| a.throttle_locked(c, &email, now)) {
        return Err(fail(err(429, "rate_limited", "thu qua nhieu lan, thu lai sau").with(json!({"retry_after": wait})), "rate_limited", Some(&email)));
    }
    let Some(role) = list.role_of(&email) else {
        a.svc.with_db(|c| a.throttle_fail(c, &email, now));
        return Err(fail(err(403, "admin_not_allowed", "tai khoan nay khong co quyen quan tri"), "admin_not_allowed", Some(&email)));
    };

    let token = random_hex::<32>();
    let session_id = format!("ses_{}", random_hex::<8>());
    let csrf_hash = a.csrf_hash(&a.csrf_token(&token));
    let token_hash = a.svc.token_hash(&token);
    let abs = now + a.cfg.absolute_secs;
    let idle = (now + a.cfg.idle_secs).min(abs);
    let actor = Actor { email: email.clone(), role: role.actor_role() };
    with_audit(&a.svc, &actor, &req.request_id, AuditAction::AdminLogin, |tx| {
        let admin_id: String = tx
            .query_row("SELECT id FROM admin_user WHERE email = ?1 AND active = 1", params![email], |r| r.get(0))
            .map_err(|_| err(401, "session_expired", "tai khoan quan tri khong con hieu luc"))?;
        tx.execute(
            "INSERT INTO admin_session (id, admin_id, token_hash, csrf_hash, created_at, last_seen_at, idle_expires_at, absolute_expires_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?5, ?6, ?7)",
            params![session_id, admin_id, token_hash, csrf_hash, now, idle, abs],
        )?;
        a.throttle_clear(tx, &email);
        let mut d = AuditDraft::ok().target("admin_session", &session_id);
        let mut detail = serde_json::Map::new();
        if let Some(t) = &req.tailscale_user {
            detail.insert("tailscale_user".into(), json!(t));
        }
        if let Some(e) = &req.access_email {
            detail.insert("access_email".into(), json!(e));
        }
        if let Some(ip) = req.client_ip {
            detail.insert("ip".into(), json!(ip.to_string()));
        }
        if !detail.is_empty() {
            d = d.detail(Value::Object(detail));
        }
        Ok(((), d))
    })?;
    Ok(AdminResponse::redirect("/admin/")
        .header("Set-Cookie", &a.session_cookie(&token, a.cfg.absolute_secs))
        .header("Set-Cookie", &clear_state))
}

/// R02: dang xuat. Thu hoi phien hien tai va xoa cookie.
pub fn logout(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = req.principal.as_ref().ok_or_else(|| err(401, "session_expired", "phien het han hoac bi thu hoi"))?;
    let now = a.svc.clock.now();
    with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::AdminLogout, |tx| {
        tx.execute("UPDATE admin_session SET revoked_at = ?1, revoke_reason = 'logout' WHERE id = ?2 AND revoked_at IS NULL", params![now, p.session_id])?;
        Ok(((), AuditDraft::ok().target("admin_session", &p.session_id)))
    })?;
    let expired = format!("{SESSION_COOKIE}=; {}", a.cookie_attrs_pub(0, "Lax", "/admin"));
    Ok(AdminResponse::json(200, json!({"ok": true})).header("Set-Cookie", &expired))
}

/// R02b (C4 i): dang xuat MOI thiet bi cua chinh nguoi dang nhap. Phien cua nguoi khac khong bi dong den.
pub fn logout_all(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = req.principal.as_ref().ok_or_else(|| err(401, "session_expired", "phien het han hoac bi thu hoi"))?;
    let now = a.svc.clock.now();
    let n = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::AdminLogout, |tx| {
        let n = tx.execute("UPDATE admin_session SET revoked_at = ?1, revoke_reason = 'logout' WHERE admin_id = ?2 AND revoked_at IS NULL", params![now, p.admin_id])? as i64;
        Ok((n, AuditDraft::ok().target("admin_user", &p.admin_id).detail(json!({"scope": "self_all", "sessions_revoked": n}))))
    })?;
    let expired = format!("{SESSION_COOKIE}=; {}", a.cookie_attrs_pub(0, "Lax", "/admin"));
    Ok(AdminResponse::json(200, json!({"ok": true, "sessions_revoked": n})).header("Set-Cookie", &expired))
}

pub const PHRASE_REVOKE_DASHBOARD: &str = "THU HỒI PHIÊN QUẢN TRỊ";

/// R02c (C4 ii): OWNER thu hoi MOI phien dashboard cua moi quan tri (ke ca cua chinh minh). Can ly do va cum xac nhan.
/// Khong dong vao phien cua app (viec cua R17).
pub fn dashboard_sessions_revoke_all(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = req.principal.as_ref().ok_or_else(|| err(401, "session_expired", "phien het han hoac bi thu hoi"))?;
    let m = super::write::body(req)?;
    let why = super::write::reason(&m, super::write::REASON_MIN)?;
    super::write::require_phrase(&m, PHRASE_REVOKE_DASHBOARD)?;
    let now = a.svc.clock.now();
    let n = with_audit(&a.svc, &p.actor(), &req.request_id, AuditAction::AdminLogout, |tx| {
        let n = tx.execute("UPDATE admin_session SET revoked_at = ?1, revoke_reason = 'revoke_all' WHERE revoked_at IS NULL", params![now])? as i64;
        Ok((n, AuditDraft::ok().target("admin_session", "all").reason(&why).detail(json!({"scope": "dashboard_all", "sessions_revoked": n}))))
    })?;
    let expired = format!("{SESSION_COOKIE}=; {}", a.cookie_attrs_pub(0, "Lax", "/admin"));
    Ok(AdminResponse::json(200, json!({"ok": true, "sessions_revoked": n})).header("Set-Cookie", &expired))
}

/// R03: thong tin phien hien tai.
pub fn me(a: &AdminService, req: &AdminRequest) -> ApiResult<AdminResponse> {
    let p = req.principal.as_ref().ok_or_else(|| err(401, "session_expired", "phien het han hoac bi thu hoi"))?;
    let perms: Vec<&str> = Perm::ALL.iter().filter(|x| p.role.allows(**x)).map(|x| x.code()).collect();
    let backend = if a.svc.cfg.lease_backend == crate::LeaseBackend::Real { "real" } else { "simulated" };
    Ok(AdminResponse::json(
        200,
        json!({
            "email": p.email,
            "name": Value::Null,
            "role": p.role.as_str(),
            "csrf_token": a.csrf_token(&p.token),
            "session_expires_at": iso_utc(p.absolute_expires_at),
            "idle_expires_at": iso_utc(p.idle_expires_at),
            "server_time": iso_utc(a.svc.clock.now()),
            "backend": backend,
            "display_tz": "Asia/Ho_Chi_Minh",
            "perms": perms,
        }),
    ))
}

/// Xu ly cua cac route thu `/_op/<so>` (CHI kiem thu ma tran quyen).
pub fn probe(_a: &AdminService, _req: &AdminRequest) -> ApiResult<AdminResponse> {
    Ok(AdminResponse::json(200, json!({"ok": true})))
}

#[allow(dead_code)]
const _PREFIX: &str = API_PREFIX;
