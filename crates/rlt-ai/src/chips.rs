//! Chip hanh dong nhanh tu cau hinh (spec-hanh-dong-nhanh.md, US-160, US-161, US-163, US-165).
//!
//! Bang `ai_chips`: thu tu, ten, prompt, khung thoi gian. Chip co `origin` (summary, explain, action_items, what_now)
//! co mac dinh trong ma: `name` NULL = theo chuoi giao dien, `prompt_text` NULL = prompt mac dinh tieng Anh. Chip tu tao
//! (`origin` NULL) bat buoc co ten va prompt. Moi luat do dai/trung ten/bien sai duoc kiem o day (phia loi), khong chi o giao dien.

use crate::chip_vars::{self, Segment, VarContext};
use crate::error::{AiError, Result};
use crate::settings::{self, ChipEnv};
use rlt_store::Store;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

const NOW: &str = "strftime('%Y-%m-%dT%H:%M:%fZ','now')";
pub const MAX_CHIPS: usize = 8;
pub const NAME_MAX: usize = 24;
pub const PROMPT_MAX: usize = 1000;
/// Noi dung gui di sau khi thay bien (AC-162.6).
pub const EXPANDED_MAX: usize = 1500;
pub const WINDOW_MAX: i64 = 120;
const DEFAULT_ORIGINS: [&str; 3] = ["summary", "explain", "action_items"];

const P_SUMMARY: &str = "Summarise this transcript in 5 bullet points, naming the key decisions and who is responsible. Reply in %reply_lang%.";
const P_EXPLAIN: &str = "Explain the selected passage in simple language; if nothing is selected, explain the most recent content. Reply in %reply_lang%.";
const P_ACTIONS: &str = "List the action items in the transcript, with the owner and deadline when available. Reply in %reply_lang%.";
const P_WHAT_NOW: &str = "You are helping %my_name% during a live meeting (%session_lang_pair%). The meeting clock reads %now%. Focus on the last %recent_minutes% minutes (from %recent_from%); use earlier lines only as background. Give three short parts. 1) Context: what is being discussed now and why it matters. 2) What to do now: the one to three most useful things to do or prepare next. 3) My turn: if a question was put to me, or speaking up would help, give a short script I can read aloud in %source_lang%; if nothing is needed, write \"Nothing needed from you right now\". Write each part in %reply_langs%, in that order, one block per language. Use only facts from the transcript and say so when something is unclear.";

/// Prompt mac dinh cua mot nguon (tieng Anh duy nhat, AC-164.1).
pub fn default_prompt(origin: &str) -> Option<&'static str> {
    Some(match origin {
        "summary" => P_SUMMARY,
        "explain" => P_EXPLAIN,
        "action_items" => P_ACTIONS,
        "what_now" => P_WHAT_NOW,
        _ => return None,
    })
}

/// Khung thoi gian mac dinh cua mot nguon (AC-163.1: "What now" 10 phut).
pub fn default_window(origin: &str) -> i64 {
    if origin == "what_now" {
        10
    } else {
        0
    }
}

