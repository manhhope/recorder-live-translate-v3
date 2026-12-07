//! Tinh nang M2 cua Recorder Live Translate v3, xay tren `rlt-store` (SQLite + FTS5).
//!
//! Moi module nhan `&Store` va (khi can dau thoi gian) mot chuoi ISO 8601 UTC do nguoi goi
//! cung cap, de test khong phu thuoc dong ho. Ma OAuth Drive nam o `drive_google` (token chi qua `rlt-secrets`).

pub mod docx;
pub mod drive;
pub mod drive_google;
mod error;
pub mod export;
pub mod glossary;
pub mod highlights;
pub mod import_dotnet;
pub mod javis_sync;
pub mod meeting;
pub mod minutes;
pub mod minutes_export;
pub mod search;
pub mod soniox_usage;
pub mod usage;
pub mod usage_cache;
pub mod zipmini;

pub use error::{FeatureError, Result};
