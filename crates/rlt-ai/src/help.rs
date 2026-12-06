//! Huong dan cai dat tung model (hop thoai "?" o Cai dat, Translation and AI, Default model).
//!
//! Quy tac cung: giao dien KHONG BAO GIO gui URL. No chi gui mot `HelpTopic` (enum co dinh); URL la hang so o day,
//! danh sach trang (allowlist) gom dung 7 dia chi. `rlt_platform::opener::open_uri` van chi nhan `http`/`https`.
//! Noi dung tung buoc nam o giao dien (`src/ai/model-help.ts`) va doc duoc khi khong co mang; chi nut "Open in browser"
//! can mang.

use serde::Deserialize;

/// Chu de huong dan = mot nha cung cap trong muc Default model. Ten serde khop `HelpTopic` ben `src/ai/model-help.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HelpTopic {
    Gemini,
    Openai,
    Ollama,
    Compat,
    Claude,
    Codex,
    Agy,
}

impl HelpTopic {
    pub const ALL: [HelpTopic; 7] = [
        HelpTopic::Gemini,
        HelpTopic::Openai,
        HelpTopic::Ollama,
        HelpTopic::Compat,
        HelpTopic::Claude,
        HelpTopic::Codex,
        HelpTopic::Agy,
    ];

    /// Trang chinh thuc quan trong nhat cua chu de (hang so).
    pub fn url(self) -> &'static str {
        match self {
            HelpTopic::Gemini => "https://aistudio.google.com/apikey",
            HelpTopic::Openai => "https://platform.openai.com/api-keys",
            HelpTopic::Ollama => "https://ollama.com/download",
            HelpTopic::Compat => "https://lmstudio.ai",
            HelpTopic::Claude => "https://code.claude.com/docs/en/setup",
            HelpTopic::Codex => "https://github.com/openai/codex",
            HelpTopic::Agy => "https://antigravity.google/docs/getting-started/?tab=cli",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seven_topics_each_with_a_distinct_https_url() {
        let urls: Vec<&str> = HelpTopic::ALL.iter().map(|t| t.url()).collect();
        assert_eq!(urls.len(), 7);
        for u in &urls {
            assert!(u.starts_with("https://"), "{u}");
            assert!(!u.contains(char::is_whitespace), "{u}");
        }
        let mut sorted = urls.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), 7, "moi chu de mot dia chi rieng");
    }

    #[test]
    fn every_url_passes_the_opener_allowlist() {
        for t in HelpTopic::ALL {
            assert!(
                t.url().starts_with("https://") || t.url().starts_with("http://"),
                "{:?}",
                t
            );
        }
    }

    #[test]
    fn topic_comes_from_a_fixed_snake_case_name_only() {
        for (name, topic) in [
            ("gemini", HelpTopic::Gemini),
            ("openai", HelpTopic::Openai),
            ("ollama", HelpTopic::Ollama),
            ("compat", HelpTopic::Compat),
            ("claude", HelpTopic::Claude),
            ("codex", HelpTopic::Codex),
            ("agy", HelpTopic::Agy),
        ] {
            let got: HelpTopic = serde_json::from_str(&format!("\"{name}\"")).unwrap();
            assert_eq!(got, topic);
        }
        // Mot URL hay ten la deu bi tu choi: giao dien khong the dua dia chi vao.
        assert!(serde_json::from_str::<HelpTopic>("\"https://evil.example\"").is_err());
        assert!(serde_json::from_str::<HelpTopic>("\"file:///etc/passwd\"").is_err());
        assert!(serde_json::from_str::<HelpTopic>("\"Gemini\"").is_err());
    }
}
