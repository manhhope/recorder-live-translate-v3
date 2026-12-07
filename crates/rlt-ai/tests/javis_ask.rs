//! Hoi AI qua Javis (ADR-25) voi MAY CHU JAVIS GIA tren 127.0.0.1. KHONG dung Javis that, KHONG dung token that.

use rlt_ai::javis_ask::Timings;
use rlt_ai::*;
use rlt_secrets::{InMemorySecretStore, SecretError, SecretKind, SecretStore, SecretValue};
use rlt_store::{NewCaptionLine, NewSession, Store};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// Token gia: chi dung de kiem tra khong ro ri.
const TOKEN: &str = "jvs_CANARYTOKEN0123456789abcdefABCDEF";
const SID: &str = "11111111-1111-4111-8111-111111111111";
const BRAIN: &str = "/home/test/brain";
const HEX: &str = "0123456789abcdef0123456789abcdef";
const CANARY_SESSION: &str = "CANARY-PHIEN";

#[derive(Clone)]
enum Chat {
    /// Cac goi tho (`{S}` thay bang `cli:rlt-<khoa>`), moi goi cach nhau `gap`; `hold` = giu ket noi mo them 5 s.
    Sse {
        packets: Vec<String>,
        gap: Duration,
        hold: bool,
    },
    Status(u16),
    Redirect(String),
    Silence,
    /// Gui roi dong ngay, khong co goi `response`.
    Disconnect(Vec<String>),
}

#[derive(Clone)]
struct Cfg {
    chat: Chat,
    /// Brain ma `GET /sessions/{id}` bao.
    reported: Option<String>,
    /// Co ghep duoc phien trong danh sach khong.
    pair: bool,
    /// So phien nhieu (co chu CANARY-PHIEN) lam nhieu danh sach.
    noise_sessions: usize,
    health_status: u16,
    last_key: Option<String>,
}

#[derive(Clone, Debug)]
struct Req {
    method: String,
    path: String,
    auth: Option<String>,
    body: String,
}

struct Fake {
    url: String,
    cfg: Arc<Mutex<Cfg>>,
    log: Arc<Mutex<Vec<Req>>>,
}

impl Fake {
    fn count(&self, method: &str, prefix: &str) -> usize {
        self.log
            .lock()
            .unwrap()
            .iter()
            .filter(|r| r.method == method && r.path.starts_with(prefix))
            .count()
    }
    fn all(&self) -> Vec<Req> {
        self.log.lock().unwrap().clone()
    }
    fn set(&self, f: impl FnOnce(&mut Cfg)) {
        f(&mut self.cfg.lock().unwrap());
    }
}

fn ok_packets(text: &str) -> Vec<String> {
    vec![
        "data: {\"type\":\"status\",\"content\":\"thinking\"}\n\n".into(),
        format!("data: {{\"type\":\"response\",\"ok\":true,\"text\":\"{text}\",\"session\":\"{{S}}\",\"files\":[\"/secret/x\"],\"ctx_path\":\"/secret/y\"}}\n\n"),
    ]
}

fn sse(packets: Vec<String>) -> Chat {
    Chat::Sse {
        packets,
        gap: Duration::from_millis(5),
        hold: false,
    }
}

fn default_cfg() -> Cfg {
    Cfg {
        chat: sse(ok_packets("Ana sends the report on Friday.")),
        reported: Some(BRAIN.into()),
        pair: true,
        noise_sessions: 0,
        health_status: 200,
        last_key: None,
    }
}

async fn read_request(sock: &mut tokio::net::TcpStream) -> String {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    loop {
        let n = sock.read(&mut tmp).await.unwrap_or(0);
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        let text = String::from_utf8_lossy(&buf).to_string();
        if let Some(h) = text.find("\r\n\r\n") {
            let len = text[..h]
                .lines()
                .find_map(|l| {
                    l.to_ascii_lowercase()
                        .strip_prefix("content-length:")
                        .map(|v| v.trim().parse::<usize>().unwrap_or(0))
                })
                .unwrap_or(0);
            if buf.len() >= h + 4 + len {
                break;
            }
        }
    }
    String::from_utf8_lossy(&buf).to_string()
}

fn parse_req(raw: &str) -> Req {
    let (head, body) = raw.split_once("\r\n\r\n").unwrap_or((raw, ""));
    let mut lines = head.lines();
    let first = lines.next().unwrap_or("");
    let mut p = first.split_whitespace();
    let method = p.next().unwrap_or("").to_string();
    let path = p.next().unwrap_or("").to_string();
    let auth = lines.find_map(|l| {
        let low = l.to_ascii_lowercase();
        low.strip_prefix("authorization:")
            .map(|_| l.split_once(':').unwrap().1.trim().to_string())
    });
    Req {
        method,
        path,
        auth,
        body: body.to_string(),
    }
}

/// Lay khoang `rlt-xxxxxxxx` sau `session=` trong form.
fn key_of(body: &str) -> Option<String> {
    let i = body.find("session=rlt-")? + "session=rlt-".len();
    body.get(i..i + 8).map(str::to_string)
}

