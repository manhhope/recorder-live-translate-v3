//! Hoi AI qua Javis bang token chat (ADR-25). Lop DB + HTTP; phan logic thuan nam o crate `rlt-javis-ask`.
//!
//! Nguyen tac:
//! - Token chi doc tu Keychain luc gui (khong doc khi mo Cai dat), khong vao DB, log, loi hay giao dien.
//! - Moi yeu cau di qua `Endpoint` (4 ho duong), `redirect(none)`, `Authorization` danh dau nhay cam.
//! - Chi chu. Anh va session khac bi tu choi. Khong tao chu gia (mot ban `Text` khi co goi `response`).
//! - Lich su luu MOT lan o `ai_messages`; `ai_javis_turns` chi giu trang thai va so dem.

use crate::error::{AiError, Result};
use crate::history::{self, UserTurn};
use crate::provider::{CancelFlag, ChatRequest, LlmProvider, ProviderKind, Role, Usage};
use async_trait::async_trait;
use crate::sanitize::sanitize_model_output;
use crate::service::{
    build_context, AiService, AskOutcome, AskParams, Sink, StreamKind, StreamUpdate,
};
use crate::settings;
use reqwest::header::{HeaderValue, AUTHORIZATION, CONTENT_TYPE};
use rlt_javis_ask::brain::{compare_brain, normalize_brain_path, validate_brain_path, BrainCheck};
use rlt_javis_ask::endpoint::{chat_form, path_allowed, Endpoint};
use rlt_javis_ask::error::{from_http_status, scrub_server_text, AskErrorCode};
use rlt_javis_ask::hash::{consent_dest_hash, lan_confirm_hash};
use rlt_javis_ask::message::{build_message, verify_message, MessageError};
use rlt_javis_ask::session::{
    new_session_key, pair_session, parse_session_brain, parse_sessions, response_session_matches,
    wire_session, Pairing,
};
use rlt_javis_ask::sse::{Packet, SseParser};
use rlt_javis_ask::token::{scrub, tokens_equal, validate_token_format};
use rlt_javis_ask::turn::{LimitError, Limits, TurnState, DEADLINE_MS, STILL_WORKING_AFTER_MS};
use rlt_javis_ask::url_class::normalized_base;
use rlt_javis_ask::{classify_base_url, UrlClass, UrlError, UrlRules};
use rlt_secrets::{SecretKind, SecretValue};
use rlt_store::Store;
use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const NOW: &str = "strftime('%Y-%m-%dT%H:%M:%fZ','now')";
/// Phien ban noi dung dong y (ADR-25 D2). Doi so nay thi moi nguoi phai dong y lai.
pub const CONSENT_VERSION: &str = "1";
const MAX_FIELD_CHARS: usize = 200;
const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;
const CHAT_MODEL: &str = "javis";

fn jerr(c: AskErrorCode) -> AiError {
    AiError::Javis(c.as_code())
}

// ---------------------------------------------------------------------------------------------
// Thoi gian va trang thai chay (khong chua bi mat)
// ---------------------------------------------------------------------------------------------

/// Cac moc thoi gian cua mot luot. Mac dinh theo ADR; bai kiem tra co the rut ngan.
#[derive(Debug, Clone, Copy)]
pub struct Timings {
    pub still_working: Duration,
    pub deadline: Duration,
    /// Nhip kiem tra huy/han. Mac dinh 250 ms (huy trong <= 1 s).
    pub poll: Duration,
    pub get_timeout: Duration,
    pub connect_timeout: Duration,
}

impl Default for Timings {
    fn default() -> Self {
        Self {
            still_working: Duration::from_millis(STILL_WORKING_AFTER_MS),
            deadline: Duration::from_millis(DEADLINE_MS),
            poll: Duration::from_millis(250),
            get_timeout: Duration::from_secs(15),
            connect_timeout: Duration::from_secs(15),
        }
    }
}

pub struct JavisRuntime {
    limits: Mutex<Limits>,
    test_locked_until: Mutex<Option<Instant>>,
    timings: Mutex<Timings>,
    epoch: Instant,
}

impl Default for JavisRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl JavisRuntime {
    pub fn new() -> Self {
        Self {
            limits: Mutex::new(Limits::new()),
            test_locked_until: Mutex::new(None),
            timings: Mutex::new(Timings::default()),
            epoch: Instant::now(),
        }
    }

    fn now_ms(&self) -> u64 {
        self.epoch.elapsed().as_millis() as u64
    }

    fn timings(&self) -> Timings {
        *self.timings.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// Tra cho `Limits` khi luot ket thuc (ke ca khi loi hoac huy).
struct ActiveGuard<'a> {
    rt: &'a JavisRuntime,
    chat: i64,
}

impl Drop for ActiveGuard<'_> {
    fn drop(&mut self) {
        self.rt
            .limits
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .finish(self.chat);
    }
}

