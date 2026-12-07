//! N-3: nhan nguoi noi thanh pham o tang luu tru (sua tay, gop, goi y gop, mac dinh TAT). Chi dung du lieu gia.
use rlt_store::*;

const SID: &str = "11111111-1111-4111-8111-111111111111";

fn store() -> Store {
    let s = Store::open_in_memory().unwrap();
    s.create_session(&NewSession::new(SID, "Reunião", "2026-12-06T10:00:00.000Z", "pt-PT"))
        .unwrap();
    s
}

fn spk(key: &str, epoch: i64, label: &str, ordinal: i64) -> NewSessionSpeaker {
    NewSessionSpeaker {
        session_id: SID.into(),
        speaker_key: key.into(),
        stream_tag: "mix".into(),
        stream_epoch: epoch,
        soniox_label: label.into(),
        ordinal,
    }
}

fn add_line(s: &Store, seq: i64, key: Option<&str>, guess: u8) -> i64 {
    let l = NewCaptionLine::speech(SID, seq, "system", seq * 1000, "en", "hello", Some("olá"), "pt-PT")
        .with_speaker(key.map(Into::into), None)
        .with_guess(guess);
    s.insert_caption_line(&l).unwrap()
}

fn with_two() -> Store {
    let s = store();
    s.insert_session_speaker(&spk("mix:0:1", 0, "1", 1)).unwrap();
    s.insert_session_speaker(&spk("mix:0:2", 0, "2", 2)).unwrap();
    s
}

#[test]
fn mac_dinh_tat_cho_cai_moi_va_hang_duy_nhat_la_false() {
    const { assert!(!SPEAKER_LABELS_DEFAULT_ON, "chua do thi chua bat mac dinh (AC-N3-01.1)") };
    let s = Store::open_in_memory().unwrap();
    assert!(!s.speaker_labels_default().unwrap());
}

#[test]
fn nhanh_bat_cua_hang_so_chi_tac_dong_len_cai_moi() {
    // Nhanh "bat": cai moi nhan gia tri bat, va khong can thong bao nang cap.
    let on = Store::open_in_memory_with_speaker_default(true).unwrap();
    assert!(on.speaker_labels_default().unwrap());
    assert!(!on.speaker_notice_pending(true).unwrap());
    // Nhanh "tat".
    let off = Store::open_in_memory_with_speaker_default(false).unwrap();
    assert!(!off.speaker_labels_default().unwrap());
    // Cong tat cua phien dang mo van la ban chup (AC-N3-01.5): phien moi tao tu NewSession::new luon la false.
    assert!(!NewSession::new(SID, "t", "2026-12-06T10:00:00.000Z", "en").speaker_labels);
}

fn db_cu_user_version_22(path: &std::path::Path) {
    // Dung DB o user_version 22 bang chinh schema nhung (cac khoi 10..22), roi mo bang Store de len 23.
    let mut conn = rusqlite::Connection::open(path).unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    let sql: String = migrations(SCHEMA_SQL)
        .unwrap()
        .into_iter()
        .filter(|(n, _)| *n <= 22)
        .map(|(n, body)| format!("-- @@MIGRATION {n} BEGIN\n{body}-- @@MIGRATION {n} END\n"))
        .collect();
    migrate_with_schema(&mut conn, &sql).unwrap();
    let v: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
    assert_eq!(v, 22);
}