fn json_resp(code: u16, body: &str) -> String {
    format!("HTTP/1.1 {code} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len())
}

async fn handle(mut sock: tokio::net::TcpStream, cfg: Arc<Mutex<Cfg>>, log: Arc<Mutex<Vec<Req>>>) {
    let raw = read_request(&mut sock).await;
    let req = parse_req(&raw);
    log.lock().unwrap().push(req.clone());
    let path = req.path.split('?').next().unwrap_or("").to_string();
    let c = cfg.lock().unwrap().clone();
    match (req.method.as_str(), path.as_str()) {
        ("POST", "/chat/stream") => {
            let key = key_of(&req.body);
            cfg.lock().unwrap().last_key = key.clone();
            let session = format!("cli:rlt-{}", key.unwrap_or_default());
            match c.chat {
                Chat::Status(code) => {
                    let _ = sock
                        .write_all(json_resp(code, "{\"error\":\"x\"}").as_bytes())
                        .await;
                }
                Chat::Redirect(to) => {
                    let r = format!("HTTP/1.1 302 Found\r\nlocation: {to}\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
                    let _ = sock.write_all(r.as_bytes()).await;
                }
                Chat::Silence => {
                    let _ = sock.write_all(b"HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n").await;
                    tokio::time::sleep(Duration::from_secs(20)).await;
                }
                Chat::Disconnect(ps) => {
                    let _ = sock.write_all(b"HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n").await;
                    for p in ps {
                        let _ = sock.write_all(p.replace("{S}", &session).as_bytes()).await;
                    }
                }
                Chat::Sse { packets, gap, hold } => {
                    let _ = sock.write_all(b"HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n").await;
                    for p in packets {
                        tokio::time::sleep(gap).await;
                        if sock
                            .write_all(p.replace("{S}", &session).as_bytes())
                            .await
                            .is_err()
                        {
                            return;
                        }
                    }
                    if hold {
                        tokio::time::sleep(Duration::from_secs(5)).await;
                    }
                }
            }
        }
        ("GET", "/sessions") => {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs();
            let mut items: Vec<String> = (0..c.noise_sessions)
                .map(|i| format!("{{\"id\":\"{:032x}\",\"channel\":\"cli\",\"title\":\"{CANARY_SESSION} {i}\",\"created_at\":{now}}}", i + 1))
                .collect();
            if c.pair {
                if let Some(k) = &c.last_key {
                    items.push(format!("{{\"id\":\"{HEX}\",\"channel\":\"cli\",\"title\":\"[rlt-{k}] Question\",\"created_at\":{now}}}"));
                }
            }
            let _ = sock
                .write_all(json_resp(200, &format!("[{}]", items.join(","))).as_bytes())
                .await;
        }
        ("GET", "/sessions/search") => {
            let _ = sock.write_all(json_resp(200, "[]").as_bytes()).await;
        }
        ("GET", p) if p.starts_with("/sessions/") => {
            let body = match &c.reported {
                Some(b) => format!("{{\"brain\":\"{b}\",\"brain_name\":\"x\"}}"),
                None => "{}".to_string(),
            };
            let _ = sock.write_all(json_resp(200, &body).as_bytes()).await;
        }
        ("GET", "/health") => {
            let _ = sock
                .write_all(json_resp(c.health_status, "{\"ok\":true}").as_bytes())
                .await;
        }
        ("GET", "/version") => {
            let _ = sock
                .write_all(json_resp(200, "{\"version\":\"9.9.9\"}").as_bytes())
                .await;
        }
        _ => {
            let _ = sock.write_all(json_resp(404, "{}").as_bytes()).await;
        }
    }
}

async fn fake() -> Fake {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let cfg = Arc::new(Mutex::new(default_cfg()));
    let log = Arc::new(Mutex::new(Vec::new()));
    let (c2, l2) = (cfg.clone(), log.clone());
    tokio::spawn(async move {
        loop {
            let Ok((sock, _)) = listener.accept().await else {
                return;
            };
            tokio::spawn(handle(sock, c2.clone(), l2.clone()));
        }
    });
    Fake { url, cfg, log }
}

// ---------- Dung dich vu ----------

/// Dem so lan `get` khoa de chung minh mo Cai dat khong cham Keychain.
struct Counting {
    inner: InMemorySecretStore,
    gets: AtomicUsize,
}

impl SecretStore for Counting {
    fn set(&self, k: SecretKind, v: &SecretValue) -> std::result::Result<(), SecretError> {
        self.inner.set(k, v)
    }
    fn get(&self, k: SecretKind) -> std::result::Result<Option<SecretValue>, SecretError> {
        self.gets.fetch_add(1, Ordering::SeqCst);
        self.inner.get(k)
    }
    fn delete(&self, k: SecretKind) -> std::result::Result<(), SecretError> {
        self.inner.delete(k)
    }
    fn exists(&self, k: SecretKind) -> std::result::Result<bool, SecretError> {
        self.inner.exists(k)
    }
}

fn fast() -> Timings {
    Timings {
        still_working: Duration::from_millis(150),
        deadline: Duration::from_millis(700),
        poll: Duration::from_millis(20),
        get_timeout: Duration::from_secs(2),
        connect_timeout: Duration::from_secs(2),
    }
}

fn service() -> (Arc<AiService>, Arc<Counting>) {
    let st = Store::open_in_memory().unwrap();
    st.create_session(&NewSession::new(
        SID,
        "Hop",
        "2026-11-14T10:00:00.000Z",
        "pt-PT",
    ))
    .unwrap();
    for (i, t) in ["Budget approved.", "Ana will send the report on Friday."]
        .iter()
        .enumerate()
    {
        let i = i as i64 + 1;
        st.insert_caption_line(&NewCaptionLine::speech(
            SID,
            i,
            "system",
            i * 1000,
            "en",
            t,
            Some("traducao"),
            "pt-PT",
        ))
        .unwrap();
    }
    let secrets = Arc::new(Counting {
        inner: InMemorySecretStore::new(),
        gets: AtomicUsize::new(0),
    });
    let svc = AiService::with_endpoints(st, secrets.clone(), Endpoints::default());
    svc.set_javis_timings(fast());
    (Arc::new(svc), secrets)
}

/// Cau hinh day du: dia chi, token, brain mac dinh, dong y chu.
fn ready(svc: &AiService, url: &str) -> i64 {
    svc.javis_set_token(TOKEN, true).unwrap();
    let id = svc.javis_brain_save(None, "Main", BRAIN).unwrap();
    svc.javis_save_config(url, None, None, Some(id), false)
        .unwrap();
    svc.javis_accept_consent("text", "1").unwrap();
    id
}

fn params(text: &str, conv: Option<i64>) -> AskParams {
    AskParams {
        session_id: SID.into(),
        conversation_id: conv,
        text: Some(text.into()),
        chip_id: None,
        provider: Some(ProviderKind::Javis),
        ui_lang: Some("en".into()),
        attach_document_ids: vec![],
        attach_image_ids: vec![],
        attach_session_ids: vec![],
    }
}

async fn ask_with(
    svc: &AiService,
    p: AskParams,
    cancel: &CancelFlag,
) -> (Result<AskOutcome>, Vec<StreamUpdate>) {
    let mut ups = Vec::new();
    let r = {
        let mut sink = |u: StreamUpdate| ups.push(u);
        svc.ask(p, cancel, &mut sink).await
    };
    (r, ups)
}

async fn ask(
    svc: &AiService,
    text: &str,
    conv: Option<i64>,
) -> (Result<AskOutcome>, Vec<StreamUpdate>) {
    ask_with(svc, params(text, conv), &CancelFlag::new()).await
}

fn failed(r: &Result<AskOutcome>) -> String {
    let o = r.as_ref().unwrap_or_else(|e| panic!("Err: {e:?}"));
    assert_eq!(o.status, "failed", "{o:?}");
    o.error_code.clone().unwrap()
}

// ---------- Duong thanh cong ----------

#[tokio::test]
async fn happy_path_saves_once_pairs_session_and_checks_brain() {
    let f = fake().await;
    let (svc, _) = service();
    ready(&svc, &f.url);
    let (r, ups) = ask(&svc, "Who sends the report?", None).await;
    let o = r.unwrap();
    assert_eq!(o.status, "completed", "{o:?}");
    assert_eq!(o.text, "Ana sends the report on Friday.");
    // Su kien: mot dong trang thai, mot ban chu (khong chu gia), ket qua kiem brain.
    assert_eq!(ups.iter().filter(|u| u.kind == StreamKind::Text).count(), 1);
    assert!(ups
        .iter()
        .any(|u| u.kind == StreamKind::Status && u.text == "thinking"));
    assert!(ups
        .iter()
        .any(|u| u.kind == StreamKind::BrainCheck && u.text == "match"));
    // Lich su luu MOT lan.
    let msgs = svc.list_messages(o.conversation_id).unwrap();
    assert_eq!(msgs.len(), 2);
    assert_eq!(msgs[1].content, "Ana sends the report on Friday.");
    // Yeu cau: token chi o Authorization, dung 4 ho duong, form co brain va session, tin dau co dau danh dau.
    let reqs = f.all();
    let chat = reqs.iter().find(|r| r.path == "/chat/stream").unwrap();
    assert_eq!(chat.auth.as_deref(), Some(&*format!("Bearer {TOKEN}")));
    assert!(!chat.body.contains(TOKEN));
    assert!(
        chat.body.contains("brain=%2Fhome%2Ftest%2Fbrain"),
        "{}",
        chat.body
    );
    assert!(chat.body.contains("session=rlt-"));
    assert!(
        chat.body.contains("message=%5Brlt-"),
        "tin dau phai co dau danh dau: {}",
        chat.body
    );
    assert!(
        chat.body.contains("meeting-data"),
        "du lieu phai nam trong khung"
    );
    for r in &reqs {
        let p = r.path.split('?').next().unwrap();
        assert!(
            [
                "/chat/stream",
                "/health",
                "/version",
                "/sessions",
                "/sessions/search"
            ]
            .contains(&p)
                || p.starts_with("/sessions/"),
            "{p}"
        );
    }
    assert_eq!(f.count("GET", &format!("/sessions/{HEX}")), 1);
}

#[tokio::test]
async fn second_turn_has_no_marker_and_checks_brain_by_session_id() {
    let f = fake().await;
    let (svc, _) = service();
    ready(&svc, &f.url);
    let a = ask(&svc, "First?", None).await.0.unwrap();
    let b = ask(&svc, "Second?", Some(a.conversation_id))
        .await
        .0
        .unwrap();
    assert_eq!(b.status, "completed", "{b:?}");
    let reqs = f.all();
    let chats: Vec<_> = reqs.iter().filter(|r| r.path == "/chat/stream").collect();
    assert_eq!(chats.len(), 2);
    assert!(chats[0].body.contains("message=%5Brlt-"));
    assert!(
        !chats[1].body.contains("message=%5Brlt-"),
        "tin sau khong co dau danh dau"
    );
    // Phien da ghep: luot 2 khong liet ke phien nua.
    assert_eq!(f.count("GET", "/sessions/search"), 0);
    assert_eq!(f.count("GET", &format!("/sessions/{HEX}")), 2);
}

#[tokio::test]
async fn client_closes_after_response_packet_without_waiting_for_server() {
    let f = fake().await;
    f.set(|c| {
        c.chat = Chat::Sse {
            packets: ok_packets("Done"),
            gap: Duration::from_millis(5),
            hold: true,
        }
    });
    let (svc, _) = service();
    ready(&svc, &f.url);
    let t = Instant::now();
    let o = ask(&svc, "Hi", None).await.0.unwrap();
    assert_eq!(o.status, "completed");
    assert!(
        t.elapsed() < Duration::from_secs(3),
        "phai tu dong dong sau goi response, mat {:?}",
        t.elapsed()
    );
}

// ---------- Luong loi ----------

#[tokio::test]
async fn unknown_packet_type_is_ignored_and_one_bad_packet_is_tolerated() {
    let f = fake().await;
    let mut p = vec![
        "data: {\"type\":\"telemetry\",\"x\":1}\n\n".to_string(),
        "data: {not json\n\n".to_string(),
    ];
    p.extend(ok_packets("Fine"));
    f.set(|c| c.chat = sse(p));
    let (svc, _) = service();
    ready(&svc, &f.url);
    let o = ask(&svc, "Hi", None).await.0.unwrap();
    assert_eq!(o.status, "completed", "{o:?}");
    assert_eq!(o.text, "Fine");
}

#[tokio::test]
async fn three_bad_packets_in_a_row_fail_the_turn() {
    let f = fake().await;
    f.set(|c| {
        c.chat = sse(vec![
            "data: {x\n\n".into(),
            "data: {y\n\n".into(),
            "data: {z\n\n".into(),
        ])
    });
    let (svc, _) = service();
    ready(&svc, &f.url);
    let r = ask(&svc, "Hi", None).await.0;
    assert_eq!(failed(&r), "provider_bad_response");
}

#[tokio::test]
async fn disconnect_without_response_is_connection_lost() {
    let f = fake().await;
    f.set(|c| {
        c.chat = Chat::Disconnect(vec![
            "data: {\"type\":\"status\",\"content\":\"a\"}\n\n".into()
        ])
    });
    let (svc, _) = service();
    ready(&svc, &f.url);
    let r = ask(&svc, "Hi", None).await.0;
    assert_eq!(failed(&r), "javis_connection_lost");
}

#[tokio::test]
async fn silence_reports_still_working_then_times_out() {
    let f = fake().await;
    f.set(|c| c.chat = Chat::Silence);
    let (svc, _) = service();
    ready(&svc, &f.url);
    let (r, ups) = ask(&svc, "Hi", None).await;
    assert_eq!(failed(&r), "javis_timeout");
    assert_eq!(
        ups.iter()
            .filter(|u| u.kind == StreamKind::StillWorking)
            .count(),
        1
    );
}

#[tokio::test]
async fn server_error_response_ok_false_is_a_server_error() {
    let f = fake().await;
    f.set(|c| {
        c.chat = sse(vec![
            "data: {\"type\":\"response\",\"ok\":false,\"error\":\"boom\",\"session\":\"{S}\"}\n\n"
                .into(),
        ])
    });
    let (svc, _) = service();
    ready(&svc, &f.url);
    assert_eq!(failed(&ask(&svc, "Hi", None).await.0), "javis_server_error");
}

#[tokio::test]
async fn http_status_mapping_and_no_retry() {
    for (status, code) in [
        (400, "javis_agent_not_found"),
        (401, "provider_unauthorized"),
        (403, "javis_forbidden"),
        (429, "provider_rate_limited"),
        (500, "provider_unreachable"),
        (503, "provider_unreachable"),
    ] {
        let f = fake().await;
        f.set(|c| c.chat = Chat::Status(status));
        let (svc, _) = service();
        ready(&svc, &f.url);
        assert_eq!(failed(&ask(&svc, "Hi", None).await.0), code, "{status}");
        // Khong tu thu lai, khong bo agent roi gui lai (F-3).
        assert_eq!(f.count("POST", "/chat/stream"), 1, "{status}");
    }
}

#[tokio::test]
async fn redirect_is_not_followed_and_second_server_gets_zero_requests() {
    let target = fake().await;
    let f = fake().await;
    f.set(|c| c.chat = Chat::Redirect(format!("{}/chat/stream", target.url)));
    let (svc, _) = service();
    ready(&svc, &f.url);
    assert_eq!(
        failed(&ask(&svc, "Hi", None).await.0),
        "provider_unreachable"
    );
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(
        target.all().len(),
        0,
        "khong duoc theo chuyen huong (token khong duoc di sang may khac)"
    );
}

#[tokio::test]
async fn response_from_another_session_key_is_filtered_out() {
    let f = fake().await;
    let mut p = vec!["data: {\"type\":\"response\",\"ok\":true,\"text\":\"WRONG SESSION\",\"session\":\"cli:rlt-zzzzzzzz\"}\n\n".to_string()];
    p.extend(ok_packets("Right one"));
    f.set(|c| c.chat = sse(p));
    let (svc, _) = service();
    ready(&svc, &f.url);
    let o = ask(&svc, "Hi", None).await.0.unwrap();
    assert_eq!(o.text, "Right one");
}

#[tokio::test]
async fn cancel_stops_within_a_second_and_saves_no_answer() {
    let f = fake().await;
    f.set(|c| c.chat = Chat::Silence);
    let (svc, _) = service();
    svc.set_javis_timings(Timings {
        deadline: Duration::from_secs(30),
        ..fast()
    });
    ready(&svc, &f.url);
    let cancel = CancelFlag::new();
    let c2 = cancel.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(100)).await;
        c2.cancel();
    });
    let t = Instant::now();
    let (r, _) = ask_with(&svc, params("Hi", None), &cancel).await;
    assert!(t.elapsed() < Duration::from_secs(1), "{:?}", t.elapsed());
    assert_eq!(failed(&r), "provider_cancelled");
}

