//! Thu vien tai lieu cua Hoi AI (ADR-21 muc 3): 3 bang `ai_documents`, `ai_conversation_documents`,
//! `ai_message_documents` va tep `.md` nam o `{thu muc du lieu app}/documents/`.
//!
//! - Noi dung `.md` KHONG nam trong DB; DB chi giu duong dan TUONG DOI (`documents/00000012.md`) va ma bam.
//! - Ghi tep nguyen tu: ghi `.md.tmp` roi doi ten; dong DB chi duoc commit sau khi doi ten xong.
//! - Khong giu tep goc. Khong co ham nao o day tra duong dan tuyet doi cho tang tren.

use crate::error::{Result, StoreError};
use crate::store::Store;
use rusqlite::{params, OptionalExtension, Row};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub const DOC_DIR: &str = "documents";
pub const MAX_DOCS_PER_CONVERSATION: i64 = 5;

const NOW: &str = "strftime('%Y-%m-%dT%H:%M:%fZ','now')";

pub fn sha256_hex(bytes: &[u8]) -> String {
    let d = Sha256::digest(bytes);
    d.iter().map(|b| format!("{b:02x}")).collect()
}

/// Dau vao khi them tai lieu. `md_sha256`, `md_chars`, `est_tokens` va `md_path` do `add_document` tinh.
#[derive(Debug, Clone)]
pub struct NewDocument {
    pub display_name: String,
    /// `pdf` | `docx` | `pptx`
    pub format: String,
    pub content_sha256: String,
    pub original_bytes: i64,
    pub page_count: Option<i64>,
    pub warnings: Vec<String>,
    pub converter_version: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub document_id: i64,
    pub display_name: String,
    pub format: String,
    pub content_sha256: String,
    pub md_sha256: String,
    /// Tuong doi, vd `documents/00000012.md`. Khong dua ra giao dien.
    pub md_path: String,
    pub original_bytes: i64,
    pub md_chars: i64,
    pub est_tokens: i64,
    pub page_count: Option<i64>,
    pub warnings: Vec<String>,
    pub converter_version: String,
    pub created_at: String,
    pub last_used_at: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DocStats {
    pub count: i64,
    pub total_md_chars: i64,
    pub total_original_bytes: i64,
}

/// Mot dong `ai_message_documents`: luot hoi da dung tai lieu nao va bao nhieu doan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocUse {
    pub document_id: Option<i64>,
    pub document_name: String,
    pub chars_sent: i64,
    pub chunks_used: i64,
    pub chunks_total: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SweepReport {
    pub tmp_removed: usize,
    pub orphans_removed: usize,
}

const DOC_COLS: &str = "document_id, display_name, format, content_sha256, md_sha256, md_path, original_bytes, md_chars, \
     est_tokens, page_count, warnings, converter_version, created_at, last_used_at";

fn doc_from(r: &Row) -> rusqlite::Result<Document> {
    let warnings: String = r.get(10)?;
    Ok(Document {
        document_id: r.get(0)?,
        display_name: r.get(1)?,
        format: r.get(2)?,
        content_sha256: r.get(3)?,
        md_sha256: r.get(4)?,
        md_path: r.get(5)?,
        original_bytes: r.get(6)?,
        md_chars: r.get(7)?,
        est_tokens: r.get(8)?,
        page_count: r.get(9)?,
        warnings: serde_json::from_str(&warnings).unwrap_or_default(),
        converter_version: r.get(11)?,
        created_at: r.get(12)?,
        last_used_at: r.get(13)?,
    })
}

fn io<T>(r: std::io::Result<T>) -> Result<T> {
    r.map_err(|e| StoreError::Io(e.kind().to_string()))
}

/// Ten tep hop le trong `documents/`: `00000012.md` hoac `00000012.md.tmp` (8 chu so).
fn doc_file_kind(name: &str) -> Option<bool> {
    let (stem, tmp) = match name.strip_suffix(".md.tmp") {
        Some(s) => (s, true),
        None => (name.strip_suffix(".md")?, false),
    };
    (stem.len() == 8 && stem.bytes().all(|b| b.is_ascii_digit())).then_some(tmp)
}

/// Thu muc dung chung cua cac tep `.md`. `root` la `app_data_dir()` (khong ghep tay duong dan).
#[derive(Debug, Clone)]
pub struct DocFiles {
    root: PathBuf,
}

impl DocFiles {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn dir(&self) -> PathBuf {
        self.root.join(DOC_DIR)
    }

