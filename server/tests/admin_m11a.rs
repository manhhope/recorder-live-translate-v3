//! M11a: dong 8 AC con thieu (AD05.5, AD09.2, AD11.6, AD13.2, AD14.7, AD20.5, AD21.3, AD23.7). Moi test ghi ro AC.
//! Tien ich chep tu admin_m9.rs (moi tep test la mot crate). Khong mang that, khong Soniox that, khong Google that.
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


fn tick(rig: &Rig) {
    rig.admin.alerts_tick();
}

fn open_events(rig: &Rig, code: &str) -> i64 {
    q1(rig, &format!("SELECT COUNT(*) FROM alert_event WHERE rule_code = '{code}' AND state = 'open'"))
}

// ---------- AC-AD05.5: kho danh sach quan tri loi -> tu choi dang nhap + canh bao Khan ----------

#[test]
fn ad05_5_kho_danh_sach_loi_tu_choi_dang_nhap_va_mo_canh_bao_khan() {
    let rig = rig();
    tick(&rig);
    assert_eq!(open_events(&rig, "R-19"), 0, "kho tot: khong co canh bao");
    // Lam hong kho: tep danh sach thanh JSON sai.
    let file = rig.dir.join("admins.json");
    write_list(&file, "{ khong phai json");
    // Dang nhap bi tu choi (fail closed): API tra 503 admin_unavailable, ke ca voi phien dang co.
    let r = rig.admin.handle(get("/auth/google/start"));
    assert_eq!(r.status, 503, "{}", r.body);
    assert_eq!(err_code(&r), "admin_unavailable");
    // Canh bao Khan mo ra, o muc K, hien trong banner (active_alerts cua /overview).
    tick(&rig);
    assert_eq!(open_events(&rig, "R-19"), 1);
    let lvl: String = rig.svc.with_db(|c| c.query_row("SELECT level FROM alert_event WHERE rule_code = 'R-19' AND state = 'open'", [], |r| r.get(0)).unwrap());
    assert_eq!(lvl, "K");
    let ctx: String = rig.svc.with_db(|c| c.query_row("SELECT context_json FROM alert_event WHERE rule_code = 'R-19' AND state = 'open'", [], |r| r.get(0)).unwrap());
    assert!(ctx.contains("admin_store_error"), "{ctx}");
    assert!(!ctx.contains("@"), "khong email trong ngu canh");
    // Tick lai khong nhan doi su co.
    tick(&rig);
    assert_eq!(open_events(&rig, "R-19"), 1);
    // Khoi phuc kho: dang nhap duoc, su co tu dong dong, banner Khan het.
    write_list(&file, &format!(r#"{{"admins":[{{"email":"{OWNER}","role":"owner"}}]}}"#));
    let tok = login_admin(&rig, OWNER);
    tick(&rig);
    assert_eq!(open_events(&rig, "R-19"), 0, "kho tot lai: dong su co");
    let ov = read(&rig, &tok, "/overview");
    assert!(ov["active_alerts"].as_array().unwrap().iter().all(|a| a["level"] != "K"));
}

// ---------- AC-AD09.2: capacity_full_24h co nguon that ----------

#[test]
fn ad09_2_capacity_full_24h_dem_dung_so_lan_bi_tu_choi_vi_day() {
    // tran 3: cap khi dang < 2 (xem tests/lease.rs).
    let cfg = Config { stream_cap: 3, ..app_cfg() };
    let rig = rig_with(cfg, None);
    assert_eq!(read(&rig, &rig.o, "/overview")["capacity_full_24h"], 0, "chua co lan nao: so 0 that, khong con null");
    let u: Vec<AppUser> = (1..=4).map(|n| app_user(&rig, n)).collect();
    rig.svc.start_lease(&u[0].ctx).unwrap();
    rig.svc.start_lease(&u[1].ctx).unwrap();
    // Hai lan bi tu choi vi day.
    for i in [2, 3, 2] {
        let e = rig.svc.start_lease(&u[i].ctx).unwrap_err();
        assert_eq!((e.status, e.code), (503, "capacity_full"));
    }
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM capacity_event"), 3);
    let ov = read(&rig, &rig.o, "/overview");
    assert_eq!(ov["capacity_full_24h"], 3, "dem dung 3 lan, khong phai null hay 0 co dinh");
    assert_eq!(read(&rig, &rig.o, "/leases?state=active")["capacity_full_24h"], 3);
    // Bang dem khong chua danh tinh.
    let cols: Vec<String> = rig.svc.with_db(|c| c.prepare("SELECT name FROM pragma_table_info('capacity_event')").unwrap().query_map([], |r| r.get(0)).unwrap().map(|x| x.unwrap()).collect());
    assert_eq!(cols, vec!["id".to_string(), "at".to_string()]);
    // Qua 24 gio thi roi khoi so dem.
    // Viewer cung doc duoc con so van hanh nay.
    assert_eq!(read(&rig, &rig.v, "/overview")["capacity_full_24h"], 3);
    rig.clock.advance(86_400 + 10);
    let tok = login_admin(&rig, OWNER); // phien cu het han sau 24 gio
    assert_eq!(read(&rig, &tok, "/overview")["capacity_full_24h"], 0);
}

// ---------- AC-AD14.7: loc tai khoan da dung >= N% han muc ----------

fn add_acct_usage(rig: &Rig, id: &str, account_id: &str, secs: i64) {
    let now = rig.clock.now();
    rig.svc.with_db(|c| {
        c.execute(
            "INSERT INTO lease (id, account_id, device_id, reserved_seconds, charged_seconds, provider_seconds, provisional_seconds, reported_seconds, reconnect_count, state, backend, key_prefix, started_at, ended_at)
             VALUES (?1, ?2, NULL, 36000, 0, ?3, 0, 0, 0, 'ended', 'simulated', 'k', ?4, ?5)",
            rusqlite::params![id, account_id, secs, now - 60, now],
        )
        .unwrap();
    });
}

#[test]
fn ad14_7_loc_tai_khoan_da_dung_tu_80_phan_tram_han_muc() {
    let rig = rig();
    let u: Vec<AppUser> = (1..=3).map(|n| app_user(&rig, n)).collect();
    let id = |r: &Rig, a: &str| -> String { r.svc.with_db(|c| c.query_row("SELECT id FROM account WHERE opaque_ref = ?1", [a], |x| x.get(0)).unwrap()) };
    let cap: i64 = rig.svc.with_db(|c| c.query_row("SELECT cap_day_seconds FROM quota_default WHERE id = 1", [], |r| r.get(0)).unwrap());
    assert!(cap > 0);
    add_acct_usage(&rig, "l-80", &id(&rig, &u[0].aref), cap * 80 / 100); // dung 80%
    add_acct_usage(&rig, "l-79", &id(&rig, &u[1].aref), cap * 79 / 100 - 1); // 79%: chua toi
    // u[2]: khong dung gi.
    let refs = |v: &Value| -> Vec<String> { v["items"].as_array().unwrap().iter().map(|i| i["account_ref"].as_str().unwrap().to_string()).collect() };
    let all = read(&rig, &rig.o, "/accounts");
    assert_eq!(all["total"], 3, "khong loc thi du 3 tai khoan");
    let f = read(&rig, &rig.o, "/accounts?used_ge_pct=80");
    assert_eq!(f["total"], 1);
    assert_eq!(refs(&f), vec![u[0].aref.clone()], "chi tai khoan dung dung 80% khop");
    let f = read(&rig, &rig.o, "/accounts?used_ge_pct=70");
    assert_eq!(f["total"], 2, "ha nguong xuong 70 thi them tai khoan 79%");
    // Tham so sai bi tu choi, khong bi bo qua lang le.
    for bad in ["0", "101", "abc", "-5"] {
        let r = send(&rig, &rig.o, "GET", &format!("/accounts?used_ge_pct={bad}"), json!(null));
        assert_eq!(r.status, 400, "used_ge_pct={bad}");
    }
}

// ---------- AC-AD11.6: chu nhap so du Soniox, he thong uoc tinh con lai, co audit ----------

#[test]
fn ad11_6_nhap_so_du_soniox_uoc_tinh_con_lai_tru_di_chi_tieu_sau_moc_va_ghi_audit() {
    let rig = rig();
    let now = rig.clock.now();
    // Chua nhap: null (UI hien "chua nhap"), khong phai so bia.
    assert_eq!(read(&rig, &rig.o, "/budget")["balance_note"], Value::Null);
    // Chi owner duoc nhap (budget.write); admin/viewer bi tu choi va khong de lai dau vet ghi.
    for t in [&rig.a, &rig.v] {
        let r = send(&rig, t, "PUT", "/balance-note", json!({"balance_usd": "10", "as_of": iso(now - 7200)}));
        assert_eq!(r.status, 403, "{}", r.body);
    }
    assert_eq!(audit_n(&rig, "balance.note", "ok"), 0);
    let high = read(&rig, &rig.o, "/budget")["pricing"]["high_usd_per_hour"].as_f64().unwrap();
    // So du 10 USD luc now-2h; 1800 giay dung SAU moc va 900 giay dung TRUOC moc.
    add_usage(&rig, "after", 1800, now - 3600);
    add_usage(&rig, "before", 900, now - 4 * 3600);
    let r = send(&rig, &rig.o, "PUT", "/balance-note", json!({"balance_usd": "10", "as_of": iso(now - 7200), "note": "nap Soniox"}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(audit_n(&rig, "balance.note", "ok"), 1, "moi lan nhap deu co audit");
    let b = read(&rig, &rig.o, "/budget")["balance_note"].clone();
    let spent = high * 1800.0 / 3600.0;
    assert!((b["est_spent_since_usd"].as_f64().unwrap() - spent).abs() < 1e-6, "chi tinh phan dung sau moc: {b}");
    assert!((b["est_remaining_usd"].as_f64().unwrap() - (10.0 - spent)).abs() < 1e-6, "{b}");
    assert_eq!(b["estimate"], true, "luon gan nhan uoc tinh");
    assert_eq!(read(&rig, &rig.o, "/spend")["balance_note"]["est_remaining_usd"], b["est_remaining_usd"]);
}

fn iso(t: i64) -> String {
    rlt_account_server::admin::iso_utc(t)
}

// ---------- AC-AD21.3 va AC-AD23.7: nhan nguon tron + computed_at ----------

fn add_src_lease(rig: &Rig, id: &str, started: i64, provider: i64, reported: i64, observed: i64) {
    rig.svc.with_db(|c| {
        c.execute(
            "INSERT INTO lease (id, account_id, device_id, reserved_seconds, charged_seconds, provider_seconds, provisional_seconds, reported_seconds, reconnect_count, state, backend, key_prefix, started_at, ended_at)
             VALUES (?1, NULL, NULL, 3600, 0, ?2, 0, ?3, 0, 'ended', 'simulated', 'k', ?4, ?5)",
            rusqlite::params![id, provider, reported, started, started + if observed > 0 { observed } else { 1 }],
        )
        .unwrap();
    });
}

fn metric_of<'a>(v: &'a Value, key: &str) -> &'a Value {
    v["metrics"].as_array().unwrap().iter().find(|m| m["key"] == key).unwrap_or_else(|| panic!("khong co khoa {key}"))
}

#[test]
fn ad21_3_ky_tron_nguon_tra_ty_le_tung_nguon_khong_tron_ngam() {
    let rig = rig();
    let day0 = rig.clock.now() - rig.clock.now() % 86_400;
    // Mot nguon duy nhat: nhan don, khong co ty le.
    add_src_lease(&rig, "r1", day0 + 10, 600, 0, 0);
    let v = read(&rig, &rig.o, "/analytics/summary?keys=seconds_eff");
    assert_eq!(metric_of(&v, "seconds_eff")["source_label"], "reconciled");
    assert_eq!(metric_of(&v, "seconds_eff")["source_mix"], Value::Null);
    // Them 200 giay reported va 200 giay observed => 600/1000, 200/1000, 200/1000.
    add_src_lease(&rig, "r2", day0 + 20, 0, 200, 0);
    add_src_lease(&rig, "r3", day0 + 30, 0, 0, 200);
    let v = read(&rig, &rig.o, "/analytics/summary?keys=seconds_eff");
    let m = metric_of(&v, "seconds_eff");
    assert_eq!(m["source_label"], "mixed");
    assert_eq!(m["source_mix"], json!({"reconciled_pct": 60, "reported_pct": 20, "observed_pct": 20}), "{m}");
    assert_eq!(m["value"], 1000);
}

#[test]
fn ad23_7_so_lieu_co_computed_at_theo_dong_ho_may_chu_de_giao_dien_tinh_du_lieu_cu() {
    let rig = rig();
    let t0 = rig.clock.now();
    let v = read(&rig, &rig.o, "/analytics/summary?keys=seconds_eff");
    assert_eq!(v["computed_at"], iso(t0));
    rig.clock.advance(121);
    let v = read(&rig, &rig.o, "/analytics/summary?keys=seconds_eff");
    assert_eq!(v["computed_at"], iso(t0 + 121), "moi lan doc tinh lai: computed_at di theo dong ho");
    assert_eq!(read(&rig, &rig.o, "/overview")["computed_at"], iso(t0 + 121));
}
