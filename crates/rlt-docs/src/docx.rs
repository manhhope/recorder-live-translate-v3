//! DOCX -> markdown (T-D4, ADR-21 muc 2.5). Doc `word/document.xml`, `styles.xml`, `footnotes.xml`, `endnotes.xml`.
//!
//! Quy tac: tieu de theo ten kieu "heading N"/"title" hoac `outlineLvl`; danh sach `numPr` -> `- ` thut theo `ilvl`;
//! bang -> bang pipe (o gop lap gia tri, o nhieu doan noi bang ` / `); bo chu an va van ban bi xoa khi theo doi thay doi,
//! giu van ban chen them; chu thich cuoi trang/cuoi bai gom duoi `## Chú thích`.
//! Binh luan, dau/cuoi trang, hop van ban khong doc o pha 1 (canh bao `parts_skipped:N`).

use std::collections::{BTreeMap, HashMap};

use crate::clean::{clean_text, collapse_blank_lines, escape_cell, one_line, truncate_chars};
use crate::error::{DocError, Result};
use crate::limits::{Deadline, Limits};
use crate::pkg::Package;
use crate::xml::{Node, NS_MC, NS_W, NS_WP};
use crate::{Output, Warning};

const IMAGE_ALT_MAX: usize = 200;

struct StyleInfo {
    /// ten kieu viet thuong
    name: String,
    /// outlineLvl 0-based
    outline: Option<u32>,
    based_on: Option<String>,
    /// kieu co danh sach (`numPr` trong kieu): cap `ilvl`
    list_level: Option<usize>,
}

#[derive(Default)]
struct Styles {
    map: HashMap<String, StyleInfo>,
}

fn heading_from_name(name: &str) -> Option<usize> {
    if name == "title" {
        return Some(1);
    }
    let rest = name.strip_prefix("heading")?;
    let n = rest.trim().parse::<usize>().ok()?;
    (n >= 1).then_some(n.min(6))
}

impl Styles {
    fn load(root: Option<&Node>) -> Self {
        let mut map = HashMap::new();
        if let Some(root) = root {
            for st in root.elems().filter(|n| n.is(NS_W, "style")) {
                let Some(id) = st.attr(NS_W, "styleId") else {
                    continue;
                };
                let name = st
                    .child(NS_W, "name")
                    .and_then(|n| n.attr(NS_W, "val"))
                    .unwrap_or("")
                    .to_lowercase();
                let outline = st
                    .child(NS_W, "pPr")
                    .and_then(|p| p.child(NS_W, "outlineLvl"))
                    .and_then(|o| o.attr(NS_W, "val"))
                    .and_then(|v| v.parse::<u32>().ok());
                let based_on = st
                    .child(NS_W, "basedOn")
                    .and_then(|n| n.attr(NS_W, "val"))
                    .map(str::to_string);
                let list_level = st
                    .child(NS_W, "pPr")
                    .and_then(|p| p.child(NS_W, "numPr"))
                    .and_then(list_level_of);
                map.insert(
                    id.to_string(),
                    StyleInfo {
                        name,
                        outline,
                        based_on,
                        list_level,
                    },
                );
            }
        }
        Styles { map }
    }

    /// Danh sach theo kieu (vd "List Bullet"): di theo `basedOn` toi da 8 buoc.
    fn style_list_level(&self, style_id: &str) -> Option<usize> {
        let mut cur = style_id;
        for _ in 0..8 {
            let info = self.map.get(cur)?;
            if info.list_level.is_some() {
                return info.list_level;
            }
            cur = info.based_on.as_deref()?;
        }
        None
    }

    /// Cap tieu de 1..=6 cua mot kieu (theo ten, `outlineLvl`, roi di theo `basedOn` toi da 8 buoc).
    fn heading_level(&self, style_id: &str) -> Option<usize> {
        let mut cur = style_id.to_string();
        for _ in 0..8 {
            match self.map.get(&cur) {
                Some(info) => {
                    if let Some(l) = heading_from_name(&info.name) {
                        return Some(l);
                    }
                    if let Some(o) = info.outline {
                        // outlineLvl 9 = "khong phai tieu de"
                        return (o < 9).then(|| (o as usize + 1).min(6));
                    }
                    cur = info.based_on.clone()?;
                }
                // ma kieu dang "Heading1" khong co trong styles.xml
                None => return heading_from_name(&cur.to_lowercase()),
            }
        }
        None
    }
}

