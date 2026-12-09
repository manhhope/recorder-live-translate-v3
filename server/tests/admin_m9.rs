//! Dashboard quan tri M9: dong cac AC con thieu test (US-AD01..AD25) ma kiem duoc o phia may chu. Moi test ghi ro AC.
//! (Tien ich dung lai tu admin_m6.rs, chep sang vi tep test la mot crate rieng.)
//! Khong mang that, khong Soniox that. Tep MOI: khong sua hay noi long test cu.
#![allow(dead_code)]

#[path = "common/mock_google.rs"]
mod mock_google;
#[path = "common/mock_admin_google.rs"]
mod mock_admin_google;
mod common;

use mock_admin_google::{start, AdminGoogle, ADMIN_CLIENT_ID, ADMIN_CODE, ADMIN_SECRET};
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



fn new_lease(rig: &Rig, id: &str, acct: Option<&str>, started: i64, secs: i64, reconnect: i64) {
    rig.svc.with_db(|c| {
        c.execute(
            "INSERT INTO lease (id, account_id, device_id, reserved_seconds, charged_seconds, provider_seconds, provisional_seconds, reported_seconds, reconnect_count, state, backend, key_prefix, started_at, ended_at)
             VALUES (?1, ?2, NULL, 3600, 0, ?3, 0, 0, ?4, 'ended', 'simulated', 'k', ?5, ?6)",
            rusqlite::params![id, acct, secs, reconnect, started, started + secs],
        )
        .unwrap();
    });
}

fn metric_of(v: &Value, key: &str) -> Value {
    v["metrics"].as_array().unwrap().iter().find(|m| m["key"] == key).cloned().unwrap_or_else(|| panic!("khong co khoa {key}"))
}

// ---------- AC-AD05.3: tuy chon thu hoi kem khi xoa email ----------

