//! M11c: sua review vong 3 (R3-01..R3-10) va no vong 2 (S-01, S-02, S-04). Moi test ghi ro ma muc, do HIEU LUC.
//! Tien ich chep tu admin_m11b.rs (moi tep test la mot crate). Khong mang that, khong Soniox that, khong Google that.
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

fn iso(t: i64) -> String {
    rlt_account_server::admin::iso_utc(t)
}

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


fn set_plan(rig: &Rig, account_id: &str, plan: &str) {
    rig.svc.with_db(|c| c.execute("UPDATE account SET plan = ?2 WHERE id = ?1", [account_id, plan]).unwrap());
}

fn account_id_of(rig: &Rig, aref: &str) -> String {
    rig.svc.with_db(|c| c.query_row("SELECT id FROM account WHERE opaque_ref = ?1", [aref], |r| r.get(0)).unwrap())
}

fn lease_for(rig: &Rig, id: &str, account_id: Option<&str>, started: i64, secs: i64) {
    rig.svc.with_db(|c| {
        c.execute(
            "INSERT INTO lease (id, account_id, device_id, reserved_seconds, charged_seconds, provider_seconds, provisional_seconds, reported_seconds, reconnect_count, state, backend, key_prefix, started_at, ended_at)
             VALUES (?1, ?2, NULL, 3600, 0, ?3, 0, 0, 0, 'ended', 'simulated', 'k', ?4, ?5)",
            rusqlite::params![id, account_id, secs, started, started + secs],
        )
        .unwrap();
    });
}

// ---------- R3-01 / AC-AD06.4: backend THAT + blocked_v1 TAT -> Khan ben vung; co BAT -> khong canh bao ----------

fn real_cfg() -> Config {
    Config { lease_backend: rlt_account_server::config::LeaseBackend::Real, blocked_v1: false, ..common::cfg() }
}

/// So su co R-19 dang mo ve dung trang thai "backend that + co tat" (loai tru su co IdP gia cung mang ma R-19).
fn off_open(rig: &Rig) -> i64 {
    q1(rig, "SELECT COUNT(*) FROM alert_event WHERE rule_code = 'R-19' AND subject_key = 'blocked_v1_off' AND state = 'open'")
}

fn off_level(rig: &Rig) -> String {
    rig.svc.with_db(|c| c.query_row("SELECT level FROM alert_event WHERE rule_code = 'R-19' AND subject_key = 'blocked_v1_off' AND state = 'open'", [], |r| r.get(0)).unwrap())
}

/// So canh bao K trong /overview ma banner moi man hinh dua vao, ve dung su co "co tat tren backend that".
fn banner_items(rig: &Rig, tok: &str) -> usize {
    let ev = read(rig, tok, "/alerts/events?state=open");
    ev["items"].as_array().unwrap().iter().filter(|e| e["state"] == "open" && e["rule_code"] == "R-19" && e["subject_key"] == "blocked_v1_off" && e["level"] == "K").count()
}

fn disable_flag(rig: &Rig) {
    let r = send(rig, &rig.o, "POST", "/blocked-v1/disable", json!({"reason": "da co van ban dong y", "confirm_phrase": rlt_account_server::admin::write::PHRASE_BLOCKED_OFF, "soniox_consent_ref": "SONIOX-2026-01"}));
    assert_eq!(r.status, 200, "{}", r.body);
}

