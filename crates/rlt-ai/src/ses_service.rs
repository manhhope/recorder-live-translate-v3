//! Session khac trong Hoi AI (ADR-24, US-68): danh sach de chon, gan vao cuoc chat, xem truoc, dong y, dung ngu canh.
//!
//! Noi dung dong chu cua session phu KHONG bao gio vao nhat ky hay thong diep loi: loi chi mang MA (`AiError::Ses`).
//! Khong dong vao bang dong bo Drive/Javis.

use crate::docs::normalize_for_search;
use crate::error::{AiError, Result};
use crate::history::{self, Message, MessageSession};
use crate::provider::ProviderKind;
use crate::service::AiService;
use crate::ses_context::{self, SesInput, SesLineIn};
use crate::settings;
use rlt_store::{SesUse, SessionBrief, SessionRange, Store, MAX_AUX_SESSIONS};
use serde::Serialize;
use std::collections::HashMap;

/// So dong toi da cua mot lan xem truoc va so ky tu toi da (AC-68.14).
pub const PREVIEW_MAX_LINES: usize = 40;
pub const PREVIEW_MAX_CHARS: usize = 6000;
/// So session toi da tra ve cho bo chon (moi nhat truoc).
pub const LIST_MAX: usize = 200;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SessionBriefDto {
    pub session_id: String,
    pub title: String,
    pub started_at: String,
    pub duration_ms: Option<i64>,
    pub target_lang: String,
    pub listen_langs: String,
    pub has_text: bool,
    /// Dang ghi am: chi lay phan da chot den luc gui.
    pub live: bool,
}

