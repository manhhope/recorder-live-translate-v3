//! Nang cap CSDL co sao luu truoc va khoi phuc khi hong (D5).
//!
//! Luong: `plan` (chi doc) -> `backup` (checkpoint WAL + `VACUUM INTO`, kiem tra lai ban sao) -> migrate -> kiem tra
//! (`quick_check`, `foreign_key_check`, `user_version`) -> neu BAT CU buoc nao loi thi CHEP BAN SAO LUU DE LAI `rlt.db`
//! (xoa `-wal`/`-shm` cu truoc) va bao `Failed { restored }`. Thieu cho trong thi KHONG dung vao DB (`NeedsSpace`),
//! tru khi nguoi dung chu dong chon tiep tuc khong sao luu (`allow_no_backup`).
//!
//! Ten ban sao luu: `rlt-before-v<phien ban cu>-<YYYYMMDDTHHMMSSZ>.db` (gio UTC). Moc thoi gian doc lai tu TEN de don dep,
//! nen `prune`/`delete_all` chi dung toi tep dung mau ten nay. Thong diep loi khong chua duong dan va khong chua noi dung phien.

use crate::error::{Result, StoreError};
use crate::migrate::{self, SCHEMA_SQL};
use rusqlite::{Connection, OpenFlags};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

/// Giu ban sao luu bao nhieu ngay.
pub const KEEP_DAYS: i64 = 30;
/// Bien an toan cong them vao (db + wal) khi tinh cho trong can co.
pub const SPACE_MARGIN_BYTES: u64 = 10 * 1024 * 1024;
const PREFIX: &str = "rlt-before-v";

fn io_err(what: &str, e: impl std::fmt::Display) -> StoreError {
    StoreError::Io(format!("{what}: {e}"))
}

// ---------------------------------------------------------------- thoi gian (khong phu thuoc crate lich)

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// `20261206T145000Z` cua mot thoi diem Unix (giay).
pub fn format_stamp(epoch: i64) -> String {
    let (y, m, d) = civil_from_days(epoch.div_euclid(86_400));
    let r = epoch.rem_euclid(86_400);
    format!(
        "{y:04}{m:02}{d:02}T{:02}{:02}{:02}Z",
        r / 3600,
        r % 3600 / 60,
        r % 60
    )
}

/// Nguoc cua [`format_stamp`]; None neu khong dung dinh dang hoac ngay/gio vo ly.
pub fn parse_stamp(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() != 16 || b[8] != b'T' || b[15] != b'Z' {
        return None;
    }
    if !b[..8].iter().chain(&b[9..15]).all(u8::is_ascii_digit) {
        return None;
    }
    let n = |r: std::ops::Range<usize>| s[r].parse::<i64>().ok();
    let (y, mo, d, h, mi, se) = (
        n(0..4)?,
        n(4..6)?,
        n(6..8)?,
        n(9..11)?,
        n(11..13)?,
        n(13..15)?,
    );
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || se > 59 {
        return None;
    }
    let days = days_from_civil(y, mo, d);
    // Ngay vo ly (30/02...) khong quay lai dung ngay ban dau.
    if civil_from_days(days) != (y, mo, d) {
        return None;
    }
    Some(days * 86_400 + h * 3600 + mi * 60 + se)
}

/// `2026-12-06T14:50:00Z`
pub fn rfc3339(epoch: i64) -> String {
    let s = format_stamp(epoch);
    format!(
        "{}-{}-{}T{}:{}:{}Z",
        &s[0..4],
        &s[4..6],
        &s[6..8],
        &s[9..11],
        &s[11..13],
        &s[13..15]
    )
}

fn backup_name(from: i64, now: i64) -> String {
    format!("{PREFIX}{from}-{}.db", format_stamp(now))
}

/// `(phien ban cu, moc tao)` doc tu ten ban sao luu; None neu ten khong dung mau (tep la khong bao gio bi dong toi).
pub fn parse_backup_name(name: &str) -> Option<(i64, i64)> {
    let rest = name.strip_prefix(PREFIX)?.strip_suffix(".db")?;
    let (v, stamp) = rest.split_once('-')?;
    if v.is_empty() || !v.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((v.parse().ok()?, parse_stamp(stamp)?))
}

