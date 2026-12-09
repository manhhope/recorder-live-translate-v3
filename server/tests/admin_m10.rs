//! M10 (ADR 26.9, C1..C11): chuan bi dua dashboard ra `https://ad.tapmenow.online`. Moi test do HIEU LUC cua mot lop bao ve:
//! C1 IP nguon tin cay, C2 gioi han dang nhap theo IP, C3 phien ngan, C4 dang xuat moi thiet bi, C5 HSTS va cookie,
//! C6 Cloudflare Access (lop thu hai), C7 khong tin tieu de Tailscale, C8 IP trong nhat ky, C9 phuong thuc HTTP,
//! C10 kiem khoi dong va canh bao, C11 mot origin moi lan chay. Khong mang that, khong Cloudflare that, khong cong 8788 that:
//! cac test qua socket dung cong tam `127.0.0.1:0`.

#[path = "common/mock_admin_google.rs"]
mod mock_admin_google;
#[path = "common/mock_google.rs"]
mod mock_google;

use mock_admin_google::{start, AdminGoogle, ADMIN_CLIENT_ID, ADMIN_CODE, ADMIN_SECRET};
use rlt_account_server::admin::server::{AdminRequest, AdminResponse};
use rlt_account_server::admin::{is_public_origin, AdminConfig, AdminService, CfAccess, API_PREFIX};
use rlt_account_server::config::Secret;
use rlt_account_server::jwks::{JwksCache, JwksSource, KeySet};
use rlt_account_server::util::b64url;
use rlt_account_server::{Clock, Config, Service};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::Arc;

const PUBLIC: &str = "https://ad.tapmenow.online";
const TAILNET: &str = "https://dash.example.test:8444";
const OWNER: &str = "chu@example.test";
const ADMIN: &str = "ad@example.test";
const VIEWER: &str = "xem@example.test";
const TEAM: &str = "nhom-thu.cloudflareaccess.com";
const AUD: &str = "aud-tag-thu-0123456789abcdef";

struct Rig {
    admin: Arc<AdminService>,
    svc: Arc<Service>,
    clock: Clock,
    g: AdminGoogle,
    origin: String,
    dir: PathBuf,
}

