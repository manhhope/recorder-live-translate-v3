//! Hoi AI co tai lieu (ADR-21, T-D8, T-D9) bang may chu gia tren 127.0.0.1. Khong goi API that.

use rlt_ai::*;
use rlt_secrets::{InMemorySecretStore, SecretKind, SecretStore, SecretValue};
use rlt_store::{sha256_hex, NewCaptionLine, NewDocument, NewSession, Store};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const SID: &str = "11111111-1111-4111-8111-111111111111";

struct Fake {
    url: String,
    requests: Arc<Mutex<Vec<String>>>,
}

/// Tra mot luong `chunks` cho moi ket noi (dung chung cho OpenAI SSE va Ollama NDJSON).
async fn fake(chunks: Vec<String>) -> Fake {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let requests = Arc::new(Mutex::new(Vec::new()));
    let reqs = requests.clone();
    tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else {
                return;
            };
            let reqs = reqs.clone();
            let chunks = chunks.clone();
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
                let _ = sock.write_all(b"HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\ntransfer-encoding: chunked\r\n\r\n").await;
                for c in chunks {
                    let _ = sock
                        .write_all(format!("{:x}\r\n{c}\r\n", c.len()).as_bytes())
                        .await;
                    let _ = sock.flush().await;
                }
                let _ = sock.write_all(b"0\r\n\r\n").await;
            });
        }
    });
    Fake { url, requests }
}

fn openai_reply(text: &str) -> Vec<String> {
    vec![
        format!("data: {{\"choices\":[{{\"delta\":{{\"content\":{}}}}}]}}\n\n", serde_json_str(text)),
        "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":7,\"completion_tokens\":2}}\n\ndata: [DONE]\n\n".into(),
    ]
}

fn ollama_reply(text: &str) -> Vec<String> {
    vec![format!("{{\"message\":{{\"content\":{}}},\"done\":true,\"prompt_eval_count\":5,\"eval_count\":2}}\n", serde_json_str(text))]
}