// ---------------------------------------------------------------- ke hoach

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub db_exists: bool,
    /// `PRAGMA user_version` hien tai (0 neu chua co tep).
    pub current: i64,
    /// Phien ban moi nhat ma ban app nay biet.
    pub target: i64,
    pub db_bytes: u64,
    pub wal_bytes: u64,
    /// Co du lieu that can bao ve va con phien ban cu hon. DB chua co hoac rong thi false (mo la tao moi, khong mat gi).
    pub needs_upgrade: bool,
}

impl Plan {
    /// Cho trong can co de sao luu: db + wal + bien 10 MB.
    pub fn need_bytes(&self) -> u64 {
        self.db_bytes
            .saturating_add(self.wal_bytes)
            .saturating_add(SPACE_MARGIN_BYTES)
    }
}

fn wal_path(db: &Path) -> PathBuf {
    let mut s = db.as_os_str().to_owned();
    s.push("-wal");
    PathBuf::from(s)
}

fn shm_path(db: &Path) -> PathBuf {
    let mut s = db.as_os_str().to_owned();
    s.push("-shm");
    PathBuf::from(s)
}

fn latest(schema_sql: &str) -> Result<i64> {
    Ok(migrate::migrations(schema_sql)?
        .last()
        .map(|(n, _)| *n)
        .unwrap_or(0))
}

fn open_ro(path: &Path) -> Result<Connection> {
    Ok(Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?)
}

fn user_version(conn: &Connection) -> Result<i64> {
    Ok(conn.query_row("PRAGMA user_version", [], |r| r.get(0))?)
}

/// `user_version` ma KHONG de lai dau vet: khong co WAL thi doc thang 4 byte o offset 60 cua tieu de tep (mot ket noi chi doc
/// van tao `-wal`/`-shm` rong canh DB WAL). Con WAL (co the giu ban moi hon tieu de) thi moi mo ket noi chi doc.
fn read_version(db: &Path, wal_bytes: u64) -> Result<i64> {
    if wal_bytes > 0 {
        return user_version(&open_ro(db)?);
    }
    use std::io::Read;
    let mut head = [0u8; 100];
    fs::File::open(db)
        .and_then(|mut f| f.read_exact(&mut head))
        .map_err(|e| io_err("doc tieu de DB", e))?;
    if &head[..16] != b"SQLite format 3\0" {
        return Err(StoreError::Io("khong phai tep SQLite".into()));
    }
    Ok(i64::from(u32::from_be_bytes([
        head[60], head[61], head[62], head[63],
    ])))
}

/// Doc ke hoach, KHONG sua DB (ket noi chi doc; khong co tep thi khong tao).
pub fn plan(db_path: &Path) -> Result<Plan> {
    plan_with(db_path, SCHEMA_SQL)
}

pub fn plan_with(db_path: &Path, schema_sql: &str) -> Result<Plan> {
    let target = latest(schema_sql)?;
    let meta = match fs::metadata(db_path) {
        Ok(m) if m.is_file() => m,
        _ => {
            return Ok(Plan {
                db_exists: false,
                current: 0,
                target,
                db_bytes: 0,
                wal_bytes: 0,
                needs_upgrade: false,
            })
        }
    };
    let wal_bytes = fs::metadata(wal_path(db_path))
        .map(|m| m.len())
        .unwrap_or(0);
    // Tep rong (chua tung ghi) khong co gi de mat; WAL con du lieu thi khong coi la rong.
    let current = if meta.len() == 0 && wal_bytes == 0 {
        0
    } else {
        read_version(db_path, wal_bytes)?
    };
    let has_data = meta.len() > 0 || wal_bytes > 0;
    Ok(Plan {
        db_exists: true,
        current,
        target,
        db_bytes: meta.len(),
        wal_bytes,
        needs_upgrade: has_data && current < target,
    })
}

// ---------------------------------------------------------------- sao luu

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupInfo {
    pub name: String,
    pub path: PathBuf,
    pub bytes: u64,
    pub from_version: i64,
    /// RFC 3339 UTC.
    pub created_at: String,
    /// Han giu (RFC 3339 UTC): `created_at` + `KEEP_DAYS`.
    pub keep_until: String,
}

