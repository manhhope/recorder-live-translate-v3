//! Dashboard quan tri M2: API CHI-DOC (25 route), ma tran quyen 3 vai tren bang route that, doanh thu bi go o may chu,
//! phan trang, tim kiem an toan, gop nhat ky xem chi tiet, cong thuc chi phi, tong ba cach nhom R22, quet ro ri khoa,
//! 1.000 tai khoan, va tach cong. Khong mang that, khong Google that, khong bi mat that.

#[path = "common/mock_google.rs"]
mod mock_google;
#[path = "common/mock_admin_google.rs"]
mod mock_admin_google;

use mock_admin_google::{start, AdminGoogle, ADMIN_CLIENT_ID, ADMIN_CODE, ADMIN_SECRET};
use rlt_account_server::admin::perms::{admin_routes, Kind, PermSpec, Role};
use rlt_account_server::admin::server::{AdminRequest, AdminResponse};
use rlt_account_server::admin::{AdminConfig, AdminService, API_PREFIX};
use rlt_account_server::config::Secret;
use rlt_account_server::{Clock, Config, Service};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;

const ORIGIN: &str = "https://dash.example.test:8444";
const OWNER: &str = "chu@example.test";
const ADMIN: &str = "ad@example.test";
const VIEWER: &str = "xem@example.test";
/// 2026-12-07 12:00:00 UTC, co dinh de moi cua so ngay/thang khong troi theo gio chay test.
const NOON: i64 = 20794 * 86400 + 43200;
const D: i64 = 20794 * 86400;

struct Rig {
    admin: Arc<AdminService>,
    svc: Arc<Service>,
    clock: Clock,
    g: AdminGoogle,
}

fn write_list(path: &PathBuf, body: &str) {
    std::fs::write(path, body).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
}

fn rig() -> Rig {
    let clock = Clock::frozen(NOON);
    let g = start();
    let svc = Arc::new(Service::in_memory(Config::default(), clock.clone()).with_jwks(mock_google::jwks()));
    let dir = std::env::temp_dir().join(format!("rlt-admin-read-{}-{}", std::process::id(), rlt_account_server::util::random_hex::<4>()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("admins.json");
    write_list(
        &file,
        &format!(r#"{{"admins":[{{"email":"{OWNER}","role":"owner"}},{{"email":"{ADMIN}","role":"admin"}},{{"email":"{VIEWER}","role":"viewer"}}]}}"#),
    );
    let cfg = AdminConfig {
        origin: ORIGIN.into(),
        client_id: ADMIN_CLIENT_ID.into(),
        client_secret: Secret::new(ADMIN_SECRET),
        admins_file: Some(file),
        token_url: g.url.clone(),
        ..AdminConfig::default()
    };
    let admin = AdminService::new(svc.clone(), cfg).unwrap();
    Rig { admin, svc, clock, g }
}

fn header_all<'a>(r: &'a AdminResponse, name: &str) -> Vec<&'a str> {
    r.headers.iter().filter(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str()).collect()
}

fn cookie_value(r: &AdminResponse, name: &str) -> Option<String> {
    header_all(r, "Set-Cookie").into_iter().find_map(|c| c.strip_prefix(&format!("{name}="))).map(|rest| rest.split(';').next().unwrap_or("").to_string())
}

fn json_of(r: &AdminResponse) -> Value {
    serde_json::from_str(&r.body).unwrap_or(Value::Null)
}

fn get(path: &str) -> AdminRequest {
    AdminRequest::new("GET", &format!("{API_PREFIX}{path}"))
}

fn login(rig: &Rig, email: &str) -> String {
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
    }
    let mut cb = get(&format!("/auth/google/callback?code={ADMIN_CODE}&state={state}"));
    cb.cookies.push(("rlt_admin_st".into(), state));
    let r = rig.admin.handle(cb);
    assert_eq!(r.status, 302, "{}", r.body);
    cookie_value(&r, "rlt_admin").expect("cookie phien")
}

fn call(rig: &Rig, token: &str, path: &str) -> AdminResponse {
    let mut r = get(path);
    r.cookies.push(("rlt_admin".into(), token.to_string()));
    rig.admin.handle(r)
}

fn ok(rig: &Rig, token: &str, path: &str) -> Value {
    let r = call(rig, token, path);
    assert_eq!(r.status, 200, "{path}: {}", r.body);
    json_of(&r)
}

// ---------- du lieu mau ----------