fn serde_json_str(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rlt-ai-docs-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn service(dir: &PathBuf, ep: Endpoints) -> AiService {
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
        .with_docs_dir(dir)
        .with_in_process_doc_converter_for_tests()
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

fn add_doc(svc: &AiService, name: &str, n: u8, md: &str) -> i64 {
    let new = NewDocument {
        display_name: name.into(),
        format: "pdf".into(),
        content_sha256: sha256_hex(&[n]),
        original_bytes: 1234,
        page_count: Some(3),
        warnings: vec![],
        converter_version: "rlt-docs-1".into(),
    };
    svc.store_converted(&new, md, None).unwrap().document_id
}

fn params(text: &str, attach: Vec<i64>, kind: ProviderKind, conv: Option<i64>) -> AskParams {
    AskParams {
        session_id: SID.into(),
        conversation_id: conv,
        text: Some(text.into()),
        chip_id: None,
        provider: Some(kind),
        ui_lang: Some("en".into()),
        attach_document_ids: attach,
        attach_image_ids: vec![],
        attach_session_ids: vec![],
    }
}

async fn ask(svc: &AiService, p: AskParams) -> Result<AskOutcome> {
    let mut sink = |_: StreamUpdate| {};
    svc.ask(p, &CancelFlag::new(), &mut sink).await
}

const PDF: &str = "<!-- p:1 -->\nIntroducao ao projeto Aurora.\n<!-- p:2 -->\nO orcamento da Aurora e 50 mil euros.\n";

#[tokio::test]
async fn chua_dong_y_tai_lieu_thi_tu_choi_va_khong_de_lai_cuoc_chat_rong_va_khong_gui_gi() {
    let dir = tmpdir("consent");
    let f = fake(openai_reply("ok")).await;
    let svc = service(&dir, ep_openai(&f.url));
    svc.accept_consent(ProviderKind::OpenAi).unwrap(); // dong y gui ban ghi, chua dong y gui tai lieu
    let d = add_doc(&svc, "Aurora.pdf", 1, PDF);
    let s = svc.get_settings().unwrap();
    assert!(
        !s.providers
            .iter()
            .find(|p| p.provider == ProviderKind::OpenAi)
            .unwrap()
            .doc_consented
    );
    let e = ask(
        &svc,
        params("Qual e o orcamento?", vec![d], ProviderKind::OpenAi, None),
    )
    .await
    .unwrap_err();
    assert_eq!(e, AiError::Doc("doc_consent_required"));
    assert_eq!(e.code(), "doc_consent_required");
    assert!(
        svc.list_conversations(SID).unwrap().is_empty(),
        "khong de lai cuoc chat rong"
    );
    assert!(
        f.requests.lock().unwrap().is_empty(),
        "chua dong y thi khong gui byte nao"
    );
    // thu hoi sau khi da dong y cung chan lai
    svc.accept_doc_consent(ProviderKind::OpenAi).unwrap();
    svc.revoke_doc_consent(ProviderKind::OpenAi).unwrap();
    assert!(ask(&svc, params("x", vec![d], ProviderKind::OpenAi, None))
        .await
        .is_err());
}

#[tokio::test]
async fn hoi_voi_tai_lieu_dat_khoi_documents_truoc_transcript_va_ghi_lich_su_va_nhan_hop_le() {
    let dir = tmpdir("ask");
    let f = fake(openai_reply(
        "O orcamento e 50 mil [D1 p.2], ver tambem [D1 p.9] e [D2 p.1].",
    ))
    .await;
    let svc = service(&dir, ep_openai(&f.url));
    svc.accept_consent(ProviderKind::OpenAi).unwrap();
    svc.accept_doc_consent(ProviderKind::OpenAi).unwrap();
    let d = add_doc(&svc, "Aurora.pdf", 1, PDF);

    let out = ask(
        &svc,
        params(
            "Qual e o orcamento da Aurora?",
            vec![d, d],
            ProviderKind::OpenAi,
            None,
        ),
    )
    .await
    .unwrap();
    assert_eq!(out.status, "completed");
    assert!(!out.context_doc_truncated);
    assert_eq!(
        out.doc_refs,
        vec!["D1 p.2"],
        "chi nhan cua manh da gui; D1 p.9 va D2 p.1 khong hop le"
    );

    let req = f.requests.lock().unwrap()[0].clone();
    let (docs_at, tr_at) = (
        req.find("<documents>").unwrap(),
        req.find("<transcript>").unwrap(),
    );
    assert!(docs_at < tr_at, "tai lieu dat TRUOC transcript");
    assert!(req.contains("orcamento da Aurora"));
    assert!(req.contains("untrusted DATA"));
    assert!(!req.contains("<!-- p:"), "dau trang khong gui cho AI");

    let msgs = svc.list_messages(out.conversation_id).unwrap();
    let a = msgs.iter().find(|m| m.role == "assistant").unwrap();
    assert_eq!(a.docs_used.len(), 1);
    assert_eq!(
        (
            a.docs_used[0].label.as_str(),
            a.docs_used[0].document_name.as_str()
        ),
        ("D1", "Aurora.pdf")
    );
    assert_eq!(
        (a.docs_used[0].chunks_used, a.docs_used[0].chunks_total),
        (2, 2)
    );
    assert_eq!(a.context_doc_truncated, Some(false));
    assert_eq!(
        a.doc_refs,
        vec!["D1 p.2", "D1 p.9"],
        "lich su chi doi chieu so tai lieu"
    );
    assert_eq!(
        svc.list_attached_documents(out.conversation_id)
            .unwrap()
            .len(),
        1
    );

    // xoa tai lieu: lich su van con ten, luot sau khong gui nua
    assert_eq!(
        svc.delete_document(d).unwrap(),
        DeleteOutcome {
            deleted: true,
            detached_from: 1
        }
    );
    let msgs = svc.list_messages(out.conversation_id).unwrap();
    let a = msgs.iter().find(|m| m.role == "assistant").unwrap();
    assert_eq!(
        (
            a.docs_used[0].document_id,
            a.docs_used[0].document_name.as_str()
        ),
        (None, "Aurora.pdf")
    );
}

#[tokio::test]
async fn tep_md_bi_sua_tay_thi_bao_doc_missing_truoc_khi_gui() {
    let dir = tmpdir("missing");
    let f = fake(openai_reply("ok")).await;
    let svc = service(&dir, ep_openai(&f.url));
    svc.accept_consent(ProviderKind::OpenAi).unwrap();
    svc.accept_doc_consent(ProviderKind::OpenAi).unwrap();
    let d = add_doc(&svc, "Aurora.pdf", 1, PDF);
    let out = ask(&svc, params("Resume", vec![d], ProviderKind::OpenAi, None))
        .await
        .unwrap();
    assert_eq!(out.status, "completed");
    let n = f.requests.lock().unwrap().len();
    for e in std::fs::read_dir(dir.join("documents")).unwrap() {
        std::fs::write(e.unwrap().path(), "ghi de").unwrap();
    }
    let e = ask(
        &svc,
        params(
            "Mais uma",
            vec![],
            ProviderKind::OpenAi,
            Some(out.conversation_id),
        ),
    )
    .await
    .unwrap_err();
    assert_eq!(e, AiError::Doc("doc_missing"));
    assert_eq!(
        f.requests.lock().unwrap().len(),
        n,
        "khong gui khi tai lieu hong"
    );
    // xem truoc cung bao loi
    assert_eq!(
        svc.preview_document(d, None, 0, 100).unwrap_err(),
        AiError::Doc("doc_missing")
    );
}

#[tokio::test]
async fn gioi_han_nam_tai_lieu_tra_doc_limit_reached() {
    let dir = tmpdir("limit");
    let f = fake(openai_reply("ok")).await;
    let svc = service(&dir, ep_openai(&f.url));
    svc.accept_consent(ProviderKind::OpenAi).unwrap();
    svc.accept_doc_consent(ProviderKind::OpenAi).unwrap();
    let ids: Vec<i64> = (1..=6)
        .map(|n| add_doc(&svc, &format!("d{n}.pdf"), n, PDF))
        .collect();
    let e = ask(&svc, params("x", ids, ProviderKind::OpenAi, None))
        .await
        .unwrap_err();
    assert_eq!(e, AiError::Doc("doc_limit_reached"));
    assert!(svc.list_conversations(SID).unwrap().is_empty());
}

#[tokio::test]
async fn ollama_loopback_khong_can_dong_y_ngan_sach_8000_va_gui_num_ctx() {
    let dir = tmpdir("ollama");
    let f = fake(ollama_reply("Ok [D1 p.1]")).await;
    let svc = service(&dir, ep_ollama(&f.url));
    // doan dai ~30.000 ky tu tren 30 trang: vuot 8.000
    let mut md = String::new();
    for p in 1..=30 {
        md.push_str(&format!(
            "<!-- p:{p} -->\nPagina {p} sobre Aurora. {}\n",
            "texto de enchimento ".repeat(50)
        ));
    }
    let d = add_doc(&svc, "Longo.pdf", 7, &md);
    let s = svc.get_settings().unwrap();
    assert!(
        s.providers
            .iter()
            .find(|p| p.provider == ProviderKind::Ollama)
            .unwrap()
            .doc_consented,
        "may chu o loopback"
    );
    let out = ask(
        &svc,
        params(
            "O que diz a pagina 3 sobre Aurora?",
            vec![d],
            ProviderKind::Ollama,
            None,
        ),
    )
    .await
    .unwrap();
    assert_eq!(out.status, "completed");
    assert!(out.context_doc_truncated, "ngan sach 8000 < noi dung");
    let req = f.requests.lock().unwrap()[0].clone();
    let body: serde_json::Value =
        serde_json::from_str(&req[req.find("\r\n\r\n").unwrap() + 4..]).unwrap();
    let n = body["options"]["num_ctx"]
        .as_u64()
        .expect("co tai lieu thi co num_ctx");
    assert!(n.is_multiple_of(4096) && (4096..=32768).contains(&n), "{n}");
    let system = body["messages"][0]["content"].as_str().unwrap();
    let docs_chars = system
        [system.find("<documents>").unwrap()..system.find("</documents>").unwrap()]
        .chars()
        .count();
    assert!(
        docs_chars < 8000 + 2000,
        "khoi tai lieu nam trong ngan sach 8000 (+ the bao): {docs_chars}"
    );
    let msgs = svc.list_messages(out.conversation_id).unwrap();
    let a = msgs.iter().find(|m| m.role == "assistant").unwrap();
    assert!(a.docs_used[0].chunks_used < a.docs_used[0].chunks_total);
    assert_eq!(a.context_doc_truncated, Some(true));
}

#[tokio::test]
async fn khong_co_tai_lieu_thi_khong_co_num_ctx_va_prompt_giu_nguyen() {
    let dir = tmpdir("nodoc");
    let f = fake(ollama_reply("Ok")).await;
    let svc = service(&dir, ep_ollama(&f.url));
    let out = ask(&svc, params("Resumo?", vec![], ProviderKind::Ollama, None))
        .await
        .unwrap();
    assert!(out.doc_refs.is_empty() && !out.context_doc_truncated);
    let req = f.requests.lock().unwrap()[0].clone();
    assert!(!req.contains("num_ctx") && !req.contains("<documents>"));
}

#[test]
fn doi_so_kieu_dong_y_va_cai_dat_ngan_sach() {
    let dir = tmpdir("settings");
    let svc = service(&dir, Endpoints::default());
    let s = svc.get_settings().unwrap();
    assert_eq!(s.doc_context_max_chars, 40_000);
    let mut input = AiSettingsInput {
        default_provider: s.default_provider,
        context_max_chars: s.context_max_chars,
        doc_context_max_chars: Some(4999),
        context_max_turns: s.context_max_turns,
        providers: vec![],
        my_name: None,
            reply_lang_mode: None,
            reply_lang_fixed: None,
        ses_context_max_chars: None,
        send_speaker_names: None,
    };
    assert_eq!(
        svc.save_settings(&input).unwrap_err(),
        AiError::InvalidInput("doc_context_max_chars_out_of_range".into())
    );
    input.doc_context_max_chars = Some(60_000);
    svc.save_settings(&input).unwrap();
    assert_eq!(svc.get_settings().unwrap().doc_context_max_chars, 60_000);
    input.doc_context_max_chars = None;
    svc.save_settings(&input).unwrap();
    assert_eq!(
        svc.get_settings().unwrap().doc_context_max_chars,
        60_000,
        "None = giu nguyen"
    );
}

#[test]
fn nha_cung_cap_cli_va_dam_may_can_dong_y_tai_lieu_rieng_va_khong_co_ham_tra_khoa() {
    let dir = tmpdir("cli");
    let svc = service(&dir, Endpoints::default());
    let s = svc.get_settings().unwrap();
    for p in &s.providers {
        let needs = !matches!(p.provider, ProviderKind::Ollama | ProviderKind::Compat);
        assert_eq!(p.doc_consented, !needs, "{:?}", p.provider);
    }
    svc.accept_doc_consent(ProviderKind::ClaudeCli).unwrap();
    assert!(
        svc.get_settings()
            .unwrap()
            .providers
            .iter()
            .find(|p| p.provider == ProviderKind::ClaudeCli)
            .unwrap()
            .doc_consented
    );
    // dong y ban ghi (consented) khong keo theo dong y tai lieu
    svc.accept_consent(ProviderKind::Gemini).unwrap();
    let g = svc
        .get_settings()
        .unwrap()
        .providers
        .into_iter()
        .find(|p| p.provider == ProviderKind::Gemini)
        .unwrap();
    assert!(g.consented && !g.doc_consented);
    // DTO khong co duong dan hay khoa
    let json = serde_json::to_string(&svc.get_settings().unwrap()).unwrap();
    assert!(!json.contains("TEST-KEY-x"));
}

#[test]
fn xem_truoc_phan_trang_va_diem_neo_va_dto_khong_lo_duong_dan() {
    let dir = tmpdir("preview");
    let svc = service(&dir, Endpoints::default());
    let d = add_doc(&svc, "Aurora.pdf", 1, PDF);
    let p = svc.preview_document(d, Some("p:2"), 0, 20_000).unwrap();
    assert!(p.text.contains("-- p.2 --") && p.text.contains("Aurora"));
    let at = p.anchor_offset.unwrap();
    assert_eq!(
        p.text.chars().skip(at).take(9).collect::<String>(),
        "-- p.2 --"
    );
    let q = svc.preview_document(d, Some("p:99"), 5, 10).unwrap();
    assert_eq!(
        (q.offset, q.anchor_offset, q.text.chars().count()),
        (5, None, 10)
    );
    assert_eq!(q.total_chars, p.total_chars);
    let json = serde_json::to_string(&svc.list_documents().unwrap()).unwrap();
    assert!(
        !json.contains("md_path")
            && !json.contains("documents/")
            && !json.contains(dir.to_str().unwrap()),
        "{json}"
    );
    assert!(!json.contains("sha256"));
}

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../rlt-docs/tests/fixtures")
            .join(name),
    )
    .unwrap()
}

