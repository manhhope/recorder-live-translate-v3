//! Client lease that (`AccountClient: LeaseApi`) + `LeaseSession` chay qua may chu tai khoan trong tien trinh
//! (nha cung cap Google GIA, backend lease GIA). Khong mang that, khong Google that, khong Soniox.

use reqwest::blocking::Client;
use rlt_account::{
    AccountClient, ClientConfig, Host, LeaseApi, LeaseSession, LoginOutcome, Opener, RunnerEvent,
};
use rlt_account_server::fake_google::FakeIdentity;
use rlt_account_server::http::{serve, ServerHandle};
use rlt_account_server::{Clock, Config, Service};
use rlt_guard::idle::RenewDecision;
use rlt_secrets::{InMemorySecretStore, SecretKind, SecretStore};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;

struct Rig {
    svc: Arc<Service>,
    clock: Clock,
    _srv: ServerHandle,
    base: String,
}

impl Rig {
    fn new(mut cfg: Config) -> Rig {
        cfg.google_client_id = "test-client.apps.invalid".into();
        cfg.fake_provider = true;
        let clock = Clock::system();
        let svc = Arc::new(Service::in_memory(cfg, clock.clone()));
        let srv = serve(svc.clone(), "127.0.0.1:0", None).unwrap();
        let base = srv.url();
        Rig { svc, clock, _srv: srv, base }
    }
}

fn browser() -> Opener {
    Arc::new(|url: &str| {
        let url = url.to_string();
        std::thread::spawn(move || {
            let c = Client::builder().redirect(reqwest::redirect::Policy::none()).build().unwrap();
            if let Ok(r) = c.get(&url).send() {
                if let Some(loc) = r.headers().get("location").and_then(|l| l.to_str().ok()) {
                    let _ = c.get(loc).send();
                }
            }
        });
        true
    })
}

fn signed_in(rig: &Rig, sub: &str, email: &str, device: &str) -> (AccountClient, Arc<InMemorySecretStore>) {
    rig.svc.fake.set_next(FakeIdentity { sub: sub.into(), email: email.into(), verified: true });
    let st = Arc::new(InMemorySecretStore::new());
    let mut cc = ClientConfig::new(&rig.base, device, "May thu");
    cc.login_timeout = Duration::from_secs(10);
    cc.retry_delays = vec![Duration::from_millis(10); 3];
    let c = AccountClient::new(cc, st.clone(), browser());
    let flow = c.start_login().unwrap();
    let no = AtomicBool::new(false);
    if let LoginOutcome::NeedsTerms { pending, .. } = c.complete_login(flow, &no).unwrap() {
        c.resume_login(pending, true, None).unwrap();
    }
    (c, st)
}

#[derive(Default)]
struct H {
    ev: Vec<RunnerEvent>,
}
impl Host for H {
    fn gate(&mut self, _n: u64, _e: Option<u64>) -> RenewDecision {
        RenewDecision::Go
    }
    fn event(&mut self, ev: RunnerEvent) {
        self.ev.push(ev);
    }
}

#[test]
fn start_heartbeat_end_roundtrip_over_http() {
    let rig = Rig::new(Config::default());
    let (c, _) = signed_in(&rig, "sub-1", "a@example.test", "dev-a");
    let g = c.start("req-1").unwrap();
    assert!(g.lease_id.contains(':'));
    assert_eq!(g.max_session_seconds, 3600);
    assert!(g.key.expose().starts_with("sim_"), "khoa gia cua backend mo phong");
    assert!(g.ws_url.starts_with("wss://"));
    assert!(!format!("{g:?}").contains(g.key.expose()), "Debug khong in khoa");
    assert!(!g.replayed);

    rig.clock.advance(60);
    let hb = c.heartbeat(&g.lease_id, 60).unwrap();
    assert!(!hb.ended);
    assert!(hb.remaining_seconds > 0);

    rig.clock.advance(30);
    let e = c.end(&g.lease_id, 90).unwrap();
    assert_eq!(e.charged_seconds, 90);
    assert_eq!(e.remaining_seconds, 3600 - 90);
}

#[test]
fn same_request_id_replays_the_same_lease() {
    let rig = Rig::new(Config::default());
    let (c, _) = signed_in(&rig, "sub-1", "a@example.test", "dev-a");
    let a = c.start("req-same").unwrap();
    let b = c.start("req-same").unwrap();
    assert_eq!(a.lease_id, b.lease_id, "idempotent: khong tao lease thu hai");
    assert!(b.replayed);
}

#[test]
fn second_lease_while_one_is_active_is_409_lease_active() {
    let rig = Rig::new(Config::default());
    let (c, _) = signed_in(&rig, "sub-1", "a@example.test", "dev-a");
    c.start("r1").unwrap();
    let e = c.start("r2").unwrap_err();
    assert_eq!((e.status, e.code.as_str()), (409, "lease_active"));
}

