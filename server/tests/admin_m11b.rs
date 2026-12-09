//! M11b: dong cac AC con thieu ADnn (xem docs/bao-cao-m11b.md). Moi test ghi ro AC, do HIEU LUC chu khong chi do viec ghi.
//! Tien ich chep tu admin_m11a.rs (moi tep test la mot crate). Khong mang that, khong Soniox that, khong Google that.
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

// ---------- AC-AD03.6: nhat ky giu toi thieu 12 thang, khong tu xoa duoi han ----------

#[test]
fn ad03_6_nhat_ky_duoi_12_thang_khong_xoa_duoc_ke_ca_khi_don_dep_chi_dong_tren_12_thang_moi_xoa() {
    let rig = rig();
    // Dong tho: trigger SQLite dung dong ho he thong that, nen dung moc thoi gian that.
    let real_now: i64 = rig.svc.with_db(|c| c.query_row("SELECT CAST(strftime('%s','now') AS INTEGER)", [], |r| r.get(0)).unwrap());
    let ins = |ts: i64, tag: &str| {
        rig.svc.with_db(|c| {
            c.execute(
                "INSERT INTO admin_audit_log (ts, actor_email, actor_role, action, target_type, target_id, result) VALUES (?1, 'chu@example.test', 'owner', 'account.view_detail', 'account', ?2, 'ok')",
                rusqlite::params![ts, tag],
            )
            .unwrap();
        });
    };
    ins(real_now - 300 * 86_400, "cu-300-ngay");
    ins(real_now - 364 * 86_400, "cu-364-ngay");
    ins(real_now - 400 * 86_400, "cu-400-ngay");
    let count = |tag: &str| q1(&rig, &format!("SELECT COUNT(*) FROM admin_audit_log WHERE target_id = '{tag}'"));
    // Xoa dong duoi 12 thang: bi chan (loi tu trigger), dong van con.
    for tag in ["cu-300-ngay", "cu-364-ngay"] {
        let e = rig.svc.with_db(|c| c.execute("DELETE FROM admin_audit_log WHERE target_id = ?1", [tag]).unwrap_err().to_string());
        assert!(e.contains("khong xoa dong duoi 12 thang"), "{e}");
        assert_eq!(count(tag), 1, "{tag} phai con nguyen");
    }
    // Sua khong duoc o bat ky tuoi nao.
    let e = rig.svc.with_db(|c| c.execute("UPDATE admin_audit_log SET reason = 'sua' WHERE target_id = 'cu-400-ngay'", []).unwrap_err().to_string());
    assert!(e.contains("chi them, khong sua"), "{e}");
    // Bo quet nen (sweep) va don dep khong lam mat dong nao duoi 12 thang, du dong ho may chu tien 100 ngay.
    rig.clock.advance(100 * 86_400);
    rig.admin.sweep();
    assert_eq!(count("cu-300-ngay"), 1);
    assert_eq!(count("cu-364-ngay"), 1);
    // Dong qua 12 thang thi xoa duoc (de dung luong khong tang vo han).
    assert_eq!(rig.svc.with_db(|c| c.execute("DELETE FROM admin_audit_log WHERE target_id = 'cu-400-ngay'", []).unwrap()), 1);
    assert_eq!(count("cu-400-ngay"), 0);
}

// ---------- AC-AD17.3: nhat ky dang nhap that bai giu 30 ngay va toi da 10.000 dong ----------

