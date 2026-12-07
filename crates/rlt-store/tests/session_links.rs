//! Session phu cua Hoi AI (ADR-24, V19): tran 3, cam tu gan, nguyen tu, CASCADE/SET NULL, loc ngay theo lich may.
use rlt_store::*;
use std::process::Command;

const MAIN: &str = "11111111-1111-4111-8111-111111111111";

fn sid(n: u8) -> String {
    format!("{n:08}-2222-4222-8222-222222222222")
}

fn store() -> Store {
    let s = Store::open_in_memory().unwrap();
    // Chi duoc co mot phien `recording` (chi muc duy nhat): phien 5 dang ghi, con lai da dung.
    s.create_session(&NewSession::new(
        MAIN,
        "Chinh",
        "2026-11-14T10:00:00.000Z",
        "pt-PT",
    ))
    .unwrap();
    s.finish_session(MAIN, "stopped", "2026-11-14T11:00:00.000Z", 3_600_000)
        .unwrap();
    for n in 1..=5u8 {
        let at = format!("2026-11-{:02}T09:00:00.000Z", n);
        s.create_session(&NewSession::new(
            &sid(n),
            &format!("Phien {n}"),
            &at,
            "pt-PT",
        ))
        .unwrap();
        if n != 5 {
            s.finish_session(&sid(n), "stopped", &at, 1000).unwrap();
        }
    }
    s
}

fn conv(s: &Store) -> i64 {
    s.conn().execute("INSERT INTO ai_conversations (session_id, provider, created_at, updated_at) VALUES (?1, 'ollama', 'a', 'a')", [MAIN]).unwrap();
    s.conn().last_insert_rowid()
}

fn line(s: &Store, session: &str, seq: i64, text: &str) {
    s.insert_caption_line(&NewCaptionLine {
        session_id: session.into(),
        seq,
        line_type: "speech".into(),
        source: "system".into(),
        offset_ms: seq * 1000,
        end_offset_ms: None,
        source_lang: Some("en".into()),
        source_text: Some(text.into()),
        translated_text: None,
        target_lang: Some("pt-PT".into()),
        line_group_seq: None,
        speaker_key: None,
        speaker_spans_json: None,
        speaker_guess: 0,
    })
    .unwrap();
}

#[test]
fn max_aux_sessions_matches_trigger() {
    let s = store();
    let c = conv(&s);
    for n in 1..=MAX_AUX_SESSIONS as u8 {
        s.attach_session(c, &sid(n)).unwrap();
    }
    assert_eq!(s.count_attached_sessions(c).unwrap(), MAX_AUX_SESSIONS);
    let e = s.attach_session(c, &sid(4)).unwrap_err();
    assert!(matches!(e, StoreError::Ses("ses_limit_reached")), "{e:?}");
    // Gan lai cap da co: idempotent, khong tinh vao tran.
    s.attach_session(c, &sid(1)).unwrap();
    assert_eq!(s.count_attached_sessions(c).unwrap(), MAX_AUX_SESSIONS);
}

#[test]
fn cannot_attach_own_main_session_or_missing() {
    let s = store();
    let c = conv(&s);
    assert!(matches!(
        s.attach_session(c, MAIN).unwrap_err(),
        StoreError::Ses("ses_self")
    ));
    assert!(matches!(
        s.attach_session(c, "99999999-9999-4999-8999-999999999999")
            .unwrap_err(),
        StoreError::Ses("ses_missing")
    ));
    assert_eq!(s.count_attached_sessions(c).unwrap(), 0);
}

