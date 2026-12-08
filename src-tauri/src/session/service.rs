//! Dich vu phien ghi (M3): khong phu thuoc Tauri. Noi nguon am -> rlt-core -> rlt-soniox -> rlt-store va
//! dich `CoreEvent` thanh `UiEvent` (chu chay, thanh muc am, trang thai loi theo uu tien, ket thuc).
//!
//! QUY TAC KHOA: khoa Soniox chi doc o `read_key` (trong Rust) de tao `Auth`; khong DTO nao chua khoa.

use super::display_merge::{DisplayMergeCfg, DisplayMerger};
use rlt_core::{
    start_session, ActivityLog, AudioError, AudioSource, AudioSourceKind, AudioSourceProvider,
    CoreError, CoreEvent, DeviceEvent, PartialLine, SessionConfig, SessionHandle, SessionState,
    SourceMask,
};
use rlt_features::glossary;
use rlt_features::usage::{local_date_now, record_usage, UsageRecord};
use rlt_platform::mix::{LevelFn, SwitchableSource, TappedSource};
use rlt_secrets::{SecretKind, SecretStore, SecretValue};
use rlt_soniox::{Auth, Event as SonioxEvent, SessionSettings, SonioxConfig, SonioxError};
use rlt_store::Store;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc;

/// Phien ban noi dung dong y gui du lieu toi Soniox (AC-09.1).
pub const CONSENT_VERSION: &str = "2026-11";
/// Don gia UOC TINH cua Soniox (micro-USD tren gio am thanh). Chua do that (ghi trong bao cao M3).
pub const SONIOX_EST_MICROS_PER_HOUR: i64 = 240_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordMode {
    System,
    Mic,
    Mixed,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartParams {
    pub target_lang: String,
    /// Rong = Tu nhan.
    #[serde(default)]
    pub listen_langs: Vec<String>,
    pub mode: RecordMode,
    pub title: Option<String>,
    /// Du an thuat ngu cua phien (N-7); `None` = chi thuat ngu Chung va muc cua cuoc hop.
    #[serde(default)]
    pub project_id: Option<i64>,
}

fn is_zero_u8(v: &u8) -> bool {
    *v == 0
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LineDto {
    pub caption_line_id: i64,
    pub seq: i64,
    pub offset_ms: i64,
    pub source_lang: String,
    pub source_text: String,
    pub translated_text: Option<String>,
    /// Khoa nguoi noi (ADR-20); `None` khi phien khong bat nhan. Ten hien thi doc qua `speakers_list`.
    pub speaker_key: Option<String>,
    /// Id cac dong da luu cua dong hien thi (N-3: sua nhan nguoi noi ap cho tung dong da luu).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fragment_ids: Vec<i64>,
    /// Co "doan" nhan (bit: 1 ngan, 2 ke thua, 4 thieu so); 0 = chac chan.
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub speaker_guess: u8,
    /// Nguoi dung da sua nhan tay (chi dien khi giao dien nap lai dong giua phien; su kien dong moi luon la false).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub speaker_edited: bool,
    /// Chu cua CHINH mau vua chot (dong hien thi co the gom nhieu mau): giao dien cat phan nay khoi chu tam dang noi.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fragment_source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fragment_translation: Option<String>,
}

/// Chu dang noi do (token non-final cua Soniox): chua ghi store, moi lan la ban THAY THE day du cua chu tam truoc.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PartialDto {
    /// `mic` hoac `system` (che do tron: nguon noi nhieu nhat toi luc nay).
    pub source: &'static str,
    pub offset_ms: i64,
    pub source_lang: String,
    pub source_text: String,
    pub translated_text: Option<String>,
}

impl From<PartialLine> for PartialDto {
    fn from(p: PartialLine) -> Self {
        Self {
            source: p.source,
            offset_ms: p.offset_ms,
            source_lang: p.source_lang,
            source_text: p.source_text,
            translated_text: p.translated_text,
        }
    }
}

/// Tin chu tam gui cua so phu de (`subtitle://live`): `partial` = chu tam (thay the), `clear` = het chu tam.
/// Dong da chot di qua `subtitle://line` (bo dem cua `subtitle::tee`), khong lap o day.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SubtitleLine {
    pub kind: &'static str,
    pub source: String,
    pub translation: String,
}

pub fn subtitle_payload(e: &UiEvent) -> Option<SubtitleLine> {
    match e {
        UiEvent::Partial { partial: Some(p) } => Some(SubtitleLine {
            kind: "partial",
            source: p.source_text.clone(),
            translation: p.translated_text.clone().unwrap_or_default(),
        }),
        UiEvent::Partial { partial: None } => Some(SubtitleLine {
            kind: "clear",
            source: String::new(),
            translation: String::new(),
        }),
        _ => None,
    }
}

/// Su kien day ra giao dien qua `tauri::ipc::Channel`.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum UiEvent {
    State {
        state: &'static str,
    },
    Line {
        line: LineDto,
    },
    /// Chu tam; `partial: null` = xoa. Den sau `Line` cua cung lo token.
    Partial {
        partial: Option<PartialDto>,
    },
    Level {
        level: f32,
    },
    /// `code` = None: het loi. Ma: `permission`, `auth`, `quota`, `network`, `timeout`.
    /// `detail`: ly do Soniox gui kem khi `code` = `rejected` (da cat ngan); cac ma khac khong co.
    Status {
        code: Option<&'static str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
    },
    Stopped {
        session_id: String,
        lines: i64,
        duration_ms: i64,
        drained: bool,
    },
    /// Nguoi noi moi (ADR-20), den TRUOC `Line` dau tien cua nguoi do. Giao dien dung de ve chip `Speaker N`.
    Speaker {
        #[serde(rename = "speakerKey")]
        speaker_key: String,
        ordinal: i64,
        #[serde(rename = "streamTag")]
        stream_tag: String,
    },
    /// Thong bao cho nguoi dung ma phien van chay. `code`: `mixed_no_mic` (che do tron ha xuong chi he thong vi
    /// khong co micro), `translation_quota` (het quota Soniox: van ghi am cuc bo, khong co ban dich).
    Notice {
        code: &'static str,
    },
    /// So thuat ngu da gui Soniox luc mo phien va so khong gui duoc vi gioi han (AC-N7.9.2). Chi so, khong co chu.
    Vocabulary {
        sent: usize,
        skipped: usize,
    },
}

/// Nguon da dung: nguon am thanh, loai ghi vao dong chu, nhan che do tron (neu co).
type BuiltSource = (
    Box<dyn AudioSource>,
    AudioSourceKind,
    Option<&'static str>,
    Option<Arc<ActivityLog>>,
    Option<&'static str>,
    SourceMask,
);

/// Cac nguon da mo theo che do: (he thong, micro, loai ghi vao dong chu, nhan che do tron, thong bao ha cap).
type OpenedSources = (
    Option<Box<dyn AudioSource>>,
    Option<Box<dyn AudioSource>>,
    AudioSourceKind,
    Option<&'static str>,
    Option<&'static str>,
);

/// Ket qua chan doan WebSocket (`soniox_diag_realtime`). `detail` la ly do ky thuat da che khoa.
#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RealtimeDiag {
    pub ok: bool,
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    pub elapsed_ms: i64,
}

pub type UiSink = Arc<dyn Fn(UiEvent) + Send + Sync>;

pub fn state_name(s: SessionState) -> &'static str {
    match s {
        SessionState::Idle => "idle",
        SessionState::Recording => "recording",
        SessionState::Paused => "paused",
        SessionState::Stopping => "stopping",
    }
}

