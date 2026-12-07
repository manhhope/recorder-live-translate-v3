//! Test tich hop M3: nguon am GIA + server Soniox GIA tren loopback + store THAT (SQLite trong bo nho).
//! Chay ca luong: bat dau, chu chay, dung (drain), doc lai bien ban, tim, xuat. Khong dung khoa Soniox that.

use super::records;
use super::service::{RecordMode, SessionService, StartParams, UiEvent, UiSink};
use futures_util::{SinkExt, StreamExt};
use rlt_core::{
    AudioError, AudioMessage, AudioSink, AudioSource, AudioSourceKind, AudioSourceProvider,
    PcmFrame,
};
use rlt_features::drive_google::GoogleDrive;
use rlt_secrets::InMemorySecretStore;
use rlt_store::Store;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::net::TcpListener;
use tokio_tungstenite::accept_hdr_async;
use tokio_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tokio_tungstenite::tungstenite::Message;

/// Drive gia luon thanh cong (khong mang).
struct OkDrive;
impl rlt_features::drive::DriveClient for OkDrive {
    fn upload(
        &self,
        _: &rlt_features::drive::UploadRequest,
    ) -> Result<rlt_features::drive::DriveFile, rlt_features::drive::DriveError> {
        Ok(rlt_features::drive::DriveFile {
            file_id: "FILE-OK".into(),
        })
    }
}

const FAKE_KEY: &str = "fake-test-key-not-real";

// ---- nguon am gia: tu day khung 100 ms moi 20 ms den khi dung
struct TickSource {
    run: Arc<std::sync::atomic::AtomicBool>,
}
impl AudioSource for TickSource {
    fn start(&mut self, sink: AudioSink) -> Result<(), AudioError> {
        use std::sync::atomic::Ordering;
        self.run.store(true, Ordering::SeqCst);
        let run = self.run.clone();
        std::thread::spawn(move || {
            while run.load(Ordering::SeqCst) {
                let _ = sink.send(AudioMessage::Frame(PcmFrame {
                    samples: vec![1000; 1600],
                }));
                std::thread::sleep(Duration::from_millis(20));
            }
        });
        Ok(())
    }
    fn stop(&mut self) {
        self.run.store(false, std::sync::atomic::Ordering::SeqCst);
    }
}
struct FakeProvider;
impl AudioSourceProvider for FakeProvider {
    fn open(&self, _: AudioSourceKind) -> Result<Box<dyn AudioSource>, AudioError> {
        Ok(Box::new(TickSource {
            run: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        }))
    }
}