fn seed(rig: &Rig) {
    rig.svc.with_db(|c| {
        let acc = |id: &str, sub: &str, email: &str, plan: &str, status: &str, created: i64| {
            c.execute(
                "INSERT INTO account (id, google_sub, email, opaque_ref, plan, status, terms_version, terms_accepted_at, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'v1', ?7, ?7)",
                rusqlite::params![id, sub, email, format!("ref_{id}"), plan, status, created],
            )
            .unwrap();
        };
        acc("a1", "sub-a1-bi-mat", "an@example.test", "plan", "active", D - 40 * 86400);
        acc("a2", "sub-a2-bi-mat", "binh@example.test", "trial", "active", D + 100);
        acc("a3", "sub-a3-bi-mat", "chi@example.test", "trial", "locked", D - 10 * 86400);
        acc("a4", "sub-a4-bi-mat", "dung@example.test", "plan", "active", D - 5 * 86400);
        acc("a5", "sub-a5-bi-mat", "e@example.test", "pack", "active", D - 3 * 86400);
        acc("a6", "sub-a6-bi-mat", "g@example.test", "none", "active", D - 2 * 86400);
        c.execute("INSERT INTO account_tombstone (opaque_ref, created_at, deleted_at, plan_at_delete) VALUES ('ref_gone', ?1, ?2, 'trial')", rusqlite::params![D - 20 * 86400, D - 86400]).unwrap();
        c.execute("INSERT INTO device (id, account_id, device_id, name, last_seen_at) VALUES ('drow1', 'a1', 'client-dev1', 'May cua An', ?1)", [NOON - 60]).unwrap();
        c.execute(
            "INSERT INTO session (id, account_id, device_row_id, token_hash, created_at, expires_at, absolute_expires_at) VALUES ('s1', 'a1', 'drow1', 'tokenhash-bi-mat', ?1, ?2, ?3)",
            rusqlite::params![NOON - 3600, NOON + 86400, NOON + 80 * 86400],
        )
        .unwrap();
        // (id, account, device_id, reserved, provider, reported, state, started, last_hb, ended)
        #[allow(clippy::type_complexity)]
        let leases: [(&str, Option<&str>, Option<&str>, i64, i64, i64, &str, i64, Option<i64>, Option<i64>); 9] = [
            ("L1", Some("a1"), Some("client-dev1"), 1800, 600, 0, "ended", D + 3600, None, Some(D + 4300)),
            ("L2", Some("a1"), Some("client-dev1"), 1800, 0, 300, "ended", D + 5000, None, Some(D + 5400)),
            ("L3", Some("a2"), None, 1800, 0, 0, "ended", D + 7200, None, Some(D + 7320)),
            ("L4", Some("a2"), None, 3600, 1000, 0, "ended", D - 86400 + 100, None, Some(D - 86400 + 1200)),
            ("L5", Some("a4"), None, 1800, 0, 0, "active", NOON - 300, Some(NOON - 30), None),
            ("L6", Some("a5"), None, 3600, 3000, 0, "ended", D - 2 * 86400 + 50, None, Some(D - 2 * 86400 + 3100)),
            ("L7", None, None, 1800, 400, 0, "ended", D + 9000, None, Some(D + 9500)),
            ("L8", Some("a1"), Some("client-dev1"), 7200, 5000, 0, "ended", D - 17 * 86400, None, Some(D - 17 * 86400 + 5100)),
            ("L9", Some("a6"), None, 1800, 0, 0, "active", NOON - 10, None, None),
        ];
        for (id, acct, dev, reserved, provider, reported, state, started, hb, ended) in leases {
            c.execute(
                "INSERT INTO lease (id, account_id, device_id, reserved_seconds, charged_seconds, provider_seconds, provisional_seconds, reported_seconds, reconnect_count, state, backend, key_prefix, started_at, last_heartbeat_at, ended_at)
                 VALUES (?1, ?2, ?3, ?4, 0, ?5, 0, ?6, 0, ?7, 'simulated', 'k', ?8, ?9, ?10)",
                rusqlite::params![id, acct, dev, reserved, provider, reported, state, started, hb, ended],
            )
            .unwrap();
        }
        c.execute("INSERT INTO lease_request (account_id, request_id, kind, lease_id, created_at) VALUES ('a4', 'rq1', 'renew', 'L5', ?1)", [NOON - 100]).ok();
        let owner: String = c.query_row("SELECT id FROM admin_user WHERE email = ?1", [OWNER], |r| r.get(0)).unwrap_or_else(|_| {
            c.execute("INSERT INTO admin_user (id, email, role, active, created_at, synced_at) VALUES ('au1', ?1, 'owner', 1, 1, 1)", [OWNER]).unwrap();
            "au1".into()
        });
        c.execute("INSERT INTO usage_adjustment (id, lease_id, delta_seconds, source, created_at, account_id) VALUES ('adj1', 'L1', 120, 'manual', ?1, 'a1')", [NOON - 500]).unwrap();
        c.execute("INSERT INTO quota_adjustment_note (adjustment_id, actor_id, reason) VALUES ('adj1', ?1, 'cong bu do loi mang')", [&owner]).unwrap();
        c.execute(
            "INSERT INTO quota_override (account_id, cap_day_seconds, cap_month_seconds, trial_seconds, expires_at, set_by, set_by_role, reason, created_at, updated_at) VALUES ('a2', 7200, 36000, NULL, ?1, ?2, 'owner', 'cho dung thu them', 1, 2)",
            rusqlite::params![NOON + 86400, owner],
        )
        .unwrap();
        c.execute("INSERT INTO app_allowlist (email, added_by, added_at) VALUES ('an@example.test', ?1, 1), ('zz@example.test', NULL, 2)", [&owner]).unwrap();
        c.execute("INSERT INTO alert_event (id, rule_code, subject_key, level, state, opened_at, context_json) VALUES ('ev1', 'R-01', 'ref_a1', 'T', 'open', ?1, '{\"ratio\":0.83}')", [NOON - 900]).unwrap();
        c.execute("INSERT INTO alert_event (id, rule_code, subject_key, level, state, opened_at, context_json) VALUES ('ev2', 'R-04', 'ref_a4', 'K', 'open', ?1, NULL)", [NOON - 100]).unwrap();
        c.execute("INSERT INTO alert_event (id, rule_code, subject_key, level, state, opened_at, resolved_at) VALUES ('ev3', 'R-02', 'ref_a1', 'T', 'resolved', ?1, ?2)", rusqlite::params![NOON - 7200, NOON - 3600]).unwrap();
        c.execute("INSERT INTO alert_recipient (id, display_name, channel, address, min_level, active, created_at, updated_at) VALUES ('rc1', 'Chu', 'email', 'chu@example.test', 'T', 1, 1, 1)", []).unwrap();
        c.execute("INSERT INTO app_version_policy (platform, latest_version, recommended_min_version, required_min_version, latest_key, recommended_min_key, required_min_key, updated_at) VALUES ('windows', '3.1.0', '3.0.0', '2.9.0', 30100, 30000, 20900, 1)", []).unwrap();
        c.execute("INSERT INTO device_app_version (device_row_id, platform, app_version, version_key, last_seen_at) VALUES ('drow1', 'windows', '3.0.5', 30005, ?1)", [NOON - 60]).unwrap();
        c.execute("INSERT INTO feature_flag (feature_key, enabled, reason, updated_at) VALUES ('drive_sync', 0, 'tam tat', 5)", []).unwrap();
        for (scope, code, n) in [("dashboard", "invalid_token", 3), ("app", "email_not_allowed", 2), ("dashboard", "nonce_invalid", 1)] {
            c.execute(
                "INSERT INTO admin_login_failure (scope, code, email, email_key, source, minute_bucket, count, first_at, last_at) VALUES (?1, ?2, 'x@example.test', 'x@example.test', 'unknown', ?3, ?4, ?5, ?5)",
                rusqlite::params![scope, code, (NOON - 600) / 60 * 60, n, NOON - 600],
            )
            .unwrap();
        }
        c.execute("INSERT INTO secret_rotation_note (id, secret_name, rotated_on, noted_by, noted_at) VALUES ('sr1', 'pepper', ?1, ?2, ?1)", rusqlite::params![NOON - 10 * 86400, owner]).unwrap();
        c.execute(
            "INSERT INTO admin_audit_log (ts, actor_email, actor_role, action, target_type, target_id, reason, result, request_id) VALUES (?1, ?2, 'owner', 'account.view_detail', 'account', 'ref_a1', NULL, 'ok', 'req_seed1')",
            rusqlite::params![NOON - 4000, OWNER],
        )
        .unwrap();
    });
}