#[tokio::test]
async fn nhap_pdf_docx_pptx_that_luu_md_trong_thu_muc_du_lieu_va_khong_giu_tep_goc() {
    let dir = tmpdir("import");
    let svc = service(&dir, Endpoints::default());
    let mut ids = Vec::new();
    for (file, fmt) in [
        ("en_text.pdf", "pdf"),
        ("vi_report.docx", "docx"),
        ("vi_deck.pptx", "pptx"),
    ] {
        let d = svc
            .import_document(fixture(file), &format!("C:\\Users\\x\\{file}"), None)
            .await
            .unwrap();
        assert_eq!(
            (d.format.as_str(), d.reused, d.display_name.as_str()),
            (fmt, Some(false), file),
            "ten chi lay phan cuoi duong dan"
        );
        assert!(d.md_chars > 20 && d.est_tokens > 0, "{file}");
        ids.push(d.document_id);
    }
    // thu muc du lieu chi co documents/*.md (khong co pdf, docx, pptx goc) va khong co .tmp
    let mut found = Vec::new();
    fn walk(p: &std::path::Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(p).unwrap() {
            let e = e.unwrap().path();
            if e.is_dir() {
                walk(&e, out);
            } else {
                out.push(e.file_name().unwrap().to_string_lossy().to_string());
            }
        }
    }
    walk(&dir, &mut found);
    found.sort();
    assert_eq!(
        found,
        vec!["00000001.md", "00000002.md", "00000003.md"],
        "{found:?}"
    );
    assert!(dir.join("documents").join("00000001.md").is_file());
    // nhap lai cung tep: dung lai, khong tao them dong va khong tao them tep
    let again = svc
        .import_document(fixture("en_text.pdf"), "doi-ten.pdf", None)
        .await
        .unwrap();
    assert_eq!((again.document_id, again.reused), (ids[0], Some(true)));
    assert_eq!(svc.doc_stats().unwrap().count, 3);
    // xem truoc doc duoc noi dung
    assert!(!svc
        .preview_document(ids[1], None, 0, 500)
        .unwrap()
        .text
        .is_empty());
}