// ---------- Brain ----------

#[tokio::test]
async fn wrong_brain_fails_the_turn_without_saving_text_and_blocks_the_next() {
    let f = fake().await;
    // May chu im lang dung brain mac dinh khac (fallback): GET /sessions/{id} bao brain khac.
    f.set(|c| c.reported = Some("/home/test/OTHER".into()));
    let (svc, _) = service();
    let id = ready(&svc, &f.url);
    let (r, ups) = ask(&svc, "Hi", None).await;
    assert_eq!(failed(&r), "javis_wrong_brain");
    assert!(
        ups.iter().all(|u| u.kind != StreamKind::Text),
        "khong hien cau tra loi tu brain khac"
    );
    assert!(ups
        .iter()
        .any(|u| u.kind == StreamKind::BrainCheck && u.text == "mismatch"));
    let conv = r.unwrap().conversation_id;
    let msgs = svc.list_messages(conv).unwrap();
    assert_eq!(msgs[1].content, "", "khong luu chu hop le");
    // Luot sau bi chan, khong gui gi.
    let posts = f.count("POST", "/chat/stream");
    let e = ask(&svc, "Again", Some(conv)).await.0.unwrap_err();
    assert_eq!(e.code(), "javis_wrong_brain");
    assert_eq!(f.count("POST", "/chat/stream"), posts);
    // Nguoi dung chap nhan duong may chu bao: gui lai duoc, khong gui gi khi chap nhan.
    let before = f.all().len();
    svc.javis_use_brain_anyway(id, "/home/test/OTHER").unwrap();
    assert_eq!(f.all().len(), before);
    let o = ask(&svc, "Again", Some(conv)).await.0.unwrap();
    assert_eq!(o.status, "completed", "{o:?}");
}

