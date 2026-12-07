#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewSession {
    /// UUID v4 dang chuoi 36 ky tu.
    pub session_id: String,
    pub title: String,
    /// ISO 8601 UTC, goc cua moi `offset_ms`.
    pub started_at: String,
    pub target_lang: String,
    /// Mang JSON ma ngon ngu nghe, vd `["en"]`; `[]` = Tu nhan.
    pub listen_langs: String,
    pub audio_source_mode: String,
    /// Ban chup cai dat "nhan nguoi noi" luc mo phien (ADR-20); cai dat doi sau khong doi phien cu.
    pub speaker_labels: bool,
}

impl NewSession {
    pub fn new(session_id: &str, title: &str, started_at: &str, target_lang: &str) -> Self {
        Self {
            session_id: session_id.into(),
            title: title.into(),
            started_at: started_at.into(),
            target_lang: target_lang.into(),
            listen_langs: "[]".into(),
            audio_source_mode: "mixed".into(),
            speaker_labels: false,
        }
    }
}

/// Ket qua `Store::recover_interrupted_sessions`: so phien `recording` mo coi da chuyen `interrupted`
/// va so file audio dang ghi da dong. `Default` = khong co gi de phuc hoi.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecoveryReport {
    pub sessions_recovered: usize,
    pub audio_files_closed: usize,
    /// Ma cac phien da phuc hoi (de ghi log).
    pub session_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub session_id: String,
    pub title: String,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub duration_ms: Option<i64>,
    pub status: String,
    pub audio_source_mode: String,
    pub target_lang: String,
    pub listen_langs: String,
    pub speaker_labels: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewCaptionLine {
    pub session_id: String,
    pub seq: i64,
    /// `speech` hoac `gap`.
    pub line_type: String,
    /// `system` hoac `mic`.
    pub source: String,
    pub offset_ms: i64,
    pub end_offset_ms: Option<i64>,
    pub source_lang: Option<String>,
    pub source_text: Option<String>,
    pub translated_text: Option<String>,
    pub target_lang: Option<String>,
    pub line_group_seq: Option<i64>,
    /// Khoa nguoi noi (ADR-20), NULL voi dong gap va phien khong bat nhan. Phai co hang `session_speakers`
    /// tuong ung TRUOC khi ghi dong (trigger `speaker_key_unknown`).
    pub speaker_key: Option<String>,
    /// Nhan tho theo token dang JSON, toi da 2048 ky tu (CHECK o schema).
    pub speaker_spans_json: Option<String>,
    /// Cac bit "doan" (N-3, AC-N3-06.1): xem `SPEAKER_GUESS_*`. 0 = chac.
    pub speaker_guess: u8,
}

/// Dong ngan (duoi 1 giay hoac duoi 3 tu) co nhan khac nhan cua cau truoc cung luong.
pub const SPEAKER_GUESS_SHORT: u8 = 1;
/// Nhan duoc ke thua vi token thieu `speaker`.
pub const SPEAKER_GUESS_INHERITED: u8 = 2;
/// Trong dong co tu 2 nhan va nhan thieu so chiem tu 30% thoi luong.
pub const SPEAKER_GUESS_MINORITY: u8 = 4;

impl NewCaptionLine {
    /// Gan nguoi noi cho dong (giu nguyen chu ky `speech` de khong pha cho goi).
    pub fn with_speaker(
        mut self,
        speaker_key: Option<String>,
        speaker_spans_json: Option<String>,
    ) -> Self {
        self.speaker_key = speaker_key;
        self.speaker_spans_json = speaker_spans_json;
        self
    }

    #[allow(clippy::too_many_arguments)]
    pub fn speech(
        session_id: &str,
        seq: i64,
        source: &str,
        offset_ms: i64,
        source_lang: &str,
        source_text: &str,
        translated_text: Option<&str>,
        target_lang: &str,
    ) -> Self {
        Self {
            session_id: session_id.into(),
            seq,
            line_type: "speech".into(),
            source: source.into(),
            offset_ms,
            end_offset_ms: None,
            source_lang: Some(source_lang.into()),
            source_text: Some(source_text.into()),
            translated_text: translated_text.map(Into::into),
            target_lang: Some(target_lang.into()),
            line_group_seq: None,
            speaker_key: None,
            speaker_spans_json: None,
            speaker_guess: 0,
        }
    }

    /// Gan cac bit "doan" (N-3).
    pub fn with_guess(mut self, guess: u8) -> Self {
        self.speaker_guess = guess & 7;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptionLine {
    pub caption_line_id: i64,
    pub session_id: String,
    pub seq: i64,
    pub line_type: String,
    pub source: String,
    pub offset_ms: i64,
    pub end_offset_ms: Option<i64>,
    pub source_lang: Option<String>,
    pub source_text: Option<String>,
    pub translated_text: Option<String>,
    pub target_lang: Option<String>,
    pub translation_status: Option<String>,
    pub speaker_key: Option<String>,
    pub speaker_spans_json: Option<String>,
    /// Nhan do nguoi dung chon (N-3); `None` = chua sua. Luon thang `speaker_key` khi hien thi.
    pub speaker_key_manual: Option<String>,
    /// Cac bit "doan" (N-3), xem `SPEAKER_GUESS_*`.
    pub speaker_guess: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewScreenCapture {
    pub session_id: String,
    pub offset_ms: i64,
    /// Duong dan tuong doi: `sessions/<session_id>/captures/...`.
    pub file_path: String,
    pub image_sha256: String,
    pub width_px: i64,
    pub height_px: i64,
    pub byte_size: i64,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScreenCapture {
    pub screen_capture_id: i64,
    pub session_id: String,
    pub offset_ms: i64,
    pub file_path: String,
    pub image_sha256: String,
    pub width_px: i64,
    pub height_px: i64,
    pub byte_size: i64,
    pub is_attached: bool,
    pub note: Option<String>,
}

/// Danh dau (ghi chu) tren mot dong hoac mot anh.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Highlight {
    pub highlight_id: i64,
    pub session_id: String,
    pub caption_line_id: Option<i64>,
    pub screen_capture_id: Option<i64>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub caption_line_id: i64,
    pub session_id: String,
    pub seq: i64,
    pub offset_ms: i64,
    pub source_text: Option<String>,
    pub translated_text: Option<String>,
    /// Doan trich co danh dau `[` `]` quanh chu khop.
    pub snippet: String,
}

/// Nguoi noi cua mot phien (ADR-20). `display_name` la DU LIEU CA NHAN do chu nhap; xoa theo phien.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewSessionSpeaker {
    pub session_id: String,
    /// `{stream_tag}:{stream_epoch}:{soniox_label}`, vd `mix:0:1`.
    pub speaker_key: String,
    /// `mic`, `system` hoac `mix`.
    pub stream_tag: String,
    pub stream_epoch: i64,
    pub soniox_label: String,
    /// Thu tu xuat hien dau tien trong phien, tu 1.
    pub ordinal: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionSpeaker {
    pub session_id: String,
    pub speaker_key: String,
    pub stream_tag: String,
    pub stream_epoch: i64,
    pub soniox_label: String,
    pub ordinal: i64,
    pub display_name: Option<String>,
    /// Khoa nguoi noi ma nguoi nay duoc gop vao (N-3); `None` = khong gop.
    pub merged_into_key: Option<String>,
}
