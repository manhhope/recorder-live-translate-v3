//! Kịch bản với server WebSocket giả trên loopback. Không gọi Soniox thật, không có khoá thật.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use rlt_soniox::{
    run_session, Auth, Event, ReconnectPolicy, SessionSettings, SonioxConfig, SonioxError,
};
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use tokio::time::timeout;
use tokio_tungstenite::accept_hdr_async;
use tokio_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tokio_tungstenite::tungstenite::http::StatusCode;
use tokio_tungstenite::tungstenite::Message;

const FAKE_KEY: &str = "fake-test-key-not-real";
const FRAME: usize = 3200; // 100 ms PCM s16le 16 kHz mono

#[derive(Clone, Copy)]
enum Script {
    /// Đợi khung audio đầu, gửi token gốc + dịch + `<end>`, đợi khung TEXT rỗng rồi gửi `finished`.
    Tokens,
    /// Gửi lỗi JSON rồi đóng.
    Error(u16, &'static str),
    /// Đợi khung audio đầu, gửi một token gốc dở rồi cắt TCP không có khung Close.
    Cut,
    /// Như `Cut` nhưng token dở mang nhãn người nói "1" (đủ dài để không bị coi là câu ngắn).
    CutSpeaker,
    /// Như `Tokens` nhưng token nguồn mang nhãn người nói ("1" rồi "2").
    Speakers,
    /// Nhận cấu hình rồi đóng bằng khung Close có mã và lý do (không có tin lỗi JSON trước).
    CloseWith(u16, &'static str),
    /// Từ chối ngay ở bước bắt tay HTTP.
    Http(u16),
    /// Lỗi 400 "Context is too long" qua tin WebSocket rồi đóng.
    ContextTooLong,
    /// Đợi khung audio đầu, gửi lần lượt các tin ở `LIVE_MSGS` (non-final rồi final), đợi khung TEXT rỗng rồi `finished`.
    Live,
}

/// Chuỗi tin Soniox giả: chữ gốc và dịch non-final được gửi lại và nới dần, rồi final + `<end>`.
const LIVE_MSGS: [&str; 4] = [
    r#"{"tokens":[{"text":"Hello","start_ms":0,"end_ms":300,"is_final":false,"language":"en","translation_status":"original"}]}"#,
    r#"{"tokens":[{"text":"Hello wor","start_ms":0,"end_ms":500,"is_final":false,"language":"en","translation_status":"original"},{"text":"Ola","is_final":false,"language":"pt","translation_status":"translation"}]}"#,
    r#"{"tokens":[{"text":"Hello world.","start_ms":0,"end_ms":900,"is_final":true,"language":"en","translation_status":"original"},{"text":"Ola mu","is_final":false,"language":"pt","translation_status":"translation"}]}"#,
    r#"{"tokens":[{"text":"Ola mundo.","is_final":true,"language":"pt","translation_status":"translation"},{"text":"<end>","is_final":true}]}"#,
];

#[derive(Default, Debug)]
struct Seen {
    auth: Vec<Option<String>>,
    start_messages: Vec<String>,
    binary_frames: Vec<usize>,
    empty_text: usize,
}

struct Server {
    url: String,
    seen: Arc<Mutex<Seen>>,
}

const TOKENS_MSG: &str = r#"{"tokens":[
 {"text":"Hello world.","start_ms":0,"end_ms":900,"is_final":true,"language":"en","translation_status":"original"},
 {"text":"Ola mundo.","is_final":true,"language":"pt","translation_status":"translation"},
 {"text":"<end>","is_final":true}]}"#;

const CUT_SPEAKER_MSG: &str = r#"{"tokens":[{"text":"Still talking here.","start_ms":0,"end_ms":3000,"is_final":true,"language":"en","translation_status":"original","speaker":"1"}]}"#;

const SPEAKERS_MSG: &str = r#"{"tokens":[
 {"text":"Hello world, this is one.","start_ms":0,"end_ms":3000,"is_final":true,"language":"en","translation_status":"original","speaker":"1"},
 {"text":"Ola mundo.","is_final":true,"language":"pt","translation_status":"translation","speaker":"9"},
 {"text":"<end>","is_final":true}]}"#;