#[tokio::test]
async fn unreadable_brain_is_unconfirmed_but_completes() {
    let f = fake().await;
    f.set(|c| c.reported = None);
    let (svc, _) = service();
    ready(&svc, &f.url);
    let (r, ups) = ask(&svc, "Hi", None).await;
    assert_eq!(r.unwrap().status, "completed");
    assert!(ups
        .iter()
        .any(|u| u.kind == StreamKind::BrainCheck && u.text == "unconfirmed"));
}

#[tokio::test]
async fn verify_brain_sends_only_the_fixed_message() {
    let f = fake().await;
    f.set(|c| c.chat = sse(ok_packets("OK")));
    let (svc, _) = service();
    let id = ready(&svc, &f.url);
    let e = svc.javis_verify_brain(id, false).await.unwrap_err();
    assert_eq!(e.code(), "consent_required");
    assert_eq!(f.count("POST", "/chat/stream"), 0);
    let v = svc.javis_verify_brain(id, true).await.unwrap();
    assert_eq!(v.state, "verified");
    let chat = f
        .all()
        .into_iter()
        .find(|r| r.path == "/chat/stream")
        .unwrap();
    assert!(
        chat.body.contains("Reply+with+the+single+word+OK") || chat.body.contains("Reply%20with"),
        "{}",
        chat.body
    );
    assert!(
        !chat.body.contains("Budget") && !chat.body.contains("meeting-data"),
        "khong kem du lieu cuoc hop"
    );
    assert_eq!(
        svc.javis_get_config().unwrap().brains[0].verify_state,
        "verified"
    );
}

