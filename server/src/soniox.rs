//! Cap khoa Soniox TAM THAT cho che do test noi bo (khoa cua chu, KHONG thuong mai, dung toi khi Soniox chap thuan V-1).
//!
//! Chi dung duoc khi: backend `real`, `blocked_v1` van bat, tai khoan co `email_verified` va nam trong danh sach noi bo
//! (xem `internal.rs`). Khoa goc cua chu chi nam trong bo nho may chu (`RLT_SONIOX_API_KEY` hoac `RLT_SONIOX_API_KEY_FILE`,
//! ngoai repo); app chi nhan khoa tam song ngan, gioi han thoi luong ket noi.
//!
//! Giao dien `TempKeyIssuer` de kiem thu thay bang ban gia: test KHONG BAO GIO goi Soniox that.
//! API: `POST /v1/auth/temporary-api-key` (Bearer = khoa goc), thân JSON `usage_type`, `expires_in_seconds` (1..3600),
//! `client_reference_id` (<= 256), `max_session_duration_seconds` (1..18000), `single_use`; tra 201 `{api_key, expires_at}`.

use crate::config::Secret;
use serde_json::{json, Value};
use std::io::Read;
use std::time::Duration;

pub const SONIOX_API_BASE: &str = "https://api.soniox.com";
pub const SONIOX_WS_URL: &str = "wss://stt-rt.soniox.com/transcribe-websocket";
/// Gia tri Soniox chap nhan cho luong phien am thoi gian thuc (khong the them tien to `internal`: Soniox chi nhan enum co dinh).
pub const SONIOX_USAGE_TYPE: &str = "transcribe_websocket";
/// Nhan tach chi phi o so cai cua ta (cot `lease.usage_type`) va tien to cua `client_reference_id` gui Soniox.
pub const INTERNAL_USAGE_TYPE: &str = "internal_transcribe_websocket";
pub const INTERNAL_PREFIX: &str = "internal:";
const MAX_RESPONSE_BYTES: u64 = 64 * 1024;

#[derive(Debug, Clone)]
pub struct TempKeyRequest {
    pub client_reference_id: String,
    pub expires_in_seconds: i64,
    pub max_session_duration_seconds: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IssueError {
    /// May chu chua nap khoa goc cua chu.
    NotConfigured,
    /// Khong toi duoc Soniox, qua han, bi gioi han tan suat hoac Soniox loi 5xx.
    Unavailable,
    /// Soniox tu choi (khoa goc sai/het han, yeu cau khong hop le).
    Rejected(u16),
}

pub trait TempKeyIssuer: Send + Sync {
    /// Tra `api_key` tam. KHONG BAO GIO duoc ghi nhat ky hay luu CSDL.
    fn issue(&self, req: &TempKeyRequest) -> Result<String, IssueError>;
}

/// Goi Soniox that. `base` chi dat lai duoc trong ma (kiem thu loopback), khong doc tu moi truong.
pub struct SonioxHttpIssuer {
    base: String,
    key: Secret,
}

impl SonioxHttpIssuer {
    pub fn new(base: &str, key: Secret) -> Self {
        SonioxHttpIssuer { base: base.trim_end_matches('/').to_string(), key }
    }
    pub fn production(key: Secret) -> Self {
        Self::new(SONIOX_API_BASE, key)
    }
}

impl std::fmt::Debug for SonioxHttpIssuer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SonioxHttpIssuer").field("base", &self.base).field("key", &"***").finish()
    }
}

impl TempKeyIssuer for SonioxHttpIssuer {
    fn issue(&self, req: &TempKeyRequest) -> Result<String, IssueError> {
        let client = reqwest::blocking::Client::builder()
            .connect_timeout(Duration::from_secs(3))
            .timeout(Duration::from_secs(8))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| IssueError::Unavailable)?;
        let body: Value = json!({
            "usage_type": SONIOX_USAGE_TYPE,
            "expires_in_seconds": req.expires_in_seconds.clamp(1, 3600),
            "max_session_duration_seconds": req.max_session_duration_seconds.clamp(1, 18_000),
            "client_reference_id": req.client_reference_id.chars().take(256).collect::<String>(),
            "single_use": false,
        });
        let resp = client
            .post(format!("{}/v1/auth/temporary-api-key", self.base))
            .header("Authorization", format!("Bearer {}", self.key.expose()))
            .header("Content-Type", "application/json")
            .body(body.to_string())
            .send()
            .map_err(|_| IssueError::Unavailable)?;
        let status = resp.status().as_u16();
        let mut raw = Vec::new();
        resp.take(MAX_RESPONSE_BYTES + 1).read_to_end(&mut raw).map_err(|_| IssueError::Unavailable)?;
        if raw.len() as u64 > MAX_RESPONSE_BYTES {
            return Err(IssueError::Unavailable);
        }
        match status {
            200 | 201 => {
                let v: Value = serde_json::from_slice(&raw).map_err(|_| IssueError::Unavailable)?;
                v["api_key"].as_str().filter(|k| !k.trim().is_empty()).map(str::to_string).ok_or(IssueError::Unavailable)
            }
            400 | 401 | 403 => Err(IssueError::Rejected(status)),
            _ => Err(IssueError::Unavailable),
        }
    }
}
