//! Gia lap may chu dashboard THAT cho Playwright (M8): dung `serve_admin` tren cong loopback, 3 vai da dang nhap qua Google gia,
//! du lieu mau nho. Khong mang that, khong Soniox that.
//! Chi chay khi dat RLT_UI_LIVE_DIR (khong dat thi test bo qua, nen `cargo test` binh thuong khong bi treo).
//!   RLT_UI_LIVE_DIR=/tmp/rlt-live cargo test --test admin_ui_live -- --nocapture
//! Ghi `live.json` (base, cookie 3 vai) vao thu muc do, roi cho den khi thay tep `stop` (toi da 15 phut).
//! Kich ban Playwright: `ui-test/write.mjs` (tu khoi dong test nay).

#[path = "common/mock_google.rs"]
mod mock_google;
#[path = "common/mock_admin_google.rs"]
mod mock_admin_google;
mod common;

use mock_admin_google::{start, ADMIN_CLIENT_ID, ADMIN_CODE, ADMIN_SECRET};
use rlt_account_server::admin::server::AdminRequest;
use rlt_account_server::admin::{AdminConfig, AdminService, API_PREFIX};
use rlt_account_server::config::Secret;
use rlt_account_server::{Clock, Config, Service};
use serde_json::json;
use std::path::PathBuf;
use std::sync::Arc;

const OWNER: &str = "chu@example.test";
const ADMIN: &str = "ad@example.test";
const VIEWER: &str = "xem@example.test";

fn write_list(path: &PathBuf, body: &str) {
    std::fs::write(path, body).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
}

fn get(path: &str) -> AdminRequest {
    AdminRequest::new("GET", &format!("{API_PREFIX}{path}"))
}

