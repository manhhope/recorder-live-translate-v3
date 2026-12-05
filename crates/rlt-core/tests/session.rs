//! Kịch bản phiên ghi: nguồn âm GIẢ, server Soniox GIẢ trên loopback, store THẬT trong bộ nhớ.
//! Không gọi Soniox thật, không dùng khoá thật.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use rlt_core::{
    start_session, ActivityLog, AudioError, AudioMessage, AudioSink, AudioSource, CoreError,
    CoreEvent, DeviceEvent, PcmFrame, SessionConfig, SessionHandle, SessionState,
};
use rlt_soniox::{Auth, ReconnectPolicy, SessionSettings, SonioxConfig, SonioxError};
use rlt_store::Store;
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use tokio::time::timeout;
use tokio_tungstenite::accept_hdr_async;
use tokio_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tokio_tungstenite::tungstenite::Message;

const SID: &str = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
const FAKE_KEY: &str = "fake-test-key-not-real";

// ---------------------------------------------------------------- nguồn âm giả

#[derive(Default)]
struct FakeShared {
    sink: Option<AudioSink>,
    started: bool,
    stop_calls: usize,
}

#[derive(Clone, Default)]
struct FakeSource {
    shared: Arc<Mutex<FakeShared>>,
    fail_start: bool,
}

impl FakeSource {
    /// Đẩy một khung 100 ms.
    fn push(&self) {
        self.push_msg(AudioMessage::Frame(PcmFrame {
            samples: vec![0; 1600],
        }));
    }
    fn push_msg(&self, m: AudioMessage) {
        if let Some(s) = &self.shared.lock().unwrap().sink {
            let _ = s.send(m);
        }
    }
    fn stop_calls(&self) -> usize {
        self.shared.lock().unwrap().stop_calls
    }
}

impl AudioSource for FakeSource {
    fn start(&mut self, sink: AudioSink) -> Result<(), AudioError> {
        if self.fail_start {
            return Err(AudioError::Device("khong co micro".into()));
        }
        let mut s = self.shared.lock().unwrap();
        s.sink = Some(sink);
        s.started = true;
        Ok(())
    }
    fn stop(&mut self) {
        let mut s = self.shared.lock().unwrap();
        s.started = false;
        s.stop_calls += 1;
        // Giữ sink: khung đã xếp hàng vẫn đọc được lúc drain.
    }
}

// ---------------------------------------------------------------- Soniox giả

