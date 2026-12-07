//! Xuat bien ban (N-2, US-124/125): bon mau T1-T4, Markdown va Word.
//!
//! Mot danh sach khoi (`Blk`) duy nhat dung chung cho ba dau ra (Markdown, docx, ban xem truoc), nen ba ban luon
//! cung noi dung. Truoc khi dung khoi, bien ban duoc kiem lai co hoc (`sanitize_for_export`, AC-123.7) tren dong
//! nguon that cua phien. Noi dung nguoi dung/AI luon duoc thoat ky tu (Markdown: `md_text`, Word: `docx::esc`).
//! Khong bao gio in chu "da kiem chung" (AC-123.10).

use crate::docx::{self, para, Style, BODY, META, TITLE, TRANS};
use crate::export::{export_session_opts, hms, ContentMode, ExportFormat, Labels};
use crate::minutes::{lines_for_refs, load_source_lines, sanitize_for_export, MinutesDoc, SrcLine};
use crate::{FeatureError, Result};
use rlt_store::Store;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Template {
    /// T1 Ata completa
    Full,
    /// T2 Notas curtas
    Brief,
    /// T3 Lista de tarefas
    Actions,
    /// T4 Ata com origens
    Cited,
}

impl Template {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "full" => Some(Self::Full),
            "brief" => Some(Self::Brief),
            "actions" => Some(Self::Actions),
            "cited" => Some(Self::Cited),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Brief => "brief",
            Self::Actions => "actions",
            Self::Cited => "cited",
        }
    }
    fn has_info(self) -> bool {
        matches!(self, Self::Full | Self::Cited)
    }
    fn has_summary(self) -> bool {
        self != Self::Actions
    }
    fn has_points(self) -> bool {
        self != Self::Actions
    }
    fn has_actions(self) -> bool {
        self != Self::Brief
    }
    fn has_notes(self) -> bool {
        matches!(self, Self::Full | Self::Cited)
    }
    fn source_column(self) -> bool {
        matches!(self, Self::Full | Self::Cited)
    }
}

/// Ngon ngu nhan co dinh trong file xuat (en hoac pt-PT).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MinLang {
    En,
    PtPt,
}

impl MinLang {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "en" => Some(Self::En),
            "pt-PT" => Some(Self::PtPt),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::PtPt => "pt-PT",
        }
    }
    pub fn transcript_labels(self) -> Labels {
        match self {
            Self::En => Labels::en(),
            Self::PtPt => Labels::pt_pt(),
        }
    }
    fn lbl(self) -> MinLabels {
        match self {
            Self::En => MinLabels {
                title: "Meeting minutes",
                date: "Date",
                duration: "Duration",
                language: "Language",
                summary: "Summary",
                points: "Key points",
                actions: "Action items",
                task: "Task",
                owner: "Owner",
                due: "Due",
                source: "Source",
                notes: "Notes",
                none: "None",
                notstated: "Not stated in the recording",
                sources: "Source lines",
                transcript: "Full transcript",
                footer_edited: "Drafted with AI ({provider}) and edited by the user on {date}.",
                footer_plain: "Drafted with AI ({provider}), not edited.",
                translated: "Translated by AI.",
            },
            Self::PtPt => MinLabels {
                title: "Ata da reunião",
                date: "Data",
                duration: "Duração",
                language: "Idioma",
                summary: "Resumo",
                points: "Pontos principais",
                actions: "Tarefas",
                task: "Tarefa",
                owner: "Responsável",
                due: "Prazo",
                source: "Origem",
                notes: "Notas",
                none: "Nenhuma",
                notstated: "Não indicado na gravação",
                sources: "Linhas de origem",
                transcript: "Transcrição completa",
                footer_edited:
                    "Rascunho elaborado com IA ({provider}) e editado pelo utilizador em {date}.",
                footer_plain: "Rascunho elaborado com IA ({provider}), sem edições.",
                translated: "Traduzido por IA.",
            },
        }
    }
}

