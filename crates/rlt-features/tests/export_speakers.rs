//! Xuat co nhan nguoi noi (ADR-20, T-S10): TXT, MD, SRT, DOCX, co va khong co nhan. Bang chung "snapshot":
//! chuoi mong doi viet tay, so khop tung ky tu. Phien khong co nhan phai xuat y het truoc khi co tinh nang.
mod common;
use common::*;
use rlt_features::docx::export_docx_opts;
use rlt_features::export::*;
use rlt_features::zipmini::read_stored;
use rlt_store::{NewCaptionLine, NewSession, NewSessionSpeaker, Store};

/// Phien co 2 nguoi noi (nguoi 1 dat ten co ky tu dac biet, nguoi 2 de mac dinh), 1 dong gap, 1 dong khong co khoa.
/// `labelled = false` ghi cung cac dong nhung KHONG co nguoi noi (phien cu).
fn session(labelled: bool, name1: Option<&str>) -> Store {
    let s = new_store();
    let mut ns = NewSession::new(SID, "Reunião", "2026-11-14T10:00:00.000Z", "pt-PT");
    ns.speaker_labels = labelled;
    s.create_session(&ns).unwrap();
    if labelled {
        for (i, label) in ["1", "2"].iter().enumerate() {
            s.insert_session_speaker(&NewSessionSpeaker {
                session_id: SID.into(),
                speaker_key: format!("mix:0:{label}"),
                stream_tag: "mix".into(),
                stream_epoch: 0,
                soniox_label: (*label).into(),
                ordinal: i as i64 + 1,
            })
            .unwrap();
        }
        if let Some(n) = name1 {
            s.rename_session_speaker(SID, "mix:0:1", Some(n)).unwrap();
        }
    }
    let key = |k: &str| labelled.then(|| k.to_string());
    let line = |seq, src: &str, off, t: &str, d: &str, k: Option<String>| {
        NewCaptionLine::speech(SID, seq, src, off, "en", t, Some(d), "pt-PT").with_speaker(k, None)
    };
    s.insert_caption_line(&line(
        1,
        "system",
        1_000,
        "Hello all",
        "Olá a todos",
        key("mix:0:1"),
    ))
    .unwrap();
    s.insert_caption_line(&line(2, "mic", 65_000, "Hi there", "Olá", key("mix:0:2")))
        .unwrap();
    let mut gap = NewCaptionLine::speech(SID, 3, "system", 120_000, "en", "x", None, "pt-PT");
    gap.line_type = "gap".into();
    gap.source_lang = None;
    gap.source_text = None;
    gap.target_lang = None;
    gap.end_offset_ms = Some(130_000);
    s.insert_caption_line(&gap).unwrap();
    s.insert_caption_line(&line(
        4,
        "system",
        130_000,
        "No label here",
        "Sem etiqueta",
        None,
    ))
    .unwrap();
    s.finish_session(SID, "stopped", "2026-11-14T10:03:00.000Z", 180_000)
        .unwrap();
    s
}

fn exp(s: &Store, f: ExportFormat, lb: &Labels, with: bool) -> String {
    export_session_opts(s, SID, f, lb, ContentMode::Both, with).unwrap()
}

const HEAD_TXT: &str =
    "Reunião\nStarted: 2026-11-14T10:00:00.000Z\nDuration: 00:03:00\nTarget language: pt-PT\n";

#[test]
fn txt_with_and_without_labels() {
    let s = session(true, Some("Ana"));
    let on = exp(&s, ExportFormat::Txt, &Labels::en(), true);
    assert_eq!(
        on,
        format!("{HEAD_TXT}Speakers: Ana, Speaker 2\n\n[00:00:01] System · Ana: Hello all\n    Olá a todos\n[00:01:05] Me · Speaker 2: Hi there\n    Olá\n[00:02:00] [Connection lost]\n[00:02:10] System: No label here\n    Sem etiqueta\n")
    );
    // Tat tuy chon = y het phien cu (cung cac dong, khong khoa nguoi noi).
    let off = exp(&s, ExportFormat::Txt, &Labels::en(), false);
    assert_eq!(
        off,
        exp(
            &session(false, None),
            ExportFormat::Txt,
            &Labels::en(),
            true
        )
    );
    assert!(!off.contains("Speakers") && !off.contains('·'));
    // pt-PT: ten mac dinh theo ngon ngu luc xuat.
    let pt = exp(&s, ExportFormat::Txt, &Labels::pt_pt(), true);
    assert!(
        pt.contains("Participantes: Ana, Participante 2")
            && pt.contains("Eu · Participante 2: Hi there"),
        "{pt}"
    );
}

