use serde_json::{json, Map, Value};

pub const DEFAULT_URL: &str = "wss://stt-rt.soniox.com/transcribe-websocket";
pub const MODEL: &str = "stt-rt-v6";
pub const SAMPLE_RATE: u32 = 16_000;
/// Soniox gioi han `context` khoang 10.000 ky tu (tai lieu Soniox, muc Context). Vuot thi khong gui.
pub const MAX_CONTEXT_CHARS: usize = 10_000;

/// Cấu hình luồng (không chứa khoá API).
#[derive(Clone, Debug)]
pub struct SonioxConfig {
    pub url: String,
    pub model: String,
    pub target_language: String,
    /// Ngôn ngữ nghe (không chứa đích); rỗng thì bỏ khoá `language_hints`.
    pub listen_languages: Vec<String>,
    pub max_endpoint_delay_ms: u32,
    /// Khoa `context` (terms, translation_terms...) gui kem cau hinh dau tien. Chot luc mo phien.
    pub context: Option<Value>,
    /// Nhãn người nói (ADR-20). Mặc định TẮT: tắt thì `start_message()` giống y hệt bản trước khi có cờ này.
    pub speaker_diarization: bool,
}

impl SonioxConfig {
    pub fn new(target_language: impl Into<String>) -> Self {
        Self {
            url: DEFAULT_URL.into(),
            model: MODEL.into(),
            target_language: target_language.into(),
            listen_languages: Vec::new(),
            max_endpoint_delay_ms: 700,
            context: None,
            speaker_diarization: false,
        }
    }

    /// Gan `context`. Tra `false` (va bo qua) khi JSON vuot `MAX_CONTEXT_CHARS`.
    pub fn set_context(&mut self, ctx: Value) -> bool {
        if ctx.to_string().chars().count() > MAX_CONTEXT_CHARS {
            return false;
        }
        self.context = Some(ctx);
        true
    }

    /// Tin nhắn cấu hình đầu tiên. KHÔNG có `api_key`: khoá đi qua header `Authorization`.
    pub fn start_message(&self) -> String {
        let mut m = Map::new();
        m.insert("model".into(), json!(self.model));
        m.insert("audio_format".into(), json!("pcm_s16le"));
        m.insert("sample_rate".into(), json!(SAMPLE_RATE));
        m.insert("num_channels".into(), json!(1));
        if !self.listen_languages.is_empty() {
            let mut hints = vec![self.target_language.clone()];
            hints.extend(
                self.listen_languages
                    .iter()
                    .filter(|l| **l != self.target_language)
                    .cloned(),
            );
            m.insert("language_hints".into(), json!(hints));
        }
        m.insert("enable_language_identification".into(), json!(true));
        m.insert("enable_endpoint_detection".into(), json!(true));
        m.insert(
            "max_endpoint_delay_ms".into(),
            json!(self.max_endpoint_delay_ms),
        );
        m.insert(
            "translation".into(),
            json!({"type": "one_way", "target_language": self.target_language}),
        );
        if let Some(ctx) = &self.context {
            m.insert("context".into(), ctx.clone());
        }
        if self.speaker_diarization {
            m.insert("enable_speaker_diarization".into(), json!(true));
        }
        Value::Object(m).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_message_has_no_api_key_and_uses_v6_pcm16k() {
        let mut c = SonioxConfig::new("pt");
        c.listen_languages = vec!["en".into(), "pt".into()];
        let v: Value = serde_json::from_str(&c.start_message()).unwrap();
        assert!(v.get("api_key").is_none());
        assert_eq!(v["model"], "stt-rt-v6");
        assert_eq!(v["audio_format"], "pcm_s16le");
        assert_eq!(v["sample_rate"], 16000);
        assert_eq!(v["num_channels"], 1);
        assert_eq!(v["language_hints"], json!(["pt", "en"]));
        assert_eq!(v["translation"]["type"], "one_way");
    }

    #[test]
    fn context_is_sent_in_start_message_and_capped() {
        let mut c = SonioxConfig::new("pt");
        let ctx = json!({"terms": ["latency"], "translation_terms": [{"source": "latency", "target": "latencia"}]});
        assert!(c.set_context(ctx.clone()));
        let v: Value = serde_json::from_str(&c.start_message()).unwrap();
        assert_eq!(v["context"], ctx);
        let mut big = SonioxConfig::new("pt");
        let huge = json!({"terms": vec!["x".repeat(100); 200]});
        assert!(!big.set_context(huge));
        let v: Value = serde_json::from_str(&big.start_message()).unwrap();
        assert!(v.get("context").is_none());
    }

    /// Khoá hành vi cũ: cờ tắt (mặc định) thì tin nhắn đầu là CHÍNH XÁC chuỗi này, không có khoá nào mới.
    /// Chuỗi dưới đây là đầu ra của `start_message()` trước khi thêm cờ diarization.
    #[test]
    fn start_message_is_byte_identical_to_the_pre_diarization_one_when_flag_off() {
        let mut c = SonioxConfig::new("pt");
        assert!(!c.speaker_diarization, "mac dinh phai TAT");
        c.listen_languages = vec!["en".into(), "pt".into()];
        let ctx = json!({"terms": ["latency"]});
        assert!(c.set_context(ctx));
        let expected = r#"{"audio_format":"pcm_s16le","context":{"terms":["latency"]},"enable_endpoint_detection":true,"enable_language_identification":true,"language_hints":["pt","en"],"max_endpoint_delay_ms":700,"model":"stt-rt-v6","num_channels":1,"sample_rate":16000,"translation":{"target_language":"pt","type":"one_way"}}"#;
        assert_eq!(c.start_message(), expected);
        // Cấu hình tối thiểu (không hint, không context) cũng không đổi.
        let minimal = r#"{"audio_format":"pcm_s16le","enable_endpoint_detection":true,"enable_language_identification":true,"max_endpoint_delay_ms":700,"model":"stt-rt-v6","num_channels":1,"sample_rate":16000,"translation":{"target_language":"pt","type":"one_way"}}"#;
        assert_eq!(SonioxConfig::new("pt").start_message(), minimal);
    }

    #[test]
    fn flag_on_adds_only_the_diarization_key() {
        let off = SonioxConfig::new("pt");
        let mut on = SonioxConfig::new("pt");
        on.speaker_diarization = true;
        let mut v_off: Value = serde_json::from_str(&off.start_message()).unwrap();
        let v_on: Value = serde_json::from_str(&on.start_message()).unwrap();
        assert_eq!(v_on["enable_speaker_diarization"], json!(true));
        assert_eq!(v_on["enable_endpoint_detection"], json!(true), "van giu endpoint (ADR-20 quyet dinh 2)");
        assert_eq!(v_on["max_endpoint_delay_ms"], json!(700));
        v_off
            .as_object_mut()
            .unwrap()
            .insert("enable_speaker_diarization".into(), json!(true));
        assert_eq!(v_on, v_off, "bat co chi them dung mot khoa");
        assert!(v_on.get("api_key").is_none());
    }

    #[test]
    fn empty_listen_omits_hints() {
        let v: Value = serde_json::from_str(&SonioxConfig::new("pt").start_message()).unwrap();
        assert!(v.get("language_hints").is_none());
    }
}
