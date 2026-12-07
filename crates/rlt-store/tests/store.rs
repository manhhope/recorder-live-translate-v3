use rlt_store::*;

const SID: &str = "11111111-1111-4111-8111-111111111111";
const SID2: &str = "22222222-2222-4222-8222-222222222222";

fn store_with_session() -> Store {
    let s = Store::open_in_memory().unwrap();
    s.create_session(&NewSession::new(
        SID,
        "Reunião semanal",
        "2026-11-14T10:00:00.000Z",
        "pt-PT",
    ))
    .unwrap();
    s
}

fn line(seq: i64, src: &str, tr: Option<&str>) -> NewCaptionLine {
    NewCaptionLine::speech(SID, seq, "system", seq * 1000, "en", src, tr, "pt-PT")
}

#[test]
fn migration_ap_dung_dung_mot_lan_va_bang_ton_tai() {
    let s = Store::open_in_memory().unwrap();
    assert_eq!(s.user_version().unwrap(), 25);
    let n: i64 = s
        .conn()
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE name IN ('sessions','caption_lines','caption_lines_fts','screen_captures','highlights')",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(n, 5);
    let m = migrations(SCHEMA_SQL).unwrap();
    assert_eq!(
        m.iter().map(|x| x.0).collect::<Vec<_>>(),
        [10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25]
    );
}

fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn schema_nhung_giong_het_file_duy_nhat_o_docs() {
    let text = std::fs::read_to_string(repo_root().join("docs/schema-v3.sql")).unwrap();
    assert_eq!(
        text, SCHEMA_SQL,
        "SCHEMA_SQL lech docs/schema-v3.sql (can bien dich lai)"
    );
}

fn find_schema_copies(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().into_owned();
        if p.is_dir() {
            if !matches!(
                name.as_str(),
                "target" | "node_modules" | ".git" | "dist" | "obj"
            ) {
                find_schema_copies(&p, out);
            }
        } else if name == "schema-v3.sql" {
            out.push(p);
        }
    }
}

#[test]
fn chi_con_mot_file_schema_v3_trong_repo() {
    let root = repo_root().canonicalize().unwrap();
    let mut found = Vec::new();
    find_schema_copies(&root, &mut found);
    let want = root.join("docs/schema-v3.sql");
    assert_eq!(
        found,
        vec![want],
        "phai co dung mot schema-v3.sql, tim thay: {found:?}"
    );
}

#[test]
fn file_db_bat_wal_va_foreign_keys_va_mo_lai_khong_chay_lai_migration() {
    let dir = std::env::temp_dir().join(format!("rlt-store-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("app.db");
    {
        let s = Store::open(&path).unwrap();
        let mode: String = s
            .conn()
            .query_row("PRAGMA journal_mode", [], |r| r.get(0))
            .unwrap();
        assert_eq!(mode.to_lowercase(), "wal");
        let fk: i64 = s
            .conn()
            .query_row("PRAGMA foreign_keys", [], |r| r.get(0))
            .unwrap();
        assert_eq!(fk, 1);
        s.create_session(&NewSession::new(
            SID,
            "Phiên 1",
            "2026-11-14T10:00:00.000Z",
            "pt-PT",
        ))
        .unwrap();
    }
    let s = Store::open(&path).unwrap();
    assert_eq!(s.user_version().unwrap(), 25);
    assert!(s.get_session(SID).unwrap().is_some());
    let n: i64 = s
        .conn()
        .query_row("SELECT count(*) FROM schema_migrations", [], |r| r.get(0))
        .unwrap();
    assert_eq!(
        n, 16,
        "moi migration (10 den 25) ghi dung mot dong, mo lai khong chay lai"
    );
    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn tao_doc_phien_va_danh_sach_moi_nhat_truoc() {
    let s = store_with_session();
    s.create_session(&NewSession::new(
        SID2,
        "Phiên 2",
        "2026-11-14T11:00:00.000Z",
        "en",
    ))
    .unwrap_err();
    // phien 1 dang recording, chi duoc mot phien recording: dung phien 1 roi tao phien 2
    s.finish_session(SID, "stopped", "2026-11-14T10:30:00.000Z", 1_800_000)
        .unwrap();
    s.create_session(&NewSession::new(
        SID2,
        "Phiên 2",
        "2026-11-14T11:00:00.000Z",
        "en",
    ))
    .unwrap();
    let got = s.get_session(SID).unwrap().unwrap();
    assert_eq!(got.title, "Reunião semanal");
    assert_eq!(got.status, "stopped");
    assert_eq!(got.duration_ms, Some(1_800_000));
    let list = s.list_sessions(10, 0).unwrap();
    assert_eq!(
        list.iter()
            .map(|x| x.session_id.as_str())
            .collect::<Vec<_>>(),
        [SID2, SID]
    );
    assert!(s
        .get_session("33333333-3333-4333-8333-333333333333")
        .unwrap()
        .is_none());
}

#[test]
fn moi_doan_la_mot_hang_rieng_va_doc_lai_dung_thu_tu() {
    let s = store_with_session();
    for i in (1..=5).rev() {
        s.insert_caption_line(&line(i, &format!("line number {i}"), None))
            .unwrap();
    }
    assert_eq!(s.count_caption_lines(SID).unwrap(), 5);
    let rows: i64 = s
        .conn()
        .query_row(
            "SELECT count(*) FROM caption_lines WHERE session_id = ?1",
            [SID],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(rows, 5);
    let lines = s.list_caption_lines(SID).unwrap();
    assert_eq!(
        lines.iter().map(|l| l.seq).collect::<Vec<_>>(),
        [1, 2, 3, 4, 5]
    );
    // chua dich -> pending (trigger cua schema)
    assert_eq!(lines[0].translation_status.as_deref(), Some("pending"));
    // sessions khong co cot chua ca bien ban
    let cols: Vec<String> = s
        .conn()
        .prepare("SELECT name FROM pragma_table_info('sessions')")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<std::result::Result<_, rusqlite::Error>>()
        .unwrap();
    assert!(!cols
        .iter()
        .any(|c| c.contains("segments") || c.contains("transcript")));
}

#[test]
fn khoa_ngoai_tu_choi_dong_mo_coi_va_cascade_khi_xoa_phien() {
    let s = store_with_session();
    let orphan = NewCaptionLine::speech(
        "99999999-9999-4999-8999-999999999999",
        1,
        "mic",
        0,
        "en",
        "hi",
        None,
        "pt-PT",
    );
    let err = s.insert_caption_line(&orphan).unwrap_err();
    assert!(
        err.to_string().to_lowercase().contains("foreign key"),
        "{err}"
    );

    let id = s
        .insert_caption_line(&line(1, "hello world", None))
        .unwrap();
    s.add_line_note(SID, id, "nota").unwrap();
    assert!(s.delete_session(SID).unwrap());
    assert_eq!(s.count_caption_lines(SID).unwrap(), 0);
    let h: i64 = s
        .conn()
        .query_row("SELECT count(*) FROM highlights", [], |r| r.get(0))
        .unwrap();
    assert_eq!(h, 0);
    // FTS cung sach sau cascade
    assert!(s
        .search_caption_lines("hello", None, 10)
        .unwrap()
        .is_empty());
}

#[test]
fn rang_buoc_check_tu_choi_du_lieu_sai() {
    let s = store_with_session();
    let mut bad = line(1, "x", None);
    bad.seq = 0;
    assert!(s.insert_caption_line(&bad).is_err());
    let mut dup = line(1, "a", None);
    s.insert_caption_line(&dup).unwrap();
    dup.source_text = Some("b".into());
    assert!(
        s.insert_caption_line(&dup).is_err(),
        "seq trung phai bi tu choi"
    );
}

#[test]
fn fts_tra_dung_ket_qua_va_theo_doi_cap_nhat_xoa() {
    let s = store_with_session();
    let a = s
        .insert_caption_line(&line(
            1,
            "the budget meeting starts now",
            Some("a reunião do orçamento começa"),
        ))
        .unwrap();
    s.insert_caption_line(&line(2, "lunch is ready", None))
        .unwrap();
    s.insert_caption_line(&line(3, "budget approved", None))
        .unwrap();

    let hits = s.search_caption_lines("budget", Some(SID), 10).unwrap();
    assert_eq!(hits.len(), 2);
    assert!(hits
        .iter()
        .all(|h| h.snippet.contains("[budget]") || h.snippet.contains("[orçamento]")));
    assert!(s
        .search_caption_lines("zebra", None, 10)
        .unwrap()
        .is_empty());
    // ky tu dac biet cua cu phap FTS khong gay loi
    assert!(s.search_caption_lines("budget\" OR (", None, 10).is_ok());
    assert!(s.search_caption_lines("   ", None, 10).unwrap().is_empty());

    // cap nhat ban dich -> FTS cap nhat
    assert!(s
        .search_caption_lines("traduzido", None, 10)
        .unwrap()
        .is_empty());
    s.set_translation(a, "texto traduzido").unwrap();
    assert_eq!(
        s.search_caption_lines("traduzido", None, 10).unwrap().len(),
        1
    );
    assert_eq!(
        s.get_caption_line(a)
            .unwrap()
            .unwrap()
            .translation_status
            .as_deref(),
        Some("final")
    );

    // loc theo phien
    assert!(s
        .search_caption_lines("budget", Some(SID2), 10)
        .unwrap()
        .is_empty());
}

#[test]
fn tieng_bo_dao_nha_co_dau_luu_va_tim_dung() {
    let s = store_with_session();
    let id = s
        .insert_caption_line(&line(
            1,
            "the meeting about the action plan",
            Some("A reunião sobre o plano de ação, avaliação e coração"),
        ))
        .unwrap();
    s.insert_caption_line(&line(2, "unrelated text", Some("outra frase sem relação")))
        .unwrap();

    // luu nguyen van co dau
    let got = s.get_caption_line(id).unwrap().unwrap();
    assert_eq!(
        got.translated_text.as_deref(),
        Some("A reunião sobre o plano de ação, avaliação e coração")
    );

    // go co dau va khong dau deu ra
    for q in [
        "reunião",
        "reuniao",
        "REUNIÃO",
        "ação",
        "acao",
        "avaliação",
        "avaliacao",
        "coracao",
    ] {
        let hits = s.search_caption_lines(q, None, 10).unwrap();
        assert_eq!(hits.len(), 1, "truy van {q:?}");
        assert_eq!(hits[0].caption_line_id, id, "truy van {q:?}");
    }
    // "relação" nam o dong 2, khong lan sang dong 1
    let hits = s.search_caption_lines("relacao", None, 10).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].seq, 2);
    // ten phien tieng Bo Dao Nha cung giu nguyen
    assert_eq!(
        s.get_session(SID).unwrap().unwrap().title,
        "Reunião semanal"
    );
}

fn capture(offset: i64, name: &str, note: Option<&str>) -> NewScreenCapture {
    NewScreenCapture {
        session_id: SID.into(),
        offset_ms: offset,
        file_path: format!("sessions/{SID}/captures/{name}.png"),
        image_sha256: "a".repeat(64),
        width_px: 640,
        height_px: 480,
        byte_size: 12_345,
        note: note.map(Into::into),
    }
}

#[test]
fn anh_chup_va_ghi_chu_tao_doc_tim() {
    let s = store_with_session();
    let line_id = s
        .insert_caption_line(&line(1, "see the slide", None))
        .unwrap();
    let c1 = s
        .add_screen_capture(&capture(5000, "c1", Some("gráfico de produção")))
        .unwrap();
    s.add_screen_capture(&capture(1000, "c0", None)).unwrap();

    let caps = s.list_screen_captures(SID).unwrap();
    assert_eq!(caps.len(), 2);
    assert_eq!(caps[0].offset_ms, 1000);
    assert!(!caps[1].is_attached);
    s.set_capture_attached(c1, true).unwrap();
    assert!(s.list_screen_captures(SID).unwrap()[1].is_attached);
    s.set_capture_attached(c1, false).unwrap();

    s.add_line_note(SID, line_id, "lembrar a decisão de segunda-feira")
        .unwrap();
    s.add_capture_note(SID, c1, "ver o orçamento no slide")
        .unwrap();
    let hl = s.list_highlights(SID).unwrap();
    assert_eq!(hl.len(), 2);
    assert_eq!(hl[0].caption_line_id, Some(line_id));
    assert_eq!(hl[1].screen_capture_id, Some(c1));

    let found = s.search_notes("decisao", 10).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].caption_line_id, Some(line_id));
    assert_eq!(s.search_notes("orcamento", 10).unwrap().len(), 1);
}

