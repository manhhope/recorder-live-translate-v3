//! Dich vu tai khoan va giay phep (KHUNG, GIA LAP). Xem ADR-26 va spec thuong mai B v1.1 (US-B18..B23).
//!
//! Bat bien (ADR-26 muc 12, Soniox ToS muc 3 va 18):
//! - khong goi nha cung cap that, khong co khoa goc trong ma, khong cap khoa that, khong thu tien;
//! - `blocked_v1` bat mac dinh va chan moi duong cap lease that.

pub mod caps;
pub mod config;
pub mod db;
pub mod drive_exchange;
pub mod fake_google;
pub mod google_exchange;
pub mod http;
pub mod idtoken;
pub mod jwks;
pub mod lease;
pub mod limits;
pub mod service;
pub mod util;

pub use config::{Config, LeaseBackend};
pub use service::{ApiError, Service};
pub use util::Clock;
