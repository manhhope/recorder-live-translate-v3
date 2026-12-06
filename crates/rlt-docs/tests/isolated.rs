//! Test tien trinh helper (D-1): tran bo nho cung, giet khi qua han, ma loi dung, khong lam hong tien trinh goi.

mod common;

use std::io::Write;
use std::time::{Duration, Instant};

use common::*;
use rlt_docs::helper::{convert_isolated, HelperCommand};
use rlt_docs::{convert, Limits};

const HELPER: &str = env!("CARGO_BIN_EXE_rlt-docs-helper");

fn helper() -> HelperCommand {
    HelperCommand::new(HELPER)
}

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(format!(
        "{}/tests/fixtures/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

fn code<T>(r: Result<T, rlt_docs::DocError>) -> &'static str {
    match r {
        Ok(_) => panic!("expected an error"),
        Err(e) => e.code(),
    }
}

/// PDF mot trang co noi dung trang la `content` da nen bang `filter` (ten bo loc ghi nguyen van vao tu dien).
fn pdf_with_content(content: Vec<u8>, filter: &str) -> Vec<u8> {
    let mut doc = lopdf::Document::load_mem(&pdf_of(&[&vi_page(1)])).unwrap();
    let page_id = *doc.get_pages().values().next().unwrap();
    let content_id = *doc.get_page_contents(page_id).first().unwrap();
    let stream = doc
        .get_object_mut(content_id)
        .unwrap()
        .as_stream_mut()
        .unwrap();
    stream.set_content(content);
    stream
        .dict
        .set("Filter", lopdf::Object::Name(filter.as_bytes().to_vec()));
    let mut out = Vec::new();
    doc.save_to(&mut out).unwrap();
    out
}

fn flate_bomb(expanded_bytes: usize) -> Vec<u8> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    let zeros = vec![b' '; 1 << 20];
    for _ in 0..expanded_bytes / zeros.len() {
        encoder.write_all(&zeros).unwrap();
    }
    pdf_with_content(encoder.finish().unwrap(), "FlateDecode")
}

/// Luong LZW (MSB, EarlyChange mac dinh) giai nen ra rat nhieu byte 0.
fn lzw_bomb(expanded_bytes: usize) -> Vec<u8> {
    let mut enc = weezl::encode::Encoder::with_tiff_size_switch(weezl::BitOrder::Msb, 8);
    let data = vec![0u8; expanded_bytes];
    let packed = enc.encode(&data).unwrap();
    pdf_with_content(packed, "LZWDecode")
}

#[test]
fn real_fixtures_convert_the_same_in_the_helper_process() {
    for (file, name) in [
        ("en_text.pdf", "a.pdf"),
        ("vi_report.docx", "b.docx"),
        ("vi_deck.pptx", "c.pptx"),
    ] {
        let bytes = fixture(file);
        let direct = convert(&bytes, name, &Limits::default()).unwrap();
        let isolated = convert_isolated(&helper(), &bytes, name, &Limits::default()).unwrap();
        assert_eq!(direct.markdown, isolated.markdown, "{file}");
        assert_eq!(
            (direct.format, direct.page_count, direct.converter_version),
            (
                isolated.format,
                isolated.page_count,
                isolated.converter_version
            ),
            "{file}"
        );
        assert_eq!(direct.warnings, isolated.warnings, "{file}");
    }
}

#[test]
fn error_codes_survive_the_process_boundary() {
    let l = Limits::default();
    assert_eq!(
        code(convert_isolated(
            &helper(),
            &fixture("encrypted.pdf"),
            "e.pdf",
            &l
        )),
        "doc_encrypted"
    );
    assert_eq!(
        code(convert_isolated(
            &helper(),
            &fixture("scanned.pdf"),
            "s.pdf",
            &l
        )),
        "doc_empty_text"
    );
    assert_eq!(
        code(convert_isolated(
            &helper(),
            b"plain text, not a document",
            "x.txt",
            &l
        )),
        "doc_unsupported"
    );
    assert_eq!(
        code(convert_isolated(&helper(), &[], "empty.pdf", &l)),
        "doc_corrupt"
    );
    let small = Limits {
        max_file_bytes: 10,
        ..Limits::default()
    };
    assert_eq!(
        code(convert_isolated(&helper(), &[0u8; 11], "x.pdf", &small)),
        "doc_too_large"
    );
}

