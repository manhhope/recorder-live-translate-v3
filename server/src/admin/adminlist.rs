//! Danh sach quan tri vien: MOT TEP JSON tren may chu la nguon su that (ADR-27 muc 5, A-AD4). Bang `admin_user` chi la ban sao.
//!
//! Dinh dang: `{"admins":[{"email":"a@x.com","role":"owner"},{"email":"b@x.com","role":"admin"}]}`.
//! Quy tac: quyen tep 600 (Unix), vai hop le, email chuan hoa khong trung, DUNG MOT owner (chi muc duy nhat `admin_user_one_owner`
//! cua DB; ADR ghi "it nhat mot", ban M1 siet hon cho khop DB). Tep sai thi moi route admin tra 503 `admin_unavailable`.

use super::perms::Role;
use crate::service::normalize_email;
use serde_json::{json, Value};
use std::path::Path;

pub const MAX_FILE_BYTES: u64 = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdminList {
    /// Email DA CHUAN HOA va vai.
    pub admins: Vec<(String, Role)>,
}

impl AdminList {
    pub fn role_of(&self, email: &str) -> Option<Role> {
        let e = normalize_email(email);
        self.admins.iter().find(|(m, _)| *m == e).map(|(_, r)| *r)
    }
}

fn email_ok(e: &str) -> bool {
    e.len() <= 254 && e.matches('@').count() == 1 && !e.starts_with('@') && !e.ends_with('@') && e.bytes().all(|b| b.is_ascii_graphic())
}

/// Phan tich noi dung tep. Thong bao loi KHONG chua email hay noi dung tep.
pub fn parse(text: &str) -> Result<AdminList, String> {
    let v: Value = serde_json::from_str(text).map_err(|_| "tep khong phai JSON hop le".to_string())?;
    let arr = v.get("admins").and_then(Value::as_array).ok_or("thieu mang admins")?;
    let mut admins: Vec<(String, Role)> = Vec::new();
    for (i, a) in arr.iter().enumerate() {
        let email = a.get("email").and_then(Value::as_str).ok_or(format!("muc {i}: thieu email"))?;
        let role = a.get("role").and_then(Value::as_str).and_then(Role::parse).ok_or(format!("muc {i}: vai khong hop le"))?;
        let norm = normalize_email(email);
        if !email_ok(&norm) {
            return Err(format!("muc {i}: email khong hop le"));
        }
        if admins.iter().any(|(m, _)| *m == norm) {
            return Err(format!("muc {i}: email trung sau khi chuan hoa"));
        }
        admins.push((norm, role));
    }
    let owners = admins.iter().filter(|(_, r)| *r == Role::Owner).count();
    if owners != 1 {
        return Err(format!("phai co dung mot owner, hien co {owners}"));
    }
    Ok(AdminList { admins })
}

#[cfg(unix)]
fn mode_ok(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let mode = std::fs::metadata(path).map_err(|_| "khong doc duoc tep danh sach quan tri".to_string())?.permissions().mode();
    if mode & 0o077 != 0 {
        return Err("quyen tep danh sach quan tri qua rong, hay chmod 600".into());
    }
    Ok(())
}

#[cfg(not(unix))]
fn mode_ok(_: &Path) -> Result<(), String> {
    Ok(())
}

/// Nhom hoac nguoi khac co quyen tren tep nay khong. Windows khong co bit quyen kieu Unix nen coi nhu khong (cung quy uoc voi `mode_ok`).
#[cfg(unix)]
pub(crate) fn others_have_access(meta: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o077 != 0
}

#[cfg(not(unix))]
pub(crate) fn others_have_access(_: &std::fs::Metadata) -> bool {
    false
}

