//! Mo CSDL va chay migration (SQLite cho gia lap; SQL trong migrations/ chuyen duoc sang Postgres).

use rusqlite::Connection;

const MIGRATIONS: [&str; 4] = [
    include_str!("../migrations/0001_init.sql"),
    include_str!("../migrations/0002_chong_quen_tat_phien.sql"),
    include_str!("../migrations/0003_internal_test.sql"),
    include_str!("../migrations/0004_admin_dashboard.sql"),
];

/// SQL xuong tu buoc 4 ve schema sau 0003 (chi dung trong test va khi chu can lui; runner khong tu chay).
pub const DOWN_0004: &str = include_str!("../migrations/0004_admin_dashboard.down.sql");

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
