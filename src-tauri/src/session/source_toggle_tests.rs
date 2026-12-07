//! Cong tac nguon am thanh GIUA PHIEN (Micro / Am thanh he thong).
//!
//! Hai loi can chan: (1) bat dau khi mot nguon tat roi bat giua phien thi nguon do van khong duoc thu;
//! (2) bat dau khi nguon bat roi tat giua phien thi nguon do van duoc thu. Dung dung quy tac Tam dung khi tat het:
//! dong luong Soniox (khong tinh tien), bat lai mot nguon thi mo luong Soniox moi.
//!
//! Hoan toan gia lap: nguon am gia (do test day tung khung co gia tri nhan dang: micro 1000, he thong 2000, tron 3000)
//! va Soniox gia tren loopback dem ket noi va ghi lai tung khung. KHONG dung khoa Soniox that, 0 phut luong that.

use super::service::{RecordMode, SessionService, StartParams, UiEvent, UiSink};
use futures_util::{SinkExt, StreamExt};
use rlt_core::{
    AudioError, AudioMessage, AudioSink, AudioSource, AudioSourceKind, AudioSourceProvider,
    PcmFrame, SessionState,
};
use rlt_secrets::InMemorySecretStore;
use rlt_store::Store;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::net::TcpListener;
use tokio_tungstenite::accept_hdr_async;
use tokio_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tokio_tungstenite::tungstenite::Message;

const MIC: i16 = 1000;
const SYS: i16 = 2000;
const BOTH: i16 = 3000;

// ---------------------------------------------------------------- nguon am gia co the doi giua phien

#[derive(Default)]
struct Side {
    started: AtomicBool,
    starts: AtomicUsize,
    sink: Mutex<Option<AudioSink>>,
    fail: Mutex<Option<AudioError>>,
}

#[derive(Default)]
struct Rig {
    mic: Arc<Side>,
    sys: Arc<Side>,
}

impl Rig {
    fn side(&self, k: AudioSourceKind) -> &Arc<Side> {
        match k {
            AudioSourceKind::Microphone => &self.mic,
            AudioSourceKind::System => &self.sys,
        }
    }
    fn capturing(&self, k: AudioSourceKind) -> bool {
        self.side(k).started.load(Ordering::SeqCst)
    }
    fn starts(&self, k: AudioSourceKind) -> usize {
        self.side(k).starts.load(Ordering::SeqCst)
    }
    fn fail_start(&self, k: AudioSourceKind, e: Option<AudioError>) {
        *self.side(k).fail.lock().unwrap() = e;
    }
    /// Giong phan cung that: dang thu thi moi co khung; da dung thi khong co gi.
    fn push(&self, k: AudioSourceKind, v: i16) {
        if self.capturing(k) {
            self.push_raw(k, v);
        }
    }
    /// Khung tre/lac con sot lai du nguon da dung: he thong KHONG duoc dua no len Soniox.
    fn push_raw(&self, k: AudioSourceKind, v: i16) {
        if let Some(s) = &*self.side(k).sink.lock().unwrap() {
            let _ = s.send(AudioMessage::Frame(PcmFrame {
                samples: vec![v; 1600],
            }));
        }
    }
}

struct FakeSource(Arc<Side>);
impl AudioSource for FakeSource {
    fn start(&mut self, sink: AudioSink) -> Result<(), AudioError> {
        if let Some(e) = self.0.fail.lock().unwrap().clone() {
            return Err(e);
        }
        *self.0.sink.lock().unwrap() = Some(sink);
        self.0.starts.fetch_add(1, Ordering::SeqCst);
        self.0.started.store(true, Ordering::SeqCst);
        Ok(())
    }
    fn stop(&mut self) {
        self.0.started.store(false, Ordering::SeqCst);
    }
}

struct RigProvider(Arc<Rig>);
impl AudioSourceProvider for RigProvider {
    fn open(&self, kind: AudioSourceKind) -> Result<Box<dyn AudioSource>, AudioError> {
        Ok(Box::new(FakeSource(self.0.side(kind).clone())))
    }
}

// ---------------------------------------------------------------- Soniox gia dem ket noi

#[derive(Default, Clone)]
struct Conn {
    /// Mau dau cua tung khung nhi phan nhan duoc (de biet khung do tu micro, he thong hay tron).
    frames: Vec<i16>,
    /// Da nhan khung TEXT rong (dong luong dung giao thuc) va tra `finished`.
    closed: bool,
}
type Conns = Arc<Mutex<Vec<Conn>>>;

