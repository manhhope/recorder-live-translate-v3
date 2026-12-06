//! Ho tro nguoi dung (D6): xuat nhat ky de gui kem bao loi, ban chan doan van ban, thong bao ban quyen.
//!
//! - `diag_export_logs`: nen cac tep `*.log` trong `logs/` (diag.log, diag.1.log) cung `diag.txt` vao Downloads thanh
//!   `rlt-logs-YYYY-MM-DD.zip` (ngay UTC). MOI DONG di qua `mask_line` truoc khi vao goi: che khoa (`sk-`, `AIza`, `snx_`,
//!   `ghp_`, JWT `eyJ`, chuoi giong khoa >= 24 ky tu), `Bearer`/`Basic <token>`, gia tri sau `key=`/`token=`/`secret=`/
//!   `password=`, va duong dan thu muc nguoi dung (`/Users/<ten>`, `C:\Users\<ten>`, `/home/<ten>`, thu muc HOME that).
//!   Khong dua am thanh, transcript, ban dich, co so du lieu hay `crash.log`/`session-errors.log` vao goi: nhat ky chan doan
//!   von khong ghi noi dung phien, va bo loc chi la lop bao ve thu hai, KHONG thay cho viec khong ghi.
//! - `diag_text`: phien ban, he dieu hanh, ngon ngu giao dien, kien truc, dung luong trong, phien ban schema. Khong co
//!   khoa, duong dan day du hay noi dung phien.
//! - `notice_text`: noi dung NOTICE nhung vao tep thuc thi (chay dung ca khi dev, khong phu thuoc tai nguyen dong goi).
//! - Loi tra ve la MA on dinh (`logs_dir_unavailable`, `logs_unreadable`, `downloads_not_found`, `not_writable`, `disk_full`,
//!   `write_failed`), khong phai cau tieng Viet; giao dien tu dich.

use crate::session::records::Res;
use crate::session::SessionState;
use rlt_features::zipmini::ZipWriter;
use serde::Serialize;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager, State};

/// Moi tep nhat ky chi lay phan DUOI toi da chung nay (diag.log xoay o 512 KB nen thuong nho hon).
const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;
const MASK: &str = "[che]";
pub const NOTICE: &str = include_str!("../../NOTICE");

// ---------------------------------------------------------------- bo loc che khoa

const SECRET_PREFIXES: [&str; 10] = [
    "sk-",
    "sk_",
    "AIza",
    "snx_",
    "ghp_",
    "gho_",
    "github_pat_",
    "xox",
    "eyJ",
    "ya29",
];
const KV_NAMES: [&str; 9] = [
    "api_key",
    "api-key",
    "apikey",
    "access_token",
    "key",
    "token",
    "secret",
    "password",
    "passwd",
];

fn is_run_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '-' || c == '_'
}

/// Che tung "tu" lien (chu, so, `-`, `_`): bat dau bang tien to khoa va dai >= 8, hoac dai >= 24 (giong `crashlog::redact`).
fn mask_runs(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut run = String::new();
    let flush = |run: &mut String, out: &mut String| {
        let n = run.chars().count();
        let prefixed = SECRET_PREFIXES.iter().any(|p| run.starts_with(p)) && n >= 8;
        out.push_str(if prefixed || n >= 24 { MASK } else { run });
        run.clear();
    };
    for c in s.chars() {
        if is_run_char(c) {
            run.push(c);
        } else {
            flush(&mut run, &mut out);
            out.push(c);
        }
    }
    flush(&mut run, &mut out);
    out
}

/// Thay moi lan xuat hien cua `needle` (khong phan biet hoa thuong ASCII) bang ham `f(phan sau needle) -> (so byte da nuot, thay the)`.
fn replace_after(s: &str, needle: &str, f: impl Fn(&str) -> (usize, String)) -> String {
    let lower = s.to_ascii_lowercase(); // giu nguyen do dai byte
    let nl = needle.to_ascii_lowercase();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while let Some(p) = lower[i..].find(&nl) {
        let at = i + p;
        let after = at + nl.len();
        let (eat, rep) = f(&s[after..]);
        out.push_str(&s[i..at]);
        out.push_str(&s[at..after]);
        out.push_str(&rep);
        i = after + eat;
    }
    out.push_str(&s[i..]);
    out
}

