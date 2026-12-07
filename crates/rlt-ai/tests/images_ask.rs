//! Hoi AI co anh dan vao (ADR-22, US-74..79) bang may chu gia tren 127.0.0.1. Khong goi API that.

use rlt_ai::*;
use rlt_secrets::{InMemorySecretStore, SecretKind, SecretStore, SecretValue};
use rlt_store::{NewCaptionLine, NewSession, Store};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const SID: &str = "11111111-1111-4111-8111-111111111111";
/// 0xff 0xfe 0xfd = "//79" trong base64: dau hieu cua anh trong yeu cau.
const IMG: [u8; 3] = [0xff, 0xfe, 0xfd];
const IMG_B64: &str = "//79";

struct Fake {
    url: String,
    requests: Arc<Mutex<Vec<String>>>,
}

/// Moi ket noi nhan mot cau tra loi theo thu tu `replies` (qua cuoi thi lap lai cai cuoi): `(ma, than)`.
async fn fake(replies: Vec<(u16, String)>) -> Fake {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let requests = Arc::new(Mutex::new(Vec::new()));
    let reqs = requests.clone();
    tokio::spawn(async move {
        let mut i = 0usize;
        loop {
            let Ok((mut sock, _)) = listener.accept().await else {
                return;
            };
            let (code, body) = replies[i.min(replies.len() - 1)].clone();
            i += 1;
            let reqs = reqs.clone();
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let mut tmp = [0u8; 8192];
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
                reqs.lock()
                    .unwrap()
                    .push(String::from_utf8_lossy(&buf).to_string());
                let head = format!(
                    "HTTP/1.1 {code} X\r\ncontent-type: text/event-stream\r\nconnection: close\r\ncontent-length: {}\r\n\r\n",
                    body.len()
                );
                let _ = sock.write_all(head.as_bytes()).await;
                let _ = sock.write_all(body.as_bytes()).await;
                let _ = sock.flush().await;
            });
        }
    });
    Fake { url, requests }
}

fn openai_ok(text: &str) -> (u16, String) {
    (
        200,
        format!(
            "data: {{\"choices\":[{{\"delta\":{{\"content\":\"{text}\"}}}}]}}\n\ndata: {{\"choices\":[],\"usage\":{{\"prompt_tokens\":7,\"completion_tokens\":2}}}}\n\ndata: [DONE]\n\n"
        ),
    )
}

/// Tra loi rong: luot bi coi la that bai (`bad_response`) va tin that bai duoc luu de "Thu lai".
fn openai_empty() -> (u16, String) {
    (200, "data: [DONE]\n\n".into())
}

fn ollama_ok(text: &str) -> (u16, String) {
    (
        200,
        format!("{{\"message\":{{\"content\":\"{text}\"}},\"done\":true,\"prompt_eval_count\":5,\"eval_count\":2}}\n"),
    )
}

fn service(ep: Endpoints) -> AiService {
    let st = Store::open_in_memory().unwrap();
    st.create_session(&NewSession::new(
        SID,
        "Hop",
        "2026-11-14T10:00:00.000Z",
        "pt-PT",
    ))
    .unwrap();
    st.insert_caption_line(&NewCaptionLine::speech(
        SID,
        1,
        "system",
        1000,
        "en",
        "Budget approved.",
        Some("traducao"),
        "pt-PT",
    ))
    .unwrap();
    let secrets = Arc::new(InMemorySecretStore::new());
    secrets
        .set(SecretKind::OpenAi, &SecretValue::new("TEST-KEY-x"))
        .unwrap();
    AiService::with_endpoints(st, secrets, ep)
}

fn ep_openai(url: &str) -> Endpoints {
    Endpoints {
        openai: Some(url.into()),
        timeout: Duration::from_secs(5),
        ..Endpoints::default()
    }
}

fn ep_ollama(url: &str) -> Endpoints {
    Endpoints {
        ollama: Some(url.into()),
        timeout: Duration::from_secs(5),
        ..Endpoints::default()
    }
}

fn params(text: &str, imgs: Vec<u64>, kind: ProviderKind, conv: Option<i64>) -> AskParams {
    AskParams {
        session_id: SID.into(),
        conversation_id: conv,
        text: Some(text.into()),
        chip_id: None,
        provider: Some(kind),
        ui_lang: Some("en".into()),
        attach_document_ids: vec![],
        attach_image_ids: imgs,
        attach_session_ids: vec![],
    }
}

async fn ask(svc: &AiService, p: AskParams) -> Result<AskOutcome> {
    let mut sink = |_: StreamUpdate| {};
    svc.ask(p, &CancelFlag::new(), &mut sink).await
}

