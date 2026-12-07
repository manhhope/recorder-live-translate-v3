//! N-2: hai lenh AI cua bien ban hop (US-120, US-126). Soan ban nhap va dich. Dung chung nha cung cap va dong y
//! voi tom tat (`ai_summarize`); huy bang `ai_cancel`. Loi tra ra chi la ma ngan (`minutes_parse`, `consent_required`...).
//! Khong lenh nao ghi noi dung bien ban vao nhat ky (AC-120.8).

use super::AiState;
use crate::session::minutes_api::{self, MinutesOut};
use crate::session::SessionState;
use rlt_ai::summary::{SummaryPlan, SummaryProgress};
use rlt_ai::ProviderKind;
use serde::Serialize;
use tauri::ipc::Channel;
use tauri::State;

fn code<T>(r: rlt_ai::Result<T>) -> Result<T, String> {
    r.map_err(|e| e.code().to_string())
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MinutesDraftOut {
    /// "completed" | "failed" | "cancelled". Chi `completed` moi co `minutes`; loi hay huy thi khong luu gi (AC-120.6).
    pub status: String,
    pub error_code: Option<String>,
    pub failed_at: Option<usize>,
    pub plan: SummaryPlan,
    pub minutes: Option<MinutesOut>,
}

/// Soan ban nhap (US-120), kiem co hoc, luu, tra ve. Ban dang sua cu (neu co) thanh mot "ban truoc".
#[tauri::command]
pub async fn ai_minutes_draft(
    ai: State<'_, AiState>,
    sess: State<'_, SessionState>,
    session_id: String,
    lang: String,
    provider: Option<ProviderKind>,
    on_progress: Channel<SummaryProgress>,
) -> Result<MinutesDraftOut, String> {
    let svc = ai.svc.clone();
    let cancel = ai.begin();
    let mut sink = move |p: SummaryProgress| {
        let _ = on_progress.send(p);
    };
    let (out, kind) = code(
        svc.draft_minutes(&session_id, provider, &lang, &cancel, &mut sink)
            .await,
    )?;
    let minutes = match (&out.status[..], &out.draft) {
        ("completed", Some(d)) => {
            let g = sess.svc.store.lock().unwrap_or_else(|e| e.into_inner());
            Some(minutes_api::store_draft(
                &g,
                &session_id,
                &lang,
                d,
                kind.as_str(),
            )?)
        }
        _ => None,
    };
    Ok(MinutesDraftOut {
        status: out.status,
        error_code: out.error_code,
        failed_at: out.failed_at,
        plan: out.plan,
        minutes,
    })
}

/// Dich bien ban sang ngon ngu con lai (AC-126.3): chi gui van ban, nguoi/han/moc giu nguyen, luu thanh bien ban thu hai.
#[tauri::command]
pub async fn ai_minutes_translate(
    ai: State<'_, AiState>,
    sess: State<'_, SessionState>,
    session_id: String,
    from_lang: String,
    provider: Option<ProviderKind>,
) -> Result<MinutesOut, String> {
    let to_lang = match from_lang.as_str() {
        "en" => "pt-PT",
        "pt-PT" => "en",
        _ => return Err("minutes_lang_invalid".into()),
    };
    let doc = {
        let g = sess.svc.store.lock().unwrap_or_else(|e| e.into_inner());
        minutes_api::get(&g, &session_id, &from_lang)?
            .ok_or("not_found")?
            .doc
    };
    let texts = minutes_api::texts_to_translate(&doc);
    if texts.is_empty() {
        return Err("minutes_empty".into());
    }
    let svc = ai.svc.clone();
    let cancel = ai.begin();
    let (out, kind) = code(
        svc.translate_minutes(provider, to_lang, &texts, &cancel)
            .await,
    )?;
    let translated = minutes_api::apply_translation(&doc, &out)?;
    let g = sess.svc.store.lock().unwrap_or_else(|e| e.into_inner());
    minutes_api::store_translation(&g, &session_id, to_lang, &translated, kind.as_str())
}