#[test]
fn anh_chup_ton_trong_khoa_ngoai_va_rang_buoc() {
    let s = store_with_session();
    let mut orphan = capture(0, "x", None);
    orphan.session_id = SID2.into();
    orphan.file_path = format!("sessions/{SID2}/captures/x.png");
    assert!(s.add_screen_capture(&orphan).is_err());
    let mut small = capture(0, "s", None);
    small.width_px = 10;
    assert!(s.add_screen_capture(&small).is_err());
    let mut wrong_path = capture(0, "p", None);
    wrong_path.file_path = "other/p.png".into();
    assert!(s.add_screen_capture(&wrong_path).is_err());
    // danh dau cho dong khong ton tai bi tu choi
    assert!(s.add_line_note(SID, 424242, "n").is_err());
}

// ---------------- Quick Translate (ADR-11, AC-31.3, AC-31.7) ----------------

fn qt(origin: &str, n: usize) -> NewQuickTranslation {
    NewQuickTranslation {
        origin: origin.into(),
        source_text: format!("nguon {n}"),
        translated_text: format!("dich {n}"),
        source_lang: Some("en".into()),
        detected_lang: None,
        target_lang: "pt-PT".into(),
    }
}

#[test]
fn quick_them_va_liet_ke_moi_nhat_truoc_khong_lan_vao_bien_ban() {
    let s = store_with_session();
    for n in 1..=3 {
        s.add_quick_translation(&qt("quick_translate", n)).unwrap();
    }
    let l = s.list_quick_translations(10).unwrap();
    assert_eq!(l.len(), 3);
    assert_eq!(l[0].source_text, "nguon 3");
    assert_eq!(l[2].source_text, "nguon 1");
    // AC-31.7: 0 muc Quick Translate trong bien ban.
    assert_eq!(s.list_sessions(10, 0).unwrap().len(), 1);
    let n: i64 = s
        .conn()
        .query_row("SELECT count(*) FROM caption_lines", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 0);
}

#[test]
fn quick_giu_toi_da_50_muc_gan_nhat_moi_origin() {
    let s = Store::open_in_memory().unwrap();
    for n in 1..=60 {
        s.add_quick_translation(&qt("quick_translate", n)).unwrap();
    }
    s.add_quick_translation(&qt("inline_translate", 1)).unwrap();
    let l = s.list_quick_translations(500).unwrap();
    let quick: Vec<_> = l.iter().filter(|x| x.origin == "quick_translate").collect();
    assert_eq!(quick.len(), 50);
    assert_eq!(quick[0].source_text, "nguon 60");
    assert_eq!(
        quick[49].source_text, "nguon 11",
        "10 muc cu nhat phai bi xoa"
    );
    assert_eq!(
        l.iter().filter(|x| x.origin == "inline_translate").count(),
        1,
        "origin khac khong bi anh huong"
    );
}

#[test]
fn quick_xoa_lich_su_va_xoa_theo_tuoi() {
    let s = Store::open_in_memory().unwrap();
    s.add_quick_translation(&qt("quick_translate", 1)).unwrap();
    s.add_quick_translation(&qt("quick_translate", 2)).unwrap();
    // Gia lap muc cu 31 ngay.
    s.conn()
        .execute(
            "UPDATE quick_translations SET created_at = strftime('%Y-%m-%dT%H:%M:%fZ','now','-31 days') WHERE source_text = 'nguon 1'",
            [],
        )
        .unwrap();
    assert_eq!(
        s.purge_quick_translations_older_than_days(QUICK_MAX_AGE_DAYS)
            .unwrap(),
        1
    );
    let l = s.list_quick_translations(10).unwrap();
    assert_eq!(l.len(), 1);
    assert_eq!(l[0].source_text, "nguon 2");
    assert_eq!(s.clear_quick_translations().unwrap(), 1);
    assert!(s.list_quick_translations(10).unwrap().is_empty());
}

#[test]
fn quick_5000_ky_tu_duoc_5001_bi_tu_choi_va_origin_la_la_bi_chan() {
    let s = Store::open_in_memory().unwrap();
    let mut q = qt("quick_translate", 1);
    q.source_text = "a".repeat(QUICK_MAX_CHARS);
    s.add_quick_translation(&q).unwrap();
    q.source_text = "a".repeat(QUICK_MAX_CHARS + 1);
    assert!(s.add_quick_translation(&q).is_err());
    let mut bad = qt("khong_co", 2);
    assert!(s.add_quick_translation(&bad).is_err());
    bad.origin = "ocr_translate".into();
    assert!(s.add_quick_translation(&bad).is_ok());
}

#[test]
fn quick_debug_khong_lo_noi_dung() {
    let q = qt("quick_translate", 7);
    let d = format!("{q:?}");
    assert!(!d.contains("nguon 7") && !d.contains("dich 7"));
}

#[test]
fn dem_anh_dinh_kem_gop_theo_phien_bang_mot_truy_van() {
    let s = store_with_session();
    s.finish_session(SID, "stopped", "2026-11-14T10:30:00.000Z", 1_800_000)
        .unwrap(); // chi 1 phien duoc "recording"
    s.create_session(&NewSession::new(
        SID2,
        "Chamada",
        "2026-11-14T11:00:00.000Z",
        "pt-PT",
    ))
    .unwrap();
    let c = |sid: &str, off: i64, sha: &str| {
        let mut n = capture(off, sha, None);
        n.session_id = sid.into();
        n.file_path = format!("sessions/{sid}/captures/{sha}.png");
        s.add_screen_capture(&n).unwrap()
    };
    let a1 = c(SID, 1000, "a1");
    let a2 = c(SID, 2000, "a2");
    let _a3 = c(SID, 3000, "a3"); // khong dinh kem: khong dem
    let b1 = c(SID2, 1000, "b1");
    assert!(s.attached_capture_counts().unwrap().is_empty());

    s.set_capture_attached(a1, true).unwrap();
    s.set_capture_attached(a2, true).unwrap();
    s.set_capture_attached(b1, true).unwrap();
    let m = s.attached_capture_counts().unwrap();
    assert_eq!(m.get(SID), Some(&2));
    assert_eq!(m.get(SID2), Some(&1));
    assert_eq!(s.count_attached_captures(SID).unwrap(), 2);

    // Bo dinh kem thi so giam; phien het anh bien mat khoi map.
    s.set_capture_attached(b1, false).unwrap();
    assert_eq!(s.attached_capture_counts().unwrap().get(SID2), None);
    assert_eq!(s.count_attached_captures(SID2).unwrap(), 0);

    // Phien khong co anh nao: 0, khong loi.
    s.finish_session(SID2, "stopped", "2026-11-14T11:30:00.000Z", 1_800_000)
        .unwrap();
    s.create_session(&NewSession::new(
        "33333333-3333-4333-8333-333333333333",
        "Vazia",
        "2026-11-14T12:00:00.000Z",
        "pt-PT",
    ))
    .unwrap();
    assert_eq!(
        s.count_attached_captures("33333333-3333-4333-8333-333333333333")
            .unwrap(),
        0
    );
}