fn info_for(name: &str, path: PathBuf, bytes: u64, from: i64, created: i64) -> BackupInfo {
    BackupInfo {
        name: name.to_string(),
        path,
        bytes,
        from_version: from,
        created_at: rfc3339(created),
        keep_until: rfc3339(created + KEEP_DAYS * 86_400),
    }
}

/// Sao luu nhat quan `db_path` vao `backups_dir`: checkpoint WAL roi `VACUUM INTO` ra tep tam, kiem tra ban sao
/// (quick_check + cung `user_version`) roi moi doi ten thanh ten chinh thuc. `now` = Unix giay.
pub fn backup(db_path: &Path, backups_dir: &Path, now: i64) -> Result<BackupInfo> {
    let from = read_version(
        db_path,
        fs::metadata(wal_path(db_path))
            .map(|m| m.len())
            .unwrap_or(0),
    )?;
    fs::create_dir_all(backups_dir).map_err(|e| io_err("tao thu muc sao luu", e))?;
    let name = backup_name(from, now);
    let dest = backups_dir.join(&name);
    let tmp = backups_dir.join(format!("{name}.tmp"));
    let _ = fs::remove_file(&tmp);
    let tmp_str = tmp
        .to_str()
        .ok_or_else(|| io_err("duong dan", "khong phai utf-8"))?;
    {
        let conn = Connection::open(db_path)?;
        // Dua phan WAL vao tep chinh; ban chup VACUUM INTO van nhat quan du checkpoint khong tron ven (co ket noi khac).
        let _ = conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()));
        conn.execute("VACUUM INTO ?1", [tmp_str]).inspect_err(|_| {
            let _ = fs::remove_file(&tmp);
        })?;
    }
    let checked = (|| -> Result<()> {
        let c = open_ro(&tmp)?;
        let ok: String = c.query_row("PRAGMA quick_check", [], |r| r.get(0))?;
        if ok != "ok" || user_version(&c)? != from {
            return Err(StoreError::Io("ban sao luu khong khop".into()));
        }
        Ok(())
    })();
    if let Err(e) = checked {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    if let Ok(f) = fs::File::open(&tmp) {
        let _ = f.sync_all();
    }
    fs::rename(&tmp, &dest).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        io_err("doi ten ban sao luu", e)
    })?;
    let bytes = fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
    Ok(info_for(&name, dest, bytes, from, now))
}

/// Chep `backup_path` de len `db_path`. Xoa `-wal`/`-shm` cu TRUOC (WAL cu ap len ban sao se lam hong), ghi qua tep tam
/// roi doi ten de khong bao gio de lai mot `rlt.db` ghi do.
pub fn restore_backup(backup_path: &Path, db_path: &Path) -> Result<()> {
    for p in [wal_path(db_path), shm_path(db_path)] {
        match fs::remove_file(&p) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(io_err("xoa wal/shm cu", e)),
        }
    }
    let mut tmp = db_path.as_os_str().to_owned();
    tmp.push(".restore-tmp");
    let tmp = PathBuf::from(tmp);
    fs::copy(backup_path, &tmp).map_err(|e| io_err("chep ban sao luu", e))?;
    if let Ok(f) = fs::File::open(&tmp) {
        let _ = f.sync_all();
    }
    fs::rename(&tmp, db_path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        io_err("dat ban sao luu ve cho cu", e)
    })
}

// ---------------------------------------------------------------- nang cap

pub struct UpgradeOpts<'a> {
    pub backups_dir: &'a Path,
    /// Unix giay.
    pub now: i64,
    /// Cho trong con lai o o dia chua duong dan; `None` = khong do duoc (khi do KHONG chan). Test dua ham gia vao day.
    pub free_bytes: &'a dyn Fn(&Path) -> Option<u64>,
    /// Chi true khi NGUOI DUNG chu dong chon "tiep tuc khong sao luu". Khong sao luu, khong kiem cho trong.
    pub allow_no_backup: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Khong can (chua co DB, hoac da la phien ban moi nhat).
    NotNeeded { version: i64 },
    /// Nang cap xong va da kiem tra. `backup = None` khi nguoi dung chon khong sao luu.
    Done {
        from: i64,
        to: i64,
        backup: Option<BackupInfo>,
    },
    /// Thieu cho de sao luu: DB KHONG bi dung vao.
    NeedsSpace { need: u64, free: u64 },
    /// Khong lap duoc ke hoach / khong tao duoc ban sao: DB KHONG bi dung vao, chua nang cap.
    BackupFailed { reason: String, detail: String },
    /// Nang cap that bai sau khi da dung vao DB. `restored` = da chep ban sao luu de lai, DB ve nguyen trang cu.
    Failed {
        restored: bool,
        reason: String,
        detail: String,
    },
}

