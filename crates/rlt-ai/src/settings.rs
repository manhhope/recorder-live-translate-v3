//! Cau hinh Hoi AI (US-47): doc/ghi `settings`, `ai_provider_settings`. Chip hanh dong nhanh nam o `chips.rs`.
//! Khong co khoa o day: khoa nam o rlt-secrets.

use crate::error::{AiError, Result};
use crate::provider::ProviderKind;
use rlt_store::Store;
use rusqlite::params;
use serde::{Deserialize, Serialize};

const NOW: &str = "strftime('%Y-%m-%dT%H:%M:%fZ','now')";
pub const CONSENT_VERSION: &str = "1";
/// Dong y gui TAI LIEU tach rieng voi dong y gui ban ghi (ADR-21 muc 6.3).
pub const DOC_CONSENT_VERSION: &str = "1";
/// Dong y gui ANH tach rieng voi ban ghi va tai lieu (ADR-22 QD-9, AC-78.4).
pub const IMAGE_CONSENT_VERSION: &str = "1";
/// Dong y gui SESSION KHAC tach rieng voi ban ghi, tai lieu va anh (ADR-24 QD-9, AC-68.14).
pub const SES_CONSENT_VERSION: &str = "1";
/// Mien hop le cua `ai_ses_context_max_chars` (khop CHECK o schema V19).
pub const SES_CONTEXT_RANGE: std::ops::RangeInclusive<i64> = 5000..=200_000;
/// Mien hop le cua `ai_doc_context_max_chars` (khop CHECK o schema).
pub const DOC_CONTEXT_RANGE: std::ops::RangeInclusive<i64> = 5000..=200_000;
pub const MY_NAME_MAX: usize = 40;

/// Ngon ngu `%reply_lang%` (US-165, muc 17.4): theo ngon ngu dich cua phien, theo giao dien, hay co dinh.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplyLangMode {
    #[default]
    Target,
    Ui,
    Fixed,
}

impl ReplyLangMode {
    pub fn as_str(self) -> &'static str {
        match self {
            ReplyLangMode::Target => "target",
            ReplyLangMode::Ui => "ui",
            ReplyLangMode::Fixed => "fixed",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "target" => Some(Self::Target),
            "ui" => Some(Self::Ui),
            "fixed" => Some(Self::Fixed),
            _ => None,
        }
    }
}

/// Cac cai dat cua chip dung de thay bien: "ten cua toi" va quy tac ngon ngu tra loi.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChipEnv {
    pub my_name: Option<String>,
    pub reply_mode: ReplyLangMode,
    pub reply_fixed: Option<String>,
}

