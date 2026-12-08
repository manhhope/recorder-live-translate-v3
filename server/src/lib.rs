//! Dich vu tai khoan va giay phep (KHUNG, GIA LAP). Xem ADR-26 va spec thuong mai B v1.1 (US-B18..B23).
//!
//! Bat bien (ADR-26 muc 12, Soniox ToS muc 3 va 18):
//! - khong co khoa goc trong ma, khong thu tien; chi goi Soniox that o che do test noi bo (xem ben duoi), con lai la ban gia;
//! - `blocked_v1` bat mac dinh va chan moi duong cap lease that, TRU che do test noi bo: tai khoan `email_verified` nam trong
//!   danh sach email ngoai repo (`RLT_INTERNAL_ALLOWLIST_FILE`) moi nhan khoa Soniox tam that cua chu (xem `internal.rs`, `soniox.rs`).

pub mod admin;
pub mod appconfig;
pub mod caps;
pub mod config;
pub mod db;
pub mod drive_exchange;
pub mod fake_google;
pub mod google_exchange;
pub mod http;
pub mod idtoken;
pub mod internal;
pub mod jwks;
pub mod lease;
pub mod limits;
pub mod service;
pub mod soniox;
pub mod switches;
pub mod util;

pub use config::{Config, LeaseBackend};
pub use service::{ApiError, Service};
pub use util::Clock;