// ---------------------------------------------------------------- trang thai loi theo uu tien

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrKind {
    /// Cao nhat.
    Permission,
    /// Loi thiet bi am thanh that (khong phai thieu quyen): mic/he thong khong mo duoc.
    Device,
    Auth,
    /// Soniox tu choi vi ly do khac khoa sai (vd 400, 402 khong phai quota): khong duoc bao "khoa sai".
    Rejected,
    Quota,
    Network,
    /// 408: thap nhat.
    Timeout,
    /// Loi doc/ghi CSDL cuc bo (khoa hong, SQLite busy, rang buoc): khong lien quan mang.
    Storage,
    /// Loi trang thai noi bo (chuyen trang thai khong hop le, phien da dong): khong lien quan mang.
    Internal,
}

impl ErrKind {
    pub fn code(self) -> &'static str {
        match self {
            Self::Permission => "permission",
            Self::Device => "audio_device",
            Self::Auth => "auth",
            Self::Rejected => "rejected",
            Self::Quota => "quota",
            Self::Network => "network",
            Self::Timeout => "timeout",
            Self::Storage => "storage",
            Self::Internal => "internal",
        }
    }
    fn bit(self) -> u16 {
        1 << (self as u16)
    }
    /// Loi tam (tu het khi co chu moi); cac loi con lai giu den het phien.
    fn transient(self) -> bool {
        matches!(self, Self::Network | Self::Timeout)
    }
}

/// Tap hop loi dang co; hien loi uu tien cao nhat: Thieu quyen > Khoa sai > Het quota > Mat mang > 408.
#[derive(Debug, Default)]
pub struct ErrorTracker(u16);

const ORDER: [ErrKind; 9] = [
    ErrKind::Permission,
    ErrKind::Device,
    ErrKind::Auth,
    ErrKind::Rejected,
    ErrKind::Quota,
    ErrKind::Network,
    ErrKind::Timeout,
    ErrKind::Storage,
    ErrKind::Internal,
];

impl ErrorTracker {
    pub fn current(&self) -> Option<ErrKind> {
        ORDER.into_iter().find(|k| self.0 & k.bit() != 0)
    }
    pub fn raise(&mut self, k: ErrKind) -> Option<ErrKind> {
        self.0 |= k.bit();
        self.current()
    }
    /// Co chu moi hoac da noi lai: bo loi tam.
    pub fn recovered(&mut self) -> bool {
        let before = self.0;
        for k in ORDER.into_iter().filter(|k| k.transient()) {
            self.0 &= !k.bit();
        }
        before != self.0
    }
}

/// Ly do ky thuat cua loi (chi voi `Rejected` va `Network`), mot dong, toi da 200 ky tu. Khong chua khoa API:
/// `Rejected` la thong diep Soniox gui, `Network` la `<giai doan>/<loai>: <chuoi nguyen nhan>` tu `describe_ws_error`
/// (da qua `scrub_log`, che moi chuoi dai giong khoa).
pub fn rejected_detail(e: &SonioxError) -> Option<String> {
    match e {
        SonioxError::Rejected { code, message } => {
            let m: String = message
                .chars()
                .filter(|c| !c.is_control())
                .take(200)
                .collect();
            Some(if m.trim().is_empty() {
                format!("HTTP {code}")
            } else {
                format!("{} ({code})", m.trim())
            })
        }
        SonioxError::Network(m) => Some(scrub_log(m)),
        _ => None,
    }
}

pub fn classify_soniox(e: &SonioxError) -> ErrKind {
    match e {
        SonioxError::Auth { .. } => ErrKind::Auth,
        // Khoa tam het han khong phai khoa sai: khong duoc bao "khoa sai".
        SonioxError::Rejected { .. } | SonioxError::TempKeySessionExpired => ErrKind::Rejected,
        SonioxError::QuotaExhausted { .. } => ErrKind::Quota,
        SonioxError::Timeout => ErrKind::Timeout,
        _ => ErrKind::Network,
    }
}

/// Ma loi cu the khi KHONG MO DUOC nguon am luc bat dau phien (tra ve giao dien, khong ve Idle lang le).
/// `system.rs` gan tien to `permission:` cho loi quyen Ghi man hinh; micro thi nhan dang qua noi dung loi.
pub fn audio_start_code(e: &AudioError) -> &'static str {
    match e {
        AudioError::Unsupported(_) => "audio_unsupported",
        AudioError::Device(m) => {
            let l = m.to_lowercase();
            if l.starts_with("permission") || l.contains("screen") && l.contains("permission") {
                "permission_screen"
            } else if l.contains("khong co micro") {
                "no_mic"
            } else if l.contains("denied") || l.contains("not authori") || l.contains("permission")
            {
                "permission_mic"
            } else {
                "audio_device"
            }
        }
    }
}

/// Che moi chuoi dai giong khoa (>= 20 ky tu chu/so/-/_) va cat ngan: log khong bao gio chua khoa hay bi mat.
pub fn scrub_log(s: &str) -> String {
    let s = &mask_bearer(s);
    let mut out = String::new();
    let mut tok = String::new();
    let flush = |tok: &mut String, out: &mut String| {
        if tok.chars().count() >= 20 {
            out.push_str("[che]");
        } else {
            out.push_str(tok);
        }
        tok.clear();
    };
    for c in s.chars() {
        if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
            tok.push(c);
        } else {
            flush(&mut tok, &mut out);
            out.push(if c.is_control() { ' ' } else { c });
        }
    }
    flush(&mut tok, &mut out);
    out.chars().take(200).collect()
}

