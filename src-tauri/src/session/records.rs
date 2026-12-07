//! Lenh doc/ghi bien ban (M3): danh sach phien, chi tiet, tim, xuat, thuat ngu, highlight, Usage Logs, Drive,
//! nhap DB .NET, cai dat ghi. Khong phu thuoc Tauri; moi ham nhan `&Store`. Loi la ma chuoi on dinh.

use rlt_features::drive::{self, DriveClient, Sleeper, SyncOutcome};
use rlt_features::drive_google::GoogleDrive;
use rlt_features::export::{export_session_opts, ExportFormat, Labels};
use rlt_features::{glossary, highlights, import_dotnet, search, usage, FeatureError};
use rlt_store::Store;
use serde::{Deserialize, Serialize};
use std::path::Path;

pub type Res<T> = Result<T, String>;

pub fn err(e: FeatureError) -> String {
    match e {
        FeatureError::Invalid(c) => c.to_string(),
        FeatureError::Duplicate(_) => "duplicate".into(),
        FeatureError::NotFound(_) => "not_found".into(),
        FeatureError::Import(m) => {
            // Ma on dinh dau tien (vd `target_not_empty`); chi tiet khong lo ra UI.
            if m.starts_with("target_not_empty")
                || m.starts_with("dotnet_db_not_found")
                || m.starts_with("dotnet_user_version")
            {
                m.split(':').next().unwrap_or("import_failed").to_string()
            } else {
                "import_failed".into()
            }
        }
        _ => "store_error".into(),
    }
}

fn se(_: rlt_store::StoreError) -> String {
    "store_error".into()
}

// ---------------------------------------------------------------- phien

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionRow {
    pub session_id: String,
    pub title: String,
    pub started_at: String,
    pub duration_ms: Option<i64>,
    pub status: String,
    pub audio_source_mode: String,
    pub target_lang: String,
    pub lines: i64,
    /// So anh chup vung DA dinh kem (cung nguon voi ban xuat Word).
    pub attached_images: i64,
    pub sync_status: String,
    /// Phien nay co bat nhan nguoi noi luc mo (ADR-20).
    pub speaker_labels: bool,
}

fn sync_of(store: &Store, id: &str) -> String {
    drive::sync_status(store, id)
        .map(|(s, _)| s)
        .unwrap_or_else(|_| "not_connected".into())
}

