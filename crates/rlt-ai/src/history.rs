//! Chat nhieu luot luu trong rlt-store (bang `ai_conversations`, `ai_messages` co san o schema v10).
//! Khong sua schema. Ghi truc tiep qua `Store::conn()` vi rlt-store chua co API cho hai bang nay.

use crate::error::{AiError, Result};
use rlt_store::Store;
use rusqlite::{params, OptionalExtension};
use serde::Serialize;

const NOW: &str = "strftime('%Y-%m-%dT%H:%M:%fZ','now')";
/// Cau hoi go tay toi da 1.000 ky tu.
pub const MAX_USER_CHARS: usize = 1000;
/// Tin cua chip sau khi thay bien toi da 1.500 ky tu (AC-162.6).
pub const MAX_CHIP_CHARS: usize = 1500;

pub fn max_user_chars(chip: bool) -> usize {
    if chip {
        MAX_CHIP_CHARS
    } else {
        MAX_USER_CHARS
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Conversation {
    pub conversation_id: i64,
    pub session_id: String,
    pub provider: String,
    pub model_name: Option<String>,
    pub title: Option<String>,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Message {
    pub message_id: i64,
    pub conversation_id: i64,
    pub role: String,
    pub reply_to_message_id: Option<i64>,
    pub chip_kind: Option<String>,
    /// Ten chip chup lai luc bam (AC-161.7); `None` voi tin cu va tin go tay.
    pub chip_label: Option<String>,
    pub content: String,
    pub status: String,
    pub model_name: Option<String>,
    pub error_code: Option<String>,
    pub input_tokens: Option<i64>,
    pub output_tokens: Option<i64>,
    pub context_truncated: Option<bool>,
    /// Luot hoi co tai lieu bi cat bot (chi co khi luot do dung tai lieu). Tin tra loi lay gia tri cua tin hoi.
    pub context_doc_truncated: Option<bool>,
    /// Tai lieu da dung cho tin tra loi nay (D1, D2... theo thu tu); rong khi khong dung tai lieu.
    pub docs_used: Vec<MessageDocument>,
    /// Nhan trich dan hop le trong cau tra loi (`D1 p.3`); giao dien doi thanh chip.
    pub doc_refs: Vec<String>,
    /// Session khac da dung cho tin tra loi nay (S2..S4); rong khi khong dung.
    pub sessions_used: Vec<MessageSession>,
    /// Nhan trich dan session khac trong cau tra loi (`S2 00:01:05`); giao dien doi thanh chip.
    pub ses_refs: Vec<String>,
    /// So anh da gui kem tin nguoi dung nay (0 den 4). KHONG luu anh, hinh thu nho hay duong dan (AC-77.1).
    pub image_count: i64,
}

/// Mot tai lieu da dung cho mot luot (`ai_message_documents`). `document_id` rong khi tai lieu da bi xoa.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct MessageDocument {
    pub label: String,
    pub document_id: Option<i64>,
    pub document_name: String,
    pub chars_sent: i64,
    pub chunks_used: i64,
    pub chunks_total: i64,
}

/// Mot session phu da dung cho mot luot (`ai_message_sessions`). `session_id` rong khi session da bi xoa;
/// `session_name` la ban chup ten luc gui.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct MessageSession {
    pub label: String,
    pub session_id: Option<String>,
    pub session_name: String,
    pub chars_sent: i64,
    pub lines_used: i64,
    pub lines_total: i64,
    pub chunks_used: i64,
    pub chunks_total: i64,
}

fn message_from(r: &rusqlite::Row) -> rusqlite::Result<Message> {
    Ok(Message {
        message_id: r.get("ai_message_id")?,
        conversation_id: r.get("ai_conversation_id")?,
        role: r.get("role")?,
        reply_to_message_id: r.get("reply_to_message_id")?,
        chip_kind: r.get("chip_kind")?,
        chip_label: r.get("chip_label")?,
        content: r.get("content")?,
        status: r.get("message_status")?,
        model_name: r.get("model_name")?,
        error_code: r.get("error_code")?,
        input_tokens: r.get("input_tokens")?,
        output_tokens: r.get("output_tokens")?,
        context_truncated: r
            .get::<_, Option<i64>>("context_truncated")?
            .map(|v| v == 1),
        context_doc_truncated: r
            .get::<_, Option<i64>>("context_doc_truncated")?
            .map(|v| v == 1),
        docs_used: Vec::new(),
        doc_refs: Vec::new(),
        sessions_used: Vec::new(),
        ses_refs: Vec::new(),
        image_count: r.get("image_count")?,
    })
}

const MSG_COLS: &str = "ai_message_id, ai_conversation_id, role, reply_to_message_id, chip_kind, chip_label, content, \
     message_status, model_name, error_code, input_tokens, output_tokens, context_truncated, context_doc_truncated, image_count";

pub fn create_conversation(
    st: &Store,
    session_id: &str,
    provider: &str,
    model: &str,
    title: &str,
) -> Result<i64> {
    let title: String = title.chars().take(60).collect();
    st.conn().execute(
        &format!(
            "INSERT INTO ai_conversations (session_id, provider, model_name, title, created_at, updated_at) \
             VALUES (?1, ?2, ?3, ?4, {NOW}, {NOW})"
        ),
        params![session_id, provider, model, title],
    )?;
    Ok(st.conn().last_insert_rowid())
}

pub fn get_conversation(st: &Store, id: i64) -> Result<Option<Conversation>> {
    Ok(st
        .conn()
        .query_row(
            "SELECT ai_conversation_id, session_id, provider, model_name, title, updated_at \
             FROM ai_conversations WHERE ai_conversation_id = ?1",
            [id],
            conv_from,
        )
        .optional()?)
}

fn conv_from(r: &rusqlite::Row) -> rusqlite::Result<Conversation> {
    Ok(Conversation {
        conversation_id: r.get(0)?,
        session_id: r.get(1)?,
        provider: r.get(2)?,
        model_name: r.get(3)?,
        title: r.get(4)?,
        updated_at: r.get(5)?,
    })
}

/// Moi nhat truoc (AC-46.8).
pub fn list_conversations(st: &Store, session_id: &str) -> Result<Vec<Conversation>> {
    let mut stmt = st.conn().prepare(
        "SELECT ai_conversation_id, session_id, provider, model_name, title, updated_at \
         FROM ai_conversations WHERE session_id = ?1 ORDER BY updated_at DESC, ai_conversation_id DESC",
    )?;
    let rows = stmt
        .query_map([session_id], conv_from)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

pub fn count_conversations(st: &Store, session_id: &str) -> Result<i64> {
    Ok(st.conn().query_row(
        "SELECT count(*) FROM ai_conversations WHERE session_id = ?1",
        [session_id],
        |r| r.get(0),
    )?)
}

pub fn list_messages(st: &Store, conversation_id: i64) -> Result<Vec<Message>> {
    let mut stmt = st.conn().prepare(&format!(
        "SELECT {MSG_COLS} FROM ai_messages WHERE ai_conversation_id = ?1 ORDER BY ai_message_id"
    ))?;
    let rows = stmt
        .query_map([conversation_id], message_from)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

pub fn get_message(st: &Store, id: i64) -> Result<Option<Message>> {
    Ok(st
        .conn()
        .query_row(
            &format!("SELECT {MSG_COLS} FROM ai_messages WHERE ai_message_id = ?1"),
            [id],
            message_from,
        )
        .optional()?)
}

pub struct UserTurn<'a> {
    pub content: &'a str,
    pub chip_kind: Option<&'a str>,
    pub chip_label: Option<&'a str>,
    pub context_from_offset_ms: Option<i64>,
    pub context_until_offset_ms: Option<i64>,
    pub context_line_count: i64,
    pub context_total_line_count: i64,
    pub context_truncated: bool,
    /// `None` = luot hoi khong dung tai lieu.
    pub context_doc_truncated: Option<bool>,
    /// So anh gui kem (chi de hien chip "k anh da gui"); anh khong vao DB.
    pub image_count: i64,
}

pub fn insert_user_message(st: &Store, conv: i64, session_id: &str, t: &UserTurn) -> Result<i64> {
    if t.content.trim().is_empty() {
        return Err(AiError::InvalidInput("empty_message".into()));
    }
    if t.content.chars().count() > max_user_chars(t.chip_kind.is_some()) {
        return Err(AiError::InvalidInput("message_too_long".into()));
    }
    st.conn().execute(
        &format!(
            "INSERT INTO ai_messages (ai_conversation_id, session_id, role, chip_kind, content, message_status, \
             context_from_offset_ms, context_until_offset_ms, context_line_count, context_total_line_count, \
             context_truncated, context_doc_truncated, image_count, chip_label, created_at, completed_at) \
             VALUES (?1, ?2, 'user', ?3, ?4, 'completed', ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, {NOW}, {NOW})"
        ),
        params![
            conv,
            session_id,
            t.chip_kind,
            t.content,
            t.context_from_offset_ms,
            t.context_until_offset_ms,
            t.context_line_count,
            t.context_total_line_count,
            t.context_truncated as i64,
            t.context_doc_truncated.map(|v| v as i64),
            t.image_count,
            t.chip_label
        ],
    )?;
    touch(st, conv)?;
    Ok(st.conn().last_insert_rowid())
}

pub fn insert_assistant_pending(
    st: &Store,
    conv: i64,
    session_id: &str,
    reply_to: i64,
    model: &str,
) -> Result<i64> {
    st.conn().execute(
        &format!(
            "INSERT INTO ai_messages (ai_conversation_id, session_id, role, reply_to_message_id, content, \
             message_status, model_name, created_at) VALUES (?1, ?2, 'assistant', ?3, '', 'streaming', ?4, {NOW})"
        ),
        params![conv, session_id, reply_to, model],
    )?;
    Ok(st.conn().last_insert_rowid())
}

/// Dat lai tin AI de "Thu lai" thay tai cho (AC-46.7): khong tao them tin.
pub fn reset_assistant(st: &Store, id: i64, model: &str) -> Result<()> {
    st.conn().execute(
        "UPDATE ai_messages SET content = '', message_status = 'streaming', error_code = NULL, completed_at = NULL, \
         model_name = ?2, input_tokens = NULL, output_tokens = NULL WHERE ai_message_id = ?1 AND role = 'assistant'",
        params![id, model],
    )?;
    Ok(())
}

pub fn complete_assistant(
    st: &Store,
    id: i64,
    content: &str,
    input: Option<i64>,
    output: Option<i64>,
) -> Result<()> {
    st.conn().execute(
        &format!(
            "UPDATE ai_messages SET content = ?2, message_status = 'completed', error_code = NULL, \
             input_tokens = ?3, output_tokens = ?4, completed_at = {NOW} WHERE ai_message_id = ?1"
        ),
        params![id, content, input, output],
    )?;
    Ok(())
}

pub fn fail_assistant(st: &Store, id: i64, partial: &str, code: &str) -> Result<()> {
    st.conn().execute(
        "UPDATE ai_messages SET content = ?2, message_status = 'failed', error_code = ?3, completed_at = NULL \
         WHERE ai_message_id = ?1",
        params![id, partial, code],
    )?;
    Ok(())
}

fn touch(st: &Store, conv: i64) -> Result<()> {
    st.conn().execute(
        &format!("UPDATE ai_conversations SET updated_at = {NOW} WHERE ai_conversation_id = ?1"),
        [conv],
    )?;
    Ok(())
}

pub fn touch_conversation(st: &Store, conv: i64) -> Result<()> {
    touch(st, conv)
}

/// Xoa lich su chat (AC-46.4): xoa moi tin, giu cuoc chat de tiep tuc.
pub fn clear_history(st: &Store, conv: i64) -> Result<usize> {
    let n: i64 = st.conn().query_row(
        "SELECT count(*) FROM ai_messages WHERE ai_conversation_id = ?1",
        [conv],
        |r| r.get(0),
    )?;
    st.conn().execute(
        "DELETE FROM ai_messages WHERE ai_conversation_id = ?1",
        [conv],
    )?;
    touch(st, conv)?;
    Ok(n as usize)
}

pub fn delete_conversation(st: &Store, conv: i64) -> Result<bool> {
    Ok(st.conn().execute(
        "DELETE FROM ai_conversations WHERE ai_conversation_id = ?1",
        [conv],
    )? > 0)
}

/// Cac luot da hoan tat truoc `before_message_id`, toi da `max_turns` cap hoi dap gan nhat.
pub fn recent_completed(
    st: &Store,
    conv: i64,
    before_message_id: i64,
    max_turns: i64,
) -> Result<Vec<Message>> {
    let mut stmt = st.conn().prepare(&format!(
        "SELECT {MSG_COLS} FROM ai_messages WHERE ai_conversation_id = ?1 AND ai_message_id < ?2 \
         AND message_status = 'completed' ORDER BY ai_message_id DESC LIMIT ?3"
    ))?;
    let mut rows = stmt
        .query_map(
            params![conv, before_message_id, max_turns * 2],
            message_from,
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    rows.reverse();
    Ok(rows)
}

/// Ghi lai co tai lieu bi cat cua mot tin hoi (dung khi "Thu lai" dung lai ngu canh moi).
pub fn set_doc_truncated(st: &Store, user_message_id: i64, truncated: Option<bool>) -> Result<()> {
    st.conn().execute(
        "UPDATE ai_messages SET context_doc_truncated = ?2 WHERE ai_message_id = ?1 AND role = 'user'",
        params![user_message_id, truncated.map(|v| v as i64)],
    )?;
    Ok(())
}