#[test]
fn md_with_and_without_labels_escapes_names() {
    let s = session(true, Some("Ana_*B"));
    let on = exp(&s, ExportFormat::Markdown, &Labels::en(), true);
    assert!(on.contains("- Speakers: Ana_*B, Speaker 2\n"), "{on}");
    assert!(
        on.contains("`00:00:01` **System · Ana\\_\\*B**: Hello all\n> Olá a todos\n\n"),
        "{on}"
    );
    assert!(
        on.contains("`00:01:05` **Me · Speaker 2**: Hi there\n"),
        "{on}"
    );
    assert!(
        on.contains("`00:02:10` **System**: No label here\n"),
        "{on}"
    );
    let off = exp(&s, ExportFormat::Markdown, &Labels::en(), false);
    assert_eq!(
        off,
        exp(
            &session(false, None),
            ExportFormat::Markdown,
            &Labels::en(),
            true
        )
    );
}

#[test]
fn srt_with_and_without_labels_uses_name_only() {
    let s = session(true, Some("Ana"));
    let on = exp(&s, ExportFormat::Srt, &Labels::en(), true);
    assert_eq!(
        on,
        "1\n00:00:01,000 --> 00:01:05,000\nAna: Hello all\nOlá a todos\n\n2\n00:01:05,000 --> 00:02:00,000\nSpeaker 2: Hi there\nOlá\n\n3\n00:02:00,000 --> 00:02:10,000\n[Connection lost]\n\n4\n00:02:10,000 --> 00:02:12,000\nNo label here\nSem etiqueta\n\n"
    );
    let off = exp(&s, ExportFormat::Srt, &Labels::en(), false);
    assert_eq!(
        off,
        exp(
            &session(false, None),
            ExportFormat::Srt,
            &Labels::en(),
            true
        )
    );
    // So cue khong doi; chi them tien to.
    assert_eq!(on.matches(" --> ").count(), off.matches(" --> ").count());
}

#[test]
fn srt_translation_only_prefixes_the_translation() {
    let s = session(true, Some("Ana"));
    let out = export_session_opts(
        &s,
        SID,
        ExportFormat::Srt,
        &Labels::en(),
        ContentMode::TranslationOnly,
        true,
    )
    .unwrap();
    assert!(
        out.contains("Ana: Olá a todos\n") && !out.contains("Hello all"),
        "{out}"
    );
}

#[test]
fn old_sessions_are_unchanged_whatever_the_option() {
    let s = session(false, None);
    for f in [ExportFormat::Txt, ExportFormat::Markdown, ExportFormat::Srt] {
        assert_eq!(
            exp(&s, f, &Labels::en(), true),
            exp(&s, f, &Labels::en(), false),
            "{f:?}"
        );
    }
    let plain = exp(&s, ExportFormat::Txt, &Labels::en(), true);
    assert_eq!(plain, format!("{HEAD_TXT}\n[00:00:01] System: Hello all\n    Olá a todos\n[00:01:05] Me: Hi there\n    Olá\n[00:02:00] [Connection lost]\n[00:02:10] System: No label here\n    Sem etiqueta\n"));
}

fn doc_xml(bytes: &[u8]) -> String {
    let files = read_stored(bytes).expect("docx mo lai duoc");
    String::from_utf8(
        files
            .into_iter()
            .find(|(n, _)| n == "word/document.xml")
            .unwrap()
            .1,
    )
    .unwrap()
}

#[test]
fn docx_name_is_bold_and_option_off_matches_old_sessions() {
    let dir = std::env::temp_dir();
    let s = session(true, Some("Ana <&>"));
    let (on, _) = export_docx_opts(&s, SID, &Labels::en(), ContentMode::Both, &dir, true).unwrap();
    let x = doc_xml(&on);
    // Ten in dam, escape XML; phan nguon va gio khong dam.
    assert!(x.contains("<w:b/><w:color w:val=\"666666\"/><w:sz w:val=\"18\"/></w:rPr><w:t xml:space=\"preserve\">Ana &lt;&amp;&gt;</w:t>"), "{x}");
    assert!(x.contains("[00:00:01] System · </w:t>"), "{x}");
    assert!(
        x.contains(">Speaker 2</w:t>") && x.contains("Speakers: Ana &lt;&amp;&gt;, Speaker 2"),
        "{x}"
    );
    // Dong khong co khoa giu dang cu (mot run).
    assert!(x.contains("[00:02:10] System (en)</w:t>"), "{x}");
    let (off, _) =
        export_docx_opts(&s, SID, &Labels::en(), ContentMode::Both, &dir, false).unwrap();
    let (old, _) = export_docx_opts(
        &session(false, None),
        SID,
        &Labels::en(),
        ContentMode::Both,
        &dir,
        true,
    )
    .unwrap();
    assert_eq!(doc_xml(&off), doc_xml(&old));
    assert!(!doc_xml(&off).contains("Speaker"));
}
