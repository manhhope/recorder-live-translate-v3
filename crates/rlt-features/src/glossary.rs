//! Bang thuat ngu va tu vung (US-03, US-04, US-19) va ngu canh gui Soniox (AC-04.1 a-g).
//!
//! N-7 (spec-n7-thuat-ngu.md) them tang pham vi: Chung (global), Du an (project), Cuoc hop (meeting).
//! Ham cu (`add_term`, `list_terms`, `import_csv`, `build_soniox_context`...) giu nguyen nghia va chi dung
//! pham vi Chung; ham `*_in` / `build_context` nhan pham vi hoac yeu cau ro rang.

use crate::{FeatureError, Result};
use rlt_store::Store;
use rusqlite::{params, OptionalExtension, Row};
use serde_json::{json, Value};
use std::collections::HashMap;

/// Tran so muc MOI PHAM VI (AC-N7.2.4; truoc N-7 la tran cua ca bang).
pub const MAX_TERMS: i64 = 1000;
/// Tran so du an (AC-N7.1.2).
pub const MAX_PROJECTS: i64 = 100;
/// Tran so muc ghim moi pham vi (AC-N7.8.1).
pub const MAX_PINNED: i64 = 50;
/// Tran tep CSV nhap (AC-N7.5.8).
pub const MAX_CSV_BYTES: usize = 2 * 1024 * 1024;
/// Tran ky tu cua JSON `context` gui Soniox (AC-04.1 d). Dem KY TU (khong escape `\uXXXX`), xem RV-14.
pub const MAX_CONTEXT_CHARS: usize = 9000;

const NOW: &str = "strftime('%Y-%m-%dT%H:%M:%fZ','now')";
const KINDS: [&str; 4] = ["term", "person", "organization", "product"];

/// Pham vi cua mot thuat ngu (spec muc 4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scope {
    /// Chung: cho moi phien.
    Global,
    /// Thuoc mot du an.
    Project(i64),
    /// Thuoc mot phien (`Some(id)`), hoac "nhap" cho phien sap ghi (`None`, phien nhan nhap khi Bat dau thanh cong).
    Meeting(Option<String>),
}

impl Scope {
    fn parts(&self) -> (&'static str, Option<i64>, Option<&str>) {
        match self {
            Scope::Global => ("global", None, None),
            Scope::Project(id) => ("project", Some(*id), None),
            Scope::Meeting(s) => ("meeting", None, s.as_deref()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlossaryTerm {
    pub glossary_term_id: i64,
    pub term_source: String,
    pub term_target: Option<String>,
    pub is_keep_original: bool,
    pub term_kind: String,
    pub added_from: String,
    pub source_lang: String,
    pub target_lang: String,
    pub last_used_at: Option<String>,
    pub updated_at: String,
    /// `global`, `project`, `meeting`.
    pub scope: String,
    pub project_id: Option<i64>,
    pub session_id: Option<String>,
    pub is_pinned: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewTerm {
    pub term_source: String,
    /// `None` chi hop le khi `is_keep_original`.
    pub term_target: Option<String>,
    pub is_keep_original: bool,
    /// `term`, `person`, `organization`, `product`.
    pub term_kind: String,
    /// `manual`, `csv`, `quick_save`, `suggestion`.
    pub added_from: String,
    pub source_lang: String,
    pub target_lang: String,
    /// Ghim (AC-N7.8.1): gui truoc, toi da `MAX_PINNED` moi pham vi.
    pub is_pinned: bool,
}

impl NewTerm {
    pub fn translated(source: &str, target: &str, source_lang: &str, target_lang: &str) -> Self {
        Self {
            term_source: source.into(),
            term_target: Some(target.into()),
            is_keep_original: false,
            term_kind: "term".into(),
            added_from: "manual".into(),
            source_lang: source_lang.into(),
            target_lang: target_lang.into(),
            is_pinned: false,
        }
    }

    /// Ten rieng giu nguyen (AC-03.2).
    pub fn keep_original(source: &str, source_lang: &str, target_lang: &str) -> Self {
        Self {
            term_source: source.into(),
            term_target: None,
            is_keep_original: true,
            term_kind: "term".into(),
            added_from: "manual".into(),
            source_lang: source_lang.into(),
            target_lang: target_lang.into(),
            is_pinned: false,
        }
    }
}

fn term_from(r: &Row) -> rusqlite::Result<GlossaryTerm> {
    Ok(GlossaryTerm {
        glossary_term_id: r.get("glossary_term_id")?,
        term_source: r.get("term_source")?,
        term_target: r.get("term_target")?,
        is_keep_original: r.get::<_, i64>("is_keep_original")? == 1,
        term_kind: r.get("term_kind")?,
        added_from: r.get("added_from")?,
        source_lang: r.get("source_lang")?,
        target_lang: r.get("target_lang")?,
        last_used_at: r.get("last_used_at")?,
        updated_at: r.get("updated_at")?,
        scope: r.get("scope")?,
        project_id: r.get("project_id")?,
        session_id: r.get("session_id")?,
        is_pinned: r.get::<_, i64>("is_pinned")? == 1,
    })
}

fn len_ok(s: &str) -> bool {
    (1..=200).contains(&s.trim().chars().count())
}

/// Dieu kien SQL chon dung mot pham vi (tham so ?1 = project_id hoac NULL, ?2 = session_id hoac NULL).
const SCOPE_WHERE: &str = "scope = ?3 AND project_id IS ?1 AND session_id IS ?2";

fn constraint(e: rusqlite::Error) -> FeatureError {
    match e {
        // CHECK/trigger cua DB (term_kind, added_from, scope...) la du lieu vao sai.
        rusqlite::Error::SqliteFailure(f, _)
            if f.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            FeatureError::Invalid("glossary_constraint")
        }
        other => other.into(),
    }
}

/// Pham vi co ton tai khong (du an con, phien con).
fn check_scope_exists(store: &Store, scope: &Scope) -> Result<()> {
    let conn = store.conn();
    match scope {
        Scope::Global | Scope::Meeting(None) => Ok(()),
        Scope::Project(id) => {
            let ok: bool = conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM glossary_projects WHERE glossary_project_id = ?1)",
                [id],
                |r| r.get(0),
            )?;
            ok.then_some(()).ok_or(FeatureError::NotFound("du an"))
        }
        Scope::Meeting(Some(sid)) => {
            let ok: bool = conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM sessions WHERE session_id = ?1)",
                [sid],
                |r| r.get(0),
            )?;
            ok.then_some(()).ok_or(FeatureError::NotFound("phien"))
        }
    }
}

/// Them mot muc vao pham vi Chung. Loi: `glossary_full` (da 1.000 muc), `Duplicate` (AC-19.5), du lieu sai.
pub fn add_term(store: &Store, t: &NewTerm) -> Result<i64> {
    add_term_in(store, &Scope::Global, t)
}

