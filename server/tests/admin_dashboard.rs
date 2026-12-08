//! Dashboard quan tri M1: dang nhap Google (code + PKCE) voi Google GIA, phien, CSRF/Origin, ma tran quyen 27 x 3,
//! khoa thu dang nhap theo email, tach cong 8787/8788. Khong mang that, khong Google that, khong bi mat that.

#[path = "common/mock_google.rs"]
mod mock_google;
#[path = "common/mock_admin_google.rs"]
mod mock_admin_google;

use mock_admin_google::{start, AdminGoogle, ADMIN_CLIENT_ID, ADMIN_CODE, ADMIN_SECRET};
use rlt_account_server::admin::money::{micro_to_usd, usd_to_micro};
use rlt_account_server::admin::perms::{admin_routes, operation_probe_routes, Kind, PermSpec, Perm, Role, RouteDef, OPERATIONS};
use rlt_account_server::admin::server::{AdminRequest, AdminResponse};
use rlt_account_server::admin::{AdminConfig, AdminService, API_PREFIX};
use rlt_account_server::config::Secret;
use rlt_account_server::{Clock, Config, Service};
use serde_json::Value;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::Arc;

const ORIGIN: &str = "https://dash.example.test:8444";
const OWNER: &str = "chu@example.test";
const ADMIN: &str = "ad@example.test";
const VIEWER: &str = "xem@example.test";

type Tweak = Box<dyn Fn(&Rig)>;

struct Rig {
    admin: Arc<AdminService>,
    svc: Arc<Service>,
    clock: Clock,
    g: AdminGoogle,
    file: PathBuf,
}

