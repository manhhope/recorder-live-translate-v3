//! Dashboard quan tri M5: bang tong hop ngay UTC, bo quet chot ngay, trung binh chi tren ngay tron, chenh lech N-1/N-7,
//! doanh thu UOC TINH, gia kich ban co phien ban (409), so cai thu cong chi them (dao bang dong void) va phan quyen Q-AD4 = A.
//! Khong mang that, khong Soniox that: dong ho dong bang, lease chen thang vao CSDL.

#[path = "common/mock_google.rs"]
mod mock_google;
#[path = "common/mock_admin_google.rs"]
mod mock_admin_google;
mod common;

use mock_admin_google::{start, AdminGoogle, ADMIN_CLIENT_ID, ADMIN_CODE, ADMIN_SECRET};
use rlt_account_server::admin::read::cost_micro;
use rlt_account_server::admin::server::{AdminRequest, AdminResponse};
use rlt_account_server::admin::{AdminConfig, AdminService, API_PREFIX};
use rlt_account_server::config::Secret;
use rlt_account_server::{Clock, Config, Service};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;

const ORIGIN: &str = "https://dash.example.test:8444";
const OWNER: &str = "chu@example.test";
const ADMIN: &str = "ad@example.test";
const VIEWER: &str = "xem@example.test";
const DAY: i64 = 86_400;
/// 2026-12-07 00:00:00 UTC (hom nay trong bo kiem thu).
const D: i64 = 20794 * DAY;
const NOON: i64 = D + 43_200;
/// Don gia mac dinh cua `spend_cap` (micro-USD / gio).
const PRICE_LOW: i64 = 120_000;
const PRICE_HIGH: i64 = 240_000;

struct Rig {
    admin: Arc<AdminService>,
    svc: Arc<Service>,
    clock: Clock,
    g: AdminGoogle,
    #[allow(dead_code)]
    dir: PathBuf,
    o: String,
    a: String,
    v: String,
    u1: String,
    u2: String,
    r1: String,
    r2: String,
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



/// Xoa tai khoan u2 bang luong that cua app (dang nhap lai Google roi xoa); de lai bia mo.
fn delete_u2(rig: &Rig) {
    let c = common::ctx(&rig.svc, "sub-2", "u2@example.test", "dev-2");
    let n = common::nonce(&rig.svc);
    rig.svc.delete_reauth(&c, &common::id_token(&rig.svc, "sub-2", "u2@example.test", true, &n), &n).unwrap();
    rig.svc.delete_account(&c).unwrap();
}

fn app_cfg() -> Config {
    Config { blocked_v1: false, ..common::cfg() }
}

fn u1_secs(k: i64) -> i64 {
    600 + 60 * k
}

/// Giay hieu luc ca ngay `k` ngay truoc (chi hai nguoi dung): u1 mot lease, u2 mot lease 300 giay; rieng ngay 1 co hai lease cua u2.
fn day_total(k: i64) -> i64 {
    if k == 1 {
        u1_secs(1) + 900 + 100
    } else {
        u1_secs(k) + 300
    }
}

/// Giay hieu luc cua hom nay: u1 400 va 1200, mot lease khong tai khoan 500.
const TODAY_SECS: i64 = 2100;

fn insert_lease(rig: &Rig, id: &str, acct: Option<&str>, started: i64, secs: i64) {
    rig.svc.with_db(|c| {
        c.execute(
            "INSERT INTO lease (id, account_id, device_id, reserved_seconds, charged_seconds, provider_seconds, provisional_seconds, reported_seconds, reconnect_count, state, backend, key_prefix, started_at, ended_at)
             VALUES (?1, ?2, NULL, 3600, 0, ?3, 0, 0, 0, 'ended', 'simulated', 'k', ?4, ?5)",
            rusqlite::params![id, acct, secs, started, started + secs],
        )
        .unwrap();
    });
}

fn user(svc: &Arc<Service>, n: u32) -> (String, String) {
    let token = common::token(svc, &format!("sub-{n}"), &format!("u{n}@example.test"), &format!("dev-{n}"));
    let ctx = svc.authenticate(&token).unwrap();
    let aref: String = svc.with_db(|c| c.query_row("SELECT opaque_ref FROM account WHERE id = ?1", [&ctx.account_id], |r| r.get(0)).unwrap());
    (ctx.account_id, aref)
}

/// Dung moi truong: dong ho chay tu 28/11 den 7/12 UTC, bo quet chay moi dem (tru cac lan trong `skip`), roi dang nhap 3 vai.
/// `skip` la so thu tu lan nhich dong ho (0..=9); lan `i` chay luc `(D - 9 ngay + i ngay) + 60 giay`, chot ngay `D - 10 ngay + i`.
fn build(cfg: Config, skip: &[i64]) -> Rig {
    let start_ts = D - 9 * DAY + 60;
    let clock = Clock::frozen(start_ts);
    let g = start();
    let svc = Arc::new(Service::in_memory(cfg, clock.clone()).with_jwks(mock_google::jwks()));
    let dir = std::env::temp_dir().join(format!("rlt-admin-m5-{}-{}", std::process::id(), rlt_account_server::util::random_hex::<4>()));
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
    let (u1, r1) = user(&svc, 1);
    let (u2, r2) = user(&svc, 2);
    svc.with_db(|c| {
        c.execute("UPDATE account SET plan = 'plan' WHERE id = ?1", [&u1]).unwrap();
        c.execute("UPDATE account SET plan = 'trial' WHERE id = ?1", [&u2]).unwrap();
    });
    let mut rig = Rig { admin, svc, clock, g, dir, o: String::new(), a: String::new(), v: String::new(), u1, u2, r1, r2 };
    for k in [9, 7, 6, 4, 3, 2, 1] {
        let day = D - k * DAY;
        let (a1, a2) = (rig.u1.clone(), rig.u2.clone());
        insert_lease(&rig, &format!("l1-{k}"), Some(&a1), day + 3600, u1_secs(k));
        if k == 1 {
            insert_lease(&rig, "l2-1a", Some(&a2), day + 72_000, 900);
            insert_lease(&rig, "l2-1b", Some(&a2), day + 86_399, 100);
        } else {
            insert_lease(&rig, &format!("l2-{k}"), Some(&a2), day + 7200, 300);
        }
    }
    let a1 = rig.u1.clone();
    insert_lease(&rig, "t1", Some(&a1), D, 400);
    insert_lease(&rig, "t2", Some(&a1), D + 3600, 1200);
    insert_lease(&rig, "t3", None, D + 7200, 500);
    for i in 0..=9 {
        if i > 0 {
            rig.clock.advance(DAY);
        }
        if !skip.contains(&i) {
            rig.admin.analytics_tick();
        }
    }
    rig.clock.advance(NOON - rig.clock.now());
    rig.o = login_admin(&rig, OWNER);
    rig.a = login_admin(&rig, ADMIN);
    rig.v = login_admin(&rig, VIEWER);
    rig
}

fn rig() -> Rig {
    build(app_cfg(), &[5])
}

fn iso(rig: &Rig, ts: i64) -> String {
    rig.svc.with_db(|c| c.query_row("SELECT date(?1, 'unixepoch')", [ts], |r| r.get(0)).unwrap())
}

fn call(rig: &Rig, tok: &str, path: &str) -> AdminResponse {
    let mut r = get(path);
    r.cookies.push(("rlt_admin".into(), tok.to_string()));
    rig.admin.handle(r)
}

fn metric<'a>(v: &'a Value, key: &str) -> &'a Value {
    v["metrics"].as_array().unwrap().iter().find(|m| m["key"] == key).unwrap_or_else(|| panic!("khong co khoa {key}"))
}

