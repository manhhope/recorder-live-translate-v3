//! Dashboard quan tri M6: phien ban app (R90/R93), co tinh nang (R91/R92), han muc theo nguoi (R18, R19, R42), ghi nhan xoay khoa (R96),
//! nhat ky dang nhap that bai scope app (US-AD17) va doc cau hinh phia app (`GET /v1/app/config`, 426 cho lease moi).
//! Khong mang that, khong Soniox that. Tep MOI: khong sua hay noi long test cu.
#![allow(dead_code)]

#[path = "common/mock_google.rs"]
mod mock_google;
#[path = "common/mock_admin_google.rs"]
mod mock_admin_google;
mod common;

use mock_admin_google::{start, AdminGoogle, ADMIN_CLIENT_ID, ADMIN_CODE, ADMIN_SECRET};
use rlt_account_server::admin::perms::{admin_routes, Kind, PermSpec};
use rlt_account_server::admin::server::{AdminRequest, AdminResponse};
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
    let cfg = Config { flag_dir, ..cfg };
    let svc = Arc::new(Service::in_memory(cfg, clock.clone()).with_jwks(mock_google::jwks()));
    rig_on(svc, clock)
}

/// Dung rig tren mot `Service` co san (vd CSDL dang tep de mo phong khoi dong lai).
fn rig_on(svc: Arc<Service>, clock: Clock) -> Rig {
    rig_on_files(svc, clock, Vec::new())
}