/// Them mot muc vao `scope`. Loi them: `glossary_pinned_full` (da 50 muc ghim), `NotFound` (du an/phien da mat).
pub fn add_term_in(store: &Store, scope: &Scope, t: &NewTerm) -> Result<i64> {
    let conn = store.conn();
    let source = t.term_source.trim();
    if !len_ok(source) {
        return Err(FeatureError::Invalid("glossary_term_length"));
    }
    let target = t.term_target.as_deref().map(str::trim);
    if let Some(x) = target {
        if !len_ok(x) {
            return Err(FeatureError::Invalid("glossary_term_length"));
        }
    }
    if !t.is_keep_original && target.is_none() {
        return Err(FeatureError::Invalid("glossary_target_required"));
    }
    if t.source_lang.eq_ignore_ascii_case(&t.target_lang) {
        return Err(FeatureError::Invalid("glossary_same_language"));
    }
    check_scope_exists(store, scope)?;
    if let Some(id) = find_duplicate_in(store, scope, source, &t.source_lang, &t.target_lang, None)?
    {
        return Err(FeatureError::Duplicate(id));
    }
    let (sc, pid, sid) = scope.parts();
    let n: i64 = conn.query_row(
        &format!("SELECT count(*) FROM glossary_terms WHERE {SCOPE_WHERE}"),
        params![pid, sid, sc],
        |r| r.get(0),
    )?;
    if n >= MAX_TERMS {
        return Err(FeatureError::Invalid("glossary_full"));
    }
    if t.is_pinned && pinned_count(store, scope)? >= MAX_PINNED {
        return Err(FeatureError::Invalid("glossary_pinned_full"));
    }
    conn.execute(
        &format!(
            "INSERT INTO glossary_terms (term_source, term_target, is_keep_original, term_kind, added_from,
                source_lang, target_lang, scope, project_id, session_id, is_pinned, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, {NOW}, {NOW})"
        ),
        params![
            source,
            if t.is_keep_original { None } else { target },
            t.is_keep_original as i64,
            t.term_kind,
            t.added_from,
            t.source_lang,
            t.target_lang,
            sc,
            pid,
            sid,
            t.is_pinned as i64
        ],
    )
    .map_err(constraint)?;
    Ok(conn.last_insert_rowid())
}

fn pinned_count(store: &Store, scope: &Scope) -> Result<i64> {
    let (sc, pid, sid) = scope.parts();
    Ok(store.conn().query_row(
        &format!("SELECT count(*) FROM glossary_terms WHERE {SCOPE_WHERE} AND is_pinned = 1"),
        params![pid, sid, sc],
        |r| r.get(0),
    )?)
}

fn find_duplicate_in(
    store: &Store,
    scope: &Scope,
    term: &str,
    source_lang: &str,
    target_lang: &str,
    except_id: Option<i64>,
) -> Result<Option<i64>> {
    let (sc, pid, sid) = scope.parts();
    Ok(store
        .conn()
        .query_row(
            &format!(
                "SELECT glossary_term_id FROM glossary_terms
                 WHERE {SCOPE_WHERE}
                   AND term_source = ?4 COLLATE NOCASE
                   AND source_lang = ?5 COLLATE NOCASE AND target_lang = ?6 COLLATE NOCASE
                   AND glossary_term_id IS NOT ?7"
            ),
            params![pid, sid, sc, term, source_lang, target_lang, except_id],
            |r| r.get(0),
        )
        .optional()?)
}

/// Sua nhanh (chu nguon, ban dich, giu nguyen); giu nguyen loai va ghim.
pub fn update_term(
    store: &Store,
    id: i64,
    term_source: &str,
    term_target: Option<&str>,
    keep: bool,
) -> Result<()> {
    let cur = get_term(store, id)?.ok_or(FeatureError::NotFound("thuat ngu"))?;
    update_term_full(
        store,
        id,
        &TermUpdate {
            term_source: term_source.to_string(),
            term_target: term_target.map(str::to_string),
            is_keep_original: keep,
            term_kind: cur.term_kind,
            is_pinned: cur.is_pinned,
        },
    )
}

/// Noi dung sua day du (AC-N7.2.2): chu nguon, ban dich, giu nguyen, loai, ghim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermUpdate {
    pub term_source: String,
    pub term_target: Option<String>,
    pub is_keep_original: bool,
    pub term_kind: String,
    pub is_pinned: bool,
}

pub fn update_term_full(store: &Store, id: i64, u: &TermUpdate) -> Result<()> {
    let source = u.term_source.trim();
    let target = u.term_target.as_deref().map(str::trim);
    if !len_ok(source) || target.is_some_and(|t| !len_ok(t)) {
        return Err(FeatureError::Invalid("glossary_term_length"));
    }
    if !u.is_keep_original && target.is_none() {
        return Err(FeatureError::Invalid("glossary_target_required"));
    }
    let cur = get_term(store, id)?.ok_or(FeatureError::NotFound("thuat ngu"))?;
    let scope = scope_of(&cur);
    if let Some(dup) = find_duplicate_in(
        store,
        &scope,
        source,
        &cur.source_lang,
        &cur.target_lang,
        Some(id),
    )? {
        return Err(FeatureError::Duplicate(dup));
    }
    if u.is_pinned && !cur.is_pinned && pinned_count(store, &scope)? >= MAX_PINNED {
        return Err(FeatureError::Invalid("glossary_pinned_full"));
    }
    let n = store
        .conn()
        .execute(
            &format!(
                "UPDATE glossary_terms SET term_source = ?2, term_target = ?3, is_keep_original = ?4,
                    term_kind = ?5, is_pinned = ?6, updated_at = {NOW}
                 WHERE glossary_term_id = ?1"
            ),
            params![
                id,
                source,
                if u.is_keep_original { None } else { target },
                u.is_keep_original as i64,
                u.term_kind,
                u.is_pinned as i64
            ],
        )
        .map_err(constraint)?;
    if n == 0 {
        return Err(FeatureError::NotFound("thuat ngu"));
    }
    Ok(())
}

pub fn get_term(store: &Store, id: i64) -> Result<Option<GlossaryTerm>> {
    Ok(store
        .conn()
        .query_row(
            "SELECT * FROM glossary_terms WHERE glossary_term_id = ?1",
            [id],
            term_from,
        )
        .optional()?)
}

fn scope_of(t: &GlossaryTerm) -> Scope {
    match t.scope.as_str() {
        "project" => Scope::Project(t.project_id.unwrap_or(0)),
        "meeting" => Scope::Meeting(t.session_id.clone()),
        _ => Scope::Global,
    }
}

pub fn delete_term(store: &Store, id: i64) -> Result<bool> {
    Ok(store.conn().execute(
        "DELETE FROM glossary_terms WHERE glossary_term_id = ?1",
        [id],
    )? > 0)
}

/// So muc cua pham vi Chung.
pub fn count_terms(store: &Store) -> Result<i64> {
    count_terms_in(store, &Scope::Global)
}

