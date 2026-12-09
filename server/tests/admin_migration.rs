//! Migration 0004 (dashboard quan tri): len tren DB trong, len tren DB user_version 3 co du lieu app,
//! chay lai khong loi, .down.sql ve dung schema sau 0003, trigger audit.
use rlt_account_server::db;
use rusqlite::Connection;

const M1: &str = include_str!("../migrations/0001_init.sql");
const M2: &str = include_str!("../migrations/0002_chong_quen_tat_phien.sql");
const M3: &str = include_str!("../migrations/0003_internal_test.sql");

fn tmp(name: &str) -> String {
    let d = std::env::temp_dir().join(format!("rlt-admin-mig-{}-{}", std::process::id(), name));
    let _ = std::fs::remove_file(&d);
    let _ = std::fs::remove_file(format!("{}-wal", d.display()));
    let _ = std::fs::remove_file(format!("{}-shm", d.display()));
    d.to_string_lossy().into_owned()
}

/// DB dung nhu may that truoc dashboard: chay 0001..0003 bang tay, user_version = 3.
fn v3_db(path: &str) -> Connection {
    let c = Connection::open(path).unwrap();
    c.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;").unwrap();
    for (i, sql) in [M1, M2, M3].iter().enumerate() {
        c.execute_batch(&format!("BEGIN; {sql}\nPRAGMA user_version = {}; COMMIT;", i + 1)).unwrap();
    }
    c
}

fn uv(c: &Connection) -> i64 {
    c.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap()
}

fn integrity(c: &Connection) {
    let ok: String = c.query_row("PRAGMA integrity_check", [], |r| r.get(0)).unwrap();
    assert_eq!(ok, "ok");
    let n: i64 = c.query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |r| r.get(0)).unwrap();
    assert_eq!(n, 0, "foreign_key_check phai rong");
}

fn count(c: &Connection, sql: &str) -> i64 {
    c.query_row(sql, [], |r| r.get(0)).unwrap()
}

/// Toan bo schema (loai, ten, sql chuan hoa khoang trang), bo qua bang noi bo cua sqlite.
fn schema(c: &Connection) -> Vec<(String, String, String)> {
    let mut st = c
        .prepare("SELECT type, name, COALESCE(sql,'') FROM sqlite_master WHERE name NOT LIKE 'sqlite_%' ORDER BY type, name")
        .unwrap();
    st.query_map([], |r| {
        let sql: String = r.get(2)?;
        Ok((r.get(0)?, r.get(1)?, sql.split_whitespace().collect::<Vec<_>>().join(" ")))
    })
    .unwrap()
    .map(|x| x.unwrap())
    .collect()
}

#[test]
fn len_tren_db_trong() {
    let c = db::open(None).unwrap();
    assert_eq!(uv(&c), 6);
    integrity(&c);
    assert_eq!(count(&c, "SELECT COUNT(*) FROM audit_action_code"), 34);
    assert_eq!(count(&c, "SELECT COUNT(*) FROM admin_user"), 0);
    assert_eq!(count(&c, "SELECT COUNT(*) FROM alert_rule"), 23);
}

#[test]
fn len_tren_db_v3_co_du_lieu_app() {
    let p = tmp("v3data");
    {
        let c = v3_db(&p);
        c.execute_batch(
            "INSERT INTO account (id, google_sub, email, opaque_ref, plan, status, terms_version, terms_accepted_at, created_at)
             VALUES ('a1','sub1','x@example.com','ref1','trial','active','t1',1000,1000);",
        )
        .unwrap();
        assert_eq!(uv(&c), 3);
    }
    let c = db::open(Some(&p)).unwrap();
    assert_eq!(uv(&c), 6);
    integrity(&c);
    assert_eq!(count(&c, "SELECT COUNT(*) FROM account WHERE id='a1'"), 1, "du lieu app con nguyen");
    assert_eq!(count(&c, "SELECT COUNT(*) FROM audit_action_code"), 34);
    assert_eq!(count(&c, "SELECT COUNT(*) FROM v_account_directory"), 1);
}

#[test]
fn chay_lai_khong_loi_va_khong_doi_gi() {
    let p = tmp("idem");
    let a = {
        let c = db::open(Some(&p)).unwrap();
        schema(&c)
    };
    let c = db::open(Some(&p)).unwrap();
    assert_eq!(uv(&c), 6);
    assert_eq!(schema(&c), a);
    assert_eq!(count(&c, "SELECT COUNT(*) FROM alert_rule"), 23, "hat giong khong bi chen lan hai");
    integrity(&c);
}

#[test]
fn down_ve_dung_schema_sau_0003() {
    let p3 = tmp("down-ref");
    let want = schema(&v3_db(&p3));
    let p4 = tmp("down-up");
    let c = db::open(Some(&p4)).unwrap();
    assert_ne!(schema(&c), want, "len 4 phai doi schema");
    c.execute_batch(&format!("BEGIN; {}\nPRAGMA user_version = 5; COMMIT;", db::DOWN_0006)).unwrap();
    c.execute_batch(&format!("BEGIN; {}\nPRAGMA user_version = 4; COMMIT;", db::DOWN_0005)).unwrap();
    c.execute_batch(&format!("BEGIN; {}\nPRAGMA user_version = 3; COMMIT;", db::DOWN_0004)).unwrap();
    assert_eq!(uv(&c), 3);
    assert_eq!(schema(&c), want, "sau down phai trung schema 0003 tung dong sqlite_master");
    integrity(&c);
}

