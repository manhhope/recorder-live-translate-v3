//! Che do test noi bo: danh sach email duoc cap lease that trong luc `blocked_v1` van BAT cho moi nguoi khac.
//!
//! Danh sach nam o MOT FILE NGOAI repo (`RLT_INTERNAL_ALLOWLIST_FILE`), mot email moi dong, chu thuong.
//! Dong trong va dong bat dau bang `#` bi bo qua. Moi dong khac duoc cat khoang trang va doi sang chu thuong; dong khong
//! giong email (khong dung mot dau `@`, co khoang trang giua, thieu phan truoc hoac sau `@`) bi bo qua.
//!
//! CACH DOC LAI: **doc lai file o MOI LAN HOI** (khong luu dem, khong theo mtime). File chi vai dong nen ton vai
//! micro giay, va tranh duoc loi dong ho/mtime kem chinh xac (hai lan ghi trong cung mot tich tac thi mtime khong doi).
//! Doi noi dung file thi co hieu luc o yeu cau lease ke tiep, khong can dung lai may chu. Go mot email khoi file thi
//! nguoi do bi chan o nhip tim hoac lan gia han ke tiep.
//!
//! FAIL CLOSED: khong dat bien, file thieu, khong doc duoc, qua lon, khong phai UTF-8, hoac khong co dong hop le nao
//! thi KHONG AI nam trong danh sach.
//!
//! Khong khop kieu Gmail (khong bo dau cham, khong bo `+tag`): so khop dung tung ky tu sau khi doi sang chu thuong.

use crate::util::{hex, hmac_sha256};
use std::collections::HashSet;
use std::io::Read;
use std::path::Path;

/// File lon hon muc nay bi coi la hong (danh sach noi bo chi vai chuc dong).
pub const MAX_ALLOWLIST_BYTES: u64 = 256 * 1024;

/// Phan tich noi dung file thanh tap email chu thuong hop le.
pub fn parse_allowlist(text: &str) -> HashSet<String> {
    text.lines()
        .map(|l| l.trim().to_ascii_lowercase())
        .filter(|l| !l.is_empty() && !l.starts_with('#') && looks_like_email(l))
        .collect()
}

fn looks_like_email(s: &str) -> bool {
    let mut parts = s.split('@');
    matches!((parts.next(), parts.next(), parts.next()), (Some(l), Some(d), None) if !l.is_empty() && !d.is_empty())
        && !s.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// Doc danh sach tu file. Moi loi (thieu, qua lon, khong doc duoc) tra `None`; nguoi goi coi nhu danh sach rong.
pub fn load_allowlist(path: &Path) -> Option<HashSet<String>> {
    let f = std::fs::File::open(path).ok()?;
    let mut raw = String::new();
    f.take(MAX_ALLOWLIST_BYTES + 1).read_to_string(&mut raw).ok()?;
    if raw.len() as u64 > MAX_ALLOWLIST_BYTES {
        return None;
    }
    Some(parse_allowlist(&raw))
}

/// `email` co trong danh sach o file `path` khong. Doc lai file moi lan goi (xem tai lieu dau file).
pub fn is_allowed(path: Option<&Path>, email: &str) -> bool {
    let Some(path) = path else { return false };
    let email = email.trim().to_ascii_lowercase();
    if email.is_empty() {
        return false;
    }
    load_allowlist(path).is_some_and(|set| set.contains(&email))
}

/// Dang che de ghi nhat ky: `n***@gmail.com#a1b2c3d4`. KHONG bao gio chua email day du.
/// Phan sau `#` la 8 ky tu dau cua HMAC(pepper, email) de doi chieu cung mot nguoi qua cac dong ma khong lo email.
pub fn mask_email(pepper: &[u8], email: &str) -> String {
    let e = email.trim().to_ascii_lowercase();
    let tag = hex(&hmac_sha256(pepper, format!("internal-log\0{e}").as_bytes()))[..8].to_string();
    match e.split_once('@') {
        Some((local, dom)) => {
            let first: String = local.chars().take(1).collect();
            format!("{first}***@{dom}#{tag}")
        }
        None => format!("***#{tag}"),
    }
}

/// Tai khoan co thuoc che do noi bo khong: che do dang mo, `email_verified` va email nam trong file.
/// Dung de chon han muc rieng (khong dung de cap quyen: viec cap quyen o `lease.rs` co ma loi rieng cho tung ly do).
pub(crate) fn account_is_internal(conn: &rusqlite::Connection, cfg: &crate::config::Config, account_id: &str) -> bool {
    if !cfg.internal_mode() {
        return false;
    }
    let row: Option<(String, i64)> = conn
        .query_row("SELECT email, email_verified FROM account WHERE id = ?1", rusqlite::params![account_id], |r| Ok((r.get(0)?, r.get(1)?)))
        .ok();
    matches!(row, Some((email, 1)) if is_allowed(cfg.internal_allowlist_file.as_deref(), &email))
}
