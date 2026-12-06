//! Bien ban hop thanh pham (N-2, US-120). Bang `session_minutes` nam trong `schema-v3.sql` (V22).
//! Kho chi giu CHUOI JSON; cau truc va kiem co hoc nam o `rlt-features::minutes`. Noi dung la du lieu NHAY CAM:
//! `Debug` che noi dung, va khong bao gio dua vao nhat ky.

use crate::error::Result;
use crate::store::Store;
use rusqlite::{params, OptionalExtension};
use std::fmt;

#[derive(Clone, PartialEq, Eq)]
pub struct MinutesRow {
    pub session_id: String,
    /// `en` hoac `pt-PT`.
    pub lang: String,
    /// Ban dang sua.
    pub doc_json: String,
    /// Ban AI goc, khong bao gio doi sau khi tao (AC-120.2). `None` khi soan tay (AC-120.5).
    pub ai_json: Option<String>,
    /// Dung MOT ban truoc (AC-120.3).
    pub prev_json: Option<String>,
    pub provider: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl fmt::Debug for MinutesRow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MinutesRow")
            .field("session_id", &self.session_id)
            .field("lang", &self.lang)
            .field("doc", &format_args!("<{} byte>", self.doc_json.len()))
            .field("has_ai", &self.ai_json.is_some())
            .field("has_prev", &self.prev_json.is_some())
            .field("provider", &self.provider)
            .finish()
    }
}

const NOW: &str = "strftime('%Y-%m-%dT%H:%M:%fZ','now')";

impl Store {
    pub fn get_minutes(&self, session_id: &str, lang: &str) -> Result<Option<MinutesRow>> {
        Ok(self
            .conn()
            .query_row(
                "SELECT session_id, lang, doc_json, ai_json, prev_json, provider, created_at, updated_at
                 FROM session_minutes WHERE session_id = ?1 AND lang = ?2",
                params![session_id, lang],
                |r| {
                    Ok(MinutesRow {
                        session_id: r.get(0)?,
                        lang: r.get(1)?,
                        doc_json: r.get(2)?,
                        ai_json: r.get(3)?,
                        prev_json: r.get(4)?,
                        provider: r.get(5)?,
                        created_at: r.get(6)?,
                        updated_at: r.get(7)?,
                    })
                },
            )
            .optional()?)
    }

    /// Cac ngon ngu da co bien ban cua phien (`en` truoc `pt-PT`).
    pub fn list_minutes_langs(&self, session_id: &str) -> Result<Vec<String>> {
        let mut st = self
            .conn()
            .prepare("SELECT lang FROM session_minutes WHERE session_id = ?1 ORDER BY lang")?;
        let rows = st.query_map([session_id], |r| r.get::<_, String>(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Ma cac phien da co it nhat mot bien ban (de doi nhan nut o man Phien, AC-127.1).
    pub fn sessions_with_minutes(&self) -> Result<Vec<String>> {
        let mut st = self
            .conn()
            .prepare("SELECT DISTINCT session_id FROM session_minutes ORDER BY session_id")?;
        let rows = st.query_map([], |r| r.get::<_, String>(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Tao hoac tao lai. Neu da co hang thi ban dang sua cu thanh DUNG MOT `prev_json` (ban prev cu hon bi bo),
    /// khong bao gio ghi de im lang (AC-120.3). `ai_json` mac dinh la chinh `doc_json` luc tao.
    pub fn put_minutes_draft(
        &self,
        session_id: &str,
        lang: &str,
        doc_json: &str,
        ai_json: Option<&str>,
        provider: Option<&str>,
    ) -> Result<()> {
        let tx = self.conn().unchecked_transaction()?;
        let old: Option<String> = tx
            .query_row(
                "SELECT doc_json FROM session_minutes WHERE session_id = ?1 AND lang = ?2",
                params![session_id, lang],
                |r| r.get(0),
            )
            .optional()?;
        match old {
            None => {
                tx.execute(
                    &format!(
                        "INSERT INTO session_minutes (session_id, lang, doc_json, ai_json, prev_json, provider, created_at, updated_at)
                         VALUES (?1, ?2, ?3, ?4, NULL, ?5, {NOW}, {NOW})"
                    ),
                    params![session_id, lang, doc_json, ai_json, provider],
                )?;
            }
            Some(prev) => {
                tx.execute(
                    &format!(
                        "UPDATE session_minutes SET doc_json = ?3, ai_json = ?4, prev_json = ?5, provider = ?6, updated_at = {NOW}
                         WHERE session_id = ?1 AND lang = ?2"
                    ),
                    params![session_id, lang, doc_json, ai_json, prev, provider],
                )?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Tu luu khi nguoi dung sua: chi doi `doc_json`. `ai_json` va `prev_json` khong bao gio bi dong toi.
    /// `false` neu chua co bien ban.
    pub fn save_minutes(&self, session_id: &str, lang: &str, doc_json: &str) -> Result<bool> {
        let n = self.conn().execute(
            &format!(
                "UPDATE session_minutes SET doc_json = ?3, updated_at = {NOW} WHERE session_id = ?1 AND lang = ?2"
            ),
            params![session_id, lang, doc_json],
        )?;
        Ok(n > 0)
    }

    /// "Repor versao da IA" (AC-120.2): doc = ban AI goc; ban dang sua cu thanh `prev_json`.
    /// Tra ve `doc_json` moi, hoac `None` khi khong co hang hay khong co ban AI goc (soan tay).
    pub fn restore_minutes_ai(&self, session_id: &str, lang: &str) -> Result<Option<String>> {
        let Some(row) = self.get_minutes(session_id, lang)? else {
            return Ok(None);
        };
        let Some(ai) = row.ai_json else {
            return Ok(None);
        };
        self.conn().execute(
            &format!(
                "UPDATE session_minutes SET doc_json = ?3, prev_json = ?4, updated_at = {NOW} WHERE session_id = ?1 AND lang = ?2"
            ),
            params![session_id, lang, ai, row.doc_json],
        )?;
        Ok(Some(ai))
    }

    /// "Repor versao anterior" (AC-120.3): doi cho `doc_json` va `prev_json` (bam hai lan thi quay lai).
    pub fn restore_minutes_prev(&self, session_id: &str, lang: &str) -> Result<Option<String>> {
        let Some(row) = self.get_minutes(session_id, lang)? else {
            return Ok(None);
        };
        let Some(prev) = row.prev_json else {
            return Ok(None);
        };
        self.conn().execute(
            &format!(
                "UPDATE session_minutes SET doc_json = ?3, prev_json = ?4, updated_at = {NOW} WHERE session_id = ?1 AND lang = ?2"
            ),
            params![session_id, lang, prev, row.doc_json],
        )?;
        Ok(Some(prev))
    }

    pub fn delete_minutes(&self, session_id: &str, lang: &str) -> Result<bool> {
        Ok(self.conn().execute(
            "DELETE FROM session_minutes WHERE session_id = ?1 AND lang = ?2",
            params![session_id, lang],
        )? > 0)
    }
}
