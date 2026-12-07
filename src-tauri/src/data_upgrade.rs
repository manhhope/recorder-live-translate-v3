//! Nang cap CSDL co sao luu truoc (D5): cong chan CHAY TRUOC lan `Store::open` dau tien, cac lenh xem/xoa ban sao luu.
//!
//! Cong chan chay trong `main()` SAU `Builder::build` va TRUOC `App::run` (chua co cua so, chua co vong lap su kien) nen hop
//! thoai goc cua he dieu hanh chay dong bo duoc tren luong chinh (rfd, khong qua `tauri-plugin-dialog`: plugin do chay hop
//! thoai tren luong khac roi doi luong chinh, ma luong chinh dang bi chan trong `setup` thi se tu khoa tren macOS).
//!
//! Luong: `rlt_store::upgrade::run_upgrade` -> neu thieu cho/khong tao duoc ban sao luu thi hoi 3 lua chon (Thu lai /
//! Tiep tuc khong sao luu / Thoat). Mac dinh la Thu lai; KHONG BAO GIO tu tiep tuc khong sao luu. Neu nang cap hong thi
//! rlt-store da chep ban sao luu de lai; o day chi bao nguyen nhan ngan roi thoat nhe (khong panic).
//!
//! Chuoi hop thoai nam trong bang en/vi/pt-PT o day (src/locales khong phai cua lop nay). Ngon ngu: `settings.ui_language`
//! doc chi-doc kieu `immutable=1` (khong tao -wal/-shm, khong khoa); loi thi dung pt-PT mac dinh.

use rlt_store::upgrade::{self, BackupEntry, Outcome, UpgradeOpts, KEEP_DAYS};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const MIB: u64 = 1024 * 1024;
/// Hop thoai bi dong lien tiep (khong bam nut) toi muc nay thi thoat, tranh vong lap vo han khi he thong khong hien duoc.
const MAX_DISMISS: u32 = 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice {
    Retry,
    ContinueWithoutBackup,
    Quit,
}

/// Lop hoi nguoi dung. Ban that dung hop thoai goc (rfd); test dua ban kich ban vao.
pub trait Prompt {
    /// Hien hop thoai 3 nut. Tra chi so nut (0,1,2) hoac None khi bi dong ma khong chon nut nao.
    fn choose(&self, title: &str, body: &str, labels: [&str; 3]) -> Option<usize>;
    /// Hop thoai thong bao mot nut.
    fn notify(&self, title: &str, body: &str);
}

// ---------------------------------------------------------------- chuoi en / vi / pt-PT

struct Strings {
    low_title: &'static str,
    /// `{need}` va `{free}` la MB.
    low_body: &'static str,
    nobackup_title: &'static str,
    /// `{cause}` la ma loi ngan.
    nobackup_body: &'static str,
    retry: &'static str,
    cont: &'static str,
    quit: &'static str,
    failed_title: &'static str,
    /// `{cause}` la mo ta ngan.
    failed_restored: &'static str,
    failed_unrestored: &'static str,
    cause_migrate: &'static str,
    cause_verify: &'static str,
    cause_other: &'static str,
}

const EN: Strings = Strings {
    low_title: "Not enough disk space for a safety backup",
    low_body: "Before updating your data, the app makes a safety copy of it. That needs about {need} MB free, but only {free} MB are available.\n\nFree up some space and choose Retry.\n\nIf you continue without a backup and the update fails, your recordings and settings may be lost and cannot be recovered.",
    nobackup_title: "The safety backup could not be created",
    nobackup_body: "Before updating your data, the app makes a safety copy of it, but that copy could not be created ({cause}).\n\nTry again, or quit and check the disk.\n\nIf you continue without a backup and the update fails, your recordings and settings may be lost and cannot be recovered.",
    retry: "Retry",
    cont: "Continue without backup",
    quit: "Quit",
    failed_title: "The data update failed",
    failed_restored: "The data update could not be completed ({cause}).\n\nYour previous data was restored and is intact. The app will now close. Please try again later or contact support if this repeats.",
    failed_unrestored: "The data update could not be completed ({cause}) and your data could not be restored automatically.\n\nDo not delete the app data folder. Safety copies, if any, are in its \"backups\" folder. The app will now close.",
    cause_migrate: "the update step failed",
    cause_verify: "the check after the update found a problem",
    cause_other: "unexpected error",
};

