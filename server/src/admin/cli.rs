//! Dong lenh quan tri: `rlt-account-server admin-init-owner <email>`. Chay TRUOC khi mo CSDL; chi tao tep danh sach quan tri
//! (quyen 600) voi mot owner, khong ghi de tep co san. Chu chon owner dau tien tren may chu sau khi trien khai (ADR muc 5).

use std::path::PathBuf;

pub fn admin_init_owner(args: &[String]) -> Result<String, String> {
    let email = args.first().ok_or("cach dung: rlt-account-server admin-init-owner <email>")?;
    let path = std::env::var("RLT_ADMIN_USERS_FILE").ok().filter(|v| !v.trim().is_empty()).map(PathBuf::from).ok_or("thieu bien RLT_ADMIN_USERS_FILE")?;
    let norm = super::adminlist::init_owner(&path, email)?;
    Ok(format!("da tao {} voi owner {norm}", path.display()))
}

/// `rlt-account-server service-token new <nhan> | revoke <id> | list`: quan ly token dich vu cua Javis (chi dung R87, R88).
/// Chay TRUOC khi mo may chu. Token ro chi in MOT LAN o lenh `new`; CSDL chi giu ban bam SHA-256.
pub fn service_token(args: &[String]) -> Result<String, String> {
    let usage = "cach dung: rlt-account-server service-token new <nhan> | revoke <id> | list";
    let path = std::env::var("RLT_ACCOUNT_DB").map_err(|_| "thieu bien moi truong RLT_ACCOUNT_DB".to_string())?;
    let conn = crate::db::open(Some(&path)).map_err(|e| format!("khong mo duoc CSDL: {e}"))?;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    match args.first().map(String::as_str) {
        Some("new") => {
            let label = args.get(1).ok_or(usage)?;
            let (id, token) = super::alerts::service_token_new(&conn, label, now)?;
            Ok(format!("id: {id}\ntoken: {token}\nLuu token vao Javis ngay bay gio: token khong hien lai lan nao nua (may chu chi giu ban bam)."))
        }
        Some("revoke") => {
            let id = args.get(1).ok_or(usage)?;
            if super::alerts::service_token_revoke(&conn, id, now)? {
                Ok(format!("da thu hoi {id}"))
            } else {
                Err(format!("khong co token chua thu hoi voi id {id}"))
            }
        }
        Some("list") => {
            let rows = super::alerts::service_token_list(&conn)?;
            if rows.is_empty() {
                return Ok("chua co token nao".into());
            }
            Ok(rows
                .iter()
                .map(|(id, label, created, used, revoked)| format!("{id}\t{label}\ttao:{created}\tdung_cuoi:{}\t{}", used.map(|u| u.to_string()).unwrap_or_else(|| "-".into()), if revoked.is_some() { "da thu hoi" } else { "con hieu luc" }))
                .collect::<Vec<_>>()
                .join("\n"))
        }
        _ => Err(usage.into()),
    }
}