/// Nhan co dinh `min.lbl.*` (spec muc 10.4).
struct MinLabels {
    title: &'static str,
    date: &'static str,
    duration: &'static str,
    language: &'static str,
    summary: &'static str,
    points: &'static str,
    actions: &'static str,
    task: &'static str,
    owner: &'static str,
    due: &'static str,
    source: &'static str,
    notes: &'static str,
    none: &'static str,
    notstated: &'static str,
    sources: &'static str,
    transcript: &'static str,
    footer_edited: &'static str,
    footer_plain: &'static str,
    translated: &'static str,
}

/// Du lieu cuoc hop in o phan dau (T1, T4).
#[derive(Debug, Clone)]
pub struct Meeting {
    pub title: String,
    /// ISO, vd `2026-11-14T10:00:00.000Z`.
    pub started_at: String,
    pub duration_ms: Option<i64>,
    pub session_lang: String,
}

#[derive(Debug, Clone)]
pub struct MinOpts {
    pub template: Template,
    pub lang: MinLang,
    /// Them dong chan trang nguon goc (chi in khi co `provider`).
    pub footer: bool,
    /// Nha cung cap da soan ban nhap; `None` voi bien ban viet tay (khong co chan trang).
    pub provider: Option<String>,
    /// Ngay sua cuoi (ISO `YYYY-MM-DD...`), in theo ngon ngu bien ban.
    pub footer_date: String,
    /// Bien ban nay la ban dich bang AI.
    pub translated: bool,
    /// Che do noi dung cua phu luc dong nguon (T4).
    pub content: ContentMode,
}

/// Dinh kem toan bo ban ghi sau bien ban (AC-125.3).
#[derive(Debug, Clone)]
pub struct Attach<'a> {
    pub mode: ContentMode,
    pub with_speakers: bool,
    pub data_dir: &'a Path,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Blk {
    Title(String),
    Meta(String),
    H(String),
    Para(String),
    Bullet(String),
    Table {
        head: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    Quote(String),
    Footer(String),
    PageBreak,
}

/// Ngay theo ngon ngu: en `YYYY-MM-DD`, pt-PT `DD/MM/YYYY`; khong doc duoc thi giu nguyen 10 ky tu dau.
pub fn fmt_date(iso: &str, lang: MinLang) -> String {
    let d: String = iso.chars().take(10).collect();
    let p: Vec<&str> = d.split('-').collect();
    let ok = p.len() == 3
        && p[0].len() == 4
        && p[1].len() == 2
        && p[2].len() == 2
        && p.iter().all(|x| x.bytes().all(|b| b.is_ascii_digit()));
    match (ok, lang) {
        (true, MinLang::PtPt) => format!("{}/{}/{}", p[2], p[1], p[0]),
        _ => d,
    }
}

fn refs_text(refs: &[String]) -> String {
    refs.join(", ")
}