// ---------- Chan truoc khi gui ----------

#[tokio::test]
async fn images_and_other_sessions_are_rejected_without_network() {
    let f = fake().await;
    let (svc, _) = service();
    ready(&svc, &f.url);
    let mut p = params("Hi", None);
    p.attach_image_ids = vec![1];
    assert_eq!(
        ask_with(&svc, p, &CancelFlag::new())
            .await
            .0
            .unwrap_err()
            .code(),
        "javis_no_images"
    );
    let mut p = params("Hi", None);
    p.attach_session_ids = vec!["x".into()];
    assert_eq!(
        ask_with(&svc, p, &CancelFlag::new())
            .await
            .0
            .unwrap_err()
            .code(),
        "javis_no_other_sessions"
    );
    assert_eq!(f.all().len(), 0);
    assert_eq!(svc.list_conversations(SID).unwrap().len(), 0);
}

#[tokio::test]
async fn without_consent_nothing_is_sent_and_no_chat_is_left() {
    let f = fake().await;
    let (svc, _) = service();
    ready(&svc, &f.url);
    svc.javis_revoke_consent("text").unwrap();
    let e = ask(&svc, "Hi", None).await.0.unwrap_err();
    assert_eq!(e.code(), "consent_required");
    assert_eq!(f.all().len(), 0);
    assert_eq!(svc.list_conversations(SID).unwrap().len(), 0);
}

#[tokio::test]
async fn changing_default_brain_or_url_invalidates_consent() {
    let f = fake().await;
    let (svc, _) = service();
    ready(&svc, &f.url);
    assert!(svc.javis_get_config().unwrap().consent_current);
    let other = svc
        .javis_brain_save(None, "Other", "/home/test/other")
        .unwrap();
    svc.javis_brain_set_default(other).unwrap();
    assert!(
        !svc.javis_get_config().unwrap().consent_current,
        "doi brain mac dinh phai hoi lai (AC-108.3)"
    );
    svc.javis_accept_consent("text", "1").unwrap();
    assert!(svc.javis_get_config().unwrap().consent_current);
    let f2 = fake().await;
    svc.javis_save_config(&f2.url, None, None, Some(other), false)
        .unwrap();
    assert!(
        !svc.javis_get_config().unwrap().consent_current,
        "doi dia chi phai hoi lai"
    );
}

#[tokio::test]
async fn only_one_turn_per_chat_at_a_time() {
    let f = fake().await;
    f.set(|c| c.chat = Chat::Silence);
    let (svc, _) = service();
    ready(&svc, &f.url);
    svc.set_javis_timings(Timings {
        deadline: Duration::from_millis(400),
        ..fast()
    });
    // Mot cuoc chat that bai de co chat cu, roi hai luot cung luc tren chat do.
    f.set(|c| c.chat = sse(ok_packets("A")));
    let conv = ask(&svc, "One", None).await.0.unwrap().conversation_id;
    f.set(|c| c.chat = Chat::Silence);
    let first = ask(&svc, "Two", Some(conv));
    let second = async {
        tokio::time::sleep(Duration::from_millis(80)).await;
        ask(&svc, "Three", Some(conv)).await.0
    };
    let (_, second) = tokio::join!(first, second);
    assert_eq!(second.unwrap_err().code(), "javis_busy");
}

