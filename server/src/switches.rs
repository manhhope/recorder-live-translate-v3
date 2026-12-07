//! Cong tac van hanh ma CA app API lan dashboard cung doc: muc dung dich vu (M1/M2/M3) va `blocked_v1` hieu luc.
//!
//! Nguon su that la bang `service_state` (mot dong). Hai tep co (`pause.m1`, `pause.m2`, `blocked_v1.force`) trong thu muc
//! `RLT_FLAG_DIR` la loi thoat khan cap khi CSDL hong: lay muc CAO HON. Loi doc = coi nhu BAT (fail closed).

use crate::config::Config;
use rusqlite::Connection;
use std::path::Path;

pub const FLAG_PAUSE_M1: &str = "pause.m1";
pub const FLAG_PAUSE_M2: &str = "pause.m2";
pub const FLAG_BLOCKED_FORCE: &str = "blocked_v1.force";

fn flag_present(dir: Option<&Path>, name: &str) -> bool {
    dir.is_some_and(|d| d.join(name).exists())
}

/// Muc dung do tep co ep (0 neu khong co tep nao).
pub fn flag_pause_level(cfg: &Config) -> i64 {
    let d = cfg.flag_dir.as_deref();
    if flag_present(d, FLAG_PAUSE_M2) {
        2
    } else if flag_present(d, FLAG_PAUSE_M1) {
        1
    } else {
        0
    }
}

pub fn flag_blocked_force(cfg: &Config) -> bool {
    flag_present(cfg.flag_dir.as_deref(), FLAG_BLOCKED_FORCE)
}

/// Muc dung hieu luc = max(CSDL, tep co). Khong doc duoc CSDL thi la 1 (chan lease moi), khong bao gio la 0.
pub fn pause_level(conn: &Connection, cfg: &Config) -> i64 {
    let db = conn.query_row("SELECT pause_level FROM service_state WHERE id = 1", [], |r| r.get::<_, i64>(0)).unwrap_or(1);
    db.max(flag_pause_level(cfg))
}

/// Cac nguon cua `blocked_v1`; hieu luc = bat ky nguon nao bat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockedV1 {
    pub env: bool,
    pub db: bool,
    pub file: bool,
}

impl BlockedV1 {
    pub fn effective(&self) -> bool {
        self.env || self.db || self.file
    }
    /// Co nguon ngoai CSDL ep bat (bien moi truong hoac tep): dashboard khong tat duoc.
    pub fn forced_outside_db(&self) -> bool {
        self.env || self.file
    }
}

/// Khong doc duoc bang thi `db = true` (fail closed).
pub fn blocked_v1(conn: &Connection, cfg: &Config) -> BlockedV1 {
    let db = conn.query_row("SELECT blocked_v1 FROM service_state WHERE id = 1", [], |r| r.get::<_, i64>(0)).map(|v| v != 0).unwrap_or(true);
    BlockedV1 { env: cfg.blocked_v1, db, file: flag_blocked_force(cfg) }
}