// ---- Soniox gia: sau 5 khung gui mot cau da dich; khung TEXT rong -> finished. `error` = gui loi 401.
async fn fake_soniox(error: bool) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        while let Ok((tcp, _)) = listener.accept().await {
            tokio::spawn(async move {
                #[allow(clippy::result_large_err)]
                let cb = |_: &Request, r: Response| -> Result<Response, ErrorResponse> { Ok(r) };
                let Ok(mut ws) = accept_hdr_async(tcp, cb).await else {
                    return;
                };
                let _ = ws.next().await;
                if error {
                    let m =
                        r#"{"error_code":401,"error_type":"unauthenticated","error_message":"x"}"#;
                    ws.send(Message::Text(m.into())).await.ok();
                    ws.close(None).await.ok();
                    return;
                }
                let mut frames = 0;
                while let Some(Ok(msg)) = ws.next().await {
                    match msg {
                        Message::Binary(_) => {
                            frames += 1;
                            if frames == 5 {
                                let m = r#"{"tokens":[
 {"text":"Good morning everyone.","start_ms":0,"end_ms":900,"is_final":true,"language":"en","translation_status":"original"},
 {"text":"Bom dia a todos.","is_final":true,"language":"pt","translation_status":"translation"},
 {"text":"<end>","is_final":true}]}"#;
                                ws.send(Message::Text(m.into())).await.ok();
                            }
                        }
                        Message::Text(t) if t.as_str().is_empty() => {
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
    url
}

fn service(url: &str, with_key: bool, consent: bool) -> SessionService {
    let store = Arc::new(Mutex::new(Store::open_in_memory().unwrap()));
    let secrets = Arc::new(InMemorySecretStore::new());
    let svc = SessionService::new(store, secrets, Arc::new(FakeProvider))
        .with_soniox_url(url)
        .with_drain_timeout(Duration::from_secs(2));
    if with_key {
        svc.save_key(FAKE_KEY).unwrap();
    }
    if consent {
        svc.accept_consent().unwrap();
    }
    svc
}

fn collector() -> (UiSink, Arc<Mutex<Vec<UiEvent>>>) {
    let v = Arc::new(Mutex::new(Vec::new()));
    let v2 = v.clone();
    (Arc::new(move |e| v2.lock().unwrap().push(e)), v)
}

fn params(mode: RecordMode) -> StartParams {
    StartParams {
        target_lang: "pt-PT".into(),
        listen_langs: vec!["en".into()],
        mode,
        title: Some("Reuniao de teste".into()),
        project_id: None,
    }
}

async fn wait_for(ev: &Arc<Mutex<Vec<UiEvent>>>, f: impl Fn(&UiEvent) -> bool) -> bool {
    for _ in 0..200 {
        if ev.lock().unwrap().iter().any(&f) {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    false
}

#[tokio::test]
async fn full_flow_start_lines_stop_read_search_export() {
    let url = fake_soniox(false).await;
    let svc = service(&url, true, true);
    let (sink, events) = collector();
    let id = svc.start(params(RecordMode::Mixed), sink).await.unwrap();

    assert!(
        wait_for(&events, |e| matches!(e, UiEvent::Line { .. })).await,
        "khong thay dong chu chay"
    );
    assert!(
        events
            .lock()
            .unwrap()
            .iter()
            .any(|e| matches!(e, UiEvent::Level { .. })),
        "khong co thanh muc am"
    );
    assert_eq!(svc.active_session_id().as_deref(), Some(id.as_str()));

    svc.pause().unwrap();
    assert!(wait_for(&events, |e| matches!(e, UiEvent::State { state: "paused" })).await);
    svc.resume().unwrap();
    assert!(
        wait_for(&events, |e| matches!(
            e,
            UiEvent::State { state: "recording" }
        ))
        .await
    );
    svc.stop().unwrap();
    assert!(
        wait_for(&events, |e| matches!(e, UiEvent::Stopped { .. })).await,
        "khong thay Stopped"
    );
    for _ in 0..40 {
        if svc.active_session_id().is_none() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(svc.active_session_id().is_none());

    let store = svc.store.lock().unwrap();
    // danh sach + chi tiet
    let list = records::list_sessions(&store, 50, 0).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].title, "Reuniao de teste");
    assert_eq!(list[0].audio_source_mode, "mixed");
    assert_eq!(list[0].status, "stopped");
    let detail = records::get_session(&store, &id).unwrap();
    assert!(
        detail.lines.iter().any(
            |l| l.source_text.as_deref() == Some("Good morning everyone.")
                && l.translated_text.as_deref() == Some("Bom dia a todos.")
        ),
        "{:?}",
        detail.lines
    );
    // tim
    let hits = records::search(&store, "morning", None, 20).unwrap();
    assert_eq!(hits.lines.len(), 1);
    let hits_pt = records::search(&store, "bom dia", None, 20).unwrap();
    assert_eq!(hits_pt.lines.len(), 1);
    // xuat
    let tmp = std::env::temp_dir();
    for f in ["md", "txt", "srt"] {
        let (name, bytes, _) =
            records::export_bytes(&store, &id, f, "both", "en", true, false, &tmp).unwrap();
        let body = String::from_utf8(bytes).unwrap();
        assert!(name.ends_with(f));
        assert!(body.contains("Good morning everyone."), "{f}: {body}");
        assert!(body.contains("Bom dia a todos."), "{f}");
    }
    let (name, docx, _) =
        records::export_bytes(&store, &id, "docx", "both", "en", true, false, &tmp).unwrap();
    assert!(name.ends_with(".docx") && docx.starts_with(b"PK"));
    assert_eq!(
        records::export_bytes(&store, &id, "pdf", "both", "en", true, false, &tmp).unwrap_err(),
        "format_invalid"
    );
    assert_eq!(
        records::export_bytes(&store, &id, "md", "x", "en", true, false, &tmp).unwrap_err(),
        "content_invalid"
    );
    // highlight
    let line = detail
        .lines
        .iter()
        .find(|l| l.source_text.is_some())
        .unwrap();
    assert!(records::toggle_highlight(&store, &id, line.caption_line_id, Some("ghi chu")).unwrap());
    assert!(records::get_session(&store, &id)
        .unwrap()
        .lines
        .iter()
        .any(|l| l.highlighted));
    // muc dung da ghi khi dung
    let week = records::usage_week(
        &store,
        &rlt_features::usage::local_date_now(),
        Some("soniox"),
    )
    .unwrap();
    assert!(week.estimated);
    assert!(week.total_audio_ms > 0, "{week:?}");
    // Chua co Client ID: GoogleDrive that khong goi mang va khong gia lap da dong bo
    let drive = GoogleDrive::new(std::sync::Arc::new(rlt_secrets::InMemorySecretStore::new()));
    let d = records::drive_sync(&store, &id, &drive).unwrap();
    assert_eq!(d.status, "not_connected");
    assert!(!d.oauth_connected);
    // "Sync ngay": chua ket noi thi khong gui phien nao; sau do co may chu gia OK thi gui het, lan hai khong con gi.
    drop(store);
    let all = records::drive_sync_all_blocking(&svc.store, &drive, Default::default()).unwrap();
    assert!(!all.oauth_connected && all.synced == 0, "{all:?}");
    let all = records::drive_sync_all_blocking(&svc.store, &OkDrive, Default::default()).unwrap();
    assert_eq!(
        (
            all.total,
            all.synced,
            all.failed,
            all.waiting,
            all.oauth_connected
        ),
        (1, 1, 0, 0, true),
        "{all:?}"
    );
    let all = records::drive_sync_all_blocking(&svc.store, &OkDrive, Default::default()).unwrap();
    assert_eq!(all.total, 0, "phien da dong bo thi khong gui lai");
    let store = svc.store.lock().unwrap();
    // xoa
    assert!(records::delete_session(&store, &id).unwrap());
    assert!(records::list_sessions(&store, 50, 0).unwrap().is_empty());
}

#[tokio::test]
async fn start_is_blocked_without_consent_or_key() {
    let url = fake_soniox(false).await;
    let (sink, _) = collector();
    assert_eq!(
        service(&url, true, false)
            .start(params(RecordMode::Mic), sink.clone())
            .await
            .unwrap_err(),
        "consent_required"
    );
    assert_eq!(
        service(&url, false, true)
            .start(params(RecordMode::Mic), sink)
            .await
            .unwrap_err(),
        "key_missing"
    );
}

#[tokio::test]
async fn wrong_key_shows_auth_status_and_returns_to_idle() {
    let url = fake_soniox(true).await;
    let svc = service(&url, true, true);
    let (sink, events) = collector();
    svc.start(params(RecordMode::Mic), sink).await.unwrap();
    assert!(
        wait_for(&events, |e| matches!(
            e,
            UiEvent::Status {
                code: Some("auth"),
                ..
            }
        ))
        .await,
        "{:?}",
        events.lock().unwrap()
    );
    for _ in 0..40 {
        if svc.active_session_id().is_none() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(svc.active_session_id().is_none());
}

#[tokio::test]
async fn test_connection_reports_auth_and_ok() {
    let bad = service(&fake_soniox(true).await, true, true);
    assert_eq!(bad.test_connection().await.unwrap_err(), "auth");
    let ok = service(&fake_soniox(false).await, true, true);
    assert!(ok.test_connection().await.is_ok());
    assert_eq!(
        service(&fake_soniox(false).await, false, true)
            .test_connection()
            .await
            .unwrap_err(),
        "key_missing"
    );
}

#[test]
fn key_never_leaves_rust() {
    let svc = service("ws://127.0.0.1:1", true, true);
    assert!(svc.has_key());
    svc.clear_key().unwrap();
    assert!(!svc.has_key());
}

#[test]
fn prefs_roundtrip_and_validation() {
    let store = Store::open_in_memory().unwrap();
    let mut p = records::get_prefs(&store).unwrap();
    p.target_lang = "en".into();
    p.mode = "system".into();
    p.listen_langs = vec![];
    records::set_prefs(&store, &p).unwrap();
    assert_eq!(records::get_prefs(&store).unwrap(), p);
    p.mode = "bogus".into();
    assert!(records::set_prefs(&store, &p).is_err());
}

#[test]
fn glossary_roundtrip() {
    let store = Store::open_in_memory().unwrap();
    let t = records::TermInput {
        term_source: "latency".into(),
        term_target: Some("latência".into()),
        keep_original: false,
        source_lang: "en".into(),
        target_lang: "pt-PT".into(),
    };
    let id = records::add_term(&store, &t).unwrap();
    assert_eq!(records::list_terms(&store).unwrap().len(), 1);
    assert_eq!(records::add_term(&store, &t).unwrap_err(), "duplicate");
    assert!(records::delete_term(&store, id).unwrap());
}

// ================================================================= Dot sua A: thuat ngu, che do tron, ngay dia phuong

type Captured = Arc<Mutex<Vec<serde_json::Value>>>;

/// Soniox gia ghi lai khung cau hinh (khung TEXT dau tien) cua moi ket noi. `two_segments`: gui hai cau
/// o hai khoang thoi gian audio khac nhau (0-400 ms va 600-900 ms) de thu gan nguon theo tung dong.
async fn fake_soniox_capture(two_segments: bool) -> (String, Captured) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    let captured: Captured = Arc::new(Mutex::new(Vec::new()));
    let cap = captured.clone();
    tokio::spawn(async move {
        while let Ok((tcp, _)) = listener.accept().await {
            let cap = cap.clone();
            tokio::spawn(async move {
                #[allow(clippy::result_large_err)]
                let cb = |_: &Request, r: Response| -> Result<Response, ErrorResponse> { Ok(r) };
                let Ok(mut ws) = accept_hdr_async(tcp, cb).await else {
                    return;
                };
                if let Some(Ok(Message::Text(cfg))) = ws.next().await {
                    cap.lock()
                        .unwrap()
                        .push(serde_json::from_str(cfg.as_str()).unwrap());
                }
                let mut frames = 0;
                while let Some(Ok(msg)) = ws.next().await {
                    match msg {
                        Message::Binary(_) => {
                            frames += 1;
                            let m = if frames == 5 {
                                Some(
                                    r#"{"tokens":[
 {"text":"First sentence.","start_ms":0,"end_ms":400,"is_final":true,"language":"en","translation_status":"original"},
 {"text":"Primeira frase.","is_final":true,"language":"pt","translation_status":"translation"},
 {"text":"<end>","is_final":true}]}"#,
                                )
                            } else if two_segments && frames == 10 {
                                Some(
                                    r#"{"tokens":[
 {"text":"Second sentence.","start_ms":600,"end_ms":900,"is_final":true,"language":"en","translation_status":"original"},
 {"text":"Segunda frase.","is_final":true,"language":"pt","translation_status":"translation"},
 {"text":"<end>","is_final":true}]}"#,
                                )
                            } else {
                                None
                            };
                            if let Some(m) = m {
                                ws.send(Message::Text(m.into())).await.ok();
                            }
                        }
                        Message::Text(t) if t.as_str().is_empty() => {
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
    (url, captured)
}

async fn run_and_stop(svc: &SessionService, p: StartParams, min_lines: usize) -> String {
    let (sink, events) = collector();
    let id = svc.start(p, sink).await.unwrap();
    for _ in 0..200 {
        let n = events
            .lock()
            .unwrap()
            .iter()
            .filter(|e| matches!(e, UiEvent::Line { .. }))
            .count();
        if n >= min_lines {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    svc.stop().unwrap();
    assert!(
        wait_for(&events, |e| matches!(e, UiEvent::Stopped { .. })).await,
        "khong thay Stopped"
    );
    for _ in 0..40 {
        if svc.active_session_id().is_none() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    id
}

fn add_term(svc: &SessionService, src: &str, tgt: &str) {
    let s = svc.store.lock().unwrap();
    rlt_features::glossary::add_term(
        &s,
        &rlt_features::glossary::NewTerm::translated(src, tgt, "en", "pt-PT"),
    )
    .unwrap();
}

#[tokio::test]
async fn glossary_goes_into_soniox_start_config_and_changes_apply_to_next_session_only() {
    let (url, cfgs) = fake_soniox_capture(false).await;
    let svc = service(&url, true, true);
    add_term(&svc, "latency", "latencia");

    // Phien 1: mo ra voi 1 thuat ngu; trong luc chay them thuat ngu thu hai.
    let (sink, events) = collector();
    svc.start(params(RecordMode::Mic), sink).await.unwrap();
    assert!(wait_for(&events, |e| matches!(e, UiEvent::Line { .. })).await);
    add_term(&svc, "jitter", "instabilidade");
    svc.stop().unwrap();
    assert!(wait_for(&events, |e| matches!(e, UiEvent::Stopped { .. })).await);
    for _ in 0..40 {
        if svc.active_session_id().is_none() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }

    // Phien 2: thay thuat ngu moi.
    run_and_stop(&svc, params(RecordMode::Mic), 1).await;

    let cfgs = cfgs.lock().unwrap();
    assert_eq!(cfgs.len(), 2, "moi phien mot ket noi, khong noi lai");
    let ctx1 = &cfgs[0]["context"];
    assert_eq!(ctx1["terms"], serde_json::json!(["latency"]), "{ctx1}");
    assert_eq!(
        ctx1["translation_terms"],
        serde_json::json!([{"source": "latency", "target": "latencia"}])
    );
    assert!(
        !cfgs[0].to_string().contains("jitter"),
        "doi thuat ngu giua phien khong duoc doi phien dang chay"
    );
    let ctx2 = &cfgs[1]["context"];
    assert_eq!(
        ctx2["terms"],
        serde_json::json!(["latency", "jitter"]),
        "{ctx2}"
    );
    assert!(cfgs[0].get("api_key").is_none());
}

#[tokio::test]
async fn glossary_context_is_size_capped_and_absent_when_empty() {
    let (url, cfgs) = fake_soniox_capture(false).await;
    let svc = service(&url, true, true);
    run_and_stop(&svc, params(RecordMode::Mic), 1).await;
    assert!(
        cfgs.lock().unwrap()[0].get("context").is_none(),
        "khong co thuat ngu thi khong gui khoa context"
    );

    for i in 0..600 {
        add_term(
            &svc,
            &format!("termino-numero-{i:04}-ABCDEFGHIJ"),
            &format!("termo-{i:04}-KLMNOPQRST"),
        );
    }
    run_and_stop(&svc, params(RecordMode::Mic), 1).await;
    let cfgs = cfgs.lock().unwrap();
    let ctx = &cfgs[1]["context"];
    let n = ctx["terms"].as_array().unwrap().len();
    assert!(n > 0 && n < 600, "phai cat theo gioi han: {n}");
    assert!(
        ctx.to_string().chars().count() <= rlt_soniox::config::MAX_CONTEXT_CHARS,
        "{}",
        ctx.to_string().len()
    );
    assert_eq!(
        ctx["terms"].as_array().unwrap().len(),
        ctx["translation_terms"].as_array().unwrap().len()
    );
}

/// N-7: thuat ngu cua du an va muc nhap cua cuoc hop di vao `context`; phien nhan muc nhap, ghi du an va so luong.
#[tokio::test]
async fn n7_project_and_meeting_terms_reach_soniox_and_session_adopts_drafts() {
    use rlt_features::glossary::{self as g, NewTerm, Scope};
    let (url, cfgs) = fake_soniox_capture(false).await;
    let svc = service(&url, true, true);
    let (pid, draft_id);
    {
        let st = svc.store.lock().unwrap();
        g::add_term(
            &st,
            &NewTerm::translated("latency", "latencia", "en", "pt-PT"),
        )
        .unwrap();
        pid = g::create_project(&st, "Porto", None).unwrap();
        g::add_term_in(
            &st,
            &Scope::Project(pid),
            &NewTerm::translated("port", "porto", "en", "pt-PT"),
        )
        .unwrap();
        draft_id = g::add_term_in(
            &st,
            &Scope::Meeting(None),
            &NewTerm::translated("Costa", "Costa", "en", "pt-PT"),
        )
        .unwrap();
    }
    let mut p = params(RecordMode::Mic);
    p.project_id = Some(pid);
    let (sink, events) = collector();
    let id = svc.start(p, sink).await.unwrap();
    assert!(
        wait_for(&events, |e| matches!(
            e,
            UiEvent::Vocabulary {
                sent: 3,
                skipped: 0
            }
        ))
        .await,
        "{:?}",
        events.lock().unwrap()
    );
    svc.stop().unwrap();
    assert!(wait_for(&events, |e| matches!(e, UiEvent::Stopped { .. })).await);
    let ctx = cfgs.lock().unwrap()[0]["context"].clone();
    let terms: Vec<&str> = ctx["terms"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(terms.len(), 3, "{ctx}");
    for want in ["latency", "port", "Costa"] {
        assert!(terms.contains(&want), "{want} thieu: {ctx}");
    }
    let st = svc.store.lock().unwrap();
    assert_eq!(g::session_project(&st, &id).unwrap(), Some(pid));
    let t = g::get_term(&st, draft_id).unwrap().unwrap();
    assert_eq!(
        t.session_id.as_deref(),
        Some(id.as_str()),
        "muc nhap duoc phien nhan"
    );
    let (sent, skipped): (i64, i64) = st
        .conn()
        .query_row(
            "SELECT vocabulary_sent_count, vocabulary_skipped_count FROM sessions WHERE session_id = ?1",
            [&id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!((sent, skipped), (3, 0));
}

/// N-7: phien khong chon du an khong gui thuat ngu cua du an, va muc nhap da duoc nhan khong vao phien sau.
#[tokio::test]
async fn n7_no_project_means_global_only_and_adopted_draft_is_not_reused() {
    use rlt_features::glossary::{self as g, NewTerm, Scope};
    let (url, cfgs) = fake_soniox_capture(false).await;
    let svc = service(&url, true, true);
    {
        let st = svc.store.lock().unwrap();
        g::add_term(
            &st,
            &NewTerm::translated("latency", "latencia", "en", "pt-PT"),
        )
        .unwrap();
        let pid = g::create_project(&st, "Porto", None).unwrap();
        g::add_term_in(
            &st,
            &Scope::Project(pid),
            &NewTerm::translated("port", "porto", "en", "pt-PT"),
        )
        .unwrap();
        g::add_term_in(
            &st,
            &Scope::Meeting(None),
            &NewTerm::translated("Costa", "Costa", "en", "pt-PT"),
        )
        .unwrap();
    }
    run_and_stop(&svc, params(RecordMode::Mic), 1).await;
    run_and_stop(&svc, params(RecordMode::Mic), 1).await;
    let cfgs = cfgs.lock().unwrap();
    let t1: Vec<String> = serde_json::from_value(cfgs[0]["context"]["terms"].clone()).unwrap();
    let t2: Vec<String> = serde_json::from_value(cfgs[1]["context"]["terms"].clone()).unwrap();
    assert!(!t1.contains(&"port".to_string()));
    assert!(t1.contains(&"Costa".to_string()), "muc nhap vao phien dau");
    assert!(
        !t2.contains(&"Costa".to_string()),
        "phien sau khong dung lai muc da nhan"
    );
    assert_eq!(t2, vec!["latency".to_string()]);
}

// ---- che do tron: hai nguon gia, mot nguon noi nua dau, nguon kia noi nua sau
struct PhasedSource {
    run: Arc<std::sync::atomic::AtomicBool>,
    loud_first_half: bool,
}
impl AudioSource for PhasedSource {
    fn start(&mut self, sink: AudioSink) -> Result<(), AudioError> {
        use std::sync::atomic::Ordering;
        self.run.store(true, Ordering::SeqCst);
        let (run, first) = (self.run.clone(), self.loud_first_half);
        std::thread::spawn(move || {
            let mut i = 0;
            while run.load(Ordering::SeqCst) {
                let loud = (i < 5) == first; // khung 0-4 (0-500 ms) vs tu khung 5
                let v = if loud { 8000 } else { 0 };
                let _ = sink.send(AudioMessage::Frame(PcmFrame {
                    samples: vec![v; 1600],
                }));
                i += 1;
                std::thread::sleep(Duration::from_millis(20));
            }
        });
        Ok(())
    }
    fn stop(&mut self) {
        self.run.store(false, std::sync::atomic::Ordering::SeqCst);
    }
}
struct PhasedProvider;
impl AudioSourceProvider for PhasedProvider {
    fn open(&self, kind: AudioSourceKind) -> Result<Box<dyn AudioSource>, AudioError> {
        // He thong noi truoc, micro noi sau.
        Ok(Box::new(PhasedSource {
            run: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            loud_first_half: kind == AudioSourceKind::System,
        }))
    }
}

#[tokio::test]
async fn mixed_mode_records_mic_or_system_per_line_and_keeps_mixed_mode_column() {
    let (url, _) = fake_soniox_capture(true).await;
    let store = Arc::new(Mutex::new(Store::open_in_memory().unwrap()));
    let svc = SessionService::new(
        store,
        Arc::new(InMemorySecretStore::new()),
        Arc::new(PhasedProvider),
    )
    .with_soniox_url(url)
    .with_drain_timeout(Duration::from_secs(2));
    svc.save_key(FAKE_KEY).unwrap();
    svc.accept_consent().unwrap();

    let id = run_and_stop(&svc, params(RecordMode::Mixed), 2).await;
    let store = svc.store.lock().unwrap();
    let s = store.conn();
    let mode: String = s
        .query_row(
            "SELECT audio_source_mode FROM sessions WHERE session_id = ?1",
            [&id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(mode, "mixed");
    let rows: Vec<(String, String)> = s
        .prepare("SELECT source_text, source FROM caption_lines WHERE session_id = ?1 AND line_type = 'speech' ORDER BY seq")
        .unwrap()
        .query_map([&id], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        rows,
        vec![
            ("First sentence.".to_string(), "system".to_string()),
            ("Second sentence.".to_string(), "mic".to_string())
        ],
        "hai nguon gia phai cho hai gia tri nguon khac nhau"
    );
}

#[tokio::test]
async fn mic_and_system_modes_keep_their_fixed_source() {
    let (url, _) = fake_soniox_capture(false).await;
    let svc = service(&url, true, true);
    let id = run_and_stop(&svc, params(RecordMode::Mic), 1).await;
    let store = svc.store.lock().unwrap();
    let src: String = store
        .conn()
        .query_row("SELECT source FROM caption_lines WHERE session_id = ?1 AND line_type = 'speech' LIMIT 1", [&id], |r| r.get(0))
        .unwrap();
    assert_eq!(src, "mic");
}

#[tokio::test]
async fn usage_row_uses_local_date_not_utc() {
    let url = fake_soniox(false).await;
    let svc = service(&url, true, true);
    let id = run_and_stop(&svc, params(RecordMode::Mic), 1).await;
    for _ in 0..40 {
        if records::usage_week(
            &svc.store.lock().unwrap(),
            &rlt_features::usage::local_date_now(),
            Some("soniox"),
        )
        .unwrap()
        .total_audio_ms
            > 0
        {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    let store = svc.store.lock().unwrap();
    let d: String = store
        .conn()
        .query_row(
            "SELECT local_date FROM usage_logs WHERE session_id = ?1",
            [&id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(d, rlt_features::usage::local_date_now());
    let week = records::usage_week(&store, &d, Some("soniox")).unwrap();
    assert!(week.estimated, "chi phi phai gan nhan uoc tinh");
}

// ---- Hoi quy: phien chet luc bat dau (nguon am loi ngay) va usage khi co audio that.

struct FailingProvider(AudioError);
struct FailingSource(AudioError);
impl AudioSource for FailingSource {
    fn start(&mut self, _: AudioSink) -> Result<(), AudioError> {
        Err(self.0.clone())
    }
    fn stop(&mut self) {}
}
impl AudioSourceProvider for FailingProvider {
    fn open(&self, _: AudioSourceKind) -> Result<Box<dyn AudioSource>, AudioError> {
        Ok(Box::new(FailingSource(self.0.clone())))
    }
}

fn failing_service(e: AudioError) -> SessionService {
    let store = Arc::new(Mutex::new(Store::open_in_memory().unwrap()));
    let svc = SessionService::new(
        store,
        Arc::new(InMemorySecretStore::new()),
        Arc::new(FailingProvider(e)),
    )
    .with_soniox_url("ws://127.0.0.1:9")
    .with_drain_timeout(Duration::from_secs(1));
    svc.save_key(FAKE_KEY).unwrap();
    svc.accept_consent().unwrap();
    svc
}

#[tokio::test]
async fn source_failing_at_start_returns_specific_code_and_marks_interrupted_zero_duration() {
    let cases = [
        (
            AudioError::Device("permission: user declined".into()),
            "permission_screen",
        ),
        (
            AudioError::Device("khong co micro mac dinh".into()),
            "no_mic",
        ),
        (
            AudioError::Device("microphone access denied".into()),
            "permission_mic",
        ),
        (
            AudioError::Device("stream config not supported".into()),
            "audio_device",
        ),
        (
            AudioError::Unsupported("system".into()),
            "audio_unsupported",
        ),
    ];
    for (err, want) in cases {
        let svc = failing_service(err);
        let (sink, ev) = collector();
        let got = svc
            .start(params(RecordMode::Mixed), sink)
            .await
            .unwrap_err();
        assert_eq!(got, want);
        assert!(
            ev.lock().unwrap().is_empty(),
            "khong co su kien nao: loi tra thang cho giao dien"
        );
        let store = svc.store.lock().unwrap();
        let (status, dur): (String, i64) = store
            .conn()
            .query_row(
                "SELECT status, COALESCE(duration_ms,0) FROM sessions",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(
            (status.as_str(), dur),
            ("interrupted", 0),
            "{want}: phien loi luc bat dau"
        );
        let week = records::usage_week(
            &store,
            &rlt_features::usage::local_date_now(),
            Some("soniox"),
        )
        .unwrap();
        assert_eq!(week.total_audio_ms, 0);
        assert_eq!(
            (week.sessions_count, week.failed_start_count),
            (1, 1),
            "man Usage Logs phai giai thich duoc usage trong"
        );
        assert!(
            svc.active_session_id().is_none(),
            "phien loi khong duoc de lai trang thai dang ghi"
        );
    }
}

#[tokio::test]
async fn session_with_real_audio_writes_usage_row_visible_in_current_week() {
    let url = fake_soniox(false).await;
    let svc = service(&url, true, true);
    let id = run_and_stop(&svc, params(RecordMode::Mic), 1).await;
    for _ in 0..80 {
        if records::usage_week(
            &svc.store.lock().unwrap(),
            &rlt_features::usage::local_date_now(),
            Some("soniox"),
        )
        .unwrap()
        .total_audio_ms
            > 0
        {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    let store = svc.store.lock().unwrap();
    let (audio_ms, date, kind): (i64, String, String) = store
        .conn()
        .query_row(
            "SELECT audio_ms, local_date, usage_kind FROM usage_logs WHERE session_id = ?1",
            [&id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .expect("phien co audio_ms > 0 phai sinh dong usage");
    assert!(audio_ms > 0);
    assert_eq!(
        (date.as_str(), kind.as_str()),
        (rlt_features::usage::local_date_now().as_str(), "session")
    );
    let week = records::usage_week(
        &store,
        &rlt_features::usage::local_date_now(),
        Some("soniox"),
    )
    .unwrap();
    assert!(week.total_audio_ms >= audio_ms);
    assert_eq!(week.failed_start_count, 0);
    assert!(week.sessions_count >= 1);
}

// ================================================================= Chu tam (non-final) realtime

/// Soniox gia gui chu tam: cau 1 (0-400 ms) non-final o khung 3 va 4, final + `<end>` o khung 5;
/// cau 2 (600-900 ms) non-final o khung 8, final + dich + `<end>` o khung 10.
async fn fake_soniox_live() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        while let Ok((tcp, _)) = listener.accept().await {
            tokio::spawn(async move {
                #[allow(clippy::result_large_err)]
                let cb = |_: &Request, r: Response| -> Result<Response, ErrorResponse> { Ok(r) };
                let Ok(mut ws) = accept_hdr_async(tcp, cb).await else {
                    return;
                };
                let _ = ws.next().await;
                let mut frames = 0;
                while let Some(Ok(msg)) = ws.next().await {
                    match msg {
                        Message::Binary(_) => {
                            frames += 1;
                            let m = match frames {
                                3 => Some(
                                    r#"{"tokens":[{"text":"First","start_ms":0,"end_ms":200,"is_final":false,"language":"en","translation_status":"original"}]}"#,
                                ),
                                4 => Some(
                                    r#"{"tokens":[{"text":"First sent","start_ms":0,"end_ms":300,"is_final":false,"language":"en","translation_status":"original"},{"text":"Prim","is_final":false,"language":"pt","translation_status":"translation"}]}"#,
                                ),
                                5 => Some(
                                    r#"{"tokens":[{"text":"First sentence.","start_ms":0,"end_ms":400,"is_final":true,"language":"en","translation_status":"original"},{"text":"Primeira frase.","is_final":true,"language":"pt","translation_status":"translation"},{"text":"<end>","is_final":true}]}"#,
                                ),
                                8 => Some(
                                    r#"{"tokens":[{"text":"Second","start_ms":600,"end_ms":800,"is_final":false,"language":"en","translation_status":"original"}]}"#,
                                ),
                                10 => Some(
                                    r#"{"tokens":[{"text":"Second sentence.","start_ms":600,"end_ms":900,"is_final":true,"language":"en","translation_status":"original"},{"text":"Segunda frase.","is_final":true,"language":"pt","translation_status":"translation"},{"text":"<end>","is_final":true}]}"#,
                                ),
                                _ => None,
                            };
                            if let Some(m) = m {
                                ws.send(Message::Text(m.into())).await.ok();
                            }
                        }
                        Message::Text(t) if t.as_str().is_empty() => {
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
    url
}

/// Chu tam di ra giao dien TRUOC dong chot cua no, thay tai cho (khong noi them), bi xoa sau khi chot, va o che do
/// tron moi cau mang dung nguon (`system` roi `mic`). Cua so phu de nhan cung chuoi su kien.
#[tokio::test]
async fn partial_text_reaches_ui_before_final_replaces_in_place_and_labels_mixed_sources() {
    let url = fake_soniox_live().await;
    let store = Arc::new(Mutex::new(Store::open_in_memory().unwrap()));
    let svc = SessionService::new(
        store,
        Arc::new(InMemorySecretStore::new()),
        Arc::new(PhasedProvider),
    )
    .with_soniox_url(url)
    .with_drain_timeout(Duration::from_secs(2));
    svc.save_key(FAKE_KEY).unwrap();
    svc.accept_consent().unwrap();

    let (sink, events) = collector();
    svc.start(params(RecordMode::Mixed), sink).await.unwrap();
    assert!(
        wait_for(
            &events,
            |e| matches!(e, UiEvent::Line { line } if line.source_text == "Second sentence.")
        )
        .await,
        "khong thay cau 2"
    );
    svc.stop().unwrap();
    assert!(wait_for(&events, |e| matches!(e, UiEvent::Stopped { .. })).await);

    // Rut chuoi su kien lien quan: P(nguon|goc|dich) / L(goc) / CLEAR.
    let seq: Vec<String> = events
        .lock()
        .unwrap()
        .iter()
        .filter_map(|e| match e {
            UiEvent::Partial { partial: Some(p) } => Some(format!(
                "P({}|{}|{})",
                p.source,
                p.source_text,
                p.translated_text.clone().unwrap_or_default()
            )),
            UiEvent::Partial { partial: None } => Some("CLEAR".to_string()),
            UiEvent::Line { line } => Some(format!("L({})", line.source_text)),
            _ => None,
        })
        .collect();
    assert_eq!(
        seq,
        vec![
            "P(system|First|)",
            "P(system|First sent|Prim)",
            "L(First sentence.)",
            "CLEAR",
            "P(mic|Second|)",
            "L(Second sentence.)",
            "CLEAR",
        ],
        "chu tam phai den truoc dong chot, thay tai cho, xoa sau khi chot: {seq:?}"
    );

    // Cua so phu de: chu tam va lenh xoa (dong chot di qua `subtitle://line`).
    let sub: Vec<(String, String, String)> = events
        .lock()
        .unwrap()
        .iter()
        .filter_map(super::service::subtitle_payload)
        .map(|l| (l.kind.to_string(), l.source, l.translation))
        .collect();
    assert_eq!(sub[0], ("partial".into(), "First".into(), "".into()));
    assert_eq!(
        sub[1],
        ("partial".into(), "First sent".into(), "Prim".into())
    );
    assert_eq!(sub[2].0, "clear");
}

/// Dong hien thi dai hon: hai cau chot lien nhau (nghi 200 ms, cung nguon) hien thanh MOT dong (cung id, thay tai cho),
/// con store van giu DUNG hai hang (AC-55.1). `segment_merge_mode = none` tra ve mot cau mot dong nhu truoc.
async fn lines_for(mode: &str) -> (Vec<super::service::LineDto>, i64) {
    let url = fake_soniox_live().await;
    let svc = service(&url, true, true);
    svc.store
        .lock()
        .unwrap()
        .conn()
        .execute(
            "UPDATE settings SET segment_merge_mode = ?1 WHERE settings_id = 1",
            [mode],
        )
        .unwrap();
    let (sink, events) = collector();
    let id = svc.start(params(RecordMode::Mic), sink).await.unwrap();
    assert!(wait_for(&events, |e| matches!(e, UiEvent::Line { line } if line.fragment_source.as_deref() == Some("Second sentence."))).await, "khong thay cau 2");
    svc.stop().unwrap();
    assert!(wait_for(&events, |e| matches!(e, UiEvent::Stopped { .. })).await);
    let lines: Vec<_> = events
        .lock()
        .unwrap()
        .iter()
        .filter_map(|e| {
            if let UiEvent::Line { line } = e {
                Some(line.clone())
            } else {
                None
            }
        })
        .collect();
    let rows: i64 = svc
        .store
        .lock()
        .unwrap()
        .conn()
        .query_row(
            "SELECT count(*) FROM caption_lines WHERE session_id = ?1",
            [&id],
            |r| r.get(0),
        )
        .unwrap();
    (lines, rows)
}

#[tokio::test]
async fn consecutive_short_sentences_show_as_one_growing_line_while_the_store_keeps_one_row_each() {
    let (lines, rows) = lines_for("sentence").await;
    assert_eq!(rows, 2, "store: mot hang moi cau");
    assert_eq!(lines.len(), 2, "hai su kien Line: cau 1, roi dong gop");
    assert_eq!(lines[0].source_text, "First sentence.");
    assert_eq!(
        lines[1].caption_line_id, lines[0].caption_line_id,
        "cung id nen giao dien thay tai cho"
    );
    assert_eq!(lines[1].source_text, "First sentence. Second sentence.");
    assert_eq!(
        lines[1].translated_text.as_deref(),
        Some("Primeira frase. Segunda frase.")
    );
    assert_eq!(
        lines[1].fragment_source.as_deref(),
        Some("Second sentence.")
    );
}

#[tokio::test]
async fn merge_mode_none_keeps_one_display_line_per_sentence() {
    let (lines, rows) = lines_for("none").await;
    assert_eq!(rows, 2);
    assert_eq!(
        lines
            .iter()
            .map(|l| l.source_text.as_str())
            .collect::<Vec<_>>(),
        vec!["First sentence.", "Second sentence."]
    );
    assert_ne!(lines[0].caption_line_id, lines[1].caption_line_id);
}

// ---- US-56: mixed khi khong co micro, va het quota Soniox van ghi cuc bo

struct NoMicProvider;
impl AudioSourceProvider for NoMicProvider {
    fn open(&self, kind: AudioSourceKind) -> Result<Box<dyn AudioSource>, AudioError> {
        match kind {
            AudioSourceKind::Microphone => {
                Err(AudioError::Device("khong co micro mac dinh".into()))
            }
            _ => Ok(Box::new(TickSource {
                run: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            })),
        }
    }
}

#[tokio::test]
async fn mixed_without_microphone_falls_back_to_system_only_and_tells_the_user() {
    let url = fake_soniox(false).await;
    let store = Arc::new(Mutex::new(Store::open_in_memory().unwrap()));
    let svc = SessionService::new(
        store,
        Arc::new(InMemorySecretStore::new()),
        Arc::new(NoMicProvider),
    )
    .with_soniox_url(url)
    .with_drain_timeout(Duration::from_secs(2));
    svc.save_key(FAKE_KEY).unwrap();
    svc.accept_consent().unwrap();
    let (sink, ev) = collector();
    let id = svc
        .start(params(RecordMode::Mixed), sink)
        .await
        .expect("mixed khong co micro van phai bat dau duoc");
    assert!(
        ev.lock().unwrap().iter().any(|e| matches!(
            e,
            UiEvent::Notice {
                code: "mixed_no_mic"
            }
        )),
        "phai bao nguoi dung"
    );
    assert!(
        wait_for(&ev, |e| matches!(e, UiEvent::Line { .. })).await,
        "van co dong chu tu am thanh he thong"
    );
    svc.stop().unwrap();
    assert!(wait_for(&ev, |e| matches!(e, UiEvent::Stopped { .. })).await);
    let store = svc.store.lock().unwrap();
    let (mode, status): (String, String) = store
        .conn()
        .query_row(
            "SELECT audio_source_mode, status FROM sessions WHERE session_id = ?1",
            [&id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!((mode.as_str(), status.as_str()), ("system_only", "stopped"));
}

/// Soniox gia: nhan 3 khung roi tra 402 het quota va dong.
async fn fake_soniox_quota() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        while let Ok((tcp, _)) = listener.accept().await {
            tokio::spawn(async move {
                #[allow(clippy::result_large_err)]
                let cb = |_: &Request, r: Response| -> Result<Response, ErrorResponse> { Ok(r) };
                let Ok(mut ws) = accept_hdr_async(tcp, cb).await else {
                    return;
                };
                let _ = ws.next().await;
                let mut frames = 0;
                while let Some(Ok(msg)) = ws.next().await {
                    if let Message::Binary(_) = msg {
                        frames += 1;
                        if frames == 3 {
                            let m = r#"{"error_code":402,"error_type":"organization_balance_exhausted","error_message":"x"}"#;
                            ws.send(Message::Text(m.into())).await.ok();
                            ws.close(None).await.ok();
                            return;
                        }
                    }
                }
            });
        }
    });
    url
}

#[tokio::test]
async fn quota_exhausted_keeps_recording_locally_and_says_there_is_no_translation() {
    let url = fake_soniox_quota().await;
    let dir = std::env::temp_dir().join(format!("rlt-quota-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let store = Arc::new(Mutex::new(Store::open_in_memory().unwrap()));
    let svc = SessionService::new(
        store,
        Arc::new(InMemorySecretStore::new()),
        Arc::new(FakeProvider),
    )
    .with_soniox_url(url)
    .with_data_dir(dir.clone())
    .with_drain_timeout(Duration::from_secs(2));
    svc.save_key(FAKE_KEY).unwrap();
    svc.accept_consent().unwrap();
    let (sink, ev) = collector();
    let id = svc.start(params(RecordMode::Mic), sink).await.unwrap();
    assert!(
        wait_for(&ev, |e| matches!(
            e,
            UiEvent::Notice {
                code: "translation_quota"
            }
        ))
        .await,
        "phai bao ro khong co ban dich"
    );
    // Phien KHONG bi cat: van dang ghi sau khi het quota.
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert_eq!(
        svc.active_session_id().as_deref(),
        Some(id.as_str()),
        "het quota khong duoc cat phien"
    );
    assert!(!ev
        .lock()
        .unwrap()
        .iter()
        .any(|e| matches!(e, UiEvent::State { state: "idle" })));
    svc.stop().unwrap();
    assert!(wait_for(&ev, |e| matches!(e, UiEvent::Stopped { .. })).await);
    let wav = dir.join(format!("sessions/{id}/audio-local.wav"));
    let bytes = std::fs::read(&wav).expect("file ghi am cuc bo phai ton tai");
    assert_eq!(&bytes[0..4], b"RIFF");
    let data_len = u32::from_le_bytes(bytes[40..44].try_into().unwrap()) as usize;
    assert_eq!(bytes.len(), 44 + data_len, "tieu de WAV da va dung do dai");
    assert!(
        data_len >= 16_000 * 2 / 4,
        "it nhat ~250 ms am thanh sau luc het quota, co {data_len} byte"
    );
    let status: String = svc
        .store
        .lock()
        .unwrap()
        .conn()
        .query_row(
            "SELECT status FROM sessions WHERE session_id = ?1",
            [&id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(
        status, "stopped",
        "ket thuc binh thuong, khong phai interrupted"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn export_writes_via_unique_temp_and_never_leaves_part_files() {
    let dir = std::env::temp_dir().join(format!("rlt-wexp-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("Bao cao.part"), b"cua nguoi dung").unwrap();
    let target = dir.join("Bao cao.docx");
    super::write_export_to(&target, b"PKdocx").unwrap();
    assert_eq!(std::fs::read(&target).unwrap(), b"PKdocx");
    // Nguoi dung da xac nhan ghi de trong hop thoai luu: ghi lai thay noi dung, file khac cua nguoi dung nguyen ven.
    super::write_export_to(&target, b"PK2").unwrap();
    assert_eq!(std::fs::read(&target).unwrap(), b"PK2");
    assert_eq!(
        std::fs::read(dir.join("Bao cao.part")).unwrap(),
        b"cua nguoi dung"
    );
    let left: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(
        !left
            .iter()
            .any(|n| n.starts_with('.') && n.ends_with(".part")),
        "{left:?}"
    );
    // Ten qua dai (> 255 byte) hoac thu muc khong ton tai: loi ro rang, khong de lai file tam.
    assert_eq!(
        super::write_export_to(&dir.join(format!("{}.md", "a".repeat(260))), b"x"),
        Err("export_failed".to_string())
    );
    assert_eq!(
        super::write_export_to(&dir.join("khong-co").join("a.md"), b"x"),
        Err("export_dir_missing".to_string())
    );
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
    // Ten tam co do dai co dinh: ten dich dai 250 byte van ghi duoc.
    let long = dir.join(format!("{}.md", "b".repeat(240)));
    super::write_export_to(&long, b"ok").unwrap();
    assert_eq!(std::fs::read(&long).unwrap(), b"ok");
    let _ = std::fs::remove_dir_all(&dir);
}

// ================================================================= Loi "Start luon bao network" tren Windows (win-fix-start)

/// Cau hinh cua chu may Windows: nguon He thong, ngon ngu nguon Auto-detect (`listen_langs` rong), dich sang `vi`, khong dat tieu de.
fn owner_params() -> StartParams {
    StartParams {
        target_lang: "vi".into(),
        listen_langs: vec![],
        mode: RecordMode::System,
        title: None,
        project_id: None,
    }
}

#[tokio::test]
async fn owner_config_system_auto_vi_starts_and_stores_the_row() {
    let url = fake_soniox(false).await;
    let svc = service(&url, true, true);
    let (sink, events) = collector();
    let id = svc
        .start(owner_params(), sink)
        .await
        .expect("cau hinh cua chu phai bat dau duoc, khong loi luu tru");
    let row = svc
        .store
        .lock()
        .unwrap()
        .get_session(&id)
        .unwrap()
        .expect("hang sessions");
    assert_eq!(row.audio_source_mode, "system_only");
    assert_eq!(row.target_lang, "vi");
    assert_eq!(row.listen_langs, "[]");
    assert!(row.title.starts_with("Session "), "{}", row.title);
    svc.stop().unwrap();
    assert!(wait_for(&events, |e| matches!(e, UiEvent::Stopped { .. })).await);
}

/// Nguyen nhan co the: mot luong khac panic khi giu khoa Store -> `start_session` tra `CoreError::Store("khoa bi hong")`,
/// ban cu dan nhan `network`. Gio phai la `storage` kem dong ky thuat.
#[tokio::test]
async fn poisoned_store_lock_reports_storage_not_network() {
    let svc = service("ws://127.0.0.1:1", true, true);
    let store = svc.store.clone();
    let _ = std::thread::spawn(move || {
        let _g = store.lock().unwrap();
        panic!("gia lap luong panic khi giu khoa Store");
    })
    .join();
    let (sink, _events) = collector();
    let err = svc.start(owner_params(), sink).await.unwrap_err();
    assert!(err.starts_with("storage|"), "{err}");
    assert!(err.contains("khoa bi hong"), "{err}");
    assert!(!err.starts_with("network"), "{err}");
}

/// Loi ban test-integration-123: phien cu ket `recording` -> bam phien moi bao `UNIQUE constraint failed: sessions.status`.
/// Chua phuc hoi: ma `session_stuck` (khong phai chuoi sqlite tho). Sau phuc hoi luc khoi dong: phien moi chay duoc.
#[tokio::test]
async fn stuck_recording_session_gives_clear_code_then_startup_recovery_unblocks_start() {
    let url = fake_soniox(false).await;
    let svc = service(&url, true, true);
    svc.store
        .lock()
        .unwrap()
        .create_session(&rlt_store::NewSession::new(
            "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa",
            "Phien cu",
            "2026-12-01T08:00:00.000Z",
            "vi",
        ))
        .unwrap();
    let (sink, _ev) = collector();
    let err = svc.start(owner_params(), sink).await.unwrap_err();
    assert_eq!(err, "session_stuck", "{err}");
    assert!(!err.contains("UNIQUE"), "{err}");
    assert!(svc.active_session_id().is_none());

    super::service::recover_stuck_sessions(&svc.store);
    let (sink, _ev) = collector();
    let id = svc.start(owner_params(), sink).await.unwrap();
    let st: String = svc
        .store
        .lock()
        .unwrap()
        .conn()
        .query_row(
            "SELECT status FROM sessions WHERE session_id = 'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(st, "interrupted");
    assert_eq!(svc.active_session_id().as_deref(), Some(id.as_str()));
    let _ = svc.stop();
}

/// Nguyen nhan co the: main.rs mo 4 ket noi toi cung rlt.db; neu mot ket noi khac giu khoa ghi thi INSERT bi `database is locked`.
#[tokio::test]
async fn busy_database_reports_storage_not_network() {
    let dir = std::env::temp_dir().join(format!("rlt-busy-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("rlt.db");
    let store = Arc::new(Mutex::new(Store::open(&path).unwrap()));
    store
        .lock()
        .unwrap()
        .conn()
        .busy_timeout(Duration::from_millis(50))
        .unwrap();
    let svc = SessionService::new(
        store,
        Arc::new(InMemorySecretStore::new()),
        Arc::new(FakeProvider),
    )
    .with_soniox_url("ws://127.0.0.1:1");
    svc.save_key(FAKE_KEY).unwrap();
    svc.accept_consent().unwrap();
    let other = Store::open(&path).unwrap();
    other.conn().execute_batch("BEGIN IMMEDIATE").unwrap();
    let (sink, _events) = collector();
    let err = svc.start(owner_params(), sink).await.unwrap_err();
    other.conn().execute_batch("ROLLBACK").unwrap();
    assert!(err.starts_with("storage|"), "{err}");
    assert!(
        err.to_lowercase().contains("locked") || err.to_lowercase().contains("busy"),
        "{err}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// ---- Loi win-test e1079c0: chuyen man luc dang ghi -> Stop bao `not_recording`, phu de mat.
// Gia thuyet (b): sink UI (Channel da bo) gui loi lam pump don `active`. Trong `session_start` sink bo qua ket qua
// `on_event.send`, nen o day mo phong "sink loi" bang sink nuot het su kien (khong luu lai gi). Phien PHAI van chay.

#[tokio::test]
async fn dead_ui_sink_does_not_clear_active_and_stop_pause_still_work() {
    let url = fake_soniox(false).await;
    let svc = service(&url, true, true);
    let dropped = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let d2 = dropped.clone();
    // Sink "chet": moi su kien bi nuot (giong Channel gui loi roi `let _ =`).
    let sink: UiSink = Arc::new(move |_e| {
        d2.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    });
    let id = svc.start(params(RecordMode::Mixed), sink).await.unwrap();

    // Cho dong chu chot vao store (nguon that cua phu de), khong qua sink.
    let mut lines = Vec::new();
    for _ in 0..200 {
        lines = svc.active_lines();
        if !lines.is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(
        dropped.load(std::sync::atomic::Ordering::SeqCst) > 0,
        "sink chet phai nhan duoc su kien"
    );
    assert_eq!(
        svc.active_session_id().as_deref(),
        Some(id.as_str()),
        "pump khong duoc don `active` chi vi sink khong nghe"
    );
    assert!(
        lines
            .iter()
            .any(|l| l.source_text == "Good morning everyone."
                && l.translated_text.as_deref() == Some("Bom dia a todos.")),
        "{lines:?}"
    );

    // Pause/Resume/Stop tac dong dung phien, khong bao `not_recording`.
    assert_eq!(svc.pause(), Ok(()));
    for _ in 0..80 {
        if svc.state() == rlt_core::SessionState::Paused {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert_eq!(svc.state(), rlt_core::SessionState::Paused);
    assert_eq!(svc.resume(), Ok(()));
    for _ in 0..80 {
        if svc.state() == rlt_core::SessionState::Recording {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert_eq!(svc.stop(), Ok(()));
    for _ in 0..80 {
        if svc.active_session_id().is_none() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(
        svc.active_session_id().is_none(),
        "Stop xong thi moi don `active`"
    );
    assert_eq!(svc.stop(), Err("not_recording".to_string()));
    assert!(
        svc.active_lines().is_empty(),
        "het phien thi khong con dong dang chay"
    );
}

#[tokio::test]
async fn active_lines_is_empty_when_idle() {
    let url = fake_soniox(false).await;
    let svc = service(&url, true, true);
    assert!(svc.active_lines().is_empty());
}

// ---------------------------------------------------------------- nhan nguoi noi (ADR-20)

/// Soniox gia co nhan: gui tin dau tien len `first`, sau 5 khung gui hai cau, nguoi "1" roi "2".
async fn fake_soniox_speakers(first: Arc<Mutex<Option<String>>>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        while let Ok((tcp, _)) = listener.accept().await {
            let first = first.clone();
            tokio::spawn(async move {
                #[allow(clippy::result_large_err)]
                let cb = |_: &Request, r: Response| -> Result<Response, ErrorResponse> { Ok(r) };
                let Ok(mut ws) = accept_hdr_async(tcp, cb).await else {
                    return;
                };
                if let Some(Ok(Message::Text(t))) = ws.next().await {
                    *first.lock().unwrap() = Some(t.to_string());
                }
                let mut frames = 0;
                while let Some(Ok(msg)) = ws.next().await {
                    match msg {
                        Message::Binary(_) => {
                            frames += 1;
                            if frames == 5 {
                                let m = r#"{"tokens":[
 {"text":"Good morning everyone.","start_ms":0,"end_ms":2000,"is_final":true,"language":"en","translation_status":"original","speaker":"1"},
 {"text":"Bom dia a todos.","is_final":true,"language":"pt","translation_status":"translation"},
 {"text":"<end>","is_final":true},
 {"text":"Thank you very much.","start_ms":3000,"end_ms":5000,"is_final":true,"language":"en","translation_status":"original","speaker":"2"},
 {"text":"Muito obrigado.","is_final":true,"language":"pt","translation_status":"translation"},
 {"text":"<end>","is_final":true}]}"#;
                                ws.send(Message::Text(m.into())).await.ok();
                            }
                        }
                        Message::Text(t) if t.as_str().is_empty() => {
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
    url
}

fn prefs_with(speaker_labels: bool) -> records::RecordPrefs {
    records::RecordPrefs {
        target_lang: "pt-PT".into(),
        listen_langs: vec![],
        mode: "mic".into(),
        ui_language: "en".into(),
        speaker_labels,
    }
}

#[tokio::test]
async fn speaker_labels_toggle_on_records_speakers_renames_and_sends_the_flag() {
    let first = Arc::new(Mutex::new(None));
    let url = fake_soniox_speakers(first.clone()).await;
    let svc = service(&url, true, true);
    // Mac dinh TAT, doi qua RecordPrefs, giu qua lan doc lai.
    assert!(
        !records::get_prefs(&svc.store.lock().unwrap())
            .unwrap()
            .speaker_labels
    );
    records::set_prefs(&svc.store.lock().unwrap(), &prefs_with(true)).unwrap();
    assert!(
        records::get_prefs(&svc.store.lock().unwrap())
            .unwrap()
            .speaker_labels
    );

    let (sink, events) = collector();
    let id = svc.start(params(RecordMode::Mic), sink).await.unwrap();
    assert!(
        wait_for(
            &events,
            |e| matches!(e, UiEvent::Speaker { speaker_key, .. } if speaker_key == "mic:0:2")
        )
        .await,
        "{:?}",
        events.lock().unwrap()
    );
    assert!(
        wait_for(
            &events,
            |e| matches!(e, UiEvent::Line { line } if line.source_text == "Thank you very much.")
        )
        .await
    );
    svc.stop().unwrap();
    assert!(wait_for(&events, |e| matches!(e, UiEvent::Stopped { .. })).await);

    assert!(
        first
            .lock()
            .unwrap()
            .as_deref()
            .unwrap()
            .contains("enable_speaker_diarization"),
        "bat cap thi gui co len Soniox"
    );
    {
        // Thu tu: SpeakerSeen den truoc dong dau tien cua nguoi do; dong mang khoa.
        let ev = events.lock().unwrap();
        let spk1 = ev
            .iter()
            .position(|e| matches!(e, UiEvent::Speaker { ordinal: 1, .. }))
            .unwrap();
        let line1 = ev.iter().position(|e| matches!(e, UiEvent::Line { line } if line.speaker_key.as_deref() == Some("mic:0:1"))).unwrap();
        assert!(spk1 < line1);
    }
    let store = svc.store.lock().unwrap();
    let d = records::get_session(&store, &id).unwrap();
    assert!(d.session.speaker_labels);
    assert_eq!(
        d.speakers
            .iter()
            .map(|s| (s.speaker_key.as_str(), s.ordinal))
            .collect::<Vec<_>>(),
        [("mic:0:1", 1), ("mic:0:2", 2)]
    );
    assert_eq!(
        d.lines
            .iter()
            .map(|l| l.speaker_key.clone().unwrap())
            .collect::<Vec<_>>(),
        ["mic:0:1", "mic:0:2"]
    );

    // Doi ten: cat/gop khoang trang, chuoi rong xoa ten, qua dai hoac co ky tu dieu khien bi tu choi, khoa la bao not_found.
    records::rename_speaker(&store, &id, "mic:0:1", "  Ana   Silva ").unwrap();
    assert_eq!(
        records::list_speakers(&store, &id).unwrap()[0]
            .display_name
            .as_deref(),
        Some("Ana Silva")
    );
    records::rename_speaker(&store, &id, "mic:0:1", "   ").unwrap();
    assert_eq!(
        records::list_speakers(&store, &id).unwrap()[0].display_name,
        None
    );
    assert_eq!(
        records::rename_speaker(&store, &id, "mic:0:1", &"x".repeat(25)).unwrap_err(),
        "speaker_name_invalid"
    );
    assert_eq!(
        records::rename_speaker(&store, &id, "mic:0:1", "a\u{7}b").unwrap_err(),
        "speaker_name_invalid"
    );
    assert_eq!(
        records::rename_speaker(&store, &id, "mic:0:9", "Bo").unwrap_err(),
        "not_found"
    );
    // Trung ten nguoi khac (khong phan biet hoa thuong) bi chan; giu ten cua chinh minh thi khong.
    records::rename_speaker(&store, &id, "mic:0:1", "Ana").unwrap();
    assert_eq!(
        records::rename_speaker(&store, &id, "mic:0:2", " ana ").unwrap_err(),
        "speaker_name_duplicate"
    );
    records::rename_speaker(&store, &id, "mic:0:1", "ANA").unwrap();
}

#[tokio::test]
async fn n3_edit_merge_and_overlay_follow_the_effective_label() {
    let first = Arc::new(Mutex::new(None));
    let url = fake_soniox_speakers(first.clone()).await;
    let svc = service(&url, true, true);
    records::set_prefs(&svc.store.lock().unwrap(), &prefs_with(true)).unwrap();
    let (sink, events) = collector();
    let id = svc.start(params(RecordMode::Mic), sink).await.unwrap();
    assert!(
        wait_for(
            &events,
            |e| matches!(e, UiEvent::Line { line } if line.source_text == "Thank you very much.")
        )
        .await
    );
    svc.stop().unwrap();
    assert!(wait_for(&events, |e| matches!(e, UiEvent::Stopped { .. })).await);
    let store = svc.store.lock().unwrap();
    let rows = records::get_session(&store, &id).unwrap().lines;
    let (l1, l2) = (rows[0].caption_line_id, rows[1].caption_line_id);
    assert!(!rows[0].speaker_edited);

    // Sua tay dong 1 sang nguoi 2: nhan hieu luc doi, nhan goc giu nguyen, dong co dau "da sua" va khong con dau doan.
    let prev = records::fix_line_speakers(&store, &id, &[l1], Some("mic:0:2")).unwrap();
    assert_eq!(prev, vec![records::LinePrevSpeaker { caption_line_id: l1, speaker_key_manual: None }]);
    let d = records::get_session(&store, &id).unwrap();
    assert_eq!(d.lines[0].speaker_key.as_deref(), Some("mic:0:2"));
    assert_eq!(d.lines[0].raw_speaker_key.as_deref(), Some("mic:0:1"));
    assert!(d.lines[0].speaker_edited && d.lines[0].speaker_guess == 0);

    // Dong dang hien cua phien dang ghi (anh chup cu, nhan goc) duoc phu nhan hieu luc.
    let mk = |id: i64, key: &str| crate::session::service::LineDto {
        caption_line_id: id,
        seq: id,
        offset_ms: 0,
        source_lang: "en".into(),
        source_text: "x".into(),
        translated_text: None,
        speaker_key: Some(key.into()),
        fragment_ids: vec![],
        speaker_guess: 1,
        speaker_edited: false,
        fragment_source: None,
        fragment_translation: None,
    };
    let mut live = vec![mk(l1, "mic:0:1"), mk(l2, "mic:0:2")];
    records::overlay_live_speakers(&store, &id, &mut live);
    assert_eq!(live[0].speaker_key.as_deref(), Some("mic:0:2"));
    assert!(live[0].speaker_edited && live[0].speaker_guess == 0);
    assert!(!live[1].speaker_edited && live[1].speaker_guess == 1);

    // Hoan tac tra ve nhu cu; gop roi tach lai; gop nguoc chieu bi tu choi.
    records::restore_line_speakers(&store, &id, &prev).unwrap();
    assert!(!records::get_session(&store, &id).unwrap().lines[0].speaker_edited);
    records::merge_speakers(&store, &id, "mic:0:1", "mic:0:2").unwrap();
    let d = records::get_session(&store, &id).unwrap();
    assert!(d.lines.iter().all(|l| l.speaker_key.as_deref() == Some("mic:0:2")));
    assert_eq!(
        records::merge_speakers(&store, &id, "mic:0:2", "mic:0:1").unwrap_err(),
        "speaker_merge_cycle"
    );
    records::unmerge_speaker(&store, &id, "mic:0:1").unwrap();
    let d = records::get_session(&store, &id).unwrap();
    assert_eq!(d.lines[0].speaker_key.as_deref(), Some("mic:0:1"));
}

#[tokio::test]
async fn speaker_labels_default_off_sends_the_old_first_message_and_stores_no_speakers() {
    let first = Arc::new(Mutex::new(None));
    let url = fake_soniox_speakers(first.clone()).await;
    let svc = service(&url, true, true);
    let (sink, events) = collector();
    let id = svc.start(params(RecordMode::Mic), sink).await.unwrap();
    assert!(wait_for(&events, |e| matches!(e, UiEvent::Line { .. })).await);
    svc.stop().unwrap();
    assert!(wait_for(&events, |e| matches!(e, UiEvent::Stopped { .. })).await);
    assert!(!first
        .lock()
        .unwrap()
        .as_deref()
        .unwrap()
        .contains("diarization"));
    assert!(!events
        .lock()
        .unwrap()
        .iter()
        .any(|e| matches!(e, UiEvent::Speaker { .. })));
    let d = records::get_session(&svc.store.lock().unwrap(), &id).unwrap();
    assert!(!d.session.speaker_labels && d.speakers.is_empty());
    assert!(d.lines.iter().all(|l| l.speaker_key.is_none()));
}

#[test]
fn speaker_labels_toggle_is_locked_while_recording() {
    let store = Store::open_in_memory().unwrap();
    assert_eq!(
        records::set_prefs_checked(&store, true, &prefs_with(true)).unwrap_err(),
        "recording_locked"
    );
    assert!(
        !records::get_prefs(&store).unwrap().speaker_labels,
        "khong doi gi khi bi khoa"
    );
    // Khi ghi, doi cac lua chon khac van duoc neu cong tac khong doi.
    records::set_prefs_checked(&store, true, &prefs_with(false)).unwrap();
    records::set_prefs_checked(&store, false, &prefs_with(true)).unwrap();
    assert_eq!(
        records::set_prefs_checked(&store, true, &prefs_with(false)).unwrap_err(),
        "recording_locked"
    );
}

// ================================================================= Do do tre phia app (chay tay)

type Stamps = Arc<Mutex<Vec<(String, std::time::Instant)>>>;

/// Soniox gia co moc thoi gian: moi tin gui di duoc ghi `(nhan, Instant truoc khi gui)` de so voi luc su kien toi `UiSink`.
/// Mot chu ky = 20 khung (moi khung ~20 ms thuc): A chu tam goc, B chu tam goc + dich, C chot cau co dich,
/// D chot cau KHONG co dich (chua `<end>`), E dich final den SAU `<end>`, F cau ke bat dau (dong chua dich moi dong).
async fn fake_soniox_timed(stamps: Stamps) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        while let Ok((tcp, _)) = listener.accept().await {
            let stamps = stamps.clone();
            tokio::spawn(async move {
                #[allow(clippy::result_large_err)]
                let cb = |_: &Request, r: Response| -> Result<Response, ErrorResponse> { Ok(r) };
                let Ok(mut ws) = accept_hdr_async(tcp, cb).await else {
                    return;
                };
                let _ = ws.next().await;
                let mut frames = 0usize;
                while let Some(Ok(msg)) = ws.next().await {
                    match msg {
                        Message::Binary(_) => {
                            frames += 1;
                            let (i, k) = ((frames - 1) / 20, (frames - 1) % 20);
                            let t0 = i as i64 * 1000;
                            let src = |t: String, fin: bool, s: i64, e: i64| {
                                format!(
                                    r#"{{"text":"{t}","start_ms":{s},"end_ms":{e},"is_final":{fin},"language":"en","translation_status":"original"}}"#
                                )
                            };
                            let tr = |t: String, fin: bool| {
                                format!(
                                    r#"{{"text":"{t}","is_final":{fin},"language":"pt","translation_status":"translation"}}"#
                                )
                            };
                            let end = r#"{"text":"<end>","is_final":true}"#;
                            let m = match k {
                                0 => Some((
                                    "A",
                                    format!("[{}]", src(format!("Alpha{i}"), false, t0, t0 + 200)),
                                )),
                                2 => Some((
                                    "B",
                                    format!(
                                        "[{},{}]",
                                        src(format!("Alpha{i} beta"), false, t0, t0 + 400),
                                        tr(format!("Ola{i}"), false)
                                    ),
                                )),
                                4 => Some((
                                    "C",
                                    format!(
                                        "[{},{},{end}]",
                                        src(format!("Alpha{i} beta."), true, t0, t0 + 500),
                                        tr(format!("Ola{i} bom."), true)
                                    ),
                                )),
                                8 => Some((
                                    "G",
                                    format!(
                                        "[{}]",
                                        src(format!("Gamma{i}"), false, t0 + 600, t0 + 700)
                                    ),
                                )),
                                10 => Some((
                                    "D",
                                    format!(
                                        "[{},{end}]",
                                        src(format!("Gamma{i} delta."), true, t0 + 600, t0 + 800)
                                    ),
                                )),
                                14 => Some((
                                    "E",
                                    format!("[{}]", tr(format!("Gama{i} entrega."), true)),
                                )),
                                _ => None,
                            };
                            if let Some((label, toks)) = m {
                                stamps
                                    .lock()
                                    .unwrap()
                                    .push((format!("{label}{i}"), std::time::Instant::now()));
                                ws.send(Message::Text(format!(r#"{{"tokens":{toks}}}"#).into()))
                                    .await
                                    .ok();
                            }
                        }
                        Message::Text(t) if t.as_str().is_empty() => {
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
    url
}

/// Do tre tu luc Soniox gia gui tin den luc `UiEvent` tuong ung toi sink (qua kenh thuc: parser -> tracker -> actor -> pump).
/// KHONG gom: mang that toi Soniox, doc/IPC cua webview, ve chu. Chay: `cargo test -p rlt-app measure_app_latency -- --ignored --nocapture`.
#[tokio::test]
#[ignore = "do thu cong, in bang so do"]
async fn measure_app_latency() {
    let stamps: Stamps = Arc::new(Mutex::new(Vec::new()));
    let url = fake_soniox_timed(stamps.clone()).await;
    let svc = service(&url, true, true);
    // RLT_MERGE_MODE=none = hanh vi cu (mot cau mot dong); mac dinh `sentence` = dong hien thi gop.
    let mode = std::env::var("RLT_MERGE_MODE").unwrap_or_else(|_| "sentence".into());
    svc.store
        .lock()
        .unwrap()
        .conn()
        .execute(
            "UPDATE settings SET segment_merge_mode = ?1 WHERE settings_id = 1",
            [&mode],
        )
        .unwrap();
    let seen: Arc<Mutex<Vec<(std::time::Instant, UiEvent)>>> = Arc::new(Mutex::new(Vec::new()));
    let s2 = seen.clone();
    let sink: UiSink = Arc::new(move |e| s2.lock().unwrap().push((std::time::Instant::now(), e)));
    svc.start(params(RecordMode::Mic), sink).await.unwrap();
    const CYCLES: usize = 25;
    tokio::time::sleep(Duration::from_millis(20 * 20 * CYCLES as u64 + 800)).await;
    svc.stop().unwrap();
    tokio::time::sleep(Duration::from_millis(500)).await;

    let stamps = stamps.lock().unwrap().clone();
    let seen = seen.lock().unwrap().clone();
    let first_after = |at: std::time::Instant, f: &dyn Fn(&UiEvent) -> bool| {
        seen.iter().find(|(t, e)| *t >= at && f(e)).map(|(t, _)| *t)
    };
    let ms =
        |a: std::time::Instant, b: std::time::Instant| b.duration_since(a).as_secs_f64() * 1000.0;
    let mut rows: Vec<(&str, &str, Vec<f64>)> = vec![
        ("A", "chu tam goc (non-final)", vec![]),
        ("B", "chu tam goc + dich non-final", vec![]),
        ("C", "cau chot co dich -> dong (Line)", vec![]),
        ("D", "cau chot chua co dich -> chu tam con hien", vec![]),
        ("E", "dich final den sau <end> -> chu tam co dich", vec![]),
    ];
    for (label, at) in &stamps {
        let (kind, i) = label.split_at(1);
        let i: usize = i.parse().unwrap();
        let hit = match kind {
            "A" => first_after(
                *at,
                &|e| matches!(e, UiEvent::Partial { partial: Some(p) } if p.source_text.ends_with(&format!("Alpha{i}"))),
            ),
            "B" => first_after(
                *at,
                &|e| matches!(e, UiEvent::Partial { partial: Some(p) } if p.source_text.ends_with(&format!("Alpha{i} beta")) && p.translated_text.as_deref().is_some_and(|t| t.ends_with(&format!("Ola{i}")))),
            ),
            "C" => first_after(
                *at,
                &|e| matches!(e, UiEvent::Line { line } if line.source_text.ends_with(&format!("Alpha{i} beta.")) && line.translated_text.as_deref().is_some_and(|t| t.ends_with(&format!("Ola{i} bom.")))),
            ),
            "D" => first_after(
                *at,
                &|e| matches!(e, UiEvent::Partial { partial: Some(p) } if p.source_text.contains(&format!("Gamma{i} delta."))),
            ),
            "E" => first_after(
                *at,
                &|e| matches!(e, UiEvent::Partial { partial: Some(p) } if p.translated_text.as_deref().is_some_and(|t| t.contains(&format!("Gama{i} entrega.")))),
            ),
            _ => continue,
        };
        if let Some(t) = hit {
            rows.iter_mut()
                .find(|r| r.0 == kind)
                .unwrap()
                .2
                .push(ms(*at, t));
        }
    }
    // F: dong chua dich chi dong khi cau ke bat dau (theo thiet ke); do tu luc dich final (E) den luc dong toi.
    let mut f_wait = Vec::new();
    for (label, at) in stamps.iter().filter(|(l, _)| l.starts_with('E')) {
        let i: usize = label[1..].parse().unwrap();
        if let Some(t) = first_after(
            *at,
            &|e| matches!(e, UiEvent::Line { line } if line.source_text.ends_with(&format!("Gamma{i} delta."))),
        ) {
            f_wait.push(ms(*at, t));
        }
    }
    let q = |v: &Vec<f64>, p: f64| {
        let mut s = v.clone();
        s.sort_by(|a, b| a.partial_cmp(b).unwrap());
        s[((s.len() as f64 - 1.0) * p).round() as usize]
    };
    println!(
        "\nDO TRE PHIA APP (ms), {CYCLES} chu ky, nguon gia 20 ms/khung, store SQLite trong bo nho"
    );
    println!(
        "{:<4}{:<52}{:>4}{:>9}{:>9}{:>9}",
        "", "su kien", "n", "p50", "p90", "max"
    );
    for (k, name, v) in &rows {
        if v.is_empty() {
            println!("{k:<4}{name:<52}   0   (khong thay su kien)");
            continue;
        }
        println!(
            "{k:<4}{name:<52}{:>4}{:>9.2}{:>9.2}{:>9.2}",
            v.len(),
            q(v, 0.5),
            q(v, 0.9),
            q(v, 1.0)
        );
    }
    if !f_wait.is_empty() {
        println!(
            "F   dong chua dich cho cau ke (theo thiet ke; E -> Line)   {:>4}{:>9.0}{:>9.0}{:>9.0}",
            f_wait.len(),
            q(&f_wait, 0.5),
            q(&f_wait, 0.9),
            q(&f_wait, 1.0)
        );
    }
    let lines = seen
        .iter()
        .filter(|(_, e)| matches!(e, UiEvent::Line { .. }))
        .count();
    println!("So UiEvent::Line: {lines}");
    // Dong hien thi: ban cuoi cua moi caption_line_id (gop thi cung id thay tai cho).
    let mut last: std::collections::BTreeMap<i64, usize> = std::collections::BTreeMap::new();
    for (_, e) in &seen {
        if let UiEvent::Line { line } = e {
            last.insert(
                line.caption_line_id,
                line.source_text.split_whitespace().count(),
            );
        }
    }
    let words: Vec<f64> = last.values().map(|w| *w as f64).collect();
    println!(
        "che do gop = {mode}: {} dong hien thi, {:.1} tu/dong (trung binh), toi da {} tu",
        last.len(),
        words.iter().sum::<f64>() / words.len().max(1) as f64,
        last.values().max().copied().unwrap_or(0)
    );
    for (k, _, v) in &rows {
        assert!(!v.is_empty(), "khong do duoc su kien {k}");
    }
}

// ---------------------------------------------------------------- gop dong theo nguoi noi (yeu cau chu 2026-12-04)

/// Soniox gia gui NAM cau trong mot tin (sau 5 khung): nguoi 1, 1, 2, 1, 2; cach nhau 500 ms, moi cau 2 giay, co ban dich.
async fn fake_soniox_five_turns() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        while let Ok((tcp, _)) = listener.accept().await {
            tokio::spawn(async move {
                #[allow(clippy::result_large_err)]
                let cb = |_: &Request, r: Response| -> Result<Response, ErrorResponse> { Ok(r) };
                let Ok(mut ws) = accept_hdr_async(tcp, cb).await else {
                    return;
                };
                let _ = ws.next().await;
                let mut frames = 0;
                while let Some(Ok(msg)) = ws.next().await {
                    match msg {
                        Message::Binary(_) => {
                            frames += 1;
                            if frames == 5 {
                                let turns = [
                                    ("1", "Good morning everyone.", "Bom dia a todos."),
                                    ("1", "Today we start.", "Hoje comecamos."),
                                    ("2", "Thank you very much.", "Muito obrigado."),
                                    ("1", "Let us begin.", "Vamos comecar."),
                                    ("2", "Sounds good.", "Parece bem."),
                                ];
                                let mut toks = Vec::new();
                                for (i, (spk, en, pt)) in turns.iter().enumerate() {
                                    let s = i as i64 * 2500;
                                    toks.push(format!(r#"{{"text":"{en}","start_ms":{s},"end_ms":{},"is_final":true,"language":"en","translation_status":"original","speaker":"{spk}"}}"#, s + 2000));
                                    toks.push(format!(r#"{{"text":"{pt}","is_final":true,"language":"pt","translation_status":"translation"}}"#));
                                    toks.push(r#"{"text":"<end>","is_final":true}"#.to_string());
                                }
                                ws.send(Message::Text(
                                    format!(r#"{{"tokens":[{}]}}"#, toks.join(",")).into(),
                                ))
                                .await
                                .ok();
                            }
                        }
                        Message::Text(t) if t.as_str().is_empty() => {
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
    url
}

/// Ghi mot phien voi cau hinh cho truoc; tra ve (ban moi nhat cua tung dong hien thi theo thu tu id, so hang store, active_lines luc dang ghi).
async fn five_turns(
    labels: bool,
    merge_mode: &str,
) -> (
    Vec<super::service::LineDto>,
    i64,
    Vec<super::service::LineDto>,
) {
    let url = fake_soniox_five_turns().await;
    let svc = service(&url, true, true);
    svc.store
        .lock()
        .unwrap()
        .conn()
        .execute(
            "UPDATE settings SET segment_merge_mode = ?1 WHERE settings_id = 1",
            [merge_mode],
        )
        .unwrap();
    records::set_prefs(&svc.store.lock().unwrap(), &prefs_with(labels)).unwrap();
    let (sink, events) = collector();
    let id = svc.start(params(RecordMode::Mic), sink).await.unwrap();
    assert!(wait_for(&events, |e| matches!(e, UiEvent::Line { line } if line.fragment_source.as_deref() == Some("Sounds good."))).await, "{:?}", events.lock().unwrap());
    let active = svc.active_lines();
    svc.stop().unwrap();
    assert!(wait_for(&events, |e| matches!(e, UiEvent::Stopped { .. })).await);
    let mut latest: Vec<super::service::LineDto> = Vec::new();
    for e in events.lock().unwrap().iter() {
        if let UiEvent::Line { line } = e {
            match latest
                .iter()
                .position(|l| l.caption_line_id == line.caption_line_id)
            {
                Some(i) => latest[i] = line.clone(),
                None => latest.push(line.clone()),
            }
        }
    }
    let rows: i64 = svc
        .store
        .lock()
        .unwrap()
        .conn()
        .query_row(
            "SELECT count(*) FROM caption_lines WHERE session_id = ?1",
            [&id],
            |r| r.get(0),
        )
        .unwrap();
    (latest, rows, active)
}

#[tokio::test]
async fn alternating_speakers_never_share_a_display_line_but_the_same_speaker_joins() {
    let (lines, rows, active) = five_turns(true, "sentence").await;
    assert_eq!(rows, 5, "store: mot hang moi cau, khong doi");
    let got: Vec<(&str, Option<&str>)> = lines
        .iter()
        .map(|l| (l.source_text.as_str(), l.speaker_key.as_deref()))
        .collect();
    assert_eq!(
        got,
        [
            ("Good morning everyone. Today we start.", Some("mic:0:1")),
            ("Thank you very much.", Some("mic:0:2")),
            ("Let us begin.", Some("mic:0:1")),
            ("Sounds good.", Some("mic:0:2")),
        ],
        "cung nguoi noi lien nhau thi gop, doi nguoi thi cat dong du nghi 500 ms va chua toi 70 tu"
    );
    assert_eq!(
        lines[0].translated_text.as_deref(),
        Some("Bom dia a todos. Hoje comecamos.")
    );
    // Man Ghi gan lai giua phien thay dung cac dong hien thi nay (khong phai 5 hang store).
    assert_eq!(
        active
            .iter()
            .map(|l| l.source_text.as_str())
            .collect::<Vec<_>>(),
        lines
            .iter()
            .map(|l| l.source_text.as_str())
            .collect::<Vec<_>>()
    );
}

#[tokio::test]
async fn without_speaker_labels_sentences_still_merge_by_source_pause_and_words_only() {
    let (lines, rows, _) = five_turns(false, "sentence").await;
    assert_eq!(rows, 5);
    assert_eq!(
        lines.len(),
        1,
        "nhan nguoi noi tat: chi theo nguon/ngon ngu/nghi/so tu nhu truoc"
    );
    assert!(lines[0].speaker_key.is_none());
    assert_eq!(lines[0].source_text.split_whitespace().count(), 15);
}

#[tokio::test]
async fn merge_mode_none_with_speaker_labels_is_one_line_per_sentence() {
    let (lines, rows, _) = five_turns(true, "none").await;
    assert_eq!((rows, lines.len()), (5, 5));
    assert_eq!(
        lines
            .iter()
            .map(|l| l.speaker_key.as_deref().unwrap())
            .collect::<Vec<_>>(),
        ["mic:0:1", "mic:0:1", "mic:0:2", "mic:0:1", "mic:0:2"]
    );
}

#[test]
fn segment_prefs_roundtrip_validation_and_defaults() {
    let store = Store::open_in_memory().unwrap();
    let d = records::get_segment_prefs(&store).unwrap();
    assert_eq!(
        d,
        records::SegmentPrefs {
            merge_enabled: true,
            pause_seconds: 10,
            max_words: 70,
            max_duration_seconds: 60
        },
        "mac dinh theo spec"
    );
    let p = records::SegmentPrefs {
        merge_enabled: false,
        pause_seconds: 3,
        max_words: 40,
        max_duration_seconds: 30,
    };
    records::set_segment_prefs(&store, &p).unwrap();
    assert_eq!(records::get_segment_prefs(&store).unwrap(), p);
    let mode = |s: &Store| {
        s.conn()
            .query_row(
                "SELECT segment_merge_mode FROM settings WHERE settings_id = 1",
                [],
                |r| r.get::<_, String>(0),
            )
            .unwrap()
    };
    assert_eq!(mode(&store), "none");
    records::set_segment_prefs(
        &store,
        &records::SegmentPrefs {
            merge_enabled: true,
            ..p.clone()
        },
    )
    .unwrap();
    assert_eq!(mode(&store), "sentence");
    store
        .conn()
        .execute(
            "UPDATE settings SET segment_merge_mode = 'pause' WHERE settings_id = 1",
            [],
        )
        .unwrap();
    records::set_segment_prefs(
        &store,
        &records::SegmentPrefs {
            merge_enabled: true,
            ..p.clone()
        },
    )
    .unwrap();
    assert_eq!(
        mode(&store),
        "pause",
        "bat/tat khong doi che do 'pause' dang chon"
    );
    for bad in [
        records::SegmentPrefs {
            pause_seconds: 0,
            ..p.clone()
        },
        records::SegmentPrefs {
            pause_seconds: 31,
            ..p.clone()
        },
        records::SegmentPrefs {
            max_words: 25,
            ..p.clone()
        },
        records::SegmentPrefs {
            max_words: 125,
            ..p.clone()
        },
        records::SegmentPrefs {
            max_words: 72,
            ..p.clone()
        },
        records::SegmentPrefs {
            max_duration_seconds: 15,
            ..p.clone()
        },
        records::SegmentPrefs {
            max_duration_seconds: 62,
            ..p.clone()
        },
    ] {
        assert_eq!(
            records::set_segment_prefs(&store, &bad).unwrap_err(),
            "prefs_invalid",
            "{bad:?}"
        );
    }
    assert_eq!(
        records::get_segment_prefs(&store).unwrap().max_words,
        40,
        "gia tri xau khong ghi gi"
    );
}