/// Dung danh sach khoi cua mot mau. `doc` da duoc lam sach (`sanitize_for_export`).
pub fn build_blocks(doc: &MinutesDoc, lines: &[SrcLine], m: &Meeting, o: &MinOpts) -> Vec<Blk> {
    let l = o.lang.lbl();
    let t = o.template;
    let cited = t == Template::Cited;
    let mut b: Vec<Blk> = vec![Blk::Title(if m.title.trim().is_empty() {
        l.title.into()
    } else {
        m.title.clone()
    })];
    if t.has_info() {
        b.push(Blk::Meta(format!(
            "{}: {}",
            l.date,
            fmt_date(&m.started_at, o.lang)
        )));
        if let Some(ms) = m.duration_ms {
            b.push(Blk::Meta(format!("{}: {}", l.duration, hms(ms))));
        }
        b.push(Blk::Meta(format!("{}: {}", l.language, m.session_lang)));
    }
    let on = |x: &crate::minutes::Block| !x.excluded && !x.text.trim().is_empty();
    if t.has_summary() && on(&doc.summary) {
        b.push(Blk::H(l.summary.into()));
        b.push(Blk::Para(doc.summary.text.trim().into()));
    }
    let points: Vec<_> = doc
        .points
        .iter()
        .filter(|p| !p.excluded && !p.text.trim().is_empty())
        .collect();
    if t.has_points() && !points.is_empty() {
        b.push(Blk::H(l.points.into()));
        for p in &points {
            let mut s = p.text.trim().to_string();
            if cited && !p.refs.is_empty() {
                s.push_str(&format!(" [{}]", refs_text(&p.refs)));
            }
            b.push(Blk::Bullet(s));
        }
    }
    let actions: Vec<_> = doc
        .actions
        .iter()
        .filter(|a| !a.excluded && !a.task.trim().is_empty())
        .collect();
    if t.has_actions() {
        b.push(Blk::H(l.actions.into()));
        if actions.is_empty() {
            b.push(Blk::Para(l.none.into()));
        } else {
            let mut head = vec![l.task.to_string(), l.owner.into(), l.due.into()];
            if t.source_column() {
                head.push(l.source.into());
            }
            let rows = actions
                .iter()
                .map(|a| {
                    let mut r = vec![
                        a.task.trim().to_string(),
                        a.owner
                            .clone()
                            .filter(|s| !s.trim().is_empty())
                            .unwrap_or_else(|| l.notstated.into()),
                        a.due
                            .clone()
                            .filter(|s| !s.trim().is_empty())
                            .unwrap_or_else(|| l.notstated.into()),
                    ];
                    if t.source_column() {
                        r.push(refs_text(&a.refs));
                    }
                    r
                })
                .collect();
            b.push(Blk::Table { head, rows });
        }
    }
    if t.has_notes() && on(&doc.notes) {
        b.push(Blk::H(l.notes.into()));
        b.push(Blk::Para(doc.notes.text.trim().into()));
    }
    if cited {
        // Phu luc: nguyen van cac dong nguon cua cac muc con trong xuat, theo thu tu thoi gian, khong lap.
        let mut used: Vec<String> = Vec::new();
        for r in points
            .iter()
            .map(|p| &p.refs)
            .chain(actions.iter().map(|a| &a.refs))
        {
            for c in r {
                if !used.contains(c) {
                    used.push(c.clone());
                }
            }
        }
        let src = lines_for_refs(&used, lines);
        if !src.is_empty() {
            b.push(Blk::H(l.sources.into()));
            for s in src {
                let mut q = format!("[{}]", s.clock);
                if o.content.has_source() && !s.source.is_empty() {
                    q.push(' ');
                    q.push_str(&s.source);
                }
                if o.content.has_translation() && !s.translation.is_empty() {
                    if o.content.has_source() && !s.source.is_empty() {
                        q.push_str(" / ");
                    } else {
                        q.push(' ');
                    }
                    q.push_str(&s.translation);
                }
                b.push(Blk::Quote(q));
            }
        }
    }
    if o.translated {
        b.push(Blk::Footer(l.translated.into()));
    }
    if o.footer {
        if let Some(p) = o.provider.as_deref().filter(|p| !p.trim().is_empty()) {
            let s = if doc.has_human_edits() {
                l.footer_edited
                    .replace("{provider}", p)
                    .replace("{date}", &fmt_date(&o.footer_date, o.lang))
            } else {
                l.footer_plain.replace("{provider}", p)
            };
            b.push(Blk::Footer(s));
        }
    }
    b
}

// ---------------------------------------------------------------- Markdown

/// Thoat manh cho Markdown: khong de chu nguoi dung/AI tao tieu de, danh sach, lien ket, bang, HTML (AC-125.8).
pub fn md_text(s: &str) -> String {
    let flat: String = s
        .chars()
        .map(|c| {
            if c == '\n' || c == '\r' || c == '\t' {
                ' '
            } else {
                c
            }
        })
        .collect();
    let mut o = String::with_capacity(flat.len() + 8);
    for c in flat.chars() {
        if matches!(
            c,
            '\\' | '`'
                | '*'
                | '_'
                | '['
                | ']'
                | '<'
                | '>'
                | '('
                | ')'
                | '|'
                | '#'
                | '!'
                | '~'
                | '&'
        ) {
            o.push('\\');
        }
        o.push(c);
    }
    // Dau dong: "-", "+", "1." se thanh danh sach neu khong thoat.
    let t = o.trim_start();
    let lead = o.len() - t.len();
    if t.starts_with(['-', '+', '=']) {
        o.insert(lead, '\\');
    } else {
        let digits = t.bytes().take_while(u8::is_ascii_digit).count();
        if digits > 0 && t[digits..].starts_with(['.', ')']) {
            o.insert(lead + digits, '\\');
        }
    }
    o
}

