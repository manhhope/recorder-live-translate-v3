//! `rlt-javis-ask`: logic thuan cua "Hoi AI" qua token chat Javis (ADR-25). Khong goi mang, khong doc Keychain,
//! khong cham co so du lieu: lop vao/ra nam o `rlt-ai` va `src-tauri`. Nho vay moi quy tac duoc test bang bang du lieu.

pub mod brain;
pub mod endpoint;
pub mod error;
pub mod hash;
pub mod message;
pub mod session;
pub mod sse;
pub mod token;
pub mod turn;
pub mod url_class;

pub use url_class::{classify_base_url, UrlClass, UrlError, UrlRules};