    pub fn rel_path(document_id: i64) -> String {
        format!("{DOC_DIR}/{document_id:08}.md")
    }

    /// `rel` luon do `rel_path` hoac cot `md_path` (da CHECK: khong `..`, khong `/` dau, khong `:`) sinh ra.
    fn abs(&self, rel: &str) -> Result<PathBuf> {
        if rel.starts_with('/')
            || rel.contains("..")
            || rel.contains('\\')
            || rel.contains(':')
            || !rel.starts_with("documents/")
        {
            return Err(StoreError::Doc("doc_missing"));
        }
        Ok(self.root.join(rel))
    }

    /// Ghi `rel` nguyen tu: `.tmp` -> fsync -> doi ten.
    pub fn write_atomic(&self, rel: &str, text: &str) -> Result<()> {
        let dst = self.abs(rel)?;
        io(fs::create_dir_all(self.dir()))?;
        let tmp = PathBuf::from(format!("{}.tmp", dst.display()));
        let res = (|| -> std::io::Result<()> {
            let mut f = fs::File::create(&tmp)?;
            f.write_all(text.as_bytes())?;
            f.sync_all()?;
            fs::rename(&tmp, &dst)
        })();
        if res.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        io(res)
    }

    /// Doc `.md` va doi chieu `md_sha256`. Mat tep hoac lech ma bam: `doc_missing` (khong tu khoi phuc).
    pub fn read_verified(&self, doc: &Document) -> Result<String> {
        let path = self.abs(&doc.md_path)?;
        let bytes = fs::read(path).map_err(|_| StoreError::Doc("doc_missing"))?;
        if sha256_hex(&bytes) != doc.md_sha256 {
            return Err(StoreError::Doc("doc_missing"));
        }
        String::from_utf8(bytes).map_err(|_| StoreError::Doc("doc_missing"))
    }

    pub fn remove(&self, rel: &str) {
        if let Ok(p) = self.abs(rel) {
            let _ = fs::remove_file(p);
        }
    }

    /// Luc khoi dong: xoa `*.md.tmp` va tep `.md` khong co dong DB. Tep la (ten khac mau) giu nguyen.
    pub fn sweep_orphans(&self, store: &Store) -> Result<SweepReport> {
        let mut report = SweepReport::default();
        let known: std::collections::HashSet<String> = {
            let mut stmt = store.conn().prepare("SELECT md_path FROM ai_documents")?;
            let rows = stmt
                .query_map([], |r| r.get::<_, String>(0))?
                .collect::<rusqlite::Result<_>>()?;
            rows
        };
        let Ok(rd) = fs::read_dir(self.dir()) else {
            return Ok(report);
        };
        for entry in rd.flatten() {
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            let Some(is_tmp) = doc_file_kind(&name) else {
                continue;
            };
            if !entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
                continue;
            }
            if is_tmp {
                if fs::remove_file(entry.path()).is_ok() {
                    report.tmp_removed += 1;
                }
            } else if !known.contains(&format!("{DOC_DIR}/{name}"))
                && fs::remove_file(entry.path()).is_ok()
            {
                report.orphans_removed += 1;
            }
        }
        Ok(report)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }
}

impl Store {
    pub fn find_document_by_content(&self, content_sha256: &str) -> Result<Option<Document>> {
        Ok(self
            .conn()
            .query_row(
                &format!("SELECT {DOC_COLS} FROM ai_documents WHERE content_sha256 = ?1"),
                [content_sha256],
                doc_from,
            )
            .optional()?)
    }

    pub fn get_document(&self, id: i64) -> Result<Option<Document>> {
        Ok(self
            .conn()
            .query_row(
                &format!("SELECT {DOC_COLS} FROM ai_documents WHERE document_id = ?1"),
                [id],
                doc_from,
            )
            .optional()?)
    }

