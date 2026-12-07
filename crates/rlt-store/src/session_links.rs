//! Session phu cua Hoi AI (ADR-24, US-68): bang `ai_conversation_sessions` va `ai_message_sessions` (V19).
//!
//! - Chi giu lien ket, ten chup lai va so dem. KHONG giu noi dung dong chu.
//! - Xoa chat hoac xoa session chi go lien ket, khong xoa session (AC-68.21).
//! - Hai bang nay KHONG nam trong danh sach dong bo Drive/Javis (AC-68.22c).

use crate::error::{Result, StoreError};
use crate::store::Store;
use rusqlite::{params, Row};

/// Tran so session phu moi cuoc chat. Trung so 3 trong trigger `trg_ai_conversation_sessions_limit_*`
/// (test `max_aux_sessions_matches_trigger`).
pub const MAX_AUX_SESSIONS: i64 = 3;

const NOW: &str = "strftime('%Y-%m-%dT%H:%M:%fZ','now')";

/// Khoang ngay theo lich may, `YYYY-MM-DD` (da duoc tang tren kiem hop le). Moi dau co the vang.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SessionRange {
    pub from: Option<String>,
    pub to: Option<String>,
}

/// Dong nhe de do bo chon. KHONG co noi dung dong chu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionBrief {
    pub session_id: String,
    pub title: String,
    pub started_at: String,
    pub duration_ms: Option<i64>,
    pub status: String,
    pub target_lang: String,
    pub listen_langs: String,
    pub has_text: bool,
}

impl SessionBrief {
    pub fn recording(&self) -> bool {
        self.status == "recording"
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachedSession {
    /// `S2`..`S4`, theo thu tu `(attached_at, session_id)`.
    pub label: String,
    pub brief: SessionBrief,
}

/// Mot phien phu da dung cho mot tin hoi (bang `ai_message_sessions`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SesUse {
    pub label: String,
    pub session_id: Option<String>,
    pub session_name: String,
    pub chars_sent: i64,
    pub lines_used: i64,
    pub lines_total: i64,
    pub chunks_used: i64,
    pub chunks_total: i64,
}

const BRIEF_COLS: &str = "s.session_id, s.title, s.started_at, s.duration_ms, s.status, s.target_lang, s.listen_langs, \
     EXISTS (SELECT 1 FROM caption_lines c WHERE c.session_id = s.session_id AND c.line_type = 'speech' \
             AND length(trim(coalesce(c.source_text, ''))) > 0) AS has_text";

fn brief_from(r: &Row) -> rusqlite::Result<SessionBrief> {
    Ok(SessionBrief {
        session_id: r.get(0)?,
        title: r.get(1)?,
        started_at: r.get(2)?,
        duration_ms: r.get(3)?,
        status: r.get(4)?,
        target_lang: r.get(5)?,
        listen_langs: r.get(6)?,
        has_text: r.get::<_, i64>(7)? != 0,
    })
}

fn map_attach_err(e: rusqlite::Error) -> StoreError {
    let m = e.to_string();
    if m.contains("ai_ses_limit_reached") {
        StoreError::Ses("ses_limit_reached")
    } else if m.contains("ai_ses_self") {
        StoreError::Ses("ses_self")
    } else if m.contains("FOREIGN KEY") {
        StoreError::Ses("ses_missing")
    } else {
        StoreError::Sqlite(e)
    }
}

pub fn label_for(index: usize) -> String {
    format!("S{}", index + 2)
}

impl Store {
    /// Gan idempotent. Qua 3: `ses_limit_reached`; chinh phien chu: `ses_self`; khong co phien: `ses_missing`.
    pub fn attach_session(&self, conversation_id: i64, session_id: &str) -> Result<()> {
        self.conn()
            .execute(
                &format!(
                    "INSERT OR IGNORE INTO ai_conversation_sessions (conversation_id, session_id, attached_at) \
                     VALUES (?1, ?2, {NOW})"
                ),
                params![conversation_id, session_id],
            )
            .map_err(map_attach_err)?;
        Ok(())
    }

    pub fn detach_session(&self, conversation_id: i64, session_id: &str) -> Result<bool> {
        Ok(self.conn().execute(
            "DELETE FROM ai_conversation_sessions WHERE conversation_id = ?1 AND session_id = ?2",
            params![conversation_id, session_id],
        )? > 0)
    }