async fn spawn_server(scripts: Vec<Script>) -> Server {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Seen::default()));
    let seen2 = seen.clone();
    tokio::spawn(async move {
        for script in scripts {
            let Ok((tcp, _)) = listener.accept().await else {
                return;
            };
            let seen = seen2.clone();
            tokio::spawn(async move {
                let cb_seen = seen.clone();
                #[allow(clippy::result_large_err)] // kiểu ErrorResponse do tungstenite quy định
                let cb = move |req: &Request, resp: Response| -> Result<Response, ErrorResponse> {
                    let h = req
                        .headers()
                        .get("authorization")
                        .map(|v| v.to_str().unwrap().to_owned());
                    cb_seen.lock().unwrap().auth.push(h);
                    if let Script::Http(code) = script {
                        let mut r = ErrorResponse::new(None);
                        *r.status_mut() = StatusCode::from_u16(code).unwrap();
                        return Err(r);
                    }
                    Ok(resp)
                };
                let Ok(mut ws) = accept_hdr_async(tcp, cb).await else {
                    return;
                };
                if let Some(Ok(Message::Text(t))) = ws.next().await {
                    seen.lock().unwrap().start_messages.push(t.to_string());
                }
                match script {
                    Script::Error(code, ty) => {
                        let m = format!(
                            r#"{{"error_code":{code},"error_type":"{ty}","error_message":"x"}}"#
                        );
                        ws.send(Message::Text(m.into())).await.ok();
                        ws.close(None).await.ok();
                    }
                    Script::Live => {
                        let mut sent = false;
                        while let Some(Ok(msg)) = ws.next().await {
                            match msg {
                                Message::Binary(_) if !sent => {
                                    sent = true;
                                    for m in LIVE_MSGS {
                                        ws.send(Message::Text(m.into())).await.ok();
                                    }
                                }
                                Message::Text(t) if t.as_str().is_empty() => {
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
                    Script::Tokens | Script::Cut | Script::CutSpeaker | Script::Speakers => {
                        let mut sent = false;
                        while let Some(Ok(msg)) = ws.next().await {
                            match msg {
                                Message::Binary(b) => {
                                    seen.lock().unwrap().binary_frames.push(b.len());
                                    if !sent {
                                        sent = true;
                                        if matches!(script, Script::Cut) {
                                            let part = r#"{"tokens":[{"text":"Partial","start_ms":0,"end_ms":300,"is_final":true,"language":"en","translation_status":"original"}]}"#;
                                            ws.send(Message::Text(part.into())).await.ok();
                                            return; // drop: TCP cắt, không có khung Close
                                        }
                                        if matches!(script, Script::CutSpeaker) {
                                            ws.send(Message::Text(CUT_SPEAKER_MSG.into()))
                                                .await
                                                .ok();
                                            return;
                                        }
                                        let msg = if matches!(script, Script::Speakers) {
                                            SPEAKERS_MSG
                                        } else {
                                            TOKENS_MSG
                                        };
                                        ws.send(Message::Text(msg.into())).await.ok();
                                    }
                                }
                                Message::Text(t) if t.as_str().is_empty() => {
                                    seen.lock().unwrap().empty_text += 1;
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
                    Script::CloseWith(code, reason) => {
                        use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
                        use tokio_tungstenite::tungstenite::protocol::CloseFrame;
                        ws.close(Some(CloseFrame {
                            code: CloseCode::from(code),
                            reason: reason.into(),
                        }))
                        .await
                        .ok();
                    }
                    Script::ContextTooLong => {
                        let m = r#"{"error_code":400,"error_message":"Context is too long."}"#;
                        ws.send(Message::Text(m.into())).await.ok();
                        ws.close(None).await.ok();
                    }
                    Script::Http(_) => {}
                }
            });
        }
    });
    Server { url, seen }
}

fn settings_diar(url: &str, speaker_diarization: bool) -> SessionSettings {
    let mut cfg = SonioxConfig::new("pt");
    cfg.url = url.to_owned();
    cfg.speaker_diarization = speaker_diarization;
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

struct Run {
    audio: mpsc::Sender<Vec<u8>>,
    events: mpsc::Receiver<Event>,
    task: tokio::task::JoinHandle<Result<(), SonioxError>>,
}

fn start(url: &str) -> Run {
    start_diar(url, false)
}

fn start_diar(url: &str, speaker_diarization: bool) -> Run {
    let (audio, arx) = mpsc::channel(16);
    let (etx, events) = mpsc::channel(64);
    let task = tokio::spawn(run_session(
        settings_diar(url, speaker_diarization),
        Auth::new(FAKE_KEY),
        arx,
        etx,
    ));
    Run {
        audio,
        events,
        task,
    }
}

/// Đóng đầu gửi audio (hết âm thanh).
fn end_audio(run: &mut Run) {
    run.audio = mpsc::channel(1).0;
}

/// Mọi sự kiện kể cả `Partial` (chữ tạm).
async fn next_any(run: &mut Run) -> Event {
    timeout(Duration::from_secs(5), run.events.recv())
        .await
        .expect("het gio cho su kien")
        .expect("kenh dong")
}

/// Bỏ qua `Partial`: các kịch bản cũ chỉ quan tâm đoạn hoàn chỉnh và lỗi.
async fn next(run: &mut Run) -> Event {
    loop {
        let e = next_any(run).await;
        if !matches!(e, Event::Partial { .. }) {
            return e;
        }
    }
}

fn assert_clean_start(seen: &Seen) {
    for a in &seen.auth {
        assert_eq!(a.as_deref(), Some(format!("Bearer {FAKE_KEY}").as_str()));
    }
    for m in &seen.start_messages {
        assert!(
            !m.contains("api_key"),
            "cau hinh khong duoc chua api_key: {m}"
        );
        assert!(!m.contains(FAKE_KEY));
        assert!(m.contains(r#""model":"stt-rt-v6""#));
        assert!(m.contains(r#""sample_rate":16000"#));
        assert!(m.contains(r#""audio_format":"pcm_s16le""#));
    }
}

#[tokio::test]
async fn scenario_tokens_flow_into_segment_tracker() {
    let server = spawn_server(vec![Script::Tokens]).await;
    let mut run = start(&server.url);
    run.audio.send(vec![0u8; FRAME]).await.unwrap();
    run.audio.send(vec![0u8; FRAME]).await.unwrap();

    assert_eq!(
        next(&mut run).await,
        Event::Connected {
            stream_offset_ms: 0
        }
    );
    let Event::Segment {
        segment,
        offset_ms,
        stream_epoch,
    } = next(&mut run).await
    else {
        panic!("can Segment")
    };
    assert_eq!(stream_epoch, 0, "luong dau la epoch 0");
    assert_eq!(segment.source_text, "Hello world.");
    assert_eq!(segment.translated_text, "Ola mundo.");
    assert_eq!(segment.source_lang.as_deref(), Some("en"));
    assert_eq!(offset_ms, Some(0));

    end_audio(&mut run);
    assert_eq!(next(&mut run).await, Event::Finished);
    assert!(run.task.await.unwrap().is_ok());

    let seen = server.seen.lock().unwrap();
    assert_clean_start(&seen);
    assert_eq!(seen.auth.len(), 1);
    assert_eq!(seen.binary_frames, vec![FRAME, FRAME]);
    assert_eq!(
        seen.empty_text, 1,
        "phai gui khung TEXT rong de bao het audio"
    );
}

#[tokio::test]
async fn scenario_408_is_classified_and_reconnects() {
    let server = spawn_server(vec![Script::Error(408, ""), Script::Tokens]).await;
    let mut run = start(&server.url);

    assert!(matches!(next(&mut run).await, Event::Connected { .. }));
    match next(&mut run).await {
        Event::Reconnecting {
            error, failures, ..
        } => {
            assert_eq!(error, SonioxError::Timeout);
            assert_eq!(failures, 1);
        }
        e => panic!("can Reconnecting, nhan {e:?}"),
    }
    assert!(matches!(next(&mut run).await, Event::Connected { .. }));
    run.audio.send(vec![0u8; FRAME]).await.unwrap();
    assert!(matches!(next(&mut run).await, Event::Segment { .. }));
    end_audio(&mut run);
    assert_eq!(next(&mut run).await, Event::Finished);
    assert!(run.task.await.unwrap().is_ok());

    let seen = server.seen.lock().unwrap();
    assert_eq!(seen.auth.len(), 2);
    assert_clean_start(&seen);
}

#[tokio::test]
async fn scenario_quota_exhausted_stops_without_reconnect() {
    let server = spawn_server(vec![
        Script::Error(402, "organization_balance_exhausted"),
        Script::Tokens,
    ])
    .await;
    let mut run = start(&server.url);

    assert!(matches!(next(&mut run).await, Event::Connected { .. }));
    let want = SonioxError::QuotaExhausted {
        error_type: "organization_balance_exhausted".into(),
    };
    assert_eq!(next(&mut run).await, Event::Failed(want.clone()));
    assert_eq!(run.task.await.unwrap(), Err(want));

    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(
        server.seen.lock().unwrap().auth.len(),
        1,
        "khong duoc noi lai khi het quota"
    );
}

#[tokio::test]
async fn scenario_network_cut_reconnects_and_keeps_offset() {
    let server = spawn_server(vec![Script::Cut, Script::Tokens]).await;
    let mut run = start(&server.url);
    run.audio.send(vec![0u8; FRAME]).await.unwrap();

    assert_eq!(
        next(&mut run).await,
        Event::Connected {
            stream_offset_ms: 0
        }
    );
    // Luồng bị cắt khi đoạn "Partial" còn dở: flush ra thành Segment rồi báo nối lại.
    let Event::Segment {
        segment,
        stream_epoch,
        ..
    } = next(&mut run).await
    else {
        panic!("can Segment")
    };
    assert_eq!(
        stream_epoch, 0,
        "doan dang do khi luong 0 dut van thuoc epoch 0"
    );
    assert_eq!(segment.source_text, "Partial");
    assert!(matches!(
        next(&mut run).await,
        Event::Reconnecting {
            error: SonioxError::Network(_),
            ..
        }
    ));
    // 100 ms audio đã đi qua luồng cũ: luồng mới bắt đầu ở mốc 100 ms.
    assert_eq!(
        next(&mut run).await,
        Event::Connected {
            stream_offset_ms: 100
        }
    );

    run.audio.send(vec![0u8; FRAME]).await.unwrap();
    let Event::Segment {
        segment,
        offset_ms,
        stream_epoch,
    } = next(&mut run).await
    else {
        panic!("can Segment")
    };
    assert_eq!(stream_epoch, 1, "sau khi noi lai: epoch tang");
    assert_eq!(segment.source_text, "Hello world.");
    assert_eq!(offset_ms, Some(100));
    end_audio(&mut run);
    assert_eq!(next(&mut run).await, Event::Finished);
    assert!(run.task.await.unwrap().is_ok());
    assert_eq!(server.seen.lock().unwrap().auth.len(), 2);
}

#[tokio::test]
async fn handshake_401_is_auth_failure_and_not_retried() {
    let server = spawn_server(vec![Script::Http(401), Script::Tokens]).await;
    let mut run = start(&server.url);
    assert_eq!(
        next(&mut run).await,
        Event::Failed(SonioxError::Auth { code: 401 })
    );
    assert_eq!(
        run.task.await.unwrap(),
        Err(SonioxError::Auth { code: 401 })
    );
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(server.seen.lock().unwrap().auth.len(), 1);
}

#[tokio::test]
async fn auth_debug_hides_key() {
    assert!(!format!("{:?}", Auth::new(FAKE_KEY)).contains(FAKE_KEY));
}

/// Chữ tạm (non-final) đi ra TRƯỚC đoạn final, được thay chứ không nối, và bị xoá sau đoạn hoàn chỉnh.
#[tokio::test]
async fn scenario_non_final_text_is_emitted_before_final_and_replaced() {
    let server = spawn_server(vec![Script::Live]).await;
    let mut run = start(&server.url);
    run.audio.send(vec![0u8; FRAME]).await.unwrap();

    assert!(matches!(next_any(&mut run).await, Event::Connected { .. }));
    let mut seen: Vec<String> = Vec::new();
    let mut final_at = None;
    // Thu cho tới khi đoạn hoàn chỉnh và lệnh xoá chữ tạm sau nó đều đã tới.
    loop {
        match next_any(&mut run).await {
            Event::Partial { live: Some(l), .. } => {
                seen.push(format!("{}|{}", l.source, l.translation))
            }
            Event::Partial { live: None, .. } => {
                seen.push("CLEAR".into());
                break;
            }
            Event::Segment { segment, .. } => {
                assert_eq!(segment.source_text, "Hello world.");
                assert_eq!(segment.translated_text, "Ola mundo.");
                final_at = Some(seen.len());
            }
            e => panic!("khong mong doi {e:?}"),
        }
    }
    assert_eq!(
        seen,
        vec!["Hello|", "Hello wor|Ola", "Hello world.|Ola mu", "CLEAR"],
        "chu tam phai thay tai cho, khong noi them"
    );
    // Đoạn final đến sau mọi chữ tạm của nó và trước lệnh xoá.
    assert_eq!(final_at, Some(3));

    end_audio(&mut run);
    assert_eq!(next(&mut run).await, Event::Finished);
    assert!(run.task.await.unwrap().is_ok());
}

/// Tin nhắn cấu hình đầu tiên (nhận trên dây) khi cờ tắt: CHÍNH XÁC như bản trước khi có nhãn người nói.
#[tokio::test]
async fn scenario_flag_off_first_message_on_the_wire_is_the_old_one() {
    let server = spawn_server(vec![Script::Tokens]).await;
    let mut run = start(&server.url);
    run.audio.send(vec![0u8; FRAME]).await.unwrap();
    assert!(matches!(next(&mut run).await, Event::Connected { .. }));
    assert!(matches!(next(&mut run).await, Event::Segment { .. }));
    end_audio(&mut run);
    assert_eq!(next(&mut run).await, Event::Finished);
    assert!(run.task.await.unwrap().is_ok());

    let seen = server.seen.lock().unwrap();
    assert_eq!(seen.start_messages.len(), 1);
    assert_eq!(
        seen.start_messages[0],
        r#"{"audio_format":"pcm_s16le","enable_endpoint_detection":true,"enable_language_identification":true,"max_endpoint_delay_ms":700,"model":"stt-rt-v6","num_channels":1,"sample_rate":16000,"translation":{"target_language":"pt","type":"one_way"}}"#
    );
    assert!(!seen.start_messages[0].contains("diarization"));
}

#[tokio::test]
async fn scenario_flag_on_sends_the_flag_and_segments_carry_the_speaker_of_source_tokens() {
    let server = spawn_server(vec![Script::Speakers]).await;
    let mut run = start_diar(&server.url, true);
    run.audio.send(vec![0u8; FRAME]).await.unwrap();
    assert!(matches!(next(&mut run).await, Event::Connected { .. }));
    let Event::Segment {
        segment,
        stream_epoch,
        ..
    } = next(&mut run).await
    else {
        panic!("can Segment")
    };
    assert_eq!(stream_epoch, 0);
    assert_eq!(
        segment.speaker_label.as_deref(),
        Some("1"),
        "chi tin nhan tren token goc; nhan '9' tren token dich bi bo"
    );
    assert_eq!(segment.translated_text, "Ola mundo.");
    end_audio(&mut run);
    assert_eq!(next(&mut run).await, Event::Finished);
    assert!(run.task.await.unwrap().is_ok());
    let seen = server.seen.lock().unwrap();
    assert!(seen.start_messages[0].contains(r#""enable_speaker_diarization":true"#));
}

/// Đứt luồng hai lần liên tiếp: epoch 0, 1, 2; nhãn "1" ở mỗi luồng là người có thể khác nhau nên phải đi kèm epoch.
#[tokio::test]
async fn scenario_epoch_increases_on_every_new_stream_and_labels_do_not_cross_streams() {
    let server = spawn_server(vec![
        Script::CutSpeaker,
        Script::CutSpeaker,
        Script::Speakers,
    ])
    .await;
    let mut run = start_diar(&server.url, true);
    run.audio.send(vec![0u8; FRAME]).await.unwrap();

    let mut epochs = Vec::new();
    let mut labels = Vec::new();
    while epochs.len() < 3 {
        match next(&mut run).await {
            Event::Segment {
                segment,
                stream_epoch,
                ..
            } => {
                epochs.push(stream_epoch);
                labels.push(segment.speaker_label.clone());
            }
            Event::Connected { .. } | Event::Reconnecting { .. } => {}
            e => panic!("khong mong doi {e:?}"),
        }
        // Mỗi luồng mới cần một khung audio để server giả gửi token.
        let _ = run.audio.try_send(vec![0u8; FRAME]);
    }
    assert_eq!(epochs, vec![0, 1, 2], "epoch tang moi lan mo luong moi");
    assert_eq!(
        labels,
        vec![Some("1".to_string()); 3],
        "nhan '1' o ca ba luong: chi khoa (epoch, nhan) moi phan biet duoc"
    );
    end_audio(&mut run);
    assert_eq!(next(&mut run).await, Event::Finished);
    assert!(run.task.await.unwrap().is_ok());
    assert_eq!(server.seen.lock().unwrap().auth.len(), 3);
}

/// Đối chiếu t_5607df473025 (400 "Invalid language hint"): lỗi cấu hình dạng JSON được phân loại Rejected, không retry,
/// không bị gộp thành Network.
#[tokio::test]
async fn scenario_400_json_config_error_is_rejected_not_network() {
    let server = spawn_server(vec![Script::Error(400, "invalid_request")]).await;
    let mut run = start(&server.url);
    run.audio.send(vec![0u8; FRAME]).await.unwrap();
    assert!(matches!(next(&mut run).await, Event::Connected { .. }));
    let Event::Failed(SonioxError::Rejected { code: 400, .. }) = next(&mut run).await else {
        panic!("can Failed(Rejected 400)")
    };
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(
        server.seen.lock().unwrap().auth.len(),
        1,
        "400 khong duoc noi lai"
    );
}

/// Soniox đóng bằng khung Close (không có JSON lỗi): vẫn là Network (nối lại) nhưng lý do ghi rõ mã và lý do đóng.
#[tokio::test]
async fn scenario_close_frame_without_json_keeps_code_and_reason_in_network_detail() {
    let server = spawn_server(vec![Script::CloseWith(1008, "bad config"), Script::Tokens]).await;
    let mut run = start(&server.url);
    run.audio.send(vec![0u8; FRAME]).await.unwrap();
    assert!(matches!(next(&mut run).await, Event::Connected { .. }));
    let Event::Reconnecting {
        error: SonioxError::Network(m),
        ..
    } = next(&mut run).await
    else {
        panic!("can Reconnecting(Network)")
    };
    assert!(m.starts_with("stream/closed:"), "{m}");
    assert!(m.contains("code=1008") && m.contains("bad config"), "{m}");
    assert!(!m.contains(FAKE_KEY));
}

fn ctx_of(start_message: &str) -> Option<serde_json::Value> {
    let v: serde_json::Value = serde_json::from_str(start_message).unwrap();
    v.get("context").cloned()
}

fn ctx_with(n: usize) -> serde_json::Value {
    let terms: Vec<_> = (0..n).map(|i| format!("t{i}")).collect();
    let pairs: Vec<_> = (0..n)
        .map(|i| serde_json::json!({"source": format!("t{i}"), "target": format!("T{i}")}))
        .collect();
    serde_json::json!({"terms": terms, "translation_terms": pairs})
}

fn start_ctx(url: &str, n: usize) -> Run {
    let mut s = settings_diar(url, false);
    s.config.context = Some(ctx_with(n));
    let (audio, arx) = mpsc::channel(16);
    let (etx, events) = mpsc::channel(64);
    let task = tokio::spawn(run_session(s, Auth::new(FAKE_KEY), arx, etx));
    Run {
        audio,
        events,
        task,
    }
}

/// AC-N7.9.4: Soniox bao "Context is too long" thi tu thu lai voi 50%, roi phien van chay.
#[tokio::test]
async fn scenario_context_too_long_retries_with_half_and_session_continues() {
    let server = spawn_server(vec![Script::ContextTooLong, Script::Tokens]).await;
    let mut run = start_ctx(&server.url, 8);
    run.audio.send(vec![0u8; FRAME]).await.unwrap();
    assert!(matches!(next(&mut run).await, Event::Connected { .. }));
    assert_eq!(
        next(&mut run).await,
        Event::ContextReduced {
            percent_kept: 50,
            terms_kept: 4
        }
    );
    assert!(matches!(next(&mut run).await, Event::Connected { .. }));
    run.audio.send(vec![0u8; FRAME]).await.unwrap();
    assert!(matches!(next(&mut run).await, Event::Segment { .. }));
    {
        let seen = server.seen.lock().unwrap();
        assert_eq!(seen.start_messages.len(), 2);
        assert_eq!(ctx_of(&seen.start_messages[0]).unwrap(), ctx_with(8));
        let second = ctx_of(&seen.start_messages[1]).unwrap();
        assert_eq!(second["terms"].as_array().unwrap().len(), 4);
        assert_eq!(second["translation_terms"].as_array().unwrap().len(), 4);
        assert_eq!(second["terms"][0], "t0", "giu dau danh sach uu tien");
    }
    end_audio(&mut run);
    assert!(matches!(next(&mut run).await, Event::Finished));
}

/// Ba lan lui 50%, 25%, 0%: cau hinh cuoi khong con khoa `context`, phien van bat dau.
#[tokio::test]
async fn scenario_context_too_long_steps_50_25_0_then_no_context() {
    let server = spawn_server(vec![
        Script::ContextTooLong,
        Script::ContextTooLong,
        Script::ContextTooLong,
        Script::Tokens,
    ])
    .await;
    let mut run = start_ctx(&server.url, 8);
    run.audio.send(vec![0u8; FRAME]).await.unwrap();
    let mut percents = Vec::new();
    loop {
        match next(&mut run).await {
            Event::ContextReduced { percent_kept, .. } => percents.push(percent_kept),
            Event::Connected { .. } if percents.len() == 3 => break,
            Event::Connected { .. } => {}
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(percents, vec![50, 25, 0]);
    run.audio.send(vec![0u8; FRAME]).await.unwrap();
    assert!(matches!(next(&mut run).await, Event::Segment { .. }));
    let sizes: Vec<usize>;
    {
        let seen = server.seen.lock().unwrap();
        sizes = seen
            .start_messages
            .iter()
            .map(|m| {
                ctx_of(m)
                    .map(|c| c["terms"].as_array().unwrap().len())
                    .unwrap_or(0)
            })
            .collect();
        assert!(ctx_of(seen.start_messages.last().unwrap()).is_none());
    }
    assert_eq!(sizes, vec![8, 4, 2, 0]);
}

/// Het cac buoc lui van bi tu choi 400: that bai ro rang, khong thu mai.
#[tokio::test]
async fn scenario_context_too_long_gives_up_after_three_steps() {
    let server = spawn_server(vec![Script::ContextTooLong; 6]).await;
    let mut run = start_ctx(&server.url, 8);
    run.audio.send(vec![0u8; FRAME]).await.unwrap();
    loop {
        match next(&mut run).await {
            Event::Failed(SonioxError::Rejected { code: 400, .. }) => break,
            Event::Connected { .. } | Event::ContextReduced { .. } => {}
            other => panic!("{other:?}"),
        }
    }
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(
        server.seen.lock().unwrap().start_messages.len(),
        4,
        "1 lan dau + 3 lan lui"
    );
}

/// Khong co `context` thi 400 la loi cau hinh thuong: khong lui, khong thu lai.
#[tokio::test]
async fn scenario_400_without_context_is_not_retried() {
    let server = spawn_server(vec![Script::ContextTooLong, Script::Tokens]).await;
    let mut run = start(&server.url);
    run.audio.send(vec![0u8; FRAME]).await.unwrap();
    assert!(matches!(next(&mut run).await, Event::Connected { .. }));
    assert!(matches!(
        next(&mut run).await,
        Event::Failed(SonioxError::Rejected { code: 400, .. })
    ));
}

/// 400 ngay o buoc bat tay (khong co thong diep) khi co `context` cung duoc lui.
#[tokio::test]
async fn scenario_handshake_400_with_context_also_backs_off() {
    let server = spawn_server(vec![Script::Http(400), Script::Tokens]).await;
    let mut run = start_ctx(&server.url, 4);
    run.audio.send(vec![0u8; FRAME]).await.unwrap();
    assert_eq!(
        next(&mut run).await,
        Event::ContextReduced {
            percent_kept: 50,
            terms_kept: 2
        }
    );
    assert!(matches!(next(&mut run).await, Event::Connected { .. }));
}

/// Q-M2: nhu `start` nhung bat bo dem gui bu (`cap` byte) va cho nối lai `wait_ms` de kip dua khung vao luc mat luong.
fn start_catchup(url: &str, cap: usize, wait_ms: u64) -> Run {
    let (audio, arx) = mpsc::channel(64);
    let (etx, events) = mpsc::channel(64);
    let mut s = settings_diar(url, false);
    s.catchup_cap_bytes = cap;
    s.reconnect.initial = Duration::from_millis(wait_ms);
    s.reconnect.max = Duration::from_millis(wait_ms);
    let task = tokio::spawn(run_session(s, Auth::new(FAKE_KEY), arx, etx));
    Run {
        audio,
        events,
        task,
    }
}

/// Q-M2: mat luong, nguoi dung van noi 5 khung (500 ms); noi lai thi gui bu du 5 khung TRUOC khung song, moc thoi gian khong lech.
#[tokio::test]
async fn catchup_replays_audio_buffered_while_disconnected() {
    let server = spawn_server(vec![Script::Cut, Script::Tokens]).await;
    let mut run = start_catchup(&server.url, rlt_soniox::CATCHUP_CAP_BYTES, 300);
    run.audio.send(vec![0u8; FRAME]).await.unwrap();
    assert!(matches!(next(&mut run).await, Event::Connected { .. }));
    assert!(matches!(next(&mut run).await, Event::Segment { .. }));
    assert!(matches!(
        next(&mut run).await,
        Event::Reconnecting { .. }
    ));
    for _ in 0..5 {
        run.audio.send(vec![0u8; FRAME]).await.unwrap();
    }
    // 100 ms da di qua luong cu; khong khung nao bi bo nen luong moi bat dau o 100 ms.
    assert_eq!(
        next(&mut run).await,
        Event::Connected {
            stream_offset_ms: 100
        }
    );
    assert_eq!(
        next(&mut run).await,
        Event::CatchupStarted {
            replay_ms: 500,
            lost_ms: 0
        }
    );
    // Phan hoi cua Soniox gia cho khung dau tien o luong moi (la khung bu), gom thanh Segment.
    let Event::Segment { offset_ms, .. } = next(&mut run).await else {
        panic!("can Segment cho phan gui bu")
    };
    assert_eq!(offset_ms, Some(100));
    end_audio(&mut run);
    assert_eq!(next(&mut run).await, Event::Finished);
    let seen = server.seen.lock().unwrap();
    assert_eq!(
        seen.binary_frames,
        vec![FRAME; 6],
        "1 khung truoc khi cat + 5 khung gui bu"
    );
}

/// Q-M2: bo dem day thi bo phan CU NHAT va bao khoang trong phu de (`lost_ms`); moc thoi gian bu dung khoang mat.
#[tokio::test]
async fn catchup_overflow_drops_oldest_and_reports_gap() {
    let server = spawn_server(vec![Script::Cut, Script::Tokens]).await;
    let mut run = start_catchup(&server.url, 3 * FRAME, 300);
    run.audio.send(vec![0u8; FRAME]).await.unwrap();
    assert!(matches!(next(&mut run).await, Event::Connected { .. }));
    assert!(matches!(next(&mut run).await, Event::Segment { .. }));
    assert!(matches!(
        next(&mut run).await,
        Event::Reconnecting { .. }
    ));
    for _ in 0..5 {
        run.audio.send(vec![0u8; FRAME]).await.unwrap();
    }
    // 100 ms luong cu + 200 ms bi mat = 300 ms.
    assert_eq!(
        next(&mut run).await,
        Event::Connected {
            stream_offset_ms: 300
        }
    );
    assert_eq!(
        next(&mut run).await,
        Event::CatchupStarted {
            replay_ms: 300,
            lost_ms: 200
        }
    );
    end_audio(&mut run);
    loop {
        if next(&mut run).await == Event::Finished {
            break;
        }
    }
    assert_eq!(server.seen.lock().unwrap().binary_frames, vec![FRAME; 4]);
}

/// Q-M2 / A-QT11: khong bat bo dem (BYOK) thi hanh vi cu: khung trong luc mat luong bi bo, khong co `CatchupStarted`.
#[tokio::test]
async fn catchup_off_keeps_old_drop_behaviour() {
    let server = spawn_server(vec![Script::Cut, Script::Tokens]).await;
    let mut run = start_catchup(&server.url, 0, 300);
    run.audio.send(vec![0u8; FRAME]).await.unwrap();
    assert!(matches!(next(&mut run).await, Event::Connected { .. }));
    assert!(matches!(next(&mut run).await, Event::Segment { .. }));
    assert!(matches!(
        next(&mut run).await,
        Event::Reconnecting { .. }
    ));
    for _ in 0..5 {
        run.audio.send(vec![0u8; FRAME]).await.unwrap();
    }
    assert_eq!(
        next(&mut run).await,
        Event::Connected {
            stream_offset_ms: 600
        }
    );
    end_audio(&mut run);
    assert_eq!(next(&mut run).await, Event::Finished);
    assert_eq!(server.seen.lock().unwrap().binary_frames, vec![FRAME]);
}

/// Khoa tam het han giua phien: luong KHONG chet neu `Auth` doi duoc khoa; audio giu trong bo dem, noi lai bang khoa MOI.
#[tokio::test]
async fn refreshable_key_survives_temp_key_expiry_and_reconnects_with_new_key() {
    let server = spawn_server(vec![
        Script::Error(403, "temp_api_key_session_expired"),
        Script::Tokens,
    ])
    .await;
    let (audio, arx) = mpsc::channel(64);
    let (etx, events) = mpsc::channel(64);
    let mut s = settings_diar(&server.url, false);
    s.catchup_cap_bytes = rlt_soniox::CATCHUP_CAP_BYTES;
    s.reconnect.initial = Duration::from_millis(400);
    s.reconnect.max = Duration::from_millis(400);
    let (auth, handle) = Auth::refreshable("TEMP-KEY-OLD");
    let task = tokio::spawn(run_session(s, auth, arx, etx));
    let mut run = Run { audio, events, task };
    run.audio.send(vec![0u8; FRAME]).await.unwrap();
    // luong dau bi tu choi vi khoa het han: khong Failed, ma Reconnecting
    loop {
        match next_any(&mut run).await {
            Event::Reconnecting { error, .. } => {
                assert_eq!(error, rlt_soniox::SonioxError::TempKeySessionExpired);
                break;
            }
            Event::Failed(e) => panic!("khong duoc chet: {e}"),
            _ => {}
        }
    }
    handle.set("TEMP-KEY-NEW"); // runner da gia han xong
    run.audio.send(vec![0u8; FRAME]).await.unwrap();
    loop {
        if matches!(next_any(&mut run).await, Event::Connected { .. }) {
            break;
        }
    }
    end_audio(&mut run);
    loop {
        if matches!(next_any(&mut run).await, Event::Finished) {
            break;
        }
    }
    let seen = server.seen.lock().unwrap();
    assert_eq!(seen.auth.len(), 2);
    assert_eq!(seen.auth[0].as_deref(), Some("Bearer TEMP-KEY-OLD"));
    assert_eq!(seen.auth[1].as_deref(), Some("Bearer TEMP-KEY-NEW"), "noi lai bang khoa moi");
}

/// BYOK (`Auth::new`): khoa het han van la loi dut khoat, khong thu lai (hanh vi cu giu nguyen).
#[tokio::test]
async fn static_key_expiry_is_still_a_final_failure() {
    let server = spawn_server(vec![Script::Error(403, "temp_api_key_session_expired")]).await;
    let mut run = start(&server.url);
    run.audio.send(vec![0u8; FRAME]).await.unwrap();
    loop {
        match next_any(&mut run).await {
            Event::Failed(e) => {
                assert_eq!(e, rlt_soniox::SonioxError::TempKeySessionExpired);
                break;
            }
            Event::Reconnecting { .. } => panic!("BYOK khong duoc thu lai"),
            _ => {}
        }
    }
}
