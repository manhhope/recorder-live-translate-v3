//! Chong quen tat phien (spec qt-v1 va ADR thuong mai B muc 19). Logic thuan, khong mang.

pub mod catchup;
pub mod idle;
pub mod lease;
pub mod prefs;
pub mod testing;

pub use idle::{
    Action, Body, Guard, Prompt, PromptKind, RenewDecision, StopReason, PROMPT_MS, RENEW_RECENT_MS,
};
pub use prefs::{Mode, Prefs};