#[test]
fn ad17_3_nhat_ky_dang_nhap_that_bai_giu_30_ngay_va_tran_10000_dong() {
    let rig = rig();
    let now = rig.clock.now();
    let ins = |email: &str, minute: i64, at: i64| {
        rig.svc.with_db(|c| {
            c.execute(
                "INSERT INTO admin_login_failure (scope, code, email, email_key, source, minute_bucket, count, first_at, last_at) VALUES ('app', 'email_not_allowed', ?1, ?1, 'app', ?2, 1, ?3, ?3)",
                rusqlite::params![email, minute, at],
            )
            .unwrap();
        });
    };
    ins("cu@example.test", now - 31 * 86_400, now - 31 * 86_400); // 31 ngay: qua han
    ins("gan@example.test", now - 29 * 86_400, now - 29 * 86_400); // 29 ngay: con han
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM admin_login_failure"), 2);
    rig.admin.sweep();
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM admin_login_failure WHERE email = 'cu@example.test'"), 0, "dong 31 ngay phai bi don");
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM admin_login_failure WHERE email = 'gan@example.test'"), 1, "dong 29 ngay phai con");
    // Tran 10.000 dong: gui 10.050 loi khac nhau, bang khong vuot 10.000 va dong moi nhat con.
    rig.svc.with_db(|c| {
        let tx = c.unchecked_transaction().unwrap();
        for i in 0..10_050 {
            tx.execute(
                "INSERT INTO admin_login_failure (scope, code, email, email_key, source, minute_bucket, count, first_at, last_at) VALUES ('app', 'email_not_allowed', ?1, ?1, 'app', ?2, 1, ?3, ?3)",
                rusqlite::params![format!("x{i}@example.test"), now, now],
            )
            .unwrap();
        }
        tx.commit().unwrap();
    });
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM admin_login_failure"), 10_000, "tran cung 10.000 dong");
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM admin_login_failure WHERE email = 'x10049@example.test'"), 1, "dong moi nhat con");
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM admin_login_failure WHERE email = 'x0@example.test'"), 0, "dong cu nhat bi day ra");
    // Qua trinh tren khong lam API doc cham/loi: man nhat ky van tra 200 voi tong dung.
    assert_eq!(read(&rig, &rig.o, "/auth-failures?place=app&size=5")["total"], 10_000);
}

// ---------- AC-AD13.5: bi mat chi hien da dat/chua dat, quyen tep, ngay sua; khong gia tri/do dai/bam ----------