#[test]
fn may_chu_dashboard_that_cho_playwright() {
    let Ok(out) = std::env::var("RLT_UI_LIVE_DIR") else { return };
    let out = PathBuf::from(out);
    std::fs::create_dir_all(&out).unwrap();
    let _ = std::fs::remove_file(out.join("stop"));
    let _ = std::fs::remove_file(out.join("live.json"));

    // Chon mot cong trong, dat origin theo cong do (kiem Origin cua may chu so khop tuyet doi).
    let port = {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    let origin = format!("http://127.0.0.1:{port}");
    let clock = Clock::system();
    let g = start();
    let cfg = Config { blocked_v1: false, ..common::cfg() };
    let svc = Arc::new(Service::in_memory(cfg, clock.clone()).with_jwks(mock_google::jwks()));
    let dir = std::env::temp_dir().join(format!("rlt-admin-live-{}-{}", std::process::id(), rlt_account_server::util::random_hex::<4>()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("admins.json");
    write_list(
        &file,
        &format!(r#"{{"admins":[{{"email":"{OWNER}","role":"owner"}},{{"email":"{ADMIN}","role":"admin"}},{{"email":"{VIEWER}","role":"viewer"}}]}}"#),
    );
    let acfg = AdminConfig {
        origin: origin.clone(),
        client_id: ADMIN_CLIENT_ID.into(),
        client_secret: Secret::new(ADMIN_SECRET),
        admins_file: Some(file),
        token_url: g.url.clone(),
        secure_cookie: false,
        ..AdminConfig::default()
    };
    let admin = AdminService::new(svc.clone(), acfg).unwrap();

    let login = |email: &str| -> String {
        let r = admin.handle(get("/auth/google/start"));
        assert_eq!(r.status, 302, "{}", r.body);
        let loc = r.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case("Location")).map(|(_, v)| v.clone()).unwrap();
        let u = url::Url::parse(&loc).unwrap();
        let q = |k: &str| u.query_pairs().find(|(a, _)| a == k).map(|(_, v)| v.into_owned()).unwrap_or_default();
        let state = q("state");
        {
            let mut s = g.script.lock().unwrap();
            s.email = email.into();
            s.nonce = q("nonce");
            s.challenge = q("code_challenge");
            s.redirect_uri = q("redirect_uri");
            s.now = clock.now();
            s.hs256_secret = Some(svc.cfg.fake_secret.clone());
        }
        let mut cb = get(&format!("/auth/google/callback?code={ADMIN_CODE}&state={state}"));
        cb.cookies.push(("rlt_admin_st".into(), state));
        let r = admin.handle(cb);
        assert_eq!(r.status, 302, "{}", r.body);
        r.headers
            .iter()
            .filter(|(k, _)| k.eq_ignore_ascii_case("Set-Cookie"))
            .find_map(|(_, c)| c.strip_prefix("rlt_admin=").map(|rest| rest.split(';').next().unwrap_or("").to_string()))
            .expect("cookie phien")
    };
    let (o, a, v) = (login(OWNER), login(ADMIN), login(VIEWER));

    // Du lieu mau tuong doi cua hom nay (dong ho that).
    let now = clock.now();
    svc.with_db(|c| {
        let acc = |id: &str, sub: &str, email: &str, plan: &str, status: &str| {
            c.execute(
                "INSERT INTO account (id, google_sub, email, opaque_ref, plan, status, terms_version, terms_accepted_at, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'v1', ?7, ?7)",
                rusqlite::params![id, sub, email, format!("ref_{id}"), plan, status, now - 20 * 86400],
            )
            .unwrap();
        };
        acc("a3", "sub-a3", "chi@example.test", "trial", "locked");
        c.execute("INSERT INTO alert_recipient (id, display_name, channel, address, min_level, active, created_at, updated_at) VALUES ('rc1', 'Chu', 'email', 'chu@example.test', 'T', 1, 1, 1)", []).unwrap();
        c.execute("INSERT INTO app_version_policy (platform, latest_version, recommended_min_version, required_min_version, latest_key, recommended_min_key, required_min_key, updated_at) VALUES ('windows', '3.1.0', '3.0.0', '2.9.0', 3001000, 3000000, 2009000, 1)", []).unwrap();
        c.execute("INSERT INTO feature_flag (feature_key, enabled, reason, updated_at) VALUES ('drive_sync', 0, 'tam tat', 5)", []).unwrap();
        // Dang nhap that bai mau (app va dashboard) trong 24 gio gan nhat de man AD-S12 co du lieu that de loc.
        for (i, (scope, code, email, secs)) in [("app", "invalid_token", None, 600), ("app", "invalid_token", None, 4000), ("dashboard", "admin_not_allowed", Some("la@example.test"), 7300), ("app", "rate_limited", Some("u1@example.test"), 100)].into_iter().enumerate() {
            let at = now - secs;
            c.execute(
                "INSERT INTO admin_login_failure (scope, code, email, email_key, source, minute_bucket, count, first_at, last_at) VALUES (?1, ?2, ?3, ?4, '', ?5, ?6, ?7, ?7)",
                rusqlite::params![scope, code, email, email.unwrap_or(""), at - at % 60 + i as i64 * 60, (i as i64) + 1, at],
            )
            .unwrap();
        }
    });

    // M11a: 9 lan bi tu choi vi day trong 24 gio (AD09.2, X>=8 hien chu canh bao) va 3 lease da ket thuc dung ba nguon giay khac nhau trong ngay (AD21.3: tron nguon).
    svc.with_db(|c| {
        for i in 0..9 {
            c.execute("INSERT INTO capacity_event (at) VALUES (?1)", [now - 60 - i]).unwrap();
        }
        let day0 = now - now % 86_400;
        for (i, (prov, rep, obs)) in [(600i64, 0i64, 0i64), (0, 200, 0), (0, 0, 200)].into_iter().enumerate() {
            c.execute(
                "INSERT INTO lease (id, account_id, device_id, reserved_seconds, charged_seconds, provider_seconds, provisional_seconds, reported_seconds, reconnect_count, state, backend, key_prefix, started_at, ended_at)
                 VALUES (?1, NULL, NULL, 3600, 0, ?2, 0, ?3, 0, 'ended', 'simulated', 'k', ?4, ?5)",
                rusqlite::params![format!("m11a-{i}"), prov, rep, day0 + 5 + i as i64, day0 + 5 + i as i64 + prov.max(rep).max(obs)],
            )
            .unwrap();
        }
    });

    // Tai khoan app THAT (dang nhap nha cung cap gia) va lease THAT qua dich vu: tao day du hang, ca chu ky han muc.
    let mut refs = serde_json::Map::new();
    let mut lease_a4 = String::new();
    for (key, n) in [("a1", 1u32), ("a2", 2), ("a4", 4)] {
        let (sub, email, dev) = (format!("sub-{n}"), format!("u{n}@example.test"), format!("dev-{n}"));
        let token = common::token(&svc, &sub, &email, &dev);
        let ctx = svc.authenticate(&token).expect("dang nhap app mau");
        let aref: String = svc.with_db(|c| c.query_row("SELECT opaque_ref FROM account WHERE id = ?1", [&ctx.account_id], |r| r.get(0)).unwrap());
        refs.insert(key.into(), json!(aref));
        let r = svc.start_lease(&ctx).expect("cap lease mau");
        if key == "a4" {
            lease_a4 = r["lease_id"].as_str().unwrap().to_string();
        }
    }

    // M11a (AD14.7): tai khoan a2 da dung 85% han muc ngay hom nay (lease da ket thuc, giay do nha cung cap), a1 va a4 chua dung.
    svc.with_db(|c| {
        let cap: i64 = c.query_row("SELECT cap_day_seconds FROM quota_default WHERE id = 1", [], |r| r.get(0)).unwrap();
        let acct: String = c.query_row("SELECT id FROM account WHERE opaque_ref = ?1", [refs["a2"].as_str().unwrap()], |r| r.get(0)).unwrap();
        let day0 = now - now % 86_400;
        c.execute(
            "INSERT INTO lease (id, account_id, device_id, reserved_seconds, charged_seconds, provider_seconds, provisional_seconds, reported_seconds, reconnect_count, state, backend, key_prefix, started_at, ended_at)
             VALUES ('m11a-q', ?1, NULL, 36000, 0, ?2, 0, 0, 0, 'ended', 'simulated', 'k', ?3, ?4)",
            rusqlite::params![acct, cap * 85 / 100, day0 + 9, day0 + 9 + cap * 85 / 100],
        )
        .unwrap();
    });

    let h = rlt_account_server::http::serve_admin(admin.clone(), &format!("127.0.0.1:{port}"), None).expect("mo cong dashboard");
    std::fs::write(
        out.join("live.json"),
        json!({ "base": origin, "cookies": { "owner": o, "admin": a, "viewer": v }, "now": now, "lease_a4": lease_a4, "refs": refs }).to_string(),
    )
    .unwrap();
    println!("DASHBOARD_LIVE {origin}");
    for _ in 0..(15 * 60 * 5) {
        if out.join("stop").exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    drop(h);
}