fn is_value_end(c: char) -> bool {
    c.is_whitespace() || matches!(c, '"' | '\'' | '&' | ',' | ';' | '}' | ')' | '<' | '>')
}

/// `Bearer <token>` / `Basic <token>`: che token dang sau.
fn mask_bearer(s: &str) -> String {
    let mut cur = s.to_string();
    let has_auth = s.to_ascii_lowercase().contains("authorization");
    for w in ["bearer ", "basic "] {
        if w == "basic " && !has_auth {
            continue;
        }
        cur = replace_after(&cur, w, |rest| {
            let n = rest.find(is_value_end).unwrap_or(rest.len());
            if n == 0 || &rest[..n] == MASK {
                (0, String::new())
            } else {
                (n, MASK.into())
            }
        });
    }
    cur
}

/// `ten = gia_tri` (hoac `ten: gia_tri`) voi ten nhay cam: che gia tri. Ten phai dung doc lap (ky tu truoc khong phai chu/so).
fn mask_key_values(s: &str) -> String {
    let mut cur = s.to_string();
    for name in KV_NAMES {
        let lower = cur.to_ascii_lowercase();
        let mut out = String::with_capacity(cur.len());
        let mut i = 0;
        while let Some(p) = lower[i..].find(name) {
            let at = i + p;
            let after = at + name.len();
            let boundary_before = cur[..at]
                .chars()
                .next_back()
                .is_none_or(|c| !is_run_char(c));
            let rest = &cur[after..];
            let sp = rest.len() - rest.trim_start_matches([' ', '\t']).len();
            let sep = rest[sp..].chars().next();
            if !boundary_before || !matches!(sep, Some('=') | Some(':')) {
                out.push_str(&cur[i..after]);
                i = after;
                continue;
            }
            let v0 = after + sp + 1;
            let vs = &cur[v0..];
            let ws = vs.len() - vs.trim_start_matches([' ', '\t']).len();
            let quote = vs[ws..].chars().next().filter(|c| matches!(c, '"' | '\''));
            let vstart = v0 + ws + quote.map_or(0, |q| q.len_utf8());
            let tail = &cur[vstart..];
            let n = tail.find(is_value_end).unwrap_or(tail.len());
            out.push_str(&cur[i..vstart]);
            if n > 0 {
                out.push_str(MASK);
            }
            i = vstart + n;
        }
        out.push_str(&cur[i..]);
        cur = out;
    }
    cur
}

/// Duong dan nguoi dung: `/Users/<ten>`, `\Users\<ten>`, `/home/<ten>` -> `<ten>` thanh `[user]`.
/// Ten Windows co the chua dau cach ("Bob Smith"): neu sau do con dau gach thi lay den dau gach, neu khong thi lay tu dau tien.
fn mask_user_dirs(s: &str) -> String {
    let mut cur = s.to_string();
    for (marker, spaces) in [("/users/", false), ("\\users\\", true), ("/home/", false)] {
        cur = replace_after(&cur, marker, |rest| {
            let by_sep = rest.find(|c: char| matches!(c, '/' | '\\' | '"' | '\''));
            let n = match (spaces, by_sep) {
                (true, Some(n)) => n,
                _ => rest
                    .find(|c: char| matches!(c, '/' | '\\') || is_value_end(c))
                    .unwrap_or(rest.len()),
            };
            if n == 0 || &rest[..n] == "[user]" {
                (0, String::new())
            } else {
                (n, "[user]".into())
            }
        });
    }
    cur
}

/// Che mot dong nhat ky. `home` la thu muc HOME that cua may nay (neu biet) -> `~`.
pub fn mask_line(line: &str, home: Option<&str>) -> String {
    let mut cur = line.to_string();
    if let Some(h) = home.filter(|h| h.len() >= 4) {
        let alt = if h.contains('\\') {
            h.replace('\\', "/")
        } else {
            h.replace('/', "\\")
        };
        cur = cur.replace(h, "~").replace(&alt, "~");
    }
    cur = mask_user_dirs(&cur);
    cur = mask_bearer(&cur);
    cur = mask_key_values(&cur);
    mask_runs(&cur)
}

