//! Dashboard quan tri M3: cac thao tac GHI. Ma tran quyen ghi tren bang route that, CSRF va Origin, ly do va cum tu xac nhan,
//! audit cung giao dich (loi thi huy ca audit), han muc ghi de toi da 2x, tran chi 100%, blocked_v1 khong tu doi,
//! dua dieu kien (version_conflict, ghi dong thoi), gioi han AC-AD09.5 va tach cong. Khong mang that, khong Soniox that.

#[path = "common/mock_google.rs"]
mod mock_google;
#[path = "common/mock_admin_google.rs"]
mod mock_admin_google;
mod common;

use mock_admin_google::{start, AdminGoogle, ADMIN_CLIENT_ID, ADMIN_CODE, ADMIN_SECRET};
use rlt_account_server::admin::perms::{admin_routes, Kind, PermSpec, Role};
use rlt_account_server::admin::server::{AdminRequest, AdminResponse};
use rlt_account_server::admin::write::{LEASE_TERMINATE_NOTE, PHRASE_BLOCKED_OFF, PHRASE_BUDGET_BLOCK, PHRASE_PAUSE_HARD, PHRASE_REVOKE_ALL};
use rlt_account_server::admin::{AdminConfig, AdminService, API_PREFIX};
use rlt_account_server::config::Secret;
use rlt_account_server::service::AuthCtx;
use rlt_account_server::{Clock, Config, Service};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;

const ORIGIN: &str = "https://dash.example.test:8444";
const OWNER: &str = "chu@example.test";
const ADMIN: &str = "ad@example.test";
const VIEWER: &str = "xem@example.test";
/// 2026-12-07 12:00:00 UTC.
const NOON: i64 = 20794 * 86400 + 43200;
const D: i64 = 20794 * 86400;

const M3_ROUTES: [&str; 17] = ["R14", "R15", "R16", "R17", "R18", "R18b", "R21", "R32", "R33", "R34b", "R35", "R36", "R51", "R52", "R54", "R55", "R71"];

struct Rig {
    admin: Arc<AdminService>,
    svc: Arc<Service>,
    clock: Clock,
    g: AdminGoogle,
    dir: PathBuf,
    o: String,
    a: String,
    v: String,
}

fn write_list(path: &PathBuf, body: &str) {
    std::fs::write(path, body).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
}

fn header_all<'a>(r: &'a AdminResponse, name: &str) -> Vec<&'a str> {
    r.headers.iter().filter(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str()).collect()
}

fn json_of(r: &AdminResponse) -> Value {
    serde_json::from_str(&r.body).unwrap_or(Value::Null)
}

fn get(path: &str) -> AdminRequest {
    AdminRequest::new("GET", &format!("{API_PREFIX}{path}"))
}

fn login_admin(rig: &Rig, email: &str) -> String {
    let r = rig.admin.handle(get("/auth/google/start"));
    assert_eq!(r.status, 302, "{}", r.body);
    let u = url::Url::parse(header_all(&r, "Location")[0]).unwrap();
    let q = |k: &str| u.query_pairs().find(|(a, _)| a == k).map(|(_, v)| v.into_owned()).unwrap_or_default();
    let state = q("state");
    {
        let mut s = rig.g.script.lock().unwrap();
        s.email = email.into();
        s.nonce = q("nonce");
        s.challenge = q("code_challenge");
        s.redirect_uri = q("redirect_uri");
        s.now = rig.clock.now();
        s.hs256_secret = Some(rig.svc.cfg.fake_secret.clone());
    }
    let mut cb = get(&format!("/auth/google/callback?code={ADMIN_CODE}&state={state}"));
    cb.cookies.push(("rlt_admin_st".into(), state));
    let r = rig.admin.handle(cb);
    assert_eq!(r.status, 302, "{}", r.body);
    header_all(&r, "Set-Cookie").into_iter().find_map(|c| c.strip_prefix("rlt_admin=")).map(|rest| rest.split(';').next().unwrap_or("").to_string()).expect("cookie phien")
}

fn app_cfg() -> Config {
    // blocked_v1 tat o moi truong de dashboard CO THE tat/bat o CSDL; backend van la gia lap nen khong co lease that.
    Config { blocked_v1: false, ..common::cfg() }
}