async fn fake_soniox_counting() -> (String, Conns) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    let conns: Conns = Arc::new(Mutex::new(Vec::new()));
    let shared = conns.clone();
    tokio::spawn(async move {
        while let Ok((tcp, _)) = listener.accept().await {
            let shared = shared.clone();
            tokio::spawn(async move {
                #[allow(clippy::result_large_err)]
                let cb = |_: &Request, r: Response| -> Result<Response, ErrorResponse> { Ok(r) };
                let Ok(mut ws) = accept_hdr_async(tcp, cb).await else {
                    return;
                };
                let _ = ws.next().await; // khung cau hinh
                let idx = {
                    let mut g = shared.lock().unwrap();
                    g.push(Conn::default());
                    g.len() - 1
                };
                while let Some(Ok(msg)) = ws.next().await {
                    match msg {
                        Message::Binary(b) => {
                            let first = i16::from_le_bytes([b[0], b[1]]);
                            shared.lock().unwrap()[idx].frames.push(first);
                        }
                        Message::Text(t) if t.as_str().is_empty() => {
                            shared.lock().unwrap()[idx].closed = true;
                            ws.send(Message::Text(r#"{"tokens":[],"finished":true}"#.into()))
                                .await
                                .ok();
                            ws.close(None).await.ok();
                            return;
                        }
                        _ => {}
                    }
                }
            });
        }
    });
    (url, conns)
}

// ---------------------------------------------------------------- khung test

struct Harness {
    svc: SessionService,
    rig: Arc<Rig>,
    conns: Conns,
    events: Arc<Mutex<Vec<UiEvent>>>,
}

async fn harness(mode: RecordMode) -> Harness {
    let (url, conns) = fake_soniox_counting().await;
    let rig = Arc::new(Rig::default());
    let svc = SessionService::new(
        Arc::new(Mutex::new(Store::open_in_memory().unwrap())),
        Arc::new(InMemorySecretStore::new()),
        Arc::new(RigProvider(rig.clone())),
    )
    .with_soniox_url(url)
    .with_drain_timeout(Duration::from_secs(2));
    svc.save_key("fake-test-key-not-real").unwrap();
    svc.accept_consent().unwrap();
    let events = Arc::new(Mutex::new(Vec::new()));
    let ev2 = events.clone();
    let sink: UiSink = Arc::new(move |e| ev2.lock().unwrap().push(e));
    svc.start(
        StartParams {
            target_lang: "pt-PT".into(),
            listen_langs: vec!["en".into()],
            mode,
            title: Some("Cong tac nguon".into()),
            project_id: None,
        },
        sink,
    )
    .await
    .expect("phai bat dau duoc");
    Harness {
        svc,
        rig,
        conns,
        events,
    }
}

async fn until(mut f: impl FnMut() -> bool) -> bool {
    for _ in 0..200 {
        if f() {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    false
}

impl Harness {
    fn frames(&self, conn: usize) -> Vec<i16> {
        self.conns
            .lock()
            .unwrap()
            .get(conn)
            .map(|c| c.frames.clone())
            .unwrap_or_default()
    }
    fn conn_count(&self) -> usize {
        self.conns.lock().unwrap().len()
    }
    /// Day moi nguon dang thu mot khung cung gia tri cua no, lap lai cho den khi `pred` dung tren cac khung Soniox
    /// nhan duoc tu moc `from` (khung do test day vao hang doi nen den noi chung cham hon vai chuc ms).
    async fn pump_until(
        &self,
        conn: usize,
        from: usize,
        pred: impl Fn(&[i16]) -> bool,
    ) -> Vec<i16> {
        for _ in 0..120 {
            self.rig.push(AudioSourceKind::Microphone, MIC);
            self.rig.push(AudioSourceKind::System, SYS);
            tokio::time::sleep(Duration::from_millis(25)).await;
            let f = self.frames(conn);
            if f.len() > from && pred(&f[from..]) {
                return f[from..].to_vec();
            }
        }
        self.frames(conn).get(from..).unwrap_or(&[]).to_vec()
    }
    async fn wait_state(&self, s: SessionState) -> bool {
        until(|| self.svc.state() == s).await
    }
    async fn stop(&self) {
        let _ = self.svc.stop();
        until(|| self.svc.active_session_id().is_none()).await;
    }
}

use AudioSourceKind::{Microphone, System};

// ---------------------------------------------------------------- loi 1: bat giua phien phai thu duoc

async fn off_at_start_then_on_feeds_frames(started_with: RecordMode, late: AudioSourceKind) {
    let h = harness(started_with).await;
    let early_value = if late == Microphone { SYS } else { MIC };
    let late_value = if late == Microphone { MIC } else { SYS };
    // Truoc khi bat: chi nguon dang bat tren Soniox.
    let before = h
        .pump_until(0, 0, |f| f.contains(&early_value))
        .await;
    assert!(
        before.contains(&early_value),
        "nguon dang bat phai len Soniox: {before:?}"
    );
    assert!(!h.rig.capturing(late), "nguon tat khong duoc thu");

    h.svc
        .set_source(late, true)
        .await
        .expect("bat nguon giua phien phai thanh cong");
    assert!(h.rig.capturing(late), "bat roi thi phai mo thu nguon do");

    let from = h.frames(0).len();
    let after = h
        .pump_until(0, from, |f| f.contains(&BOTH))
        .await;
    assert!(
        after.contains(&BOTH),
        "sau khi bat, khung cua nguon moi phai duoc tron vao luong Soniox (mong {BOTH}, co {after:?}; \
         nguon moi gia tri {late_value})"
    );
    assert_eq!(h.conn_count(), 1, "bat mot nguon KHONG mo luong Soniox moi");
    h.stop().await;
}

#[tokio::test]
async fn mic_off_at_start_then_on_mid_session_is_captured() {
    // Bat dau chi am thanh he thong (micro tat), bat micro giua phien.
    off_at_start_then_on_feeds_frames(RecordMode::System, Microphone).await;
}

#[tokio::test]
async fn system_off_at_start_then_on_mid_session_is_captured() {
    // Bat dau chi micro (am thanh he thong tat), bat am thanh he thong giua phien.
    off_at_start_then_on_feeds_frames(RecordMode::Mic, System).await;
}

// ---------------------------------------------------------------- loi 2: tat giua phien phai ngung thu

async fn on_at_start_then_off_stops_capture_and_frames(off: AudioSourceKind) {
    let h = harness(RecordMode::Mixed).await;
    let first = h.pump_until(0, 0, |f| f.contains(&BOTH)).await;
    assert!(first.contains(&BOTH), "hai nguon deu bat: {first:?}");

    h.svc
        .set_source(off, false)
        .await
        .expect("tat nguon giua phien phai thanh cong");
    assert!(!h.rig.capturing(off), "tat roi thi phai ngung thu nguon do");
    assert!(h.rig.capturing(if off == Microphone { System } else { Microphone }));

    // Khung tre cua nguon da tat (con sot trong hang) cung khong duoc len Soniox.
    let from = h.frames(0).len();
    h.rig.push_raw(off, if off == Microphone { MIC } else { SYS });
    let (on_value, off_value) = if off == Microphone { (SYS, MIC) } else { (MIC, SYS) };
    let after = h.pump_until(0, from, |f| f.contains(&on_value)).await;
    assert!(after.contains(&on_value), "nguon con lai van chay: {after:?}");
    // Cho them de chac chan khong con khung tron nao tre.
    for _ in 0..4 {
        h.rig.push(Microphone, MIC);
        h.rig.push(System, SYS);
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
    let all_after = h.frames(0)[from..].to_vec();
    assert!(
        !all_after.contains(&BOTH) && !all_after.contains(&off_value),
        "khung cua nguon da tat khong duoc gui nua, thay: {all_after:?}"
    );
    assert_eq!(h.conn_count(), 1, "van chi mot luong Soniox (con mot nguon)");
    h.stop().await;
}

#[tokio::test]
async fn mic_on_at_start_then_off_mid_session_stops_capture_and_sending() {
    on_at_start_then_off_stops_capture_and_frames(Microphone).await;
}

#[tokio::test]
async fn system_on_at_start_then_off_mid_session_stops_capture_and_sending() {
    on_at_start_then_off_stops_capture_and_frames(System).await;
}

// ---------------------------------------------------------------- tat het = Tam dung; bat lai = luong moi

#[tokio::test]
async fn both_off_closes_soniox_stream_and_one_back_on_opens_a_new_one() {
    let h = harness(RecordMode::Mixed).await;
    assert!(h.pump_until(0, 0, |f| f.contains(&BOTH)).await.contains(&BOTH));

    h.svc.set_source(Microphone, false).await.expect("tat mic");
    h.svc.set_source(System, false).await.expect("tat he thong");
    assert!(
        h.wait_state(SessionState::Paused).await,
        "tat het hai nguon phai Tam dung phien (quy tac Tam dung)"
    );
    assert!(
        until(|| h.conns.lock().unwrap()[0].closed).await,
        "Tam dung phai dong luong Soniox dung giao thuc (khong tinh tien)"
    );
    assert!(!h.rig.capturing(Microphone) && !h.rig.capturing(System));
    assert!(
        h.events
            .lock()
            .unwrap()
            .iter()
            .any(|e| matches!(e, UiEvent::State { state: "paused" })),
        "giao dien phai nhan trang thai tam dung"
    );
    let n0 = h.frames(0).len();
    h.rig.push_raw(Microphone, MIC);
    h.rig.push_raw(System, SYS);
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(h.frames(0).len(), n0, "dang tam dung: khong gui them khung nao");
    assert_eq!(h.conn_count(), 1);

    // Bat lai MOT nguon: phien ghi tiep tren luong Soniox MOI.
    h.svc.set_source(Microphone, true).await.expect("bat lai mic");
    assert!(h.wait_state(SessionState::Recording).await, "bat lai thi ghi tiep");
    assert!(until(|| h.conn_count() == 2).await, "phai mo luong Soniox moi");
    let new_frames = h.pump_until(1, 0, |f| f.contains(&MIC)).await;
    assert!(
        new_frames.contains(&MIC) && !new_frames.contains(&SYS),
        "luong moi nhan micro, khong nhan he thong (da tat): {new_frames:?}"
    );
    h.stop().await;
}

#[tokio::test]
async fn resume_button_is_rejected_while_every_source_is_off() {
    let h = harness(RecordMode::Mixed).await;
    h.svc.set_source(Microphone, false).await.expect("tat mic");
    h.svc.set_source(System, false).await.expect("tat he thong");
    assert!(h.wait_state(SessionState::Paused).await);
    assert_eq!(
        h.svc.resume().unwrap_err(),
        "no_source",
        "khong nguon nao bat thi khong tiep tuc duoc, phai noi ro"
    );
    assert_eq!(h.svc.state(), SessionState::Paused);
    h.stop().await;
}

// ---------------------------------------------------------------- thieu quyen: bao loi ro, khong im lang

#[tokio::test]
async fn enabling_a_source_without_permission_reports_a_clear_error_and_changes_nothing() {
    let h = harness(RecordMode::Mic).await;
    h.rig.fail_start(
        System,
        Some(AudioError::Device(
            "permission: Screen Recording not granted".into(),
        )),
    );
    assert_eq!(
        h.svc.set_source(System, true).await.unwrap_err(),
        "permission_screen",
        "thieu quyen Ghi man hinh/am thanh he thong phai bao dung ma"
    );
    assert!(!h.rig.capturing(System));
    assert_eq!(h.svc.state(), SessionState::Recording, "phien van ghi tiep micro");

    h.rig.fail_start(System, None);
    h.rig.fail_start(
        Microphone,
        Some(AudioError::Device("microphone access denied".into())),
    );
    // Tat micro (con lai he thong) roi bat lai micro khi macOS da thu hoi quyen micro.
    h.svc.set_source(System, true).await.expect("he thong da co quyen");
    h.svc.set_source(Microphone, false).await.expect("tat mic");
    assert_eq!(
        h.svc.set_source(Microphone, true).await.unwrap_err(),
        "permission_mic"
    );
    assert!(!h.rig.capturing(Microphone));
    h.stop().await;
}

// ---------------------------------------------------------------- Tam dung thu cong khong bi cong tac tu bo

#[tokio::test]
async fn manual_pause_is_not_undone_by_toggling_a_source() {
    let h = harness(RecordMode::Mixed).await;
    h.svc.pause().unwrap();
    assert!(h.wait_state(SessionState::Paused).await);
    h.svc.set_source(Microphone, false).await.expect("tat mic");
    h.svc.set_source(Microphone, true).await.expect("bat mic");
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(
        h.svc.state(),
        SessionState::Paused,
        "nguoi dung tu bam Tam dung thi bat nguon khong duoc tu ghi tiep"
    );
    h.stop().await;
}