#[test]
fn apply_is_atomic_and_labels_follow_order() {
    let s = store();
    let c = conv(&s);
    s.apply_conversation_sessions(c, &[sid(1), sid(2)], &[])
        .unwrap();
    // Co 2, go 1 them 3 = 4 > tran: KHONG ap gi (ke ca viec go).
    let e = s
        .apply_conversation_sessions(c, &[sid(3), sid(4), sid(5)], &[sid(1)])
        .unwrap_err();
    assert!(matches!(e, StoreError::Ses("ses_limit_reached")));
    let att = s.list_attached_sessions(c).unwrap();
    assert_eq!(att.len(), 2, "giao dich phai hoan lai ca viec go");
    assert_eq!(att[0].label, "S2");
    assert_eq!(att[1].label, "S3");
    // Go 1 them 2 cung luc thi duoc.
    s.apply_conversation_sessions(c, &[sid(3), sid(4)], &[sid(1)])
        .unwrap();
    let att = s.list_attached_sessions(c).unwrap();
    assert_eq!(att.len(), 3);
    assert_eq!(
        att.iter().map(|a| a.label.as_str()).collect::<Vec<_>>(),
        ["S2", "S3", "S4"]
    );
}

#[test]
fn deleting_session_unlinks_but_conversation_survives_and_message_use_keeps_name() {
    let s = store();
    let c = conv(&s);
    s.attach_session(c, &sid(1)).unwrap();
    s.conn().execute("INSERT INTO ai_messages (ai_conversation_id, session_id, role, content, message_status, created_at, completed_at) VALUES (?1, ?2, 'user', 'q', 'completed', 'a', 'a')", rusqlite::params![c, MAIN]).unwrap();
    let m = s.conn().last_insert_rowid();
    s.replace_message_sessions(
        m,
        &[SesUse {
            label: "S2".into(),
            session_id: Some(sid(1)),
            session_name: "Phien 1".into(),
            chars_sent: 100,
            lines_used: 3,
            lines_total: 5,
            chunks_used: 1,
            chunks_total: 2,
        }],
    )
    .unwrap();
    assert!(s.session_used_in_conversation(c, &sid(1)).unwrap());
    assert!(s.delete_session(&sid(1)).unwrap());
    assert_eq!(s.count_attached_sessions(c).unwrap(), 0);
    let used = s.list_message_sessions(m).unwrap();
    assert_eq!(used.len(), 1);
    assert_eq!(used[0].session_id, None, "SET NULL");
    assert_eq!(used[0].session_name, "Phien 1");
    // Thu lai: ghi de, khong nhan doi.
    s.replace_message_sessions(m, &used).unwrap();
    assert_eq!(s.list_message_sessions(m).unwrap().len(), 1);
    // Xoa chat: xoa dong ghi dung nhung KHONG xoa session khac.
    s.attach_session(c, &sid(2)).unwrap();
    s.conn()
        .execute(
            "DELETE FROM ai_conversations WHERE ai_conversation_id = ?1",
            [c],
        )
        .unwrap();
    assert!(s.session_brief(&sid(2)).unwrap().is_some());
}

#[test]
fn brief_has_text_flag_and_recording() {
    let s = store();
    line(&s, &sid(1), 1, "hello world");
    let all = s.list_session_briefs(&SessionRange::default()).unwrap();
    let b1 = all.iter().find(|b| b.session_id == sid(1)).unwrap();
    let b2 = all.iter().find(|b| b.session_id == sid(2)).unwrap();
    let b5 = all.iter().find(|b| b.session_id == sid(5)).unwrap();
    assert!(b1.has_text);
    assert!(!b2.has_text);
    assert!(!b1.recording());
    assert!(b5.recording());
    // Moi nhat truoc.
    assert!(all.windows(2).all(|w| w[0].started_at >= w[1].started_at));
}

fn set_started(s: &Store, id: &str, at: &str) {
    s.conn()
        .execute(
            "UPDATE sessions SET started_at = ?2 WHERE session_id = ?1",
            [id, at],
        )
        .unwrap();
}

fn ids_in(s: &Store, from: Option<&str>, to: Option<&str>) -> Vec<String> {
    s.list_session_briefs(&SessionRange {
        from: from.map(Into::into),
        to: to.map(Into::into),
    })
    .unwrap()
    .into_iter()
    .map(|b| b.session_id)
    .collect()
}