fn rig_with(cfg: Config, flag_dir: Option<PathBuf>) -> Rig {
    let clock = Clock::frozen(NOON);
    let g = start();
    let cfg = Config { flag_dir, ..cfg };
    let svc = Arc::new(Service::in_memory(cfg, clock.clone()).with_jwks(mock_google::jwks()));
    let dir = std::env::temp_dir().join(format!("rlt-admin-write-{}-{}", std::process::id(), rlt_account_server::util::random_hex::<4>()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("admins.json");
    write_list(
        &file,
        &format!(r#"{{"admins":[{{"email":"{OWNER}","role":"owner"}},{{"email":"{ADMIN}","role":"admin"}},{{"email":"{VIEWER}","role":"viewer"}}]}}"#),
    );
    let acfg = AdminConfig {
        origin: ORIGIN.into(),
        client_id: ADMIN_CLIENT_ID.into(),
        client_secret: Secret::new(ADMIN_SECRET),
        admins_file: Some(file),
        token_url: g.url.clone(),
        ..AdminConfig::default()
    };
    let admin = AdminService::new(svc.clone(), acfg).unwrap();
    let mut rig = Rig { admin, svc, clock, g, dir, o: String::new(), a: String::new(), v: String::new() };
    rig.o = login_admin(&rig, OWNER);
    rig.a = login_admin(&rig, ADMIN);
    rig.v = login_admin(&rig, VIEWER);
    rig
}

fn rig() -> Rig {
    rig_with(app_cfg(), None)
}

fn csrf_of(rig: &Rig, tok: &str) -> String {
    let mut r = get("/me");
    r.cookies.push(("rlt_admin".into(), tok.to_string()));
    let resp = rig.admin.handle(r);
    assert_eq!(resp.status, 200, "{}", resp.body);
    json_of(&resp)["csrf_token"].as_str().expect("csrf_token").to_string()
}

fn send_req(rig: &Rig, tok: &str, method: &str, path: &str, body: Value, csrf: bool, origin: bool) -> AdminResponse {
    let mut r = AdminRequest::new(method, &format!("{API_PREFIX}{path}"));
    if origin {
        r.origin = Some(ORIGIN.into());
        r.sec_fetch_site = Some("same-origin".into());
    }
    r.cookies.push(("rlt_admin".into(), tok.to_string()));
    if csrf {
        r.csrf = Some(csrf_of(rig, tok));
    }
    if !body.is_null() {
        r.body = body.to_string().into_bytes();
    }
    rig.admin.handle(r)
}

fn send(rig: &Rig, tok: &str, method: &str, path: &str, body: Value) -> AdminResponse {
    send_req(rig, tok, method, path, body, true, true)
}

fn read(rig: &Rig, tok: &str, path: &str) -> Value {
    let mut r = get(path);
    r.cookies.push(("rlt_admin".into(), tok.to_string()));
    let resp = rig.admin.handle(r);
    assert_eq!(resp.status, 200, "{path}: {}", resp.body);
    json_of(&resp)
}

fn err_code(r: &AdminResponse) -> String {
    json_of(r)["error"].as_str().unwrap_or("").to_string()
}

fn q1(rig: &Rig, sql: &str) -> i64 {
    rig.svc.with_db(|c| c.query_row(sql, [], |r| r.get(0)).unwrap())
}

fn audit_n(rig: &Rig, action: &str, result: &str) -> i64 {
    rig.svc.with_db(|c| c.query_row("SELECT COUNT(*) FROM admin_audit_log WHERE action = ?1 AND result = ?2", [action, result], |r| r.get(0)).unwrap())
}

fn audit_total(rig: &Rig) -> i64 {
    q1(rig, "SELECT COUNT(*) FROM admin_audit_log")
}

/// Tai khoan app that: dang nhap bang nha cung cap gia, tra ngu canh, ma mo va token.
struct AppUser {
    ctx: AuthCtx,
    aref: String,
    token: String,
}

fn app_user(rig: &Rig, n: u32) -> AppUser {
    let (sub, email, dev) = (format!("sub-{n}"), format!("u{n}@example.test"), format!("dev-{n}"));
    let token = common::token(&rig.svc, &sub, &email, &dev);
    let ctx = rig.svc.authenticate(&token).unwrap();
    let aref: String = rig.svc.with_db(|c| c.query_row("SELECT opaque_ref FROM account WHERE id = ?1", [&ctx.account_id], |r| r.get(0)).unwrap());
    AppUser { ctx, aref, token }
}

fn lease_id(v: &Value) -> String {
    v["lease_id"].as_str().unwrap().to_string()
}

fn lease_state(rig: &Rig, id: &str) -> (String, Option<String>) {
    rig.svc.with_db(|c| c.query_row("SELECT state, end_reason FROM lease WHERE id = ?1", [id], |r| Ok((r.get(0)?, r.get(1)?))).unwrap())
}

fn account_status(rig: &Rig, aref: &str) -> String {
    rig.svc.with_db(|c| c.query_row("SELECT status FROM account WHERE opaque_ref = ?1", [aref], |r| r.get(0)).unwrap())
}

fn service_level(rig: &Rig) -> (i64, Option<String>, i64) {
    rig.svc.with_db(|c| c.query_row("SELECT pause_level, pause_reason, pause_auto FROM service_state WHERE id = 1", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap())
}

/// Them mot lease da ket thuc co `secs` giay do nha cung cap (de tinh chi phi), bat dau trong ngay hien tai.
fn add_usage(rig: &Rig, id: &str, secs: i64, started: i64) {
    rig.svc.with_db(|c| {
        c.execute(
            "INSERT INTO lease (id, account_id, device_id, reserved_seconds, charged_seconds, provider_seconds, provisional_seconds, reported_seconds, reconnect_count, state, backend, key_prefix, started_at, ended_at)
             VALUES (?1, NULL, NULL, 3600, 0, ?2, 0, 0, 0, 'ended', 'simulated', 'k', ?3, ?4)",
            rusqlite::params![id, secs, started, started + secs],
        )
        .unwrap();
    });
}

// ---------- bang route va ma tran quyen ----------

fn write_routes() -> Vec<(&'static str, &'static str, String, rlt_account_server::admin::perms::Perm)> {
    admin_routes()
        .into_iter()
        .filter(|r| M3_ROUTES.contains(&r.code))
        .map(|r| {
            let PermSpec::Perm(p) = r.perm else { panic!("{} phai co quyen khai bao", r.code) };
            (r.code, r.method, r.pattern.replace(":account_ref", "ref_none").replace(":lease_id", "L-none"), p)
        })
        .collect()
}

#[test]
fn co_dung_17_route_ghi_cua_m3_va_chung_deu_la_route_ghi() {
    let routes = write_routes();
    assert_eq!(routes.len(), 17);
    for r in admin_routes().into_iter().filter(|r| M3_ROUTES.contains(&r.code)) {
        assert_eq!(r.kind, Kind::Write, "{}", r.code);
        assert!(r.audit.is_some(), "{} thieu ma audit", r.code);
        assert!(["POST", "PUT", "DELETE"].contains(&r.method), "{}", r.code);
        assert!(!Role::Viewer.allows(match r.perm {
            PermSpec::Perm(p) => p,
            _ => unreachable!(),
        }), "{}: viewer khong duoc co quyen ghi", r.code);
    }
}

#[test]
fn ma_tran_quyen_ghi_3_vai_tren_17_route() {
    let rig = rig();
    for (code, method, path, perm) in write_routes() {
        for (name, role, tok) in [("viewer", Role::Viewer, &rig.v), ("admin", Role::Admin, &rig.a), ("owner", Role::Owner, &rig.o)] {
            let r = send(&rig, tok, method, &path, json!({}));
            if role.allows(perm) {
                // Qua cua vai: gap loi dau vao hoac khong tim thay, KHONG phai loi vai.
                assert_ne!(err_code(&r), "forbidden_role", "{code} vai {name}: {}", r.body);
                assert_ne!(r.status, 401, "{code} {name}");
                assert_ne!(r.status, 405, "{code} {name}");
            } else {
                assert_eq!(r.status, 403, "{code} vai {name}: {}", r.body);
                assert_eq!(err_code(&r), "forbidden_role", "{code} {name}");
                assert_eq!(json_of(&r)["detail"], perm.code(), "{code} {name}");
            }
        }
        // Khong co phien thi 401, khong dau vet.
        let mut anon = AdminRequest::new(method, &format!("{API_PREFIX}{path}"));
        anon.origin = Some(ORIGIN.into());
        anon.sec_fetch_site = Some("same-origin".into());
        assert_eq!(rig.admin.handle(anon).status, 401, "{code} khong phien");
    }
    // Moi lan bi tu choi vai deu de lai mot dong `denied`.
    let denied = q1(&rig, "SELECT COUNT(*) FROM admin_audit_log WHERE result = 'denied'");
    let expect: usize = write_routes().iter().map(|(_, _, _, p)| [Role::Viewer, Role::Admin, Role::Owner].into_iter().filter(|r| !r.allows(*p)).count()).sum();
    assert_eq!(denied as usize, expect);
}

#[test]
fn thieu_csrf_hoac_origin_sai_bi_chan_va_khong_doi_gi() {
    let rig = rig();
    let u = app_user(&rig, 1);
    let path = format!("/accounts/{}/lock", u.aref);
    let body = json!({"reason": "nghi ngo lam dung"});
    let r = send_req(&rig, &rig.o, "POST", &path, body.clone(), false, true);
    assert_eq!((r.status, err_code(&r).as_str()), (403, "csrf_invalid"));
    // Ma CSRF cua phien khac khong dung duoc.
    let mut other = AdminRequest::new("POST", &format!("{API_PREFIX}{path}"));
    other.origin = Some(ORIGIN.into());
    other.sec_fetch_site = Some("same-origin".into());
    other.cookies.push(("rlt_admin".into(), rig.o.clone()));
    other.csrf = Some(csrf_of(&rig, &rig.a));
    other.body = body.to_string().into_bytes();
    assert_eq!(err_code(&rig.admin.handle(other)), "csrf_invalid");
    let r = send_req(&rig, &rig.o, "POST", &path, body.clone(), true, false);
    assert_eq!(r.status, 403, "{}", r.body);
    let mut evil = AdminRequest::new("POST", &format!("{API_PREFIX}{path}"));
    evil.origin = Some("https://evil.example".into());
    evil.sec_fetch_site = Some("cross-site".into());
    evil.cookies.push(("rlt_admin".into(), rig.o.clone()));
    evil.csrf = Some(csrf_of(&rig, &rig.o));
    evil.body = body.to_string().into_bytes();
    assert_eq!(rig.admin.handle(evil).status, 403);
    assert_eq!(account_status(&rig, &u.aref), "active");
    assert_eq!(audit_n(&rig, "account.lock", "ok"), 0);
}

#[test]
fn ly_do_bat_buoc_theo_adr_va_khong_doi_gi_khi_thieu() {
    let rig = rig();
    let u = app_user(&rig, 1);
    rig.svc.with_db(|c| c.execute("UPDATE service_state SET pause_level = 1, pause_reason = 'manual', pause_auto = 0, pause_set_at = 1 WHERE id = 1", []).unwrap());
    let a = &u.aref;
    // (method, path, body khong co ly do hop le). Moi cai deu phai ra reason_required, chua can den phan con lai.
    let cases: Vec<(&str, String, Value)> = vec![
        ("POST", format!("/accounts/{a}/lock"), json!({})),
        ("POST", format!("/accounts/{a}/lock"), json!({"reason": "abc"})),
        ("POST", format!("/accounts/{a}/unlock"), json!({"reason": "    "})),
        ("POST", "/sessions/revoke-all".into(), json!({"confirm_phrase": PHRASE_REVOKE_ALL})),
        ("PUT", format!("/accounts/{a}/quota-override"), json!({"cap_day_seconds": 100})),
        ("DELETE", format!("/accounts/{a}/quota-override"), json!({})),
        ("POST", "/service/pause".into(), json!({"level": 2})),
        ("POST", "/service/resume".into(), json!({})),
        ("PUT", "/budget".into(), json!({"budget_day_usd": "3", "budget_month_usd": "10", "expected_version": 0})),
        ("PUT", "/pricing".into(), json!({"low_usd_per_hour": "0.1", "high_usd_per_hour": "0.2", "expected_version": 0})),
        ("POST", "/blocked-v1/disable".into(), json!({"confirm_phrase": PHRASE_BLOCKED_OFF, "soniox_consent_ref": "CONSENT-1"})),
        ("POST", "/leases/L-x/terminate".into(), json!({"reason_code": "other"})),
    ];
    let before = (service_level(&rig), account_status(&rig, a), audit_n(&rig, "", "ok"));
    for (m, p, b) in cases {
        let r = send(&rig, &rig.o, m, &p, b.clone());
        assert_eq!((r.status, err_code(&r).as_str()), (400, "reason_required"), "{m} {p} {b}: {}", r.body);
    }
    assert_eq!(before, (service_level(&rig), account_status(&rig, a), audit_n(&rig, "", "ok")));
    // Du ly do thi qua cua nay.
    let r = send(&rig, &rig.o, "POST", &format!("/accounts/{a}/lock"), json!({"reason": "nghi ngo lam dung"}));
    assert_eq!(r.status, 200, "{}", r.body);
}

#[test]
fn cum_tu_xac_nhan_theo_adr() {
    let rig = rig();
    let _u = app_user(&rig, 1);
    // R17: dung "THU HỒI TẤT CẢ", cat khoang trang hai dau.
    for bad in [json!({"reason": "su co bao mat"}), json!({"reason": "su co bao mat", "confirm_phrase": "thu hồi tất cả"}), json!({"reason": "su co bao mat", "confirm_phrase": "THU HOI TAT CA"})] {
        let r = send(&rig, &rig.o, "POST", "/sessions/revoke-all", bad);
        assert_eq!((r.status, err_code(&r).as_str()), (400, "confirm_phrase_mismatch"), "{}", r.body);
    }
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM session WHERE revoked_at IS NULL"), 1);
    let r = send(&rig, &rig.o, "POST", "/sessions/revoke-all", json!({"reason": "su co bao mat", "confirm_phrase": format!("  {PHRASE_REVOKE_ALL} ")}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(json_of(&r)["sessions_revoked"], 1);
    // R32 muc 3 can cum tu; muc 1, 2 thi khong.
    let r = send(&rig, &rig.a, "POST", "/service/pause", json!({"level": 3, "reason": "su co nghiem trong"}));
    assert_eq!((r.status, err_code(&r).as_str()), (400, "confirm_phrase_mismatch"));
    let r = send(&rig, &rig.a, "POST", "/service/pause", json!({"level": 3, "reason": "su co nghiem trong", "confirm_phrase": "NGAT TAT CA"}));
    assert_eq!(err_code(&r), "confirm_phrase_mismatch");
    assert_eq!(service_level(&rig).0, 0);
    let r = send(&rig, &rig.a, "POST", "/service/pause", json!({"level": 1, "reason": "bao tri nhe"}));
    assert_eq!(r.status, 200, "{}", r.body);
    let r = send(&rig, &rig.a, "POST", "/service/pause", json!({"level": 2, "reason": "bao tri nang hon"}));
    assert_eq!(r.status, 200, "{}", r.body);
    let r = send(&rig, &rig.a, "POST", "/service/pause", json!({"level": 3, "reason": "su co nghiem trong", "confirm_phrase": PHRASE_PAUSE_HARD}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(service_level(&rig).0, 3);
    // R55: cum tu va ma dong y Soniox.
    let base = json!({"reason": "da co van ban dong y", "soniox_consent_ref": "SONIOX-2026-01"});
    let mut b = base.clone();
    b["confirm_phrase"] = json!("TAT BLOCKED_V1");
    assert_eq!(err_code(&send(&rig, &rig.o, "POST", "/blocked-v1/disable", b)), "confirm_phrase_mismatch");
    assert_eq!(q1(&rig, "SELECT blocked_v1 FROM service_state WHERE id = 1"), 1);
    let mut b = base;
    b["confirm_phrase"] = json!(PHRASE_BLOCKED_OFF);
    b["soniox_consent_ref"] = json!("ab");
    assert_eq!(err_code(&send(&rig, &rig.o, "POST", "/blocked-v1/disable", b)), "invalid_field");
}

// ---------- khoa tai khoan, phien ----------

#[test]
fn khoa_tai_khoan_thu_hoi_phien_ket_thuc_lease_va_mo_khoa_khong_hoi_phuc_phien() {
    let rig = rig();
    let u = app_user(&rig, 1);
    let other = app_user(&rig, 2);
    let lease = lease_id(&rig.svc.start_lease(&u.ctx).unwrap());
    let path = format!("/accounts/{}/lock", u.aref);
    let r = send(&rig, &rig.a, "POST", &path, json!({"reason": "nghi ngo lam dung"}));
    assert_eq!(r.status, 200, "{}", r.body);
    let v = json_of(&r);
    assert_eq!((v["result"].as_str(), v["leases_ended"].as_i64(), v["sessions_revoked"].as_i64()), (Some("locked"), Some(1), Some(1)));
    assert_eq!(account_status(&rig, &u.aref), "locked");
    assert_eq!(lease_state(&rig, &lease), ("ended".into(), Some("account_locked".into())));
    assert!(rig.svc.authenticate(&u.token).is_err(), "phien cu phai khong dung duoc");
    assert!(rig.svc.authenticate(&other.token).is_ok(), "tai khoan khac khong bi anh huong");
    assert_eq!(audit_n(&rig, "account.lock", "ok"), 1);
    // Khoa lan hai: noop, khong them dong ok moi.
    let r = send(&rig, &rig.a, "POST", &path, json!({"reason": "nghi ngo lam dung"}));
    assert_eq!(json_of(&r)["result"], "noop");
    assert_eq!(audit_n(&rig, "account.lock", "noop"), 1);
    // Mo khoa: tai khoan active lai nhung phien da thu hoi KHONG song lai.
    let r = send(&rig, &rig.a, "POST", &format!("/accounts/{}/unlock", u.aref), json!({"reason": "da xac minh xong"}));
    assert_eq!(json_of(&r)["result"], "unlocked");
    assert_eq!(account_status(&rig, &u.aref), "active");
    assert!(rig.svc.authenticate(&u.token).is_err());
    assert_eq!(json_of(&send(&rig, &rig.a, "POST", &format!("/accounts/{}/unlock", u.aref), json!({"reason": "da xac minh xong"})))["result"], "noop");
    // Khong tim thay.
    let r = send(&rig, &rig.a, "POST", "/accounts/ref_khong_co/lock", json!({"reason": "khong co that"}));
    assert_eq!((r.status, err_code(&r).as_str()), (404, "not_found"));
}

#[test]
fn khoa_tai_khoan_giu_lai_khi_chon_khong_thu_hoi_khong_ngat() {
    let rig = rig();
    let u = app_user(&rig, 1);
    let lease = lease_id(&rig.svc.start_lease(&u.ctx).unwrap());
    let r = send(&rig, &rig.o, "POST", &format!("/accounts/{}/lock", u.aref), json!({"reason": "chi khoa dang nhap moi", "revoke_sessions": false, "end_leases": false}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(account_status(&rig, &u.aref), "locked");
    assert_eq!(lease_state(&rig, &lease).0, "active");
    assert_eq!(json_of(&r)["sessions_revoked"], 0);
    let bad = send(&rig, &rig.o, "POST", &format!("/accounts/{}/unlock", u.aref), json!({"reason": "mo"}));
    assert_eq!(bad.status, 400, "ly do 'mo lai' ngan hon 5 ky tu: {}", bad.body);
}

#[test]
fn thu_hoi_phien_theo_thiet_bi_va_theo_tai_khoan() {
    let rig = rig();
    let u = app_user(&rig, 1);
    // Thiet bi thu hai cung tai khoan.
    let t2 = common::token(&rig.svc, "sub-1", "u1@example.test", "dev-1b");
    let dev1: String = rig.svc.with_db(|c| c.query_row("SELECT id FROM device WHERE account_id = ?1 AND device_id = 'dev-1'", [&u.ctx.account_id], |r| r.get(0)).unwrap());
    let path = format!("/accounts/{}/sessions/revoke", u.aref);
    assert_eq!(err_code(&send(&rig, &rig.a, "POST", &path, json!({"scope": "xx"}))), "invalid_field");
    assert_eq!(err_code(&send(&rig, &rig.a, "POST", &path, json!({"scope": "device"}))), "invalid_field");
    assert_eq!(send(&rig, &rig.a, "POST", &path, json!({"scope": "device", "device_ref": "khong-co"})).status, 404);
    let r = send(&rig, &rig.a, "POST", &path, json!({"scope": "device", "device_ref": dev1}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(json_of(&r)["sessions_revoked"], 1);
    assert!(rig.svc.authenticate(&u.token).is_err());
    assert!(rig.svc.authenticate(&t2).is_ok());
    let r = send(&rig, &rig.a, "POST", &path, json!({"scope": "account", "reason": "doi mat khau"}));
    assert_eq!(json_of(&r)["sessions_revoked"], 1);
    assert!(rig.svc.authenticate(&t2).is_err());
    assert_eq!(audit_n(&rig, "session.revoke_device", "ok"), 1);
    assert_eq!(audit_n(&rig, "session.revoke_account", "ok"), 1);
}

// ---------- audit cung giao dich ----------

#[test]
fn audit_loi_thi_huy_ca_thay_doi_khong_con_dau_vet() {
    let rig = rig();
    let u = app_user(&rig, 1);
    let lease = lease_id(&rig.svc.start_lease(&u.ctx).unwrap());
    // Ep viec ghi dong audit `ok` cua thao tac nay that bai: moi thay doi trong cung giao dich phai bi huy.
    rig.svc.with_db(|c| {
        c.execute_batch("CREATE TRIGGER t_audit_fail BEFORE INSERT ON admin_audit_log WHEN NEW.action = 'account.lock' AND NEW.result = 'ok' BEGIN SELECT RAISE(ABORT, 'audit hong'); END;").unwrap()
    });
    let r = send(&rig, &rig.o, "POST", &format!("/accounts/{}/lock", u.aref), json!({"reason": "nghi ngo lam dung"}));
    assert_eq!(r.status, 500, "{}", r.body);
    assert_eq!(account_status(&rig, &u.aref), "active", "tai khoan khong duoc bi khoa khi audit hong");
    assert_eq!(lease_state(&rig, &lease).0, "active", "lease khong duoc bi ket thuc");
    assert!(rig.svc.authenticate(&u.token).is_ok(), "phien khong duoc bi thu hoi");
    assert_eq!(audit_n(&rig, "account.lock", "ok"), 0);
    // Khong ghi duoc audit thi khong ghi gi ca: mot thao tac khong co dau vet thi cung khong duoc phep xay ra.
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM admin_audit_log WHERE action = 'account.lock'"), 0);
    // Cung ket qua voi mot thao tac khac: dung toan bo muc 3 khong ket thuc lease neu audit hong.
    rig.svc.with_db(|c| c.execute_batch("CREATE TRIGGER t_audit_fail2 BEFORE INSERT ON admin_audit_log WHEN NEW.action = 'service.pause' AND NEW.result = 'ok' BEGIN SELECT RAISE(ABORT, 'audit hong'); END;").unwrap());
    let r = send(&rig, &rig.o, "POST", "/service/pause", json!({"level": 3, "reason": "su co nghiem trong", "confirm_phrase": PHRASE_PAUSE_HARD}));
    assert_eq!(r.status, 500, "{}", r.body);
    assert_eq!(service_level(&rig).0, 0);
    assert_eq!(lease_state(&rig, &lease).0, "active");
}

#[test]
fn loi_nghiep_vu_de_lai_dong_denied_hoac_error_va_khong_doi_du_lieu() {
    let rig = rig();
    let u = app_user(&rig, 1);
    let r = send(&rig, &rig.a, "PUT", &format!("/accounts/{}/quota-override", u.aref), json!({"cap_day_seconds": 21601, "reason": "thu vuot tran"}));
    assert_eq!((r.status, err_code(&r).as_str()), (403, "quota_above_admin_limit"));
    assert_eq!(audit_n(&rig, "quota.override_set", "denied"), 1);
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM quota_override"), 0);
    let r = send(&rig, &rig.o, "PUT", "/budget", json!({"budget_day_usd": "5", "budget_month_usd": "20", "expected_version": 9, "reason": "doi tran"}));
    assert_eq!(err_code(&r), "version_conflict");
    assert_eq!(audit_n(&rig, "budget.update", "error"), 1);
    assert_eq!(q1(&rig, "SELECT budget_day_micro_usd FROM spend_cap WHERE id = 1"), 3_000_000);
}

// ---------- han muc ghi de ----------

#[test]
fn han_muc_ghi_de_admin_toi_da_gap_doi_mac_dinh() {
    let rig = rig();
    let u = app_user(&rig, 1);
    let path = format!("/accounts/{}/quota-override", u.aref);
    let day = q1(&rig, "SELECT cap_day_seconds FROM quota_default WHERE id = 1");
    let month = q1(&rig, "SELECT cap_month_seconds FROM quota_default WHERE id = 1");
    let trial = q1(&rig, "SELECT h_trial_seconds FROM quota_default WHERE id = 1");
    assert_eq!((day, month, trial), (10_800, 72_000, 3_600));
    // Dung 2x thi duoc.
    let r = send(&rig, &rig.a, "PUT", &path, json!({"cap_day_seconds": 2 * day, "cap_month_seconds": 2 * month, "trial_seconds": 2 * trial, "reason": "khach quan trong"}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(json_of(&r)["override"]["cap_day_seconds"], 2 * day);
    assert_eq!(q1(&rig, "SELECT set_by_role = 'admin' FROM quota_override"), 1);
    // 2x + 1 thi bi tu choi o tung truong, khong doi dong da co, ghi dong `denied`.
    for (field, v, limit) in [("cap_day_seconds", 2 * day + 1, 2 * day), ("cap_month_seconds", 2 * month + 1, 2 * month), ("trial_seconds", 2 * trial + 1, 2 * trial)] {
        let r = send(&rig, &rig.a, "PUT", &path, json!({field: v, "reason": "thu vuot tran"}));
        assert_eq!((r.status, err_code(&r).as_str()), (403, "quota_above_admin_limit"), "{field}: {}", r.body);
        let j = json_of(&r);
        assert_eq!((j["field"].as_str(), j["limit"].as_i64(), j["requested"].as_i64()), (Some(field), Some(limit), Some(v)));
    }
    assert_eq!(audit_n(&rig, "quota.override_set", "denied"), 3);
    assert_eq!(q1(&rig, "SELECT cap_day_seconds FROM quota_override"), 2 * day);
    assert_eq!(q1(&rig, "SELECT cap_month_seconds FROM quota_override"), 2 * month);
    // Ha xuong thi duoc.
    assert_eq!(send(&rig, &rig.a, "PUT", &path, json!({"cap_day_seconds": 600, "reason": "ha bot lai"})).status, 200);
    // Owner vuot 2x duoc va duoc danh dau `raised`.
    let r = send(&rig, &rig.o, "PUT", &path, json!({"cap_day_seconds": 86_400, "cap_month_seconds": 2_678_400, "reason": "doi tac dac biet"}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(json_of(&r)["override"]["raised"], true);
    assert_eq!(q1(&rig, "SELECT raised_by_role = 'owner' FROM quota_override"), 1);
    // Loi dau vao.
    for bad in [json!({"reason": "khong co gi"}), json!({"cap_day_seconds": -1, "reason": "am"}), json!({"cap_day_seconds": 90_000, "reason": "qua ky thuat"}), json!({"cap_day_seconds": 1.5, "reason": "so thuc"}), json!({"cap_day_seconds": 7200, "cap_month_seconds": 3600, "reason": "thang be hon ngay"}), json!({"cap_day_seconds": 100, "expires_at": "2020-01-01T00:00:00Z", "reason": "da het han"}), json!({"cap_day_seconds": 100, "expires_at": "mai", "reason": "sai dinh dang"})] {
        assert_eq!(send(&rig, &rig.o, "PUT", &path, bad.clone()).status, 400, "{bad}");
    }
    // Xoa ghi de.
    assert_eq!(json_of(&send(&rig, &rig.a, "DELETE", &path, json!({"reason": "het can thiet"})))["result"], "cleared");
    assert_eq!(json_of(&send(&rig, &rig.a, "DELETE", &path, json!({"reason": "het can thiet"})))["result"], "noop");
    assert_eq!(send(&rig, &rig.a, "PUT", "/accounts/ref_khong_co/quota-override", json!({"cap_day_seconds": 1, "reason": "khong co that"})).status, 404);
    // R18 doc lai qua R41 cho thay ghi de.
    assert_eq!(send(&rig, &rig.a, "PUT", &path, json!({"cap_day_seconds": 7200, "reason": "dat lai de doc"})).status, 200);
    let q = read(&rig, &rig.a, &format!("/accounts/{}/quota", u.aref));
    assert_eq!(q["override"]["cap_day_seconds"], 7200);
}

#[test]
fn ghi_de_han_muc_co_hieu_luc_o_phia_app_va_xoa_thi_het() {
    let rig = rig();
    let u = app_user(&rig, 1);
    let path = format!("/accounts/{}/quota-override", u.aref);
    // 0 = chan dung: app khong cap lease moi.
    assert_eq!(send(&rig, &rig.o, "PUT", &path, json!({"cap_day_seconds": 0, "reason": "tam chan dung thu"})).status, 200);
    assert!(rig.svc.start_lease(&u.ctx).is_err(), "han muc ngay = 0 phai chan lease moi");
    assert_eq!(send(&rig, &rig.o, "DELETE", &path, json!({"reason": "mo lai cho dung"})).status, 200);
    assert!(rig.svc.start_lease(&u.ctx).is_ok(), "xoa ghi de thi dung lai han muc mac dinh");
}

// ---------- ngat lease va gioi han AC-AD09.5 ----------

#[test]
fn ngat_lease_ket_thuc_o_server_va_ghi_ro_gioi_han_khong_cat_websocket_soniox() {
    let rig = rig();
    let u = app_user(&rig, 1);
    let lease = lease_id(&rig.svc.start_lease(&u.ctx).unwrap());
    let path = format!("/leases/{lease}/terminate");
    assert_eq!(err_code(&send(&rig, &rig.a, "POST", &path, json!({"reason_code": "khong-co"}))), "invalid_field");
    assert_eq!(err_code(&send(&rig, &rig.a, "POST", &path, json!({"reason_code": "other"}))), "reason_required");
    assert_eq!(send(&rig, &rig.a, "POST", "/leases/L-khong-co/terminate", json!({"reason_code": "abuse"})).status, 404);
    let r = send(&rig, &rig.a, "POST", &path, json!({"reason_code": "cost", "note": "chi qua cao"}));
    assert_eq!(r.status, 200, "{}", r.body);
    let v = json_of(&r);
    assert_eq!(v["result"], "ok");
    // AC-AD09.5: ngat lease KHONG dam bao cat luong Soniox; phan hoi phai noi ro dieu do bang dung cau trong ADR.
    assert_eq!(v["note"], "Ngắt ở server; luồng Soniox đã cấp tự hết hạn tối đa khoảng 61 phút sau lúc cấp");
    assert_eq!(v["note"], LEASE_TERMINATE_NOTE);
    assert_eq!(lease_state(&rig, &lease), ("ended".into(), Some("admin_terminated".into())));
    // Dong audit ghi `soniox_stream_cut:false` de khong ai doc nham la da cat luong.
    let d: String = rig.svc.with_db(|c| c.query_row("SELECT detail_json FROM admin_audit_log WHERE action = 'lease.terminate' AND result = 'ok'", [], |r| r.get(0)).unwrap());
    assert_eq!(serde_json::from_str::<Value>(&d).unwrap()["soniox_stream_cut"], false);
    // Ngat lan hai: noop, van kem ghi chu gioi han.
    let r = send(&rig, &rig.a, "POST", &path, json!({"reason_code": "cost"}));
    assert_eq!((json_of(&r)["result"].as_str(), json_of(&r)["note"].as_str()), (Some("noop"), Some(LEASE_TERMINATE_NOTE)));
    // Tai khoan van dang nhap duoc (chi lease bi ngat).
    assert!(rig.svc.authenticate(&u.token).is_ok());
}

// ---------- dung toan bo ----------

#[test]
fn muc_dung_chan_lease_moi_o_muc_1_chan_them_gia_han_o_muc_2_va_ngat_het_o_muc_3() {
    let rig = rig();
    let u = app_user(&rig, 1);
    let n = app_user(&rig, 2);
    let lease = lease_id(&rig.svc.start_lease(&u.ctx).unwrap());
    let r = send(&rig, &rig.a, "POST", "/service/pause", json!({"level": 1, "reason": "bao tri nhe"}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(json_of(&r)["source"], "manual");
    assert_eq!(service_level(&rig), (1, Some("manual".into()), 0));
    let e = rig.svc.start_lease(&n.ctx).unwrap_err();
    assert_eq!((e.status, e.code), (503, "service_paused"));
    assert!(rig.svc.heartbeat(&u.ctx, &lease, None).is_ok(), "M1 khong cat phien dang chay");
    assert_ne!(rig.svc.renew(&u.ctx, &lease).err().map(|e| e.code.to_string()).as_deref(), Some("service_paused"), "M1 van cho gia han");
    // Muc 2: chan them gia han, phien dang chay van gui nhip.
    assert_eq!(send(&rig, &rig.a, "POST", "/service/pause", json!({"level": 2, "reason": "bao tri nang hon"})).status, 200);
    assert_eq!(rig.svc.renew(&u.ctx, &lease).unwrap_err().code, "service_paused");
    assert!(rig.svc.heartbeat(&u.ctx, &lease, None).is_ok());
    // Ha muc thap hon muc dang co thi 409; cung muc thi noop.
    let r = send(&rig, &rig.a, "POST", "/service/pause", json!({"level": 1, "reason": "ha xuong thu"}));
    assert_eq!((r.status, err_code(&r).as_str()), (409, "already_paused"));
    assert_eq!(json_of(&r)["current_level"], 2);
    assert_eq!(json_of(&send(&rig, &rig.a, "POST", "/service/pause", json!({"level": 2, "reason": "van muc hai"})))["result"], "noop");
    assert_eq!(err_code(&send(&rig, &rig.a, "POST", "/service/pause", json!({"level": 4, "reason": "muc la"}))), "invalid_field");
    assert_eq!(err_code(&send(&rig, &rig.a, "POST", "/service/pause", json!({"level": 0, "reason": "muc khong"}))), "invalid_field");
    // Muc 3: ngat het.
    let r = send(&rig, &rig.o, "POST", "/service/pause", json!({"level": 3, "reason": "su co nghiem trong", "confirm_phrase": PHRASE_PAUSE_HARD}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(json_of(&r)["leases_ended"], 1);
    assert_eq!(lease_state(&rig, &lease), ("ended".into(), Some("admin_terminated".into())));
    // Mo lai bang tay.
    assert_eq!(json_of(&send(&rig, &rig.a, "POST", "/service/resume", json!({"reason": "da xu ly xong"})))["result"], "resumed");
    assert_eq!(service_level(&rig).0, 0);
    assert!(rig.svc.start_lease(&n.ctx).is_ok());
    assert_eq!(json_of(&send(&rig, &rig.a, "POST", "/service/resume", json!({"reason": "da xu ly xong"})))["result"], "noop");
}

#[test]
fn tep_co_khan_cap_van_dang_thi_khong_mo_lai_duoc_tu_dashboard() {
    let dir = std::env::temp_dir().join(format!("rlt-flags-{}-{}", std::process::id(), rlt_account_server::util::random_hex::<4>()));
    std::fs::create_dir_all(&dir).unwrap();
    let rig = rig_with(app_cfg(), Some(dir.clone()));
    assert_eq!(send(&rig, &rig.o, "POST", "/service/pause", json!({"level": 1, "reason": "bao tri nhe"})).status, 200);
    std::fs::write(dir.join("pause.m2"), "").unwrap();
    let r = send(&rig, &rig.o, "POST", "/service/resume", json!({"reason": "thu mo lai"}));
    assert_eq!((r.status, err_code(&r).as_str()), (409, "flag_active"));
    assert_eq!(service_level(&rig).0, 1);
    // Tep co ep muc 2 ngay ca khi CSDL chi o muc 1: app doc muc hieu luc.
    let u = app_user(&rig, 1);
    assert_eq!(rig.svc.start_lease(&u.ctx).unwrap_err().code, "service_paused");
    assert_eq!(read(&rig, &rig.o, "/service")["flags"]["pause_m2"], true);
    std::fs::remove_file(dir.join("pause.m2")).unwrap();
    assert_eq!(send(&rig, &rig.o, "POST", "/service/resume", json!({"reason": "da go tep co"})).status, 200);
}

// ---------- tran chi ----------

#[test]
fn cham_tran_chi_chan_lease_moi_khong_cat_phien_dang_chay_chi_owner_mo_lai_va_blocked_v1_khong_doi() {
    let rig = rig();
    let u = app_user(&rig, 1);
    let n = app_user(&rig, 2);
    let running = lease_id(&rig.svc.start_lease(&u.ctx).unwrap());
    // Chi 2 gio x 0,24 USD = 0,48 USD trong ngay.
    add_usage(&rig, "U1", 3600, D + 100);
    add_usage(&rig, "U2", 3600, D + 4000);
    assert_eq!(read(&rig, &rig.o, "/spend")["today"]["usd_high"].as_f64(), Some(0.48));
    let blocked_before = q1(&rig, "SELECT blocked_v1 FROM service_state WHERE id = 1");
    // Tran ngay 0,40 USD thap hon chi da co: se chan ngay, phai go cum tu.
    let put = |day: &str, month: &str, ver: i64, phrase: Option<&str>| {
        let mut b = json!({"budget_day_usd": day, "budget_month_usd": month, "expected_version": ver, "reason": "doi tran chi"});
        if let Some(p) = phrase {
            b["confirm_phrase"] = json!(p);
        }
        send(&rig, &rig.o, "PUT", "/budget", b)
    };
    let r = put("0.40", "10", 0, None);
    assert_eq!((r.status, err_code(&r).as_str()), (400, "confirm_phrase_mismatch"));
    assert_eq!(put("0.40", "10", 0, Some("chan ngay")).status, 400);
    assert_eq!(q1(&rig, "SELECT version FROM spend_cap WHERE id = 1"), 0);
    let r = put("0.40", "10", 0, Some(PHRASE_BUDGET_BLOCK));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!((json_of(&r)["version"].as_i64(), json_of(&r)["day_usd"].as_f64()), (Some(1), Some(0.4)));
    // Cham 100%: luot quet nen dat M1, chi mot lan.
    rig.admin.sweep();
    assert_eq!(service_level(&rig), (1, Some("budget_day".into()), 1));
    rig.admin.sweep();
    rig.admin.sweep();
    assert_eq!(audit_n(&rig, "service.pause", "ok"), 1, "tu dung chi ghi mot lan");
    let actor: String = rig.svc.with_db(|c| c.query_row("SELECT actor_role FROM admin_audit_log WHERE action = 'service.pause'", [], |r| r.get(0)).unwrap());
    assert_eq!(actor, "system");
    // Lease moi bi chan, phien dang chay KHONG bi cat.
    let e = rig.svc.start_lease(&n.ctx).unwrap_err();
    assert_eq!(e.code, "service_paused");
    assert_eq!(lease_state(&rig, &running).0, "active");
    assert!(rig.svc.heartbeat(&u.ctx, &running, None).is_ok());
    // Admin khong mo lai duoc; owner mo khi con cham tran thi 409.
    let r = send(&rig, &rig.a, "POST", "/service/resume", json!({"reason": "thu mo lai"}));
    assert_eq!((r.status, err_code(&r).as_str()), (403, "forbidden_role"));
    assert_eq!(json_of(&r)["detail"], "budget_pause_owner_only");
    let r = send(&rig, &rig.o, "POST", "/service/resume", json!({"reason": "thu mo lai"}));
    assert_eq!((r.status, err_code(&r).as_str()), (409, "budget_cap_reached"));
    assert_eq!(service_level(&rig).0, 1);
    // Owner nang tran roi moi mo lai duoc. Luot quet khong dat lai khi da duoi tran.
    assert_eq!(put("5", "20", 1, None).status, 200);
    assert_eq!(json_of(&send(&rig, &rig.o, "POST", "/service/resume", json!({"reason": "da nang tran chi"})))["result"], "resumed");
    rig.admin.sweep();
    assert_eq!(service_level(&rig).0, 0);
    assert!(rig.svc.start_lease(&n.ctx).is_ok());
    // blocked_v1 khong bao gio tu doi trong ca qua trinh.
    assert_eq!(q1(&rig, "SELECT blocked_v1 FROM service_state WHERE id = 1"), blocked_before);
}

#[test]
fn cham_tran_thang_dat_nguon_budget_month_va_tran_khong_cao_hon_chi_phai_go_cum_tu() {
    let rig = rig();
    add_usage(&rig, "U1", 3600, D - 3 * 86400);
    add_usage(&rig, "U2", 3600, D - 2 * 86400);
    // Chi thang 0,48 USD, ngay hom nay 0: tran thang 0,48 thi cham ngay (>=), tran ngay van con.
    let r = send(&rig, &rig.o, "PUT", "/budget", json!({"budget_day_usd": "3", "budget_month_usd": "0.48", "expected_version": 0, "reason": "doi tran chi", "confirm_phrase": PHRASE_BUDGET_BLOCK}));
    assert_eq!(r.status, 200, "{}", r.body);
    rig.admin.sweep();
    assert_eq!(service_level(&rig), (1, Some("budget_month".into()), 1));
    // Tran 0 cung phai go cum tu.
    let r = send(&rig, &rig.o, "PUT", "/budget", json!({"budget_day_usd": "0", "budget_month_usd": "50", "expected_version": 1, "reason": "dong bang"}));
    assert_eq!(err_code(&r), "confirm_phrase_mismatch");
}

#[test]
fn tien_te_chi_di_qua_money_va_loi_dau_vao_bi_tu_choi() {
    let rig = rig();
    let put = |b: Value| send(&rig, &rig.o, "PUT", "/budget", b);
    for bad in [json!({"budget_day_usd": "abc", "budget_month_usd": "10", "expected_version": 0, "reason": "doi tran"}), json!({"budget_day_usd": "-1", "budget_month_usd": "10", "expected_version": 0, "reason": "doi tran"}), json!({"budget_day_usd": "1.1234567", "budget_month_usd": "10", "expected_version": 0, "reason": "doi tran"}), json!({"budget_month_usd": "10", "expected_version": 0, "reason": "doi tran"}), json!({"budget_day_usd": "3", "budget_month_usd": "10", "reason": "thieu phien ban"})] {
        assert_eq!(put(bad.clone()).status, 400, "{bad}");
    }
    let r = put(json!({"budget_day_usd": "2.5", "budget_month_usd": "12.345678", "expected_version": 0, "reason": "doi tran"}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(q1(&rig, "SELECT budget_month_micro_usd FROM spend_cap WHERE id = 1"), 12_345_678);
    // Don gia: > 0 va cao >= thap.
    let price = |lo: &str, hi: &str, ver: i64| send(&rig, &rig.o, "PUT", "/pricing", json!({"low_usd_per_hour": lo, "high_usd_per_hour": hi, "expected_version": ver, "reason": "doi don gia"}));
    assert_eq!(price("0", "0.2", 1).status, 400);
    assert_eq!(price("0.3", "0.2", 1).status, 400);
    assert_eq!(price("0.1", "0.3", 0).status, 409);
    let r = price("0.1", "0.3", 1);
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(json_of(&r)["version"], 2);
    // So du ghi tay.
    let note = |b: Value| send(&rig, &rig.o, "PUT", "/balance-note", b);
    assert_eq!(note(json!({"balance_usd": "20", "as_of": "2026-12-08"})).status, 400);
    assert_eq!(note(json!({"balance_usd": "20", "as_of": "2030-01-01T00:00:00Z"})).status, 400);
    let r = note(json!({"balance_usd": "20.5", "as_of": "2026-12-07T08:00:00Z", "note": "nap tay"}));
    assert_eq!(r.status, 200, "{}", r.body);
    let b = read(&rig, &rig.o, "/budget");
    assert_eq!(b["balance_note"]["usd"].as_f64(), Some(20.5));
    assert_eq!(b["pricing"]["high_usd_per_hour"].as_f64(), Some(0.3));
    assert_eq!(audit_n(&rig, "balance.note", "ok"), 1);
}

// ---------- dua dieu kien ----------

#[test]
fn hai_yeu_cau_cung_expected_version_chi_mot_thang() {
    let rig = rig();
    let n = 8;
    let results: Vec<u16> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..n)
            .map(|i| {
                let rig = &rig;
                s.spawn(move || send(rig, &rig.o, "PUT", "/budget", json!({"budget_day_usd": format!("{}", 2 + i), "budget_month_usd": "50", "expected_version": 0, "reason": "dua nhau doi tran"})).status)
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    assert_eq!(results.iter().filter(|s| **s == 200).count(), 1, "{results:?}");
    assert_eq!(results.iter().filter(|s| **s == 409).count(), n - 1, "{results:?}");
    assert_eq!(q1(&rig, "SELECT version FROM spend_cap WHERE id = 1"), 1, "version chi tang mot lan");
    assert_eq!(audit_n(&rig, "budget.update", "ok"), 1);
    assert_eq!(audit_n(&rig, "budget.update", "error"), (n - 1) as i64);
}

#[test]
fn them_allowlist_dong_thoi_cung_email_chi_mot_dong_va_mot_lan_ok() {
    let rig = rig();
    let results: Vec<Value> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..8).map(|_| s.spawn(|| json_of(&send(&rig, &rig.o, "POST", "/allowlist", json!({"email": "Trung@Example.test"}))))).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    assert_eq!(results.iter().filter(|v| v["result"] == "added").count(), 1, "{results:?}");
    assert_eq!(results.iter().filter(|v| v["result"] == "noop").count(), 7, "{results:?}");
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM app_allowlist"), 1);
    assert_eq!(audit_n(&rig, "allowlist.add", "ok"), 1);
    assert_eq!(audit_n(&rig, "allowlist.add", "noop"), 7);
}

#[test]
fn ngat_lease_dua_voi_app_ket_thuc_lease_chi_ket_thuc_mot_lan() {
    let rig = rig();
    let u = app_user(&rig, 1);
    let lease = lease_id(&rig.svc.start_lease(&u.ctx).unwrap());
    rig.clock.advance(120);
    let admin_status = std::thread::scope(|s| {
        let a = s.spawn(|| send(&rig, &rig.o, "POST", &format!("/leases/{lease}/terminate"), json!({"reason_code": "support"})).status);
        // App co the thang hoac thua: ket qua cua no khong quan trong, chi can khong hong so lieu.
        let b = s.spawn(|| rig.svc.end_lease(&u.ctx, &lease, None).is_ok());
        let _ = b.join().unwrap();
        a.join().unwrap()
    });
    assert_eq!(admin_status, 200);
    let (state, reason) = lease_state(&rig, &lease);
    assert_eq!(state, "ended");
    assert!(reason.is_some());
    // Tinh tien khong bi tinh hai lan: so giay da tinh khong vuot qua thoi gian da troi.
    let charged = q1(&rig, &format!("SELECT charged_seconds FROM lease WHERE id = '{lease}'"));
    assert!((0..=3600).contains(&charged), "charged={charged}");
}

// ---------- allowlist ----------

#[test]
fn allowlist_them_xoa_chuan_hoa_va_ap_vao_dang_nhap_that() {
    let rig = rig();
    // Danh sach cau hinh rong va bang rong: ai cung dang nhap duoc.
    assert!(common::login(&rig.svc, "sub-x", "x@example.test", "dev-x").is_ok());
    for bad in [json!({}), json!({"email": "khong-co-a-cong"}), json!({"email": "a@b@c"}), json!({"email": "co khoang@trang.test"})] {
        assert_eq!(send(&rig, &rig.o, "POST", "/allowlist", bad.clone()).status, 400, "{bad}");
    }
    let r = send(&rig, &rig.o, "POST", "/allowlist", json!({"email": "  Nguoi.A@Example.TEST ", "reason": "ban moi"}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!((json_of(&r)["result"].as_str(), json_of(&r)["email"].as_str()), (Some("added"), Some("nguoi.a@example.test")));
    assert_eq!(json_of(&send(&rig, &rig.o, "POST", "/allowlist", json!({"email": "NGUOI.a@example.test"})))["result"], "noop");
    // Co dong trong bang thi chi email trong bang moi vao duoc (khong phan biet hoa thuong).
    let e = common::login(&rig.svc, "sub-y", "y@example.test", "dev-y").unwrap_err();
    assert_eq!((e.status, e.code), (403, "email_not_allowed"));
    assert!(common::login(&rig.svc, "sub-a", "Nguoi.A@example.test", "dev-a").is_ok());
    // Them nguoi thu hai, dang nhap, bat dau lease, roi go: phien va lease bi dong.
    assert_eq!(send(&rig, &rig.o, "POST", "/allowlist", json!({"email": "nguoi.b@example.test"})).status, 200);
    let b = app_user_with(&rig, "sub-b", "nguoi.b@example.test", "dev-b");
    let lease = lease_id(&rig.svc.start_lease(&b.ctx).unwrap());
    let r = send(&rig, &rig.o, "POST", "/allowlist/remove", json!({"email": "NGUOI.B@example.test", "reason": "het hop dong"}));
    assert_eq!(r.status, 200, "{}", r.body);
    let v = json_of(&r);
    assert_eq!((v["sessions_revoked"].as_i64(), v["leases_ended"].as_i64()), (Some(1), Some(1)));
    assert_eq!(lease_state(&rig, &lease), ("ended".into(), Some("allowlist_removed".into())));
    assert!(rig.svc.authenticate(&b.token).is_err());
    assert_eq!(common::login(&rig.svc, "sub-b", "nguoi.b@example.test", "dev-b2").unwrap_err().code, "email_not_allowed");
    // Khong the go dong cuoi, khong the go email khong co, khong tu go minh.
    let r = send(&rig, &rig.o, "POST", "/allowlist/remove", json!({"email": "nguoi.a@example.test"}));
    assert_eq!((r.status, err_code(&r).as_str()), (409, "would_empty_allowlist"));
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM app_allowlist"), 1);
    assert_eq!(send(&rig, &rig.o, "POST", "/allowlist/remove", json!({"email": "khong.co@example.test"})).status, 404);
    assert_eq!(send(&rig, &rig.o, "POST", "/allowlist", json!({"email": OWNER})).status, 200);
    let r = send(&rig, &rig.o, "POST", "/allowlist/remove", json!({"email": OWNER}));
    assert_eq!((r.status, err_code(&r).as_str()), (409, "cannot_remove_self"));
    // Doc lai qua R50.
    let list = read(&rig, &rig.o, "/allowlist");
    assert_eq!(list["items"].as_array().unwrap().len(), 2);
}

fn app_user_with(rig: &Rig, sub: &str, email: &str, dev: &str) -> AppUser {
    let token = common::token(&rig.svc, sub, email, dev);
    let ctx = rig.svc.authenticate(&token).unwrap();
    let aref: String = rig.svc.with_db(|c| c.query_row("SELECT opaque_ref FROM account WHERE id = ?1", [&ctx.account_id], |r| r.get(0)).unwrap());
    AppUser { ctx, aref, token }
}

#[test]
fn allowlist_dau_tien_nap_danh_sach_cau_hinh_de_khong_khoa_het_nguoi_con_lai() {
    let cfg = Config { allowed_emails: vec!["san.co@example.test".into(), "san.hai@example.test".into()], ..app_cfg() };
    let rig = rig_with(cfg, None);
    let r = send(&rig, &rig.o, "POST", "/allowlist", json!({"email": "moi@example.test"}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(json_of(&r)["seeded_from_config"], 2);
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM app_allowlist"), 3);
    assert!(common::login(&rig.svc, "sub-1", "san.co@example.test", "dev-1").is_ok());
}

// ---------- blocked_v1 ----------

#[test]
fn blocked_v1_chi_doi_khi_nguoi_co_quyen_bam_va_luot_quet_khong_dung_den() {
    let dir = std::env::temp_dir().join(format!("rlt-flags-b-{}-{}", std::process::id(), rlt_account_server::util::random_hex::<4>()));
    std::fs::create_dir_all(&dir).unwrap();
    let rig = rig_with(app_cfg(), Some(dir.clone()));
    let db = || q1(&rig, "SELECT blocked_v1 FROM service_state WHERE id = 1");
    assert_eq!(db(), 1);
    // Bat khi da bat: khong doi gi.
    assert_eq!(json_of(&send(&rig, &rig.a, "POST", "/blocked-v1/enable", json!({})))["result"], "noop");
    // Admin khong tat duoc.
    let body = json!({"reason": "da co van ban dong y", "confirm_phrase": PHRASE_BLOCKED_OFF, "soniox_consent_ref": "SONIOX-2026-01"});
    let r = send(&rig, &rig.a, "POST", "/blocked-v1/disable", body.clone());
    assert_eq!((r.status, err_code(&r).as_str()), (403, "forbidden_role"));
    assert_eq!(db(), 1);
    // Luot quet nen va moi thao tac khac khong dung den blocked_v1.
    rig.admin.sweep();
    send(&rig, &rig.o, "POST", "/service/pause", json!({"level": 1, "reason": "thu nghiem"}));
    send(&rig, &rig.o, "POST", "/service/resume", json!({"reason": "thu nghiem"}));
    rig.admin.sweep();
    assert_eq!(db(), 1);
    // Owner tat: ghi nguoi tat va ma dong y.
    let r = send(&rig, &rig.o, "POST", "/blocked-v1/disable", body.clone());
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(json_of(&r)["effective"], false);
    assert_eq!(db(), 0);
    assert_eq!(q1(&rig, "SELECT blocked_set_by IS NOT NULL AND soniox_consent_ref = 'SONIOX-2026-01' FROM service_state WHERE id = 1"), 1);
    assert_eq!(read(&rig, &rig.o, "/blocked-v1")["effective"], false);
    rig.admin.sweep();
    rig.admin.sweep();
    assert_eq!(db(), 0, "luot quet khong tu bat lai");
    assert_eq!(json_of(&send(&rig, &rig.o, "POST", "/blocked-v1/disable", body.clone()))["result"], "noop");
    // Tep co ep bat: dashboard khong tat duoc va luon thay hieu luc la bat.
    assert_eq!(json_of(&send(&rig, &rig.a, "POST", "/blocked-v1/enable", json!({"reason": "bat lai cho chac"})))["result"], "enabled");
    assert_eq!(db(), 1);
    std::fs::write(dir.join("blocked_v1.force"), "").unwrap();
    let r = send(&rig, &rig.o, "POST", "/blocked-v1/disable", body);
    assert_eq!((r.status, err_code(&r).as_str()), (409, "blocked_by_environment"));
    assert_eq!(db(), 1);
    assert_eq!(read(&rig, &rig.o, "/blocked-v1")["file"], true);
}

#[test]
fn bien_moi_truong_ep_blocked_v1_thi_dashboard_khong_tat_duoc() {
    let rig = rig_with(Config { blocked_v1: true, ..app_cfg() }, None);
    let r = send(&rig, &rig.o, "POST", "/blocked-v1/disable", json!({"reason": "da co van ban dong y", "confirm_phrase": PHRASE_BLOCKED_OFF, "soniox_consent_ref": "SONIOX-2026-01"}));
    assert_eq!((r.status, err_code(&r).as_str()), (409, "blocked_by_environment"));
    assert_eq!(q1(&rig, "SELECT blocked_v1 FROM service_state WHERE id = 1"), 1);
    assert_eq!(read(&rig, &rig.o, "/blocked-v1")["env"], true);
}

#[test]
fn khong_co_duong_ma_nao_ngoai_hai_route_owner_admin_tu_doi_blocked_v1() {
    fn walk(dir: &std::path::Path, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    let mut files = vec![];
    walk(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    let writers: Vec<String> = files
        .iter()
        .filter(|p| std::fs::read_to_string(p).unwrap().contains("SET blocked_v1"))
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(writers, vec!["write.rs"], "chi write.rs (R54, R55) duoc ghi blocked_v1");
    let w = std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/admin/write.rs")).unwrap();
    // Ham quet nen khong ghi blocked_v1.
    let sweep_fn = &w[w.find("pub fn evaluate_budget").unwrap()..w.find("fn budget_hit").unwrap()];
    assert!(!sweep_fn.contains("blocked_v1"));
}

// ---------- xuat audit ----------

/// AC-AD16.3 (M9): man nhat ky co o tim `q`; "Xuat CSV theo bo loc" phai loc dung nhu danh sach, khong xuat het.
#[test]
fn m9_xuat_audit_theo_bo_loc_q_giong_danh_sach() {
    let rig = rig();
    let _ = app_user(&rig, 1);
    assert_eq!(send(&rig, &rig.o, "POST", "/service/pause", json!({"level": 1, "reason": "ly do rieng biet zq9x"})).status, 200);
    assert_eq!(send(&rig, &rig.o, "POST", "/allowlist", json!({"email": "khac@example.test"})).status, 200);
    let n_list = |q: &str| read(&rig, &rig.a, &format!("/audit?q={q}"))["total"].as_i64().unwrap();
    let n_csv = |q: &str| {
        let r = send(&rig, &rig.a, "POST", "/audit/export", json!({"format": "csv", "filters": {"q": q}}));
        assert_eq!(r.status, 200, "{}", r.body);
        r.body.split("\r\n").filter(|l| !l.is_empty()).count() as i64 - 1
    };
    assert_eq!(n_list("zq9x"), 1);
    assert_eq!(n_csv("zq9x"), 1, "xuat phai khop danh sach khi loc q");
    assert_eq!(n_csv("khong-co-dong-nao-khop"), 0);
    let r = send(&rig, &rig.a, "POST", "/audit/export", json!({"filters": {"q": "x".repeat(101)}}));
    assert_eq!(r.status, 400);
}

#[test]
fn xuat_audit_csv_tu_ghi_mot_dong_va_chong_cong_thuc() {
    let rig = rig();
    let _ = app_user(&rig, 1);
    assert_eq!(send(&rig, &rig.o, "POST", "/allowlist", json!({"email": "=cmd@example.test"})).status, 200);
    assert_eq!(send(&rig, &rig.o, "POST", "/service/pause", json!({"level": 1, "reason": "thu, co \"dau\" phay"})).status, 200);
    let before = audit_total(&rig);
    let r = send(&rig, &rig.a, "POST", "/audit/export", json!({"format": "csv", "filters": {}}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert!(r.content_type.starts_with("text/csv"), "{}", r.content_type);
    assert!(header_all(&r, "Content-Disposition")[0].contains("attachment"));
    let lines: Vec<&str> = r.body.split("\r\n").filter(|l| !l.is_empty()).collect();
    assert!(lines[0].starts_with("id,at,actor_email,actor_role,action"));
    assert_eq!(lines.len() as i64 - 1, before, "xuat dung so dong dang co luc doc");
    assert!(r.body.contains("'=cmd@example.test"), "o bat dau bang = phai bi vo hieu hoa");
    assert!(r.body.contains("\"thu, co \"\"dau\"\" phay\""), "dau phay va nhay kep phai duoc thoat");
    // Chi them dung mot dong `audit.export`, ghi so dong, khong nam trong tep vua xuat.
    assert_eq!(audit_n(&rig, "audit.export", "ok"), 1);
    assert_eq!(audit_total(&rig), before + 1);
    assert!(!r.body.contains("audit.export"));
    let d: String = rig.svc.with_db(|c| c.query_row("SELECT detail_json FROM admin_audit_log WHERE action = 'audit.export'", [], |r| r.get(0)).unwrap());
    assert_eq!(serde_json::from_str::<Value>(&d).unwrap()["row_count"], before);
    // Bo loc va dau vao.
    let r = send(&rig, &rig.a, "POST", "/audit/export", json!({"format": "csv", "filters": {"action": "service.pause", "result": "ok"}}));
    assert_eq!(r.body.split("\r\n").filter(|l| !l.is_empty()).count(), 2);
    for bad in [json!({"format": "xlsx"}), json!({"filters": {"result": "la"}}), json!({"filters": {"from": "hom-qua"}}), json!({"filters": 3})] {
        assert_eq!(send(&rig, &rig.a, "POST", "/audit/export", bad.clone()).status, 400, "{bad}");
    }
    assert_eq!(send(&rig, &rig.v, "POST", "/audit/export", json!({})).status, 403);
}

// ---------- tach cong ----------

#[test]
fn route_ghi_cua_admin_khong_lo_ra_cong_app_va_nguoc_lai() {
    let rig = rig();
    let u = app_user(&rig, 1);
    let req = |m: &str, p: &str| rlt_account_server::http::Request { method: m.into(), path: p.into(), query: vec![], bearer: None, body: br#"{"reason":"thu nghiem"}"#.to_vec(), peer: None };
    for p in [format!("/admin/api/v1/accounts/{}/lock", u.aref), "/admin/api/v1/service/pause".into(), "/admin/api/v1/budget".into(), "/accounts/x/lock".into(), "/service/pause".into(), "/blocked-v1/disable".into()] {
        for m in ["POST", "PUT", "DELETE"] {
            assert_eq!(rlt_account_server::http::handle(&rig.svc, &req(m, &p)).status, 404, "{m} {p} tren cong app");
        }
    }
    assert_eq!(account_status(&rig, &u.aref), "active");
    for p in ["/v1/lease", "/v1/lease/x/end", "/v1/me"] {
        assert_eq!(rig.admin.handle(AdminRequest::new("POST", p)).status, 404, "{p} tren cong admin");
    }
    let _ = &rig.dir;
}
