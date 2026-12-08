//! KIEM THU THAT (bi `#[ignore]`, mac dinh KHONG chay): may chu tai khoan trong tien trinh voi backend THAT, tai khoan
//! nam trong allowlist noi bo, lay khoa Soniox TAM that qua `/v1/lease`, mo MOT luong that, gui am thanh ngan, roi
//! ket thuc lease. Ton tien Soniox that nen chi chay tay, moi luong duoi 5 phut.
//!
//! Dau vao qua bien moi truong (khong in gia tri):
//! - `RLT_REAL_KEY_FILE`: duong dan file khoa goc cua chu (chi doc trong tien trinh, khong ghi ra dau).
//! - `RLT_REAL_AUDIO`: file PCM s16le 16 kHz mono, toi da 60 giay.
//!
//! Chay: `RLT_REAL_KEY_FILE=... RLT_REAL_AUDIO=... cargo test -p rlt-account --test real_soniox -- --ignored --nocapture`

use reqwest::blocking::Client;
use rlt_account::{AccountClient, ClientConfig, LeaseApi, LoginOutcome, Opener};
use rlt_account_server::config::Secret;
use rlt_account_server::fake_google::FakeIdentity;
use rlt_account_server::http::serve;
use rlt_account_server::{Clock, Config, LeaseBackend, Service};
use rlt_secrets::InMemorySecretStore;
use rlt_soniox::{run_session, Auth, Event, SessionSettings, SonioxConfig};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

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

#[test]
#[ignore = "goi Soniox that, ton tien: chay tay"]
fn real_lease_gives_a_working_temp_key_for_one_short_stream() {
    let key_file = std::env::var("RLT_REAL_KEY_FILE").expect("RLT_REAL_KEY_FILE");
    let audio_file = std::env::var("RLT_REAL_AUDIO").expect("RLT_REAL_AUDIO");
    let master = std::fs::read_to_string(&key_file).expect("doc file khoa");
    let pcm = std::fs::read(&audio_file).expect("doc file am thanh");
    assert!(pcm.len() <= 16_000 * 2 * 60, "am thanh toi da 60 giay");

    let list = std::env::temp_dir().join(format!("rlt-real-allow-{}", std::process::id()));
    std::fs::write(&list, "real@example.test\n").unwrap();

    let cfg = Config {
        google_client_id: "test-client.apps.invalid".into(),
        fake_provider: true,
        lease_backend: LeaseBackend::Real,
        internal_allowlist_file: Some(list.clone()),
        soniox_api_key: Secret::new(master),
        ..Config::default()
    };
    assert!(cfg.internal_mode(), "blocked_v1 van bat");
    let svc = Arc::new(Service::in_memory(cfg, Clock::system()));
    let srv = serve(svc.clone(), "127.0.0.1:0", None).unwrap();
    svc.fake.set_next(FakeIdentity { sub: "real-1".into(), email: "real@example.test".into(), verified: true });

    let mut cc = ClientConfig::new(&srv.url(), "dev-real", "May thu");
    cc.login_timeout = Duration::from_secs(10);
    let c = AccountClient::new(cc, Arc::new(InMemorySecretStore::new()), browser());
    let flow = c.start_login().unwrap();
    let no = AtomicBool::new(false);
    if let LoginOutcome::NeedsTerms { pending, .. } = c.complete_login(flow, &no).unwrap() {
        c.resume_login(pending, true, None).unwrap();
    }

    let g = c.start("real-req-1").expect("lease that");
    assert!(g.ws_url.starts_with("wss://") && g.ws_url.contains("soniox.com"));
    assert!(!g.key.expose().is_empty());
    println!("lease ok: max_session_seconds={} expires_in={}", g.max_session_seconds, g.expires_in_seconds);

    let t0 = Instant::now();
    let (segments, connected, failed) = tokio::runtime::Runtime::new().unwrap().block_on(async {
        let mut sc = SonioxConfig::new("pt");
        sc.url = g.ws_url.clone();
        sc.listen_languages = vec!["en".into()];
        let (atx, arx) = mpsc::channel(64);
        let (etx, mut erx) = mpsc::channel(256);
        let task = tokio::spawn(run_session(SessionSettings::new(sc), Auth::new(g.key.expose()), arx, etx));
        // 100 ms moi khung, nhu thoi gian thuc nhung nhanh hon 1 lan: gui theo nhip thuc de on dinh.
        tokio::spawn(async move {
            for chunk in pcm.chunks(3200) {
                if atx.send(chunk.to_vec()).await.is_err() {
                    return;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            tokio::time::sleep(Duration::from_secs(3)).await;
            // atx roi het pham vi -> het audio
        });
        let (mut seg, mut con, mut fail) = (0usize, false, None);
        let deadline = tokio::time::Instant::now() + Duration::from_secs(120);
        loop {
            match tokio::time::timeout_at(deadline, erx.recv()).await {
                Ok(Some(Event::Connected { .. })) => con = true,
                Ok(Some(Event::Segment { .. })) => seg += 1,
                Ok(Some(Event::Failed(e))) => {
                    fail = Some(format!("{e:?}"));
                    break;
                }
                Ok(Some(Event::Finished)) | Ok(None) | Err(_) => break,
                Ok(Some(_)) => {}
            }
        }
        let _ = task.await;
        (seg, con, fail)
    });
    let secs = t0.elapsed().as_secs();
    let e = c.end(&g.lease_id, secs).expect("end");
    println!("luong that: connected={connected} segments={segments} failed={failed:?} thoi_gian={secs}s charged={}", e.charged_seconds);
    let _ = std::fs::remove_file(list);
    assert!(connected, "khoa tam phai nhan duoc o Soniox that");
    assert!(failed.is_none(), "luong khong duoc loi: {failed:?}");
    assert!(segments >= 1, "phai co it nhat mot doan van ban");
}