/// Chay trong tien trinh con voi `TZ` dat san (SQLite doc mui gio qua thu vien C, bien moi truong cua tien trinh).
fn child_assertions() {
    let tz = std::env::var("TZ").unwrap();
    let s = store();
    for n in 1..=5u8 {
        set_started(&s, &sid(n), "2000-01-01T00:00:00.000Z");
    }
    set_started(&s, MAIN, "2000-01-01T00:00:00.000Z");
    let (a, b, c, d) = (sid(1), sid(2), sid(3), sid(4));
    match tz.as_str() {
        // UTC-5 (EST) -> UTC-4 (EDT) luc 2026-03-08: ngay do chi 23 gio.
        "America/New_York" => {
            set_started(&s, &a, "2026-03-08T04:59:59.999Z"); // 07/03 23:59:59.999 local: NGOAI
            set_started(&s, &b, "2026-03-08T05:00:00.000Z"); // 08/03 00:00:00.000 local: TRONG
            set_started(&s, &c, "2026-03-09T03:59:59.999Z"); // 08/03 23:59:59.999 local: TRONG
            set_started(&s, &d, "2026-03-09T04:00:00.000Z"); // 09/03 00:00:00.000 local: NGOAI
            let got = ids_in(&s, Some("2026-03-08"), Some("2026-03-08"));
            assert_eq!(
                got,
                vec![c.clone(), b.clone()],
                "ngay 23 gio, ca hai dau thuoc khoang"
            );
        }
        // UTC+1 -> UTC (BST->WET) 2026-10-25: ngay do 25 gio.
        "Europe/Lisbon" => {
            set_started(&s, &a, "2026-10-24T22:59:59.999Z"); // 24/10 23:59:59.999 (UTC+1): NGOAI
            set_started(&s, &b, "2026-10-24T23:00:00.000Z"); // 25/10 00:00 (UTC+1): TRONG
            set_started(&s, &c, "2026-10-25T23:59:59.999Z"); // 25/10 23:59:59.999 (UTC+0): TRONG
            set_started(&s, &d, "2026-10-26T00:00:00.000Z"); // 26/10 00:00: NGOAI
            let got = ids_in(&s, Some("2026-10-25"), Some("2026-10-25"));
            assert_eq!(got, vec![c.clone(), b.clone()], "ngay 25 gio");
        }
        "Asia/Ho_Chi_Minh" => {
            set_started(&s, &a, "2026-05-09T16:59:59.999Z");
            set_started(&s, &b, "2026-05-09T17:00:00.000Z");
            set_started(&s, &c, "2026-05-10T16:59:59.999Z");
            set_started(&s, &d, "2026-05-10T17:00:00.000Z");
            let got = ids_in(&s, Some("2026-05-10"), Some("2026-05-10"));
            assert_eq!(got, vec![c.clone(), b.clone()]);
            // Mot dau: khoang mo mot phia.
            let from_only = ids_in(&s, Some("2026-05-10"), None);
            assert_eq!(from_only, vec![d.clone(), c.clone(), b.clone()]);
            let to_only = ids_in(&s, None, Some("2026-05-10"));
            assert!(to_only.contains(&a) && to_only.contains(&c) && !to_only.contains(&d));
            // Ngay tuong lai hop le, danh sach rong (AC-68.30).
            assert!(ids_in(&s, Some("2099-01-01"), Some("2099-01-02")).is_empty());
        }
        other => panic!("tz la {other}"),
    }
}

#[test]
fn date_filter_is_half_open_by_local_calendar() {
    if std::env::var("RLT_TZ_CHILD").is_ok() {
        child_assertions();
        return;
    }
    let exe = std::env::current_exe().unwrap();
    for tz in ["America/New_York", "Europe/Lisbon", "Asia/Ho_Chi_Minh"] {
        let out = Command::new(&exe)
            .args([
                "--exact",
                "date_filter_is_half_open_by_local_calendar",
                "--nocapture",
            ])
            .env("TZ", tz)
            .env("RLT_TZ_CHILD", "1")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "TZ={tz}\n{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }
}
