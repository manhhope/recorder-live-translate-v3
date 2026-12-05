//! PPTX -> markdown (T-D5, ADR-21 muc 2.5).
//!
//! - Thu tu slide theo `p:sldIdLst` + quan he trong `_rels`, KHONG theo ten tep `slideN.xml`.
//! - Moi slide: `<!-- s:N -->`, `## Slide N: tieu de`, cac hop chu theo thu tu cay XML, bang `a:tbl`, ghi chu nguoi noi
//!   thanh khoi `> Ghi chú: ...`.
//! - Slide an (`show="0"`) bi bo va dem; so slide `N` van la vi tri goc de trich dan khop voi file mo bang PowerPoint.
//! - Bieu do, SmartArt khong doc (canh bao `parts_skipped:N`); khong di theo quan he ngoai.

use crate::clean::{clean_text, collapse_blank_lines, escape_cell, one_line};
use crate::error::{DocError, Result};
use crate::limits::{Deadline, Limits};
use crate::pkg::{relationships, resolve_target, Package};
use crate::xml::{Node, NS_A, NS_MC, NS_P, NS_R};
use crate::{Output, Warning};

const PRESENTATION: &str = "ppt/presentation.xml";

fn placeholder_type(sp: &Node) -> Option<&str> {
    sp.child(NS_P, "nvSpPr")?
        .child(NS_P, "nvPr")?
        .child(NS_P, "ph")?
        .attr("", "type")
}

fn is_chrome_placeholder(t: Option<&str>) -> bool {
    matches!(t, Some("sldNum") | Some("dt") | Some("ftr") | Some("hdr"))
}

/// Cac dong chu (da lam sach) cua mot `a:txBody`/`p:txBody`; doan cap sau >0 thanh muc `- ` thut vao.
fn text_lines(tx: &Node) -> Vec<String> {
    let mut lines = Vec::new();
    for p in tx.elems().filter(|n| n.is(NS_A, "p")) {
        let mut s = String::new();
        for ch in p.elems() {
            if ch.ns != NS_A {
                continue;
            }
            match ch.name.as_str() {
                "r" | "fld" => {
                    if let Some(t) = ch.child(NS_A, "t") {
                        s.push_str(&t.own_text());
                    }
                }
                "br" => s.push('\n'),
                _ => {}
            }
        }
        let text = clean_text(&s);
        let text = text.trim();
        if text.is_empty() {
            continue;
        }
        let lvl = p
            .child(NS_A, "pPr")
            .and_then(|pp| pp.attr("", "lvl"))
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0)
            .min(8);
        if lvl > 0 {
            lines.push(format!("{}- {}", "  ".repeat(lvl - 1), one_line(text)));
        } else {
            lines.push(text.to_string());
        }
    }
    lines
}

fn truthy(v: Option<&str>) -> bool {
    matches!(v, Some("1") | Some("true"))
}