/// `numPr` -> cap `ilvl` neu co `numId` khac 0 (`numId` 0 = tat danh sach).
fn list_level_of(numpr: &Node) -> Option<usize> {
    let on = numpr
        .child(NS_W, "numId")
        .and_then(|n| n.attr(NS_W, "val"))
        .is_some_and(|v| v != "0");
    on.then(|| {
        numpr
            .child(NS_W, "ilvl")
            .and_then(|n| n.attr(NS_W, "val"))
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0)
            .min(8)
    })
}

#[derive(Default)]
struct Ctx {
    /// so hop van ban (textbox) gap phai va bi bo qua
    skipped_textboxes: usize,
}

fn is_off(n: &Node) -> bool {
    matches!(n.attr(NS_W, "val"), Some("0") | Some("false") | Some("off"))
}

fn run_is_hidden(run: &Node) -> bool {
    run.child(NS_W, "rPr")
        .and_then(|rp| rp.child(NS_W, "vanish"))
        .is_some_and(|v| !is_off(v))
}

/// Gom chu hien thi cua mot nut (doan, hyperlink, ...) vao `out`.
fn collect_inline(node: &Node, ctx: &mut Ctx, out: &mut String) {
    for ch in node.elems() {
        if ch.ns != NS_W {
            continue;
        }
        match ch.name.as_str() {
            // bo: van ban bi xoa, thuoc tinh doan, ma truong, moc binh luan
            "del" | "moveFrom" | "pPr" | "rPrChange" | "instrText" | "delText"
            | "commentRangeStart" | "commentRangeEnd" => {}
            "r" => {
                if !run_is_hidden(ch) {
                    collect_run(ch, ctx, out);
                }
            }
            // ins, moveTo, hyperlink, smartTag, sdt, sdtContent, fldSimple, customXml: di xuong, giu chu
            _ => collect_inline(ch, ctx, out),
        }
    }
}

fn collect_run(run: &Node, ctx: &mut Ctx, out: &mut String) {
    for ch in run.elems() {
        if ch.ns == NS_W {
            match ch.name.as_str() {
                "t" => out.push_str(&ch.own_text()),
                "tab" => out.push('\t'),
                "br" | "cr" => {
                    if ch.attr(NS_W, "type") != Some("page") {
                        out.push('\n');
                    }
                }
                "noBreakHyphen" => out.push('-'),
                "footnoteReference" => {
                    if let Some(id) = ch.attr(NS_W, "id") {
                        out.push_str(&format!("[^{id}]"));
                    }
                }
                "endnoteReference" => {
                    if let Some(id) = ch.attr(NS_W, "id") {
                        out.push_str(&format!("[^e{id}]"));
                    }
                }
                "drawing" | "pict" => {
                    ctx.skipped_textboxes += ch.count(&|n| n.is(NS_W, "txbxContent"));
                    if let Some(dp) = ch.find(&|n| n.is(NS_WP, "docPr")) {
                        let alt = one_line(dp.attr("", "descr").unwrap_or(""));
                        if !alt.is_empty() {
                            out.push_str(&format!(
                                "[Ảnh: {}]",
                                truncate_chars(&alt, IMAGE_ALT_MAX)
                            ));
                        }
                    }
                }
                _ => {}
            }
        } else if ch.is(NS_MC, "AlternateContent") {
            // chi lay nhanh Choice (chua w:drawing/w:pict nhu con cua mot run), bo Fallback de khong lap
            if let Some(choice) = ch.child(NS_MC, "Choice") {
                collect_run(choice, ctx, out);
            }
        }
    }
}

fn paragraph_text(p: &Node, ctx: &mut Ctx) -> String {
    let mut s = String::new();
    collect_inline(p, ctx, &mut s);
    s
}

enum Kind {
    Heading(usize),
    ListItem(usize),
    Plain,
    Table,
}

struct Block {
    kind: Kind,
    text: String,
}