#[test]
fn nang_cap_tu_v11_len_v12_giu_nguyen_chat_cu_va_cho_phep_compat() {
    let dir = std::env::temp_dir().join(format!("rlt-mig12-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("app.db");
    {
        // DB nguoi dung cu: chi co migration 10 va 11, da co mot cuoc chat Hoi AI.
        let conn = rusqlite::Connection::open(&path).unwrap();
        for (n, body) in migrations(SCHEMA_SQL).unwrap() {
            if n <= 11 {
                conn.execute_batch(&body).unwrap();
            }
        }
        assert_eq!(
            conn.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            11
        );
        conn.execute_batch(&format!(
            "INSERT INTO sessions (session_id, title, started_at, target_lang, status, created_at, updated_at)
               VALUES ('{SID}', 'Cu', '2026-11-14T10:00:00.000Z', 'pt-PT', 'recording', 'a', 'a');
             INSERT INTO ai_conversations (session_id, provider, created_at, updated_at) VALUES ('{SID}', 'ollama', 'a', 'a');
             UPDATE settings SET ai_default_provider = 'openai';
             UPDATE ai_provider_settings SET model_name = 'gpt-x', consent_version = '1', consent_accepted_at = 'a' WHERE provider = 'openai';"
        ))
        .unwrap();
    }
    let s = Store::open(&path).unwrap();
    assert_eq!(s.user_version().unwrap(), 25);
    let c = s.conn();
    let n = |sql: &str| c.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap();
    assert_eq!(
        n("SELECT count(*) FROM ai_conversations WHERE provider = 'ollama'"),
        1,
        "chat cu con nguyen"
    );
    assert_eq!(
        n("SELECT count(*) FROM settings WHERE ai_default_provider = 'openai'"),
        1
    );
    assert_eq!(n("SELECT count(*) FROM ai_provider_settings WHERE provider = 'openai' AND model_name = 'gpt-x' AND consent_version = '1'"), 1);
    assert_eq!(
        n("SELECT count(*) FROM ai_provider_settings WHERE provider = 'compat'"),
        1,
        "co hang compat"
    );
    assert_eq!(
        n("PRAGMA foreign_keys"),
        1,
        "migration tra lai foreign_keys"
    );
    assert_eq!(n("SELECT count(*) FROM pragma_foreign_key_check"), 0);
    c.execute("INSERT INTO ai_conversations (session_id, provider, created_at, updated_at) VALUES (?1, 'compat', 'a', 'a')", [SID]).unwrap();
    c.execute("UPDATE settings SET ai_default_provider = 'compat'", [])
        .unwrap();
    c.execute("INSERT INTO ai_conversations (session_id, provider, created_at, updated_at) VALUES (?1, 'khac', 'a', 'a')", [SID]).unwrap_err();
    // xoa phien van xoa day chuyen (cascade con hoat dong sau khi dung lai bang)
    c.execute("DELETE FROM sessions WHERE session_id = ?1", [SID])
        .unwrap();
    assert_eq!(n("SELECT count(*) FROM ai_conversations"), 0);
    drop(s);
    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn auto_update_enabled_mac_dinh_bat_va_ghi_duoc() {
    let s = rlt_store::Store::open_in_memory().unwrap();
    assert!(s.auto_update_enabled().unwrap());
    s.set_auto_update_enabled(false).unwrap();
    assert!(!s.auto_update_enabled().unwrap());
    s.set_auto_update_enabled(true).unwrap();
    assert!(s.auto_update_enabled().unwrap());
}

#[test]
fn migration_13_cho_phep_claude_cli_va_codex_cli_va_giu_du_lieu_cu() {
    let s = Store::open_in_memory().unwrap();
    let c = s.conn();
    let n = |sql: &str| c.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap();
    assert_eq!(n("SELECT count(*) FROM ai_provider_settings WHERE provider IN ('claude_cli','codex_cli') AND consent_version IS NULL"), 2);
    assert_eq!(
        n("SELECT count(*) FROM ai_provider_settings"),
        7,
        "4 nha cung cap cu + 2 CLI + antigravity_cli"
    );
    c.execute("UPDATE settings SET ai_default_provider = 'claude_cli'", [])
        .unwrap();
    c.execute("UPDATE settings SET ai_default_provider = 'khac'", [])
        .unwrap_err();
    assert_eq!(n("SELECT count(*) FROM pragma_foreign_key_check"), 0);
}

#[test]
fn migration_14_cho_phep_antigravity_cli() {
    let s = Store::open_in_memory().unwrap();
    let c = s.conn();
    let n = |sql: &str| c.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap();
    assert_eq!(n("SELECT count(*) FROM ai_provider_settings WHERE provider = 'antigravity_cli' AND consent_version IS NULL"), 1);
    c.execute(
        "UPDATE settings SET ai_default_provider = 'antigravity_cli'",
        [],
    )
    .unwrap();
    c.execute("UPDATE settings SET ai_default_provider = 'khac'", [])
        .unwrap_err();
    assert_eq!(n("SELECT count(*) FROM pragma_foreign_key_check"), 0);
}

/// Nang cap tu DB that o user_version 13 (co du lieu cu) len 14: du lieu con nguyen, nha cung cap moi dung duoc.
#[test]
fn nang_cap_tu_user_version_13_giu_du_lieu_cu_va_nhan_antigravity_cli() {
    let dir =
        std::env::temp_dir().join(format!("rlt-store-up13-{}-{}", std::process::id(), line!()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let db = dir.join("v13.sqlite");
    {
        let conn = rusqlite::Connection::open(&db).unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        for (v, body) in migrations(SCHEMA_SQL)
            .unwrap()
            .into_iter()
            .filter(|(v, _)| *v <= 13)
        {
            conn.execute_batch("PRAGMA foreign_keys = OFF; PRAGMA legacy_alter_table = ON;")
                .unwrap();
            conn.execute_batch(&format!("BEGIN;\n{body}\nCOMMIT;"))
                .unwrap_or_else(|e| panic!("migration {v}: {e}"));
        }
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA legacy_alter_table = OFF;")
            .unwrap();
        assert_eq!(
            conn.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            13
        );
        conn.execute(
            "INSERT INTO sessions (session_id, title, started_at, target_lang, listen_langs, audio_source_mode, created_at, updated_at)
             VALUES (?1, 'Cu', '2026-11-14T10:00:00.000Z', 'pt-PT', '[\"en\"]', 'mixed', '2026-11-14T10:00:00.000Z', '2026-11-14T10:00:00.000Z')",
            [SID],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO ai_conversations (session_id, provider, model_name, title, created_at, updated_at)
             VALUES (?1, 'claude_cli', NULL, 'Chat cu', '2026-11-14T10:00:00.000Z', '2026-11-14T10:00:00.000Z')",
            [SID],
        )
        .unwrap();
        // m3: dong con trong ai_messages phai song qua lan dung lai bang ai_conversations o v14.
        conn.execute(
            "INSERT INTO ai_messages (ai_message_id, ai_conversation_id, session_id, role, content, message_status, created_at, completed_at)
             SELECT 1, ai_conversation_id, session_id, 'user', 'cau hoi cu', 'completed', 'x', 'x' FROM ai_conversations",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO ai_messages (ai_message_id, ai_conversation_id, session_id, role, reply_to_message_id, content, message_status, created_at, completed_at)
             SELECT 2, ai_conversation_id, session_id, 'assistant', 1, 'tra loi cu', 'completed', 'x', 'x' FROM ai_conversations",
            [],
        )
        .unwrap();
        conn.execute("UPDATE settings SET ai_default_provider = 'claude_cli'", [])
            .unwrap();
        conn.execute("UPDATE ai_provider_settings SET model_name = 'm-cu', consent_version = '1', consent_accepted_at = 'x' WHERE provider = 'gemini'", []).unwrap();
        conn.execute("INSERT INTO ai_provider_settings (provider, updated_at) VALUES ('antigravity_cli', 'x')", []).unwrap_err();
    }
    let s = Store::open(&db).unwrap();
    assert_eq!(s.user_version().unwrap(), 25);
    let c = s.conn();
    let t = |sql: &str| c.query_row(sql, [], |r| r.get::<_, String>(0)).unwrap();
    let n = |sql: &str| c.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap();
    assert_eq!(t("SELECT provider FROM ai_conversations"), "claude_cli");
    assert_eq!(t("SELECT title FROM sessions"), "Cu");
    assert_eq!(t("SELECT ai_default_provider FROM settings"), "claude_cli");
    assert_eq!(
        t("SELECT model_name FROM ai_provider_settings WHERE provider = 'gemini'"),
        "m-cu"
    );
    assert_eq!(n("SELECT count(*) FROM ai_provider_settings"), 7);
    // m3: 2 dong con con du, van tro dung cuoc chat cu, noi dung va lien ket tra loi giu nguyen, tim FTS van ra.
    assert_eq!(n("SELECT count(*) FROM ai_messages"), 2);
    assert_eq!(
        n("SELECT count(*) FROM ai_messages m JOIN ai_conversations c USING (ai_conversation_id) WHERE c.provider = 'claude_cli'"),
        2
    );
    assert_eq!(
        t("SELECT content FROM ai_messages WHERE ai_message_id = 1"),
        "cau hoi cu"
    );
    assert_eq!(
        n("SELECT reply_to_message_id FROM ai_messages WHERE ai_message_id = 2"),
        1
    );
    assert_eq!(
        n("SELECT count(*) FROM ai_messages_fts WHERE ai_messages_fts MATCH 'tra'"),
        1
    );
    c.execute(
        "UPDATE settings SET ai_default_provider = 'antigravity_cli'",
        [],
    )
    .unwrap();
    c.execute(
        "INSERT INTO ai_conversations (session_id, provider, created_at, updated_at) VALUES (?1, 'antigravity_cli', 'x', 'x')",
        [SID],
    )
    .unwrap();
    c.execute(
        "UPDATE ai_provider_settings SET provider = 'khac' WHERE provider = 'gemini'",
        [],
    )
    .unwrap_err();
    assert_eq!(n("SELECT count(*) FROM pragma_foreign_key_check"), 0);
    // Khoa ngoai van CASCADE sau khi dung lai: xoa cuoc chat cu thi xoa ca dong con.
    c.execute(
        "DELETE FROM ai_conversations WHERE provider = 'claude_cli'",
        [],
    )
    .unwrap();
    assert_eq!(n("SELECT count(*) FROM ai_messages"), 0);
    drop(s);
    let _ = std::fs::remove_dir_all(&dir);
}

fn speaker(
    sid: &str,
    key: &str,
    tag: &str,
    epoch: i64,
    label: &str,
    ordinal: i64,
) -> NewSessionSpeaker {
    NewSessionSpeaker {
        session_id: sid.into(),
        speaker_key: key.into(),
        stream_tag: tag.into(),
        stream_epoch: epoch,
        soniox_label: label.into(),
        ordinal,
    }
}

/// ADR-20: nang cap tu DB that o user_version 14 (co phien va dong cu) len 15: du lieu cu giu nguyen, tinh nang tat.
#[test]
fn nang_cap_tu_user_version_14_len_16_giu_du_lieu_cu_va_tinh_nang_nguoi_noi_tat() {
    let dir =
        std::env::temp_dir().join(format!("rlt-store-up14-{}-{}", std::process::id(), line!()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let db = dir.join("v14.sqlite");
    {
        let conn = rusqlite::Connection::open(&db).unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        for (v, body) in migrations(SCHEMA_SQL)
            .unwrap()
            .into_iter()
            .filter(|(v, _)| *v <= 14)
        {
            conn.execute_batch("PRAGMA foreign_keys = OFF; PRAGMA legacy_alter_table = ON;")
                .unwrap();
            conn.execute_batch(&format!("BEGIN;\n{body}\nCOMMIT;"))
                .unwrap_or_else(|e| panic!("migration {v}: {e}"));
        }
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA legacy_alter_table = OFF;")
            .unwrap();
        assert_eq!(
            conn.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            14
        );
        conn.execute(
            "INSERT INTO sessions (session_id, title, started_at, target_lang, listen_langs, audio_source_mode, created_at, updated_at)
             VALUES (?1, 'Cu', '2026-11-14T10:00:00.000Z', 'pt-PT', '[\"en\"]', 'mixed', '2026-11-14T10:00:00.000Z', '2026-11-14T10:00:00.000Z')",
            [SID],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO caption_lines (session_id, seq, line_type, source, offset_ms, source_lang, source_text, target_lang, created_at)
             VALUES (?1, 1, 'speech', 'system', 1000, 'en', 'hello old', 'pt-PT', 'x')",
            [SID],
        )
        .unwrap();
    }
    let s = Store::open(&db).unwrap();
    assert_eq!(s.user_version().unwrap(), 25);
    assert!(!s.speaker_labels_default().unwrap(), "mac dinh TAT");
    let ses = s.get_session(SID).unwrap().unwrap();
    assert!(!ses.speaker_labels, "phien cu khong co nhan");
    let lines = s.list_caption_lines(SID).unwrap();
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].speaker_key, None);
    assert_eq!(lines[0].source_text.as_deref(), Some("hello old"));
    assert!(s.list_session_speakers(SID).unwrap().is_empty());
    let n: i64 = s
        .conn()
        .query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(n, 0);
    drop(s);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn nguoi_noi_ghi_doc_doi_ten_va_xoa_ten() {
    let s = store_with_session();
    assert!(!s.speaker_labels_default().unwrap());
    s.set_speaker_labels_default(true).unwrap();
    assert!(s.speaker_labels_default().unwrap());
    s.insert_session_speaker(&speaker(SID, "mix:0:2", "mix", 0, "2", 2))
        .unwrap();
    s.insert_session_speaker(&speaker(SID, "mix:0:1", "mix", 0, "1", 1))
        .unwrap();
    let l = s.list_session_speakers(SID).unwrap();
    assert_eq!(
        l.iter().map(|x| x.ordinal).collect::<Vec<_>>(),
        [1, 2],
        "theo thu tu xuat hien"
    );
    assert_eq!(l[0].display_name, None);
    s.rename_session_speaker(SID, "mix:0:1", Some("  Ana  "))
        .unwrap();
    assert_eq!(
        s.list_session_speakers(SID).unwrap()[0]
            .display_name
            .as_deref(),
        Some("Ana")
    );
    s.rename_session_speaker(SID, "mix:0:1", Some("   "))
        .unwrap();
    assert_eq!(
        s.list_session_speakers(SID).unwrap()[0].display_name,
        None,
        "ten rong xoa ve Speaker N"
    );
    s.rename_session_speaker(SID, "mix:0:1", Some(&"x".repeat(61)))
        .unwrap_err();
    assert!(matches!(
        s.rename_session_speaker(SID, "mix:0:9", Some("Bo")),
        Err(StoreError::NotFound(_))
    ));
    // Trung khoa va trung ordinal bi tu choi.
    s.insert_session_speaker(&speaker(SID, "mix:0:1", "mix", 0, "1", 3))
        .unwrap_err();
    s.insert_session_speaker(&speaker(SID, "mix:0:3", "mix", 0, "3", 1))
        .unwrap_err();
    // stream_tag la bi chan.
    s.insert_session_speaker(&speaker(SID, "x:0:4", "x", 0, "4", 4))
        .unwrap_err();
}

#[test]
fn dong_gan_nguoi_noi_phai_co_hang_nguoi_noi_truoc_va_cascade_khi_xoa_phien() {
    let s = store_with_session();
    // Chua co hang session_speakers: trigger tu choi.
    let e = s
        .insert_caption_line(&line(1, "hi", None).with_speaker(Some("mix:0:1".into()), None))
        .unwrap_err();
    assert!(e.to_string().contains("speaker_key_unknown"), "{e}");
    s.insert_session_speaker(&speaker(SID, "mix:0:1", "mix", 0, "1", 1))
        .unwrap();
    s.insert_caption_line(
        &line(1, "hi", None).with_speaker(Some("mix:0:1".into()), Some("[[0,1]]".into())),
    )
    .unwrap();
    let l = s.list_caption_lines(SID).unwrap();
    assert_eq!(l[0].speaker_key.as_deref(), Some("mix:0:1"));
    assert_eq!(l[0].speaker_spans_json.as_deref(), Some("[[0,1]]"));
    // spans qua 2048 ky tu bi CHECK tu choi.
    s.insert_caption_line(
        &line(2, "hi", None).with_speaker(Some("mix:0:1".into()), Some("x".repeat(2049))),
    )
    .unwrap_err();
    // Xoa phien: nguoi noi (va ten rieng tu) bi xoa theo.
    s.rename_session_speaker(SID, "mix:0:1", Some("Ana"))
        .unwrap();
    s.conn()
        .execute("DELETE FROM sessions WHERE session_id = ?1", [SID])
        .unwrap();
    let n: i64 = s
        .conn()
        .query_row("SELECT count(*) FROM session_speakers", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 0);
}

#[test]
fn phien_chup_co_nhan_luc_mo() {
    let s = Store::open_in_memory().unwrap();
    let mut ns = NewSession::new(SID, "Co nhan", "2026-11-14T10:00:00.000Z", "pt-PT");
    ns.speaker_labels = true;
    s.create_session(&ns).unwrap();
    assert!(s.get_session(SID).unwrap().unwrap().speaker_labels);
}

/// ADR-23 + ADR-22: DB that o user_version 16 (co du lieu) len 17 roi 18: du lieu cu con nguyen, cot moi dung mac dinh.
#[test]
fn nang_cap_tu_user_version_16_len_17_roi_18_giu_du_lieu_cu_va_cot_moi_mac_dinh_dung() {
    let dir =
        std::env::temp_dir().join(format!("rlt-store-up16-{}-{}", std::process::id(), line!()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let db = dir.join("v16.sqlite");
    {
        let conn = rusqlite::Connection::open(&db).unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        for (v, body) in migrations(SCHEMA_SQL)
            .unwrap()
            .into_iter()
            .filter(|(v, _)| *v <= 16)
        {
            conn.execute_batch("PRAGMA foreign_keys = OFF; PRAGMA legacy_alter_table = ON;")
                .unwrap();
            conn.execute_batch(&format!("BEGIN;\n{body}\nCOMMIT;"))
                .unwrap_or_else(|e| panic!("migration {v}: {e}"));
        }
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA legacy_alter_table = OFF;")
            .unwrap();
        assert_eq!(
            conn.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            16
        );
        conn.execute_batch(&format!(
            "INSERT INTO sessions (session_id, title, started_at, target_lang, listen_langs, audio_source_mode, created_at, updated_at)
               VALUES ('{SID}', 'Cu', '2026-11-14T10:00:00.000Z', 'pt-PT', '[\"en\"]', 'mixed', 'a', 'a');
             INSERT INTO caption_lines (session_id, seq, line_type, source, offset_ms, source_lang, source_text, target_lang, created_at)
               VALUES ('{SID}', 1, 'speech', 'system', 1000, 'en', 'hello old', 'pt-PT', 'x');
             INSERT INTO ai_conversations (session_id, provider, created_at, updated_at) VALUES ('{SID}', 'openai', 'a', 'a');
             INSERT INTO ai_messages (ai_conversation_id, session_id, role, content, message_status, completed_at, created_at)
               VALUES (1, '{SID}', 'user', 'cau hoi cu', 'completed', 'a', 'a');
             UPDATE ai_provider_settings SET model_name = 'gpt-x', consent_version = '1', consent_accepted_at = 'a' WHERE provider = 'openai';
             UPDATE settings SET ai_default_provider = 'openai', sync_enabled = 0;"
        ))
        .unwrap();
    }
    let s = Store::open(&db).unwrap();
    assert_eq!(s.user_version().unwrap(), 25);
    let c = s.conn();
    let n = |sql: &str| c.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap();
    let t = |sql: &str| {
        c.query_row(sql, [], |r| r.get::<_, Option<String>>(0))
            .unwrap()
    };
    // du lieu cu con nguyen
    assert_eq!(
        n("SELECT count(*) FROM caption_lines WHERE source_text = 'hello old'"),
        1
    );
    assert_eq!(
        n("SELECT count(*) FROM ai_messages WHERE content = 'cau hoi cu'"),
        1
    );
    assert_eq!(n("SELECT count(*) FROM ai_provider_settings WHERE provider = 'openai' AND model_name = 'gpt-x' AND consent_version = '1'"), 1);
    assert_eq!(n("SELECT count(*) FROM settings WHERE ai_default_provider = 'openai' AND sync_enabled = 0"), 1);
    assert_eq!(
        n("SELECT count(*) FROM schema_migrations WHERE version IN (17, 18)"),
        2
    );
    // V17: mac dinh cua cot moi
    assert_eq!(n("SELECT count(*) FROM javis_sync_blocks"), 0);
    assert_eq!(n("SELECT javis_enabled FROM settings"), 0, "mac dinh TAT");
    assert_eq!(n("SELECT javis_interval_sec FROM settings"), 15);
    assert_eq!(n("SELECT javis_block_minutes FROM settings"), 30);
    assert_eq!(n("SELECT javis_send_title FROM settings"), 1);
    assert_eq!(
        n("SELECT javis_backfill_total + javis_backfill_done FROM settings"),
        0
    );
    assert_eq!(t("SELECT javis_base_url FROM settings"), None);
    assert_eq!(t("SELECT javis_consent_version FROM settings"), None);
    // V18: mac dinh cua cot moi
    assert_eq!(n("SELECT image_count FROM ai_messages"), 0);
    assert_eq!(
        t("SELECT image_consent_version FROM ai_provider_settings WHERE provider = 'openai'"),
        None
    );
    assert_eq!(
        t("SELECT image_consented_at FROM ai_provider_settings WHERE provider = 'openai'"),
        None
    );
    // khong co BLOB / token trong cot moi
    assert_eq!(
        n("SELECT count(*) FROM pragma_table_info('ai_messages') WHERE upper(type) = 'BLOB'"),
        0
    );
    assert_eq!(n("SELECT count(*) FROM pragma_table_info('javis_sync_blocks') WHERE name LIKE '%token%' OR name LIKE '%content%' OR upper(type) = 'BLOB'"), 0);
    assert_eq!(n("PRAGMA foreign_keys"), 1);
    assert_eq!(n("SELECT count(*) FROM pragma_foreign_key_check"), 0);
    // Rang buoc V17: khoa (session, block_start, part), cascade theo phien
    let ins = |part: &str, state: &str| {
        c.execute(
            "INSERT INTO javis_sync_blocks (session_id, block_start, part, state, first_seq, last_seq, updated_at)
             VALUES (?1, '2026-11-14T10:00:00', ?2, ?3, 1, 1, 'a')",
            rusqlite::params![SID, part, state],
        )
    };
    ins("", "dirty").unwrap();
    ins("b", "dirty").unwrap();
    ins("", "dirty").unwrap_err(); // trung khoa
    ins("d", "dirty").unwrap_err(); // part sai
    ins("c", "xong").unwrap_err(); // state sai
    c.execute("INSERT INTO javis_sync_blocks (session_id, block_start, first_seq, last_seq, updated_at) VALUES ('33333333-3333-4333-8333-333333333333', 'x0123456789', 1, 1, 'a')", [])
        .unwrap_err(); // phien khong ton tai
    c.execute(
        "UPDATE javis_sync_blocks SET state = 'delivered' WHERE part = ''",
        [],
    )
    .unwrap_err(); // delivered can delivered_hash
    c.execute("UPDATE javis_sync_blocks SET attempts = -1", [])
        .unwrap_err();
    let h = "a".repeat(64);
    c.execute("UPDATE javis_sync_blocks SET state = 'delivered', delivered_hash = ?1, delivered_at = 'b' WHERE part = ''", [&h]).unwrap();
    c.execute(
        "UPDATE javis_sync_blocks SET delivered_hash = 'khong-phai-sha256' WHERE part = 'b'",
        [],
    )
    .unwrap_err();
    // Rang buoc V18
    c.execute("UPDATE ai_messages SET image_count = 4", [])
        .unwrap();
    c.execute("UPDATE ai_messages SET image_count = 5", [])
        .unwrap_err();
    c.execute("UPDATE ai_messages SET image_count = -1", [])
        .unwrap_err();
    c.execute(
        "UPDATE ai_provider_settings SET image_consent_version = '1' WHERE provider = 'openai'",
        [],
    )
    .unwrap_err(); // thieu cap
    c.execute("UPDATE ai_provider_settings SET image_consent_version = '1', image_consented_at = 't' WHERE provider = 'openai'", []).unwrap();
    // xoa phien xoa day chuyen hang doi
    c.execute("DELETE FROM sessions WHERE session_id = ?1", [SID])
        .unwrap();
    assert_eq!(n("SELECT count(*) FROM javis_sync_blocks"), 0);
    drop(s);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn migration_18_chi_nhan_tin_nguoi_dung_co_anh() {
    let s = store_with_session();
    let c = s.conn();
    c.execute("INSERT INTO ai_conversations (session_id, provider, created_at, updated_at) VALUES (?1, 'openai', 'a', 'a')", [SID]).unwrap();
    c.execute("INSERT INTO ai_messages (ai_conversation_id, session_id, role, content, message_status, completed_at, image_count, created_at) VALUES (1, ?1, 'user', 'q', 'completed', 'a', 2, 'a')", [SID]).unwrap();
    let e = c.execute("INSERT INTO ai_messages (ai_conversation_id, session_id, role, content, message_status, completed_at, image_count, created_at) VALUES (1, ?1, 'assistant', 'a', 'completed', 'a', 1, 'a')", [SID])
        .unwrap_err();
    assert!(e.to_string().contains("image_count"), "{e}");
}

/// ADR-24: DB that o user_version 18 (co du lieu) len 19: du lieu cu con nguyen, cot moi dung mac dinh, trigger tran 3 va cam chinh phien chu.
#[test]
fn nang_cap_tu_user_version_18_len_19_giu_du_lieu_cu_tran_3_va_cam_chinh_phien() {
    let dir =
        std::env::temp_dir().join(format!("rlt-store-up18-{}-{}", std::process::id(), line!()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let db = dir.join("v18.sqlite");
    let sid = |i: u8| {
        format!("{i}{i}{i}{i}{i}{i}{i}{i}-{i}{i}{i}{i}-4{i}{i}{i}-8{i}{i}{i}-{i}{i}{i}{i}{i}{i}{i}{i}{i}{i}{i}{i}")
    };
    {
        let conn = rusqlite::Connection::open(&db).unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        for (v, body) in migrations(SCHEMA_SQL)
            .unwrap()
            .into_iter()
            .filter(|(v, _)| *v <= 18)
        {
            conn.execute_batch("PRAGMA foreign_keys = OFF; PRAGMA legacy_alter_table = ON;")
                .unwrap();
            conn.execute_batch(&format!("BEGIN;\n{body}\nCOMMIT;"))
                .unwrap_or_else(|e| panic!("migration {v}: {e}"));
        }
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA legacy_alter_table = OFF;")
            .unwrap();
        assert_eq!(
            conn.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            18
        );
        for i in 1..=5u8 {
            conn.execute(
                "INSERT INTO sessions (session_id, title, started_at, target_lang, listen_langs, audio_source_mode, status, ended_at, created_at, updated_at)
                 VALUES (?1, 'Phien', '2026-11-14T10:00:00.000Z', 'pt-PT', '[\"en\"]', 'mixed', 'stopped', '2026-11-14T11:00:00.000Z', 'a', 'a')",
                [sid(i)],
            )
            .unwrap();
        }
        conn.execute_batch(&format!(
            "INSERT INTO caption_lines (session_id, seq, line_type, source, offset_ms, source_lang, source_text, target_lang, created_at)
               VALUES ('{s1}', 1, 'speech', 'system', 1000, 'en', 'hello old', 'pt-PT', 'x');
             INSERT INTO ai_conversations (session_id, provider, created_at, updated_at) VALUES ('{s1}', 'openai', 'a', 'a');
             INSERT INTO ai_conversations (session_id, provider, created_at, updated_at) VALUES ('{s2}', 'openai', 'a', 'a');
             INSERT INTO ai_messages (ai_conversation_id, session_id, role, content, message_status, completed_at, created_at)
               VALUES (1, '{s1}', 'user', 'cau hoi cu', 'completed', 'a', 'a');
             UPDATE ai_provider_settings SET model_name = 'gpt-x', consent_version = '1', consent_accepted_at = 'a' WHERE provider = 'openai';",
            s1 = sid(1),
            s2 = sid(2)
        ))
        .unwrap();
    }
    let s = Store::open(&db).unwrap();
    assert_eq!(s.user_version().unwrap(), 25);
    let c = s.conn();
    let n = |sql: &str| c.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap();
    // du lieu cu con nguyen
    assert_eq!(
        n("SELECT count(*) FROM caption_lines WHERE source_text = 'hello old'"),
        1
    );
    assert_eq!(
        n("SELECT count(*) FROM ai_messages WHERE content = 'cau hoi cu'"),
        1
    );
    assert_eq!(n("SELECT count(*) FROM ai_conversations"), 2);
    assert_eq!(n("SELECT count(*) FROM sessions"), 5);
    assert_eq!(
        n("SELECT count(*) FROM schema_migrations WHERE version = 19 AND note LIKE 'ADR-24%'"),
        1
    );
    assert_eq!(n("SELECT count(*) FROM pragma_foreign_key_check"), 0);
    // mac dinh cot moi
    assert_eq!(n("SELECT ai_ses_context_max_chars FROM settings"), 40000);
    assert_eq!(n("SELECT ai_send_speaker_names FROM settings"), 0);
    assert_eq!(n("SELECT count(*) FROM ai_provider_settings WHERE ses_consent_version IS NOT NULL OR ses_consented_at IS NOT NULL"), 0);
    assert_eq!(
        n("SELECT count(*) FROM ai_conversation_sessions")
            + n("SELECT count(*) FROM ai_message_sessions"),
        0
    );
    // khong co BLOB, noi dung, duong dan trong bang moi
    assert_eq!(n("SELECT count(*) FROM pragma_table_info('ai_conversation_sessions') WHERE upper(type) = 'BLOB'"), 0);
    assert_eq!(n("SELECT count(*) FROM pragma_table_info('ai_message_sessions') WHERE upper(type) = 'BLOB' OR name LIKE '%content%' OR name LIKE '%text%' OR name LIKE '%path%'"), 0);
    // tran 3 va gan lai idempotent
    let att = |conv: i64, i: u8| {
        c.execute("INSERT INTO ai_conversation_sessions (conversation_id, session_id, attached_at) VALUES (?1, ?2, 'a')", rusqlite::params![conv, sid(i)])
    };
    att(1, 2).unwrap();
    att(1, 3).unwrap();
    att(1, 4).unwrap();
    let e = att(1, 5).unwrap_err(); // phien phu thu 4 bi tu choi
    assert!(e.to_string().contains("ai_ses_limit_reached"), "{e}");
    c.execute("INSERT OR IGNORE INTO ai_conversation_sessions (conversation_id, session_id, attached_at) VALUES (1, ?1, 'b')", [sid(2)]).unwrap();
    assert_eq!(
        n("SELECT count(*) FROM ai_conversation_sessions WHERE conversation_id = 1"),
        3
    );
    att(1, 2).unwrap_err(); // trung khoa
    att(2, 3).unwrap(); // chat khac co tran rieng
    let e = c
        .execute(
            "UPDATE ai_conversation_sessions SET conversation_id = 1 WHERE conversation_id = 2",
            [],
        )
        .unwrap_err();
    assert!(e.to_string().contains("ai_ses_limit_reached"), "{e}");
    // cam gan chinh phien chu
    let e = att(2, 2).unwrap_err();
    assert!(e.to_string().contains("ai_ses_self"), "{e}");
    let e = c
        .execute(
            "UPDATE ai_conversation_sessions SET session_id = ?1 WHERE conversation_id = 2",
            [sid(2)],
        )
        .unwrap_err();
    assert!(e.to_string().contains("ai_ses_self"), "{e}");
    // go lien ket khi xoa phien phu: khong mo coi, phien khac con nguyen
    c.execute("DELETE FROM sessions WHERE session_id = ?1", [sid(3)])
        .unwrap();
    assert_eq!(n("SELECT count(*) FROM ai_conversation_sessions WHERE session_id = '33333333-3333-4333-8333-333333333333'"), 0);
    assert_eq!(n("SELECT count(*) FROM pragma_foreign_key_check"), 0);
    // ai_message_sessions: ten chup lai, SET NULL khi xoa phien, rang buoc
    let ms = |label: &str, name: &str, used: i64, total: i64| {
        c.execute(
        "INSERT INTO ai_message_sessions (message_id, label, session_id, session_name, chars_sent, lines_used, lines_total, chunks_used, chunks_total) VALUES (1, ?1, ?2, ?3, 10, ?4, ?5, 1, 2)",
        rusqlite::params![label, sid(4), name, used, total])
    };
    ms("S2", "Hop A", 3, 5).unwrap();
    ms("S2", "Hop B", 1, 1).unwrap_err(); // trung (tin, nhan)
    ms("S1", "Hop B", 1, 1).unwrap_err(); // S1 la phien chinh
    ms("S3", "", 1, 1).unwrap_err(); // ten rong
    ms("S3", "Hop B", 6, 5).unwrap_err(); // dung qua tong
    ms("S3", "Hop A", 1, 1).unwrap(); // trung ten van duoc
    c.execute("DELETE FROM sessions WHERE session_id = ?1", [sid(4)])
        .unwrap();
    assert_eq!(n("SELECT count(*) FROM ai_message_sessions WHERE session_id IS NULL AND session_name = 'Hop A'"), 2);
    c.execute(
        "DELETE FROM ai_conversations WHERE ai_conversation_id = 1",
        [],
    )
    .unwrap();
    assert_eq!(n("SELECT count(*) FROM ai_message_sessions"), 0);
    // rang buoc cot cai dat
    c.execute(
        "UPDATE ai_provider_settings SET ses_consent_version = '1' WHERE provider = 'openai'",
        [],
    )
    .unwrap_err();
    c.execute(
        "UPDATE ai_provider_settings SET ses_consented_at = 't' WHERE provider = 'openai'",
        [],
    )
    .unwrap_err();
    c.execute("UPDATE ai_provider_settings SET ses_consent_version = '1', ses_consented_at = 't' WHERE provider = 'openai'", []).unwrap();
    c.execute("UPDATE ai_provider_settings SET ses_consent_version = NULL, ses_consented_at = NULL WHERE provider = 'openai'", []).unwrap();
    for ok in [5000, 200000] {
        c.execute("UPDATE settings SET ai_ses_context_max_chars = ?1", [ok])
            .unwrap();
    }
    for bad in [4999, 200001, 0, -1] {
        c.execute("UPDATE settings SET ai_ses_context_max_chars = ?1", [bad])
            .unwrap_err();
    }
    c.execute("UPDATE settings SET ai_ses_context_max_chars = 'abc'", [])
        .unwrap_err();
    c.execute("UPDATE settings SET ai_send_speaker_names = 1", [])
        .unwrap();
    c.execute("UPDATE settings SET ai_send_speaker_names = 2", [])
        .unwrap_err();
    drop(s);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Dump moi dong cua mot bang thanh chuoi (de so truoc/sau migration).
fn dump_table(c: &rusqlite::Connection, table: &str) -> String {
    let mut st = c
        .prepare(&format!("SELECT * FROM {table} ORDER BY 1, 2"))
        .unwrap();
    let cols = st.column_count();
    let rows = st
        .query_map([], |r| {
            let mut s = String::new();
            for i in 0..cols {
                let v: rusqlite::types::Value = r.get(i)?;
                s.push_str(&format!("{v:?}|"));
            }
            Ok(s)
        })
        .unwrap()
        .map(|x| x.unwrap())
        .collect::<Vec<_>>();
    rows.join("\n")
}

/// ADR-25: DB that o user_version 19 (co du lieu, gom chat 'javis' cu cua ADR-12) len 20: du lieu cu con nguyen,
/// ai_provider_settings khong doi, tran 10 brain, path_norm duy nhat, cac CHECK, trigger dat lai dong y, cascade.
#[test]
fn nang_cap_tu_user_version_19_len_20_giu_du_lieu_cu_tran_10_brain_va_path_norm_duy_nhat() {
    let dir =
        std::env::temp_dir().join(format!("rlt-store-up19-{}-{}", std::process::id(), line!()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let db = dir.join("v19.sqlite");
    let sid = |i: u8| {
        format!("{i}{i}{i}{i}{i}{i}{i}{i}-{i}{i}{i}{i}-4{i}{i}{i}-8{i}{i}{i}-{i}{i}{i}{i}{i}{i}{i}{i}{i}{i}{i}{i}")
    };
    let old_tables = [
        "sessions",
        "caption_lines",
        "ai_conversations",
        "ai_messages",
        "ai_provider_settings",
        "settings",
        "ai_conversation_sessions",
        "ai_message_sessions",
        "schema_migrations",
    ];
    let mut before: Vec<(String, String)> = Vec::new();
    {
        let conn = rusqlite::Connection::open(&db).unwrap();
        for (v, body) in migrations(SCHEMA_SQL)
            .unwrap()
            .into_iter()
            .filter(|(v, _)| *v <= 19)
        {
            conn.execute_batch("PRAGMA foreign_keys = OFF; PRAGMA legacy_alter_table = ON;")
                .unwrap();
            conn.execute_batch(&format!("BEGIN;\n{body}\nCOMMIT;"))
                .unwrap_or_else(|e| panic!("migration {v}: {e}"));
        }
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA legacy_alter_table = OFF;")
            .unwrap();
        assert_eq!(
            conn.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            19
        );
        for i in 1..=2u8 {
            conn.execute(
                "INSERT INTO sessions (session_id, title, started_at, target_lang, listen_langs, audio_source_mode, status, ended_at, created_at, updated_at)
                 VALUES (?1, 'Phien', '2026-11-14T10:00:00.000Z', 'pt-PT', '[\"en\"]', 'mixed', 'stopped', '2026-11-14T11:00:00.000Z', 'a', 'a')",
                [sid(i)],
            )
            .unwrap();
        }
        conn.execute_batch(&format!(
            "INSERT INTO caption_lines (session_id, seq, line_type, source, offset_ms, source_lang, source_text, target_lang, created_at)
               VALUES ('{s1}', 1, 'speech', 'system', 1000, 'en', 'hello old', 'pt-PT', 'x');
             INSERT INTO ai_conversations (session_id, provider, conversation_ref, created_at, updated_at) VALUES ('{s1}', 'javis', 'abcd1234', 'a', 'a');
             INSERT INTO ai_conversations (session_id, provider, created_at, updated_at) VALUES ('{s1}', 'openai', 'a', 'a');
             INSERT INTO ai_conversations (session_id, provider, created_at, updated_at) VALUES ('{s2}', 'ollama', 'a', 'a');
             INSERT INTO ai_messages (ai_conversation_id, session_id, role, content, message_status, completed_at, created_at)
               VALUES (1, '{s1}', 'user', 'cau hoi cu', 'completed', 'a', 'a');
             UPDATE ai_provider_settings SET model_name = 'gpt-x', consent_version = '1', consent_accepted_at = 'a' WHERE provider = 'openai';",
            s1 = sid(1),
            s2 = sid(2)
        ))
        .unwrap();
        for t in old_tables {
            before.push((t.to_string(), dump_table(&conn, t)));
        }
    }
    let s = Store::open(&db).unwrap();
    assert_eq!(s.user_version().unwrap(), 25);
    let c = s.conn();
    let n = |sql: &str| c.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap();

    // du lieu cu con nguyen: moi bang cu giong het truoc, tru schema_migrations them dung 1 dong (V20)
    for (t, d) in &before {
        let after = dump_table(c, t);
        if t == "schema_migrations" {
            assert!(after.starts_with(d.as_str()), "cac dong migration cu doi");
            assert_eq!(n("SELECT count(*) FROM schema_migrations WHERE version = 20 AND note LIKE 'ADR-25%'"), 1);
            assert_eq!(n("SELECT count(*) FROM schema_migrations"), 16);
        } else if t == "sessions" {
            // V21 (N-7) them glossary_project_id va V23 (N-3) them speakers_changed_at, ca hai NULL voi phien cu:
            // bo hai cot cuoi roi so tung dong.
            let stripped = after
                .lines()
                .map(|l| l.strip_suffix("Null|Null|").unwrap_or(l))
                .collect::<Vec<_>>()
                .join("\n");
            assert_eq!(&stripped, d, "bang sessions bi doi boi V20");
        } else if t == "caption_lines" {
            // V23 (N-3) them dung hai cot cuoi: speaker_key_manual (NULL) va speaker_guess (0) cho dong cu.
            let stripped = after.lines().map(|l| l.strip_suffix("Null|Integer(0)|").unwrap_or(l)).collect::<Vec<_>>().join("\n");
            assert_eq!(&stripped, d, "bang caption_lines bi doi boi V20");
        } else if t == "settings" {
            // V23 (N-3) them cot speaker_notice_seen (0); V24 them 3 cot cuoi ai_my_name (NULL), ai_reply_lang_mode ('target'),
            // ai_reply_lang_fixed (NULL) cho may cu.
            let stripped = after
                .lines()
                .map(|l| l.strip_suffix("Null|Text(\"target\")|Null|").unwrap_or(l))
                .map(|l| l.strip_suffix("Integer(0)|").unwrap_or(l))
                .collect::<Vec<_>>()
                .join("\n");
            assert_eq!(&stripped, d, "bang settings bi doi boi V20");
        } else if t == "ai_messages" {
            // V24 dung lai bang de nho CHECK va them chip_label (NULL voi tin cu) o cot cuoi.
            let stripped = after.lines().map(|l| l.strip_suffix("Null|").unwrap_or(l)).collect::<Vec<_>>().join("\n");
            assert_eq!(&stripped, d, "bang ai_messages bi doi boi V20");
        } else {
            assert_eq!(&after, d, "bang {t} bi doi boi V20");
        }
    }
    assert_eq!(n("SELECT count(*) FROM pragma_foreign_key_check"), 0);
    assert_eq!(
        c.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
    // khong dung ai_provider_settings (D1): so cot khong doi, 'javis' van khong la dong cua bang nay
    assert_eq!(
        n("SELECT count(*) FROM ai_provider_settings WHERE provider = 'javis'"),
        0
    );
    assert_eq!(n("SELECT count(*) FROM pragma_table_info('ai_provider_settings') WHERE name LIKE '%javis%'"), 0);
    // cac chat 'javis' cu (ADR-12) van doc duoc, khong co dong bam token chat
    assert_eq!(n("SELECT count(*) FROM ai_conversations WHERE provider = 'javis' AND conversation_ref = 'abcd1234'"), 1);
    assert_eq!(n("SELECT count(*) FROM ai_javis_chats"), 0);
    assert_eq!(n("SELECT count(*) FROM ai_javis_turns"), 0);
    assert_eq!(n("SELECT count(*) FROM javis_ask_brains"), 0);
    // bon bang moi khong co cot token, bi mat, noi dung, BLOB
    for t in [
        "javis_ask_settings",
        "javis_ask_brains",
        "ai_javis_chats",
        "ai_javis_turns",
    ] {
        let bad = n(&format!(
            "SELECT count(*) FROM pragma_table_info('{t}') WHERE upper(type) = 'BLOB'
               OR (name LIKE '%token%' AND name NOT IN ('token_saved', 'token_saved_at'))
               OR name LIKE '%secret%' OR name LIKE '%content%' OR name LIKE '%body%' OR name LIKE '%text%' OR name LIKE '%answer%' OR name LIKE '%question%'"
        ));
        assert_eq!(bad, 0, "bang {t} co cot khong duoc phep");
    }
    // D9 phuong an (a): khong co co agent_required
    assert_eq!(n("SELECT count(*) FROM pragma_table_info('javis_ask_settings') WHERE name LIKE '%required%'"), 0);

    // javis_ask_settings: dung mot dong mac dinh
    assert_eq!(n("SELECT count(*) FROM javis_ask_settings"), 1);
    assert_eq!(n("SELECT token_saved FROM javis_ask_settings"), 0);
    assert_eq!(n("SELECT count(*) FROM javis_ask_settings WHERE base_url IS NOT NULL OR agent IS NOT NULL OR consent_version IS NOT NULL"), 0);
    c.execute(
        "INSERT INTO javis_ask_settings (id, updated_at) VALUES (2, 'a')",
        [],
    )
    .unwrap_err(); // CHECK id = 1
    c.execute(
        "UPDATE javis_ask_settings SET base_url = 'https://user:pw@javis.example/'",
        [],
    )
    .unwrap_err(); // thong tin dang nhap
    c.execute(
        "UPDATE javis_ask_settings SET base_url = ?1",
        ["https://".to_string() + &"a".repeat(500)],
    )
    .unwrap_err(); // > 500
    c.execute("UPDATE javis_ask_settings SET token_saved = 1", [])
        .unwrap_err(); // thieu token_saved_at
    c.execute(
        "UPDATE javis_ask_settings SET token_saved = 1, token_saved_at = 't'",
        [],
    )
    .unwrap();
    c.execute(
        "UPDATE javis_ask_settings SET token_saved = 2, token_saved_at = 't'",
        [],
    )
    .unwrap_err();
    c.execute(
        "UPDATE javis_ask_settings SET token_saved = 0, token_saved_at = NULL",
        [],
    )
    .unwrap();
    c.execute("UPDATE javis_ask_settings SET agent = ''", [])
        .unwrap_err();
    c.execute(
        "UPDATE javis_ask_settings SET project = ?1",
        ["p".repeat(201)],
    )
    .unwrap_err();
    c.execute(
        "UPDATE javis_ask_settings SET agent = 'a', project = 'p'",
        [],
    )
    .unwrap();
    c.execute(
        "UPDATE javis_ask_settings SET agent = NULL, project = NULL",
        [],
    )
    .unwrap();
    for col in ["consent", "doc_consent", "image_consent", "verify_consent"] {
        let (v, a) = (
            format!("{col}_version"),
            if col == "consent" {
                "consent_at".to_string()
            } else {
                format!("{col}_at")
            },
        );
        c.execute(&format!("UPDATE javis_ask_settings SET {v} = '1'"), [])
            .unwrap_err();
        c.execute(&format!("UPDATE javis_ask_settings SET {a} = 't'"), [])
            .unwrap_err();
        c.execute(
            &format!("UPDATE javis_ask_settings SET {v} = '1', {a} = 't'"),
            [],
        )
        .unwrap();
        c.execute(
            &format!("UPDATE javis_ask_settings SET {v} = NULL, {a} = NULL"),
            [],
        )
        .unwrap();
    }
    c.execute(
        "UPDATE javis_ask_settings SET lan_confirmed_url_hash = 'XYZ'",
        [],
    )
    .unwrap_err();
    c.execute(
        "UPDATE javis_ask_settings SET consent_dest_hash = ?1",
        ["a".repeat(64)],
    )
    .unwrap_err(); // chua co consent
    c.execute("UPDATE javis_ask_settings SET consent_dest_hash = ?1, consent_version = '1', consent_at = 't'", ["A".repeat(64)]).unwrap_err(); // hoa
    c.execute("UPDATE javis_ask_settings SET consent_dest_hash = ?1, consent_version = '1', consent_at = 't'", ["a".repeat(64)]).unwrap();
    c.execute("UPDATE javis_ask_settings SET consent_dest_hash = NULL, consent_version = NULL, consent_at = NULL", []).unwrap();

    // javis_ask_brains: tran 10 va path_norm duy nhat
    let add = |i: i64, norm: &str| {
        c.execute(
        "INSERT INTO javis_ask_brains (label, path, path_norm, created_at) VALUES (?1, ?2, ?3, 'a')",
        rusqlite::params![format!("Brain {i}"), format!("/srv/brains/B{i}/"), norm])
    };
    for i in 1..=10 {
        add(i, &format!("/srv/brains/b{i}")).unwrap();
    }
    let e = add(11, "/srv/brains/b11").unwrap_err(); // brain thu 11 bi tu choi
    assert!(e.to_string().contains("javis_brain_limit_reached"), "{e}");
    assert_eq!(n("SELECT count(*) FROM javis_ask_brains"), 10);
    c.execute("INSERT OR REPLACE INTO javis_ask_brains (label, path, path_norm, created_at) VALUES ('x', '/x', '/srv/brains/b1', 'a')", []).unwrap_err(); // REPLACE khong lach duoc tran
    assert_eq!(n("SELECT count(*) FROM javis_ask_brains"), 10);
    c.execute("DELETE FROM javis_ask_brains WHERE brain_id = 10", [])
        .unwrap();
    add(12, "/srv/brains/b12").unwrap(); // xoa bot thi them lai duoc
    assert_eq!(n("SELECT count(*) FROM javis_ask_brains"), 10);
    // path_norm duy nhat: ca INSERT lan UPDATE (hai chuoi path khac nhau nhung cung path_norm)
    let e = add(13, "/srv/brains/b1").unwrap_err();
    assert!(
        e.to_string().contains("UNIQUE") || e.to_string().contains("javis_brain_limit_reached"),
        "{e}"
    );
    c.execute(
        "DELETE FROM javis_ask_brains WHERE path_norm = '/srv/brains/b12'",
        [],
    )
    .unwrap(); // con 9 dong: loi UNIQUE hien ra thay vi tran
    let e = c.execute("INSERT INTO javis_ask_brains (label, path, path_norm, created_at) VALUES ('dup', '/srv/brains/b1', '/srv/brains/b1', 'a')", []).unwrap_err();
    assert!(e.to_string().contains("UNIQUE"), "{e}");
    let e = c
        .execute(
            "UPDATE javis_ask_brains SET path_norm = '/srv/brains/b2' WHERE brain_id = 1",
            [],
        )
        .unwrap_err();
    assert!(e.to_string().contains("UNIQUE"), "{e}");
    // CHECK cot
    c.execute("INSERT INTO javis_ask_brains (label, path, path_norm, created_at) VALUES ('', '/a', '/a', 'a')", []).unwrap_err();
    c.execute("INSERT INTO javis_ask_brains (label, path, path_norm, created_at) VALUES (?1, '/a', '/a', 'a')", ["l".repeat(81)]).unwrap_err();
    c.execute("INSERT INTO javis_ask_brains (label, path, path_norm, created_at) VALUES ('l', '', '/a', 'a')", []).unwrap_err();
    c.execute("DELETE FROM javis_ask_brains WHERE brain_id = 9", [])
        .unwrap();
    c.execute("INSERT INTO javis_ask_brains (label, path, path_norm, verify_state, created_at) VALUES ('l', '/a', '/a', 'bogus', 'a')", []).unwrap_err();
    c.execute("INSERT INTO javis_ask_brains (label, path, path_norm, server_path, created_at) VALUES ('l', '/a', '/a', '/x', 'a')", []).unwrap_err(); // unverified ma co server_path
    c.execute("INSERT INTO javis_ask_brains (label, path, path_norm, server_path, verify_state, verified_at, created_at) VALUES ('l', '/a', '/a', '/a', 'verified', 't', 'a')", []).unwrap();
    assert_eq!(n("SELECT count(*) FROM javis_ask_brains"), 9);

    // trigger dat lai khi doi dia chi (AC-108.3, AC-113.20)
    c.execute("UPDATE javis_ask_brains SET verify_state = 'verified', server_path = path, verified_at = 't' WHERE brain_id IN (1, 2)", []).unwrap();
    let set_consents = "UPDATE javis_ask_settings SET base_url = 'https://javis.example', consent_version = '1', consent_at = 't', doc_consent_version = '1', doc_consent_at = 't',
        image_consent_version = '1', image_consent_at = 't', verify_consent_version = '1', verify_consent_at = 't', consent_dest_hash = ?1, default_brain_id = 1";
    c.execute(set_consents, ["b".repeat(64)]).unwrap();
    assert_eq!(
        n("SELECT count(*) FROM javis_ask_brains WHERE verify_state = 'verified'"),
        3,
        "dat dong y cung luc voi dia chi khong bi xoa"
    );
    c.execute(
        "UPDATE javis_ask_settings SET base_url = 'https://other.example'",
        [],
    )
    .unwrap();
    assert_eq!(n("SELECT count(*) FROM javis_ask_settings WHERE consent_version IS NULL AND consent_at IS NULL AND doc_consent_version IS NULL AND doc_consent_at IS NULL AND image_consent_version IS NULL AND image_consent_at IS NULL AND verify_consent_version IS NULL AND verify_consent_at IS NULL AND consent_dest_hash IS NULL"), 1);
    assert_eq!(n("SELECT count(*) FROM javis_ask_brains WHERE verify_state <> 'unverified' OR server_path IS NOT NULL OR verified_at IS NOT NULL"), 0);
    assert_eq!(
        n("SELECT default_brain_id FROM javis_ask_settings"),
        1,
        "doi dia chi khong bo brain mac dinh"
    );
    // cap nhat khong doi dia chi thi khong dat lai
    c.execute(set_consents, ["b".repeat(64)]).unwrap();
    c.execute(
        "UPDATE javis_ask_settings SET last_check_at = 't', updated_at = 'u'",
        [],
    )
    .unwrap();
    assert_eq!(
        n("SELECT count(*) FROM javis_ask_settings WHERE consent_version = '1'"),
        1
    );
    // doi duong brain: brain ve chua xac minh va dong y bi xoa
    c.execute("UPDATE javis_ask_brains SET verify_state = 'verified', server_path = path, verified_at = 't' WHERE brain_id = 2", []).unwrap();
    c.execute(
        "UPDATE javis_ask_brains SET label = 'Doi nhan' WHERE brain_id = 2",
        [],
    )
    .unwrap();
    assert_eq!(n("SELECT count(*) FROM javis_ask_brains WHERE brain_id = 2 AND verify_state = 'verified'"), 1, "doi nhan khong dat lai");
    assert_eq!(
        n("SELECT count(*) FROM javis_ask_settings WHERE consent_version = '1'"),
        1
    );
    c.execute("UPDATE javis_ask_brains SET path = '/srv/brains/new', path_norm = '/srv/brains/new' WHERE brain_id = 2", []).unwrap();
    assert_eq!(n("SELECT count(*) FROM javis_ask_brains WHERE brain_id = 2 AND verify_state = 'unverified' AND server_path IS NULL AND verified_at IS NULL"), 1);
    assert_eq!(n("SELECT count(*) FROM javis_ask_settings WHERE consent_version IS NULL AND consent_dest_hash IS NULL AND verify_consent_version IS NULL"), 1);

    // ai_javis_chats: chi chat provider = 'javis'
    let chat = |conv: i64, key: &str, brain: Option<i64>| {
        c.execute(
        "INSERT INTO ai_javis_chats (ai_conversation_id, session_key, brain_id, brain_path_snapshot) VALUES (?1, ?2, ?3, '/srv/brains/b1/')",
        rusqlite::params![conv, key, brain])
    };
    let e = chat(2, "abcd1234", Some(1)).unwrap_err(); // chat 2 la openai
    assert!(e.to_string().contains("ai_javis_chat_provider"), "{e}");
    c.execute("INSERT INTO ai_conversations (session_id, provider, created_at, updated_at) VALUES (?1, 'javis', 'a', 'a')", [sid(1)]).unwrap(); // id 4
    c.execute("INSERT INTO ai_conversations (session_id, provider, created_at, updated_at) VALUES (?1, 'javis', 'a', 'a')", [sid(2)]).unwrap(); // id 5
    chat(4, "abcd1234", Some(1)).unwrap();
    chat(4, "zzzz9999", None).unwrap_err(); // mot chat mot dong
    chat(5, "abcd1234", None).unwrap_err(); // session_key duy nhat
    for bad in ["ABCD1234", "abcd123", "abcd12345", "abcd-234", "abcd123 "] {
        chat(5, bad, None).unwrap_err();
    }
    c.execute(
        "UPDATE ai_javis_chats SET session_id_hex = ?1",
        ["g".repeat(32)],
    )
    .unwrap_err();
    c.execute(
        "UPDATE ai_javis_chats SET session_id_hex = ?1",
        ["a".repeat(31)],
    )
    .unwrap_err();
    c.execute(
        "UPDATE ai_javis_chats SET session_id_hex = ?1",
        ["0123456789abcdef0123456789abcdef"],
    )
    .unwrap();
    c.execute("UPDATE ai_javis_chats SET ai_conversation_id = 2", [])
        .unwrap_err(); // doi sang chat khong phai javis
    let e = c
        .execute(
            "UPDATE ai_conversations SET provider = 'openai' WHERE ai_conversation_id = 4",
            [],
        )
        .unwrap_err();
    assert!(e.to_string().contains("ai_javis_chat_provider"), "{e}");
    c.execute("INSERT INTO ai_javis_chats (ai_conversation_id, session_key, brain_path_snapshot) VALUES (5, 'wxyz0123', '')", []).unwrap_err();
    // xoa brain: chat cu giu snapshot, brain_id ve NULL, brain mac dinh ve NULL
    c.execute("DELETE FROM javis_ask_brains WHERE brain_id = 1", [])
        .unwrap();
    assert_eq!(n("SELECT count(*) FROM ai_javis_chats WHERE ai_conversation_id = 4 AND brain_id IS NULL AND brain_path_snapshot = '/srv/brains/b1/'"), 1);
    assert_eq!(
        n("SELECT count(*) FROM javis_ask_settings WHERE default_brain_id IS NULL"),
        1
    );
    assert_eq!(n("SELECT count(*) FROM pragma_foreign_key_check"), 0);

    // ai_javis_turns
    c.execute("INSERT INTO ai_messages (ai_conversation_id, session_id, role, content, message_status, completed_at, created_at) VALUES (4, ?1, 'user', 'hoi', 'completed', 'a', 'a')", [sid(1)]).unwrap();
    let mid = c.last_insert_rowid();
    let turn = |state: &str,
                check: &str,
                seen: Option<&str>,
                ms: Option<i64>,
                chars: i64,
                v: i64| {
        c.execute(
        "INSERT INTO ai_javis_turns (ai_message_id, turn_state, brain_check, server_brain_seen, elapsed_ms, chars_sent, is_verify) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        rusqlite::params![mid, state, check, seen, ms, chars, v])
    };
    turn("bogus", "pending", None, None, 0, 0).unwrap_err();
    turn("answered", "bogus", None, None, 0, 0).unwrap_err();
    turn("answered", "pending", None, Some(-1), 0, 0).unwrap_err();
    turn("answered", "pending", None, None, -1, 0).unwrap_err();
    turn("answered", "pending", None, None, 0, 2).unwrap_err();
    turn("answered", "pending", Some(""), None, 0, 0).unwrap_err();
    for st in [
        "queued",
        "connecting",
        "waiting",
        "still_working",
        "answered",
        "brain_ok",
        "brain_wrong",
        "brain_unconfirmed",
        "failed_server",
        "failed_http",
        "cancelled",
        "timed_out",
        "lost",
    ] {
        turn(st, "pending", None, None, 0, 0).unwrap();
        c.execute("DELETE FROM ai_javis_turns", []).unwrap();
    }
    turn(
        "brain_ok",
        "match",
        Some("/srv/brains/b1"),
        Some(1234),
        321,
        0,
    )
    .unwrap();
    turn("brain_ok", "match", None, None, 0, 0).unwrap_err(); // trung khoa
    assert_eq!(n("SELECT count(*) FROM ai_javis_turns"), 1);
    // xoa chat o app: cascade het, KHONG cham du lieu cu
    c.execute(
        "DELETE FROM ai_conversations WHERE ai_conversation_id = 4",
        [],
    )
    .unwrap();
    assert_eq!(
        n("SELECT count(*) FROM ai_javis_chats") + n("SELECT count(*) FROM ai_javis_turns"),
        0
    );
    assert_eq!(
        n("SELECT count(*) FROM ai_messages WHERE content = 'cau hoi cu'"),
        1
    );
    assert_eq!(n("SELECT count(*) FROM pragma_foreign_key_check"), 0);
    drop(s);
    let _ = std::fs::remove_dir_all(&dir);
}

/// N-7 (V21): DB that o user_version 20 co thuat ngu va phien len 21: moi muc cu thanh 'global', khong mat, khong nhan doi
/// khi mo lai; chi muc duy nhat theo pham vi, trigger khop khoa, xoa du an keo theo thuat ngu cua no nhung giu phien.
#[test]
fn nang_cap_tu_user_version_20_len_21_thuat_ngu_cu_thanh_chung_va_pham_vi_moi_dung() {
    let dir =
        std::env::temp_dir().join(format!("rlt-store-up20-{}-{}", std::process::id(), line!()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let db = dir.join("v20.sqlite");
    let sid = |i: u8| {
        format!("{i}{i}{i}{i}{i}{i}{i}{i}-{i}{i}{i}{i}-4{i}{i}{i}-8{i}{i}{i}-{i}{i}{i}{i}{i}{i}{i}{i}{i}{i}{i}{i}")
    };
    {
        let conn = rusqlite::Connection::open(&db).unwrap();
        for (v, body) in migrations(SCHEMA_SQL)
            .unwrap()
            .into_iter()
            .filter(|(v, _)| *v <= 20)
        {
            conn.execute_batch("PRAGMA foreign_keys = OFF; PRAGMA legacy_alter_table = ON;")
                .unwrap();
            conn.execute_batch(&format!("BEGIN;\n{body}\nCOMMIT;"))
                .unwrap_or_else(|e| panic!("migration {v}: {e}"));
        }
        assert_eq!(
            conn.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            20
        );
        conn.execute(
            "INSERT INTO sessions (session_id, title, started_at, target_lang, listen_langs, audio_source_mode, status, ended_at, created_at, updated_at)
             VALUES (?1, 'Phien', '2026-11-14T10:00:00.000Z', 'pt-PT', '[\"en\"]', 'mixed', 'stopped', '2026-11-14T11:00:00.000Z', 'a', 'a')",
            [sid(1)],
        )
        .unwrap();
        conn.execute_batch(
            "INSERT INTO glossary_terms (term_source, term_target, is_keep_original, term_kind, added_from, source_lang, target_lang, last_used_at, created_at, updated_at)
               VALUES ('Porto', 'Porto', 1, 'term', 'manual', 'en', 'pt-PT', '2026-11-01T00:00:00.000Z', 'c1', 'u1'),
                      ('cloud', 'nuvem', 0, 'product', 'csv', 'en', 'pt-PT', NULL, 'c2', 'u2'),
                      ('Javis', NULL, 1, 'organization', 'quick_save', 'en', 'pt-PT', NULL, 'c3', 'u3');",
        )
        .unwrap();
    }
    let s = Store::open(&db).unwrap();
    assert_eq!(s.user_version().unwrap(), 25);
    let c = s.conn();
    let n = |sql: &str| c.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap();
    // 3 muc cu: con du, thanh Chung, khong ghim, khong du an, khong phien; cac cot cu giu nguyen
    assert_eq!(n("SELECT count(*) FROM glossary_terms"), 3);
    assert_eq!(n("SELECT count(*) FROM glossary_terms WHERE scope = 'global' AND project_id IS NULL AND session_id IS NULL AND is_pinned = 0"), 3);
    assert_eq!(n("SELECT count(*) FROM glossary_terms WHERE term_source = 'Porto' AND is_keep_original = 1 AND last_used_at = '2026-11-01T00:00:00.000Z' AND added_from = 'manual'"), 1);
    assert_eq!(n("SELECT count(*) FROM glossary_terms WHERE term_source = 'cloud' AND term_kind = 'product' AND term_target = 'nuvem'"), 1);
    assert_eq!(
        n("SELECT count(*) FROM glossary_terms_fts WHERE glossary_terms_fts MATCH 'nuvem'"),
        1
    );
    assert_eq!(
        n("SELECT count(*) FROM sessions WHERE glossary_project_id IS NULL"),
        1
    );
    assert_eq!(n("SELECT count(*) FROM glossary_projects"), 0);
    assert_eq!(
        n("SELECT count(*) FROM schema_migrations WHERE version = 21 AND note LIKE 'N-7%'"),
        1
    );
    assert_eq!(n("SELECT count(*) FROM pragma_foreign_key_check"), 0);
    assert_eq!(
        c.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
    // trung trong cung pham vi Chung van bi chan (khong phan biet hoa thuong)
    c.execute(
        "INSERT INTO glossary_terms (term_source, term_target, source_lang, target_lang, created_at, updated_at) VALUES ('PORTO', 'x', 'en', 'pt-PT', 'a', 'a')",
        [],
    )
    .unwrap_err();
    // du an: ten duy nhat khong phan biet hoa thuong; cung chu o du an khong va cham voi Chung
    c.execute(
        "INSERT INTO glossary_projects (name, created_at, updated_at) VALUES ('Acme', 'a', 'a')",
        [],
    )
    .unwrap();
    c.execute(
        "INSERT INTO glossary_projects (name, created_at, updated_at) VALUES ('ACME', 'a', 'a')",
        [],
    )
    .unwrap_err();
    assert_eq!(
        n("SELECT use_global * 100 + send_to_soniox * 10 + send_to_ai FROM glossary_projects"),
        110
    );
    c.execute(
        "INSERT INTO glossary_terms (term_source, term_target, source_lang, target_lang, scope, project_id, created_at, updated_at)
         VALUES ('Porto', 'Oporto', 'en', 'pt-PT', 'project', 1, 'a', 'a')",
        [],
    )
    .unwrap();
    c.execute(
        "INSERT INTO glossary_terms (term_source, term_target, source_lang, target_lang, scope, project_id, created_at, updated_at)
         VALUES ('porto', 'x', 'en', 'pt-PT', 'project', 1, 'a', 'a')",
        [],
    )
    .unwrap_err();
    // muc cuoc hop: gan phien va nhap (session_id NULL) la hop le; moi cap (phien, chu) duy nhat
    let meeting = |session: &str, src: &str| {
        c.execute(
            "INSERT INTO glossary_terms (term_source, term_target, source_lang, target_lang, scope, session_id, created_at, updated_at)
             VALUES (?1, 'y', 'en', 'pt-PT', 'meeting', ?2, 'a', 'a')",
            rusqlite::params![src, session],
        )
    };
    meeting(&sid(1), "Porto").unwrap();
    meeting(&sid(1), "Porto").unwrap_err();
    c.execute(
        "INSERT INTO glossary_terms (term_source, term_target, source_lang, target_lang, scope, created_at, updated_at) VALUES ('draft', 'z', 'en', 'pt-PT', 'meeting', 'a', 'a')",
        [],
    )
    .unwrap();
    // trigger: scope khong khop khoa bi tu choi
    c.execute(
        "INSERT INTO glossary_terms (term_source, term_target, source_lang, target_lang, scope, created_at, updated_at) VALUES ('k', 'z', 'en', 'pt-PT', 'project', 'a', 'a')",
        [],
    )
    .unwrap_err();
    c.execute(
        "INSERT INTO glossary_terms (term_source, term_target, source_lang, target_lang, scope, project_id, created_at, updated_at) VALUES ('k', 'z', 'en', 'pt-PT', 'global', 1, 'a', 'a')",
        [],
    )
    .unwrap_err();
    c.execute(
        "UPDATE glossary_terms SET project_id = 1 WHERE term_source = 'cloud'",
        [],
    )
    .unwrap_err();
    // gan phien vao du an, xoa du an: thuat ngu cua du an mat, phien con, phien chi mat lien ket
    c.execute(
        "UPDATE sessions SET glossary_project_id = 1 WHERE session_id = ?1",
        [sid(1)],
    )
    .unwrap();
    c.execute(
        "DELETE FROM glossary_projects WHERE glossary_project_id = 1",
        [],
    )
    .unwrap();
    assert_eq!(
        n("SELECT count(*) FROM glossary_terms WHERE scope = 'project'"),
        0
    );
    assert_eq!(
        n("SELECT count(*) FROM glossary_terms WHERE scope = 'global'"),
        3
    );
    assert_eq!(
        n("SELECT count(*) FROM sessions WHERE glossary_project_id IS NULL"),
        1
    );
    // xoa phien keo theo muc cuoc hop cua no, giu nhap va Chung
    c.execute("DELETE FROM sessions WHERE session_id = ?1", [sid(1)])
        .unwrap();
    assert_eq!(n("SELECT count(*) FROM glossary_terms WHERE scope = 'meeting' AND session_id IS NOT NULL"), 0);
    assert_eq!(
        n("SELECT count(*) FROM glossary_terms WHERE scope = 'meeting' AND session_id IS NULL"),
        1
    );
    drop(s);
    // mo lai khong chay lai migration, khong nhan doi
    let s2 = Store::open(&db).unwrap();
    assert_eq!(s2.user_version().unwrap(), 25);
    let total: i64 = s2
        .conn()
        .query_row("SELECT count(*) FROM glossary_terms", [], |r| r.get(0))
        .unwrap();
    assert_eq!(total, 4);
    let mig: i64 = s2
        .conn()
        .query_row(
            "SELECT count(*) FROM schema_migrations WHERE version = 21",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(mig, 1);
    std::fs::remove_dir_all(dir).ok();
}