fn has_revenue_key(v: &Value) -> bool {
    match v {
        Value::Object(m) => m.iter().any(|(k, x)| {
            let k = k.to_ascii_lowercase();
            ["revenue", "doanh_thu", "mrr", "arpu", "paying", "paid_customers"].iter().any(|w| k.contains(w)) || has_revenue_key(x)
        }),
        Value::Array(a) => a.iter().any(has_revenue_key),
        _ => false,
    }
}

fn row_i(rig: &Rig, day: i64, col: &str) -> Option<i64> {
    rig.svc.with_db(|c| c.query_row(&format!("SELECT {col} FROM metric_daily WHERE day_start = ?1 AND backend = 'simulated'"), [day], |r| r.get(0)).unwrap())
}

// ---------- bang tong hop ngay UTC va bo quet ----------

#[test]
fn bo_quet_chot_tung_dem_ngay_thieu_la_missing_va_khong_phai_0() {
    let rig = rig();
    // d(1) chot dung gio: complete / snapshot, du lieu dung.
    assert_eq!(row_i(&rig, D - DAY, "seconds_eff"), Some(day_total(1)));
    let (st, org): (String, String) = rig.svc.with_db(|c| c.query_row("SELECT data_status, origin FROM metric_daily WHERE day_start = ?1", [D - DAY], |r| Ok((r.get(0)?, r.get(1)?))).unwrap());
    assert_eq!((st.as_str(), org.as_str()), ("complete", "snapshot"));
    // d(8): server chay, khong ai dung -> 0 that (complete), khac voi ngay thieu.
    assert_eq!(row_i(&rig, D - 8 * DAY, "seconds_eff"), Some(0));
    // d(5): bo quet khong chay dem do -> missing, moi cot so la NULL (khong phai 0).
    let (st, org): (String, String) = rig.svc.with_db(|c| c.query_row("SELECT data_status, origin FROM metric_daily WHERE day_start = ?1", [D - 5 * DAY], |r| Ok((r.get(0)?, r.get(1)?))).unwrap());
    assert_eq!((st.as_str(), org.as_str()), ("missing", "none"));
    assert_eq!(row_i(&rig, D - 5 * DAY, "seconds_eff"), None);
    assert_eq!(row_i(&rig, D - 5 * DAY, "leases_started"), None);
    // Hom nay KHONG bao gio duoc chot.
    assert_eq!(q1(&rig, &format!("SELECT COUNT(*) FROM metric_daily WHERE day_start >= {D}")), 0);
}

#[test]
fn ranh_gioi_ngay_utc_23_59_59_thuoc_ngay_truoc_00_00_00_thuoc_ngay_sau() {
    let rig = rig();
    // l2-1b bat dau luc D - 1 giay: thuoc ngay hom qua; t1 bat dau dung luc D: thuoc hom nay.
    assert_eq!(row_i(&rig, D - DAY, "leases_started"), Some(3));
    assert_eq!(row_i(&rig, D - DAY, "leases_qual"), Some(3));
    let v = read(&rig, &rig.o, "/analytics/summary?keys=leases_started");
    assert_eq!(metric(&v, "leases_started")["value"], 3, "hom nay: t1 (00:00:00), t2, t3");
    assert_eq!(v["is_today"], true);
}

#[test]
fn quet_chay_lai_khong_ghi_de_ngay_da_chot_va_chi_phi_luu_bang_chi_phi_tinh_lai() {
    let rig = rig();
    let n0 = q1(&rig, "SELECT COUNT(*) FROM metric_daily");
    assert_eq!(rig.admin.analytics_tick(), 0, "khong con ngay nao de chot");
    // Doi du lieu goc cua mot ngay da chot: tong hop phai giu nguyen.
    rig.svc.with_db(|c| c.execute("UPDATE lease SET provider_seconds = 9999 WHERE id = 'l1-3'", []).unwrap());
    assert_eq!(rig.admin.analytics_tick(), 0);
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM metric_daily"), n0);
    assert_eq!(row_i(&rig, D - 3 * DAY, "seconds_eff"), Some(day_total(3)));
    // Chi phi luu = cost_micro(giay, don gia luu cua dong do).
    let rows: Vec<(i64, i64, i64, i64, i64)> = rig.svc.with_db(|c| {
        let mut st = c.prepare("SELECT seconds_eff, price_low_micro_usd_per_hour, price_high_micro_usd_per_hour, est_cost_low_micro_usd, est_cost_high_micro_usd FROM metric_daily WHERE data_status <> 'missing'").unwrap();
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))).unwrap().map(|x| x.unwrap()).collect()
    });
    assert!(rows.len() >= 8);
    for (s, lo, hi, cl, ch) in rows {
        assert_eq!((cl, ch), (cost_micro(s, lo), cost_micro(s, hi)));
    }
}