fn admins_json(extra: &str) -> String {
    format!(r#"{{"admins":[{{"email":"{OWNER}","role":"owner"}},{{"email":"{ADMIN}","role":"admin"}},{{"email":"{VIEWER}","role":"viewer"}}{extra}]}}"#)
}

fn write_list(path: &PathBuf, body: &str) {
    std::fs::write(path, body).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
}

fn rig_with(routes: Option<Vec<RouteDef>>) -> Result<Rig, String> {
    let real = Clock::system().now();
    let clock = Clock::frozen(real);
    let g = start();
    let svc = Arc::new(Service::in_memory(Config::default(), clock.clone()).with_jwks(mock_google::jwks()));
    let dir = std::env::temp_dir().join(format!("rlt-admin-dash-{}-{}", std::process::id(), rlt_account_server::util::random_hex::<4>()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("admins.json");
    write_list(&file, &admins_json(""));
    let cfg = AdminConfig {
        origin: ORIGIN.into(),
        client_id: ADMIN_CLIENT_ID.into(),
        client_secret: Secret::new(ADMIN_SECRET),
        admins_file: Some(file.clone()),
        token_url: g.url.clone(),
        ..AdminConfig::default()
    };
    let admin = match routes {
        Some(r) => AdminService::with_routes(svc.clone(), cfg, r)?,
        None => AdminService::new(svc.clone(), cfg)?,
    };
    Ok(Rig { admin, svc, clock, g, file })
}

fn rig() -> Rig {
    rig_with(None).unwrap()
}

fn json_of(r: &AdminResponse) -> Value {
    serde_json::from_str(&r.body).unwrap_or(Value::Null)
}

fn header_all<'a>(r: &'a AdminResponse, name: &str) -> Vec<&'a str> {
    r.headers.iter().filter(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str()).collect()
}

fn cookie_value(r: &AdminResponse, name: &str) -> Option<String> {
    header_all(r, "Set-Cookie").into_iter().find_map(|c| c.strip_prefix(&format!("{name}="))).map(|rest| rest.split(';').next().unwrap_or("").to_string())
}

fn get(path: &str) -> AdminRequest {
    AdminRequest::new("GET", &format!("{API_PREFIX}{path}"))
}

fn post(path: &str) -> AdminRequest {
    let mut r = AdminRequest::new("POST", &format!("{API_PREFIX}{path}"));
    r.origin = Some(ORIGIN.into());
    r.sec_fetch_site = Some("same-origin".into());
    r
}

struct Session {
    token: String,
    csrf: String,
}

impl Session {
    fn on(&self, mut r: AdminRequest) -> AdminRequest {
        r.cookies.push(("rlt_admin".into(), self.token.clone()));
        r
    }
    fn write(&self, r: AdminRequest) -> AdminRequest {
        let mut r = self.on(r);
        r.csrf = Some(self.csrf.clone());
        r
    }
}

/// Buoc 1 + 2 cua dang nhap: tra (state, loi gia tri cookie state, location).
fn start_login(rig: &Rig) -> (String, String, url::Url) {
    let r = rig.admin.handle(get("/auth/google/start"));
    assert_eq!(r.status, 302, "{}", r.body);
    let loc = header_all(&r, "Location")[0].to_string();
    let u = url::Url::parse(&loc).unwrap();
    let q = |k: &str| u.query_pairs().find(|(a, _)| a == k).map(|(_, v)| v.into_owned()).unwrap_or_default();
    let state = q("state");
    assert_eq!(cookie_value(&r, "rlt_admin_st").as_deref(), Some(state.as_str()));
    (state.clone(), state, u)
}

fn callback_req(state: &str, cookie_state: Option<&str>, code: &str) -> AdminRequest {
    let mut r = get(&format!("/auth/google/callback?code={code}&state={state}"));
    if let Some(c) = cookie_state {
        r.cookies.push(("rlt_admin_st".into(), c.into()));
    }
    r
}

fn prepare_script(rig: &Rig, email: &str, u: &url::Url) {
    let q = |k: &str| u.query_pairs().find(|(a, _)| a == k).map(|(_, v)| v.into_owned()).unwrap_or_default();
    let mut s = rig.g.script.lock().unwrap();
    s.email = email.into();
    s.nonce = q("nonce");
    s.challenge = q("code_challenge");
    s.redirect_uri = q("redirect_uri");
    s.now = rig.clock.now();
}

/// Dang nhap day du qua Google gia; tra phien (token + ma CSRF lay tu /me).
fn login(rig: &Rig, email: &str) -> Result<Session, AdminResponse> {
    let (state, cstate, u) = start_login(rig);
    prepare_script(rig, email, &u);
    let r = rig.admin.handle(callback_req(&state, Some(&cstate), ADMIN_CODE));
    if r.status != 302 {
        return Err(r);
    }
    let token = cookie_value(&r, "rlt_admin").expect("cookie phien");
    let tmp = Session { token: token.clone(), csrf: String::new() };
    let me = rig.admin.handle(tmp.on(get("/me")));
    assert_eq!(me.status, 200, "{}", me.body);
    let csrf = json_of(&me)["csrf_token"].as_str().unwrap().to_string();
    Ok(Session { token, csrf })
}

fn count(rig: &Rig, sql: &str) -> i64 {
    rig.svc.with_db(|c| c.query_row(sql, [], |r| r.get(0)).unwrap())
}

// ---------- dang nhap Google code + PKCE ----------

#[test]
fn dang_nhap_google_code_pkce_ok_va_me_dung() {
    let rig = rig();
    let (state, cstate, u) = start_login(&rig);
    let q = |k: &str| u.query_pairs().find(|(a, _)| a == k).map(|(_, v)| v.into_owned()).unwrap_or_default();
    assert_eq!(q("response_type"), "code");
    assert_eq!(q("client_id"), ADMIN_CLIENT_ID);
    assert_eq!(q("code_challenge_method"), "S256");
    assert_eq!(q("redirect_uri"), format!("{ORIGIN}{API_PREFIX}/auth/google/callback"));
    assert!(!q("nonce").is_empty() && q("code_challenge").len() >= 43);
    prepare_script(&rig, OWNER, &u);
    let r = rig.admin.handle(callback_req(&state, Some(&cstate), ADMIN_CODE));
    assert_eq!(r.status, 302, "{}", r.body);
    assert_eq!(header_all(&r, "Location"), vec!["/admin/"]);
    let cookies = header_all(&r, "Set-Cookie");
    let sess = cookies.iter().find(|c| c.starts_with("rlt_admin=")).expect("cookie phien");
    // C5 (ADR 26.9): cookie phien doi tu Strict sang Lax de dang nhap Google quay lai roi vao thang trang co phien.
    for flag in ["HttpOnly", "Secure", "SameSite=Lax", "Path=/admin", "Max-Age=28800"] {
        assert!(sess.contains(flag), "thieu {flag} trong {sess}");
    }
    // May chu da gui dung form len Google gia, kem code_verifier khop code_challenge (PKCE).
    let hits = rig.g.hits.lock().unwrap();
    assert_eq!(hits.len(), 1);
    let has = |k: &str| hits[0].iter().any(|(a, v)| a == k && !v.is_empty());
    assert!(has("code_verifier") && has("client_secret") && has("redirect_uri"));
    drop(hits);
    let token = cookie_value(&r, "rlt_admin").unwrap();
    let me = rig.admin.handle(Session { token, csrf: String::new() }.on(get("/me")));
    assert_eq!(me.status, 200);
    let v = json_of(&me);
    assert_eq!(v["email"], OWNER);
    assert_eq!(v["role"], "owner");
    assert_eq!(v["backend"], "simulated");
    assert_eq!(v["perms"].as_array().unwrap().len(), Perm::ALL.len());
    assert!(v["csrf_token"].as_str().unwrap().len() >= 32);
    assert!(v["server_time"].as_str().unwrap().ends_with('Z'));
    assert_eq!(count(&rig, "SELECT COUNT(*) FROM admin_audit_log WHERE action = 'admin.login' AND result = 'ok'"), 1);
}

#[test]
fn dang_nhap_state_sai_va_dung_lai_bi_tu_choi() {
    let rig = rig();
    let (state, cstate, u) = start_login(&rig);
    prepare_script(&rig, OWNER, &u);
    // Thieu cookie state hoac cookie khac state.
    assert_eq!(json_of(&rig.admin.handle(callback_req(&state, None, ADMIN_CODE)))["error"], "state_invalid");
    // Lan tren da dung het state (kể cả khi that bai) nen state nay het hieu luc.
    let (state2, _, u2) = start_login(&rig);
    prepare_script(&rig, OWNER, &u2);
    assert_eq!(json_of(&rig.admin.handle(callback_req(&state2, Some("khac"), ADMIN_CODE)))["error"], "state_invalid");
    let _ = (cstate,);
    // State tu nghĩ ra, chua tung cap.
    assert_eq!(json_of(&rig.admin.handle(callback_req("tu-nghi-ra", Some("tu-nghi-ra"), ADMIN_CODE)))["error"], "state_invalid");
    // State dung MOT LAN: dung lai sau thanh cong.
    let (s3, c3, u3) = start_login(&rig);
    prepare_script(&rig, OWNER, &u3);
    assert_eq!(rig.admin.handle(callback_req(&s3, Some(&c3), ADMIN_CODE)).status, 302);
    assert_eq!(json_of(&rig.admin.handle(callback_req(&s3, Some(&c3), ADMIN_CODE)))["error"], "state_invalid");
}

#[test]
fn dang_nhap_state_het_han_sau_5_phut() {
    let rig = rig();
    let (state, cstate, u) = start_login(&rig);
    rig.clock.advance(301);
    prepare_script(&rig, OWNER, &u);
    assert_eq!(json_of(&rig.admin.handle(callback_req(&state, Some(&cstate), ADMIN_CODE)))["error"], "state_invalid");
}

#[test]
fn dang_nhap_pkce_sai_hoac_code_sai_bi_google_tu_choi() {
    let rig = rig();
    let (state, cstate, u) = start_login(&rig);
    prepare_script(&rig, OWNER, &u);
    rig.g.script.lock().unwrap().challenge = "challenge-khac".into(); // Google gia thay sha256(verifier) khong khop
    let r = rig.admin.handle(callback_req(&state, Some(&cstate), ADMIN_CODE));
    assert_eq!((r.status, json_of(&r)["error"].as_str()), (401, Some("invalid_token")));
    let (state, cstate, u) = start_login(&rig);
    prepare_script(&rig, OWNER, &u);
    let r = rig.admin.handle(callback_req(&state, Some(&cstate), "code-sai"));
    assert_eq!((r.status, json_of(&r)["error"].as_str()), (401, Some("invalid_token")));
    // Thong bao loi khong lap lai code hay verifier.
    assert!(!r.body.contains("code-sai"));
    assert_eq!(count(&rig, "SELECT COUNT(*) FROM admin_session"), 0);
}

#[test]
fn dang_nhap_id_token_sai_aud_nonce_email_chua_xac_minh() {
    let rig = rig();
    let cases: Vec<(&str, Tweak, &str)> = vec![
        ("aud", Box::new(|r: &Rig| r.g.script.lock().unwrap().aud = Some(mock_google::claims("x", 0)["aud"].as_str().unwrap().to_string())), "invalid_token"),
        ("nonce", Box::new(|r: &Rig| r.g.script.lock().unwrap().nonce = "nonce-khac".into()), "nonce_invalid"),
        ("email", Box::new(|r: &Rig| r.g.script.lock().unwrap().email_verified = Some(false)), "email_unverified"),
    ];
    for (name, tweak, want) in cases {
        let (state, cstate, u) = start_login(&rig);
        prepare_script(&rig, OWNER, &u);
        tweak(&rig);
        let r = rig.admin.handle(callback_req(&state, Some(&cstate), ADMIN_CODE));
        assert_eq!(json_of(&r)["error"], want, "truong hop {name}: {}", r.body);
        assert_ne!(r.status, 302);
        rig.g.script.lock().unwrap().aud = None;
        rig.g.script.lock().unwrap().email_verified = None;
    }
    assert_eq!(count(&rig, "SELECT COUNT(*) FROM admin_session"), 0);
    assert!(count(&rig, "SELECT COUNT(*) FROM admin_login_failure WHERE scope = 'dashboard'") >= 2);
}

#[test]
fn dang_nhap_email_khong_trong_danh_sach_bi_403_va_ghi_that_bai() {
    let rig = rig();
    let r = login(&rig, "la@example.test").err().unwrap();
    assert_eq!((r.status, json_of(&r)["error"].as_str()), (403, Some("admin_not_allowed")));
    assert_eq!(count(&rig, "SELECT COUNT(*) FROM admin_login_failure WHERE code = 'admin_not_allowed'"), 1);
    assert_eq!(count(&rig, "SELECT COUNT(*) FROM admin_session"), 0);
}

#[test]
fn khoa_tam_theo_email_sau_5_lan_khong_theo_ip() {
    let rig = rig();
    for _ in 0..5 {
        assert_eq!(login(&rig, "la@example.test").err().unwrap().status, 403);
    }
    let r = login(&rig, "la@example.test").err().unwrap();
    assert_eq!((r.status, json_of(&r)["error"].as_str()), (429, Some("rate_limited")));
    assert!(header_all(&r, "Retry-After").len() == 1);
    // Email khac van dang nhap duoc: khoa theo email, khong phai theo nguon/IP.
    assert!(login(&rig, OWNER).is_ok());
    // Het thoi gian khoa thi thu lai duoc (van la 403 vi khong thuoc danh sach, khong con 429).
    rig.clock.advance(601);
    assert_eq!(login(&rig, "la@example.test").err().unwrap().status, 403);
}

#[test]
fn thieu_cau_hinh_google_thi_503() {
    let rig = rig();
    let mut cfg = rig.admin.cfg.clone();
    cfg.client_secret = None;
    let a = AdminService::new(rig.svc.clone(), cfg).unwrap();
    let r = a.handle(get("/auth/google/start"));
    assert_eq!((r.status, json_of(&r)["error"].as_str()), (503, Some("admin_unavailable")));
}

// ---------- phien ----------

#[test]
fn phien_het_han_tuyet_doi_va_khong_hoat_dong() {
    let rig = rig();
    let s = login(&rig, OWNER).unwrap();
    // Khong hoat dong 30 phut -> het han.
    rig.clock.advance(1799);
    assert_eq!(rig.admin.handle(s.on(get("/me"))).status, 200);
    rig.clock.advance(1801);
    let r = rig.admin.handle(s.on(get("/me")));
    assert_eq!((r.status, json_of(&r)["error"].as_str()), (401, Some("session_expired")));
    assert_eq!(count(&rig, "SELECT COUNT(*) FROM admin_session WHERE revoke_reason = 'idle'"), 1);
    // Tuyet doi 8 gio, du luon hoat dong.
    let s = login(&rig, OWNER).unwrap();
    for _ in 0..18 {
        rig.clock.advance(1700);
        let r = rig.admin.handle(s.on(get("/me")));
        if r.status != 200 {
            assert_eq!(json_of(&r)["error"], "session_expired");
            assert_eq!(count(&rig, "SELECT COUNT(*) FROM admin_session WHERE revoke_reason = 'absolute'"), 1);
            return;
        }
    }
    panic!("phien khong het han tuyet doi sau 8 gio");
}

#[test]
fn dang_xuat_thu_hoi_phien_va_ghi_audit() {
    let rig = rig();
    let s = login(&rig, OWNER).unwrap();
    let r = rig.admin.handle(s.write(post("/auth/logout")));
    assert_eq!(r.status, 200, "{}", r.body);
    assert!(header_all(&r, "Set-Cookie")[0].contains("Max-Age=0"));
    assert_eq!(json_of(&rig.admin.handle(s.on(get("/me"))))["error"], "session_expired");
    assert_eq!(count(&rig, "SELECT COUNT(*) FROM admin_session WHERE revoke_reason = 'logout'"), 1);
    assert_eq!(count(&rig, "SELECT COUNT(*) FROM admin_audit_log WHERE action = 'admin.logout'"), 1);
}

#[test]
fn nguoi_bi_go_khoi_danh_sach_bi_tu_choi_o_lan_goi_ke_tiep() {
    let rig = rig();
    let s = login(&rig, ADMIN).unwrap();
    assert_eq!(rig.admin.handle(s.on(get("/me"))).status, 200);
    std::thread::sleep(std::time::Duration::from_millis(1100)); // mtime co do phan giai 1 giay tren mot so he tep
    write_list(&rig.file, &format!(r#"{{"admins":[{{"email":"{OWNER}","role":"owner"}}]}}"#));
    let r = rig.admin.handle(s.on(get("/me")));
    assert_eq!((r.status, json_of(&r)["error"].as_str()), (401, Some("session_expired")));
    assert_eq!(count(&rig, "SELECT COUNT(*) FROM admin_session WHERE revoke_reason = 'admin_removed'"), 1);
}

#[test]
fn vai_doi_trong_tep_co_hieu_luc_ngay_o_lan_goi_ke_tiep() {
    let rig = rig();
    let s = login(&rig, ADMIN).unwrap();
    assert_eq!(json_of(&rig.admin.handle(s.on(get("/me"))))["role"], "admin");
    std::thread::sleep(std::time::Duration::from_millis(1100));
    write_list(&rig.file, &format!(r#"{{"admins":[{{"email":"{OWNER}","role":"owner"}},{{"email":"{ADMIN}","role":"viewer"}}]}}"#));
    assert_eq!(json_of(&rig.admin.handle(s.on(get("/me"))))["role"], "viewer");
}

#[test]
fn tep_danh_sach_hong_thi_moi_route_503() {
    let rig = rig();
    let s = login(&rig, OWNER).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    write_list(&rig.file, "khong phai json");
    for req in [get("/me"), get("/auth/google/start"), s.on(get("/me"))] {
        let r = rig.admin.handle(req);
        assert_eq!((r.status, json_of(&r)["error"].as_str()), (503, Some("admin_unavailable")));
    }
}

#[test]
fn authorization_bearer_cua_app_bi_bo_qua() {
    let rig = rig();
    let r = rig.admin.handle(get("/me")); // khong co cookie
    assert_eq!(r.status, 401);
    // Khong co duong nao de dua Bearer vao `AdminRequest`: truong khong ton tai. Kiem tra o muc HTTP trong `cong_tach_biet`.
}

// ---------- CSRF + Origin ----------

#[test]
fn csrf_va_origin() {
    let rig = rig();
    let s = login(&rig, OWNER).unwrap();
    // Thieu X-CSRF-Token.
    let mut r = post("/auth/logout");
    r.cookies.push(("rlt_admin".into(), s.token.clone()));
    let resp = rig.admin.handle(r);
    assert_eq!((resp.status, json_of(&resp)["error"].as_str()), (403, Some("csrf_invalid")));
    // Sai ma CSRF.
    let mut r = s.write(post("/auth/logout"));
    r.csrf = Some("sai".into());
    assert_eq!(json_of(&rig.admin.handle(r))["error"], "csrf_invalid");
    // Origin la.
    let mut r = s.write(post("/auth/logout"));
    r.origin = Some("https://ke-xau.example".into());
    assert_eq!(json_of(&rig.admin.handle(r))["error"], "csrf_invalid");
    // Khong co Origin.
    let mut r = s.write(post("/auth/logout"));
    r.origin = None;
    assert_eq!(json_of(&rig.admin.handle(r))["error"], "csrf_invalid");
    // Sec-Fetch-Site cross-site.
    let mut r = s.write(post("/auth/logout"));
    r.sec_fetch_site = Some("cross-site".into());
    assert_eq!(json_of(&rig.admin.handle(r))["error"], "csrf_invalid");
    // Phien van con (cac lan tren khong thu hoi).
    assert_eq!(rig.admin.handle(s.on(get("/me"))).status, 200);
    // Dung het thi dang xuat duoc.
    assert_eq!(rig.admin.handle(s.write(post("/auth/logout"))).status, 200);
}

#[test]
fn ma_csrf_cua_phien_khac_khong_dung_duoc() {
    let rig = rig();
    let a = login(&rig, OWNER).unwrap();
    let b = login(&rig, ADMIN).unwrap();
    let mut r = a.on(post("/auth/logout"));
    r.csrf = Some(b.csrf.clone());
    assert_eq!(json_of(&rig.admin.handle(r))["error"], "csrf_invalid");
}

// ---------- ma tran quyen 27 thao tac x 3 vai ----------

fn probe_session(rig: &Rig) -> [(Role, Session); 3] {
    [(Role::Owner, login(rig, OWNER).unwrap()), (Role::Admin, login(rig, ADMIN).unwrap()), (Role::Viewer, login(rig, VIEWER).unwrap())]
}

#[test]
fn ma_tran_quyen_27_x_3_sinh_tu_cung_bang_voi_route() {
    let rig = rig_with_probe();
    let sessions = probe_session(&rig);
    assert_eq!(OPERATIONS.len(), 27);
    let mut cells = 0;
    for op in OPERATIONS.iter() {
        for (role, s) in &sessions {
            let path = format!("/_op/{}", op.no);
            let req = if op.write { s.write(post(&path)) } else { s.on(get(&path)) };
            let resp = rig.admin.handle(req);
            let allowed = role.allows(op.perm);
            if allowed {
                assert_eq!(resp.status, 200, "thao tac {} vai {:?}: {}", op.name, role, resp.body);
            } else {
                assert_eq!(resp.status, 403, "thao tac {} vai {:?}", op.name, role);
                assert_eq!(json_of(&resp)["error"], "forbidden_role");
            }
            cells += 1;
        }
    }
    assert_eq!(cells, 81);
    // Ban do route that (khong chi route thu): moi route probe ung voi dung mot thao tac trong bang.
    let probe = operation_probe_routes();
    assert_eq!(probe.len(), 27);
    for (op, r) in OPERATIONS.iter().zip(probe.iter()) {
        assert_eq!(r.perm, PermSpec::Perm(op.perm));
        assert_eq!(r.kind == Kind::Write, op.write);
    }
    // Thao tac ghi bi tu choi vai de lai dong audit `denied`.
    assert!(count(&rig, "SELECT COUNT(*) FROM admin_audit_log WHERE result = 'denied'") > 0);
}

/// Route that (de dang nhap that) cong them 27 route thu cho moi thao tac.
fn rig_with_probe() -> Rig {
    let mut routes = admin_routes();
    routes.extend(operation_probe_routes());
    rig_with(Some(routes)).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn route_khong_co_quyen_thi_server_khong_khoi_dong() {
    let mut routes = admin_routes();
    routes.push(RouteDef { perm: PermSpec::Undeclared, code: "RX", method: "GET", pattern: "/x", ..routes[0] });
    let e = rig_with(Some(routes)).err().expect("phai that bai");
    assert!(e.contains("chua khai bao quyen"), "{e}");
}

#[test]
fn route_ghi_thieu_audit_thi_server_khong_khoi_dong() {
    let mut routes = admin_routes();
    routes.push(RouteDef { perm: PermSpec::Perm(Perm::AcctLock), kind: Kind::Write, audit: None, code: "RY", method: "POST", pattern: "/y", ..routes[0] });
    let e = rig_with(Some(routes)).err().expect("phai that bai");
    assert!(e.contains("thieu ma audit"), "{e}");
}

#[test]
fn route_la_tra_404_va_sai_phuong_thuc_tra_405() {
    let rig = rig();
    let s = login(&rig, OWNER).unwrap();
    assert_eq!(rig.admin.handle(s.on(get("/khong-co"))).status, 404);
    assert_eq!(rig.admin.handle(AdminRequest::new("GET", "/v1/lease")).status, 404);
    let mut r = AdminRequest::new("DELETE", &format!("{API_PREFIX}/me"));
    r.origin = Some(ORIGIN.into());
    assert_eq!(rig.admin.handle(s.write(r)).status, 405);
}

// ---------- tach cong 8787 / 8788 qua socket that ----------

fn raw(addr: std::net::SocketAddr, method: &str, path: &str, extra: &str) -> (u16, String, String) {
    let mut s = std::net::TcpStream::connect(addr).unwrap();
    let msg = format!("{method} {path} HTTP/1.1\r\nHost: x\r\n{extra}Content-Length: 0\r\nConnection: close\r\n\r\n");
    s.write_all(msg.as_bytes()).unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    let (head, body) = out.split_once("\r\n\r\n").unwrap_or((&out, ""));
    let status = head.split_whitespace().nth(1).unwrap().parse().unwrap();
    (status, head.to_string(), body.to_string())
}

#[test]
fn cong_tach_biet_8787_khong_phuc_vu_admin_va_8788_khong_phuc_vu_app() {
    let rig = rig();
    let app = rlt_account_server::http::serve(rig.svc.clone(), "127.0.0.1:0", None).unwrap();
    let dash = rlt_account_server::http::serve_admin(rig.admin.clone(), "127.0.0.1:0", None).unwrap();
    // 8787 (cong app): /admin/... la 404.
    for p in ["/admin/api/v1/me", "/admin/api/v1/auth/google/start", "/admin/"] {
        assert_eq!(raw(app.addr, "GET", p, "").0, 404, "{p} tren cong app");
    }
    // 8788 (cong dashboard): /v1/... la 404, ke ca /healthz-kieu duong dan cua app.
    for p in ["/v1/lease", "/v1/auth/google", "/healthz", "/v1/me"] {
        assert_eq!(raw(dash.addr, "GET", p, "").0, 404, "{p} tren cong dashboard");
    }
    // Dashboard tra 401 cho /me khong cookie, co day du header an toan, khong co CORS.
    let (st, head, body) = raw(dash.addr, "GET", "/admin/api/v1/me", "Origin: https://ke-xau.example\r\n");
    assert_eq!(st, 401);
    let lower = head.to_ascii_lowercase();
    for h in ["cache-control: no-store", "x-frame-options: deny", "referrer-policy: no-referrer", "content-security-policy:", "x-content-type-options: nosniff"] {
        assert!(lower.contains(h), "thieu {h}\n{head}");
    }
    assert!(!lower.contains("access-control-"), "khong duoc co CORS\n{head}");
    assert!(body.contains("session_expired") && body.contains("request_id"));
    // Bearer cua app khong duoc dashboard nhan: co token app hop le van chi la 401.
    let tok = "token-app-bat-ky";
    assert_eq!(raw(dash.addr, "GET", "/admin/api/v1/me", &format!("Authorization: Bearer {tok}\r\n")).0, 401);
}

#[test]
fn cong_dashboard_chi_nhan_loopback() {
    let rig = rig();
    let e = rlt_account_server::http::serve_admin(rig.admin.clone(), "0.0.0.0:0", None).err().expect("phai tu choi");
    assert_eq!(e.kind(), std::io::ErrorKind::InvalidInput);
    assert!(rlt_account_server::http::serve_admin(rig.admin.clone(), "ten-may:80", None).is_err());
}

#[test]
fn dang_nhap_day_du_qua_socket_va_cookie_dung_co() {
    let rig = rig();
    let dash = rlt_account_server::http::serve_admin(rig.admin.clone(), "127.0.0.1:0", None).unwrap();
    let (st, head, _) = raw(dash.addr, "GET", "/admin/api/v1/auth/google/start", "");
    assert_eq!(st, 302);
    let loc = head.lines().find_map(|l| l.strip_prefix("Location: ")).unwrap().trim().to_string();
    let u = url::Url::parse(&loc).unwrap();
    let state = u.query_pairs().find(|(a, _)| a == "state").unwrap().1.into_owned();
    prepare_script(&rig, OWNER, &u);
    let (st, head, _) = raw(dash.addr, "GET", &format!("/admin/api/v1/auth/google/callback?code={ADMIN_CODE}&state={state}"), &format!("Cookie: rlt_admin_st={state}\r\n"));
    assert_eq!(st, 302, "{head}");
    let sess = head.lines().find(|l| l.starts_with("Set-Cookie: rlt_admin=")).expect("cookie phien");
    for f in ["HttpOnly", "Secure", "SameSite=Lax", "Path=/admin"] {
        assert!(sess.contains(f), "{sess}");
    }
    let token = sess["Set-Cookie: rlt_admin=".len()..].split(';').next().unwrap().to_string();
    let (st, _, body) = raw(dash.addr, "GET", "/admin/api/v1/me", &format!("Cookie: rlt_admin={token}\r\n"));
    assert_eq!(st, 200);
    assert!(body.contains(OWNER));
}

// ---------- bi mat khong ro ri ----------

#[test]
fn khong_ro_ri_bi_mat_oauth_code_hay_verifier() {
    let rig = rig();
    let (state, cstate, u) = start_login(&rig);
    prepare_script(&rig, OWNER, &u);
    let mut bodies = String::new();
    let bad = rig.admin.handle(callback_req(&state, Some(&cstate), "code-sai-123"));
    bodies.push_str(&bad.body);
    let s = login(&rig, OWNER).unwrap();
    bodies.push_str(&rig.admin.handle(s.on(get("/me"))).body);
    for needle in [ADMIN_SECRET, "code-sai-123", ADMIN_CODE] {
        assert!(!bodies.contains(needle), "ro ri {needle}");
    }
    let dump = rig.svc.with_db(|c| {
        let mut out = String::new();
        for t in ["admin_user", "admin_session", "admin_audit_log", "admin_login_failure", "admin_login_throttle"] {
            let mut st = c.prepare(&format!("SELECT * FROM {t}")).unwrap();
            let n = st.column_count();
            let mut rows = st.query([]).unwrap();
            while let Some(r) = rows.next().unwrap() {
                for i in 0..n {
                    let v: rusqlite::types::Value = r.get(i).unwrap();
                    out.push_str(&format!("{v:?}|"));
                }
            }
        }
        out
    });
    assert!(!dump.contains(&s.token), "token phien khong duoc luu ban ro");
    assert!(!dump.contains(&s.csrf), "ma CSRF khong duoc luu ban ro");
    assert!(!dump.contains(ADMIN_SECRET));
    let dbg = format!("{:?}", rig.admin.cfg);
    assert!(!dbg.contains(ADMIN_SECRET), "Debug cua AdminConfig lo bi mat");
}

#[test]
fn dang_nhap_tao_dong_nhat_ky_va_chi_co_dung_mot_phien_hoat_dong_moi_lan() {
    let rig = rig();
    let _ = login(&rig, OWNER).unwrap();
    let _ = login(&rig, ADMIN).unwrap();
    assert_eq!(count(&rig, "SELECT COUNT(*) FROM admin_session WHERE revoked_at IS NULL"), 2);
    assert_eq!(count(&rig, "SELECT COUNT(*) FROM admin_audit_log WHERE action = 'admin.login'"), 2);
}

// ---------- tien (ADR 25.4) duoc kiem rieng o module money; day chi la khoa kiem tra chuoi ----------

#[test]
fn tien_vong_tron_micro_usd() {
    for v in [0i64, 1, 999_999, 123_456_789] {
        assert_eq!(usd_to_micro(&micro_to_usd(v)).unwrap(), v, "vong tron {v}");
    }
}

/// ADR 25.4: moi phep doi micro <-> USD nam o `src/admin/money.rs`; cac tep khac trong `src/admin/` khong duoc nhan/chia 1_000_000.
#[test]
fn khong_co_phep_doi_tien_ngoai_module_money() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/admin");
    let mut scanned = 0;
    for e in std::fs::read_dir(&dir).unwrap() {
        let p = e.unwrap().path();
        if p.extension().and_then(|x| x.to_str()) != Some("rs") || p.file_name().unwrap() == "money.rs" {
            continue;
        }
        let text = std::fs::read_to_string(&p).unwrap();
        for pat in ["1_000_000", "1000000", "1e6", "1_000_000.0", "as f64", "f64"] {
            assert!(!text.contains(pat), "{} chua `{pat}`: phep doi tien phai nam trong money.rs", p.display());
        }
        scanned += 1;
    }
    assert!(scanned >= 6, "chi quet duoc {scanned} tep");
}

// ---------- chon owner dau tien bang CLI ----------

#[test]
fn cli_admin_init_owner_tao_tep_600_mot_owner_va_khong_ghi_de() {
    let dir = std::env::temp_dir().join(format!("rlt-admin-cli-{}-{}", std::process::id(), rlt_account_server::util::random_hex::<4>()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("admins.json");
    let exe = env!("CARGO_BIN_EXE_rlt-account-server");
    let run = |email: &str| std::process::Command::new(exe).args(["admin-init-owner", email]).env("RLT_ADMIN_USERS_FILE", &file).output().unwrap();
    let o = run("Chu.Nha+x@Gmail.com");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
    }
    let list = rlt_account_server::admin::adminlist::load(&file).unwrap();
    assert_eq!(list.admins, vec![("chunha@gmail.com".to_string(), Role::Owner)]);
    // Lan 2 khong ghi de.
    let o2 = run("khac@example.test");
    assert!(!o2.status.success());
    assert_eq!(rlt_account_server::admin::adminlist::load(&file).unwrap(), list);
    // Email sai, thieu tham so, thieu bien moi truong.
    let _ = std::fs::remove_file(&file);
    assert!(!run("khong-phai-email").status.success());
    assert!(!std::process::Command::new(exe).args(["admin-init-owner"]).env("RLT_ADMIN_USERS_FILE", &file).output().unwrap().status.success());
    assert!(!std::process::Command::new(exe).args(["admin-init-owner", "a@b.test"]).env_remove("RLT_ADMIN_USERS_FILE").output().unwrap().status.success());
    assert!(!file.exists());
}

// ---------- giao dien tinh (M2) ----------

#[test]
fn giao_dien_tinh_phuc_vu_tu_cong_admin_voi_csp_rieng_va_khong_can_phien() {
    let rig = rig();
    let dash = rlt_account_server::http::serve_admin(rig.admin.clone(), "127.0.0.1:0", None).unwrap();
    // Trang chinh: 200, HTML, CSP rieng cua giao dien (chi style duoc noi tuyen).
    let (st, head, body) = raw(dash.addr, "GET", "/admin/", "");
    assert_eq!(st, 200, "{head}");
    let lower = head.to_ascii_lowercase();
    assert!(lower.contains("content-type: text/html; charset=utf-8"), "{head}");
    assert!(lower.contains("style-src 'self' 'unsafe-inline'"), "CSP giao dien phai cho style noi tuyen\n{head}");
    // Script va ket noi chi tu chinh cong nay (default-src 'self', khong co unsafe-inline/unsafe-eval cho script), khong nhung vao khung ngoai.
    assert!(lower.contains("default-src 'self'") && lower.contains("frame-ancestors 'none'"), "{head}");
    assert!(!lower.contains("script-src") && !lower.contains("unsafe-eval") && lower.matches("'unsafe-inline'").count() == 1, "chi style duoc unsafe-inline\n{head}");
    assert!(lower.contains("cache-control: no-store") && lower.contains("x-frame-options: deny") && lower.contains("x-content-type-options: nosniff"), "{head}");
    assert!(!lower.contains("access-control-") && !lower.contains("set-cookie"), "{head}");
    assert!(body.contains("live.js") && !body.contains("boot.js") && !body.contains("mockbar"), "trang chinh phai nap live.js, khong con thanh mockup");
    // Chua dang nhap van lay duoc ma giao dien (de hien man dang nhap); du lieu van phai co phien.
    assert_eq!(raw(dash.addr, "GET", "/admin/api/v1/overview", "").0, 401);
    // /admin (khong gach cheo) chuyen ve /admin/.
    let (st, head, _) = raw(dash.addr, "GET", "/admin", "");
    assert_eq!(st, 302);
    assert!(head.contains("Location: /admin/") || head.contains("location: /admin/"), "{head}");
    // Moi tep JS/CSS co dung kieu noi dung.
    for (p, ct) in [("/admin/live.js", "text/javascript"), ("/admin/core.js", "text/javascript"), ("/admin/style.css", "text/css"), ("/admin/fonts.css", "text/css")] {
        let (st, head, body) = raw(dash.addr, "GET", p, "");
        assert_eq!(st, 200, "{p}");
        assert!(head.to_ascii_lowercase().contains(&format!("content-type: {ct}")), "{p}\n{head}");
        assert!(!body.is_empty(), "{p} rong");
    }
    // Ghi vao tep tinh: 405. Tep khong co: 404. Duong thoat thu muc: khong bao gio ra tep.
    assert_eq!(raw(dash.addr, "POST", "/admin/live.js", "").0, 405);
    for p in ["/admin/khong-co.js", "/admin/../Cargo.toml", "/admin/%2e%2e/Cargo.toml", "/admin//etc/passwd", "/admin/fonts/../live.js/x", "/admin/boot.js", "/admin/dashboard.html"] {
        assert_eq!(raw(dash.addr, "GET", p, "").0, 404, "{p}");
    }
    // Cong app khong phuc vu giao dien.
    let app = rlt_account_server::http::serve(rig.svc.clone(), "127.0.0.1:0", None).unwrap();
    for p in ["/admin/", "/admin/live.js", "/admin/index.html"] {
        assert_eq!(raw(app.addr, "GET", p, "").0, 404, "{p} tren cong app");
    }
}

#[test]
fn giao_dien_tinh_moi_tep_co_trong_bang_va_font_dung_kieu() {
    use rlt_account_server::admin::ui::ASSETS;
    let rig = rig();
    assert!(ASSETS.len() >= 30);
    for a in ASSETS {
        let key = if a.path == "index.html" { "/admin/".to_string() } else { format!("/admin/{}", a.path) };
        let r = rig.admin.handle(AdminRequest::new("GET", &key));
        assert_eq!(r.status, 200, "{key}");
        assert_eq!(r.content_type, a.mime, "{key}");
        assert_eq!(r.static_body.map(|b| b.len()), Some(a.bytes.len()), "{key}");
        assert!(!a.bytes.is_empty(), "{key} rong");
        if a.path.ends_with(".woff2") {
            assert_eq!(a.mime, "font/woff2");
            assert_eq!(&a.bytes[..4], b"wOF2", "{key} khong phai woff2");
        }
    }
    // Moi <script src> va <link href> cua trang chinh deu co trong bang tai nguyen.
    let html = std::str::from_utf8(ASSETS.iter().find(|a| a.path == "index.html").unwrap().bytes).unwrap();
    for needle in ["src=\"", "href=\""] {
        for part in html.split(needle).skip(1) {
            let target = part.split('"').next().unwrap();
            if target.starts_with('#') {
                continue;
            }
            assert!(ASSETS.iter().any(|a| a.path == target), "index.html tro toi {target} nhung khong co trong bang");
        }
    }
}

#[test]
fn giao_dien_tinh_chi_goi_api_quan_tri_gui_csrf_va_chan_thao_tac_m4_m5() {
    use rlt_account_server::admin::ui::ASSETS;
    let live = std::str::from_utf8(ASSETS.iter().find(|a| a.path == "live.js").unwrap().bytes).unwrap();
    // Chi goi API quan tri (/admin/api/v1), khong goi cong app, khong dung CF-Connecting-IP.
    assert!(live.contains("/admin/api/v1"));
    assert!(!live.contains("/v1/lease") && !live.contains("8787") && !live.to_ascii_lowercase().contains("cf-connecting-ip"));
    // M3: thao tac ghi goi API that kem X-CSRF-Token; thao tac chua noi (neu con) bi vo hieu thanh thong bao.
    assert!(live.contains("x-csrf-token") && live.contains("csrf_token"));
    assert!(live.contains("Object.keys(R.A)") && live.contains("chưa nối với máy chủ"));
    for act in ["lease.terminate", "account.lock", "session.revoke", "sessions.revoke_all", "pause.12", "pause.3", "resume", "budget.edit", "blocked.on", "blocked.off", "allow.add", "allow.remove", "quota.override", "quota.clear", "audit.export", "usage.adjust", "quota.default", "version.edit", "feature.toggle", "rev.price", "rev.add", "rev.void", "rule.edit", "alert.snooze", "recipient.add", "recipient.remove", "alert.test", "antispam.edit"] {
        assert!(live.contains(&format!("realAction('{act}'")), "thieu thao tac ghi that: {act}");
    }
    assert!(live.contains("REAL['rule.toggle'] = true"), "thieu thao tac ghi that: rule.toggle");
    // Khong con thao tac nao dung thong bao "chi doc o M2".
    assert!(!live.contains("giao diện chỉ đọc"));
    // Khong con ma dat lai du lieu mau hay thanh mockup.
    assert!(!live.contains("mockBar(") && !live.contains("RLT_SEED.fresh"));
}
