//! Cay XML nho cho DOCX/PPTX (ADR-21 muc 2.6). Doc bang quick-xml, giai quyet namespace (so khop theo URI,
//! khong theo tien to), bo qua DTD: gap `<!DOCTYPE` co `ENTITY` thi tu choi. Gioi han do sau va so nut.

use quick_xml::events::Event;
use quick_xml::name::ResolveResult;
use quick_xml::NsReader;

use crate::error::{DocError, Result};

pub const NS_W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
pub const NS_A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
pub const NS_P: &str = "http://schemas.openxmlformats.org/presentationml/2006/main";
pub const NS_R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
pub const NS_WP: &str = "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing";
pub const NS_MC: &str = "http://schemas.openxmlformats.org/markup-compatibility/2006";

/// "Strict" OOXML dung URI khac voi "Transitional"; quy ve mot ban de so khop.
fn normalize_ns(uri: &str) -> String {
    match uri {
        "http://purl.oclc.org/ooxml/wordprocessingml/main" => NS_W,
        "http://purl.oclc.org/ooxml/drawingml/main" => NS_A,
        "http://purl.oclc.org/ooxml/presentationml/main" => NS_P,
        "http://purl.oclc.org/ooxml/officeDocument/relationships" => NS_R,
        "http://purl.oclc.org/ooxml/drawingml/wordprocessingDrawing" => NS_WP,
        other => other,
    }
    .to_string()
}

#[derive(Debug, Clone)]
pub struct Attr {
    pub ns: String,
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone)]
pub enum Child {
    Elem(Node),
    Text(String),
}

#[derive(Debug, Clone, Default)]
pub struct Node {
    pub ns: String,
    pub name: String,
    pub attrs: Vec<Attr>,
    pub children: Vec<Child>,
}

impl Node {
    pub fn is(&self, ns: &str, name: &str) -> bool {
        self.name == name && self.ns == ns
    }

    pub fn attr(&self, ns: &str, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|a| a.name == name && a.ns == ns)
            .map(|a| a.value.as_str())
    }

    pub fn elems(&self) -> impl Iterator<Item = &Node> {
        self.children.iter().filter_map(|c| match c {
            Child::Elem(n) => Some(n),
            Child::Text(_) => None,
        })
    }

    pub fn child(&self, ns: &str, name: &str) -> Option<&Node> {
        self.elems().find(|n| n.is(ns, name))
    }

    /// Toan bo chu truc tiep (khong di xuong con).
    pub fn own_text(&self) -> String {
        self.children
            .iter()
            .filter_map(|c| match c {
                Child::Text(t) => Some(t.as_str()),
                Child::Elem(_) => None,
            })
            .collect()
    }

    /// Tim phan tu dau tien (duyet sau) thoa dieu kien.
    pub fn find<'a>(&'a self, pred: &dyn Fn(&Node) -> bool) -> Option<&'a Node> {
        for n in self.elems() {
            if pred(n) {
                return Some(n);
            }
            if let Some(f) = n.find(pred) {
                return Some(f);
            }
        }
        None
    }

    /// Dem phan tu thoa dieu kien trong cay con.
    pub fn count(&self, pred: &dyn Fn(&Node) -> bool) -> usize {
        self.elems()
            .map(|n| usize::from(pred(n)) + n.count(pred))
            .sum()
    }
}

fn ns_of(res: &ResolveResult<'_>) -> String {
    match res {
        ResolveResult::Bound(ns) => normalize_ns(ns.as_ref()),
        _ => String::new(),
    }
}

fn corrupt(e: impl std::fmt::Display) -> DocError {
    DocError::Corrupt(format!("xml: {e}"))
}

/// Chu (khong rong khoang trang) moi giu trong cay, tru phan tu `t` (w:t, a:t) can giu nguyen khoang trang.
fn keep_text(parent: &str, text: &str) -> bool {
    parent == "t" || !text.trim().is_empty()
}