pub fn load_chip_env(st: &Store) -> Result<ChipEnv> {
    let (name, mode, fixed): (Option<String>, String, Option<String>) = st.conn().query_row(
        "SELECT ai_my_name, ai_reply_lang_mode, ai_reply_lang_fixed FROM settings WHERE settings_id = 1",
        [],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    Ok(ChipEnv {
        my_name: name,
        reply_mode: ReplyLangMode::parse(&mode).unwrap_or_default(),
        reply_fixed: fixed,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProviderSettings {
    pub provider: ProviderKind,
    /// Ten model hieu luc (mac dinh trong ma neu chua dat).
    pub model_name: String,
    /// Ollama va endpoint tuong thich OpenAI co URL.
    pub base_url: Option<String>,
    /// Co khoa trong kho khoa (chi co/khong, KHONG gia tri).
    pub has_key: bool,
    pub consented: bool,
    /// Da dong y gui TAI LIEU toi nha cung cap nay. Ollama/endpoint tuong thich tren loopback khong can dong y.
    pub doc_consented: bool,
    /// Da dong y gui ANH toi nha cung cap nay (rieng voi `consented` va `doc_consented`). Chi Ollama/Compat o loopback
    /// duoc mien; Ollama Cloud va moi CLI KHONG duoc mien (ADR-22 QD-9).
    pub image_consented: bool,
    /// Da dong y gui SESSION KHAC toi nha cung cap nay (rieng voi ba cai tren). Cung quy tac mien loopback nhu tai lieu.
    #[serde(default)]
    pub ses_consented: bool,
    /// Nha cung cap nay doc duoc anh dinh kem (nguon su that: `service::accepts_images`). Giao dien dung de canh bao, khong tu doan.
    #[serde(default)]
    pub accepts_images: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AiSettings {
    pub default_provider: Option<ProviderKind>,
    pub context_max_chars: i64,
    /// Ngan sach ky tu cho khoi tai lieu (mac dinh 40.000; Ollama dung min(gia tri nay, 8.000)).
    pub doc_context_max_chars: i64,
    /// Ngan sach ky tu cho khoi session khac (mac dinh 40.000; Ollama dung min(gia tri nay, 8.000)).
    pub ses_context_max_chars: i64,
    /// Gui ten nguoi noi that cho AI (mac dinh TAT, AC-68.13).
    pub send_speaker_names: bool,
    pub context_max_turns: i64,
    pub providers: Vec<ProviderSettings>,
    /// "Ten cua toi" cho bien `%my_name%` (rong = chua dat).
    pub my_name: Option<String>,
    pub reply_lang_mode: ReplyLangMode,
    /// Ma ngon ngu khi `reply_lang_mode = fixed`.
    pub reply_lang_fixed: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiSettingsInput {
    pub default_provider: Option<ProviderKind>,
    pub context_max_chars: i64,
    /// `None` = giu nguyen gia tri hien co.
    #[serde(default)]
    pub doc_context_max_chars: Option<i64>,
    /// `None` = giu nguyen gia tri hien co.
    #[serde(default)]
    pub ses_context_max_chars: Option<i64>,
    /// `None` = giu nguyen gia tri hien co.
    #[serde(default)]
    pub send_speaker_names: Option<bool>,
    pub context_max_turns: i64,
    /// (provider, model_name, base_url). Model rong = mac dinh.
    pub providers: Vec<ProviderInput>,
    /// `None` = giu nguyen. Chuoi rong = xoa ten.
    #[serde(default)]
    pub my_name: Option<String>,
    /// `None` = giu nguyen.
    #[serde(default)]
    pub reply_lang_mode: Option<ReplyLangMode>,
    /// `None` = giu nguyen. Chuoi rong = bo ngon ngu co dinh.
    #[serde(default)]
    pub reply_lang_fixed: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderInput {
    pub provider: ProviderKind,
    pub model_name: Option<String>,
    pub base_url: Option<String>,
}

pub fn load(st: &Store, has_key: impl Fn(ProviderKind) -> bool) -> Result<AiSettings> {
    let (dp, chars, turns, doc_chars, ses_chars, names): (Option<String>, i64, i64, i64, i64, i64) =
        st.conn().query_row(
            "SELECT ai_default_provider, ai_context_max_chars, ai_context_max_turns, ai_doc_context_max_chars, \
             ai_ses_context_max_chars, ai_send_speaker_names FROM settings WHERE settings_id = 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
        )?;
    let mut providers = Vec::new();
    for kind in ProviderKind::ALL.into_iter().filter(|k| k.is_enabled()) {
        type Row = (
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
        );
        let (model, url, consent, doc_consent, image_consent, ses_consent): Row = st.conn().query_row(
            "SELECT model_name, base_url, consent_version, doc_consent_version, image_consent_version, \
             ses_consent_version FROM ai_provider_settings WHERE provider = ?1",
            [kind.as_str()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
        )?;
        providers.push(ProviderSettings {
            provider: kind,
            model_name: model
                .filter(|m| !m.trim().is_empty())
                .unwrap_or_else(|| kind.default_model().to_string()),
            base_url: if kind.is_cli() {
                url.clone().filter(|u| !u.trim().is_empty())
            } else if kind.has_custom_url() {
                Some(
                    url.clone()
                        .filter(|u| !u.is_empty())
                        .unwrap_or_else(|| kind.default_base_url().to_string()),
                )
            } else {
                None
            },
            // Ollama khong co khoa; endpoint tuong thich co khoa tuy chon nen chi bao co/khong that.
            has_key: if kind == ProviderKind::Ollama || kind.is_cli() {
                true
            } else {
                has_key(kind)
            },
            consented: match kind {
                ProviderKind::Ollama => true,
                // Loopback (LM Studio tren may nay) khong gui du lieu ra ngoai: coi nhu da dong y (AC-57.10).
                ProviderKind::Compat => {
                    consent.is_some()
                        || crate::compat::is_loopback(
                            url.as_deref()
                                .filter(|u| !u.is_empty())
                                .unwrap_or(kind.default_base_url()),
                        )
                }
                _ => consent.is_some(),
            },
            doc_consented: doc_consent.is_some() || doc_needs_no_consent(kind, url.as_deref()),
            image_consented: image_consent.is_some() || doc_needs_no_consent(kind, url.as_deref()),
            ses_consented: ses_consent.is_some() || doc_needs_no_consent(kind, url.as_deref()),
            accepts_images: crate::service::accepts_images(kind),
        });
    }
    let env = load_chip_env(st)?;
    Ok(AiSettings {
        default_provider: dp
            .as_deref()
            .and_then(ProviderKind::parse)
            .filter(|k| k.is_enabled()),
        context_max_chars: chars,
        doc_context_max_chars: doc_chars,
        ses_context_max_chars: ses_chars,
        send_speaker_names: names != 0,
        context_max_turns: turns,
        providers,
        my_name: env.my_name,
        reply_lang_mode: env.reply_mode,
        reply_lang_fixed: env.reply_fixed,
    })
}

/// Tai lieu khong roi may nay khi may chu o loopback (Ollama hoac endpoint tuong thich tren `localhost`, `127.0.0.0/8`,
/// `::1`). Moi dia chi khac, va moi nha cung cap dam may/CLI, can dong y rieng (ADR-21 muc 6.3).
pub(crate) fn doc_needs_no_consent(kind: ProviderKind, url: Option<&str>) -> bool {
    match kind {
        ProviderKind::Ollama | ProviderKind::Compat => crate::compat::is_loopback(
            url.filter(|u| !u.is_empty())
                .unwrap_or(kind.default_base_url()),
        ),
        _ => false,
    }
}

fn valid_base_url(u: &str) -> bool {
    (u.starts_with("http://") || u.starts_with("https://"))
        && u.len() <= 500
        && !u.contains(char::is_whitespace)
}

pub fn save(st: &Store, input: &AiSettingsInput) -> Result<()> {
    if !(2000..=200_000).contains(&input.context_max_chars) {
        return Err(AiError::InvalidInput(
            "context_max_chars_out_of_range".into(),
        ));
    }
    if input
        .doc_context_max_chars
        .is_some_and(|v| !DOC_CONTEXT_RANGE.contains(&v))
    {
        return Err(AiError::InvalidInput(
            "doc_context_max_chars_out_of_range".into(),
        ));
    }
    if input
        .ses_context_max_chars
        .is_some_and(|v| !SES_CONTEXT_RANGE.contains(&v))
    {
        return Err(AiError::InvalidInput(
            "ses_context_max_chars_out_of_range".into(),
        ));
    }
    if !(0..=20).contains(&input.context_max_turns) {
        return Err(AiError::InvalidInput(
            "context_max_turns_out_of_range".into(),
        ));
    }
    if input.default_provider.is_some_and(|k| !k.is_enabled())
        || input.providers.iter().any(|p| !p.provider.is_enabled())
    {
        return Err(AiError::InvalidInput("provider_disabled".into()));
    }
    for p in &input.providers {
        if let Some(u) = p.base_url.as_deref().filter(|u| !u.is_empty()) {
            let ok = match p.provider {
                ProviderKind::ClaudeCli | ProviderKind::CodexCli | ProviderKind::AntigravityCli => {
                    crate::cli::validate_path_override(u).is_ok()
                }
                ProviderKind::Ollama => valid_base_url(u),
                ProviderKind::Compat => crate::compat::validate_base_url(u).is_ok(),
                _ => false,
            };
            if !ok {
                return Err(AiError::InvalidInput("invalid_base_url".into()));
            }
        }
    }
    let my_name = input
        .my_name
        .as_deref()
        .map(|n| n.split_whitespace().collect::<Vec<_>>().join(" "));
    if my_name
        .as_deref()
        .is_some_and(|n| n.chars().count() > MY_NAME_MAX)
    {
        return Err(AiError::Chip("my_name_length"));
    }
    let fixed = input.reply_lang_fixed.as_deref().map(str::trim);
    if fixed.is_some_and(|f| f.chars().count() > 16 || f.chars().any(char::is_control)) {
        return Err(AiError::Chip("reply_lang_invalid"));
    }
    let conn = st.conn();
    conn.execute(
        &format!(
            "UPDATE settings SET ai_default_provider = ?1, ai_context_max_chars = ?2, ai_context_max_turns = ?3, \
             updated_at = {NOW} WHERE settings_id = 1"
        ),
        params![input.default_provider.map(|p| p.as_str()), input.context_max_chars, input.context_max_turns],
    )?;
    if let Some(v) = input.doc_context_max_chars {
        conn.execute(&format!("UPDATE settings SET ai_doc_context_max_chars = ?1, updated_at = {NOW} WHERE settings_id = 1"), [v])?;
    }
    if let Some(v) = input.ses_context_max_chars {
        conn.execute(&format!("UPDATE settings SET ai_ses_context_max_chars = ?1, updated_at = {NOW} WHERE settings_id = 1"), [v])?;
    }
    if let Some(v) = input.send_speaker_names {
        conn.execute(&format!("UPDATE settings SET ai_send_speaker_names = ?1, updated_at = {NOW} WHERE settings_id = 1"), [v as i64])?;
    }
    for p in &input.providers {
        let model = p
            .model_name
            .as_deref()
            .map(str::trim)
            .filter(|m| !m.is_empty());
        let url = if p.provider.has_custom_url() {
            p.base_url.as_deref().filter(|u| !u.is_empty())
        } else {
            None
        };
        conn.execute(
            &format!("UPDATE ai_provider_settings SET model_name = ?2, base_url = ?3, updated_at = {NOW} WHERE provider = ?1"),
            params![p.provider.as_str(), model, url],
        )?;
    }
    if let Some(n) = my_name {
        conn.execute(
            &format!("UPDATE settings SET ai_my_name = ?1, updated_at = {NOW} WHERE settings_id = 1"),
            [Some(n).filter(|n| !n.is_empty())],
        )?;
    }
    if let Some(m) = input.reply_lang_mode {
        conn.execute(
            &format!("UPDATE settings SET ai_reply_lang_mode = ?1, updated_at = {NOW} WHERE settings_id = 1"),
            [m.as_str()],
        )?;
    }
    if let Some(f) = fixed {
        conn.execute(
            &format!("UPDATE settings SET ai_reply_lang_fixed = ?1, updated_at = {NOW} WHERE settings_id = 1"),
            [Some(f).filter(|f| !f.is_empty())],
        )?;
    }
    Ok(())
}

pub fn accept_consent(st: &Store, kind: ProviderKind) -> Result<()> {
    if !kind.is_enabled() {
        return Err(AiError::InvalidInput("provider_disabled".into()));
    }
    st.conn().execute(
        &format!(
            "UPDATE ai_provider_settings SET consent_version = ?2, consent_accepted_at = {NOW}, updated_at = {NOW} \
             WHERE provider = ?1"
        ),
        params![kind.as_str(), CONSENT_VERSION],
    )?;
    Ok(())
}

pub fn accept_doc_consent(st: &Store, kind: ProviderKind) -> Result<()> {
    if !kind.is_enabled() {
        return Err(AiError::InvalidInput("provider_disabled".into()));
    }
    st.conn().execute(
        &format!(
            "UPDATE ai_provider_settings SET doc_consent_version = ?2, doc_consented_at = {NOW}, updated_at = {NOW} \
             WHERE provider = ?1"
        ),
        params![kind.as_str(), DOC_CONSENT_VERSION],
    )?;
    Ok(())
}

/// "Thu hoi dong y tai lieu" (ADR-21 muc 6.3): tai lieu da gan khong bi gui nua cho toi khi dong y lai.
pub fn revoke_doc_consent(st: &Store, kind: ProviderKind) -> Result<()> {
    st.conn().execute(
        &format!(
            "UPDATE ai_provider_settings SET doc_consent_version = NULL, doc_consented_at = NULL, updated_at = {NOW} \
             WHERE provider = ?1"
        ),
        params![kind.as_str()],
    )?;
    Ok(())
}

/// Ghi dong y gui ANH cho mot nha cung cap (ADR-22 QD-9). Cot rieng, khong dong vao `consent_*` hay `doc_consent_*`.
pub fn accept_image_consent(st: &Store, kind: ProviderKind) -> Result<()> {
    if !kind.is_enabled() {
        return Err(AiError::InvalidInput("provider_disabled".into()));
    }
    st.conn().execute(
        &format!(
            "UPDATE ai_provider_settings SET image_consent_version = ?2, image_consented_at = {NOW}, updated_at = {NOW} \
             WHERE provider = ?1"
        ),
        params![kind.as_str(), IMAGE_CONSENT_VERSION],
    )?;
    Ok(())
}

/// "Thu hoi dong y gui anh" (AC-78.5): gui anh lai se hien hop dong y.
pub fn revoke_image_consent(st: &Store, kind: ProviderKind) -> Result<()> {
    st.conn().execute(
        &format!(
            "UPDATE ai_provider_settings SET image_consent_version = NULL, image_consented_at = NULL, updated_at = {NOW} \
             WHERE provider = ?1"
        ),
        params![kind.as_str()],
    )?;
    Ok(())
}

/// Ghi dong y gui SESSION KHAC cho mot nha cung cap (ADR-24 QD-9). Cot rieng, khong dong vao `consent_*`,
/// `doc_consent_*` hay `image_consent_*`.
pub fn accept_ses_consent(st: &Store, kind: ProviderKind) -> Result<()> {
    if !kind.is_enabled() {
        return Err(AiError::InvalidInput("provider_disabled".into()));
    }
    st.conn().execute(
        &format!(
            "UPDATE ai_provider_settings SET ses_consent_version = ?2, ses_consented_at = {NOW}, updated_at = {NOW} \
             WHERE provider = ?1"
        ),
        params![kind.as_str(), SES_CONSENT_VERSION],
    )?;
    Ok(())
}

/// "Thu hoi dong y gui session khac" (AC-68.25): session phu da gan khong bi gui nua cho toi khi dong y lai.
pub fn revoke_ses_consent(st: &Store, kind: ProviderKind) -> Result<()> {
    st.conn().execute(
        &format!(
            "UPDATE ai_provider_settings SET ses_consent_version = NULL, ses_consented_at = NULL, updated_at = {NOW} \
             WHERE provider = ?1"
        ),
        params![kind.as_str()],
    )?;
    Ok(())
}