#[test]
fn early_renew_keeps_the_lease_and_resume_makes_a_new_one() {
    let rig = Rig::new(Config::default());
    let (c, _) = signed_in(&rig, "sub-1", "a@example.test", "dev-a");
    let g = c.start("r1").unwrap();
    rig.clock.advance(60);
    c.heartbeat(&g.lease_id, 60).unwrap();
    let r = c.renew(&g.lease_id, "renew-1", None).unwrap();
    assert_eq!(r.lease_id, g.lease_id, "gia han som: cung lease_id");
    // sau khi het han mat lien lac, noi lai bang resume_of_lease_id tao lease moi
    rig.clock.advance(400);
    let e = c.heartbeat(&g.lease_id, 60).unwrap_err();
    assert_eq!(e.code, "lease_ended", "TTL 180 s: server da dong lease");
    let n = c.renew(&g.lease_id, "renew-2", Some(&g.lease_id)).unwrap();
    assert_ne!(n.lease_id, g.lease_id);
}

#[test]
fn day_cap_reached_gives_402_with_reset_time_and_runner_goes_fatal() {
    let rig = Rig::new(Config { cap_day_seconds: 120, ..Config::default() });
    let (c, _) = signed_in(&rig, "sub-1", "a@example.test", "dev-a");
    let g = c.start("r1").unwrap();
    assert_eq!(g.max_session_seconds, 180, "dat truoc min(con lai 120 + 60, 3600)");
    rig.clock.advance(60);
    c.heartbeat(&g.lease_id, 60).unwrap();
    rig.clock.advance(60);
    c.end(&g.lease_id, 120).unwrap();
    let e = c.start("r2").unwrap_err();
    assert_eq!((e.status, e.code.as_str()), (402, "cap_day"));
    assert!(e.is_final());
    assert!(e.resets_at.is_some_and(|t| t > rig.clock.now()), "co gio mo lai han muc: {e:?}");
    assert_eq!(e.cap_type.as_deref(), Some("day"));
}

#[test]
fn not_signed_in_is_final_reauth_and_never_retried() {
    let rig = Rig::new(Config::default());
    let st = Arc::new(InMemorySecretStore::new());
    let c = AccountClient::new(ClientConfig::new(&rig.base, "dev-x", "May"), st, browser());
    let e = c.start("r1").unwrap_err();
    assert_eq!(e.status, 401);
    assert!(e.is_final());
}

#[test]
fn revoked_session_token_is_dropped_on_401() {
    let rig = Rig::new(Config::default());
    let (c, st) = signed_in(&rig, "sub-1", "a@example.test", "dev-a");
    assert!(st.exists(SecretKind::SessionToken).unwrap());
    rig.clock.advance(60 * 60 * 24 * 400); // qua han phien
    let e = c.start("r1").unwrap_err();
    assert_eq!(e.code, "reauth_required");
    assert!(!st.exists(SecretKind::SessionToken).unwrap(), "ma phien het han bi xoa khoi kho");
}

#[test]
fn network_failure_is_status_0_and_retryable() {
    let rig = Rig::new(Config::default());
    let (_c, st) = signed_in(&rig, "sub-1", "a@example.test", "dev-a");
    // cung ma phien trong kho, nhung tro vao cong khong ai nghe
    let mut cc = ClientConfig::new("http://127.0.0.1:1", "dev-a", "May");
    cc.retry_delays = vec![];
    let dead = AccountClient::new(cc, st, browser());
    let e = dead.start("r1").unwrap_err();
    assert!(e.is_network(), "{e:?}");
    assert!(!e.is_final(), "mat mang thi duoc thu lai");
}

#[test]
fn lease_session_runs_a_full_session_against_the_server_with_early_renew() {
    let rig = Rig::new(Config::default());
    let (c, _) = signed_in(&rig, "sub-1", "a@example.test", "dev-a");
    let api: Arc<dyn LeaseApi> = Arc::new(c);
    let g = api.start("r-sess").unwrap();
    let first = g.lease_id.clone();
    let mut s = LeaseSession::new(api.clone(), g, 0);
    let mut h = H::default();
    // 55 phut troi qua, moi phut: dong ho server va dong ho app cung nhich
    let mut now = 0u64;
    while now <= 55 * 60_000 {
        rig.clock.advance(1);
        s.set_reported(now, now / 1000, &mut h);
        s.tick(now, &mut h);
        now += 1000;
    }
    assert!(!h.ev.iter().any(|e| matches!(e, RunnerEvent::Fatal { .. } | RunnerEvent::Offline { .. })), "{:?}", h.ev);
    assert_eq!(s.lease_id(), first, "gia han som giu cung lease_id; chua toi bien nen chua doi luong");
    let e = s.end().unwrap();
    assert!(e.charged_seconds >= 3290, "da tinh {} giay", e.charged_seconds);
}