/// Review 🟡-4 (AC-110.1): `sync_overlap` bao dong bo Javis dang BAT va cung may chu voi Hoi AI.
#[tokio::test]
async fn status_flags_overlap_only_when_sync_is_on_and_same_server() {
    let mk = |sync_on: i64, sync_url: Option<&str>| {
        let st = Store::open_in_memory().unwrap();
        st.conn()
            .execute(
                "UPDATE settings SET javis_enabled = ?1, javis_base_url = ?2, javis_hook_id = ?3 WHERE settings_id = 1",
                rusqlite::params![sync_on, sync_url, sync_url.map(|_| "hook")],
            )
            .unwrap();
        let secrets = Arc::new(Counting {
            inner: InMemorySecretStore::new(),
            gets: AtomicUsize::new(0),
        });
        let svc = AiService::with_endpoints(st, secrets, Endpoints::default());
        svc.set_javis_timings(fast());
        ready(&svc, "https://javis.example.com");
        svc
    };
    assert!(
        mk(1, Some("https://JAVIS.example.com/"))
            .javis_status()
            .unwrap()
            .sync_overlap
    );
    assert!(
        !mk(0, Some("https://javis.example.com"))
            .javis_status()
            .unwrap()
            .sync_overlap,
        "dong bo tat"
    );
    assert!(
        !mk(1, Some("https://other.example.com"))
            .javis_status()
            .unwrap()
            .sync_overlap,
        "khac may chu"
    );
    assert!(
        !mk(0, None).javis_status().unwrap().sync_overlap,
        "chua cau hinh dong bo"
    );
}

/// Review 🟡-1: loi ghi DB SAU khi da chiem cho (`javis_start`) khong duoc de cuoc chat ket o `javis_busy`.
#[tokio::test]
async fn db_error_after_taking_the_slot_does_not_leave_the_chat_busy() {
    let f = fake().await;
    let st = Store::open_in_memory().unwrap();
    st.create_session(&NewSession::new(
        SID,
        "Hop",
        "2026-11-14T10:00:00.000Z",
        "pt-PT",
    ))
    .unwrap();
    // Lam hong dung buoc `upsert_turn` (nam sau `javis_start`, truoc luc chay luot) bang bay chan INSERT;
    // doc bang van chay, nen luot sau toi duoc `javis_start` va lo ra cho bi ro ri.
    st.conn()
        .execute_batch("CREATE TRIGGER boom BEFORE INSERT ON ai_javis_turns BEGIN SELECT RAISE(ABORT, 'boom'); END;")
        .unwrap();
    let secrets = Arc::new(Counting {
        inner: InMemorySecretStore::new(),
        gets: AtomicUsize::new(0),
    });
    let svc = AiService::with_endpoints(st, secrets, Endpoints::default());
    svc.set_javis_timings(fast());
    ready(&svc, &f.url);
    let first = ask(&svc, "One", None).await.0;
    assert!(
        first.is_err(),
        "loi DB phai tra ra ngoai, khong gui di: {first:?}"
    );
    let conv = svc.list_conversations(SID).unwrap()[0].conversation_id;
    let second = ask(&svc, "Two", Some(conv)).await.0;
    let code = second.unwrap_err().code();
    assert_ne!(code, "javis_busy", "cho dang chay bi ro ri sau loi DB");
    assert_eq!(f.all().len(), 0, "khong co yeu cau nao duoc gui");
}

#[tokio::test]
async fn at_most_six_turns_a_minute() {
    let f = fake().await;
    let (svc, _) = service();
    ready(&svc, &f.url);
    for i in 0..6 {
        let r = ask(&svc, &format!("Q{i}"), None).await.0;
        assert_eq!(r.unwrap().status, "completed");
        // Moi lan mot cuoc chat moi (gioi han 20 chat/phien).
    }
    let e = ask(&svc, "Q7", None).await.0.unwrap_err();
    assert_eq!(e.code(), "provider_rate_limited");
    assert_eq!(f.count("POST", "/chat/stream"), 6);
}

#[tokio::test]
async fn unsafe_or_credentialed_urls_are_rejected_on_save() {
    let (svc, _) = service();
    for u in [
        "http://example.com",
        "https://user:pw@example.com",
        "ftp://x",
        "not a url",
    ] {
        assert!(
            svc.javis_save_config(u, None, None, None, true).is_err(),
            "{u}"
        );
    }
    // LAN can xac nhan ro rang.
    let e = svc
        .javis_save_config("http://192.168.1.20:8080", None, None, None, false)
        .unwrap_err();
    assert_eq!(e.code(), "javis_lan_confirm_required");
    svc.javis_save_config("http://192.168.1.20:8080", None, None, None, true)
        .unwrap();
    assert!(svc.javis_get_config().unwrap().lan_confirmed);
    svc.javis_save_config(
        "https://javis.example.com/",
        Some(" agent1 "),
        Some(""),
        None,
        false,
    )
    .unwrap();
    let c = svc.javis_get_config().unwrap();
    assert_eq!(c.base_url.as_deref(), Some("https://javis.example.com"));
    assert_eq!(c.agent.as_deref(), Some("agent1"));
    assert_eq!(c.project, None);
    assert!(!c.lan_confirmed);
}

// ---------- Token va phien: khong ro ri ----------

#[tokio::test]
async fn token_rules_format_sync_clash_and_keychain_first() {
    let (svc, secrets) = service();
    assert_eq!(
        svc.javis_set_token(TOKEN, false).unwrap_err().code(),
        "javis_ack_required"
    );
    assert_eq!(
        svc.javis_set_token("short", true).unwrap_err().code(),
        "javis_token_format"
    );
    secrets
        .inner
        .set(SecretKind::JavisToken, &SecretValue::new(TOKEN))
        .unwrap();
    assert_eq!(
        svc.javis_set_token(TOKEN, true).unwrap_err().code(),
        "javis_token_same_as_sync"
    );
    secrets.inner.delete(SecretKind::JavisToken).unwrap();
    svc.javis_set_token(TOKEN, true).unwrap();
    assert!(svc.javis_get_config().unwrap().token_saved);
    assert!(secrets.inner.exists(SecretKind::JavisAskToken).unwrap());
    svc.javis_clear_token().unwrap();
    assert!(!svc.javis_get_config().unwrap().token_saved);
    assert!(!secrets.inner.exists(SecretKind::JavisAskToken).unwrap());
}