fn make_node(
    reader: &NsReader<&[u8]>,
    e: &quick_xml::events::BytesStart<'_>,
    elem_ns: String,
) -> Result<Node> {
    let local = e.local_name().as_ref().to_string();
    let mut attrs = Vec::new();
    for a in e.attributes() {
        let a = a.map_err(corrupt)?;
        let key = a.key;
        // khai bao namespace khong phai du lieu
        if key.as_ref() == "xmlns" || key.as_ref().starts_with("xmlns:") {
            continue;
        }
        let (ares, alocal) = reader.resolver().resolve_attribute(key);
        let ans = ns_of(&ares);
        let name = alocal.as_ref().to_string();
        let value = a
            .normalized_value(quick_xml::XmlVersion::Implicit1_0)
            .map_err(corrupt)?
            .into_owned();
        attrs.push(Attr {
            ns: ans,
            name,
            value,
        });
    }
    Ok(Node {
        ns: elem_ns,
        name: local,
        attrs,
        children: Vec::new(),
    })
}

fn push_text(stack: &mut [Node], text: String, nodes: &mut usize, max_nodes: usize) -> Result<()> {
    if let Some(top) = stack.last_mut() {
        if keep_text(&top.name, &text) {
            // gop voi doan chu truoc do (chu va thuc the tach thanh nhieu su kien)
            if let Some(Child::Text(prev)) = top.children.last_mut() {
                prev.push_str(&text);
            } else {
                *nodes += 1;
                if *nodes > max_nodes {
                    return Err(DocError::TooLarge("xml has too many nodes".into()));
                }
                top.children.push(Child::Text(text));
            }
        }
    }
    Ok(())
}

fn attach(stack: &mut [Node], root: &mut Option<Node>, node: Node) -> Result<()> {
    match stack.last_mut() {
        Some(top) => top.children.push(Child::Elem(node)),
        None => {
            if root.is_some() {
                return Err(DocError::Corrupt("xml: multiple roots".into()));
            }
            *root = Some(node);
        }
    }
    Ok(())
}