#[derive(Clone, Copy)]
enum Script {
    /// Sau `after` khung binary gửi token final `start_ms`; đợi khung TEXT rỗng rồi `finished`.
    Tokens { after: usize, start_ms: i64 },
    /// Chỉ đợi khung TEXT rỗng, rồi gửi một đoạn dở và `finished` (đoạn đến TRONG lúc drain).
    TokensOnlyAtEnd,
    /// Sau `after` khung gửi ba câu chốt, nhãn người nói "1", "2", "1" (token gốc; token dịch mang nhãn lạ "9").
    Speakers { after: usize },
    /// Không bao giờ trả `finished`.
    Hang,
    /// Gửi lỗi JSON rồi đóng.
    Error(u16, &'static str),
}

#[derive(Default)]
struct Seen {
    binary_frames: usize,
    empty_text: usize,
}

struct Server {
    url: String,
    seen: Arc<Mutex<Seen>>,
    conns: Arc<Mutex<usize>>,
}

async fn spawn_server(scripts: Vec<Script>) -> Server {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Seen::default()));
    let conns = Arc::new(Mutex::new(0usize));
    let (seen2, conns2) = (seen.clone(), conns.clone());
    tokio::spawn(async move {
        for script in scripts {
            let Ok((tcp, _)) = listener.accept().await else {
                return;
            };
            *conns2.lock().unwrap() += 1;
            let seen = seen2.clone();
            tokio::spawn(async move {
                #[allow(clippy::result_large_err)]
                let cb =
                    |_: &Request, resp: Response| -> Result<Response, ErrorResponse> { Ok(resp) };
                let Ok(mut ws) = accept_hdr_async(tcp, cb).await else {
                    return;
                };
                let _ = ws.next().await; // tin nhắn cấu hình
                match script {
                    Script::Error(code, ty) => {
                        let m = format!(
                            r#"{{"error_code":{code},"error_type":"{ty}","error_message":"x"}}"#
                        );
                        ws.send(Message::Text(m.into())).await.ok();
                        ws.close(None).await.ok();
                    }
                    Script::Tokens { .. }
                    | Script::Speakers { .. }
                    | Script::TokensOnlyAtEnd
                    | Script::Hang => {
                        let mut frames = 0usize;
                        while let Some(Ok(msg)) = ws.next().await {
                            match msg {
                                Message::Binary(_) => {
                                    frames += 1;
                                    seen.lock().unwrap().binary_frames += 1;
                                    if let Script::Speakers { after } = script {
                                        if frames == after {
                                            let mut toks = String::new();
                                            for (i, (spk, text)) in [
                                                ("1", "Hello everyone here."),
                                                ("2", "Good morning to you all."),
                                                ("1", "Let us begin the meeting."),
                                            ]
                                            .iter()
                                            .enumerate()
                                            {
                                                let st = i as i64 * 3000;
                                                toks.push_str(&format!(
                                                    r#"{{"text":"{text}","start_ms":{st},"end_ms":{},"is_final":true,"language":"en","translation_status":"original","speaker":"{spk}"}},
 {{"text":"Traduzido.","is_final":true,"language":"pt","translation_status":"translation","speaker":"9"}},
 {{"text":"<end>","is_final":true}},"#,
                                                    st + 2000
                                                ));
                                            }
                                            toks.pop();
                                            let m = format!(r#"{{"tokens":[{toks}]}}"#);
                                            ws.send(Message::Text(m.into())).await.ok();
                                        }
                                    }
                                    if let Script::Tokens { after, start_ms } = script {
                                        if frames == after {
                                            let m = format!(
                                                r#"{{"tokens":[
 {{"text":"Hello world.","start_ms":{start_ms},"end_ms":{},"is_final":true,"language":"en","translation_status":"original"}},
 {{"text":"Ola mundo.","is_final":true,"language":"pt","translation_status":"translation"}},
 {{"text":"<end>","is_final":true}}]}}"#,
                                                start_ms + 900
                                            );
                                            ws.send(Message::Text(m.into())).await.ok();
                                        }
                                    }
                                }
                                Message::Text(t) if t.as_str().is_empty() => {
                                    seen.lock().unwrap().empty_text += 1;
                                    match script {
                                        Script::Hang => continue,
                                        Script::TokensOnlyAtEnd => {
                                            let part = r#"{"tokens":[{"text":"Last words","start_ms":0,"end_ms":300,"is_final":true,"language":"en","translation_status":"original"}]}"#;
                                            ws.send(Message::Text(part.into())).await.ok();
                                        }
                                        _ => {}
                                    }
                                    ws.send(Message::Text(
                                        r#"{"tokens":[],"finished":true}"#.into(),
                                    ))
                                    .await
                                    .ok();
                                    ws.close(None).await.ok();
                                    return;
                                }
                                _ => {}
                            }
                        }
                    }
                }
            });
        }
    });
    Server { url, seen, conns }
}

// ---------------------------------------------------------------- khung test

struct Rig {
    handle: SessionHandle,
    events: mpsc::Receiver<CoreEvent>,
    source: FakeSource,
    store: Arc<Mutex<Store>>,
}

fn settings(url: &str) -> SessionSettings {
    let mut cfg = SonioxConfig::new("pt-PT");
    cfg.url = url.to_owned();
    let mut s = SessionSettings::new(cfg);
    s.reconnect = ReconnectPolicy {
        initial: Duration::from_millis(20),
        max: Duration::from_millis(80),
        rate_limited: Duration::from_millis(100),
        max_consecutive_failures: None,
    };
    s.keepalive_interval = Duration::from_secs(5);
    s.connect_timeout = Duration::from_secs(2);
    s
}

async fn rig(url: &str, drain: Duration) -> Rig {
    rig_with(url, drain, |_| {}).await
}

async fn rig_with(url: &str, drain: Duration, tweak: impl FnOnce(&mut SessionConfig)) -> Rig {
    let store = Arc::new(Mutex::new(Store::open_in_memory().unwrap()));
    let source = FakeSource::default();
    let (tx, events) = mpsc::channel(64);
    let mut cfg = SessionConfig::new(SID, "Reunião", "pt-PT", settings(url), Auth::new(FAKE_KEY));
    cfg.drain_timeout = drain;
    tweak(&mut cfg);
    let handle = start_session(cfg, Box::new(source.clone()), store.clone(), tx)
        .await
        .unwrap();
    Rig {
        handle,
        events,
        source,
        store,
    }
}

