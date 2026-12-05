//! Doc goi OOXML (zip) an toan: chi doc vao bo nho, khong ghi muc zip ra dia, chan ten muc nguy hiem,
//! doc THAT bang `take` va dem byte thuc (kich thuoc khai bao trong zip co the noi doi).

use std::collections::BTreeMap;
use std::io::{Cursor, Read};

use zip::result::ZipError;
use zip::ZipArchive;

use crate::error::{DocError, Result};
use crate::limits::Limits;
use crate::xml::{self, Node};

pub(crate) struct Package<'a> {
    archive: ZipArchive<Cursor<&'a [u8]>>,
    max_entry: u64,
    max_total: u64,
    read_total: u64,
    max_depth: usize,
    max_nodes: usize,
    names: Vec<String>,
}

/// Ten muc hop le: khong rong, khong tuyet doi, khong o dia Windows, khong co thanh phan `..`, khong NUL.
fn safe_entry_name(name: &str) -> bool {
    if name.is_empty() || name.contains('\0') || name.starts_with('/') || name.starts_with('\\') {
        return false;
    }
    let b = name.as_bytes();
    if b.len() >= 2 && b[1] == b':' && b[0].is_ascii_alphabetic() {
        return false;
    }
    !name.split(['/', '\\']).any(|part| part == "..")
}

impl<'a> Package<'a> {
    pub(crate) fn open(bytes: &'a [u8], limits: &Limits) -> Result<Self> {
        let mut archive = ZipArchive::new(Cursor::new(bytes))
            .map_err(|e| DocError::Corrupt(format!("zip: {e}")))?;
        if archive.len() > limits.max_zip_entries {
            return Err(DocError::TooLarge(format!(
                "zip has {} entries (limit {})",
                archive.len(),
                limits.max_zip_entries
            )));
        }
        let mut names = Vec::with_capacity(archive.len());
        for i in 0..archive.len() {
            let f = archive
                .by_index_raw(i)
                .map_err(|e| DocError::Corrupt(format!("zip entry: {e}")))?;
            let name = f
                .name()
                .map_err(|e| DocError::Corrupt(format!("zip entry name: {e}")))?
                .into_owned();
            if !safe_entry_name(&name) {
                return Err(DocError::Corrupt(
                    "zip has an entry with an unsafe path".into(),
                ));
            }
            names.push(name);
        }
        Ok(Package {
            archive,
            max_entry: limits.max_entry_bytes,
            max_total: limits.max_total_bytes,
            read_total: 0,
            max_depth: limits.max_xml_depth,
            max_nodes: limits.max_xml_nodes,
            names,
        })
    }

    pub(crate) fn names(&self) -> &[String] {
        &self.names
    }

    /// Doc mot muc vao bo nho, toi da `max_entry` byte THUC; vuot thi `TooLarge` (khong cap phat them).
    pub(crate) fn read(&mut self, name: &str) -> Result<Option<Vec<u8>>> {
        let file = match self.archive.by_name(name) {
            Ok(f) => f,
            Err(ZipError::FileNotFound) => return Ok(None),
            Err(e) => return Err(DocError::Corrupt(format!("zip entry: {e}"))),
        };
        // kich thuoc khai bao chi dung de tu choi som; gioi han that la `take`
        if file.size() > self.max_entry {
            return Err(DocError::TooLarge(format!(
                "zip entry declares {} bytes (limit {})",
                file.size(),
                self.max_entry
            )));
        }
        let budget = self
            .max_entry
            .min(self.max_total.saturating_sub(self.read_total));
        let mut out = Vec::with_capacity(file.size().min(budget).min(1 << 20) as usize);
        let mut limited = file.take(budget + 1);
        limited
            .read_to_end(&mut out)
            .map_err(|e| DocError::Corrupt(format!("zip read: {e}")))?;
        if out.len() as u64 > budget {
            return Err(DocError::TooLarge(
                "zip entry expands beyond the limit (possible zip bomb)".into(),
            ));
        }
        self.read_total += out.len() as u64;
        Ok(Some(out))
    }

    pub(crate) fn read_xml(&mut self, name: &str) -> Result<Option<Node>> {
        match self.read(name)? {
            None => Ok(None),
            Some(b) => Ok(Some(xml::parse(&b, self.max_depth, self.max_nodes)?)),
        }
    }
}

/// Quan he trong `_rels/*.rels`: Id -> (Target, Type). Bo qua quan he ngoai (`TargetMode="External"`).
pub(crate) fn relationships(rels: &Node) -> BTreeMap<String, (String, String)> {
    let mut m = BTreeMap::new();
    for r in rels.elems().filter(|n| n.name == "Relationship") {
        if r.attr("", "TargetMode")
            .is_some_and(|v| v.eq_ignore_ascii_case("external"))
        {
            continue;
        }
        if let (Some(id), Some(target)) = (r.attr("", "Id"), r.attr("", "Target")) {
            m.insert(
                id.to_string(),
                (
                    target.to_string(),
                    r.attr("", "Type").unwrap_or("").to_string(),
                ),
            );
        }
    }
    m
}

/// Giai quyet `target` tuong doi voi thu muc cua phan `base_part` (vd "ppt/presentation.xml" + "slides/slide1.xml").
/// Target bat dau bang `/` la tu goc goi. Tra `None` neu thoat khoi goc goi.
pub(crate) fn resolve_target(base_part: &str, target: &str) -> Option<String> {
    let mut parts: Vec<&str> = Vec::new();
    if !target.starts_with('/') {
        let dir = base_part.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
        parts.extend(dir.split('/').filter(|s| !s.is_empty()));
    }
    for seg in target.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            s => parts.push(s),
        }
    }
    Some(parts.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_relative_and_absolute_targets() {
        assert_eq!(
            resolve_target("ppt/presentation.xml", "slides/slide1.xml").as_deref(),
            Some("ppt/slides/slide1.xml")
        );
        assert_eq!(
            resolve_target("ppt/slides/slide1.xml", "../notesSlides/notesSlide1.xml").as_deref(),
            Some("ppt/notesSlides/notesSlide1.xml")
        );
        assert_eq!(
            resolve_target("ppt/presentation.xml", "/ppt/slides/slide2.xml").as_deref(),
            Some("ppt/slides/slide2.xml")
        );
        assert_eq!(
            resolve_target("ppt/presentation.xml", "../../etc/passwd"),
            None
        );
    }

    #[test]
    fn entry_name_rules() {
        assert!(safe_entry_name("word/document.xml"));
        assert!(!safe_entry_name("../evil"));
        assert!(!safe_entry_name("word/../../evil"));
        assert!(!safe_entry_name("/etc/passwd"));
        assert!(!safe_entry_name("C:\\x"));
        assert!(!safe_entry_name("a\\..\\b"));
        assert!(!safe_entry_name(""));
    }
}
