//! Khach hang lease (`/v1/lease*`, ADR-26 muc 5 va 19): xin khoa Soniox tam tu may chu tai khoan, nhip tim, gia han, ket thuc.
//!
//! Bat bien:
//! - Khoa tam CHI o bo nho: `LeaseKey` khong co `Debug`/`Display`/`Serialize` tiet lo gia tri, khong bao gio ghi dia.
//! - Che do BYOK khong bao gio goi cac ham nay (R-3): noi goi quyet dinh theo che do.
//! - Loi tra ve mang ma on dinh cua may chu (`quota_exhausted`, `cap_day`...) va cac truong `retry_after`, `resets_at`.

use serde_json::{json, Value};

use crate::client::AccountClient;
use crate::AccountError;

/// Khoa Soniox tam. Debug in `LeaseKey(***)`.
#[derive(Clone, PartialEq, Eq)]
pub struct LeaseKey(String);

impl LeaseKey {
    pub fn new(v: impl Into<String>) -> Self {
        LeaseKey(v.into())
    }
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for LeaseKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("LeaseKey(***)")
    }
}

/// Mot lease (hoac mot luong ke tiep cua lease do) kem khoa tam.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaseGrant {
    pub lease_id: String,
    pub ws_url: String,
    pub key: LeaseKey,
    pub expires_in_seconds: u64,
    /// Do dai luong nay (giay).
    pub max_session_seconds: u64,
    /// `day`, `month`, `lmax`, ... (han muc dang rang buoc).
    pub limit_kind: Option<String>,
    pub resets_at: Option<i64>,
    pub replayed: bool,
    pub cap: CapInfo,
}

/// Truong han muc server gui kem (AC-QT07.3, AC-QT08.4). Thieu truong thi mac dinh `false`/`None`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CapInfo {
    pub remaining_seconds: Option<i64>,
    pub cap_type: Option<String>,
    pub cap_warn: bool,
    pub cap_warn5: bool,
    pub cap_reached: bool,
    pub resets_at: Option<i64>,
}

impl CapInfo {
    fn from(v: &Value) -> CapInfo {
        CapInfo {
            remaining_seconds: v.get("remaining_seconds").and_then(Value::as_i64),
            cap_type: v.get("cap_type").and_then(Value::as_str).map(str::to_string),
            cap_warn: v.get("cap_warn").and_then(Value::as_bool).unwrap_or(false),
            cap_warn5: v.get("cap_warn5").and_then(Value::as_bool).unwrap_or(false),
            cap_reached: v.get("cap_reached").and_then(Value::as_bool).unwrap_or(false),
            resets_at: v.get("resets_at").and_then(Value::as_i64),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeartbeatReply {
    pub remaining_seconds: i64,
    pub should_renew: bool,
    /// Server da dong lease (het han muc, qua dung sai): app phai dung phien.
    pub ended: bool,
    pub end_reason: Option<String>,
    pub cap: CapInfo,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndReply {
    pub charged_seconds: i64,
    pub remaining_seconds: i64,
    pub cap: CapInfo,
}

/// Loi lease. `retryable` = nen thu lai (mang, 5xx, 429, 503); ma dut khoat thi false.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaseError {
    /// 0 = khong toi duoc may chu.
    pub status: u16,
    /// Ma on dinh: `offline`, `timeout`, `reauth_required`, hoac ma cua may chu (`quota_exhausted`, `cap_day`, `blocked_v1`...).
    pub code: String,
    pub retry_after_ms: Option<u64>,
    pub resets_at: Option<i64>,
    pub cap_type: Option<String>,
}

impl LeaseError {
    pub fn is_network(&self) -> bool {
        self.status == 0
    }

    /// Ma ma ADR-26 muc 19.1 cam thu lai.
    pub fn is_final(&self) -> bool {
        matches!(
            self.code.as_str(),
            "quota_exhausted" | "cap_day" | "cap_month" | "blocked_v1" | "session_revoked" | "account_locked" | "reauth_required" | "not_signed_in"
        )
    }

    fn from_account(e: AccountError) -> LeaseError {
        let (status, code) = match &e {
            AccountError::Offline => (0, "offline".to_string()),
            AccountError::Timeout => (0, "timeout".to_string()),
            AccountError::ReauthRequired => (401, "reauth_required".to_string()),
            AccountError::NotSignedIn => (401, "not_signed_in".to_string()),
            AccountError::Locked => (403, "account_locked".to_string()),
            AccountError::Server { status, code } => (*status, code.clone()),
            other => (0, other.code()),
        };
        LeaseError { status, code, retry_after_ms: None, resets_at: None, cap_type: None }
    }

    fn from_body(status: u16, v: &Value) -> LeaseError {
        LeaseError {
            status,
            code: v.get("error").and_then(Value::as_str).unwrap_or("unknown").to_string(),
            retry_after_ms: v.get("retry_after").and_then(Value::as_u64).map(|s| s * 1000),
            resets_at: v.get("resets_at").and_then(Value::as_i64),
            cap_type: v.get("cap_type").and_then(Value::as_str).map(str::to_string),
        }
    }
}

impl std::fmt::Display for LeaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.code)
    }
}