async fn next(r: &mut Rig) -> CoreEvent {
    timeout(Duration::from_secs(5), r.events.recv())
        .await
        .expect("het gio cho su kien")
        .expect("kenh dong")
}

/// Đọc cho tới khi `pick` trả Some; bỏ qua sự kiện khác.
async fn until<T>(r: &mut Rig, mut pick: impl FnMut(&CoreEvent) -> Option<T>) -> T {
    loop {
        let e = next(r).await;
        if let Some(v) = pick(&e) {
            return v;
        }
    }
}

fn session_status(r: &Rig) -> String {
    r.store
        .lock()
        .unwrap()
        .get_session(SID)
        .unwrap()
        .unwrap()
        .status
}

// ---------------------------------------------------------------- kịch bản

#[tokio::test]
async fn start_records_lines_into_store_and_emits_events() {
    let server = spawn_server(vec![Script::Tokens {
        after: 1,
        start_ms: 0,
    }])
    .await;
    let mut r = rig(&server.url, Duration::from_secs(3)).await;

    assert_eq!(
        next(&mut r).await,
        CoreEvent::StateChanged(SessionState::Recording)
    );
    assert_eq!(r.handle.state(), SessionState::Recording);
    assert_eq!(session_status(&r), "recording");

    r.source.push();
    let line = until(&mut r, |e| match e {
        CoreEvent::Line(l) => Some(l.clone()),
        _ => None,
    })
    .await;
    assert_eq!(line.seq, 1);
    assert_eq!(line.source_text, "Hello world.");
    assert_eq!(line.translated_text.as_deref(), Some("Ola mundo."));
    assert_eq!(line.source_lang, "en");
    assert_eq!(line.offset_ms, 0);
    assert_eq!(line.end_offset_ms, Some(900));

    // đã nằm trong store thật
    {
        let st = r.store.lock().unwrap();
        let rows = st.list_caption_lines(SID).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].source, "mic");
        assert_eq!(rows[0].source_text.as_deref(), Some("Hello world."));
        assert_eq!(rows[0].translation_status.as_deref(), Some("final"));
        assert_eq!(rows[0].target_lang.as_deref(), Some("pt-PT"));
    }

    // sự kiện thiết bị đi thẳng ra kênh
    r.source
        .push_msg(AudioMessage::Event(DeviceEvent::DeviceChanged));
    until(&mut r, |e| {
        matches!(e, CoreEvent::Device(DeviceEvent::DeviceChanged)).then_some(())
    })
    .await;

    r.handle.stop().unwrap();
    until(&mut r, |e| {
        matches!(e, CoreEvent::Stopped { .. }).then_some(())
    })
    .await;
}

#[tokio::test]
async fn pause_drops_frames_resume_continues_and_shifts_offsets() {
    // Tokens đến sau khung audio thứ 2 (khung đầu sau khi tiếp tục), start_ms = 200 (sau mốc tạm dừng 100 ms).
    let server = spawn_server(vec![Script::Tokens {
        after: 2,
        start_ms: 200,
    }])
    .await;
    let mut r = rig(&server.url, Duration::from_secs(3)).await;
    assert_eq!(
        next(&mut r).await,
        CoreEvent::StateChanged(SessionState::Recording)
    );

    r.source.push(); // 0-100 ms
    tokio::time::sleep(Duration::from_millis(100)).await;
    r.handle.pause().unwrap();
    assert_eq!(
        next(&mut r).await,
        CoreEvent::StateChanged(SessionState::Paused)
    );
    assert_eq!(r.handle.state(), SessionState::Paused);
    assert!(
        matches!(r.handle.pause(), Err(CoreError::Transition(_))),
        "khong tam dung 2 lan"
    );

    for _ in 0..3 {
        r.source.push(); // bị bỏ
    }
    tokio::time::sleep(Duration::from_millis(400)).await;
    r.handle.resume().unwrap();
    assert_eq!(
        next(&mut r).await,
        CoreEvent::StateChanged(SessionState::Recording)
    );
    assert!(matches!(r.handle.resume(), Err(CoreError::Transition(_))));

    r.source.push();
    let line = until(&mut r, |e| match e {
        CoreEvent::Line(l) => Some(l.clone()),
        _ => None,
    })
    .await;
    // 200 ms audio + ~400 ms tạm dừng
    assert!(
        line.offset_ms >= 550 && line.offset_ms < 2500,
        "offset {}",
        line.offset_ms
    );
    assert_eq!(line.end_offset_ms, Some(line.offset_ms + 900));

    r.handle.stop().unwrap();
    until(&mut r, |e| {
        matches!(e, CoreEvent::Stopped { .. }).then_some(())
    })
    .await;
    assert_eq!(
        server.seen.lock().unwrap().binary_frames,
        2,
        "khung luc tam dung khong duoc gui"
    );
}