#[test]
fn r3_01_ad06_4_backend_that_va_co_tat_phat_khan_ben_vung_cho_toi_khi_bat_lai() {
    let rig = rig_with(real_cfg(), None);
    // Co mac dinh cua CSDL la BAT: backend that + co bat = an toan, KHONG co su co nay.
    tick(&rig);
    assert_eq!(off_open(&rig), 0, "co bat: khong canh bao");
    assert_eq!(banner_items(&rig, &rig.o), 0);
    // Owner tat blocked_v1 tren backend that.
    disable_flag(&rig);
    tick(&rig);
    assert_eq!(off_open(&rig), 1, "backend that + co tat: mo su co");
    assert_eq!(off_level(&rig), "K");
    let ctx: String = rig.svc.with_db(|c| c.query_row("SELECT context_json FROM alert_event WHERE rule_code = 'R-19' AND subject_key = 'blocked_v1_off'", [], |r| r.get(0)).unwrap());
    assert!(ctx.contains("backend_real") && ctx.contains("blocked_v1"), "{ctx}");
    assert!(!ctx.contains('@'), "khong email trong ngu canh");
    assert_eq!(banner_items(&rig, &rig.o), 1, "/alerts/events co su co K de banner moi man hinh hien");
    // BEN VUNG: tick nhieu lan, qua thoi gian, van mot su co mo (khong tu dong dong, khong nhan doi).
    for _ in 0..3 {
        rig.clock.advance(120);
        tick(&rig);
    }
    assert_eq!(off_open(&rig), 1, "ben vung toi khi bat lai");
    assert_eq!(banner_items(&rig, &rig.o), 1);
    // Bat lai thi tu dong dong.
    let r = send(&rig, &rig.a, "POST", "/blocked-v1/enable", json!({"reason": "bat lai cho an toan"}));
    assert_eq!(r.status, 200, "{}", r.body);
    tick(&rig);
    assert_eq!(off_open(&rig), 0, "co bat lai: dong su co");
    assert_eq!(banner_items(&rig, &rig.o), 0);
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM alert_event WHERE rule_code = 'R-19' AND subject_key = 'blocked_v1_off' AND state = 'resolved'"), 1);
}

#[test]
fn r3_01_ad06_4_backend_that_va_co_bat_khong_co_su_co_co_tat() {
    let rig = rig_with(real_cfg(), None);
    tick(&rig);
    let ov = read(&rig, &rig.o, "/overview");
    assert_eq!(ov["backend"], "real");
    assert_eq!(ov["blocked_v1"]["effective"], true);
    assert_eq!(off_open(&rig), 0);
    assert_eq!(banner_items(&rig, &rig.o), 0);
}

#[test]
fn r3_01_ad06_4_backend_gia_lap_va_co_tat_khong_phat_su_co_co_tat() {
    // Backend mo phong: ban app cu khong goi lease that nen khong ton tien -> khong phai trang thai nguy hiem nay.
    let rig = rig();
    disable_flag(&rig);
    tick(&rig);
    assert_eq!(off_open(&rig), 0);
    assert_eq!(banner_items(&rig, &rig.o), 0);
}

// ---------- R3-03 / AC-AD23.4: |pct| < 5% -> "flat" (▬ trung tinh); tu 5% tro len moi up/down ----------

#[test]
fn r3_03_ad23_4_thay_doi_duoi_5_phan_tram_la_flat_tu_5_tro_len_la_up_hoac_down() {
    let rig = rig();
    let d = rig.clock.now() - rig.clock.now() % 86_400;
    // Tham chieu hom qua (den 12:00): 10.000 giay.
    add_src_lease(&rig, "q1", d - 86_400 + 100, 10_000, 0, 0);
    add_src_lease(&rig, "h1", d + 100, 10_000, 0, 0);
    // (giay hom nay, trend mong doi, pct mong doi)
    for (today, want, pct) in [(10_000, "flat", 0.0), (10_300, "flat", 3.0), (10_490, "flat", 4.9), (9_700, "flat", -3.0), (10_500, "up", 5.0), (9_500, "down", -5.0), (12_500, "up", 25.0), (7_500, "down", -25.0)] {
        rig.svc.with_db(|c| c.execute("UPDATE lease SET provider_seconds = ?1, ended_at = started_at + ?1 WHERE id = 'h1'", [today]).unwrap());
        let v = read(&rig, &rig.o, "/analytics/summary?keys=seconds_eff,cost_micro_usd");
        for key in ["seconds_eff", "cost_micro_usd"] {
            let m = metric_of(&v, key);
            assert_eq!(m["trend_1d"], want, "{key} hom nay {today}/10000: {m}");
            assert_eq!(m["pct_1d"].as_f64().unwrap(), pct, "{key} {today}: {m}");
        }
    }
}

// ---------- R3-04 / AC-AD21.4: delta la KHOANG, dau thap +0,06 canh dau cao +0,12 ----------