#[test]
fn bo_quet_tre_dung_lai_tu_lease_la_partial_rebuilt_va_sweep_goi_bo_quet() {
    let rig = build(app_cfg(), &[9]);
    assert_eq!(q1(&rig, &format!("SELECT COUNT(*) FROM metric_daily WHERE day_start = {}", D - DAY)), 0);
    rig.admin.sweep(); // sweep() goi analytics_tick(); luc nay da qua han ke tu nua dem
    let (st, org): (String, String) = rig.svc.with_db(|c| c.query_row("SELECT data_status, origin FROM metric_daily WHERE day_start = ?1", [D - DAY], |r| Ok((r.get(0)?, r.get(1)?))).unwrap());
    assert_eq!((st.as_str(), org.as_str()), ("partial", "rebuilt"));
    assert_eq!(row_i(&rig, D - DAY, "seconds_eff"), Some(day_total(1)), "so giay van dung lai duoc tu lease");
    assert_eq!(row_i(&rig, D - DAY, "accounts_total"), None, "cot chup tuc thoi khong dung lai duoc -> NULL");
    // Trung binh khong tinh ngay partial: d6, d5 (chay nhung khong ai dung = 0 that), d4, d3, d2 = 5 ngay.
    let v = read(&rig, &rig.o, "/analytics/timeseries?keys=seconds_eff&range=7");
    let s = &v["series"][0];
    assert_eq!(s["summary"]["days_complete"], 5);
    assert_eq!(s["points"][1]["value"], 0);
    assert_eq!(s["points"][5]["data_status"], "partial");
    assert_eq!(s["points"][5]["value"], day_total(1));
}

// ---------- trung binh, chenh lech ----------

#[test]
fn chuoi_thoi_gian_trung_binh_chi_tinh_ngay_tron_ngay_thieu_la_null() {
    let rig = rig();
    let v = read(&rig, &rig.o, "/analytics/timeseries?keys=seconds_eff&range=7");
    let s = &v["series"][0];
    let p = s["points"].as_array().unwrap();
    assert_eq!(p.len(), 7);
    assert_eq!(p[0]["day"], iso(&rig, D - 6 * DAY));
    assert_eq!(p[0]["value"], day_total(6));
    assert_eq!(p[1]["value"], Value::Null, "d(5) bi thieu: null, khong phai 0");
    assert_eq!(p[1]["data_status"], "missing");
    assert_eq!(p[5]["value"], day_total(1));
    assert_eq!(p[6]["partial"], true);
    assert_eq!(p[6]["value"], TODAY_SECS, "hom nay hien so dang chay nhung khong vao trung binh");
    let sum: i64 = [6, 4, 3, 2, 1].iter().map(|k| day_total(*k)).sum();
    assert_eq!(s["summary"]["days_complete"], 5);
    assert_eq!(s["summary"]["avg"], json!(sum as f64 / 5.0));
    // range=30: ngay chay khong co ai dung la 0 that, ngay truoc khi co du lieu la null.
    let v = read(&rig, &rig.o, "/analytics/timeseries?keys=seconds_eff&range=30");
    let p = v["series"][0]["points"].as_array().unwrap();
    let d8 = p.iter().find(|x| x["day"] == iso(&rig, D - 8 * DAY)).unwrap();
    assert_eq!((d8["value"].clone(), d8["data_status"].clone()), (json!(0), json!("complete")));
    assert_eq!(p[0]["value"], Value::Null);
    assert_eq!(p[0]["data_status"], "missing");
}

#[test]
fn trung_binh_ky_truoc_khong_du_ngay_thi_khong_so_sanh() {
    let rig = rig();
    let v = read(&rig, &rig.o, "/analytics/timeseries?keys=seconds_eff&range=7&compare=prev");
    let s = &v["series"][0];
    assert_eq!(s["prev_points"].as_array().unwrap().len(), 7);
    assert_eq!(s["summary"]["reason"], "insufficient_days");
    assert_eq!(s["summary"]["pct"], Value::Null);
    assert_eq!(s["summary"]["delta_avg"], Value::Null);
}

#[test]
fn tom_tat_ngay_qua_khu_n1_n7_cong_thuc_va_tham_chieu_bang_0_la_moi() {
    let rig = rig();
    let d1 = iso(&rig, D - DAY);
    let v = read(&rig, &rig.o, &format!("/analytics/summary?date={d1}&keys=seconds_eff"));
    let m = metric(&v, "seconds_eff");
    assert_eq!(m["value"], day_total(1));
    assert_eq!(m["ref_1d"]["value"], day_total(2));
    assert_eq!(m["delta_1d"], day_total(1) - day_total(2));
    // 640 / 1020 = 62,745...% -> 62,7 (lam tron nua ra xa 0, mot chu so le).
    assert_eq!(m["pct_1d"], json!(62.7));
    assert_eq!(m["pct_state_1d"], "ok");
    // N-7 la d(8): server chay nhung khong ai dung = 0 -> pct la "new", khong chia cho 0.
    assert_eq!(m["ref_7d"]["day"], iso(&rig, D - 8 * DAY));
    assert_eq!(m["ref_7d"]["value"], 0);
    assert_eq!(m["delta_7d"], day_total(1));
    assert_eq!(m["pct_7d"], Value::Null);
    assert_eq!(m["pct_state_7d"], "new");
    assert_eq!(m["estimate"], false);
    // Ngay tham chieu bi thieu (d5 la N-7 cua d(-2); dung d(5) lam ngay chinh: N-1 = d6, N-7 = d12 khong co du lieu).
    let d5 = iso(&rig, D - 5 * DAY);
    let v = read(&rig, &rig.o, &format!("/analytics/summary?date={d5}&keys=seconds_eff"));
    let m = metric(&v, "seconds_eff");
    assert_eq!(m["value"], Value::Null);
    assert_eq!(m["data_status"], "missing");
    assert_eq!(m["delta_1d"], Value::Null);
    assert_eq!(m["pct_state_1d"], "na");
}