pub fn count_terms_in(store: &Store, scope: &Scope) -> Result<i64> {
    let (sc, pid, sid) = scope.parts();
    Ok(store.conn().query_row(
        &format!("SELECT count(*) FROM glossary_terms WHERE {SCOPE_WHERE}"),
        params![pid, sid, sc],
        |r| r.get(0),
    )?)
}

const ORDER_USED: &str =
    "(last_used_at IS NULL), last_used_at DESC, updated_at DESC, glossary_term_id DESC";

/// Thu tu uu tien AC-04.1 (c): last_used_at moi nhat truoc (chua dung xep sau), roi updated_at, roi id lon hon.
/// Chi pham vi Chung (giong truoc N-7).
pub fn list_terms(store: &Store) -> Result<Vec<GlossaryTerm>> {
    list_terms_in(store, &Scope::Global)
}

/// Muc cua mot pham vi: muc ghim truoc, roi thu tu AC-04.1 (c).
pub fn list_terms_in(store: &Store, scope: &Scope) -> Result<Vec<GlossaryTerm>> {
    let (sc, pid, sid) = scope.parts();
    let mut st = store.conn().prepare(&format!(
        "SELECT * FROM glossary_terms WHERE {SCOPE_WHERE} ORDER BY is_pinned DESC, {ORDER_USED}"
    ))?;
    let rows = st.query_map(params![pid, sid, sc], term_from)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Danh dau cac muc da gui cho Soniox la "vua dung" (sua RV-14).
pub fn mark_used(store: &Store, ids: &[i64], now: &str) -> Result<()> {
    let mut st = store
        .conn()
        .prepare("UPDATE glossary_terms SET last_used_at = ?2 WHERE glossary_term_id = ?1")?;
    for id in ids {
        st.execute(params![id, now])?;
    }
    Ok(())
}

/// Tim trong bang thuat ngu bang FTS5 (khong phan biet dau).
pub fn search_terms(store: &Store, query: &str, limit: i64) -> Result<Vec<GlossaryTerm>> {
    let Some(q) = rlt_store::fts_query(query) else {
        return Ok(Vec::new());
    };
    let mut st = store.conn().prepare(
        "SELECT g.* FROM glossary_terms_fts
         JOIN glossary_terms AS g ON g.glossary_term_id = glossary_terms_fts.rowid
         WHERE glossary_terms_fts MATCH ?1 AND g.scope = 'global' ORDER BY rank, g.glossary_term_id LIMIT ?2",
    )?;
    let rows = st.query_map(params![q, limit], term_from)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

// ---------------------------------------------------------------- Du an (US-N7-01)

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub glossary_project_id: i64,
    pub name: String,
    pub note: Option<String>,
    /// Dung them thuat ngu Chung (AC-N7.4.3).
    pub use_global: bool,
    /// Thuat ngu cua du an vao `context` Soniox (AC-N7.11.2).
    pub send_to_soniox: bool,
    /// Cho phep gui thuat ngu cua du an cho AI (AC-N7.11.4); mac dinh tat.
    pub send_to_ai: bool,
    /// So muc thuoc du an, so phien gan vao du an.
    pub term_count: i64,
    pub session_count: i64,
}

fn clean_name(name: &str) -> Result<&str> {
    let n = name.trim();
    if n.is_empty() || n.chars().count() > 80 {
        return Err(FeatureError::Invalid("project_name_length"));
    }
    Ok(n)
}

fn clean_note(note: Option<&str>) -> Result<Option<&str>> {
    match note.map(str::trim).filter(|n| !n.is_empty()) {
        Some(n) if n.chars().count() > 500 => Err(FeatureError::Invalid("project_note_length")),
        other => Ok(other),
    }
}

fn is_unique(e: &rusqlite::Error) -> bool {
    matches!(e, rusqlite::Error::SqliteFailure(f, _) if f.code == rusqlite::ErrorCode::ConstraintViolation
        && f.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE)
}

/// Tao du an. Loi: `project_name_length`, `project_full` (da 100), `project_exists` (trung ten, khong phan biet hoa thuong).
pub fn create_project(store: &Store, name: &str, note: Option<&str>) -> Result<i64> {
    let name = clean_name(name)?;
    let note = clean_note(note)?;
    let conn = store.conn();
    let n: i64 = conn.query_row("SELECT count(*) FROM glossary_projects", [], |r| r.get(0))?;
    if n >= MAX_PROJECTS {
        return Err(FeatureError::Invalid("project_full"));
    }
    conn.execute(
        &format!("INSERT INTO glossary_projects (name, note, created_at, updated_at) VALUES (?1, ?2, {NOW}, {NOW})"),
        params![name, note],
    )
    .map_err(|e| if is_unique(&e) { FeatureError::Invalid("project_exists") } else { e.into() })?;
    Ok(conn.last_insert_rowid())
}

/// Doi ten va ghi chu du an. Phien va thuat ngu bam theo id nen khong mat lien ket (AC-N7.1.4).
pub fn update_project(store: &Store, id: i64, name: &str, note: Option<&str>) -> Result<()> {
    let name = clean_name(name)?;
    let note = clean_note(note)?;
    let n = store
        .conn()
        .execute(
            &format!("UPDATE glossary_projects SET name = ?2, note = ?3, updated_at = {NOW} WHERE glossary_project_id = ?1"),
            params![id, name, note],
        )
        .map_err(|e| if is_unique(&e) { FeatureError::Invalid("project_exists") } else { e.into() })?;
    if n == 0 {
        return Err(FeatureError::NotFound("du an"));
    }
    Ok(())
}

/// Ba cong tat cua du an: dung them Chung, gui Soniox, gui AI.
pub fn set_project_flags(
    store: &Store,
    id: i64,
    use_global: bool,
    send_to_soniox: bool,
    send_to_ai: bool,
) -> Result<()> {
    let n = store.conn().execute(
        &format!(
            "UPDATE glossary_projects SET use_global = ?2, send_to_soniox = ?3, send_to_ai = ?4, updated_at = {NOW}
             WHERE glossary_project_id = ?1"
        ),
        params![id, use_global as i64, send_to_soniox as i64, send_to_ai as i64],
    )?;
    if n == 0 {
        return Err(FeatureError::NotFound("du an"));
    }
    Ok(())
}

pub fn list_projects(store: &Store) -> Result<Vec<Project>> {
    let mut st = store.conn().prepare(
        "SELECT p.*,
                (SELECT count(*) FROM glossary_terms t WHERE t.project_id = p.glossary_project_id) AS term_count,
                (SELECT count(*) FROM sessions s WHERE s.glossary_project_id = p.glossary_project_id) AS session_count
         FROM glossary_projects p ORDER BY p.name COLLATE NOCASE",
    )?;
    let rows = st.query_map([], project_from)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn project_from(r: &Row) -> rusqlite::Result<Project> {
    Ok(Project {
        glossary_project_id: r.get("glossary_project_id")?,
        name: r.get("name")?,
        note: r.get("note")?,
        use_global: r.get::<_, i64>("use_global")? == 1,
        send_to_soniox: r.get::<_, i64>("send_to_soniox")? == 1,
        send_to_ai: r.get::<_, i64>("send_to_ai")? == 1,
        term_count: r.get("term_count")?,
        session_count: r.get("session_count")?,
    })
}

pub fn get_project(store: &Store, id: i64) -> Result<Option<Project>> {
    Ok(list_projects(store)?
        .into_iter()
        .find(|p| p.glossary_project_id == id))
}

/// (so thuat ngu, so phien) se bi anh huong khi xoa du an, de hop xac nhan neu dung so that (AC-N7.1.3).
pub fn project_delete_impact(store: &Store, id: i64) -> Result<(i64, i64)> {
    get_project(store, id)?
        .map(|p| (p.term_count, p.session_count))
        .ok_or(FeatureError::NotFound("du an"))
}

/// Xoa du an: thuat ngu cua du an bi xoa (CASCADE), phien con nguyen chi mat lien ket (SET NULL).
pub fn delete_project(store: &Store, id: i64) -> Result<bool> {
    Ok(store.conn().execute(
        "DELETE FROM glossary_projects WHERE glossary_project_id = ?1",
        [id],
    )? > 0)
}

/// Gan hoac go du an cua mot phien (AC-N7.3.2). Khong dong vao phu de, ban dich, thuat ngu cuoc hop.
pub fn set_session_project(store: &Store, session_id: &str, project_id: Option<i64>) -> Result<()> {
    if let Some(p) = project_id {
        check_scope_exists(store, &Scope::Project(p))?;
    }
    let n = store.conn().execute(
        "UPDATE sessions SET glossary_project_id = ?2 WHERE session_id = ?1",
        params![session_id, project_id],
    )?;
    if n == 0 {
        return Err(FeatureError::NotFound("phien"));
    }
    Ok(())
}

pub fn session_project(store: &Store, session_id: &str) -> Result<Option<i64>> {
    Ok(store
        .conn()
        .query_row(
            "SELECT glossary_project_id FROM sessions WHERE session_id = ?1",
            [session_id],
            |r| r.get(0),
        )
        .optional()?
        .flatten())
}

/// Phien nhan cac muc "nhap" cuoc hop (nhap truoc khi phien co). Tra so muc nhan.
pub fn adopt_drafts(store: &Store, session_id: &str) -> Result<usize> {
    let conn = store.conn();
    // Phien moi nen khong co muc cuoc hop san; xoa muc nhap trung chu voi muc cua phien cho chac (chi muc duy nhat).
    conn.execute(
        "DELETE FROM glossary_terms WHERE scope = 'meeting' AND session_id IS NULL
           AND EXISTS (SELECT 1 FROM glossary_terms o WHERE o.scope = 'meeting' AND o.session_id = ?1
                       AND o.term_source = glossary_terms.term_source COLLATE NOCASE
                       AND o.source_lang = glossary_terms.source_lang COLLATE NOCASE
                       AND o.target_lang = glossary_terms.target_lang COLLATE NOCASE)",
        [session_id],
    )?;
    Ok(conn.execute(
        "UPDATE glossary_terms SET session_id = ?1 WHERE scope = 'meeting' AND session_id IS NULL",
        [session_id],
    )?)
}

/// Cach xu ly khi dich da co chu nguon do (AC-N7.3.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnConflict {
    /// Khong lam gi, tra `Exists` de giao dien hoi.
    Ask,
    /// Giu muc cu.
    Keep,
    /// Thay muc cu bang muc nay.
    Replace,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Promoted {
    /// Da sao chep (muc moi co id nay); ban goc con nguyen.
    Copied(i64),
    /// Dich da co muc nay (id), chua doi gi.
    Exists(i64),
    /// Da thay muc cu (id) bang noi dung muc nay.
    Replaced(i64),
}

/// "Dua len Du an / Chung": SAO CHEP mot muc sang `to`, khong mat ban goc, khong tao muc trung.
pub fn promote_term(
    store: &Store,
    id: i64,
    to: &Scope,
    on_conflict: OnConflict,
) -> Result<Promoted> {
    let t = get_term(store, id)?.ok_or(FeatureError::NotFound("thuat ngu"))?;
    let new = NewTerm {
        term_source: t.term_source.clone(),
        term_target: t.term_target.clone(),
        is_keep_original: t.is_keep_original,
        term_kind: t.term_kind.clone(),
        added_from: t.added_from.clone(),
        source_lang: t.source_lang.clone(),
        target_lang: t.target_lang.clone(),
        is_pinned: false,
    };
    match add_term_in(store, to, &new) {
        Ok(new_id) => Ok(Promoted::Copied(new_id)),
        Err(FeatureError::Duplicate(existing)) => match on_conflict {
            OnConflict::Ask | OnConflict::Keep => Ok(Promoted::Exists(existing)),
            OnConflict::Replace => {
                update_term_full(
                    store,
                    existing,
                    &TermUpdate {
                        term_source: t.term_source,
                        term_target: t.term_target,
                        is_keep_original: t.is_keep_original,
                        term_kind: t.term_kind,
                        is_pinned: get_term(store, existing)?.is_some_and(|x| x.is_pinned),
                    },
                )?;
                Ok(Promoted::Replaced(existing))
            }
        },
        Err(e) => Err(e),
    }
}

// ---------------------------------------------------------------- CSV (AC-04.2, US-N7-05, US-N7-06)

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct CsvReport {
    pub imported: usize,
    /// So dong (bat dau tu 1) bi trung.
    pub duplicate_lines: Vec<usize>,
    /// So dong (bat dau tu 1) sai dinh dang (thieu cot, qua dai, kind/pinned sai, bang day).
    pub invalid_lines: Vec<usize>,
}

/// Gia tri mac dinh cho cot thieu (AC-N7.5.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvDefaults {
    pub source_lang: String,
    pub target_lang: String,
}

/// Tach mot dong CSV theo `delim`; ngoac kep `"..."` voi `""` la mot dau ngoac. `None` khi ngoac kep khong dong.
fn split_csv_line(line: &str, delim: char) -> Option<Vec<String>> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_q = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, in_q) {
            ('"', true) if chars.peek() == Some(&'"') => {
                cur.push('"');
                chars.next();
            }
            ('"', _) => in_q = !in_q,
            (d, false) if d == delim => out.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    if in_q {
        return None;
    }
    out.push(cur);
    Some(out)
}