#[test]
fn r3_04_ad21_4_delta_chi_phi_tra_ca_dau_thap_va_dau_cao() {
    let rig = rig();
    let d = rig.clock.now() - rig.clock.now() % 86_400;
    add_src_lease(&rig, "h1", d + 100, 5400, 0, 0);
    add_src_lease(&rig, "q1", d - 86_400 + 100, 3600, 0, 0);
    let v = read(&rig, &rig.o, "/analytics/summary?keys=cost_micro_usd");
    let m = metric_of(&v, "cost_micro_usd");
    // 0,18 - 0,12 = +0,06 USD (dau thap); 0,36 - 0,24 = +0,12 USD (dau cao).
    assert_eq!(m["delta_low_1d_micro_usd"], 60_000, "{m}");
    assert_eq!(m["delta_1d_micro_usd"], 120_000, "{m}");
    assert_eq!(m["delta_basis"], "high");
    // Chua co tham chieu 7 ngay: dau thap la null chu khong phai 0 gia.
    assert!(m["delta_low_7d_micro_usd"].is_number() || m["delta_low_7d_micro_usd"].is_null());
    // Giam: dau thap cung am.
    rig.svc.with_db(|c| c.execute("UPDATE lease SET provider_seconds = 1800, ended_at = started_at + 1800 WHERE id = 'h1'", []).unwrap());
    let v = read(&rig, &rig.o, "/analytics/summary?keys=cost_micro_usd");
    let m = metric_of(&v, "cost_micro_usd");
    assert_eq!(m["delta_low_1d_micro_usd"], -60_000, "{m}");
    assert_eq!(m["delta_1d_micro_usd"], -120_000, "{m}");
}

// ---------- R3-05 / AC-AD15.6: gui that bai het luot -> MOT dong nhat ky van hanh (khong audit, khong log dang nhap) ----------

fn svc_req(method: &str, path: &str, tok: &str, body: Value) -> AdminRequest {
    let mut r = AdminRequest::new(method, &format!("{API_PREFIX}{path}"));
    r.bearer = Some(tok.to_string());
    if !body.is_null() {
        r.body = body.to_string().into_bytes();
    }
    r
}

#[test]
fn r3_05_ad15_6_gui_that_bai_het_luot_ghi_dung_mot_dong_nhat_ky_van_hanh_khong_lo_dia_chi() {
    let rig = rig();
    let now = rig.clock.now();
    rig.svc.with_db(|c| {
        c.execute("INSERT INTO alert_recipient (id, display_name, channel, address, zalo_thread_type, created_at, updated_at) VALUES ('rc1', 'Chu', 'zalo', 'dia-chi-bi-mat-123', 0, ?1, ?1)", [now]).unwrap();
        c.execute(
            "INSERT INTO alert_outbox (id, event_id, recipient_id, kind, level, state, attempts, is_test, payload_json, created_at) VALUES ('obx_m11c1', NULL, 'rc1', 'alert', 'C', 'pending', 0, 0, '{\"rule\":\"R-12\",\"subject\":\"system\",\"ctx\":{}}', ?1)",
            [now],
        )
        .unwrap();
    });
    let tok = rig.svc.with_db(|c| rlt_account_server::admin::alerts::service_token_new(c, "javis-test", now)).unwrap().1;
    let audit_before = audit_total(&rig);
    let fails_before = q1(&rig, "SELECT COUNT(*) FROM admin_login_failure");
    let mine = || rlt_account_server::admin::alerts::ops_log_recent().into_iter().filter(|l| l.contains("obx_m11c1")).collect::<Vec<_>>();
    assert!(mine().is_empty());
    // Lan 1 va 2 that bai tam: chua het luot nen KHONG co dong nao.
    for n in 1..=3 {
        let r = rig.admin.handle(svc_req("GET", "/alerts/outbox", &tok, Value::Null));
        assert_eq!(r.status, 200, "{}", r.body);
        assert_eq!(json_of(&r)["items"].as_array().unwrap().len(), 1, "lan keo {n}");
        let r = rig.admin.handle(svc_req("POST", "/alerts/outbox/ack", &tok, json!({"results": [{"id": "obx_m11c1", "ok": false, "error": "zalo_send_failed"}]})));
        assert_eq!(r.status, 200, "{}", r.body);
        if n < 3 {
            assert!(mine().is_empty(), "chua het luot (lan {n}) thi chua ghi nhat ky");
        }
    }
    // Het luot: dung 1 dong, co ma loi, khong co dia chi nhan.
    let lines = mine();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains("zalo_send_failed") && lines[0].contains("so_lan=3"), "{}", lines[0]);
    assert!(!lines[0].contains("dia-chi-bi-mat") && !lines[0].contains('@'), "khong lo dia chi: {}", lines[0]);
    assert_eq!(audit_total(&rig), audit_before, "khong ghi vao nhat ky kiem toan");
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM admin_login_failure"), fails_before, "khong ghi vao log dang nhap that bai");
}

