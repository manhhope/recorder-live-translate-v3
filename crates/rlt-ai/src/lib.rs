//! rlt-ai: Hoi AI cua Recorder Live Translate v3 (US-46, US-47, US-18; M3-07, M3-08).
//!
//! - `LlmProvider` voi 3 ban Gemini, OpenAI, Ollama (reqwest + rustls, co stream).
//! - Khoa API chi lay qua `rlt-secrets`; khong co ham nao tra khoa ra ngoai crate.
//! - Chat nhieu luot luu trong `rlt-store` (`ai_conversations`, `ai_messages`), gan voi bien ban.
//! - Moi chu do mo hinh tra ve di qua `sanitize_model_output`.

mod b64;
pub mod chip_vars;
pub mod chips;
pub mod cli;
pub mod compat;
pub mod doc_service;
pub mod docs;
pub mod error;
pub mod gemini;
pub mod help;
pub mod history;
mod http;
pub mod images;
pub mod install;
pub mod javis_ask;
pub mod login;
pub mod minutes;
pub mod ollama;
pub mod openai;
pub mod provider;
pub mod sanitize;
pub mod service;
pub mod ses_context;
pub mod ses_service;
pub mod settings;
pub mod summary;

pub use doc_service::{DeleteOutcome, DocStatsDto, DocumentDto, Preview};
pub use error::{AiError, Result};
pub use provider::complete_text;
pub use provider::{
    make_provider, CancelFlag, ChatMessage, ChatRequest, ImagePart, LlmProvider, ProviderConfig,
    ProviderKind, Role, Usage,
};
pub use sanitize::sanitize_model_output;
pub use service::{
    AiService, AskOutcome, AskParams, Endpoints, OcrTarget, StreamKind, StreamUpdate,
};
pub use ses_service::{
    AttachedSessionDto, SesApplyItem, SesApplyResult, SesPreview, SessionBriefDto,
};
pub use settings::{AiSettings, AiSettingsInput, ReplyLangMode};
