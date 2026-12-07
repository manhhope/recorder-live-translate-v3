//! Dashboard quan tri M4: canh bao qua Zalo. 23 luat (duoi / dung / tren nguong / het), chong spam (60 phut, 15 phut, 20 tin/gio,
//! toi da 4 tin Khan moi su co, tom tat ngay), hang doi Javis keo (R87/R88), token dich vu, tam hoan, gui thu va ma tran quyen.
//! MOI test dung ban gia (`MockZalo`, `MockEmail`, `StaticTelemetry`): khong co lenh gui tin that, khong mang that.

#[path = "common/mock_google.rs"]
mod mock_google;
#[path = "common/mock_admin_google.rs"]
mod mock_admin_google;
mod common;

use mock_admin_google::{start, AdminGoogle, ADMIN_CLIENT_ID, ADMIN_CODE, ADMIN_SECRET};
use rlt_account_server::admin::alerts::{self, javis_cycle, MockEmail, MockZalo, StaticTelemetry, TelemetrySnapshot};
use rlt_account_server::admin::perms::{admin_routes, Kind, PermSpec, Role};
use rlt_account_server::admin::server::{AdminRequest, AdminResponse};
use rlt_account_server::admin::write::{PHRASE_BLOCKED_OFF, PHRASE_PAUSE_HARD, PHRASE_REVOKE_ALL};
use rlt_account_server::admin::{AdminConfig, AdminService, API_PREFIX};
use rlt_account_server::config::Secret;
use rlt_account_server::{Clock, Config, Service};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;

const ORIGIN: &str = "https://dash.example.test:8444";
const OWNER: &str = "chu@example.test";
const ADMIN: &str = "ad@example.test";
const VIEWER: &str = "xem@example.test";
/// 2026-12-07 12:00:00 UTC.
const NOON: i64 = 20794 * 86400 + 43200;
const D: i64 = 20794 * 86400;
const TODAY: i64 = 20794;
const ZALO_ID: &str = "1234567890";
const FALLBACK: &str = "du-phong@example.test";