/// Ten mac dinh theo ngon ngu giao dien (chi en va pt-PT).
pub fn default_name(origin: &str, ui_lang: Option<&str>) -> Option<&'static str> {
    let pt = ui_lang.is_some_and(|l| l.trim().to_ascii_lowercase().starts_with("pt"));
    Some(match (origin, pt) {
        ("summary", false) => "Summarise",
        ("explain", false) => "Explain",
        ("action_items", false) => "Action items",
        ("what_now", false) => "What now",
        ("summary", true) => "Resumir",
        ("explain", true) => "Explicar",
        ("action_items", true) => "Tarefas",
        ("what_now", true) => "E agora?",
        _ => return None,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChipDto {
    pub id: i64,
    pub position: i64,
    /// `None` = chip tu tao.
    pub origin: Option<String>,
    /// Ten da luu; `None` = theo chuoi giao dien cua `origin`.
    pub name: Option<String>,
    /// Prompt hieu luc (da luu, hoac mac dinh).
    pub prompt: String,
    pub prompt_is_default: bool,
    pub window_minutes: i64,
    /// Tren chip co nguon: khac mac dinh o ten, prompt hoac khung (nut "Reset to default").
    pub can_reset: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChipInput {
    /// `None` = them chip tu tao.
    #[serde(default)]
    pub id: Option<i64>,
    pub name: String,
    pub prompt: String,
    pub window_minutes: i64,
}

/// Mot loi khi kiem ban nhap (hien canh o). `code` la khoa `set.ai.chip.err.<code>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Issue {
    pub code: &'static str,
    /// Ten bien sai (`var_unknown`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub names: Vec<String>,
    /// Bien hop le gan nhat voi ten sai dau tien.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<&'static str>,
    /// So ky tu truong hop xau nhat (`expanded`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n: Option<usize>,
}

impl Issue {
    fn code(code: &'static str) -> Self {
        Issue {
            code,
            names: vec![],
            hint: None,
            n: None,
        }
    }
}

struct Row {
    id: i64,
    position: i64,
    origin: Option<String>,
    name: Option<String>,
    prompt: Option<String>,
    window: i64,
}

fn row_from(r: &rusqlite::Row) -> rusqlite::Result<Row> {
    Ok(Row {
        id: r.get(0)?,
        position: r.get(1)?,
        origin: r.get(2)?,
        name: r.get(3)?,
        prompt: r.get(4)?,
        window: r.get(5)?,
    })
}

const COLS: &str = "ai_chip_id, position, origin, name, prompt_text, window_minutes";

fn rows(st: &Store) -> Result<Vec<Row>> {
    let mut stmt = st.conn().prepare(&format!(
        "SELECT {COLS} FROM ai_chips ORDER BY position, ai_chip_id"
    ))?;
    let v = stmt
        .query_map([], row_from)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(v)
}

fn row(st: &Store, id: i64) -> Result<Row> {
    st.conn()
        .query_row(
            &format!("SELECT {COLS} FROM ai_chips WHERE ai_chip_id = ?1"),
            [id],
            row_from,
        )
        .optional()?
        .ok_or(AiError::Chip("chip_not_found"))
}

fn effective_prompt(r: &Row) -> String {
    r.prompt
        .clone()
        .or_else(|| {
            r.origin
                .as_deref()
                .and_then(default_prompt)
                .map(str::to_string)
        })
        .unwrap_or_default()
}

fn to_dto(r: Row) -> ChipDto {
    let can_reset = r.origin.as_deref().is_some_and(|o| {
        r.name.is_some() || r.prompt.is_some() || r.window != default_window(o)
    });
    ChipDto {
        id: r.id,
        position: r.position,
        prompt: effective_prompt(&r),
        prompt_is_default: r.prompt.is_none() && r.origin.is_some(),
        origin: r.origin,
        name: r.name,
        window_minutes: r.window,
        can_reset,
    }
}

pub fn list(st: &Store) -> Result<Vec<ChipDto>> {
    Ok(rows(st)?.into_iter().map(to_dto).collect())
}

pub fn get(st: &Store, id: i64) -> Result<ChipDto> {
    Ok(to_dto(row(st, id)?))
}

fn effective_name(r: &Row, ui_lang: Option<&str>) -> String {
    r.name
        .clone()
        .or_else(|| {
            r.origin
                .as_deref()
                .and_then(|o| default_name(o, ui_lang))
                .map(str::to_string)
        })
        .unwrap_or_default()
}

fn clean_name(n: &str) -> String {
    n.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Kiem mot ban nhap (khong ghi gi). `own_id` = chip dang sua (de khong tinh trung voi chinh no).
pub fn validate(
    st: &Store,
    own_id: Option<i64>,
    name: &str,
    prompt: &str,
    window_minutes: i64,
    ui_lang: Option<&str>,
) -> Result<Vec<Issue>> {
    let mut out = Vec::new();
    let n = clean_name(name);
    let nl = n.chars().count();
    if nl == 0 {
        out.push(Issue::code("name_empty"));
    } else if nl > NAME_MAX {
        out.push(Issue::code("name_long"));
    } else {
        let lower = n.to_lowercase();
        let dup = rows(st)?
            .iter()
            .filter(|r| Some(r.id) != own_id)
            .any(|r| effective_name(r, ui_lang).to_lowercase() == lower);
        if dup {
            out.push(Issue::code("name_dup"));
        }
    }
    let p = prompt.trim();
    let pl = p.chars().count();
    if pl == 0 {
        out.push(Issue::code("prompt_empty"));
    } else if pl > PROMPT_MAX {
        out.push(Issue::code("prompt_long"));
    }
    if !(0..=WINDOW_MAX).contains(&window_minutes) {
        out.push(Issue::code("window_range"));
    }
    let unknown = chip_vars::unknown_vars(p);
    if !unknown.is_empty() {
        out.push(Issue {
            code: "var_unknown",
            hint: Some(chip_vars::nearest_var(&unknown[0])),
            names: unknown,
            n: None,
        });
    } else if pl > 0 {
        let worst = chip_vars::worst_case_len(p);
        if worst > EXPANDED_MAX {
            out.push(Issue {
                n: Some(worst),
                ..Issue::code("expanded")
            });
        }
    }
    Ok(out)
}

fn now_pos(st: &Store) -> Result<i64> {
    Ok(st
        .conn()
        .query_row("SELECT COALESCE(MAX(position) + 1, 0) FROM ai_chips", [], |r| {
            r.get(0)
        })?)
}

/// Them (`id` None) hoac sua (`id` Some). Tra chip da luu. Loi dau tien tra ve thanh `AiError::Chip(ma)`.
pub fn save(st: &Store, input: &ChipInput, ui_lang: Option<&str>) -> Result<ChipDto> {
    let issues = validate(
        st,
        input.id,
        &input.name,
        &input.prompt,
        input.window_minutes,
        ui_lang,
    )?;
    if let Some(i) = issues.first() {
        return Err(AiError::Chip(chip_error_code(i.code)));
    }
    let name = clean_name(&input.name);
    let prompt = input.prompt.trim().to_string();
    match input.id {
        None => {
            if rows(st)?.len() >= MAX_CHIPS {
                return Err(AiError::Chip("chip_limit_reached"));
            }
            st.conn().execute(
                &format!(
                    "INSERT INTO ai_chips (position, origin, name, prompt_text, window_minutes, created_at, updated_at) \
                     VALUES (?1, NULL, ?2, ?3, ?4, {NOW}, {NOW})"
                ),
                params![now_pos(st)?, name, prompt, input.window_minutes],
            )?;
            get(st, st.conn().last_insert_rowid())
        }
        Some(id) => {
            let cur = row(st, id)?;
            // Chip co nguon: ten/prompt bang mac dinh thi luu NULL de theo giao dien / ban mac dinh moi.
            let (name_v, prompt_v) = match cur.origin.as_deref() {
                Some(o) => {
                    let same_name = [Some("en"), Some("pt-PT")]
                        .iter()
                        .any(|l| default_name(o, *l).is_some_and(|d| d == name));
                    let same_prompt = default_prompt(o).is_some_and(|d| d == prompt);
                    (
                        if same_name { None } else { Some(name) },
                        if same_prompt { None } else { Some(prompt) },
                    )
                }
                None => (Some(name), Some(prompt)),
            };
            st.conn().execute(
                &format!(
                    "UPDATE ai_chips SET name = ?2, prompt_text = ?3, window_minutes = ?4, updated_at = {NOW} \
                     WHERE ai_chip_id = ?1"
                ),
                params![id, name_v, prompt_v, input.window_minutes],
            )?;
            get(st, id)
        }
    }
}

fn chip_error_code(issue: &str) -> &'static str {
    match issue {
        "name_empty" => "chip_name_empty",
        "name_long" => "chip_name_long",
        "name_dup" => "chip_name_dup",
        "prompt_empty" => "chip_prompt_empty",
        "prompt_long" => "chip_prompt_long",
        "window_range" => "chip_window_range",
        "var_unknown" => "chip_var_unknown",
        "expanded" => "chip_expanded",
        _ => "chip_invalid",
    }
}

/// Them chip tu mau ("What now"): ten va prompt NULL (theo mac dinh), khung mac dinh.
pub fn add_template(st: &Store, origin: &str, ui_lang: Option<&str>) -> Result<ChipDto> {
    if origin != "what_now" {
        return Err(AiError::Chip("chip_invalid"));
    }
    let all = rows(st)?;
    if all.len() >= MAX_CHIPS {
        return Err(AiError::Chip("chip_limit_reached"));
    }
    let label = default_name(origin, ui_lang).unwrap_or_default().to_lowercase();
    if all
        .iter()
        .any(|r| effective_name(r, ui_lang).to_lowercase() == label)
    {
        return Err(AiError::Chip("chip_name_dup"));
    }
    st.conn().execute(
        &format!(
            "INSERT INTO ai_chips (position, origin, name, prompt_text, window_minutes, created_at, updated_at) \
             VALUES (?1, ?2, NULL, NULL, ?3, {NOW}, {NOW})"
        ),
        params![now_pos(st)?, origin, default_window(origin)],
    )?;
    get(st, st.conn().last_insert_rowid())
}

fn renumber(st: &Store) -> Result<()> {
    for (i, r) in rows(st)?.iter().enumerate() {
        st.conn().execute(
            "UPDATE ai_chips SET position = ?2 WHERE ai_chip_id = ?1",
            params![r.id, i as i64],
        )?;
    }
    Ok(())
}

/// Xoa chip (ca 3 chip co san, cho phep 0 chip). Lich su chat khong bi dong vao (`chip_label` da chup).
pub fn delete(st: &Store, id: i64) -> Result<()> {
    row(st, id)?;
    st.conn()
        .execute("DELETE FROM ai_chips WHERE ai_chip_id = ?1", [id])?;
    renumber(st)
}

/// Doi cho dung 1 bac: `delta` -1 (len) hoac +1 (xuong). Chip o dau/cuoi thi khong doi gi.
pub fn move_chip(st: &Store, id: i64, delta: i64) -> Result<Vec<ChipDto>> {
    if delta != -1 && delta != 1 {
        return Err(AiError::Chip("chip_invalid"));
    }
    let all = rows(st)?;
    let Some(i) = all.iter().position(|r| r.id == id) else {
        return Err(AiError::Chip("chip_not_found"));
    };
    let j = i as i64 + delta;
    if j >= 0 && (j as usize) < all.len() {
        let (a, b) = (&all[i], &all[j as usize]);
        let conn = st.conn();
        conn.execute(
            "UPDATE ai_chips SET position = ?2 WHERE ai_chip_id = ?1",
            params![a.id, j],
        )?;
        conn.execute(
            "UPDATE ai_chips SET position = ?2 WHERE ai_chip_id = ?1",
            params![b.id, i as i64],
        )?;
    }
    list(st)
}

/// "Reset to default" cho mot chip co nguon: ten, prompt va khung ve mac dinh; vi tri giu nguyen.
pub fn reset(st: &Store, id: i64) -> Result<ChipDto> {
    let cur = row(st, id)?;
    let Some(o) = cur.origin.as_deref() else {
        return Err(AiError::Chip("chip_no_default"));
    };
    st.conn().execute(
        &format!(
            "UPDATE ai_chips SET name = NULL, prompt_text = NULL, window_minutes = ?2, updated_at = {NOW} \
             WHERE ai_chip_id = ?1"
        ),
        params![id, default_window(o)],
    )?;
    get(st, id)
}

/// So chip sau khi khoi phuc 3 chip co san (3 + chip khong thuoc 3 nguon do).
pub fn count_after_restore(st: &Store) -> Result<usize> {
    Ok(3 + rows(st)?
        .iter()
        .filter(|r| !r.origin.as_deref().is_some_and(|o| DEFAULT_ORIGINS.contains(&o)))
        .count())
}

/// "Restore the 3 default chips": 3 chip co san dung 3 vi tri dau theo thu tu goc, tro ve mac dinh; chip khac giu
/// nguyen (ca thu tu) va don xuong sau. Vuot 8 thi bi chan, khong doi gi.
pub fn restore_defaults(st: &Store) -> Result<Vec<ChipDto>> {
    if count_after_restore(st)? > MAX_CHIPS {
        return Err(AiError::Chip("chip_limit_reached"));
    }
    let all = rows(st)?;
    let conn = st.conn();
    conn.execute_batch("SAVEPOINT chip_restore")?;
    let res = (|| -> Result<()> {
        for o in DEFAULT_ORIGINS {
            conn.execute("DELETE FROM ai_chips WHERE origin = ?1", [o])?;
        }
        for (i, o) in DEFAULT_ORIGINS.iter().enumerate() {
            conn.execute(
                &format!(
                    "INSERT INTO ai_chips (position, origin, name, prompt_text, window_minutes, created_at, updated_at) \
                     VALUES (?1, ?2, NULL, NULL, 0, {NOW}, {NOW})"
                ),
                params![i as i64, o],
            )?;
        }
        for (pos, r) in all
            .iter()
            .filter(|r| {
                !r.origin
                    .as_deref()
                    .is_some_and(|o| DEFAULT_ORIGINS.contains(&o))
            })
            .enumerate()
        {
            conn.execute(
                "UPDATE ai_chips SET position = ?2 WHERE ai_chip_id = ?1",
                params![r.id, 3 + pos as i64],
            )?;
        }
        Ok(())
    })();
    match res {
        Ok(()) => conn.execute_batch("RELEASE chip_restore")?,
        Err(e) => {
            let _ = conn.execute_batch("ROLLBACK TO chip_restore; RELEASE chip_restore");
            return Err(e);
        }
    }
    list(st)
}

// ---------- Gui va xem truoc ----------

/// Mot chip da san sang gui: noi dung da thay bien, loai (cho `chip_kind`) va ten chup lai (`chip_label`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub content: String,
    pub kind: String,
    pub label: String,
}

/// Dung chung cho `service.rs` va `javis_ask.rs`: lay chip theo id, thay bien tren phien chinh, chup ten.
pub fn resolve(
    st: &Store,
    chip_id: i64,
    session_id: &str,
    ui_lang: Option<&str>,
    names_on: bool,
) -> Result<Resolved> {
    let r = row(st, chip_id)?;
    // AC-162.3: chip co khung thoi gian ma khung khong co dong nao thi chan, khong gui yeu cau.
    if r.window > 0 && chip_vars::lines_in_window(st, session_id, r.window)? == 0 {
        return Err(AiError::Chip("chip_no_content"));
    }
    let env: ChipEnv = settings::load_chip_env(st)?;
    let ctx = chip_vars::context_for_session(st, session_id, r.window, names_on, ui_lang, &env)?;
    let prompt = effective_prompt(&r);
    Ok(Resolved {
        content: chip_vars::expand(&prompt, &ctx)
            .chars()
            .take(EXPANDED_MAX)
            .collect(),
        kind: r.origin.clone().unwrap_or_else(|| "custom".into()),
        label: effective_name(&r, ui_lang).chars().take(NAME_MAX).collect(),
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct PreviewDto {
    pub segments: Vec<Segment>,
    /// Do dai noi dung da thay (ky tu).
    pub len: usize,
    pub issues: Vec<Issue>,
    /// `sample` | `latest`
    pub source: &'static str,
}

/// Xem truoc tren BAN NHAP chua luu. Khong goi mang, khong ghi nhat ky. `session_id` = phien gan nhat (hoac None
/// thi dung du lieu mau).
pub fn preview(
    st: &Store,
    prompt: &str,
    window_minutes: i64,
    session_id: Option<&str>,
    names_on: bool,
    ui_lang: Option<&str>,
) -> Result<PreviewDto> {
    let env = settings::load_chip_env(st)?;
    let window = window_minutes.clamp(0, WINDOW_MAX);
    let (ctx, source): (VarContext, &'static str) = match session_id {
        Some(s) => (
            chip_vars::context_for_session(st, s, window, names_on, ui_lang, &env)?,
            "latest",
        ),
        None => (
            chip_vars::sample_context(window, names_on, ui_lang, &env),
            "sample",
        ),
    };
    let p = prompt.trim();
    let segments = chip_vars::expand_segments(p, &ctx);
    let len = segments.iter().map(|s| s.text.chars().count()).sum();
    let mut issues = Vec::new();
    let unknown = chip_vars::unknown_vars(p);
    if !unknown.is_empty() {
        issues.push(Issue {
            code: "var_unknown",
            hint: Some(chip_vars::nearest_var(&unknown[0])),
            names: unknown,
            n: None,
        });
    } else {
        let worst = chip_vars::worst_case_len(p);
        if worst > EXPANDED_MAX {
            issues.push(Issue {
                n: Some(worst),
                ..Issue::code("expanded")
            });
        }
    }
    Ok(PreviewDto {
        segments,
        len,
        issues,
        source,
    })
}

/// Phien gan nhat (de nut "My latest session" biet co bat duoc khong).
pub fn latest_session_id(st: &Store) -> Result<Option<String>> {
    Ok(st.list_sessions(1, 0)?.into_iter().next().map(|s| s.session_id))
}