#[test]
fn flate_bomb_is_stopped_by_the_decoded_byte_cap_in_the_helper() {
    let bomb = flate_bomb(96 << 20);
    assert!(
        bomb.len() < 400 * 1024,
        "the bomb itself is small: {}",
        bomb.len()
    );
    let started = Instant::now();
    assert_eq!(
        code(convert_isolated(
            &helper(),
            &bomb,
            "bomb.pdf",
            &Limits::default()
        )),
        "doc_too_large"
    );
    assert!(
        started.elapsed() < Duration::from_secs(55),
        "must not hang: {:?}",
        started.elapsed()
    );
}

#[test]
fn hard_memory_cap_kills_the_helper_even_when_the_decoded_byte_cap_is_lifted() {
    // tran byte giai nen bi go bo: chi con tran bo nho cua helper giu duoc. 96 MiB giai nen > 48 MiB tran heap.
    let bomb = flate_bomb(96 << 20);
    let limits = Limits {
        max_pdf_decoded_bytes: u64::MAX,
        max_memory_bytes: 48 << 20,
        ..Limits::default()
    };
    let started = Instant::now();
    let e = convert_isolated(&helper(), &bomb, "bomb.pdf", &limits).unwrap_err();
    assert_eq!(e.code(), "doc_too_large", "{e}");
    assert!(
        e.to_string().contains("memory limit"),
        "ly do phai la tran bo nho: {e}"
    );
    assert!(started.elapsed() < Duration::from_secs(55));
}

/// Doi `/LZWDecode` thanh `/LZW#44ecode` (cung ten, viet bang ma thoat) roi dich cac moc xref de tep van doc duoc.
fn escape_lzw_name(mut pdf: Vec<u8>) -> Vec<u8> {
    let at = pdf
        .windows(10)
        .position(|w| w == b"/LZWDecode")
        .expect("filter name present");
    pdf.splice(at..at + 10, b"/LZW#44ecode".iter().copied());
    let shift = 2usize;
    let xref = pdf
        .windows(5)
        .position(|w| w == b"xref\n")
        .expect("classic xref table");
    let header_end = xref + 5 + pdf[xref + 5..].iter().position(|b| *b == b'\n').unwrap() + 1;
    let header = String::from_utf8_lossy(&pdf[xref + 5..header_end - 1]).to_string();
    let count: usize = header.split_whitespace().nth(1).unwrap().parse().unwrap();
    for i in 0..count {
        let line = header_end + i * 20;
        let offset: usize = String::from_utf8_lossy(&pdf[line..line + 10])
            .parse()
            .unwrap();
        if pdf[line + 17] == b'n' && offset > at {
            pdf[line..line + 10].copy_from_slice(format!("{:010}", offset + shift).as_bytes());
        }
    }
    let sx = pdf.windows(9).rposition(|w| w == b"startxref").unwrap();
    let digits_start = sx + 10;
    let digits_end = digits_start
        + pdf[digits_start..]
            .iter()
            .position(|b| *b == b'\n')
            .unwrap();
    let old: usize = String::from_utf8_lossy(&pdf[digits_start..digits_end])
        .parse()
        .unwrap();
    let rewritten = format!("{}", old + shift);
    pdf.splice(digits_start..digits_end, rewritten.bytes());
    pdf
}