const PT: Strings = Strings {
    low_title: "Sem espaço em disco para a cópia de segurança",
    low_body: "Antes de atualizar os seus dados, a aplicação faz uma cópia de segurança. Isso precisa de cerca de {need} MB livres, mas só há {free} MB disponíveis.\n\nLibere espaço e escolha Tentar novamente.\n\nSe continuar sem cópia e a atualização falhar, as suas gravações e definições podem perder-se sem possibilidade de recuperação.",
    nobackup_title: "Não foi possível criar a cópia de segurança",
    nobackup_body: "Antes de atualizar os seus dados, a aplicação faz uma cópia de segurança, mas não foi possível criá-la ({cause}).\n\nTente novamente, ou saia e verifique o disco.\n\nSe continuar sem cópia e a atualização falhar, as suas gravações e definições podem perder-se sem possibilidade de recuperação.",
    retry: "Tentar novamente",
    cont: "Continuar sem cópia",
    quit: "Sair",
    failed_title: "A atualização dos dados falhou",
    failed_restored: "Não foi possível concluir a atualização dos dados ({cause}).\n\nOs seus dados anteriores foram restaurados e estão intactos. A aplicação vai fechar. Tente mais tarde ou contacte o suporte se se repetir.",
    failed_unrestored: "Não foi possível concluir a atualização dos dados ({cause}) e os dados não puderam ser restaurados automaticamente.\n\nNão apague a pasta de dados da aplicação. As cópias de segurança, se existirem, estão na pasta \"backups\". A aplicação vai fechar.",
    cause_migrate: "o passo de atualização falhou",
    cause_verify: "a verificação após a atualização encontrou um problema",
    cause_other: "erro inesperado",
};

const VI: Strings = Strings {
    low_title: "Không đủ dung lượng đĩa để sao lưu an toàn",
    low_body: "Trước khi cập nhật dữ liệu, ứng dụng tạo một bản sao lưu an toàn. Việc này cần khoảng {need} MB trống, nhưng chỉ còn {free} MB.\n\nHãy giải phóng bớt dung lượng rồi chọn Thử lại.\n\nNếu tiếp tục mà không có bản sao lưu và việc cập nhật thất bại, các bản ghi và cài đặt có thể bị mất và không thể khôi phục.",
    nobackup_title: "Không tạo được bản sao lưu an toàn",
    nobackup_body: "Trước khi cập nhật dữ liệu, ứng dụng tạo một bản sao lưu an toàn nhưng không tạo được ({cause}).\n\nHãy thử lại, hoặc thoát và kiểm tra đĩa.\n\nNếu tiếp tục mà không có bản sao lưu và việc cập nhật thất bại, các bản ghi và cài đặt có thể bị mất và không thể khôi phục.",
    retry: "Thử lại",
    cont: "Tiếp tục không sao lưu",
    quit: "Thoát",
    failed_title: "Cập nhật dữ liệu thất bại",
    failed_restored: "Không hoàn tất được việc cập nhật dữ liệu ({cause}).\n\nDữ liệu trước đó đã được khôi phục và còn nguyên vẹn. Ứng dụng sẽ đóng lại. Hãy thử lại sau hoặc liên hệ hỗ trợ nếu lỗi lặp lại.",
    failed_unrestored: "Không hoàn tất được việc cập nhật dữ liệu ({cause}) và dữ liệu không thể tự khôi phục.\n\nĐừng xóa thư mục dữ liệu của ứng dụng. Các bản sao lưu an toàn (nếu có) nằm trong thư mục \"backups\". Ứng dụng sẽ đóng lại.",
    cause_migrate: "bước cập nhật bị lỗi",
    cause_verify: "bước kiểm tra sau khi cập nhật phát hiện sự cố",
    cause_other: "lỗi không mong muốn",
};

fn strings(locale: &str) -> &'static Strings {
    let l = locale.to_ascii_lowercase();
    if l == "en" || l.starts_with("en-") {
        &EN
    } else if l == "vi" || l.starts_with("vi-") {
        &VI
    } else {
        &PT
    }
}

fn mb(bytes: u64) -> u64 {
    bytes.div_ceil(MIB)
}

fn fill(tpl: &str, pairs: &[(&str, String)]) -> String {
    let mut s = tpl.to_string();
    for (k, v) in pairs {
        s = s.replace(&format!("{{{k}}}"), v);
    }
    s
}