/// AC-AD05.3: xoa email voi `revoke_sessions=false, end_leases=false` thi KHONG thu hoi phien, KHONG ngat lease; mac dinh thi co.
#[test]
fn m9_ad05_3_xoa_email_tuy_chon_giu_phien_va_lease() {
    let rig = rig();
    assert_eq!(send(&rig, &rig.o, "POST", "/allowlist", json!({"email": "u1@example.test"})).status, 200);
    assert_eq!(send(&rig, &rig.o, "POST", "/allowlist", json!({"email": "u2@example.test"})).status, 200);
    assert_eq!(send(&rig, &rig.o, "POST", "/allowlist", json!({"email": "u3@example.test"})).status, 200);
    let u1 = app_user(&rig, 1);
    let u2 = app_user(&rig, 2);
    let l1 = lease_id(&rig.svc.start_lease(&u1.ctx).unwrap());
    let l2 = lease_id(&rig.svc.start_lease(&u2.ctx).unwrap());
    let r = send(&rig, &rig.o, "POST", "/allowlist/remove", json!({"email": "u1@example.test", "revoke_sessions": false, "end_leases": false}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(json_of(&r)["leases_ended"], 0);
    assert_eq!(json_of(&r)["sessions_revoked"], 0);
    assert_eq!(lease_state(&rig, &l1).0, "active", "khong ngat lease khi bo tuy chon");
    assert!(rig.svc.authenticate(&u1.token).is_ok(), "phien con nguyen khi bo tuy chon");
    // Mac dinh (khong truyen co): thu hoi phien va ngat lease.
    let r = send(&rig, &rig.o, "POST", "/allowlist/remove", json!({"email": "u2@example.test"}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(json_of(&r)["leases_ended"], 1);
    assert_eq!(lease_state(&rig, &l2), ("ended".into(), Some("allowlist_removed".into())));
    assert!(rig.svc.authenticate(&u2.token).is_err(), "phien bi thu hoi");
}

// ---------- AC-AD06.6: khong doc duoc co thi coi la BAT ----------

/// AC-AD06.6: doc trang thai `blocked_v1` va muc dung loi (bang bi mat) thi coi la BAT / chan lease moi.
#[test]
fn m9_ad06_6_khong_doc_duoc_trang_thai_co_thi_coi_la_bat_va_chan() {
    let rig = rig();
    let cfg = rig.svc.cfg.clone();
    let r = send(&rig, &rig.o, "POST", "/blocked-v1/disable", json!({"confirm_phrase": "TẮT BLOCKED_V1", "soniox_consent_ref": "CONSENT-1", "reason": "kiem tra khong doc duoc co"}));
    assert_eq!(r.status, 200, "{}", r.body);
    rig.svc.with_db(|c| {
        assert!(!rlt_account_server::switches::blocked_v1(c, &cfg).effective(), "tien de: dang tat o CSDL");
        assert_eq!(rlt_account_server::switches::pause_level(c, &cfg), 0);
        c.execute_batch("ALTER TABLE service_state RENAME TO service_state_hong").unwrap();
        assert!(rlt_account_server::switches::blocked_v1(c, &cfg).effective(), "loi doc => BAT");
        assert!(rlt_account_server::switches::pause_level(c, &cfg) >= 1, "loi doc muc dung => chan lease moi");
    });
}

/// AC-AD06.6 (tep co): tep co khong doc duoc (la thu muc) van tinh la "co mat" => fail closed.
#[test]
fn m9_ad06_6_tep_co_la_thu_muc_van_tinh_la_bat() {
    let dir = std::env::temp_dir().join(format!("rlt-m9-flag-{}-{}", std::process::id(), rlt_account_server::util::random_hex::<4>()));
    std::fs::create_dir_all(dir.join("blocked_v1.force")).unwrap();
    let rig = rig_with(app_cfg(), Some(dir.clone()));
    let cfg = rig.svc.cfg.clone();
    rig.svc.with_db(|c| assert!(rlt_account_server::switches::blocked_v1(c, &cfg).effective()));
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------- AC-AD07.5 ----------

/// AC-AD07.5: khoa tai khoan APP cua mot email khong anh huong dang nhap DASHBOARD cung email (hai danh sach rieng).
#[test]
fn m9_ad07_5_khoa_tai_khoan_app_khong_chan_dang_nhap_dashboard_cung_email() {
    let rig = rig();
    // Tai khoan app mang dung email cua admin.
    let token = common::token(&rig.svc, "sub-admin-app", ADMIN, "dev-ad");
    let ctx = rig.svc.authenticate(&token).unwrap();
    let aref: String = rig.svc.with_db(|c| c.query_row("SELECT opaque_ref FROM account WHERE id = ?1", [&ctx.account_id], |r| r.get(0)).unwrap());
    let r = send(&rig, &rig.o, "POST", &format!("/accounts/{aref}/lock"), json!({"reason": "kiem tra khong dung dashboard"}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(account_status(&rig, &aref), "locked");
    // Phien dashboard cu va dang nhap moi cua cung email van vao duoc.
    let me = read(&rig, &rig.a, "/me");
    assert_eq!(me["role"], "admin");
    let again = login_admin(&rig, ADMIN);
    let me2 = read(&rig, &again, "/me");
    assert_eq!(me2["email"], ADMIN);
}

// ---------- AC-AD08.4 ----------

/// AC-AD08.4: thu hoi phien KHONG xoa tai khoan, KHONG mat han muc da dung, KHONG doi so thiet bi.
#[test]
fn m9_ad08_4_thu_hoi_phien_giu_nguyen_gio_da_dung_va_so_thiet_bi() {
    let rig = rig();
    let u = app_user(&rig, 1);
    new_lease(&rig, "m9-l1", Some(&u.ctx.account_id), D + 3600, 1500, 0);
    let before = read(&rig, &rig.o, &format!("/accounts/{}", u.aref));
    let r = send(&rig, &rig.o, "POST", &format!("/accounts/{}/sessions/revoke", u.aref), json!({"reason": "kiem tra giu so lieu", "scope": "account"}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert!(rig.svc.authenticate(&u.token).is_err(), "phien da bi thu hoi");
    let after = read(&rig, &rig.o, &format!("/accounts/{}", u.aref));
    assert_eq!(after["status"], before["status"], "khong xoa/khoa tai khoan");
    for k in ["leases", "devices", "quota", "plan", "adjustments"] {
        assert_eq!(after[k], before[k], "{k} phai giu nguyen sau khi thu hoi phien");
    }
    assert_eq!(before["leases"][0]["seconds"], 1500, "co so lieu de so: {before}");
    assert_eq!(after["sessions_active"], 0, "phien da bi thu hoi: {after}");
}

// ---------- AC-AD09.6 ----------

/// AC-AD09.6: lease bi admin ngat => /renew bi tu choi `lease_ended`; tai khoan chua khoa thi mo lease MOI duoc.
#[test]
fn m9_ad09_6_lease_bi_ngat_renew_bi_tu_choi_va_mo_lease_moi_duoc() {
    let rig = rig();
    let u = app_user(&rig, 1);
    let l = lease_id(&rig.svc.start_lease(&u.ctx).unwrap());
    assert_eq!(send(&rig, &rig.a, "POST", &format!("/leases/{l}/terminate"), json!({"reason_code": "cost", "note": "kiem tra"})).status, 200);
    assert_eq!(rig.svc.renew(&u.ctx, &l).unwrap_err().code, "lease_ended");
    let l2 = rig.svc.start_lease(&u.ctx).expect("tai khoan chua khoa mo lease moi duoc");
    assert_ne!(lease_id(&l2), l);
}

// ---------- AC-AD12.10 ----------

/// AC-AD12.10: doi tran, bat va mo lai cong tac deu ghi audit dung ba ma `budget.update`, `service.pause`, `service.resume`.
#[test]
fn m9_ad12_10_doi_tran_bat_mo_lai_cong_tac_ghi_dung_ba_ma_audit() {
    let rig = rig();
    let cur = read(&rig, &rig.o, "/budget");
    let ver = cur["version"].as_i64().unwrap_or(0);
    let r = send(&rig, &rig.o, "PUT", "/budget", json!({"budget_day_usd": "5.00", "budget_month_usd": "50.00", "expected_version": ver, "reason": "kiem tra tran chi"}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(audit_n(&rig, "budget.update", "ok"), 1);
    assert_eq!(send(&rig, &rig.a, "POST", "/service/pause", json!({"level": 1, "reason": "kiem tra"})).status, 200);
    assert_eq!(send(&rig, &rig.a, "POST", "/service/resume", json!({"reason": "kiem tra xong"})).status, 200);
    assert_eq!(audit_n(&rig, "service.pause", "ok"), 1);
    assert_eq!(audit_n(&rig, "service.resume", "ok"), 1);
}

// ---------- AC-AD20.2 / AC-AD20.3 / AC-AD21.5 / AC-AD21.6 ----------

/// AC-AD20.2: `eff_s = 59` khong vao DAU, `eff_s = 60` thi vao; hai lease cung tai khoan trong ngay chi dem 1 nguoi.
/// AC-AD20.3: lease khong co tai khoan khong vao DAU nhung van vao so lease hop le.
#[test]
fn m9_ad20_2_ad20_3_dau_nguong_60_giay_mot_nguoi_mot_lan_va_khach_khong_vao_dau() {
    let rig = rig();
    let (a, b, c) = (app_user(&rig, 1), app_user(&rig, 2), app_user(&rig, 3));
    new_lease(&rig, "m9-a1", Some(&a.ctx.account_id), D + 100, 59, 0); // 59 giay: khong tinh
    new_lease(&rig, "m9-b1", Some(&b.ctx.account_id), D + 200, 60, 0); // 60 giay: tinh
    new_lease(&rig, "m9-c1", Some(&c.ctx.account_id), D + 300, 600, 0);
    new_lease(&rig, "m9-c2", Some(&c.ctx.account_id), D + 1000, 600, 0); // cung tai khoan: van chi 1 nguoi
    new_lease(&rig, "m9-n1", None, D + 400, 600, 0); // khach: khong vao DAU
    let v = read(&rig, &rig.o, "/analytics/summary?keys=dau,leases_qual");
    assert_eq!(metric_of(&v, "dau")["value"], 2, "chi b (60s) va c (2 lease) = 2 nguoi: {v}");
    assert_eq!(metric_of(&v, "leases_qual")["value"], 4, "b1, c1, c2 va lease khach (khong the thieu): {v}");
}

/// AC-AD21.5 (phan trung vi; `n` va nhan "n/a (n=3)" la phan hien thi o giao dien): 12 lease ket thuc `[60..3000]` => trung vi 900 giay; lease dang chay khong duoc dua vao.
#[test]
fn m9_ad21_5_trung_vi_phien_12_lease_la_900_giay_va_bo_lease_dang_chay() {
    let rig = rig();
    let u = app_user(&rig, 1);
    for (i, secs) in [60i64, 120, 300, 300, 600, 900, 900, 1200, 1800, 1800, 2400, 3000].iter().enumerate() {
        new_lease(&rig, &format!("m9-m{i}"), Some(&u.ctx.account_id), D + 10 + (i as i64) * 3000 % 40000, *secs, 0);
    }
    // Mot lease dang chay dai 100000 giay khong duoc keo trung vi.
    rig.svc.with_db(|c| {
        c.execute(
            "INSERT INTO lease (id, account_id, device_id, reserved_seconds, charged_seconds, provider_seconds, provisional_seconds, reported_seconds, reconnect_count, state, backend, key_prefix, started_at, last_heartbeat_at)
             VALUES ('m9-live', ?1, NULL, 3600, 0, 0, 0, 0, 0, 'active', 'simulated', 'k', ?2, ?3)",
            rusqlite::params![u.ctx.account_id, D + 20, D + 20 + 100_000.min(NOON - D - 20)],
        )
        .unwrap();
    });
    let v = read(&rig, &rig.o, "/overview");
    assert_eq!(v["customers"]["median_session_seconds"], 900, "{v}");
}

/// AC-AD21.6: lease co `reconnect_count > 0` van la MOT phien (khong nhan doi).
#[test]
fn m9_ad21_6_lease_noi_lai_van_la_mot_phien() {
    let rig = rig();
    let u = app_user(&rig, 1);
    new_lease(&rig, "m9-r1", Some(&u.ctx.account_id), D + 100, 600, 3);
    let v = read(&rig, &rig.o, "/analytics/summary?keys=leases_started,leases_qual");
    assert_eq!(metric_of(&v, "leases_started")["value"], 1, "{v}");
    assert_eq!(metric_of(&v, "leases_qual")["value"], 1, "{v}");
}

// ---------- AC-AD16.7 ----------

/// AC-AD16.7: moi ma audit trong Phu luc A cua spec deu co trong `AuditAction::ALL` va bang tra `audit_action_code`; khong thieu, khong du.
#[test]
fn m9_ad16_7_ma_audit_phu_luc_a_khop_catalog_va_bang_tra() {
    // 31 ma cua Phu luc A (spec-dashboard-quan-tri.md muc 15.A); 3 ma `revenue.*` them tu spec phan tich.
    let spec_codes: Vec<&str> = vec![
        "admin.login",
        "admin.logout",
        "account.view_detail",
        "account.lock",
        "account.unlock",
        "session.revoke_device",
        "session.revoke_account",
        "session.revoke_all",
        "lease.terminate",
        "service.pause",
        "service.resume",
        "budget.update",
        "pricing.update",
        "allowlist.add",
        "allowlist.remove",
        "blocked_v1.enable",
        "blocked_v1.disable",
        "quota.default_update",
        "quota.override_set",
        "quota.override_clear",
        "quota.adjust",
        "alert.rule_update",
        "alert.channel_update",
        "alert.recipient_update",
        "alert.snooze",
        "alert.test_send",
        "app_version.update",
        "feature.set",
        "secret.rotation_noted",
        "balance.note",
        "audit.export",
    ];
    let have: Vec<&str> = rlt_account_server::admin::audit::AuditAction::ALL.iter().map(|a| a.code()).collect();
    for c in &spec_codes {
        assert!(have.contains(c), "ma `{c}` cua Phu luc A khong co trong AuditAction::ALL");
    }
    assert_eq!(spec_codes.len(), 31);
    let extra: Vec<&&str> = have.iter().filter(|c| !spec_codes.contains(c)).collect();
    assert_eq!(extra, vec![&"revenue.scenario_update", &"revenue.entry_add", &"revenue.entry_void"], "chi duoc them ma revenue.* ngoai Phu luc A");
    assert_eq!(have.len(), 34);
    let rig = rig();
    let table: i64 = rig.svc.with_db(|c| c.query_row("SELECT COUNT(*) FROM audit_action_code", [], |r| r.get(0)).unwrap());
    assert_eq!(table as usize, have.len(), "bang tra phai khop catalog");
    for c in &have {
        let n: i64 = rig.svc.with_db(|cn| cn.query_row("SELECT COUNT(*) FROM audit_action_code WHERE code = ?1", [c], |r| r.get(0)).unwrap());
        assert_eq!(n, 1, "thieu `{c}` trong bang tra");
    }
}

// ---------- AC-AD01.4 ----------

/// AC-AD01.4: danh sach quan tri hong => API quan tri 503 `admin_unavailable`, API app van chay (`/healthz` va `POST /v1/auth/nonce` 200).
#[test]
fn m9_ad01_4_tep_quan_tri_hong_admin_503_nhung_api_app_van_chay() {
    let rig = rig();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    write_list(&rig.dir.join("admins.json"), "khong phai json");
    let mut req = get("/me");
    req.cookies.push(("rlt_admin".into(), rig.o.clone()));
    let r = rig.admin.handle(req);
    assert_eq!((r.status, json_of(&r)["error"].as_str()), (503, Some("admin_unavailable")), "{}", r.body);
    assert_eq!(app_call(&rig, "GET", "/healthz", &[], None, Value::Null).status, 200);
    let n = app_call(&rig, "POST", "/v1/auth/nonce", &[], None, Value::Null);
    assert_eq!(n.status, 200, "{}", n.body);
}

// ---------- AC-AD05.4 / AC-AD05.5 ----------

/// AC-AD05.4: xoa email CUOI CUNG cua allowlist bi tu choi (409 `would_empty_allowlist`), email van con.
#[test]
fn m9_ad05_4_xoa_email_cuoi_cung_bi_tu_choi_va_danh_sach_khong_doi() {
    let rig = rig();
    assert_eq!(send(&rig, &rig.o, "POST", "/allowlist", json!({"email": "chi1@example.test"})).status, 200);
    let n0 = q1(&rig, "SELECT COUNT(*) FROM app_allowlist");
    let r = send(&rig, &rig.o, "POST", "/allowlist/remove", json!({"email": "chi1@example.test"}));
    assert_eq!((r.status, err_code(&r).as_str()), (409, "would_empty_allowlist"), "{}", r.body);
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM app_allowlist"), n0);
    assert_eq!(audit_n(&rig, "allowlist.remove", "ok"), 0, "khong ghi 'ok' cho thao tac bi tu choi");
}

/// AC-AD05.5 (phan fail closed): kho allowlist doc loi luc dang nhap => tu choi, khong tao tai khoan.
/// Phan "canh bao Khan (banner)" cua AC chua co ma nguon: xem bao-cao-m9.md.
#[test]
fn m9_ad05_5_kho_allowlist_loi_thi_tu_choi_dang_nhap_khong_tao_tai_khoan() {
    let rig = rig();
    assert_eq!(send(&rig, &rig.o, "POST", "/allowlist", json!({"email": "ok@example.test"})).status, 200);
    let before = common::count(&rig.svc, "account");
    rig.svc.with_db(|c| c.execute_batch("ALTER TABLE app_allowlist RENAME TO app_allowlist_hong").unwrap());
    let r = common::login(&rig.svc, "sub-kho-loi", "ok@example.test", "dev-x");
    assert!(r.is_err(), "kho loi phai tu choi, khong duoc cho vao: {r:?}");
    assert_eq!(common::count(&rig.svc, "account"), before, "khong tao tai khoan");
}

// ---------- AC-AD14.8 ----------

/// AC-AD14.8: doi mac dinh, dat/xoa ghi de, dieu chinh gio deu ghi dung bon ma audit.
#[test]
fn m9_ad14_8_han_muc_ghi_dung_bon_ma_audit() {
    let rig = rig();
    let u = app_user(&rig, 1);
    let v = q1(&rig, "SELECT version FROM quota_default WHERE id = 1");
    let r = send(&rig, &rig.o, "PUT", "/config/quota-defaults", json!({"cap_day_seconds": 7200, "cap_month_seconds": 72000, "cap_warn_ratio": 0.8, "trial_seconds": 3600, "expected_version": v, "reason": "doi han muc mac dinh"}));
    assert_eq!(r.status, 200, "{}", r.body);
    let path = format!("/accounts/{}/quota-override", u.aref);
    assert_eq!(send(&rig, &rig.a, "PUT", &path, json!({"cap_day_seconds": 9000, "reason": "dat ghi de thu"})).status, 200);
    assert_eq!(send(&rig, &rig.a, "DELETE", &path, json!({"reason": "go ghi de thu"})).status, 200);
    assert_eq!(send(&rig, &rig.a, "POST", &format!("/accounts/{}/usage-adjustments", u.aref), json!({"delta_seconds": 600, "reason": "boi thuong su co"})).status, 200);
    for a in ["quota.default_update", "quota.override_set", "quota.override_clear", "quota.adjust"] {
        assert_eq!(audit_n(&rig, a, "ok"), 1, "thieu dong audit {a}");
    }
}

// ---------- AC-AD24.5 / AC-AD24.6 / AC-AD25.5 ----------

/// AC-AD24.5: tai khoan `trial` dong gop doanh thu 0 (kich ban), chi phi cua ho nam o dong "chi phi dung thu".
#[test]
fn m9_ad24_5_tai_khoan_trial_doanh_thu_0_chi_phi_vao_dong_dung_thu() {
    let rig = rig();
    let (a, b) = (app_user(&rig, 1), app_user(&rig, 2));
    new_lease(&rig, "m9-t1", Some(&a.ctx.account_id), D + 100, 1800, 0);
    new_lease(&rig, "m9-t2", Some(&b.ctx.account_id), D + 3000, 1800, 0);
    let v0 = read(&rig, &rig.o, "/config/revenue")["version"].as_i64().unwrap();
    let r = send(&rig, &rig.o, "PUT", "/config/revenue", json!({"plan_price_micro_usd_per_month": 9_990_000, "expected_version": v0, "reason": "gia du kien"}));
    assert_eq!(r.status, 200, "{}", r.body);
    let v = read(&rig, &rig.o, "/analytics/revenue");
    let sc = &v["tiers"]["scenario"];
    assert_eq!((sc["plan_accounts"].clone(), sc["revenue_micro_usd"].clone()), (json!(0), json!(0)), "{v}");
    assert!(v["cost"]["trial"]["high_micro_usd"].as_i64().unwrap() > 0, "chi phi dung thu phai co so: {v}");
    assert_eq!(v["cost"]["paying"]["high_micro_usd"], 0, "{v}");
}

/// AC-AD24.6 (nhanh n/a): thang truoc chua co du lieu => `ref` null va trang thai `na`, KHONG co delta N-1/N-7 cho doanh thu.
#[test]
fn m9_ad24_6_thang_truoc_chua_co_du_lieu_la_na_va_khong_co_delta_ngay() {
    let rig = rig();
    let v0 = read(&rig, &rig.o, "/config/revenue")["version"].as_i64().unwrap();
    assert_eq!(send(&rig, &rig.o, "PUT", "/config/revenue", json!({"plan_price_micro_usd_per_month": 9_990_000, "expected_version": v0, "reason": "gia du kien"})).status, 200);
    let v = read(&rig, &rig.o, "/analytics/revenue");
    let prev = &v["vs_prev_month"];
    if !prev.is_null() {
        for k in ["cost_high", "manual_net", "scenario"] {
            assert_eq!(prev[k]["ref"], Value::Null, "{k}: thang truoc chua co so: {prev}");
            assert_eq!(prev[k]["pct_state"], "na", "{k}: {prev}");
            assert_eq!(prev[k]["pct"], Value::Null, "{k}: {prev}");
        }
    }
    let s = v.to_string();
    assert!(!s.contains("delta_1d") && !s.contains("delta_7d") && !s.contains("pct_1d") && !s.contains("pct_7d"), "doanh thu khong co N-1/N-7: {s}");
}

/// AC-AD25.5: khoi tao tu trang thai trong, moi the doanh thu o trang thai chua cau hinh gia: khong co gia, khoan thu, kich ban nao do he thong dat san.
#[test]
fn m9_ad25_5_khoi_tao_trong_khong_co_gia_hay_khoan_thu_mau() {
    let rig = rig();
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM revenue_config WHERE plan_price_micro_usd_per_month IS NOT NULL"), 0);
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM revenue_entry"), 0);
    let v = read(&rig, &rig.o, "/analytics/revenue");
    assert_eq!(v["tiers"]["scenario"]["configured"], false, "{v}");
    assert_eq!(v["tiers"]["scenario"]["revenue_micro_usd"], Value::Null);
    assert_eq!(v["tiers"]["manual"]["entries"], 0);
    assert_eq!(v["margin"]["scenario"]["state"], "unavailable");
    assert!(v["preconditions"].as_array().unwrap().iter().any(|p| p == "scenario_price_not_set"));
}
