//! Tai lieu trong Hoi AI (ADR-21, T-D6, T-D8, T-D9): thu vien, gan vao cuoc chat, xem truoc, dong y, dung ngu canh.
//!
//! Tep `.md` nam o `{app_data_dir}/documents/` (xem `rlt_store::DocFiles`); bang goc khong duoc giu. Noi dung tai lieu
//! KHONG bao gio vao nhat ky hay thong diep loi: loi chi mang MA (`AiError::Doc`).

use crate::docs::{self, DocInput, Intent};
use crate::error::{AiError, Result};
use crate::history::{self, Message, MessageDocument};
use crate::provider::ProviderKind;
use crate::service::AiService;
use crate::settings;
use rlt_store::{DocFiles, DocStats, DocUse, Document, NewDocument, Store};
use serde::Serialize;

/// Ngan sach tai lieu cua Ollama (ADR-21 muc 4.2): cua so ngu canh nho.
pub const OLLAMA_DOC_BUDGET_CHARS: usize = 8000;
/// So ky tu toi da cua mot lan xem truoc.
pub const PREVIEW_MAX_CHARS: usize = 20_000;

/// Noi chay bo chuyen doi tai lieu (ADR-21 R-D2, D-1).
#[derive(Debug, Clone, Default)]
pub enum DocConverter {
    /// Chua chon: nhap tai lieu bao `doc_corrupt`. Khong bao gio ngam chay parser trong tien trinh app.
    #[default]
    Unset,
    /// Tien trinh helper rieng, tran bo nho cung va bi giet khi qua han. Cach duy nhat dung trong ban phat hanh.
    Isolated(rlt_docs::helper::HelperCommand),
    /// Chay ngay trong tien trinh goi, KHONG co tran bo nho. Chi de test.
    #[doc(hidden)]
    InProcessForTests,
}

/// Tai lieu tra ra giao dien. KHONG co duong dan (`md_path`) hay ma bam.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DocumentDto {
    pub document_id: i64,
    pub display_name: String,
    pub format: String,
    pub page_count: Option<i64>,
    pub md_chars: i64,
    pub est_tokens: i64,
    pub original_bytes: i64,
    pub warnings: Vec<String>,
    pub created_at: String,
    pub last_used_at: Option<String>,
    /// Chi co khi vua nhap: tep da co trong thu vien nen khong chuyen doi lai.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reused: Option<bool>,
}