#[test]
fn tom_tat_hom_nay_so_cung_khung_gio_hoac_ca_ngay_hom_qua() {
    let rig = rig();
    let v = read(&rig, &rig.o, "/analytics/summary?keys=leases_started,accounts_total");
    assert_eq!(v["compare"], "cutoff");
    assert_eq!(v["cutoff_at"], format!("{}T12:00:00Z", iso(&rig, D)));
    let m = metric(&v, "leases_started");
    assert_eq!(m["value"], 3);
    assert_eq!(m["ref_1d"]["value"], 1, "hom qua den 12:00: chi lease luc 01:00");
    assert_eq!(m["ref_1d"]["ref_kind"], "window");
    assert_eq!(m["delta_1d"], 2);
    assert_ne!(m["partial"], Value::Null);
    let v = read(&rig, &rig.o, "/analytics/summary?keys=leases_started&compare=full");
    assert_eq!(metric(&v, "leases_started")["ref_1d"]["value"], 3, "ca ngay hom qua");
    // Khoa tuc thoi so voi anh chup cuoi ngay hom qua; khong tinh partial.
    let v = read(&rig, &rig.o, "/analytics/summary?keys=accounts_total");
    let m = metric(&v, "accounts_total");
    assert_eq!(m["value"], 2);
    assert_eq!(m["ref_1d"]["ref_kind"], "snapshot_end_of_day");
    assert_eq!(m["ref_1d"]["value"], 2);
    assert_eq!(m["delta_1d"], 0);
    assert_eq!(m["partial"], Value::Null);
}

#[test]
fn tham_so_phan_tich_sai_tra_loi_ro_rang() {
    let rig = rig();
    let code = |path: &str| {
        let r = call(&rig, &rig.o, path);
        (r.status, err_code(&r), json_of(&r))
    };
    let tomorrow = iso(&rig, D + DAY);
    let before = iso(&rig, D - 10 * DAY);
    let (s, c, b) = code(&format!("/analytics/summary?date={tomorrow}"));
    assert_eq!((s, c.as_str(), b["field"].clone()), (400, "analytics_range_invalid", json!("date")));
    assert_eq!(b["max"], iso(&rig, D));
    let (s, c, _) = code(&format!("/analytics/summary?date={before}"));
    assert_eq!((s, c.as_str()), (400, "analytics_range_invalid"));
    let (s, c, b) = code("/analytics/timeseries?keys=dau&range=5");
    assert_eq!((s, c.as_str(), b["field"].clone()), (400, "analytics_range_invalid", json!("range")));
    let (s, c, _) = code("/analytics/timeseries?keys=dau");
    assert_eq!((s, c.as_str()), (400, "analytics_range_invalid"));
    let (s, c, _) = code("/analytics/timeseries?keys=nope&range=7");
    assert_eq!((s, c.as_str()), (400, "invalid_field"));
    let (s, c, _) = code("/analytics/timeseries?keys=dau,wau,mau,accounts_new,leases_qual,seconds_eff&range=7");
    assert_eq!((s, c.as_str()), (400, "invalid_field"));
    let (s, c, _) = code(&format!("/analytics/timeseries?keys=dau&range=7&to={tomorrow}"));
    assert_eq!((s, c.as_str()), (400, "analytics_range_invalid"));
    let (s, c, b) = code("/analytics/revenue?month=2027-01");
    assert_eq!((s, c.as_str(), b["min"].clone(), b["max"].clone()), (400, "analytics_range_invalid", json!("2026-11"), json!("2026-12")));
    let (s, c, _) = code("/analytics/revenue?month=2026-13");
    assert_eq!((s, c.as_str()), (400, "invalid_field"));
}

#[test]
fn khach_hang_cho_dang_ky_la_so_tu_allowlist_cau_hinh_khi_bang_trong() {
    let cfg = Config { allowed_emails: vec!["u1@example.test".into(), "u2@example.test".into(), "cho@example.test".into()], ..app_cfg() };
    let rig = build(cfg, &[5]);
    let v = read(&rig, &rig.o, "/overview");
    assert_eq!(v["customers"]["pending"], 1);
    let v = read(&rig, &rig.o, "/analytics/summary?keys=accounts_pending,accounts_total");
    assert_eq!(metric(&v, "accounts_pending")["value"], 1);
    assert_eq!(metric(&v, "accounts_total")["value"], 3);
}

// ---------- phan quyen Q-AD4 = A ----------

#[test]
fn phan_tich_khong_bao_gio_co_khoa_doanh_thu_va_viewer_khong_thay_doanh_thu() {
    let rig = rig();
    for tok in [&rig.v, &rig.a, &rig.o] {
        for path in ["/analytics/summary", "/analytics/timeseries?keys=dau,seconds_eff,cost_micro_usd&range=7&compare=prev"] {
            let r = call(&rig, tok, path);
            assert_eq!(r.status, 200, "{path}: {}", r.body);
            assert!(!has_revenue_key(&json_of(&r)), "{path} khong duoc co khoa doanh thu");
        }
    }
    for (path, detail) in [
        ("/analytics/revenue", "revenue_hidden"),
        ("/analytics/revenue/by-account", "revenue_detail_owner_only"),
        ("/config/revenue", "revenue_hidden"),
        ("/revenue-entries", "revenue_hidden"),
    ] {
        let r = call(&rig, &rig.v, path);
        assert_eq!((r.status, err_code(&r)), (403, "forbidden_role".to_string()), "{path}");
        assert_eq!(json_of(&r)["detail"], detail, "{path}");
    }
    // Admin: xem tong, KHONG xem theo nguoi.
    for path in ["/analytics/revenue", "/config/revenue", "/revenue-entries"] {
        assert_eq!(call(&rig, &rig.a, path).status, 200, "{path}");
    }
    let r = call(&rig, &rig.a, "/analytics/revenue/by-account");
    assert_eq!((r.status, json_of(&r)["detail"].clone()), (403, json!("revenue_detail_owner_only")));
    assert_eq!(call(&rig, &rig.o, "/analytics/revenue/by-account").status, 200);
}