/// Che ca tep: tung dong, giu xuong dong. Byte khong phai UTF-8 duoc thay bang ky tu thay the.
pub fn mask_text(raw: &[u8], home: Option<&str>) -> String {
    let text = String::from_utf8_lossy(raw);
    let mut out = String::with_capacity(text.len());
    for l in text.split_inclusive('\n') {
        let (body, nl) = match l.strip_suffix('\n') {
            Some(b) => (b, "\n"),
            None => (l, ""),
        };
        out.push_str(&mask_line(body, home));
        out.push_str(nl);
    }
    out
}

fn home_dir() -> Option<String> {
    std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .ok()
        .filter(|h| !h.is_empty())
}

// ---------------------------------------------------------------- ma loi

/// Anh xa loi I/O sang ma on dinh cua giao dien.
pub fn io_code(e: &std::io::Error) -> &'static str {
    if rlt_platform::disk::is_disk_full_text(&e.to_string()) {
        return "disk_full";
    }
    match e.raw_os_error() {
        Some(28) if cfg!(unix) => "disk_full",                // ENOSPC
        Some(112) | Some(39) if cfg!(windows) => "disk_full", // ERROR_DISK_FULL, ERROR_HANDLE_DISK_FULL
        Some(30) if cfg!(unix) => "not_writable",             // EROFS
        _ if e.kind() == std::io::ErrorKind::PermissionDenied => "not_writable",
        _ => "write_failed",
    }
}

// ---------------------------------------------------------------- xuat nhat ky

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExportOut {
    pub path: String,
    pub name: String,
}

/// Doc phan duoi (toi da `MAX_FILE_BYTES`) cua tep; neu cat giua chung thi bo dong dau do dang dang.
fn read_tail(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut f = std::fs::File::open(path)?;
    let len = f.metadata()?.len();
    let cut = len > MAX_FILE_BYTES;
    if cut {
        f.seek(SeekFrom::Start(len - MAX_FILE_BYTES))?;
    }
    let mut buf = Vec::new();
    f.take(MAX_FILE_BYTES).read_to_end(&mut buf)?;
    if cut {
        if let Some(p) = buf.iter().position(|b| *b == b'\n') {
            buf.drain(..=p);
        }
    }
    Ok(buf)
}

/// Danh sach `*.log` (khong de quy), sap theo ten de goi on dinh.
fn log_files(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|x| x.to_str())
                    .is_some_and(|x| x.eq_ignore_ascii_case("log"))
        })
        .collect();
    v.sort();
    Ok(v)
}

/// Tao goi trong bo nho: `diag.txt` truoc, roi cac `*.log` da che. `home` chi de test truyen vao.
pub fn build_zip(logs: &Path, diag: &str, home: Option<&str>) -> Result<Vec<u8>, &'static str> {
    let mut z = ZipWriter::new();
    z.add("diag.txt", mask_text(diag.as_bytes(), home).as_bytes());
    for p in log_files(logs).map_err(|_| "logs_unreadable")? {
        let name = p
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or("logs_unreadable")?;
        let raw = read_tail(&p).map_err(|_| "logs_unreadable")?;
        z.add(name, mask_text(&raw, home).as_bytes());
    }
    Ok(z.finish())
}

/// Ghi goi vao `dest_dir/rlt-logs-<date>.zip` (ghi tep tam roi doi ten; loi thi don tep tam).
pub fn export_logs(
    logs: &Path,
    dest_dir: &Path,
    date: &str,
    diag: &str,
    home: Option<&str>,
) -> Result<ExportOut, &'static str> {
    let zip = build_zip(logs, diag, home)?;
    std::fs::create_dir_all(dest_dir).map_err(|e| io_code(&e))?;
    let name = format!("rlt-logs-{date}.zip");
    let path = dest_dir.join(&name);
    let tmp = dest_dir.join(format!("{name}.part"));
    let res = std::fs::write(&tmp, &zip).and_then(|_| std::fs::rename(&tmp, &path));
    if let Err(e) = res {
        let _ = std::fs::remove_file(&tmp);
        return Err(io_code(&e));
    }
    Ok(ExportOut {
        path: path.to_string_lossy().into_owned(),
        name,
    })
}