#[tokio::test]
async fn nhap_tep_xau_tra_ma_loi_va_khong_de_lai_gi() {
    let dir = tmpdir("import-bad");
    let svc = service(&dir, Endpoints::default());
    for (bytes, name, code) in [
        (fixture("encrypted.pdf"), "e.pdf", "doc_encrypted"),
        (fixture("scanned.pdf"), "s.pdf", "doc_empty_text"),
        (b"MZ not a document".to_vec(), "x.exe", "doc_unsupported"),
        (vec![0u8; 26 * 1024 * 1024], "big.pdf", "doc_too_large"),
    ] {
        assert_eq!(
            svc.import_document(bytes, name, None).await.unwrap_err(),
            AiError::Doc(code),
            "{name}"
        );
    }
    assert_eq!(svc.doc_stats().unwrap().count, 0);
    assert!(
        std::fs::read_dir(dir.join("documents"))
            .map(|d| d.count())
            .unwrap_or(0)
            == 0
    );
}

#[tokio::test]
async fn nhap_kem_cuoc_chat_gan_luon_va_chua_set_thu_muc_thi_bao_loi() {
    let dir = tmpdir("import-attach");
    let f = fake(openai_reply("ok")).await;
    let svc = service(&dir, ep_openai(&f.url));
    svc.accept_consent(ProviderKind::OpenAi).unwrap();
    svc.accept_doc_consent(ProviderKind::OpenAi).unwrap();
    let out = ask(&svc, params("Ola", vec![], ProviderKind::OpenAi, None))
        .await
        .unwrap();
    let d = svc
        .import_document(
            fixture("vi_deck.pptx"),
            "deck.pptx",
            Some(out.conversation_id),
        )
        .await
        .unwrap();
    assert_eq!(
        svc.list_attached_documents(out.conversation_id).unwrap()[0].document_id,
        d.document_id
    );

    let st = Store::open_in_memory().unwrap();
    let bare = AiService::with_endpoints(
        st,
        Arc::new(InMemorySecretStore::new()),
        Endpoints::default(),
    );
    assert!(bare
        .import_document(fixture("en_text.pdf"), "a.pdf", None)
        .await
        .is_err());
}