    /// Them roi go trong MOT giao dich (AC-68.35): hoac ap het hoac khong ap gi. Go truoc, them sau.
    pub fn apply_conversation_sessions(
        &self,
        conversation_id: i64,
        add: &[String],
        remove: &[String],
    ) -> Result<()> {
        let tx = self.conn().unchecked_transaction()?;
        for id in remove {
            tx.execute(
                "DELETE FROM ai_conversation_sessions WHERE conversation_id = ?1 AND session_id = ?2",
                params![conversation_id, id],
            )?;
        }
        for id in add {
            tx.execute(
                &format!(
                    "INSERT OR IGNORE INTO ai_conversation_sessions (conversation_id, session_id, attached_at) \
                     VALUES (?1, ?2, {NOW})"
                ),
                params![conversation_id, id],
            )
            .map_err(map_attach_err)?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Cac session phu dang gan, da gan nhan `S2..S4`.
    pub fn list_attached_sessions(&self, conversation_id: i64) -> Result<Vec<AttachedSession>> {
        let mut stmt = self.conn().prepare(&format!(
            "SELECT {BRIEF_COLS} FROM ai_conversation_sessions l JOIN sessions s ON s.session_id = l.session_id \
             WHERE l.conversation_id = ?1 ORDER BY l.attached_at, l.session_id"
        ))?;
        let rows = stmt
            .query_map([conversation_id], brief_from)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows
            .into_iter()
            .enumerate()
            .map(|(i, brief)| AttachedSession {
                label: label_for(i),
                brief,
            })
            .collect())
    }

    pub fn count_attached_sessions(&self, conversation_id: i64) -> Result<i64> {
        Ok(self.conn().query_row(
            "SELECT count(*) FROM ai_conversation_sessions WHERE conversation_id = ?1",
            [conversation_id],
            |r| r.get(0),
        )?)
    }

    pub fn session_brief(&self, session_id: &str) -> Result<Option<SessionBrief>> {
        use rusqlite::OptionalExtension;
        Ok(self
            .conn()
            .query_row(
                &format!("SELECT {BRIEF_COLS} FROM sessions s WHERE s.session_id = ?1"),
                [session_id],
                brief_from,
            )
            .optional()?)
    }

    /// Danh sach nhe cho bo chon, moi nhat truoc. Khoang ngay la nua mo theo lich may: tu 0 gio ngay `from`
    /// toi 0 gio NGAY LICH KE SAU ngay `to` (khong cong 24 gio, nen ngay 23 hoac 25 gio van dung).
    /// `started_at` la chuoi UTC do rong co dinh (SP-1) nen so chuoi truc tiep.
    /// Loc theo ten lam o tang tren (chuan hoa bo dau).
    pub fn list_session_briefs(&self, range: &SessionRange) -> Result<Vec<SessionBrief>> {
        let mut stmt = self.conn().prepare(&format!(
            "SELECT {BRIEF_COLS} FROM sessions s \
             WHERE (?1 IS NULL OR s.started_at >= strftime('%Y-%m-%dT%H:%M:%fZ', ?1 || ' 00:00:00', 'utc')) \
               AND (?2 IS NULL OR s.started_at < strftime('%Y-%m-%dT%H:%M:%fZ', date(?2, '+1 day') || ' 00:00:00', 'utc')) \
             ORDER BY s.started_at DESC, s.session_id DESC"
        ))?;
        let rows = stmt
            .query_map(params![range.from, range.to], brief_from)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// Ghi de cac phien phu da dung cho mot tin (UPSERT theo `(message_id, label)` sau khi xoa het: dung cho "Thu lai").
    pub fn replace_message_sessions(&self, message_id: i64, uses: &[SesUse]) -> Result<()> {
        let tx = self.conn().unchecked_transaction()?;
        tx.execute(
            "DELETE FROM ai_message_sessions WHERE message_id = ?1",
            [message_id],
        )?;
        for u in uses {
            tx.execute(
                "INSERT INTO ai_message_sessions (message_id, label, session_id, session_name, chars_sent, \
                 lines_used, lines_total, chunks_used, chunks_total) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    message_id,
                    u.label,
                    u.session_id,
                    u.session_name,
                    u.chars_sent,
                    u.lines_used,
                    u.lines_total,
                    u.chunks_used,
                    u.chunks_total
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn list_message_sessions(&self, message_id: i64) -> Result<Vec<SesUse>> {
        let mut stmt = self.conn().prepare(
            "SELECT label, session_id, session_name, chars_sent, lines_used, lines_total, chunks_used, chunks_total \
             FROM ai_message_sessions WHERE message_id = ?1 ORDER BY label",
        )?;
        let rows = stmt
            .query_map([message_id], |r| {
                Ok(SesUse {
                    label: r.get(0)?,
                    session_id: r.get(1)?,
                    session_name: r.get(2)?,
                    chars_sent: r.get(3)?,
                    lines_used: r.get(4)?,
                    lines_total: r.get(5)?,
                    chunks_used: r.get(6)?,
                    chunks_total: r.get(7)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// Session da tung dung o mot tin cua chinh cuoc chat nay (cho xem truoc chip da go, AC-68.18).
    pub fn session_used_in_conversation(
        &self,
        conversation_id: i64,
        session_id: &str,
    ) -> Result<bool> {
        let n: i64 = self.conn().query_row(
            "SELECT count(*) FROM ai_message_sessions m JOIN ai_messages a ON a.ai_message_id = m.message_id \
             WHERE a.ai_conversation_id = ?1 AND m.session_id = ?2",
            params![conversation_id, session_id],
            |r| r.get(0),
        )?;
        Ok(n > 0)
    }
}