/// Dem dau phay va cham phay NGOAI ngoac kep trong mot dong.
fn unquoted_delims(line: &str) -> (usize, usize) {
    let (mut commas, mut semis, mut in_q) = (0, 0, false);
    for c in line.chars() {
        match c {
            '"' => in_q = !in_q,
            ',' if !in_q => commas += 1,
            ';' if !in_q => semis += 1,
            _ => {}
        }
    }
    (commas, semis)
}

const FORMULA: [char; 4] = ['=', '+', '-', '@'];

/// Go dau `'` chong cong thuc them luc xuat (AC-N7.6.4): `'=x` -> `=x`, `''=x` -> `'=x`.
fn unguard(cell: &str) -> String {
    if let Some(rest) = cell.strip_prefix('\'') {
        if rest.trim_start_matches('\'').starts_with(FORMULA) {
            return rest.to_string();
        }
    }
    cell.to_string()
}

/// Them dau `'` neu o co the bi bang tinh hieu la cong thuc.
fn guard(cell: &str) -> String {
    if cell.trim_start_matches('\'').starts_with(FORMULA) {
        format!("'{cell}")
    } else {
        cell.to_string()
    }
}

fn parse_pinned(s: &str) -> Option<bool> {
    match s.trim().to_lowercase().as_str() {
        "" | "0" | "no" | "false" => Some(false),
        "1" | "yes" | "true" => Some(true),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Col {
    Source,
    Target,
    Kind,
    Pinned,
    SourceLang,
    TargetLang,
}

fn col_of(name: &str) -> Option<Col> {
    Some(match name.trim().to_lowercase().as_str() {
        "source" => Col::Source,
        "target" => Col::Target,
        "kind" => Col::Kind,
        "pinned" => Col::Pinned,
        "source_lang" => Col::SourceLang,
        "target_lang" => Col::TargetLang,
        _ => return None,
    })
}

/// Nhap CSV 2 cot (nguon, dich) vao pham vi Chung (giu nguyen nghia truoc N-7).
pub fn import_csv(
    store: &Store,
    csv: &str,
    source_lang: &str,
    target_lang: &str,
) -> Result<CsvReport> {
    import_csv_in(
        store,
        &Scope::Global,
        csv,
        &CsvDefaults {
            source_lang: source_lang.into(),
            target_lang: target_lang.into(),
        },
    )
}

/// Nhap tu byte da doc: tu choi tep > 2 MB hoac khong phai van ban UTF-8 truoc khi phan tich (AC-N7.5.8).
pub fn import_csv_bytes_in(
    store: &Store,
    scope: &Scope,
    bytes: &[u8],
    d: &CsvDefaults,
) -> Result<CsvReport> {
    if bytes.len() > MAX_CSV_BYTES {
        return Err(FeatureError::Invalid("csv_too_large"));
    }
    if bytes.contains(&0) {
        return Err(FeatureError::Invalid("csv_not_text"));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| FeatureError::Invalid("csv_not_text"))?;
    import_csv_in(store, scope, text, d)
}

/// Nhap CSV vao `scope` trong MOT giao dich (AC-N7.5.x): cot theo hang tieu de (`source,target,kind,pinned,
/// source_lang,target_lang`) hoac 2 cot nguon,dich khong tieu de; tu nhan dau phay/cham phay; dong hong chi bi
/// bo va bao so dong; `glossary_full` hoac loi he thong hoan tac toan bo.
pub fn import_csv_in(
    store: &Store,
    scope: &Scope,
    csv: &str,
    d: &CsvDefaults,
) -> Result<CsvReport> {
    if csv.len() > MAX_CSV_BYTES {
        return Err(FeatureError::Invalid("csv_too_large"));
    }
    check_scope_exists(store, scope)?;
    let text = csv.trim_start_matches('\u{feff}');
    let lines: Vec<(usize, &str)> = text
        .lines()
        .enumerate()
        .map(|(i, l)| (i + 1, l))
        .filter(|(_, l)| !l.trim().is_empty())
        .collect();
    let Some(&(_, first)) = lines.first() else {
        return Ok(CsvReport::default());
    };
    let (commas, semis) = unquoted_delims(first);
    if commas > 0 && semis > 0 {
        return Err(FeatureError::Invalid("csv_format"));
    }
    let delim = if semis > 0 { ';' } else { ',' };
    // Hang tieu de: ten cot moi (>= 1 ten nhan ra) hoac kieu cu `en|source|term` o cot 1.
    // Dong dau hong (ngoac kep khong dong) khong phai tieu de: se bi bao la dong sai o vong lap duoi.
    let first_cols = split_csv_line(first, delim).unwrap_or_default();
    let named: Vec<Option<Col>> = first_cols.iter().map(|c| col_of(c)).collect();
    let has_named_header = named.iter().any(Option::is_some);
    let old_header = !has_named_header
        && first_cols.len() == 2
        && matches!(
            first_cols[0].trim().to_lowercase().as_str(),
            "en" | "source" | "term"
        );
    let cols: Vec<Option<Col>> = if has_named_header {
        named
    } else {
        vec![Some(Col::Source), Some(Col::Target)]
    };
    let skip_first = has_named_header || old_header;

    let conn = store.conn();
    let mut report = CsvReport::default();
    conn.execute_batch("BEGIN IMMEDIATE")?;
    let result = (|| -> Result<()> {
        for (idx, (line_no, raw)) in lines.iter().enumerate() {
            if idx == 0 && skip_first {
                continue;
            }
            let Some(cells) = split_csv_line(raw, delim) else {
                report.invalid_lines.push(*line_no);
                continue;
            };
            if cells.len() != cols.len() {
                report.invalid_lines.push(*line_no);
                continue;
            }
            let mut source = "";
            let mut target = "";
            let mut kind = "term";
            let mut pinned_raw = "";
            let mut s_lang = d.source_lang.as_str();
            let mut t_lang = d.target_lang.as_str();
            for (c, v) in cols.iter().zip(&cells) {
                match c {
                    Some(Col::Source) => source = v.trim(),
                    Some(Col::Target) => target = v.trim(),
                    Some(Col::Kind) if !v.trim().is_empty() => kind = v.trim(),
                    Some(Col::Pinned) => pinned_raw = v,
                    Some(Col::SourceLang) if !v.trim().is_empty() => s_lang = v.trim(),
                    Some(Col::TargetLang) if !v.trim().is_empty() => t_lang = v.trim(),
                    _ => {}
                }
            }
            let kind = kind.to_lowercase();
            let (source, target) = (unguard(source), unguard(target));
            let Some(pinned) = parse_pinned(pinned_raw) else {
                report.invalid_lines.push(*line_no);
                continue;
            };
            if !KINDS.contains(&kind.as_str()) {
                report.invalid_lines.push(*line_no);
                continue;
            }
            let mut t = if target.is_empty() {
                NewTerm::keep_original(&source, s_lang, t_lang)
            } else {
                NewTerm::translated(&source, &target, s_lang, t_lang)
            };
            t.added_from = "csv".into();
            t.term_kind = kind;
            t.is_pinned = pinned;
            match add_term_in(store, scope, &t) {
                Ok(_) => report.imported += 1,
                Err(FeatureError::Duplicate(_)) => report.duplicate_lines.push(*line_no),
                Err(FeatureError::Invalid("glossary_full")) => {
                    return Err(FeatureError::Invalid("glossary_full"))
                }
                Err(FeatureError::Invalid(_)) => report.invalid_lines.push(*line_no),
                Err(e) => return Err(e),
            }
        }
        Ok(())
    })();
    match result {
        Ok(()) => {
            conn.execute_batch("COMMIT")?;
            Ok(report)
        }
        Err(e) => {
            let _ = conn.execute_batch("ROLLBACK");
            Err(e)
        }
    }
}

fn csv_cell(v: &str) -> String {
    let v = guard(v);
    if v.contains([',', ';', '"', '\n', '\r']) || v != v.trim() {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v
    }
}

/// Xuat mot pham vi ra CSV UTF-8 co BOM, dau phay, hang tieu de day du (AC-N7.6.1, AC-N7.6.4).
pub fn export_csv(store: &Store, scope: &Scope) -> Result<String> {
    check_scope_exists(store, scope)?;
    let (sc, pid, sid) = scope.parts();
    let mut st = store.conn().prepare(&format!(
        "SELECT * FROM glossary_terms WHERE {SCOPE_WHERE} ORDER BY glossary_term_id"
    ))?;
    let terms: Vec<GlossaryTerm> = st
        .query_map(params![pid, sid, sc], term_from)?
        .collect::<rusqlite::Result<_>>()?;
    let mut out = String::from("\u{feff}source,target,kind,pinned,source_lang,target_lang\r\n");
    for t in &terms {
        let target = if t.is_keep_original {
            ""
        } else {
            t.term_target.as_deref().unwrap_or("")
        };
        out.push_str(&format!(
            "{},{},{},{},{},{}\r\n",
            csv_cell(&t.term_source),
            csv_cell(target),
            t.term_kind,
            t.is_pinned as i32,
            csv_cell(&t.source_lang),
            csv_cell(&t.target_lang)
        ));
    }
    Ok(out)
}

// ---------------------------------------------------------------- Bo hieu luc va Soniox context (AC-04.1, US-N7-04, US-N7-09)

/// Muc cua cuoc hop tham gia bo hieu luc.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Meeting {
    /// Khong dung muc cuoc hop.
    None,
    /// Muc "nhap" cho phien sap ghi (chua co session_id).
    Draft,
    /// Muc cua mot phien cu the.
    Session(String),
}

/// Dau vao tinh bo hieu luc.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub target_lang: String,
    /// Rong = moi ngon ngu nguon.
    pub listen_langs: Vec<String>,
    pub project_id: Option<i64>,
    pub meeting: Meeting,
    /// `true` khi dung de GUI Soniox: ton trong cong tat "Gui thuat ngu cua du an nay toi Soniox".
    pub for_soniox: bool,
}

