//! Lenh Tauri cua session phu trong Hoi AI (ADR-24, US-68).
//!
//! - Cua so Hoi AI noi chi co 5 lenh: liet ke, liet ke da gan, ap dung (them/go), xem truoc, dong y gui session.
//! - Thu hoi dong y (`ai_ses_revoke_consent`) chi o cua so main (D-4).
//! - Loi chi la MA (`ses_*`, `invalid_date`, `date_order`), khong bao gio kem noi dung ban ghi.
//! - Ngan sach va cong tat ten nguoi noi di qua `ai_save_settings` co san; khong co lenh rieng.

use super::AiState;
use rlt_ai::{AttachedSessionDto, ProviderKind, SesApplyResult, SesPreview, SessionBriefDto};
use tauri::State;

fn code<T>(r: rlt_ai::Result<T>) -> Result<T, String> {
    r.map_err(|e| e.code().to_string())
}

/// Danh sach session de chon, moi nhat truoc. `from`/`to` la ngay `YYYY-MM-DD` theo lich may (nua mo), `name` loc theo ten.
#[tauri::command]
pub async fn ai_ses_list(
    s: State<'_, AiState>,
    from: Option<String>,
    to: Option<String>,
    name: Option<String>,
    exclude_session_id: Option<String>,
) -> Result<Vec<SessionBriefDto>, String> {
    code(s.svc.ses_list(
        from.as_deref(),
        to.as_deref(),
        name.as_deref(),
        exclude_session_id.as_deref(),
    ))
}

#[tauri::command]
pub async fn ai_ses_list_attached(
    s: State<'_, AiState>,
    conversation_id: i64,
) -> Result<Vec<AttachedSessionDto>, String> {
    code(s.svc.ses_list_attached(conversation_id))
}

/// Them roi go session trong mot giao dich (toi da 3 session phu moi cuoc chat).
#[tauri::command]
pub async fn ai_ses_apply(
    s: State<'_, AiState>,
    conversation_id: i64,
    add: Vec<String>,
    remove: Vec<String>,
) -> Result<SesApplyResult, String> {
    code(s.svc.ses_apply(conversation_id, &add, &remove))
}

#[tauri::command]
pub async fn ai_ses_preview(
    s: State<'_, AiState>,
    conversation_id: i64,
    session_id: String,
) -> Result<SesPreview, String> {
    code(s.svc.ses_preview(conversation_id, &session_id))
}

/// Dong y gui noi dung session khac toi nha cung cap nay (rieng voi ban ghi, tai lieu va anh).
#[tauri::command]
pub async fn ai_ses_accept_consent(
    s: State<'_, AiState>,
    provider: ProviderKind,
) -> Result<(), String> {
    code(s.svc.accept_ses_consent(provider))
}

#[tauri::command]
pub async fn ai_ses_revoke_consent(
    s: State<'_, AiState>,
    provider: ProviderKind,
) -> Result<(), String> {
    code(s.svc.revoke_ses_consent(provider))
}