impl std::error::Error for LeaseError {}

/// Dich vu lease. `AccountClient` la ban that; test dung ban gia.
pub trait LeaseApi: Send + Sync {
    fn start(&self, request_id: &str) -> Result<LeaseGrant, LeaseError>;
    fn heartbeat(&self, lease_id: &str, reported_seconds: u64) -> Result<HeartbeatReply, LeaseError>;
    fn renew(&self, lease_id: &str, request_id: &str, resume_of: Option<&str>) -> Result<LeaseGrant, LeaseError>;
    fn end(&self, lease_id: &str, reported_seconds: u64) -> Result<EndReply, LeaseError>;
}

fn grant_from(v: &Value) -> Result<LeaseGrant, LeaseError> {
    let bad = || LeaseError { status: 502, code: "bad_grant".into(), retry_after_ms: None, resets_at: None, cap_type: None };
    let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
    Ok(LeaseGrant {
        lease_id: s("lease_id").ok_or_else(bad)?,
        ws_url: s("ws_url").ok_or_else(bad)?,
        key: LeaseKey::new(s("auth").ok_or_else(bad)?),
        expires_in_seconds: v.get("expires_in_seconds").and_then(Value::as_u64).unwrap_or(0),
        max_session_seconds: v.get("max_session_seconds").and_then(Value::as_u64).ok_or_else(bad)?,
        limit_kind: s("limit_kind"),
        resets_at: v.get("resets_at").and_then(Value::as_i64),
        replayed: v.get("replayed").and_then(Value::as_bool).unwrap_or(false),
        cap: CapInfo::from(v),
    })
}

impl AccountClient {
    fn lease_call(&self, path: &str, body: Value) -> Result<Value, LeaseError> {
        match self.authed_full("POST", path, Some(body)) {
            Ok((200, v)) => Ok(v),
            Ok((s, v)) => Err(LeaseError::from_body(s, &v)),
            Err(e) => Err(LeaseError::from_account(e)),
        }
    }
}

impl LeaseApi for AccountClient {
    fn start(&self, request_id: &str) -> Result<LeaseGrant, LeaseError> {
        grant_from(&self.lease_call("/v1/lease", json!({"request_id": request_id}))?)
    }

    fn heartbeat(&self, lease_id: &str, reported_seconds: u64) -> Result<HeartbeatReply, LeaseError> {
        let v = self.lease_call("/v1/lease/heartbeat", json!({"lease_id": lease_id, "reported_seconds": reported_seconds}))?;
        Ok(HeartbeatReply {
            remaining_seconds: v.get("lease_remaining_seconds").and_then(Value::as_i64).unwrap_or(0),
            should_renew: v.get("should_renew").and_then(Value::as_bool).unwrap_or(false),
            ended: v.get("ended").and_then(Value::as_bool).unwrap_or(false),
            end_reason: v.get("end_reason").and_then(Value::as_str).map(str::to_string),
            cap: CapInfo::from(&v),
        })
    }

    fn renew(&self, lease_id: &str, request_id: &str, resume_of: Option<&str>) -> Result<LeaseGrant, LeaseError> {
        let mut b = json!({"lease_id": lease_id, "request_id": request_id});
        if let Some(r) = resume_of {
            b["resume_of_lease_id"] = json!(r);
        }
        grant_from(&self.lease_call("/v1/lease/renew", b)?)
    }

    fn end(&self, lease_id: &str, reported_seconds: u64) -> Result<EndReply, LeaseError> {
        let v = self.lease_call("/v1/lease/end", json!({"lease_id": lease_id, "reported_seconds": reported_seconds}))?;
        Ok(EndReply {
            charged_seconds: v.get("charged_seconds").and_then(Value::as_i64).unwrap_or(0),
            remaining_seconds: v.get("remaining_seconds").and_then(Value::as_i64).unwrap_or(0),
            cap: CapInfo::from(&v),
        })
    }
}