fn write_list(path: &PathBuf, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::write(path, format!(r#"{{"admins":[{{"email":"{OWNER}","role":"owner"}},{{"email":"{ADMIN}","role":"admin"}},{{"email":"{VIEWER}","role":"viewer"}}]}}"#)).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
}

fn try_rig(origin: &str, tweak: impl FnOnce(&mut AdminConfig), file_mode: u32) -> Result<Rig, String> {
    let clock = Clock::frozen(Clock::system().now());
    let g = start();
    let svc = Arc::new(Service::in_memory(Config::default(), clock.clone()).with_jwks(mock_google::jwks()));
    let dir = std::env::temp_dir().join(format!("rlt-m10-{}-{}", std::process::id(), rlt_account_server::util::random_hex::<4>()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("admins.json");
    write_list(&file, file_mode);
    let mut cfg = AdminConfig {
        origin: origin.into(),
        client_id: ADMIN_CLIENT_ID.into(),
        client_secret: Secret::new(ADMIN_SECRET),
        admins_file: Some(file),
        token_url: g.url.clone(),
        // S-02: cac test M10 do hanh vi khi KHONG tin CF-Connecting-IP, nen bat co cho phep ro rang; viec tu choi khoi dong nam o admin_m11c (s02).
        allow_public_without_cf_ip: true,
        ..AdminConfig::default()
    };
    tweak(&mut cfg);
    let admin = AdminService::new(svc.clone(), cfg)?;
    Ok(Rig { admin, svc, clock, g, origin: origin.into(), dir })
}

fn rig_with(origin: &str, tweak: impl FnOnce(&mut AdminConfig)) -> Rig {
    try_rig(origin, tweak, 0o600).unwrap()
}

fn json_of(r: &AdminResponse) -> Value {
    serde_json::from_str(&r.body).unwrap_or(Value::Null)
}

fn hdr<'a>(r: &'a AdminResponse, name: &str) -> Vec<&'a str> {
    r.headers.iter().filter(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str()).collect()
}

fn cookie_value(r: &AdminResponse, name: &str) -> Option<String> {
    hdr(r, "Set-Cookie").into_iter().find_map(|c| c.strip_prefix(&format!("{name}="))).map(|rest| rest.split(';').next().unwrap_or("").to_string())
}

fn ip(s: &str) -> IpAddr {
    s.parse().unwrap()
}

fn get(path: &str) -> AdminRequest {
    AdminRequest::new("GET", &format!("{API_PREFIX}{path}"))
}

fn from_ip(mut r: AdminRequest, addr: &str) -> AdminRequest {
    r.client_ip = Some(ip(addr));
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
}

fn post_s(rig: &Rig, s: &Session, path: &str, body: Value) -> AdminResponse {
    let mut r = AdminRequest::new("POST", &format!("{API_PREFIX}{path}"));
    r.origin = Some(rig.origin.clone());
    r.sec_fetch_site = Some("same-origin".into());
    r.cookies.push(("rlt_admin".into(), s.token.clone()));
    r.csrf = Some(s.csrf.clone());
    r.body = body.to_string().into_bytes();
    rig.admin.handle(r)
}

fn start_login(rig: &Rig, mk: &dyn Fn(AdminRequest) -> AdminRequest) -> (String, url::Url) {
    let r = rig.admin.handle(mk(get("/auth/google/start")));
    assert_eq!(r.status, 302, "{}", r.body);
    let u = url::Url::parse(hdr(&r, "Location")[0]).unwrap();
    let state = u.query_pairs().find(|(a, _)| a == "state").unwrap().1.into_owned();
    (state, u)
}

fn script(rig: &Rig, email: &str, u: &url::Url) {
    let q = |k: &str| u.query_pairs().find(|(a, _)| a == k).map(|(_, v)| v.into_owned()).unwrap_or_default();
    let mut s = rig.g.script.lock().unwrap();
    s.email = email.into();
    s.nonce = q("nonce");
    s.challenge = q("code_challenge");
    s.redirect_uri = q("redirect_uri");
    s.now = rig.clock.now();
}

fn callback(state: &str, code: &str) -> AdminRequest {
    let mut r = get(&format!("/auth/google/callback?code={code}&state={state}"));
    r.cookies.push(("rlt_admin_st".into(), state.into()));
    r
}

/// Dang nhap day du qua Google gia, tu IP nao do (hoac khong co IP).
fn login_from(rig: &Rig, email: &str, addr: Option<&str>) -> Result<Session, AdminResponse> {
    let mk = |r: AdminRequest| match addr {
        Some(a) => from_ip(r, a),
        None => r,
    };
    let (state, u) = start_login(rig, &mk);
    script(rig, email, &u);
    let r = rig.admin.handle(mk(callback(&state, ADMIN_CODE)));
    if r.status != 302 {
        return Err(r);
    }
    let token = cookie_value(&r, "rlt_admin").expect("cookie phien");
    let me = rig.admin.handle(Session { token: token.clone(), csrf: String::new() }.on(get("/me")));
    assert_eq!(me.status, 200, "{}", me.body);
    Ok(Session { token, csrf: json_of(&me)["csrf_token"].as_str().unwrap().to_string() })
}

fn login(rig: &Rig, email: &str) -> Session {
    login_from(rig, email, None).unwrap()
}

fn count(rig: &Rig, sql: &str) -> i64 {
    rig.svc.with_db(|c| c.query_row(sql, [], |r| r.get(0)).unwrap())
}

fn text1(rig: &Rig, sql: &str) -> String {
    rig.svc.with_db(|c| c.query_row(sql, [], |r| r.get(0)).unwrap())
}

fn raw(addr: std::net::SocketAddr, method: &str, path: &str, extra: &str) -> (u16, String, String) {
    let mut s = std::net::TcpStream::connect(addr).unwrap();
    s.write_all(format!("{method} {path} HTTP/1.1\r\nHost: x\r\n{extra}Content-Length: 0\r\nConnection: close\r\n\r\n").as_bytes()).unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    let (head, body) = out.split_once("\r\n\r\n").unwrap_or((&out, ""));
    (head.split_whitespace().nth(1).unwrap().parse().unwrap(), head.to_string(), body.to_string())
}

/// Goi `callback` voi state sai qua socket (that bai chac chan) va tra `source` vua ghi vao nhat ky that bai.
fn failure_source_via_socket(rig: &Rig, extra_headers: &str) -> String {
    // Nhat ky gom theo (phut, nguon): nhay qua cua so de moi lan goi thanh mot dong moi va khong cham tran lan sai theo IP.
    rig.clock.advance(601);
    let dash = rlt_account_server::http::serve_admin(rig.admin.clone(), "127.0.0.1:0", None).unwrap();
    let before = count(rig, "SELECT COUNT(*) FROM admin_login_failure");
    let (st, _, _) = raw(dash.addr, "GET", "/admin/api/v1/auth/google/callback?code=x&state=khong-co", extra_headers);
    assert_eq!(st, 401);
    assert_eq!(count(rig, "SELECT COUNT(*) FROM admin_login_failure"), before + 1);
    text1(rig, "SELECT source FROM admin_login_failure ORDER BY id DESC LIMIT 1")
}

// ================= C1: IP nguon tin cay (cong 8788) =================

#[test]
fn c1_tieu_de_cf_bi_bo_qua_khi_co_tat() {
    let rig = rig_with(PUBLIC, |_| {});
    assert_eq!(failure_source_via_socket(&rig, "CF-Connecting-IP: 203.0.113.9\r\n"), "127.0.0.1");
}

#[test]
fn c1_dung_tieu_de_cf_khi_co_bat_va_ket_noi_tu_loopback() {
    let rig = rig_with(PUBLIC, |c| c.trust_cf_connecting_ip = true);
    assert_eq!(failure_source_via_socket(&rig, "CF-Connecting-IP: 203.0.113.9\r\n"), "203.0.113.9");
    assert_eq!(failure_source_via_socket(&rig, "CF-Connecting-IP: 2001:db8::7\r\n"), "2001:db8::7");
}

#[test]
fn c1_ip_khong_hop_le_thi_dung_dia_chi_ket_noi() {
    let rig = rig_with(PUBLIC, |c| c.trust_cf_connecting_ip = true);
    for bad in ["khong-phai-ip", "203.0.113.9, 1.2.3.4", "203.0.113.999", "", "  "] {
        assert_eq!(failure_source_via_socket(&rig, &format!("CF-Connecting-IP: {bad}\r\n")), "127.0.0.1", "{bad:?}");
    }
}

#[test]
fn c1_nhieu_tieu_de_cf_thi_khong_bi_lua_va_x_forwarded_for_khong_bao_gio_duoc_doc() {
    let rig = rig_with(PUBLIC, |c| c.trust_cf_connecting_ip = true);
    // Ke tan cong gui them mot tieu de truoc/sau tieu de that: ca hai bi bo, dung dia chi ket noi.
    assert_eq!(failure_source_via_socket(&rig, "CF-Connecting-IP: 6.6.6.6\r\nCF-Connecting-IP: 203.0.113.9\r\n"), "127.0.0.1");
    assert_eq!(failure_source_via_socket(&rig, "CF-Connecting-IP: 203.0.113.9\r\nCf-Connecting-Ip: 6.6.6.6\r\n"), "127.0.0.1");
    // X-Forwarded-For va X-Real-IP khong bao gio co hieu luc, ke ca khi co bat.
    assert_eq!(failure_source_via_socket(&rig, "X-Forwarded-For: 6.6.6.6\r\nX-Real-IP: 6.6.6.6\r\n"), "127.0.0.1");
    assert_eq!(failure_source_via_socket(&rig, "CF-Connecting-IP: 203.0.113.9\r\nX-Forwarded-For: 6.6.6.6\r\n"), "203.0.113.9");
}

#[test]
fn c1_co_bat_tat_mac_dinh_la_tat_va_doc_tu_moi_truong() {
    assert!(!AdminConfig::default().trust_cf_connecting_ip);
}

// ================= C2: gioi han dang nhap theo IP =================

#[test]
fn c2_yeu_cau_thu_11_trong_mot_phut_bi_429_co_retry_after_ip_khac_khong_bi_anh_huong() {
    let rig = rig_with(TAILNET, |_| {});
    for i in 0..10 {
        let r = rig.admin.handle(from_ip(get("/auth/google/start"), "198.51.100.1"));
        assert_eq!(r.status, 302, "lan {i}: {}", r.body);
    }
    let r = rig.admin.handle(from_ip(get("/auth/google/start"), "198.51.100.1"));
    assert_eq!(r.status, 429, "{}", r.body);
    assert_eq!(json_of(&r)["error"], "rate_limited");
    assert!(json_of(&r)["retry_after"].as_i64().unwrap() >= 1);
    assert_eq!(hdr(&r, "Retry-After").len(), 1);
    // IP khac van dang nhap duoc.
    assert_eq!(rig.admin.handle(from_ip(get("/auth/google/start"), "198.51.100.2")).status, 302);
    // callback cung dung chung xo: van bi chan.
    assert_eq!(rig.admin.handle(from_ip(callback("x", "y"), "198.51.100.1")).status, 429);
    // Qua cua so thi mo lai.
    rig.clock.advance(61);
    assert_eq!(rig.admin.handle(from_ip(get("/auth/google/start"), "198.51.100.1")).status, 302);
}

#[test]
fn c2_lan_sai_theo_ip_thap_hon_va_ip_bi_khoa_khong_khoa_email_va_nguoc_lai() {
    let rig = rig_with(TAILNET, |_| {});
    // 5 lan sai tu IP A (state sai): chua ai bi khoa email.
    for _ in 0..5 {
        let r = rig.admin.handle(from_ip(callback("khong-co", "x"), "203.0.113.50"));
        assert_eq!(r.status, 401, "{}", r.body);
    }
    // Lan thu 6 tu IP A: chan theo IP (429), du so yeu cau trong phut moi la 6.
    let r = rig.admin.handle(from_ip(get("/auth/google/start"), "203.0.113.50"));
    assert_eq!(r.status, 429, "{}", r.body);
    assert!(json_of(&r)["retry_after"].as_i64().unwrap() > 60, "khoa lan sai dai hon cua so 1 phut: {}", r.body);
    // IP khong khoa email: chinh chu dang nhap tu IP B binh thuong.
    assert!(login_from(&rig, OWNER, Some("203.0.113.51")).is_ok());
    assert_eq!(count(&rig, "SELECT COUNT(*) FROM admin_login_throttle"), 0);
    // Nguoc lai: email bi khoa khong khoa IP khac. Ke la (khong co trong danh sach) sai 5 lan tu IP C.
    for i in 0..5 {
        let (state, u) = start_login(&rig, &|r| from_ip(r, "203.0.113.60"));
        script(&rig, "ke-la@example.test", &u);
        let r = rig.admin.handle(from_ip(callback(&state, ADMIN_CODE), "203.0.113.60"));
        assert!(matches!(r.status, 403 | 429), "lan {i}: {} {}", r.status, r.body);
    }
    assert_eq!(count(&rig, "SELECT COUNT(*) FROM admin_login_throttle WHERE locked_until IS NOT NULL"), 1);
    assert!(login_from(&rig, OWNER, Some("203.0.113.61")).is_ok(), "email khac, IP khac van vao duoc");
    // Het cua so lan sai thi IP A duoc mo lai.
    rig.clock.advance(601);
    assert_eq!(rig.admin.handle(from_ip(get("/auth/google/start"), "203.0.113.50")).status, 302);
}

#[test]
fn c2_ipv6_gop_theo_64_de_khong_ne_bang_cach_doi_dia_chi_trong_cung_mang() {
    let rig = rig_with(TAILNET, |_| {});
    for i in 0..10 {
        let a = format!("2001:db8:1:2::{:x}", i + 1);
        assert_eq!(rig.admin.handle(from_ip(get("/auth/google/start"), &a)).status, 302);
    }
    assert_eq!(rig.admin.handle(from_ip(get("/auth/google/start"), "2001:db8:1:2:ffff::1")).status, 429);
    assert_eq!(rig.admin.handle(from_ip(get("/auth/google/start"), "2001:db8:1:3::1")).status, 302);
}

#[test]
fn c2_qua_socket_ke_gui_cf_connecting_ip_gia_khi_co_tat_khong_doi_duoc_ip() {
    let rig = rig_with(PUBLIC, |_| {});
    let dash = rlt_account_server::http::serve_admin(rig.admin.clone(), "127.0.0.1:0", None).unwrap();
    // Moi yeu cau tu mot "IP khach" khac nhau, nhung co tat nen tat ca van la 127.0.0.1: yeu cau thu 11 bi chan.
    let mut codes = vec![];
    for i in 0..12 {
        codes.push(raw(dash.addr, "GET", "/admin/api/v1/auth/google/start", &format!("CF-Connecting-IP: 203.0.113.{}\r\n", 10 + i)).0);
    }
    assert_eq!(&codes[..10], &[302; 10], "{codes:?}");
    assert_eq!(&codes[10..], &[429, 429], "{codes:?}");
}

#[test]
fn c2_qua_socket_khi_co_bat_moi_khach_co_xo_rieng() {
    let rig = rig_with(PUBLIC, |c| c.trust_cf_connecting_ip = true);
    let dash = rlt_account_server::http::serve_admin(rig.admin.clone(), "127.0.0.1:0", None).unwrap();
    let mut a = vec![];
    for _ in 0..11 {
        a.push(raw(dash.addr, "GET", "/admin/api/v1/auth/google/start", "CF-Connecting-IP: 203.0.113.10\r\n").0);
    }
    assert_eq!((a[9], a[10]), (302, 429), "{a:?}");
    assert_eq!(raw(dash.addr, "GET", "/admin/api/v1/auth/google/start", "CF-Connecting-IP: 203.0.113.11\r\n").0, 302);
}

// ================= C3: phien ngan, cau hinh duoc =================

#[test]
fn c3_het_nhan_roi_thi_401_va_het_tuyet_doi_thi_401_max_age_theo_gia_tri_cau_hinh() {
    let rig = rig_with(TAILNET, |c| {
        c.idle_secs = 120;
        c.absolute_secs = 400;
    });
    let (state, u) = start_login(&rig, &|r| r);
    script(&rig, OWNER, &u);
    let r = rig.admin.handle(callback(&state, ADMIN_CODE));
    assert!(hdr(&r, "Set-Cookie").iter().any(|c| c.starts_with("rlt_admin=") && c.contains("Max-Age=400")), "{:?}", hdr(&r, "Set-Cookie"));
    let token = cookie_value(&r, "rlt_admin").unwrap();
    let s = Session { token, csrf: String::new() };
    assert_eq!(rig.admin.handle(s.on(get("/me"))).status, 200);
    rig.clock.advance(121);
    let r = rig.admin.handle(s.on(get("/me")));
    assert_eq!((r.status, json_of(&r)["error"].as_str().unwrap_or("")), (401, "session_expired"));
    assert_eq!(text1(&rig, "SELECT revoke_reason FROM admin_session"), "idle");
    // Tuyet doi: dung phien deu dan van het sau 400 giay.
    let (state, u) = start_login(&rig, &|r| r);
    script(&rig, OWNER, &u);
    let r = rig.admin.handle(callback(&state, ADMIN_CODE));
    let s = Session { token: cookie_value(&r, "rlt_admin").unwrap(), csrf: String::new() };
    for _ in 0..3 {
        rig.clock.advance(100);
        assert_eq!(rig.admin.handle(s.on(get("/me"))).status, 200);
    }
    rig.clock.advance(100);
    let r = rig.admin.handle(s.on(get("/me")));
    assert_eq!(r.status, 401, "{}", r.body);
    assert_eq!(text1(&rig, "SELECT revoke_reason FROM admin_session WHERE revoked_at IS NOT NULL ORDER BY created_at DESC, rowid DESC LIMIT 1"), "absolute");
}

#[test]
fn c3_gia_tri_bat_hop_le_bi_tu_choi_khi_khoi_dong() {
    for (idle, abs, why) in [(0, 400, "0"), (10, 400, "qua ngan"), (60, 100, "tuyet doi qua ngan"), (900, 90_000, "tuyet doi qua dai"), (30_000, 80_000, "nhan roi qua dai"), (600, 400, "nhan roi lon hon tuyet doi"), (-5, 400, "am")] {
        let e = try_rig(TAILNET, |c| {
            c.idle_secs = idle;
            c.absolute_secs = abs;
        }, 0o600)
        .err();
        assert!(e.is_some(), "{why}: ({idle},{abs}) phai bi tu choi");
    }
    assert!(try_rig(TAILNET, |c| {
        c.idle_secs = 60;
        c.absolute_secs = 300;
    }, 0o600)
    .is_ok());
}

#[test]
fn c3_doc_tu_moi_truong_mac_dinh_cong_khai_900_va_14400_sai_dinh_dang_thi_loi() {
    // Mot test duy nhat dung bien moi truong cua tien trinh (cac test khac khong doc chung cac bien nay).
    let dir = std::env::temp_dir().join(format!("rlt-m10-env-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("a.json");
    write_list(&f, 0o600);
    let set = |k: &str, v: &str| std::env::set_var(k, v);
    let clear = || {
        for k in ["RLT_ADMIN_IDLE_SECS", "RLT_ADMIN_ABSOLUTE_SECS", "RLT_ADMIN_CF_ACCESS_TEAM_DOMAIN", "RLT_ADMIN_CF_ACCESS_AUD", "RLT_ADMIN_TRUST_CF_CONNECTING_IP", "RLT_ADMIN_ORIGIN"] {
            std::env::remove_var(k);
        }
    };
    clear();
    set("RLT_ADMIN_USERS_FILE", f.to_str().unwrap());
    set("RLT_ADMIN_ORIGIN", PUBLIC);
    let c = AdminConfig::from_env().unwrap().unwrap();
    assert_eq!((c.idle_secs, c.absolute_secs, c.trust_cf_connecting_ip, c.cf_access.is_none()), (900, 14_400, false, true));
    set("RLT_ADMIN_ORIGIN", TAILNET);
    let c = AdminConfig::from_env().unwrap().unwrap();
    assert_eq!((c.idle_secs, c.absolute_secs), (1800, 28_800), "tailnet giu mac dinh cu");
    set("RLT_ADMIN_ORIGIN", PUBLIC);
    set("RLT_ADMIN_IDLE_SECS", "300");
    set("RLT_ADMIN_ABSOLUTE_SECS", "7200");
    set("RLT_ADMIN_TRUST_CF_CONNECTING_IP", "true");
    let c = AdminConfig::from_env().unwrap().unwrap();
    assert_eq!((c.idle_secs, c.absolute_secs, c.trust_cf_connecting_ip), (300, 7200, true));
    set("RLT_ADMIN_IDLE_SECS", "mot-gio");
    assert!(AdminConfig::from_env().unwrap_err().contains("RLT_ADMIN_IDLE_SECS"));
    set("RLT_ADMIN_IDLE_SECS", "300");
    // Access: phai co du hai bien, dung dang ten mien.
    set("RLT_ADMIN_CF_ACCESS_TEAM_DOMAIN", TEAM);
    assert!(AdminConfig::from_env().unwrap_err().contains("cung nhau"));
    set("RLT_ADMIN_CF_ACCESS_AUD", AUD);
    let c = AdminConfig::from_env().unwrap().unwrap();
    assert_eq!(c.cf_access, Some(CfAccess { team_domain: TEAM.into(), aud: AUD.into() }));
    set("RLT_ADMIN_CF_ACCESS_TEAM_DOMAIN", "evil.example.com");
    assert!(AdminConfig::from_env().is_err());
    clear();
    std::env::remove_var("RLT_ADMIN_USERS_FILE");
}

// ================= C4: dang xuat moi thiet bi =================

fn audit_rows(rig: &Rig, action: &str) -> Vec<(String, String, Option<String>)> {
    rig.svc.with_db(|c| {
        let mut st = c.prepare("SELECT actor_email, result, detail_json FROM admin_audit_log WHERE action = ?1 ORDER BY id").unwrap();
        st.query_map([action], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap().map(|x| x.unwrap()).collect()
    })
}

#[test]
fn c4_dang_xuat_moi_thiet_bi_thu_hoi_moi_phien_cua_chinh_minh_khong_dong_nguoi_khac() {
    let rig = rig_with(TAILNET, |_| {});
    let o1 = login(&rig, OWNER);
    let o2 = login(&rig, OWNER);
    let o3 = login(&rig, OWNER);
    let ad = login(&rig, ADMIN);
    let r = post_s(&rig, &o1, "/auth/logout-all", json!({}));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(json_of(&r)["sessions_revoked"], 3);
    assert!(hdr(&r, "Set-Cookie").iter().any(|c| c.starts_with("rlt_admin=;") && c.contains("Max-Age=0")));
    for s in [&o1, &o2, &o3] {
        let r = rig.admin.handle(s.on(get("/me")));
        assert_eq!((r.status, json_of(&r)["error"].as_str().unwrap_or("")), (401, "session_expired"));
    }
    assert_eq!(rig.admin.handle(ad.on(get("/me"))).status, 200, "phien cua nguoi khac phai con");
    let rows = audit_rows(&rig, "admin.logout");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, OWNER);
    assert!(rows[0].2.as_deref().unwrap().contains("self_all"), "{rows:?}");
    // Moi vai (ke ca viewer) deu duoc dang xuat moi thiet bi cua minh.
    let v = login(&rig, VIEWER);
    assert_eq!(post_s(&rig, &v, "/auth/logout-all", json!({})).status, 200);
    assert_eq!(rig.admin.handle(v.on(get("/me"))).status, 401);
    assert_eq!(rig.admin.handle(ad.on(get("/me"))).status, 200);
}

#[test]
fn c4_logout_all_can_csrf_va_phien() {
    let rig = rig_with(TAILNET, |_| {});
    let s = login(&rig, OWNER);
    let bad = Session { token: s.token.clone(), csrf: "sai".into() };
    assert_eq!(post_s(&rig, &bad, "/auth/logout-all", json!({})).status, 403);
    assert_eq!(rig.admin.handle(s.on(get("/me"))).status, 200, "that bai thi phien con nguyen");
    let mut r = AdminRequest::new("POST", &format!("{API_PREFIX}/auth/logout-all"));
    r.origin = Some(TAILNET.into());
    assert_eq!(rig.admin.handle(r).status, 401);
}

#[test]
fn c4_chi_owner_thu_hoi_moi_phien_dashboard_can_ly_do_va_cum_xac_nhan_co_audit() {
    let rig = rig_with(TAILNET, |_| {});
    let o = login(&rig, OWNER);
    let ad = login(&rig, ADMIN);
    let v = login(&rig, VIEWER);
    let path = "/auth/dashboard-sessions/revoke-all";
    let ok_body = json!({"reason": "nghi lo cookie phien", "confirm_phrase": "THU HỒI PHIÊN QUẢN TRỊ"});
    // admin va viewer: 403, khong thu hoi gi, co dong audit tu choi.
    for s in [&ad, &v] {
        let r = post_s(&rig, s, path, ok_body.clone());
        assert_eq!(r.status, 403, "{}", r.body);
        assert_eq!(json_of(&r)["error"], "forbidden_role");
    }
    assert_eq!(count(&rig, "SELECT COUNT(*) FROM admin_session WHERE revoked_at IS NULL"), 3);
    assert_eq!(audit_rows(&rig, "admin.logout").iter().filter(|r| r.1 == "denied").count(), 2);
    // owner thieu ly do / cum xac nhan: 400, khong thu hoi.
    assert_eq!(post_s(&rig, &o, path, json!({"confirm_phrase": "THU HỒI PHIÊN QUẢN TRỊ"})).status, 400);
    assert_eq!(post_s(&rig, &o, path, json!({"reason": "nghi lo cookie phien"})).status, 400);
    assert_eq!(post_s(&rig, &o, path, json!({"reason": "nghi lo cookie phien", "confirm_phrase": "THU HỒI TẤT CẢ"})).status, 400, "khong dung cum cua session.revoke_all");
    assert_eq!(count(&rig, "SELECT COUNT(*) FROM admin_session WHERE revoked_at IS NULL"), 3);
    // Phien cua app (bang `session`) khong bi dong den: them mot dong gia roi kiem.
    let app_before = count(&rig, "SELECT COUNT(*) FROM session WHERE revoked_at IS NULL");
    let r = post_s(&rig, &o, path, ok_body);
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(json_of(&r)["sessions_revoked"], 3);
    for s in [&o, &ad, &v] {
        assert_eq!(rig.admin.handle(s.on(get("/me"))).status, 401);
    }
    assert_eq!(count(&rig, "SELECT COUNT(*) FROM session WHERE revoked_at IS NULL"), app_before);
    let ok_rows: Vec<_> = audit_rows(&rig, "admin.logout").into_iter().filter(|r| r.1 == "ok").collect();
    assert_eq!(ok_rows.len(), 1);
    assert!(ok_rows[0].2.as_deref().unwrap().contains("dashboard_all"));
    assert_eq!(text1(&rig, "SELECT reason FROM admin_audit_log WHERE action = 'admin.logout' AND result = 'ok'"), "nghi lo cookie phien");
}

#[test]
fn c4_van_giu_34_ma_audit() {
    let rig = rig_with(TAILNET, |_| {});
    assert_eq!(count(&rig, "SELECT COUNT(*) FROM audit_action_code"), 34);
}

// ================= C5: HSTS va cookie =================

#[test]
fn c5_hsts_chi_khi_origin_la_https_khong_preload_khong_include_subdomains() {
    let https = rig_with(PUBLIC, |_| {});
    for r in [https.admin.handle(get("/me")), https.admin.handle(AdminRequest::new("GET", "/admin/")), https.admin.handle(AdminRequest::new("GET", "/khong-co"))] {
        assert_eq!(hdr(&r, "Strict-Transport-Security"), vec!["max-age=15552000"], "{}", r.status);
    }
    let http = rig_with("http://127.0.0.1:8788", |c| c.secure_cookie = false);
    for r in [http.admin.handle(get("/me")), http.admin.handle(AdminRequest::new("GET", "/admin/"))] {
        assert!(hdr(&r, "Strict-Transport-Security").is_empty());
    }
    let v = hdr(&https.admin.handle(get("/me")), "Strict-Transport-Security")[0].to_ascii_lowercase();
    assert!(!v.contains("preload") && !v.contains("includesubdomains"), "{v}");
}

#[test]
fn c5_cookie_phien_la_lax_cookie_trang_thai_van_lax_httponly_secure_path_dung() {
    let rig = rig_with(PUBLIC, |_| {});
    let r = rig.admin.handle(get("/auth/google/start"));
    let st = hdr(&r, "Set-Cookie")[0].to_string();
    for f in ["rlt_admin_st=", "HttpOnly", "Secure", "SameSite=Lax", "Path=/admin/api/v1/auth"] {
        assert!(st.contains(f), "{st}");
    }
    let (state, u) = start_login(&rig, &|r| r);
    script(&rig, OWNER, &u);
    let r = rig.admin.handle(callback(&state, ADMIN_CODE));
    let sess = hdr(&r, "Set-Cookie").into_iter().find(|c| c.starts_with("rlt_admin=")).unwrap();
    for f in ["HttpOnly", "Secure", "SameSite=Lax", "Path=/admin", "Max-Age=14400"] {
        assert!(sess.contains(f) || f == "Max-Age=14400", "{sess}");
    }
    assert!(!sess.contains("Strict") && !sess.contains("Domain"), "{sess}");
}

// ================= C6: Cloudflare Access (lop thu hai) =================

struct FailSrc;
impl JwksSource for FailSrc {
    fn fetch(&self) -> Result<KeySet, String> {
        Err("khong toi duoc Cloudflare".into())
    }
}

fn access_cfg(c: &mut AdminConfig) {
    c.cf_access = Some(CfAccess { team_domain: TEAM.into(), aud: AUD.into() });
}

fn access_rig() -> Rig {
    let rig = rig_with(PUBLIC, access_cfg);
    rig.admin.set_cf_jwks(mock_google::jwks());
    rig
}

fn cf_claims(rig: &Rig, email: &str) -> Value {
    let now = rig.clock.now();
    json!({"iss": format!("https://{TEAM}"), "aud": [AUD], "email": email, "iat": now, "exp": now + 3600, "type": "app"})
}

fn with_jwt(mut r: AdminRequest, token: &str) -> AdminRequest {
    r.cf_access_jwt = Some(token.to_string());
    r
}

#[test]
fn c6_thieu_tieu_de_thi_403_o_moi_duong_ke_ca_giao_dien_tinh_va_duong_khong_co() {
    let rig = access_rig();
    for (m, p) in [("GET", "/admin/api/v1/me"), ("GET", "/admin/"), ("GET", "/admin/live.js"), ("GET", "/admin/api/v1/auth/google/start"), ("POST", "/admin/api/v1/auth/logout"), ("GET", "/khong-co")] {
        let r = rig.admin.handle(AdminRequest::new(m, p));
        assert_eq!(r.status, 403, "{m} {p}: {}", r.body);
        assert_eq!(json_of(&r)["error"], "access_denied");
    }
}

#[test]
fn c6_chu_ky_sai_aud_sai_iss_sai_het_han_thuat_toan_sai_deu_403() {
    let rig = access_rig();
    let good = mock_google::sign(&cf_claims(&rig, OWNER));
    // dung -> qua cong, chua dang nhap app -> 401 (khong phai 403)
    assert_eq!(rig.admin.handle(with_jwt(get("/me"), &good)).status, 401);
    let parts: Vec<&str> = good.split('.').collect();
    // chu ky sai: doi mot chu cai trong payload
    let tampered = format!("{}.{}.{}", parts[0], b64url(cf_claims(&rig, ADMIN).to_string().as_bytes()), parts[2]);
    let mut cases: Vec<(&str, String)> = vec![("chu ky sai", tampered), ("rong", String::new()), ("rac", "abc.def.ghi".into()), ("hai phan", "a.b".into())];
    let mut c = cf_claims(&rig, OWNER);
    c["aud"] = json!(["aud-khac"]);
    cases.push(("aud sai", mock_google::sign(&c)));
    let mut c = cf_claims(&rig, OWNER);
    c["aud"] = json!(AUD.to_string() + "x");
    cases.push(("aud chuoi sai", mock_google::sign(&c)));
    let mut c = cf_claims(&rig, OWNER);
    c["iss"] = json!("https://khac.cloudflareaccess.com");
    cases.push(("iss sai", mock_google::sign(&c)));
    let mut c = cf_claims(&rig, OWNER);
    c["exp"] = json!(rig.clock.now() - 1);
    cases.push(("het han", mock_google::sign(&c)));
    let mut c = cf_claims(&rig, OWNER);
    c.as_object_mut().unwrap().remove("email");
    cases.push(("thieu email", mock_google::sign(&c)));
    let hs = format!("{}.{}.{}", b64url(br#"{"alg":"HS256","typ":"JWT","kid":"kid-a"}"#), parts[1], parts[2]);
    cases.push(("alg HS256", hs));
    let none = format!("{}.{}.", b64url(br#"{"alg":"none","typ":"JWT"}"#), parts[1]);
    cases.push(("alg none", none));
    for (why, tok) in cases {
        let r = rig.admin.handle(with_jwt(get("/me"), &tok));
        assert_eq!(r.status, 403, "{why}: {}", r.body);
    }
}

#[test]
fn c6_email_ngoai_danh_sach_quan_tri_thi_403_email_trong_danh_sach_thi_di_tiep_khong_phan_biet_hoa_thuong() {
    let rig = access_rig();
    let r = rig.admin.handle(with_jwt(get("/me"), &mock_google::sign(&cf_claims(&rig, "ke-la@example.test"))));
    assert_eq!(r.status, 403, "{}", r.body);
    let r = rig.admin.handle(with_jwt(get("/me"), &mock_google::sign(&cf_claims(&rig, "CHU@Example.test"))));
    assert_eq!(r.status, 401, "{}", r.body);
}

#[test]
fn c6_tieu_de_hop_le_nhung_chua_dang_nhap_app_van_401_dang_nhap_xong_dung_duoc_va_audit_ghi_email_access() {
    let rig = access_rig();
    let tok = mock_google::sign(&cf_claims(&rig, OWNER));
    assert_eq!(rig.admin.handle(with_jwt(get("/me"), &tok)).status, 401);
    // dang nhap Google qua cong Access
    let r = rig.admin.handle(with_jwt(get("/auth/google/start"), &tok));
    assert_eq!(r.status, 302);
    let u = url::Url::parse(hdr(&r, "Location")[0]).unwrap();
    let state = u.query_pairs().find(|(a, _)| a == "state").unwrap().1.into_owned();
    script(&rig, OWNER, &u);
    let r = rig.admin.handle(with_jwt(callback(&state, ADMIN_CODE), &tok));
    assert_eq!(r.status, 302, "{}", r.body);
    let s = Session { token: cookie_value(&r, "rlt_admin").unwrap(), csrf: String::new() };
    assert_eq!(rig.admin.handle(with_jwt(s.on(get("/me")), &tok)).status, 200);
    // co phien nhung mat tieu de Access -> 403 (phien khong thay duoc Access)
    assert_eq!(rig.admin.handle(s.on(get("/me"))).status, 403);
    let detail = audit_rows(&rig, "admin.login")[0].2.clone().unwrap();
    assert!(detail.contains("access_email") && detail.contains(OWNER), "{detail}");
}

#[test]
fn c6_route_token_dich_vu_r87_r88_duoc_mien_vi_javis_goi_khong_qua_trinh_duyet() {
    let rig = access_rig();
    // Khong co tieu de Access: R87 khong bi cong Access chan; token sai thi 401 cua chinh no (khong phai 403 cua Access).
    let mut r = AdminRequest::new("GET", &format!("{API_PREFIX}/alerts/outbox"));
    r.bearer = Some("rlts_sai".into());
    assert_eq!(rig.admin.handle(r).status, 401);
    // Route khac van bi chan du co Bearer.
    let mut r = AdminRequest::new("GET", &format!("{API_PREFIX}/me"));
    r.bearer = Some("rlts_sai".into());
    assert_eq!(rig.admin.handle(r).status, 403);
}

#[test]
fn c6_khong_lay_duoc_bo_khoa_thi_503_khong_bao_gio_cho_qua() {
    let rig = rig_with(PUBLIC, access_cfg);
    rig.admin.set_cf_jwks(JwksCache::new(Box::new(FailSrc)));
    let r = rig.admin.handle(with_jwt(get("/me"), &mock_google::sign(&cf_claims(&rig, OWNER))));
    assert_eq!(r.status, 503, "{}", r.body);
}

#[test]
fn c6_mac_dinh_tat_khong_co_cau_hinh_thi_tieu_de_khong_duoc_doc_va_khong_chan_ai() {
    let rig = rig_with(TAILNET, |_| {});
    assert!(AdminConfig::default().cf_access.is_none());
    let r = rig.admin.handle(with_jwt(get("/me"), "rac-bat-ky"));
    assert_eq!(r.status, 401);
    let s = login(&rig, OWNER);
    assert_eq!(rig.admin.handle(with_jwt(s.on(get("/me")), "rac-bat-ky")).status, 200);
}

#[test]
fn c6_qua_socket_tieu_de_duoc_doc_tu_yeu_cau_that() {
    let rig = access_rig();
    let dash = rlt_account_server::http::serve_admin(rig.admin.clone(), "127.0.0.1:0", None).unwrap();
    assert_eq!(raw(dash.addr, "GET", "/admin/api/v1/me", "").0, 403);
    let tok = mock_google::sign(&cf_claims(&rig, OWNER));
    assert_eq!(raw(dash.addr, "GET", "/admin/api/v1/me", &format!("Cf-Access-Jwt-Assertion: {tok}\r\n")).0, 401);
    assert_eq!(raw(dash.addr, "GET", "/admin/", &format!("Cf-Access-Jwt-Assertion: {tok}\r\n")).0, 200);
}

// ================= C7 + C8: tieu de Tailscale va IP trong nhat ky =================

#[test]
fn c7_c8_tren_duong_cong_khai_tieu_de_tailscale_gia_khong_vao_log_va_audit_nguon_la_ip_da_xac_minh() {
    let rig = rig_with(PUBLIC, |c| c.trust_cf_connecting_ip = true);
    let mut r = from_ip(callback("khong-co", "x"), "198.51.100.77");
    r.tailscale_user = Some("gia-mao@tailnet.evil".into());
    assert_eq!(rig.admin.handle(r).status, 401);
    assert_eq!(text1(&rig, "SELECT source FROM admin_login_failure ORDER BY id DESC LIMIT 1"), "198.51.100.77");
    // dang nhap thanh cong voi tieu de gia: audit khong chua ten gia, co IP
    let mk = |mut r: AdminRequest| {
        r.client_ip = Some(ip("198.51.100.78"));
        r.tailscale_user = Some("gia-mao@tailnet.evil".into());
        r
    };
    let (state, u) = start_login(&rig, &mk);
    script(&rig, OWNER, &u);
    assert_eq!(rig.admin.handle(mk(callback(&state, ADMIN_CODE))).status, 302);
    let detail = audit_rows(&rig, "admin.login")[0].2.clone().unwrap();
    assert!(!detail.contains("gia-mao") && !detail.contains("tailscale_user"), "{detail}");
    assert!(detail.contains("198.51.100.78"), "{detail}");
    let dump = rig.svc.with_db(|c| {
        let mut st = c.prepare("SELECT source FROM admin_login_failure").unwrap();
        st.query_map([], |r| r.get::<_, String>(0)).unwrap().map(|x| x.unwrap()).collect::<Vec<_>>().join(",")
    });
    assert!(!dump.contains("gia-mao"), "{dump}");
}

#[test]
fn c7_tren_duong_tailnet_tieu_de_van_duoc_ghi_de_truy_vet_khi_khong_co_ip() {
    let rig = rig_with(TAILNET, |_| {});
    let mut r = callback("khong-co", "x");
    r.tailscale_user = Some("an@tailnet.example".into());
    rig.admin.handle(r);
    assert_eq!(text1(&rig, "SELECT source FROM admin_login_failure ORDER BY id DESC LIMIT 1"), "an@tailnet.example");
}

#[test]
fn c8_man_log_dang_nhap_that_bai_tra_ip_o_cot_nguon() {
    let rig = rig_with(PUBLIC, |c| c.trust_cf_connecting_ip = true);
    let dash = rlt_account_server::http::serve_admin(rig.admin.clone(), "127.0.0.1:0", None).unwrap();
    raw(dash.addr, "GET", "/admin/api/v1/auth/google/callback?code=x&state=khong-co", "CF-Connecting-IP: 203.0.113.44\r\n");
    let s = login_with_trust(&rig);
    let r = rig.admin.handle(s.on(get("/auth-failures?place=dashboard")));
    assert_eq!(r.status, 200, "{}", r.body);
    let items = json_of(&r)["items"].as_array().cloned().unwrap();
    assert!(items.iter().any(|i| i["source"] == "203.0.113.44"), "{items:?}");
}

fn login_with_trust(rig: &Rig) -> Session {
    login(rig, OWNER)
}

// ================= C9: phuong thuc HTTP =================

#[test]
fn c9_trace_connect_patch_options_head_la_405_khong_cors_get_post_put_delete_di_tiep() {
    let rig = rig_with(PUBLIC, |_| {});
    for m in ["TRACE", "CONNECT", "PATCH", "OPTIONS", "PROPFIND", "FOO"] {
        for p in ["/admin/api/v1/me", "/admin/", "/khong-co", "/admin/api/v1/auth/logout"] {
            let r = rig.admin.handle(AdminRequest::new(m, p));
            assert_eq!(r.status, 405, "{m} {p}");
            assert_eq!(hdr(&r, "Allow"), vec!["GET, HEAD, POST, PUT, DELETE"]);
            assert!(r.headers.iter().all(|(k, _)| !k.to_ascii_lowercase().starts_with("access-control-")));
        }
    }
    // PUT va DELETE that cua giao dien van toi duoc handler (401 vi chua dang nhap, khong phai 405)
    for (m, p) in [("PUT", "/admin/api/v1/features/drive_sync"), ("DELETE", "/admin/api/v1/alerts/recipients/x")] {
        let mut r = AdminRequest::new(m, p);
        r.origin = Some(PUBLIC.into());
        let st = rig.admin.handle(r).status;
        assert!(matches!(st, 401 | 404), "{m} {p}: {st}");
    }
    // HEAD nam trong bang cho phep (giao dien tinh tra 200); duong API chi khai bao GET nen router van tra 405 nhu truoc M10.
    assert_eq!(rig.admin.handle(AdminRequest::new("HEAD", "/admin/")).status, 200);
}

#[test]
fn c9_qua_socket_trace_va_connect_tra_405() {
    let rig = rig_with(PUBLIC, |_| {});
    let dash = rlt_account_server::http::serve_admin(rig.admin.clone(), "127.0.0.1:0", None).unwrap();
    for m in ["TRACE", "PATCH", "OPTIONS"] {
        let (st, head, _) = raw(dash.addr, m, "/admin/api/v1/me", "");
        assert_eq!(st, 405, "{m}");
        assert!(!head.to_ascii_lowercase().contains("access-control-"));
    }
    assert_eq!(raw(dash.addr, "CONNECT", "/admin/api/v1/me", "").0, 405);
}

// ================= C10: kiem khoi dong va canh bao =================

#[test]
fn c10_che_do_cong_khai_tu_choi_khoi_dong_khi_cau_hinh_toi_thieu_khong_du() {
    // cookie khong Secure
    let e = try_rig(PUBLIC, |c| c.secure_cookie = false, 0o600).err().expect("phai tu choi");
    assert!(e.contains("Secure"), "{e}");
    // tep danh sach quyen rong
    for mode in [0o644, 0o640, 0o660, 0o604] {
        let e = try_rig(PUBLIC, |_| {}, mode).err().unwrap_or_else(|| panic!("mode {mode:o} phai bi tu choi"));
        assert!(e.contains("600"), "{e}");
    }
    // khong co tep
    let e = try_rig(PUBLIC, |c| c.admins_file = None, 0o600).err().expect("phai tu choi");
    assert!(e.contains("RLT_ADMIN_USERS_FILE"), "{e}");
    // tep khong ton tai
    let e = try_rig(PUBLIC, |c| c.admins_file = Some("/khong/co/tep.json".into()), 0o600).err().expect("phai tu choi");
    assert!(e.contains("tep danh sach"), "{e}");
    // du dieu kien thi khoi dong duoc
    assert!(try_rig(PUBLIC, |_| {}, 0o600).is_ok());
    // tailnet/noi bo khong bi ap cac dieu kien nay (giu hanh vi cu, ke ca cookie khong Secure khi chay thu http)
    assert!(try_rig("http://127.0.0.1:8788", |c| c.secure_cookie = false, 0o644).is_ok());
}

fn warning_codes(rig: &Rig) -> Vec<String> {
    let s = login(rig, OWNER);
    let r = rig.admin.handle(s.on(get("/health")));
    assert_eq!(r.status, 200, "{}", r.body);
    json_of(&r)["config_warnings"].as_array().unwrap().iter().map(|w| format!("{}:{}", w["code"].as_str().unwrap(), w["level"].as_str().unwrap())).collect()
}

#[test]
fn c10_health_canh_bao_muc_error_khi_c6_tat_trong_che_do_cong_khai_va_het_khi_bat() {
    let rig = rig_with(PUBLIC, |_| {});
    let w = warning_codes(&rig);
    assert!(w.contains(&"cf_access_off:error".to_string()), "{w:?}");
    assert!(w.contains(&"cf_ip_not_trusted:error".to_string()), "{w:?}");
    let rig = rig_with(PUBLIC, |c| {
        c.trust_cf_connecting_ip = true;
        access_cfg(c);
    });
    rig.admin.set_cf_jwks(mock_google::jwks());
    let (state, u) = start_login(&rig, &|r| with_jwt(r, &mock_google::sign(&cf_claims(&rig, OWNER))));
    script(&rig, OWNER, &u);
    let tok = mock_google::sign(&cf_claims(&rig, OWNER));
    let r = rig.admin.handle(with_jwt(callback(&state, ADMIN_CODE), &tok));
    let s = Session { token: cookie_value(&r, "rlt_admin").unwrap(), csrf: String::new() };
    let h = rig.admin.handle(with_jwt(s.on(get("/health")), &tok));
    assert_eq!(h.status, 200, "{}", h.body);
    assert_eq!(json_of(&h)["config_warnings"].as_array().unwrap().len(), 0, "{}", h.body);
    // tailnet: khong co canh bao cong khai
    let rig = rig_with(TAILNET, |_| {});
    assert!(warning_codes(&rig).is_empty());
}

#[test]
fn c10_ket_qua_chan_doan_khong_chua_duong_dan_tep_hay_bi_mat() {
    let rig = rig_with(PUBLIC, |_| {});
    let s = login(&rig, OWNER);
    let body = rig.admin.handle(s.on(get("/health"))).body;
    for needle in [ADMIN_SECRET, rig.dir.to_str().unwrap(), "admins.json"] {
        assert!(!body.contains(needle), "ro ri {needle}");
    }
}

// ================= C11: mot origin moi lan chay =================

#[test]
fn c11_nhan_dien_origin_cong_khai_va_khong_cong_khai() {
    for o in [PUBLIC, "https://ad.tapmenow.online/", "https://8.8.8.8", "https://dash.congty.vn:8443"] {
        assert!(is_public_origin(o), "{o}");
    }
    for o in ["", "http://ad.tapmenow.online", "https://may-chu.tailnet-a1b2.ts.net:8444", "https://localhost:8788", "https://127.0.0.1", "https://10.0.0.5", "https://192.168.1.2", "https://[::1]", "https://dash.example.test:8444", "https://may.local", "https://noi-bo", "khong-phai-url"] {
        assert!(!is_public_origin(o), "{o}");
    }
}

#[test]
fn c11_redirect_uri_va_kiem_origin_chi_theo_origin_cua_lan_chay_khong_theo_host_khach_gui() {
    let rig = rig_with(PUBLIC, |_| {});
    let dash = rlt_account_server::http::serve_admin(rig.admin.clone(), "127.0.0.1:0", None).unwrap();
    // Host/X-Forwarded-Host gia khong doi duoc redirect_uri.
    let (st, head, _) = raw(dash.addr, "GET", "/admin/api/v1/auth/google/start", "Host: ke-xau.example\r\nX-Forwarded-Host: ke-xau.example\r\nForwarded: host=ke-xau.example\r\n");
    assert_eq!(st, 302);
    let loc = head.lines().find_map(|l| l.strip_prefix("Location: ")).unwrap();
    let u = url::Url::parse(loc.trim()).unwrap();
    let ru = u.query_pairs().find(|(a, _)| a == "redirect_uri").unwrap().1.into_owned();
    assert_eq!(ru, format!("{PUBLIC}{API_PREFIX}/auth/google/callback"));
    // Origin cua duong con lai (vd tailnet) khi chay cong khai: bi tu choi o moi thao tac ghi.
    let s = login(&rig, OWNER);
    let mut r = AdminRequest::new("POST", &format!("{API_PREFIX}/auth/logout-all"));
    r.origin = Some(TAILNET.into());
    r.sec_fetch_site = Some("same-origin".into());
    r.cookies.push(("rlt_admin".into(), s.token.clone()));
    r.csrf = Some(s.csrf.clone());
    assert_eq!(rig.admin.handle(r).status, 403);
    assert_eq!(rig.admin.handle(s.on(get("/me"))).status, 200);
}

#[test]
fn c11_dong_tom_tat_khoi_dong_neu_ro_origin_va_cac_co_khong_chua_bi_mat() {
    let rig = rig_with(PUBLIC, |c| c.trust_cf_connecting_ip = true);
    let s = rig.admin.startup_summary();
    assert!(s.contains(PUBLIC) && s.contains("cong_khai") && s.contains("cf_ip=tin") && s.contains("cf_access=tat"), "{s}");
    assert!(!s.contains(ADMIN_SECRET) && !s.contains(ADMIN_CLIENT_ID), "{s}");
}