fn cause_text(s: &Strings, reason: &str) -> String {
    match reason {
        "migrate_failed" => s.cause_migrate,
        "verify_failed" | "integrity_failed" | "fk_failed" | "version_mismatch" => s.cause_verify,
        _ => s.cause_other,
    }
    .to_string()
}

// ---------------------------------------------------------------- ngon ngu da luu

/// Ma hoa duong dan thanh URI `file:` cho SQLite (chi ky tu an toan giu nguyen).
fn file_uri(p: &Path) -> String {
    let raw = p.to_string_lossy().replace('\\', "/");
    let mut out = String::from("file:");
    if !raw.starts_with('/') {
        out.push('/');
    }
    for b in raw.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' | b':' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// `settings.ui_language` doc chi-doc, khong tao tep phu. Loi o bat ky buoc nao thi `None`.
pub fn saved_locale(db: &Path) -> Option<String> {
    if !db.is_file() {
        return None;
    }
    let uri = format!("{}?immutable=1", file_uri(db));
    let conn = rusqlite::Connection::open_with_flags(
        uri,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_URI,
    )
    .ok()?;
    conn.query_row("SELECT ui_language FROM settings LIMIT 1", [], |r| {
        r.get::<_, String>(0)
    })
    .ok()
}

// ---------------------------------------------------------------- bao cao va trang thai

/// Ket qua nang cap de giao dien hien hop thoai "xong" mot lan. Ba truong ban sao luu la `null` neu nguoi dung chon
/// tiep tuc khong sao luu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpgradeReport {
    pub from_version: i64,
    pub to_version: i64,
    pub backup_name: Option<String>,
    pub backup_bytes: Option<u64>,
    pub kept_until: Option<String>,
    /// RFC 3339 UTC, luc nang cap xong.
    pub at: String,
}

pub struct UpgradeState {
    pub dir: PathBuf,
    report: Mutex<Option<UpgradeReport>>,
}

impl UpgradeState {
    pub fn new(dir: PathBuf, report: Option<UpgradeReport>) -> Self {
        Self {
            dir,
            report: Mutex::new(report),
        }
    }
    fn take(&self) -> Option<UpgradeReport> {
        self.report.lock().unwrap_or_else(|e| e.into_inner()).take()
    }
    pub fn backups_dir(&self) -> PathBuf {
        backups_dir(&self.dir)
    }
}

pub fn backups_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("backups")
}

// ---------------------------------------------------------------- cong chan

#[derive(Debug, Default)]
pub struct Gate {
    /// true: thoat app (nguoi dung chon Thoat, hoac nang cap hong).
    pub exit: bool,
    pub report: Option<UpgradeReport>,
}

pub fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Cong chan that: o dia that, ban dung `SCHEMA_SQL` cua bo cai.
pub fn run_gate(dir: &Path, prompt: &dyn Prompt) -> Gate {
    run_gate_with(
        dir,
        prompt,
        &unix_now,
        &|p| rlt_platform::disk::free_bytes(p),
        rlt_store::SCHEMA_SQL,
    )
}