impl Request {
    /// Yeu cau cua dong chay cu (chi Chung): hanh vi y het truoc N-7.
    pub fn global_only(target_lang: &str, listen_langs: &[String]) -> Self {
        Self {
            target_lang: target_lang.into(),
            listen_langs: listen_langs.to_vec(),
            project_id: None,
            meeting: Meeting::None,
            for_soniox: true,
        }
    }
}

/// So muc hieu luc (sau khi bo muc thua) theo pham vi.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScopeCounts {
    pub global: usize,
    pub project: usize,
    pub meeting: usize,
}

/// Mot muc bi thang boi muc khac cung chu nguon (AC-N7.4.2, AC-N7.7.5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conflict {
    pub glossary_term_id: i64,
    pub source: String,
    /// Pham vi cua muc bi bo: `global`, `project`, `meeting`.
    pub scope: String,
    /// Pham vi cua muc thang.
    pub winner_scope: String,
    /// `true` khi khac ngon ngu nguon ("Xung dot ngon ngu nguon"); `false` khi chi bi pham vi hep hon thay.
    pub lang_conflict: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SonioxContext {
    /// `None` khi khong co muc nao de gui (AC-04.1 e: khong gui khoa `context`).
    pub context: Option<Value>,
    pub sent: usize,
    /// So muc hieu luc khong gui duoc vi vuot tran ky tu (AC-04.1 d, g).
    pub skipped: usize,
    /// Id cac muc da gui, theo thu tu, de goi `mark_used`.
    pub sent_ids: Vec<i64>,
    /// `sent + skipped`: so muc hieu luc (muc bi thang khong tinh).
    pub total: usize,
    pub by_scope: ScopeCounts,
    pub conflicts: Vec<Conflict>,
    /// So ky tu cua JSON `context` da dung (tran `MAX_CONTEXT_CHARS`).
    pub chars: usize,
}