/// Nha cung cap lease co cong tat "mat ket noi": dung de mo phong mang chet / may chu khoi dong lai nhieu phut.
struct Flaky {
    inner: Arc<dyn LeaseApi>,
    down: std::sync::atomic::AtomicBool,
}
impl Flaky {
    fn check(&self) -> Result<(), rlt_account::LeaseError> {
        if self.down.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(rlt_account::LeaseError { status: 0, code: "offline".into(), retry_after_ms: None, resets_at: None, cap_type: None });
        }
        Ok(())
    }
}
impl LeaseApi for Flaky {
    fn start(&self, r: &str) -> Result<rlt_account::LeaseGrant, rlt_account::LeaseError> {
        self.check()?;
        self.inner.start(r)
    }
    fn heartbeat(&self, id: &str, rep: u64) -> Result<rlt_account::HeartbeatReply, rlt_account::LeaseError> {
        self.check()?;
        self.inner.heartbeat(id, rep)
    }
    fn renew(&self, id: &str, rid: &str, resume: Option<&str>) -> Result<rlt_account::LeaseGrant, rlt_account::LeaseError> {
        self.check()?;
        self.inner.renew(id, rid, resume)
    }
    fn end(&self, id: &str, rep: u64) -> Result<rlt_account::EndReply, rlt_account::LeaseError> {
        self.check()?;
        self.inner.end(id, rep)
    }
}

/// RV-L1 (hoi quy): ghi 600 s, mat ket noi 400 s (app van ghi am), noi lai bang `resume_of`. Lease moi o may chu bat dau
/// tu 0 giay nen app chi duoc bao so giay cua RIENG lease moi. Truoc khi sua: tong charged = 1840 cho 1060 s am thanh that.
#[test]
fn rv_l1_resume_after_ttl_close_does_not_double_charge() {
    let rig = Rig::new(Config::default());
    let (c, _) = signed_in(&rig, "sub-1", "a@example.test", "dev-a");
    let flaky = Arc::new(Flaky { inner: Arc::new(c), down: std::sync::atomic::AtomicBool::new(false) });
    let api: Arc<dyn LeaseApi> = flaky.clone();
    let g = api.start("r-resume").unwrap();
    let first = g.lease_id.clone();
    let mut s = LeaseSession::new(api.clone(), g, 0);
    let mut h = H::default();
    let now_c = std::cell::Cell::new(0u64);
    let step = |s: &mut LeaseSession, h: &mut H, secs: u64| {
        for _ in 0..secs {
            rig.clock.advance(1);
            now_c.set(now_c.get() + 1000);
            let now = now_c.get();
            s.set_reported(now, now / 1000, h);
            s.tick(now, h);
        }
    };
    step(&mut s, &mut h, 600); // ghi am binh thuong, nhip tim moi 60 s
    flaky.down.store(true, std::sync::atomic::Ordering::SeqCst);
    step(&mut s, &mut h, 400); // mat ket noi: may chu dong lease theo TTL 180 s, app van ghi
    flaky.down.store(false, std::sync::atomic::Ordering::SeqCst);
    // song lai: nhip tim ke tiep nhan 410 `lease_ended`, app noi lai bang resume_of va chay tiep
    let mut guard = 0;
    while !h.ev.iter().any(|e| matches!(e, RunnerEvent::ResumeStream(_))) {
        step(&mut s, &mut h, 1);
        guard += 1;
        assert!(guard < 300, "khong noi lai duoc: {:?}", h.ev);
    }
    assert_ne!(s.lease_id(), first, "lease moi sau khi noi lai");
    // ghi tiep tren lease moi cho toi khi tong audio that = 1060 s (vi du cua bao cao review)
    let target = 1060u64.max(now_c.get() / 1000 + 60);
    while now_c.get() / 1000 < target {
        step(&mut s, &mut h, 1);
    }
    let real_audio = now_c.get() / 1000;
    let e = s.end().unwrap();
    let rows: Vec<(String, String, i64, i64)> = rig.svc.with_db(|db| {
        let mut st = db.prepare("SELECT id, state, charged_seconds, reported_seconds FROM lease ORDER BY started_at, rowid").unwrap();
        st.query_map((), |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))).unwrap().map(|x| x.unwrap()).collect()
    });
    let total: i64 = rows.iter().map(|r| r.2).sum();
    eprintln!("audio that = {real_audio} s; charged tung lease = {rows:?}; tong = {total}; lease moi charged = {}", e.charged_seconds);
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert_eq!(rows[0].1, "expired", "lease cu bi dong theo TTL");
    assert!(
        e.charged_seconds < 200,
        "lease moi chi chay vai chuc giay, khong duoc tinh lai ca phien: {}",
        e.charged_seconds
    );
    assert!(rows[1].3 < 200, "reported tren lease moi la so giay RIENG: {rows:?}");
    assert!(total <= real_audio as i64 + 180, "tong {total} phai gan audio that {real_audio} + phan bao thu cua TTL (<= 180)");
    assert_ne!(total, 1840, "bug cu: 780 + 1060");
}