fn seeded() -> (Rig, String, String, String) {
    let rig = rig();
    let (o, a, v) = (login(&rig, OWNER), login(&rig, ADMIN), login(&rig, VIEWER));
    seed(&rig);
    (rig, o, a, v)
}

fn rank(r: Role) -> u8 {
    match r {
        Role::Viewer => 0,
        Role::Admin => 1,
        Role::Owner => 2,
    }
}

fn read_routes() -> Vec<(&'static str, String, Role)> {
    admin_routes()
        .into_iter()
        // R86b (ket qua gui thu) can mot ma hang doi co that: duoc kiem trong admin_alerts.rs.
        .filter(|r| r.kind == Kind::Read && r.method == "GET" && matches!(r.perm, PermSpec::Perm(_)) && r.code != "R86b" && !M5_ROUTES.contains(&r.code))
        .map(|r| {
            let min = [Role::Viewer, Role::Admin, Role::Owner]
                .into_iter()
                .find(|role| matches!(r.perm, PermSpec::Perm(p) if role.allows(p)))
                .unwrap();
            (r.code, r.pattern.replace(":account_ref", "ref_a1"), min)
        })
        .collect()
}

// ---------- bang route ----------

/// Route cua M5 (phan tich, doanh thu): can tham so rieng va co bo kiem thu rieng o `admin_analytics.rs`.
const M5_ROUTES: [&str; 9] = ["R100", "R101", "R102", "R103", "R104", "R105", "R106", "R107", "R108"];

/// Route ghi cua M6 (phien ban app, co tinh nang, han muc mac dinh, cong/tru gio, ghi nhan xoay khoa): bo kiem thu rieng o `admin_m6.rs`.
const M6_ROUTES: [&str; 5] = ["R19", "R42", "R91", "R93", "R96"];

#[test]
fn co_dung_25_route_doc_cua_m2() {
    let mut codes: Vec<&str> = read_routes().into_iter().map(|r| r.0).collect();
    codes.sort();
    let mut want = vec![
        "R10", "R11", "R12", "R13", "R20", "R22", "R23", "R24", "R30", "R34", "R40", "R41", "R50", "R53", "R60", "R61", "R70", "R72", "R73", "R81", "R83", "R90", "R92", "R95", "R97",
    ];
    want.sort();
    assert_eq!(codes, want);
    // Route ghi: R01b, R02 (M1), R02b va R02c (M10, C4: dang xuat moi thiet bi), 17 route ghi cua M3 va 5 route ghi cua M4; moi route doc cua M2 khong bi doi thanh ghi.
    let m3 = ["R14", "R15", "R16", "R17", "R18", "R18b", "R21", "R32", "R33", "R34b", "R35", "R36", "R51", "R52", "R54", "R55", "R71"];
    let m4_write = ["R80", "R82", "R84", "R85", "R86"];
    let m4_read = ["R86b", "R87", "R88"];
    for r in admin_routes() {
        if r.kind == Kind::Write {
            assert!(["R01b", "R02", "R02b", "R02c"].contains(&r.code) || m3.contains(&r.code) || m4_write.contains(&r.code) || M5_ROUTES.contains(&r.code) || M6_ROUTES.contains(&r.code), "route ghi la: {}", r.code);
        } else {
            assert!(want.contains(&r.code) || ["R01", "R03"].contains(&r.code) || m4_read.contains(&r.code) || M5_ROUTES.contains(&r.code), "route doc la: {}", r.code);
        }
    }
}

#[test]
fn ma_tran_quyen_3_vai_tren_tung_route_doc() {
    let (rig, o, a, v) = seeded();
    for (code, path, min) in read_routes() {
        for (name, role, tok) in [("viewer", Role::Viewer, &v), ("admin", Role::Admin, &a), ("owner", Role::Owner, &o)] {
            let r = call(&rig, tok, &path);
            let allowed = rank(role) >= rank(min);
            if allowed {
                assert_eq!(r.status, 200, "{code} {path} vai {name}: {}", r.body);
            } else {
                assert_eq!(r.status, 403, "{code} {path} vai {name}: {}", r.body);
                assert_eq!(json_of(&r)["error"], "forbidden_role", "{code} {name}");
            }
        }
        // Khong cookie thi 401.
        assert_eq!(rig.admin.handle(get(&path)).status, 401, "{code} khong phien");
    }
}

#[test]
fn route_doc_tu_choi_phuong_thuc_ghi() {
    let (rig, o, _, _) = seeded();
    // `/allowlist` va `/budget`... co ca phuong thuc ghi o M3: chi kiem duong dan chua co route ghi cung ten.
    let write_paths: Vec<&str> = admin_routes().into_iter().filter(|r| r.kind == Kind::Write && r.method == "POST").map(|r| r.pattern).collect();
    for (_, path, _) in read_routes() {
        if write_paths.contains(&path.as_str()) {
            continue;
        }
        let mut r = AdminRequest::new("POST", &format!("{API_PREFIX}{path}"));
        r.origin = Some(ORIGIN.into());
        r.sec_fetch_site = Some("same-origin".into());
        r.cookies.push(("rlt_admin".into(), o.clone()));
        let resp = rig.admin.handle(r);
        assert_eq!(resp.status, 405, "{path}: {}", resp.body);
    }
}