#[test]
fn ghi_doanh_thu_chi_owner_viewer_va_admin_bi_403_khong_doi_gi() {
    let rig = rig();
    let before = (q1(&rig, "SELECT COUNT(*) FROM revenue_entry"), q1(&rig, "SELECT version FROM revenue_config WHERE id = 1"));
    let put = json!({"plan_price_micro_usd_per_month": 1000, "expected_version": before.1, "reason": "thu nghiem"});
    let post = json!({"client_request_id": "req-x-0001", "kind": "receipt", "amount_micro_usd": 1000, "recorded_for": iso(&rig, D), "reason": "thu nghiem"});
    for tok in [&rig.v, &rig.a] {
        let r = send(&rig, tok, "PUT", "/config/revenue", put.clone());
        assert_eq!((r.status, json_of(&r)["detail"].clone()), (403, json!("revenue_write_owner_only")));
        assert_eq!(send(&rig, tok, "POST", "/revenue-entries", post.clone()).status, 403);
        assert_eq!(send(&rig, tok, "POST", "/revenue-entries/rev_x/void", json!({"reason": "thu nghiem"})).status, 403);
    }
    assert_eq!((q1(&rig, "SELECT COUNT(*) FROM revenue_entry"), q1(&rig, "SELECT version FROM revenue_config WHERE id = 1")), before);
    assert!(audit_n(&rig, "revenue.scenario_update", "denied") >= 2);
    assert!(audit_total(&rig) > 0);
}

// ---------- gia kich ban co phien ban ----------

#[test]
fn gia_kich_ban_409_khi_phien_ban_cu_noop_khong_tang_phien_ban_va_kiem_tra_dau_vao() {
    let rig = rig();
    let cfg = read(&rig, &rig.a, "/config/revenue");
    assert_eq!(cfg["plan_price_micro_usd_per_month"], Value::Null);
    assert_eq!(cfg["currency"], "USD");
    let v0 = cfg["version"].as_i64().unwrap();
    let put = |price: Value, ver: i64, reason: &str| {
        let mut b = json!({"plan_price_micro_usd_per_month": price, "expected_version": ver});
        if !reason.is_empty() {
            b["reason"] = json!(reason);
        }
        send(&rig, &rig.o, "PUT", "/config/revenue", b)
    };
    let r = put(json!(9_990_000), v0, "dat gia kich ban");
    assert_eq!(r.status, 200, "{}", r.body);
    let b = json_of(&r);
    assert_eq!((b["result"].clone(), b["version"].clone(), b["updated_by"].clone()), (json!("ok"), json!(v0 + 1), json!(OWNER)));
    // Phien ban cu -> 409 kem gia tri hien hanh; khong doi gi.
    let r = put(json!(5_000_000), v0, "ban cu cua nguoi khac");
    assert_eq!((r.status, err_code(&r)), (409, "version_conflict".to_string()));
    let b = json_of(&r);
    assert_eq!((b["current"]["version"].clone(), b["current"]["plan_price_micro_usd_per_month"].clone()), (json!(v0 + 1), json!(9_990_000)));
    assert_eq!(q1(&rig, "SELECT plan_price_micro_usd_per_month FROM revenue_config WHERE id = 1"), 9_990_000);
    assert_eq!(audit_n(&rig, "revenue.scenario_update", "error"), 1);
    // Cung gia tri: noop, khong tang phien ban, van co dong nhat ky noop.
    let r = put(json!(9_990_000), v0 + 1, "khong doi gi ca");
    assert_eq!(r.status, 200);
    assert_eq!((json_of(&r)["result"].clone(), json_of(&r)["version"].clone()), (json!("noop"), json!(v0 + 1)));
    assert_eq!(q1(&rig, "SELECT version FROM revenue_config WHERE id = 1"), v0 + 1);
    assert_eq!(audit_n(&rig, "revenue.scenario_update", "noop"), 1);
    // Dau vao sai: 400, khong doi gi.
    for bad in [json!(0), json!(-5), json!(10_000_000_001i64), json!(1.5), json!("9")] {
        let r = put(bad.clone(), v0 + 1, "gia sai");
        assert_eq!((r.status, err_code(&r)), (400, "invalid_field".to_string()), "{bad}");
    }
    let r = put(json!(9_990_000), v0 + 1, "");
    assert_eq!((r.status, err_code(&r)), (400, "reason_required".to_string()));
    let r = send(&rig, &rig.o, "PUT", "/config/revenue", json!({"plan_price_micro_usd_per_month": 1, "reason": "thieu phien ban"}));
    assert_eq!((r.status, err_code(&r)), (400, "invalid_field".to_string()));
    assert_eq!(q1(&rig, "SELECT version FROM revenue_config WHERE id = 1"), v0 + 1);
    // null = bo cau hinh, tang phien ban.
    let r = put(Value::Null, v0 + 1, "bo gia kich ban");
    assert_eq!((r.status, json_of(&r)["version"].clone()), (200, json!(v0 + 2)));
    assert_eq!(read(&rig, &rig.o, "/config/revenue")["plan_price_micro_usd_per_month"], Value::Null);
    // Nhat ky luu gia truoc/sau.
    let after: String = rig.svc.with_db(|c| c.query_row("SELECT after_json FROM admin_audit_log WHERE action = 'revenue.scenario_update' AND result = 'ok' ORDER BY id LIMIT 1", [], |r| r.get(0)).unwrap());
    assert!(after.contains("9990000"), "{after}");
}

// ---------- so cai thu cong chi them ----------

fn entry_body(rig: &Rig, cid: &str, kind: &str, amount: i64, aref: Option<&str>) -> Value {
    let mut b = json!({"client_request_id": cid, "kind": kind, "amount_micro_usd": amount, "recorded_for": iso(rig, D - 2 * DAY), "note": "chuyen khoan", "reason": "khach tra thang 12"});
    if let Some(a) = aref {
        b["account_ref"] = json!(a);
    }
    b
}