pub fn load(path: &Path) -> Result<AdminList, String> {
    mode_ok(path)?;
    let meta = std::fs::metadata(path).map_err(|_| "khong doc duoc tep danh sach quan tri".to_string())?;
    if meta.len() > MAX_FILE_BYTES {
        return Err("tep danh sach quan tri qua lon".into());
    }
    let text = std::fs::read_to_string(path).map_err(|_| "khong doc duoc tep danh sach quan tri".to_string())?;
    parse(&text)
}

/// Dau van tay de biet tep da doi (thoi gian sua + do dai).
pub fn stamp(path: &Path) -> Option<(std::time::SystemTime, u64)> {
    let m = std::fs::metadata(path).ok()?;
    Some((m.modified().ok()?, m.len()))
}

/// Duong khan cap/khoi tao: tao tep voi MOT owner. Khong ghi de tep da co. Tra email da chuan hoa.
pub fn init_owner(path: &Path, email: &str) -> Result<String, String> {
    let norm = normalize_email(email);
    if !email_ok(&norm) {
        return Err("email khong hop le".into());
    }
    let body = serde_json::to_string_pretty(&json!({"admins": [{"email": norm, "role": "owner"}]})).map_err(|_| "loi noi bo".to_string())?;
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts.open(path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            "tep danh sach quan tri da ton tai, khong ghi de (sua tay de them nguoi)".to_string()
        } else {
            "khong tao duoc tep danh sach quan tri".to_string()
        }
    })?;
    use std::io::Write;
    f.write_all(body.as_bytes()).and_then(|_| f.write_all(b"\n")).map_err(|_| "khong ghi duoc tep danh sach quan tri".to_string())?;
    Ok(norm)
}

#[cfg(test)]
mod tests {
    use super::*;

    const OK: &str = r#"{"admins":[{"email":"Chu.Nha@Gmail.com","role":"owner"},{"email":"a@x.test","role":"admin"},{"email":"v@x.test","role":"viewer"}]}"#;

    #[test]
    fn doc_dung_va_chuan_hoa_email() {
        let l = parse(OK).unwrap();
        assert_eq!(l.role_of("chunha+x@gmail.com"), Some(Role::Owner));
        assert_eq!(l.role_of("A@X.TEST"), Some(Role::Admin));
        assert_eq!(l.role_of("khac@x.test"), None);
    }

    #[test]
    fn tu_choi_tep_sai() {
        for bad in [
            "",
            "{}",
            r#"{"admins":[]}"#,
            r#"{"admins":[{"email":"a@x.test","role":"admin"}]}"#,
            r#"{"admins":[{"email":"a@x.test","role":"god"}]}"#,
            r#"{"admins":[{"email":"a@x.test","role":"owner"},{"email":"b@x.test","role":"owner"}]}"#,
            r#"{"admins":[{"email":"a@x.test","role":"owner"},{"email":"A@X.test","role":"admin"}]}"#,
            r#"{"admins":[{"email":"khong-co-a-cong","role":"owner"}]}"#,
            r#"{"admins":[{"role":"owner"}]}"#,
        ] {
            let e = parse(bad).unwrap_err();
            assert!(!e.contains("x.test"), "thong bao khong duoc chua email: {e}");
        }
    }

    #[test]
    fn init_owner_tao_tep_600_va_khong_ghi_de() {
        let dir = std::env::temp_dir().join(format!("rlt-admin-list-{}", crate::util::random_hex::<6>()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("admins.json");
        assert_eq!(init_owner(&p, " Chu@Example.TEST ").unwrap(), "chu@example.test");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&p).unwrap().permissions().mode() & 0o777, 0o600);
        }
        assert_eq!(load(&p).unwrap().role_of("chu@example.test"), Some(Role::Owner));
        assert!(init_owner(&p, "khac@example.test").unwrap_err().contains("da ton tai"));
        assert_eq!(load(&p).unwrap().admins.len(), 1);
        assert!(init_owner(&dir.join("x.json"), "khong-hop-le").is_err());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o644)).unwrap();
            assert!(load(&p).unwrap_err().contains("chmod 600"));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