#[tokio::test]
async fn opening_settings_never_reads_the_keychain() {
    let f = fake().await;
    let (svc, secrets) = service();
    ready(&svc, &f.url);
    let before = secrets.gets.load(Ordering::SeqCst);
    let _ = svc.javis_get_config().unwrap();
    let _ = svc.javis_status().unwrap();
    assert_eq!(
        secrets.gets.load(Ordering::SeqCst),
        before,
        "mo Cai dat = 0 lan get Keychain"
    );
}

#[tokio::test]
async fn token_canary_never_appears_in_history_errors_events_or_settings() {
    let f = fake().await;
    // May chu doi lai token trong dong trang thai, trong cau tra loi va trong loi.
    let echo = format!("token is {TOKEN} ok");
    f.set(|c| {
        c.chat = sse(vec![
            format!("data: {{\"type\":\"status\",\"content\":\"{echo}\"}}\n\n"),
            format!("data: {{\"type\":\"response\",\"ok\":true,\"text\":\"{echo}\",\"session\":\"{{S}}\"}}\n\n"),
        ])
    });
    let (svc, _) = service();
    ready(&svc, &f.url);
    let (r, ups) = ask(&svc, "Hi", None).await;
    let o = r.unwrap();
    let mut seen = vec![format!("{o:?}")];
    seen.extend(ups.iter().map(|u| format!("{u:?}")));
    seen.extend(
        svc.list_messages(o.conversation_id)
            .unwrap()
            .iter()
            .map(|m| format!("{m:?}")),
    );
    seen.push(format!("{:?}", svc.javis_get_config().unwrap()));
    seen.push(format!("{:?}", svc.javis_status().unwrap()));
    // Cac duong loi.
    for status in [401u16, 403, 429, 500] {
        f.set(|c| c.chat = Chat::Status(status));
        let r = ask(&svc, "Hi", None).await.0;
        seen.push(format!("{r:?}"));
    }
    f.set(|c| c.chat = Chat::Silence);
    seen.push(format!("{:?}", ask(&svc, "Hi", None).await.0));
    for s in &seen {
        assert!(!s.contains(TOKEN), "token ro ri: {s}");
        assert!(!s.contains("CANARYTOKEN"), "token ro ri: {s}");
    }
}

#[tokio::test]
async fn session_canary_only_the_paired_id_is_kept_among_fifty() {
    let f = fake().await;
    f.set(|c| c.noise_sessions = 50);
    let (svc, _) = service();
    ready(&svc, &f.url);
    let (r, ups) = ask(&svc, "Hi", None).await;
    let o = r.unwrap();
    assert_eq!(o.status, "completed");
    let mut seen = vec![format!("{o:?}")];
    seen.extend(ups.iter().map(|u| format!("{u:?}")));
    seen.extend(
        svc.list_messages(o.conversation_id)
            .unwrap()
            .iter()
            .map(|m| format!("{m:?}")),
    );
    seen.push(format!("{:?}", svc.javis_get_config().unwrap()));
    for s in &seen {
        assert!(!s.contains(CANARY_SESSION), "phien khac ro ri: {s}");
        assert!(
            !s.contains("/secret/"),
            "files/ctx_path phai bi bo qua: {s}"
        );
    }
    // Chi phien da ghep duoc doc chi tiet.
    let details: Vec<_> = f
        .all()
        .into_iter()
        .filter(|r| {
            r.method == "GET" && r.path.starts_with("/sessions/") && r.path != "/sessions/search"
        })
        .collect();
    assert_eq!(details.len(), 1);
    assert!(details[0].path.ends_with(HEX));
}

#[tokio::test]
async fn session_pairing_with_no_match_is_unconfirmed_not_a_failure() {
    let f = fake().await;
    f.set(|c| c.pair = false);
    let (svc, _) = service();
    ready(&svc, &f.url);
    let (r, ups) = ask(&svc, "Hi", None).await;
    assert_eq!(r.unwrap().status, "completed");
    assert!(ups
        .iter()
        .any(|u| u.kind == StreamKind::BrainCheck && u.text == "unconfirmed"));
    assert_eq!(
        f.count("GET", "/sessions/search"),
        1,
        "du phong tim theo dau danh dau"
    );
}

// ---------- Kiem tra ket noi ----------

#[tokio::test]
async fn test_connection_reads_health_and_version_and_locks_after_429() {
    let f = fake().await;
    let (svc, _) = service();
    ready(&svc, &f.url);
    let t = svc.javis_test_connection().await.unwrap();
    assert!(t.ok);
    assert_eq!(t.server_version.as_deref(), Some("9.9.9"));
    assert_eq!(
        svc.javis_get_config()
            .unwrap()
            .last_server_version
            .as_deref(),
        Some("9.9.9")
    );
    assert_eq!(
        f.count("POST", "/chat/stream"),
        0,
        "kiem tra ket noi khong goi /chat/stream"
    );
    f.set(|c| c.health_status = 429);
    assert_eq!(
        svc.javis_test_connection().await.unwrap_err().code(),
        "provider_rate_limited"
    );
    let n = f.all().len();
    assert_eq!(
        svc.javis_test_connection().await.unwrap_err().code(),
        "provider_rate_limited"
    );
    assert_eq!(f.all().len(), n, "dang khoa 60 s: khong goi them");
}

#[tokio::test]
async fn brain_list_rules() {
    let (svc, _) = service();
    let a = svc.javis_brain_save(None, "A", "/home/a").unwrap();
    assert_eq!(
        svc.javis_brain_save(None, "Dup", "/home/a/")
            .unwrap_err()
            .code(),
        "javis_brain_duplicate"
    );
    assert_eq!(
        svc.javis_brain_save(None, "Rel", "relative/path")
            .unwrap_err()
            .code(),
        "javis_brain_path_invalid"
    );
    assert!(svc.javis_brain_save(None, "", "/home/x").is_err());
    for i in 0..9 {
        svc.javis_brain_save(None, &format!("B{i}"), &format!("/home/b{i}"))
            .unwrap();
    }
    assert_eq!(
        svc.javis_brain_save(None, "Eleven", "/home/eleven")
            .unwrap_err()
            .code(),
        "javis_brain_limit_reached"
    );
    svc.javis_brain_remove(a).unwrap();
    assert_eq!(svc.javis_get_config().unwrap().brains.len(), 9);
}