// ---------- hop dong JSON ----------

#[test]
fn hop_dong_json_tong_quan_r10() {
    let (rig, o, _, _) = seeded();
    let v = ok(&rig, &o, "/overview");
    assert_eq!(v["backend"], "simulated");
    assert_eq!(v["simulated"], true);
    assert_eq!(v["blocked_v1"]["effective"], true);
    assert_eq!(v["accounts"]["total"], 6);
    assert_eq!(v["accounts"]["locked"], 1);
    assert_eq!(v["accounts"]["deleted"], 1);
    assert_eq!(v["leases_active"], 2);
    assert_eq!(v["leases_capacity"], 10);
    // Hom nay: L1 600 + L2 300 + L3 120 + L5 270 (quan sat) + L7 400 (khong tai khoan); L9 khong do duoc nen khong tinh.
    assert_eq!(v["usage_today_seconds"], 1690);
    // Thang 12: them L4 1000 (hom qua) va L6 3000 (5/12).
    assert_eq!(v["usage_month_seconds"], 5690);
    assert!(v["customers"]["pending"].is_i64(), "pending la so (M5), khong con null");
    assert_eq!(v["customers"]["dau"], 4);
    assert_eq!(v["customers"]["deleted"]["source"], "tombstone");
    assert_eq!(v["capacity_full_24h"], 0, "AD09.2: so that tu bang capacity_event");
    // Canh bao dang mo: Khan truoc Thong tin.
    let alerts = v["active_alerts"].as_array().unwrap();
    assert_eq!(alerts.len(), 2);
    assert_eq!(alerts[0]["level"], "K");
    assert!(v["computed_at"].as_str().unwrap().ends_with('Z'));
}

#[test]
fn hop_dong_json_danh_sach_tai_khoan_r11() {
    let (rig, o, _, _) = seeded();
    let v = ok(&rig, &o, "/accounts?sort=usage_today&dir=desc");
    assert_eq!(v["total"], 6);
    assert_eq!(v["page"], 1);
    assert_eq!(v["page_size"], 20);
    let items = v["items"].as_array().unwrap();
    assert_eq!(items[0]["account_ref"], "ref_a1");
    assert_eq!(items[0]["usage_today_seconds"], 900);
    assert_eq!(items[0]["usage_month_seconds"], 900);
    assert_eq!(items[0]["devices"], 1);
    assert_eq!(items[0]["in_allowlist"], true);
    assert!((items[0]["usage_ratio_day"].as_f64().unwrap() - 900.0 / 10800.0).abs() < 1e-9);
    // a2 co han muc rieng 7200 giay/ngay: ty le tinh theo han muc rieng.
    let a2 = items.iter().find(|i| i["account_ref"] == "ref_a2").unwrap();
    assert!((a2["usage_ratio_day"].as_f64().unwrap() - 120.0 / 7200.0).abs() < 1e-9);
    // a4 dang co lease chay.
    assert_eq!(items.iter().find(|i| i["account_ref"] == "ref_a4").unwrap()["has_active_lease"], true);
    // Loc theo trang thai va theo q.
    assert_eq!(ok(&rig, &o, "/accounts?status=locked")["total"], 1);
    assert_eq!(ok(&rig, &o, "/accounts?q=BINH")["items"][0]["account_ref"], "ref_a2");
    assert_eq!(ok(&rig, &o, "/accounts?q=ref_a5")["total"], 1);
    // Tai khoan da xoa: chi con ma mo, email null.
    let d = ok(&rig, &o, "/accounts?status=deleted");
    assert_eq!(d["total"], 1);
    assert_eq!(d["items"][0]["account_ref"], "ref_gone");
    assert_eq!(d["items"][0]["status"], "deleted");
    assert_eq!(d["items"][0]["email"], Value::Null);
    // Khong loc trang thai thi khong co tai khoan da xoa.
    assert!(!items.iter().any(|i| i["status"] == "deleted"));
}

#[test]
fn hop_dong_json_chi_tiet_tai_khoan_r12_va_da_xoa() {
    let (rig, o, _, _) = seeded();
    let v = ok(&rig, &o, "/accounts/ref_a1");
    assert_eq!(v["email"], "an@example.test");
    assert_eq!(v["devices"][0]["device_ref"], "drow1");
    assert_eq!(v["sessions_active"], 1);
    assert_eq!(v["leases"].as_array().unwrap().len(), 3);
    assert_eq!(v["adjustments"][0]["delta_seconds"], 120);
    assert_eq!(v["adjustments"][0]["actor_email"], OWNER);
    assert_eq!(v["quota"]["cap_day_seconds"], 10800);
    assert_eq!(v["quota"]["override"], Value::Null);
    assert_eq!(ok(&rig, &o, "/accounts/ref_a2")["quota"]["override"]["cap_day_seconds"], 7200);
    let g = ok(&rig, &o, "/accounts/ref_gone");
    assert_eq!(g["status"], "deleted");
    assert_eq!(g["email"], Value::Null);
    assert!(g.get("data_note").is_some() && g["data_note"].get("soniox_consent_ref").is_some());
    assert!(g.get("devices").is_none() && g.get("leases").is_none());
    assert_eq!(call(&rig, &o, "/accounts/khong-co").status, 404);
    assert_eq!(call(&rig, &o, "/accounts/khong-co/quota").status, 404);
}