#[test]
fn so_cai_them_hoan_tien_trung_yeu_cau_la_noop_va_kiem_tra_dau_vao() {
    let rig = rig();
    let r = send(&rig, &rig.o, "POST", "/revenue-entries", entry_body(&rig, "req-0001", "receipt", 5_000_000, Some(&rig.r1)));
    assert_eq!(r.status, 201, "{}", r.body);
    let b = json_of(&r);
    let id = b["entry"]["entry_id"].as_str().unwrap().to_string();
    assert_eq!((b["result"].clone(), b["entry"]["amount_micro_usd"].clone(), b["entry"]["kind"].clone()), (json!("ok"), json!(5_000_000), json!("receipt")));
    assert_eq!((b["entry"]["actor_email"].clone(), b["entry"]["account_state"].clone()), (json!(OWNER), json!("active")));
    // Cung client_request_id: tra dong cu, khong them dong.
    let r = send(&rig, &rig.o, "POST", "/revenue-entries", entry_body(&rig, "req-0001", "receipt", 5_000_000, Some(&rig.r1)));
    assert_eq!(r.status, 200);
    assert_eq!((json_of(&r)["result"].clone(), json_of(&r)["entry"]["entry_id"].clone()), (json!("noop"), json!(id)));
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM revenue_entry"), 1);
    assert_eq!(audit_n(&rig, "revenue.entry_add", "noop"), 1);
    // Hoan tien mang dau am.
    let r = send(&rig, &rig.o, "POST", "/revenue-entries", entry_body(&rig, "req-0002", "refund", 1_000_000, None));
    assert_eq!((r.status, json_of(&r)["entry"]["amount_micro_usd"].clone()), (201, json!(-1_000_000)));
    // Dau vao sai.
    let bad = |mut b: Value, k: &str, v: Value| {
        b[k] = v;
        send(&rig, &rig.o, "POST", "/revenue-entries", b)
    };
    let base = || entry_body(&rig, "req-0003", "receipt", 100, None);
    for (k, v) in [
        ("amount_micro_usd", json!(0)),
        ("amount_micro_usd", json!(-5)),
        ("amount_micro_usd", json!(10_000_000_001i64)),
        ("kind", json!("void")),
        ("recorded_for", json!(iso(&rig, D + DAY))),
        ("recorded_for", json!(iso(&rig, D - 367 * DAY))),
        ("recorded_for", json!("2026-02-31")),
        ("note", json!("x".repeat(201))),
        ("client_request_id", Value::Null),
    ] {
        let r = bad(base(), k, v.clone());
        assert_eq!((r.status, err_code(&r)), (400, "invalid_field".to_string()), "{k}={v}");
    }
    let r = bad(base(), "reason", json!("ngan"));
    assert_eq!((r.status, err_code(&r)), (400, "reason_required".to_string()));
    let r = bad(base(), "account_ref", json!("khong-co-that"));
    assert_eq!((r.status, err_code(&r), json_of(&r)["field"].clone()), (404, "not_found".to_string(), json!("account_ref")));
    // Tai khoan da xoa (bia mo): 409.
    delete_u2(&rig);
    let r = bad(base(), "account_ref", json!(rig.r2.clone()));
    assert_eq!((r.status, err_code(&r)), (409, "account_deleted".to_string()));
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM revenue_entry"), 2);
    // Nhat ky: dich la dong vua them, actor la owner, khong luu `note`.
    let (target, actor, after): (String, String, String) = rig.svc.with_db(|c| {
        c.query_row("SELECT target_id, actor_email, after_json FROM admin_audit_log WHERE action = 'revenue.entry_add' AND result = 'ok' ORDER BY id LIMIT 1", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap()
    });
    assert_eq!((target, actor.as_str()), (id, OWNER));
    assert!(!after.contains("\"note\"") && !after.contains("chuyen khoan"), "{after}");
}

#[test]
fn dao_dong_chi_mot_lan_khong_dao_dong_dao_khong_sua_khong_xoa() {
    let rig = rig();
    let add = send(&rig, &rig.o, "POST", "/revenue-entries", entry_body(&rig, "req-0101", "receipt", 5_000_000, Some(&rig.r1)));
    let id = json_of(&add)["entry"]["entry_id"].as_str().unwrap().to_string();
    let refund = send(&rig, &rig.o, "POST", "/revenue-entries", entry_body(&rig, "req-0102", "refund", 1_000_000, None));
    assert_eq!(refund.status, 201);
    let r = send(&rig, &rig.o, "POST", &format!("/revenue-entries/{id}/void"), json!({"reason": "nhap nham so tien"}));
    assert_eq!(r.status, 201, "{}", r.body);
    let b = json_of(&r);
    let vid = b["void_entry"]["entry_id"].as_str().unwrap().to_string();
    assert_eq!((b["void_entry"]["kind"].clone(), b["void_entry"]["amount_micro_usd"].clone(), b["original_entry_id"].clone()), (json!("void"), json!(-5_000_000), json!(id)));
    assert_eq!((b["void_entry"]["recorded_for"].clone(), b["void_entry"]["voids_entry_id"].clone()), (json!(iso(&rig, D - 2 * DAY)), json!(id)));
    assert_eq!(b["void_entry"]["account_ref"], json!(rig.r1));
    // Dao lan hai / dao dong dao / dong khong ton tai.
    let r = send(&rig, &rig.o, "POST", &format!("/revenue-entries/{id}/void"), json!({"reason": "dao lan nua"}));
    assert_eq!((r.status, err_code(&r), json_of(&r)["voided_by_entry_id"].clone()), (409, "entry_already_voided".to_string(), json!(vid)));
    let r = send(&rig, &rig.o, "POST", &format!("/revenue-entries/{vid}/void"), json!({"reason": "dao dong dao"}));
    assert_eq!((r.status, err_code(&r)), (409, "entry_is_void".to_string()));
    let r = send(&rig, &rig.o, "POST", "/revenue-entries/rev_khong_co/void", json!({"reason": "khong co dong nay"}));
    assert_eq!((r.status, err_code(&r)), (404, "not_found".to_string()));
    let r = send(&rig, &rig.o, "POST", &format!("/revenue-entries/{}/void", json_of(&refund)["entry"]["entry_id"].as_str().unwrap()), json!({"reason": "x"}));
    assert_eq!((r.status, err_code(&r)), (400, "reason_required".to_string()));
    assert_eq!(q1(&rig, "SELECT COUNT(*) FROM revenue_entry"), 3);
    // CSDL tu choi sua/xoa so cai.
    rig.svc.with_db(|c| {
        assert!(c.execute("UPDATE revenue_entry SET note = 'sua' WHERE id = ?1", [&id]).is_err());
        assert!(c.execute("DELETE FROM revenue_entry WHERE id = ?1", [&id]).is_err());
    });
    // Nhat ky dao: dich la dong goc, chi tiet co dong dao.
    let (target, detail): (String, String) = rig.svc.with_db(|c| c.query_row("SELECT target_id, detail_json FROM admin_audit_log WHERE action = 'revenue.entry_void' AND result = 'ok'", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap());
    assert_eq!(target, id);
    assert!(detail.contains(&vid), "{detail}");
    // R106: tong rong gom ca dong dao (5.000.000 - 5.000.000 - 1.000.000); chu thay du, admin bi che.
    let v = read(&rig, &rig.o, "/revenue-entries");
    assert_eq!(v["total"], 3);
    assert_eq!(v["totals"], json!({"receipts_micro_usd": 5_000_000, "refunds_micro_usd": -6_000_000, "net_micro_usd": -1_000_000}));
    let orig = v["items"].as_array().unwrap().iter().find(|e| e["entry_id"] == id).unwrap();
    assert_eq!((orig["voided_by_entry_id"].clone(), orig["note"].clone()), (json!(vid), json!("chuyen khoan")));
    let v = read(&rig, &rig.o, "/revenue-entries?include_voided=false");
    assert_eq!(v["total"], 1, "chi con dong hoan tien");
    let v = read(&rig, &rig.a, "/revenue-entries");
    assert_eq!(v["redacted"], true);
    for e in v["items"].as_array().unwrap() {
        assert_eq!((e["account_ref"].clone(), e["note"].clone()), (Value::Null, Value::Null));
        assert!(e["reason"].is_string() && e["actor_email"].is_string());
    }
    assert_eq!(v["totals"]["net_micro_usd"], -1_000_000, "admin van thay tong");
}

// ---------- doanh thu uoc tinh ----------

#[test]
fn doanh_thu_thang_chi_la_uoc_tinh_co_nhan_khong_co_doanh_thu_thuc_va_chi_phi_khop_bang_tong_hop() {
    let rig = rig();
    let v0 = read(&rig, &rig.o, "/config/revenue")["version"].as_i64().unwrap();
    let r = send(&rig, &rig.o, "PUT", "/config/revenue", json!({"plan_price_micro_usd_per_month": 9_990_000, "expected_version": v0, "reason": "gia du kien"}));
    assert_eq!(r.status, 200);
    let r = send(&rig, &rig.o, "POST", "/revenue-entries", entry_body(&rig, "req-0201", "receipt", 5_000_000, None));
    assert_eq!(r.status, 201);
    let v = read(&rig, &rig.a, "/analytics/revenue");
    assert_eq!(v["month"], "2026-12");
    assert_eq!(v["simulated"], true);
    assert_eq!(v["labels"][0], "ƯỚC TÍNH / MÔ PHỎNG");
    assert_eq!(v["partial"], json!({"is_partial": true, "days_elapsed": 7, "days_in_month": 31}));
    assert_eq!(v["tiers"]["real"], json!({"available": false, "reason": "no_payment_source"}));
    assert!(!v.to_string().contains("real_revenue") && !v.to_string().contains("doanh_thu_that"));
    let sc = &v["tiers"]["scenario"];
    assert_eq!((sc["configured"].clone(), sc["plan_accounts"].clone(), sc["revenue_micro_usd"].clone(), sc["pack"].clone()), (json!(true), json!(1), json!(9_990_000), json!("not_counted")));
    assert_eq!(sc["label"], "ƯỚC TÍNH / MÔ PHỎNG");
    let man = &v["tiers"]["manual"];
    assert_eq!((man["receipts_micro_usd"].clone(), man["net_micro_usd"].clone(), man["entries"].clone()), (json!(5_000_000), json!(5_000_000), json!(1)));
    // Chi phi thang = cac ngay da chot trong thang + hom nay tinh tu lease.
    let stored_hi: i64 = q1(&rig, &format!("SELECT SUM(est_cost_high_micro_usd) FROM metric_daily WHERE data_status <> 'missing' AND day_start >= {} AND day_start < {D}", D - 6 * DAY));
    let stored_lo: i64 = q1(&rig, &format!("SELECT SUM(est_cost_low_micro_usd) FROM metric_daily WHERE data_status <> 'missing' AND day_start >= {} AND day_start < {D}", D - 6 * DAY));
    let (lo, hi) = (stored_lo + cost_micro(TODAY_SECS, PRICE_LOW), stored_hi + cost_micro(TODAY_SECS, PRICE_HIGH));
    assert_eq!(v["cost"]["estimate"], true);
    assert_eq!(v["cost"]["total"], json!({"low_micro_usd": lo, "high_micro_usd": hi}));
    let m = &v["margin"]["scenario"];
    assert_eq!((m["state"].clone(), m["low_micro_usd"].clone(), m["high_micro_usd"].clone()), (json!("ok"), json!(9_990_000 - hi), json!(9_990_000 - lo)));
    assert_eq!(v["margin"]["manual"]["low_micro_usd"], 5_000_000 - hi);
    assert!(v["preconditions"].as_array().unwrap().iter().any(|p| p == "simulated_data"));
    assert_ne!(v["vs_prev_month"], Value::Null);
    // Cung nhom: thang truoc co 28/11..30/11.
    let prev = read(&rig, &rig.o, "/analytics/revenue?month=2026-11");
    assert_eq!(prev["partial"]["is_partial"], false);
    assert_eq!(prev["tiers"]["manual"]["entries"], 0);
}

#[test]
fn doanh_thu_chua_cau_hinh_gia_thi_kich_ban_khong_co_so_va_bien_loi_nhuan_khong_kha_dung() {
    let rig = rig();
    let v = read(&rig, &rig.o, "/analytics/revenue");
    assert_eq!(v["tiers"]["scenario"]["available"], false);
    assert_eq!(v["tiers"]["scenario"]["revenue_micro_usd"], Value::Null);
    assert_eq!(v["margin"]["scenario"]["state"], "unavailable");
    assert_eq!(v["margin"]["scenario"]["low_micro_usd"], Value::Null);
    assert!(v["preconditions"].as_array().unwrap().iter().any(|p| p == "scenario_price_not_set"));
}

#[test]
fn doanh_thu_theo_nguoi_chi_owner_tong_cac_dong_cong_khong_phan_bo_bang_tong_thang() {
    let rig = rig();
    let v0 = read(&rig, &rig.o, "/config/revenue")["version"].as_i64().unwrap();
    send(&rig, &rig.o, "PUT", "/config/revenue", json!({"plan_price_micro_usd_per_month": 9_990_000, "expected_version": v0, "reason": "gia du kien"}));
    let total = read(&rig, &rig.o, "/analytics/revenue");
    let (tl, th) = (total["cost"]["total"]["low_micro_usd"].as_i64().unwrap(), total["cost"]["total"]["high_micro_usd"].as_i64().unwrap());
    let r = call(&rig, &rig.o, "/analytics/revenue/by-account");
    assert!(!r.body.contains("@example.test"), "khong lo email");
    let v = json_of(&r);
    let items = v["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["account_ref"], rig.r1, "sap xep theo chi phi cao");
    assert_eq!(items[0]["account_ref_short"].as_str().unwrap().len(), 8);
    // u1: 6 ngay trong thang (tru d5 bi thieu) + hom nay; u2: 4 ngay x 300 + 1000.
    let u1: i64 = [6, 4, 3, 2, 1].iter().map(|k| u1_secs(*k)).sum::<i64>() + 1600;
    assert_eq!(items[0]["seconds_eff"], u1);
    assert_eq!(items[1]["seconds_eff"], 300 * 4 + 1000);
    assert_eq!(items[0]["scenario_revenue_micro_usd"], 9_990_000, "u1 la tai khoan goi");
    assert_eq!(items[1]["scenario_revenue_micro_usd"], 0, "u2 dung thu");
    let sum = |k: &str, items: &Vec<Value>| items.iter().map(|i| i["cost"][k].as_i64().unwrap()).sum::<i64>();
    let un = &v["unattributed"];
    assert_eq!(un["seconds_eff"], 500, "lease khong gan tai khoan");
    assert_eq!(sum("low_micro_usd", items) + un["cost"]["low_micro_usd"].as_i64().unwrap(), tl);
    assert_eq!(sum("high_micro_usd", items) + un["cost"]["high_micro_usd"].as_i64().unwrap(), th);
    // Xoa tai khoan u2: khong con la dong; phan cua u2 chuyen sang "khong gan"; tong khong doi.
    delete_u2(&rig);
    let v = read(&rig, &rig.o, "/analytics/revenue/by-account");
    let items = v["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert!(items.iter().all(|i| i["account_ref"] != rig.r2));
    let un = &v["unattributed"];
    assert_eq!(un["seconds_eff"], 500 + 300 * 4 + 1000);
    assert_eq!(sum("high_micro_usd", items) + un["cost"]["high_micro_usd"].as_i64().unwrap(), th);
    // Sap xep va phan trang kiem tra duoc.
    let v = read(&rig, &rig.o, "/analytics/revenue/by-account?sort=seconds&page_size=1&page=1");
    assert_eq!((v["page_size"].clone(), v["items"].as_array().unwrap().len()), (json!(1), 1));
    assert_eq!(call(&rig, &rig.o, "/analytics/revenue/by-account?sort=nope").status, 400);
}

// ---------- R3-09 / AC-AD20.5: M-08b (da xoa) chua co nguon (cot NULL) -> null ("khong co nguon"), khong phai 0; co nguon thi la so that ----------

#[test]
fn r3_09_ad20_5_cot_da_xoa_khong_co_nguon_la_null_khong_phai_0_va_co_nguon_la_so_that() {
    let rig = rig();
    let (d1, d2) = (iso(&rig, D - DAY), iso(&rig, D - 2 * DAY));
    rig.svc.with_db(|c| {
        c.execute("UPDATE metric_daily SET accounts_deleted = NULL WHERE day_start = ?1", [D - DAY]).unwrap();
        c.execute("UPDATE metric_daily SET accounts_deleted = 3 WHERE day_start = ?1", [D - 2 * DAY]).unwrap();
    });
    // Ngay chua co nguon: null, khong dien 0, khong co delta.
    let m1 = read(&rig, &rig.o, &format!("/analytics/summary?date={d1}&keys=accounts_deleted"));
    let m = metric(&m1, "accounts_deleted");
    assert_eq!(m["value"], Value::Null, "{m}");
    assert_ne!(m["value"], json!(0));
    assert_eq!(m["delta_1d"], Value::Null, "tham chieu N-1 co so, hom nay khong co nguon -> khong tinh delta: {m}");
    assert_eq!(m["trend_1d"], Value::Null);
    // Ngay co nguon: so that (3), ke ca khi tham chieu cua no la null.
    let m2 = read(&rig, &rig.o, &format!("/analytics/summary?date={d2}&keys=accounts_deleted"));
    assert_eq!(metric(&m2, "accounts_deleted")["value"], 3);
    // Hom nay: lay tu bang tombstone that, luon la so.
    let today = read(&rig, &rig.o, "/analytics/summary?keys=accounts_deleted");
    assert!(metric(&today, "accounts_deleted")["value"].is_i64(), "{}", metric(&today, "accounts_deleted"));
}
