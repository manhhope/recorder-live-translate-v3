//! Dong lenh quan tri: `rlt-account-server admin-init-owner <email>`. Chay TRUOC khi mo CSDL; chi tao tep danh sach quan tri
//! (quyen 600) voi mot owner, khong ghi de tep co san. Chu chon owner dau tien tren may chu sau khi trien khai (ADR muc 5).

use std::path::PathBuf;

pub fn admin_init_owner(args: &[String]) -> Result<String, String> {
    let email = args.first().ok_or("cach dung: rlt-account-server admin-init-owner <email>")?;
    let path = std::env::var("RLT_ADMIN_USERS_FILE").ok().filter(|v| !v.trim().is_empty()).map(PathBuf::from).ok_or("thieu bien RLT_ADMIN_USERS_FILE")?;
    let norm = super::adminlist::init_owner(&path, email)?;
    Ok(format!("da tao {} voi owner {norm}", path.display()))
}