/// Doan van nhieu dong: moi dong la mot doan rieng, thoat tung dong.
fn md_paras(s: &str) -> String {
    s.lines()
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(md_text)
        .collect::<Vec<_>>()
        .join("\n\n")
}

pub fn render_markdown(blocks: &[Blk]) -> String {
    let mut out = String::new();
    for b in blocks {
        match b {
            Blk::Title(s) => out.push_str(&format!("# {}\n\n", md_text(s))),
            Blk::Meta(s) => out.push_str(&format!("- {}\n", md_text(s))),
            Blk::H(s) => out.push_str(&format!("\n## {}\n\n", md_text(s))),
            Blk::Para(s) => out.push_str(&format!("{}\n\n", md_paras(s))),
            Blk::Bullet(s) => out.push_str(&format!("- {}\n", md_text(s))),
            Blk::Table { head, rows } => {
                let row = |r: &[String]| {
                    format!(
                        "| {} |\n",
                        r.iter().map(|c| md_text(c)).collect::<Vec<_>>().join(" | ")
                    )
                };
                out.push_str(&row(head));
                out.push_str(&format!("|{}\n", "---|".repeat(head.len())));
                for r in rows {
                    out.push_str(&row(r));
                }
                out.push('\n');
            }
            Blk::Quote(s) => out.push_str(&format!("> {}\n\n", md_text(s))),
            Blk::Footer(s) => out.push_str(&format!("\n---\n\n*{}*\n", md_text(s))),
            Blk::PageBreak => out.push_str("\n---\n\n"),
        }
    }
    // Khong de nhieu dong trong lien tiep o cuoi.
    let mut s = out.trim_end().to_string();
    s.push('\n');
    s
}

/// Ban xem truoc van ban thuan (AC-124.5): khong thoat ky tu, chi de nguoi dung doc bo cuc.
pub fn render_text(blocks: &[Blk]) -> String {
    let mut out = String::new();
    for b in blocks {
        match b {
            Blk::Title(s) => out.push_str(&format!("{s}\n\n")),
            Blk::Meta(s) | Blk::Para(s) | Blk::Footer(s) => out.push_str(&format!("{s}\n")),
            Blk::H(s) => out.push_str(&format!("\n{}\n", s.to_uppercase())),
            Blk::Bullet(s) => out.push_str(&format!("- {s}\n")),
            Blk::Quote(s) => out.push_str(&format!("  {s}\n")),
            Blk::Table { head, rows } => {
                out.push_str(&format!("{}\n", head.join(" | ")));
                for r in rows {
                    out.push_str(&format!("{}\n", r.join(" | ").replace('\n', " ")));
                }
            }
            Blk::PageBreak => out.push_str("\n----\n\n"),
        }
    }
    out
}

// ---------------------------------------------------------------- Word

const H_STYLE: Style = Style {
    color: "000000",
    size: 28,
    bold: true,
    italic: false,
    indent: 0,
};
const HEAD_CELL: Style = Style {
    color: "000000",
    size: 22,
    bold: true,
    italic: false,
    indent: 0,
};
const CELL: Style = Style {
    color: "000000",
    size: 22,
    bold: false,
    italic: false,
    indent: 0,
};
const BULLET: Style = Style {
    color: "000000",
    size: 22,
    bold: false,
    italic: false,
    indent: 360,
};

fn docx_table(head: &[String], rows: &[Vec<String>]) -> String {
    let mut x = String::from("<w:tbl><w:tblPr><w:tblW w:w=\"5000\" w:type=\"pct\"/><w:tblBorders>");
    for e in ["top", "left", "bottom", "right", "insideH", "insideV"] {
        x.push_str(&format!(
            "<w:{e} w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"999999\"/>"
        ));
    }
    x.push_str("</w:tblBorders></w:tblPr><w:tblGrid>");
    for _ in head {
        x.push_str("<w:gridCol/>");
    }
    x.push_str("</w:tblGrid>");
    let row = |cells: &[String], st: &Style| {
        let mut r = String::from("<w:tr>");
        for c in cells {
            r.push_str(&format!(
                "<w:tc><w:tcPr><w:tcW w:w=\"0\" w:type=\"auto\"/></w:tcPr>{}</w:tc>",
                para(st, c)
            ));
        }
        r.push_str("</w:tr>");
        r
    };
    x.push_str(&row(head, &HEAD_CELL));
    for r in rows {
        x.push_str(&row(r, &CELL));
    }
    // Word can mot doan van sau bang.
    x.push_str("</w:tbl><w:p/>");
    x
}