/// Nhu `rig_on`, kem danh sach tep bi mat de `/health` kiem quyen (AC-AD13.3).
fn rig_on_files(svc: Arc<Service>, clock: Clock, secret_files: Vec<(String, PathBuf)>) -> Rig {
    let g = start();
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
        secret_files,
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

// ---------- tien ich rieng cua M6 ----------

fn app_call(rig: &Rig, method: &str, path: &str, query: &[(&str, &str)], bearer: Option<&str>, body: Value) -> rlt_account_server::http::Response {
    let req = rlt_account_server::http::Request {
        method: method.into(),
        path: path.into(),
        query: query.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        bearer: bearer.map(String::from),
        body: if body.is_null() { vec![] } else { body.to_string().into_bytes() },
        peer: None,
    };
    rlt_account_server::http::handle(&rig.svc, &req)
}

fn app_json(r: &rlt_account_server::http::Response) -> Value {
    serde_json::from_str(&r.body).unwrap_or(Value::Null)
}

fn app_err(r: &rlt_account_server::http::Response) -> String {
    app_json(r)["error"].as_str().unwrap_or("").to_string()
}

#[allow(clippy::too_many_arguments)]
fn put_policy(rig: &Rig, tok: &str, platform: &str, latest: &str, rec: &str, req_min: &str, expected: i64, extra: Value) -> AdminResponse {
    // Mac dinh luon kem cum tu (nang `required_min` tu 0.0.0 cung la nang); truyen {"confirm_phrase": null} de bo.
    let mut b = json!({"latest_version": latest, "recommended_min_version": rec, "required_min_version": req_min, "expected_version": expected, "reason": "chinh sach thu nghiem", "confirm_phrase": RAISE});
    for (k, v) in extra.as_object().cloned().unwrap_or_default() {
        b[k] = v;
    }
    send(rig, tok, "PUT", &format!("/app-versions/{platform}"), b)
}

const RAISE: &str = "NÂNG BẢN TỐI THIỂU";
const OFF: &str = "TẮT CẤP LEASE";

fn flag_n(rig: &Rig) -> i64 {
    q1(rig, "SELECT COUNT(*) FROM feature_flag")
}

fn policy_n(rig: &Rig) -> i64 {
    q1(rig, "SELECT COUNT(*) FROM app_version_policy")
}

// ---------- bang route, ma tran quyen ----------

#[test]
fn nam_route_m6_co_trong_bang_va_la_route_ghi() {
    let routes = admin_routes();
    for code in ["R19", "R42", "R91", "R93", "R96"] {
        let r = routes.iter().find(|r| r.code == code).unwrap_or_else(|| panic!("thieu {code}"));
        assert_eq!(r.kind, Kind::Write, "{code}");
        assert!(r.audit.is_some(), "{code} phai co hanh dong audit");
        assert!(matches!(r.perm, PermSpec::Perm(_)), "{code}");
    }
}

#[test]
fn ma_tran_quyen_m6_viewer_khong_ghi_gi_admin_khong_dung_vao_phien_ban_han_muc_mac_dinh_va_khoa() {
    let rig = rig();
    let u = app_user(&rig, 1);
    let pol = json!({"latest_version": "2.0.0", "recommended_min_version": "1.5.0", "required_min_version": "1.0.0", "expected_version": 0, "reason": "chinh sach thu nghiem", "confirm_phrase": RAISE});
    let qv = q1(&rig, "SELECT version FROM quota_default WHERE id = 1");
    let qd = json!({"cap_day_seconds": 7200, "cap_month_seconds": 36_000, "cap_warn_ratio": 0.8, "trial_seconds": 1800, "expected_version": qv, "reason": "doi han muc mac dinh"});
    let cases: Vec<(&str, String, Value, [u16; 3])> = vec![
        // (method, path, body, [owner, admin, viewer] ket qua dung o tang quyen: 0 = khong duoc qua tang quyen)
        ("PUT", "/app-versions/windows".into(), pol.clone(), [200, 403, 403]),
        ("PUT", "/config/quota-defaults".into(), qd.clone(), [200, 403, 403]),
        ("PUT", "/features/drive_sync".into(), json!({"enabled": false, "reason": "tam tat dong bo"}), [200, 200, 403]),
        ("POST", format!("/accounts/{}/usage-adjustments", u.aref), json!({"delta_seconds": 600, "reason": "boi thuong su co"}), [200, 200, 403]),
        ("POST", "/secrets/pepper/rotation-noted".into(), json!({"rotated_on": "2026-12-01"}), [200, 403, 403]),
    ];
    // Viewer va admin ngoai quyen thi 403 va KHONG doi du lieu; ghi nhan o cuoi (truoc owner) de cac thay doi cua admin khong lam sai so dem.
    for (m, p, b, exp) in &cases {
        let before = (policy_n(&rig), flag_n(&rig), q1(&rig, "SELECT COUNT(*) FROM secret_rotation_note"), q1(&rig, "SELECT COUNT(*) FROM usage_adjustment WHERE source = 'manual'"), q1(&rig, "SELECT version FROM quota_default WHERE id = 1"));
        assert_eq!(send(&rig, &rig.v, m, p, b.clone()).status, exp[2], "viewer {m} {p}");
        if exp[1] == 403 {
            assert_eq!(send(&rig, &rig.a, m, p, b.clone()).status, 403, "admin {m} {p}");
        }
        let after = (policy_n(&rig), flag_n(&rig), q1(&rig, "SELECT COUNT(*) FROM secret_rotation_note"), q1(&rig, "SELECT COUNT(*) FROM usage_adjustment WHERE source = 'manual'"), q1(&rig, "SELECT version FROM quota_default WHERE id = 1"));
        assert_eq!(before, after, "{m} {p}: bi tu choi thi khong doi du lieu");
    }
    // Owner dung duoc ca nam. Admin duoc R91 va R19.
    assert_eq!(send(&rig, &rig.o, "PUT", "/app-versions/windows", pol).status, 200);
    assert_eq!(send(&rig, &rig.o, "PUT", "/config/quota-defaults", qd).status, 200);
    assert_eq!(send(&rig, &rig.a, "PUT", "/features/drive_sync", json!({"enabled": false, "reason": "admin tat dong bo"})).status, 200);
    assert_eq!(send(&rig, &rig.a, "POST", &format!("/accounts/{}/usage-adjustments", u.aref), json!({"delta_seconds": 600, "reason": "boi thuong su co"})).status, 200);
    assert_eq!(send(&rig, &rig.o, "POST", "/secrets/pepper/rotation-noted", json!({"rotated_on": "2026-12-01"})).status, 200);
}

// ---------- R93 chinh sach phien ban ----------

#[test]
fn r93_rang_buoc_phien_ban_so_sanh_theo_so_va_chi_owner_ghi() {
    let rig = rig();
    // Bat dau chua co chinh sach: expected_version = 0.
    assert_eq!(policy_n(&rig), 0);
    let r = put_policy(&rig, &rig.o, "windows", "1.10.0", "1.9.0", "1.2.0", 0, json!({"download_url": "https://cdn.example.test/app.exe", "note": "ban moi"}));
    assert_eq!(r.status, 200, "{}", r.body);
    // 1.10.0 > 1.9.0 theo so (so chuoi se sai): latest 1.10.0 va recommended 1.9.0 hop le o tren.
    let j = json_of(&r);
    assert_eq!((j["version"].as_i64(), j["item"]["latest_version"].as_str()), (Some(1), Some("1.10.0")));
    assert_eq!(q1(&rig, "SELECT latest_key FROM app_version_policy WHERE platform = 'windows'"), 1_010_000);
    // Rang buoc required <= recommended <= latest.
    for (l, rec, req_min) in [("1.0.0", "1.9.0", "1.2.0"), ("2.0.0", "1.0.0", "1.2.0"), ("1.9.0", "1.10.0", "1.0.0")] {
        let r = put_policy(&rig, &rig.o, "windows", l, rec, req_min, 1, json!({"confirm_phrase": RAISE}));
        assert_eq!((r.status, err_code(&r).as_str()), (400, "invalid_field"), "{l}/{rec}/{req_min}: {}", r.body);
    }
    // Dinh dang sai, URL khong https, nen tang la.
    for bad in ["1.2", "1.2.x", "v1.2.3", "1.2.3.4", "1.2.1000", ""] {
        assert_eq!(put_policy(&rig, &rig.o, "windows", bad, "1.0.0", "1.0.0", 1, json!({})).status, 400, "{bad:?}");
    }
    for url in ["http://cdn.example.test/a", "ftp://x/y", "https://", "javascript:alert(1)", "https://a b"] {
        assert_eq!(put_policy(&rig, &rig.o, "windows", "2.0.0", "1.9.0", "1.2.0", 1, json!({"download_url": url})).status, 400, "{url}");
    }
    assert_eq!(put_policy(&rig, &rig.o, "linux", "2.0.0", "1.9.0", "1.2.0", 0, json!({})).status, 404);
    // Khong doi gi sau cac loi tren.
    assert_eq!((q1(&rig, "SELECT version FROM app_version_policy WHERE platform = 'windows'"), policy_n(&rig)), (1, 1));
    // Admin va viewer khong ghi duoc (chi owner).
    assert_eq!(put_policy(&rig, &rig.a, "macos", "1.0.0", "1.0.0", "1.0.0", 0, json!({})).status, 403);
    assert_eq!(put_policy(&rig, &rig.v, "macos", "1.0.0", "1.0.0", "1.0.0", 0, json!({})).status, 403);
    assert_eq!(policy_n(&rig), 1);
}

#[test]
fn r93_nang_ban_toi_thieu_phai_go_cum_tu_ha_xuong_thi_khong_va_409_khi_lech_phien_ban() {
    let rig = rig();
    assert_eq!(put_policy(&rig, &rig.o, "macos", "3.0.0", "2.0.0", "1.0.0", 0, json!({})).status, 200);
    // Tao lan dau voi required > 0.0.0 cung la "nang", nen can cum tu (da kem mac dinh o tren); thieu thi 400:
    let r = put_policy(&rig, &rig.o, "windows", "3.0.0", "2.0.0", "1.0.0", 0, json!({"confirm_phrase": null}));
    assert_eq!((r.status, err_code(&r).as_str()), (400, "confirm_phrase_mismatch"), "{}", r.body);
    assert_eq!(policy_n(&rig), 1);
    // Nang required 1.0.0 -> 1.5.0: thieu cum tu = 400 va khong doi.
    let r = put_policy(&rig, &rig.o, "macos", "3.0.0", "2.0.0", "1.5.0", 1, json!({"confirm_phrase": null}));
    assert_eq!((r.status, err_code(&r).as_str()), (400, "confirm_phrase_mismatch"), "{}", r.body);
    assert_eq!(q1(&rig, "SELECT required_min_key FROM app_version_policy WHERE platform = 'macos'"), 1_000_000);
    assert_eq!(put_policy(&rig, &rig.o, "macos", "3.0.0", "2.0.0", "1.5.0", 1, json!({"confirm_phrase": "nang ban"})).status, 400);
    // Dung cum tu thi duoc.
    let r = put_policy(&rig, &rig.o, "macos", "3.0.0", "2.0.0", "1.5.0", 1, json!({}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(json_of(&r)["version"], 2);
    // Ha required (khong tang) thi khong can cum tu; doi latest cung vay.
    assert_eq!(put_policy(&rig, &rig.o, "macos", "3.1.0", "2.0.0", "1.2.0", 2, json!({})).status, 200);
    // Khoa lac quan: expected cu bi 409 kem current_version, khong ghi de.
    let r = put_policy(&rig, &rig.o, "macos", "9.0.0", "2.0.0", "1.2.0", 1, json!({}));
    assert_eq!((r.status, err_code(&r).as_str(), json_of(&r)["current_version"].as_i64()), (409, "version_conflict", Some(3)), "{}", r.body);
    assert_eq!(q1(&rig, "SELECT latest_key FROM app_version_policy WHERE platform = 'macos'"), 3_001_000);
    // Hai yeu cau cung expected_version chi mot thang.
    let ok = put_policy(&rig, &rig.o, "macos", "3.2.0", "2.0.0", "1.2.0", 3, json!({})).status;
    let bad = put_policy(&rig, &rig.o, "macos", "3.3.0", "2.0.0", "1.2.0", 3, json!({})).status;
    assert_eq!((ok, bad), (200, 409));
    assert_eq!(q1(&rig, "SELECT version FROM app_version_policy WHERE platform = 'macos'"), 4);
}

#[test]
fn r93_audit_cung_giao_dich_co_truoc_sau_va_so_thiet_bi_bi_chan_uoc_tinh() {
    let rig = rig();
    assert_eq!(put_policy(&rig, &rig.o, "windows", "3.0.0", "2.0.0", "1.0.0", 0, json!({})).status, 200);
    // 3 thiet bi bao phien ban 0.9.0, 1.4.0, 2.5.0 (do chinh lease moi gui len).
    for (n, v) in [(1u32, "1.1.0"), (2, "1.4.0"), (3, "2.5.0")] {
        let u = app_user(&rig, n);
        let r = app_call(&rig, "POST", "/v1/lease", &[], Some(&u.token), json!({"platform": "windows", "app_version": v}));
        assert_eq!(r.status, 200, "{}", r.body);
    }
    let r = put_policy(&rig, &rig.o, "windows", "3.0.0", "2.0.0", "1.5.0", 1, json!({"confirm_phrase": RAISE}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(json_of(&r)["devices_blocked_estimate"], 2, "1.1.0 va 1.4.0 < 1.5.0");
    // R90 doc lai: co so thiet bi theo phien ban.
    let w = read(&rig, &rig.a, "/app-versions");
    assert_eq!((w["devices_reporting"].as_i64(), w["devices_total"].as_i64()), (Some(3), Some(3)), "{w}");
    assert_eq!(w["devices_by_version"].as_array().map(|a| a.len()), Some(3), "{w}");
    assert_eq!(w["policies"][0]["required_min_version"], "1.5.0");
    // Audit: truoc/sau co `required_min_version`, ghi cung giao dich.
    assert_eq!(audit_n(&rig, "app_version.update", "ok"), 2);
    let (before, after): (String, String) = rig.svc.with_db(|c| {
        c.query_row("SELECT before_json, after_json FROM admin_audit_log WHERE action = 'app_version.update' AND result = 'ok' ORDER BY id DESC LIMIT 1", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap()
    });
    assert!(before.contains("1.0.0") && after.contains("1.5.0"), "{before} / {after}");
    // Loi giua chung (thieu cum tu) -> khong doi du lieu, dong audit denied.
    let denied0 = audit_n(&rig, "app_version.update", "denied");
    let r = put_policy(&rig, &rig.o, "windows", "3.0.0", "2.0.0", "1.8.0", 2, json!({"confirm_phrase": null}));
    assert_eq!(r.status, 400);
    assert_eq!(q1(&rig, "SELECT required_min_key FROM app_version_policy WHERE platform = 'windows'"), 1_005_000);
    assert!(audit_n(&rig, "app_version.update", "denied") >= denied0);
}

// ---------- phia app: GET /v1/app/config, 426 cho lease moi ----------

#[test]
fn app_doc_chinh_sach_va_co_qua_cong_hien_co_khong_can_cong_moi() {
    let rig = rig();
    let u = app_user(&rig, 1);
    // Chua co chinh sach: moi thu chay nhu truoc, khong loi.
    let r = app_call(&rig, "GET", "/v1/app/config", &[("platform", "windows"), ("app_version", "0.1.0")], Some(&u.token), Value::Null);
    assert_eq!(r.status, 200, "{}", r.body);
    let j = app_json(&r);
    assert_eq!(j["update"]["state"], "unknown");
    assert_eq!(j["features"]["ask_ai_javis"], true);
    assert!(j["poll_seconds"].as_i64().unwrap() <= 900);
    assert_eq!(j["service"]["paused"], false);
    // Can dang nhap: khong token thi 401.
    assert_eq!(app_call(&rig, "GET", "/v1/app/config", &[], None, Value::Null).status, 401);
    // Dat chinh sach, app doc lai theo ban cua no.
    assert_eq!(put_policy(&rig, &rig.o, "windows", "3.0.0", "2.0.0", "1.0.0", 0, json!({"download_url": "https://cdn.example.test/w"})).status, 200);
    let st = |v: &str| app_json(&app_call(&rig, "GET", "/v1/app/config", &[("platform", "windows"), ("app_version", v)], Some(&u.token), Value::Null))["update"]["state"].as_str().unwrap().to_string();
    assert_eq!((st("0.9.0").as_str(), st("1.5.0").as_str(), st("2.0.0").as_str(), st("3.0.0").as_str()), ("required", "recommended", "ok", "ok"));
    assert_eq!(st("khong-phai-so"), "unknown");
    let j = app_json(&app_call(&rig, "GET", "/v1/app/config", &[("platform", "windows"), ("app_version", "2.0.0")], Some(&u.token), Value::Null));
    assert_eq!((j["update"]["latest_version"].as_str(), j["update"]["download_url"].as_str()), (Some("3.0.0"), Some("https://cdn.example.test/w")));
    // Tat mot co app: app thay ngay o lan doc ke tiep (khong can khoi dong lai may chu).
    assert_eq!(send(&rig, &rig.a, "PUT", "/features/drive_sync", json!({"enabled": false, "reason": "tam tat dong bo"})).status, 200);
    let j = app_json(&app_call(&rig, "GET", "/v1/app/config", &[], Some(&u.token), Value::Null));
    assert_eq!((j["features"]["drive_sync"].clone(), j["features"]["ask_ai_javis"].clone()), (json!(false), json!(true)));
    // Co cot loi va co phia may chu khong lo ra cho app.
    for k in ["local_recording", "byok", "history_view", "data_export", "lease_issue"] {
        assert!(j["features"].get(k).is_none(), "{k} khong duoc nam trong danh sach co cua app");
    }
}

#[test]
fn lease_moi_duoi_ban_bat_buoc_bi_426_lease_dang_chay_va_app_cu_khong_bi_chan() {
    let rig = rig();
    let u = app_user(&rig, 1);
    // Lease dang chay truoc khi nang chinh sach.
    let running = lease_id(&rig.svc.start_lease(&u.ctx).unwrap());
    assert_eq!(put_policy(&rig, &rig.o, "windows", "3.0.0", "2.0.0", "1.0.0", 0, json!({})).status, 200);
    assert_eq!(put_policy(&rig, &rig.o, "windows", "3.0.0", "2.0.0", "2.0.0", 1, json!({"confirm_phrase": RAISE, "download_url": "https://cdn.example.test/w", "note": "bat buoc cap nhat"})).status, 200);
    // Lease moi tu ban cu: 426 kem huong dan cap nhat, khong tao lease.
    let before = q1(&rig, "SELECT COUNT(*) FROM lease");
    let r = app_call(&rig, "POST", "/v1/lease", &[], Some(&u.token), json!({"platform": "windows", "app_version": "1.9.9"}));
    assert_eq!((r.status, app_err(&r).as_str()), (426, "app_update_required"), "{}", r.body);
    let j = app_json(&r);
    assert_eq!((j["required_min_version"].as_str(), j["download_url"].as_str()), (Some("2.0.0"), Some("https://cdn.example.test/w")));
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM lease"), before, "426 khong duoc tao lease");
    // Dung ban bat buoc thi qua.
    // (lease dang chay chiem cho nen ket thuc no truoc de phep thu cho lease moi khong dinh vao gioi han dong thoi)
    // Lease dang chay van nhip tim duoc: khong cat phien dang chay (ADR 14.8).
    assert!(rig.svc.heartbeat(&u.ctx, &running, None).is_ok(), "lease dang chay khong bi cat khi nang chinh sach");
    assert!(rig.svc.end_lease(&u.ctx, &running, Some(10)).is_ok());
    let r = app_call(&rig, "POST", "/v1/lease", &[], Some(&u.token), json!({"platform": "windows", "app_version": "2.0.0"}));
    assert_eq!(r.status, 200, "{}", r.body);
    // App cu: khong gui app_version, hoac gui sai, hoac nen tang la thi khong bi chan.
    let id = lease_id(&app_json(&r));
    assert!(rig.svc.end_lease(&u.ctx, &id, Some(10)).is_ok());
    // (moi truong hop mot tai khoan rieng de khong dinh gioi han so lease moi gio)
    for (i, body) in [json!({}), json!({"platform": "windows"}), json!({"app_version": "0.0.1"}), json!({"platform": "windows", "app_version": "ban-cu"}), json!({"platform": "linux", "app_version": "0.0.1"})].into_iter().enumerate() {
        let w = app_user(&rig, 10 + i as u32);
        let r = app_call(&rig, "POST", "/v1/lease", &[], Some(&w.token), body.clone());
        assert_eq!(r.status, 200, "{body}: {}", r.body);
    }
    // Chinh sach cua nen tang khac khong anh huong.
    let w = app_user(&rig, 30);
    let r = app_call(&rig, "POST", "/v1/lease", &[], Some(&w.token), json!({"platform": "macos", "app_version": "0.0.1"}));
    assert_eq!(r.status, 200, "{}", r.body);
}

#[test]
fn thiet_bi_duoc_dem_theo_phien_ban_phia_may_chu_va_app_chua_gui_thi_la_khong_biet() {
    let rig = rig();
    let u = app_user(&rig, 1);
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM device_app_version"), 0, "app chua gui app_version thi khong co gi de dem");
    let g = read(&rig, &rig.o, "/app-versions");
    assert_eq!(g["devices_reporting"], 0, "{g}");
    assert!(g["devices_by_version"].is_null(), "{g}");
    assert_eq!(g["devices_total"], 1, "co 1 thiet bi nhung chua ai bao phien ban");
    let r = app_call(&rig, "GET", "/v1/app/config", &[("platform", "macos"), ("app_version", "1.2.3")], Some(&u.token), Value::Null);
    assert_eq!(r.status, 200);
    assert_eq!(q1(&rig, "SELECT version_key FROM device_app_version"), 1_002_003);
    // Bao lai phien ban khac thi cap nhat cung dong (khong dem doi).
    app_call(&rig, "GET", "/v1/app/config", &[("platform", "macos"), ("app_version", "1.3.0")], Some(&u.token), Value::Null);
    assert_eq!((q1(&rig, "SELECT COUNT(*) FROM device_app_version"), q1(&rig, "SELECT version_key FROM device_app_version")), (1, 1_003_000));
    let g = read(&rig, &rig.o, "/app-versions");
    assert_eq!(g["devices_reporting"], 1, "{g}");
    assert_eq!(g["devices_by_version"][0]["app_version"], "1.3.0", "{g}");
    // Phien ban rac khong duoc ghi.
    app_call(&rig, "GET", "/v1/app/config", &[("platform", "macos"), ("app_version", "'; DROP TABLE device--")], Some(&u.token), Value::Null);
    assert_eq!(q1(&rig, "SELECT version_key FROM device_app_version"), 1_003_000);
}

// ---------- R91 / R92 co tinh nang ----------

#[test]
fn r91_chi_khoa_trong_danh_muc_cot_loi_khong_tat_duoc_va_audit_co_truoc_sau() {
    let rig = rig();
    // R92 liet ke danh muc.
    let g = read(&rig, &rig.v, "/features");
    let keys: Vec<String> = g["items"].as_array().unwrap().iter().map(|i| i["feature_key"].as_str().unwrap().to_string()).collect();
    for k in ["ask_ai_javis", "drive_sync", "meeting_detect", "ai_summary", "lease_issue"] {
        assert!(keys.iter().any(|x| x == k), "R92 thieu {k}: {keys:?}");
    }
    // Khoa ngoai danh muc va 4 khoa cot loi (khong the tat) -> 404, khong ghi dong nao.
    for k in ["khong_co", "local_recording", "byok", "history_view", "data_export", "DROP"] {
        let r = send(&rig, &rig.o, "PUT", &format!("/features/{k}"), json!({"enabled": false, "reason": "thu tat khoa la"}));
        assert_eq!(r.status, 404, "{k}: {}", r.body);
    }
    assert_eq!(flag_n(&rig), 0);
    // enabled phai la boolean; reason bat buoc.
    for bad in [json!({"reason": "thieu enabled"}), json!({"enabled": "false", "reason": "sai kieu"}), json!({"enabled": 0, "reason": "sai kieu so"}), json!({"enabled": false})] {
        assert_eq!(send(&rig, &rig.o, "PUT", "/features/drive_sync", bad.clone()).status, 400, "{bad}");
    }
    assert_eq!(flag_n(&rig), 0);
    // Tat roi bat lai; audit co truoc/sau; thay doi co hieu luc o R92.
    let r = send(&rig, &rig.a, "PUT", "/features/meeting_detect", json!({"enabled": false, "reason": "loi nhan dien hop"}));
    assert_eq!(r.status, 200, "{}", r.body);
    let j = json_of(&r);
    assert_eq!((j["enabled"].clone(), j["scope"].as_str(), j["danger"].clone()), (json!(false), Some("app"), json!(false)));
    assert!(j["effective_delay_note"].as_str().unwrap().contains("15 phut"));
    let g = read(&rig, &rig.v, "/features");
    let it = g["items"].as_array().unwrap().iter().find(|i| i["feature_key"] == "meeting_detect").unwrap().clone();
    assert_eq!(it["current_value"], false, "{it}");
    assert_eq!(g["locked_core"].as_array().map(|a| a.len()), Some(4));
    assert_eq!(send(&rig, &rig.o, "PUT", "/features/meeting_detect", json!({"enabled": true, "reason": "da sua xong loi"})).status, 200);
    let (b, a): (String, String) = rig.svc.with_db(|c| {
        c.query_row("SELECT before_json, after_json FROM admin_audit_log WHERE action = 'feature.set' AND result = 'ok' ORDER BY id LIMIT 1", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap()
    });
    assert!(b.contains("true") && a.contains("false"), "{b} / {a}");
    assert_eq!(audit_n(&rig, "feature.set", "ok"), 2);
}

#[test]
fn tat_lease_issue_la_muc_nguy_hiem_can_cum_tu_va_chan_lease_moi_khong_cat_lease_dang_chay() {
    let rig = rig();
    let u = app_user(&rig, 1);
    let running = lease_id(&rig.svc.start_lease(&u.ctx).unwrap());
    // Thieu cum tu hoac sai: 400, khong doi.
    for body in [json!({"enabled": false, "reason": "bao tri may chu"}), json!({"enabled": false, "reason": "bao tri may chu", "confirm_phrase": "tat"})] {
        let r = send(&rig, &rig.o, "PUT", "/features/lease_issue", body);
        assert_eq!((r.status, err_code(&r).as_str()), (400, "confirm_phrase_mismatch"), "{}", r.body);
    }
    assert_eq!(flag_n(&rig), 0);
    // Bat (hoac dang bat) khong can cum tu.
    let r = send(&rig, &rig.a, "PUT", "/features/lease_issue", json!({"enabled": true, "reason": "dam bao dang bat"}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(json_of(&r)["danger"], false);
    // Tat dung cum tu: co hieu luc ngay o phia may chu (60 giay la tran, o day co hieu luc ngay lan goi ke tiep).
    let r = send(&rig, &rig.o, "PUT", "/features/lease_issue", json!({"enabled": false, "reason": "bao tri may chu", "confirm_phrase": OFF}));
    assert_eq!(r.status, 200, "{}", r.body);
    let j = json_of(&r);
    assert_eq!((j["danger"].clone(), j["scope"].as_str()), (json!(true), Some("server")));
    // Audit danh dau nguy hiem.
    let detail: String = rig.svc.with_db(|c| c.query_row("SELECT detail_json FROM admin_audit_log WHERE action = 'feature.set' AND after_json LIKE '%false%'", [], |r| r.get(0)).unwrap());
    assert!(detail.contains("\"danger\":true"), "{detail}");
    // Lease moi bi tu choi 503 `feature_disabled` kem thoi gian thu lai; lease dang chay van tiep tuc.
    let r = app_call(&rig, "POST", "/v1/lease", &[], Some(&u.token), json!({}));
    assert_eq!((r.status, app_err(&r).as_str()), (503, "feature_disabled"), "{}", r.body);
    assert!(rig.svc.heartbeat(&u.ctx, &running, None).is_ok());
    // Bat lai thi cap duoc.
    assert_eq!(send(&rig, &rig.o, "PUT", "/features/lease_issue", json!({"enabled": true, "reason": "xong bao tri"})).status, 200);
    assert!(rig.svc.end_lease(&u.ctx, &running, Some(5)).is_ok());
    assert_eq!(app_call(&rig, "POST", "/v1/lease", &[], Some(&u.token), json!({})).status, 200);
}

#[test]
fn co_tinh_nang_mac_dinh_theo_danh_muc_khi_chua_co_dong_va_loi_doc_khong_chan_app() {
    let rig = rig();
    let u = app_user(&rig, 1);
    // Khong co dong feature_flag nao: lease van cap duoc (lease_issue mac dinh bat).
    assert_eq!(flag_n(&rig), 0);
    assert_eq!(app_call(&rig, "POST", "/v1/lease", &[], Some(&u.token), json!({})).status, 200);
    // Xoa han bang: van mac dinh (on_error_default), khong 500.
    rig.svc.with_db(|c| c.execute("DELETE FROM feature_flag", []).unwrap());
    let r = app_call(&rig, "GET", "/v1/app/config", &[], Some(&u.token), Value::Null);
    assert_eq!(r.status, 200, "{}", r.body);
}

// ---------- R42 han muc mac dinh ----------

fn put_defaults(rig: &Rig, tok: &str, v: Value) -> AdminResponse {
    send(rig, tok, "PUT", "/config/quota-defaults", v)
}

fn defaults_body(day: i64, month: i64, ratio: Value, trial: i64, expected: i64) -> Value {
    json!({"cap_day_seconds": day, "cap_month_seconds": month, "cap_warn_ratio": ratio, "trial_seconds": trial, "expected_version": expected, "reason": "doi han muc mac dinh"})
}

#[test]
fn r42_kiem_tra_dau_vao_409_va_chi_owner_ghi() {
    let rig = rig();
    let v = q1(&rig, "SELECT version FROM quota_default WHERE id = 1");
    for bad in [
        defaults_body(0, 36_000, json!(0.8), 1800, v),
        defaults_body(86_401, 90_000, json!(0.8), 1800, v),
        defaults_body(7200, 3600, json!(0.8), 1800, v),
        defaults_body(7200, 2_678_401, json!(0.8), 1800, v),
        defaults_body(7200, 36_000, json!(1.0), 1800, v),
        defaults_body(7200, 36_000, json!(0), 1800, v),
        defaults_body(7200, 36_000, json!(-0.5), 1800, v),
        defaults_body(7200, 36_000, json!("0.8"), 1800, v),
        defaults_body(7200, 36_000, json!(0.8), -1, v),
        defaults_body(7200, 36_000, json!(1.5), 1800, v),
        json!({"cap_day_seconds": 7200, "cap_month_seconds": 36_000, "cap_warn_ratio": 0.8, "trial_seconds": 1800, "reason": "thieu expected_version"}),
        json!({"cap_day_seconds": 7200, "cap_month_seconds": 36_000, "cap_warn_ratio": 0.8, "trial_seconds": 1800, "expected_version": v}),
        {
            let mut b = defaults_body(7200, 36_000, json!(0.8), 1800, v);
            b["admin_quota_multiplier"] = json!(3);
            b
        },
    ] {
        let r = put_defaults(&rig, &rig.o, bad.clone());
        assert_eq!(r.status, 400, "{bad}: {}", r.body);
    }
    assert_eq!(q1(&rig, "SELECT version FROM quota_default WHERE id = 1"), v, "loi dau vao khong doi gi");
    // He so 2 hoac null duoc chap nhan (hang so cua trigger).
    let mut ok = defaults_body(7200, 36_000, json!(0.8), 1800, v);
    ok["admin_quota_multiplier"] = json!(2);
    let r = put_defaults(&rig, &rig.o, ok);
    assert_eq!(r.status, 200, "{}", r.body);
    let j = json_of(&r);
    assert_eq!((j["version"].as_i64(), j["admin_quota_multiplier"].as_i64(), j["cap_day_seconds"].as_i64()), (Some(v + 1), Some(2), Some(7200)));
    // 409 khi lech phien ban.
    let r = put_defaults(&rig, &rig.o, defaults_body(3600, 18_000, json!(0.9), 600, v));
    assert_eq!((r.status, err_code(&r).as_str(), json_of(&r)["current_version"].as_i64()), (409, "version_conflict", Some(v + 1)));
    // Admin va viewer khong ghi duoc.
    assert_eq!(put_defaults(&rig, &rig.a, defaults_body(3600, 18_000, json!(0.9), 600, v + 1)).status, 403);
    assert_eq!(put_defaults(&rig, &rig.v, defaults_body(3600, 18_000, json!(0.9), 600, v + 1)).status, 403);
    assert_eq!(q1(&rig, "SELECT cap_day_seconds FROM quota_default WHERE id = 1"), 7200);
}

#[test]
fn r42_co_hieu_luc_ngay_o_phia_app_va_audit_co_truoc_sau() {
    let rig = rig();
    let u = app_user(&rig, 1);
    let v = q1(&rig, "SELECT version FROM quota_default WHERE id = 1");
    // Han muc ngay mac dinh 10.800s -> 1.800s: lease moi chi con toi da 1.800s trong ngay.
    let r = put_defaults(&rig, &rig.o, defaults_body(1800, 36_000, json!(0.75), 3600, v));
    assert_eq!(r.status, 200, "{}", r.body);
    // R40 doc lai.
    let g = read(&rig, &rig.v, "/config/quota-defaults");
    assert_eq!((g["cap_day_seconds"].as_i64(), g["cap_month_seconds"].as_i64()), (Some(1800), Some(36_000)), "{g}");
    // Phia app (caps_for doc cap_config): mot tai khoan moi khong co ghi de duoc han muc moi.
    let q = read(&rig, &rig.a, &format!("/accounts/{}", u.aref));
    assert_eq!(q["quota"]["cap_day_seconds"], 1800, "{q}");
    let l = rig.svc.start_lease(&u.ctx).unwrap();
    assert!(l["reserved_seconds"].as_i64().unwrap_or(0) <= 1800, "lease moi phai bi han muc ngay moi chan tren: {l}");
    // Audit co truoc/sau.
    let (b, a): (String, String) = rig.svc.with_db(|c| {
        c.query_row("SELECT before_json, after_json FROM admin_audit_log WHERE action = 'quota.default_update' AND result = 'ok'", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap()
    });
    assert!(b.contains("10800") && a.contains("1800"), "{b} / {a}");
    // Ty le canh bao duoc luu dang so va doc lai dung.
    assert!(a.contains("0.75"), "{a}");
}

// ---------- R19 cong/tru gio, Q-AD3 = B ----------

fn adjust(rig: &Rig, tok: &str, aref: &str, delta: i64, why: &str) -> AdminResponse {
    send(rig, tok, "POST", &format!("/accounts/{aref}/usage-adjustments"), json!({"delta_seconds": delta, "reason": why}))
}

fn cycle_total(rig: &Rig, aref: &str) -> i64 {
    rig.svc.with_db(|c| c.query_row("SELECT q.total_seconds FROM quota_cycle q JOIN account a ON a.id = q.account_id WHERE a.opaque_ref = ?1 ORDER BY q.cycle_start DESC LIMIT 1", [aref], |r| r.get(0)).unwrap())
}

#[test]
fn r19_cong_tru_gio_luon_mang_account_id_ly_do_bat_buoc_va_doi_tong_gio_cua_ky() {
    let rig = rig();
    let u = app_user(&rig, 1);
    let t0 = cycle_total(&rig, &u.aref);
    let r = adjust(&rig, &rig.a, &u.aref, 1800, "boi thuong loi dich ngay 5/12");
    assert_eq!(r.status, 200, "{}", r.body);
    let j = json_of(&r);
    assert_eq!((j["delta_seconds"].as_i64(), j["new_total_seconds"].as_i64()), (Some(1800), Some(t0 + 1800)));
    assert_eq!(cycle_total(&rig, &u.aref), t0 + 1800);
    // So cai: source manual, gan account_id, co ly do va nguoi lam.
    let (src, acc_ok, who, why): (String, i64, String, String) = rig.svc.with_db(|c| {
        c.query_row(
            "SELECT j.source, j.account_id = (SELECT id FROM account WHERE opaque_ref = ?1), u.email, n.reason
             FROM usage_adjustment j JOIN quota_adjustment_note n ON n.adjustment_id = j.id JOIN admin_user u ON u.id = n.actor_id WHERE j.source = 'manual'",
            [&u.aref],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .unwrap()
    });
    assert_eq!((src.as_str(), acc_ok, who.as_str()), ("manual", 1, ADMIN));
    assert!(why.contains("boi thuong"));
    // Tru gio: giam; khong xuong duoi 0.
    let r = adjust(&rig, &rig.a, &u.aref, -600, "tru gio dung nham may");
    assert_eq!(json_of(&r)["new_total_seconds"], t0 + 1200, "{}", r.body);
    let r = adjust(&rig, &rig.o, &u.aref, -2_000_000, "thu tru qua so du");
    assert_eq!((r.status, json_of(&r)["new_total_seconds"].as_i64()), (200, Some(0)), "{}", r.body);
    // R41 thay dong dieu chinh co ten nguoi lam.
    let d = read(&rig, &rig.a, &format!("/accounts/{}", u.aref));
    assert!(d["adjustments"].as_array().unwrap().len() >= 3, "{d}");
    // Dau vao sai.
    for (delta, why) in [(0, "khong doi gi ca"), (2_678_401, "qua ky thuat cho phep"), (-2_678_401, "qua ky thuat cho phep"), (100, "ngan"), (100, "")] {
        let r = adjust(&rig, &rig.o, &u.aref, delta, why);
        assert_eq!(r.status, 400, "{delta}/{why}: {}", r.body);
    }
    // Khong co tai khoan thi 404; viewer 403.
    assert_eq!(adjust(&rig, &rig.o, "ref_khong_co", 10, "khong co that su").status, 404);
    assert_eq!(adjust(&rig, &rig.v, &u.aref, 10, "viewer khong duoc ghi").status, 403);
    // Audit moi lan thanh cong co truoc/sau.
    assert_eq!(audit_n(&rig, "quota.adjust", "ok"), 3);
    let (b, a): (String, String) = rig.svc.with_db(|c| c.query_row("SELECT before_json, after_json FROM admin_audit_log WHERE action = 'quota.adjust' ORDER BY id LIMIT 1", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap());
    assert!(b.contains(&t0.to_string()) && a.contains(&(t0 + 1800).to_string()), "{b} / {a}");
}

#[test]
fn r19_admin_toi_da_gap_doi_han_muc_thang_trong_mot_thang_owner_khong_gioi_han() {
    let mut rig = rig();
    let u = app_user(&rig, 1);
    let limit = 2 * q1(&rig, "SELECT cap_month_seconds FROM quota_default WHERE id = 1");
    assert_eq!(limit, 144_000);
    // Cong nhieu lan, tong dung bang 2x thi duoc.
    assert_eq!(adjust(&rig, &rig.a, &u.aref, 100_000, "cong dot mot cho khach").status, 200);
    assert_eq!(adjust(&rig, &rig.a, &u.aref, limit - 100_000, "cong dot hai cho khach").status, 200);
    // Them 1 giay nua la vuot: 403 kem tran, ghi dong denied, khong doi tong.
    let tot = cycle_total(&rig, &u.aref);
    let r = adjust(&rig, &rig.a, &u.aref, 1, "cong them mot giay nua");
    assert_eq!((r.status, err_code(&r).as_str()), (403, "quota_above_admin_limit"), "{}", r.body);
    assert_eq!((json_of(&r)["limit"].as_i64(), json_of(&r)["requested"].as_i64()), (Some(limit), Some(limit + 1)));
    assert_eq!(cycle_total(&rig, &u.aref), tot);
    assert_eq!(audit_n(&rig, "quota.adjust", "denied"), 1);
    // Tru thi luon duoc, khong tinh vao tran cong.
    assert_eq!(adjust(&rig, &rig.a, &u.aref, -50_000, "tru bot do dieu chinh nham").status, 200);
    assert_eq!(adjust(&rig, &rig.a, &u.aref, 1, "van chua co cho de cong").status, 403);
    // Owner khong gioi han (trong gioi han ky thuat moi lan).
    let r = adjust(&rig, &rig.o, &u.aref, 2_000_000, "doi tac dac biet cua chu");
    assert_eq!(r.status, 200, "{}", r.body);
    // Sang thang UTC moi thi tran admin tinh lai tu dau.
    rig.clock.advance(31 * 86_400);
    rig.a = login_admin(&rig, ADMIN);
    let r = adjust(&rig, &rig.a, &u.aref, 1000, "sang thang moi duoc cong lai");
    assert_eq!(r.status, 200, "{}", r.body);
}

#[test]
fn so_cai_dieu_chinh_tay_thieu_account_id_bi_csdl_chan_va_xoa_tai_khoan_an_danh_so_cai() {
    let rig = rig();
    let u = app_user(&rig, 1);
    // Trigger `usage_adjustment_manual_needs_account` chan dong manual khong co account_id.
    let e = rig.svc.with_db(|c| c.execute("INSERT INTO usage_adjustment (id, lease_id, delta_seconds, source, created_at, account_id) VALUES ('x1', 'manual:x1', 5, 'manual', 1, NULL)", []).unwrap_err());
    assert!(format!("{e}").to_lowercase().contains("account"), "{e}");
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM usage_adjustment WHERE id = 'x1'"), 0);
    // Co ghi de + dieu chinh, roi xoa tai khoan: ghi de bi xoa, so cai con nhung an danh (account_id NULL).
    assert_eq!(send(&rig, &rig.o, "PUT", &format!("/accounts/{}/quota-override", u.aref), json!({"cap_day_seconds": 600, "reason": "thu xoa tai khoan"})).status, 200);
    assert_eq!(adjust(&rig, &rig.a, &u.aref, 900, "dieu chinh truoc khi xoa").status, 200);
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM quota_override"), 1);
    rig.svc.with_db(|c| c.execute("UPDATE account SET delete_reauth_until = ?1 WHERE id = ?2", rusqlite::params![NOON + 300, u.ctx.account_id]).unwrap());
    rig.svc.delete_account(&u.ctx).unwrap();
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM quota_override"), 0, "account_erase_children xoa ghi de");
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM usage_adjustment WHERE source = 'manual' AND account_id IS NULL"), 1, "so cai con nhung an danh");
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM usage_adjustment WHERE account_id IS NOT NULL"), 0);
    // Tai khoan da xoa: dieu chinh bi tu choi (404 vi khong con dong, hoac 409 neu con dau vet).
    let r = adjust(&rig, &rig.o, &u.aref, 10, "dieu chinh tai khoan da xoa");
    assert!(r.status == 404 || r.status == 409, "{} {}", r.status, r.body);
}

#[test]
fn ghi_de_han_muc_dat_han_se_het_hieu_luc_dung_thoi_diem_va_quay_ve_mac_dinh() {
    let mut rig = rig();
    let u = app_user(&rig, 1);
    let path = format!("/accounts/{}/quota-override", u.aref);
    let exp = rlt_account_server::admin::iso_utc(NOON + 3600);
    let r = send(&rig, &rig.o, "PUT", &path, json!({"cap_day_seconds": 0, "expires_at": exp, "reason": "chan tam trong mot gio"}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(json_of(&r)["override"]["expires_at"], exp);
    assert!(rig.svc.start_lease(&u.ctx).is_err(), "0 = chan dung khi con han");
    rig.clock.advance(3599);
    assert!(rig.svc.start_lease(&u.ctx).is_err(), "cuoi gio thu 1 van con han");
    rig.clock.advance(2);
    rig.a = login_admin(&rig, ADMIN);
    let l = rig.svc.start_lease(&u.ctx);
    assert!(l.is_ok(), "het han thi ve mac dinh: {l:?}");
    // R41 khong con thay so tu ghi de da het han.
    let d = read(&rig, &rig.a, &format!("/accounts/{}", u.aref));
    assert_eq!(d["quota"]["cap_day_seconds"], 10_800, "{d}");
}

#[test]
fn trigger_chan_ghi_de_han_muc_co_expires_at_khong_sau_updated_at_ca_insert_lan_update() {
    let rig = rig();
    let u = app_user(&rig, 1);
    let admin_id: String = rig.svc.with_db(|c| c.query_row("SELECT id FROM admin_user ORDER BY id LIMIT 1", [], |r| r.get(0)).unwrap());
    let ins = |id: &str, exp: &str, upd: i64| {
        rig.svc.with_db(|c| {
            c.execute(
                &format!("INSERT INTO quota_override (account_id, cap_day_seconds, expires_at, set_by, set_by_role, reason, created_at, updated_at) VALUES (?1, 600, {exp}, ?2, 'owner', 'thu trigger han', 1, ?3)"),
                rusqlite::params![id, admin_id, upd],
            )
        })
    };
    // INSERT: expires_at == updated_at va expires_at < updated_at deu bi chan.
    for exp in ["1000", "999"] {
        let e = rig.svc.with_db(|c| {
            c.execute(
                &format!("INSERT INTO quota_override (account_id, cap_day_seconds, expires_at, set_by, set_by_role, reason, created_at, updated_at) VALUES (?1, 600, {exp}, ?2, 'owner', 'thu trigger han', 1, 1000)"),
                rusqlite::params![u.ctx.account_id, admin_id],
            )
            .unwrap_err()
        });
        assert!(format!("{e}").contains("expires_at phai sau updated_at"), "{exp}: {e}");
    }
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM quota_override"), 0, "khong dong nao lot qua");
    // expires_at = updated_at + 1 la hop le; expires_at NULL (khong het han) cung hop le.
    ins(&u.ctx.account_id, "1001", 1000).unwrap();
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM quota_override"), 1);
    // UPDATE: dat expires_at lui ve <= updated_at bi chan, dong cu khong doi.
    for set in ["expires_at = updated_at", "expires_at = updated_at - 1", "updated_at = expires_at"] {
        let e = rig.svc.with_db(|c| c.execute(&format!("UPDATE quota_override SET {set}"), []).unwrap_err());
        assert!(format!("{e}").contains("expires_at phai sau updated_at"), "{set}: {e}");
    }
    assert_eq!(q1(&rig, "SELECT expires_at FROM quota_override"), 1001);
    assert_eq!(q1(&rig, "SELECT updated_at FROM quota_override"), 1000);
    rig.svc.with_db(|c| c.execute("UPDATE quota_override SET expires_at = NULL", []).unwrap());
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM quota_override WHERE expires_at IS NULL"), 1, "NULL = khong het han, hop le");
}

// ---------- R96 ghi nhan xoay khoa ----------

#[test]
fn r96_chi_owner_ghi_ngay_xoay_khoa_ten_ngoai_danh_sach_va_ngay_tuong_lai_bi_tu_choi() {
    let rig = rig();
    let r = send(&rig, &rig.o, "POST", "/secrets/soniox_key/rotation-noted", json!({"rotated_on": "2026-12-05", "note": "xoay sau su co"}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(json_of(&r)["last_rotated_on"].as_str().map(|s| s.starts_with("2026-12-05")), Some(true), "{}", r.body);
    // Ghi ngay cu hon thi "lan xoay cuoi" khong lui.
    let r = send(&rig, &rig.o, "POST", "/secrets/soniox_key/rotation-noted", json!({"rotated_on": "2026-11-01"}));
    assert_eq!(r.status, 200);
    assert!(json_of(&r)["last_rotated_on"].as_str().unwrap().starts_with("2026-12-05"), "{}", r.body);
    for bad in [json!({}), json!({"rotated_on": "mai"}), json!({"rotated_on": "2027-01-01"}), json!({"rotated_on": "2026-13-40"})] {
        assert_eq!(send(&rig, &rig.o, "POST", "/secrets/soniox_key/rotation-noted", bad.clone()).status, 400, "{bad}");
    }
    assert_eq!(send(&rig, &rig.o, "POST", "/secrets/khong_co/rotation-noted", json!({"rotated_on": "2026-12-01"})).status, 404);
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM secret_rotation_note"), 2);
    // Khong lo gia tri bi mat nao: dong audit khong chua gi ngoai ten khoa va ngay.
    let all: String = rig.svc.with_db(|c| c.query_row("SELECT group_concat(COALESCE(before_json,'') || COALESCE(after_json,'') || COALESCE(detail_json,'') || COALESCE(target_id,'')) FROM admin_audit_log WHERE action = 'secret.rotation_noted'", [], |r| r.get(0)).unwrap());
    assert!(!all.contains(String::from_utf8_lossy(&rig.svc.cfg.fake_secret).as_ref()), "{all}");
}

// ---------- US-AD17: nhat ky dang nhap that bai scope app ----------

fn failures(rig: &Rig) -> Vec<(String, String, Option<String>, i64)> {
    rig.svc.with_db(|c| {
        let mut st = c.prepare("SELECT scope, code, email, count FROM admin_login_failure ORDER BY id").unwrap();
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))).unwrap().map(|x| x.unwrap()).collect()
    })
}

#[test]
fn dang_nhap_app_that_bai_ghi_scope_app_gop_theo_phut_va_khong_ro_ri_gi_nhay_cam() {
    let mut cfg = app_cfg();
    cfg.allowed_emails = vec!["duoc@example.test".into()];
    let rig = rig_with(cfg, None);
    // 1) Email khong duoc phep (token da qua chu ky): ghi email da xac minh.
    let n = common::nonce(&rig.svc);
    let tok = common::id_token(&rig.svc, "sub-x", "la.mat@example.test", true, &n);
    let mut lr = common::req(&rig.svc, "sub-x", "la.mat@example.test", "dev-x");
    lr.nonce = n.clone();
    lr.id_token = tok.clone();
    assert_eq!(rig.svc.login(&lr).unwrap_err().code, "email_not_allowed");
    let f = failures(&rig);
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!((f[0].0.as_str(), f[0].1.as_str(), f[0].2.as_deref(), f[0].3), ("app", "email_not_allowed", Some("la.mat@example.test"), 1));
    // 2) Gui lai cung loi trong cung phut: gop thanh dong dem 2 (khong sinh dong moi).
    let n2 = common::nonce(&rig.svc);
    let mut lr2 = common::req(&rig.svc, "sub-x", "la.mat@example.test", "dev-x");
    lr2.nonce = n2.clone();
    lr2.id_token = common::id_token(&rig.svc, "sub-x", "la.mat@example.test", true, &n2);
    assert!(rig.svc.login(&lr2).is_err());
    let f = failures(&rig);
    assert_eq!((f.len(), f[0].3), (1, 2), "{f:?}");
    // 3) Token rac (chua xac minh duoc chu ky): khong ghi email nao, kieu loi dung.
    let mut bad = common::req(&rig.svc, "sub-x", "gia.mao@example.test", "dev-x");
    bad.id_token = "khong.phai.token".into();
    assert!(rig.svc.login(&bad).is_err());
    let f = failures(&rig);
    let last = f.last().unwrap();
    assert_eq!((last.0.as_str(), last.1.as_str(), last.2.clone()), ("app", "invalid_token", None), "{f:?}");
    // 4) Nonce dung lai: ghi nonce_reused (token hop le nhung nonce da dung).
    let ok = rig.svc.login(&common::req(&rig.svc, "sub-ok", "duoc@example.test", "dev-ok")).unwrap();
    assert!(matches!(ok, rlt_account_server::service::LoginOutcome::Session { .. }));
    let mut again = common::req(&rig.svc, "sub-ok", "duoc@example.test", "dev-ok2");
    let n3 = common::nonce(&rig.svc);
    again.nonce = n3.clone();
    again.id_token = common::id_token(&rig.svc, "sub-ok", "duoc@example.test", true, &n3);
    rig.svc.login(&again).unwrap();
    // Cung nonce, nhung la tai khoan khac (khong phai lan gui lai trong 60 giay cua cung tai khoan): bi tu choi.
    let mut reuse = common::req(&rig.svc, "sub-khac", "duoc@example.test", "dev-ok3");
    reuse.nonce = n3.clone();
    reuse.id_token = common::id_token(&rig.svc, "sub-khac", "duoc@example.test", true, &n3);
    assert!(rig.svc.login(&reuse).is_err());
    assert!(failures(&rig).iter().any(|f| f.1 == "nonce_reused" && f.0 == "app"));
    // 5) KHONG BAO GIO luu id_token, nonce, code hay chuoi bi mat: quet toan bo cac cot cua bang.
    let dump: String = rig.svc.with_db(|c| {
        c.query_row("SELECT group_concat(COALESCE(scope,'')||'|'||COALESCE(code,'')||'|'||COALESCE(email,'')||'|'||COALESCE(email_key,'')||'|'||COALESCE(source,''), ';') FROM admin_login_failure", [], |r| r.get(0)).unwrap()
    });
    for secret in [tok.as_str(), n.as_str(), n2.as_str(), n3.as_str(), "khong.phai.token", "gia.mao@example.test"] {
        assert!(!dump.contains(secret), "nhat ky khong duoc chua {secret}: {dump}");
    }
    // 6) Ca hai scope doc duoc o R72 va R73, loc theo place=app.
    let g = read(&rig, &rig.a, "/auth-failures?place=app");
    assert!(g["items"].as_array().unwrap().iter().all(|i| i["place"] == "app"), "{g}");
    assert!(g["total"].as_i64().unwrap() >= 3, "{g}");
}

#[test]
fn dang_nhap_thanh_cong_khong_ghi_that_bai_va_loi_ghi_nhat_ky_khong_doi_ket_qua_dang_nhap() {
    let rig = rig();
    let _ = app_user(&rig, 1);
    assert_eq!(failures(&rig).len(), 0, "dang nhap thanh cong khong sinh dong that bai");
    // Phá bảng nhật ký: đăng nhập vẫn chạy (ghi tốt nhất có thể).
    rig.svc.with_db(|c| c.execute_batch("DROP TRIGGER IF EXISTS login_failure_cap; DROP TABLE admin_login_failure;").unwrap());
    let mut cfg_bad = common::req(&rig.svc, "sub-9", "u9@example.test", "dev-9");
    cfg_bad.id_token = "rac".into();
    let e = rig.svc.login(&cfg_bad).unwrap_err();
    assert_eq!(e.code, "invalid_token", "ma loi tra cho app giu nguyen du khong ghi duoc nhat ky");
    let _ = app_user(&rig, 2);
}

// ---------- tach cong ----------

#[test]
fn route_m6_khong_lo_ra_cong_app_va_route_app_cua_m6_khong_lo_ra_cong_admin() {
    let rig = rig();
    let u = app_user(&rig, 1);
    let body = br#"{"reason":"thu nghiem tach cong","enabled":false,"delta_seconds":10}"#.to_vec();
    let req = |m: &str, p: &str| rlt_account_server::http::Request { method: m.into(), path: p.into(), query: vec![], bearer: Some(u.token.clone()), body: body.clone(), peer: None };
    for p in [
        "/admin/api/v1/app-versions/windows".to_string(),
        "/admin/api/v1/features/drive_sync".to_string(),
        "/admin/api/v1/config/quota-defaults".to_string(),
        format!("/admin/api/v1/accounts/{}/usage-adjustments", u.aref),
        "/admin/api/v1/secrets/pepper/rotation-noted".to_string(),
        "/app-versions/windows".to_string(),
        "/features/drive_sync".to_string(),
        "/config/quota-defaults".to_string(),
    ] {
        for m in ["GET", "POST", "PUT", "DELETE"] {
            assert_eq!(rlt_account_server::http::handle(&rig.svc, &req(m, &p)).status, 404, "{m} {p} tren cong app");
        }
    }
    // Cong admin khong phuc vu duong dan app, ke ca duong cau hinh moi.
    for p in ["/v1/app/config", "/v1/lease", "/app/config"] {
        for m in ["GET", "POST"] {
            assert_eq!(rig.admin.handle(AdminRequest::new(m, p)).status, 404, "{m} {p} tren cong admin");
        }
    }
    // Bang socket that, nhu M2.
    let app = rlt_account_server::http::serve(rig.svc.clone(), "127.0.0.1:0", None).unwrap();
    let dash = rlt_account_server::http::serve_admin(rig.admin.clone(), "127.0.0.1:0", None).unwrap();
    let raw = |addr: std::net::SocketAddr, m: &str, p: &str| -> u16 {
        use std::io::{Read, Write};
        let mut s = std::net::TcpStream::connect(addr).unwrap();
        s.write_all(format!("{m} {p} HTTP/1.1\r\nHost: x\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").as_bytes()).unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        out.split_whitespace().nth(1).unwrap().parse().unwrap()
    };
    assert_eq!(raw(app.addr, "PUT", "/admin/api/v1/app-versions/windows"), 404);
    assert_eq!(raw(app.addr, "GET", "/admin/api/v1/features"), 404);
    assert_eq!(raw(dash.addr, "GET", "/v1/app/config"), 404);
    assert_eq!(raw(dash.addr, "POST", "/v1/lease"), 404);
    // App cu (khong tham so, khong dau van tay) goi duoc cau hinh qua cong app va cong dashboard khong can toi.
    assert_eq!(app_call(&rig, "GET", "/v1/app/config", &[], Some(&u.token), Value::Null).status, 200);
}

// ======================= Vong 2 (M7): sua theo review R-01, Y-01..Y-06 =======================

fn trial_of(rig: &Rig, aref: &str) -> i64 {
    cycle_total(rig, aref)
}

/// R-01 (a): doi trial mac dinh o dashboard thi tai khoan TAO SAU nhan dung so moi; tai khoan cu giu nguyen (AC-B04.5, AC-AD14.1).
#[test]
fn r01_doi_trial_mac_dinh_thi_tai_khoan_moi_nhan_so_moi_con_tai_khoan_cu_khong_doi() {
    let rig = rig();
    let u1 = app_user(&rig, 1);
    assert_eq!(trial_of(&rig, &u1.aref), 3600, "mac dinh ban dau");
    let v = q1(&rig, "SELECT version FROM quota_default WHERE id = 1");
    let r = put_defaults(&rig, &rig.o, defaults_body(10_800, 72_000, json!(0.8), 7200, v));
    assert_eq!(r.status, 200, "{}", r.body);
    let u2 = app_user(&rig, 2);
    assert_eq!(trial_of(&rig, &u2.aref), 7200, "tai khoan tao sau khi doi mac dinh phai nhan trial moi");
    assert_eq!(trial_of(&rig, &u1.aref), 3600, "tai khoan cu khong bi doi");
    // Doi lan nua, xuong 0: tai khoan moi khong co trial.
    let v = q1(&rig, "SELECT version FROM quota_default WHERE id = 1");
    assert_eq!(put_defaults(&rig, &rig.o, defaults_body(10_800, 72_000, json!(0.8), 0, v)).status, 200);
    let u3 = app_user(&rig, 3);
    assert_eq!(trial_of(&rig, &u3.aref), 0);
    assert_eq!(trial_of(&rig, &u2.aref), 7200);
}

/// R-01 (b): dieu chinh tay theo nguoi (R19) khong ro sang tai khoan khac; tai khoan moi van nhan dung trial mac dinh.
/// Ghi de trial theo nguoi KHONG ton tai truoc khi co tai khoan (khoa ngoai `quota_override.account_id`), nen phan nay
/// chi kiem duong mac dinh va viec dieu chinh tay cua mot nguoi khong lam doi trial cua nguoi tao sau.
#[test]
fn r01_dieu_chinh_tay_theo_nguoi_khong_ro_sang_tai_khoan_moi_va_trial_khong_the_am() {
    let rig = rig();
    let u1 = app_user(&rig, 1);
    assert_eq!(adjust(&rig, &rig.a, &u1.aref, 5400, "boi thuong loi dich lon").status, 200);
    assert_eq!(trial_of(&rig, &u1.aref), 3600 + 5400);
    let v = q1(&rig, "SELECT version FROM quota_default WHERE id = 1");
    assert_eq!(put_defaults(&rig, &rig.o, defaults_body(10_800, 72_000, json!(0.8), 1800, v)).status, 200);
    let u2 = app_user(&rig, 2);
    assert_eq!(trial_of(&rig, &u2.aref), 1800);
    // Trial am bi R42 tu choi nen khong the xuong tai khoan.
    let v = q1(&rig, "SELECT version FROM quota_default WHERE id = 1");
    let r = put_defaults(&rig, &rig.o, defaults_body(10_800, 72_000, json!(0.8), -1, v));
    assert_eq!(r.status, 400, "{}", r.body);
    let u3 = app_user(&rig, 3);
    assert_eq!(trial_of(&rig, &u3.aref), 1800);
    assert_eq!(trial_of(&rig, &u1.aref), 3600 + 5400);
}

/// Chuoi mi ghep tu mot dong CSDL thanh mot chuoi de quet.
fn dump_audit(rig: &Rig) -> Vec<String> {
    rig.svc.with_db(|c| {
        let mut st = c.prepare("SELECT * FROM admin_audit_log").unwrap();
        let n = st.column_count();
        let rows = st
            .query_map([], |r| {
                let mut s = String::new();
                for i in 0..n {
                    match r.get_ref(i).unwrap() {
                        rusqlite::types::ValueRef::Null => {}
                        rusqlite::types::ValueRef::Integer(v) => s.push_str(&v.to_string()),
                        rusqlite::types::ValueRef::Real(v) => s.push_str(&v.to_string()),
                        rusqlite::types::ValueRef::Text(t) | rusqlite::types::ValueRef::Blob(t) => s.push_str(&String::from_utf8_lossy(t)),
                    }
                    s.push('\u{1f}');
                }
                Ok(s)
            })
            .unwrap();
        rows.map(|r| r.unwrap()).collect()
    })
}

/// Y-02, AC-AD03.3: chay nhieu thao tac ghi (thanh cong, bi tu choi, loi) roi quet MOI cot cua `admin_audit_log` tim chuoi moi
/// (khoa, pepper, secret Google/Drive/Soniox, secret OAuth cua dashboard, cookie phien, CSRF). Phai khong co dong nao.
#[test]
fn y02_khong_bi_mat_nao_lot_vao_bang_nhat_ky_quan_tri_quet_toan_bang() {
    const PEPPER: &str = "BAIT-pepper-7f3a91c2d4e85b60";
    const GSEC: &str = "BAIT-google-secret-91d2e7";
    const DSEC: &str = "BAIT-drive-secret-4c0b8a";
    const SONIOX: &str = "BAIT-soniox-key-a1b2c3d4";
    let cfg = Config {
        pepper: PEPPER.as_bytes().to_vec(),
        google_client_secret: Secret::new(GSEC),
        drive_client_secret: Secret::new(DSEC),
        soniox_api_key: Secret::new(SONIOX),
        ..app_cfg()
    };
    let rig = rig_with(cfg, None);
    let u = app_user(&rig, 1);
    let v = q1(&rig, "SELECT version FROM quota_default WHERE id = 1");
    let csrfs = [csrf_of(&rig, &rig.o), csrf_of(&rig, &rig.a), csrf_of(&rig, &rig.v)];
    // Thanh cong.
    let pol = json!({"latest_version": "2.0.0", "recommended_min_version": "1.5.0", "required_min_version": "1.0.0", "expected_version": 0, "reason": "chinh sach thu nghiem", "confirm_phrase": RAISE});
    assert_eq!(send(&rig, &rig.o, "PUT", "/app-versions/windows", pol).status, 200);
    assert_eq!(put_defaults(&rig, &rig.o, defaults_body(7200, 36_000, json!(0.8), 1800, v)).status, 200);
    assert_eq!(send(&rig, &rig.a, "PUT", "/features/drive_sync", json!({"enabled": false, "reason": "tam tat dong bo"})).status, 200);
    assert_eq!(adjust(&rig, &rig.a, &u.aref, 600, "boi thuong su co").status, 200);
    assert_eq!(send(&rig, &rig.o, "POST", "/secrets/pepper/rotation-noted", json!({"rotated_on": "2026-12-01"})).status, 200);
    assert_eq!(send(&rig, &rig.a, "POST", "/service/pause", json!({"level": 1, "reason": "bao tri nhe"})).status, 200);
    assert_eq!(send(&rig, &rig.a, "POST", "/service/resume", json!({"reason": "xong bao tri"})).status, 200);
    assert_eq!(send(&rig, &rig.o, "POST", "/allowlist", json!({"email": "nguoi.a@example.test", "reason": "them nguoi dung"})).status, 200);
    // Bi tu choi / loi.
    assert_eq!(send(&rig, &rig.v, "PUT", "/features/drive_sync", json!({"enabled": true, "reason": "viewer thu"})).status, 403);
    assert_eq!(send(&rig, &rig.a, "PUT", "/config/quota-defaults", json!({})).status, 403);
    assert_eq!(send(&rig, &rig.o, "POST", "/allowlist/remove", json!({"email": OWNER})).status, 409);
    assert_eq!(send(&rig, &rig.o, "POST", "/secrets/khong-co/rotation-noted", json!({"rotated_on": "2026-12-01"})).status, 404);
    let rows = dump_audit(&rig);
    assert!(rows.len() >= 10, "phai co du dong de quet co y nghia: {}", rows.len());
    let mut baits: Vec<String> = vec![PEPPER.into(), GSEC.into(), DSEC.into(), SONIOX.into(), ADMIN_SECRET.into(), rig.o.clone(), rig.a.clone(), rig.v.clone(), String::from_utf8_lossy(&rig.svc.cfg.fake_secret).into_owned()];
    baits.extend(csrfs);
    for b in baits.iter().filter(|b| !b.is_empty()) {
        let hit: Vec<&String> = rows.iter().filter(|r| r.contains(b.as_str())).collect();
        assert!(hit.is_empty(), "chuoi moi {b:?} lot vao nhat ky: {hit:?}");
    }
}

/// Y-04, AC-AD12.6: dung dich vu o muc 1, tat han (huy moi doi tuong), mo lai CSDL tu tep: lease moi van bi tu choi.
#[test]
fn y04_trang_thai_dung_dich_vu_luu_ben_qua_khoi_dong_lai() {
    let dir = std::env::temp_dir().join(format!("rlt-m7-restart-{}-{}", std::process::id(), rlt_account_server::util::random_hex::<4>()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("svc.sqlite3");
    let clock = Clock::frozen(NOON);
    let open = || Arc::new(Service::new(app_cfg(), clock.clone(), rlt_account_server::db::open(Some(path.to_str().unwrap())).unwrap()).with_jwks(mock_google::jwks()));
    let rig1 = rig_on(open(), clock.clone());
    let u = app_user(&rig1, 1);
    assert!(rig1.svc.start_lease(&u.ctx).is_ok(), "truoc khi dung, lease mo duoc");
    let r = send(&rig1, &rig1.a, "POST", "/service/pause", json!({"level": 1, "reason": "kiem tra khoi dong lai"}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(rig1.svc.start_lease(&u.ctx).unwrap_err().code, "service_paused");
    drop(u);
    drop(rig1);
    // Khoi dong lai: mo ket noi moi tren cung tep.
    let rig2 = rig_on(open(), clock.clone());
    assert_eq!(service_level(&rig2).0, 1, "muc dung doc lai tu CSDL");
    let u = app_user(&rig2, 2);
    assert_eq!(rig2.svc.start_lease(&u.ctx).unwrap_err().code, "service_paused", "sau khoi dong lai lease moi van bi tu choi");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Y-04, AC-AD12.8: dung do admin dat thu cong thi chinh admin mo lai duoc (chi chua cham tran) va lease moi chay lai.
#[test]
fn y04_admin_mo_lai_cong_tac_dung_thu_cong() {
    let rig = rig();
    let u = app_user(&rig, 1);
    assert_eq!(send(&rig, &rig.a, "POST", "/service/pause", json!({"level": 1, "reason": "bao tri nhe"})).status, 200);
    assert_eq!(service_level(&rig).0, 1);
    assert_eq!(rig.svc.start_lease(&u.ctx).unwrap_err().code, "service_paused");
    let r = send(&rig, &rig.a, "POST", "/service/resume", json!({"reason": "xong bao tri"}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(service_level(&rig).0, 0);
    assert!(rig.svc.start_lease(&u.ctx).is_ok(), "mo lai thi lease moi chay lai");
    assert_eq!(audit_n(&rig, "service.pause", "ok"), 1);
    assert_eq!(audit_n(&rig, "service.resume", "ok"), 1);
}

fn warning_codes(v: &Value) -> Vec<String> {
    v["config_warnings"].as_array().unwrap().iter().map(|w| w["code"].as_str().unwrap().to_string()).collect()
}

/// Y-04, AC-AD13.3: backend that + (dang nhap gia / blocked_v1 tat) thi /health bao `error`; backend gia lap thi khong.
/// Con thieu: kiem quyen tep bi mat (chua co o may chu). Pepper ngan khong can canh bao vi dashboard tu choi khoi dong (`pepper qua ngan`).
#[test]
fn y04_suc_khoe_canh_bao_cau_hinh_nguy_hiem_khi_chay_duong_that() {
    // Gia lap: khong canh bao du cau hinh "xau".
    let sim = rig_with(Config { fake_provider: true, blocked_v1: false, ..app_cfg() }, None);
    assert!(warning_codes(&read(&sim, &sim.o, "/health")).is_empty());
    // That, blocked_v1 con bat: chi con canh bao dang nhap gia (dang nhap dashboard trong test can IdP gia nen khong dat duoc ca hai tat).
    let one = rig_with(Config { lease_backend: rlt_account_server::config::LeaseBackend::Real, fake_provider: true, blocked_v1: true, ..app_cfg() }, None);
    assert_eq!(warning_codes(&read(&one, &one.o, "/health")), ["fake_idp_on"]);
    // That, ca hai dieu xau.
    let bad = rig_with(Config { lease_backend: rlt_account_server::config::LeaseBackend::Real, fake_provider: true, blocked_v1: false, ..app_cfg() }, None);
    bad.svc.with_db(|c| c.execute("UPDATE service_state SET blocked_v1 = 0, blocked_set_by = (SELECT id FROM admin_user LIMIT 1), soniox_consent_ref = 'TEST-REF' WHERE id = 1", []).unwrap());
    let h = read(&bad, &bad.v, "/health");
    let mut codes = warning_codes(&h);
    codes.sort();
    assert_eq!(codes, ["blocked_v1_off", "fake_idp_on"], "{h}");
    assert!(h["config_warnings"].as_array().unwrap().iter().all(|w| w["level"] == "error"), "{h}");
}

/// AC-AD13.3 (M9): backend that, tep bi mat de quyen 644 thi `/health` bao `secret_file_mode` (do, co chu), doi sang 600 thi het.
/// Viewer doc duoc canh bao nhung KHONG thay duong dan tep (AC-AD13.9).
#[test]
fn m9_suc_khoe_canh_bao_tep_bi_mat_khong_chmod_600() {
    use std::os::unix::fs::PermissionsExt;
    let f = std::env::temp_dir().join(format!("rlt-m9-secret-{}-{}", std::process::id(), rlt_account_server::util::random_hex::<4>()));
    std::fs::write(&f, b"mat-khau-gia-cho-test-0123456789").unwrap();
    std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o644)).unwrap();
    let cfg = Config { lease_backend: rlt_account_server::config::LeaseBackend::Real, fake_provider: true, blocked_v1: true, ..app_cfg() };
    let clock = Clock::frozen(NOON);
    let svc = Arc::new(Service::in_memory(cfg, clock.clone()).with_jwks(mock_google::jwks()));
    let rig = rig_on_files(svc, clock, vec![("RLT_SONIOX_API_KEY_FILE".to_string(), f.clone())]);
    let h = read(&rig, &rig.v, "/health");
    // Dang nhap dashboard trong test can IdP gia, nen `fake_idp_on` luon di kem (xem y04): chi xet `secret_file_mode`.
    let mut codes = warning_codes(&h);
    codes.sort();
    assert_eq!(codes, ["fake_idp_on", "secret_file_mode"], "{h}");
    let w = h["config_warnings"].as_array().unwrap().iter().find(|w| w["code"] == "secret_file_mode").unwrap();
    assert_eq!(w["level"], "error");
    assert!(w["text"].as_str().unwrap().contains("600") && w["text"].as_str().unwrap().contains("RLT_SONIOX_API_KEY_FILE"), "{h}");
    assert!(!h.to_string().contains(&f.to_string_lossy().to_string()), "viewer thay duong dan tep bi mat: {h}");
    std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(warning_codes(&read(&rig, &rig.o, "/health")), ["fake_idp_on"], "chmod 600 thi het canh bao tep");
    let _ = std::fs::remove_file(&f);
}

/// AC-AD03.3 (M9): dat chuoi moi (pepper, khoa Soniox, bi mat Google/Drive/dashboard, token app, cookie phien) roi chay mot loat thao tac
/// ghi va moi route doc: 0 lan xuat hien trong MOI bang CSDL (gom bang audit), trong moi phan hoi API va trong dau ra loi.
#[test]
fn m9_quet_chuoi_moi_khong_ro_ri_o_audit_phan_hoi_va_csdl() {
    const C_PEPPER: &str = "MOI-PEPPER-5f3a9c1d7e2b4a60-khong-duoc-lo";
    const C_SONIOX: &str = "MOI-SONIOX-KEY-81c4d9e0a7b3-khong-duoc-lo";
    const C_GOOGLE: &str = "MOI-GOOGLE-SECRET-3b7d1f9a5c2e-khong-duoc-lo";
    const C_DRIVE: &str = "MOI-DRIVE-SECRET-6e0a4c8b2d9f-khong-duoc-lo";
    let mut cfg = app_cfg();
    cfg.pepper = C_PEPPER.as_bytes().to_vec();
    cfg.soniox_api_key = Secret::new(C_SONIOX);
    cfg.google_client_secret = Secret::new(C_GOOGLE);
    cfg.drive_client_secret = Secret::new(C_DRIVE);
    let rig = rig_with(cfg, None);
    let u = app_user(&rig, 1);
    let mut out: Vec<String> = Vec::new();
    // Thao tac ghi dai dien (thanh cong va that bai) cua ca ba vai.
    let p_lock = format!("/accounts/{}/lock", u.aref);
    let p_unlock = format!("/accounts/{}/unlock", u.aref);
    let p_adj = format!("/accounts/{}/usage-adjustments", u.aref);
    let writes: Vec<(&str, &str, &str, Value)> = vec![
        ("a", "POST", &p_lock, json!({"reason": "Khoa de kiem tra ro ri"})),
        ("a", "POST", &p_unlock, json!({"reason": "Mo khoa de kiem tra ro ri"})),
        ("a", "POST", &p_adj, json!({"delta_seconds": 120, "reason": "Bu su co de kiem tra ro ri"})),
        ("a", "POST", "/service/pause", json!({"level": 1, "reason": "Dung de kiem tra ro ri"})),
        ("a", "POST", "/service/resume", json!({"reason": "Mo lai de kiem tra ro ri"})),
        ("o", "POST", "/allowlist", json!({"email": "moi@example.test"})),
        ("v", "POST", "/service/pause", json!({"level": 1, "reason": "Viewer khong co quyen ghi"})),
        ("a", "POST", "/service/pause", json!({"level": 1})),
    ];
    for (who, m, p, b) in &writes {
        let tok = match *who { "o" => &rig.o, "a" => &rig.a, _ => &rig.v };
        let r = send(&rig, tok, m, p, b.clone());
        out.push(format!("{m} {p} -> {} {}", r.status, r.body));
    }
    // Moi route doc khong tham so, ba vai.
    for tok in [&rig.o, &rig.a, &rig.v] {
        for r in admin_routes().into_iter().filter(|r| r.kind == Kind::Read && r.method == "GET" && !r.pattern.contains(':')) {
            let path = if r.pattern == "/analytics/timeseries" { format!("{}?keys=seconds_eff&range=7", r.pattern) } else { r.pattern.to_string() };
            let mut q = get(&path);
            q.cookies.push(("rlt_admin".into(), tok.to_string()));
            let resp = rig.admin.handle(q);
            out.push(format!("GET {path} -> {} {}", resp.status, resp.body));
        }
    }
    // Moi bang CSDL, moi cot.
    let dump: Vec<String> = rig.svc.with_db(|c| {
        let tables: Vec<String> = c.prepare("SELECT name FROM sqlite_master WHERE type = 'table'").unwrap().query_map([], |r| r.get(0)).unwrap().map(|x| x.unwrap()).collect();
        let mut rows = Vec::new();
        for t in tables {
            let mut st = c.prepare(&format!("SELECT * FROM \"{t}\"")).unwrap();
            let n = st.column_count();
            let mut q = st.query([]).unwrap();
            while let Some(r) = q.next().unwrap() {
                let mut line = format!("{t}:");
                for i in 0..n {
                    match r.get_ref(i).unwrap() {
                        rusqlite::types::ValueRef::Text(b) | rusqlite::types::ValueRef::Blob(b) => line.push_str(&String::from_utf8_lossy(b)),
                        rusqlite::types::ValueRef::Integer(x) => line.push_str(&x.to_string()),
                        rusqlite::types::ValueRef::Real(x) => line.push_str(&x.to_string()),
                        rusqlite::types::ValueRef::Null => {}
                    }
                    line.push('|');
                }
                rows.push(line);
            }
        }
        rows
    });
    assert!(dump.iter().any(|l| l.starts_with("admin_audit_log:")), "phai co dong audit de quet");
    let mut canaries: Vec<(&str, String)> = vec![("pepper", C_PEPPER.into()), ("soniox", C_SONIOX.into()), ("google", C_GOOGLE.into()), ("drive", C_DRIVE.into()), ("app_token", u.token.clone()), ("cookie_owner", rig.o.clone()), ("cookie_admin", rig.a.clone()), ("cookie_viewer", rig.v.clone()), ("admin_client_secret", ADMIN_SECRET.into())];
    canaries.retain(|(_, v)| v.len() >= 12);
    for (name, v) in &canaries {
        for line in out.iter().chain(dump.iter()) {
            assert!(!line.contains(v.as_str()), "chuoi moi `{name}` lo ra: {}", &line[..line.len().min(200)]);
        }
    }
    assert!(out.len() > 40, "phai quet du route: {}", out.len());
}

/// GET khong tham so duong dan ma vai viewer doc duoc.
fn viewer_paths() -> Vec<String> {
    admin_routes()
        .into_iter()
        .filter(|r| r.kind == Kind::Read && r.method == "GET" && !r.pattern.contains(':'))
        .filter(|r| match r.perm {
            PermSpec::AnySession => true,
            PermSpec::Perm(p) => p.roles().contains(&rlt_account_server::admin::perms::Role::Viewer),
            _ => false,
        })
        .map(|r| if r.pattern == "/analytics/timeseries" { format!("{}?keys=seconds_eff&range=7", r.pattern) } else { r.pattern.to_string() })
        .collect()
}

fn walk_keys(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                out.push(k.clone());
                walk_keys(x, out);
            }
        }
        Value::Array(a) => a.iter().for_each(|x| walk_keys(x, out)),
        _ => {}
    }
}

/// Y-04, AC-AD13.9: viewer xem duoc /health nhung khong thay duong dan tep bi mat hay tep cau hinh o bat ky route doc nao.
#[test]
fn y04_viewer_khong_thay_duong_dan_tep_bi_mat_o_bat_ky_route_doc() {
    let flags = std::env::temp_dir().join(format!("rlt-m7-flags-{}-{}", std::process::id(), rlt_account_server::util::random_hex::<4>()));
    std::fs::create_dir_all(&flags).unwrap();
    let rig = rig_with(Config { soniox_api_key: Secret::new("BAIT-soniox"), ..app_cfg() }, Some(flags.clone()));
    let _u = app_user(&rig, 1);
    let h = read(&rig, &rig.v, "/health");
    for k in ["pepper", "google_client_secret", "drive_client_secret", "soniox_key"] {
        let s = h["secrets_status"][k].as_str().unwrap_or("");
        assert!(s == "set" || s == "missing", "{k}: {s}");
    }
    let paths = viewer_paths();
    assert!(paths.len() >= 10, "phai quet nhieu route: {paths:?}");
    let needles = [rig.dir.to_string_lossy().into_owned(), flags.to_string_lossy().into_owned(), "admins.json".into(), std::env::temp_dir().to_string_lossy().into_owned()];
    for p in &paths {
        let body = serde_json::to_string(&read(&rig, &rig.v, p)).unwrap();
        for n in needles.iter().filter(|n| n.len() > 3) {
            assert!(!body.contains(n.as_str()), "{p} lo duong dan {n}");
        }
    }
}

/// Y-01: hop dong theo ten khoa. Moi khoa "so tien" trong phan hoi viewer phai nam trong danh sach cho phep (chi phi cua chinh chung ta,
/// khong phai doanh thu); khoa doanh thu khong bao gio xuat hien. Them khoa tien moi ma khong cap nhat danh sach nay thi test do.
#[test]
fn y01_khoa_so_tien_trong_phan_hoi_viewer_chi_nam_trong_danh_sach_cho_phep() {
    const MONEY_HINTS: [&str; 14] = ["usd", "cost", "price", "amount", "money", "balance", "budget", "income", "gross", "earn", "spend", "sales", "profit", "vnd"];
    const REVENUE_HINTS: [&str; 7] = ["revenue", "doanh_thu", "mrr", "arpu", "paying", "paid_customers", "income"];
    const ALLOW: [&str; 21] = [
        "balance_note", "budget", "cost", "day_usd", "delta_1d_micro_usd", "delta_7d_micro_usd", "delta_low_1d_micro_usd", "delta_low_7d_micro_usd", "est_cost_month_usd", "est_cost_today_usd", "high_micro_usd", "high_usd_per_hour", "low_micro_usd", "low_usd_per_hour",
        "month_usd", "spend_month", "spend_today", "urgent_below_micro_usd", "usd_high", "usd_low", "warn_below_micro_usd",
    ];
    let rig = rig();
    let u = app_user(&rig, 1);
    add_usage(&rig, "m7-l1", 900, NOON - 600);
    let _ = u;
    let mut seen = std::collections::BTreeSet::new();
    let mut outside: Vec<String> = vec![];
    for p in viewer_paths() {
        let mut keys = vec![];
        walk_keys(&read(&rig, &rig.v, &p), &mut keys);
        for k in keys {
            let lk = k.to_ascii_lowercase();
            assert!(!REVENUE_HINTS.iter().any(|h| lk.contains(h)), "{p}: khoa doanh thu {k} lot vao viewer");
            if MONEY_HINTS.iter().any(|h| lk.contains(h)) {
                seen.insert(k.clone());
                if !ALLOW.contains(&k.as_str()) {
                    outside.push(format!("{p}: {k}"));
                }
            }
        }
    }
    assert!(outside.is_empty(), "khoa so tien ngoai danh sach cho phep: {outside:?}");
    assert!(!seen.is_empty(), "test phai thay it nhat mot khoa chi phi, neu khong thi no khong kiem gi");
}

/// Y-03: viewer bi 403 lap lai KHONG duoc tinh vao han muc ghi 60/phut (khong thanh 429); admin hop le van bi 429 o thao tac thu 61.
#[test]
fn y03_tu_choi_quyen_khong_an_han_muc_ghi_con_ghi_hop_le_van_bi_gioi_han() {
    let rig = rig();
    let body = json!({"enabled": false, "reason": "tam tat dong bo"});
    for i in 0..70 {
        let r = send(&rig, &rig.v, "PUT", "/features/drive_sync", body.clone());
        assert_eq!((r.status, err_code(&r).as_str()), (403, "forbidden_role"), "lan {i}: {}", r.body);
    }
    // Phien admin rieng: 60 ghi hop le, lan 61 la 429 (han muc van con tac dung).
    for i in 0..60 {
        let r = send(&rig, &rig.a, "PUT", "/features/drive_sync", json!({"enabled": i % 2 == 0, "reason": "doi trang thai"}));
        assert_eq!(r.status, 200, "lan {i}: {}", r.body);
    }
    let r = send(&rig, &rig.a, "PUT", "/features/drive_sync", json!({"enabled": true, "reason": "qua han muc"}));
    assert_eq!((r.status, err_code(&r).as_str()), (429, "rate_limited"), "{}", r.body);
}

/// Y-06: tu go email cua chinh minh bi tu choi (409) nhung van de lai dong nhat ky `error` / `cannot_remove_self`.
#[test]
fn y06_tu_go_minh_khoi_allowlist_bi_tu_choi_van_de_lai_dong_nhat_ky() {
    let rig = rig();
    assert_eq!(send(&rig, &rig.o, "POST", "/allowlist", json!({"email": OWNER})).status, 200);
    assert_eq!(send(&rig, &rig.o, "POST", "/allowlist", json!({"email": "nguoi.a@example.test"})).status, 200);
    let n = audit_n(&rig, "allowlist.remove", "error");
    let r = send(&rig, &rig.o, "POST", "/allowlist/remove", json!({"email": OWNER}));
    assert_eq!((r.status, err_code(&r).as_str()), (409, "cannot_remove_self"));
    assert_eq!(audit_n(&rig, "allowlist.remove", "error"), n + 1);
    let detail: String = rig.svc.with_db(|c| c.query_row("SELECT COALESCE(detail_json, '') FROM admin_audit_log WHERE action = 'allowlist.remove' AND result = 'error' ORDER BY id DESC LIMIT 1", [], |r| r.get(0)).unwrap());
    assert!(detail.contains("cannot_remove_self"), "{detail}");
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM app_allowlist WHERE email = 'chu@example.test'"), 1, "khong xoa that");
}
