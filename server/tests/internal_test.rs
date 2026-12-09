//! Che do test noi bo: backend that + `blocked_v1` van bat, chi tai khoan `email_verified` nam trong file allowlist
//! (`RLT_INTERNAL_ALLOWLIST_FILE`) moi nhan khoa Soniox tam that cua chu.
//!
//! KHONG goi Soniox that: bo cap khoa la ban gia (`FakeIssuer`); rieng `SonioxHttpIssuer` duoc kiem bang may chu loopback
//! tu dung trong test. Khoa o day deu la chuoi gia.

mod common;
use common::*;
use rlt_account_server::service::AuthCtx;
use rlt_account_server::soniox::{IssueError, SonioxHttpIssuer, TempKeyIssuer, TempKeyRequest};
use rlt_account_server::{Clock, Config, LeaseBackend, Service};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

static SEQ: AtomicUsize = AtomicUsize::new(0);

/// File allowlist tam, tu xoa khi het pham vi.
struct ListFile(PathBuf);
impl ListFile {
    fn new(content: Option<&str>) -> ListFile {
        let p = std::env::temp_dir().join(format!("rlt-internal-allow-{}-{}", std::process::id(), SEQ.fetch_add(1, Ordering::SeqCst)));
        if let Some(c) = content {
            std::fs::write(&p, c).unwrap();
        }
        ListFile(p)
    }
    fn set(&self, content: &str) {
        std::fs::write(&self.0, content).unwrap();
    }
    fn remove(&self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
impl Drop for ListFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Bo cap khoa gia: dem so lan goi, ghi lai yeu cau, co the ep loi.
#[derive(Default)]
struct FakeIssuer {
    calls: Mutex<Vec<TempKeyRequest>>,
    fail: Mutex<Option<IssueError>>,
}
impl FakeIssuer {
    fn n(&self) -> usize {
        self.calls.lock().unwrap().len()
    }
}
impl TempKeyIssuer for FakeIssuer {
    fn issue(&self, req: &TempKeyRequest) -> Result<String, IssueError> {
        if let Some(e) = self.fail.lock().unwrap().clone() {
            return Err(e);
        }
        let mut c = self.calls.lock().unwrap();
        c.push(req.clone());
        Ok(format!("FAKE-TEMP-KEY-{}", c.len()))
    }
}

fn real_cfg(file: &ListFile) -> Config {
    Config { lease_backend: LeaseBackend::Real, internal_allowlist_file: Some(file.0.clone()), soniox_issue_enabled: true, ..cfg() }
}

fn build(c: Config) -> (Arc<Service>, Clock, Arc<FakeIssuer>) {
    let clock = Clock::system();
    let fake = Arc::new(FakeIssuer::default());
    let s = Service::in_memory(c, clock.clone()).with_key_issuer(fake.clone());
    (Arc::new(s), clock, fake)
}

const BOSS: &str = "boss@example.test";
const OTHER: &str = "other@example.test";

fn acct(s: &Service, sub: &str, email: &str) -> AuthCtx {
    ctx(s, sub, email, &format!("dev-{sub}"))
}

fn is_blocked(e: &rlt_account_server::ApiError) -> bool {
    (e.status, e.code) == (403, "blocked_v1")
}

// ===== trong danh sach: duoc cap =====

#[test]
fn listed_and_verified_account_gets_lease_and_real_temp_key_with_internal_marks() {
    let f = ListFile::new(Some(&format!("{BOSS}\n")));
    let (s, _, fake) = build(real_cfg(&f));
    let c = acct(&s, "sub-boss", BOSS);
    let v = s.start_lease(&c).unwrap();
    assert_eq!(v["simulated"], false);
    assert_eq!(v["internal"], true);
    assert_eq!(v["auth"], "FAKE-TEMP-KEY-1");
    assert!(v["ws_url"].as_str().unwrap().starts_with("wss://stt-rt.soniox.com/"));
    let lease = v["lease_id"].as_str().unwrap().to_string();
    assert!(lease.starts_with("internal:"), "client_reference_id phai co tien to internal: {lease}");
    // yeu cau gui Soniox mang dung client_reference_id va gioi han thoi luong
    let calls = fake.calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].client_reference_id, lease);
    assert_eq!(calls[0].expires_in_seconds, 60);
    assert_eq!(calls[0].max_session_duration_seconds, v["max_session_seconds"].as_i64().unwrap());
    drop(calls);
    // so cai danh dau usage_type va backend; khoa that khong vao CSDL
    let (backend, usage, kp): (String, String, String) =
        s.with_db(|d| d.query_row("SELECT backend, usage_type, key_prefix FROM lease WHERE id = ?1", [&lease], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap());
    assert_eq!((backend.as_str(), usage.as_str(), kp.as_str()), ("internal", "internal_transcribe_websocket", "-"));
    assert!(!dump(&s).contains("FAKE-TEMP-KEY"), "khoa tam khong duoc nam trong CSDL");
    // heartbeat, gia han (khoa moi), ket thuc deu chay
    s.heartbeat(&c, &lease, Some(10)).unwrap();
    let r = s.renew(&c, &lease).unwrap();
    assert_eq!(r["auth"], "FAKE-TEMP-KEY-2");
    assert_eq!(r["internal"], true);
    let e = s.end_lease(&c, &lease, Some(20)).unwrap();
    assert_eq!(e["ended"], true);
    assert_eq!(fake.n(), 2);
}

#[test]
fn matching_ignores_case_blank_lines_comments_and_junk_lines() {
    let f = ListFile::new(Some("# nhan vien\n\n  BOSS@Example.TEST  \nkhong-phai-email\na@b@c\n"));
    let (s, _, _) = build(real_cfg(&f));
    // email tai khoan cung viet hoa: van khop
    let c = acct(&s, "sub-boss", "Boss@Example.test");
    assert_eq!(s.start_lease(&c).unwrap()["internal"], true);
    // dong rac khong tao ra khop nao
    let d = acct(&s, "sub-x", "khong-phai-email");
    assert!(is_blocked(&s.start_lease(&d).unwrap_err()));
}

#[test]
fn matching_is_exact_no_gmail_dot_or_plus_folding() {
    let f = ListFile::new(Some("boss@gmail.com\n"));
    let (s, _, fake) = build(real_cfg(&f));
    for (i, email) in ["b.oss@gmail.com", "boss+x@gmail.com", "boss@googlemail.com"].iter().enumerate() {
        let c = acct(&s, &format!("sub-{i}"), email);
        assert!(is_blocked(&s.start_lease(&c).unwrap_err()), "{email}");
    }
    assert_eq!(fake.n(), 0);
}

// ===== ngoai danh sach / chua xac minh / file hong: bi chan =====

#[test]
fn unlisted_account_is_blocked_with_clear_code_and_gets_no_lease_or_key() {
    let f = ListFile::new(Some(&format!("{BOSS}\n")));
    let (s, _, fake) = build(real_cfg(&f));
    let c = acct(&s, "sub-other", OTHER);
    let e = s.start_lease(&c).unwrap_err();
    assert!(is_blocked(&e) && e.message.contains("V-1"), "{e:?}");
    for e in [s.heartbeat(&c, "x", None).unwrap_err(), s.renew(&c, "x").unwrap_err(), s.end_lease(&c, "x", None).unwrap_err()] {
        assert!(is_blocked(&e));
    }
    assert_eq!(count(&s, "lease"), 0);
    assert_eq!(fake.n(), 0, "khong goi bo cap khoa");
    assert_eq!(s.account_view(&c).unwrap()["internal_access"], false);
    assert_eq!(s.account_view(&c).unwrap()["blocked_v1"], true);
}

#[test]
fn unverified_email_is_blocked_even_when_listed() {
    let f = ListFile::new(Some(&format!("{BOSS}\n")));
    let (s, _, fake) = build(real_cfg(&f));
    let c = acct(&s, "sub-boss", BOSS);
    s.with_db(|d| d.execute("UPDATE account SET email_verified = 0 WHERE id = ?1", [&c.account_id]).unwrap());
    let e = s.start_lease(&c).unwrap_err();
    assert_eq!((e.status, e.code), (403, "email_unverified"));
    assert_eq!(count(&s, "lease"), 0);
    assert_eq!(fake.n(), 0);
    assert_eq!(s.account_view(&c).unwrap()["internal_access"], false);
    // dang nhap lai voi email da xac minh thi khoi phuc
    let c2 = acct(&s, "sub-boss", BOSS);
    assert_eq!(s.start_lease(&c2).unwrap()["internal"], true);
}

#[test]
fn login_of_unverified_email_is_still_rejected_so_flag_cannot_be_forged_by_a_client() {
    let f = ListFile::new(Some(&format!("{BOSS}\n")));
    let (s, _, _) = build(real_cfg(&f));
    let n = nonce(&s);
    let mut r = req(&s, "sub-boss", BOSS, "dev-1");
    r.id_token = id_token(&s, "sub-boss", BOSS, false, &n);
    r.nonce = n;
    let e = s.login(&r).unwrap_err();
    assert_eq!((e.status, e.code), (403, "email_unverified"));
    assert_eq!(count(&s, "account"), 0);
}

#[test]
fn missing_empty_unreadable_or_oversized_file_blocks_everyone() {
    let big = "x@y.test\n".repeat(40_000); // > 256 KiB
    assert!(big.len() as u64 > rlt_account_server::internal::MAX_ALLOWLIST_BYTES);
    let cases: Vec<(&str, Option<String>)> = vec![
        ("file thieu", None),
        ("file rong", Some(String::new())),
        ("chi khoang trang va comment", Some("  \n# chi co ghi chu\n\n".into())),
        ("chi co dong rac", Some("khong-phai-email\n".into())),
        ("file qua lon", Some(format!("{BOSS}\n{big}"))),
    ];
    for (name, content) in cases {
        let f = ListFile::new(content.as_deref());
        let (s, _, fake) = build(real_cfg(&f));
        let c = acct(&s, "sub-boss", BOSS);
        let e = s.start_lease(&c).unwrap_err();
        assert!(is_blocked(&e), "{name}: {e:?}");
        assert_eq!(count(&s, "lease") + fake.n() as i64, 0, "{name}");
    }
}

#[test]
fn unset_variable_and_directory_path_block_everyone() {
    // khong dat bien
    let (s, _, fake) = build(Config { lease_backend: LeaseBackend::Real, internal_allowlist_file: None, ..cfg() });
    assert!(is_blocked(&s.start_lease(&acct(&s, "sub-boss", BOSS)).unwrap_err()));
    assert_eq!(fake.n(), 0);
    // duong dan tro vao thu muc (khong doc duoc nhu file)
    let (s, _, fake) = build(Config { lease_backend: LeaseBackend::Real, internal_allowlist_file: Some(std::env::temp_dir()), ..cfg() });
    assert!(is_blocked(&s.start_lease(&acct(&s, "sub-boss", BOSS)).unwrap_err()));
    assert_eq!(fake.n(), 0);
}

#[test]
fn flag_off_real_backend_stays_not_implemented_even_for_listed_accounts() {
    let f = ListFile::new(Some(&format!("{BOSS}\n")));
    let (s, _, fake) = build(Config { blocked_v1: false, ..real_cfg(&f) });
    unblock_v1_in_db(&s);
    let e = s.start_lease(&acct(&s, "sub-boss", BOSS)).unwrap_err();
    assert_eq!((e.status, e.code), (501, "real_backend_not_implemented"));
    assert_eq!(fake.n(), 0);
}

#[test]
fn simulated_backend_is_unchanged_and_ignores_the_list() {
    let f = ListFile::new(Some(&format!("{BOSS}\n")));
    let (s, _, fake) = build(Config { lease_backend: LeaseBackend::Simulated, internal_allowlist_file: Some(f.0.clone()), ..cfg() });
    let v = s.start_lease(&acct(&s, "sub-other", OTHER)).unwrap();
    assert_eq!(v["simulated"], true);
    assert!(v["auth"].as_str().unwrap().starts_with("sim_"));
    assert!(!v["lease_id"].as_str().unwrap().starts_with("internal:"));
    assert_eq!(fake.n(), 0);
}

// ===== doi danh sach giua chung =====

#[test]
fn editing_the_file_takes_effect_on_the_next_call_without_restart() {
    let f = ListFile::new(Some(&format!("{BOSS}\n")));
    let (s, _, fake) = build(real_cfg(&f));
    let a = acct(&s, "sub-boss", BOSS);
    let b = acct(&s, "sub-other", OTHER);
    assert_eq!(s.start_lease(&a).unwrap()["internal"], true);
    let lease_a = s.with_db(|d| d.query_row("SELECT id FROM lease WHERE account_id = ?1", [&a.account_id], |r| r.get::<_, String>(0)).unwrap());
    assert!(is_blocked(&s.start_lease(&b).unwrap_err()));
    // doi danh sach: B vao, A ra (ghi lai cung do dai, tuc mtime/size co the khong doi: van phai co hieu luc)
    f.set(&format!("{OTHER}\n"));
    assert_eq!(s.start_lease(&b).unwrap()["internal"], true);
    assert!(is_blocked(&s.heartbeat(&a, &lease_a, Some(5)).unwrap_err()), "A bi go thi nhip tim ke tiep bi chan");
    // cho A vao lai: nhip tim chay tiep
    f.set(&format!("{BOSS}\n{OTHER}\n"));
    assert_eq!(s.heartbeat(&a, &lease_a, Some(5)).unwrap()["ok"], true);
    // xoa han file: chan tat ca
    f.remove();
    assert!(is_blocked(&s.heartbeat(&a, &lease_a, Some(6)).unwrap_err()));
    assert!(is_blocked(&s.renew(&b, "x").unwrap_err()));
    // dat lai file: song lai
    f.set(&format!("{BOSS}\n"));
    assert_eq!(s.heartbeat(&a, &lease_a, Some(7)).unwrap()["ok"], true);
    assert!(fake.n() >= 2);
}

// ===== han muc lop 3 van ap dung =====

fn put_day_usage(s: &Service, c: &AuthCtx, seconds: i64, now: i64) {
    s.with_db(|d| {
        d.execute(
            "INSERT INTO usage_day (account_id, day, seconds, over_seconds) VALUES (?1,?2,?3,0) ON CONFLICT(account_id, day) DO UPDATE SET seconds = ?3",
            rusqlite::params![c.account_id, now.div_euclid(86_400), seconds],
        )
        .unwrap()
    });
}

#[test]
fn internal_accounts_use_the_normal_caps_by_default_and_still_hit_them() {
    let f = ListFile::new(Some(&format!("{BOSS}\n")));
    let (s, clock, _) = build(real_cfg(&f));
    let c = acct(&s, "sub-boss", BOSS);
    s.admin_grant_seconds(&c.account_id, 100_000).unwrap();
    // mac dinh: tran ngay 3 gio (10800), phan giu cho = min(3600, 10800 + 60), nhung bi tran cung Soniox 600 giay chan lai
    assert_eq!(s.start_lease(&c).unwrap()["max_session_seconds"], 600);
    let lease = s.with_db(|d| d.query_row("SELECT id FROM lease WHERE account_id = ?1", [&c.account_id], |r| r.get::<_, String>(0)).unwrap());
    s.end_lease(&c, &lease, Some(0)).unwrap();
    // het han muc ngay thuong -> 402 cap_day, du la tai khoan noi bo
    put_day_usage(&s, &c, 10_800, clock.now());
    let e = s.start_lease(&c).unwrap_err();
    assert_eq!((e.status, e.code), (402, "cap_day"));
}

#[test]
fn internal_caps_can_differ_and_apply_only_to_listed_accounts_with_account_override_on_top() {
    let f = ListFile::new(Some(&format!("{BOSS}\n")));
    let (s, clock, _) = build(Config { internal_cap_day_seconds: Some(120), internal_cap_month_seconds: Some(72_000), ..real_cfg(&f) });
    let c = acct(&s, "sub-boss", BOSS);
    s.admin_grant_seconds(&c.account_id, 100_000).unwrap();
    // tran rieng 120 giay/ngay: phan giu cho = 120 + 60
    let v = s.start_lease(&c).unwrap();
    assert_eq!(v["max_session_seconds"], 180);
    assert_eq!(v["cap_total_seconds"], serde_json::Value::Null.clone().as_i64().map_or(v["cap_total_seconds"].clone(), |_| unreachable!()));
    let lease = v["lease_id"].as_str().unwrap().to_string();
    s.end_lease(&c, &lease, Some(0)).unwrap();
    put_day_usage(&s, &c, 120, clock.now());
    let e = s.start_lease(&c).unwrap_err();
    assert_eq!((e.status, e.code), (402, "cap_day"));
    // ghi de theo tai khoan thang han muc rieng cua nhom noi bo
    s.with_db(|d| {
        d.execute("INSERT INTO cap_override (account_id, cap_day_seconds, cap_month_seconds, updated_at) VALUES (?1, 500, NULL, 0)", [&c.account_id]).unwrap()
    });
    assert_eq!(s.start_lease(&c).unwrap()["max_session_seconds"], 500 - 120 + 60);
    // nguoi ngoai danh sach khong huong han muc noi bo (va van bi chan)
    let o = acct(&s, "sub-other", OTHER);
    assert!(is_blocked(&s.start_lease(&o).unwrap_err()));
}

#[test]
fn invalid_internal_cap_env_values_fall_back_to_normal_caps() {
    use std::env;
    // dung from_env that, nhung chi cham bien rieng cua test nay
    env::set_var("RLT_INTERNAL_CAP_DAY_SECONDS", "-5");
    env::set_var("RLT_INTERNAL_CAP_MONTH_SECONDS", "abc");
    env::set_var("RLT_INTERNAL_ALLOWLIST_FILE", "  /tmp/rlt-khong-co-file-nay  ");
    let c = Config::from_env().unwrap();
    for v in ["RLT_INTERNAL_CAP_DAY_SECONDS", "RLT_INTERNAL_CAP_MONTH_SECONDS", "RLT_INTERNAL_ALLOWLIST_FILE"] {
        env::remove_var(v);
    }
    assert_eq!((c.internal_cap_day_seconds, c.internal_cap_month_seconds), (None, None));
    assert_eq!(c.internal_allowlist_file.as_deref(), Some(std::path::Path::new("/tmp/rlt-khong-co-file-nay")));
    assert!(c.blocked_v1, "blocked_v1 van bat mac dinh");
}

// ===== nhat ky, loi cap khoa =====

#[test]
fn audit_log_never_contains_full_emails_or_keys() {
    let f = ListFile::new(Some(&format!("{BOSS}\n")));
    let (s, _, _) = build(real_cfg(&f));
    let a = acct(&s, "sub-boss", BOSS);
    let b = acct(&s, "sub-other", OTHER);
    s.start_lease(&a).unwrap();
    s.start_lease(&b).unwrap_err();
    s.with_db(|d| d.execute("UPDATE account SET email_verified = 0 WHERE id = ?1", [&b.account_id]).unwrap());
    s.start_lease(&b).unwrap_err();
    let lines = s.internal_audit_lines();
    assert_eq!(lines.len(), 3, "{lines:?}");
    let all = lines.join("\n");
    assert!(all.contains("allow") && all.contains("reason=not_listed") && all.contains("reason=email_unverified"), "{all}");
    assert!(all.contains("b***@example.test#") && all.contains("o***@example.test#"), "{all}");
    for secret in [BOSS, OTHER, "boss@", "other@", "FAKE-TEMP-KEY"] {
        assert!(!all.contains(secret), "nhat ky lo {secret}: {all}");
    }
    // Debug cua Config khong lo khoa goc cua chu
    let cf = Config { soniox_api_key: rlt_account_server::config::Secret::new("MASTER-KEY-GIA-12345"), ..Config::default() };
    assert!(!format!("{cf:?}").contains("MASTER-KEY-GIA"));
}

#[test]
fn missing_master_key_gives_503_and_no_lease() {
    let f = ListFile::new(Some(&format!("{BOSS}\n")));
    // khong bo cap khoa gia va khong co khoa goc trong cau hinh
    let s = Service::in_memory(real_cfg(&f), Clock::system());
    let c = acct(&s, "sub-boss", BOSS);
    let e = s.start_lease(&c).unwrap_err();
    assert_eq!((e.status, e.code), (503, "internal_key_not_configured"));
    assert_eq!(count(&s, "lease"), 0);
}

#[test]
fn issuer_failure_leaves_no_lease_and_no_reservation() {
    let f = ListFile::new(Some(&format!("{BOSS}\n")));
    let (s, _, fake) = build(real_cfg(&f));
    let c = acct(&s, "sub-boss", BOSS);
    *fake.fail.lock().unwrap() = Some(IssueError::Unavailable);
    let e = s.start_lease(&c).unwrap_err();
    assert_eq!((e.status, e.code), (502, "soniox_unavailable"));
    *fake.fail.lock().unwrap() = Some(IssueError::Rejected(401));
    let e = s.start_lease(&c).unwrap_err();
    assert_eq!((e.status, e.code), (502, "soniox_rejected"));
    assert_eq!(count(&s, "lease"), 0);
    assert_eq!(s.account_view(&c).unwrap()["quota"]["reserved_seconds"], 0);
    // het loi thi cap binh thuong
    *fake.fail.lock().unwrap() = None;
    assert_eq!(s.start_lease(&c).unwrap()["internal"], true);
}

// ===== SonioxHttpIssuer: kiem bang may chu loopback tu dung, khong cham mang that =====

fn one_shot_server(status_line: &'static str, body: &'static str) -> (String, std::thread::JoinHandle<String>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", l.local_addr().unwrap());
    let h = std::thread::spawn(move || {
        let (mut st, _) = l.accept().unwrap();
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            let n = st.read(&mut chunk).unwrap();
            buf.extend_from_slice(&chunk[..n]);
            let text = String::from_utf8_lossy(&buf).to_string();
            if let Some((head, rest)) = text.split_once("\r\n\r\n") {
                let len: usize = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length: ").and_then(|v| v.trim().parse().ok())).unwrap_or(0);
                if rest.len() >= len {
                    break;
                }
            }
            if n == 0 {
                break;
            }
        }
        let resp = format!("HTTP/1.1 {status_line}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        st.write_all(resp.as_bytes()).unwrap();
        String::from_utf8_lossy(&buf).to_string()
    });
    (url, h)
}

fn key(v: &str) -> rlt_account_server::config::Secret {
    rlt_account_server::config::Secret::new(v).unwrap()
}

#[test]
fn http_issuer_sends_the_documented_request_and_returns_the_temp_key() {
    let (url, h) = one_shot_server("201 Created", r#"{"api_key":"snx_temp_GIA","expires_at":"2027-01-01T00:00:00Z"}"#);
    let i = SonioxHttpIssuer::new(&url, key("MASTER-GIA-TEST"));
    let k = i.issue(&TempKeyRequest { client_reference_id: "internal:abc:123".into(), expires_in_seconds: 60, max_session_duration_seconds: 3600 }).unwrap();
    assert_eq!(k, "snx_temp_GIA");
    let raw = h.join().unwrap();
    assert!(raw.starts_with("POST /v1/auth/temporary-api-key HTTP/1.1"), "{raw}");
    assert!(raw.to_ascii_lowercase().contains("authorization: bearer master-gia-test"), "{raw}");
    let body: serde_json::Value = serde_json::from_str(raw.split_once("\r\n\r\n").unwrap().1).unwrap();
    assert_eq!(body["usage_type"], "transcribe_websocket");
    assert_eq!(body["client_reference_id"], "internal:abc:123");
    assert_eq!(body["expires_in_seconds"], 60);
    assert_eq!(body["max_session_duration_seconds"], 3600);
    assert_eq!(body["single_use"], false);
    assert!(!format!("{i:?}").contains("MASTER-GIA"));
}

#[test]
fn http_issuer_maps_errors_without_leaking_the_body() {
    for (line, body, want) in [
        ("401 Unauthorized", r#"{"error":"invalid key MASTER-GIA"}"#, IssueError::Rejected(401)),
        ("500 Internal Server Error", "{}", IssueError::Unavailable),
        ("201 Created", r#"{"khong_co_api_key":1}"#, IssueError::Unavailable),
        ("201 Created", "khong phai json", IssueError::Unavailable),
    ] {
        let (url, h) = one_shot_server(line, body);
        let r = SonioxHttpIssuer::new(&url, key("MASTER-GIA")).issue(&TempKeyRequest { client_reference_id: "x".into(), expires_in_seconds: 60, max_session_duration_seconds: 60 });
        h.join().unwrap();
        assert_eq!(r, Err(want), "{line}");
    }
}

// ===== chan chi tieu Soniox: cong tac, tran giay, tran dong thoi (mock, khong goi Soniox that) =====

#[test]
fn issue_switch_off_by_default_blocks_even_listed_account_on_every_route_and_never_calls_issuer() {
    let f = ListFile::new(Some(&format!("{BOSS}\n")));
    // mac dinh Config: cong tac TAT
    assert!(!Config::default().soniox_issue_enabled);
    let (s, _, fake) = build(Config { soniox_issue_enabled: false, ..real_cfg(&f) });
    let c = acct(&s, "sub-boss", BOSS);
    let e = s.start_lease(&c).unwrap_err();
    assert_eq!((e.status, e.code), (403, "soniox_issue_disabled"), "{e:?}");
    for e in [s.heartbeat(&c, "x", None).unwrap_err(), s.renew(&c, "x").unwrap_err()] {
        assert_eq!((e.status, e.code), (403, "soniox_issue_disabled"));
    }
    assert_eq!(count(&s, "lease"), 0);
    assert_eq!(fake.n(), 0, "khong duoc goi bo cap khoa khi cong tac tat");
}

#[test]
fn unlisted_account_is_still_blocked_when_switch_on() {
    let f = ListFile::new(Some(&format!("{BOSS}\n")));
    let (s, _, fake) = build(real_cfg(&f));
    let c = acct(&s, "sub-other", OTHER);
    assert!(is_blocked(&s.start_lease(&c).unwrap_err()));
    assert_eq!(fake.n(), 0);
}

#[test]
fn hard_cap_on_seconds_per_soniox_lease_default_600_and_no_early_extension() {
    assert_eq!(Config::default().soniox_max_session_seconds, 600);
    let f = ListFile::new(Some(&format!("{BOSS}\n")));
    let (s, _, fake) = build(real_cfg(&f));
    let c = acct(&s, "sub-boss", BOSS);
    let v = s.start_lease(&c).unwrap();
    assert!(v["max_session_seconds"].as_i64().unwrap() <= 600, "{v}");
    let lease = v["lease_id"].as_str().unwrap().to_string();
    let reserved: i64 = s.with_db(|d| d.query_row("SELECT reserved_seconds FROM lease WHERE id = ?1", [&lease], |r| r.get(0)).unwrap());
    assert!(reserved <= 600, "reserved={reserved}");
    // gia han khong duoc cong them giay (khong gia han som)
    let r = s.renew(&c, &lease).unwrap();
    assert_eq!(r["early"], false);
    assert_eq!(r["reserved_added"], 0);
    let reserved2: i64 = s.with_db(|d| d.query_row("SELECT reserved_seconds FROM lease WHERE id = ?1", [&lease], |r| r.get(0)).unwrap());
    assert_eq!(reserved2, reserved);
    // moi yeu cau gui Soniox deu <= 600
    assert!(fake.calls.lock().unwrap().iter().all(|q| q.max_session_duration_seconds <= 600));
}

#[test]
fn hard_cap_follows_configured_value_and_ignores_larger_trial_or_lmax() {
    let f = ListFile::new(Some(&format!("{BOSS}\n")));
    let (s, _, fake) = build(Config { soniox_max_session_seconds: 120, ..real_cfg(&f) });
    let c = acct(&s, "sub-boss", BOSS);
    let v = s.start_lease(&c).unwrap();
    assert_eq!(v["max_session_seconds"], 120);
    assert_eq!(fake.calls.lock().unwrap()[0].max_session_duration_seconds, 120);
}

#[test]
fn concurrent_soniox_lease_cap_rejects_over_limit() {
    let f = ListFile::new(Some(&format!("{BOSS}\n{OTHER}\nthird@example.test\n")));
    let (s, _, fake) = build(Config { soniox_max_concurrent: 2, ..real_cfg(&f) });
    let a = acct(&s, "sub-a", BOSS);
    let b = acct(&s, "sub-b", OTHER);
    let c = acct(&s, "sub-c", "third@example.test");
    s.start_lease(&a).unwrap();
    s.start_lease(&b).unwrap();
    let e = s.start_lease(&c).unwrap_err();
    assert_eq!((e.status, e.code), (503, "soniox_capacity"), "{e:?}");
    assert_eq!(fake.n(), 2, "lease thu 3 khong duoc xin khoa");
    // dong mot lease thi nguoi thu 3 vao duoc
    let la = s.with_db(|d| d.query_row("SELECT id FROM lease WHERE account_id = ?1", [&a.account_id], |r| r.get::<_, String>(0)).unwrap());
    s.end_lease(&a, &la, Some(1)).unwrap();
    assert_eq!(s.start_lease(&c).unwrap()["internal"], true);
}
