//! Lop luu tru SQLite + FTS5 cho Recorder Live Translate v3 (ADR-6).
//!
//! Moi doan bien ban la mot hang `caption_lines`; khong co cot JSON chua ca bien ban.
//! Schema lay tu MOT file duy nhat `docs/schema-v3.sql` o goc repo v3 (nhung luc bien dich).

mod documents;
mod error;
mod migrate;
mod minutes;
mod models;
mod quick;
mod session_links;
mod speakers;
mod store;
pub mod upgrade;

pub use documents::{
    sha256_hex, DocFiles, DocStats, DocUse, Document, NewDocument, SweepReport, DOC_DIR,
    MAX_DOCS_PER_CONVERSATION,
};
pub use error::{Result, StoreError};
pub use migrate::{migrations, run_with as migrate_with_schema, SCHEMA_SQL};
pub use minutes::MinutesRow;
pub use models::*;
pub use quick::{NewQuickTranslation, QuickTranslation, QUICK_MAX_AGE_DAYS, QUICK_MAX_CHARS};
pub use session_links::{
    AttachedSession, SesUse, SessionBrief, SessionRange, MAX_AUX_SESSIONS,
};
pub use speakers::{
    line_is_guess, SpeakerCounters, SpeakerResolver, SPEAKER_LABELS_DEFAULT_ON,
};
pub use store::{fts_query, Store};