// ---------- Bien ban hop qua Javis (fix/bien-ban-draft-no-connection) ----------

/// Cau tra loi dung dinh dang bien ban; `\n` la ky tu thoat JSON trong goi SSE.
const MINUTES_REPLY: &str = "### SUMMARY\\nThey agreed the budget.\\n### KEY POINTS\\n- Budget approved || src: 00:00:01\\n### ACTION ITEMS\\n- Send report || owner: Ana || due: Friday || src: 00:00:02";

async fn draft(
    svc: &AiService,
    cancel: &CancelFlag,
) -> Result<(rlt_ai::minutes::MinutesOutcome, ProviderKind)> {
    let mut sink = |_p: rlt_ai::summary::SummaryProgress| {};
    svc.draft_minutes(SID, Some(ProviderKind::Javis), "en", cancel, &mut sink)
        .await
}

#[tokio::test]
async fn minutes_run_through_javis_with_no_regular_provider_configured() {
    let f = fake().await;
    f.set(|c| c.chat = sse(ok_packets(MINUTES_REPLY)));
    let (svc, _) = service();
    ready(&svc, &f.url);
    // Khong cau hinh Gemini/OpenAI/Ollama nao: truoc ban sua, Biên bản khong co duong nao de chay.
    let (out, kind) = draft(&svc, &CancelFlag::new()).await.unwrap();
    assert_eq!(kind, ProviderKind::Javis);
    assert_eq!(out.status, "completed", "{out:?}");
    let d = out.draft.unwrap();
    assert_eq!(d.summary, "They agreed the budget.");
    assert_eq!(d.points.len(), 1);
    assert_eq!(d.actions[0].owner.as_deref(), Some("Ana"));
    // Gui dung mot luot, token chi o Authorization, khong tao cuoc chat nao.
    assert_eq!(f.count("POST", "/chat/stream"), 1);
    let reqs = f.all();
    let chat = reqs.iter().find(|r| r.path == "/chat/stream").unwrap();
    assert_eq!(chat.auth.as_deref(), Some(&*format!("Bearer {TOKEN}")));
    assert!(!chat.body.contains(TOKEN));
    assert!(chat.body.contains("brain=%2Fhome%2Ftest%2Fbrain"));
    assert_eq!(svc.list_conversations(SID).unwrap().len(), 0);
}

#[tokio::test]
async fn minutes_through_javis_still_need_consent_and_send_nothing_without_it() {
    let f = fake().await;
    f.set(|c| c.chat = sse(ok_packets(MINUTES_REPLY)));
    let (svc, _) = service();
    ready(&svc, &f.url);
    svc.javis_revoke_consent("text").unwrap();
    let (out, _) = draft(&svc, &CancelFlag::new()).await.unwrap();
    assert_eq!(out.status, "failed");
    assert_eq!(out.error_code.as_deref(), Some("consent_required"));
    assert!(out.draft.is_none());
    assert_eq!(f.all().len(), 0, "khong dong y thi khong duoc gui gi");
}

#[tokio::test]
async fn minutes_through_javis_without_a_default_brain_fail_with_a_clear_code() {
    let f = fake().await;
    let (svc, _) = service();
    // Chua cau hinh gi: khong co brain mac dinh.
    let (out, _) = draft(&svc, &CancelFlag::new()).await.unwrap();
    assert_eq!(out.status, "failed");
    assert_eq!(out.error_code.as_deref(), Some("javis_no_brain"));
    assert_eq!(f.all().len(), 0);
}

#[tokio::test]
async fn minutes_through_javis_reject_an_answer_from_the_wrong_brain() {
    let f = fake().await;
    f.set(|c| {
        c.chat = sse(ok_packets(MINUTES_REPLY));
        c.reported = Some("/home/test/OTHER".into());
    });
    let (svc, _) = service();
    ready(&svc, &f.url);
    let (out, _) = draft(&svc, &CancelFlag::new()).await.unwrap();
    assert_eq!(out.status, "failed");
    assert_eq!(out.error_code.as_deref(), Some("javis_wrong_brain"));
    assert!(out.draft.is_none(), "khong dung ban nhap tu brain khac");
}

#[tokio::test]
async fn minutes_through_javis_bad_format_is_a_parse_error_not_a_draft() {
    let f = fake().await;
    f.set(|c| c.chat = sse(ok_packets("Sure! Here are some thoughts.")));
    let (svc, _) = service();
    ready(&svc, &f.url);
    let (out, _) = draft(&svc, &CancelFlag::new()).await.unwrap();
    assert_eq!(out.status, "failed");
    assert_eq!(out.error_code.as_deref(), Some("minutes_parse"));
}

#[tokio::test]
async fn minutes_translation_through_javis_works_and_needs_the_same_gates() {
    let f = fake().await;
    f.set(|c| c.chat = sse(ok_packets("### 1\\nO orcamento foi aprovado.")));
    let (svc, _) = service();
    ready(&svc, &f.url);
    let texts = vec!["The budget was approved.".to_string()];
    let (out, kind) = svc
        .translate_minutes(Some(ProviderKind::Javis), "pt-PT", &texts, &CancelFlag::new())
        .await
        .unwrap();
    assert_eq!(kind, ProviderKind::Javis);
    assert_eq!(out, vec!["O orcamento foi aprovado.".to_string()]);
    svc.javis_revoke_consent("text").unwrap();
    let before = f.all().len();
    let e = svc
        .translate_minutes(Some(ProviderKind::Javis), "pt-PT", &texts, &CancelFlag::new())
        .await
        .unwrap_err();
    assert_eq!(e.code(), "consent_required");
    assert_eq!(f.all().len(), before);
}