// ---------------------------------------------------------------- ban chan doan

/// Noi dung `diag.txt`: chi gia tri khong rieng tu.
pub fn diag_report(
    version: &str,
    ui_language: &str,
    free_bytes: Option<u64>,
    schema_version: Option<i64>,
) -> String {
    let free = free_bytes.map_or("unknown".to_string(), |b| {
        format!("{} MB", b / (1024 * 1024))
    });
    let schema = schema_version.map_or("unknown".to_string(), |v| v.to_string());
    format!(
        "Recorder Live Translate\n\
         app_version: {version}\n\
         os: {}\n\
         arch: {}\n\
         ui_language: {ui_language}\n\
         free_disk: {free}\n\
         db_schema_version: {schema}\n",
        std::env::consts::OS,
        std::env::consts::ARCH
    )
}

fn today_utc() -> String {
    let now = crate::session::usage_soniox::now_secs();
    rlt_features::soniox_usage::epoch_to_utc_rfc3339(now)[..10].to_string()
}

fn collect_diag(app: &AppHandle, s: &SessionState) -> String {
    let (lang, schema) = {
        let st = s.svc.store.lock().unwrap_or_else(|e| e.into_inner());
        let lang = st
            .conn()
            .query_row(
                "SELECT ui_language FROM settings WHERE settings_id = 1",
                [],
                |r| r.get::<_, String>(0),
            )
            .unwrap_or_else(|_| "unknown".into());
        (lang, st.user_version().ok())
    };
    let free = app
        .path()
        .app_data_dir()
        .ok()
        .and_then(|d| rlt_platform::disk::free_bytes(&d));
    diag_report(&app.package_info().version.to_string(), &lang, free, schema)
}

// ---------------------------------------------------------------- lenh Tauri

/// Nen nhat ky da che vao Downloads. Tra `{path, name}`; loi la ma on dinh.
#[tauri::command]
pub async fn diag_export_logs(app: AppHandle, s: State<'_, SessionState>) -> Res<ExportOut> {
    let logs = crate::diag::logs_dir().ok_or("logs_dir_unavailable")?;
    let dest = app
        .path()
        .download_dir()
        .map_err(|_| "downloads_not_found".to_string())?;
    let diag = collect_diag(&app, &s);
    let out = tauri::async_runtime::spawn_blocking(move || {
        export_logs(&logs, &dest, &today_utc(), &diag, home_dir().as_deref())
    })
    .await
    .map_err(|_| "write_failed".to_string())?
    .map_err(|c| c.to_string())?;
    crate::diag::log("support", &format!("export_logs name={}", out.name));
    Ok(out)
}

/// Ban chan doan dang van ban de dan vao bao loi.
#[tauri::command]
pub async fn diag_text(app: AppHandle, s: State<'_, SessionState>) -> Res<String> {
    Ok(mask_text(
        collect_diag(&app, &s).as_bytes(),
        home_dir().as_deref(),
    ))
}