/// Che gia tri sau `Bearer ` hoac `Authorization:` du ngan hay dai (ma Javis co the ngan hon 20 ky tu, ADR-23).
fn mask_bearer(s: &str) -> String {
    let lower = s.to_ascii_lowercase();
    let mut out = String::new();
    let mut i = 0;
    while i < s.len() {
        let rest = &lower[i..];
        let key = ["bearer ", "authorization:", "authorization="]
            .into_iter()
            .find(|k| rest.starts_with(k));
        if let Some(k) = key {
            out.push_str(&s[i..i + k.len()]);
            i += k.len();
            // bo qua khoang trang roi nuot het mot "tu" (cho "Authorization: Bearer x" thi tu dau la Bearer, vong sau xu ly tiep)
            while i < s.len() && s.as_bytes()[i] == b' ' {
                out.push(' ');
                i += 1;
            }
            if lower[i..].starts_with("bearer ") {
                continue;
            }
            while i < s.len()
                && !s.as_bytes()[i].is_ascii_whitespace()
                && s.as_bytes()[i] != b'"'
                && s.as_bytes()[i] != b'\''
            {
                i += 1;
            }
            out.push_str("[che]");
        } else {
            let ch = s[i..].chars().next().unwrap_or(' ');
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

fn log_dir() -> Option<std::path::PathBuf> {
    rlt_platform::paths::data_dir("com.mmola.recorderlivetranslate")
}

/// Dong ghi vao diag.log: moi truong qua `scrub_log`; `detail` (ly do ky thuat) ghi them, da scrub, bo xuong dong
/// va cat toi da 200 ky tu. Khong bao gio chua khoa Soniox (chuoi dai giong khoa bi che thanh `[che]`).
pub fn diag_line(event: &str, fields: &[(&str, String)]) -> String {
    let parts: Vec<String> = fields
        .iter()
        .map(|(k, v)| {
            let clean = scrub_log(v);
            if *k == "detail" {
                format!(
                    "detail=\"{}\"",
                    clean
                        .replace('"', "'")
                        .chars()
                        .filter(|c| !c.is_control())
                        .take(200)
                        .collect::<String>()
                )
            } else {
                format!("{k}={clean}")
            }
        })
        .collect();
    format!("{event} {}", parts.join(" "))
}

/// Ma gui giao dien khi bat dau phien that bai. Loi luu tru/noi bo di kem mot dong ky thuat ngan sau dau `|`
/// (`storage|loi luu tru: ...`); giao dien tach ma o dau `|` (`errCode`) va hien phan con lai (`errDetail`).
pub fn start_error_string(code: &str, e: &CoreError) -> String {
    if matches!(code, "storage" | "internal") {
        let d: String = scrub_log(&e.to_string())
            .chars()
            .filter(|c| !c.is_control() && *c != '|')
            .take(200)
            .collect();
        format!("{code}|{d}")
    } else {
        code.to_string()
    }
}

/// Luc khoi dong: chuyen moi phien `recording` mo coi sang `interrupted` (xem `Store::recover_interrupted_sessions`)
/// va ghi mot dong log. Loi khong chan viec mo app: neu that bai, bat dau phien se bao `session_stuck`.
pub fn recover_stuck_sessions(store: &Arc<Mutex<Store>>) {
    let r = store
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .recover_interrupted_sessions();
    match r {
        Ok(rep) if rep.sessions_recovered > 0 => log_event(
            "stuck_sessions_recovered",
            &[
                ("sessions", rep.sessions_recovered.to_string()),
                ("audio_files_closed", rep.audio_files_closed.to_string()),
                ("session_ids", rep.session_ids.join(",")),
            ],
        ),
        Ok(_) => {}
        Err(e) => log_event(
            "stuck_sessions_recover_failed",
            &[("detail", e.to_string())],
        ),
    }
}

/// Mot dong log co cau truc `ts=.. event=.. k=v ...` ra stderr va `session-errors.log` (cat khi > 256 KB).
/// Chi nhan ma loi va chuoi da `scrub_log`; khong bao gio nhan khoa Soniox.
pub fn log_event(event: &str, fields: &[(&str, String)]) {
    let ts = rlt_core::session::iso_now();
    let mut line = format!("ts={ts} event={event}");
    for (k, v) in fields {
        line.push_str(&format!(" {k}=\"{}\"", scrub_log(v).replace('"', "'")));
    }
    eprintln!("{line}");
    crate::diag::log("session_event", &diag_line(event, fields));
    if cfg!(test) {
        return; // test khong ghi vao thu muc du lieu that cua nguoi dung
    }
    let Some(dir) = log_dir() else { return };
    let path = dir.join("session-errors.log");
    if std::fs::metadata(&path)
        .map(|m| m.len() > 256 * 1024)
        .unwrap_or(false)
    {
        let _ = std::fs::rename(&path, dir.join("session-errors.log.1"));
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        use std::io::Write;
        let _ = writeln!(f, "{line}");
    }
}

fn classify_audio(e: &AudioError) -> ErrKind {
    match e {
        AudioError::Device(m)
            if m.to_lowercase().contains("permission") || m.to_lowercase().contains("denied") =>
        {
            ErrKind::Permission
        }
        AudioError::Device(_) => ErrKind::Device,
        _ => ErrKind::Permission,
    }
}

fn classify_core(e: &CoreError) -> ErrKind {
    match e {
        CoreError::Soniox(s) => classify_soniox(s),
        CoreError::Audio(a) => classify_audio(a),
        CoreError::Store(_) => ErrKind::Storage,
        CoreError::RecordingExists => ErrKind::Storage,
        CoreError::Transition(_) | CoreError::Closed | CoreError::NoSource => ErrKind::Internal,
    }
}

// ---------------------------------------------------------------- dich vu

struct Active {
    handle: SessionHandle,
    session_id: String,
    /// Cac dong HIEN THI da gui cho giao dien (da gop theo nguoi noi/nghi/so tu), moi `caption_line_id` mot ban moi nhat.
    /// `active_lines` tra lai dung cai nay, nen man Ghi gan lai giua phien thay y het phu de da hien.
    shown: Arc<Mutex<Vec<LineDto>>>,
}

/// Khoa tam va dia chi luong cua mot lease (che do tai khoan). `auth` la `Auth::refreshable`: chu cua `KeyHandle` doi khoa
/// khi gia han, luong tu noi lai bang khoa moi.
pub struct LeaseStart {
    pub auth: Auth,
    pub ws_url: Option<String>,
}

/// `wss://` toi mien `soniox.com`. Khoa tam chi duoc gui toi day.
/// Phan tich bang parser URL chuan (cung quy tac voi duong ket noi that) roi so host CHINH XAC; tu choi userinfo,
/// fragment va cong la (RV-L2: `wss://evil.example#.soniox.com/x` truoc day lot qua vi tach host bang `split`).
pub fn is_soniox_ws_url(u: &str) -> bool {
    let Ok(url) = url::Url::parse(u) else {
        return false;
    };
    if url.scheme() != "wss"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
        || url.port().is_some()
    {
        return false;
    }
    matches!(url.host(), Some(url::Host::Domain(h)) if h == "soniox.com" || h.ends_with(".soniox.com"))
}

pub struct SessionService {
    pub store: Arc<Mutex<Store>>,
    secrets: Arc<dyn SecretStore>,
    provider: Arc<dyn AudioSourceProvider>,
    /// Ghi de URL Soniox (test dung server gia); None = that.
    soniox_url: Option<String>,
    drain_timeout: Duration,
    /// Goc luu du lieu app: ghi am cuc bo khi het quota o `<dir>/sessions/<id>/`.
    data_dir: Option<std::path::PathBuf>,
    active: Arc<Mutex<Option<Active>>>,
}

fn new_uuid() -> String {
    // UUID v4 36 ky tu tu bo tao ngau nhien cua he dieu hanh qua thoi gian + dia chi (khong them phu thuoc).
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};
    static N: AtomicU64 = AtomicU64::new(0x9E37_79B9_7F4A_7C15);
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1);
    let mut x = t
        ^ N.fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed)
        ^ (std::process::id() as u64) << 32;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let (a, b) = (next(), next());
    let h = format!("{a:016x}{b:016x}");
    format!(
        "{}-{}-4{}-{:x}{}-{}",
        &h[0..8],
        &h[8..12],
        &h[13..16],
        8 + (a & 3),
        &h[17..20],
        &h[20..32]
    )
}