fn scope_rank(s: &str) -> u8 {
    match s {
        "meeting" => 0,
        "project" => 1,
        _ => 2,
    }
}

/// Thu tu gui (AC-N7.8.1, muc 4): ghim, roi pham vi (cuoc hop, du an, Chung), roi `last_used_at` moi nhat
/// (chua dung xep sau), `updated_at`, id lon hon.
fn send_order(a: &GlossaryTerm, b: &GlossaryTerm) -> std::cmp::Ordering {
    b.is_pinned
        .cmp(&a.is_pinned)
        .then(scope_rank(&a.scope).cmp(&scope_rank(&b.scope)))
        .then(usage_order(a, b))
}

fn usage_order(a: &GlossaryTerm, b: &GlossaryTerm) -> std::cmp::Ordering {
    a.last_used_at
        .is_none()
        .cmp(&b.last_used_at.is_none())
        .then(b.last_used_at.cmp(&a.last_used_at))
        .then(b.updated_at.cmp(&a.updated_at))
        .then(b.glossary_term_id.cmp(&a.glossary_term_id))
}

/// Bo hieu luc (da bo muc thua, chua ap tran): `(thang theo thu tu gui, bi thang)`.
fn effective_inner(
    store: &Store,
    req: &Request,
    filter_lang: bool,
) -> Result<(Vec<GlossaryTerm>, Vec<Conflict>)> {
    let project = match req.project_id {
        Some(id) => get_project(store, id)?,
        None => None,
    };
    let use_global = project.as_ref().is_none_or(|p| p.use_global);
    let include_project = project
        .as_ref()
        .is_some_and(|p| !req.for_soniox || p.send_to_soniox);
    let meeting_blocked = req.for_soniox && project.as_ref().is_some_and(|p| !p.send_to_soniox);
    let (include_meeting, meeting_sid): (bool, Option<&str>) = match (&req.meeting, meeting_blocked)
    {
        (_, true) | (Meeting::None, _) => (false, None),
        (Meeting::Draft, false) => (true, None),
        (Meeting::Session(s), false) => (true, Some(s.as_str())),
    };
    let mut st = store.conn().prepare(
        "SELECT * FROM glossary_terms
         WHERE (scope = 'global' AND ?1 = 1)
            OR (scope = 'project' AND project_id IS ?2 AND ?3 = 1)
            OR (scope = 'meeting' AND ?4 = 1 AND session_id IS ?5)",
    )?;
    let rows = st.query_map(
        params![
            use_global as i64,
            project.as_ref().map(|p| p.glossary_project_id),
            include_project as i64,
            include_meeting as i64,
            meeting_sid
        ],
        term_from,
    )?;
    let mut cands: Vec<GlossaryTerm> = Vec::new();
    for r in rows {
        let t = r?;
        if filter_lang
            && !(t.target_lang.eq_ignore_ascii_case(&req.target_lang)
                && (req.listen_langs.is_empty()
                    || req
                        .listen_langs
                        .iter()
                        .any(|l| l.eq_ignore_ascii_case(&t.source_lang))))
        {
            continue;
        }
        cands.push(t);
    }
    // Nhom theo chu nguon (khong phan biet hoa thuong); thang = pham vi hep hon, roi ghim, roi thu tu dung.
    let mut groups: HashMap<String, Vec<GlossaryTerm>> = HashMap::new();
    for t in cands {
        groups
            .entry(t.term_source.to_lowercase())
            .or_default()
            .push(t);
    }
    let mut winners = Vec::with_capacity(groups.len());
    let mut conflicts = Vec::new();
    for (_, mut g) in groups {
        g.sort_by(|a, b| {
            scope_rank(&a.scope)
                .cmp(&scope_rank(&b.scope))
                .then(b.is_pinned.cmp(&a.is_pinned))
                .then(usage_order(a, b))
        });
        let mut it = g.into_iter();
        let w = it.next().expect("nhom khong rong");
        for l in it {
            conflicts.push(Conflict {
                glossary_term_id: l.glossary_term_id,
                lang_conflict: !l.source_lang.eq_ignore_ascii_case(&w.source_lang),
                source: l.term_source,
                scope: l.scope,
                winner_scope: w.scope.clone(),
            });
        }
        winners.push(w);
    }
    winners.sort_by(send_order);
    conflicts.sort_by(|a, b| {
        a.source
            .to_lowercase()
            .cmp(&b.source.to_lowercase())
            .then(a.glossary_term_id.cmp(&b.glossary_term_id))
    });
    Ok((winners, conflicts))
}

