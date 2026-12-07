//! Bo chon ngon ngu: nang cap user_version 24 len 25 them 'vi' vao CHECK cua settings.ui_language.
//! Dung DB cu bang chinh schema nhung (khoi 10..24), dat du lieu that roi mo bang Store.
use rlt_store::*;

fn db_v24(path: &std::path::Path, ui: &str) {
    let mut conn = rusqlite::Connection::open(path).unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    let sql: String = migrations(SCHEMA_SQL)
        .unwrap()
        .into_iter()
        .filter(|(n, _)| *n <= 24)
        .map(|(n, body)| format!("-- @@MIGRATION {n} BEGIN\n{body}-- @@MIGRATION {n} END\n"))
        .collect();
    migrate_with_schema(&mut conn, &sql).unwrap();
    let v: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
    assert_eq!(v, 24);
    // ban 24 chua nhan 'vi'
    assert!(conn.execute("UPDATE settings SET ui_language = 'vi'", []).is_err());
    conn.execute(
        "UPDATE settings SET ui_language = ?1, record_target_lang = 'es', ai_my_name = 'Lan', segment_max_words = 90, quick_target_lang = 'fr'",
        [ui],
    )
    .unwrap();
}

fn tmp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("rlt-uilang-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("rlt.db");
    let _ = std::fs::remove_file(&path);
    path
}

fn ui_language(s: &Store) -> String {
    s.conn().query_row("SELECT ui_language FROM settings WHERE settings_id = 1", [], |r| r.get(0)).unwrap()
}

#[test]
fn nang_cap_24_len_25_giu_lua_chon_cu_en_va_pt_va_moi_cot() {
    for ui in ["en", "pt-PT"] {
        let path = tmp(&ui.replace('-', ""));
        db_v24(&path, ui);
        let s = Store::open(&path).unwrap();
        assert_eq!(s.user_version().unwrap(), 25);
        assert_eq!(ui_language(&s), ui, "nguoi dung cu giu nguyen ngon ngu da chon");
        let (t, n, w, q): (String, String, i64, String) = s
            .conn()
            .query_row(
                "SELECT record_target_lang, ai_my_name, segment_max_words, quick_target_lang FROM settings WHERE settings_id = 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .unwrap();
        assert_eq!((t.as_str(), n.as_str(), w, q.as_str()), ("es", "Lan", 90, "fr"));
        // sau khi nang cap ghi duoc 'vi', gia tri la van bi chan
        s.conn().execute("UPDATE settings SET ui_language = 'vi'", []).unwrap();
        assert_eq!(ui_language(&s), "vi");
        assert!(s.conn().execute("UPDATE settings SET ui_language = 'fr'", []).is_err());
        // khong con bang tam, foreign key con nguyen
        let tmp_tables: i64 = s
            .conn()
            .query_row("SELECT count(*) FROM sqlite_master WHERE name = 'settings_new'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(tmp_tables, 0);
        let broken: i64 = s.conn().query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |r| r.get(0)).unwrap();
        assert_eq!(broken, 0);
    }
}

#[test]
fn db_moi_o_ban_25_nhan_ca_ba_ngon_ngu() {
    let path = tmp("moi");
    let s = Store::open(&path).unwrap();
    assert_eq!(s.user_version().unwrap(), 25);
    for ui in ["vi", "en", "pt-PT"] {
        s.conn().execute("UPDATE settings SET ui_language = ?1", [ui]).unwrap();
        assert_eq!(ui_language(&s), ui);
    }
    assert!(s.conn().execute("UPDATE settings SET ui_language = 'de'", []).is_err());
}