#[test]
fn lzw_bomb_with_an_escaped_filter_name_is_contained_by_the_memory_cap() {
    // `/LZW#44ecode` la ten `/LZWDecode` viet bang ma thoat #44: bo quet chuoi byte cua pdf.rs khong thay, lopdf van giai ma
    let raw = escape_lzw_name(lzw_bomb(200 << 20));
    assert!(!raw.windows(10).any(|w| w == b"/LZWDecode"));
    let limits = Limits {
        max_memory_bytes: 96 << 20,
        ..Limits::default()
    };
    let started = Instant::now();
    let e = convert_isolated(&helper(), &raw, "lzw.pdf", &limits).unwrap_err();
    assert_eq!(e.code(), "doc_too_large", "{e}");
    assert!(e.to_string().contains("memory limit"), "{e}");
    assert!(started.elapsed() < Duration::from_secs(55));
    // dung ten that thi bo quet chuoi byte (lop thu nhat, trong tien trinh) chan ngay, khong can den helper chet
    assert_eq!(
        code(convert(&lzw_bomb(1 << 20), "lzw.pdf", &Limits::default())),
        "doc_unsupported"
    );
    // ... nhung ten viet thoat lot qua bo quet do: day la ly do phai co helper, khong tin vao bo quet chuoi byte
    let slipped = convert(
        &escape_lzw_name(lzw_bomb(1 << 20)),
        "lzw.pdf",
        &Limits::default(),
    );
    assert_ne!(
        slipped.err().map(|e| e.code()),
        Some("doc_unsupported"),
        "bo quet chuoi byte khong con la hang rao duy nhat"
    );
}

#[test]
fn the_calling_process_stays_healthy_after_the_helper_dies() {
    let limits = Limits {
        max_pdf_decoded_bytes: u64::MAX,
        max_memory_bytes: 48 << 20,
        ..Limits::default()
    };
    assert_eq!(
        code(convert_isolated(
            &helper(),
            &flate_bomb(96 << 20),
            "bomb.pdf",
            &limits
        )),
        "doc_too_large"
    );
    // lan ke tiep van chay binh thuong
    let ok = convert_isolated(
        &helper(),
        &fixture("en_text.pdf"),
        "a.pdf",
        &Limits::default(),
    )
    .unwrap();
    assert!(!ok.markdown.is_empty());
}

#[test]
fn helper_without_a_memory_flag_refuses_to_run() {
    let status = std::process::Command::new(HELPER)
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(2));
}

#[test]
fn missing_helper_program_is_a_clean_error() {
    let cmd = HelperCommand::new("/nonexistent/rlt-docs-helper");
    assert_eq!(
        code(convert_isolated(
            &cmd,
            &fixture("en_text.pdf"),
            "a.pdf",
            &Limits::default()
        )),
        "doc_corrupt"
    );
}

#[cfg(unix)]
#[test]
fn a_helper_that_never_answers_is_killed_at_the_hard_deadline() {
    let cmd = HelperCommand::new("/bin/sh")
        .arg("-c")
        .arg("exec sleep 30")
        .arg("helper")
        .kill_grace(Duration::from_millis(300));
    let limits = Limits {
        timeout: Duration::from_millis(500),
        ..Limits::default()
    };
    let started = Instant::now();
    assert_eq!(
        code(convert_isolated(
            &cmd,
            &fixture("en_text.pdf"),
            "a.pdf",
            &limits
        )),
        "doc_timeout"
    );
    let took = started.elapsed();
    assert!(
        took >= Duration::from_millis(700) && took < Duration::from_secs(10),
        "killed at timeout + grace, not after 30 s: {took:?}"
    );
}

#[cfg(unix)]
#[test]
fn a_helper_that_crashes_without_the_cap_marker_is_corrupt_not_too_large() {
    let cmd = HelperCommand::new("/bin/sh")
        .arg("-c")
        .arg("exit 7")
        .arg("helper");
    assert_eq!(
        code(convert_isolated(
            &cmd,
            &fixture("en_text.pdf"),
            "a.pdf",
            &Limits::default()
        )),
        "doc_corrupt"
    );
}