/// Bo hieu luc (chua ap tran ky tu) theo thu tu gui, de xem va kiem.
pub fn effective(store: &Store, req: &Request) -> Result<Vec<GlossaryTerm>> {
    Ok(effective_inner(store, req, true)?.0)
}

fn json_chars(v: &Value) -> usize {
    v.to_string().chars().count()
}

/// Dung `context` gui Soniox (AC-N7.4.1): `terms` (nguon) va `translation_terms` (`{source,target}`),
/// cung so muc, cung thu tu. Gui lan luot theo thu tu uu tien tu khi muc ke tiep lam JSON vuot
/// `MAX_CONTEXT_CHARS`; tu muc dau tien khong vua tro di KHONG gui them (khong nhat muc ngan hon).
/// Dung chung cho "Xem truoc" va luc mo luong, nen so lieu hai noi luon khop (AC-N7.4.4).
pub fn build_context(store: &Store, req: &Request) -> Result<SonioxContext> {
    let (winners, conflicts) = effective_inner(store, req, true)?;
    let total = winners.len();
    let mut by_scope = ScopeCounts::default();
    for t in &winners {
        match t.scope.as_str() {
            "meeting" => by_scope.meeting += 1,
            "project" => by_scope.project += 1,
            _ => by_scope.global += 1,
        }
    }
    let base = json_chars(&json!({"terms": [], "translation_terms": []}));
    let mut src: Vec<Value> = Vec::new();
    let mut pairs: Vec<Value> = Vec::new();
    let mut ids = Vec::new();
    let mut size = base;
    for t in &winners {
        let target = if t.is_keep_original {
            t.term_source.clone()
        } else {
            t.term_target
                .clone()
                .unwrap_or_else(|| t.term_source.clone())
        };
        let s = json!(t.term_source);
        let p = json!({"source": t.term_source, "target": target});
        // Moi mang them dau phay tu muc thu hai.
        let add = json_chars(&s) + json_chars(&p) + if src.is_empty() { 0 } else { 2 };
        if size + add > MAX_CONTEXT_CHARS {
            break;
        }
        size += add;
        src.push(s);
        pairs.push(p);
        ids.push(t.glossary_term_id);
    }
    let sent = src.len();
    let context = (sent > 0).then(|| json!({"terms": src, "translation_terms": pairs}));
    Ok(SonioxContext {
        context,
        sent,
        skipped: total - sent,
        sent_ids: ids,
        total,
        by_scope,
        conflicts,
        chars: if sent == 0 { 0 } else { size },
    })
}

/// Giong truoc N-7: chi pham vi Chung.
pub fn build_soniox_context(
    store: &Store,
    target_lang: &str,
    listen_langs: &[String],
) -> Result<SonioxContext> {
    build_context(store, &Request::global_only(target_lang, listen_langs))
}

/// Ghi so muc gui/khong gui vao phien (AC-N7.9.2). Chi ghi SO, khong ghi chu thuat ngu (AC-N7.11.5).
pub fn set_vocabulary_counts(
    store: &Store,
    session_id: &str,
    sent: usize,
    skipped: usize,
) -> Result<()> {
    store.conn().execute(
        "UPDATE sessions SET vocabulary_sent_count = ?2, vocabulary_skipped_count = ?3 WHERE session_id = ?1",
        params![session_id, sent as i64, skipped as i64],
    )?;
    Ok(())
}

// ---------------------------------------------------------------- Bao cao kiem thuat ngu (US-N7-08)

#[derive(Debug, Clone, PartialEq)]
pub struct CheckRow {
    pub term: GlossaryTerm,
    /// So dong phu de goc co chu nguon (theo ranh gioi chu, khong phan biet hoa thuong).
    pub source_lines: usize,
    /// Trong do so dong co ban dich quy dinh trong phan dich cua CUNG dong.
    pub matched_lines: usize,
}

/// Co `needle` (da ha chu thuong) trong `hay` (da ha chu thuong) theo ranh gioi chu hay khong.
fn has_word(hay: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }
    hay.match_indices(needle).any(|(i, _)| {
        let before = hay[..i]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric());
        let after = hay[i + needle.len()..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphanumeric());
        before && after
    })
}

struct LowerLine {
    id: i64,
    lang: Option<String>,
    src: String,
    dst: String,
}

fn load_lines(store: &Store, session_id: &str) -> Result<Vec<LowerLine>> {
    Ok(store
        .list_caption_lines(session_id)?
        .into_iter()
        .filter(|l| l.line_type == "speech")
        .filter_map(|l| {
            Some(LowerLine {
                id: l.caption_line_id,
                lang: l.source_lang,
                src: l.source_text?.to_lowercase(),
                dst: l.translated_text.unwrap_or_default().to_lowercase(),
            })
        })
        .collect())
}