/// Nhu `run_gate` nhung nhan dong ho, ham do cho trong va noi dung schema tu ngoai (diem tiem cua test).
pub fn run_gate_with(
    dir: &Path,
    prompt: &dyn Prompt,
    now: &dyn Fn() -> i64,
    free_bytes: &dyn Fn(&Path) -> Option<u64>,
    schema_sql: &str,
) -> Gate {
    let db = dir.join("rlt.db");
    let backups = backups_dir(dir);
    let s = strings(&saved_locale(&db).unwrap_or_else(|| "pt-PT".into()));
    let mut allow_no_backup = false;
    let mut dismissed = 0u32;
    let report = loop {
        let opts = UpgradeOpts {
            backups_dir: &backups,
            now: now(),
            free_bytes,
            allow_no_backup,
        };
        match upgrade::run_upgrade_with(&db, &opts, schema_sql) {
            Outcome::NotNeeded { .. } => break None,
            Outcome::Done { from, to, backup } => {
                crate::diag::log(
                    "upgrade",
                    &format!(
                        "done from={from} to={to} backup={}",
                        backup.as_ref().map_or("none", |b| b.name.as_str())
                    ),
                );
                break Some(UpgradeReport {
                    from_version: from,
                    to_version: to,
                    backup_name: backup.as_ref().map(|b| b.name.clone()),
                    backup_bytes: backup.as_ref().map(|b| b.bytes),
                    kept_until: backup.as_ref().map(|b| b.keep_until.clone()),
                    at: upgrade::rfc3339(now()),
                });
            }
            Outcome::NeedsSpace { need, free } => {
                crate::diag::log("upgrade", &format!("needs_space need={need} free={free}"));
                let body = fill(
                    s.low_body,
                    &[
                        ("need", mb(need).to_string()),
                        ("free", (free / MIB).to_string()),
                    ],
                );
                match ask(prompt, s, s.low_title, &body, &mut dismissed) {
                    Choice::Retry => {}
                    Choice::ContinueWithoutBackup => allow_no_backup = true,
                    Choice::Quit => {
                        return Gate {
                            exit: true,
                            report: None,
                        }
                    }
                }
            }
            Outcome::BackupFailed { reason, detail } => {
                crate::diag::log(
                    "upgrade",
                    &format!("backup_failed reason={reason} detail={detail}"),
                );
                let body = fill(s.nobackup_body, &[("cause", reason)]);
                match ask(prompt, s, s.nobackup_title, &body, &mut dismissed) {
                    Choice::Retry => {}
                    Choice::ContinueWithoutBackup => allow_no_backup = true,
                    Choice::Quit => {
                        return Gate {
                            exit: true,
                            report: None,
                        }
                    }
                }
            }
            Outcome::Failed {
                restored,
                reason,
                detail,
            } => {
                crate::diag::log(
                    "upgrade",
                    &format!("failed restored={restored} reason={reason} detail={detail}"),
                );
                let tpl = if restored {
                    s.failed_restored
                } else {
                    s.failed_unrestored
                };
                prompt.notify(
                    s.failed_title,
                    &fill(tpl, &[("cause", cause_text(s, &reason))]),
                );
                return Gate {
                    exit: true,
                    report: None,
                };
            }
        }
    };
    // Don ban sao luu qua han (30 ngay) sau khi nang cap, ca khi khong can nang cap. Chi ghi so luong.
    let gone = upgrade::prune(&backups, now(), KEEP_DAYS);
    if !gone.is_empty() {
        crate::diag::log("upgrade", &format!("prune removed={}", gone.len()));
    }
    Gate {
        exit: false,
        report,
    }
}

/// Hoi 3 lua chon. Dong hop thoai ma khong bam nut = Thu lai (mac dinh an toan); qua `MAX_DISMISS` lan thi Thoat.
fn ask(prompt: &dyn Prompt, s: &Strings, title: &str, body: &str, dismissed: &mut u32) -> Choice {
    match prompt.choose(title, body, [s.retry, s.cont, s.quit]) {
        Some(0) => {
            *dismissed = 0;
            Choice::Retry
        }
        Some(1) => Choice::ContinueWithoutBackup,
        Some(2) => Choice::Quit,
        _ => {
            *dismissed += 1;
            if *dismissed >= MAX_DISMISS {
                Choice::Quit
            } else {
                Choice::Retry
            }
        }
    }
}

// ---------------------------------------------------------------- hop thoai goc

/// Hop thoai goc cua he dieu hanh qua rfd (macOS, Windows). He khac: khong hien duoc nen tra None (se thoat sau
/// `MAX_DISMISS` lan; khong bao gio tu tiep tuc khong sao luu).
pub struct NativePrompt;