pub fn parse(bytes: &[u8], max_depth: usize, max_nodes: usize) -> Result<Node> {
    let mut reader = NsReader::from_reader(bytes);
    reader.config_mut().check_end_names = true;
    let mut buf = Vec::new();
    let mut stack: Vec<Node> = Vec::new();
    let mut root: Option<Node> = None;
    let mut nodes = 0usize;

    loop {
        buf.clear();
        let (res, ev) = reader.read_resolved_event_into(&mut buf).map_err(corrupt)?;
        let elem_ns = ns_of(&res);
        match ev {
            Event::Start(e) => {
                nodes += 1;
                if nodes > max_nodes {
                    return Err(DocError::TooLarge("xml has too many nodes".into()));
                }
                if stack.len() + 1 > max_depth {
                    return Err(DocError::Corrupt("xml nesting too deep".into()));
                }
                stack.push(make_node(&reader, &e, elem_ns)?);
            }
            Event::Empty(e) => {
                nodes += 1;
                if nodes > max_nodes {
                    return Err(DocError::TooLarge("xml has too many nodes".into()));
                }
                if stack.len() + 1 > max_depth {
                    return Err(DocError::Corrupt("xml nesting too deep".into()));
                }
                let node = make_node(&reader, &e, elem_ns)?;
                attach(&mut stack, &mut root, node)?;
            }
            Event::End(_) => {
                let node = stack
                    .pop()
                    .ok_or_else(|| DocError::Corrupt("xml: unbalanced end tag".into()))?;
                attach(&mut stack, &mut root, node)?;
            }
            Event::Text(t) => {
                let s = t
                    .xml_content(quick_xml::XmlVersion::Implicit1_0)
                    .into_owned();
                push_text(&mut stack, s, &mut nodes, max_nodes)?;
            }
            Event::CData(c) => {
                let s = c
                    .xml_content(quick_xml::XmlVersion::Implicit1_0)
                    .into_owned();
                push_text(&mut stack, s, &mut nodes, max_nodes)?;
            }
            Event::GeneralRef(r) => {
                // thuc the tu dinh nghia khong ton tai (DTD bi tu choi); chi giu 5 thuc the san co va tham chieu so
                let name: &str = &r;
                let text = if let Some(ch) = r.resolve_char_ref().map_err(corrupt)? {
                    ch.to_string()
                } else if let Some(s) = quick_xml::escape::resolve_predefined_entity(name) {
                    s.to_string()
                } else {
                    String::new()
                };
                push_text(&mut stack, text, &mut nodes, max_nodes)?;
            }
            Event::DocType(d) => {
                let raw = d.as_bytes();
                if raw.windows(6).any(|w| w.eq_ignore_ascii_case(b"ENTITY")) {
                    return Err(DocError::Corrupt(
                        "xml: DTD with entity declarations is not allowed".into(),
                    ));
                }
            }
            Event::Eof => break,
            Event::Decl(_) | Event::PI(_) | Event::Comment(_) => {}
        }
    }
    if !stack.is_empty() {
        return Err(DocError::Corrupt("xml: unclosed element".into()));
    }
    root.ok_or_else(|| DocError::Corrupt("xml: empty document".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_namespaces_by_uri_not_prefix() {
        let xml = format!(
            r#"<?xml version="1.0"?><x:doc xmlns:x="{NS_W}"><x:p x:val="1">A &amp; B &#233;</x:p></x:doc>"#
        );
        let root = parse(xml.as_bytes(), 256, 1000).unwrap();
        assert!(root.is(NS_W, "doc"));
        let p = root.child(NS_W, "p").unwrap();
        assert_eq!(p.attr(NS_W, "val"), Some("1"));
        assert_eq!(p.own_text(), "A & B é");
    }

    #[test]
    fn strict_namespace_is_normalized() {
        let xml = r#"<d xmlns="http://purl.oclc.org/ooxml/wordprocessingml/main"><p/></d>"#;
        let root = parse(xml.as_bytes(), 256, 1000).unwrap();
        assert!(root.is(NS_W, "d"));
        assert!(root.child(NS_W, "p").is_some());
    }

    #[test]
    fn entity_declaration_is_rejected() {
        let xml = r#"<?xml version="1.0"?><!DOCTYPE d [<!ENTITY a "bbbb">]><d>&a;</d>"#;
        assert_eq!(
            parse(xml.as_bytes(), 256, 1000).unwrap_err().code(),
            "doc_corrupt"
        );
    }

    #[test]
    fn unknown_entity_is_dropped_not_expanded() {
        let root = parse(b"<d>x&zzz;y</d>", 256, 1000).unwrap();
        assert_eq!(root.own_text(), "xy");
    }

    #[test]
    fn depth_limit() {
        let xml = format!("{}{}", "<a>".repeat(300), "</a>".repeat(300));
        assert_eq!(
            parse(xml.as_bytes(), 256, 100_000).unwrap_err().code(),
            "doc_corrupt"
        );
        assert!(parse(xml.as_bytes(), 400, 100_000).is_ok());
    }

    #[test]
    fn node_limit_and_malformed() {
        assert_eq!(
            parse(b"<a><b/><b/><b/></a>", 256, 2).unwrap_err().code(),
            "doc_too_large"
        );
        assert_eq!(
            parse(b"<a><b></a>", 256, 100).unwrap_err().code(),
            "doc_corrupt"
        );
        assert_eq!(parse(b"", 256, 100).unwrap_err().code(), "doc_corrupt");
        assert_eq!(parse(b"<a>", 256, 100).unwrap_err().code(), "doc_corrupt");
    }

    #[test]
    fn keeps_spaces_inside_t_only() {
        let root = parse(b"<d>\n  <t> hi </t>\n  </d>", 256, 100).unwrap();
        assert_eq!(root.own_text(), "");
        assert_eq!(root.child("", "t").unwrap().own_text(), " hi ");
    }
}