pub fn render_docx_body(blocks: &[Blk]) -> String {
    let mut x = String::new();
    for b in blocks {
        match b {
            Blk::Title(s) => x.push_str(&para(&TITLE, s)),
            Blk::Meta(s) => x.push_str(&para(&META, s)),
            Blk::H(s) => x.push_str(&para(&H_STYLE, s)),
            Blk::Para(s) => {
                for line in s.lines().map(str::trim).filter(|l| !l.is_empty()) {
                    x.push_str(&para(&BODY, line));
                }
            }
            Blk::Bullet(s) => x.push_str(&para(&BULLET, &format!("\u{2022} {s}"))),
            Blk::Table { head, rows } => x.push_str(&docx_table(head, rows)),
            Blk::Quote(s) => x.push_str(&para(&TRANS, s)),
            Blk::Footer(s) => x.push_str(&para(&TRANS, s)),
            Blk::PageBreak => x.push_str("<w:p><w:r><w:br w:type=\"page\"/></w:r></w:p>"),
        }
    }
    x
}

// ---------------------------------------------------------------- vao ra theo phien

fn prepare(store: &Store, session_id: &str, doc: &MinutesDoc, o: &MinOpts) -> Result<Vec<Blk>> {
    let s = store
        .get_session(session_id)?
        .ok_or(FeatureError::NotFound("phien"))?;
    let lines = load_source_lines(store, session_id)?;
    // AC-123.7: kiem lai luc xuat, du ban luu da bi sua truc tiep trong kho.
    let clean = sanitize_for_export(doc, &lines);
    let m = Meeting {
        title: s.title,
        started_at: s.started_at,
        duration_ms: s.duration_ms,
        session_lang: s.target_lang,
    };
    Ok(build_blocks(&clean, &lines, &m, o))
}

/// Ban xem truoc chu thuan cua mau da chon (AC-124.5).
pub fn preview(store: &Store, session_id: &str, doc: &MinutesDoc, o: &MinOpts) -> Result<String> {
    Ok(render_text(&prepare(store, session_id, doc, o)?))
}

/// `.md`: bien ban, roi (tuy chon) nguyen van ban ghi xuat US-56 cung tuy chon (AC-125.3).
pub fn export_markdown(
    store: &Store,
    session_id: &str,
    doc: &MinutesDoc,
    o: &MinOpts,
    attach: Option<&Attach>,
) -> Result<String> {
    let mut out = render_markdown(&prepare(store, session_id, doc, o)?);
    if let Some(a) = attach {
        let l = o.lang.lbl();
        out.push_str(&format!("\n---\n\n## {}\n\n", md_text(l.transcript)));
        out.push_str(&export_session_opts(
            store,
            session_id,
            ExportFormat::Markdown,
            &o.lang.transcript_labels(),
            a.mode,
            a.with_speakers,
        )?);
    }
    Ok(out)
}