#[cfg(any(target_os = "macos", windows))]
impl Prompt for NativePrompt {
    fn choose(&self, title: &str, body: &str, labels: [&str; 3]) -> Option<usize> {
        let r = rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Warning)
            .set_title(title)
            .set_description(body)
            .set_buttons(rfd::MessageButtons::YesNoCancelCustom(
                labels[0].into(),
                labels[1].into(),
                labels[2].into(),
            ))
            .show();
        match r {
            rfd::MessageDialogResult::Custom(c) => labels.iter().position(|l| *l == c),
            rfd::MessageDialogResult::Yes => Some(0),
            rfd::MessageDialogResult::No => Some(1),
            _ => None,
        }
    }
    fn notify(&self, title: &str, body: &str) {
        let _ = rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title(title)
            .set_description(body)
            .set_buttons(rfd::MessageButtons::Ok)
            .show();
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
impl Prompt for NativePrompt {
    fn choose(&self, _title: &str, _body: &str, _labels: [&str; 3]) -> Option<usize> {
        None
    }
    fn notify(&self, title: &str, body: &str) {
        eprintln!("{title}: {body}");
    }
}

// ---------------------------------------------------------------- lenh Tauri

/// Ket qua nang cap vua xong, tra DUNG MOT LAN (lan goi sau la `null`), de giao dien hien hop thoai "xong".
#[tauri::command]
pub fn upgrade_report(state: tauri::State<'_, UpgradeState>) -> Option<UpgradeReport> {
    state.take()
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DataInfo {
    pub data_dir: String,
    pub backups: Vec<BackupEntry>,
}

/// Thu muc du lieu va cac ban sao luu (moi nhat truoc).
#[tauri::command]
pub async fn data_info(state: tauri::State<'_, UpgradeState>) -> Result<DataInfo, String> {
    Ok(DataInfo {
        data_dir: state.dir.to_string_lossy().into_owned(),
        backups: upgrade::list(&state.backups_dir()),
    })
}

/// Xoa moi ban sao luu truoc nang cap. Tra so ban da xoa.
#[tauri::command]
pub async fn data_delete_backups(state: tauri::State<'_, UpgradeState>) -> Result<usize, String> {
    let n = upgrade::delete_all(&state.backups_dir());
    crate::diag::log("upgrade", &format!("delete_backups removed={n}"));
    Ok(n)
}

/// Mo thu muc du lieu trong Explorer/Finder. Duong dan do app tu tinh, khong nhan tu giao dien.
#[tauri::command]
pub async fn data_open_folder(state: tauri::State<'_, UpgradeState>) -> Result<(), String> {
    let _ = std::fs::create_dir_all(&state.dir);
    if rlt_platform::opener::open_dir(&state.dir) {
        Ok(())
    } else {
        Err("open_failed".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rlt_store::{migrate_with_schema, migrations, SCHEMA_SQL};
    use rusqlite::Connection;
    use std::cell::RefCell;

    struct Tmp(PathBuf);
    impl Tmp {
        fn new(tag: &str) -> Tmp {
            use std::sync::atomic::{AtomicU32, Ordering};
            static N: AtomicU32 = AtomicU32::new(0);
            let p = std::env::temp_dir().join(format!(
                "rlt-gate-{tag}-{}-{}",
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
    }
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Kich ban: moi lan hoi lay mot dap an; ghi lai noi dung de kiem chuoi.
    struct Script {
        answers: RefCell<Vec<Option<usize>>>,
        asked: RefCell<Vec<(String, String)>>,
        notified: RefCell<Vec<(String, String)>>,
    }
    impl Script {
        fn new(a: &[Option<usize>]) -> Script {
            Script {
                answers: RefCell::new(a.to_vec()),
                asked: RefCell::new(vec![]),
                notified: RefCell::new(vec![]),
            }
        }
    }
    impl Prompt for Script {
        fn choose(&self, t: &str, b: &str, _l: [&str; 3]) -> Option<usize> {
            self.asked.borrow_mut().push((t.into(), b.into()));
            let mut a = self.answers.borrow_mut();
            if a.is_empty() {
                panic!("hoi them lan nua ngoai kich ban");
            }
            a.remove(0)
        }
        fn notify(&self, t: &str, b: &str) {
            self.notified.borrow_mut().push((t.into(), b.into()));
        }
    }

    fn latest() -> i64 {
        migrations(SCHEMA_SQL).unwrap().last().unwrap().0
    }

    fn schema_upto(upto: i64) -> String {
        let mut s = String::new();
        for (n, body) in migrations(SCHEMA_SQL).unwrap() {
            if n <= upto {
                s.push_str(&format!(
                    "-- @@MIGRATION {n} BEGIN\n{body}-- @@MIGRATION {n} END\n"
                ));
            }
        }
        s
    }

    fn make_old_db(db: &Path, lang: &str) {
        let mut c = Connection::open(db).unwrap();
        c.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")
            .ok();
        migrate_with_schema(&mut c, &schema_upto(latest() - 1)).unwrap();
        c.execute("UPDATE settings SET ui_language = ?1", [lang])
            .unwrap();
        let _ = c.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()));
    }

    const NOW: i64 = 1_800_000_000;

    #[test]
    fn saved_locale_reads_without_side_files() {
        let t = Tmp::new("loc");
        make_old_db(&t.db(), "en");
        assert_eq!(saved_locale(&t.db()).as_deref(), Some("en"));
        assert!(!t.0.join("rlt.db-wal").exists());
        assert!(!t.0.join("rlt.db-shm").exists());
        assert_eq!(saved_locale(&t.0.join("khong-co.db")), None);
    }

    #[test]
    fn file_uri_escapes_spaces_and_windows_paths() {
        assert_eq!(file_uri(Path::new("/a b/c%d.db")), "file:/a%20b/c%25d.db");
        assert_eq!(
            file_uri(Path::new("C:\\Users\\An Na\\rlt.db")),
            "file:/C:/Users/An%20Na/rlt.db"
        );
    }

    #[test]
    fn fresh_dir_needs_no_dialog_and_no_report() {
        let t = Tmp::new("fresh");
        let p = Script::new(&[]);
        let g = run_gate_with(&t.0, &p, &|| NOW, &|_| Some(u64::MAX), SCHEMA_SQL);
        assert!(!g.exit && g.report.is_none());
        assert!(p.asked.borrow().is_empty());
    }

    #[test]
    fn enough_space_upgrades_and_reports_backup() {
        let t = Tmp::new("ok");
        make_old_db(&t.db(), "en");
        let p = Script::new(&[]);
        let g = run_gate_with(&t.0, &p, &|| NOW, &|_| Some(u64::MAX), SCHEMA_SQL);
        assert!(!g.exit);
        let r = g.report.expect("co bao cao");
        assert_eq!(r.from_version, latest() - 1);
        assert_eq!(r.to_version, latest());
        let name = r.backup_name.clone().expect("co ten ban sao luu");
        assert!(name.starts_with(&format!("rlt-before-v{}-", latest() - 1)));
        assert!(r.backup_bytes.unwrap() > 0);
        assert!(r.kept_until.is_some());
        assert!(backups_dir(&t.0).join(&name).is_file());
        let v = serde_json::to_value(&r).unwrap();
        for k in [
            "fromVersion",
            "toVersion",
            "backupName",
            "backupBytes",
            "keptUntil",
            "at",
        ] {
            assert!(v.get(k).is_some(), "thieu khoa {k}");
        }
        assert!(p.asked.borrow().is_empty());
    }

    #[test]
    fn low_space_retry_then_ok_uses_backup() {
        let t = Tmp::new("retry");
        make_old_db(&t.db(), "en");
        let free = RefCell::new(vec![0u64, u64::MAX]);
        let p = Script::new(&[Some(0)]);
        let g = run_gate_with(
            &t.0,
            &p,
            &|| NOW,
            &|_| Some(free.borrow_mut().remove(0)),
            SCHEMA_SQL,
        );
        assert_eq!(p.asked.borrow().len(), 1);
        let (title, body) = p.asked.borrow()[0].clone();
        assert!(title.contains("disk space"), "{title}");
        assert!(body.contains("cannot be recovered"), "{body}");
        assert!(!g.exit);
        assert!(g.report.unwrap().backup_name.is_some());
    }

    #[test]
    fn low_space_quit_leaves_db_untouched_and_exits() {
        let t = Tmp::new("quit");
        make_old_db(&t.db(), "pt-PT");
        let before = std::fs::read(t.db()).unwrap();
        let p = Script::new(&[Some(2)]);
        let g = run_gate_with(&t.0, &p, &|| NOW, &|_| Some(0), SCHEMA_SQL);
        assert!(g.exit && g.report.is_none());
        assert_eq!(std::fs::read(t.db()).unwrap(), before);
        assert!(!backups_dir(&t.0).exists() || upgrade::list(&backups_dir(&t.0)).is_empty());
        let (title, body) = p.asked.borrow()[0].clone();
        assert!(title.contains("espaço"), "{title}");
        assert!(body.contains("sem possibilidade de recuperação"), "{body}");
    }

    #[test]
    fn continue_without_backup_is_only_on_explicit_choice() {
        let t = Tmp::new("nobak");
        make_old_db(&t.db(), "en");
        let p = Script::new(&[Some(1)]);
        let g = run_gate_with(&t.0, &p, &|| NOW, &|_| Some(0), SCHEMA_SQL);
        assert!(!g.exit);
        let r = g.report.unwrap();
        assert_eq!(r.to_version, latest());
        assert!(r.backup_name.is_none() && r.backup_bytes.is_none() && r.kept_until.is_none());
        assert_eq!(p.asked.borrow().len(), 1);
    }

    #[test]
    fn dismissing_dialog_means_retry_and_never_continues_without_backup() {
        let t = Tmp::new("dismiss");
        make_old_db(&t.db(), "en");
        let before = std::fs::read(t.db()).unwrap();
        // dong hop thoai lien tuc: MAX_DISMISS lan hoi roi thoat, DB khong doi
        let answers = vec![None; MAX_DISMISS as usize];
        let p = Script::new(&answers);
        let g = run_gate_with(&t.0, &p, &|| NOW, &|_| Some(0), SCHEMA_SQL);
        assert!(g.exit && g.report.is_none());
        assert_eq!(p.asked.borrow().len(), MAX_DISMISS as usize);
        assert_eq!(std::fs::read(t.db()).unwrap(), before);
    }

    #[test]
    fn failed_upgrade_restores_notifies_and_exits() {
        let t = Tmp::new("fail");
        make_old_db(&t.db(), "en");
        // schema moi co them mot khoi hong
        let broken = format!(
            "{}-- @@MIGRATION {n} BEGIN\nTHIS IS NOT SQL;\n-- @@MIGRATION {n} END\n",
            schema_upto(latest()),
            n = latest() + 1
        );
        let p = Script::new(&[]);
        let g = run_gate_with(&t.0, &p, &|| NOW, &|_| Some(u64::MAX), &broken);
        assert!(g.exit && g.report.is_none());
        let n = p.notified.borrow();
        assert_eq!(n.len(), 1);
        assert!(n[0].1.contains("intact"), "{}", n[0].1);
        assert!(!n[0].1.contains("THIS IS NOT SQL"));
        // DB cu da duoc chep lai: mo duoc va dung phien ban cu
        let v: i64 = Connection::open(t.db())
            .unwrap()
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(v, latest() - 1);
    }

    #[test]
    fn gate_prunes_old_backups_even_when_no_upgrade_needed() {
        let t = Tmp::new("prune");
        let bk = backups_dir(&t.0);
        std::fs::create_dir_all(&bk).unwrap();
        let old = bk.join(format!(
            "rlt-before-v1-{}.db",
            upgrade::format_stamp(NOW - 31 * 86_400)
        ));
        let fresh = bk.join(format!(
            "rlt-before-v1-{}.db",
            upgrade::format_stamp(NOW - 3 * 86_400)
        ));
        std::fs::write(&old, b"x").unwrap();
        std::fs::write(&fresh, b"x").unwrap();
        let p = Script::new(&[]);
        let g = run_gate_with(&t.0, &p, &|| NOW, &|_| Some(u64::MAX), SCHEMA_SQL);
        assert!(!g.exit);
        assert!(!old.exists());
        assert!(fresh.exists());
    }

    #[test]
    fn strings_have_all_languages_and_no_em_dash() {
        for s in [&EN, &VI, &PT] {
            for t in [
                s.low_title,
                s.low_body,
                s.nobackup_title,
                s.nobackup_body,
                s.retry,
                s.cont,
                s.quit,
                s.failed_title,
                s.failed_restored,
                s.failed_unrestored,
                s.cause_migrate,
                s.cause_verify,
                s.cause_other,
            ] {
                assert!(!t.is_empty());
                assert!(!t.contains('\u{2014}'));
            }
        }
        assert_ne!(EN.low_body, PT.low_body);
        assert_ne!(EN.low_body, VI.low_body);
        assert_eq!(strings("en-GB").retry, "Retry");
        assert_eq!(strings("pt-PT").retry, "Tentar novamente");
        assert_eq!(strings("xx").retry, "Tentar novamente");
        assert_eq!(strings("vi").retry, "Thử lại");
    }

    #[test]
    fn low_body_has_no_unfilled_placeholders() {
        let b = fill(EN.low_body, &[("need", "12".into()), ("free", "3".into())]);
        assert!(b.contains("12 MB") && b.contains("3 MB") && !b.contains('{'));
    }
}