fn add_img(svc: &AiService) -> u64 {
    svc.images().add("image/png", IMG.to_vec()).unwrap()
}

fn image_consented(svc: &AiService, kind: ProviderKind) -> bool {
    svc.get_settings()
        .unwrap()
        .providers
        .iter()
        .find(|p| p.provider == kind)
        .unwrap()
        .image_consented
}

#[tokio::test]
async fn chua_dong_y_gui_anh_thi_chan_truoc_mang_va_khong_ghi_gi() {
    let f = fake(vec![openai_ok("ok")]).await;
    let svc = service(ep_openai(&f.url));
    svc.accept_consent(ProviderKind::OpenAi).unwrap();
    svc.accept_doc_consent(ProviderKind::OpenAi).unwrap(); // dong y tai lieu KHONG mo duoc anh (AC-76.3)
    let id = add_img(&svc);
    let e = ask(
        &svc,
        params("Gi day?", vec![id], ProviderKind::OpenAi, None),
    )
    .await
    .unwrap_err();
    assert_eq!(e.code(), "image_consent_required");
    assert!(
        f.requests.lock().unwrap().is_empty(),
        "khong byte nao ra mang"
    );
    assert!(svc.list_conversations(SID).unwrap().is_empty());
    assert_eq!(
        svc.images().len(),
        1,
        "anh van o khay de gui lai sau khi dong y"
    );

    // Dong y gui anh, rieng voi dong y gui ban ghi: thu hoi lai chan lai.
    svc.accept_image_consent(ProviderKind::OpenAi).unwrap();
    assert!(image_consented(&svc, ProviderKind::OpenAi));
    svc.revoke_image_consent(ProviderKind::OpenAi).unwrap();
    assert!(!image_consented(&svc, ProviderKind::OpenAi));
    assert!(ask(&svc, params("x", vec![id], ProviderKind::OpenAi, None))
        .await
        .is_err());
    assert!(f.requests.lock().unwrap().is_empty());
}

#[tokio::test]
async fn dong_y_anh_khong_thay_dong_y_ban_ghi_va_nguoc_lai() {
    let f = fake(vec![openai_ok("ok")]).await;
    let svc = service(ep_openai(&f.url));
    svc.accept_image_consent(ProviderKind::OpenAi).unwrap();
    let id = add_img(&svc);
    // Chua dong y gui ban ghi: van la `consent_required`, khong phai da du.
    let e = ask(&svc, params("x", vec![id], ProviderKind::OpenAi, None))
        .await
        .unwrap_err();
    assert_eq!(e.code(), "consent_required");
    assert!(f.requests.lock().unwrap().is_empty());
}

#[tokio::test]
async fn gui_anh_thanh_cong_chi_luu_so_anh_va_giai_phong_anh_va_luot_sau_khong_co_anh() {
    let f = fake(vec![openai_ok("la con meo"), openai_ok("tiep")]).await;
    let svc = service(ep_openai(&f.url));
    svc.accept_consent(ProviderKind::OpenAi).unwrap();
    svc.accept_image_consent(ProviderKind::OpenAi).unwrap();
    let id = add_img(&svc);

    let out = ask(
        &svc,
        params("Anh gi?", vec![id], ProviderKind::OpenAi, None),
    )
    .await
    .unwrap();
    assert_eq!(out.status, "completed");
    let rq = f.requests.lock().unwrap()[0].clone();
    assert!(
        rq.contains(&format!("data:image/png;base64,{IMG_B64}")),
        "luot nay co anh"
    );
    // Thanh cong: anh bi tha khoi RAM, lich su chi con so anh (AC-77.1, AC-77.3).
    assert_eq!(svc.images().len(), 0);
    let msgs = svc.list_messages(out.conversation_id).unwrap();
    let u = msgs.iter().find(|m| m.role == "user").unwrap();
    assert_eq!(u.image_count, 1);
    assert!(!format!("{msgs:?}").contains(IMG_B64));

    // Luot sau: lich su dung lai chu, khong mang anh cu (AC-77.5).
    let out2 = ask(
        &svc,
        params(
            "Va nua?",
            vec![],
            ProviderKind::OpenAi,
            Some(out.conversation_id),
        ),
    )
    .await
    .unwrap();
    assert_eq!(out2.status, "completed");
    let rq2 = f.requests.lock().unwrap()[1].clone();
    assert!(
        !rq2.contains(IMG_B64) && !rq2.contains("image_url"),
        "{rq2}"
    );
    assert!(rq2.contains("Anh gi?"), "chu cua luot truoc van co");
}