/// `.docx`: tra (byte, so anh dinh kem bi mat) nhu xuat ban ghi.
pub fn export_docx(
    store: &Store,
    session_id: &str,
    doc: &MinutesDoc,
    o: &MinOpts,
    attach: Option<&Attach>,
) -> Result<(Vec<u8>, usize)> {
    let mut xml = render_docx_body(&prepare(store, session_id, doc, o)?);
    let mut media = Vec::new();
    let mut missing = 0;
    if let Some(a) = attach {
        let l = o.lang.lbl();
        xml.push_str(&render_docx_body(&[
            Blk::PageBreak,
            Blk::H(l.transcript.into()),
        ]));
        let (t, m, miss) = docx::transcript_parts(
            store,
            session_id,
            &o.lang.transcript_labels(),
            a.mode,
            a.data_dir,
            a.with_speakers,
        )?;
        xml.push_str(&t);
        media = m;
        missing = miss;
    }
    Ok((docx::package(&xml, &media), missing))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::minutes::{clock, Action, Origin, Point};

    fn ln(ms: i64, s: &str, tr: &str) -> SrcLine {
        SrcLine {
            offset_ms: ms,
            clock: clock(ms),
            source: s.into(),
            translation: tr.into(),
        }
    }

    fn lines() -> Vec<SrcLine> {
        vec![
            ln(
                62_000,
                "Ana, send the report by Friday",
                "Ana, envia o relatório até sexta",
            ),
            ln(70_000, "Agreed", ""),
        ]
    }

    fn doc() -> MinutesDoc {
        let mut d = MinutesDoc::blank();
        d.summary.text = "We agreed the plan.".into();
        d.summary.origin = Origin::Ai;
        d.points = vec![
            Point {
                id: 1,
                text: "Plan agreed".into(),
                origin: Origin::Ai,
                refs: vec!["00:01:10".into()],
                ..Default::default()
            },
            Point {
                id: 2,
                text: "Dropped point".into(),
                origin: Origin::Ai,
                excluded: true,
                ..Default::default()
            },
        ];
        d.actions = vec![
            Action {
                id: 1,
                task: "Send report".into(),
                owner: Some("Ana".into()),
                owner_origin: Origin::Ai,
                due: Some("Friday".into()),
                due_origin: Origin::Ai,
                refs: vec!["00:01:02".into()],
                ..Default::default()
            },
            Action {
                id: 2,
                task: "Hidden task".into(),
                excluded: true,
                ..Default::default()
            },
        ];
        d.notes = crate::minutes::Block {
            text: "My note".into(),
            origin: Origin::User,
            excluded: false,
        };
        d
    }

    fn opts(t: Template, lang: MinLang) -> MinOpts {
        MinOpts {
            template: t,
            lang,
            footer: true,
            provider: Some("claude".into()),
            footer_date: "2026-12-06T10:00:00Z".into(),
            translated: false,
            content: ContentMode::Both,
        }
    }

    fn meeting() -> Meeting {
        Meeting {
            title: "Weekly".into(),
            started_at: "2026-11-14T10:00:00.000Z".into(),
            duration_ms: Some(3_900_000),
            session_lang: "pt-PT".into(),
        }
    }

    fn heads(b: &[Blk]) -> Vec<String> {
        b.iter()
            .filter_map(|x| {
                if let Blk::H(s) = x {
                    Some(s.clone())
                } else {
                    None
                }
            })
            .collect()
    }

    #[test]
    fn bon_mau_chi_xuat_dung_cac_phan() {
        let d = doc();
        let h = |t| {
            heads(&build_blocks(
                &d,
                &lines(),
                &meeting(),
                &opts(t, MinLang::En),
            ))
        };
        assert_eq!(
            h(Template::Full),
            ["Summary", "Key points", "Action items", "Notes"]
        );
        assert_eq!(h(Template::Brief), ["Summary", "Key points"]);
        assert_eq!(h(Template::Actions), ["Action items"]);
        assert_eq!(
            h(Template::Cited),
            [
                "Summary",
                "Key points",
                "Action items",
                "Notes",
                "Source lines"
            ]
        );
        let t3 = build_blocks(
            &d,
            &lines(),
            &meeting(),
            &opts(Template::Actions, MinLang::En),
        );
        assert!(matches!(&t3[1], Blk::H(_)), "T3 chi co tieu de va bang");
        if let Blk::Table { head, .. } = &t3[2] {
            assert_eq!(head, &["Task", "Owner", "Due"], "T3 khong co cot nguon");
        } else {
            panic!("thieu bang");
        }
    }

    /// AC-124.2: bo het muc thi khong in tieu de rong; rieng Viec can lam in "None"/"Nenhuma".
    #[test]
    fn bo_het_muc_khong_in_tieu_de_rong() {
        let mut d = doc();
        d.summary.excluded = true;
        d.points.iter_mut().for_each(|p| p.excluded = true);
        d.actions.iter_mut().for_each(|a| a.excluded = true);
        d.notes.excluded = true;
        for t in [
            Template::Full,
            Template::Brief,
            Template::Actions,
            Template::Cited,
        ] {
            for lang in [MinLang::En, MinLang::PtPt] {
                let b = build_blocks(&d, &lines(), &meeting(), &opts(t, lang));
                let none = if lang == MinLang::En {
                    "None"
                } else {
                    "Nenhuma"
                };
                let h = heads(&b);
                if t == Template::Brief {
                    assert!(h.is_empty(), "{t:?}");
                } else {
                    assert_eq!(h.len(), 1, "{t:?} {h:?}");
                    assert!(b.contains(&Blk::Para(none.into())));
                }
                assert!(!b
                    .iter()
                    .any(|x| matches!(x, Blk::Table { .. } | Blk::Bullet(_) | Blk::Quote(_))));
            }
        }
    }

    #[test]
    fn muc_bi_bo_khong_vao_file_va_cot_nguon_theo_mau() {
        let b = build_blocks(
            &doc(),
            &lines(),
            &meeting(),
            &opts(Template::Full, MinLang::En),
        );
        let md = render_markdown(&b);
        assert!(!md.contains("Dropped") && !md.contains("Hidden"));
        assert!(md.contains("| Task | Owner | Due | Source |"));
        assert!(md.contains("| Send report | Ana | Friday | 00:01:02 |"));
        let t4 = render_markdown(&build_blocks(
            &doc(),
            &lines(),
            &meeting(),
            &opts(Template::Cited, MinLang::En),
        ));
        assert!(t4.contains("Plan agreed \\[00:01:10\\]"), "{t4}");
        assert!(t4.contains("> \\[00:01:02\\] Ana, send the report by Friday / Ana, envia o relatório até sexta"), "{t4}");
        assert!(t4.contains("> \\[00:01:10\\] Agreed"));
    }

    /// AC-124.3: phu luc theo che do noi dung va nguyen van tu kho.
    #[test]
    fn phu_luc_theo_che_do_noi_dung() {
        let mut o = opts(Template::Cited, MinLang::En);
        o.content = ContentMode::SourceOnly;
        let t = render_text(&build_blocks(&doc(), &lines(), &meeting(), &o));
        assert!(t.contains("[00:01:02] Ana, send the report by Friday\n") && !t.contains("envia"));
        o.content = ContentMode::TranslationOnly;
        let t = render_text(&build_blocks(&doc(), &lines(), &meeting(), &o));
        assert!(
            t.contains("[00:01:02] Ana, envia o relatório até sexta\n")
                && !t.contains("send the report")
        );
    }

    #[test]
    fn nhan_va_ngay_theo_ngon_ngu() {
        let pt = render_text(&build_blocks(
            &doc(),
            &lines(),
            &meeting(),
            &opts(Template::Full, MinLang::PtPt),
        ));
        assert!(
            pt.contains("Data: 14/11/2026")
                && pt.contains("Duração: 01:05:00")
                && pt.contains("PONTOS PRINCIPAIS")
        );
        assert!(
            pt.contains(
                "Rascunho elaborado com IA (claude) e editado pelo utilizador em 06/12/2026."
            ),
            "{pt}"
        );
        let en = render_text(&build_blocks(
            &doc(),
            &lines(),
            &meeting(),
            &opts(Template::Full, MinLang::En),
        ));
        assert!(
            en.contains("Date: 2026-11-14") && en.contains("edited by the user on 2026-12-06.")
        );
    }

    #[test]
    fn chan_trang_chi_noi_nguon_goc_va_co_the_tat() {
        let mut d = doc();
        d.notes.text.clear();
        d.summary.origin = Origin::Ai;
        d.actions[0].owner_origin = Origin::Ai;
        let plain = render_text(&build_blocks(
            &d,
            &lines(),
            &meeting(),
            &opts(Template::Full, MinLang::En),
        ));
        assert!(
            plain.contains("Drafted with AI (claude), not edited."),
            "{plain}"
        );
        let mut o = opts(Template::Full, MinLang::En);
        o.footer = false;
        assert!(!render_text(&build_blocks(&d, &lines(), &meeting(), &o)).contains("Drafted"));
        o.footer = true;
        o.provider = None; // viet tay: khong chan trang
        assert!(!render_text(&build_blocks(&d, &lines(), &meeting(), &o)).contains("Drafted"));
        o.translated = true;
        assert!(
            render_text(&build_blocks(&d, &lines(), &meeting(), &o)).contains("Translated by AI.")
        );
        let low = plain.to_lowercase();
        assert!(
            !low.contains("verified") && !low.contains("kiem chung"),
            "AC-123.10"
        );
    }

    #[test]
    fn viec_trong_nguoi_han_in_nhan_khong_neu() {
        let mut d = doc();
        d.actions[0].owner = None;
        d.actions[0].due = None;
        let md = render_markdown(&build_blocks(
            &d,
            &lines(),
            &meeting(),
            &opts(Template::Full, MinLang::PtPt),
        ));
        assert!(
            md.contains(
                "| Send report | Não indicado na gravação | Não indicado na gravação | 00:01:02 |"
            ),
            "{md}"
        );
    }

    /// AC-125.8: `|`, `*`, `[a](b)`, HTML khong pha bang / chen lien ket.
    #[test]
    fn markdown_thoat_ky_tu() {
        let mut d = doc();
        d.actions[0].task = "a | b * c [a](http://x) <script>x</script> # h\nline2".into();
        d.actions[0].owner = Some("- Bob".into());
        d.actions[0].owner_origin = Origin::User;
        d.points[0].text = "1. not a list & `code` ![i](x)".into();
        let md = render_markdown(&build_blocks(
            &d,
            &lines(),
            &meeting(),
            &opts(Template::Full, MinLang::En),
        ));
        let row = md.lines().find(|l| l.contains("script")).unwrap();
        assert_eq!(row.matches(" | ").count(), 3, "bang khong vo: {row}");
        assert!(
            row.contains(
                "a \\| b \\* c \\[a\\]\\(http://x\\) \\<script\\>x\\</script\\> \\# h line2"
            ),
            "{row}"
        );
        assert!(row.contains("\\- Bob"));
        assert!(
            md.contains("- 1\\. not a list \\& \\`code\\` \\!\\[i\\]\\(x\\)"),
            "{md}"
        );
        let b: Vec<char> = md.chars().collect();
        assert!(
            b.iter()
                .enumerate()
                .all(|(i, c)| *c != '<' || (i > 0 && b[i - 1] == '\\')),
            "moi < phai duoc thoat"
        );
    }

    #[test]
    fn docx_thoat_xml_va_cau_truc_hop_le() {
        let mut d = doc();
        d.summary.text = "Tom & Jerry <b> \"q\" \u{1} emoji 😀 ação".into();
        d.actions[0].task = "a & b".into();
        let b = build_blocks(
            &d,
            &lines(),
            &meeting(),
            &opts(Template::Full, MinLang::PtPt),
        );
        let x = render_docx_body(&b);
        assert!(
            x.contains("Tom &amp; Jerry &lt;b&gt; &quot;q&quot;  emoji 😀 ação")
                || x.contains("Tom &amp; Jerry &lt;b&gt; &quot;q&quot; emoji 😀 ação"),
            "{x}"
        );
        assert!(x.contains("<w:tbl>") && x.contains("</w:tbl><w:p/>"));
        assert_eq!(
            x.matches("<w:tr>").count(),
            2,
            "tieu de + 1 viec (viec bi bo khong vao)"
        );
        assert!(!x.contains('\u{1}'));
        assert_balanced(&x);
    }

    /// Kiem do can bang the XML (khong co thu vien XML trong du an).
    pub(crate) fn assert_balanced(x: &str) {
        let mut stack: Vec<String> = Vec::new();
        let mut i = 0;
        let b = x.as_bytes();
        while i < b.len() {
            if b[i] == b'<' {
                let end = x[i..].find('>').expect("the khong dong") + i;
                let tag = &x[i + 1..end];
                if let Some(name) = tag.strip_prefix('/') {
                    assert_eq!(
                        stack.pop().as_deref(),
                        Some(name.trim()),
                        "the dong lech o {i}"
                    );
                } else if !tag.ends_with('/') && !tag.starts_with('?') {
                    stack.push(tag.split_whitespace().next().unwrap().to_string());
                }
                i = end + 1;
            } else {
                assert_ne!(b[i], b'>', "ky tu > tran o {i}");
                i += 1;
            }
        }
        assert!(stack.is_empty(), "the chua dong: {stack:?}");
    }
}
