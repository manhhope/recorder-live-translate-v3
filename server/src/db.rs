//! Mo CSDL va chay migration (SQLite cho gia lap; SQL trong migrations/ chuyen duoc sang Postgres).

use rusqlite::Connection;

const MIGRATIONS: [&str; 6] = [
    include_str!("../migrations/0001_init.sql"),
    include_str!("../migrations/0002_chong_quen_tat_phien.sql"),
    include_str!("../migrations/0003_internal_test.sql"),
    include_str!("../migrations/0004_admin_dashboard.sql"),
    include_str!("../migrations/0005_alert_outbox.sql"),
    include_str!("../migrations/0006_capacity_event.sql"),
];

/// SQL xuong tu buoc 4 ve schema sau 0003 (chi dung trong test va khi chu can lui; runner khong tu chay).
pub const DOWN_0004: &str = include_str!("../migrations/0004_admin_dashboard.down.sql");

/// SQL xuong tu buoc 5 ve schema sau 0004 (M4: hang doi canh bao, token dich vu). Cung cach dung nhu `DOWN_0004`.
pub const DOWN_0005: &str = include_str!("../migrations/0005_alert_outbox.down.sql");

/// SQL xuong tu buoc 6 ve schema sau 0005 (M11a: bang dem capacity_full). Cung cach dung nhu `DOWN_0004`.
pub const DOWN_0006: &str = include_str!("../migrations/0006_capacity_event.down.sql");

pub fn open(path: Option<&str>) -> rusqlite::Result<Connection> {
    let conn = match path {
        Some(p) => Connection::open(p)?,
        None => Connection::open_in_memory()?,
    };
    conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")?;
    migrate(&conn)?;
    Ok(conn)
}

fn migrate(conn: &Connection) -> rusqlite::Result<()> {
    let v: usize = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    for (i, sql) in MIGRATIONS.iter().enumerate().skip(v) {
        conn.execute_batch(&format!("BEGIN; {sql}\nPRAGMA user_version = {}; COMMIT;", i + 1))?;
    }
    Ok(())
}