#[tokio::test]
async fn that_bai_giu_anh_va_thu_lai_gan_lai_dung_anh_roi_giai_phong() {
    let f = fake(vec![openai_empty(), openai_ok("sau khi thu lai")]).await;
    let svc = service(ep_openai(&f.url));
    svc.accept_consent(ProviderKind::OpenAi).unwrap();
    svc.accept_image_consent(ProviderKind::OpenAi).unwrap();
    let id = add_img(&svc);

    let out = ask(
        &svc,
        params("Anh gi?", vec![id], ProviderKind::OpenAi, None),
    )
    .await
    .unwrap();
    assert_eq!(out.status, "failed");
    assert_eq!(svc.images().len(), 1, "anh duoc giu cho Thu lai");
    let cancel = CancelFlag::new();
    let mut sink = |_: StreamUpdate| {};
    let r = svc
        .retry(
            out.assistant_message_id,
            Some(ProviderKind::OpenAi),
            &cancel,
            &mut sink,
        )
        .await
        .unwrap();
    assert_eq!(r.status, "completed");
    let reqs = f.requests.lock().unwrap().clone();
    assert!(
        reqs[0].contains(IMG_B64) && reqs[1].contains(IMG_B64),
        "thu lai gui lai dung anh"
    );
    assert_eq!(svc.images().len(), 0, "thanh cong thi tha anh");
}

#[tokio::test]
async fn thu_lai_khi_anh_da_mat_bao_image_expired_va_khong_gui_chu_rieng() {
    let f = fake(vec![openai_empty(), openai_ok("khong duoc toi day")]).await;
    let svc = service(ep_openai(&f.url));
    svc.accept_consent(ProviderKind::OpenAi).unwrap();
    svc.accept_image_consent(ProviderKind::OpenAi).unwrap();
    let id = add_img(&svc);
    let out = ask(
        &svc,
        params("Anh gi?", vec![id], ProviderKind::OpenAi, None),
    )
    .await
    .unwrap();
    assert_eq!(out.status, "failed");
    // Anh mat (vd khoi dong lai app: kho nam trong RAM).
    svc.images().clear();
    let mut sink = |_: StreamUpdate| {};
    let e = svc
        .retry(
            out.assistant_message_id,
            Some(ProviderKind::OpenAi),
            &CancelFlag::new(),
            &mut sink,
        )
        .await
        .unwrap_err();
    assert_eq!(e.code(), "image_expired");
    assert_eq!(
        f.requests.lock().unwrap().len(),
        1,
        "khong co yeu cau chi co chu"
    );
}

#[tokio::test]
async fn id_anh_khong_ton_tai_hoac_trung_hoac_qua_4_thi_loi_khong_goi_mang() {
    let f = fake(vec![openai_ok("ok")]).await;
    let svc = service(ep_openai(&f.url));
    svc.accept_consent(ProviderKind::OpenAi).unwrap();
    svc.accept_image_consent(ProviderKind::OpenAi).unwrap();
    let id = add_img(&svc);
    for (ids, code) in [
        (vec![id, 9999], "image_expired"),
        (vec![id, id], "image_expired"),
        (vec![1, 2, 3, 4, 5], "image_too_many"),
    ] {
        let e = ask(&svc, params("x", ids, ProviderKind::OpenAi, None))
            .await
            .unwrap_err();
        assert_eq!(e.code(), code);
    }
    assert!(f.requests.lock().unwrap().is_empty());
    assert!(svc.list_conversations(SID).unwrap().is_empty());
}

#[tokio::test]
async fn khay_toi_da_4_anh_va_10mib() {
    let svc = service(Endpoints::default());
    for _ in 0..4 {
        svc.images().add("image/png", vec![1; 10]).unwrap();
    }
    assert_eq!(
        svc.images().add("image/png", vec![1]).unwrap_err().code(),
        "image_too_many"
    );
    let svc = service(Endpoints::default());
    svc.images().add("image/png", vec![1; 6 << 20]).unwrap();
    assert_eq!(
        svc.images()
            .add("image/png", vec![1; 5 << 20])
            .unwrap_err()
            .code(),
        "image_total_too_big"
    );
}

#[tokio::test]
async fn ollama_cuc_bo_khong_can_dong_y_anh_va_model_khong_vision_thi_khong_goi_chat() {
    // /api/show bao khong co vision: loi `provider_no_vision`, KHONG co yeu cau /api/chat nao (khong gui chu rieng).
    let f = fake(vec![(200, "{\"capabilities\":[\"completion\"]}".into())]).await;
    let svc = service(ep_ollama(&f.url));
    svc.accept_consent(ProviderKind::Ollama).unwrap();
    assert!(
        image_consented(&svc, ProviderKind::Ollama),
        "Ollama cuc bo (loopback) khong can dong y anh"
    );
    let id = add_img(&svc);
    let out = ask(
        &svc,
        params("Anh gi?", vec![id], ProviderKind::Ollama, None),
    )
    .await
    .unwrap();
    assert_eq!(out.status, "failed");
    assert_eq!(out.error_code.as_deref(), Some("provider_no_vision"));
    let reqs = f.requests.lock().unwrap().clone();
    assert_eq!(reqs.len(), 1, "chi hoi /api/show");
    assert!(reqs[0].contains("/api/show") && !reqs.iter().any(|r| r.contains("/api/chat")));
}