fn table_to_markdown(tbl: &Node) -> Option<String> {
    let mut grid: Vec<Vec<String>> = Vec::new();
    for tr in tbl.elems().filter(|n| n.is(NS_A, "tr")) {
        let mut row: Vec<String> = Vec::new();
        for tc in tr.elems().filter(|n| n.is(NS_A, "tc")) {
            // o phia sau o gop ngang da duoc lap gia tri boi o dau (gridSpan)
            if truthy(tc.attr("", "hMerge")) {
                continue;
            }
            let span = tc
                .attr("", "gridSpan")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(1)
                .clamp(1, 64);
            let value = if truthy(tc.attr("", "vMerge")) {
                grid.last()
                    .and_then(|prev| prev.get(row.len()))
                    .cloned()
                    .unwrap_or_default()
            } else {
                let lines = tc.child(NS_A, "txBody").map(text_lines).unwrap_or_default();
                escape_cell(&lines.join(" / "))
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

#[derive(Default)]
struct SlideParts {
    title: Option<String>,
    texts: Vec<String>,
    tables: Vec<String>,
}

fn walk_shapes(tree: &Node, out: &mut SlideParts) {
    for ch in tree.elems() {
        if ch.ns == NS_P {
            match ch.name.as_str() {
                "sp" => {
                    let ph = placeholder_type(ch);
                    if is_chrome_placeholder(ph) {
                        continue;
                    }
                    let Some(tx) = ch.child(NS_P, "txBody") else {
                        continue;
                    };
                    let lines = text_lines(tx);
                    if lines.is_empty() {
                        continue;
                    }
                    if matches!(ph, Some("title") | Some("ctrTitle")) && out.title.is_none() {
                        out.title = Some(one_line(&lines.join(" ")));
                    } else {
                        out.texts.push(lines.join("\n"));
                    }
                }
                "grpSp" => walk_shapes(ch, out),
                "graphicFrame" => {
                    if let Some(tbl) = ch.find(&|n| n.is(NS_A, "tbl")) {
                        if let Some(md) = table_to_markdown(tbl) {
                            out.tables.push(md);
                        }
                    }
                }
                _ => {}
            }
        } else if ch.is(NS_MC, "AlternateContent") {
            if let Some(choice) = ch.child(NS_MC, "Choice") {
                walk_shapes(choice, out);
            }
        }
    }
}

/// Ghi chu nguoi noi: chu cua placeholder `body` trong notesSlide.
fn notes_text(notes: &Node) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(tree) = notes
        .child(NS_P, "cSld")
        .and_then(|c| c.child(NS_P, "spTree"))
    {
        collect_notes(tree, &mut lines);
    }
    lines
}

fn collect_notes(tree: &Node, lines: &mut Vec<String>) {
    for ch in tree.elems() {
        if ch.is(NS_P, "sp") {
            if placeholder_type(ch) == Some("body") {
                if let Some(tx) = ch.child(NS_P, "txBody") {
                    lines.extend(text_lines(tx));
                }
            }
        } else if ch.is(NS_P, "grpSp") {
            collect_notes(ch, lines);
        }
    }
}

pub(crate) fn convert(bytes: &[u8], limits: &Limits, deadline: &Deadline) -> Result<Output> {
    let mut pkg = Package::open(bytes, limits)?;
    let pres = pkg
        .read_xml(PRESENTATION)?
        .ok_or_else(|| DocError::Corrupt("pptx: missing ppt/presentation.xml".into()))?;
    let rels = match pkg.read_xml("ppt/_rels/presentation.xml.rels")? {
        Some(r) => relationships(&r),
        None => {
            return Err(DocError::Corrupt(
                "pptx: missing presentation relationships".into(),
            ))
        }
    };
    let ids: Vec<String> = pres
        .child(NS_P, "sldIdLst")
        .map(|l| {
            l.elems()
                .filter(|n| n.is(NS_P, "sldId"))
                .filter_map(|n| n.attr(NS_R, "id").map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    if ids.is_empty() {
        return Err(DocError::Corrupt("pptx: no slides listed".into()));
    }
    if ids.len() > limits.max_pages {
        return Err(DocError::TooLarge(format!(
            "pptx has {} slides (limit {})",
            ids.len(),
            limits.max_pages
        )));
    }

    let mut md = String::new();
    let mut hidden = 0usize;
    let mut failed = 0usize;
    let mut skipped_parts = 0usize;
    let mut text_chars = 0usize;
    for (i, rid) in ids.iter().enumerate() {
        deadline.check()?;
        let n = i + 1;
        let Some(slide_path) = rels
            .get(rid)
            .and_then(|(t, _)| resolve_target(PRESENTATION, t))
        else {
            failed += 1;
            continue;
        };
        let slide = match pkg.read_xml(&slide_path) {
            Ok(Some(s)) => s,
            // loi tai nguyen (qua lon) la loi chung; chi tep thieu/hong tung slide moi bo qua
            Err(e @ DocError::TooLarge(_)) => return Err(e),
            Ok(None) | Err(_) => {
                failed += 1;
                continue;
            }
        };
        if slide.attr("", "show") == Some("0") {
            hidden += 1;
            continue;
        }

        // quan he cua slide: ghi chu, bieu do, SmartArt
        let rels_path = match slide_path.rsplit_once('/') {
            Some((dir, file)) => format!("{dir}/_rels/{file}.rels"),
            None => format!("_rels/{slide_path}.rels"),
        };
        let mut notes_lines = Vec::new();
        if let Some(r) = pkg.read_xml(&rels_path).ok().flatten() {
            for (target, ty) in relationships(&r).into_values() {
                if ty.ends_with("/notesSlide") {
                    if let Some(np) = resolve_target(&slide_path, &target) {
                        match pkg.read_xml(&np) {
                            Ok(Some(nx)) => notes_lines = notes_text(&nx),
                            Err(e @ DocError::TooLarge(_)) => return Err(e),
                            _ => {}
                        }
                    }
                } else if ty.ends_with("/chart") || ty.ends_with("/diagramData") {
                    skipped_parts += 1;
                }
            }
        }

        let mut parts = SlideParts::default();
        if let Some(tree) = slide
            .child(NS_P, "cSld")
            .and_then(|c| c.child(NS_P, "spTree"))
        {
            walk_shapes(tree, &mut parts);
        }
        if parts.title.is_none()
            && parts.texts.is_empty()
            && parts.tables.is_empty()
            && notes_lines.is_empty()
        {
            continue;
        }
        text_chars += parts.title.as_deref().map_or(0, |t| t.chars().count())
            + parts
                .texts
                .iter()
                .chain(parts.tables.iter())
                .map(|t| t.chars().count())
                .sum::<usize>()
            + notes_lines.iter().map(|t| t.chars().count()).sum::<usize>();

        md.push_str(&format!("<!-- s:{n} -->\n"));
        match &parts.title {
            Some(t) => md.push_str(&format!("## Slide {n}: {t}\n\n")),
            None => md.push_str(&format!("## Slide {n}\n\n")),
        }
        for t in parts.texts.iter().chain(parts.tables.iter()) {
            md.push_str(t);
            md.push_str("\n\n");
        }
        if !notes_lines.is_empty() {
            for (j, l) in notes_lines.iter().enumerate() {
                let prefix = if j == 0 { "> Ghi chú: " } else { "> " };
                md.push_str(&format!("{prefix}{l}\n"));
            }
            md.push('\n');
        }
        if md.chars().count() > limits.max_md_chars {
            return Err(DocError::TooLarge(format!(
                "converted text exceeds {} characters",
                limits.max_md_chars
            )));
        }
    }
    if failed == ids.len() {
        return Err(DocError::Corrupt("pptx: no slide could be read".into()));
    }
    if text_chars == 0 {
        return Err(DocError::EmptyText("This PPTX has no readable text".into()));
    }

    let mut warnings = Vec::new();
    if hidden > 0 {
        warnings.push(Warning::HiddenSlidesSkipped(hidden));
    }
    if skipped_parts > 0 {
        warnings.push(Warning::PartsSkipped(skipped_parts));
    }
    if failed > 0 {
        warnings.push(Warning::PagesFailed(failed));
    }
    Ok(Output {
        markdown: collapse_blank_lines(&md),
        page_count: Some(ids.len()),
        warnings,
    })
}