#[test]
fn hop_dong_json_lease_r20_va_phien_r13() {
    let (rig, o, _, _) = seeded();
    let v = ok(&rig, &o, "/leases?state=active");
    assert_eq!(v["total"], 2);
    assert_eq!(v["capacity"]["used"], 2);
    assert_eq!(v["capacity"]["max"], 10);
    let l5 = v["items"].as_array().unwrap().iter().find(|i| i["lease_id"] == "L5").unwrap();
    assert_eq!(l5["elapsed_seconds"], 300);
    assert_eq!(l5["heartbeat_age_seconds"], 30);
    assert_eq!(l5["seconds"], 270);
    assert_eq!(l5["seconds_source"], "observed");
    assert_eq!(l5["account_ref"], "ref_a4");
    let l9 = v["items"].as_array().unwrap().iter().find(|i| i["lease_id"] == "L9").unwrap();
    assert_eq!(l9["seconds"], Value::Null, "khong do duoc thi null, khong phai 0");
    assert_eq!(ok(&rig, &o, "/leases?state=ended")["total"], 7);
    assert_eq!(call(&rig, &o, "/leases?state=bogus").status, 400);
    let s = ok(&rig, &o, "/sessions/summary");
    assert_eq!(s["sessions_active"], 1);
    assert_eq!(s["leases_today"], 6);
}

#[test]
fn hop_dong_json_cau_hinh_va_the_con_lai() {
    let (rig, o, _, v) = seeded();
    let sv = ok(&rig, &o, "/service");
    assert_eq!(sv["level"], 0);
    assert_eq!(sv["flags"]["blocked_v1_force"], true, "mac dinh cau hinh chan lease that");
    let b = ok(&rig, &o, "/budget");
    assert_eq!(b["day_usd"], 3.0);
    assert_eq!(b["month_usd"], 10.0);
    assert_eq!(b["pricing"]["high_usd_per_hour"], 0.24);
    assert_eq!(b["defaults"]["day_usd"], 3);
    let q = ok(&rig, &o, "/config/quota-defaults");
    assert_eq!((q["cap_day_seconds"].as_i64(), q["cap_month_seconds"].as_i64(), q["trial_seconds"].as_i64()), (Some(10800), Some(72000), Some(3600)));
    assert_eq!(q["admin_quota_multiplier"], 2);
    let aq = ok(&rig, &o, "/accounts/ref_a2/quota");
    assert_eq!(aq["effective"]["source"], "override");
    assert_eq!(aq["effective"]["cap_day_seconds"], 7200);
    assert_eq!(aq["effective"]["cap_month_seconds"], 36000);
    assert_eq!(aq["effective"]["trial_seconds"], 3600);
    assert_eq!(aq["admin_limit"]["cap_day_seconds"], 21600);
    assert_eq!(ok(&rig, &o, "/accounts/ref_a1/quota")["effective"]["source"], "default");
    let al = ok(&rig, &o, "/allowlist");
    assert_eq!(al["items"].as_array().unwrap().len(), 2);
    assert_eq!(al["items"][0]["email"], "an@example.test");
    assert_eq!(al["items"][0]["has_account"], true);
    assert_eq!(al["items"][1]["has_account"], false);
    let bl = ok(&rig, &o, "/blocked-v1");
    assert_eq!(bl["effective"], true);
    assert_eq!(bl["real_effect"], false);
    assert_eq!(bl["file"], false);
    let ev = ok(&rig, &o, "/alerts/events?active=true");
    assert_eq!(ev["total"], 2);
    assert_eq!(ev["items"][0]["event_id"], "ev2");
    assert_eq!(ev["items"][1]["context"]["ratio"], 0.83);
    assert_eq!(ok(&rig, &o, "/alerts/events")["total"], 3);
    assert_eq!(ok(&rig, &o, "/alerts/rules")["items"].as_array().unwrap().len(), 23);
    // Vai viewer thay dia chi nguoi nhan da che; owner thay day du.
    assert_eq!(ok(&rig, &o, "/alerts/recipients")["items"][0]["address"], "chu@example.test");
    let vr = ok(&rig, &v, "/alerts/recipients");
    assert_eq!(vr["items"][0]["address"], "c***@example.test");
    assert_eq!(vr["items"][0]["address_masked"], true);
    let st = ok(&rig, &o, "/alerts/settings");
    assert!(st.get("credential_refs").is_some());
    assert!(ok(&rig, &v, "/alerts/settings").get("credential_refs").is_none());
    let av = ok(&rig, &o, "/app-versions");
    assert_eq!(av["policies"][0]["latest_version"], "3.1.0");
    assert_eq!(av["distribution"][0]["devices_30d"], 1);
    let ft = ok(&rig, &o, "/features");
    let drive = ft["items"].as_array().unwrap().iter().find(|i| i["feature_key"] == "drive_sync").unwrap();
    assert_eq!(drive["current_value"], false);
    assert_eq!(drive["default_value"], true);
    assert_eq!(ft["locked_core"].as_array().unwrap().len(), 4);
    let ss = ok(&rig, &o, "/secrets/status");
    let pepper = ss["items"].as_array().unwrap().iter().find(|i| i["secret_name"] == "pepper").unwrap();
    assert_eq!(pepper["status"], "set");
    assert_eq!(pepper["rotated_days_ago"], 10);
    let ad = ok(&rig, &o, "/admins");
    assert_eq!(ad["items"].as_array().unwrap().len(), 3);
    let h = ok(&rig, &o, "/health");
    assert_eq!(h["server_up"], true);
    assert_eq!(h["db_writable"], true);
    assert_eq!(h["sweeper_last_run"], Value::Null);
    assert_eq!(h["errors_5xx_15m"], Value::Null);
    assert!(h["not_measured"].as_array().unwrap().len() >= 5);
    assert_eq!(h["admin_list_ok"], true);
}