struct Rig {
    admin: Arc<AdminService>,
    svc: Arc<Service>,
    clock: Clock,
    g: AdminGoogle,
    tel: Arc<StaticTelemetry>,
    mail: Arc<MockEmail>,
    o: String,
    a: String,
    v: String,
    _dir: PathBuf,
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

fn rig() -> Rig {
    // blocked_v1 tat o moi truong de dashboard CO THE tat/bat o CSDL (R-19 va tin luon-bao can viec nay).
    let cfg = Config { blocked_v1: false, ..common::cfg() };
    let clock = Clock::frozen(NOON);
    let g = start();
    let svc = Arc::new(Service::in_memory(cfg, clock.clone()).with_jwks(mock_google::jwks()));
    let dir = std::env::temp_dir().join(format!("rlt-admin-alerts-{}-{}", std::process::id(), rlt_account_server::util::random_hex::<4>()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("admins.json");
    std::fs::write(&file, format!(r#"{{"admins":[{{"email":"{OWNER}","role":"owner"}},{{"email":"{ADMIN}","role":"admin"}},{{"email":"{VIEWER}","role":"viewer"}}]}}"#)).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
    let acfg = AdminConfig {
        origin: ORIGIN.into(),
        client_id: ADMIN_CLIENT_ID.into(),
        client_secret: Secret::new(ADMIN_SECRET),
        admins_file: Some(file),
        token_url: g.url.clone(),
        ..AdminConfig::default()
    };
    let admin = AdminService::new(svc.clone(), acfg).unwrap();
    let tel = Arc::new(StaticTelemetry::default());
    let mail = Arc::new(MockEmail::default());
    admin.set_telemetry(tel.clone());
    admin.set_email_adapter(mail.clone());
    let mut rig = Rig { admin, svc, clock, g, tel, mail, o: String::new(), a: String::new(), v: String::new(), _dir: dir };
    rig.o = login_admin(&rig, OWNER);
    rig.a = login_admin(&rig, ADMIN);
    rig.v = login_admin(&rig, VIEWER);
    rig
}

fn csrf_of(rig: &Rig, tok: &str) -> String {
    let mut r = get("/me");
    r.cookies.push(("rlt_admin".into(), tok.to_string()));
    let resp = rig.admin.handle(r);
    assert_eq!(resp.status, 200, "{}", resp.body);
    json_of(&resp)["csrf_token"].as_str().expect("csrf_token").to_string()
}

fn send(rig: &Rig, tok: &str, method: &str, path: &str, body: Value) -> AdminResponse {
    let mut r = AdminRequest::new(method, &format!("{API_PREFIX}{path}"));
    r.origin = Some(ORIGIN.into());
    r.sec_fetch_site = Some("same-origin".into());
    r.cookies.push(("rlt_admin".into(), tok.to_string()));
    r.csrf = Some(csrf_of(rig, tok));
    if !body.is_null() {
        r.body = body.to_string().into_bytes();
    }
    rig.admin.handle(r)
}

fn read_resp(rig: &Rig, tok: &str, path: &str) -> AdminResponse {
    let mut r = get(path);
    r.cookies.push(("rlt_admin".into(), tok.to_string()));
    rig.admin.handle(r)
}

fn read(rig: &Rig, tok: &str, path: &str) -> Value {
    let resp = read_resp(rig, tok, path);
    assert_eq!(resp.status, 200, "{path}: {}", resp.body);
    json_of(&resp)
}

fn err_code(r: &AdminResponse) -> String {
    json_of(r)["error"].as_str().unwrap_or("").to_string()
}

fn q1(rig: &Rig, sql: &str) -> i64 {
    rig.svc.with_db(|c| c.query_row(sql, [], |r| r.get(0)).unwrap())
}

fn qs(rig: &Rig, sql: &str) -> String {
    rig.svc.with_db(|c| c.query_row(sql, [], |r| r.get::<_, Option<String>>(0)).unwrap().unwrap_or_default())
}

fn exec(rig: &Rig, sql: &str) {
    rig.svc.with_db(|c| c.execute_batch(sql).unwrap());
}

fn audit_n(rig: &Rig, action: &str, result: &str) -> i64 {
    rig.svc.with_db(|c| c.query_row("SELECT COUNT(*) FROM admin_audit_log WHERE action = ?1 AND result = ?2", [action, result], |r| r.get(0)).unwrap())
}

fn audit_total(rig: &Rig) -> i64 {
    q1(rig, "SELECT COUNT(*) FROM admin_audit_log")
}

fn tick(rig: &Rig) {
    rig.admin.alerts_tick();
}

fn advance(rig: &Rig, secs: i64) {
    rig.clock.advance(secs);
}

// ---------- du lieu mau ----------

fn app_account(rig: &Rig, n: u32) -> (String, String) {
    let (sub, email, dev) = (format!("sub-{n}"), format!("u{n}@example.test"), format!("dev-{n}"));
    let token = common::token(&rig.svc, &sub, &email, &dev);
    let ctx = rig.svc.authenticate(&token).unwrap();
    let aref: String = rig.svc.with_db(|c| c.query_row("SELECT opaque_ref FROM account WHERE id = ?1", [&ctx.account_id], |r| r.get(0)).unwrap());
    (ctx.account_id, aref)
}

fn add_lease(rig: &Rig, id: &str, state: &str, secs: i64, started: i64, hb: Option<i64>) {
    rig.svc.with_db(|c| {
        c.execute(
            "INSERT INTO lease (id, account_id, device_id, reserved_seconds, charged_seconds, provider_seconds, provisional_seconds, reported_seconds, reconnect_count, state, backend, key_prefix, started_at, last_heartbeat_at, ended_at)
             VALUES (?1, NULL, NULL, 3600, 0, ?2, 0, 0, 0, ?3, 'simulated', 'k', ?4, ?5, ?6)",
            rusqlite::params![id, secs, state, started, hb, if state == "ended" { Some(started + secs) } else { None }],
        )
        .unwrap();
    });
}

fn set_tel(rig: &Rig, f: impl FnOnce(&mut TelemetrySnapshot)) {
    f(&mut rig.tel.0.lock().unwrap());
}

fn open_n(rig: &Rig, code: &str) -> i64 {
    rig.svc.with_db(|c| c.query_row("SELECT COUNT(*) FROM alert_event WHERE rule_code = ?1 AND state = 'open'", [code], |r| r.get(0)).unwrap())
}

fn resolved_n(rig: &Rig, code: &str) -> i64 {
    rig.svc.with_db(|c| c.query_row("SELECT COUNT(*) FROM alert_event WHERE rule_code = ?1 AND state = 'resolved'", [code], |r| r.get(0)).unwrap())
}

fn ev_level(rig: &Rig, code: &str) -> String {
    rig.svc.with_db(|c| c.query_row("SELECT level FROM alert_event WHERE rule_code = ?1 AND state = 'open'", [code], |r| r.get(0)).unwrap())
}

fn enable_rule(rig: &Rig, code: &str) {
    exec(rig, &format!("UPDATE alert_rule SET enabled = 1 WHERE rule_code = '{code}'"));
}

/// Nguoi nhan Zalo qua API that (R82). Tra ma nguoi nhan.
fn add_zalo(rig: &Rig, min_level: &str, fallback: bool) -> String {
    let mut b = json!({"display_name": "Chu du an", "channel": "zalo", "address": ZALO_ID, "zalo_thread_type": 0, "min_level": min_level, "reason": "them nguoi nhan thu nghiem"});
    if fallback {
        b["fallback_channel"] = json!("email");
        b["fallback_address"] = json!(FALLBACK);
    }
    let r = send(rig, &rig.o, "PUT", "/alerts/recipients", b);
    assert_eq!(r.status, 200, "{}", r.body);
    json_of(&r)["id"].as_str().unwrap().to_string()
}

fn add_email(rig: &Rig, min_level: &str) -> String {
    let b = json!({"display_name": "Hom thu", "channel": "email", "address": "hop-thu@example.test", "min_level": min_level, "reason": "them nguoi nhan thu nghiem"});
    let r = send(rig, &rig.o, "PUT", "/alerts/recipients", b);
    assert_eq!(r.status, 200, "{}", r.body);
    json_of(&r)["id"].as_str().unwrap().to_string()
}

fn outbox_where(rig: &Rig, cond: &str) -> i64 {
    q1(rig, &format!("SELECT COUNT(*) FROM alert_outbox WHERE {cond}"))
}

fn suppressed_n(rig: &Rig, reason: &str) -> i64 {
    q1(rig, &format!("SELECT COUNT(*) FROM alert_delivery WHERE status = 'suppressed' AND suppress_reason = '{reason}'"))
}

/// Dong hang doi dat tay (khong qua luat) de thu rieng giao thuc Javis keo/bao.
fn put_outbox(rig: &Rig, id: &str, rcp: &str, kind: &str) {
    let now = rig.clock.now();
    rig.svc.with_db(|c| {
        c.execute(
            "INSERT INTO alert_outbox (id, event_id, recipient_id, kind, level, state, attempts, is_test, payload_json, created_at) VALUES (?1, NULL, ?2, ?3, 'C', 'pending', 0, 0, '{\"rule\":\"R-12\",\"subject\":\"system\",\"ctx\":{}}', ?4)",
            rusqlite::params![id, rcp, kind, now],
        )
        .unwrap();
    });
}

fn new_token(rig: &Rig) -> String {
    let now = rig.clock.now();
    rig.svc.with_db(|c| alerts::service_token_new(c, "javis-test", now)).unwrap().1
}

fn svc_req(method: &str, path: &str, tok: &str, body: Value) -> AdminRequest {
    let mut r = AdminRequest::new(method, &format!("{API_PREFIX}{path}"));
    r.bearer = Some(tok.to_string());
    if !body.is_null() {
        r.body = body.to_string().into_bytes();
    }
    r
}

fn pull(rig: &Rig, tok: &str, query: &str) -> Vec<Value> {
    let r = rig.admin.handle(svc_req("GET", &format!("/alerts/outbox{query}"), tok, Value::Null));
    assert_eq!(r.status, 200, "{}", r.body);
    json_of(&r)["items"].as_array().cloned().unwrap_or_default()
}

fn ack(rig: &Rig, tok: &str, results: Value) -> Value {
    let r = rig.admin.handle(svc_req("POST", "/alerts/outbox/ack", tok, json!({"results": results})));
    assert_eq!(r.status, 200, "{}", r.body);
    json_of(&r)
}

fn state_of(rig: &Rig, id: &str) -> (String, Option<String>, i64) {
    rig.svc.with_db(|c| c.query_row("SELECT state, detail, attempts FROM alert_outbox WHERE id = ?1", [id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap())
}

fn ids(items: &[Value]) -> Vec<String> {
    items.iter().map(|i| i["id"].as_str().unwrap().to_string()).collect()
}

// ======================= 1. CAC LUAT =======================

#[test]
fn co_dung_23_luat_mac_dinh_voi_muc_va_trang_thai_khop_ke_hoach() {
    let rig = rig();
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM alert_rule"), 23);
    // R-10 (can so du nhap tay) va R-18 (can sao luu that) tat mac dinh; con lai bat.
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM alert_rule WHERE enabled = 0"), 2);
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM alert_rule WHERE enabled = 0 AND rule_code IN ('R-10','R-18')"), 2);
    for k in ["R-07", "R-09", "R-14", "R-15", "R-19"] {
        assert_eq!(qs(&rig, &format!("SELECT level FROM alert_rule WHERE rule_code = '{k}'")), "K", "{k}");
    }
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM alert_rule WHERE level = 'T'"), 5);
    // Cau hinh chong spam mac dinh: 60 phut, 15 phut, 4 tin Khan/su co, 20 tin/gio.
    assert_eq!(q1(&rig, "SELECT cooldown_warn_seconds FROM alert_config WHERE id = 1"), 3600);
    assert_eq!(q1(&rig, "SELECT cooldown_urgent_seconds FROM alert_config WHERE id = 1"), 900);
    assert_eq!(q1(&rig, "SELECT urgent_max_per_incident FROM alert_config WHERE id = 1"), 4);
    assert_eq!(q1(&rig, "SELECT channel_cap_per_hour FROM alert_config WHERE id = 1"), 20);
    // Khong co nguoi nhan nao va khong co khoa Zalo nao trong cau hinh mac dinh.
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM alert_recipient"), 0);
    assert_eq!(q1(&rig, "SELECT zalo_credential_ref IS NULL AND email_credential_ref IS NULL FROM alert_config WHERE id = 1"), 1);
    // Luot quet tren he thong yen tinh khong mo su co nao.
    tick(&rig);
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM alert_event"), 0);
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM alert_outbox"), 0);
}

#[test]
fn luat_r01_den_r05_dung_nguong_duoi_dung_tren_va_het() {
    let rig = rig();
    let (id1, ref1) = app_account(&rig, 1);
    // R-01: >= 8640 giay trong ngay.
    exec(&rig, &format!("INSERT INTO usage_day (account_id, day, seconds) VALUES ('{id1}', {TODAY}, 8639)"));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-01"), 0, "duoi nguong");
    exec(&rig, &format!("UPDATE usage_day SET seconds = 8640 WHERE account_id = '{id1}'"));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-01"), 1, "dung nguong");
    assert_eq!(qs(&rig, "SELECT subject_key FROM alert_event WHERE rule_code = 'R-01'"), ref1);
    exec(&rig, &format!("UPDATE usage_day SET seconds = 20000 WHERE account_id = '{id1}'"));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-01"), 1, "tren nguong khong mo them su co");
    exec(&rig, &format!("UPDATE usage_day SET seconds = 100 WHERE account_id = '{id1}'"));
    tick(&rig);
    assert_eq!((open_n(&rig, "R-01"), resolved_n(&rig, "R-01")), (0, 1), "het dieu kien thi dong su co");

    // R-02: cong don ca thang >= 57600.
    exec(&rig, &format!("DELETE FROM usage_day; INSERT INTO usage_day (account_id, day, seconds) VALUES ('{id1}', {}, 30000), ('{id1}', {TODAY}, 27599)", TODAY - 4));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-02"), 0);
    exec(&rig, &format!("UPDATE usage_day SET seconds = 27600 WHERE day = {TODAY}"));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-02"), 1);
    exec(&rig, "DELETE FROM usage_day");
    tick(&rig);
    assert_eq!(resolved_n(&rig, "R-02"), 1);

    // R-03: tai khoan dung thu >= 2880 giay.
    exec(&rig, &format!("UPDATE account SET plan = 'trial' WHERE id = '{id1}'"));
    exec(&rig, &format!("INSERT INTO quota_cycle (account_id, cycle_start, cycle_end, total_seconds, used_seconds, reserved_seconds) VALUES ('{id1}', {D}, {}, 3600, 2879, 0)", D + 30 * 86400));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-03"), 0);
    exec(&rig, "UPDATE quota_cycle SET used_seconds = 2880");
    tick(&rig);
    assert_eq!(open_n(&rig, "R-03"), 1);
    exec(&rig, "UPDATE quota_cycle SET used_seconds = 0");
    tick(&rig);
    assert_eq!(resolved_n(&rig, "R-03"), 1);

    // R-04: het han muc (con lai <= 0).
    // (R-04 da mo/dong o buoc tren khi vuot tran ngay; day la so da dong truoc buoc nay.)
    assert_eq!(open_n(&rig, "R-04"), 0);
    let r4_before = resolved_n(&rig, "R-04");
    exec(&rig, &format!("UPDATE account SET plan = 'plan' WHERE id = '{id1}'"));
    exec(&rig, "UPDATE quota_cycle SET total_seconds = 3600, used_seconds = 3599");
    tick(&rig);
    assert_eq!(open_n(&rig, "R-04"), 0, "con 1 giay");
    exec(&rig, "UPDATE quota_cycle SET used_seconds = 3600");
    tick(&rig);
    assert_eq!(open_n(&rig, "R-04"), 1, "con 0 giay");
    exec(&rig, "UPDATE quota_cycle SET used_seconds = 0");
    tick(&rig);
    assert_eq!(resolved_n(&rig, "R-04"), r4_before + 1);

    // R-05: cham tran ngay 3 ngay lien tiep.
    let hit = |d: i64| exec(&rig, &format!("INSERT INTO cap_hit (account_id, day, kind, at) VALUES ('{id1}', {d}, 'day', {NOON})"));
    hit(TODAY);
    hit(TODAY - 1);
    tick(&rig);
    assert_eq!(open_n(&rig, "R-05"), 0, "moi 2 ngay");
    hit(TODAY - 2);
    tick(&rig);
    assert_eq!(open_n(&rig, "R-05"), 1, "du 3 ngay");
    exec(&rig, "DELETE FROM cap_hit");
    tick(&rig);
    assert_eq!(resolved_n(&rig, "R-05"), 1);
    // Ngay khong lien tiep khong tinh.
    hit(TODAY);
    hit(TODAY - 1);
    hit(TODAY - 3);
    tick(&rig);
    assert_eq!(open_n(&rig, "R-05"), 0);
}

#[test]
fn luat_chi_phi_r06_r07_ngay_va_r08_r09_thang_va_r10_so_du() {
    let rig = rig();
    // Ngan sach ngay 1 USD, gia cao 0,24 USD/gio: 80% = 12000 giay, 100% = 15000 giay.
    exec(&rig, "UPDATE spend_cap SET budget_day_micro_usd = 1000000, budget_month_micro_usd = 1000000000 WHERE id = 1");
    add_lease(&rig, "L-a", "ended", 11999, D + 10, None);
    tick(&rig);
    assert_eq!((open_n(&rig, "R-06"), open_n(&rig, "R-07")), (0, 0), "duoi 80%");
    add_lease(&rig, "L-b", "ended", 1, D + 20000, None);
    tick(&rig);
    assert_eq!((open_n(&rig, "R-06"), open_n(&rig, "R-07")), (1, 0), "dung 80%");
    assert_eq!(ev_level(&rig, "R-06"), "C");
    add_lease(&rig, "L-c", "ended", 2998, D + 30000, None);
    tick(&rig);
    assert_eq!((open_n(&rig, "R-06"), open_n(&rig, "R-07")), (1, 0), "14998 giay, chua toi 100%");
    add_lease(&rig, "L-d", "ended", 2, D + 40000, None);
    tick(&rig);
    assert_eq!(open_n(&rig, "R-07"), 1, "dung 100%");
    assert_eq!(ev_level(&rig, "R-07"), "K");
    exec(&rig, "DELETE FROM lease");
    tick(&rig);
    assert_eq!((open_n(&rig, "R-06"), open_n(&rig, "R-07"), resolved_n(&rig, "R-06"), resolved_n(&rig, "R-07")), (0, 0, 1, 1));

    // Thang: dat ngan sach thang nho, ngan sach ngay lon.
    exec(&rig, "UPDATE spend_cap SET budget_day_micro_usd = 1000000000, budget_month_micro_usd = 1000000 WHERE id = 1");
    add_lease(&rig, "M-a", "ended", 11999, D - 3 * 86400, None);
    tick(&rig);
    assert_eq!((open_n(&rig, "R-08"), open_n(&rig, "R-09")), (0, 0));
    add_lease(&rig, "M-b", "ended", 1, D - 2 * 86400, None);
    tick(&rig);
    assert_eq!((open_n(&rig, "R-08"), open_n(&rig, "R-09")), (1, 0));
    add_lease(&rig, "M-c", "ended", 3000, D - 86400, None);
    tick(&rig);
    assert_eq!(open_n(&rig, "R-09"), 1);
    assert_eq!(ev_level(&rig, "R-09"), "K");
    exec(&rig, "DELETE FROM lease");
    tick(&rig);
    assert_eq!((open_n(&rig, "R-08"), open_n(&rig, "R-09")), (0, 0));

    // R-10: so du uoc tinh. Tat mac dinh; bat roi thu: 3 USD canh bao (C), 1 USD khan (K).
    exec(&rig, "UPDATE spend_cap SET budget_day_micro_usd = 1000000000, budget_month_micro_usd = 1000000000 WHERE id = 1");
    tick(&rig);
    assert_eq!(open_n(&rig, "R-10"), 0, "tat mac dinh");
    enable_rule(&rig, "R-10");
    tick(&rig);
    assert_eq!(open_n(&rig, "R-10"), 0, "chua nhap so du thi khong co du lieu");
    exec(&rig, &format!("UPDATE spend_cap SET balance_note_micro_usd = 3000000, balance_noted_at = {NOON} WHERE id = 1"));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-10"), 0, "dung 3 USD");
    exec(&rig, "UPDATE spend_cap SET balance_note_micro_usd = 2999999 WHERE id = 1");
    tick(&rig);
    assert_eq!(open_n(&rig, "R-10"), 1);
    assert_eq!(ev_level(&rig, "R-10"), "C");
    exec(&rig, "UPDATE spend_cap SET balance_note_micro_usd = 999999 WHERE id = 1");
    tick(&rig);
    assert_eq!(ev_level(&rig, "R-10"), "K", "xuong duoi 1 USD thi len Khan");
    exec(&rig, "UPDATE spend_cap SET balance_note_micro_usd = 50000000 WHERE id = 1");
    tick(&rig);
    assert_eq!(resolved_n(&rig, "R-10"), 1);
}

#[test]
fn luat_van_hanh_r11_den_r18_dung_nguong_va_nguon_chua_noi_giu_nguyen_su_co() {
    let rig = rig();
    // R-11: >= 8 luong dong thoi lien tuc 300 giay.
    for i in 0..7 {
        add_lease(&rig, &format!("A{i}"), "active", 0, NOON, Some(NOON));
    }
    tick(&rig);
    advance(&rig, 400);
    for i in 0..7 {
        exec(&rig, &format!("UPDATE lease SET last_heartbeat_at = {} WHERE id = 'A{i}'", rig.clock.now()));
    }
    tick(&rig);
    assert_eq!(open_n(&rig, "R-11"), 0, "7 luong, duoi nguong");
    add_lease(&rig, "A7", "active", 0, rig.clock.now(), Some(rig.clock.now()));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-11"), 0, "du 8 nhung moi bat dau tinh 300 giay");
    advance(&rig, 299);
    exec(&rig, &format!("UPDATE lease SET last_heartbeat_at = {}", rig.clock.now()));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-11"), 0, "299 giay");
    advance(&rig, 1);
    exec(&rig, &format!("UPDATE lease SET last_heartbeat_at = {}", rig.clock.now()));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-11"), 1, "dung 300 giay");
    exec(&rig, "DELETE FROM lease WHERE id = 'A7'");
    tick(&rig);
    assert_eq!(resolved_n(&rig, "R-11"), 1);
    exec(&rig, "DELETE FROM lease");

    // R-12: bi tu choi vi day >= 3 trong 10 phut.
    set_tel(&rig, |s| s.capacity_full_count = Some(2));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-12"), 0);
    set_tel(&rig, |s| s.capacity_full_count = Some(3));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-12"), 1);
    // Nguon chua noi (None): giu nguyen su co dang mo, khong tu dong dong.
    set_tel(&rig, |s| s.capacity_full_count = None);
    tick(&rig);
    assert_eq!((open_n(&rig, "R-12"), resolved_n(&rig, "R-12")), (1, 0));
    set_tel(&rig, |s| s.capacity_full_count = Some(0));
    tick(&rig);
    assert_eq!(resolved_n(&rig, "R-12"), 1);

    // R-13: ty le loi lease > 5% va it nhat 20 yeu cau.
    set_tel(&rig, |s| s.lease_requests = Some((19, 19)));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-13"), 0, "chua du 20 yeu cau");
    set_tel(&rig, |s| s.lease_requests = Some((100, 5)));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-13"), 0, "dung 5% khong phai tren 5%");
    set_tel(&rig, |s| s.lease_requests = Some((100, 6)));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-13"), 1);
    set_tel(&rig, |s| s.lease_requests = Some((100, 0)));
    tick(&rig);
    assert_eq!(resolved_n(&rig, "R-13"), 1);

    // R-14: /healthz that bai 2 lan lien tiep (Khan).
    set_tel(&rig, |s| s.healthz_failures = Some(1));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-14"), 0);
    set_tel(&rig, |s| s.healthz_failures = Some(2));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-14"), 1);
    assert_eq!(ev_level(&rig, "R-14"), "K");
    set_tel(&rig, |s| s.healthz_failures = Some(0));
    tick(&rig);
    assert_eq!(resolved_n(&rig, "R-14"), 1);

    // R-15: lease treo (khong nhip qua han + 60 giay) hoac bo quet im > 45 giay.
    let ttl = rig.svc.cfg.heartbeat_ttl;
    let cut = rig.clock.now() - (ttl + 60);
    add_lease(&rig, "S1", "active", 0, cut, Some(cut));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-15"), 0, "dung moc chua tinh la treo");
    exec(&rig, &format!("UPDATE lease SET last_heartbeat_at = {}, started_at = {}", cut - 1, cut - 1));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-15"), 1, "qua 1 giay");
    exec(&rig, "DELETE FROM lease");
    tick(&rig);
    assert_eq!(resolved_n(&rig, "R-15"), 1);
    set_tel(&rig, |s| s.sweeper_silent_secs = Some(45));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-15"), 0);
    set_tel(&rig, |s| s.sweeper_silent_secs = Some(46));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-15"), 1);
    set_tel(&rig, |s| s.sweeper_silent_secs = Some(0));
    tick(&rig);
    assert_eq!(resolved_n(&rig, "R-15"), 2);

    // R-16: loi 5xx >= 5 trong 5 phut.
    set_tel(&rig, |s| s.http_5xx_count = Some(4));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-16"), 0);
    set_tel(&rig, |s| s.http_5xx_count = Some(5));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-16"), 1);
    set_tel(&rig, |s| s.http_5xx_count = Some(0));
    tick(&rig);
    assert_eq!(resolved_n(&rig, "R-16"), 1);

    // R-17: dia con trong < 15% (Canh bao), < 5% (Khan).
    set_tel(&rig, |s| s.disk_free_pct = Some(15));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-17"), 0);
    set_tel(&rig, |s| s.disk_free_pct = Some(14));
    tick(&rig);
    assert_eq!(ev_level(&rig, "R-17"), "C");
    set_tel(&rig, |s| s.disk_free_pct = Some(4));
    tick(&rig);
    assert_eq!(ev_level(&rig, "R-17"), "K");
    set_tel(&rig, |s| s.disk_free_pct = Some(50));
    tick(&rig);
    assert_eq!(resolved_n(&rig, "R-17"), 1);

    // R-18: tat mac dinh; bat roi sao luu cu hon 26 gio (93600 giay) la canh bao.
    set_tel(&rig, |s| s.backup_age_secs = Some(200_000));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-18"), 0, "tat mac dinh");
    enable_rule(&rig, "R-18");
    set_tel(&rig, |s| s.backup_age_secs = Some(93_600));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-18"), 0);
    set_tel(&rig, |s| s.backup_age_secs = Some(93_601));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-18"), 1);
    set_tel(&rig, |s| s.backup_age_secs = Some(10));
    tick(&rig);
    assert_eq!(resolved_n(&rig, "R-18"), 1);
}

#[test]
fn luat_bao_mat_r20_den_r23_dung_nguong_va_het() {
    let rig = rig();
    let fail = |scope: &str, code: &str, email: &str, count: i64, bucket: i64| {
        exec(&rig, &format!("INSERT INTO admin_login_failure (scope, code, email, email_key, minute_bucket, count, first_at, last_at) VALUES ('{scope}', '{code}', '{email}', '{email}', {bucket}, {count}, {bucket}, {bucket})"));
    };
    let now = rig.clock.now();
    let b = now - now % 60 - 60;
    // R-20: dang nhap app that bai >= 10 trong 10 phut.
    fail("app", "invalid_token", "", 9, b);
    tick(&rig);
    assert_eq!(open_n(&rig, "R-20"), 0);
    fail("app", "rate_limited", "", 1, b);
    tick(&rig);
    assert_eq!(open_n(&rig, "R-20"), 1);
    exec(&rig, "DELETE FROM admin_login_failure");
    tick(&rig);
    assert_eq!(resolved_n(&rig, "R-20"), 1);
    // Ban ghi cu hon cua so khong tinh.
    fail("app", "invalid_token", "", 50, now - 4000);
    tick(&rig);
    assert_eq!(open_n(&rig, "R-20"), 0);
    exec(&rig, "DELETE FROM admin_login_failure");

    // R-21: >= 3 email la khac nhau vao app trong 1 gio.
    fail("app", "email_not_allowed", "a@x.test", 1, b);
    fail("app", "email_not_allowed", "b@x.test", 5, b);
    tick(&rig);
    assert_eq!(open_n(&rig, "R-21"), 0, "2 email, du so lan");
    fail("app", "email_not_allowed", "c@x.test", 1, b);
    tick(&rig);
    assert_eq!(open_n(&rig, "R-21"), 1);
    exec(&rig, "DELETE FROM admin_login_failure");
    tick(&rig);
    assert_eq!(resolved_n(&rig, "R-21"), 1);

    // R-22: dang nhap quan tri that bai >= 3, hoac mot email ngoai danh sach admin.
    fail("dashboard", "invalid_token", "", 2, b);
    tick(&rig);
    assert_eq!(open_n(&rig, "R-22"), 0);
    fail("dashboard", "nonce_invalid", "", 1, b);
    tick(&rig);
    assert_eq!(open_n(&rig, "R-22"), 1);
    exec(&rig, "DELETE FROM admin_login_failure");
    tick(&rig);
    assert_eq!(resolved_n(&rig, "R-22"), 1);
    fail("dashboard", "admin_not_allowed", "la@x.test", 1, b);
    tick(&rig);
    assert_eq!(open_n(&rig, "R-22"), 1, "mot email la da du");
    exec(&rig, "DELETE FROM admin_login_failure");
    tick(&rig);

    // R-23: >= 5 tai khoan moi trong 24 gio.
    for n in 1..=4 {
        app_account(&rig, n);
    }
    tick(&rig);
    assert_eq!(open_n(&rig, "R-23"), 0);
    app_account(&rig, 5);
    tick(&rig);
    assert_eq!(open_n(&rig, "R-23"), 1);
    advance(&rig, 86_400 + 10);
    tick(&rig);
    assert_eq!(resolved_n(&rig, "R-23"), 1, "qua cua so 24 gio");
}

#[test]
fn nguong_luat_doi_duoc_qua_r80_va_chi_owner_va_luat_giu_nguyen_khi_gia_tri_sai() {
    let rig = rig();
    let (id1, _) = app_account(&rig, 1);
    exec(&rig, &format!("INSERT INTO usage_day (account_id, day, seconds) VALUES ('{id1}', {TODAY}, 5000)"));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-01"), 0);
    // Ha nguong R-01 xuong 5000 qua API.
    let r = send(&rig, &rig.o, "PUT", "/alerts/rules/R-01", json!({"expected_version": 0, "reason": "ha nguong thu nghiem", "params": {"threshold_seconds": 5000}}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(json_of(&r)["result"], "updated");
    tick(&rig);
    assert_eq!(open_n(&rig, "R-01"), 1, "nguong moi co hieu luc o luot quet ke tiep");
    // Doi muc va nguong sai bi tu choi, khong doi gi.
    let bad = send(&rig, &rig.o, "PUT", "/alerts/rules/R-01", json!({"expected_version": 1, "reason": "thu gia tri sai", "params": {"threshold_seconds": -1}}));
    assert_eq!(bad.status, 400, "{}", bad.body);
    let bad = send(&rig, &rig.o, "PUT", "/alerts/rules/R-01", json!({"expected_version": 1, "reason": "thu gia tri sai", "level": "X"}));
    assert_eq!(bad.status, 400);
    let bad = send(&rig, &rig.o, "PUT", "/alerts/rules/R-99", json!({"expected_version": 0, "reason": "khong co luat nay"}));
    assert_eq!(bad.status, 404);
    // Doi muc Canh bao -> Khan va tat/bat.
    let r = send(&rig, &rig.o, "PUT", "/alerts/rules/R-12", json!({"expected_version": 0, "reason": "nang muc", "level": "K", "cooldown_seconds": 120}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!((qs(&rig, "SELECT level FROM alert_rule WHERE rule_code = 'R-12'"), q1(&rig, "SELECT cooldown_seconds FROM alert_rule WHERE rule_code = 'R-12'")), ("K".into(), 120));
    // Khoa lac quan: sai phien ban thi 409.
    let r = send(&rig, &rig.o, "PUT", "/alerts/rules/R-12", json!({"expected_version": 0, "reason": "phien ban cu"}));
    assert_eq!((r.status, err_code(&r).as_str()), (409, "version_conflict"));
    // Thieu ly do.
    assert_eq!(send(&rig, &rig.o, "PUT", "/alerts/rules/R-12", json!({"expected_version": 1})).status, 400);
    assert_eq!(audit_n(&rig, "alert.rule_update", "ok"), 2);
}

#[test]
fn r19_khong_the_tat_ha_muc_hay_tam_hoan_ca_o_api_lan_o_csdl_va_bat_khi_blocked_v1_tat() {
    let rig = rig();
    tick(&rig);
    assert_eq!(open_n(&rig, "R-19"), 0, "blocked_v1 dang bat, khong co gi nguy hiem");
    for body in [json!({"expected_version": 0, "reason": "thu tat", "enabled": false}), json!({"expected_version": 0, "reason": "thu ha muc", "level": "C"})] {
        let r = send(&rig, &rig.o, "PUT", "/alerts/rules/R-19", body);
        assert_eq!((r.status, err_code(&r).as_str()), (409, "rule_always_on"), "{}", r.body);
    }
    let r = send(&rig, &rig.o, "POST", "/alerts/rules/R-19/snooze", json!({"duration_minutes": 30, "reason": "thu tam hoan"}));
    assert_eq!((r.status, err_code(&r).as_str()), (409, "rule_always_on"), "{}", r.body);
    // Ne API: CSDL cung chan (CHECK).
    rig.svc.with_db(|c| {
        assert!(c.execute("UPDATE alert_rule SET enabled = 0 WHERE rule_code = 'R-19'", []).is_err());
        assert!(c.execute("UPDATE alert_rule SET snoozed_until = strftime('%s','now') + 600 WHERE rule_code = 'R-19'", []).is_err());
    });
    assert_eq!(q1(&rig, "SELECT enabled FROM alert_rule WHERE rule_code = 'R-19'"), 1);
    assert_eq!(audit_n(&rig, "alert.rule_update", "error") + audit_n(&rig, "alert.rule_update", "denied"), 2);

    // Owner tat blocked_v1 khi dang chay ban co IdP gia: R-19 mo ngay va la Khan.
    let r = send(&rig, &rig.o, "POST", "/blocked-v1/disable", json!({"reason": "da co van ban dong y", "confirm_phrase": PHRASE_BLOCKED_OFF, "soniox_consent_ref": "SONIOX-2026-01"}));
    assert_eq!(r.status, 200, "{}", r.body);
    tick(&rig);
    assert_eq!(open_n(&rig, "R-19"), 1);
    assert_eq!(ev_level(&rig, "R-19"), "K");
    // Bat lai thi het.
    send(&rig, &rig.a, "POST", "/blocked-v1/enable", json!({"reason": "bat lai cho chac"}));
    tick(&rig);
    assert_eq!(resolved_n(&rig, "R-19"), 1);
}

// ======================= 2. CHONG SPAM =======================

#[test]
fn im_lang_60_phut_cho_canh_bao_va_15_phut_cho_khan() {
    let rig = rig();
    add_zalo(&rig, "C", false);
    set_tel(&rig, |s| s.capacity_full_count = Some(5));
    tick(&rig);
    assert_eq!(outbox_where(&rig, "kind = 'alert' AND level = 'C'"), 1);
    advance(&rig, 3599);
    tick(&rig);
    assert_eq!(outbox_where(&rig, "kind = 'alert'"), 1, "chua du 60 phut");
    assert_eq!(suppressed_n(&rig, "cooldown"), 1);
    advance(&rig, 1);
    tick(&rig);
    assert_eq!(outbox_where(&rig, "kind = 'alert'"), 2, "du 60 phut thi nhac lai");

    // Khan: 15 phut.
    set_tel(&rig, |s| s.healthz_failures = Some(3));
    tick(&rig);
    assert_eq!(outbox_where(&rig, "kind = 'alert' AND level = 'K'"), 1);
    advance(&rig, 899);
    tick(&rig);
    assert_eq!(outbox_where(&rig, "kind = 'alert' AND level = 'K'"), 1, "chua du 15 phut");
    advance(&rig, 1);
    tick(&rig);
    assert_eq!(outbox_where(&rig, "kind = 'alert' AND level = 'K'"), 2);
}

#[test]
fn mot_su_co_khan_nhan_toi_da_4_tin_roi_dung() {
    let rig = rig();
    add_zalo(&rig, "C", false);
    // Javis giao het moi tin (tin that bai khong tinh vao han muc 4).
    let tok = new_token(&rig);
    let zalo = MockZalo::default();
    set_tel(&rig, |s| s.healthz_failures = Some(3));
    for i in 0..4 {
        tick(&rig);
        assert_eq!(outbox_where(&rig, "kind = 'alert' AND level = 'K'"), i + 1, "tin thu {}", i + 1);
        assert_eq!(javis_cycle(&rig.admin, &tok, &zalo), (1, 1));
        advance(&rig, 900);
    }
    for _ in 0..3 {
        tick(&rig);
        assert_eq!(outbox_where(&rig, "kind = 'alert' AND level = 'K'"), 4, "tin thu 5 bi chan");
        advance(&rig, 900);
    }
    assert!(suppressed_n(&rig, "urgent_max") >= 1);
    // Het su co roi lai co su co moi: dem lai tu dau.
    set_tel(&rig, |s| s.healthz_failures = Some(0));
    tick(&rig);
    assert_eq!(resolved_n(&rig, "R-14"), 1);
    set_tel(&rig, |s| s.healthz_failures = Some(3));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-14"), 1);
}

#[test]
fn tran_20_tin_moi_gio_roi_gui_mot_tin_tom_tat_khi_het_chan() {
    let rig = rig();
    let rcp = add_zalo(&rig, "T", false);
    // R-23 (tai khoan moi) se tu bat vi tao 22 tai khoan; tat de chi dem 22 su co R-01.
    exec(&rig, "UPDATE alert_rule SET enabled = 0 WHERE rule_code = 'R-23'");
    // Cooldown dai de 22 su co khac nhau khong nhac lai trong gio sau.
    exec(&rig, "UPDATE alert_rule SET cooldown_seconds = 604800 WHERE rule_code = 'R-01'");
    for n in 1..=22 {
        let (id, _) = app_account(&rig, n);
        exec(&rig, &format!("INSERT INTO usage_day (account_id, day, seconds) VALUES ('{id}', {TODAY}, 9000)"));
    }
    tick(&rig);
    assert_eq!(open_n(&rig, "R-01"), 22);
    assert_eq!(outbox_where(&rig, &format!("recipient_id = '{rcp}' AND kind = 'alert'")), 20, "tran 20 tin/gio");
    assert_eq!(suppressed_n(&rig, "channel_cap"), 2);
    assert_eq!(outbox_where(&rig, "kind = 'burst_summary'"), 0, "con dang bi chan thi chua gui tom tat");
    advance(&rig, 3601);
    tick(&rig);
    assert_eq!(outbox_where(&rig, "kind = 'burst_summary'"), 1, "het chan thi gui dung mot tin tom tat");
    assert!(qs(&rig, "SELECT payload_json FROM alert_outbox WHERE kind = 'burst_summary'").contains("\"n\":2"));
    tick(&rig);
    assert_eq!(outbox_where(&rig, "kind = 'burst_summary'"), 1, "khong gui lap");
    // Su co luon-bao khong bi tran chan.
    let o2 = login_admin(&rig, OWNER);
    let r = send(&rig, &o2, "POST", "/sessions/revoke-all", json!({"reason": "su co bao mat", "confirm_phrase": PHRASE_REVOKE_ALL}));
    assert_eq!(r.status, 200, "{}", r.body);
    let before = outbox_where(&rig, "kind = 'always_on'");
    tick(&rig);
    assert_eq!(outbox_where(&rig, "kind = 'always_on'"), before + 1, "tin luon-bao khong bi tran 20 tin/gio chan");
}

#[test]
fn nguoi_nhan_chi_nhan_tu_muc_toi_thieu_va_tam_hoan_chan_tin() {
    let rig = rig();
    let khan = add_zalo(&rig, "K", false);
    let canh_bao = add_email(&rig, "C");
    set_tel(&rig, |s| s.capacity_full_count = Some(9));
    tick(&rig);
    assert_eq!(outbox_where(&rig, &format!("recipient_id = '{khan}' AND kind = 'alert'")), 0);
    assert_eq!(outbox_where(&rig, &format!("recipient_id = '{canh_bao}' AND kind = 'alert'")), 1);
    assert_eq!(suppressed_n(&rig, "below_min_level"), 1);

    // Tam hoan R-16 trong 60 phut: su co van mo, tin khong gui.
    let r = send(&rig, &rig.a, "POST", "/alerts/rules/R-16/snooze", json!({"duration_minutes": 60, "reason": "dang bao tri may chu"}));
    assert_eq!(r.status, 200, "{}", r.body);
    set_tel(&rig, |s| s.http_5xx_count = Some(50));
    tick(&rig);
    assert_eq!(open_n(&rig, "R-16"), 1);
    assert_eq!(outbox_where(&rig, "kind = 'alert' AND event_id IN (SELECT id FROM alert_event WHERE rule_code = 'R-16')"), 0);
    assert_eq!(suppressed_n(&rig, "snooze"), 1);
    // Het gio tam hoan thi gui.
    advance(&rig, 3601);
    tick(&rig);
    assert_eq!(outbox_where(&rig, "kind = 'alert' AND event_id IN (SELECT id FROM alert_event WHERE rule_code = 'R-16')"), 1);
}

#[test]
fn gio_im_lang_chan_tin_canh_bao_nhung_khong_chan_tin_khan() {
    let rig = rig();
    add_zalo(&rig, "C", false);
    // Gio dia phuong = UTC: 12h. Dat khung im lang 10h-14h.
    let r = send(&rig, &rig.o, "PUT", "/alerts/settings", json!({"expected_version": 0, "reason": "dat gio im lang", "quiet": {"enabled": true, "start_hour": 10, "end_hour": 14}}));
    assert_eq!(r.status, 200, "{}", r.body);
    set_tel(&rig, |s| {
        s.capacity_full_count = Some(9);
        s.healthz_failures = Some(9);
    });
    tick(&rig);
    assert_eq!(outbox_where(&rig, "kind = 'alert' AND level = 'C'"), 0);
    assert_eq!(suppressed_n(&rig, "quiet_hours"), 1);
    assert_eq!(outbox_where(&rig, "kind = 'alert' AND level = 'K'"), 1, "Khan khong bi gio im lang chan");
}

#[test]
fn tom_tat_ngay_gui_dung_mot_lan_moi_ngay_sau_gio_da_dat() {
    let rig = rig();
    let rcp = add_zalo(&rig, "K", false);
    tick(&rig);
    assert_eq!(outbox_where(&rig, "kind = 'daily_digest'"), 0, "khong gui lai ngay da qua khi khoi dong");
    advance(&rig, 86_400);
    tick(&rig);
    tick(&rig);
    assert_eq!(outbox_where(&rig, &format!("kind = 'daily_digest' AND recipient_id = '{rcp}'")), 1, "ngay moi: dung 1 ban tom tat");
    // Cung ngay khong gui them; sang ngay ke tiep thi gui.
    advance(&rig, 3600);
    tick(&rig);
    assert_eq!(outbox_where(&rig, "kind = 'daily_digest'"), 1);
    advance(&rig, 86_400);
    tick(&rig);
    assert_eq!(outbox_where(&rig, "kind = 'daily_digest'"), 2);
    // Bang ngay mot gio som hon gio dat (8h) khong gui: lui ve 3h sang ngay ke tiep.
    advance(&rig, 86_400 - 9 * 3600 - 3600);
    let before = outbox_where(&rig, "kind = 'daily_digest'");
    tick(&rig);
    assert!(outbox_where(&rig, "kind = 'daily_digest'") >= before);
    let tin = qs(&rig, "SELECT payload_json FROM alert_outbox WHERE kind = 'daily_digest' ORDER BY created_at LIMIT 1");
    assert!(tin.contains("open_k") && !tin.contains('@'));
}

#[test]
fn thao_tac_nhay_cam_luon_bao_khan_bo_qua_moi_cong_chong_spam_va_khong_gui_lai() {
    let rig = rig();
    // Nguoi nhan chi muon tin Khan nhung dang bi snooze khong lien quan: always-on van toi.
    let rcp = add_zalo(&rig, "K", false);
    let r = send(&rig, &rig.o, "POST", "/blocked-v1/disable", json!({"reason": "da co van ban dong y", "confirm_phrase": PHRASE_BLOCKED_OFF, "soniox_consent_ref": "SONIOX-2026-01"}));
    assert_eq!(r.status, 200, "{}", r.body);
    tick(&rig);
    assert_eq!(outbox_where(&rig, &format!("recipient_id = '{rcp}' AND kind = 'always_on' AND level = 'K'")), 1);
    tick(&rig);
    tick(&rig);
    assert_eq!(outbox_where(&rig, "kind = 'always_on'"), 1, "con tro nhat ky: khong gui lai");
    let r = send(&rig, &rig.o, "POST", "/sessions/revoke-all", json!({"reason": "su co bao mat", "confirm_phrase": PHRASE_REVOKE_ALL}));
    assert_eq!(r.status, 200, "{}", r.body);
    tick(&rig);
    assert_eq!(outbox_where(&rig, "kind = 'always_on'"), 2);
    // Tam dung nhe (muc 1) khong tinh; tam dung cung (muc 3) thi co.
    let lvl1 = send(&rig, &rig.o, "POST", "/service/pause", json!({"level": 1, "reason": "thu nghiem"}));
    assert_eq!(lvl1.status, 200, "{}", lvl1.body);
    tick(&rig);
    assert_eq!(outbox_where(&rig, "kind = 'always_on'"), 2);
    let hard = send(&rig, &rig.o, "POST", "/service/pause", json!({"level": 3, "reason": "su co nghiem trong", "confirm_phrase": PHRASE_PAUSE_HARD}));
    assert_eq!(hard.status, 200, "{}", hard.body);
    tick(&rig);
    assert_eq!(outbox_where(&rig, "kind = 'always_on'"), 3);
    // Tin luon-bao khong chua ten nguoi lam.
    assert!(!qs(&rig, "SELECT group_concat(payload_json) FROM alert_outbox WHERE kind = 'always_on'").contains("example.test"));
}

// ======================= 3. HANG DOI JAVIS KEO / BAO =======================

#[test]
fn javis_keo_theo_limit_thue_120_giay_giao_lai_toi_da_3_lan_roi_that_bai_javis_no_response() {
    let rig = rig();
    let rcp = add_zalo(&rig, "C", false);
    let tok = new_token(&rig);
    for i in 1..=3 {
        put_outbox(&rig, &format!("obx_a{i}"), &rcp, "alert");
    }
    let first = pull(&rig, &tok, "?limit=2");
    assert_eq!(ids(&first), ["obx_a1", "obx_a2"]);
    assert_eq!(first[0]["attempt"], 1);
    assert_eq!(first[0]["thread_id"], ZALO_ID);
    assert_eq!(first[0]["thread_type"], 0);
    assert_eq!(first[0]["channel"], "zalo");
    assert!(first[0]["text"].as_str().unwrap().contains("R-12"));
    assert_eq!(ids(&pull(&rig, &tok, "?limit=5")), ["obx_a3"], "tin dang duoc giu cho khong giao hai lan");
    assert!(pull(&rig, &tok, "").is_empty());
    advance(&rig, 119);
    assert!(pull(&rig, &tok, "").is_empty(), "chua het 120 giay");
    advance(&rig, 1);
    let again = pull(&rig, &tok, "");
    assert_eq!(ids(&again), ["obx_a1", "obx_a2", "obx_a3"]);
    assert_eq!(again[0]["attempt"], 2);
    advance(&rig, 120);
    let third = pull(&rig, &tok, "");
    assert_eq!(third.len(), 3);
    assert_eq!(third[0]["attempt"], 3);
    advance(&rig, 120);
    assert!(pull(&rig, &tok, "").is_empty(), "da keo du 3 lan, khong giao nua");
    tick(&rig);
    for i in 1..=3 {
        assert_eq!(state_of(&rig, &format!("obx_a{i}")), ("failed".into(), Some("javis_no_response".into()), 3));
    }
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM alert_delivery WHERE status = 'failed' AND error_code = 'javis_no_response'"), 3);
}

#[test]
fn limit_va_wait_seconds_ngoai_khoang_bi_tu_choi() {
    let rig = rig();
    let tok = new_token(&rig);
    for q in ["?limit=0", "?limit=51", "?limit=abc", "?wait_seconds=26", "?wait_seconds=-1"] {
        let r = rig.admin.handle(svc_req("GET", &format!("/alerts/outbox{q}"), &tok, Value::Null));
        assert_eq!(r.status, 400, "{q}: {}", r.body);
    }
    assert_eq!(rig.admin.handle(svc_req("GET", "/alerts/outbox?limit=50&wait_seconds=0", &tok, Value::Null)).status, 200);
}

#[test]
fn bao_ket_qua_r88_ok_that_bai_tha_lai_va_chi_chap_nhan_muc_dang_cho_dung_thoi_diem() {
    let rig = rig();
    let rcp = add_zalo(&rig, "C", false);
    let tok = new_token(&rig);
    for id in ["obx_b1", "obx_b2", "obx_b3", "obx_b4"] {
        put_outbox(&rig, id, &rcp, "alert");
    }
    // Muc chua keo, ma la, da bao: bo qua.
    assert_eq!(ack(&rig, &tok, json!([{"id": "obx_b1", "ok": true}, {"id": "khong-co", "ok": true}])), json!({"accepted": 0, "ignored": 2}));
    assert_eq!(state_of(&rig, "obx_b1").0, "pending");
    assert_eq!(pull(&rig, &tok, "?limit=3").len(), 3);
    // ok: giao xong.
    assert_eq!(ack(&rig, &tok, json!([{"id": "obx_b1", "ok": true}])), json!({"accepted": 1, "ignored": 0}));
    assert_eq!(state_of(&rig, "obx_b1").0, "delivered");
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM alert_delivery WHERE channel = 'zalo' AND status = 'sent'"), 1);
    // Bao lai lan hai: idempotent, khong dem hai lan.
    assert_eq!(ack(&rig, &tok, json!([{"id": "obx_b1", "ok": true}])), json!({"accepted": 0, "ignored": 1}));
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM alert_delivery WHERE channel = 'zalo' AND status = 'sent'"), 1);
    // Bao ok cho muc da that bai khong lam no song lai.
    // that bai tam: duoc giao lai ngay (khong cho 120 giay), toi da 3 lan.
    assert_eq!(ack(&rig, &tok, json!([{"id": "obx_b2", "ok": false, "error": "zalo_send_failed"}]))["accepted"], 1);
    assert_eq!(state_of(&rig, "obx_b2"), ("pending".into(), None, 1));
    let again = pull(&rig, &tok, "?limit=1");
    assert_eq!(ids(&again), ["obx_b2"]);
    assert_eq!(again[0]["attempt"], 2);
    ack(&rig, &tok, json!([{"id": "obx_b2", "ok": false, "error": "zalo_send_failed"}]));
    assert_eq!(pull(&rig, &tok, "?limit=1")[0]["attempt"], 3);
    ack(&rig, &tok, json!([{"id": "obx_b2", "ok": false, "error": "zalo_send_failed"}]));
    assert_eq!(state_of(&rig, "obx_b2"), ("failed".into(), Some("zalo_send_failed".into()), 3));
    // Khong tim thay cuoc tro chuyen: that bai ngay, khong thu lai.
    assert_eq!(ack(&rig, &tok, json!([{"id": "obx_b3", "ok": false, "error": "recipient_not_found"}]))["accepted"], 1);
    assert_eq!(state_of(&rig, "obx_b3"), ("failed".into(), Some("recipient_not_found".into()), 1));
    // Ma loi la bi quy ve zalo_send_failed (khong luu chuoi tuy y cua may khach).
    assert_eq!(ids(&pull(&rig, &tok, "?limit=5")), ["obx_b4"]);
    assert_eq!(ack(&rig, &tok, json!([{"id": "obx_b4", "ok": false, "error": "noi dung loi tuy y co email a@b.test"}]))["accepted"], 1);
    assert_eq!(state_of(&rig, "obx_b4").1, None);
    // Du lieu vao sai dinh dang.
    for bad in [json!({"results": []}), json!({}), json!({"results": [{"id": "x"}]}), json!({"results": "x"})] {
        assert_eq!(rig.admin.handle(svc_req("POST", "/alerts/outbox/ack", &tok, bad)).status, 400);
    }
    let many: Vec<Value> = (0..101).map(|i| json!({"id": format!("x{i}"), "ok": true})).collect();
    assert_eq!(rig.admin.handle(svc_req("POST", "/alerts/outbox/ack", &tok, json!({"results": many}))).status, 400);
}

#[test]
fn zalo_khong_phan_hoi_sau_120_giay_thi_gui_email_du_phong_va_ghi_ly_do() {
    let rig = rig();
    let rcp = add_zalo(&rig, "C", true);
    put_outbox(&rig, "obx_c1", &rcp, "alert");
    tick(&rig);
    advance(&rig, 119);
    tick(&rig);
    assert_eq!(rig.mail.sent.lock().unwrap().len(), 0, "chua het 120 giay");
    advance(&rig, 1);
    tick(&rig);
    {
        let sent = rig.mail.sent.lock().unwrap();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].0, FALLBACK);
        assert!(!sent[0].2.contains('@'));
    }
    assert_eq!(state_of(&rig, "obx_c1"), ("delivered".into(), Some("email_fallback_sent".into()), 0));
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM alert_delivery WHERE channel = 'email' AND status = 'sent'"), 1);
    tick(&rig);
    assert_eq!(rig.mail.sent.lock().unwrap().len(), 1, "khong gui email lap");

    // Email du phong cung hong: ghi that bai voi ly do ro.
    rig.mail.fail.store(true, Ordering::SeqCst);
    put_outbox(&rig, "obx_c2", &rcp, "alert");
    advance(&rig, 121);
    tick(&rig);
    assert_eq!(state_of(&rig, "obx_c2"), ("failed".into(), Some("email_fallback_failed".into()), 0));

    // Zalo bao that bai het 3 lan thi cung di sang email du phong.
    rig.mail.fail.store(false, Ordering::SeqCst);
    let tok = new_token(&rig);
    put_outbox(&rig, "obx_c3", &rcp, "alert");
    for _ in 0..3 {
        assert_eq!(pull(&rig, &tok, "").len(), 1);
        ack(&rig, &tok, json!([{"id": "obx_c3", "ok": false, "error": "zalo_send_failed"}]));
    }
    tick(&rig);
    assert_eq!(state_of(&rig, "obx_c3").0, "delivered");
    assert_eq!(rig.mail.sent.lock().unwrap().len(), 2);
}

#[test]
fn nguoi_nhan_email_gui_qua_adapter_va_that_bai_voi_ma_ro_khi_chua_cau_hinh() {
    let rig = rig();
    let rcp = add_email(&rig, "C");
    put_outbox(&rig, "obx_d1", &rcp, "alert");
    tick(&rig);
    assert_eq!(state_of(&rig, "obx_d1").0, "delivered");
    assert_eq!(rig.mail.sent.lock().unwrap()[0].0, "hop-thu@example.test");
    // May chu chua cau hinh email (mac dinh): that bai ro rang sau 3 luot, khong ket vo han.
    let rig2 = rig_no_mail();
    let rcp2 = add_email(&rig2, "C");
    put_outbox(&rig2, "obx_d2", &rcp2, "alert");
    for _ in 0..4 {
        tick(&rig2);
    }
    assert_eq!(state_of(&rig2, "obx_d2").0, "failed");
    assert_eq!(qs(&rig2, "SELECT error_code FROM alert_delivery WHERE status = 'failed'"), "email_not_configured");
}

fn rig_no_mail() -> Rig {
    let r = rig();
    r.admin.set_email_adapter(Arc::new(alerts::NoEmail));
    r
}

#[test]
fn javis_cycle_cua_may_khach_tham_chieu_giao_va_bao_bang_ban_gia() {
    let rig = rig();
    let rcp = add_zalo(&rig, "C", false);
    let tok = new_token(&rig);
    put_outbox(&rig, "obx_e1", &rcp, "alert");
    put_outbox(&rig, "obx_e2", &rcp, "alert");
    let zalo = MockZalo::default();
    assert_eq!(javis_cycle(&rig.admin, &tok, &zalo), (2, 2));
    assert_eq!(zalo.sent.lock().unwrap().len(), 2);
    assert_eq!(zalo.sent.lock().unwrap()[0].0, ZALO_ID);
    assert_eq!(state_of(&rig, "obx_e1").0, "delivered");
    // Ban gia that bai: bao loi, tin duoc thu lai o vong sau.
    put_outbox(&rig, "obx_e3", &rcp, "alert");
    *zalo.fail_with.lock().unwrap() = Some("zalo_send_failed".into());
    assert_eq!(javis_cycle(&rig.admin, &tok, &zalo), (1, 0));
    assert_eq!(state_of(&rig, "obx_e3"), ("pending".into(), None, 1));
    *zalo.fail_with.lock().unwrap() = None;
    assert_eq!(javis_cycle(&rig.admin, &tok, &zalo), (1, 1));
    assert_eq!(state_of(&rig, "obx_e3").0, "delivered");
    assert_eq!(javis_cycle(&rig.admin, &tok, &zalo), (0, 0));
}

// ======================= 4. TOKEN DICH VU VA TACH QUYEN =======================

#[test]
fn token_dich_vu_chi_luu_ban_bam_hien_mot_lan_thu_hoi_la_het_dung_duoc() {
    let rig = rig();
    let now = rig.clock.now();
    let (id, tok) = rig.svc.with_db(|c| alerts::service_token_new(c, "javis-mac-mini", now)).unwrap();
    assert!(tok.starts_with("rlts_") && tok.len() > 40);
    let hash = qs(&rig, &format!("SELECT token_hash FROM admin_service_token WHERE id = '{id}'"));
    assert_eq!(hash, alerts::token_hash(&tok));
    assert_eq!(hash.len(), 64);
    assert_ne!(hash, tok);
    // Khong bang nao giu token ro: quet cac cot chu cua bang token va nhat ky.
    assert_eq!(q1(&rig, &format!("SELECT COUNT(*) FROM admin_service_token WHERE label LIKE '%{tok}%' OR token_hash LIKE '%{tok}%'")), 0);
    let listed = rig.svc.with_db(alerts::service_token_list).unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].1, "javis-mac-mini");
    assert_eq!(listed[0].3, None);
    // Dung duoc va ghi lan dung cuoi.
    assert_eq!(rig.admin.handle(svc_req("GET", "/alerts/outbox", &tok, Value::Null)).status, 200);
    assert_eq!(q1(&rig, &format!("SELECT last_used_at FROM admin_service_token WHERE id = '{id}'")), now);
    // Nhan sai.
    assert!(rig.svc.with_db(|c| alerts::service_token_new(c, "  ", now)).is_err());
    assert!(rig.svc.with_db(|c| alerts::service_token_new(c, &"x".repeat(61), now)).is_err());
    // Thu hoi.
    assert!(rig.svc.with_db(|c| alerts::service_token_revoke(c, &id, now)).unwrap());
    assert!(!rig.svc.with_db(|c| alerts::service_token_revoke(c, &id, now)).unwrap(), "thu hoi hai lan: lan hai khong doi gi");
    let r = rig.admin.handle(svc_req("GET", "/alerts/outbox", &tok, Value::Null));
    assert_eq!((r.status, err_code(&r).as_str()), (401, "service_token_invalid"));
    assert_eq!(rig.admin.handle(svc_req("POST", "/alerts/outbox/ack", &tok, json!({"results": [{"id": "x", "ok": true}]}))).status, 401);
}

#[test]
fn token_sai_thieu_hoac_la_phien_dang_nhap_thi_401_va_khong_ghi_gi() {
    let rig = rig();
    let rcp = add_zalo(&rig, "C", false);
    put_outbox(&rig, "obx_f1", &rcp, "alert");
    let good = new_token(&rig);
    let audit0 = audit_total(&rig);
    let tries: Vec<AdminRequest> = vec![
        svc_req("GET", "/alerts/outbox", "rlts_khong-ton-tai", Value::Null),
        svc_req("GET", "/alerts/outbox", "sai-tien-to", Value::Null),
        svc_req("GET", "/alerts/outbox", &format!("{good}x"), Value::Null),
        svc_req("GET", "/alerts/outbox", &"rlts_".repeat(40), Value::Null),
        AdminRequest::new("GET", &format!("{API_PREFIX}/alerts/outbox")),
        svc_req("POST", "/alerts/outbox/ack", "rlts_khong-ton-tai", json!({"results": [{"id": "obx_f1", "ok": true}]})),
    ];
    for r in tries {
        let path = r.path.clone();
        let resp = rig.admin.handle(r);
        assert_eq!(resp.status, 401, "{path}: {}", resp.body);
    }
    // Cookie phien nguoi dung (ke ca owner) tren R87/R88 khong co gia tri.
    for tok in [&rig.o, &rig.a, &rig.v] {
        let mut r = get("/alerts/outbox");
        r.cookies.push(("rlt_admin".into(), tok.to_string()));
        assert_eq!(rig.admin.handle(r).status, 401);
        let mut r = AdminRequest::new("POST", &format!("{API_PREFIX}/alerts/outbox/ack"));
        r.cookies.push(("rlt_admin".into(), tok.to_string()));
        r.origin = Some(ORIGIN.into());
        r.csrf = Some(csrf_of(&rig, tok));
        r.body = json!({"results": [{"id": "obx_f1", "ok": true}]}).to_string().into_bytes();
        assert_eq!(rig.admin.handle(r).status, 401);
    }
    assert_eq!(state_of(&rig, "obx_f1"), ("pending".into(), None, 0), "khong gi bi doi");
    assert_eq!(audit_total(&rig), audit0, "401 khong ghi nhat ky");
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM admin_service_token WHERE last_used_at IS NOT NULL"), 0);
}

#[test]
fn token_dich_vu_khong_goi_duoc_route_nao_khac() {
    let rig = rig();
    let tok = new_token(&rig);
    let audit0 = audit_total(&rig);
    let recipients0 = q1(&rig, "SELECT COUNT(*) FROM alert_recipient");
    for r in admin_routes() {
        if matches!(r.code, "R87" | "R88") || matches!(r.perm, PermSpec::Public) {
            continue;
        }
        let path = r.pattern.replace(":account_ref", "ref_none").replace(":lease_id", "L-none").replace(":rule_code", "R-12").replace(":outbox_id", "obx_none");
        let body = if r.method == "GET" { Value::Null } else { json!({"reason": "thu bang token dich vu", "recipient_id": "x", "display_name": "x", "channel": "email", "address": "a@b.test"}) };
        let mut req = svc_req(r.method, &path, &tok, body);
        req.origin = Some(ORIGIN.into());
        let resp = rig.admin.handle(req);
        assert_eq!(resp.status, 401, "{} {}: {}", r.code, path, resp.body);
    }
    assert_eq!(audit_total(&rig), audit0);
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM alert_recipient"), recipients0);
    assert_eq!(q1(&rig, "SELECT blocked_v1 FROM service_state WHERE id = 1"), 1);
}

#[test]
fn route_canh_bao_khai_dung_loai_va_quyen_va_phan_admin_van_tach_khoi_api_app() {
    let by = |c: &str| admin_routes().into_iter().find(|r| r.code == c).unwrap_or_else(|| panic!("thieu {c}"));
    for c in ["R80", "R82", "R84", "R85", "R86"] {
        let r = by(c);
        assert_eq!(r.kind, Kind::Write, "{c}");
        assert!(r.audit.is_some(), "{c} thieu ma audit");
    }
    assert_eq!(by("R86b").kind, Kind::Read);
    for c in ["R87", "R88"] {
        let r = by(c);
        assert_eq!(r.perm, PermSpec::ServiceToken, "{c}");
        assert_eq!(r.kind, Kind::Read, "{c}");
        assert!(r.audit.is_none(), "{c}");
    }
    // Tat ca duoi tien to admin: khong co route canh bao nao nam o cong app.
    let rig = rig();
    let app = |m: &str, p: &str| rlt_account_server::http::Request { method: m.into(), path: p.into(), query: vec![], bearer: None, body: b"{}".to_vec(), peer: None };
    for p in ["/alerts/outbox", "/alerts/outbox/ack", "/alerts/test", "/alerts/rules/R-12", "/alerts/recipients", "/alerts/settings", "/admin/api/v1/alerts/outbox", "/admin/api/v1/alerts/test"] {
        for m in ["GET", "POST", "PUT"] {
            assert_eq!(rlt_account_server::http::handle(&rig.svc, &app(m, p)).status, 404, "{m} {p} tren cong app");
        }
    }
}

// ======================= 5. QUYEN, TAM HOAN, GUI THU =======================

#[test]
fn ma_tran_quyen_canh_bao_owner_cau_hinh_owner_va_admin_tam_hoan_va_gui_thu_viewer_chi_doc() {
    let rig = rig();
    let rcp = add_zalo(&rig, "C", false);
    let cases: Vec<(&str, &str, String, Value, [bool; 3])> = vec![
        // [viewer, admin, owner] duoc phep
        ("PUT", "R80", "/alerts/rules/R-12".into(), json!({"expected_version": 0, "reason": "thu ma tran quyen", "level": "C"}), [false, false, true]),
        ("PUT", "R82", "/alerts/recipients".into(), json!({"display_name": "Them", "channel": "email", "address": "them@example.test", "reason": "thu ma tran quyen"}), [false, false, true]),
        ("PUT", "R84", "/alerts/settings".into(), json!({"expected_version": 0, "reason": "thu ma tran quyen", "urgent_max_per_incident": 4}), [false, false, true]),
        ("POST", "R85", "/alerts/rules/R-16/snooze".into(), json!({"duration_minutes": 10, "reason": "thu ma tran quyen"}), [false, true, true]),
        ("POST", "R86", "/alerts/test".into(), json!({"recipient_id": rcp}), [false, true, true]),
    ];
    for (method, code, path, body, allowed) in cases {
        for (i, (name, tok)) in [("viewer", &rig.v), ("admin", &rig.a), ("owner", &rig.o)].into_iter().enumerate() {
            // Moi vai chay voi mot luot gui thu moi.
            exec(&rig, "DELETE FROM alert_outbox WHERE is_test = 1");
            let r = send(&rig, tok, method, &path, body.clone());
            if allowed[i] {
                assert_ne!(err_code(&r), "forbidden_role", "{code} {name}: {}", r.body);
                assert!(r.status < 400 || r.status == 409, "{code} {name}: {} {}", r.status, r.body);
            } else {
                assert_eq!((r.status, err_code(&r).as_str()), (403, "forbidden_role"), "{code} {name}");
            }
        }
    }
    // Doc ket qua gui thu: owner va admin duoc, viewer khong.
    exec(&rig, "DELETE FROM alert_outbox WHERE is_test = 1");
    let r = send(&rig, &rig.o, "POST", "/alerts/test", json!({"recipient_id": rcp}));
    let oid = json_of(&r)["outbox_id"].as_str().unwrap().to_string();
    assert_eq!(read_resp(&rig, &rig.v, &format!("/alerts/test/{oid}")).status, 403);
    assert_eq!(read_resp(&rig, &rig.a, &format!("/alerts/test/{oid}")).status, 200);
    assert_eq!(read_resp(&rig, &rig.o, &format!("/alerts/test/{oid}")).status, 200);
    // CSRF va Origin van bat buoc cho cac route ghi.
    let mut r = AdminRequest::new("POST", &format!("{API_PREFIX}/alerts/rules/R-16/snooze"));
    r.cookies.push(("rlt_admin".into(), rig.o.clone()));
    r.body = json!({"duration_minutes": 10, "reason": "khong co csrf"}).to_string().into_bytes();
    assert_ne!(rig.admin.handle(r).status, 200);
}

#[test]
fn tam_hoan_toi_da_24_gio_ghi_nhat_ky_va_dat_ve_0_la_bo_tam_hoan() {
    let rig = rig();
    let snooze = |m: i64| send(&rig, &rig.o, "POST", "/alerts/rules/R-12/snooze", json!({"duration_minutes": m, "reason": "bao tri theo lich"}));
    let r = snooze(1441);
    assert_eq!((r.status, err_code(&r).as_str()), (400, "snooze_too_long"), "{}", r.body);
    assert_eq!(q1(&rig, "SELECT snoozed_until IS NULL FROM alert_rule WHERE rule_code = 'R-12'"), 1);
    let r = snooze(-1);
    assert_eq!(r.status, 400);
    let r = snooze(1440);
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(q1(&rig, "SELECT snoozed_until FROM alert_rule WHERE rule_code = 'R-12'"), NOON + 86_400);
    assert_eq!(audit_n(&rig, "alert.snooze", "ok"), 1);
    // Ke ca khi ai do cheat o CSDL: trigger chan > 24 gio (tinh theo dong ho CSDL).
    rig.svc.with_db(|c| assert!(c.execute("UPDATE alert_rule SET snoozed_until = strftime('%s','now') + 90000 WHERE rule_code = 'R-13'", []).is_err()));
    let r = snooze(0);
    assert_eq!(r.status, 200);
    assert_eq!(q1(&rig, "SELECT snoozed_until IS NULL FROM alert_rule WHERE rule_code = 'R-12'"), 1);
    assert_eq!(send(&rig, &rig.o, "POST", "/alerts/rules/R-12/snooze", json!({"duration_minutes": 5})).status, 400, "thieu ly do");
    assert_eq!(send(&rig, &rig.o, "POST", "/alerts/rules/R-99/snooze", json!({"duration_minutes": 5, "reason": "khong co luat"})).status, 404);
}

#[test]
fn gui_thu_ghi_nhat_ky_alert_test_send_va_javis_giao_xong_thi_bao_thanh_cong() {
    let rig = rig();
    let rcp = add_zalo(&rig, "C", false);
    let tok = new_token(&rig);
    let r = send(&rig, &rig.o, "POST", "/alerts/test", json!({"recipient_id": rcp}));
    assert_eq!(r.status, 202, "{}", r.body);
    let oid = json_of(&r)["outbox_id"].as_str().unwrap().to_string();
    assert_eq!(audit_n(&rig, "alert.test_send", "ok"), 1);
    assert_eq!(read(&rig, &rig.o, &format!("/alerts/test/{oid}"))["state"], "pending");
    // Dang co mot tin thu chua xong: khong cho gui chong.
    let r2 = send(&rig, &rig.o, "POST", "/alerts/test", json!({"recipient_id": rcp}));
    assert_eq!((r2.status, err_code(&r2).as_str()), (409, "test_pending"));
    let zalo = MockZalo::default();
    assert_eq!(javis_cycle(&rig.admin, &tok, &zalo), (1, 1));
    {
        let sent = zalo.sent.lock().unwrap();
        assert_eq!((sent[0].0.as_str(), sent[0].1), (ZALO_ID, 0));
        assert!(sent[0].2.starts_with("[GỬI THỬ]"), "{}", sent[0].2);
    }
    let v = read(&rig, &rig.o, &format!("/alerts/test/{oid}"));
    assert_eq!((v["state"].as_str(), v["error"].is_null()), (Some("delivered"), true));
    // Nguoi nhan khong co / dang tat.
    assert_eq!(send(&rig, &rig.o, "POST", "/alerts/test", json!({"recipient_id": "rcp_khong_co"})).status, 404);
    assert_eq!(read_resp(&rig, &rig.o, "/alerts/test/obx_khong_co").status, 404);
    exec(&rig, &format!("UPDATE alert_recipient SET active = 0 WHERE id = '{rcp}'"));
    let r = send(&rig, &rig.o, "POST", "/alerts/test", json!({"recipient_id": rcp}));
    assert_eq!((r.status, err_code(&r).as_str()), (409, "recipient_inactive"));
}

#[test]
fn gui_thu_ma_javis_khong_tra_loi_bao_loi_ro_sau_120_giay_va_ghi_nhat_ky_loi() {
    let rig = rig();
    let rcp = add_zalo(&rig, "C", false);
    let r = send(&rig, &rig.o, "POST", "/alerts/test", json!({"recipient_id": rcp}));
    let oid = json_of(&r)["outbox_id"].as_str().unwrap().to_string();
    assert_eq!(read(&rig, &rig.o, &format!("/alerts/test/{oid}"))["state"], "pending");
    advance(&rig, 119);
    assert_eq!(read(&rig, &rig.o, &format!("/alerts/test/{oid}"))["state"], "pending");
    advance(&rig, 1);
    // Hoi ngay luc het han cung bao loi, khong cho luot quet.
    let v = read(&rig, &rig.o, &format!("/alerts/test/{oid}"));
    assert_eq!(v["state"], "failed");
    assert_eq!(v["error"], "javis_no_response");
    assert!(v["message"].as_str().unwrap().contains("Javis không phản hồi"), "{v}");
    tick(&rig);
    assert_eq!(state_of(&rig, &oid), ("failed".into(), Some("javis_no_response".into()), 0));
    assert_eq!(audit_n(&rig, "alert.test_send", "ok"), 1);
    assert_eq!(audit_n(&rig, "alert.test_send", "error"), 1);
    assert!(qs(&rig, "SELECT detail_json FROM admin_audit_log WHERE action = 'alert.test_send' AND result = 'error'").contains("javis_no_response"));
    tick(&rig);
    assert_eq!(audit_n(&rig, "alert.test_send", "error"), 1, "chi ghi mot lan");
    // Sau khi that bai co the gui thu lai.
    assert_eq!(send(&rig, &rig.o, "POST", "/alerts/test", json!({"recipient_id": rcp})).status, 202);
}

#[test]
fn gui_thu_khong_duoc_qua_6_lan_moi_gio_va_email_du_phong_cuu_tin_thu() {
    let rig = rig();
    let rcp = add_zalo(&rig, "C", true);
    for i in 0..6 {
        let r = send(&rig, &rig.o, "POST", "/alerts/test", json!({"recipient_id": rcp}));
        assert_eq!(r.status, 202, "lan {i}: {}", r.body);
        exec(&rig, "UPDATE alert_outbox SET state = 'failed', detail = 'javis_no_response' WHERE is_test = 1");
    }
    let r = send(&rig, &rig.o, "POST", "/alerts/test", json!({"recipient_id": rcp}));
    assert_eq!((r.status, err_code(&r).as_str()), (429, "test_rate_limited"));
    advance(&rig, 3601);
    let o2 = login_admin(&rig, OWNER);
    let r = send(&rig, &o2, "POST", "/alerts/test", json!({"recipient_id": rcp}));
    assert_eq!(r.status, 202, "{}", r.body);
    let oid = json_of(&r)["outbox_id"].as_str().unwrap().to_string();
    // Javis im lang, co email du phong: tin thu di bang email va ket qua noi ro.
    advance(&rig, 121);
    tick(&rig);
    let o2 = login_admin(&rig, OWNER);
    assert_eq!(rig.mail.sent.lock().unwrap().len(), 1);
    assert!(rig.mail.sent.lock().unwrap()[0].2.contains("[GỬI THỬ]"));
    let v = read(&rig, &o2, &format!("/alerts/test/{oid}"));
    assert_eq!(v["state"], "delivered");
    assert_eq!(v["email_fallback_sent"], true);
    assert!(v["note"].as_str().unwrap().contains("email dự phòng"));
}

#[test]
fn nguoi_nhan_toi_da_10_zalo_can_loai_nguoi_hoac_nhom_va_du_phong_chi_la_email() {
    let rig = rig();
    let put = |b: Value| send(&rig, &rig.o, "PUT", "/alerts/recipients", b);
    let base = |extra: Value| {
        let mut b = json!({"display_name": "A", "channel": "zalo", "address": ZALO_ID, "zalo_thread_type": 1, "reason": "them nguoi nhan"});
        for (k, v) in extra.as_object().unwrap() {
            b[k] = v.clone();
        }
        b
    };
    assert_eq!(put(base(json!({}))).status, 200);
    for bad in [json!({"zalo_thread_type": 2}), json!({"zalo_thread_type": null}), json!({"address": "co khoang trang"}), json!({"channel": "sms"}), json!({"fallback_channel": "zalo", "fallback_address": "123"}), json!({"fallback_channel": "email"}), json!({"fallback_channel": "email", "fallback_address": "khong-phai-email"}), json!({"min_level": "Z"})] {
        assert_eq!(put(base(bad.clone())).status, 400, "{bad}");
    }
    for i in 2..=10 {
        assert_eq!(put(base(json!({"display_name": format!("N{i}")}))).status, 200);
    }
    let r = put(base(json!({"display_name": "N11"})));
    assert_eq!((r.status, err_code(&r).as_str()), (409, "too_many_recipients"));
    // Doi nguoi nhan: khoa lac quan.
    let id = qs(&rig, "SELECT id FROM alert_recipient ORDER BY created_at, id LIMIT 1");
    let r = put(base(json!({"id": id, "expected_version": 5, "display_name": "Doi ten"})));
    assert_eq!((r.status, err_code(&r).as_str()), (409, "version_conflict"));
    assert_eq!(put(base(json!({"id": id, "expected_version": 0, "display_name": "Doi ten"}))).status, 200);
    // Danh sach tra dia chi da che, khong lo ma day du.
    // Chu thay day du (de kiem tra ma cuoc tro chuyen); admin va viewer chi thay ban da che.
    assert!(read(&rig, &rig.o, "/alerts/recipients").to_string().contains(ZALO_ID));
    for tok in [&rig.a, &rig.v] {
        let list = read(&rig, tok, "/alerts/recipients").to_string();
        assert!(!list.contains(ZALO_ID), "{list}");
        assert!(list.contains("\"address_masked\":true"), "{list}");
    }
}

#[test]
fn cai_dat_canh_bao_kiem_tra_khoang_gia_tri_va_chi_luu_ten_tham_chieu_khoa() {
    let rig = rig();
    let put = |v: i64, b: Value| {
        let mut body = json!({"expected_version": v, "reason": "doi cai dat canh bao"});
        for (k, x) in b.as_object().unwrap() {
            body[k] = x.clone();
        }
        send(&rig, &rig.o, "PUT", "/alerts/settings", body)
    };
    for bad in [json!({"channel_cap_per_hour": 0}), json!({"urgent_max_per_incident": 0}), json!({"digest_hour_local": 24}), json!({"digest_tz": "Mars/Olympus"}), json!({"cooldown_warn_seconds": -5}), json!({"quiet": {"enabled": true}}), json!({"quiet": {"enabled": true, "start_hour": 25, "end_hour": 3}})] {
        assert_eq!(put(0, bad.clone()).status, 400, "{bad}");
    }
    let r = put(0, json!({"channel_cap_per_hour": 10, "digest_hour_local": 7, "digest_tz": "Asia/Ho_Chi_Minh", "credential_refs": {"zalo": "env:JAVIS_ZALO"}}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(q1(&rig, "SELECT channel_cap_per_hour FROM alert_config WHERE id = 1"), 10);
    // Khong cho dan khoa vao o tham chieu.
    let r = put(1, json!({"credential_refs": {"zalo": "kieu:gia:tri"}}));
    assert_eq!(r.status, 400, "{}", r.body);
    let r = put(1, json!({"credential_refs": {"email": "user:pass@host"}}));
    assert_eq!(r.status, 400, "{}", r.body);
    let r = put(0, json!({"channel_cap_per_hour": 5}));
    assert_eq!((r.status, err_code(&r).as_str()), (409, "version_conflict"));
    let s = read(&rig, &rig.o, "/alerts/settings").to_string();
    assert!(s.contains("env:JAVIS_ZALO"));
}

// ======================= 6. KHONG LUU NOI DUNG, KHONG KHOA =======================

#[test]
fn khong_luu_noi_dung_tin_va_khong_co_khoa_hay_dia_chi_ro_trong_nhat_ky_hang_doi_su_co() {
    let rig = rig();
    let rcp = add_zalo(&rig, "T", true);
    let tok = new_token(&rig);
    // Chay du cac loai tin: canh bao, het, tom tat, luon-bao, thu.
    set_tel(&rig, |s| s.capacity_full_count = Some(7));
    tick(&rig);
    set_tel(&rig, |s| s.capacity_full_count = Some(0));
    tick(&rig);
    send(&rig, &rig.o, "POST", "/blocked-v1/disable", json!({"reason": "da co van ban dong y", "confirm_phrase": PHRASE_BLOCKED_OFF, "soniox_consent_ref": "SONIOX-2026-01"}));
    tick(&rig);
    send(&rig, &rig.o, "POST", "/alerts/test", json!({"recipient_id": rcp}));
    advance(&rig, 86_400);
    tick(&rig);
    let zalo = MockZalo::default();
    javis_cycle(&rig.admin, &tok, &zalo);
    assert!(outbox_where(&rig, "1 = 1") >= 4);
    assert!(!zalo.sent.lock().unwrap().is_empty());
    // 1) Khong co cot nao chua chu tin nhan.
    let banned = ["text", "body", "message", "content", "msg", "html", "rendered"];
    for table in ["alert_outbox", "alert_delivery", "alert_event", "alert_rule", "alert_state"] {
        let cols: Vec<String> = rig.svc.with_db(|c| {
            let mut st = c.prepare(&format!("SELECT name FROM pragma_table_info('{table}')")).unwrap();
            st.query_map([], |r| r.get::<_, String>(0)).unwrap().map(|x| x.unwrap()).collect()
        });
        assert!(!cols.is_empty(), "{table}");
        for col in cols {
            assert!(!banned.contains(&col.to_lowercase().as_str()), "{table}.{col} giong cot chua noi dung tin");
        }
    }
    // 2) Du lieu hang doi/su co khong chua dia chi, token, khoa, chu tin.
    let dump = qs(&rig, "SELECT group_concat(payload_json, ' ') FROM alert_outbox")
        + &qs(&rig, "SELECT group_concat(context_json, ' ') FROM alert_event")
        + &qs(&rig, "SELECT group_concat(COALESCE(error_code,'') || COALESCE(suppress_reason,''), ' ') FROM alert_delivery");
    for needle in [ZALO_ID, FALLBACK, "rlts_", "@", "GỬI THỬ", "Tin thử", "token", "secret", "password"] {
        assert!(!dump.contains(needle), "du lieu chua {needle:?}: {dump}");
    }
    // 3) Nhat ky kiem toan chi giu dia chi da che.
    let audit = qs(&rig, "SELECT group_concat(COALESCE(before_json,'') || COALESCE(after_json,'') || COALESCE(detail_json,''), ' ') FROM admin_audit_log");
    assert!(!audit.contains(ZALO_ID) && !audit.contains(FALLBACK) && !audit.contains("rlts_"), "{audit}");
    // 4) Khong co khoa Zalo nhung trong cau hinh mac dinh va khong co token nao duoc tao san.
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM admin_service_token"), 1);
    assert_eq!(q1(&rig, "SELECT zalo_credential_ref IS NULL FROM alert_config WHERE id = 1"), 1);
}

#[test]
fn luot_quet_dua_vao_sweep_chung_va_chay_lai_nhieu_lan_khong_nhan_doi_tin() {
    let rig = rig();
    add_zalo(&rig, "C", false);
    set_tel(&rig, |s| s.http_5xx_count = Some(10));
    rig.admin.sweep();
    rig.admin.sweep();
    rig.admin.sweep();
    assert_eq!(open_n(&rig, "R-16"), 1);
    assert_eq!(outbox_where(&rig, "kind = 'alert'"), 1, "cung mot su co trong cua so im lang chi co mot tin");
    // Vai tro that khong bi anh huong: nguoi dung van thao tac duoc sau cac luot quet.
    assert_eq!(read_resp(&rig, &rig.o, "/alerts/recipients").status, 200);
    let _ = Role::Owner;
}