#[test]
fn ad13_5_trang_thai_bi_mat_chi_co_quyen_tep_va_ngay_sua_khong_ro_gia_tri() {
    use std::os::unix::fs::PermissionsExt;
    let clock = Clock::frozen(NOON);
    let svc = Arc::new(Service::in_memory(app_cfg(), clock.clone()).with_jwks(mock_google::jwks()));
    let dir = std::env::temp_dir().join(format!("rlt-m11b-sec-{}-{}", std::process::id(), rlt_account_server::util::random_hex::<4>()));
    std::fs::create_dir_all(&dir).unwrap();
    let good = dir.join("pepper.txt");
    let bad = dir.join("soniox.txt");
    std::fs::write(&good, "GIA-TRI-BI-MAT-KHONG-DUOC-LO-0123456789").unwrap();
    std::fs::write(&bad, "SONIOX-KEY-NHAY-CAM-9876543210").unwrap();
    std::fs::set_permissions(&good, std::fs::Permissions::from_mode(0o600)).unwrap();
    std::fs::set_permissions(&bad, std::fs::Permissions::from_mode(0o644)).unwrap();
    let rig = rig_on_files(svc, clock, vec![("RLT_ACCOUNT_PEPPER_FILE".into(), good.clone()), ("RLT_SONIOX_API_KEY_FILE".into(), bad.clone())]);
    let r = send_req_get(&rig, "/secrets/status");
    let body = r.to_string();
    let item = |n: &str| r["items"].as_array().unwrap().iter().find(|i| i["secret_name"] == n).unwrap().clone();
    assert_eq!(item("pepper")["file_mode_ok"], true, "tep 600: quyen dung");
    assert_eq!(item("soniox_key")["file_mode_ok"], false, "tep 644: quyen sai");
    assert_eq!(item("google_client_secret")["file_mode_ok"], Value::Null, "khong tu tep: khong co quyen de bao");
    let date = item("pepper")["file_modified_on"].as_str().unwrap().to_string();
    assert_eq!(date.len(), 10, "ngay sua dang YYYY-MM-DD: {date}");
    // KHONG co gia tri, do dai hay bam o bat ky truong nao.
    for leak in ["GIA-TRI-BI-MAT", "SONIOX-KEY", "0123456789", "9876543210"] {
        assert!(!body.contains(leak), "ro ri {leak}");
    }
    for field in ["length", "len", "hash", "sha", "digest", "value", "prefix"] {
        for i in r["items"].as_array().unwrap() {
            assert!(i.get(field).is_none(), "khong duoc co truong {field}");
        }
    }
    // Doi quyen tep: cung API phan anh ngay (do hieu luc, khong phai gia tri cau hinh).
    std::fs::set_permissions(&bad, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(rig_item(&rig, "soniox_key")["file_mode_ok"], true);
}

fn send_req_get(rig: &Rig, path: &str) -> Value {
    read(rig, &rig.o, path)
}

fn rig_item(rig: &Rig, name: &str) -> Value {
    read(rig, &rig.o, "/secrets/status")["items"].as_array().unwrap().iter().find(|i| i["secret_name"] == name).unwrap().clone()
}

// ---------- AC-AD21.2: giay hieu luc theo thu tu doi soat > bao cao > quan sat, kem nhan nguon ----------

#[test]
fn ad21_2_giay_hieu_luc_uu_tien_doi_soat_roi_bao_cao_roi_quan_sat_va_nhan_nguon() {
    let rig = rig();
    let day0 = rig.clock.now() - rig.clock.now() % 86_400;
    // (a) provider 4000, reported 3900 -> eff 4000, reconciled.
    // (b) provider 0, reported 3900 -> eff 3900, reported.
    // (c) ca hai 0, quan sat 500 -> eff 500, observed.
    add_src_lease(&rig, "a", day0 + 10, 4000, 3900, 0);
    add_src_lease(&rig, "b", day0 + 20, 0, 3900, 0);
    add_src_lease(&rig, "c", day0 + 30, 0, 0, 500);
    let eff = |id: &str| -> (i64, String) { rig.svc.with_db(|c| c.query_row("SELECT eff_s, eff_src FROM v_lease_eff WHERE lease_id = ?1", [id], |r| Ok((r.get(0)?, r.get(1)?))).unwrap()) };
    assert_eq!(eff("a"), (4000, "reconciled".to_string()));
    assert_eq!(eff("b"), (3900, "reported".to_string()));
    assert_eq!(eff("c"), (500, "observed".to_string()));
    // API: moi nguon rieng le tra dung nhan (xoa lease khac de tung nguon don le).
    for (keep, secs, label) in [("a", 4000, "reconciled"), ("b", 3900, "reported"), ("c", 500, "observed")] {
        rig.svc.with_db(|c| c.execute("DELETE FROM lease", []).unwrap());
        match keep {
            "a" => add_src_lease(&rig, "a", day0 + 10, 4000, 3900, 0),
            "b" => add_src_lease(&rig, "b", day0 + 20, 0, 3900, 0),
            _ => add_src_lease(&rig, "c", day0 + 30, 0, 0, 500),
        }
        let m = read(&rig, &rig.o, "/analytics/summary?keys=seconds_eff");
        let m = metric_of(&m, "seconds_eff");
        assert_eq!((m["value"].clone(), m["source_label"].clone()), (json!(secs), json!(label)), "{keep}");
        // dua lease khac tro lai cho vong sau
    }
}

// ---------- AC-AD21.4: M-12 chi phi uoc tinh, delta va % so voi cung khung gio hom qua ----------

#[test]
fn ad21_4_chi_phi_m12_khoang_uoc_tinh_delta_va_phan_tram_so_voi_cung_khung_gio_hom_qua() {
    let rig = rig();
    let d = rig.clock.now() - rig.clock.now() % 86_400;
    // Hom nay (den 12:00): 5400 giay. Hom qua cung khung (den 12:00): 3600 giay.
    add_src_lease(&rig, "h1", d + 100, 5400, 0, 0);
    add_src_lease(&rig, "q1", d - 86_400 + 100, 3600, 0, 0);
    let v = read(&rig, &rig.o, "/analytics/summary?keys=cost_micro_usd");
    let m = metric_of(&v, "cost_micro_usd");
    assert_eq!(m["estimate"], true);
    // 5400 giay = 1,5 gio: don gia 0,12 den 0,24 USD/gio => 0,18 den 0,36 USD.
    assert_eq!(m["range"], json!({"low_micro_usd": 180_000, "high_micro_usd": 360_000}), "{m}");
    assert_eq!(m["ref_1d"]["range"], json!({"low_micro_usd": 120_000, "high_micro_usd": 240_000}), "{m}");
    assert_eq!(m["delta_1d_micro_usd"], 120_000, "delta tinh theo can tren +0,12 USD (can duoi +0,06)");
    assert_eq!(m["delta_basis"], "high");
    assert_eq!(m["pct_1d"], json!(50.0), "+50%");
    assert_eq!(m["polarity"], "up_bad", "chi phi tang la xau");
    assert_eq!(v["cost"]["estimate"], true);
    // 3600 giay: 0,12 den 0,24.
    rig.svc.with_db(|c| c.execute("UPDATE lease SET provider_seconds = 3600, ended_at = started_at + 3600 WHERE id = 'h1'", []).unwrap());
    let v = read(&rig, &rig.o, "/analytics/summary?keys=cost_micro_usd");
    assert_eq!(metric_of(&v, "cost_micro_usd")["range"], json!({"low_micro_usd": 120_000, "high_micro_usd": 240_000}));
    assert_eq!(metric_of(&v, "cost_micro_usd")["delta_1d_micro_usd"], 0);
}

// ---------- AC-AD20.1: the tong quan M-02..M-08, DAU = 9 voi 40 tai khoan, 15 lease hop le tu 9 tai khoan ----------

#[test]
fn ad20_1_the_tong_quan_dau_bang_9_khi_40_tai_khoan_15_lease_hop_le_tu_9_tai_khoan() {
    let rig = rig();
    let d = rig.clock.now() - rig.clock.now() % 86_400;
    let users: Vec<AppUser> = (1..=40).map(|n| app_user(&rig, n)).collect();
    let ids: Vec<String> = users.iter().map(|u| account_id_of(&rig, &u.aref)).collect();
    // 15 lease hop le (>= 60 giay) tu 9 tai khoan: tai khoan i (0..9) co lease; 6 tai khoan dau co 2 lease.
    for n in 0..15usize {
        let acct = &ids[if n < 12 { n % 6 } else { 6 + (n - 12) }];
        lease_for(&rig, &format!("q{n}"), Some(acct), d + 600 + n as i64 * 60, 120);
    }
    // 1 lease ngan (< 60 giay) tu tai khoan thu 20: khong tinh DAU.
    lease_for(&rig, "ngan", Some(&ids[19]), d + 4000, 30);
    let keys = "accounts_total,dau,wau,mau,accounts_new,stickiness,leases_active,peak_concurrent,leases_qual";
    let v = read(&rig, &rig.o, &format!("/analytics/summary?keys={keys}"));
    assert_eq!(metric_of(&v, "accounts_total")["value"], 40);
    assert_eq!(metric_of(&v, "dau")["value"], 9, "DAU = so tai khoan co lease hop le hom nay");
    assert_eq!(metric_of(&v, "leases_qual")["value"], 15);
    // Moi the co du truong delta/pct theo cong thuc muc 2.
    for key in keys.split(',') {
        let m = metric_of(&v, key);
        for f in ["value", "delta_1d", "delta_7d", "pct_1d", "pct_7d", "pct_state_1d", "pct_state_7d", "polarity"] {
            assert!(m.get(f).is_some() || (f == "value" && m.get("range").is_some()), "{key} thieu {f}");
        }
    }
    // Tham so: them 1 tai khoan thu 10 co lease hop le -> DAU len 10 (do hieu luc, khong phai so cung).
    lease_for(&rig, "q-moi", Some(&ids[30]), d + 5000, 200);
    let v = read(&rig, &rig.o, "/analytics/summary?keys=dau");
    assert_eq!(metric_of(&v, "dau")["value"], 10);
}

// ---------- AC-AD24.4: R1 (thu cong) va R2 (kich ban) la hai dong rieng, khong cong thanh mot so ----------

#[test]
fn ad24_4_doanh_thu_thu_cong_va_kich_ban_la_hai_dong_rieng_khong_co_tong_cong_gop() {
    let rig = rig();
    let u = app_user(&rig, 1);
    set_plan(&rig, &account_id_of(&rig, &u.aref), "plan");
    let v0 = read(&rig, &rig.o, "/config/revenue")["version"].as_i64().unwrap();
    let r = send(&rig, &rig.o, "PUT", "/config/revenue", json!({"plan_price_micro_usd_per_month": 9_990_000, "expected_version": v0, "reason": "gia du kien"}));
    assert_eq!(r.status, 200, "{}", r.body);
    let r = send(
        &rig,
        &rig.o,
        "POST",
        "/revenue-entries",
        json!({"client_request_id": "req-m11b-1", "kind": "receipt", "amount_micro_usd": 5_000_000, "recorded_for": "2026-12-03", "note": "chuyen khoan", "reason": "khach tra thang 12"}),
    );
    assert_eq!(r.status, 201, "{}", r.body);
    let v = read(&rig, &rig.o, "/analytics/revenue");
    let sc = &v["tiers"]["scenario"];
    let man = &v["tiers"]["manual"];
    assert_eq!(sc["revenue_micro_usd"], 9_990_000);
    assert_eq!(man["net_micro_usd"], 5_000_000);
    assert_ne!(sc["label"], man["label"], "hai dong khac nhan");
    // Khong co mot con so nao bang tong R1 + R2 o bat ky dau trong phan hoi (khong cong ngam).
    fn walk(v: &Value, bad: i64, path: &str) {
        match v {
            Value::Number(n) => assert_ne!(n.as_i64(), Some(bad), "tong R1+R2 xuat hien tai {path}"),
            Value::Object(m) => m.iter().for_each(|(k, x)| walk(x, bad, &format!("{path}.{k}"))),
            Value::Array(a) => a.iter().enumerate().for_each(|(i, x)| walk(x, bad, &format!("{path}[{i}]"))),
            _ => {}
        }
    }
    walk(&v, 9_990_000 + 5_000_000, "$");
    // Bien loi nhuan cung tach hai dong.
    assert!(v["margin"]["scenario"].is_object() && v["margin"]["manual"].is_object());
    assert_ne!(v["margin"]["scenario"], v["margin"]["manual"]);
}

// ---------- AC-AD15.6: su co co tin that bai het luot -> co co delivery_failed de hien banner ----------

#[test]
fn ad15_6_su_co_co_tin_that_bai_het_luot_duoc_danh_dau_delivery_failed() {
    let rig = rig();
    let now = rig.clock.now();
    rig.svc.with_db(|c| {
        c.execute("INSERT INTO alert_recipient (id, display_name, channel, address, zalo_thread_type, created_at, updated_at) VALUES ('rc1', 'Chu', 'zalo', 'x', 0, ?1, ?1)", [now]).unwrap();
    });
    // Hai su co: e-ok co tin da gui; e-fail co tin that bai het luot.
    tick(&rig);
    rig.svc.with_db(|c| {
        for (id, st) in [("e-ok", "delivered"), ("e-fail", "failed")] {
            c.execute(
                "INSERT INTO alert_event (id, rule_code, level, state, subject_key, opened_at, sent_count, suppressed_count, context_json) VALUES (?1, 'R-05', 'K', 'open', ?1, ?2, 0, 0, '{}')",
                rusqlite::params![id, now],
            )
            .unwrap();
            c.execute(
                "INSERT INTO alert_outbox (id, event_id, recipient_id, kind, level, state, attempts, is_test, payload_json, created_at, fallback_done, delivered_at) VALUES (?1, ?2, 'rc1', 'alert', 'K', ?3, 3, 0, '{}', ?4, 1, CASE WHEN ?3 = 'delivered' THEN ?4 END)",
                rusqlite::params![format!("o-{id}"), id, st, now],
            )
            .unwrap();
        }
    });
    let v = read(&rig, &rig.o, "/alerts/events?active=true");
    let get = |id: &str| v["items"].as_array().unwrap().iter().find(|i| i["event_id"] == id).unwrap().clone();
    assert_eq!(get("e-ok")["delivery_failed"], false);
    assert_eq!(get("e-fail")["delivery_failed"], true);
}