impl SessionService {
    pub fn new(
        store: Arc<Mutex<Store>>,
        secrets: Arc<dyn SecretStore>,
        provider: Arc<dyn AudioSourceProvider>,
    ) -> Self {
        Self {
            store,
            secrets,
            provider,
            soniox_url: None,
            drain_timeout: Duration::from_secs(3),
            data_dir: None,
            active: Arc::new(Mutex::new(None)),
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn with_soniox_url(mut self, url: impl Into<String>) -> Self {
        self.soniox_url = Some(url.into());
        self
    }

    pub fn with_data_dir(mut self, dir: std::path::PathBuf) -> Self {
        self.data_dir = Some(dir);
        self
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn with_drain_timeout(mut self, d: Duration) -> Self {
        self.drain_timeout = d;
        self
    }

    // ---- khoa Soniox (chi vao Keychain; khong co ham tra khoa ra ngoai module)

    pub fn save_key(&self, value: &str) -> Result<(), String> {
        let v = value.trim();
        if v.is_empty() {
            return Err("key_empty".into());
        }
        self.secrets
            .set(SecretKind::Soniox, &SecretValue::new(v))
            .map_err(|_| "keychain_error".to_string())
    }

    pub fn has_key(&self) -> bool {
        self.secrets.exists(SecretKind::Soniox).unwrap_or(false)
    }

    pub fn clear_key(&self) -> Result<(), String> {
        self.secrets
            .delete(SecretKind::Soniox)
            .map_err(|_| "keychain_error".to_string())
    }

    fn read_key(&self) -> Result<Auth, String> {
        match self.secrets.get(SecretKind::Soniox) {
            Ok(Some(v)) if !v.is_empty() => Ok(Auth::new(v.expose())),
            Ok(_) => Err("key_missing".into()),
            Err(_) => Err("keychain_error".into()),
        }
    }

    /// `context` la anh chup thuat ngu luc mo phien (xem `glossary_context`); `None` cho thu ket noi.
    /// `speaker_diarization` (ADR-20): lấy từ cài đặt `speaker_labels_default` lúc mở phiên. Mặc định TẮT nên tin nhắn
    /// Soniox đầu không đổi.
    fn soniox_settings(
        &self,
        target: &str,
        listen: &[String],
        context: Option<serde_json::Value>,
        speaker_diarization: bool,
    ) -> SessionSettings {
        build_soniox_settings(
            self.soniox_url.as_deref(),
            target,
            listen,
            context,
            speaker_diarization,
        )
    }

    /// Thu ket noi: mo mot luong Soniox, doi `Connected`, roi cho ngan xem co loi xac thuc khong.
    /// Tra Ok(()) hoac ma loi (`auth`, `quota`, `network`, `timeout`, `key_missing`).
    pub async fn test_connection(&self) -> Result<(), String> {
        self.test_connection_detail()
            .await
            .map_err(|(code, _)| code)
    }

    /// Nhu `test_connection` nhung loi kem ly do ky thuat (chi voi `rejected`, `network`), da qua `scrub_log`.
    async fn test_connection_detail(&self) -> Result<(), (String, Option<String>)> {
        let auth = self.read_key().map_err(|c| (c, None))?;
        let settings = connection_test_settings(self.soniox_url.as_deref());
        let (audio_tx, audio_rx) = mpsc::channel::<Vec<u8>>(1);
        let (ev_tx, mut ev_rx) = mpsc::channel(8);
        let task = tokio::spawn(rlt_soniox::run_session(settings, auth, audio_rx, ev_tx));
        let fail =
            |e: &SonioxError| Err((classify_soniox(e).code().to_string(), rejected_detail(e)));
        let verdict = tokio::time::timeout(Duration::from_secs(8), async {
            let mut connected = false;
            loop {
                let wait = if connected {
                    Duration::from_millis(1200)
                } else {
                    Duration::from_secs(8)
                };
                match tokio::time::timeout(wait, ev_rx.recv()).await {
                    Ok(Some(SonioxEvent::Connected { .. })) => connected = true,
                    Ok(Some(SonioxEvent::Failed(e))) => return fail(&e),
                    Ok(Some(SonioxEvent::Reconnecting { error, .. })) => return fail(&error),
                    Ok(Some(_)) => {}
                    Ok(None) => {
                        return if connected {
                            Ok(())
                        } else {
                            Err(("network".to_string(), None))
                        }
                    }
                    Err(_) => {
                        return if connected {
                            Ok(())
                        } else {
                            Err(("timeout".to_string(), None))
                        }
                    }
                }
            }
        })
        .await
        .unwrap_or_else(|_| Err(("timeout".to_string(), None)));
        drop(audio_tx);
        task.abort();
        verdict
    }

    /// Chan doan "Test realtime connection": thu rieng WebSocket Soniox, khong ghi am, khong luu gi. Ghi ket qua vao
    /// `session-errors.log`. Tra ve ma + ly do ky thuat (khong chua khoa) de giao dien hien.
    pub async fn diag_realtime(&self) -> RealtimeDiag {
        let started = std::time::Instant::now();
        let r = self.test_connection_detail().await;
        let elapsed_ms = started.elapsed().as_millis() as i64;
        let out = match r {
            Ok(()) => RealtimeDiag {
                ok: true,
                code: "ok".into(),
                detail: None,
                elapsed_ms,
            },
            Err((code, detail)) => RealtimeDiag {
                ok: false,
                code,
                detail,
                elapsed_ms,
            },
        };
        log_event(
            "diag_realtime",
            &[
                ("ok", out.ok.to_string()),
                ("code", out.code.clone()),
                ("elapsed_ms", elapsed_ms.to_string()),
                ("detail", out.detail.clone().unwrap_or_default()),
            ],
        );
        out
    }

    // ---- dong y (US-09)

    pub fn consent_accepted(&self) -> bool {
        let s = self.store.lock().unwrap_or_else(|e| e.into_inner());
        s.conn()
            .query_row(
                "SELECT consent_accepted_at IS NOT NULL FROM settings WHERE settings_id = 1",
                [],
                |r| r.get::<_, bool>(0),
            )
            .unwrap_or(false)
    }

    pub fn accept_consent(&self) -> Result<(), String> {
        let s = self.store.lock().unwrap_or_else(|e| e.into_inner());
        let now = rlt_core::session::iso_now();
        s.conn()
            .execute(
                "UPDATE settings SET consent_version = ?1, consent_accepted_at = ?2, updated_at = ?2 WHERE settings_id = 1",
                rusqlite::params![CONSENT_VERSION, now],
            )
            .map_err(|_| "store_error".to_string())?;
        Ok(())
    }

    // ---- dieu khien phien

    pub fn state(&self) -> SessionState {
        match self
            .active
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
        {
            Some(a) => a.handle.state(),
            None => SessionState::Idle,
        }
    }

    pub fn active_session_id(&self) -> Option<String> {
        self.active
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .map(|a| a.session_id.clone())
    }

    /// Cac dong da chot cua phien DANG CHAY (rong khi idle). Giao dien goi lai khi man Ghi gan lai giua phien
    /// (chuyen Cai dat/Phien roi ve) de khoi phuc phu de, thay vi phu thuoc kenh su kien da bo lo.
    pub fn active_lines(&self) -> Vec<LineDto> {
        let g = self.active.lock().unwrap_or_else(|e| e.into_inner());
        match g.as_ref() {
            Some(a) => a.shown.lock().unwrap_or_else(|e| e.into_inner()).clone(),
            None => Vec::new(),
        }
    }

    /// Chup thuat ngu hieu luc LUC MO PHIEN (Chung + du an + muc nhap cua cuoc hop) thanh `context` gui Soniox
    /// (AC-04.1, AC-N7.4) va danh dau cac muc da gui. Cau hinh da chot vao `SessionSettings` nen doi thuat ngu giua phien
    /// chi co hieu luc o phien sau (ke ca khi Soniox noi lai giua phien: van gui lai ban chup cu).
    /// Tra them (so da gui, so khong gui duoc) de ghi vao phien sau khi mo thanh cong; khong ghi chu thuat ngu.
    fn glossary_context(
        &self,
        target: &str,
        listen: &[String],
        project_id: Option<i64>,
    ) -> (Option<serde_json::Value>, usize, usize) {
        let store = self.store.lock().unwrap_or_else(|e| e.into_inner());
        let req = glossary::Request {
            target_lang: target.into(),
            listen_langs: listen.to_vec(),
            project_id,
            meeting: glossary::Meeting::Draft,
            for_soniox: true,
        };
        let Ok(built) = glossary::build_context(&store, &req) else {
            return (None, 0, 0);
        };
        let _ = glossary::mark_used(&store, &built.sent_ids, &rlt_core::session::iso_now());
        (built.context, built.sent, built.skipped)
    }

    /// Dung nguon theo che do luc bat dau. LUON la `SwitchableSource` (du chi mot nguon) de cong tac Micro / Am thanh he
    /// thong doi duoc giua phien; nguon tat luc bat dau chi la chua mo, bat giua phien thi mo qua `provider`.
    fn build_source(&self, mode: RecordMode, on_level: LevelFn) -> Result<BuiltSource, AudioError> {
        let (sys, mic, kind, label, notice): OpenedSources = match mode {
            RecordMode::Mic => (
                None,
                Some(self.provider.open(AudioSourceKind::Microphone)?),
                AudioSourceKind::Microphone,
                None,
                None,
            ),
            RecordMode::System => (
                Some(self.provider.open(AudioSourceKind::System)?),
                None,
                AudioSourceKind::System,
                None,
                None,
            ),
            RecordMode::Mixed => {
                let sys = self.provider.open(AudioSourceKind::System)?;
                match self.provider.open(AudioSourceKind::Microphone) {
                    Ok(m) => (
                        Some(sys),
                        Some(m),
                        AudioSourceKind::System,
                        Some("mixed"),
                        None,
                    ),
                    // Khong co micro: ha xuong chi am thanh he thong va bao nguoi dung (khong tu choi bat dau phien).
                    Err(e) if audio_start_code(&e) == "no_mic" => {
                        log_event("mixed_fallback_system_only", &[("detail", e.to_string())]);
                        (
                            Some(sys),
                            None,
                            AudioSourceKind::System,
                            None,
                            Some("mixed_no_mic"),
                        )
                    }
                    Err(e) => return Err(e),
                }
            }
        };
        let mask = SourceMask {
            mic: mic.is_some(),
            system: sys.is_some(),
        };
        // Nhat ky nang luong theo tung nguon: moi dong duoc gan nguon theo nguon dang noi (ke ca sau khi bat/tat giua phien).
        let log = ActivityLog::new();
        let switchable = SwitchableSource::new(self.provider.clone(), [sys, mic], Some(log.clone()));
        Ok((
            Box::new(TappedSource::new(Box::new(switchable), on_level)),
            kind,
            label,
            Some(log),
            notice,
            mask,
        ))
    }

    pub async fn start(&self, p: StartParams, sink: UiSink) -> Result<String, String> {
        self.start_with(p, sink, None).await
    }

    /// `lease` = phien chay bang khoa tam cua dich vu (che do tai khoan): dung khoa do thay vi khoa Soniox trong
    /// Keychain, bat bo dem gui bu Q-M2 va (neu hop le) ket noi toi `ws_url` cua lease. `None` = BYOK, khong doi gi.
    pub async fn start_with(
        &self,
        p: StartParams,
        sink: UiSink,
        lease: Option<LeaseStart>,
    ) -> Result<String, String> {
        if self
            .active
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .is_some()
        {
            return Err("already_recording".into());
        }
        if !self.consent_accepted() {
            return Err("consent_required".into());
        }
        let auth = match &lease {
            Some(l) => l.auth.clone(),
            None => self.read_key()?,
        };
        let level_sink = sink.clone();
        let on_level: LevelFn = Arc::new(move |l| level_sink(UiEvent::Level { level: l }));
        let (source, kind, label, activity, notice, mask) =
            self.build_source(p.mode, on_level).map_err(|e| {
                let code = audio_start_code(&e);
                log_event(
                    "session_start_failed",
                    &[
                        ("stage", "open_source".into()),
                        ("mode", format!("{:?}", p.mode)),
                        ("code", code.into()),
                        ("detail", e.to_string()),
                    ],
                );
                code.to_string()
            })?;
        let id = new_uuid();
        // Anh chup cai dat "nhan nguoi noi" luc mo phien (ADR-20): doi sau do khong ap cho phien dang chay.
        let speaker_labels = self
            .store
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .speaker_labels_default()
            .unwrap_or(false);
        let title = p.title.unwrap_or_else(|| {
            format!(
                "Session {}",
                rlt_core::session::iso_now()[..16].replace('T', " ")
            )
        });
        let (context, vocab_sent, vocab_skipped) =
            self.glossary_context(&p.target_lang, &p.listen_langs, p.project_id);
        let mut cfg = SessionConfig::new(
            &id,
            title,
            &p.target_lang,
            {
                let mut st = self.soniox_settings(&p.target_lang, &p.listen_langs, context, speaker_labels);
                if let Some(l) = &lease {
                    st.catchup_cap_bytes = rlt_soniox::CATCHUP_CAP_BYTES;
                    // Bo qua ghi de URL cua test; con lai chi nhan dia chi Soniox that (khong de may chu khac nhan khoa tam).
                    if self.soniox_url.is_none() {
                        if let Some(u) = l.ws_url.as_deref().filter(|u| is_soniox_ws_url(u)) {
                            st.config.url = u.to_string();
                        }
                    }
                }
                st
            },
            auth,
        );
        cfg.speaker_labels = speaker_labels;
        cfg.listen_langs = p.listen_langs.clone();
        cfg.source_kind = kind;
        cfg.audio_mode = label;
        cfg.activity = activity;
        cfg.initial_sources = Some(mask);
        cfg.drain_timeout = self.drain_timeout;
        cfg.local_audio_dir = self
            .data_dir
            .as_ref()
            .map(|d| d.join(format!("sessions/{id}")));
        let (tx, rx) = mpsc::channel(64);
        let handle = match start_session(cfg, source, self.store.clone(), tx).await {
            Ok(h) => h,
            Err(e) => {
                // Nguon am mo loi sau khi dong phien da tao: phien nay ghi `interrupted`, duration 0 (khong phai do crash).
                let code = match &e {
                    CoreError::Audio(a) => audio_start_code(a),
                    // Phien cu con `recording` trong CSDL: bao ma rieng de giao dien noi ro cach xu ly.
                    CoreError::RecordingExists => "session_stuck",
                    other => classify_core(other).code(),
                };
                log_event(
                    "session_start_failed",
                    &[
                        ("stage", "start_session".into()),
                        ("session", id.clone()),
                        ("mode", format!("{:?}", p.mode)),
                        ("code", code.into()),
                        ("detail", e.to_string()),
                    ],
                );
                return Err(start_error_string(code, &e));
            }
        };
        {
            // Phien da co dong trong CSDL: gan du an, nhan muc nhap cua cuoc hop, ghi so muc gui/khong gui (chi SO).
            let store = self.store.lock().unwrap_or_else(|e| e.into_inner());
            let _ = glossary::set_session_project(&store, &id, p.project_id);
            let _ = glossary::adopt_drafts(&store, &id);
            let _ = glossary::set_vocabulary_counts(&store, &id, vocab_sent, vocab_skipped);
        }
        log_event(
            "glossary_context_sent",
            &[
                ("session", id.clone()),
                ("sent", vocab_sent.to_string()),
                ("skipped", vocab_skipped.to_string()),
            ],
        );
        let shown: Arc<Mutex<Vec<LineDto>>> = Arc::default();
        *self.active.lock().unwrap_or_else(|e| e.into_inner()) = Some(Active {
            handle,
            session_id: id.clone(),
            shown: shown.clone(),
        });
        if let Some(code) = notice {
            sink(UiEvent::Notice { code });
        }
        if vocab_sent + vocab_skipped > 0 {
            sink(UiEvent::Vocabulary {
                sent: vocab_sent,
                skipped: vocab_skipped,
            });
        }
        tokio::spawn(pump(
            rx,
            sink,
            id.clone(),
            self.store.clone(),
            self.active.clone(),
            shown,
        ));
        Ok(id)
    }

    fn with_handle<T>(
        &self,
        f: impl FnOnce(&SessionHandle) -> Result<T, CoreError>,
    ) -> Result<T, String> {
        let g = self.active.lock().unwrap_or_else(|e| e.into_inner());
        let a = g.as_ref().ok_or_else(|| "not_recording".to_string())?;
        f(&a.handle).map_err(|e| match e {
            CoreError::Transition(_) => "invalid_state".to_string(),
            CoreError::NoSource => "no_source".to_string(),
            _ => "session_closed".to_string(),
        })
    }

    /// Do dai am thanh da ghi cua phien dang chay (ms), xap xi theo moc cuoi cung cua cac dong da luu. None khi khong co phien
    /// hoac chua co dong nao. Chi doc, khoa kho trong khoang rat ngan.
    pub fn recorded_ms(&self) -> Option<i64> {
        let id = self.active_session_id()?;
        let s = self.store.lock().unwrap_or_else(|e| e.into_inner());
        s.conn()
            .query_row(
                "SELECT MAX(COALESCE(end_offset_ms, offset_ms)) FROM caption_lines WHERE session_id = ?1",
                [id],
                |r| r.get::<_, Option<i64>>(0),
            )
            .ok()
            .flatten()
    }

    /// Bat/tat mot nguon (micro / am thanh he thong) giua phien.
    /// Tat het = Tam dung (dong luong Soniox, khong tinh tien); bat lai mot nguon = luong Soniox moi. Loi mo thiet bi
    /// (thieu quyen macOS...) tra ma loi ro (`permission_screen`, `permission_mic`, `audio_device`...) va khong doi gi.
    pub async fn set_source(&self, kind: AudioSourceKind, on: bool) -> Result<(), String> {
        // Lay bo nhan ket qua duoi khoa roi NHA khoa truoc khi cho tac vu nen mo/dong thiet bi.
        let rx = self.with_handle(|h| h.set_source_begin(kind, on))?;
        match rx.await {
            Ok(Ok(())) => Ok(()),
            Ok(Err(CoreError::Audio(a))) => {
                let code = audio_start_code(&a);
                log_event(
                    "source_toggle_failed",
                    &[
                        ("kind", format!("{kind:?}")),
                        ("on", on.to_string()),
                        ("code", code.into()),
                        ("detail", a.to_string()),
                    ],
                );
                Err(code.to_string())
            }
            Ok(Err(CoreError::Transition(_))) => Err("invalid_state".into()),
            Ok(Err(CoreError::NoSource)) => Err("no_source".into()),
            Ok(Err(CoreError::Closed)) | Err(_) => Err("session_closed".into()),
            Ok(Err(other)) => Err(classify_core(&other).code().to_string()),
        }
    }

    pub fn pause(&self) -> Result<(), String> {
        self.with_handle(|h| h.pause())
    }
    pub fn resume(&self) -> Result<(), String> {
        self.with_handle(|h| h.resume())
    }
    /// Tra ngay; ket qua drain den qua `UiEvent::Stopped`.
    pub fn stop(&self) -> Result<(), String> {
        self.with_handle(|h| h.stop())
    }
}

/// Doc `CoreEvent`, dich thanh `UiEvent`, ghi muc dung khi ket thuc va don trang thai.
async fn pump(
    mut rx: mpsc::Receiver<CoreEvent>,
    sink: UiSink,
    session_id: String,
    store: Arc<Mutex<Store>>,
    active: Arc<Mutex<Option<Active>>>,
    shown_lines: Arc<Mutex<Vec<LineDto>>>,
) {
    // Dong hien thi dai hon (gop cac cau chot lien nhau, khong gop xuyen nguoi noi); store van mot hang moi cau.
    // Cai dat gop dong duoc doc lai o MOI cau chot: doi giua phien thi ap dung tu cau ke tiep (dong dang mo duoc chot lai).
    let mut merge_cfg = store
        .lock()
        .map(|s| DisplayMergeCfg::from_settings(&s))
        .unwrap_or_default();
    let mut display = DisplayMerger::new(merge_cfg);
    let mut errs = ErrorTracker::default();
    let mut shown: Option<ErrKind> = None;
    let mut audio_ms: i64 = 0;
    let mut why: Option<String> = None;
    let update =
        |sink: &UiSink, shown: &mut Option<ErrKind>, now: Option<ErrKind>, why: &Option<String>| {
            if *shown != now {
                *shown = now;
                let detail = if matches!(now, Some(ErrKind::Rejected | ErrKind::Network)) {
                    why.clone()
                } else {
                    None
                };
                sink(UiEvent::Status {
                    code: now.map(|k| k.code()),
                    detail,
                });
            }
        };
    let mut finished = false;
    while let Some(ev) = rx.recv().await {
        match ev {
            CoreEvent::StateChanged(s) => {
                crate::diag::session_state(state_name(s));
                sink(UiEvent::State {
                    state: state_name(s),
                })
            }
            CoreEvent::Line(l) => {
                if errs.recovered() {
                    update(&sink, &mut shown, errs.current(), &why);
                }
                let now_cfg = store
                    .lock()
                    .map(|s| DisplayMergeCfg::from_settings(&s))
                    .unwrap_or(merge_cfg);
                if now_cfg != merge_cfg {
                    merge_cfg = now_cfg;
                    display.reconfigure(merge_cfg);
                }
                for d in display.push(&l) {
                    let line = LineDto {
                        caption_line_id: d.caption_line_id,
                        seq: d.seq,
                        offset_ms: d.offset_ms,
                        source_lang: d.source_lang,
                        source_text: d.source_text,
                        translated_text: d.translated_text,
                        speaker_key: d.speaker_key,
                        fragment_ids: d.fragment_ids,
                        speaker_guess: d.speaker_guess,
                        speaker_edited: false,
                        fragment_source: Some(d.fragment_source),
                        fragment_translation: d.fragment_translation,
                    };
                    {
                        let mut v = shown_lines.lock().unwrap_or_else(|e| e.into_inner());
                        match v
                            .iter()
                            .rposition(|x| x.caption_line_id == line.caption_line_id)
                        {
                            Some(i) => v[i] = line.clone(),
                            None => v.push(line.clone()),
                        }
                    }
                    sink(UiEvent::Line { line });
                }
            }
            CoreEvent::SpeakerSeen(i) => sink(UiEvent::Speaker {
                speaker_key: i.speaker_key,
                ordinal: i.ordinal,
                stream_tag: i.stream_tag,
            }),
            CoreEvent::Partial(p) => sink(UiEvent::Partial {
                partial: p.map(PartialDto::from),
            }),
            CoreEvent::Reconnecting {
                error, failures, ..
            } => {
                let k = classify_soniox(&error);
                if let Some(d) = rejected_detail(&error) {
                    why = Some(d);
                }
                crate::diag::log("soniox", &format!("reconnecting code={}", k.code()));
                log_event(
                    "soniox_reconnecting",
                    &[
                        ("session", session_id.clone()),
                        ("code", k.code().into()),
                        ("failures", failures.to_string()),
                        ("detail", error.to_string()),
                    ],
                );
                errs.raise(k);
                update(&sink, &mut shown, errs.current(), &why);
            }
            CoreEvent::ResumeFailed(error) => {
                // Tiep tuc khong mo duoc luong Soniox moi: phien van Tam dung (chua co luong, chua tinh tien); bao ro.
                let k = classify_soniox(&error);
                if let Some(d) = rejected_detail(&error) {
                    why = Some(d);
                }
                crate::diag::log("soniox", &format!("resume_failed code={}", k.code()));
                log_event(
                    "soniox_resume_failed",
                    &[
                        ("session", session_id.clone()),
                        ("code", k.code().into()),
                        ("detail", error.to_string()),
                    ],
                );
                errs.raise(k);
                update(&sink, &mut shown, errs.current(), &why);
            }
            CoreEvent::ContextReduced {
                percent_kept,
                terms_kept,
            } => {
                // Chi ghi so luong, khong ghi chu thuat ngu (AC-N7.9.2).
                log_event(
                    "glossary_context_reduced",
                    &[
                        ("session", session_id.clone()),
                        ("percent_kept", percent_kept.to_string()),
                        ("terms_kept", terms_kept.to_string()),
                    ],
                );
                sink(UiEvent::Notice {
                    code: "context_reduced",
                });
            }
            CoreEvent::CatchupStarted { replay_ms, lost_ms } => {
                // Q-M2: chi ghi so, khong co noi dung. `catchup_gap` = bo dem day, mat khoang cu nhat cua phu de.
                log_event(
                    "catchup_started",
                    &[
                        ("session", session_id.clone()),
                        ("replay_ms", replay_ms.to_string()),
                        ("lost_ms", lost_ms.to_string()),
                    ],
                );
                sink(UiEvent::Notice {
                    code: if lost_ms > 0 {
                        "catchup_gap"
                    } else {
                        "catchup_replay"
                    },
                });
            }
            CoreEvent::Device(DeviceEvent::PermissionRevoked) => {
                crate::diag::log("device", "permission_revoked");
                errs.raise(ErrKind::Permission);
                update(&sink, &mut shown, errs.current(), &why);
            }
            CoreEvent::Device(DeviceEvent::DeviceChanged) => {
                crate::diag::log("device", "device_changed (mic hoac system dung lai luong)")
            }
            CoreEvent::Failed(e) => {
                if let CoreError::Soniox(se) = &e {
                    if let Some(d) = rejected_detail(se) {
                        why = Some(d);
                    }
                }
                log_event(
                    "session_failed",
                    &[
                        ("session", session_id.clone()),
                        ("code", classify_core(&e).code().into()),
                        ("detail", e.to_string()),
                    ],
                );
                errs.raise(classify_core(&e));
                update(&sink, &mut shown, errs.current(), &why);
                finished = true;
                // Phien bi cat: nguoi dung thay trang thai loi va ve Idle.
                *active.lock().unwrap_or_else(|e| e.into_inner()) = None;
                sink(UiEvent::State { state: "idle" });
            }
            CoreEvent::TranslationLost { local_audio_path } => {
                log_event(
                    "translation_lost_quota",
                    &[("session", session_id.clone()), ("audio", "local".into())],
                );
                let _ = local_audio_path;
                sink(UiEvent::Notice {
                    code: "translation_quota",
                });
            }
            CoreEvent::StoreError(m) => {
                // Loi ghi do het cho (SQLITE_FULL, ENOSPC, ERROR_DISK_FULL): bao cho bo canh dia de tam dung phien.
                if rlt_platform::disk::is_disk_full_text(&m) {
                    rlt_platform::disk::note_write_failed();
                }
                log_event(
                    "store_error",
                    &[("session", session_id.clone()), ("detail", m)],
                )
            }
            CoreEvent::Stopped {
                lines,
                duration_ms,
                drained,
            } => {
                audio_ms = duration_ms;
                finished = true;
                *active.lock().unwrap_or_else(|e| e.into_inner()) = None;
                sink(UiEvent::Stopped {
                    session_id: session_id.clone(),
                    lines,
                    duration_ms,
                    drained,
                });
                sink(UiEvent::State { state: "idle" });
                // Dong bo Javis: gui khoi `final` ngay khi phien dung (AC-80.8); khong lam gi neu cong tac tat.
                super::javis::wake_poke();
            }
        }
    }
    let _ = finished;
    *active.lock().unwrap_or_else(|e| e.into_inner()) = None;
    super::javis::wake_poke();
    if audio_ms > 0 {
        let now = rlt_core::session::iso_now();
        let rec = UsageRecord {
            // Ngay theo mui gio may (khong phai UTC); `occurred_at` van la UTC.
            local_date: local_date_now(),
            occurred_at: now,
            provider: "soniox".into(),
            usage_kind: "session".into(),
            session_id: Some(session_id),
            audio_ms,
            chars_translated: 0,
            input_tokens: 0,
            output_tokens: 0,
            est_cost_usd_micros: audio_ms * SONIOX_EST_MICROS_PER_HOUR / 3_600_000,
            price_table_date: None,
        };
        let s = store.lock().unwrap_or_else(|e| e.into_inner());
        match record_usage(&s, &rec) {
            Ok(_) => log_event(
                "usage_recorded",
                &[
                    ("session", rec.session_id.clone().unwrap_or_default()),
                    ("audio_ms", audio_ms.to_string()),
                    ("local_date", rec.local_date.clone()),
                ],
            ),
            Err(e) => log_event(
                "usage_record_failed",
                &[
                    ("session", rec.session_id.clone().unwrap_or_default()),
                    ("audio_ms", audio_ms.to_string()),
                    ("detail", e.to_string()),
                ],
            ),
        }
    }
}

fn build_soniox_settings(
    url: Option<&str>,
    target: &str,
    listen: &[String],
    context: Option<serde_json::Value>,
    speaker_diarization: bool,
) -> SessionSettings {
    let mut cfg = SonioxConfig::new(target);
    cfg.listen_languages = listen.to_vec();
    if let Some(c) = context {
        cfg.set_context(c);
    }
    if let Some(u) = url {
        cfg.url = u.to_string();
    }
    cfg.speaker_diarization = speaker_diarization;
    SessionSettings::new(cfg)
}

/// Cấu hình của `test_connection`: KHÔNG bao giờ bật nhãn người nói (thử kết nối không cần nhãn, tránh phát sinh chi phí).
fn connection_test_settings(url: Option<&str>) -> SessionSettings {
    build_soniox_settings(url, "en", &[], None, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_real_soniox_hosts_receive_the_temp_key() {
        assert!(is_soniox_ws_url("wss://stt-rt.soniox.com/transcribe-websocket"));
        assert!(is_soniox_ws_url("wss://soniox.com/x"));
        assert!(is_soniox_ws_url("wss://STT-RT.Soniox.com/transcribe-websocket?x=1"));
        for bad in [
            "ws://stt-rt.soniox.com/x",
            "wss://evil.example/stt-rt.soniox.com",
            "wss://soniox.com.evil.example/x",
            "wss://notsoniox.com/x",
            // RV-L2: host that la evil.example, phan sau `#` chi la fragment
            "wss://evil.example#.soniox.com/x",
            "wss://evil.example?.soniox.com/x",
            "wss://evil.example\\@stt-rt.soniox.com/x",
            "wss://stt-rt.soniox.com@evil.example/x",
            "wss://evil.example@stt-rt.soniox.com/x",
            "wss://user:pw@stt-rt.soniox.com/x",
            "wss://stt-rt.soniox.com:8443/x",
            "wss://stt-rt.soniox.com/x#frag",
            "wss://stt-rt.soniox.com./x",
            "wss://evil.example/#@stt-rt.soniox.com/x",
            "wss://[::1]/x",
            "wss://127.0.0.1/x",
            "wss://x.invalid/v1/stream",
            "https://stt-rt.soniox.com/",
            "",
        ] {
            assert!(!is_soniox_ws_url(bad), "{bad}");
        }
    }

    #[test]
    fn test_connection_never_enables_speaker_diarization() {
        let s = connection_test_settings(None);
        assert!(!s.config.speaker_diarization);
        assert!(!s
            .config
            .start_message()
            .contains("enable_speaker_diarization"));
        let s = connection_test_settings(Some("ws://127.0.0.1:1"));
        assert_eq!(s.config.url, "ws://127.0.0.1:1");
        assert!(!s.config.speaker_diarization);
    }

    #[test]
    fn session_settings_pass_the_diarization_flag_through_and_default_to_the_old_message() {
        let off = build_soniox_settings(None, "pt", &["en".into()], None, false);
        let on = build_soniox_settings(None, "pt", &["en".into()], None, true);
        assert!(!off
            .config
            .start_message()
            .contains("enable_speaker_diarization"));
        assert!(on
            .config
            .start_message()
            .contains(r#""enable_speaker_diarization":true"#));
    }

    #[test]
    fn priority_order_is_permission_auth_quota_network_timeout() {
        let mut t = ErrorTracker::default();
        assert_eq!(t.raise(ErrKind::Timeout), Some(ErrKind::Timeout));
        assert_eq!(t.raise(ErrKind::Network), Some(ErrKind::Network));
        assert_eq!(t.raise(ErrKind::Quota), Some(ErrKind::Quota));
        assert_eq!(t.raise(ErrKind::Auth), Some(ErrKind::Auth));
        assert_eq!(t.raise(ErrKind::Permission), Some(ErrKind::Permission));
    }

    #[test]
    fn core_errors_map_to_specific_codes_never_network() {
        use rlt_core::{SessionState, Transition};
        let tr = SessionState::Idle.apply(Transition::Pause).unwrap_err();
        assert_eq!(
            classify_core(&CoreError::Store("x".into())).code(),
            "storage"
        );
        assert_eq!(classify_core(&CoreError::Transition(tr)).code(), "internal");
        assert_eq!(classify_core(&CoreError::Closed).code(), "internal");
        assert_eq!(
            classify_core(&CoreError::Soniox(SonioxError::Auth { code: 401 })).code(),
            "auth"
        );
        assert_eq!(
            classify_core(&CoreError::Soniox(SonioxError::Timeout)).code(),
            "timeout"
        );
        assert_eq!(
            classify_core(&CoreError::Soniox(SonioxError::Network("x".into()))).code(),
            "network"
        );
        assert_eq!(
            classify_core(&CoreError::Audio(AudioError::Device("denied".into()))).code(),
            "permission"
        );
        assert_eq!(
            classify_core(&CoreError::Audio(AudioError::Device("boom".into()))).code(),
            "audio_device"
        );
    }

    #[test]
    fn storage_and_internal_rank_below_network_in_tracker() {
        let mut t = ErrorTracker::default();
        assert_eq!(t.raise(ErrKind::Internal), Some(ErrKind::Internal));
        assert_eq!(t.raise(ErrKind::Storage), Some(ErrKind::Storage));
        assert_eq!(t.raise(ErrKind::Network), Some(ErrKind::Network));
        assert!(t.recovered());
        assert_eq!(
            t.current(),
            Some(ErrKind::Storage),
            "loi luu tru khong la loi tam"
        );
    }

    #[test]
    fn diag_line_keeps_scrubbed_detail_capped_at_200() {
        let key = "abcdefghijklmnopqrstuvwxyz0123456789";
        let line = diag_line(
            "session_start_failed",
            &[
                ("code", "storage".into()),
                (
                    "detail",
                    format!(
                        "loi luu tru: database is locked key={key} \"q\"\n{}",
                        "x ".repeat(300)
                    ),
                ),
            ],
        );
        assert!(
            line.starts_with("session_start_failed code=storage detail=\""),
            "{line}"
        );
        assert!(line.contains("database is locked"), "{line}");
        assert!(!line.contains(key), "khoa phai bi che: {line}");
        assert!(line.contains("[che]"), "{line}");
        assert!(!line.contains('\n'));
        let detail = line
            .split("detail=\"")
            .nth(1)
            .unwrap()
            .trim_end_matches('"');
        assert!(detail.chars().count() <= 200, "{}", detail.chars().count());
        assert!(
            detail.chars().count() >= 150,
            "van phai du dai de chan doan"
        );
    }

    #[test]
    fn start_error_string_carries_short_detail_only_for_storage_and_internal() {
        let e = CoreError::Store("database is locked".into());
        let s = start_error_string("storage", &e);
        assert_eq!(s, "storage|loi luu tru: database is locked");
        assert_eq!(start_error_string("network", &CoreError::Closed), "network");
        let long = CoreError::Store(format!("a|b {}", "y".repeat(500)));
        let s = start_error_string("storage", &long);
        assert!(s.chars().count() <= "storage|".len() + 200);
        assert_eq!(s.matches('|').count(), 1, "{s}");
    }

    #[test]
    fn transient_errors_clear_but_persistent_ones_stay() {
        let mut t = ErrorTracker::default();
        t.raise(ErrKind::Network);
        t.raise(ErrKind::Quota);
        assert!(t.recovered());
        assert_eq!(t.current(), Some(ErrKind::Quota));
    }

    /// US-B21 / ADR-26: khoa tam het han (403 `temp_api_key_session_expired`) KHONG la "khoa sai" va khong thu lai.
    #[test]
    fn expired_temp_key_is_not_reported_as_a_wrong_key() {
        let e = rlt_soniox::classify(403, Some("temp_api_key_session_expired"), "expired");
        assert_eq!(classify_soniox(&e), ErrKind::Rejected);
        assert_ne!(classify_soniox(&e), ErrKind::Auth);
        // 403 khac van la khoa sai (BYOK khong doi).
        assert_eq!(classify_soniox(&rlt_soniox::classify(403, None, "")), ErrKind::Auth);
        assert_eq!(classify_soniox(&rlt_soniox::classify(401, None, "")), ErrKind::Auth);
    }

    #[test]
    fn soniox_errors_map_to_codes() {
        assert_eq!(
            classify_soniox(&SonioxError::Auth { code: 401 }),
            ErrKind::Auth
        );
        assert_eq!(
            classify_soniox(&SonioxError::Rejected {
                code: 400,
                message: "x".into()
            }),
            ErrKind::Rejected
        );
        assert_eq!(ErrKind::Rejected.code(), "rejected");
        assert_ne!(ErrKind::Rejected.code(), ErrKind::Auth.code());
        // Chi 401/403 la khoa sai; 400 va 4xx khac la tu choi, kem ly do tu Soniox.
        for c in [401u16, 403] {
            assert_eq!(
                classify_soniox(&rlt_soniox::classify(c, None, "")),
                ErrKind::Auth
            );
        }
        for c in [400u16, 404, 422] {
            assert_eq!(
                classify_soniox(&rlt_soniox::classify(c, None, "x")),
                ErrKind::Rejected,
                "{c}"
            );
        }
        let e = SonioxError::Rejected {
            code: 400,
            message: "Invalid language hint.".into(),
        };
        assert_eq!(
            rejected_detail(&e).as_deref(),
            Some("Invalid language hint. (400)")
        );
        assert_eq!(rejected_detail(&SonioxError::Auth { code: 401 }), None);
        let long = SonioxError::Rejected {
            code: 400,
            message: "x".repeat(500),
        };
        assert!(rejected_detail(&long).unwrap().chars().count() <= 206);
        let empty = SonioxError::Rejected {
            code: 400,
            message: "".into(),
        };
        assert_eq!(rejected_detail(&empty).as_deref(), Some("HTTP 400"));
        assert_eq!(
            classify_soniox(&SonioxError::QuotaExhausted {
                error_type: "x".into()
            }),
            ErrKind::Quota
        );
        assert_eq!(classify_soniox(&SonioxError::Timeout), ErrKind::Timeout);
        assert_eq!(
            classify_soniox(&SonioxError::Network("x".into())),
            ErrKind::Network
        );
        // Network mang ly do ky thuat, da che chuoi dai giong khoa.
        let n = SonioxError::Network("connect/tls_cert: invalid peer certificate: UnknownIssuer sk_live_0123456789abcdefghij".into());
        let d = rejected_detail(&n).unwrap();
        assert!(
            d.starts_with("connect/tls_cert: invalid peer certificate: UnknownIssuer"),
            "{d}"
        );
        assert!(!d.contains("0123456789abcdefghij"), "{d}");
    }

    #[test]
    fn scrub_log_masks_short_bearer_and_authorization() {
        let r = scrub_log("send failed Authorization: Bearer abc123 code 401");
        assert!(!r.contains("abc123"), "{r}");
        let r = scrub_log("header authorization=tok-9 x");
        assert!(!r.contains("tok-9"), "{r}");
        let r = scrub_log("HTTP bearer SHORTSECRET end");
        assert!(!r.contains("SHORTSECRET") && r.contains("end"), "{r}");
        assert!(scrub_log("Bearer abc").contains("[che]"));
    }

    #[test]
    fn audio_start_codes_are_specific() {
        assert_eq!(
            audio_start_code(&AudioError::Device("permission: x".into())),
            "permission_screen"
        );
        assert_eq!(
            audio_start_code(&AudioError::Device("khong co micro mac dinh".into())),
            "no_mic"
        );
        // Thong diep THAT do tren Mac mini khong co micro (docs/phien-chet-som-bao-cao.md muc 1).
        let real = "khong co micro mac dinh dung duoc: An error unknown to the coreaudio-rs API occurred, OSStatus: 560947818";
        assert_eq!(audio_start_code(&AudioError::Device(real.into())), "no_mic");
        assert_eq!(
            audio_start_code(&AudioError::Unsupported("x".into())),
            "audio_unsupported"
        );
    }

    #[test]
    fn scrub_log_masks_key_like_tokens() {
        let r = scrub_log("auth failed key=abcd1234abcd1234abcd1234abcd1234 status 401");
        assert!(!r.contains("abcd1234abcd"), "{r}");
        assert!(r.contains("[che]") && r.contains("status 401"));
    }

    #[test]
    fn uuid_is_36_chars_v4() {
        let a = new_uuid();
        let b = new_uuid();
        assert_eq!(a.len(), 36);
        assert_eq!(a.as_bytes()[14], b'4');
        assert_ne!(a, b);
    }
}
