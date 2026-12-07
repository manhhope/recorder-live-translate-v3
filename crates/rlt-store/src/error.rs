use std::fmt;

#[derive(Debug)]
pub enum StoreError {
    Sqlite(rusqlite::Error),
    /// File schema khong co dau `@@MIGRATION` hop le.
    BadMigration(String),
    NotFound(&'static str),
    /// Loi tai lieu AI co ma co dinh: `doc_limit_reached`, `doc_missing` (ADR-21 muc 5.4).
    Doc(&'static str),
    /// Loi session phu co ma co dinh: `ses_limit_reached`, `ses_self`, `ses_missing` (ADR-24).
    Ses(&'static str),
    /// Loi nhan nguoi noi co ma co dinh (N-3): `speaker_merge_cycle`, `speaker_merge_self`, `speaker_unknown`.
    Speaker(&'static str),
    /// Loi ghi/doc tep `.md` (khong chua duong dan).
    Io(String),
    /// Con mot phien o trang thai `recording` trong CSDL (chi muc `uq_sessions_one_recording`) nen khong mo them phien moi.
    RecordingExists,
}

pub type Result<T> = std::result::Result<T, StoreError>;

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Sqlite(e) => write!(f, "sqlite: {e}"),
            StoreError::BadMigration(m) => write!(f, "migration khong hop le: {m}"),
            StoreError::NotFound(what) => write!(f, "khong tim thay {what}"),
            StoreError::Doc(code) | StoreError::Ses(code) | StoreError::Speaker(code) => write!(f, "{code}"),
            StoreError::Io(m) => write!(f, "io: {m}"),
            StoreError::RecordingExists => write!(
                f,
                "con mot phien o trang thai recording trong CSDL (phien cu chua duoc dong)"
            ),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<rusqlite::Error> for StoreError {
    fn from(e: rusqlite::Error) -> Self {
        StoreError::Sqlite(e)
    }
}