// ---------------------------------------------------------------------------------------------
// DTO (khong co token, khong co noi dung hoi dap)
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct BrainDto {
    pub brain_id: i64,
    pub label: String,
    pub path: String,
    pub server_path: Option<String>,
    /// `unverified` | `verified` | `mismatch` | `unconfirmed`
    pub verify_state: String,
    pub verified_at: Option<String>,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct AskSettingsDto {
    pub base_url: Option<String>,
    /// `https` | `loopback` | `lan` | `insecure` | `invalid` (None khi chua cau hinh)
    pub url_class: Option<&'static str>,
    pub lan_confirmed: bool,
    pub agent: Option<String>,
    pub project: Option<String>,
    pub default_brain_id: Option<i64>,
    pub token_saved: bool,
    pub token_saved_at: Option<String>,
    pub consent_version: Option<String>,
    /// Dong y chu con hieu luc cho (dia chi, brain mac dinh) hien tai.
    pub consent_current: bool,
    pub doc_consent_current: bool,
    pub verify_consent_version: Option<String>,
    pub image_consent_version: Option<String>,
    pub last_check_at: Option<String>,
    pub last_server_version: Option<String>,
    pub brains: Vec<BrainDto>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct AskStatusDto {
    pub ready: bool,
    /// Ly do chua san sang (ma): `javis_not_configured` | `javis_no_brain` | `no_key` | `consent_required`.
    pub reason: Option<&'static str>,
    pub token_saved: bool,
    pub consent_current: bool,
    pub doc_consent_current: bool,
    pub default_brain_id: Option<i64>,
    pub default_brain_state: Option<String>,
    /// Chi de HIEN THI trong cua so Hoi AI (chip brain, hop dong y, nhan Agent). Khong co token, dia chi hay cai dat khac (D-4).
    pub default_brain_label: Option<String>,
    pub default_brain_path: Option<String>,
    pub agent: Option<String>,
    /// Dong bo Javis dang BAT va tro cung may chu voi Hoi AI (AC-110.1): hop dong y hien canh bao co the trung noi dung.
    pub sync_overlap: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct TestConnectionDto {
    pub ok: bool,
    pub server_version: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct VerifyDto {
    /// `verified` | `mismatch` | `unconfirmed`
    pub state: String,
    pub selected: String,
    /// Duong may chu bao khi khac (de nguoi dung quyet, AC-108.x).
    pub reported: Option<String>,
}

// ---------------------------------------------------------------------------------------------
// Lop DB
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct Raw {
    base_url: Option<String>,
    lan_hash: Option<String>,
    agent: Option<String>,
    project: Option<String>,
    default_brain_id: Option<i64>,
    token_saved: bool,
    token_saved_at: Option<String>,
    consent_version: Option<String>,
    consent_dest_hash: Option<String>,
    doc_consent_version: Option<String>,
    image_consent_version: Option<String>,
    verify_consent_version: Option<String>,
    last_check_at: Option<String>,
    last_server_version: Option<String>,
}

#[derive(Debug, Clone)]
struct Brain {
    brain_id: i64,
    label: String,
    path: String,
    path_norm: String,
    server_path: Option<String>,
    verify_state: String,
    verified_at: Option<String>,
}

fn load_raw(st: &Store) -> Result<Raw> {
    Ok(st.conn().query_row(
        "SELECT base_url, lan_confirmed_url_hash, agent, project, default_brain_id, token_saved, token_saved_at, \
         consent_version, consent_dest_hash, doc_consent_version, image_consent_version, verify_consent_version, \
         last_check_at, last_server_version FROM javis_ask_settings WHERE id = 1",
        [],
        |r| {
            Ok(Raw {
                base_url: r.get(0)?,
                lan_hash: r.get(1)?,
                agent: r.get(2)?,
                project: r.get(3)?,
                default_brain_id: r.get(4)?,
                token_saved: r.get::<_, i64>(5)? == 1,
                token_saved_at: r.get(6)?,
                consent_version: r.get(7)?,
                consent_dest_hash: r.get(8)?,
                doc_consent_version: r.get(9)?,
                image_consent_version: r.get(10)?,
                verify_consent_version: r.get(11)?,
                last_check_at: r.get(12)?,
                last_server_version: r.get(13)?,
            })
        },
    )?)
}

fn brain_from(r: &rusqlite::Row) -> rusqlite::Result<Brain> {
    Ok(Brain {
        brain_id: r.get(0)?,
        label: r.get(1)?,
        path: r.get(2)?,
        path_norm: r.get(3)?,
        server_path: r.get(4)?,
        verify_state: r.get(5)?,
        verified_at: r.get(6)?,
    })
}

const BRAIN_COLS: &str = "brain_id, label, path, path_norm, server_path, verify_state, verified_at";

fn load_brains(st: &Store) -> Result<Vec<Brain>> {
    let c = st.conn();
    let mut q = c.prepare(&format!(
        "SELECT {BRAIN_COLS} FROM javis_ask_brains ORDER BY brain_id"
    ))?;
    let rows = q
        .query_map([], brain_from)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

fn load_brain(st: &Store, id: i64) -> Result<Option<Brain>> {
    Ok(st
        .conn()
        .query_row(
            &format!("SELECT {BRAIN_COLS} FROM javis_ask_brains WHERE brain_id = ?1"),
            [id],
            brain_from,
        )
        .optional()?)
}

#[derive(Debug, Clone)]
struct ChatRow {
    session_key: String,
    session_id_hex: Option<String>,
    brain_id: Option<i64>,
    brain_path: String,
    agent: Option<String>,
    project: Option<String>,
}

fn load_chat(st: &Store, conv: i64) -> Result<Option<ChatRow>> {
    Ok(st
        .conn()
        .query_row(
            "SELECT session_key, session_id_hex, brain_id, brain_path_snapshot, agent_snapshot, project_snapshot \
             FROM ai_javis_chats WHERE ai_conversation_id = ?1",
            [conv],
            |r| {
                Ok(ChatRow {
                    session_key: r.get(0)?,
                    session_id_hex: r.get(1)?,
                    brain_id: r.get(2)?,
                    brain_path: r.get(3)?,
                    agent: r.get(4)?,
                    project: r.get(5)?,
                })
            },
        )
        .optional()?)
}

/// Cuoc chat nay di bang token chat Javis (co dong bam)?
pub(crate) fn is_javis_chat(st: &Store, conv: i64) -> bool {
    load_chat(st, conv).ok().flatten().is_some()
}

fn count_user_turns(st: &Store, conv: i64) -> Result<u32> {
    let n: i64 = st.conn().query_row(
        "SELECT count(*) FROM ai_messages WHERE ai_conversation_id = ?1 AND role = 'user'",
        [conv],
        |r| r.get(0),
    )?;
    Ok(n.max(0) as u32)
}

/// (turn_state, server_brain_seen) cua luot gan nhat.
fn last_turn(st: &Store, conv: i64) -> Result<Option<(String, Option<String>)>> {
    Ok(st
        .conn()
        .query_row(
            "SELECT t.turn_state, t.server_brain_seen FROM ai_javis_turns t \
             JOIN ai_messages m ON m.ai_message_id = t.ai_message_id \
             WHERE m.ai_conversation_id = ?1 ORDER BY m.ai_message_id DESC LIMIT 1",
            [conv],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?)
}

fn upsert_turn(
    st: &Store,
    msg: i64,
    state: TurnState,
    check: &str,
    seen: Option<&str>,
    elapsed_ms: Option<u64>,
    chars: usize,
) -> Result<()> {
    let seen: Option<String> = seen
        .map(|s| s.chars().take(500).collect::<String>())
        .filter(|s| !s.is_empty());
    st.conn().execute(
        "INSERT INTO ai_javis_turns (ai_message_id, turn_state, brain_check, server_brain_seen, elapsed_ms, chars_sent, is_verify) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0) \
         ON CONFLICT(ai_message_id) DO UPDATE SET turn_state = ?2, brain_check = ?3, \
         server_brain_seen = ?4, elapsed_ms = ?5, chars_sent = ?6",
        params![msg, state.as_db(), check, seen, elapsed_ms.map(|v| v as i64), chars as i64],
    )?;
    Ok(())
}

fn set_state_only(st: &Store, msg: i64, state: TurnState) -> Result<()> {
    st.conn().execute(
        "UPDATE ai_javis_turns SET turn_state = ?2 WHERE ai_message_id = ?1",
        params![msg, state.as_db()],
    )?;
    Ok(())
}

fn map_store_err(e: AiError) -> AiError {
    match &e {
        AiError::Store(m) | AiError::InvalidInput(m) if m.contains("javis_brain_limit_reached") => {
            AiError::Javis("javis_brain_limit_reached")
        }
        AiError::Store(m) if m.contains("UNIQUE") && m.contains("path_norm") => {
            AiError::Javis("javis_brain_duplicate")
        }
        _ => e,
    }
}

fn trim_opt(v: Option<&str>) -> Result<Option<String>> {
    let t = v.map(str::trim).filter(|s| !s.is_empty());
    match t {
        Some(s) if s.chars().count() > MAX_FIELD_CHARS => {
            Err(AiError::InvalidInput("javis_field_too_long".into()))
        }
        Some(s) => Ok(Some(s.to_string())),
        None => Ok(None),
    }
}

fn url_class_str(base: &str) -> &'static str {
    match classify_base_url(base, &UrlRules::ASK) {
        Ok(UrlClass::Https) => "https",
        Ok(UrlClass::Loopback) => "loopback",
        Ok(UrlClass::LanNeedsConfirm) => "lan",
        Err(UrlError::Insecure) => "insecure",
        Err(UrlError::Invalid) => "invalid",
    }
}

fn brain_norm_of(st: &Store, raw: &Raw) -> Result<Option<String>> {
    Ok(match raw.default_brain_id {
        Some(id) => load_brain(st, id)?.map(|b| b.path_norm),
        None => None,
    })
}

/// Dong y chu con hieu luc cho (dia chi, duong brain)? (AC-108.3)
fn consent_current(raw: &Raw, brain_norm: Option<&str>) -> bool {
    let (Some(base), Some(norm)) = (raw.base_url.as_deref(), brain_norm) else {
        return false;
    };
    raw.consent_version.as_deref() == Some(CONSENT_VERSION)
        && raw.consent_dest_hash.as_deref() == Some(consent_dest_hash(base, norm).as_str())
}

/// Dong bo Javis (ADR-23) dang bat va cung dia chi may chu voi Hoi AI? Chi doc cot `javis_*` cua `settings`; khong cham token.
fn sync_overlaps(st: &Store, ask_base: Option<&str>) -> bool {
    let Some(ask) = ask_base.and_then(|b| normalized_base(b).ok()) else {
        return false;
    };
    let row = st.conn().query_row(
        "SELECT javis_enabled, javis_base_url FROM settings WHERE settings_id = 1",
        [],
        |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Option<String>>(1)?)),
    );
    match row {
        Ok((1, Some(sync))) => normalized_base(&sync).is_ok_and(|s| s.eq_ignore_ascii_case(&ask)),
        _ => false,
    }
}

fn dto_of(st: &Store) -> Result<AskSettingsDto> {
    let raw = load_raw(st)?;
    let brains = load_brains(st)?;
    let norm = raw
        .default_brain_id
        .and_then(|id| brains.iter().find(|b| b.brain_id == id))
        .map(|b| b.path_norm.clone());
    let cc = consent_current(&raw, norm.as_deref());
    Ok(AskSettingsDto {
        url_class: raw.base_url.as_deref().map(url_class_str),
        lan_confirmed: match (&raw.base_url, &raw.lan_hash) {
            (Some(b), Some(h)) => &lan_confirm_hash(b) == h,
            _ => false,
        },
        agent: raw.agent.clone(),
        project: raw.project.clone(),
        default_brain_id: raw.default_brain_id,
        token_saved: raw.token_saved,
        token_saved_at: raw.token_saved_at.clone(),
        consent_version: raw.consent_version.clone(),
        consent_current: cc,
        doc_consent_current: cc && raw.doc_consent_version.as_deref() == Some(CONSENT_VERSION),
        verify_consent_version: raw.verify_consent_version.clone(),
        image_consent_version: raw.image_consent_version.clone(),
        last_check_at: raw.last_check_at.clone(),
        last_server_version: raw.last_server_version.clone(),
        brains: brains
            .into_iter()
            .map(|b| BrainDto {
                is_default: raw.default_brain_id == Some(b.brain_id),
                brain_id: b.brain_id,
                label: b.label,
                path: b.path,
                server_path: b.server_path,
                verify_state: b.verify_state,
                verified_at: b.verified_at,
            })
            .collect(),
        base_url: raw.base_url,
    })
}

/// Dong y gui tai lieu dang van ban (dung trong `prepare_docs` khi nha cung cap la Javis).
pub(crate) fn require_doc_consent(st: &Store) -> Result<()> {
    let raw = load_raw(st)?;
    let norm = brain_norm_of(st, &raw)?;
    if consent_current(&raw, norm.as_deref())
        && raw.doc_consent_version.as_deref() == Some(CONSENT_VERSION)
    {
        Ok(())
    } else {
        Err(AiError::Doc("doc_consent_required"))
    }
}

// ---------------------------------------------------------------------------------------------
// Dich vu: cau hinh, token, brain, dong y
// ---------------------------------------------------------------------------------------------

impl AiService {
    pub fn set_javis_timings(&self, t: Timings) {
        *self.javis.timings.lock().unwrap_or_else(|e| e.into_inner()) = t;
    }

    /// Doc cau hinh. KHONG cham Keychain (mo Cai dat = 0 lan `get`).
    pub fn javis_get_config(&self) -> Result<AskSettingsDto> {
        dto_of(&self.db())
    }

    pub fn javis_status(&self) -> Result<AskStatusDto> {
        let st = self.db();
        let raw = load_raw(&st)?;
        let brain = match raw.default_brain_id {
            Some(id) => load_brain(&st, id)?,
            None => None,
        };
        let cc = consent_current(&raw, brain.as_ref().map(|b| b.path_norm.as_str()));
        let reason = if raw.base_url.is_none() {
            Some("javis_not_configured")
        } else if brain.is_none() {
            Some("javis_no_brain")
        } else if !raw.token_saved {
            Some("no_key")
        } else if !cc {
            Some("consent_required")
        } else {
            None
        };
        Ok(AskStatusDto {
            ready: reason.is_none(),
            reason,
            token_saved: raw.token_saved,
            consent_current: cc,
            doc_consent_current: cc && raw.doc_consent_version.as_deref() == Some(CONSENT_VERSION),
            default_brain_id: raw.default_brain_id,
            default_brain_label: brain.as_ref().map(|b| b.label.clone()),
            default_brain_path: brain.as_ref().map(|b| b.path.clone()),
            default_brain_state: brain.map(|b| b.verify_state),
            agent: raw.agent.clone(),
            sync_overlap: sync_overlaps(&st, raw.base_url.as_deref()),
        })
    }

    pub fn javis_save_config(
        &self,
        base_url: &str,
        agent: Option<&str>,
        project: Option<&str>,
        default_brain_id: Option<i64>,
        lan_ack: bool,
    ) -> Result<()> {
        let trimmed = base_url.trim();
        // Khong cho thong tin dang nhap trong dia chi (D10).
        let authority = trimmed
            .split("://")
            .nth(1)
            .unwrap_or("")
            .split('/')
            .next()
            .unwrap_or("");
        if authority.contains('@') || trimmed.chars().count() > 500 {
            return Err(AiError::Javis("javis_url_invalid"));
        }
        let class = classify_base_url(trimmed, &UrlRules::ASK).map_err(|e| match e {
            UrlError::Insecure => AiError::Javis("javis_url_insecure"),
            UrlError::Invalid => AiError::Javis("javis_url_invalid"),
        })?;
        let base = normalized_base(trimmed).map_err(|_| AiError::Javis("javis_url_invalid"))?;
        let lan_hash: Option<String> = match class {
            UrlClass::LanNeedsConfirm => {
                if !lan_ack {
                    return Err(AiError::Javis("javis_lan_confirm_required"));
                }
                Some(lan_confirm_hash(&base))
            }
            _ => None,
        };
        let agent = trim_opt(agent)?;
        let project = trim_opt(project)?;
        let st = self.db();
        if let Some(id) = default_brain_id {
            if load_brain(&st, id)?.is_none() {
                return Err(AiError::InvalidInput("javis_brain_not_found".into()));
            }
        }
        st.conn().execute(
            &format!(
                "UPDATE javis_ask_settings SET base_url = ?1, lan_confirmed_url_hash = ?2, agent = ?3, project = ?4, \
                 default_brain_id = ?5, updated_at = {NOW} WHERE id = 1"
            ),
            params![base, lan_hash, agent, project, default_brain_id],
        )?;
        Ok(())
    }

    /// Luu token chat: Keychain truoc, co trong DB sau. Khong bao gio ghi token ra noi khac.
    pub fn javis_set_token(&self, token: &str, acknowledged_all_brains: bool) -> Result<()> {
        if !acknowledged_all_brains {
            return Err(AiError::Javis("javis_ack_required"));
        }
        let clean =
            validate_token_format(token).map_err(|_| AiError::Javis("javis_token_format"))?;
        if let Ok(Some(sync)) = self.secrets.get(SecretKind::JavisToken) {
            if tokens_equal(sync.expose(), &clean) {
                return Err(AiError::Javis("javis_token_same_as_sync"));
            }
        }
        self.secrets
            .set(SecretKind::JavisAskToken, &SecretValue::new(clean))
            .map_err(|_| AiError::Store("secret_store_failed".into()))?;
        let r = self.db().conn().execute(
            &format!(
                "UPDATE javis_ask_settings SET token_saved = 1, token_saved_at = {NOW}, updated_at = {NOW} WHERE id = 1"
            ),
            [],
        );
        if let Err(e) = r {
            let _ = self.secrets.delete(SecretKind::JavisAskToken);
            return Err(e.into());
        }
        Ok(())
    }

    /// Xoa Keychain truoc, roi ha co trong DB (neu Keychain loi thi giu co de nguoi dung thu lai).
    pub fn javis_clear_token(&self) -> Result<()> {
        self.secrets
            .delete(SecretKind::JavisAskToken)
            .map_err(|_| AiError::Store("secret_store_failed".into()))?;
        self.db().conn().execute(
            &format!(
                "UPDATE javis_ask_settings SET token_saved = 0, token_saved_at = NULL, updated_at = {NOW} WHERE id = 1"
            ),
            [],
        )?;
        Ok(())
    }

    pub fn javis_brain_save(&self, brain_id: Option<i64>, label: &str, path: &str) -> Result<i64> {
        let label = label.trim();
        if label.is_empty() || label.chars().count() > 80 {
            return Err(AiError::InvalidInput("javis_brain_label".into()));
        }
        validate_brain_path(path).map_err(|_| AiError::Javis("javis_brain_path_invalid"))?;
        let norm = normalize_brain_path(path);
        let st = self.db();
        let r = match brain_id {
            Some(id) => {
                if load_brain(&st, id)?.is_none() {
                    return Err(AiError::InvalidInput("javis_brain_not_found".into()));
                }
                st.conn()
                    .execute(
                        "UPDATE javis_ask_brains SET label = ?2, path = ?3, path_norm = ?4 WHERE brain_id = ?1",
                        params![id, label, path, norm],
                    )
                    .map(|_| id)
            }
            None => st
                .conn()
                .execute(
                    &format!(
                        "INSERT INTO javis_ask_brains (label, path, path_norm, created_at) VALUES (?1, ?2, ?3, {NOW})"
                    ),
                    params![label, path, norm],
                )
                .map(|_| st.conn().last_insert_rowid()),
        };
        r.map_err(|e| map_store_err(e.into()))
    }

    pub fn javis_brain_remove(&self, brain_id: i64) -> Result<()> {
        self.db().conn().execute(
            "DELETE FROM javis_ask_brains WHERE brain_id = ?1",
            [brain_id],
        )?;
        Ok(())
    }

    pub fn javis_brain_set_default(&self, brain_id: i64) -> Result<()> {
        let st = self.db();
        if load_brain(&st, brain_id)?.is_none() {
            return Err(AiError::InvalidInput("javis_brain_not_found".into()));
        }
        st.conn().execute(
            &format!("UPDATE javis_ask_settings SET default_brain_id = ?1, updated_at = {NOW} WHERE id = 1"),
            [brain_id],
        )?;
        Ok(())
    }

    /// `kind`: `text` | `docs`. Chi chap nhan dung phien ban hien hanh.
    pub fn javis_accept_consent(&self, kind: &str, version: &str) -> Result<()> {
        if version != CONSENT_VERSION {
            return Err(AiError::InvalidInput("javis_consent_version".into()));
        }
        let st = self.db();
        let raw = load_raw(&st)?;
        let base = raw
            .base_url
            .clone()
            .ok_or(AiError::Javis("javis_not_configured"))?;
        let norm = brain_norm_of(&st, &raw)?.ok_or(AiError::Javis("javis_no_brain"))?;
        match kind {
            "text" => {
                st.conn().execute(
                    &format!(
                        "UPDATE javis_ask_settings SET consent_version = ?1, consent_at = {NOW}, consent_dest_hash = ?2, \
                         updated_at = {NOW} WHERE id = 1"
                    ),
                    params![CONSENT_VERSION, consent_dest_hash(&base, &norm)],
                )?;
            }
            "docs" => {
                if !consent_current(&raw, Some(&norm)) {
                    return Err(AiError::ConsentRequired);
                }
                st.conn().execute(
                    &format!(
                        "UPDATE javis_ask_settings SET doc_consent_version = ?1, doc_consent_at = {NOW}, updated_at = {NOW} WHERE id = 1"
                    ),
                    params![CONSENT_VERSION],
                )?;
            }
            _ => return Err(AiError::InvalidInput("javis_consent_kind".into())),
        }
        Ok(())
    }

    /// Thu hoi `text` cung thu hoi `docs` (docs dua tren dong y chu).
    pub fn javis_revoke_consent(&self, kind: &str) -> Result<()> {
        let sql = match kind {
            "text" => format!(
                "UPDATE javis_ask_settings SET consent_version = NULL, consent_at = NULL, consent_dest_hash = NULL, \
                 doc_consent_version = NULL, doc_consent_at = NULL, updated_at = {NOW} WHERE id = 1"
            ),
            "docs" => format!(
                "UPDATE javis_ask_settings SET doc_consent_version = NULL, doc_consent_at = NULL, updated_at = {NOW} WHERE id = 1"
            ),
            _ => return Err(AiError::InvalidInput("javis_consent_kind".into())),
        };
        self.db().conn().execute(&sql, [])?;
        Ok(())
    }

    /// Dung brain du may chu bao khac (nguoi dung da xem ca hai duong). Khong gui gi di.
    pub fn javis_use_brain_anyway(&self, brain_id: i64, server_path: &str) -> Result<()> {
        let sp = server_path.trim();
        if sp.is_empty() || sp.chars().count() > 500 {
            return Err(AiError::Javis("javis_brain_path_invalid"));
        }
        let st = self.db();
        if load_brain(&st, brain_id)?.is_none() {
            return Err(AiError::InvalidInput("javis_brain_not_found".into()));
        }
        st.conn().execute(
            &format!(
                "UPDATE javis_ask_brains SET server_path = ?2, verify_state = 'verified', verified_at = {NOW} WHERE brain_id = ?1"
            ),
            params![brain_id, sp],
        )?;
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------
// HTTP
// ---------------------------------------------------------------------------------------------

struct Conn {
    base: String,
    token: SecretValue,
}

#[derive(Debug)]
enum Ev {
    Connected,
    Status(String),
    StillWorking,
}

#[derive(Debug)]
enum StreamEnd {
    Response(String),
    /// Goi `response` bao `ok: false` hoac goi `error`.
    FailedServer,
    /// Khong doc duoc luong (khoi qua lon, goi hong lien tiep).
    BadStream,
    Http(AskErrorCode),
    Cancelled,
    TimedOut,
    Lost,
}

fn now_unix_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn make_client(t: &Timings) -> std::result::Result<reqwest::Client, AskErrorCode> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(t.connect_timeout)
        .build()
        .map_err(|_| AskErrorCode::Unreachable)
}

fn url_for(
    base: &str,
    ep: &Endpoint,
    query: Option<&str>,
) -> std::result::Result<String, AskErrorCode> {
    let path = ep.path().ok_or(AskErrorCode::BadResponse)?;
    if !path_allowed(&path) {
        return Err(AskErrorCode::BadResponse);
    }
    Ok(format!("{base}{path}{}", query.unwrap_or("")))
}

fn auth_value(token: &SecretValue) -> std::result::Result<HeaderValue, AskErrorCode> {
    let mut v = HeaderValue::from_str(&format!("Bearer {}", token.expose()))
        .map_err(|_| AskErrorCode::NotConfigured)?;
    v.set_sensitive(true);
    Ok(v)
}

async fn read_body(mut resp: reqwest::Response) -> Option<String> {
    let mut buf: Vec<u8> = Vec::new();
    while let Ok(Some(c)) = resp.chunk().await {
        if buf.len() + c.len() > MAX_BODY_BYTES {
            return None;
        }
        buf.extend_from_slice(&c);
    }
    Some(String::from_utf8_lossy(&buf).into_owned())
}

impl AiService {
    /// Doc dia chi + token luc gui. Phan loai lai dia chi o MOI yeu cau (AC-113.x): LAN can dau xac nhan khop.
    fn javis_conn(&self, with_token: bool) -> Result<Conn> {
        let raw = load_raw(&self.db())?;
        let base_in = raw.base_url.ok_or(AiError::Javis("javis_not_configured"))?;
        match classify_base_url(&base_in, &UrlRules::ASK) {
            Ok(UrlClass::Https) | Ok(UrlClass::Loopback) => {}
            Ok(UrlClass::LanNeedsConfirm) => {
                if raw.lan_hash.as_deref() != Some(lan_confirm_hash(&base_in).as_str()) {
                    return Err(AiError::Javis("javis_lan_confirm_required"));
                }
            }
            Err(UrlError::Insecure) => return Err(AiError::Javis("javis_url_insecure")),
            Err(UrlError::Invalid) => return Err(AiError::Javis("javis_url_invalid")),
        }
        let base = normalized_base(&base_in).map_err(|_| AiError::Javis("javis_url_invalid"))?;
        let token = if with_token {
            if !raw.token_saved {
                return Err(AiError::NoKey);
            }
            self.secrets
                .get(SecretKind::JavisAskToken)
                .ok()
                .flatten()
                .filter(|v| !v.is_empty())
                .ok_or(AiError::NoKey)?
        } else {
            SecretValue::new("")
        };
        Ok(Conn { base, token })
    }

    /// GET qua danh sach duong cho phep; chi tra than khi 2xx.
    async fn javis_get(
        &self,
        c: &Conn,
        ep: &Endpoint,
        query: Option<&str>,
    ) -> std::result::Result<String, AskErrorCode> {
        let t = self.javis.timings();
        let client = make_client(&t)?;
        let url = url_for(&c.base, ep, query)?;
        let mut req = client.get(url).timeout(t.get_timeout);
        if !c.token.is_empty() {
            req = req.header(AUTHORIZATION, auth_value(&c.token)?);
        }
        let resp = req.send().await.map_err(|_| AskErrorCode::Unreachable)?;
        let status = resp.status();
        if !status.is_success() {
            return Err(from_http_status(status.as_u16()));
        }
        read_body(resp).await.ok_or(AskErrorCode::BadResponse)
    }

    /// POST `/chat/stream` va doc luong cho den khi co goi `response` (roi tu dong dong ket noi).
    async fn javis_stream(
        &self,
        c: &Conn,
        form: String,
        key: &str,
        cancel: &CancelFlag,
        started: Instant,
        on_ev: &mut (dyn FnMut(Ev) + Send),
    ) -> StreamEnd {
        let t = self.javis.timings();
        let client = match make_client(&t) {
            Ok(c) => c,
            Err(e) => return StreamEnd::Http(e),
        };
        let url = match url_for(&c.base, &Endpoint::ChatStream, None) {
            Ok(u) => u,
            Err(e) => return StreamEnd::Http(e),
        };
        let auth = match auth_value(&c.token) {
            Ok(a) => a,
            Err(e) => return StreamEnd::Http(e),
        };
        let send = client
            .post(url)
            .header(AUTHORIZATION, auth)
            .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
            .header("Accept", "text/event-stream")
            .body(form)
            .send();
        tokio::pin!(send);
        let mut resp = loop {
            if cancel.is_cancelled() {
                return StreamEnd::Cancelled;
            }
            if started.elapsed() >= t.deadline {
                return StreamEnd::TimedOut;
            }
            match tokio::time::timeout(t.poll, send.as_mut()).await {
                Ok(Ok(r)) => break r,
                Ok(Err(_)) => return StreamEnd::Http(AskErrorCode::Unreachable),
                Err(_) => continue,
            }
        };
        let status = resp.status();
        if !status.is_success() {
            return StreamEnd::Http(from_http_status(status.as_u16()));
        }
        on_ev(Ev::Connected);
        let mut parser = SseParser::new();
        let mut still_sent = false;
        loop {
            if cancel.is_cancelled() {
                return StreamEnd::Cancelled;
            }
            let el = started.elapsed();
            if el >= t.deadline {
                return StreamEnd::TimedOut;
            }
            if !still_sent && el >= t.still_working {
                still_sent = true;
                on_ev(Ev::StillWorking);
            }
            let packets = match tokio::time::timeout(t.poll, resp.chunk()).await {
                Err(_) => continue,
                Ok(Err(_)) => return StreamEnd::Lost,
                Ok(Ok(Some(bytes))) => match parser.feed(&bytes) {
                    Ok(p) => p,
                    Err(_) => return StreamEnd::BadStream,
                },
                Ok(Ok(None)) => match parser.finish() {
                    Ok(p) if p.is_empty() => return StreamEnd::Lost,
                    Ok(p) => p,
                    Err(_) => return StreamEnd::BadStream,
                },
            };
            for p in packets {
                match p {
                    Packet::Status { content } => on_ev(Ev::Status(scrub_server_text(
                        &content,
                        Some(c.token.expose()),
                    ))),
                    Packet::Error { .. } => return StreamEnd::FailedServer,
                    Packet::Response {
                        ok, text, session, ..
                    } => {
                        // Goi cua phien khac bi bo qua (loc theo khoa, D5 diem 5).
                        if !response_session_matches(session.as_deref(), key) {
                            continue;
                        }
                        return if ok {
                            StreamEnd::Response(text)
                        } else {
                            StreamEnd::FailedServer
                        };
                    }
                }
            }
        }
    }

    /// Ghep phien (neu chua) roi doc brain may chu bao. Loi mang -> chua xac nhan.
    #[allow(clippy::too_many_arguments)]
    async fn javis_brain_check(
        &self,
        c: &Conn,
        key: &str,
        known_hex: Option<&str>,
        agent: Option<&str>,
        sent_at_ms: i64,
        selected: &str,
        server_path: Option<&str>,
    ) -> (Option<String>, BrainOutcome) {
        let hex = match known_hex {
            Some(h) => Some(h.to_string()),
            None => {
                self.javis_pair(c, key, agent.unwrap_or(""), sent_at_ms)
                    .await
            }
        };
        let Some(hex) = hex else {
            return (None, BrainOutcome::Unconfirmed);
        };
        let body = match self
            .javis_get(c, &Endpoint::Session(hex.clone()), None)
            .await
        {
            Ok(b) => b,
            Err(_) => return (Some(hex), BrainOutcome::Unconfirmed),
        };
        let seen = parse_session_brain(&body);
        let outcome = match seen.brain {
            None => BrainOutcome::Unconfirmed,
            Some(reported) => match compare_brain(selected, server_path, &reported) {
                BrainCheck::Match => BrainOutcome::Match(reported),
                BrainCheck::MatchServerPath => BrainOutcome::MatchServerPath,
                BrainCheck::Mismatch { reported, .. } => BrainOutcome::Wrong(reported),
            },
        };
        (Some(hex), outcome)
    }

    async fn javis_pair(
        &self,
        c: &Conn,
        key: &str,
        agent: &str,
        sent_at_ms: i64,
    ) -> Option<String> {
        if let Ok(body) = self.javis_get(c, &Endpoint::Sessions, None).await {
            match pair_session(&parse_sessions(&body), key, agent, sent_at_ms) {
                Pairing::Paired(id) => return Some(id),
                Pairing::Ambiguous => return None,
                Pairing::NotFound => {}
            }
        }
        let q = format!("?q=%5Brlt-{key}%5D");
        if let Ok(body) = self.javis_get(c, &Endpoint::SessionsSearch, Some(&q)).await {
            if let Pairing::Paired(id) =
                pair_session(&parse_sessions(&body), key, agent, sent_at_ms)
            {
                return Some(id);
            }
        }
        None
    }

    /// Kiem tra ket noi: GET /health va /version. Khoa 60 s sau mot lan 429.
    pub async fn javis_test_connection(&self) -> Result<TestConnectionDto> {
        {
            let mut g = self
                .javis
                .test_locked_until
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            if let Some(until) = *g {
                if Instant::now() < until {
                    return Err(AiError::RateLimited);
                }
                *g = None;
            }
        }
        let c = {
            // Token chi dinh kem khi da luu; kiem tra ket noi khong bat buoc token.
            let saved = load_raw(&self.db())?.token_saved;
            self.javis_conn(saved)?
        };
        let fail = |code: AskErrorCode| {
            if code == AskErrorCode::RateLimited {
                *self
                    .javis
                    .test_locked_until
                    .lock()
                    .unwrap_or_else(|e| e.into_inner()) =
                    Some(Instant::now() + Duration::from_secs(60));
            }
            jerr(code)
        };
        self.javis_get(&c, &Endpoint::Health, None)
            .await
            .map_err(fail)?;
        let body = self
            .javis_get(&c, &Endpoint::Version, None)
            .await
            .map_err(fail)?;
        let version = serde_json::from_str::<serde_json::Value>(&body)
            .ok()
            .and_then(|v| {
                v.get("version")
                    .and_then(|s| s.as_str())
                    .map(str::to_string)
            })
            .unwrap_or_else(|| body.trim().to_string());
        let version: String = scrub_server_text(&version, Some(c.token.expose()))
            .chars()
            .take(100)
            .collect();
        let version = if version.is_empty() {
            None
        } else {
            Some(version)
        };
        self.db().conn().execute(
            &format!(
                "UPDATE javis_ask_settings SET last_check_at = {NOW}, last_server_version = ?1, updated_at = {NOW} WHERE id = 1"
            ),
            params![version],
        )?;
        Ok(TestConnectionDto {
            ok: true,
            server_version: version,
        })
    }

    /// Xac minh brain: gui MOT tin co dinh (khong chua du lieu cuoc hop), doc brain may chu bao.
    pub async fn javis_verify_brain(
        &self,
        brain_id: i64,
        verify_consent_ack: bool,
    ) -> Result<VerifyDto> {
        let (brain, agent, project) = {
            let st = self.db();
            let raw = load_raw(&st)?;
            if raw.verify_consent_version.as_deref() != Some(CONSENT_VERSION) {
                if !verify_consent_ack {
                    return Err(AiError::ConsentRequired);
                }
                st.conn().execute(
                    &format!(
                        "UPDATE javis_ask_settings SET verify_consent_version = ?1, verify_consent_at = {NOW}, updated_at = {NOW} WHERE id = 1"
                    ),
                    params![CONSENT_VERSION],
                )?;
            }
            let b = load_brain(&st, brain_id)?
                .ok_or_else(|| AiError::InvalidInput("javis_brain_not_found".into()))?;
            (b, raw.agent, raw.project)
        };
        let c = self.javis_conn(true)?;
        let key = new_session_key();
        let pseudo_chat = -brain_id.max(1);
        self.javis_start(pseudo_chat, 0)?;
        let _guard = ActiveGuard {
            rt: &self.javis,
            chat: pseudo_chat,
        };
        let form = chat_form(
            &verify_message(&key),
            &brain.path,
            &wire_session(&key),
            agent.as_deref(),
            project.as_deref(),
        );
        let sent = now_unix_ms();
        let cancel = CancelFlag::new();
        let end = self
            .javis_stream(&c, form, &key, &cancel, Instant::now(), &mut |_| {})
            .await;
        match end {
            StreamEnd::Response(_) => {}
            StreamEnd::Http(code) => return Err(jerr(code)),
            StreamEnd::TimedOut => return Err(jerr(AskErrorCode::Timeout)),
            StreamEnd::Cancelled => return Err(jerr(AskErrorCode::Cancelled)),
            StreamEnd::Lost => return Err(jerr(AskErrorCode::ConnectionLost)),
            StreamEnd::FailedServer | StreamEnd::BadStream => {
                return Err(jerr(AskErrorCode::ServerError))
            }
        }
        let (_, outcome) = self
            .javis_brain_check(
                &c,
                &key,
                None,
                agent.as_deref(),
                sent,
                &brain.path,
                brain.server_path.as_deref(),
            )
            .await;
        let (state, reported) = match &outcome {
            BrainOutcome::Match(r) => ("verified", Some(r.clone())),
            BrainOutcome::MatchServerPath => ("verified", None),
            BrainOutcome::Wrong(r) => ("mismatch", Some(r.clone())),
            BrainOutcome::Unconfirmed => ("unconfirmed", None),
        };
        {
            let st = self.db();
            // Chi luu duong may chu khi KHOP; khi khac de nguoi dung quyet (use_brain_anyway).
            let sp = match &outcome {
                BrainOutcome::Match(r) => Some(r.clone()),
                _ => None,
            };
            st.conn().execute(
                &format!(
                    "UPDATE javis_ask_brains SET verify_state = ?2, verified_at = {NOW}, \
                     server_path = COALESCE(?3, server_path) WHERE brain_id = ?1"
                ),
                params![brain.brain_id, state, sp],
            )?;
        }
        Ok(VerifyDto {
            state: state.to_string(),
            selected: brain.path,
            reported,
        })
    }

    fn javis_start(&self, chat: i64, turns_so_far: u32) -> Result<()> {
        let now = self.javis.now_ms();
        self.javis
            .limits
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .try_start(chat, turns_so_far, now)
            .map_err(|e| match e {
                LimitError::Busy => jerr(AskErrorCode::Busy),
                LimitError::RateLimited { .. } => AiError::RateLimited,
                LimitError::ChatFull => jerr(AskErrorCode::TurnLimit),
            })
    }
}

#[derive(Debug, Clone)]
enum BrainOutcome {
    /// May chu bao dung duong da chon (kem duong bao).
    Match(String),
    MatchServerPath,
    Wrong(String),
    Unconfirmed,
}

// ---------------------------------------------------------------------------------------------
// Mot luot hoi
// ---------------------------------------------------------------------------------------------

struct TurnInput {
    conv: i64,
    user_id: i64,
    assistant_id: i64,
    chat: ChatRow,
    question: String,
    data: Option<String>,
    doc_truncated: Option<bool>,
}

fn block_if_wrong_brain(st: &Store, conv: i64, chat: &ChatRow) -> Result<()> {
    let Some((state, seen)) = last_turn(st, conv)? else {
        return Ok(());
    };
    if state != "brain_wrong" {
        return Ok(());
    }
    // Da duoc nguoi dung chap nhan sau do (use_brain_anyway) thi duong may chu da luu khop.
    let accepted = match (chat.brain_id, seen.as_deref()) {
        (Some(id), Some(reported)) => load_brain(st, id)?
            .map(|b| {
                !matches!(
                    compare_brain(&chat.brain_path, b.server_path.as_deref(), reported),
                    BrainCheck::Mismatch { .. }
                )
            })
            .unwrap_or(false),
        _ => false,
    };
    if accepted {
        Ok(())
    } else {
        Err(jerr(AskErrorCode::WrongBrain))
    }
}

impl AiService {
    /// Mot luot hoi qua Javis. Loi truoc khi gui tra `Err` va KHONG ghi gi (tru cuoc chat moi vua tao thi xoa).
    pub(crate) async fn ask_javis(
        &self,
        p: AskParams,
        cancel: &CancelFlag,
        sink: Sink<'_>,
    ) -> Result<AskOutcome> {
        if !p.attach_image_ids.is_empty() {
            return Err(AiError::Javis("javis_no_images"));
        }
        if !p.attach_session_ids.is_empty() {
            return Err(AiError::Javis("javis_no_other_sessions"));
        }
        let lang = p.ui_lang.as_deref().unwrap_or("en");
        let (conv, created, user_id, assistant_id, chat, question, data, dc, _guard) = {
            let st = self.db();
            if st.get_session(&p.session_id)?.is_none() {
                return Err(AiError::InvalidInput("session_not_found".into()));
            }
            let cfg = settings::load(&st, |_| true)?;
            let chip = match p.chip_id {
                Some(id) => Some(crate::chips::resolve(
                    &st,
                    id,
                    &p.session_id,
                    Some(lang),
                    cfg.send_speaker_names,
                )?),
                None => None,
            };
            let content: String = match (&chip, p.text.as_deref()) {
                (Some(c), _) => c.content.clone(),
                (None, Some(t)) => t.trim().to_string(),
                (None, None) => return Err(AiError::InvalidInput("empty_message".into())),
            };
            if content.is_empty() {
                return Err(AiError::InvalidInput("empty_message".into()));
            }
            if content.chars().count() > history::max_user_chars(chip.is_some()) {
                return Err(AiError::InvalidInput("message_too_long".into()));
            }
            let raw = load_raw(&st)?;
            let (conv, created, chat) = match p.conversation_id {
                Some(id) => {
                    let c = history::get_conversation(&st, id)?
                        .ok_or_else(|| AiError::InvalidInput("conversation_not_found".into()))?;
                    if c.session_id != p.session_id {
                        return Err(AiError::InvalidInput("conversation_not_found".into()));
                    }
                    let chat = load_chat(&st, id)?
                        .ok_or_else(|| AiError::InvalidInput("conversation_not_found".into()))?;
                    (id, false, chat)
                }
                None => {
                    if history::count_conversations(&st, &p.session_id)?
                        >= crate::service::MAX_CONVERSATIONS_PER_SESSION
                    {
                        return Err(AiError::InvalidInput("conversation_limit".into()));
                    }
                    let brain_id = raw
                        .default_brain_id
                        .ok_or(AiError::Javis("javis_no_brain"))?;
                    let brain =
                        load_brain(&st, brain_id)?.ok_or(AiError::Javis("javis_no_brain"))?;
                    let key = new_session_key();
                    // Dong y chu kiem TRUOC khi tao cuoc chat (khong de lai chat rong).
                    if !consent_current(&raw, Some(&brain.path_norm)) {
                        return Err(AiError::ConsentRequired);
                    }
                    let conv = history::create_conversation(
                        &st,
                        &p.session_id,
                        ProviderKind::Javis.as_str(),
                        CHAT_MODEL,
                        &content,
                    )?;
                    st.conn().execute(
                        "INSERT INTO ai_javis_chats (ai_conversation_id, session_key, brain_id, brain_path_snapshot, \
                         agent_snapshot, project_snapshot) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                        params![conv, key, brain.brain_id, brain.path, raw.agent, raw.project],
                    )?;
                    let chat =
                        load_chat(&st, conv)?.ok_or(AiError::Store("javis_chat_missing".into()))?;
                    (conv, true, chat)
                }
            };
            let undo = |st: &Store| {
                if created {
                    let _ = history::delete_conversation(st, conv);
                }
            };
            // Chat cu: dong y tinh theo brain cua chat (AC-108.3), brain sai thi chan.
            if !created {
                let norm = normalize_brain_path(&chat.brain_path);
                if !consent_current(&raw, Some(&norm)) {
                    return Err(AiError::ConsentRequired);
                }
                block_if_wrong_brain(&st, conv, &chat)?;
            }
            // Tai lieu (chi chu): dong y rieng, ngu canh chu.
            let dc = match self.prepare_docs(
                &st,
                ProviderKind::Javis,
                conv,
                &p.attach_document_ids,
                &content,
                chip.is_some(),
                cfg.doc_context_max_chars,
            ) {
                Ok(dc) => dc,
                Err(e) => {
                    undo(&st);
                    return Err(e);
                }
            };
            let ctx = build_context(
                &st,
                &p.session_id,
                cfg.context_max_chars as usize,
                cfg.send_speaker_names,
            )?;
            let turns = count_user_turns(&st, conv)?;
            if let Err(e) = self.javis_start(conv, turns) {
                undo(&st);
                return Err(e);
            }
            // Giu cho ngay sau khi lay: moi loi `?` ben duoi se tra cho lai khi guard roi di, khong ro ri.
            let guard = ActiveGuard {
                rt: &self.javis,
                chat: conv,
            };
            let mut data = ctx.text.clone();
            if dc.has_docs && !dc.block.is_empty() {
                if !data.is_empty() {
                    data.push_str("\n\n");
                }
                data.push_str(&dc.block);
            }
            let user_id = match history::insert_user_message(
                &st,
                conv,
                &p.session_id,
                &UserTurn {
                    content: &content,
                    chip_kind: chip.as_ref().map(|c| c.kind.as_str()),
                    chip_label: chip.as_ref().map(|c| c.label.as_str()),
                    context_from_offset_ms: ctx.from_ms,
                    context_until_offset_ms: ctx.until_ms,
                    context_line_count: ctx.used,
                    context_total_line_count: ctx.total,
                    context_truncated: ctx.truncated,
                    context_doc_truncated: if dc.has_docs {
                        Some(dc.truncated)
                    } else {
                        None
                    },
                    image_count: 0,
                },
            ) {
                Ok(id) => id,
                Err(e) => {
                    undo(&st);
                    return Err(e);
                }
            };
            self.record_doc_use(&st, user_id, &dc)?;
            let assistant_id =
                history::insert_assistant_pending(&st, conv, &p.session_id, user_id, CHAT_MODEL)?;
            upsert_turn(
                &st,
                assistant_id,
                TurnState::Queued,
                "pending",
                None,
                None,
                0,
            )?;
            let data = if data.trim().is_empty() {
                None
            } else {
                Some(data)
            };
            (
                conv,
                created,
                user_id,
                assistant_id,
                chat,
                content,
                data,
                dc,
                guard,
            )
        };
        let _ = created;
        let input = TurnInput {
            conv,
            user_id,
            assistant_id,
            chat,
            question,
            data,
            doc_truncated: if dc.has_docs {
                Some(dc.truncated)
            } else {
                None
            },
        };
        self.javis_run_turn(input, cancel, sink).await
    }

    /// "Thu lai" mot luot Javis that bai: gui lai dung cau hoi, thay tin loi tai cho.
    pub(crate) async fn retry_javis(
        &self,
        assistant_message_id: i64,
        cancel: &CancelFlag,
        sink: Sink<'_>,
    ) -> Result<AskOutcome> {
        let (conv, user_id, session_id, chat, question, dc_trunc, data, _guard) = {
            let st = self.db();
            let m = history::get_message(&st, assistant_message_id)?
                .filter(|m| m.role == "assistant" && m.status == "failed")
                .ok_or_else(|| AiError::InvalidInput("not_a_failed_message".into()))?;
            let user_id = m
                .reply_to_message_id
                .ok_or_else(|| AiError::InvalidInput("not_a_failed_message".into()))?;
            let c = history::get_conversation(&st, m.conversation_id)?
                .ok_or_else(|| AiError::InvalidInput("conversation_not_found".into()))?;
            let user = history::get_message(&st, user_id)?
                .ok_or_else(|| AiError::InvalidInput("not_a_failed_message".into()))?;
            let chat = load_chat(&st, m.conversation_id)?
                .ok_or_else(|| AiError::InvalidInput("conversation_not_found".into()))?;
            let raw = load_raw(&st)?;
            let norm = normalize_brain_path(&chat.brain_path);
            if !consent_current(&raw, Some(&norm)) {
                return Err(AiError::ConsentRequired);
            }
            block_if_wrong_brain(&st, m.conversation_id, &chat)?;
            let cfg = settings::load(&st, |_| true)?;
            let dc = self.prepare_docs(
                &st,
                ProviderKind::Javis,
                m.conversation_id,
                &[],
                &user.content,
                user.chip_kind.is_some(),
                cfg.doc_context_max_chars,
            )?;
            let ctx = build_context(
                &st,
                &c.session_id,
                cfg.context_max_chars as usize,
                cfg.send_speaker_names,
            )?;
            let turns = count_user_turns(&st, m.conversation_id)?.saturating_sub(1);
            self.javis_start(m.conversation_id, turns)?;
            // Giu cho ngay sau khi lay (xem ask_javis): loi `?` o duoi khong lam ro ri cho.
            let guard = ActiveGuard {
                rt: &self.javis,
                chat: m.conversation_id,
            };
            let mut data = ctx.text.clone();
            if dc.has_docs && !dc.block.is_empty() {
                if !data.is_empty() {
                    data.push_str("\n\n");
                }
                data.push_str(&dc.block);
            }
            self.record_doc_use(&st, user_id, &dc)?;
            history::reset_assistant(&st, assistant_message_id, CHAT_MODEL)?;
            upsert_turn(
                &st,
                assistant_message_id,
                TurnState::Queued,
                "pending",
                None,
                None,
                0,
            )?;
            let data = if data.trim().is_empty() {
                None
            } else {
                Some(data)
            };
            (
                m.conversation_id,
                user_id,
                c.session_id,
                chat,
                user.content,
                if dc.has_docs {
                    Some(dc.truncated)
                } else {
                    None
                },
                data,
                guard,
            )
        };
        let _ = session_id;
        let input = TurnInput {
            conv,
            user_id,
            assistant_id: assistant_message_id,
            chat,
            question,
            data,
            doc_truncated: dc_trunc,
        };
        self.javis_run_turn(input, cancel, sink).await
    }

    async fn javis_run_turn(
        &self,
        input: TurnInput,
        cancel: &CancelFlag,
        sink: Sink<'_>,
    ) -> Result<AskOutcome> {
        let TurnInput {
            conv,
            user_id,
            assistant_id,
            chat,
            question,
            data,
            doc_truncated,
        } = input;
        let started = Instant::now();
        let finish = |status: &str, code: Option<&str>, text: String| AskOutcome {
            conversation_id: conv,
            user_message_id: user_id,
            assistant_message_id: assistant_id,
            status: status.to_string(),
            error_code: code.map(str::to_string),
            text,
            doc_refs: Vec::new(),
            context_doc_truncated: doc_truncated.unwrap_or(false),
            ses_refs: Vec::new(),
            context_ses_truncated: false,
        };
        // Loi truoc khi co goi nao di: luu thanh tin that bai de "Thu lai".
        let pre = |code: AskErrorCode, state: TurnState| -> Result<AskOutcome> {
            let st = self.db();
            history::fail_assistant(&st, assistant_id, "", code.as_code())?;
            upsert_turn(&st, assistant_id, state, "not_checked", None, Some(0), 0)?;
            Ok(finish("failed", Some(code.as_code()), String::new()))
        };
        let c = match self.javis_conn(true) {
            Ok(c) => c,
            Err(AiError::Javis(code)) => {
                let st = self.db();
                history::fail_assistant(&st, assistant_id, "", code)?;
                upsert_turn(
                    &st,
                    assistant_id,
                    TurnState::FailedHttp,
                    "not_checked",
                    None,
                    Some(0),
                    0,
                )?;
                return Ok(finish("failed", Some(code), String::new()));
            }
            Err(e) => {
                // Chua co token: loi truoc khi gui; bo luot (khong de tin dang `streaming`).
                let code = e.code();
                let st = self.db();
                history::fail_assistant(&st, assistant_id, "", code)?;
                upsert_turn(
                    &st,
                    assistant_id,
                    TurnState::FailedHttp,
                    "not_checked",
                    None,
                    Some(0),
                    0,
                )?;
                return Ok(finish("failed", Some(code), String::new()));
            }
        };
        let first = chat.session_id_hex.is_none();
        let message = match build_message(&chat.session_key, first, &question, data.as_deref()) {
            Ok(m) => m,
            Err(MessageError::Empty) => {
                return pre(AskErrorCode::BadResponse, TurnState::FailedHttp)
            }
            Err(MessageError::TooLong) => {
                let st = self.db();
                history::fail_assistant(&st, assistant_id, "", "javis_message_too_long")?;
                upsert_turn(
                    &st,
                    assistant_id,
                    TurnState::FailedHttp,
                    "not_checked",
                    None,
                    Some(0),
                    0,
                )?;
                return Ok(finish(
                    "failed",
                    Some("javis_message_too_long"),
                    String::new(),
                ));
            }
        };
        let chars_sent = message.chars().count();
        let form = chat_form(
            &message,
            &chat.brain_path,
            &wire_session(&chat.session_key),
            chat.agent.as_deref(),
            chat.project.as_deref(),
        );
        {
            let st = self.db();
            upsert_turn(
                &st,
                assistant_id,
                TurnState::Connecting,
                "pending",
                None,
                None,
                chars_sent,
            )?;
        }
        let sent_at = now_unix_ms();
        let mut on_ev = |ev: Ev| match ev {
            Ev::Connected => {
                let _ = set_state_only(&self.db(), assistant_id, TurnState::Waiting);
            }
            Ev::Status(s) => {
                sink(StreamUpdate {
                    assistant_message_id: assistant_id,
                    text: s,
                    kind: StreamKind::Status,
                    detail: None,
                });
            }
            Ev::StillWorking => {
                let _ = set_state_only(&self.db(), assistant_id, TurnState::StillWorking);
                sink(StreamUpdate {
                    assistant_message_id: assistant_id,
                    text: String::new(),
                    kind: StreamKind::StillWorking,
                    detail: None,
                });
            }
        };
        let end = self
            .javis_stream(&c, form, &chat.session_key, cancel, started, &mut on_ev)
            .await;
        let elapsed = started.elapsed().as_millis() as u64;
        let fail = |state: TurnState, code: AskErrorCode| -> Result<AskOutcome> {
            let st = self.db();
            history::fail_assistant(&st, assistant_id, "", code.as_code())?;
            upsert_turn(
                &st,
                assistant_id,
                state,
                "not_checked",
                None,
                Some(elapsed),
                chars_sent,
            )?;
            Ok(finish("failed", Some(code.as_code()), String::new()))
        };
        match end {
            StreamEnd::Cancelled => fail(TurnState::Cancelled, AskErrorCode::Cancelled),
            StreamEnd::TimedOut => fail(TurnState::TimedOut, AskErrorCode::Timeout),
            StreamEnd::Lost => fail(TurnState::Lost, AskErrorCode::ConnectionLost),
            StreamEnd::FailedServer => fail(TurnState::FailedServer, AskErrorCode::ServerError),
            StreamEnd::BadStream => fail(TurnState::FailedServer, AskErrorCode::BadResponse),
            StreamEnd::Http(code) => fail(TurnState::FailedHttp, code),
            StreamEnd::Response(raw_text) => {
                let clean = scrub(&sanitize_model_output(&raw_text), Some(c.token.expose()));
                if clean.trim().is_empty() {
                    return fail(TurnState::FailedServer, AskErrorCode::BadResponse);
                }
                {
                    let st = self.db();
                    upsert_turn(
                        &st,
                        assistant_id,
                        TurnState::Answered,
                        "pending",
                        None,
                        Some(elapsed),
                        chars_sent,
                    )?;
                }
                let (server_path, brain_id) = {
                    let st = self.db();
                    let sp = match chat.brain_id {
                        Some(id) => load_brain(&st, id)?.and_then(|b| b.server_path),
                        None => None,
                    };
                    (sp, chat.brain_id)
                };
                let (hex, outcome) = self
                    .javis_brain_check(
                        &c,
                        &chat.session_key,
                        chat.session_id_hex.as_deref(),
                        chat.agent.as_deref(),
                        sent_at,
                        &chat.brain_path,
                        server_path.as_deref(),
                    )
                    .await;
                let elapsed = started.elapsed().as_millis() as u64;
                let st = self.db();
                if let Some(h) = hex.as_deref() {
                    if chat.session_id_hex.is_none() {
                        st.conn().execute(
                            "UPDATE ai_javis_chats SET session_id_hex = ?2 WHERE ai_conversation_id = ?1",
                            params![conv, h],
                        )?;
                    }
                }
                let (state, check, seen, bc) = match &outcome {
                    BrainOutcome::Match(r) => {
                        (TurnState::BrainOk, "match", Some(r.as_str()), "match")
                    }
                    BrainOutcome::MatchServerPath => (TurnState::BrainOk, "match", None, "match"),
                    BrainOutcome::Wrong(r) => (
                        TurnState::BrainWrong,
                        "mismatch",
                        Some(r.as_str()),
                        "mismatch",
                    ),
                    BrainOutcome::Unconfirmed => (
                        TurnState::BrainUnconfirmed,
                        "unconfirmed",
                        None,
                        "unconfirmed",
                    ),
                };
                if let (BrainOutcome::Match(r), Some(id)) = (&outcome, brain_id) {
                    // Brain da khop: ghi nhan da xac minh va duong may chu bao (COALESCE: khong de mat duong da luu).
                    st.conn().execute(
                        &format!(
                            "UPDATE javis_ask_brains SET verify_state = 'verified', verified_at = {NOW}, \
                             server_path = COALESCE(server_path, ?2) WHERE brain_id = ?1"
                        ),
                        params![id, r],
                    )?;
                }
                upsert_turn(
                    &st,
                    assistant_id,
                    state,
                    check,
                    seen,
                    Some(elapsed),
                    chars_sent,
                )?;
                history::touch_conversation(&st, conv)?;
                if matches!(outcome, BrainOutcome::Wrong(_)) {
                    // Khong luu cau tra loi tu brain khac (D4): that bai, chan luot sau.
                    history::fail_assistant(
                        &st,
                        assistant_id,
                        "",
                        AskErrorCode::WrongBrain.as_code(),
                    )?;
                    drop(st);
                    sink(StreamUpdate {
                        assistant_message_id: assistant_id,
                        text: bc.to_string(),
                        kind: StreamKind::BrainCheck,
                        detail: seen.map(|r| r.chars().take(500).collect()),
                    });
                    return Ok(finish(
                        "failed",
                        Some(AskErrorCode::WrongBrain.as_code()),
                        String::new(),
                    ));
                }
                history::complete_assistant(&st, assistant_id, &clean, None, None)?;
                drop(st);
                sink(StreamUpdate {
                    assistant_message_id: assistant_id,
                    text: clean.clone(),
                    kind: StreamKind::Text,
                    detail: None,
                });
                sink(StreamUpdate {
                    assistant_message_id: assistant_id,
                    text: bc.to_string(),
                    kind: StreamKind::BrainCheck,
                    detail: None,
                });
                Ok(finish("completed", None, clean))
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Bien ban hop (N-2) qua Javis: mot luot ngoai cuoc chat, khong ghi gi vao `ai_messages`
// ---------------------------------------------------------------------------------------------

/// Cho nhip toi da khi bi gioi han 6 luot/phut (bien ban nhieu doan goi lien tiep).
const MINUTES_RATE_WAIT_STEPS: u32 = 90;
/// Ma chat gia de giu cho "dang chay" cua `Limits`: id cuoc chat that luon duong, nen khong the trung.
const MINUTES_CHAT_SLOT: i64 = i64::MIN;

impl AiService {
    /// MOT luot Javis cho bien ban: gui `prompt` (da gom chi dan va van ban cuoc hop), doc cau tra loi.
    /// Dung dong y chu, brain mac dinh, `Limits` va kiem brain nhu Hoi AI; KHONG tao cuoc chat, KHONG luu tin.
    /// Sai brain -> loi (khong dung cau tra loi tu brain khac). Chua xac nhan duoc brain thi van dung (nhu chat: chi canh bao).
    pub(crate) async fn javis_oneshot(&self, prompt: &str, cancel: &CancelFlag) -> Result<String> {
        if cancel.is_cancelled() {
            return Err(AiError::Cancelled);
        }
        let (agent, project, brain) = {
            let st = self.db();
            let raw = load_raw(&st)?;
            let brain_id = raw
                .default_brain_id
                .ok_or(AiError::Javis("javis_no_brain"))?;
            let brain = load_brain(&st, brain_id)?.ok_or(AiError::Javis("javis_no_brain"))?;
            if !consent_current(&raw, Some(&brain.path_norm)) {
                return Err(AiError::ConsentRequired);
            }
            (raw.agent.clone(), raw.project.clone(), brain)
        };
        let c = self.javis_conn(true)?;
        // Bien ban goi nhieu luot lien tiep: gap gioi han 6 luot/phut thi cho (co the huy), khong bao loi.
        let mut waited = 0;
        loop {
            match self.javis_start(MINUTES_CHAT_SLOT, 0) {
                Ok(()) => break,
                Err(AiError::RateLimited) if waited < MINUTES_RATE_WAIT_STEPS => {
                    waited += 1;
                    tokio::time::sleep(Duration::from_secs(1)).await;
                    if cancel.is_cancelled() {
                        return Err(AiError::Cancelled);
                    }
                }
                Err(e) => return Err(e),
            }
        }
        let _guard = ActiveGuard {
            rt: &self.javis,
            chat: MINUTES_CHAT_SLOT,
        };
        let key = new_session_key();
        let message = match build_message(&key, true, prompt, None) {
            Ok(m) => m,
            Err(MessageError::Empty) => return Err(jerr(AskErrorCode::BadResponse)),
            Err(MessageError::TooLong) => return Err(AiError::Javis("javis_message_too_long")),
        };
        let form = chat_form(
            &message,
            &brain.path,
            &wire_session(&key),
            agent.as_deref(),
            project.as_deref(),
        );
        let sent = now_unix_ms();
        let end = self
            .javis_stream(&c, form, &key, cancel, Instant::now(), &mut |_| {})
            .await;
        let raw_text = match end {
            StreamEnd::Response(t) => t,
            StreamEnd::Cancelled => return Err(AiError::Cancelled),
            StreamEnd::TimedOut => return Err(jerr(AskErrorCode::Timeout)),
            StreamEnd::Lost => return Err(jerr(AskErrorCode::ConnectionLost)),
            StreamEnd::FailedServer => return Err(jerr(AskErrorCode::ServerError)),
            StreamEnd::BadStream => return Err(jerr(AskErrorCode::BadResponse)),
            StreamEnd::Http(code) => return Err(jerr(code)),
        };
        let clean = scrub(&sanitize_model_output(&raw_text), Some(c.token.expose()));
        if clean.trim().is_empty() {
            return Err(jerr(AskErrorCode::BadResponse));
        }
        let (_, outcome) = self
            .javis_brain_check(
                &c,
                &key,
                None,
                agent.as_deref(),
                sent,
                &brain.path,
                brain.server_path.as_deref(),
            )
            .await;
        if matches!(outcome, BrainOutcome::Wrong(_)) {
            return Err(jerr(AskErrorCode::WrongBrain));
        }
        Ok(clean)
    }
}

/// Javis dong vai `LlmProvider` cho bien ban: moi `stream_chat` la mot luot Javis (chi dan + cau hoi gop thanh mot tin).
/// Khong nam trong `make_provider` (Javis khong co khoa/model); chi `draft_minutes` va `translate_minutes` dung no.
pub(crate) struct JavisLlm<'a>(pub(crate) &'a AiService);

#[async_trait]
impl LlmProvider for JavisLlm<'_> {
    fn kind(&self) -> ProviderKind {
        ProviderKind::Javis
    }

    async fn stream_chat(
        &self,
        req: &ChatRequest,
        cancel: &CancelFlag,
        on_delta: &mut (dyn for<'x> FnMut(&'x str) + Send),
    ) -> Result<Usage> {
        if req.has_images() {
            return Err(AiError::Javis("javis_no_images"));
        }
        let mut prompt = String::new();
        if let Some(s) = req.system.as_deref() {
            prompt.push_str(s);
        }
        for m in req.messages.iter().filter(|m| m.role == Role::User) {
            if !prompt.is_empty() {
                prompt.push_str("\n\n");
            }
            prompt.push_str(&m.content);
        }
        let text = self.0.javis_oneshot(&prompt, cancel).await?;
        on_delta(&text);
        Ok(Usage::default())
    }
}
