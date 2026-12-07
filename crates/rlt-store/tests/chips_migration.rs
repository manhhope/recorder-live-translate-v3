//! Hanh dong nhanh: nang cap tu user_version 23 len 24 (AC-160.10). Dung DB cu bang chinh schema nhung (khoi 10..23),
//! dat du lieu that (prompt da sua, prompt dai qua 1.000, chat co luot chip), mo bang Store roi kiem tung dieu.
use rlt_store::*;

const SID: &str = "33333333-3333-4333-8333-333333333333";

fn db_v23(path: &std::path::Path) {
    let mut conn = rusqlite::Connection::open(path).unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    let sql: String = migrations(SCHEMA_SQL)
        .unwrap()
        .into_iter()
        .filter(|(n, _)| *n <= 23)
        .map(|(n, body)| format!("-- @@MIGRATION {n} BEGIN\n{body}-- @@MIGRATION {n} END\n"))
        .collect();
    migrate_with_schema(&mut conn, &sql).unwrap();
    let v: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
    assert_eq!(v, 23);
    let now = "2026-12-01T10:00:00.000Z";
    // 3 prompt: tom tat sua tay ngan, giai thich de mac dinh (NULL), viec can lam dai 1.500 ky tu
    let long = "y".repeat(1500);
    conn.execute("UPDATE ai_chip_prompts SET prompt_text = 'My own summary prompt.' WHERE chip_kind = 'summary'", []).unwrap();
    conn.execute("UPDATE ai_chip_prompts SET prompt_text = ?1 WHERE chip_kind = 'action_items'", [&long]).unwrap();
    conn.execute(
        "INSERT INTO sessions (session_id, title, started_at, target_lang, created_at, updated_at) VALUES (?1, 'Hop', ?2, 'vi', ?2, ?2)",
        rusqlite::params![SID, now],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO ai_conversations (session_id, provider, created_at, updated_at) VALUES (?1, 'openai', ?2, ?2)",
        rusqlite::params![SID, now],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO ai_messages (ai_conversation_id, session_id, role, chip_kind, content, message_status, created_at, completed_at) \
         VALUES (1, ?1, 'user', 'summary', 'Summarise it.', 'completed', ?2, ?2)",
        rusqlite::params![SID, now],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO ai_messages (ai_conversation_id, session_id, role, reply_to_message_id, content, message_status, created_at, completed_at) \
         VALUES (1, ?1, 'assistant', 1, 'Here is the summary about zebra budgets.', 'completed', ?2, ?2)",
        rusqlite::params![SID, now],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO ai_messages (ai_conversation_id, session_id, role, content, message_status, created_at, completed_at) \
         VALUES (1, ?1, 'user', 'typed question', 'completed', ?2, ?2)",
        rusqlite::params![SID, now],
    )
    .unwrap();
}

#[test]
fn nang_cap_tu_23_len_24_giu_prompt_cat_1000_giu_thu_tu_va_lich_su_chat() {
    let dir = std::env::temp_dir().join(format!("rlt-chips-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("rlt.db");
    let _ = std::fs::remove_file(&path);
    db_v23(&path);

    let s = Store::open(&path).unwrap();
    assert_eq!(s.user_version().unwrap(), 25);
    let conn = s.conn();
    // bang cu da bo
    let old: i64 = conn
        .query_row("SELECT count(*) FROM sqlite_master WHERE name = 'ai_chip_prompts'", [], |r| r.get(0))
        .unwrap();
    assert_eq!(old, 0);
    // 3 chip dung thu tu cu, ten NULL, khung 0
    type Row = (String, i64, Option<String>, Option<String>, i64);
    let rows: Vec<Row> = conn
        .prepare("SELECT origin, position, name, prompt_text, window_minutes FROM ai_chips ORDER BY position")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))
        .unwrap()
        .collect::<std::result::Result<_, rusqlite::Error>>()
        .unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(
        rows.iter().map(|r| (r.0.as_str(), r.1)).collect::<Vec<_>>(),
        [("summary", 0), ("explain", 1), ("action_items", 2)]
    );
    assert!(rows.iter().all(|r| r.2.is_none() && r.4 == 0));
    assert_eq!(rows[0].3.as_deref(), Some("My own summary prompt."), "prompt da sua giu nguyen");
    assert_eq!(rows[1].3, None, "prompt mac dinh van theo mac dinh");
    assert_eq!(rows[2].3.as_ref().map(|p| p.chars().count()), Some(1000), "prompt 1.500 ky tu bi cat con 1.000");
    // cai dat moi co gia tri mac dinh
    let (mode, name): (String, Option<String>) = conn
        .query_row("SELECT ai_reply_lang_mode, ai_my_name FROM settings", [], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap();
    assert_eq!((mode.as_str(), name), ("target", None));
    // lich su chat con nguyen: 3 tin, chip_kind cu, chip_label NULL, tim kiem toan van van chay
    let msgs: Vec<(String, Option<String>, Option<String>, String)> = conn
        .prepare("SELECT role, chip_kind, chip_label, content FROM ai_messages ORDER BY ai_message_id")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .unwrap()
        .collect::<std::result::Result<_, rusqlite::Error>>()
        .unwrap();
    assert_eq!(msgs.len(), 3);
    assert_eq!(msgs[0], ("user".into(), Some("summary".into()), None, "Summarise it.".into()));
    assert_eq!(msgs[2].1, None);
    let hits: i64 = conn
        .query_row(
            "SELECT count(*) FROM ai_messages_fts WHERE ai_messages_fts MATCH 'zebra'",
            [],
            |r| r.get(0),
        )
        .unwrap_or(-1);
    assert_eq!(hits, 1, "chi muc FTS cua ai_messages van chay sau khi dung lai bang");
    // CHECK moi: tin chip 1.500 ky tu va chip_kind moi duoc nhan; 1.501 thi khong
    let ins = |kind: &str, n: usize| {
        conn.execute(
            "INSERT INTO ai_messages (ai_conversation_id, session_id, role, chip_kind, chip_label, content, message_status, created_at, completed_at) \
             VALUES (1, ?1, 'user', ?2, 'What now', ?3, 'completed', '2026-12-01T10:00:00.000Z', '2026-12-01T10:00:00.000Z')",
            rusqlite::params![SID, kind, "z".repeat(n)],
        )
    };
    assert!(ins("what_now", 1500).is_ok());
    assert!(ins("custom", 10).is_ok());
    assert!(ins("custom", 1501).is_err());
    assert!(ins("bogus", 10).is_err());
    drop(s);
    // mo lan 2: khong chay lai migration, du lieu khong doi
    let again = Store::open(&path).unwrap();
    let n: i64 = again.conn().query_row("SELECT count(*) FROM ai_chips", [], |r| r.get(0)).unwrap();
    assert_eq!(n, 3);
    let _ = std::fs::remove_dir_all(&dir);
}