#[test]
fn down_0005_ve_dung_schema_sau_0004() {
    // DB tham chieu: chay 0001..0004 bang tay (user_version = 4), khong qua runner.
    let pref = tmp("down5-ref");
    let want = {
        let c = v3_db(&pref);
        c.execute_batch(&format!("BEGIN; {}\nPRAGMA user_version = 4; COMMIT;", include_str!("../migrations/0004_admin_dashboard.sql"))).unwrap();
        schema(&c)
    };
    let c = db::open(Some(&tmp("down5-up"))).unwrap();
    assert_ne!(schema(&c), want, "0005 phai doi schema");
    c.execute_batch(&format!("BEGIN; {}\nPRAGMA user_version = 5; COMMIT;", db::DOWN_0006)).unwrap();
    c.execute_batch(&format!("BEGIN; {}\nPRAGMA user_version = 4; COMMIT;", db::DOWN_0005)).unwrap();
    assert_eq!(uv(&c), 4);
    assert_eq!(schema(&c), want, "sau down 0005 phai trung schema 0004 tung dong sqlite_master");
    integrity(&c);
}

#[test]
fn outbox_khong_co_cot_noi_dung_tin() {
    let c = db::open(None).unwrap();
    for table in ["alert_outbox", "alert_delivery", "alert_event"] {
        let cols: Vec<String> = c.prepare(&format!("SELECT name FROM pragma_table_info('{table}')")).unwrap().query_map([], |r| r.get(0)).unwrap().map(|x| x.unwrap()).collect();
        for banned in ["text", "message", "body", "content", "msg"] {
            assert!(!cols.iter().any(|n| n == banned), "{table} khong duoc co cot {banned}: {cols:?}");
        }
    }
}

#[test]
fn audit_chi_them_va_ma_la_bi_tu_choi() {
    let c = db::open(None).unwrap();
    c.execute_batch("INSERT INTO admin_user (id, email, role, active, created_at, synced_at) VALUES ('u1','o@example.com','owner',1,1,1);").unwrap();
    let ins = |action: &str| {
        c.execute(
            "INSERT INTO admin_audit_log (ts, actor_email, actor_role, action, result) VALUES (1, 'o@example.com', 'owner', ?1, 'ok')",
            rusqlite::params![action],
        )
    };
    ins("admin.login").expect("ma hop le phai chen duoc");
    assert!(ins("khong.co.ma.nay").is_err(), "ma la bi trigger audit_action_known chan");
    assert!(c.execute("UPDATE admin_audit_log SET result='fail'", []).is_err(), "UPDATE bi chan");
    // Dong duoi 12 thang khong xoa duoc; dong qua 366 ngay (ts = 1) duoc phep xoa theo thiet ke AC-AD03.6.
    c.execute(
        "INSERT INTO admin_audit_log (ts, actor_email, actor_role, action, result) VALUES (CAST(strftime('%s','now') AS INTEGER), 'o@example.com', 'owner', 'admin.logout', 'ok')",
        [],
    )
    .unwrap();
    assert!(c.execute("DELETE FROM admin_audit_log WHERE action='admin.logout'", []).is_err(), "DELETE dong moi bi chan");
    assert_eq!(c.execute("DELETE FROM admin_audit_log WHERE ts = 1", []).unwrap(), 1, "dong qua 12 thang xoa duoc");
}

#[test]
fn down_0006_ve_dung_schema_sau_0005() {
    // DB tham chieu: len 0001..0005 bang tay (user_version = 5).
    let want = {
        let c = v3_db(&tmp("down6-ref"));
        c.execute_batch(&format!("BEGIN; {}\nPRAGMA user_version = 4; COMMIT;", include_str!("../migrations/0004_admin_dashboard.sql"))).unwrap();
        c.execute_batch(&format!("BEGIN; {}\nPRAGMA user_version = 5; COMMIT;", include_str!("../migrations/0005_alert_outbox.sql"))).unwrap();
        schema(&c)
    };
    let c = db::open(Some(&tmp("down6-up"))).unwrap();
    assert_ne!(schema(&c), want, "0006 phai doi schema");
    assert_eq!(count(&c, "SELECT COUNT(*) FROM sqlite_master WHERE name = 'capacity_event'"), 1);
    c.execute_batch(&format!("BEGIN; {}\nPRAGMA user_version = 5; COMMIT;", db::DOWN_0006)).unwrap();
    assert_eq!(uv(&c), 5);
    assert_eq!(schema(&c), want, "sau down 0006 phai trung schema 0005 tung dong sqlite_master");
    integrity(&c);
    // len lai sach sau khi xuong
    c.execute_batch(&format!("BEGIN; {}\nPRAGMA user_version = 6; COMMIT;", include_str!("../migrations/0006_capacity_event.sql"))).unwrap();
    assert_eq!(uv(&c), 6);
}