/// Noi dung NOTICE (giay phep ben thu ba).
#[tauri::command]
pub fn notice_text() -> String {
    NOTICE.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rlt_features::zipmini::read_stored;

    // Khoa gia: khong phai khoa that.
    const FAKES: [&str; 8] = [
        "sk-FAKEopenaiKEY1234",
        "sk-ant-FAKE0000111122",
        "AIzaFAKEgoogleKEY99",
        "snx_FAKEsoniox12345",
        "ghp_FAKEgithubtoken1",
        "eyJFAKEjwtheader",
        "FAKEhexdeadbeefdeadbeefdeadbeef0123",
        "SecretValueNoPrefix",
    ];

    fn tmp(tag: &str) -> PathBuf {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let p = std::env::temp_dir().join(format!(
            "rlt-support-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn masks_prefixed_and_long_key_like_strings() {
        for k in &FAKES[..7] {
            let m = mask_line(&format!("loi goi API voi {k} that bai"), None);
            assert!(!m.contains(k), "{k} -> {m}");
            assert!(m.contains(MASK), "{m}");
            assert!(
                m.starts_with("loi goi API voi ") && m.ends_with(" that bai"),
                "{m}"
            );
        }
        // tu thuong ngan, so ngan khong bi che
        let plain = "mic=default rate=48000 state=recording sk=1";
        assert_eq!(mask_line(plain, None), plain);
        // tien to khoa nhung qua ngan khong phai khoa
        assert_eq!(mask_line("sk-1 ghp_x", None), "sk-1 ghp_x");
    }

    #[test]
    fn masks_bearer_and_basic_tokens_in_any_case() {
        let m = mask_line("Authorization: Bearer abc.def-123 trailing", None);
        assert_eq!(m, "Authorization: Bearer [che] trailing");
        let m = mask_line("header bearer SHORT", None);
        assert_eq!(m, "header bearer [che]");
        let m = mask_line("Authorization: Basic dXNlcjpwYXNz", None);
        assert!(!m.contains("dXNlcjpwYXNz"), "{m}");
        // da che roi thi khong che lai
        assert_eq!(mask_line("Bearer [che]", None), "Bearer [che]");
    }

    #[test]
    fn masks_values_after_sensitive_names_but_not_lookalikes() {
        let m = mask_line(
            "GET /v1/x?key=abc123&lang=pt api_key=\"p4ss\" token: t0k3n, ok",
            None,
        );
        assert!(
            !m.contains("abc123") && !m.contains("p4ss") && !m.contains("t0k3n"),
            "{m}"
        );
        assert!(m.contains("lang=pt"), "{m}");
        assert!(m.contains("key=[che]&lang=pt"), "{m}");
        assert!(m.contains("api_key=\"[che]\""), "{m}");
        // ten dung chung chu khac, hoac khong co dau gan: giu nguyen
        let keep = "monkey=banana keyboard=on key_len=5 the key is mine";
        assert_eq!(mask_line(keep, None), keep);
    }

    #[test]
    fn masks_user_home_paths() {
        let m = mask_line("mo /Users/alice/Library/Application Support/x/rlt.db", None);
        assert_eq!(m, "mo /Users/[user]/Library/Application Support/x/rlt.db");
        let m = mask_line(r"mo C:\Users\Bob Smith\AppData\Roaming\x", None);
        assert!(!m.contains("Bob"), "{m}");
        assert!(m.contains(r"C:\Users\[user]\AppData"), "{m}");
        assert!(!mask_line("/home/carol/.config/x", None).contains("carol"));
        // HOME that, ca hai kieu gach
        let m = mask_line(
            "tep /Volumes/Node/zed/a/b va \\Volumes\\Node\\zed\\c",
            Some("/Volumes/Node/zed"),
        );
        assert_eq!(m, "tep ~/a/b va ~\\c");
        // HOME qua ngan (vd "/") khong duoc thay hang loat
        assert_eq!(mask_line("/a/b", Some("/")), "/a/b");
    }

    #[test]
    fn mask_is_idempotent_and_keeps_line_structure() {
        let raw = "a sk-FAKEopenaiKEY1234 b\r\nkey=zzz\n\nlast no newline Bearer xyz";
        let once = mask_text(raw.as_bytes(), Some("/Users/q"));
        assert_eq!(mask_text(once.as_bytes(), Some("/Users/q")), once);
        assert_eq!(once.matches('\n').count(), 3);
        assert!(once.contains("\r\n"));
        assert!(!once.contains("FAKE") && !once.contains("zzz") && !once.contains("xyz"));
    }

    #[test]
    fn non_utf8_bytes_do_not_panic() {
        let m = mask_text(&[b'a', 0xFF, 0xFE, b'\n', b'b'], None);
        assert!(m.starts_with('a') && m.ends_with('b'));
    }

    fn sample_logs(dir: &Path) {
        std::fs::write(
            dir.join("diag.log"),
            format!(
                "t=1 startup diag_init\nt=2 net Authorization: Bearer {}\nt=3 open /Users/alice/Library/x\nt=4 key={}\n",
                FAKES[0], FAKES[7]
            ),
        )
        .unwrap();
        std::fs::write(dir.join("diag.1.log"), format!("old {} line\n", FAKES[2])).unwrap();
        // khong phai .log: khong duoc vao goi
        std::fs::write(dir.join("take1.wav"), b"RIFF....audio").unwrap();
        std::fs::write(dir.join("transcript.txt"), "noi dung phien bi mat").unwrap();
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("sub").join("nested.log"), "khong de quy").unwrap();
    }

    #[test]
    fn export_zip_has_diag_and_only_masked_log_files() {
        let (logs, dl) = (tmp("logs"), tmp("dl"));
        sample_logs(&logs);
        let diag = diag_report("9.9.9", "pt-PT", Some(5 * 1024 * 1024 * 1024), Some(3));
        let out = export_logs(&logs, &dl, "2026-12-06", &diag, None).unwrap();
        assert_eq!(out.name, "rlt-logs-2026-12-06.zip");
        assert_eq!(Path::new(&out.path), dl.join("rlt-logs-2026-12-06.zip"));
        assert!(!dl.join("rlt-logs-2026-12-06.zip.part").exists());
        let files =
            read_stored(&std::fs::read(&out.path).unwrap()).expect("zip doc lai duoc, CRC dung");
        let names: Vec<&str> = files.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["diag.txt", "diag.1.log", "diag.log"]);
        let all: String = files
            .iter()
            .map(|(_, d)| String::from_utf8(d.clone()).unwrap())
            .collect();
        // khong con khoa gia, duong dan nguoi dung; cac dong binh thuong con nguyen
        for f in FAKES {
            assert!(!all.contains(f), "lot {f}: {all}");
        }
        assert!(
            !all.contains("alice")
                && !all.contains("RIFF")
                && !all.contains("bi mat")
                && !all.contains("nested")
        );
        assert!(all.contains("t=1 startup diag_init"), "{all}");
        assert!(
            all.contains("app_version: 9.9.9") && all.contains("db_schema_version: 3"),
            "{all}"
        );
        assert!(
            all.contains("Bearer [che]") && all.contains("/Users/[user]/Library/x"),
            "{all}"
        );
        let _ = (std::fs::remove_dir_all(&logs), std::fs::remove_dir_all(&dl));
    }

    #[test]
    fn export_without_log_files_still_has_diag_and_again_overwrites() {
        let (logs, dl) = (tmp("empty"), tmp("dl2"));
        let a = export_logs(
            &logs,
            &dl.join("new").join("Downloads"),
            "2026-12-06",
            "x: 1\n",
            None,
        )
        .unwrap();
        let z = read_stored(&std::fs::read(&a.path).unwrap()).unwrap();
        assert_eq!(z.len(), 1);
        assert_eq!(z[0].0, "diag.txt");
        // cung ngay xuat lai: ghi de, khong loi
        export_logs(
            &logs,
            &dl.join("new").join("Downloads"),
            "2026-12-06",
            "x: 2\n",
            None,
        )
        .unwrap();
        let z = read_stored(&std::fs::read(&a.path).unwrap()).unwrap();
        assert_eq!(z[0].1, b"x: 2\n");
        let _ = (std::fs::remove_dir_all(&logs), std::fs::remove_dir_all(&dl));
    }

    #[test]
    fn huge_log_keeps_only_masked_tail_starting_at_a_full_line() {
        let (logs, dl) = (tmp("big"), tmp("dl3"));
        let line = "0123456789 ABCDEF line filler\n";
        let n = (MAX_FILE_BYTES as usize / line.len()) + 100;
        let mut body = line.repeat(n);
        body.push_str(&format!("fim {}\n", FAKES[0]));
        std::fs::write(logs.join("diag.log"), &body).unwrap();
        let out = export_logs(&logs, &dl, "2026-12-06", "d\n", None).unwrap();
        let z = read_stored(&std::fs::read(out.path).unwrap()).unwrap();
        let log = String::from_utf8(z[1].1.clone()).unwrap();
        assert!(log.len() as u64 <= MAX_FILE_BYTES);
        assert!(
            log.starts_with("0123456789 ABCDEF line filler\n"),
            "dong dau phai nguyen ven"
        );
        assert!(log.ends_with("fim [che]\n"));
        let _ = (std::fs::remove_dir_all(&logs), std::fs::remove_dir_all(&dl));
    }

    #[test]
    fn missing_logs_dir_is_a_coded_error() {
        let dl = tmp("dl4");
        let r = export_logs(&dl.join("khong-co"), &dl, "2026-12-06", "d", None);
        assert_eq!(r, Err("logs_unreadable"));
        assert!(!dl.join("rlt-logs-2026-12-06.zip").exists());
        let _ = std::fs::remove_dir_all(&dl);
    }

    #[test]
    fn destination_that_is_a_file_fails_with_a_code_and_leaves_no_part_file() {
        let (logs, dl) = (tmp("l5"), tmp("dl5"));
        let blocker = dl.join("Downloads");
        std::fs::write(&blocker, "la mot tep").unwrap();
        let r = export_logs(&logs, &blocker, "2026-12-06", "d", None);
        assert!(
            matches!(r, Err("write_failed") | Err("not_writable")),
            "{r:?}"
        );
        let _ = (std::fs::remove_dir_all(&logs), std::fs::remove_dir_all(&dl));
    }

    #[cfg(unix)]
    #[test]
    fn read_only_destination_reports_not_writable() {
        use std::os::unix::fs::PermissionsExt;
        let (logs, dl) = (tmp("l6"), tmp("dl6"));
        std::fs::set_permissions(&dl, std::fs::Permissions::from_mode(0o555)).unwrap();
        // chay duoi root thi quyen khong cam duoc: bo qua
        let probe = std::fs::write(dl.join("probe"), "x").is_ok();
        if !probe {
            let r = export_logs(&logs, &dl, "2026-12-06", "d", None);
            assert_eq!(r, Err("not_writable"));
        }
        std::fs::set_permissions(&dl, std::fs::Permissions::from_mode(0o755)).unwrap();
        let _ = (std::fs::remove_dir_all(&logs), std::fs::remove_dir_all(&dl));
    }

    #[test]
    fn io_errors_map_to_stable_codes() {
        use std::io::{Error, ErrorKind};
        assert_eq!(
            io_code(&Error::from(ErrorKind::PermissionDenied)),
            "not_writable"
        );
        assert_eq!(io_code(&Error::from(ErrorKind::NotFound)), "write_failed");
        #[cfg(unix)]
        {
            assert_eq!(io_code(&Error::from_raw_os_error(28)), "disk_full"); // ENOSPC
            assert_eq!(io_code(&Error::from_raw_os_error(30)), "not_writable"); // EROFS
            assert_eq!(io_code(&Error::from_raw_os_error(13)), "not_writable"); // EACCES
        }
        #[cfg(windows)]
        {
            assert_eq!(io_code(&Error::from_raw_os_error(112)), "disk_full");
            assert_eq!(io_code(&Error::from_raw_os_error(39)), "disk_full");
        }
    }

    #[test]
    fn diag_report_has_expected_fields_and_no_private_data() {
        let t = diag_report("1.2.3", "en", Some(1536 * 1024 * 1024), Some(3));
        for k in [
            "app_version: 1.2.3",
            "ui_language: en",
            "free_disk: 1536 MB",
            "db_schema_version: 3",
        ] {
            assert!(t.contains(k), "{t}");
        }
        assert!(t.contains(&format!("os: {}", std::env::consts::OS)));
        assert!(t.contains(&format!("arch: {}", std::env::consts::ARCH)));
        let unk = diag_report("1.2.3", "unknown", None, None);
        assert!(unk.contains("free_disk: unknown") && unk.contains("db_schema_version: unknown"));
        // khong co duong dan, khong co chuoi giong khoa sau khi qua bo loc
        assert_eq!(
            mask_text(t.as_bytes(), None),
            t,
            "ban chan doan khong bi che gi"
        );
        assert!(!t.contains('/') && !t.contains('\\'));
    }

    #[test]
    fn notice_is_embedded_and_not_empty() {
        let n = notice_text();
        assert!(n.len() > 1000);
        assert_eq!(n, NOTICE);
    }
}