/// Gom cac doan van (ke ca trong bang long) cua mot o bang hoac chu thich theo thu tu tai lieu.
fn cell_paragraphs(tc: &Node, ctx: &mut Ctx, out: &mut Vec<String>) {
    for ch in tc.elems() {
        if ch.is(NS_W, "p") {
            let t = one_line(&paragraph_text(ch, ctx));
            if !t.is_empty() {
                out.push(t);
            }
        } else if ch.is(NS_W, "tbl") {
            for tr in ch.elems().filter(|n| n.is(NS_W, "tr")) {
                for tc2 in tr.elems().filter(|n| n.is(NS_W, "tc")) {
                    cell_paragraphs(tc2, ctx, out);
                }
            }
        } else if ch.is(NS_W, "sdt") {
            if let Some(content) = ch.child(NS_W, "sdtContent") {
                cell_paragraphs(content, ctx, out);
            }
        }
    }
}

fn table_to_markdown(tbl: &Node, ctx: &mut Ctx) -> Option<String> {
    let mut grid: Vec<Vec<String>> = Vec::new();
    for tr in tbl.elems().filter(|n| n.is(NS_W, "tr")) {
        let mut row: Vec<String> = Vec::new();
        for tc in tr.elems().filter(|n| n.is(NS_W, "tc")) {
            let tcpr = tc.child(NS_W, "tcPr");
            let span = tcpr
                .and_then(|p| p.child(NS_W, "gridSpan"))
                .and_then(|g| g.attr(NS_W, "val"))
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(1)
                .clamp(1, 64);
            let vmerge = tcpr.and_then(|p| p.child(NS_W, "vMerge"));
            let continues =
                vmerge.is_some_and(|m| m.attr(NS_W, "val").is_none_or(|v| v == "continue"));
            let value = if continues {
                // lap gia tri o phia tren cung cot
                grid.last()
                    .and_then(|prev| prev.get(row.len()))
                    .cloned()
                    .unwrap_or_default()
            } else {
                let mut paras = Vec::new();
                cell_paragraphs(tc, ctx, &mut paras);
                escape_cell(&paras.join(" / "))
            };
            for _ in 0..span {
                row.push(value.clone());
            }
        }
        if !row.is_empty() {
            grid.push(row);
        }
    }
    if grid.iter().all(|r| r.iter().all(|c| c.is_empty())) {
        return None;
    }
    let cols = grid.iter().map(Vec::len).max().unwrap_or(0);
    let mut lines = Vec::with_capacity(grid.len() + 1);
    for (i, row) in grid.iter().enumerate() {
        let mut cells: Vec<&str> = row.iter().map(String::as_str).collect();
        while cells.len() < cols {
            cells.push("");
        }
        lines.push(format!("| {} |", cells.join(" | ")));
        if i == 0 {
            lines.push(format!("|{}", " --- |".repeat(cols)));
        }
    }
    Some(lines.join("\n"))
}

fn walk_blocks(container: &Node, styles: &Styles, ctx: &mut Ctx, out: &mut Vec<Block>) {
    for ch in container.elems() {
        if ch.ns != NS_W {
            continue;
        }
        match ch.name.as_str() {
            "p" => {
                let text = clean_text(&paragraph_text(ch, ctx));
                let text = text.trim().to_string();
                if text.is_empty() {
                    continue;
                }
                let ppr = ch.child(NS_W, "pPr");
                let style = ppr
                    .and_then(|p| p.child(NS_W, "pStyle"))
                    .and_then(|s| s.attr(NS_W, "val"));
                let direct_outline = ppr
                    .and_then(|p| p.child(NS_W, "outlineLvl"))
                    .and_then(|o| o.attr(NS_W, "val"))
                    .and_then(|v| v.parse::<u32>().ok())
                    .filter(|o| *o < 9)
                    .map(|o| (o as usize + 1).min(6));
                let level = style
                    .and_then(|s| styles.heading_level(s))
                    .or(direct_outline);
                let numpr = ppr.and_then(|p| p.child(NS_W, "numPr"));
                // numPr truc tiep thang kieu; `numId` 0 truc tiep tat danh sach cua kieu
                let list_level = match numpr {
                    Some(n) => list_level_of(n),
                    None => style.and_then(|s| styles.style_list_level(s)),
                };
                let kind = if let Some(l) = level {
                    Kind::Heading(l)
                } else if let Some(ilvl) = list_level {
                    Kind::ListItem(ilvl)
                } else {
                    Kind::Plain
                };
                let text = if matches!(kind, Kind::Heading(_) | Kind::ListItem(_)) {
                    one_line(&text)
                } else {
                    text
                };
                out.push(Block { kind, text });
            }
            "tbl" => {
                if let Some(md) = table_to_markdown(ch, ctx) {
                    out.push(Block {
                        kind: Kind::Table,
                        text: md,
                    });
                }
            }
            "sdt" => {
                if let Some(content) = ch.child(NS_W, "sdtContent") {
                    walk_blocks(content, styles, ctx, out);
                }
            }
            "customXml" | "ins" | "moveTo" => walk_blocks(ch, styles, ctx, out),
            _ => {}
        }
    }
}

