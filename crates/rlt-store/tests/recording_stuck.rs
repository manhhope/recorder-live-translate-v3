//! Phien `recording` ket sau khi app chet (crash, tat nguon, kill tien trinh): chi muc
//! `uq_sessions_one_recording` chan moi phien moi. Bo nay tai hien loi roi kiem tra cach sua.
use rlt_store::*;

const OLD: &str = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
const NEW: &str = "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb";
const START: &str = "2026-12-01T08:00:00.000Z";

fn tmp_db(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("rlt-stuck-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("rlt.db")
}

/// Mo DB tren dia, tao phien cu o trang thai `recording` roi dong (giong app chet giua phien).
fn db_with_stuck_session(name: &str) -> std::path::PathBuf {
    let path = tmp_db(name);
    let s = Store::open(&path).unwrap();
    s.create_session(&NewSession::new(OLD, "Phien cu", START, "vi"))
        .unwrap();
    path
}

fn session_row(s: &Store, id: &str) -> (String, Option<String>, Option<i64>) {
    s.conn()
        .query_row(
            "SELECT status, ended_at, duration_ms FROM sessions WHERE session_id = ?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap()
}

fn add_audio_file(s: &Store, id: &str, start_ms: i64) {
    s.conn()
        .execute(
            "INSERT INTO session_audio_files (session_id, part_no, source_mix, audio_format, file_path,
                start_offset_ms, byte_size, file_status, created_at, updated_at)
             VALUES (?1, 1, 'mixed', 'wav', 'sessions/' || ?1 || '/audio/part-1.wav', ?2, 4096, 'recording',
                     '2026-12-01T08:00:00.000Z', '2026-12-01T08:00:00.000Z')",
            rusqlite::params![id, start_ms],
        )
        .unwrap();
}

/// TAI HIEN: khong chay phuc hoi, phien cu `recording` chan phien moi bang loi UNIQUE ve sessions.status.
#[test]
fn tai_hien_phien_ket_chan_phien_moi() {
    let path = db_with_stuck_session("repro");
    let s = Store::open(&path).unwrap();
    let raw = s
        .conn()
        .execute(
            "INSERT INTO sessions (session_id, title, started_at, target_lang, created_at, updated_at)
             VALUES (?1, 'moi', '2026-12-02T08:00:00.000Z', 'vi', '2026-12-02T08:00:00.000Z', '2026-12-02T08:00:00.000Z')",
            [NEW],
        )
        .unwrap_err();
    println!("TAI HIEN (sqlite tho): {raw}");
    assert!(raw
        .to_string()
        .contains("UNIQUE constraint failed: sessions.status"));
}

/// Loi tu `create_session` phai la loi co ten, khong phai chuoi sqlite tho.
#[test]
fn bat_dau_phien_moi_khi_con_phien_ket_tra_loi_ro_rang() {
    let path = db_with_stuck_session("clear-error");
    let s = Store::open(&path).unwrap();
    let e = s
        .create_session(&NewSession::new(
            NEW,
            "moi",
            "2026-12-02T08:00:00.000Z",
            "vi",
        ))
        .unwrap_err();
    println!("create_session -> {e}");
    assert!(matches!(e, StoreError::RecordingExists), "{e:?}");
    assert!(!e.to_string().contains("UNIQUE constraint"));
}

/// 1. Khong co phien ket: khong doi gi.
#[test]
fn khong_co_phien_ket_thi_khong_doi_gi() {
    let s = Store::open_in_memory().unwrap();
    s.create_session(&NewSession::new(OLD, "Da dung", START, "vi"))
        .unwrap();
    s.finish_session(OLD, "stopped", "2026-12-01T08:10:00.000Z", 600_000)
        .unwrap();
    let r = s.recover_interrupted_sessions().unwrap();
    assert_eq!(r, RecoveryReport::default());
    assert_eq!(
        session_row(&s, OLD),
        (
            "stopped".into(),
            Some("2026-12-01T08:10:00.000Z".into()),
            Some(600_000)
        )
    );
    // van tao duoc phien moi
    s.create_session(&NewSession::new(
        NEW,
        "moi",
        "2026-12-02T08:00:00.000Z",
        "vi",
    ))
    .unwrap();
}

/// 2. Mot phien ket: thanh `interrupted`, co `ended_at`, giu nguyen dong bien ban, mo phien moi duoc.
#[test]
fn mot_phien_ket_duoc_chuyen_interrupted_va_giu_du_lieu() {
    let path = db_with_stuck_session("one");
    let s = Store::open(&path).unwrap();
    for (seq, off) in [(1, 1_000), (2, 65_000)] {
        s.insert_caption_line(&NewCaptionLine::speech(
            OLD,
            seq,
            "system",
            off,
            "en",
            "hello",
            Some("xin chao"),
            "vi",
        ))
        .unwrap();
    }
    let r = s.recover_interrupted_sessions().unwrap();
    println!("recover -> {r:?}");
    assert_eq!(r.sessions_recovered, 1);
    assert_eq!(r.audio_files_closed, 0);
    assert_eq!(r.session_ids, vec![OLD.to_string()]);
    let (status, ended, dur) = session_row(&s, OLD);
    assert_eq!(status, "interrupted");
    // moc cuoi = dong cuoi (offset 65 000 ms) -> ended_at = started_at + 65 s
    assert_eq!(dur, Some(65_000));
    assert_eq!(ended.as_deref(), Some("2026-12-01T08:01:05.000Z"));
    assert_eq!(
        s.list_caption_lines(OLD).unwrap().len(),
        2,
        "khong mat dong nao"
    );
    assert_eq!(s.get_session(OLD).unwrap().unwrap().title, "Phien cu");
    s.create_session(&NewSession::new(
        NEW,
        "moi",
        "2026-12-02T08:00:00.000Z",
        "vi",
    ))
    .unwrap();
}

/// 3. Phien ket kem file audio dang ghi: file duoc dong (truncated), khong xoa hang, khong vi pham CHECK.
#[test]
fn phien_ket_kem_audio_dang_ghi_thi_dong_ca_file() {
    let path = db_with_stuck_session("audio");
    let s = Store::open(&path).unwrap();
    s.insert_caption_line(&NewCaptionLine::speech(
        OLD,
        1,
        "system",
        90_000,
        "en",
        "hi",
        Some("chao"),
        "vi",
    ))
    .unwrap();
    add_audio_file(&s, OLD, 0);
    let r = s.recover_interrupted_sessions().unwrap();
    println!("recover -> {r:?}");
    assert_eq!(r.sessions_recovered, 1);
    assert_eq!(r.audio_files_closed, 1);
    let (st, end, dur, size, err): (String, Option<i64>, Option<i64>, i64, Option<String>) = s
        .conn()
        .query_row(
            "SELECT file_status, end_offset_ms, duration_ms, byte_size, last_error
             FROM session_audio_files WHERE session_id = ?1",
            [OLD],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .unwrap();
    assert_eq!(st, "truncated");
    assert_eq!(end, Some(90_000));
    assert_eq!(dur, Some(90_000));
    assert_eq!(size, 4096, "giu nguyen so byte da ghi");
    assert!(err.unwrap().contains("recovered_on_startup"));
    // chi muc one_recording cua audio khong con vuong, phien moi + audio moi mo duoc
    s.create_session(&NewSession::new(
        NEW,
        "moi",
        "2026-12-02T08:00:00.000Z",
        "vi",
    ))
    .unwrap();
    add_audio_file(&s, NEW, 0);
}

/// 4. Chay hai lan lien tiep (va qua mo lai app): lan hai khong lam gi them, khong ghi de moc da dat.
#[test]
fn chay_hai_lan_lien_tiep_la_idempotent() {
    let path = db_with_stuck_session("twice");
    {
        let s = Store::open(&path).unwrap();
        add_audio_file(&s, OLD, 0);
        let first = s.recover_interrupted_sessions().unwrap();
        assert_eq!(first.sessions_recovered, 1);
        assert_eq!(first.audio_files_closed, 1);
        let before = session_row(&s, OLD);
        let second = s.recover_interrupted_sessions().unwrap();
        assert_eq!(second, RecoveryReport::default());
        assert_eq!(session_row(&s, OLD), before);
    }
    // mo lai file db nhu lan khoi dong ke tiep
    let s = Store::open(&path).unwrap();
    assert_eq!(
        s.recover_interrupted_sessions().unwrap(),
        RecoveryReport::default()
    );
    assert_eq!(session_row(&s, OLD).0, "interrupted");
}