fn migrate_file(db: &Path, schema_sql: &str) -> Result<i64> {
    let mut conn = Connection::open(db)?;
    conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA synchronous = NORMAL;")?;
    let v = migrate::run_with(&mut conn, schema_sql)?;
    let _ = conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()));
    Ok(v)
}

/// Kiem tra sau nang cap tren ket noi MOI chi doc. Tra `(ma, chi tiet)` khi sai.
fn verify(db: &Path, target: i64) -> std::result::Result<(), (&'static str, String)> {
    let c = open_ro(db).map_err(|e| ("verify_failed", e.to_string()))?;
    let ok: String = c
        .query_row("PRAGMA quick_check", [], |r| r.get(0))
        .map_err(|e| ("verify_failed", e.to_string()))?;
    if ok != "ok" {
        return Err(("integrity_failed", ok.chars().take(120).collect()));
    }
    let broken: i64 = c
        .query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |r| {
            r.get(0)
        })
        .map_err(|e| ("verify_failed", e.to_string()))?;
    if broken > 0 {
        return Err(("fk_failed", format!("{broken} dong")));
    }
    let v = user_version(&c).map_err(|e| ("verify_failed", e.to_string()))?;
    if v != target {
        return Err(("version_mismatch", format!("{v} != {target}")));
    }
    Ok(())
}

pub fn run_upgrade(db_path: &Path, opts: &UpgradeOpts) -> Outcome {
    run_upgrade_with(db_path, opts, SCHEMA_SQL)
}

/// Nhu [`run_upgrade`] nhung nhan noi dung schema (diem tiem cua test: khoi migration hong).
pub fn run_upgrade_with(db_path: &Path, opts: &UpgradeOpts, schema_sql: &str) -> Outcome {
    let plan = match plan_with(db_path, schema_sql) {
        Ok(p) => p,
        Err(e) => {
            return Outcome::BackupFailed {
                reason: "plan_failed".into(),
                detail: e.to_string(),
            }
        }
    };
    if !plan.needs_upgrade {
        return Outcome::NotNeeded {
            version: plan.current,
        };
    }
    let mut made: Option<BackupInfo> = None;
    if !opts.allow_no_backup {
        let need = plan.need_bytes();
        if let Some(free) = (opts.free_bytes)(opts.backups_dir) {
            if free < need {
                return Outcome::NeedsSpace { need, free };
            }
        }
        match backup(db_path, opts.backups_dir, opts.now) {
            Ok(b) => made = Some(b),
            Err(e) => {
                return Outcome::BackupFailed {
                    reason: "backup_failed".into(),
                    detail: e.to_string(),
                }
            }
        }
    }
    let attempt = migrate_file(db_path, schema_sql)
        .map_err(|e| ("migrate_failed", e.to_string()))
        .and_then(|_| verify(db_path, plan.target));
    match attempt {
        Ok(()) => Outcome::Done {
            from: plan.current,
            to: plan.target,
            backup: made,
        },
        Err((reason, detail)) => {
            let (restored, detail) = match &made {
                None => (false, detail),
                Some(b) => match restore_backup(&b.path, db_path) {
                    Ok(()) => (true, detail),
                    Err(e) => (false, format!("{detail}; restore: {e}")),
                },
            };
            Outcome::Failed {
                restored,
                reason: reason.into(),
                detail,
            }
        }
    }
}

// ---------------------------------------------------------------- danh sach va don dep

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupEntry {
    pub name: String,
    pub bytes: u64,
    pub created_at: String,
    pub keep_until: String,
}