#[test]
fn nang_cap_tu_22_len_23_giu_cong_tat_tat_va_hien_thong_bao_dung_mot_lan() {
    let dir = std::env::temp_dir().join(format!("rlt-n3-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("rlt.db");
    let _ = std::fs::remove_file(&path);
    db_cu_user_version_22(&path);

    // May cu: nguoi dung chua tung bat. Nang cap len 23.
    let s = Store::open(&path).unwrap();
    assert_eq!(s.user_version().unwrap(), 24);
    assert!(!s.speaker_labels_default().unwrap(), "KHONG duoc tu bat cho nguoi dung cu (AC-N3-01.2)");
    // Ban hien tai (hang so false): khong bao gio hien thong bao.
    assert!(!s.speaker_notice_pending(SPEAKER_LABELS_DEFAULT_ON).unwrap());
    // Ban gia dinh co bat mac dinh: hien dung mot lan, bam "Bat" hay "De tat" deu khong hien lai.
    assert!(s.speaker_notice_pending(true).unwrap());
    s.set_speaker_notice_seen(true).unwrap();
    assert!(!s.speaker_notice_pending(true).unwrap());
    drop(s);
    let again = Store::open(&path).unwrap();
    assert!(!again.speaker_notice_pending(true).unwrap(), "mo app lan 2 khong hien lai");
    assert!(!again.speaker_labels_default().unwrap());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn sua_tay_giu_nhan_goc_va_nhan_tay_thang() {
    let s = with_two();
    let id = add_line(&s, 1, Some("mix:0:1"), 0);
    let prev = s
        .apply_manual_speakers(SID, &[(id, Some("mix:0:2".into()))])
        .unwrap();
    assert_eq!(prev, vec![(id, None)]);
    let l = s.get_caption_line(id).unwrap().unwrap();
    assert_eq!(l.speaker_key.as_deref(), Some("mix:0:1"), "nhan goc giu nguyen (AC-N3-04.2)");
    assert_eq!(l.speaker_key_manual.as_deref(), Some("mix:0:2"));
    let r = s.speaker_resolver(SID).unwrap();
    assert_eq!(r.effective_line(&l).as_deref(), Some("mix:0:2"));
    // Hoan tac bang gia tri truoc do.
    s.apply_manual_speakers(SID, &prev).unwrap();
    let l = s.get_caption_line(id).unwrap().unwrap();
    assert_eq!(l.speaker_key_manual, None);
    assert_eq!(r.effective_line(&l).as_deref(), Some("mix:0:1"));
}

#[test]
fn sua_tay_khoa_la_bi_tu_choi_va_khong_doi_gi() {
    let s = with_two();
    let a = add_line(&s, 1, Some("mix:0:1"), 0);
    let b = add_line(&s, 2, Some("mix:0:1"), 0);
    let e = s
        .apply_manual_speakers(SID, &[(a, Some("mix:0:2".into())), (b, Some("mix:0:99".into()))])
        .unwrap_err();
    assert!(e.to_string().contains("speaker_key_unknown"), "{e}");
    // Transaction: dong a cung khong doi.
    assert_eq!(s.get_caption_line(a).unwrap().unwrap().speaker_key_manual, None);
}

#[test]
fn nguoi_noi_moi_khong_trung_nhan_soniox_va_van_trong_danh_sach() {
    let s = with_two();
    let k1 = s.create_manual_speaker(SID).unwrap();
    let k2 = s.create_manual_speaker(SID).unwrap();
    assert_ne!(k1, k2);
    assert!(k1.starts_with("mix:0:m"));
    let l = s.list_session_speakers(SID).unwrap();
    assert_eq!(l.len(), 4);
    assert_eq!(l.last().unwrap().ordinal, 4);
    // Nguoi moi con 0 dong van o trong danh sach den het phien (AC-N3-04.7).
    let id = add_line(&s, 1, Some("mix:0:1"), 0);
    s.apply_manual_speakers(SID, &[(id, Some(k1.clone()))]).unwrap();
    s.apply_manual_speakers(SID, &[(id, None)]).unwrap();
    assert_eq!(s.list_session_speakers(SID).unwrap().len(), 4);
}

#[test]
fn doi_cac_dong_sau_cung_khoa_goc_dung_o_khoa_goc_khac() {
    let s = with_two();
    let ids: Vec<i64> = (1..=5).map(|i| add_line(&s, i, Some("mix:0:1"), 0)).collect();
    let y = add_line(&s, 6, Some("mix:0:2"), 0);
    let after = add_line(&s, 7, Some("mix:0:1"), 0);
    assert_eq!(s.following_same_speaker_ids(SID, ids[0]).unwrap(), ids);
    // Bam o dong 3: chi dong 3..5.
    assert_eq!(s.following_same_speaker_ids(SID, ids[2]).unwrap(), ids[2..].to_vec());
    let changes: Vec<_> = s
        .following_same_speaker_ids(SID, ids[0])
        .unwrap()
        .into_iter()
        .map(|i| (i, Some("mix:0:2".to_string())))
        .collect();
    s.apply_manual_speakers(SID, &changes).unwrap();
    assert_eq!(s.get_caption_line(y).unwrap().unwrap().speaker_key_manual, None);
    assert_eq!(s.get_caption_line(after).unwrap().unwrap().speaker_key_manual, None);
    assert_eq!(s.speaker_counters(SID).unwrap().edited_lines, 5);
}

#[test]
fn gop_theo_chuoi_va_tu_choi_vong() {
    let s = with_two();
    s.insert_session_speaker(&spk("mix:0:3", 0, "3", 3)).unwrap();
    let l1 = add_line(&s, 1, Some("mix:0:1"), 0);
    s.merge_speaker(SID, "mix:0:1", "mix:0:2").unwrap();
    let r = s.speaker_resolver(SID).unwrap();
    assert_eq!(r.effective_line(&s.get_caption_line(l1).unwrap().unwrap()).as_deref(), Some("mix:0:2"));
    // A vao B roi B vao C: A cung hien nhu C (AC-N3-05.4).
    s.merge_speaker(SID, "mix:0:2", "mix:0:3").unwrap();
    let r = s.speaker_resolver(SID).unwrap();
    assert_eq!(r.follow("mix:0:1"), "mix:0:3");
    // Vong: C vao A (A->B->C) bi tu choi, khong doi gi.
    let e = s.merge_speaker(SID, "mix:0:3", "mix:0:1").unwrap_err();
    assert!(matches!(e, StoreError::Speaker("speaker_merge_cycle")), "{e}");
    let e = s.merge_speaker(SID, "mix:0:2", "mix:0:1").unwrap_err();
    assert!(matches!(e, StoreError::Speaker("speaker_merge_cycle")), "{e}");
    assert!(matches!(
        s.merge_speaker(SID, "mix:0:1", "mix:0:1").unwrap_err(),
        StoreError::Speaker("speaker_merge_self")
    ));
    assert!(matches!(
        s.merge_speaker(SID, "mix:0:1", "mix:0:9").unwrap_err(),
        StoreError::Speaker("speaker_unknown")
    ));
    // Tach lai: A ve lai la A, du lieu goc khong doi.
    s.unmerge_speaker(SID, "mix:0:1").unwrap();
    let r = s.speaker_resolver(SID).unwrap();
    assert_eq!(r.follow("mix:0:1"), "mix:0:1");
    assert_eq!(r.follow("mix:0:2"), "mix:0:3");
    assert_eq!(s.get_caption_line(l1).unwrap().unwrap().speaker_key.as_deref(), Some("mix:0:1"));
}

#[test]
fn bo_giai_khong_treo_khi_du_lieu_co_vong() {
    // Phong du lieu hong: hai hang tro vao nhau. Khong duoc lap vo han.
    let mk = |k: &str, to: &str| SessionSpeaker {
        session_id: SID.into(),
        speaker_key: k.into(),
        stream_tag: "mix".into(),
        stream_epoch: 0,
        soniox_label: "1".into(),
        ordinal: 1,
        display_name: None,
        merged_into_key: Some(to.into()),
    };
    let r = SpeakerResolver::new(&[mk("a", "b"), mk("b", "a")]);
    let out = r.follow("a");
    assert!(out == "a" || out == "b");
}

#[test]
fn goi_y_gop_chi_cho_nhan_moi_sau_noi_lai_va_nho_cap_da_bam_no() {
    let s = store();
    s.insert_session_speaker(&spk("mix:0:1", 0, "1", 1)).unwrap();
    s.insert_session_speaker(&spk("mix:0:2", 0, "2", 2)).unwrap();
    assert!(s.suggest_speaker_merges(SID).unwrap().is_empty(), "chua noi lai: khong goi y");
    s.insert_session_speaker(&spk("mix:1:1", 1, "1", 3)).unwrap();
    let sug = s.suggest_speaker_merges(SID).unwrap();
    assert_eq!(
        sug,
        vec![
            ("mix:0:1".to_string(), "mix:1:1".to_string()),
            ("mix:0:2".to_string(), "mix:1:1".to_string())
        ]
    );
    // "No" cho mot cap: khong goi y lai cap do, bat ke chieu.
    s.decline_speaker_merge(SID, "mix:1:1", "mix:0:1").unwrap();
    s.decline_speaker_merge(SID, "mix:0:1", "mix:1:1").unwrap();
    assert!(s.is_speaker_merge_declined(SID, "mix:0:1", "mix:1:1").unwrap());
    let sug = s.suggest_speaker_merges(SID).unwrap();
    assert_eq!(sug, vec![("mix:0:2".to_string(), "mix:1:1".to_string())]);
    // Da gop thi het goi y.
    s.merge_speaker(SID, "mix:1:1", "mix:0:2").unwrap();
    assert!(s.suggest_speaker_merges(SID).unwrap().is_empty());
}

#[test]
fn dau_doan_va_dau_da_sua_khong_di_cung_nhau() {
    let s = with_two();
    let id = add_line(&s, 1, Some("mix:0:1"), SPEAKER_GUESS_SHORT | SPEAKER_GUESS_MINORITY);
    let l = s.get_caption_line(id).unwrap().unwrap();
    assert_eq!(l.speaker_guess, 5);
    assert!(line_is_guess(&l));
    s.apply_manual_speakers(SID, &[(id, Some("mix:0:2".into()))]).unwrap();
    let l = s.get_caption_line(id).unwrap().unwrap();
    assert!(!line_is_guess(&l), "dong da sua khong bao gio hien dau doan (AC-N3-04.5)");
    assert_eq!(l.speaker_guess, 5, "ly do goc van duoc giu de do chat luong");
}

#[test]
fn bo_dem_cuc_bo_chi_la_so() {
    let s = with_two();
    let a = add_line(&s, 1, Some("mix:0:1"), 0);
    add_line(&s, 2, Some("mix:0:2"), 0);
    let g = NewCaptionLine::speech(SID, 3, "system", 3000, "en", "x", None, "pt-PT");
    s.insert_caption_line(&g).unwrap(); // dong khong nhan
    s.apply_manual_speakers(SID, &[(a, Some("mix:0:2".into()))]).unwrap();
    s.merge_speaker(SID, "mix:0:1", "mix:0:2").unwrap();
    assert_eq!(
        s.speaker_counters(SID).unwrap(),
        SpeakerCounters { labeled_lines: 2, edited_lines: 1, speakers: 2, merged: 1 }
    );
}

#[test]
fn xoa_phien_xoa_ten_nhan_tay_gop_va_cap_tu_choi() {
    let s = with_two();
    let id = add_line(&s, 1, Some("mix:0:1"), 0);
    s.rename_session_speaker(SID, "mix:0:1", Some("Ana Ferreira")).unwrap();
    s.apply_manual_speakers(SID, &[(id, Some("mix:0:2".into()))]).unwrap();
    s.merge_speaker(SID, "mix:0:1", "mix:0:2").unwrap();
    s.decline_speaker_merge(SID, "mix:0:1", "mix:0:2").unwrap();
    s.delete_session(SID).unwrap();
    let c = s.conn();
    for t in ["session_speakers", "speaker_merge_declined", "caption_lines"] {
        let n: i64 = c.query_row(&format!("SELECT count(*) FROM {t}"), [], |r| r.get(0)).unwrap();
        assert_eq!(n, 0, "{t} phai rong sau khi xoa phien (AC-N3-07.1)");
    }
}

#[test]
fn schema_khong_co_cot_mau_giong() {
    // AC-N3-07.5: khong cot nao luu mau giong hay vector dac trung.
    let s = Store::open_in_memory().unwrap();
    let mut st = s.conn().prepare("SELECT name FROM sqlite_master WHERE type = 'table'").unwrap();
    let tables: Vec<String> = st.query_map([], |r| r.get(0)).unwrap().map(|r| r.unwrap()).collect();
    for t in tables {
        let mut ci = s.conn().prepare(&format!("PRAGMA table_info('{t}')")).unwrap();
        let cols: Vec<String> = ci.query_map([], |r| r.get(1)).unwrap().map(|r| r.unwrap()).collect();
        for c in cols {
            let c = c.to_lowercase();
            assert!(
                !(c.contains("voice") || c.contains("embedding") || c.contains("voiceprint") || c.contains("biometric")),
                "cot {t}.{c} nghi luu mau giong"
            );
        }
    }
}

#[test]
fn bien_ban_thanh_cu_khi_doi_ten_sua_nhan_hoac_gop_va_khong_cu_khi_chua_doi() {
    let s = with_two();
    let l = add_line(&s, 1, Some("mix:0:1"), 0);
    let pause = || std::thread::sleep(std::time::Duration::from_millis(15));
    // chua co bien ban: khong cu
    assert!(!s.minutes_speaker_stale(SID, "en").unwrap());
    s.put_minutes_draft(SID, "en", "{}", None, None).unwrap();
    assert!(!s.minutes_speaker_stale(SID, "en").unwrap(), "chua doi nhan nao");
    pause();
    s.rename_session_speaker(SID, "mix:0:1", Some("Ana")).unwrap();
    assert!(s.minutes_speaker_stale(SID, "en").unwrap(), "doi ten");
    // luu lai bien ban => het cu
    pause();
    s.save_minutes(SID, "en", "{}").unwrap();
    assert!(!s.minutes_speaker_stale(SID, "en").unwrap());
    pause();
    s.apply_manual_speakers(SID, &[(l, Some("mix:0:2".into()))]).unwrap();
    assert!(s.minutes_speaker_stale(SID, "en").unwrap(), "sua nhan");
    pause();
    s.save_minutes(SID, "en", "{}").unwrap();
    pause();
    s.merge_speaker(SID, "mix:0:1", "mix:0:2").unwrap();
    assert!(s.minutes_speaker_stale(SID, "en").unwrap(), "gop");
}