fn render_blocks(blocks: &[Block]) -> String {
    let mut md = String::new();
    let mut prev_list = false;
    for (i, b) in blocks.iter().enumerate() {
        let line = match &b.kind {
            Kind::Heading(l) => format!("{} {}", "#".repeat(*l), b.text),
            Kind::ListItem(l) => format!("{}- {}", "  ".repeat(*l), b.text),
            Kind::Plain | Kind::Table => b.text.clone(),
        };
        let is_list = matches!(b.kind, Kind::ListItem(_));
        if i > 0 {
            md.push_str(if is_list && prev_list { "\n" } else { "\n\n" });
        }
        md.push_str(&line);
        prev_list = is_list;
    }
    md
}

/// Doc `footnotes.xml`/`endnotes.xml`: tra (id, chu) bo chu thich phan cach.
fn read_notes(root: Option<&Node>, tag: &str, ctx: &mut Ctx) -> BTreeMap<i64, String> {
    let mut m = BTreeMap::new();
    let Some(root) = root else { return m };
    for note in root.elems().filter(|n| n.is(NS_W, tag)) {
        if note.attr(NS_W, "type").is_some_and(|t| t != "normal") {
            continue;
        }
        let Some(id) = note.attr(NS_W, "id").and_then(|v| v.parse::<i64>().ok()) else {
            continue;
        };
        let mut paras = Vec::new();
        cell_paragraphs(note, ctx, &mut paras);
        let text = paras.join(" ");
        if !text.is_empty() {
            m.insert(id, text);
        }
    }
    m
}

pub(crate) fn convert(bytes: &[u8], limits: &Limits, deadline: &Deadline) -> Result<Output> {
    let mut pkg = Package::open(bytes, limits)?;
    let doc = pkg
        .read_xml("word/document.xml")?
        .ok_or_else(|| DocError::Corrupt("docx: missing word/document.xml".into()))?;
    deadline.check()?;
    let styles = Styles::load(pkg.read_xml("word/styles.xml")?.as_ref());
    let footnotes_xml = pkg.read_xml("word/footnotes.xml")?;
    let endnotes_xml = pkg.read_xml("word/endnotes.xml")?;
    deadline.check()?;

    let body = doc
        .child(NS_W, "body")
        .ok_or_else(|| DocError::Corrupt("docx: missing w:body".into()))?;
    let mut ctx = Ctx::default();
    let mut blocks = Vec::new();
    walk_blocks(body, &styles, &mut ctx, &mut blocks);
    let mut md = render_blocks(&blocks);

    let foot = read_notes(footnotes_xml.as_ref(), "footnote", &mut ctx);
    let end = read_notes(endnotes_xml.as_ref(), "endnote", &mut ctx);
    if !foot.is_empty() || !end.is_empty() {
        if !md.is_empty() {
            md.push_str("\n\n");
        }
        md.push_str("## Chú thích");
        for (id, t) in &foot {
            md.push_str(&format!("\n\n[^{id}]: {}", clean_text(t).trim()));
        }
        for (id, t) in &end {
            md.push_str(&format!("\n\n[^e{id}]: {}", clean_text(t).trim()));
        }
    }
    let md = collapse_blank_lines(&md);
    if md.trim().is_empty() {
        return Err(DocError::EmptyText("This DOCX has no readable text".into()));
    }
    if md.chars().count() > limits.max_md_chars {
        return Err(DocError::TooLarge(format!(
            "converted text exceeds {} characters",
            limits.max_md_chars
        )));
    }

    let skipped_parts = pkg
        .names()
        .iter()
        .filter(|n| {
            n.as_str() == "word/comments.xml"
                || ((n.starts_with("word/header") || n.starts_with("word/footer"))
                    && n.ends_with(".xml"))
        })
        .count()
        + ctx.skipped_textboxes;
    let mut warnings = Vec::new();
    if skipped_parts > 0 {
        warnings.push(Warning::PartsSkipped(skipped_parts));
    }
    Ok(Output {
        markdown: md,
        page_count: None,
        warnings,
    })
}
