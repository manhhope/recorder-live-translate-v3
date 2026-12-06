//! N-7: lop lenh thuat ngu theo pham vi (Chung, du an, cuoc hop). Khong phu thuoc Tauri; moi ham nhan `&Store`.
//! Loi la ma chuoi on dinh (xem `records::err`). Khong ham nao ghi chu thuat ngu vao nhat ky (AC-N7.11.5).

use super::records::{err, Res};
use rlt_features::glossary::{self, Meeting, OnConflict, Promoted, Request, Scope};
use rlt_store::Store;
use serde::{Deserialize, Serialize};

/// Pham vi do giao dien gui len: `kind` = `global` | `project` | `meeting`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScopeArg {
    pub kind: String,
    pub project_id: Option<i64>,
    /// Cuoc hop: id phien; `None` = nhap cho phien sap ghi.
    pub session_id: Option<String>,
}

impl ScopeArg {
    pub fn to_scope(&self) -> Res<Scope> {
        match self.kind.as_str() {
            "global" => Ok(Scope::Global),
            "project" => self
                .project_id
                .map(Scope::Project)
                .ok_or_else(|| "project_required".to_string()),
            "meeting" => Ok(Scope::Meeting(self.session_id.clone())),
            _ => Err("scope_invalid".into()),
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ScopedTerm {
    pub id: i64,
    pub term_source: String,
    pub term_target: Option<String>,
    pub keep_original: bool,
    pub kind: String,
    pub pinned: bool,
    pub scope: String,
    pub project_id: Option<i64>,
    pub added_from: String,
    pub source_lang: String,
    pub target_lang: String,
}

impl From<glossary::GlossaryTerm> for ScopedTerm {
    fn from(t: glossary::GlossaryTerm) -> Self {
        Self {
            id: t.glossary_term_id,
            term_source: t.term_source,
            term_target: t.term_target,
            keep_original: t.is_keep_original,
            kind: t.term_kind,
            pinned: t.is_pinned,
            scope: t.scope,
            project_id: t.project_id,
            added_from: t.added_from,
            source_lang: t.source_lang,
            target_lang: t.target_lang,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScopedTermInput {
    pub term_source: String,
    pub term_target: Option<String>,
    #[serde(default)]
    pub keep_original: bool,
    pub kind: Option<String>,
    #[serde(default)]
    pub pinned: bool,
    pub source_lang: String,
    pub target_lang: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TermEditInput {
    pub term_source: String,
    pub term_target: Option<String>,
    #[serde(default)]
    pub keep_original: bool,
    pub kind: String,
    #[serde(default)]
    pub pinned: bool,
}

pub fn list_in(store: &Store, scope: &ScopeArg) -> Res<Vec<ScopedTerm>> {
    Ok(glossary::list_terms_in(store, &scope.to_scope()?)
        .map_err(err)?
        .into_iter()
        .map(ScopedTerm::from)
        .collect())
}

pub fn add_in(store: &Store, scope: &ScopeArg, t: &ScopedTermInput) -> Res<i64> {
    let mut n = if t.keep_original {
        glossary::NewTerm::keep_original(&t.term_source, &t.source_lang, &t.target_lang)
    } else {
        glossary::NewTerm::translated(
            &t.term_source,
            t.term_target.as_deref().unwrap_or(""),
            &t.source_lang,
            &t.target_lang,
        )
    };
    if let Some(k) = &t.kind {
        n.term_kind = k.clone();
    }
    n.is_pinned = t.pinned;
    glossary::add_term_in(store, &scope.to_scope()?, &n).map_err(err)
}

pub fn edit(store: &Store, id: i64, e: &TermEditInput) -> Res<()> {
    glossary::update_term_full(
        store,
        id,
        &glossary::TermUpdate {
            term_source: e.term_source.clone(),
            term_target: if e.keep_original {
                None
            } else {
                e.term_target.clone()
            },
            is_keep_original: e.keep_original,
            term_kind: e.kind.clone(),
            is_pinned: e.pinned,
        },
    )
    .map_err(err)
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PromoteOut {
    /// `copied` | `exists` | `replaced`.
    pub status: &'static str,
    pub id: i64,
}

/// `on_conflict`: `ask` | `keep` | `replace`.
pub fn promote(store: &Store, id: i64, to: &ScopeArg, on_conflict: &str) -> Res<PromoteOut> {
    let oc = match on_conflict {
        "keep" => OnConflict::Keep,
        "replace" => OnConflict::Replace,
        _ => OnConflict::Ask,
    };
    Ok(
        match glossary::promote_term(store, id, &to.to_scope()?, oc).map_err(err)? {
            Promoted::Copied(i) => PromoteOut {
                status: "copied",
                id: i,
            },
            Promoted::Exists(i) => PromoteOut {
                status: "exists",
                id: i,
            },
            Promoted::Replaced(i) => PromoteOut {
                status: "replaced",
                id: i,
            },
        },
    )
}

// ---------------------------------------------------------------- du an

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectRow {
    pub id: i64,
    pub name: String,
    pub note: Option<String>,
    pub use_global: bool,
    pub send_to_soniox: bool,
    pub send_to_ai: bool,
    pub term_count: i64,
    pub session_count: i64,
}

impl From<glossary::Project> for ProjectRow {
    fn from(p: glossary::Project) -> Self {
        Self {
            id: p.glossary_project_id,
            name: p.name,
            note: p.note,
            use_global: p.use_global,
            send_to_soniox: p.send_to_soniox,
            send_to_ai: p.send_to_ai,
            term_count: p.term_count,
            session_count: p.session_count,
        }
    }
}

pub fn projects(store: &Store) -> Res<Vec<ProjectRow>> {
    Ok(glossary::list_projects(store)
        .map_err(err)?
        .into_iter()
        .map(ProjectRow::from)
        .collect())
}

pub fn project_create(store: &Store, name: &str, note: Option<&str>) -> Res<i64> {
    glossary::create_project(store, name, note).map_err(err)
}

pub fn project_update(store: &Store, id: i64, name: &str, note: Option<&str>) -> Res<()> {
    glossary::update_project(store, id, name, note).map_err(err)
}

pub fn project_flags(
    store: &Store,
    id: i64,
    use_global: bool,
    send_to_soniox: bool,
    send_to_ai: bool,
) -> Res<()> {
    glossary::set_project_flags(store, id, use_global, send_to_soniox, send_to_ai).map_err(err)
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImpactOut {
    pub terms: i64,
    pub meetings: i64,
}

pub fn project_impact(store: &Store, id: i64) -> Res<ImpactOut> {
    let (terms, meetings) = glossary::project_delete_impact(store, id).map_err(err)?;
    Ok(ImpactOut { terms, meetings })
}

pub fn project_delete(store: &Store, id: i64) -> Res<bool> {
    glossary::delete_project(store, id).map_err(err)
}

pub fn session_set_project(store: &Store, session_id: &str, project_id: Option<i64>) -> Res<()> {
    glossary::set_session_project(store, session_id, project_id).map_err(err)
}

pub fn session_project(store: &Store, session_id: &str) -> Res<Option<i64>> {
    glossary::session_project(store, session_id).map_err(err)
}

// ---------------------------------------------------------------- xem truoc

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewArgs {
    pub target_lang: String,
    #[serde(default)]
    pub listen_langs: Vec<String>,
    pub project_id: Option<i64>,
    /// `true` = gom ca muc "nhap" cua cuoc hop sap ghi.
    #[serde(default)]
    pub meeting_draft: bool,
    /// Co id phien thi xem theo phien do (bo qua `meeting_draft`).
    pub session_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ConflictOut {
    pub id: i64,
    pub source: String,
    pub scope: String,
    pub winner_scope: String,
    pub lang_conflict: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PreviewOut {
    pub sent: usize,
    pub skipped: usize,
    pub total: usize,
    pub global: usize,
    pub project: usize,
    pub meeting: usize,
    pub chars: usize,
    pub conflicts: Vec<ConflictOut>,
}

/// Request dung chung cho "Xem truoc" va luc mo luong: so lieu hai noi khop nhau (AC-N7.4.4).
pub fn request_for(a: &PreviewArgs) -> Request {
    Request {
        target_lang: a.target_lang.clone(),
        listen_langs: a.listen_langs.clone(),
        project_id: a.project_id,
        meeting: match (&a.session_id, a.meeting_draft) {
            (Some(s), _) => Meeting::Session(s.clone()),
            (None, true) => Meeting::Draft,
            (None, false) => Meeting::None,
        },
        for_soniox: true,
    }
}

pub fn preview(store: &Store, a: &PreviewArgs) -> Res<PreviewOut> {
    let c = glossary::build_context(store, &request_for(a)).map_err(err)?;
    Ok(PreviewOut {
        sent: c.sent,
        skipped: c.skipped,
        total: c.total,
        global: c.by_scope.global,
        project: c.by_scope.project,
        meeting: c.by_scope.meeting,
        chars: c.chars,
        conflicts: c
            .conflicts
            .into_iter()
            .map(|x| ConflictOut {
                id: x.glossary_term_id,
                source: x.source,
                scope: x.scope,
                winner_scope: x.winner_scope,
                lang_conflict: x.lang_conflict,
            })
            .collect(),
    })
}

// ---------------------------------------------------------------- CSV

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CsvOut {
    pub imported: usize,
    pub duplicate_lines: Vec<usize>,
    pub invalid_lines: Vec<usize>,
}

pub fn import_csv(
    store: &Store,
    scope: &ScopeArg,
    csv: &str,
    source_lang: &str,
    target_lang: &str,
) -> Res<CsvOut> {
    let r = glossary::import_csv_bytes_in(
        store,
        &scope.to_scope()?,
        csv.as_bytes(),
        &glossary::CsvDefaults {
            source_lang: source_lang.into(),
            target_lang: target_lang.into(),
        },
    )
    .map_err(err)?;
    Ok(CsvOut {
        imported: r.imported,
        duplicate_lines: r.duplicate_lines,
        invalid_lines: r.invalid_lines,
    })
}

pub fn export_csv(store: &Store, scope: &ScopeArg) -> Res<String> {
    glossary::export_csv(store, &scope.to_scope()?).map_err(err)
}

// ---------------------------------------------------------------- bao cao kiem

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CheckRowOut {
    pub id: i64,
    pub term_source: String,
    pub term_target: Option<String>,
    pub pinned: bool,
    pub source_lines: usize,
    pub matched_lines: usize,
}

pub fn check(store: &Store, session_id: &str) -> Res<Vec<CheckRowOut>> {
    Ok(glossary::check_session(store, session_id)
        .map_err(err)?
        .into_iter()
        .map(|r| CheckRowOut {
            id: r.term.glossary_term_id,
            term_source: r.term.term_source,
            term_target: r.term.term_target,
            pinned: r.term.is_pinned,
            source_lines: r.source_lines,
            matched_lines: r.matched_lines,
        })
        .collect())
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CheckLineOut {
    pub caption_line_id: i64,
    pub seq: i64,
    pub offset_ms: i64,
    pub source_text: Option<String>,
    pub translated_text: Option<String>,
}

pub fn check_lines(store: &Store, session_id: &str, term_id: i64) -> Res<Vec<CheckLineOut>> {
    Ok(glossary::check_session_lines(store, session_id, term_id)
        .map_err(err)?
        .into_iter()
        .map(|l| CheckLineOut {
            caption_line_id: l.caption_line_id,
            seq: l.seq,
            offset_ms: l.offset_ms,
            source_text: l.source_text,
            translated_text: l.translated_text,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> Store {
        Store::open_in_memory().unwrap()
    }

    fn global() -> ScopeArg {
        ScopeArg {
            kind: "global".into(),
            project_id: None,
            session_id: None,
        }
    }

    fn input(src: &str, dst: &str) -> ScopedTermInput {
        ScopedTermInput {
            term_source: src.into(),
            term_target: Some(dst.into()),
            keep_original: false,
            kind: None,
            pinned: false,
            source_lang: "en".into(),
            target_lang: "pt-PT".into(),
        }
    }

    #[test]
    fn scope_arg_rejects_unknown_kind_and_project_without_id() {
        let bad = ScopeArg {
            kind: "x".into(),
            project_id: None,
            session_id: None,
        };
        assert_eq!(bad.to_scope().unwrap_err(), "scope_invalid");
        let p = ScopeArg {
            kind: "project".into(),
            project_id: None,
            session_id: None,
        };
        assert_eq!(p.to_scope().unwrap_err(), "project_required");
    }

    #[test]
    fn project_terms_edit_promote_and_preview_match_the_start_request() {
        let st = store();
        let pid = project_create(&st, "Porto", Some("nota")).unwrap();
        let proj = ScopeArg {
            kind: "project".into(),
            project_id: Some(pid),
            session_id: None,
        };
        let id = add_in(&st, &proj, &input("port", "porto")).unwrap();
        assert_eq!(list_in(&st, &proj).unwrap().len(), 1);
        assert!(list_in(&st, &global()).unwrap().is_empty());
        edit(
            &st,
            id,
            &TermEditInput {
                term_source: "port".into(),
                term_target: Some("Porto".into()),
                keep_original: false,
                kind: "organization".into(),
                pinned: true,
            },
        )
        .unwrap();
        let t = &list_in(&st, &proj).unwrap()[0];
        assert_eq!(
            (t.term_target.as_deref(), t.kind.as_str(), t.pinned),
            (Some("Porto"), "organization", true)
        );
        let out = promote(&st, id, &global(), "ask").unwrap();
        assert_eq!(out.status, "copied");
        assert_eq!(promote(&st, id, &global(), "ask").unwrap().status, "exists");
        assert_eq!(
            promote(&st, id, &global(), "replace").unwrap().status,
            "replaced"
        );
        let args = PreviewArgs {
            target_lang: "pt-PT".into(),
            listen_langs: vec![],
            project_id: Some(pid),
            meeting_draft: false,
            session_id: None,
        };
        let p = preview(&st, &args).unwrap();
        assert_eq!((p.sent, p.skipped, p.total), (1, 0, 1));
        assert_eq!(p.project, 1);
        assert_eq!(p.conflicts.len(), 1, "muc Chung bi muc du an thang");
        assert!(!p.conflicts[0].lang_conflict);
        let imp = project_impact(&st, pid).unwrap();
        assert_eq!((imp.terms, imp.meetings), (1, 0));
        assert!(project_delete(&st, pid).unwrap());
        assert_eq!(projects(&st).unwrap().len(), 0);
    }

    #[test]
    fn csv_round_trip_through_the_api_and_error_codes_are_stable() {
        let st = store();
        add_in(&st, &global(), &input("latency", "latencia")).unwrap();
        let csv = export_csv(&st, &global()).unwrap();
        let st2 = store();
        let r = import_csv(&st2, &global(), &csv, "en", "pt-PT").unwrap();
        assert_eq!(
            (r.imported, r.duplicate_lines.len(), r.invalid_lines.len()),
            (1, 0, 0)
        );
        let r = import_csv(&st2, &global(), &csv, "en", "pt-PT").unwrap();
        assert_eq!((r.imported, r.duplicate_lines.len()), (0, 1));
        let big = "a,b\n".repeat(600_000);
        assert_eq!(
            import_csv(&st2, &global(), &big, "en", "pt-PT").unwrap_err(),
            "csv_too_large"
        );
        assert_eq!(
            project_create(&st, "  ", None).unwrap_err(),
            "project_name_length"
        );
        project_create(&st, "Alfa", None).unwrap();
        assert_eq!(
            project_create(&st, "alfa", None).unwrap_err(),
            "project_exists"
        );
    }
}