impl DocumentDto {
    pub fn new(d: &Document, reused: Option<bool>) -> Self {
        Self {
            document_id: d.document_id,
            display_name: d.display_name.clone(),
            format: d.format.clone(),
            page_count: d.page_count,
            md_chars: d.md_chars,
            est_tokens: d.est_tokens,
            original_bytes: d.original_bytes,
            warnings: d.warnings.clone(),
            created_at: d.created_at.clone(),
            last_used_at: d.last_used_at.clone(),
            reused,
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DocStatsDto {
    pub count: i64,
    pub total_md_chars: i64,
    pub total_original_bytes: i64,
}

impl From<DocStats> for DocStatsDto {
    fn from(s: DocStats) -> Self {
        Self {
            count: s.count,
            total_md_chars: s.total_md_chars,
            total_original_bytes: s.total_original_bytes,
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DeleteOutcome {
    pub deleted: bool,
    pub detached_from: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Preview {
    pub text: String,
    pub total_chars: usize,
    pub offset: usize,
    /// Vi tri (ky tu) cua diem neo trong toan van ban xem truoc; `None` neu khong tim thay.
    pub anchor_offset: Option<usize>,
}

/// Ngu canh tai lieu cua mot luot hoi.
#[derive(Debug, Clone, Default)]
pub(crate) struct DocContext {
    /// Khoi `<documents>...</documents>`; rong khi khong co tai lieu hoac khong chon duoc manh nao.
    pub block: String,
    pub has_docs: bool,
    pub valid_refs: Vec<String>,
    pub doc_count: usize,
    pub truncated: bool,
    pub uses: Vec<DocUse>,
}

/// Ten hien thi khong duoc trung trong mot luot (khoa chinh `message_id, document_name`).
fn unique_names(names: Vec<String>) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for n in names {
        let mut cand = n.clone();
        let mut k = 2;
        while seen.contains(&cand) {
            let suffix = format!(" ({k})");
            let keep = 200usize.saturating_sub(suffix.chars().count());
            cand = format!("{}{suffix}", n.chars().take(keep).collect::<String>());
            k += 1;
        }
        seen.push(cand);
    }
    seen
}

/// Dung ngu canh tai lieu cua cuoc chat `conv`: doc tung `.md` (kiem ma bam), chon manh, dung khoi.
/// Tep mat hoac bi sua tra `doc_missing` TRUOC khi gui bat cu thu gi.
pub(crate) fn build_doc_context(
    st: &Store,
    files: &DocFiles,
    conv: i64,
    query: &str,
    intent: Intent,
    budget: usize,
) -> Result<DocContext> {
    let attached = st.list_attached_documents(conv)?;
    if attached.is_empty() {
        return Ok(DocContext::default());
    }
    let mut inputs = Vec::with_capacity(attached.len());
    for d in &attached {
        let markdown = files.read_verified(d)?;
        inputs.push(DocInput {
            name: d.display_name.clone(),
            format: d.format.clone(),
            pages: d.page_count.map(|p| p.max(0) as usize),
            markdown,
        });
    }
    let sel = docs::select(&inputs, query, budget, intent);
    let names = unique_names(attached.iter().map(|d| d.display_name.clone()).collect());
    let uses: Vec<DocUse> = attached
        .iter()
        .zip(&sel.docs)
        .zip(names)
        .map(|((d, ds), name)| DocUse {
            document_id: Some(d.document_id),
            document_name: name,
            chars_sent: ds
                .chunks
                .iter()
                .map(|c| c.text.chars().count() as i64)
                .sum(),
            chunks_used: ds.chunks.len() as i64,
            chunks_total: ds.total_chunks as i64,
        })
        .collect();
    Ok(DocContext {
        block: docs::render_documents_block(&sel),
        has_docs: true,
        valid_refs: docs::valid_refs(&sel),
        doc_count: attached.len(),
        truncated: sel.truncated,
        uses,
    })
}

/// So ky tu ngu canh -> `num_ctx` cua Ollama: lam tron len boi so cua 4096, 4096..=32768 (ADR-21 muc 4.2).
pub(crate) fn ollama_num_ctx(total_chars: usize) -> u32 {
    let tokens = total_chars / 3 + 1024;
    let rounded = tokens.div_ceil(4096) * 4096;
    rounded.clamp(4096, 32768) as u32
}

/// Ten hien thi: chi lay ten tep cuoi duong dan, bo ky tu dieu khien, cat 120 ky tu; rong thi dung "document".
fn clean_display_name(raw: &str) -> String {
    let base = raw.rsplit(['/', '\\']).next().unwrap_or(raw);
    let cleaned: String = base.chars().filter(|c| !c.is_control()).collect();
    let cleaned = cleaned.trim();
    if cleaned.is_empty() {
        "document".to_string()
    } else {
        cleaned.chars().take(120).collect()
    }
}

fn label_of(i: usize) -> String {
    format!("D{}", i + 1)
}

/// Gan `docs_used`, `doc_refs`, `context_doc_truncated` cho cac tin tra loi (tu dong da ghi cho tin hoi lien ket).
pub(crate) fn decorate_messages(st: &Store, msgs: &mut [Message]) -> Result<()> {
    let user_flags: Vec<(i64, Option<bool>)> = msgs
        .iter()
        .filter(|m| m.role == "user")
        .map(|m| (m.message_id, m.context_doc_truncated))
        .collect();
    for m in msgs.iter_mut().filter(|m| m.role == "assistant") {
        let Some(user_id) = m.reply_to_message_id else {
            continue;
        };
        let uses = st.list_message_documents(user_id)?;
        if uses.is_empty() {
            continue;
        }
        m.docs_used = uses
            .iter()
            .enumerate()
            .map(|(i, u)| MessageDocument {
                label: label_of(i),
                document_id: u.document_id,
                document_name: u.document_name.clone(),
                chars_sent: u.chars_sent,
                chunks_used: u.chunks_used,
                chunks_total: u.chunks_total,
            })
            .collect();
        m.context_doc_truncated = user_flags
            .iter()
            .find(|(id, _)| *id == user_id)
            .and_then(|(_, f)| *f);
        m.doc_refs = docs::refs_in_answer(&m.content, uses.len());
    }
    Ok(())
}

impl AiService {
    fn doc_files(&self) -> Result<&DocFiles> {
        self.docs
            .as_ref()
            .ok_or_else(|| AiError::Store("docs_dir_unset".into()))
    }

    /// Dat thu muc du lieu cua app (`app_data_dir()`): noi chua `documents/`.
    /// Chon tien trinh helper de chuyen doi tai lieu (bat buoc de nhap tai lieu).
    pub fn with_doc_helper(mut self, helper: rlt_docs::helper::HelperCommand) -> Self {
        self.doc_converter = DocConverter::Isolated(helper);
        self
    }

    /// Chay bo chuyen doi trong tien trinh goi (khong tran bo nho). Chi dung trong test.
    #[doc(hidden)]
    pub fn with_in_process_doc_converter_for_tests(mut self) -> Self {
        self.doc_converter = DocConverter::InProcessForTests;
        self
    }

    pub fn with_docs_dir(mut self, dir: impl Into<std::path::PathBuf>) -> Self {
        self.docs = Some(DocFiles::new(dir));
        self
    }

    /// Quet tep mo coi luc khoi dong (`*.tmp` do ghi do dang va `.md` khong co dong CSDL).
    pub fn sweep_doc_orphans(&self) -> Result<rlt_store::SweepReport> {
        Ok(self.doc_files()?.sweep_orphans(&self.db())?)
    }

    /// Tai lieu da co cung noi dung goc (SHA-256 cua byte goc) thi dung lai, khong chuyen doi lai.
    pub fn find_document_by_content(&self, content_sha256: &str) -> Result<Option<DocumentDto>> {
        Ok(self
            .db()
            .find_document_by_content(content_sha256)?
            .map(|d| DocumentDto::new(&d, None)))
    }

    /// Luu ban chuyen doi (da qua `rlt-docs`): ghi nguyen tu `.md` + dong CSDL. Neu `conversation_id` co thi gan luon.
    pub fn store_converted(
        &self,
        new: &NewDocument,
        markdown: &str,
        conversation_id: Option<i64>,
    ) -> Result<DocumentDto> {
        let files = self.doc_files()?;
        let st = self.db();
        let doc = st.add_document(files, new, markdown)?;
        if let Some(c) = conversation_id {
            self.attach_locked(&st, c, doc.document_id)?;
        }
        Ok(DocumentDto::new(&doc, Some(false)))
    }

    /// Gan mot tai lieu da co (vua tim thay theo ma bam) vao cuoc chat.
    pub fn reuse_document(
        &self,
        document_id: i64,
        conversation_id: Option<i64>,
    ) -> Result<DocumentDto> {
        let st = self.db();
        let doc = st
            .get_document(document_id)?
            .ok_or(AiError::Doc("doc_missing"))?;
        if let Some(c) = conversation_id {
            self.attach_locked(&st, c, document_id)?;
        }
        Ok(DocumentDto::new(&doc, Some(true)))
    }

    /// Nhap mot tep (T-D6): trung noi dung thi dung lai ban da co, khong thi chuyen doi tren may roi luu nguyen tu.
    /// Mot lan chi chuyen doi MOT tep. Byte goc khong duoc ghi ra dia; chi ban `.md` duoc giu.
    pub async fn import_document(
        &self,
        bytes: Vec<u8>,
        file_name: &str,
        conversation_id: Option<i64>,
    ) -> Result<DocumentDto> {
        self.doc_files()?;
        let sha = rlt_store::sha256_hex(&bytes);
        if let Some(found) = self.find_document_by_content(&sha)? {
            return self.reuse_document(found.document_id, conversation_id);
        }
        let _one_at_a_time = self.doc_import.lock().await;
        // trong luc cho khoa, tep nay co the da duoc nhap xong
        if let Some(found) = self.find_document_by_content(&sha)? {
            return self.reuse_document(found.document_id, conversation_id);
        }
        let original_bytes = bytes.len() as i64;
        let limits = rlt_docs::Limits::default();
        let name = file_name.to_string();
        let converter = self.doc_converter.clone();
        let converted = tokio::task::spawn_blocking(move || match converter {
            DocConverter::Isolated(helper) => {
                rlt_docs::helper::convert_isolated(&helper, &bytes, &name, &limits)
            }
            DocConverter::InProcessForTests => rlt_docs::convert(&bytes, &name, &limits),
            DocConverter::Unset => Err(rlt_docs::DocError::Corrupt(
                "no converter process configured".into(),
            )),
        })
        .await
        .map_err(|_| AiError::Doc("doc_corrupt"))?
        .map_err(|e| AiError::Doc(e.code()))?;
        let new = NewDocument {
            display_name: clean_display_name(file_name),
            format: converted.format.as_str().to_string(),
            content_sha256: sha,
            original_bytes,
            page_count: converted.page_count.map(|n| n as i64),
            warnings: converted.warnings.iter().map(|w| w.code()).collect(),
            converter_version: format!("rlt-docs-{}", converted.converter_version),
        };
        self.store_converted(&new, &converted.markdown, conversation_id)
    }

    pub fn list_documents(&self) -> Result<Vec<DocumentDto>> {
        Ok(self
            .db()
            .list_documents()?
            .iter()
            .map(|d| DocumentDto::new(d, None))
            .collect())
    }

    pub fn list_attached_documents(&self, conversation_id: i64) -> Result<Vec<DocumentDto>> {
        Ok(self
            .db()
            .list_attached_documents(conversation_id)?
            .iter()
            .map(|d| DocumentDto::new(d, None))
            .collect())
    }

    /// Nha cung cap cua cuoc chat phai da dong y gui tai lieu (hoac la loopback) thi moi gan duoc.
    pub(crate) fn attach_locked(
        &self,
        st: &Store,
        conversation_id: i64,
        document_id: i64,
    ) -> Result<()> {
        let conv = history::get_conversation(st, conversation_id)?
            .ok_or_else(|| AiError::InvalidInput("conversation_not_found".into()))?;
        if let Some(kind) = ProviderKind::parse(&conv.provider) {
            Self::require_doc_consent(st, kind)?;
        }
        if st.get_document(document_id)?.is_none() {
            return Err(AiError::Doc("doc_missing"));
        }
        st.attach_document(conversation_id, document_id)?;
        Ok(())
    }

    pub(crate) fn require_doc_consent(st: &Store, kind: ProviderKind) -> Result<()> {
        if kind == ProviderKind::Javis {
            return crate::javis_ask::require_doc_consent(st);
        }
        let s = settings::load(st, |_| true)?;
        match s.providers.iter().find(|p| p.provider == kind) {
            Some(p) if p.doc_consented => Ok(()),
            _ => Err(AiError::Doc("doc_consent_required")),
        }
    }

    pub fn attach_document(&self, conversation_id: i64, document_id: i64) -> Result<()> {
        self.attach_locked(&self.db(), conversation_id, document_id)
    }

    pub fn detach_document(&self, conversation_id: i64, document_id: i64) -> Result<()> {
        self.db().detach_document(conversation_id, document_id)?;
        Ok(())
    }

    pub fn delete_document(&self, document_id: i64) -> Result<DeleteOutcome> {
        let files = self.doc_files()?;
        let r = self.db().delete_document(files, document_id)?;
        Ok(DeleteOutcome {
            deleted: r.is_some(),
            detached_from: r.unwrap_or(0),
        })
    }

    pub fn doc_stats(&self) -> Result<DocStatsDto> {
        Ok(self.db().doc_stats()?.into())
    }

    pub fn accept_doc_consent(&self, kind: ProviderKind) -> Result<()> {
        settings::accept_doc_consent(&self.db(), kind)
    }

    pub fn revoke_doc_consent(&self, kind: ProviderKind) -> Result<()> {
        settings::revoke_doc_consent(&self.db(), kind)
    }

    /// Xem truoc DUNG van ban se gui (da lam sach, dau trang doi thanh dong nhan), phan trang.
    pub fn preview_document(
        &self,
        document_id: i64,
        anchor: Option<&str>,
        offset: usize,
        limit: usize,
    ) -> Result<Preview> {
        let files = self.doc_files()?;
        let doc = self
            .db()
            .get_document(document_id)?
            .ok_or(AiError::Doc("doc_missing"))?;
        let markdown = files.read_verified(&doc)?;
        let (text, anchors) = docs::preview_text(&doc.format, &markdown);
        let anchor_offset =
            anchor.and_then(|a| anchors.iter().find(|(k, _)| k == a.trim()).map(|(_, p)| *p));
        let limit = limit.clamp(1, PREVIEW_MAX_CHARS);
        let total_chars = text.chars().count();
        let slice: String = text.chars().skip(offset).take(limit).collect();
        Ok(Preview {
            text: slice,
            total_chars,
            offset,
            anchor_offset,
        })
    }

    /// Dong ky tu cua tin hoi + tai lieu cho `ask`/`retry`. Ghi `ai_message_documents` va co cat.
    pub(crate) fn record_doc_use(&self, st: &Store, user_id: i64, dc: &DocContext) -> Result<()> {
        st.replace_message_documents(user_id, &dc.uses)?;
        history::set_doc_truncated(
            st,
            user_id,
            if dc.has_docs {
                Some(dc.truncated)
            } else {
                None
            },
        )?;
        Ok(())
    }

    pub(crate) fn doc_budget(kind: ProviderKind, configured: i64) -> usize {
        let b = configured.max(0) as usize;
        if kind == ProviderKind::Ollama {
            b.min(OLLAMA_DOC_BUDGET_CHARS)
        } else {
            b
        }
    }
}

pub(crate) fn intent_for(chip: bool) -> Intent {
    if chip {
        Intent::Overview
    } else {
        Intent::Question
    }
}