#[tokio::test]
async fn ollama_co_vision_gui_anh_trong_truong_images() {
    let f = fake(vec![
        (200, "{\"capabilities\":[\"completion\",\"vision\"]}".into()),
        ollama_ok("meo"),
    ])
    .await;
    let svc = service(ep_ollama(&f.url));
    svc.accept_consent(ProviderKind::Ollama).unwrap();
    let id = add_img(&svc);
    let out = ask(
        &svc,
        params("Anh gi?", vec![id], ProviderKind::Ollama, None),
    )
    .await
    .unwrap();
    assert_eq!(out.status, "completed");
    assert!(f.requests.lock().unwrap()[1].contains(&format!("\"images\":[\"{IMG_B64}\"]")));
}

#[tokio::test]
async fn cli_khong_nhan_anh_bao_ngay_khong_ghi_gi() {
    assert!(!service::accepts_images(ProviderKind::ClaudeCli));
    assert!(!service::accepts_images(ProviderKind::AntigravityCli));
    // Codex nhan anh sau khi spike S4 dat (`cli::CODEX_IMAGES`), van phai qua dong y gui anh theo nha cung cap.
    assert!(service::accepts_images(ProviderKind::CodexCli));
    assert_eq!(
        service::accepts_images(ProviderKind::CodexCli),
        cli::CODEX_IMAGES
    );
    for k in [
        ProviderKind::Gemini,
        ProviderKind::OpenAi,
        ProviderKind::Ollama,
        ProviderKind::Compat,
    ] {
        assert!(service::accepts_images(k));
    }
}

/// Codex nhan anh (`CODEX_IMAGES`) nhung van phai co dong y gui anh THEO nha cung cap: chua dong y thi dung truoc khi
/// chay CLI (duong dan CLI khong tro toi dau ca, nen neu cong khong chan thi se loi `cli_not_installed`).
#[tokio::test]
async fn codex_nhan_anh_nhung_chua_dong_y_gui_anh_thi_chan_truoc_khi_chay_cli() {
    assert!(service::accepts_images(ProviderKind::CodexCli));
    let svc = service(Endpoints::default());
    svc.accept_consent(ProviderKind::CodexCli).unwrap();
    svc.accept_doc_consent(ProviderKind::CodexCli).unwrap(); // dong y tai lieu KHONG mo duoc anh
    let id = add_img(&svc);
    let e = ask(
        &svc,
        params("Gi day?", vec![id], ProviderKind::CodexCli, None),
    )
    .await
    .unwrap_err();
    assert_eq!(e.code(), "image_consent_required");
    assert!(svc.list_conversations(SID).unwrap().is_empty());
    assert_eq!(
        svc.images().len(),
        1,
        "anh van o khay de gui lai sau khi dong y"
    );
    // Dong y cua nha cung cap khac khong mo duoc Codex.
    svc.accept_image_consent(ProviderKind::OpenAi).unwrap();
    let e = ask(
        &svc,
        params("Gi day?", vec![id], ProviderKind::CodexCli, None),
    )
    .await
    .unwrap_err();
    assert_eq!(e.code(), "image_consent_required");
}

#[tokio::test]
async fn xoa_lich_su_va_xoa_cuoc_chat_giai_phong_anh_giu_lai_de_thu_lai() {
    let f = fake(vec![openai_empty()]).await;
    let svc = service(ep_openai(&f.url));
    svc.accept_consent(ProviderKind::OpenAi).unwrap();
    svc.accept_image_consent(ProviderKind::OpenAi).unwrap();
    let id = add_img(&svc);
    let out = ask(&svc, params("a", vec![id], ProviderKind::OpenAi, None))
        .await
        .unwrap();
    assert_eq!(svc.images().len(), 1);
    svc.clear_history(out.conversation_id).unwrap();
    assert_eq!(svc.images().len(), 0, "xoa lich su giai phong anh");

    let id2 = add_img(&svc);
    let out2 = ask(&svc, params("b", vec![id2], ProviderKind::OpenAi, None))
        .await
        .unwrap();
    assert_eq!(svc.images().len(), 1);
    svc.delete_conversation(out2.conversation_id).unwrap();
    assert_eq!(svc.images().len(), 0, "xoa cuoc chat giai phong anh");
}