impl From<&SessionBrief> for SessionBriefDto {
    fn from(b: &SessionBrief) -> Self {
        Self {
            session_id: b.session_id.clone(),
            title: b.title.clone(),
            started_at: b.started_at.clone(),
            duration_ms: b.duration_ms,
            target_lang: b.target_lang.clone(),
            listen_langs: b.listen_langs.clone(),
            has_text: b.has_text,
            live: b.recording(),
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct AttachedSessionDto {
    pub label: String,
    #[serde(flatten)]
    pub brief: SessionBriefDto,
}

/// Ket qua tung id cua `ses_apply`: `ok` hoac ma loi (`ses_missing`, `ses_empty`, `ses_self`).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SesApplyItem {
    pub session_id: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SesApplyResult {
    pub results: Vec<SesApplyItem>,
    pub attached: Vec<AttachedSessionDto>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SesPreview {
    pub session_name: String,
    pub text: String,
    pub lines_shown: usize,
    pub lines_total: usize,
}

/// Ngu canh session phu cua mot luot hoi.
#[derive(Debug, Clone, Default)]
pub(crate) struct SesContext {
    pub block: String,
    pub has: bool,
    pub valid_refs: Vec<String>,
    pub truncated: bool,
    pub uses: Vec<SesUse>,
    pub count: usize,
}

fn is_leap(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

/// `YYYY-MM-DD` that su co trong lich, nam 2000..=2100. Sai thi `invalid_date`.
fn check_date(s: &str) -> Result<()> {
    let b = s.as_bytes();
    let ok_shape = b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit());
    if !ok_shape {
        return Err(AiError::Ses("invalid_date"));
    }
    let y: i32 = s[0..4].parse().map_err(|_| AiError::Ses("invalid_date"))?;
    let m: u32 = s[5..7].parse().map_err(|_| AiError::Ses("invalid_date"))?;
    let d: u32 = s[8..10].parse().map_err(|_| AiError::Ses("invalid_date"))?;
    let dim = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(y) => 29,
        2 => 28,
        _ => return Err(AiError::Ses("invalid_date")),
    };
    if !(2000..=2100).contains(&y) || d == 0 || d > dim {
        return Err(AiError::Ses("invalid_date"));
    }
    Ok(())
}

fn clean_range(from: Option<&str>, to: Option<&str>) -> Result<SessionRange> {
    fn norm(v: Option<&str>) -> Option<&str> {
        v.map(str::trim).filter(|s| !s.is_empty())
    }
    let (from, to) = (norm(from), norm(to));
    for d in [from, to].into_iter().flatten() {
        check_date(d)?;
    }
    if let (Some(f), Some(t)) = (from, to) {
        if f > t {
            return Err(AiError::Ses("date_order"));
        }
    }
    Ok(SessionRange {
        from: from.map(str::to_string),
        to: to.map(str::to_string),
    })
}

/// Dong y gui session khac cua nha cung cap (mien loopback da tinh trong `ses_consented`).
pub(crate) fn require_ses_consent(st: &Store, kind: ProviderKind) -> Result<()> {
    let s = settings::load(st, |_| true)?;
    match s.providers.iter().find(|p| p.provider == kind) {
        Some(p) if p.ses_consented => Ok(()),
        _ => Err(AiError::Ses("ses_consent_required")),
    }
}

/// Doc cac dong chu cua mot session cho ngu canh (chi dong noi, co chu), kem nhan nguoi noi.
fn read_session_lines(st: &Store, session_id: &str) -> Result<Vec<SesLineIn>> {
    let speakers: HashMap<String, (i64, Option<String>)> = st
        .list_session_speakers(session_id)?
        .into_iter()
        .map(|s| (s.speaker_key, (s.ordinal, s.display_name)))
        .collect();
    Ok(st
        .list_caption_lines_effective(session_id)?
        .into_iter()
        .filter(|l| l.line_type == "speech")
        .filter(|l| {
            l.source_text
                .as_deref()
                .is_some_and(|t| !t.trim().is_empty())
        })
        .map(|l| {
            let sp = l.speaker_key.as_ref().and_then(|k| speakers.get(k));
            SesLineIn {
                offset_ms: l.offset_ms,
                source: l.source_text.unwrap_or_default(),
                translation: l.translated_text.filter(|t| !t.trim().is_empty()),
                speaker_ordinal: sp.map(|(o, _)| *o),
                speaker_name: sp.and_then(|(_, n)| n.clone()),
            }
        })
        .collect())
}

/// Dung ngu canh session phu cua cuoc chat `conv`. Khong co session phu -> `SesContext::default()`.
pub(crate) fn build_ses_context(
    st: &Store,
    conv: i64,
    query: &str,
    overview: bool,
    budget: usize,
    names: bool,
) -> Result<SesContext> {
    let attached = st.list_attached_sessions(conv)?;
    if attached.is_empty() {
        return Ok(SesContext::default());
    }
    let mut inputs = Vec::with_capacity(attached.len());
    for a in &attached {
        inputs.push(SesInput {
            session_id: a.brief.session_id.clone(),
            name: a.brief.title.clone(),
            started_at: a.brief.started_at.clone(),
            duration_ms: a.brief.duration_ms,
            target_lang: a.brief.target_lang.clone(),
            lines: read_session_lines(st, &a.brief.session_id)?,
        });
    }
    let built = ses_context::build(&inputs, budget, query, overview, names);
    let uses = built
        .uses
        .iter()
        .map(|u| SesUse {
            label: u.label.clone(),
            session_id: Some(u.session_id.clone()),
            session_name: u.name.clone(),
            chars_sent: u.chars_sent as i64,
            lines_used: u.lines_used as i64,
            lines_total: u.lines_total as i64,
            chunks_used: u.chunks_used as i64,
            chunks_total: u.chunks_total as i64,
        })
        .collect();
    Ok(SesContext {
        block: built.block,
        has: true,
        valid_refs: built.valid_refs,
        truncated: built.truncated,
        uses,
        count: attached.len(),
    })
}

/// Gan `sessions_used` va `ses_refs` cho cac tin tra loi.
pub(crate) fn decorate_ses_messages(st: &Store, msgs: &mut [Message]) -> Result<()> {
    for m in msgs.iter_mut().filter(|m| m.role == "assistant") {
        let Some(user_id) = m.reply_to_message_id else {
            continue;
        };
        let uses = st.list_message_sessions(user_id)?;
        if uses.is_empty() {
            continue;
        }
        let labels: Vec<String> = uses.iter().map(|u| u.label.clone()).collect();
        m.sessions_used = uses
            .into_iter()
            .map(|u| MessageSession {
                label: u.label,
                session_id: u.session_id,
                session_name: u.session_name,
                chars_sent: u.chars_sent,
                lines_used: u.lines_used,
                lines_total: u.lines_total,
                chunks_used: u.chunks_used,
                chunks_total: u.chunks_total,
            })
            .collect();
        m.ses_refs = ses_context::refs_by_label(&m.content, &labels);
    }
    Ok(())
}

impl AiService {
    /// Danh sach session de chon: moi nhat truoc, loc theo ngay (lich may, nua mo) VA ten (bo dau, khong phan biet hoa thuong).
    /// `exclude_session_id`: phien chinh cua cuoc chat, khong dua vao danh sach.
    pub fn ses_list(
        &self,
        from: Option<&str>,
        to: Option<&str>,
        name: Option<&str>,
        exclude_session_id: Option<&str>,
    ) -> Result<Vec<SessionBriefDto>> {
        let range = clean_range(from, to)?;
        let q = name
            .map(normalize_for_search)
            .filter(|s| !s.trim().is_empty());
        let st = self.db();
        let all = st.list_session_briefs(&range)?;
        Ok(all
            .iter()
            .filter(|b| Some(b.session_id.as_str()) != exclude_session_id)
            .filter(|b| match &q {
                Some(q) => normalize_for_search(&b.title).contains(q.trim()),
                None => true,
            })
            .take(LIST_MAX)
            .map(SessionBriefDto::from)
            .collect())
    }

    pub fn ses_list_attached(&self, conversation_id: i64) -> Result<Vec<AttachedSessionDto>> {
        let st = self.db();
        attached_dtos(&st, conversation_id)
    }

    /// Them roi go trong mot giao dich. Tung id hong (khong co, rong, chinh phien nay) bi tu choi rieng; vuot tran 3 hoac
    /// thieu dong y thi tu choi ca lot (AC-68.35).
    pub fn ses_apply(
        &self,
        conversation_id: i64,
        add: &[String],
        remove: &[String],
    ) -> Result<SesApplyResult> {
        let st = self.db();
        let conv = history::get_conversation(&st, conversation_id)?
            .ok_or_else(|| AiError::InvalidInput("conversation_not_found".into()))?;
        if !add.is_empty() {
            if let Some(kind) = ProviderKind::parse(&conv.provider) {
                require_ses_consent(&st, kind)?;
            }
        }
        let current: Vec<String> = st
            .list_attached_sessions(conversation_id)?
            .into_iter()
            .map(|a| a.brief.session_id)
            .collect();
        let (results, valid) = validate_adds(&st, &conv.session_id, add)?;
        let mut after: Vec<&String> = current.iter().filter(|c| !remove.contains(c)).collect();
        for v in &valid {
            if !after.contains(&v) {
                after.push(v);
            }
        }
        if after.len() as i64 > MAX_AUX_SESSIONS {
            return Err(AiError::Ses("ses_limit_reached"));
        }
        st.apply_conversation_sessions(conversation_id, &valid, remove)?;
        Ok(SesApplyResult {
            results,
            attached: attached_dtos(&st, conversation_id)?,
        })
    }

    /// Xem truoc mot session phu: chi voi session dang gan hoac da dung trong cuoc chat nay (AC-68.14).
    pub fn ses_preview(&self, conversation_id: i64, session_id: &str) -> Result<SesPreview> {
        let st = self.db();
        let attached = st
            .list_attached_sessions(conversation_id)?
            .iter()
            .any(|a| a.brief.session_id == session_id);
        if !attached && !st.session_used_in_conversation(conversation_id, session_id)? {
            return Err(AiError::Ses("ses_missing"));
        }
        let brief = st
            .session_brief(session_id)?
            .ok_or(AiError::Ses("ses_missing"))?;
        let lines = read_session_lines(&st, session_id)?;
        let total = lines.len();
        let mut text = String::new();
        let mut shown = 0usize;
        for l in lines.iter().take(PREVIEW_MAX_LINES) {
            let mut row = format!("[{}] {}", ses_context::clock(l.offset_ms), l.source);
            if let Some(t) = &l.translation {
                row.push_str(&format!("\n    -> {t}"));
            }
            if text.chars().count() + row.chars().count() + 1 > PREVIEW_MAX_CHARS && shown > 0 {
                break;
            }
            if shown > 0 {
                text.push('\n');
            }
            text.push_str(&row);
            shown += 1;
        }
        let text: String = text.chars().take(PREVIEW_MAX_CHARS).collect();
        Ok(SesPreview {
            session_name: ses_context::snapshot_name(&brief.title),
            text,
            lines_shown: shown,
            lines_total: total,
        })
    }

    /// Xoa mot phien ngay trong kho cua dich vu. Chi de test: ung dung xoa phien qua duong rieng.
    #[doc(hidden)]
    pub fn delete_session_for_tests(&self, id: &str) -> Result<bool> {
        Ok(self.db().delete_session(id)?)
    }

    pub fn accept_ses_consent(&self, kind: ProviderKind) -> Result<()> {
        settings::accept_ses_consent(&self.db(), kind)
    }

    pub fn revoke_ses_consent(&self, kind: ProviderKind) -> Result<()> {
        settings::revoke_ses_consent(&self.db(), kind)
    }

    /// Gan session phu truoc khi hoi (ADR-24): kiem tung id, kiem dong y neu co session nao se duoc gui.
    /// Loi tra `Err` va khong ghi gi them ngoai phan da gan thanh cong trong cung giao dich.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn prepare_ses(
        &self,
        st: &Store,
        kind: ProviderKind,
        conv: i64,
        main_session: &str,
        attach: &[String],
        query: &str,
        chip: bool,
        configured_budget: i64,
        names: bool,
    ) -> Result<SesContext> {
        if !attach.is_empty() {
            let (results, valid) = validate_adds(st, main_session, attach)?;
            if let Some(bad) = results.iter().find(|r| r.status != "ok") {
                return Err(AiError::Ses(code_of(&bad.status)));
            }
            let current = st.count_attached_sessions(conv)?;
            let fresh = valid
                .iter()
                .filter(|v| {
                    !st.list_attached_sessions(conv)
                        .map(|a| a.iter().any(|x| &x.brief.session_id == *v))
                        .unwrap_or(false)
                })
                .count() as i64;
            if current + fresh > MAX_AUX_SESSIONS {
                return Err(AiError::Ses("ses_limit_reached"));
            }
            require_ses_consent(st, kind)?;
            st.apply_conversation_sessions(conv, &valid, &[])?;
        }
        if st.count_attached_sessions(conv)? == 0 {
            return Ok(SesContext::default());
        }
        require_ses_consent(st, kind)?;
        let budget = ses_context::ses_budget(kind == ProviderKind::Ollama, configured_budget);
        build_ses_context(st, conv, query, chip, budget, names)
    }

    pub(crate) fn record_ses_use(&self, st: &Store, user_id: i64, sc: &SesContext) -> Result<()> {
        st.replace_message_sessions(user_id, &sc.uses)?;
        Ok(())
    }
}

fn code_of(status: &str) -> &'static str {
    match status {
        "ses_self" => "ses_self",
        "ses_empty" => "ses_empty",
        _ => "ses_missing",
    }
}

fn attached_dtos(st: &Store, conversation_id: i64) -> Result<Vec<AttachedSessionDto>> {
    Ok(st
        .list_attached_sessions(conversation_id)?
        .iter()
        .map(|a| AttachedSessionDto {
            label: a.label.clone(),
            brief: SessionBriefDto::from(&a.brief),
        })
        .collect())
}

/// Kiem tung id (`ses_self`, `ses_missing`, `ses_empty`); tra ket qua va danh sach id hop le (khong trung).
fn validate_adds(
    st: &Store,
    main_session: &str,
    add: &[String],
) -> Result<(Vec<SesApplyItem>, Vec<String>)> {
    let mut results = Vec::with_capacity(add.len());
    let mut valid: Vec<String> = Vec::new();
    for id in add {
        let status = if id == main_session {
            "ses_self"
        } else {
            match st.session_brief(id)? {
                None => "ses_missing",
                Some(b) if !b.has_text => "ses_empty",
                Some(_) => "ok",
            }
        };
        if status == "ok" && !valid.contains(id) {
            valid.push(id.clone());
        }
        results.push(SesApplyItem {
            session_id: id.clone(),
            status: status.to_string(),
        });
    }
    Ok((results, valid))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_validated_strictly() {
        assert!(check_date("2026-02-28").is_ok());
        assert!(check_date("2028-02-29").is_ok());
        for bad in [
            "2026-02-29",
            "2026-13-01",
            "2026-00-10",
            "2026-1-01",
            "1999-12-31",
            "2101-01-01",
            "2026-04-31",
            "abcd-ef-gh",
            "2026-04-3 ",
        ] {
            assert_eq!(check_date(bad), Err(AiError::Ses("invalid_date")), "{bad}");
        }
    }

    #[test]
    fn range_order_and_blank_handling() {
        assert!(clean_range(None, None).unwrap().from.is_none());
        assert!(clean_range(Some(" "), Some("2026-05-01"))
            .unwrap()
            .from
            .is_none());
        assert_eq!(
            clean_range(Some("2026-05-02"), Some("2026-05-01")),
            Err(AiError::Ses("date_order"))
        );
        assert!(clean_range(Some("2026-05-01"), Some("2026-05-01")).is_ok());
    }
}