    /// Thu vien: moi nhat truoc.
    pub fn list_documents(&self) -> Result<Vec<Document>> {
        let mut stmt = self.conn().prepare(&format!(
            "SELECT {DOC_COLS} FROM ai_documents ORDER BY created_at DESC, document_id DESC"
        ))?;
        let rows = stmt
            .query_map([], doc_from)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// Tai lieu gan vao mot cuoc hoi thoai, theo thu tu gan (D1, D2... lay theo thu tu nay).
    pub fn list_attached_documents(&self, conversation_id: i64) -> Result<Vec<Document>> {
        let cols = DOC_COLS
            .split(", ")
            .map(|c| format!("d.{c}"))
            .collect::<Vec<_>>()
            .join(", ");
        let mut stmt = self.conn().prepare(&format!(
            "SELECT {cols} FROM ai_conversation_documents a JOIN ai_documents d ON d.document_id = a.document_id \
             WHERE a.conversation_id = ?1 ORDER BY a.attached_at, d.document_id"
        ))?;
        let rows = stmt
            .query_map([conversation_id], doc_from)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    pub fn count_attached_documents(&self, conversation_id: i64) -> Result<i64> {
        Ok(self.conn().query_row(
            "SELECT count(*) FROM ai_conversation_documents WHERE conversation_id = ?1",
            [conversation_id],
            |r| r.get(0),
        )?)
    }

    /// Them tai lieu da chuyen doi: dong DB va tep `.md` cung thanh cong hoac cung khong.
    /// Thu tu: chen dong (chua commit) -> ghi `.tmp` -> doi ten -> cap nhat `md_path` -> commit.
    pub fn add_document(
        &self,
        files: &DocFiles,
        new: &NewDocument,
        markdown: &str,
    ) -> Result<Document> {
        let md_sha = sha256_hex(markdown.as_bytes());
        let md_chars = markdown.chars().count() as i64;
        let est_tokens = (md_chars + 2) / 3;
        let warnings = serde_json::to_string(&new.warnings).unwrap_or_else(|_| "[]".into());
        let tx = self.conn().unchecked_transaction()?;
        tx.execute(
            &format!(
                "INSERT INTO ai_documents (display_name, format, content_sha256, md_sha256, md_path, original_bytes, md_chars, \
                 est_tokens, page_count, warnings, converter_version, created_at) \
                 VALUES (?1, ?2, ?3, ?4, 'documents/pending.md', ?5, ?6, ?7, ?8, ?9, ?10, {NOW})"
            ),
            params![new.display_name, new.format, new.content_sha256, md_sha, new.original_bytes, md_chars, est_tokens, new.page_count, warnings, new.converter_version],
        )?;
        let id = tx.last_insert_rowid();
        let rel = DocFiles::rel_path(id);
        files.write_atomic(&rel, markdown)?;
        let finish = (|| -> Result<()> {
            tx.execute(
                "UPDATE ai_documents SET md_path = ?2 WHERE document_id = ?1",
                params![id, rel],
            )?;
            tx.commit()?;
            Ok(())
        })();
        if let Err(e) = finish {
            files.remove(&rel);
            return Err(e);
        }
        self.get_document(id)?
            .ok_or(StoreError::NotFound("document"))
    }

    /// Gan idempotent. Qua 5 tai lieu: `doc_limit_reached`.
    pub fn attach_document(&self, conversation_id: i64, document_id: i64) -> Result<()> {
        let exists: i64 = self.conn().query_row(
            "SELECT count(*) FROM ai_conversation_documents WHERE conversation_id = ?1 AND document_id = ?2",
            params![conversation_id, document_id],
            |r| r.get(0),
        )?;
        if exists > 0 {
            return Ok(());
        }
        let res = self.conn().execute(
            &format!("INSERT INTO ai_conversation_documents (conversation_id, document_id, attached_at) VALUES (?1, ?2, {NOW})"),
            params![conversation_id, document_id],
        );
        match res {
            Ok(_) => Ok(()),
            Err(e) if e.to_string().contains("ai_doc_limit_reached") => {
                Err(StoreError::Doc("doc_limit_reached"))
            }
            Err(e) => Err(e.into()),
        }
    }

    pub fn detach_document(&self, conversation_id: i64, document_id: i64) -> Result<bool> {
        Ok(self.conn().execute(
            "DELETE FROM ai_conversation_documents WHERE conversation_id = ?1 AND document_id = ?2",
            params![conversation_id, document_id],
        )? > 0)
    }

    pub fn touch_document(&self, document_id: i64) -> Result<()> {
        self.conn().execute(
            &format!("UPDATE ai_documents SET last_used_at = {NOW} WHERE document_id = ?1"),
            [document_id],
        )?;
        Ok(())
    }

    /// Xoa dong DB (CASCADE sang bang gan) roi xoa tep. `None` = khong co tai lieu; `Some(n)` = so cuoc hoi thoai bi go.
    pub fn delete_document(&self, files: &DocFiles, document_id: i64) -> Result<Option<usize>> {
        let Some(doc) = self.get_document(document_id)? else {
            return Ok(None);
        };
        let detached: i64 = self.conn().query_row(
            "SELECT count(*) FROM ai_conversation_documents WHERE document_id = ?1",
            [document_id],
            |r| r.get(0),
        )?;
        self.conn().execute(
            "DELETE FROM ai_documents WHERE document_id = ?1",
            [document_id],
        )?;
        files.remove(&doc.md_path);
        Ok(Some(detached as usize))
    }

    pub fn doc_stats(&self) -> Result<DocStats> {
        Ok(self.conn().query_row(
            "SELECT count(*), coalesce(sum(md_chars), 0), coalesce(sum(original_bytes), 0) FROM ai_documents",
            [],
            |r| Ok(DocStats { count: r.get(0)?, total_md_chars: r.get(1)?, total_original_bytes: r.get(2)? }),
        )?)
    }

    /// Ghi lai cac tai lieu da dung cho mot tin nhan (thay the dong cu: dung cho "Thu lai").
    pub fn replace_message_documents(&self, message_id: i64, uses: &[DocUse]) -> Result<()> {
        self.conn().execute(
            "DELETE FROM ai_message_documents WHERE message_id = ?1",
            [message_id],
        )?;
        for u in uses {
            self.conn().execute(
                "INSERT INTO ai_message_documents (message_id, document_id, document_name, chars_sent, chunks_used, chunks_total) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![message_id, u.document_id, u.document_name, u.chars_sent, u.chunks_used, u.chunks_total],
            )?;
        }
        Ok(())
    }

    pub fn list_message_documents(&self, message_id: i64) -> Result<Vec<DocUse>> {
        let mut stmt = self.conn().prepare(
            "SELECT document_id, document_name, chars_sent, chunks_used, chunks_total FROM ai_message_documents \
             WHERE message_id = ?1 ORDER BY rowid",
        )?;
        let rows = stmt
            .query_map([message_id], |r| {
                Ok(DocUse {
                    document_id: r.get(0)?,
                    document_name: r.get(1)?,
                    chars_sent: r.get(2)?,
                    chunks_used: r.get(3)?,
                    chunks_total: r.get(4)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names_are_recognised_strictly() {
        assert_eq!(doc_file_kind("00000012.md"), Some(false));
        assert_eq!(doc_file_kind("00000012.md.tmp"), Some(true));
        assert_eq!(doc_file_kind("12.md"), None);
        assert_eq!(doc_file_kind("notes.md"), None);
        assert_eq!(doc_file_kind("00000012.txt"), None);
    }

    #[test]
    fn abs_rejects_escapes() {
        let f = DocFiles::new("/tmp/x");
        for bad in [
            "/etc/passwd",
            "documents/../x.md",
            "documents\\x.md",
            "C:/x.md",
            "other/00000001.md",
        ] {
            assert!(f.abs(bad).is_err(), "{bad}");
        }
        assert!(f.abs("documents/00000001.md").is_ok());
    }
}