#[tokio::test]
async fn stop_drains_queued_frames_and_collects_final_segment() {
    let server = spawn_server(vec![Script::TokensOnlyAtEnd]).await;
    let mut r = rig(&server.url, Duration::from_secs(3)).await;
    assert_eq!(
        next(&mut r).await,
        CoreEvent::StateChanged(SessionState::Recording)
    );

    r.source.push();
    r.source.push();
    r.handle.stop().unwrap();
    assert!(r.handle.stop().is_err(), "dung 2 lan phai bi tu choi");

    let mut order = Vec::new();
    loop {
        let e = next(&mut r).await;
        match e {
            CoreEvent::StateChanged(s) => order.push(format!("{s:?}")),
            // Chu chua chot cua token cuoi hien truoc dong chot (khong doi thu tu Line/Stopped).
            CoreEvent::Partial(_) => {}
            CoreEvent::Line(l) => {
                assert_eq!(l.source_text, "Last words");
                order.push("Line".into());
            }
            CoreEvent::Stopped { lines, drained, .. } => {
                assert_eq!(lines, 1);
                assert!(drained, "Soniox da bao finished");
                break;
            }
            other => panic!("su kien la: {other:?}"),
        }
    }
    assert_eq!(order, vec!["Stopping", "Line", "Idle"]);
    assert!(r.source.stop_calls() >= 1);
    assert_eq!(session_status(&r), "stopped");
    {
        let st = r.store.lock().unwrap();
        let s = st.get_session(SID).unwrap().unwrap();
        assert!(s.ended_at.is_some() && s.duration_ms.is_some());
        assert_eq!(st.count_caption_lines(SID).unwrap(), 1);
    }
    assert_eq!(
        server.seen.lock().unwrap().empty_text,
        1,
        "phai bao het audio cho Soniox"
    );
    r.handle.join().await;
}

#[tokio::test]
async fn stop_gives_up_after_drain_timeout() {
    let server = spawn_server(vec![Script::Hang]).await;
    let mut r = rig(&server.url, Duration::from_millis(300)).await;
    assert_eq!(
        next(&mut r).await,
        CoreEvent::StateChanged(SessionState::Recording)
    );
    r.source.push();
    r.handle.stop().unwrap();
    let t0 = std::time::Instant::now();
    let drained = until(&mut r, |e| match e {
        CoreEvent::Stopped { drained, .. } => Some(*drained),
        _ => None,
    })
    .await;
    assert!(!drained);
    assert!(t0.elapsed() < Duration::from_secs(3));
    assert_eq!(session_status(&r), "stopped");
}

#[tokio::test]
async fn error_408_reconnects_and_session_keeps_recording() {
    let server = spawn_server(vec![
        Script::Error(408, ""),
        Script::Tokens {
            after: 1,
            start_ms: 0,
        },
    ])
    .await;
    let mut r = rig(&server.url, Duration::from_secs(3)).await;
    assert_eq!(
        next(&mut r).await,
        CoreEvent::StateChanged(SessionState::Recording)
    );

    let (err, failures) = until(&mut r, |e| match e {
        CoreEvent::Reconnecting {
            error, failures, ..
        } => Some((error.clone(), *failures)),
        _ => None,
    })
    .await;
    assert_eq!(err, SonioxError::Timeout);
    assert_eq!(failures, 1);
    assert_eq!(
        r.handle.state(),
        SessionState::Recording,
        "408 khong duoc cat phien"
    );

    // luồng mới nhận audio và ghi dòng
    tokio::time::sleep(Duration::from_millis(150)).await;
    r.source.push();
    until(&mut r, |e| matches!(e, CoreEvent::Line(_)).then_some(())).await;
    assert_eq!(*server.conns.lock().unwrap(), 2);

    r.handle.stop().unwrap();
    until(&mut r, |e| {
        matches!(e, CoreEvent::Stopped { .. }).then_some(())
    })
    .await;
    assert_eq!(session_status(&r), "stopped");
}