fn backup_files(dir: &Path) -> Vec<(String, i64, PathBuf)> {
    let Ok(rd) = fs::read_dir(dir) else {
        return vec![];
    };
    rd.flatten()
        .filter_map(|e| {
            let name = e.file_name().to_str()?.to_string();
            let (_, at) = parse_backup_name(&name)?;
            e.path().is_file().then(|| (name, at, e.path()))
        })
        .collect()
}

/// Cac ban sao luu, moi nhat truoc.
pub fn list(backups_dir: &Path) -> Vec<BackupEntry> {
    let mut v: Vec<(i64, BackupEntry)> = backup_files(backups_dir)
        .into_iter()
        .map(|(name, at, path)| {
            (
                at,
                BackupEntry {
                    bytes: fs::metadata(&path).map(|m| m.len()).unwrap_or(0),
                    created_at: rfc3339(at),
                    keep_until: rfc3339(at + KEEP_DAYS * 86_400),
                    name,
                },
            )
        })
        .collect();
    v.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.name.cmp(&a.1.name)));
    v.into_iter().map(|(_, e)| e).collect()
}

/// Xoa ban sao luu cu hon `keep_days` ngay (tinh tu moc trong TEN tep). Tra ten da xoa. Tep khac khong bi dung toi.
pub fn prune(backups_dir: &Path, now: i64, keep_days: i64) -> Vec<String> {
    let mut gone: Vec<String> = backup_files(backups_dir)
        .into_iter()
        .filter(|(_, at, _)| now - at > keep_days * 86_400)
        .filter(|(_, _, p)| fs::remove_file(p).is_ok())
        .map(|(n, _, _)| n)
        .collect();
    gone.sort();
    gone
}

/// Xoa MOI ban sao luu (va tep tam do lan sao luu dang do). Tra so ban sao luu da xoa.
pub fn delete_all(backups_dir: &Path) -> usize {
    if let Ok(rd) = fs::read_dir(backups_dir) {
        for e in rd.flatten() {
            if let Some(n) = e.file_name().to_str() {
                if n.starts_with(PREFIX) && n.ends_with(".db.tmp") {
                    let _ = fs::remove_file(e.path());
                }
            }
        }
    }
    backup_files(backups_dir)
        .into_iter()
        .filter(|(_, _, p)| fs::remove_file(p).is_ok())
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stamp_roundtrip_and_known_value() {
        // 2026-12-06T14:50:00Z
        let t = parse_stamp("20261206T145000Z").unwrap();
        assert_eq!(format_stamp(t), "20261206T145000Z");
        assert_eq!(rfc3339(t), "2026-12-06T14:50:00Z");
        assert_eq!(parse_stamp("19700101T000000Z"), Some(0));
        assert_eq!(
            parse_stamp("20000229T235959Z").map(format_stamp).as_deref(),
            Some("20000229T235959Z")
        );
    }

    #[test]
    fn stamp_rejects_nonsense() {
        for bad in [
            "",
            "20261306T145000Z",
            "20261232T145000Z",
            "20230230T000000Z",
            "20261206T245000Z",
            "2026120T1450000Z",
            "20261206T145000",
            "abcdefghTijklmnZ",
        ] {
            assert!(parse_stamp(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn backup_names_parse_back() {
        let t = parse_stamp("20261206T145000Z").unwrap();
        let n = backup_name(19, t);
        assert_eq!(n, "rlt-before-v19-20261206T145000Z.db");
        assert_eq!(parse_backup_name(&n), Some((19, t)));
        for bad in [
            "rlt.db",
            "rlt-before-v-20261206T145000Z.db",
            "rlt-before-v19-x.db",
            "rlt-before-v19-20261206T145000Z.db.tmp",
            "other-v19-20261206T145000Z.db",
        ] {
            assert!(parse_backup_name(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn need_bytes_is_db_plus_wal_plus_margin() {
        let p = Plan {
            db_exists: true,
            current: 1,
            target: 2,
            db_bytes: 100,
            wal_bytes: 20,
            needs_upgrade: true,
        };
        assert_eq!(p.need_bytes(), 120 + 10 * 1024 * 1024);
    }
}