fn term_matches_line(t: &GlossaryTerm, src_lc: &str, l: &LowerLine) -> bool {
    l.lang
        .as_deref()
        .is_none_or(|x| x.eq_ignore_ascii_case(&t.source_lang))
        && has_word(&l.src, src_lc)
}

fn session_request(store: &Store, session_id: &str) -> Result<Request> {
    let (target, listen): (String, String) = store
        .conn()
        .query_row(
            "SELECT target_lang, listen_langs FROM sessions WHERE session_id = ?1",
            [session_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?
        .ok_or(FeatureError::NotFound("phien"))?;
    let listen_langs: Vec<String> = serde_json::from_str(&listen).unwrap_or_default();
    Ok(Request {
        target_lang: target,
        listen_langs,
        project_id: session_project(store, session_id)?,
        meeting: Meeting::Session(session_id.to_string()),
        for_soniox: false,
    })
}

/// Bao cao kiem cuc bo sau phien (AC-N7.8.3): voi moi muc co ban dich trong bo hieu luc cua phien, dem so dong
/// co chu nguon va so dong co ban dich quy dinh o CUNG dong. Khong goi mang, khong goi AI. Muc ghim len dau.
pub fn check_session(store: &Store, session_id: &str) -> Result<Vec<CheckRow>> {
    let req = session_request(store, session_id)?;
    let terms: Vec<GlossaryTerm> = effective_inner(store, &req, true)?
        .0
        .into_iter()
        .filter(|t| !t.is_keep_original && t.term_target.is_some())
        .collect();
    let lines = load_lines(store, session_id)?;
    let mut rows = Vec::with_capacity(terms.len());
    for t in terms {
        let src_lc = t.term_source.to_lowercase();
        let dst_lc = t.term_target.as_deref().unwrap_or("").to_lowercase();
        let (mut n, mut m) = (0, 0);
        for l in &lines {
            if term_matches_line(&t, &src_lc, l) {
                n += 1;
                if has_word(&l.dst, &dst_lc) {
                    m += 1;
                }
            }
        }
        rows.push(CheckRow {
            term: t,
            source_lines: n,
            matched_lines: m,
        });
    }
    Ok(rows)
}

/// Cac dong co chu nguon nhung CHUA co ban dich quy dinh (nut "Xem cac dong", AC-N7.8.3).
pub fn check_session_lines(
    store: &Store,
    session_id: &str,
    term_id: i64,
) -> Result<Vec<rlt_store::CaptionLine>> {
    let t = get_term(store, term_id)?.ok_or(FeatureError::NotFound("thuat ngu"))?;
    let src_lc = t.term_source.to_lowercase();
    let dst_lc = t.term_target.as_deref().unwrap_or("").to_lowercase();
    let lows = load_lines(store, session_id)?;
    let bad: std::collections::HashSet<i64> = lows
        .iter()
        .filter(|l| term_matches_line(&t, &src_lc, l) && !has_word(&l.dst, &dst_lc))
        .map(|l| l.id)
        .collect();
    Ok(store
        .list_caption_lines(session_id)?
        .into_iter()
        .filter(|l| bad.contains(&l.caption_line_id))
        .collect())
}

// ---------------------------------------------------------------- Tu moi gap (AC-19.6) va luu nhanh (AC-19.4, 19.7)

/// Luu nhanh tu bo chon tren dong phu de; luu ngay ke ca moi gap 1 lan (AC-19.7).
pub fn quick_save(store: &Store, t: &NewTerm) -> Result<i64> {
    quick_save_in(store, &Scope::Global, t)
}

/// Luu nhanh vao mot pham vi (AC-N7.2.5).
pub fn quick_save_in(store: &Store, scope: &Scope, t: &NewTerm) -> Result<i64> {
    let mut t = t.clone();
    t.added_from = "quick_save".into();
    add_term_in(store, scope, &t)
}

/// Quet mot phien tim ten rieng viet hoa (khong dung dau cau) lap >= 3 lan va chua co trong bang;
/// ghi vao `vocabulary_suggestions` (origin auto). Tra so goi y moi. Chi chay sau khi Dung phien (AC-19.6).
pub fn detect_new_words(store: &Store, session_id: &str, lang: &str, now: &str) -> Result<usize> {
    let lines = store.list_caption_lines(session_id)?;
    // "Da biet" chi tinh trong bo hieu luc cua phien (Chung, du an, cuoc hop), khong tinh muc cua du an khac.
    let known: std::collections::HashSet<String> = match session_request(store, session_id) {
        Ok(req) => effective_inner(store, &req, false)?
            .0
            .into_iter()
            .map(|t| t.term_source.to_lowercase())
            .collect(),
        Err(_) => effective_inner(store, &Request::global_only("", &[]), false)?
            .0
            .into_iter()
            .map(|t| t.term_source.to_lowercase())
            .collect(),
    };
    // key (chu thuong) -> (so lan, chu hien thi, dong dau)
    let mut counts: HashMap<String, (i64, String, i64)> = HashMap::new();
    for l in &lines {
        let Some(text) = l.source_text.as_deref() else {
            continue;
        };
        for (idx, raw) in text.split_whitespace().enumerate() {
            let w = raw.trim_matches(|c: char| !c.is_alphanumeric());
            let starts_upper = w.chars().next().is_some_and(char::is_uppercase);
            if idx == 0 || w.chars().count() < 2 || !starts_upper {
                continue; // dau cau co the viet hoa; chi tinh chu giua cau
            }
            let e = counts
                .entry(w.to_lowercase())
                .or_insert((0, w.to_string(), l.caption_line_id));
            e.0 += 1;
        }
    }
    let mut keys: Vec<_> = counts.into_iter().filter(|(_, v)| v.0 >= 3).collect();
    keys.sort_by(|a, b| a.0.cmp(&b.0));
    let conn = store.conn();
    let mut added = 0;
    for (_, (n, word, first_line)) in keys {
        if known.contains(&word.to_lowercase()) {
            continue;
        }
        added += conn.execute(
            "INSERT OR IGNORE INTO vocabulary_suggestions
                (session_id, term, occurrence_count, first_caption_line_id, origin, lang, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, 'auto', ?5, ?6, ?6)",
            params![session_id, word, n, first_line, lang, now],
        )?;
    }
    Ok(added)
}

/// Goi y chua xu ly cua mot phien.
pub fn list_new_word_suggestions(store: &Store, session_id: &str) -> Result<Vec<(String, i64)>> {
    let mut st = store.conn().prepare(
        "SELECT term, occurrence_count FROM vocabulary_suggestions
         WHERE session_id = ?1 AND suggestion_status = 'new' ORDER BY occurrence_count DESC, term",
    )?;
    let rows = st.query_map([session_id], |r| Ok((r.get(0)?, r.get(1)?)))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}