#[tokio::test]
async fn quota_exhausted_stops_session_without_reconnect() {
    let server = spawn_server(vec![
        Script::Error(402, "organization_balance_exhausted"),
        Script::Tokens {
            after: 1,
            start_ms: 0,
        },
    ])
    .await;
    let mut r = rig(&server.url, Duration::from_secs(3)).await;

    let want = CoreError::Soniox(SonioxError::QuotaExhausted {
        error_type: "organization_balance_exhausted".into(),
    });
    let got = until(&mut r, |e| match e {
        CoreEvent::Failed(e) => Some(e.clone()),
        _ => None,
    })
    .await;
    assert_eq!(got, want);
    let Rig {
        handle,
        source,
        store,
        ..
    } = r;
    handle.join().await;
    let status = store
        .lock()
        .unwrap()
        .get_session(SID)
        .unwrap()
        .unwrap()
        .status;
    assert_eq!(status, "interrupted");
    assert!(source.stop_calls() >= 1, "phai nha micro khi phien chet");
    tokio::time::sleep(Duration::from_millis(250)).await;
    assert_eq!(
        *server.conns.lock().unwrap(),
        1,
        "het quota khong duoc noi lai"
    );
}

#[tokio::test]
async fn source_start_failure_marks_session_interrupted_and_returns_error() {
    let store = Arc::new(Mutex::new(Store::open_in_memory().unwrap()));
    let source = FakeSource {
        fail_start: true,
        ..Default::default()
    };
    let (tx, _rx) = mpsc::channel(8);
    let cfg = SessionConfig::new(
        SID,
        "x",
        "pt-PT",
        settings("ws://127.0.0.1:9"),
        Auth::new(FAKE_KEY),
    );
    let err = start_session(cfg, Box::new(source), store.clone(), tx)
        .await
        .err()
        .unwrap();
    assert!(matches!(err, CoreError::Audio(AudioError::Device(_))));
    let s = store.lock().unwrap().get_session(SID).unwrap().unwrap();
    assert_eq!(s.status, "interrupted");
}

// ---------------------------------------------------------------- nhãn người nói (ADR-20)

/// Đọc tới khi có `n` dòng, trả (sự kiện theo thứ tự, các dòng).
async fn collect_lines(r: &mut Rig, n: usize) -> Vec<CoreEvent> {
    let mut all = Vec::new();
    let mut lines = 0;
    while lines < n {
        let e = next(r).await;
        if matches!(e, CoreEvent::Line(_)) {
            lines += 1;
        }
        all.push(e);
    }
    all
}

fn speaker_tweak(c: &mut SessionConfig) {
    c.speaker_labels = true;
    c.soniox.config.speaker_diarization = true;
}