#[test]
fn hop_dong_json_nhat_ky_va_dang_nhap_that_bai() {
    let (rig, o, _, _) = seeded();
    let a = ok(&rig, &o, "/audit?actor=chu@example.test&action=account.view_detail&subject=ref_a1&result=ok");
    assert_eq!(a["total"], 1);
    assert_eq!(a["items"][0]["target_id"], "ref_a1");
    assert!(ok(&rig, &o, "/audit")["total"].as_i64().unwrap() >= 4, "gom dong dang nhap that + dong mau");
    assert_eq!(ok(&rig, &o, "/audit?result=denied")["total"], 0);
    assert_eq!(ok(&rig, &o, "/audit?q=view_detail")["total"], 1);
    assert_eq!(call(&rig, &o, "/audit?result=hong").status, 400);
    let f = ok(&rig, &o, "/auth-failures?place=dashboard");
    assert_eq!(f["total"], 2);
    assert_eq!(ok(&rig, &o, "/auth-failures?place=app&code=email_not_allowed")["total"], 1);
    assert_eq!(call(&rig, &o, "/auth-failures?code=khong").status, 400);
    let hr = ok(&rig, &o, "/auth-failures/hourly?hours=6");
    let items = hr["items"].as_array().unwrap();
    assert_eq!(items.len(), 6);
    let (app, dash): (i64, i64) = items.iter().fold((0, 0), |(a, d), i| (a + i["app"].as_i64().unwrap(), d + i["dashboard"].as_i64().unwrap()));
    assert_eq!((app, dash), (2, 4));
    assert_eq!(call(&rig, &o, "/auth-failures/hourly?hours=0").status, 400);
    assert_eq!(call(&rig, &o, "/auth-failures/hourly?hours=169").status, 400);
}

// ---------- doanh thu, phan trang, tim kiem ----------

#[test]
fn viewer_khong_nhan_truong_doanh_thu_o_moi_phan_hoi() {
    let (rig, o, a, v) = seeded();
    fn keys(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::Object(m) => {
                for (k, x) in m {
                    out.push(k.to_ascii_lowercase());
                    keys(x, out);
                }
            }
            Value::Array(a) => a.iter().for_each(|x| keys(x, out)),
            _ => {}
        }
    }
    for (_, path, min) in read_routes() {
        if rank(min) > rank(Role::Viewer) {
            continue;
        }
        for tok in [&v, &a, &o] {
            let mut ks = vec![];
            keys(&json_of(&call(&rig, tok, &path)), &mut ks);
            let bad: Vec<_> = ks.iter().filter(|k| ["revenue", "doanh_thu", "mrr", "arpu", "paying"].iter().any(|w| k.contains(w))).collect();
            assert!(bad.is_empty(), "{path}: co khoa doanh thu {bad:?}");
        }
    }
}

#[test]
fn phan_trang_gioi_han_va_trang_qua_tong() {
    let (rig, o, _, _) = seeded();
    assert_eq!(call(&rig, &o, "/accounts?page_size=101").status, 400);
    assert_eq!(json_of(&call(&rig, &o, "/accounts?page_size=101"))["field"], "page_size");
    assert_eq!(call(&rig, &o, "/accounts?page_size=0").status, 400);
    assert_eq!(call(&rig, &o, "/accounts?page=0").status, 400);
    assert_eq!(call(&rig, &o, "/accounts?page=abc").status, 400);
    assert_eq!(ok(&rig, &o, "/accounts?page_size=100")["page_size"], 100);
    let v = ok(&rig, &o, "/accounts?page=99&page_size=2");
    assert_eq!(v["items"].as_array().unwrap().len(), 0);
    assert_eq!(v["total"], 6, "tong van dung khi trang vuot qua");
    let p1 = ok(&rig, &o, "/accounts?sort=created_at&dir=asc&page=1&page_size=4");
    let p2 = ok(&rig, &o, "/accounts?sort=created_at&dir=asc&page=2&page_size=4");
    assert_eq!(p1["items"].as_array().unwrap().len(), 4);
    assert_eq!(p2["items"].as_array().unwrap().len(), 2);
    assert_eq!(call(&rig, &o, "/accounts?sort=password").status, 400, "khong cho sap xep theo cot ngoai danh sach tring");
}

#[test]
fn tim_kiem_an_toan_ky_tu_dieu_khien_va_chen_sql() {
    let (rig, o, _, _) = seeded();
    for bad in ["a%00b", "a%0Ab", "a%1Fb"] {
        assert_eq!(call(&rig, &o, &format!("/accounts?q={bad}")).status, 400, "{bad}");
    }
    assert_eq!(call(&rig, &o, &format!("/accounts?q={}", "x".repeat(101))).status, 400);
    // Chen SQL chi la chuoi tim kiem: khong khop, khong loi, bang van con.
    let r = ok(&rig, &o, "/accounts?q=%27%3B%20DROP%20TABLE%20account%3B--");
    assert_eq!(r["total"], 0);
    assert_eq!(ok(&rig, &o, "/accounts")["total"], 6);
    // % va _ khong phai ky tu dai dien.
    assert_eq!(ok(&rig, &o, "/accounts?q=%25")["total"], 0);
    assert_eq!(ok(&rig, &o, "/accounts?q=r_f")["total"], 0, "_ khong phai ky tu dai dien");
    assert_eq!(ok(&rig, &o, "/accounts?q=ref_")["total"], 6);
    assert_eq!(call(&rig, &o, "/usage?from=2026-02-31").status, 400);
    assert_eq!(call(&rig, &o, "/usage?from=2026-1-1").status, 400);
    assert_eq!(call(&rig, &o, "/audit?from=%27%20OR%201%3D1").status, 400);
}

// ---------- nhat ky xem chi tiet ----------