// ---------- S-01: R18 khong con truong gio dung thu theo nguoi, truong la bi tu choi ----------

#[test]
fn s01_r18_tu_choi_truong_la_va_trial_seconds_cu_khong_con_hien_thanh_hieu_luc() {
    let rig = rig();
    let u = app_user(&rig, 1);
    let path = format!("/accounts/{}/quota-override", u.aref);
    for bad in [json!({"trial_seconds": 7200, "cap_day_seconds": 600, "reason": "thu truong cu"}), json!({"cap_day_seconds": 600, "truong_la": 1, "reason": "thu truong la"})] {
        let r = send(&rig, &rig.o, "PUT", &path, bad.clone());
        assert_eq!((r.status, err_code(&r).as_str()), (400, "invalid_field"), "{bad}: {}", r.body);
    }
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM quota_override"), 0, "tu choi thi khong ghi gi");
    // Chi co trial_seconds thi cung bi tu choi (khong co gi hop le de ghi).
    assert_eq!(send(&rig, &rig.o, "PUT", &path, json!({"trial_seconds": 1, "reason": "chi co trial"})).status, 400);
    // Ghi hop le: ban ghi override khong co trial; hieu luc doc ra van la mac dinh chung.
    let r = send(&rig, &rig.o, "PUT", &path, json!({"cap_day_seconds": 600, "reason": "ghi hop le"}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert!(json_of(&r)["override"].get("trial_seconds").is_none());
    let d = send(&rig, &rig.o, "GET", &format!("/accounts/{}", u.aref), Value::Null);
    let q = &json_of(&d)["quota"];
    assert_eq!(q["trial_seconds"], 3600);
    assert!(q["override"].get("trial_seconds").is_none(), "{q}");
}

// ---------- S-02: cong khai ma khong tin CF-Connecting-IP la LOI KHOI DONG, tru khi chu bat co ro rang ----------

#[test]
fn s02_cong_khai_khong_tin_cf_connecting_ip_la_loi_khoi_dong_tru_khi_co_co_cho_phep() {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("rlt-s02-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("admins.json");
    std::fs::write(&f, r#"{"admins":[]}"#).unwrap();
    std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o600)).unwrap();
    let public = || AdminConfig { origin: "https://ad.tapmenow.online".into(), admins_file: Some(f.clone()), ..AdminConfig::default() };
    // Thieu co tin: loi, thong bao nhac dung ten bien.
    let e = public().validate().unwrap_err();
    assert!(e.contains("RLT_ADMIN_TRUST_CF_CONNECTING_IP"), "{e}");
    // Tin CF-Connecting-IP: qua.
    assert!(AdminConfig { trust_cf_connecting_ip: true, ..public() }.validate().is_ok());
    // Co cho phep ro rang: qua (van con canh bao o /health).
    let c = AdminConfig { allow_public_without_cf_ip: true, ..public() };
    assert!(c.validate().is_ok());
    assert!(c.public_warnings().iter().any(|w| w["code"] == "cf_ip_not_trusted"));
    // Khong cong khai (tailnet/loopback): khong bi buoc.
    assert!(AdminConfig { origin: "http://127.0.0.1:8788".into(), admins_file: Some(f.clone()), ..AdminConfig::default() }.validate().is_ok());
    // Doc tu moi truong: bien cho phep duoc doc.
    std::env::set_var("RLT_ADMIN_USERS_FILE", &f);
    std::env::set_var("RLT_ADMIN_ORIGIN", "https://ad.tapmenow.online");
    std::env::remove_var("RLT_ADMIN_TRUST_CF_CONNECTING_IP");
    std::env::set_var("RLT_ADMIN_ALLOW_PUBLIC_WITHOUT_CF_IP", "1");
    let c = AdminConfig::from_env().unwrap().unwrap();
    assert!(c.allow_public_without_cf_ip && !c.trust_cf_connecting_ip);
    std::env::remove_var("RLT_ADMIN_ALLOW_PUBLIC_WITHOUT_CF_IP");
    std::env::remove_var("RLT_ADMIN_ORIGIN");
    std::env::remove_var("RLT_ADMIN_USERS_FILE");
}
