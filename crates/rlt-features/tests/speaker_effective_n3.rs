//! N-3 (AC-N3-05.5, AC-N3-07.2): nhan hieu luc (sua tay + gop) giong het nhau o xuat file, Drive va dong bo Javis;
//! ten that ("Ana Ferreira") khong roi may khi cac cong tat tat. Chi dung du lieu gia.
mod common;
use common::*;
use rlt_features::export::*;
use rlt_features::javis_sync::{render_session, RenderCfg};
use rlt_store::{NewCaptionLine, NewSession, NewSessionSpeaker, Store};
use std::collections::HashMap;

const REAL: &str = "Ana Ferreira";

/// 3 nguoi noi: 1 ("Ana Ferreira"), 2, 3. Dong 2 do Soniox gan nham cho 2 -> sua tay ve 1; nguoi 3 gop vao 2.
fn session() -> Store {
    let s = new_store();
    let mut ns = NewSession::new(SID, "Reuniao", "2026-11-14T10:00:00.000Z", "pt-PT");
    ns.speaker_labels = true;
    s.create_session(&ns).unwrap();
    for (i, label) in ["1", "2", "3"].iter().enumerate() {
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
    s.rename_session_speaker(SID, "mix:0:1", Some(REAL)).unwrap();
    let line = |seq, off, t: &str, k: &str| {
        NewCaptionLine::speech(SID, seq, "system", off, "en", t, Some("x"), "pt-PT")
            .with_speaker(Some(k.to_string()), None)
    };
    s.insert_caption_line(&line(1, 1_000, "alpha", "mix:0:1")).unwrap();
    s.insert_caption_line(&line(2, 5_000, "bravo", "mix:0:2")).unwrap();
    s.insert_caption_line(&line(3, 9_000, "charlie", "mix:0:3")).unwrap();
    s.finish_session(SID, "stopped", "2026-11-14T10:03:00.000Z", 180_000)
        .unwrap();
    s
}

fn fixed() -> Store {
    let s = session();
    let ids: Vec<i64> = s.list_caption_lines(SID).unwrap().iter().map(|l| l.caption_line_id).collect();
    s.apply_manual_speakers(SID, &[(ids[1], Some("mix:0:1".into()))]).unwrap();
    s.merge_speaker(SID, "mix:0:3", "mix:0:2").unwrap();
    s
}

fn sync(s: &Store, names: bool) -> String {
    render_session(
        s,
        SID,
        &RenderCfg { utc_offset: Some(0), include_names: names, ..Default::default() },
        1_700_000_000,
        &HashMap::new(),
    )
    .unwrap()
    .iter()
    .map(|p| p.content.clone())
    .collect::<Vec<_>>()
    .join("\n")
}

#[test]
fn effective_lines_follow_manual_edit_then_merge() {
    let s = fixed();
    let keys: Vec<_> = s
        .list_caption_lines_effective(SID)
        .unwrap()
        .into_iter()
        .map(|l| l.speaker_key)
        .collect();
    assert_eq!(
        keys,
        vec![Some("mix:0:1".to_string()), Some("mix:0:1".to_string()), Some("mix:0:2".to_string())]
    );
    // nguoi 3 da gop vao 2 nen khong con trong danh sach nguoi tham gia
    let sp: Vec<_> = s
        .list_session_speakers_effective(SID)
        .unwrap()
        .into_iter()
        .map(|x| x.speaker_key)
        .collect();
    assert_eq!(sp, vec!["mix:0:1", "mix:0:2"]);
}

#[test]
fn export_and_javis_sync_agree_on_effective_labels() {
    let s = fixed();
    let txt = export_session_opts(&s, SID, ExportFormat::Txt, &Labels::en(), ContentMode::Both, true).unwrap();
    // dong 1 va 2 deu la Ana (dong 2 sua tay), dong 3 la "Speaker 2" (3 gop vao 2)
    assert_eq!(txt.matches(&format!("System · {REAL}")).count(), 2, "{txt}");
    assert_eq!(txt.matches("System · Speaker 2").count(), 1, "{txt}");
    assert!(!txt.contains("Speaker 3"), "{txt}");
    let named = sync(&s, true);
    assert_eq!(named.matches(REAL).count(), 2, "{named}");
    assert!(named.contains("Speaker 2") && !named.contains("Speaker 3"), "{named}");
}

#[test]
fn neutral_paths_never_carry_the_real_name() {
    let s = fixed();
    let drive = export_session_drive(&s, SID, &Labels::en(), false).unwrap();
    let neutral = sync(&s, false);
    for (what, body) in [("drive", &drive), ("javis", &neutral)] {
        assert_eq!(body.matches("Ana").count(), 0, "{what}: {body}");
        assert_eq!(body.matches("Ferreira").count(), 0, "{what}: {body}");
        assert!(body.contains("Speaker 1") && body.contains("Speaker 2"), "{what}: {body}");
        assert!(!body.contains("Speaker 3"), "{what}: {body}");
    }
}

#[test]
fn export_note_only_when_asked_labelled_and_some_line_is_not_edited() {
    let s = fixed();
    let note = Labels::en().speaker_note;
    // mac dinh (thu vien): khong them dong nao, file y het truoc
    let off = export_session_opts(&s, SID, ExportFormat::Txt, &Labels::en(), ContentMode::Both, true).unwrap();
    assert!(!off.contains(note));
    for f in [ExportFormat::Txt, ExportFormat::Markdown] {
        let on = export_session_opts(&s, SID, f, &Labels::en().with_speaker_note(true), ContentMode::Both, true).unwrap();
        assert_eq!(on.matches(note).count(), 1, "{on}");
        // tat ten nguoi noi => khong co chu thich
        let nonames = export_session_opts(&s, SID, f, &Labels::en().with_speaker_note(true), ContentMode::Both, false).unwrap();
        assert!(!nonames.contains(note));
    }
    // pt-PT
    let pt = export_session_opts(&s, SID, ExportFormat::Txt, &Labels::pt_pt().with_speaker_note(true), ContentMode::Both, true).unwrap();
    assert!(pt.contains("detetadas automaticamente"), "{pt}");
    // moi dong co nhan deu da duoc nguoi dung sua => khong can chu thich
    let ids: Vec<i64> = s.list_caption_lines(SID).unwrap().iter().map(|l| l.caption_line_id).collect();
    s.apply_manual_speakers(SID, &[(ids[0], Some("mix:0:1".into())), (ids[2], Some("mix:0:2".into()))]).unwrap();
    let all = export_session_opts(&s, SID, ExportFormat::Txt, &Labels::en().with_speaker_note(true), ContentMode::Both, true).unwrap();
    assert!(!all.contains(note), "{all}");
}