#[tokio::test]
async fn speaker_labels_on_single_source_writes_keys_speakers_and_emits_speaker_seen_before_line() {
    let server = spawn_server(vec![Script::Speakers { after: 1 }]).await;
    let mut r = rig_with(&server.url, Duration::from_secs(3), speaker_tweak).await;
    r.source.push();
    let evs = collect_lines(&mut r, 3).await;

    let seen: Vec<_> = evs
        .iter()
        .filter_map(|e| {
            if let CoreEvent::SpeakerSeen(i) = e {
                Some(i.clone())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        seen.iter()
            .map(|i| (i.speaker_key.as_str(), i.ordinal))
            .collect::<Vec<_>>(),
        [("mic:0:1", 1), ("mic:0:2", 2)]
    );
    assert_eq!(
        (
            seen[0].stream_tag.as_str(),
            seen[0].stream_epoch,
            seen[0].soniox_label.as_str()
        ),
        ("mic", 0, "1")
    );
    // SpeakerSeen luôn đến TRƯỚC dòng đầu tiên mang khoá đó.
    let pos = |pred: &dyn Fn(&CoreEvent) -> bool| evs.iter().position(pred).unwrap();
    let seen1 = pos(&|e| matches!(e, CoreEvent::SpeakerSeen(i) if i.speaker_key == "mic:0:1"));
    let line1 =
        pos(&|e| matches!(e, CoreEvent::Line(l) if l.speaker_key.as_deref() == Some("mic:0:1")));
    let seen2 = pos(&|e| matches!(e, CoreEvent::SpeakerSeen(i) if i.speaker_key == "mic:0:2"));
    let line2 =
        pos(&|e| matches!(e, CoreEvent::Line(l) if l.speaker_key.as_deref() == Some("mic:0:2")));
    assert!(seen1 < line1 && seen2 < line2);

    {
        let st = r.store.lock().unwrap();
        assert!(st.get_session(SID).unwrap().unwrap().speaker_labels);
        let rows = st.list_caption_lines(SID).unwrap();
        assert_eq!(
            rows.iter()
                .map(|x| x.speaker_key.clone().unwrap())
                .collect::<Vec<_>>(),
            ["mic:0:1", "mic:0:2", "mic:0:1"]
        );
        let spans = rows[0].speaker_spans_json.as_deref().unwrap();
        assert!(spans.contains("\"l\":\"1\""), "{spans}");
        let sp = st.list_session_speakers(SID).unwrap();
        assert_eq!(sp.len(), 2, "khoá lặp không thêm hàng");
        assert_eq!(
            (
                sp[0].stream_tag.as_str(),
                sp[0].ordinal,
                sp[0].display_name.clone()
            ),
            ("mic", 1, None)
        );
    }
    r.handle.stop().unwrap();
    until(&mut r, |e| {
        matches!(e, CoreEvent::Stopped { .. }).then_some(())
    })
    .await;
}

#[tokio::test]
async fn speaker_key_uses_mix_tag_for_mixed_sessions_and_not_the_line_source() {
    let server = spawn_server(vec![Script::Speakers { after: 1 }]).await;
    let mut r = rig_with(&server.url, Duration::from_secs(3), |c| {
        speaker_tweak(c);
        c.activity = Some(ActivityLog::new());
        c.audio_mode = Some("mixed");
    })
    .await;
    r.source.push();
    let evs = collect_lines(&mut r, 3).await;
    let keys: Vec<_> = evs
        .iter()
        .filter_map(|e| {
            if let CoreEvent::SpeakerSeen(i) = e {
                Some(i.speaker_key.clone())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        keys,
        ["mix:0:1", "mix:0:2"],
        "khoá theo luồng trộn, không theo mic/system của dòng"
    );
    {
        let st = r.store.lock().unwrap();
        assert_eq!(st.list_session_speakers(SID).unwrap()[0].stream_tag, "mix");
    }
    r.handle.stop().unwrap();
    until(&mut r, |e| {
        matches!(e, CoreEvent::Stopped { .. }).then_some(())
    })
    .await;
}

#[tokio::test]
async fn speaker_labels_off_ignores_labels_even_when_tokens_carry_them() {
    let server = spawn_server(vec![Script::Speakers { after: 1 }]).await;
    let mut r = rig(&server.url, Duration::from_secs(3)).await;
    r.source.push();
    let evs = collect_lines(&mut r, 3).await;
    assert!(!evs.iter().any(|e| matches!(e, CoreEvent::SpeakerSeen(_))));
    assert!(evs
        .iter()
        .all(|e| !matches!(e, CoreEvent::Line(l) if l.speaker_key.is_some())));
    {
        let st = r.store.lock().unwrap();
        assert!(!st.get_session(SID).unwrap().unwrap().speaker_labels);
        assert!(st.list_session_speakers(SID).unwrap().is_empty());
        assert!(st
            .list_caption_lines(SID)
            .unwrap()
            .iter()
            .all(|x| x.speaker_key.is_none() && x.speaker_spans_json.is_none()));
    }
    r.handle.stop().unwrap();
    until(&mut r, |e| {
        matches!(e, CoreEvent::Stopped { .. }).then_some(())
    })
    .await;
}

#[tokio::test]
async fn reconnect_bumps_the_epoch_so_the_same_label_becomes_a_new_speaker() {
    let server = spawn_server(vec![Script::Error(408, ""), Script::Speakers { after: 1 }]).await;
    let mut r = rig_with(&server.url, Duration::from_secs(3), speaker_tweak).await;
    until(&mut r, |e| {
        matches!(e, CoreEvent::Reconnecting { .. }).then_some(())
    })
    .await;
    tokio::time::sleep(Duration::from_millis(150)).await;
    r.source.push();
    let evs = collect_lines(&mut r, 3).await;
    let keys: Vec<_> = evs
        .iter()
        .filter_map(|e| {
            if let CoreEvent::SpeakerSeen(i) = e {
                Some(i.speaker_key.clone())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(keys, ["mic:1:1", "mic:1:2"], "luồng thứ hai = epoch 1");
    r.handle.stop().unwrap();
    until(&mut r, |e| {
        matches!(e, CoreEvent::Stopped { .. }).then_some(())
    })
    .await;
}