#[test]
fn ba_lan_mo_chi_tiet_chi_ghi_mot_dong_nhat_ky() {
    let (rig, o, _, _) = seeded();
    let n = |rig: &Rig| rig.svc.with_db(|c| c.query_row("SELECT COUNT(*) FROM admin_audit_log WHERE action = 'account.view_detail' AND request_id <> 'req_seed1'", [], |r| r.get::<_, i64>(0)).unwrap());
    for _ in 0..3 {
        ok(&rig, &o, "/accounts/ref_a1");
    }
    assert_eq!(n(&rig), 1);
    // Tai khoan khac thi ghi dong rieng; ma khong ton tai thi khong ghi.
    ok(&rig, &o, "/accounts/ref_a2");
    assert_eq!(call(&rig, &o, "/accounts/khong-co").status, 404);
    assert_eq!(n(&rig), 2);
    // Qua 10 phut thi ghi dong moi.
    rig.clock.advance(601);
    let tok = login(&rig, OWNER);
    ok(&rig, &tok, "/accounts/ref_a1");
    assert_eq!(n(&rig), 3);
    let row: (String, String, String) = rig.svc.with_db(|c| {
        c.query_row("SELECT actor_email, actor_role, result FROM admin_audit_log WHERE action = 'account.view_detail' AND request_id <> 'req_seed1' ORDER BY id LIMIT 1", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap()
    });
    assert_eq!(row, (OWNER.into(), "owner".into(), "ok".into()));
}

// ---------- chi phi, su dung ----------

#[test]
fn chi_phi_r23_khop_cong_thuc_tinh_tay() {
    let (rig, o, _, _) = seeded();
    let v = ok(&rig, &o, "/spend");
    assert_eq!(v["estimate"], true);
    assert_eq!(v["today"]["seconds"], 1690);
    // (1690 x 240000 + 1800) / 3600 = 112667 micro; (1690 x 120000 + 1800) / 3600 = 56333 micro.
    assert_eq!(v["today"]["usd_high"], 0.112667);
    assert_eq!(v["today"]["usd_low"], 0.056333);
    // (5690 x 240000 + 1800) / 3600 = 379333; (5690 x 120000 + 1800) / 3600 = 189667.
    assert_eq!(v["month"]["seconds"], 5690);
    assert_eq!(v["month"]["usd_high"], 0.379333);
    assert_eq!(v["month"]["usd_low"], 0.189667);
    assert!((v["budget"]["day_ratio"].as_f64().unwrap() - 112_667.0 / 3_000_000.0).abs() < 1e-9);
    assert!((v["budget"]["month_ratio"].as_f64().unwrap() - 379_333.0 / 10_000_000.0).abs() < 1e-9);
    let days = v["days"].as_array().unwrap();
    assert_eq!(days.iter().map(|d| d["seconds"].as_i64().unwrap()).sum::<i64>(), 5690);
    assert_eq!(days.last().unwrap()["day"], "2026-12-07");
    // Tong quan dung cung so voi R23.
    let ov = ok(&rig, &o, "/overview");
    assert_eq!(ov["spend_today"]["usd_high"], v["today"]["usd_high"]);
    assert_eq!(ov["spend_month"]["usd_low"], v["month"]["usd_low"]);
}

#[test]
fn su_dung_r22_ba_cach_nhom_cung_tong() {
    let (rig, o, _, _) = seeded();
    let q = "from=2026-10-01&to=2026-12-31";
    let day = ok(&rig, &o, &format!("/usage?by=day&{q}"));
    let month = ok(&rig, &o, &format!("/usage?by=month&{q}"));
    let account = ok(&rig, &o, &format!("/usage?by=account&{q}"));
    let total = |v: &Value| v["total_seconds"].as_i64().unwrap();
    assert_eq!(total(&day), 5000 + 5690);
    assert_eq!(total(&day), total(&month));
    assert_eq!(total(&day), total(&account));
    for v in [&day, &month, &account] {
        assert_eq!(v["rows"].as_array().unwrap().iter().map(|r| r["seconds"].as_i64().unwrap()).sum::<i64>(), total(v));
        assert_eq!(v["tz"], "UTC");
        assert_eq!(v["simulated"], true);
    }
    let m = month["rows"].as_array().unwrap();
    assert_eq!((m[0]["key"].as_str(), m[0]["seconds"].as_i64()), (Some("2026-11"), Some(5000)));
    assert_eq!((m[1]["key"].as_str(), m[1]["seconds"].as_i64()), (Some("2026-12"), Some(5690)));
    // Lease cua tai khoan da an danh (L7, 400 giay) chi nam trong tong, khong gan cho ai.
    assert!(account["rows"].as_array().unwrap().iter().any(|r| r["key"] == "(deleted)" && r["seconds"] == 400));
    // trial = a2 (120 + 1000); paid = plan + pack.
    let t: i64 = day["rows"].as_array().unwrap().iter().map(|r| r["trial_seconds"].as_i64().unwrap()).sum();
    assert_eq!(t, 1120);
    let plan = ok(&rig, &o, &format!("/usage?by=month&plan=trial&{q}"));
    assert_eq!(total(&plan), 1120);
    assert_eq!(call(&rig, &o, "/usage?from=2020-01-01&to=2026-12-01").status, 400, "qua 400 ngay");
    assert_eq!(call(&rig, &o, "/usage?from=2026-12-05&to=2026-12-01").status, 400);
    assert_eq!(call(&rig, &o, "/usage?by=year").status, 400);
}

// ---------- ro ri bi mat ----------

#[test]
fn khong_ro_ri_khoa_bi_mat_google_sub_hay_token() {
    let (rig, o, a, v) = seeded();
    let mut all = String::new();
    for (_, path, min) in read_routes() {
        for (role, tok) in [(Role::Viewer, &v), (Role::Admin, &a), (Role::Owner, &o)] {
            if rank(role) >= rank(min) {
                all.push_str(&call(&rig, tok, &path).body);
            }
        }
    }
    for extra in ["/accounts?status=deleted", "/accounts?page_size=100", "/leases?state=ended", "/audit?page_size=100"] {
        all.push_str(&call(&rig, &o, extra).body);
    }
    assert!(all.len() > 5000);
    for needle in ["google_sub", "sub-a1-bi-mat", "sub-a2-bi-mat", "tokenhash-bi-mat", "token_hash", "dev-pepper", "csrf", "\"client_secret\"", "api_key", "password"] {
        assert!(!all.contains(needle), "ro ri `{needle}`");
    }
    // Khong in gia tri bi mat cau hinh.
    assert!(!all.contains(&String::from_utf8_lossy(&rig.svc.cfg.pepper).to_string()));
    // Tai khoan da xoa khong bao gio kem email.
    let d = json_of(&call(&rig, &o, "/accounts?status=deleted"));
    assert_eq!(d["items"][0]["email"], Value::Null);
}

// ---------- tach cong ----------

#[test]
fn cong_app_tra_404_cho_admin_va_nguoc_lai() {
    let rig = rig();
    let req = |path: &str| rlt_account_server::http::Request { method: "GET".into(), path: path.into(), query: vec![], bearer: None, body: vec![], peer: None };
    for p in ["/admin", "/admin/", "/admin/api/v1/overview", "/admin/api/v1/accounts", "/admin/app.js"] {
        assert_eq!(rlt_account_server::http::handle(&rig.svc, &req(p)).status, 404, "{p} tren cong app");
    }
    // Cong admin khong phuc vu duong dan cua app.
    for p in ["/v1/lease", "/healthz", "/overview", "/admin/api/v1"] {
        let r = rig.admin.handle(AdminRequest::new("GET", p));
        assert_eq!(r.status, 404, "{p} tren cong admin: {}", r.body);
    }
}

// ---------- hieu nang ----------

#[test]
fn hieu_nang_1000_tai_khoan_danh_sach_va_tong_quan() {
    let (rig, o, _, _) = seeded();
    rig.svc.with_db(|c| {
        c.execute_batch("BEGIN").unwrap();
        for i in 0..1000 {
            c.execute(
                "INSERT INTO account (id, google_sub, email, opaque_ref, plan, status, terms_version, terms_accepted_at, created_at) VALUES (?1, ?2, ?3, ?4, 'plan', 'active', 'v1', 1, ?5)",
                rusqlite::params![format!("p{i}"), format!("psub{i}"), format!("p{i}@example.test"), format!("ref_p{i}"), D - (i % 60) * 86400],
            )
            .unwrap();
            for k in 0..3 {
                c.execute(
                    "INSERT INTO lease (id, account_id, device_id, reserved_seconds, charged_seconds, provider_seconds, provisional_seconds, reported_seconds, reconnect_count, state, backend, key_prefix, started_at, ended_at)
                     VALUES (?1, ?2, NULL, 1800, 0, ?3, 0, 0, 0, 'ended', 'simulated', 'k', ?4, ?5)",
                    rusqlite::params![format!("pl{i}_{k}"), format!("p{i}"), 300 + k, D - (k * 4) * 3600, D - (k * 4) * 3600 + 400],
                )
                .unwrap();
            }
        }
        c.execute_batch("COMMIT").unwrap();
    });
    let t = std::time::Instant::now();
    let v = ok(&rig, &o, "/accounts?sort=usage_month&dir=desc&page_size=100");
    let list_ms = t.elapsed().as_millis();
    assert_eq!(v["total"], 1006);
    assert_eq!(v["items"].as_array().unwrap().len(), 100);
    let t = std::time::Instant::now();
    ok(&rig, &o, "/overview");
    ok(&rig, &o, "/usage?by=account");
    let rest_ms = t.elapsed().as_millis();
    eprintln!("[DO] 1006 tai khoan, 3000 lease: R11 {list_ms} ms, R10 + R22(account) {rest_ms} ms (SQLite trong bo nho, build debug)");
    assert!(list_ms < 2000 && rest_ms < 3000, "cham: R11 {list_ms} ms, R10+R22 {rest_ms} ms");
}

// ---------- ho tro kiem giao dien ----------

/// Xuat phan hoi that cua 3 vai ra tep JSON de Playwright dung lam du lieu cho giao dien tinh.
/// Chi chay khi dat RLT_UI_FIXTURE_DIR; khong dat thi bo qua. Ngay UTC cua cua so /usage la ngay dong bang cua test.
#[test]
fn xuat_du_lieu_that_cho_kiem_giao_dien() {
    let Ok(dir) = std::env::var("RLT_UI_FIXTURE_DIR") else { return };
    let (rig, o, a, v) = seeded();
    let day = |off: i64| {
        let t = (D / 86400 + off) * 86400;
        let (y, m, d) = civil(t / 86400);
        format!("{y:04}-{m:02}-{d:02}")
    };
    let mut urls: Vec<String> = [
        "/me",
        "/overview",
        "/budget",
        "/service",
        "/config/quota-defaults",
        "/accounts?page_size=100&sort=created_at&dir=desc",
        "/accounts?status=deleted&page_size=100",
        "/leases?state=active&page_size=100",
        "/alerts/rules",
        "/alerts/recipients",
        "/alerts/settings",
        "/allowlist",
        "/app-versions",
        "/features",
        "/blocked-v1",
        "/health",
        "/audit?page_size=100",
        "/audit?page=1&page_size=50",
        "/config/revenue",
        "/revenue-entries?page_size=100",
        "/analytics/revenue",
        "/analytics/summary?keys=seconds_eff,cost_micro_usd,accounts_deleted",
        "/alerts/events?active=true&page_size=50",
        "/auth-failures?page_size=100",
        "/auth-failures/hourly",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    urls.push(format!("/usage?by=day&from={}&to={}", day(-34), day(0)));
    for r in ["ref_a1", "ref_a2", "ref_a3", "ref_a4", "ref_a5", "ref_a6", "ref_gone"] {
        urls.push(format!("/accounts/{r}"));
        urls.push(format!("/accounts/{r}/quota"));
    }
    let mut out = serde_json::Map::new();
    for (name, tok) in [("owner", &o), ("admin", &a), ("viewer", &v)] {
        let mut m = serde_json::Map::new();
        for u in &urls {
            let r = call(&rig, tok, u);
            m.insert(u.clone(), serde_json::json!({ "status": r.status, "body": json_of(&r) }));
        }
        out.insert(name.into(), Value::Object(m));
    }
    out.insert("now_utc".into(), serde_json::json!(NOON));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(std::path::Path::new(&dir).join("fixtures.json"), serde_json::to_string_pretty(&Value::Object(out)).unwrap()).unwrap();
}

/// Ngay dan lich (y, m, d) tu so ngay ke tu 1970-01-01.
fn civil(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}