pub fn list_sessions(store: &Store, limit: i64, offset: i64) -> Res<Vec<SessionRow>> {
    let rows = store
        .list_sessions(limit.clamp(1, 500), offset.max(0))
        .map_err(se)?;
    let images = store.attached_capture_counts().map_err(se)?; // MOT truy van gop COUNT ... GROUP BY session_id
    rows.into_iter()
        .map(|s| {
            Ok(SessionRow {
                lines: store.count_caption_lines(&s.session_id).map_err(se)?,
                attached_images: images.get(&s.session_id).copied().unwrap_or(0),
                sync_status: sync_of(store, &s.session_id),
                session_id: s.session_id,
                title: s.title,
                started_at: s.started_at,
                duration_ms: s.duration_ms,
                status: s.status,
                audio_source_mode: s.audio_source_mode,
                target_lang: s.target_lang,
                speaker_labels: s.speaker_labels,
            })
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LineRow {
    pub caption_line_id: i64,
    pub seq: i64,
    pub line_type: String,
    pub source: String,
    pub offset_ms: i64,
    pub source_lang: Option<String>,
    pub source_text: Option<String>,
    pub translated_text: Option<String>,
    /// Khoa nguoi noi HIEU LUC (nhan tay > nhan goc, theo chuoi gop; N-3).
    pub speaker_key: Option<String>,
    /// Khoa goc Soniox gan cho dong (khong doi khi sua tay).
    pub raw_speaker_key: Option<String>,
    /// Dong da duoc nguoi dung sua tay (hien dau "da sua", khong bao gio hien dau "doan").
    pub speaker_edited: bool,
    /// Co "doan" nhan (bit 1 ngan, 2 ke thua, 4 thieu so); 0 khi da sua tay hoac chac chan.
    pub speaker_guess: u8,
    pub highlighted: bool,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionDetail {
    pub session: SessionRow,
    pub lines: Vec<LineRow>,
    pub sync_last_at: Option<String>,
    /// Nguoi noi cua phien theo thu tu xuat hien (rong khi phien khong bat nhan).
    pub speakers: Vec<SpeakerRow>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SpeakerRow {
    pub speaker_key: String,
    pub stream_tag: String,
    pub ordinal: i64,
    /// Ten do chu nhap (du lieu ca nhan); `None` = hien `Speaker N`.
    pub display_name: Option<String>,
    /// Nhan nay dang duoc gop vao nhan khac (N-3); `None` = dung rieng.
    pub merged_into_key: Option<String>,
}

pub fn list_speakers(store: &Store, session_id: &str) -> Res<Vec<SpeakerRow>> {
    Ok(store
        .list_session_speakers(session_id)
        .map_err(se)?
        .into_iter()
        .map(|s| SpeakerRow {
            speaker_key: s.speaker_key,
            stream_tag: s.stream_tag,
            ordinal: s.ordinal,
            display_name: s.display_name,
            merged_into_key: s.merged_into_key,
        })
        .collect())
}

/// Gia tri nhan tay truoc khi sua cua mot dong, de hoan tac (AC-N3-04.3).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LinePrevSpeaker {
    pub caption_line_id: i64,
    pub speaker_key_manual: Option<String>,
}

/// Phu nhan hieu luc (tay > goc, theo chuoi gop) len cac dong dang hien cua phien dang ghi. Dong hien thi co the gom
/// nhieu cau: lay nhan cua cau dau, dong coi la "da sua" neu cau nao bi sua; dong da sua bo dau "doan".
pub fn overlay_live_speakers(store: &Store, session_id: &str, lines: &mut [super::service::LineDto]) {
    let (Ok(eff), Ok(raw)) = (
        store.list_caption_lines_effective(session_id),
        store.list_caption_lines(session_id),
    ) else {
        return;
    };
    let eff: std::collections::HashMap<i64, Option<String>> =
        eff.into_iter().map(|l| (l.caption_line_id, l.speaker_key)).collect();
    let edited: std::collections::HashSet<i64> = raw
        .iter()
        .filter(|l| l.speaker_key_manual.is_some())
        .map(|l| l.caption_line_id)
        .collect();
    for l in lines {
        let ids: Vec<i64> = if l.fragment_ids.is_empty() { vec![l.caption_line_id] } else { l.fragment_ids.clone() };
        if let Some(k) = ids.first().and_then(|i| eff.get(i)) {
            if k.is_some() {
                l.speaker_key = k.clone();
            }
        }
        if ids.iter().any(|i| edited.contains(i)) {
            l.speaker_edited = true;
            l.speaker_guess = 0;
        }
    }
}

/// Cap nhan co the gop (goi y, AC-N3-05.3).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MergeSuggestion {
    pub from_key: String,
    pub into_key: String,
}

/// Bo dem cuc bo: chi la so (AC-N3-04.8, AC-N3-07.6).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SpeakerCountersDto {
    pub labeled_lines: i64,
    pub edited_lines: i64,
    pub speakers: i64,
    pub merged: i64,
}

fn speaker_err(e: rlt_store::StoreError) -> String {
    match e {
        rlt_store::StoreError::Speaker(code) => code.to_string(),
        rlt_store::StoreError::NotFound(_) => "not_found".into(),
        _ => "store_error".into(),
    }
}

/// Dong lien sau co cung khoa goc (goi y "cac dong sau cua nguoi nay", AC-N3-04.4).
pub fn following_line_ids(store: &Store, session_id: &str, line_id: i64) -> Res<Vec<i64>> {
    store
        .following_same_speaker_ids(session_id, line_id)
        .map_err(se)
}

/// Dat (hoac xoa, `None`) nhan tay cho cac dong. Khoa phai la nguoi noi cua chinh phien nay.
pub fn fix_line_speakers(
    store: &Store,
    session_id: &str,
    line_ids: &[i64],
    speaker_key: Option<&str>,
) -> Res<Vec<LinePrevSpeaker>> {
    let changes: Vec<(i64, Option<String>)> = line_ids
        .iter()
        .map(|id| (*id, speaker_key.map(str::to_string)))
        .collect();
    Ok(store
        .apply_manual_speakers(session_id, &changes)
        .map_err(speaker_err)?
        .into_iter()
        .map(|(caption_line_id, speaker_key_manual)| LinePrevSpeaker {
            caption_line_id,
            speaker_key_manual,
        })
        .collect())
}

/// Hoan tac mot lan sua: tra lai tung gia tri cu cua tung dong.
pub fn restore_line_speakers(
    store: &Store,
    session_id: &str,
    prev: &[LinePrevSpeaker],
) -> Res<()> {
    let changes: Vec<(i64, Option<String>)> = prev
        .iter()
        .map(|p| (p.caption_line_id, p.speaker_key_manual.clone()))
        .collect();
    store
        .apply_manual_speakers(session_id, &changes)
        .map(|_| ())
        .map_err(speaker_err)
}

pub fn create_speaker(store: &Store, session_id: &str) -> Res<String> {
    store.create_manual_speaker(session_id).map_err(speaker_err)
}

pub fn merge_speakers(store: &Store, session_id: &str, from: &str, into: &str) -> Res<()> {
    store
        .merge_speaker(session_id, from, into)
        .map_err(speaker_err)
}

pub fn unmerge_speaker(store: &Store, session_id: &str, key: &str) -> Res<()> {
    store.unmerge_speaker(session_id, key).map_err(speaker_err)
}

pub fn decline_merge(store: &Store, session_id: &str, a: &str, b: &str) -> Res<()> {
    store
        .decline_speaker_merge(session_id, a, b)
        .map_err(speaker_err)
}

pub fn merge_suggestions(store: &Store, session_id: &str) -> Res<Vec<MergeSuggestion>> {
    Ok(store
        .suggest_speaker_merges(session_id)
        .map_err(speaker_err)?
        .into_iter()
        .map(|(from_key, into_key)| MergeSuggestion { from_key, into_key })
        .collect())
}

pub fn speaker_counters(store: &Store, session_id: &str) -> Res<SpeakerCountersDto> {
    let c = store.speaker_counters(session_id).map_err(se)?;
    Ok(SpeakerCountersDto {
        labeled_lines: c.labeled_lines,
        edited_lines: c.edited_lines,
        speakers: c.speakers,
        merged: c.merged,
    })
}

/// Co hien thong bao nang cap khong (chi khi hang so mac dinh bat, may dang tat, chua xem; hien tai luon false).
pub fn speaker_notice_pending(store: &Store) -> Res<bool> {
    store
        .speaker_notice_pending(rlt_store::SPEAKER_LABELS_DEFAULT_ON)
        .map_err(se)
}

pub fn speaker_notice_mark_seen(store: &Store) -> Res<()> {
    store.set_speaker_notice_seen(true).map_err(se)
}

/// Doi ten nguoi noi. Chuoi rong sau khi cat khoang trang = xoa ten (ve `Speaker N`); toi da 24 ky tu (thiet ke SP-09),
/// khong trung ten nguoi khac trong cung phien (khong phan biet hoa thuong, SP-10).
pub fn rename_speaker(
    store: &Store,
    session_id: &str,
    speaker_key: &str,
    display_name: &str,
) -> Res<()> {
    let name = display_name
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if name.chars().count() > 24 || name.chars().any(char::is_control) {
        return Err("speaker_name_invalid".into());
    }
    if !name.is_empty() {
        let dup = store
            .list_session_speakers(session_id)
            .map_err(se)?
            .iter()
            .any(|x| {
                x.speaker_key != speaker_key
                    && x.display_name
                        .as_deref()
                        .is_some_and(|n| n.to_lowercase() == name.to_lowercase())
            });
        if dup {
            return Err("speaker_name_duplicate".into());
        }
    }
    store
        .rename_session_speaker(session_id, speaker_key, Some(name.as_str()))
        .map_err(|e| {
            if matches!(e, rlt_store::StoreError::NotFound(_)) {
                "not_found".to_string()
            } else {
                "store_error".to_string()
            }
        })
}

pub fn get_session(store: &Store, id: &str) -> Res<SessionDetail> {
    let s = store.get_session(id).map_err(se)?.ok_or("not_found")?;
    let marks: std::collections::HashMap<i64, Option<String>> = store
        .list_highlights(id)
        .map_err(se)?
        .into_iter()
        .filter_map(|h| h.caption_line_id.map(|l| (l, h.note)))
        .collect();
    let resolver = store.speaker_resolver(id).map_err(se)?;
    let lines = store
        .list_caption_lines(id)
        .map_err(se)?
        .into_iter()
        .map(|l| LineRow {
            speaker_key: resolver.effective_line(&l),
            speaker_edited: l.speaker_key_manual.is_some(),
            speaker_guess: if rlt_store::line_is_guess(&l) { l.speaker_guess } else { 0 },
            raw_speaker_key: l.speaker_key.clone(),
            highlighted: marks.contains_key(&l.caption_line_id),
            note: marks.get(&l.caption_line_id).cloned().flatten(),
            caption_line_id: l.caption_line_id,
            seq: l.seq,
            line_type: l.line_type,
            source: l.source,
            offset_ms: l.offset_ms,
            source_lang: l.source_lang,
            source_text: l.source_text,
            translated_text: l.translated_text,
        })
        .collect::<Vec<_>>();
    let (sync_status, sync_last_at) =
        drive::sync_status(store, id).unwrap_or(("not_connected".into(), None));
    Ok(SessionDetail {
        session: SessionRow {
            lines: lines.len() as i64,
            attached_images: store.count_attached_captures(id).map_err(se)?,
            sync_status,
            session_id: s.session_id,
            title: s.title,
            started_at: s.started_at,
            duration_ms: s.duration_ms,
            status: s.status,
            audio_source_mode: s.audio_source_mode,
            target_lang: s.target_lang,
            speaker_labels: s.speaker_labels,
        },
        lines,
        sync_last_at,
        speakers: list_speakers(store, id)?,
    })
}

pub fn rename_session(store: &Store, id: &str, title: &str) -> Res<()> {
    let t = title.trim();
    if t.is_empty() || t.chars().count() > 200 {
        return Err("title_invalid".into());
    }
    store.rename_session(id, t).map_err(se)
}

pub fn delete_session(store: &Store, id: &str) -> Res<bool> {
    store.delete_session(id).map_err(se)
}

// ---------------------------------------------------------------- tim kiem

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HitRow {
    pub caption_line_id: i64,
    pub session_id: String,
    pub offset_ms: i64,
    pub snippet: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NoteRow {
    pub session_id: String,
    pub caption_line_id: Option<i64>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SearchOut {
    pub lines: Vec<HitRow>,
    pub notes: Vec<NoteRow>,
    pub terms: Vec<TermRow>,
}

pub fn search(store: &Store, query: &str, session_id: Option<&str>, limit: i64) -> Res<SearchOut> {
    let r = search::search_all(store, query, session_id, limit.clamp(1, 200)).map_err(err)?;
    Ok(SearchOut {
        lines: r
            .lines
            .into_iter()
            .map(|h| HitRow {
                caption_line_id: h.caption_line_id,
                session_id: h.session_id,
                offset_ms: h.offset_ms,
                snippet: h.snippet,
            })
            .collect(),
        notes: r
            .notes
            .into_iter()
            .map(|h| NoteRow {
                session_id: h.session_id,
                caption_line_id: h.caption_line_id,
                note: h.note,
            })
            .collect(),
        terms: r.terms.into_iter().map(TermRow::from).collect(),
    })
}

// ---------------------------------------------------------------- xuat

pub fn parse_format(f: &str) -> Res<ExportFormat> {
    match f {
        "md" => Ok(ExportFormat::Markdown),
        "txt" => Ok(ExportFormat::Txt),
        "srt" => Ok(ExportFormat::Srt),
        "docx" => Ok(ExportFormat::Docx),
        _ => Err("format_invalid".into()),
    }
}

/// Nhãn bản xuất chỉ có en và pt-PT; giao diện vi dùng nhãn en (chưa có bản vi, xem docs/chon-ngon-ngu-co-bao-cao.md).
pub fn labels(lang: &str) -> Labels {
    if lang == "en" || lang == "vi" {
        Labels::en()
    } else {
        Labels::pt_pt()
    }
}

pub fn parse_content(c: &str) -> Res<rlt_features::export::ContentMode> {
    rlt_features::export::ContentMode::parse(c).ok_or_else(|| "content_invalid".to_string())
}

/// Gioi han ten file: <= 120 ky tu va <= 200 byte phan ten (chua cho duoi, " (n)" va file tam de ca ten <= 255 byte).
const NAME_MAX_CHARS: usize = 120;
const NAME_MAX_BYTES: usize = 200;

pub fn safe_name(title: &str) -> String {
    let safe: String = title
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == ' ' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let mut cut = String::new();
    for c in safe.trim().chars() {
        if cut.chars().count() >= NAME_MAX_CHARS || cut.len() + c.len_utf8() > NAME_MAX_BYTES {
            break;
        }
        cut.push(c);
    }
    let t = cut.trim();
    if t.is_empty() {
        return "session".into();
    }
    // Ten dành riêng cua Windows (CON, NUL, COM1...): them gach duoi de mo duoc tren moi may.
    let up = t.to_uppercase();
    let digit = |p: &str| {
        up.strip_prefix(p)
            .is_some_and(|r| r.len() == 1 && r.as_bytes()[0].is_ascii_digit() && r != "0")
    };
    if ["CON", "PRN", "AUX", "NUL"].contains(&up.as_str()) || digit("COM") || digit("LPT") {
        return format!("_{t}");
    }
    t.to_string()
}

/// Xuat ra byte (van ban UTF-8 hoac goi .docx) + so anh docx khong doc duoc (ma `export_image_missing` o UI khi > 0).
/// `data_dir` chi can cho docx (doc anh da dinh kem).
#[allow(clippy::too_many_arguments)]
pub fn export_bytes(
    store: &Store,
    id: &str,
    format: &str,
    content: &str,
    ui_lang: &str,
    with_speakers: bool,
    speaker_note: bool,
    data_dir: &std::path::Path,
) -> Res<(String, Vec<u8>, usize)> {
    let fmt = parse_format(format)?;
    let mode = parse_content(content)?;
    let s = store.get_session(id).map_err(se)?.ok_or("not_found")?;
    let lb = labels(ui_lang).with_speaker_note(speaker_note);
    let (bytes, missing) = if fmt == ExportFormat::Docx {
        rlt_features::docx::export_docx_opts(store, id, &lb, mode, data_dir, with_speakers)
            .map_err(err)?
    } else {
        (
            export_session_opts(store, id, fmt, &lb, mode, with_speakers)
                .map_err(err)?
                .into_bytes(),
            0,
        )
    };
    Ok((
        format!("{}.{}", safe_name(&s.title), fmt.extension()),
        bytes,
        missing,
    ))
}

// ---------------------------------------------------------------- highlight

pub fn toggle_highlight(
    store: &Store,
    session_id: &str,
    line_id: i64,
    note: Option<&str>,
) -> Res<bool> {
    highlights::toggle_line(store, session_id, line_id, note).map_err(err)
}

// ---------------------------------------------------------------- thuat ngu

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TermRow {
    pub id: i64,
    pub term_source: String,
    pub term_target: Option<String>,
    pub keep_original: bool,
    pub source_lang: String,
    pub target_lang: String,
}

impl From<glossary::GlossaryTerm> for TermRow {
    fn from(t: glossary::GlossaryTerm) -> Self {
        Self {
            id: t.glossary_term_id,
            term_source: t.term_source,
            term_target: t.term_target,
            keep_original: t.is_keep_original,
            source_lang: t.source_lang,
            target_lang: t.target_lang,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TermInput {
    pub term_source: String,
    pub term_target: Option<String>,
    #[serde(default)]
    pub keep_original: bool,
    pub source_lang: String,
    pub target_lang: String,
}

pub fn list_terms(store: &Store) -> Res<Vec<TermRow>> {
    Ok(glossary::list_terms(store)
        .map_err(err)?
        .into_iter()
        .map(TermRow::from)
        .collect())
}

pub fn add_term(store: &Store, t: &TermInput) -> Res<i64> {
    let n = if t.keep_original {
        glossary::NewTerm::keep_original(&t.term_source, &t.source_lang, &t.target_lang)
    } else {
        glossary::NewTerm::translated(
            &t.term_source,
            t.term_target.as_deref().unwrap_or(""),
            &t.source_lang,
            &t.target_lang,
        )
    };
    glossary::add_term(store, &n).map_err(err)
}

pub fn delete_term(store: &Store, id: i64) -> Res<bool> {
    glossary::delete_term(store, id).map_err(err)
}

pub fn import_terms_csv(
    store: &Store,
    csv: &str,
    source_lang: &str,
    target_lang: &str,
) -> Res<(usize, usize, usize)> {
    let r = glossary::import_csv(store, csv, source_lang, target_lang).map_err(err)?;
    Ok((r.imported, r.duplicate_lines.len(), r.invalid_lines.len()))
}

// ---------------------------------------------------------------- Usage Logs

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DayRow {
    pub local_date: String,
    pub audio_ms: i64,
    pub est_cost_usd_micros: i64,
    pub calls: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WeekOut {
    pub days: Vec<DayRow>,
    pub total_audio_ms: i64,
    pub total_est_cost_usd_micros: i64,
    /// Con so luon la UOC TINH (AC-32.3).
    pub estimated: bool,
    /// So phien bat dau trong tuan (theo ngay may), de man Usage Logs giai thich khi usage trong.
    pub sessions_count: i64,
    /// Trong do: phien chet luc bat dau (`interrupted`, duration 0) nen khong co audio de tinh.
    pub failed_start_count: i64,
}

pub fn usage_week(store: &Store, any_date: &str, provider: Option<&str>) -> Res<WeekOut> {
    let (days, total) = usage::week_chart(store, any_date, provider).map_err(err)?;
    let (first, last) = (
        days.first().map(|d| d.0.clone()).unwrap_or_default(),
        days.last().map(|d| d.0.clone()).unwrap_or_default(),
    );
    let (sessions_count, failed_start_count): (i64, i64) = store
        .conn()
        .query_row(
            "SELECT COUNT(*), COALESCE(SUM(status = 'interrupted' AND COALESCE(duration_ms, 0) = 0), 0) FROM sessions \
             WHERE date(started_at, 'localtime') BETWEEN ?1 AND ?2",
            [&first, &last],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|e| e.to_string())?;
    Ok(WeekOut {
        sessions_count,
        failed_start_count,
        days: days
            .into_iter()
            .map(|(d, t)| DayRow {
                local_date: d,
                audio_ms: t.audio_ms,
                est_cost_usd_micros: t.est_cost_usd_micros,
                calls: t.call_count,
            })
            .collect(),
        total_audio_ms: total.audio_ms,
        total_est_cost_usd_micros: total.est_cost_usd_micros,
        estimated: true,
    })
}

pub fn usage_csv(store: &Store) -> Res<String> {
    usage::export_csv(store).map_err(err)
}

pub fn usage_clear(store: &Store) -> Res<usize> {
    usage::clear_all(store).map_err(err)
}

// ---------------------------------------------------------------- Drive (US-10, OAuth that qua `GoogleDrive`)

/// Khong ngu: chi dung cho test.
#[cfg(test)]
pub struct NoSleep;
#[cfg(test)]
impl Sleeper for NoSleep {
    fn sleep(&self, _: u64) {}
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DriveOut {
    pub status: String,
    pub attempts: i64,
    /// true khi lan gui da toi duoc buoc OAuth that (co Client ID va da dang nhap). false = "chua ket noi".
    pub oauth_connected: bool,
}

/// Chay mot viec dong bo voi `sleeper` cho truoc (lich thu lai 5, 15, 30, 60, 120 giay).
pub fn drive_sync_with(
    store: &Store,
    session_id: &str,
    client: &dyn DriveClient,
    sleeper: &dyn Sleeper,
    opts: drive::SyncOptions,
) -> Res<DriveOut> {
    let o = drive::sync_session_with(store, session_id, "manual", client, sleeper, opts)
        .map_err(err)?;
    let (status, attempts, connected) = match o {
        SyncOutcome::Synced { attempts, .. } => ("synced", attempts, true),
        SyncOutcome::Failed { attempts, .. } => ("error", attempts, true),
        SyncOutcome::WaitingNetwork { attempts } => ("waiting_network", attempts, true),
        SyncOutcome::NotConnected => ("not_connected", 0, false),
    };
    Ok(DriveOut {
        status: status.into(),
        attempts,
        oauth_connected: connected,
    })
}

/// Nhu `drive_sync_with` nhung khong cho (test).
#[cfg(test)]
pub fn drive_sync(store: &Store, session_id: &str, client: &dyn DriveClient) -> Res<DriveOut> {
    drive_sync_with(
        store,
        session_id,
        client,
        &NoSleep,
        drive::SyncOptions::default(),
    )
}

/// Gui that, co cho giua cac lan thu. KHONG giu khoa kho du lieu chung trong luc cho: mo mot ket noi rieng toi
/// cung file DB (WAL), neu DB trong bo nho thi moi dung kho chung.
pub fn drive_sync_blocking(
    shared: &std::sync::Mutex<Store>,
    session_id: &str,
    client: &dyn DriveClient,
    opts: drive::SyncOptions,
) -> Res<DriveOut> {
    let path = {
        let g = shared.lock().unwrap_or_else(|e| e.into_inner());
        g.conn()
            .path()
            .filter(|p| !p.is_empty())
            .map(std::path::PathBuf::from)
    };
    match path.and_then(|p| Store::open(p).ok()) {
        Some(own) => drive_sync_with(&own, session_id, client, &drive::ThreadSleeper, opts),
        None => {
            let g = shared.lock().unwrap_or_else(|e| e.into_inner());
            drive_sync_with(&g, session_id, client, &drive::ThreadSleeper, opts)
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DriveConnOut {
    /// `not_configured` | `disconnected` | `connected`.
    pub state: String,
    /// Email tai khoan Google khi da ket noi (None neu chua biet).
    pub email: Option<String>,
    /// App co Client ID dung san luc build (khong lo gia tri).
    pub builtin: bool,
}

pub fn drive_connection(g: &GoogleDrive) -> DriveConnOut {
    let c = g.connection();
    DriveConnOut {
        state: c.as_str().into(),
        email: if c == rlt_features::drive_google::Connection::Connected {
            g.account_email()
        } else {
            None
        },
        builtin: g.has_builtin_client_id(),
    }
}

pub fn drive_save_config(
    g: &GoogleDrive,
    client_id: &str,
    client_secret: Option<&str>,
) -> Res<DriveConnOut> {
    if client_id.len() > 256 || client_secret.is_some_and(|s| s.len() > 256) {
        return Err("drive_config_invalid".into());
    }
    g.save_client_config(client_id, client_secret)
        .map_err(|_| "keychain_error".to_string())?;
    Ok(drive_connection(g))
}

/// Mo URL trong trinh duyet mac dinh (macOS `open`, Windows `ShellExecuteW`; chi nhan http/https).
pub fn open_in_browser(url: &str) -> bool {
    rlt_platform::opener::open_uri(url)
}

/// Thoi gian toi da cho nguoi dung xac nhan o trinh duyet.
pub const CONNECT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(180);

/// `cancel` bat = nut Huy: dung viec cho, tra `drive_auth_cancelled`.
pub fn drive_connect(
    g: &GoogleDrive,
    open: impl FnOnce(&str) -> bool,
    timeout: std::time::Duration,
    cancel: &std::sync::atomic::AtomicBool,
) -> Res<DriveConnOut> {
    g.connect_cancellable(open, timeout, cancel)
        .map_err(|e| e.code())?;
    Ok(drive_connection(g))
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct DriveSyncAllOut {
    /// So phien da thu gui (chua dong bo, da dung).
    pub total: i64,
    pub synced: i64,
    pub failed: i64,
    pub waiting: i64,
    /// false khi chua ket noi: khong phien nao duoc gui.
    pub oauth_connected: bool,
}

/// "Sync ngay": gui moi phien da dung ma chua dong bo. Dung o loi dau tien thuoc loai "chua ket noi".
pub fn drive_sync_all_blocking(
    shared: &std::sync::Mutex<Store>,
    client: &dyn DriveClient,
    opts: drive::SyncOptions,
) -> Res<DriveSyncAllOut> {
    let ids: Vec<String> = {
        let g = shared.lock().unwrap_or_else(|e| e.into_inner());
        g.list_sessions(500, 0)
            .map_err(se)?
            .into_iter()
            .filter(|x| {
                matches!(x.status.as_str(), "stopped" | "interrupted")
                    && sync_of(&g, &x.session_id) != "synced"
            })
            .map(|x| x.session_id)
            .collect()
    };
    let mut out = DriveSyncAllOut {
        oauth_connected: true,
        ..Default::default()
    };
    for id in ids {
        let d = drive_sync_blocking(shared, &id, client, opts)?;
        if !d.oauth_connected {
            out.oauth_connected = false;
            break;
        }
        out.total += 1;
        match d.status.as_str() {
            "synced" => out.synced += 1,
            "waiting_network" => out.waiting += 1,
            _ => out.failed += 1,
        }
    }
    Ok(out)
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DriveDisconnectOut {
    /// true khi Google xac nhan da thu hoi token. false = da xoa token tren may nhung chua thu hoi duoc tu xa.
    pub revoked: bool,
}

pub fn drive_disconnect(g: &GoogleDrive) -> Res<DriveDisconnectOut> {
    g.disconnect()
        .map(|revoked| DriveDisconnectOut { revoked })
        .map_err(|e| e.code())
}

pub fn drive_status(store: &Store, session_id: &str) -> Res<(String, Option<String>)> {
    drive::sync_status(store, session_id).map_err(err)
}

// ---------------------------------------------------------------- nhap .NET

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImportOut {
    pub total_rows: i64,
    pub tables: Vec<(String, i64)>,
}

pub fn import_dotnet(store: &Store, path: &Path) -> Res<ImportOut> {
    let r = import_dotnet::import_from_dotnet(store, path).map_err(err)?;
    Ok(ImportOut {
        total_rows: r.total_source_rows(),
        tables: r
            .tables
            .into_iter()
            .map(|t| (t.table, t.source_rows))
            .collect(),
    })
}

// ---------------------------------------------------------------- cai dat ghi

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecordPrefs {
    pub target_lang: String,
    /// Rong = Tu nhan.
    pub listen_langs: Vec<String>,
    pub mode: String,
    pub ui_language: String,
    /// "Speaker labels (experimental)" (ADR-20), mac dinh TAT; ap cho phien KE TIEP.
    #[serde(default)]
    pub speaker_labels: bool,
}

pub fn get_prefs(store: &Store) -> Res<RecordPrefs> {
    let (t, l, m, u, sp): (String, String, String, String, i64) = store
        .conn()
        .query_row(
            "SELECT record_target_lang, record_listen_langs, audio_source_mode, ui_language, speaker_labels_default FROM settings WHERE settings_id = 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .map_err(|_| "store_error".to_string())?;
    let listen: Vec<String> = serde_json::from_str(&l).unwrap_or_default();
    let mode = match m.as_str() {
        "system_only" => "system",
        "mic_only" => "mic",
        _ => "mixed",
    };
    Ok(RecordPrefs {
        target_lang: t,
        listen_langs: listen,
        mode: mode.into(),
        ui_language: u,
        speaker_labels: sp != 0,
    })
}

pub fn set_prefs(store: &Store, p: &RecordPrefs) -> Res<()> {
    let mode = match p.mode.as_str() {
        "system" => "system_only",
        "mic" => "mic_only",
        "mixed" => "mixed",
        _ => return Err("mode_invalid".into()),
    };
    if !matches!(p.ui_language.as_str(), "pt-PT" | "en" | "vi")
        || p.target_lang.len() < 2
        || p.target_lang.len() > 12
        || p.target_lang == "und"
    {
        return Err("prefs_invalid".into());
    }
    let listen = serde_json::to_string(&p.listen_langs).map_err(|_| "prefs_invalid".to_string())?;
    store
        .conn()
        .execute(
            "UPDATE settings SET record_target_lang = ?1, record_listen_langs = ?2, audio_source_mode = ?3, ui_language = ?4,
                    speaker_labels_default = ?5, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE settings_id = 1",
            rusqlite::params![p.target_lang, listen, mode, p.ui_language, p.speaker_labels as i64],
        )
        .map_err(|_| "prefs_invalid".to_string())?;
    Ok(())
}

/// Nhu `set_prefs` nhung "Speaker labels (experimental)" bi KHOA khi dang ghi (ADR-20): chan o day, khong chi o giao dien.
pub fn set_prefs_checked(store: &Store, recording: bool, p: &RecordPrefs) -> Res<()> {
    if recording && get_prefs(store)?.speaker_labels != p.speaker_labels {
        return Err("recording_locked".into());
    }
    set_prefs(store, p)
}

/// Gop dong hien thi (cua so ghi va phu de): doc/ghi `settings.segment_*`. Doi giua phien: ap dung tu cau chot ke tiep.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SegmentPrefs {
    /// `false` = `segment_merge_mode = none` (mot cau mot dong nhu truoc).
    pub merge_enabled: bool,
    /// Nghi toi da giua hai cau van con noi vao cung mot dong, 1-30 giay.
    pub pause_seconds: i64,
    /// So tu toi da moi dong, 30-120, boi cua 5.
    pub max_words: i64,
    /// Do dai toi da moi dong, 20-120 giay, boi cua 5.
    pub max_duration_seconds: i64,
}

pub fn get_segment_prefs(store: &Store) -> Res<SegmentPrefs> {
    store
        .conn()
        .query_row(
            "SELECT segment_merge_mode, segment_pause_seconds, segment_max_words, segment_max_duration_seconds FROM settings WHERE settings_id = 1",
            [],
            |r| {
                Ok(SegmentPrefs {
                    merge_enabled: r.get::<_, String>(0)? != "none",
                    pause_seconds: r.get(1)?,
                    max_words: r.get(2)?,
                    max_duration_seconds: r.get(3)?,
                })
            },
        )
        .map_err(|_| "store_error".to_string())
}

pub fn set_segment_prefs(store: &Store, p: &SegmentPrefs) -> Res<()> {
    if !(1..=30).contains(&p.pause_seconds)
        || !(30..=120).contains(&p.max_words)
        || p.max_words % 5 != 0
        || !(20..=120).contains(&p.max_duration_seconds)
        || p.max_duration_seconds % 5 != 0
    {
        return Err("prefs_invalid".into());
    }
    // Bat lai thi giu 'pause' neu dang la 'pause' (chi UI bat/tat), nguoc lai 'sentence'.
    store
        .conn()
        .execute(
            "UPDATE settings SET segment_merge_mode = CASE WHEN ?1 = 0 THEN 'none' WHEN segment_merge_mode = 'pause' THEN 'pause' ELSE 'sentence' END,
                    segment_pause_seconds = ?2, segment_max_words = ?3, segment_max_duration_seconds = ?4,
                    updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE settings_id = 1",
            rusqlite::params![p.merge_enabled as i64, p.pause_seconds, p.max_words, p.max_duration_seconds],
        )
        .map_err(|_| "prefs_invalid".to_string())?;
    Ok(())
}

#[cfg(test)]
mod name_tests {
    use super::safe_name;

    #[test]
    fn long_diacritic_name_is_capped_by_chars_and_bytes() {
        let n = safe_name(&"ế".repeat(130));
        assert!(
            n.chars().count() <= 120 && n.len() <= 200,
            "{} chars {} bytes",
            n.chars().count(),
            n.len()
        );
        assert!(!n.is_empty() && n.chars().all(|c| c == 'ế'));
    }

    #[test]
    fn long_cjk_name_fits_255_bytes_with_extension_and_temp_wrapper() {
        let n = safe_name(&"漢".repeat(90));
        assert!(n.chars().count() <= 120);
        // ten day du + " (999)" + .docx va file tam `.<ten>.<pid>.part` van <= 255 byte
        let full = format!("{n} (999).docx");
        assert!(full.len() <= 255, "{}", full.len());
        assert!(format!(".{full}.4294967295.part").len() <= 255);
    }

    #[test]
    fn windows_reserved_names_are_prefixed() {
        for t in ["CON", "nul", "Com1", "LPT9", "aux", "PRN"] {
            assert_eq!(safe_name(t), format!("_{t}"));
        }
        assert_eq!(safe_name("COM0"), "COM0");
        assert_eq!(safe_name("Console"), "Console");
        assert_eq!(safe_name(""), "session");
        assert_eq!(safe_name("a/b:c"), "a_b_c");
    }
}
