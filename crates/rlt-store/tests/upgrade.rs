//! Nang cap CSDL co sao luu/khoi phuc tren FILE SQLite that trong thu muc tam (D5).
//! DB cu duoc dung bang cach chay cac khoi migration toi N-1 tu `docs/schema-v3.sql`, roi chen phien va dong that.

use rlt_store::upgrade::{self, Outcome, UpgradeOpts, KEEP_DAYS};
use rlt_store::{migrate_with_schema, migrations, Store, SCHEMA_SQL};
use rusqlite::Connection;
use std::path::{Path, PathBuf};

struct Tmp(PathBuf);
impl Tmp {
    fn new(tag: &str) -> Tmp {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let p = std::env::temp_dir().join(format!(
            "rlt-upg-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        Tmp(p)
    }
    fn db(&self) -> PathBuf {
        self.0.join("rlt.db")
    }
    fn backups(&self) -> PathBuf {
        self.0.join("backups")
    }
}
impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn latest() -> i64 {
    migrations(SCHEMA_SQL).unwrap().last().unwrap().0
}

/// Schema chi gom cac khoi n <= `upto`.
fn schema_upto(upto: i64) -> String {
    schema_with(upto, "")
}

fn schema_with(upto: i64, extra: &str) -> String {
    let mut s = String::new();
    for (n, body) in migrations(SCHEMA_SQL).unwrap() {
        if n <= upto {
            s.push_str(&format!(
                "-- @@MIGRATION {n} BEGIN\n{body}-- @@MIGRATION {n} END\n"
            ));
        }
    }
    s.push_str(extra);
    s
}

const SESSIONS: [(&str, &str, &str); 2] = [
    ("11111111-1111-4111-8111-111111111111", "Hop A", "xin chao"),
    ("22222222-2222-4222-8222-222222222222", "Hop B", "tam biet"),
];

/// DB o phien ban `latest - 1`, co 2 phien va 4 dong that. Ket noi dong het (khong con WAL).
fn make_old_db(db: &Path) -> i64 {
    let old = latest() - 1;
    let mut c = Connection::open(db).unwrap();
    c.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")
        .ok();
    assert_eq!(migrate_with_schema(&mut c, &schema_upto(old)).unwrap(), old);
    fill(&c);
    old
}

fn fill(c: &Connection) {
    for (id, title, text) in SESSIONS {
        c.execute(
            "INSERT INTO sessions (session_id, title, started_at, ended_at, duration_ms, status, target_lang, created_at, updated_at)
             VALUES (?1, ?2, '2026-12-01T10:00:00.000Z', '2026-12-01T10:05:00.000Z', 300000, 'stopped', 'vi', '2026-12-01T10:00:00.000Z', '2026-12-01T10:05:00.000Z')",
            [id, title],
        )
        .unwrap();
        for seq in 1..=2 {
            c.execute(
                "INSERT INTO caption_lines (session_id, seq, source, offset_ms, source_lang, source_text, translated_text, target_lang, created_at, translation_status)
                 VALUES (?1, ?2, 'mic', ?3, 'en', ?4, ?5, 'vi', '2026-12-01T10:00:01.000Z', 'final')",
                rusqlite::params![id, seq, seq * 1000, format!("{text} {seq}"), format!("dich {text} {seq}")],
            )
            .unwrap();
        }
    }
}

/// Noi dung nghiep vu de so sanh truoc/sau: (session_id, title, [(seq, source_text, translated_text)]).
type Snapshot = Vec<(String, String, Vec<(i64, String, String)>)>;
fn snapshot(db: &Path) -> Snapshot {
    let c = Connection::open_with_flags(db, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let mut st = c
        .prepare("SELECT session_id, title FROM sessions ORDER BY session_id")
        .unwrap();
    let ss: Vec<(String, String)> = st
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    ss.into_iter()
        .map(|(id, t)| {
            let mut q = c
                .prepare("SELECT seq, source_text, translated_text FROM caption_lines WHERE session_id = ?1 ORDER BY seq")
                .unwrap();
            let lines = q
                .query_map([&id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                .unwrap()
                .map(Result::unwrap)
                .collect();
            (id, t, lines)
        })
        .collect()
}

fn version(db: &Path) -> i64 {
    Connection::open_with_flags(db, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .unwrap()
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap()
}

fn has_table(db: &Path, name: &str) -> bool {
    Connection::open_with_flags(db, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .unwrap()
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE type='table' AND name=?1",
            [name],
            |r| r.get::<_, i64>(0),
        )
        .unwrap()
        > 0
}

const NOW_STAMP: &str = "20261206T145000Z";
fn now() -> i64 {
    upgrade::parse_stamp(NOW_STAMP).unwrap()
}
fn plenty(_: &Path) -> Option<u64> {
    Some(u64::MAX)
}

fn opts<'a>(
    t: &'a Tmp,
    free: &'a dyn Fn(&Path) -> Option<u64>,
    allow_no_backup: bool,
) -> UpgradeOpts<'a> {
    // Tra ve tham chieu toi bien tam cua `t.backups()` khong duoc, nen luu duong dan trong `Tmp` bang cach leak nho.
    let dir: &'static Path = Box::leak(t.backups().into_boxed_path());
    UpgradeOpts {
        backups_dir: dir,
        now: now(),
        free_bytes: free,
        allow_no_backup,
    }
}

#[test]
fn plan_does_not_touch_missing_or_current_db() {
    let t = Tmp::new("plan");
    let p = upgrade::plan(&t.db()).unwrap();
    assert!(!p.db_exists && !p.needs_upgrade);
    assert!(!t.db().exists(), "plan khong duoc tao tep DB");
    assert!(!t.0.join("rlt.db-wal").exists());

    // Tep rong: khong co gi de bao ve.
    std::fs::write(t.db(), b"").unwrap();
    assert!(!upgrade::plan(&t.db()).unwrap().needs_upgrade);
    std::fs::remove_file(t.db()).unwrap();

    // DB da la ban moi nhat.
    drop(Store::open(t.db()).unwrap());
    let p = upgrade::plan(&t.db()).unwrap();
    assert!(p.db_exists && !p.needs_upgrade);
    assert_eq!((p.current, p.target), (latest(), latest()));
}

#[test]
fn plan_flags_old_db_and_leaves_bytes_untouched() {
    let t = Tmp::new("plan-old");
    let old = make_old_db(&t.db());
    let before = std::fs::read(t.db()).unwrap();
    let p = upgrade::plan(&t.db()).unwrap();
    assert!(p.needs_upgrade);
    assert_eq!((p.current, p.target), (old, latest()));
    assert_eq!(std::fs::read(t.db()).unwrap(), before);
}

#[test]
fn backup_is_consistent_named_and_holds_wal_content() {
    let t = Tmp::new("backup");
    let old = make_old_db(&t.db());
    // Ket noi con mo, WAL chua checkpoint, co them mot phien chi nam trong WAL.
    let w = Connection::open(t.db()).unwrap();
    w.execute_batch("PRAGMA journal_mode = WAL; PRAGMA wal_autocheckpoint = 0;")
        .ok();
    w.execute(
        "INSERT INTO sessions (session_id, title, started_at, ended_at, duration_ms, status, target_lang, created_at, updated_at)
         VALUES ('33333333-3333-4333-8333-333333333333', 'Chi trong WAL', '2026-12-02T10:00:00.000Z', '2026-12-02T10:01:00.000Z', 1, 'stopped', 'vi', 'x', 'x')",
        [],
    )
    .unwrap();
    let b = upgrade::backup(&t.db(), &t.backups(), now()).unwrap();
    assert_eq!(b.name, format!("rlt-before-v{old}-{NOW_STAMP}.db"));
    assert_eq!(b.from_version, old);
    assert_eq!(b.created_at, "2026-12-06T14:50:00Z");
    assert_eq!(b.keep_until, "2027-01-05T14:50:00Z");
    assert!(b.bytes > 0 && b.path.is_file());
    assert_eq!(version(&b.path), old);
    // Ban sao luu = dung noi dung DB luc do (ke ca phan WAL), khong con tep tam.
    let snap_db = snapshot(&t.db());
    assert_eq!(snapshot(&b.path), snap_db);
    assert!(snap_db.iter().any(|(_, t, _)| t == "Chi trong WAL"));
    let leftovers: Vec<_> = std::fs::read_dir(t.backups())
        .unwrap()
        .flatten()
        .map(|e| e.file_name())
        .collect();
    assert_eq!(leftovers.len(), 1, "{leftovers:?}");
    drop(w);
}

#[test]
fn upgrade_success_keeps_data_and_reports_backup() {
    let t = Tmp::new("ok");
    let old = make_old_db(&t.db());
    let before = snapshot(&t.db());
    match upgrade::run_upgrade(&t.db(), &opts(&t, &plenty, false)) {
        Outcome::Done { from, to, backup } => {
            assert_eq!((from, to), (old, latest()));
            let b = backup.expect("co sao luu");
            assert_eq!(version(&b.path), old);
            assert_eq!(snapshot(&b.path), before);
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(version(&t.db()), latest());
    assert_eq!(snapshot(&t.db()), before, "du lieu van nguyen sau nang cap");
    assert!(
        has_table(&t.db(), "javis_ask_brains"),
        "khoi moi da ap dung"
    );
    // Lan sau khong con can nang cap, va mo bang Store binh thuong duoc.
    assert!(matches!(
        upgrade::run_upgrade(&t.db(), &opts(&t, &plenty, false)),
        Outcome::NotNeeded { .. }
    ));
    drop(Store::open(t.db()).unwrap());
}

#[test]
fn low_space_leaves_db_untouched_and_makes_no_backup() {
    let t = Tmp::new("space");
    let old = make_old_db(&t.db());
    let bytes = std::fs::read(t.db()).unwrap();
    let plan = upgrade::plan(&t.db()).unwrap();
    let low = |_: &Path| Some(5 * 1024 * 1024u64);
    match upgrade::run_upgrade(&t.db(), &opts(&t, &low, false)) {
        Outcome::NeedsSpace { need, free } => {
            assert_eq!(need, plan.need_bytes());
            assert_eq!(free, 5 * 1024 * 1024);
            assert!(need > free);
        }
        other => panic!("{other:?}"),
    }
    // Kiem TRUOC khi test tu mo DB (mot ket noi doc cung tao -wal/-shm rong): plan/run_upgrade khong de lai dau vet nao.
    assert!(!t.0.join("rlt.db-wal").exists() && !t.0.join("rlt.db-shm").exists());
    assert_eq!(
        std::fs::read(t.db()).unwrap(),
        bytes,
        "DB khong bi dung vao"
    );
    assert_eq!(version(&t.db()), old);
    assert!(!t.backups().exists() || std::fs::read_dir(t.backups()).unwrap().next().is_none());
    // Dung nguong: free == need thi du.
    let exact = |_: &Path| Some(plan.need_bytes());
    assert!(matches!(
        upgrade::run_upgrade(&t.db(), &opts(&t, &exact, false)),
        Outcome::Done { .. }
    ));
}

#[test]
fn user_may_continue_without_backup_when_space_is_low() {
    let t = Tmp::new("nobackup");
    make_old_db(&t.db());
    let before = snapshot(&t.db());
    let low = |_: &Path| Some(0u64);
    match upgrade::run_upgrade(&t.db(), &opts(&t, &low, true)) {
        Outcome::Done { backup, .. } => assert!(backup.is_none()),
        other => panic!("{other:?}"),
    }
    assert_eq!(version(&t.db()), latest());
    assert_eq!(snapshot(&t.db()), before);
    assert!(!t.backups().exists());
}

/// Khoi hong o GIUA chuoi: khoi 21 commit, khoi 22 loi. DB da bi doi that (v21 + bang moi) nen phai khoi phuc.
#[test]
fn broken_migration_restores_exact_previous_bytes_and_content() {
    let t = Tmp::new("broken");
    let old = make_old_db(&t.db());
    let before = snapshot(&t.db());
    let n = latest();
    let extra = format!(
        "-- @@MIGRATION {a} BEGIN\nCREATE TABLE hoan_thien_tmp (x INTEGER);\nINSERT INTO hoan_thien_tmp VALUES (1);\nDELETE FROM caption_lines;\nPRAGMA user_version = {a};\n-- @@MIGRATION {a} END\n\
         -- @@MIGRATION {b} BEGIN\nCREATE TABLE khong_co_nghia (;\nPRAGMA user_version = {b};\n-- @@MIGRATION {b} END\n",
        a = n + 1,
        b = n + 2
    );
    // Dat mot WAL cu gia vao de chung to khoi phuc xoa no.
    let schema = schema_with(n, &extra);
    let out = upgrade::run_upgrade_with(&t.db(), &opts(&t, &plenty, false), &schema);
    let Outcome::Failed {
        restored, reason, ..
    } = out
    else {
        panic!("{out:?}")
    };
    assert!(restored);
    assert_eq!(reason, "migrate_failed");
    assert_eq!(version(&t.db()), old);
    assert!(!has_table(&t.db(), "hoan_thien_tmp"));
    // Khoi that moi nhat (25) da chay truoc hai khoi gia; khoi phuc phai tra settings ve CHECK cu (chua nhan 'vi').
    let c = Connection::open(t.db()).unwrap();
    assert!(c.execute("UPDATE settings SET ui_language = 'vi'", []).is_err());
    assert_eq!(
        snapshot(&t.db()),
        before,
        "dong cua phien con nguyen (khoi 21 da xoa het, phai ve lai)"
    );
    let backup = t
        .backups()
        .join(format!("rlt-before-v{old}-{NOW_STAMP}.db"));
    assert_eq!(
        std::fs::read(t.db()).unwrap(),
        std::fs::read(&backup).unwrap(),
        "rlt.db trung tung byte voi ban sao luu"
    );
    assert!(!t.0.join("rlt.db-wal").exists() && !t.0.join("rlt.db-shm").exists());
    // Sau khoi phuc van mo/nang cap duoc voi schema that.
    assert!(matches!(
        upgrade::run_upgrade(&t.db(), &opts(&t, &plenty, false)),
        Outcome::Done { .. }
    ));
}

#[test]
fn failed_verification_also_restores() {
    let t = Tmp::new("verify");
    let old = make_old_db(&t.db());
    let before = snapshot(&t.db());
    let n = latest();
    // Khoi chay tron ven nhung dat user_version khong dung so khoi: buoc kiem tra phai bat.
    let extra = format!(
        "-- @@MIGRATION {a} BEGIN\nCREATE TABLE hoan_thien_tmp (x INTEGER);\nPRAGMA user_version = 999;\n-- @@MIGRATION {a} END\n",
        a = n + 1
    );
    let out =
        upgrade::run_upgrade_with(&t.db(), &opts(&t, &plenty, false), &schema_with(n, &extra));
    let Outcome::Failed {
        restored, reason, ..
    } = out
    else {
        panic!("{out:?}")
    };
    assert!(restored);
    assert_eq!(reason, "version_mismatch");
    assert_eq!(version(&t.db()), old);
    assert!(!has_table(&t.db(), "hoan_thien_tmp"));
    assert_eq!(snapshot(&t.db()), before);
}

#[test]
fn failure_without_backup_reports_not_restored() {
    let t = Tmp::new("nobackup-fail");
    make_old_db(&t.db());
    let n = latest();
    let extra = format!(
        "-- @@MIGRATION {a} BEGIN\nCREATE TABLE khong_co_nghia (;\n-- @@MIGRATION {a} END\n",
        a = n + 1
    );
    let out = upgrade::run_upgrade_with(&t.db(), &opts(&t, &plenty, true), &schema_with(n, &extra));
    assert!(
        matches!(
            out,
            Outcome::Failed {
                restored: false,
                ..
            }
        ),
        "{out:?}"
    );
}

#[test]
fn restore_removes_stale_wal_and_shm() {
    let t = Tmp::new("restore");
    make_old_db(&t.db());
    let b = upgrade::backup(&t.db(), &t.backups(), now()).unwrap();
    std::fs::write(t.0.join("rlt.db-wal"), b"rac").unwrap();
    std::fs::write(t.0.join("rlt.db-shm"), b"rac").unwrap();
    std::fs::write(t.db(), b"hong han").unwrap();
    upgrade::restore_backup(&b.path, &t.db()).unwrap();
    assert!(!t.0.join("rlt.db-wal").exists() && !t.0.join("rlt.db-shm").exists());
    assert_eq!(
        std::fs::read(t.db()).unwrap(),
        std::fs::read(&b.path).unwrap()
    );
    assert_eq!(snapshot(&t.db()).len(), 2);
    assert!(!t.0.join("rlt.db.restore-tmp").exists());
}

fn touch(dir: &Path, name: &str, body: &[u8]) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join(name), body).unwrap();
}

#[test]
fn prune_removes_only_backups_older_than_30_days() {
    let t = Tmp::new("prune");
    let d = t.backups();
    let day = 86_400;
    let name = |v: i64, ago_secs: i64| {
        format!(
            "rlt-before-v{v}-{}.db",
            upgrade::format_stamp(now() - ago_secs)
        )
    };
    let (old31, old30, old29, fresh) = (
        name(18, 31 * day),
        name(19, 30 * day),
        name(19, 29 * day),
        name(19, 0),
    );
    let just_over = name(17, 30 * day + 1);
    for n in [&old31, &old30, &old29, &fresh, &just_over] {
        touch(&d, n, b"x");
    }
    // Tep khong dung mau khong bao gio bi dung toi.
    touch(&d, "ghi-chu.txt", b"x");
    touch(&d, "rlt-before-v19-hong.db", b"x");
    touch(&d, "rlt-before-v19-20200101T000000Z.db.tmp", b"x");
    assert_eq!(KEEP_DAYS, 30);
    let gone = upgrade::prune(&d, now(), KEEP_DAYS);
    let mut want = vec![old31.clone(), just_over.clone()];
    want.sort();
    assert_eq!(gone, want);
    for keep in [&old30, &old29, &fresh] {
        assert!(d.join(keep).exists(), "{keep}");
    }
    for g in [&old31, &just_over] {
        assert!(!d.join(g).exists(), "{g}");
    }
    for other in [
        "ghi-chu.txt",
        "rlt-before-v19-hong.db",
        "rlt-before-v19-20200101T000000Z.db.tmp",
    ] {
        assert!(d.join(other).exists(), "{other}");
    }
    assert!(upgrade::prune(&t.0.join("khong-co"), now(), 30).is_empty());
}

#[test]
fn list_is_newest_first_with_keep_until_and_delete_all_counts() {
    let t = Tmp::new("list");
    let d = t.backups();
    let a = "rlt-before-v18-20261101T080000Z.db";
    let b = "rlt-before-v19-20261205T090000Z.db";
    touch(&d, a, &[0u8; 10]);
    touch(&d, b, &[0u8; 25]);
    touch(&d, "ghi-chu.txt", b"x");
    touch(&d, "rlt-before-v19-20261205T090000Z.db.tmp", b"x");
    let l = upgrade::list(&d);
    assert_eq!(l.len(), 2);
    assert_eq!(l[0].name, b);
    assert_eq!(l[0].bytes, 25);
    assert_eq!(l[0].created_at, "2026-12-05T09:00:00Z");
    assert_eq!(l[0].keep_until, "2027-01-04T09:00:00Z");
    assert_eq!(l[1].name, a);
    let json = serde_json::to_value(&l[0]).unwrap();
    assert!(json.get("createdAt").is_some() && json.get("keepUntil").is_some());
    assert_eq!(upgrade::delete_all(&d), 2);
    assert!(upgrade::list(&d).is_empty());
    assert!(d.join("ghi-chu.txt").exists());
    assert!(!d.join("rlt-before-v19-20261205T090000Z.db.tmp").exists());
    assert_eq!(upgrade::delete_all(&t.0.join("khong-co")), 0);
}
