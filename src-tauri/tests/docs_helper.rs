//! D-1 trong chinh tep chay cua app: `rlt-app --rlt-docs-helper` chuyen tai lieu trong tien trinh rieng co tran bo nho cung,
//! va `AiService::import_document` di qua do. Chay duoc ca khi khong co man hinh (che do helper thoat truoc moi khoi tao GUI).

use std::io::Write;
use std::sync::Arc;

use rlt_ai::{AiError, AiService};
use rlt_docs::helper::{convert_isolated, HelperCommand, HELPER_FLAG};
use rlt_docs::Limits;
use rlt_secrets::InMemorySecretStore;
use rlt_store::Store;

const APP: &str = env!("CARGO_BIN_EXE_rlt-app");

fn app_helper() -> HelperCommand {
    HelperCommand::new(APP).arg(HELPER_FLAG)
}

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(format!(
        "{}/../crates/rlt-docs/tests/fixtures/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

/// PDF mot trang, noi dung trang la mot luong Flate giai nen ra `expanded` byte.
fn flate_bomb_pdf(expanded: usize) -> Vec<u8> {
    let mut doc = lopdf::Document::load_mem(&fixture("en_text.pdf")).unwrap();
    let page_id = *doc.get_pages().values().next().unwrap();
    let content_id = *doc.get_page_contents(page_id).first().unwrap();
    let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    let chunk = vec![b' '; 1 << 20];
    for _ in 0..expanded >> 20 {
        enc.write_all(&chunk).unwrap();
    }
    let stream = doc
        .get_object_mut(content_id)
        .unwrap()
        .as_stream_mut()
        .unwrap();
    stream.set_content(enc.finish().unwrap());
    stream.dict.set("Filter", "FlateDecode");
    let mut out = Vec::new();
    doc.save_to(&mut out).unwrap();
    out
}

#[test]
fn the_app_binary_converts_real_fixtures_in_helper_mode() {
    for (file, fmt) in [
        ("en_text.pdf", "pdf"),
        ("vi_report.docx", "docx"),
        ("vi_deck.pptx", "pptx"),
    ] {
        let c = convert_isolated(&app_helper(), &fixture(file), file, &Limits::default()).unwrap();
        assert_eq!(c.format.as_str(), fmt);
        assert!(c.markdown.chars().count() > 20, "{file}");
    }
}

#[test]
fn the_app_binary_enforces_the_hard_memory_cap() {
    let limits = Limits {
        max_pdf_decoded_bytes: u64::MAX,
        max_memory_bytes: 48 << 20,
        ..Limits::default()
    };
    let e = convert_isolated(
        &app_helper(),
        &flate_bomb_pdf(96 << 20),
        "bomb.pdf",
        &limits,
    )
    .unwrap_err();
    assert_eq!(e.code(), "doc_too_large", "{e}");
    assert!(e.to_string().contains("memory limit"), "{e}");
}

fn service(helper: Option<HelperCommand>) -> (AiService, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!(
        "rlt-app-docs-{}-{}",
        std::process::id(),
        helper.is_some()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let svc = AiService::new(
        Store::open_in_memory().unwrap(),
        Arc::new(InMemorySecretStore::new()),
    )
    .with_docs_dir(&dir);
    (
        if let Some(h) = helper {
            svc.with_doc_helper(h)
        } else {
            svc
        },
        dir,
    )
}

#[tokio::test]
async fn import_document_goes_through_the_helper_process() {
    let (svc, dir) = service(Some(app_helper()));
    let d = svc
        .import_document(fixture("vi_report.docx"), "bao-cao.docx", None)
        .await
        .unwrap();
    assert_eq!((d.format.as_str(), d.reused), ("docx", Some(false)));
    assert!(d.md_chars > 20);
    // thu muc du lieu chi co .md, khong giu tep goc
    let names: Vec<String> = std::fs::read_dir(dir.join("documents"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(names.iter().all(|n| n.ends_with(".md")), "{names:?}");
}

#[tokio::test]
async fn import_document_refuses_to_parse_in_the_app_process_when_no_helper_is_set() {
    let (svc, _dir) = service(None);
    let err = svc
        .import_document(fixture("vi_report.docx"), "bao-cao.docx", None)
        .await
        .unwrap_err();
    assert_eq!(err, AiError::Doc("doc_corrupt"));
}
