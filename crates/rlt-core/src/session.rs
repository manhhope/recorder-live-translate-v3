//! Điều phối một phiên ghi: nguồn âm -> Soniox -> SegmentTracker (bên trong rlt-soniox) -> rlt-store,
//! và phát [`CoreEvent`] cho lớp Tauri qua kênh. Mỗi đoạn hoàn chỉnh là MỘT hàng `caption_lines`
//! (AC-55.1); việc gộp thành dòng hiển thị làm lúc đọc bằng `TranscriptLineMerger`.

use std::collections::HashMap;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rlt_segment::CompletedSegment;
use rlt_soniox::{run_session_from, Auth, Event, SessionSettings, SonioxError, StreamStart};
use rlt_store::{NewCaptionLine, NewSession, NewSessionSpeaker, Store, StoreError};
use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::JoinHandle;
use tokio::time::{timeout_at, Instant};

use crate::audio::{AudioError, AudioMessage, AudioSource, AudioSourceKind, DeviceEvent};
use crate::mix::ActivityLog;
use crate::state::{InvalidTransition, SessionState, Transition};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreError {
    Store(String),
    Soniox(SonioxError),
    Audio(AudioError),
    Transition(InvalidTransition),
    /// Phiên đã kết thúc, lệnh không còn nơi nhận.
    Closed,
    /// CSDL còn một phiên cũ ở trạng thái `recording` (app chết giữa phiên) nên không mở thêm phiên mới.
    RecordingExists,
    /// Không nguồn âm nào đang bật (Micro và Âm thanh hệ thống đều tắt) nên không thể tiếp tục ghi.
    NoSource,
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Store(m) => write!(f, "loi luu tru: {m}"),
            Self::Soniox(e) => write!(f, "loi Soniox: {e}"),
            Self::Audio(e) => write!(f, "{e}"),
            Self::Transition(e) => write!(f, "{e}"),
            Self::Closed => write!(f, "phien da ket thuc"),
            Self::RecordingExists => write!(f, "{}", StoreError::RecordingExists),
            Self::NoSource => write!(f, "khong nguon am nao dang bat"),
        }
    }
}

impl std::error::Error for CoreError {}

impl From<StoreError> for CoreError {
    fn from(e: StoreError) -> Self {
        match e {
            StoreError::RecordingExists => Self::RecordingExists,
            other => Self::Store(other.to_string()),
        }
    }
}

impl From<AudioError> for CoreError {
    fn from(e: AudioError) -> Self {
        Self::Audio(e)
    }
}

impl From<InvalidTransition> for CoreError {
    fn from(e: InvalidTransition) -> Self {
        Self::Transition(e)
    }
}

/// Dòng đã ghi vào store, gửi cho giao diện.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredLine {
    pub caption_line_id: i64,
    pub seq: i64,
    /// `mic` hoặc `system`: nguồn của dòng (bước gộp dòng hiển thị chỉ nối các dòng cùng nguồn).
    pub source: &'static str,
    pub offset_ms: i64,
    pub end_offset_ms: Option<i64>,
    pub source_lang: String,
    pub source_text: String,
    pub translated_text: Option<String>,
    /// Khoá người nói (ADR-20), `None` khi phiên không bật nhãn hoặc câu không có nhãn.
    pub speaker_key: Option<String>,
    /// Cờ "đoán" của nhãn (N-3): các bit `rlt_store::SPEAKER_GUESS_*`, 0 khi chắc hoặc không có nhãn.
    pub speaker_guess: u8,
}

/// Người nói mới xuất hiện trong phiên (ADR-20). Phát TRƯỚC `Line` đầu tiên mang khoá này.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpeakerInfo {
    /// `{stream_tag}:{stream_epoch}:{soniox_label}`, vd `mix:0:1`. KHÔNG dùng `source` của dòng.
    pub speaker_key: String,
    /// `mic`, `system` hoặc `mix` (chế độ trộn).
    pub stream_tag: String,
    pub stream_epoch: i64,
    pub soniox_label: String,
    /// Thứ tự xuất hiện đầu tiên trong phiên, từ 1.
    pub ordinal: i64,
}

/// Chữ đang nói dở (token non-final), chưa ghi vào store. Mỗi lần là bản thay thế đầy đủ của chữ tạm trước.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartialLine {
    /// `mic` hoặc `system` (chế độ trộn: nguồn nói nhiều nhất tới lúc này).
    pub source: &'static str,
    pub offset_ms: i64,
    pub source_lang: String,
    pub source_text: String,
    pub translated_text: Option<String>,
}

/// Sự kiện phát ra kênh cho lớp Tauri.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreEvent {
    StateChanged(SessionState),
    Line(StoredLine),
    /// Người nói mới (chỉ khi phiên bật nhãn); đến trước `Line` đầu tiên của người đó.
    SpeakerSeen(SpeakerInfo),
    /// Chữ tạm; `None` = xoá chữ tạm (câu đã chốt hoặc hết phiên). Đến sau `Line` của cùng lô token.
    Partial(Option<PartialLine>),
    /// Lỗi tạm (vd 408, mất mạng): Soniox sẽ nối lại sau `delay`; phiên vẫn ghi.
    Reconnecting {
        error: SonioxError,
        failures: u32,
        delay: Duration,
    },
    Device(DeviceEvent),
    /// Q-M2: luồng Soniox mới nối lại và đang gửi bù `replay_ms` âm thanh giữ lại lúc mất luồng; `lost_ms` > 0 là phần
    /// cũ nhất đã mất vì bộ đệm đầy (khoảng trống phụ đề).
    CatchupStarted { replay_ms: i64, lost_ms: i64 },
    /// Soniox báo thuật ngữ quá dài; phiên được nối lại với `percent_kept`% danh sách (AC-N7.9.4).
    ContextReduced {
        percent_kept: u8,
        terms_kept: usize,
    },
    /// Lỗi không thể thử lại (hết quota, sai khoá...): phiên bị cắt (status `interrupted`).
    Failed(CoreError),
    /// Hết quota Soniox giữa phiên: từ đây không còn dịch, nhưng âm thanh vẫn được ghi vào file WAV cục bộ
    /// (đường dẫn tuyệt đối) và phiên chạy tiếp tới khi bấm Dừng (US-56).
    TranslationLost {
        local_audio_path: String,
    },
    /// Bấm Tiếp tục nhưng không mở được luồng Soniox mới (vd không xin được khoá tạm, mất mạng): phiên GIỮ trạng thái
    /// Tạm dừng, không có luồng nào mở, người dùng bấm Tiếp tục lại được. Không bao giờ im lặng.
    ResumeFailed(SonioxError),
    /// Một đoạn không ghi được vào store; phiên vẫn chạy.
    StoreError(String),
    /// Phiên đóng. `drained` = false khi hết hạn chờ drain mà Soniox chưa báo finished.
    Stopped {
        lines: i64,
        duration_ms: i64,
        drained: bool,
    },
}

/// Kết quả của việc xin khoá cho một luồng Soniox mới.
pub type AuthFuture = Pin<Box<dyn Future<Output = Result<Auth, SonioxError>> + Send>>;

/// Nguồn khoá cho luồng Soniox MỚI mở khi Tiếp tục sau Tạm dừng. Chế độ tài khoản: mỗi lần gọi xin một khoá tạm mới
/// (khoá tạm của luồng cũ có thể đã hết hạn). BYOK: không cần (`None` = dùng lại `SessionConfig::auth`).
pub type AuthProvider = Arc<dyn Fn() -> AuthFuture + Send + Sync>;

#[derive(Clone)]
pub struct SessionConfig {
    /// UUID v4 36 ký tự (schema ràng buộc).
    pub session_id: String,
    pub title: String,
    pub target_lang: String,
    /// `[]` = Tự nhận.
    pub listen_langs: Vec<String>,
    pub source_kind: AudioSourceKind,
    /// Ghi đè `audio_source_mode` (vd `mixed` khi nguồn là mixer hệ thống + micro).
    pub audio_mode: Option<&'static str>,
    pub soniox: SessionSettings,
    pub auth: Auth,
    /// Chế độ trộn: nhật ký hoạt động của hai nguồn để gán `mic`/`system` cho từng dòng.
    pub activity: Option<Arc<ActivityLog>>,
    /// Hạn chờ Soniox `finished` sau khi bấm Dừng.
    pub drain_timeout: Duration,
    /// Thư mục ghi âm cục bộ khi hết quota (`<dir>/audio-local.wav`). `None` = hết quota thì cắt phiên như lỗi khác.
    pub local_audio_dir: Option<std::path::PathBuf>,
    /// Ảnh chụp cài đặt "nhãn người nói" lúc mở phiên (ADR-20). Mặc định tắt. Bật thì phiên ghi `speaker_key`;
    /// bên gọi phải bật thêm `soniox.speaker_diarization` thì Soniox mới gửi nhãn.
    pub speaker_labels: bool,
    /// Xin khoá cho luồng mới khi Tiếp tục. `None` = BYOK, dùng lại `auth`.
    pub resume_auth: Option<AuthProvider>,
    /// Nguồn nào đang bật lúc mở phiên. `None` = chỉ nguồn của `source_kind`. Công tắc giữa phiên đổi tập này.
    pub initial_sources: Option<SourceMask>,
}

/// Micro và Âm thanh hệ thống: nguồn nào đang bật.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SourceMask {
    pub mic: bool,
    pub system: bool,
}

impl SourceMask {
    pub fn get(&self, kind: AudioSourceKind) -> bool {
        match kind {
            AudioSourceKind::Microphone => self.mic,
            AudioSourceKind::System => self.system,
        }
    }

    fn set(&mut self, kind: AudioSourceKind, on: bool) {
        match kind {
            AudioSourceKind::Microphone => self.mic = on,
            AudioSourceKind::System => self.system = on,
        }
    }

    pub fn any(&self) -> bool {
        self.mic || self.system
    }

    /// Chỉ nguồn `kind` bật (phiên một nguồn mặc định).
    pub fn only(kind: AudioSourceKind) -> Self {
        let mut m = Self::default();
        m.set(kind, true);
        m
    }
}

impl SessionConfig {
    pub fn new(
        session_id: impl Into<String>,
        title: impl Into<String>,
        target_lang: impl Into<String>,
        soniox: SessionSettings,
        auth: Auth,
    ) -> Self {
        Self {
            session_id: session_id.into(),
            title: title.into(),
            target_lang: target_lang.into(),
            listen_langs: Vec::new(),
            source_kind: AudioSourceKind::Microphone,
            audio_mode: None,
            soniox,
            auth,
            activity: None,
            drain_timeout: Duration::from_secs(3),
            local_audio_dir: None,
            speaker_labels: false,
            resume_auth: None,
            initial_sources: None,
        }
    }
}

/// Các khoảng tạm dừng, để đổi mốc audio (không tính lúc tạm dừng) sang mốc phiên (tính cả lúc tạm dừng).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PauseLedger {
    /// (mốc audio lúc tạm dừng, độ dài khoảng tạm dừng), cả hai bằng ms.
    pauses: Vec<(i64, i64)>,
}

impl PauseLedger {
    pub fn add(&mut self, audio_ms: i64, duration_ms: i64) {
        self.pauses.push((audio_ms, duration_ms.max(0)));
    }

    pub fn to_session_ms(&self, audio_ms: i64) -> i64 {
        audio_ms
            + self
                .pauses
                .iter()
                .filter(|(at, _)| *at <= audio_ms)
                .map(|(_, d)| d)
                .sum::<i64>()
    }
}

enum Command {
    Pause,
    Resume,
    Stop,
    /// Bật/tắt một nguồn giữa phiên; kết quả thật (mở được thiết bị hay không) trả qua `reply`.
    SetSource {
        kind: AudioSourceKind,
        on: bool,
        reply: oneshot::Sender<Result<(), CoreError>>,
    },
}

/// Tay cầm điều khiển một phiên đang chạy.
pub struct SessionHandle {
    cmd: mpsc::Sender<Command>,
    state: watch::Receiver<SessionState>,
    task: JoinHandle<()>,
    /// Đã gửi lệnh Dừng: từ đó mọi lệnh khác bị từ chối ngay, không đợi tác vụ nền đổi trạng thái.
    stop_sent: AtomicBool,
    /// Nguồn đang bật; tác vụ nền cập nhật sau mỗi lần đổi thành công.
    sources: Arc<Mutex<SourceMask>>,
}

impl SessionHandle {
    pub fn state(&self) -> SessionState {
        *self.state.borrow()
    }

    fn send(&self, t: Transition, c: Command) -> Result<(), CoreError> {
        if self.stop_sent.load(Ordering::SeqCst) {
            return Err(InvalidTransition {
                from: SessionState::Stopping,
                transition: t,
            }
            .into());
        }
        self.state().apply(t)?;
        if matches!(c, Command::Stop) {
            self.stop_sent.store(true, Ordering::SeqCst);
        }
        self.cmd.try_send(c).map_err(|_| CoreError::Closed)
    }

    pub fn pause(&self) -> Result<(), CoreError> {
        self.send(Transition::Pause, Command::Pause)
    }

    pub fn resume(&self) -> Result<(), CoreError> {
        // Không nguồn nào bật thì không có gì để ghi: nói rõ thay vì mở luồng Soniox trống.
        if self.state() == SessionState::Paused && !self.sources().any() {
            return Err(CoreError::NoSource);
        }
        self.send(Transition::Resume, Command::Resume)
    }

    /// Nguồn đang bật.
    pub fn sources(&self) -> SourceMask {
        *self.sources.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Gửi lệnh bật/tắt một nguồn giữa phiên và trả bộ nhận kết quả. Không `await` ở đây để bên gọi nhả khoá của mình
    /// trước khi chờ tác vụ nền mở/đóng thiết bị.
    pub fn set_source_begin(
        &self,
        kind: AudioSourceKind,
        on: bool,
    ) -> Result<oneshot::Receiver<Result<(), CoreError>>, CoreError> {
        if self.stop_sent.load(Ordering::SeqCst) {
            return Err(CoreError::Closed);
        }
        let (reply, rx) = oneshot::channel();
        self.cmd
            .try_send(Command::SetSource { kind, on, reply })
            .map_err(|_| CoreError::Closed)?;
        Ok(rx)
    }

    /// Yêu cầu dừng; trả ngay. Kết quả drain báo qua [`CoreEvent::Stopped`].
    pub fn stop(&self) -> Result<(), CoreError> {
        self.send(Transition::Stop, Command::Stop)
    }

    /// Chờ tác vụ nền kết thúc (sau `Stopped` hoặc `Failed`).
    pub async fn join(self) {
        let _ = self.task.await;
    }
}

/// ISO 8601 UTC mili giây từ đồng hồ hệ thống (không cần chrono).
pub fn iso_now() -> String {
    let d = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let secs = d.as_secs() as i64;
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Thuật toán civil_from_days (Howard Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60,
        d.subsec_millis()
    )
}

fn audio_mode(kind: AudioSourceKind) -> &'static str {
    match kind {
        AudioSourceKind::Microphone => "mic_only",
        AudioSourceKind::System => "system_only",
    }
}

fn line_source(kind: AudioSourceKind) -> &'static str {
    match kind {
        AudioSourceKind::Microphone => "mic",
        AudioSourceKind::System => "system",
    }
}

type SharedStore = Arc<Mutex<Store>>;

/// Mở phiên: tạo hàng `sessions`, bật nguồn âm, chạy Soniox, rồi giao cho tác vụ điều phối.
/// Lỗi mở nguồn: phiên được ghi `interrupted` và trả lỗi (không có sự kiện nào).
pub async fn start_session(
    cfg: SessionConfig,
    mut source: Box<dyn AudioSource>,
    store: SharedStore,
    events: mpsc::Sender<CoreEvent>,
) -> Result<SessionHandle, CoreError> {
    let state = SessionState::Idle.apply(Transition::Start)?;
    let started_at = iso_now();
    {
        let mut ns = NewSession::new(&cfg.session_id, &cfg.title, &started_at, &cfg.target_lang);
        ns.listen_langs = format!(
            "[{}]",
            cfg.listen_langs
                .iter()
                .map(|l| format!("\"{}\"", l.replace('"', "")))
                .collect::<Vec<_>>()
                .join(",")
        );
        ns.audio_source_mode = cfg.audio_mode.unwrap_or(audio_mode(cfg.source_kind)).into();
        ns.speaker_labels = cfg.speaker_labels;
        store
            .lock()
            .map_err(|_| CoreError::Store("khoa bi hong".into()))?
            .create_session(&ns)?;
    }

    let (sink, audio_rx) = mpsc::unbounded_channel();
    if let Err(e) = source.start(sink) {
        if let Ok(s) = store.lock() {
            let _ = s.finish_session(&cfg.session_id, "interrupted", &iso_now(), 0);
        }
        return Err(e.into());
    }

    let (soniox_audio_tx, soniox_audio_rx) = mpsc::channel(32);
    let (soniox_ev_tx, soniox_ev_rx) = mpsc::channel(64);
    let soniox_task = tokio::spawn(run_session_from(
        cfg.soniox.clone(),
        cfg.auth.clone(),
        soniox_audio_rx,
        soniox_ev_tx,
        StreamStart::default(),
    ));

    let (cmd_tx, cmd_rx) = mpsc::channel(8);
    let (state_tx, state_rx) = watch::channel(state);
    let sources = Arc::new(Mutex::new(
        cfg.initial_sources
            .unwrap_or_else(|| SourceMask::only(cfg.source_kind)),
    ));
    let actor = Actor {
        sources: sources.clone(),
        paused_by_sources: false,
        cfg,
        store,
        events,
        source,
        audio_rx,
        soniox_audio_tx: Some(soniox_audio_tx),
        soniox_ev_rx,
        soniox_task,
        cmd_rx,
        state_tx,
        state,
        ledger: PauseLedger::default(),
        audio_ms: 0,
        pause_started: None,
        began: Instant::now(),
        seq: 0,
        lines: 0,
        last_offset: 0,
        speakers: HashMap::new(),
        local: None,
        translation_lost: false,
        soniox_open: true,
        closed_clean: true,
        cur_epoch: 0,
    };
    let task = tokio::spawn(actor.run());
    Ok(SessionHandle {
        cmd: cmd_tx,
        state: state_rx,
        task,
        stop_sent: AtomicBool::new(false),
        sources,
    })
}

struct Actor {
    cfg: SessionConfig,
    store: SharedStore,
    events: mpsc::Sender<CoreEvent>,
    source: Box<dyn AudioSource>,
    audio_rx: mpsc::UnboundedReceiver<AudioMessage>,
    soniox_audio_tx: Option<mpsc::Sender<Vec<u8>>>,
    soniox_ev_rx: mpsc::Receiver<Event>,
    soniox_task: JoinHandle<Result<(), SonioxError>>,
    cmd_rx: mpsc::Receiver<Command>,
    state_tx: watch::Sender<SessionState>,
    state: SessionState,
    ledger: PauseLedger,
    /// Tổng audio đã đẩy sang Soniox (ms), không tính lúc tạm dừng.
    audio_ms: i64,
    pause_started: Option<(Instant, i64)>,
    began: Instant,
    seq: i64,
    lines: i64,
    last_offset: i64,
    /// Khoá người nói đã ghi vào `session_speakers` -> ordinal. Số thứ tự kế tiếp = `len() + 1`.
    speakers: HashMap<String, i64>,
    /// Ghi âm cục bộ sau khi hết quota; `translation_lost` = Soniox đã đóng, không còn dịch.
    local: Option<crate::wav::WavWriter>,
    translation_lost: bool,
    /// Có luồng Soniox đang mở. `false` từ lúc Tạm dừng đóng luồng tới lúc Tiếp tục mở luồng mới: lúc đó không gửi
    /// gì lên Soniox (kể cả keepalive) nên không bị tính tiền.
    soniox_open: bool,
    /// Lần đóng luồng gần nhất (Tạm dừng) có nhận đủ `finished` trong hạn chờ không.
    closed_clean: bool,
    /// `stream_epoch` lớn nhất đã dùng hoặc đã thấy; luồng mới mở lúc Tiếp tục lấy `cur_epoch + 1`.
    cur_epoch: u32,
    /// Nguồn đang bật (bản chia sẻ với `SessionHandle`).
    sources: Arc<Mutex<SourceMask>>,
    /// Phiên đang Tạm dừng vì người dùng tắt nốt nguồn cuối (khác Tạm dừng bấm tay hay tạm dừng do đầy đĩa): bật lại một
    /// nguồn thì tự ghi tiếp trên luồng Soniox mới.
    paused_by_sources: bool,
}

enum Ending {
    Stopped { drained: bool },
    Failed(CoreError),
}

impl Actor {
    fn emit(&self, e: CoreEvent) -> impl std::future::Future<Output = ()> + Send + 'static {
        let tx = self.events.clone();
        async move {
            let _ = tx.send(e).await;
        }
    }

    async fn set_state(&mut self, t: Transition) {
        if let Ok(next) = self.state.apply(t) {
            self.state = next;
            let _ = self.state_tx.send(next);
            self.emit(CoreEvent::StateChanged(next)).await;
        }
    }

    async fn run(mut self) {
        self.emit(CoreEvent::StateChanged(SessionState::Recording))
            .await;
        let ending = self.main_loop().await;
        self.finish(ending).await;
    }

    async fn main_loop(&mut self) -> Ending {
        loop {
            tokio::select! {
                cmd = self.cmd_rx.recv() => match cmd {
                    Some(Command::Pause) if self.state == SessionState::Recording => self.do_pause().await,
                    Some(Command::Resume) if self.state == SessionState::Paused => {
                        match self.open_soniox_stream().await {
                            Ok(()) => {
                                self.paused_by_sources = false;
                                self.close_pause();
                                self.set_activity_paused(false);
                                self.set_state(Transition::Resume).await;
                            }
                            // Giữ nguyên Tạm dừng (chưa có luồng, chưa tính tiền); báo rõ cho người dùng bấm lại.
                            Err(e) => self.emit(CoreEvent::ResumeFailed(e)).await,
                        }
                    }
                    Some(Command::SetSource { kind, on, reply }) => {
                        let res = self.apply_source(kind, on).await;
                        let _ = reply.send(res);
                    }
                    Some(Command::Stop) => {
                        self.close_pause();
                        self.set_state(Transition::Stop).await;
                        return self.drain().await;
                    }
                    Some(_) => {}
                    // Tay cầm bị bỏ: coi như Dừng.
                    None => {
                        self.close_pause();
                        self.set_state(Transition::Stop).await;
                        return self.drain().await;
                    }
                },
                msg = self.audio_rx.recv() => match msg {
                    Some(AudioMessage::Frame(f)) => self.forward(f.to_le_bytes(), f.duration_ms()).await,
                    Some(AudioMessage::Event(e)) => self.emit(CoreEvent::Device(e)).await,
                    None => {} // nguồn tự đóng: chờ lệnh Dừng
                },
                ev = self.soniox_ev_rx.recv(), if !self.translation_lost && self.soniox_open => match ev {
                    Some(Event::Failed(SonioxError::QuotaExhausted { error_type })) => {
                        if !self.keep_recording_locally().await {
                            return Ending::Failed(CoreError::Soniox(SonioxError::QuotaExhausted { error_type }));
                        }
                    }
                    Some(Event::Failed(e)) => return Ending::Failed(CoreError::Soniox(e)),
                    Some(Event::Finished) | None => {
                        // Soniox kết thúc khi chưa có lệnh Dừng: không còn gì để ghi.
                        return Ending::Failed(CoreError::Soniox(SonioxError::Network(
                            "Soniox dong luong som".into(),
                        )));
                    }
                    Some(ev) => self.on_soniox_event(ev).await,
                },
            }
        }
    }

    /// Tạm dừng: đóng luồng Soniox (không tính tiền). Dùng chung cho nút Tạm dừng và việc tắt nốt nguồn cuối.
    async fn do_pause(&mut self) {
        // Khung đã xếp hàng trước lệnh vẫn thuộc về trước lúc tạm dừng: đẩy nốt rồi mới đóng luồng.
        self.flush_queued_audio().await;
        self.set_activity_paused(true);
        self.pause_started = Some((Instant::now(), self.audio_ms));
        self.set_state(Transition::Pause).await;
        self.close_soniox_stream().await;
    }

    /// Công tắc Micro / Âm thanh hệ thống giữa phiên: bật = mở thiết bị và đưa khung vào luồng; tắt = ngừng thu và ngừng
    /// gửi. Tắt nốt nguồn cuối = quy tắc Tạm dừng. Bật lại một nguồn sau đó = mở luồng Soniox MỚI và ghi tiếp. Lỗi (thiếu
    /// quyền, không mở được thiết bị) trả nguyên cho bên gọi và không đổi gì.
    async fn apply_source(&mut self, kind: AudioSourceKind, on: bool) -> Result<(), CoreError> {
        if !matches!(self.state, SessionState::Recording | SessionState::Paused) {
            return Err(CoreError::Closed);
        }
        let before = *self.sources.lock().unwrap_or_else(|e| e.into_inner());
        if before.get(kind) == on {
            return Ok(());
        }
        // Khung đã xếp hàng trước công tắc vẫn thuộc về trước lúc đổi.
        if self.state == SessionState::Recording {
            self.flush_queued_audio().await;
        }
        self.source.set_enabled(kind, on)?;
        let mut after = before;
        after.set(kind, on);
        *self.sources.lock().unwrap_or_else(|e| e.into_inner()) = after;

        if self.state == SessionState::Recording && !after.any() {
            self.paused_by_sources = true;
            self.do_pause().await;
        } else if self.state == SessionState::Paused && self.paused_by_sources && on {
            if let Err(e) = self.open_soniox_stream().await {
                // Không mở được luồng mới: trả nguồn về trạng thái cũ, vẫn Tạm dừng, báo rõ.
                let _ = self.source.set_enabled(kind, false);
                *self.sources.lock().unwrap_or_else(|e| e.into_inner()) = before;
                self.emit(CoreEvent::ResumeFailed(e.clone())).await;
                return Err(CoreError::Soniox(e));
            }
            // Khung thu trong lúc xin khoá/mở luồng thuộc về lúc còn tạm dừng: bỏ.
            while let Ok(msg) = self.audio_rx.try_recv() {
                if let AudioMessage::Event(e) = msg {
                    self.emit(CoreEvent::Device(e)).await;
                }
            }
            self.paused_by_sources = false;
            self.close_pause();
            self.set_activity_paused(false);
            self.set_state(Transition::Resume).await;
        }
        Ok(())
    }

    fn set_activity_paused(&self, paused: bool) {
        if let Some(a) = &self.cfg.activity {
            a.set_paused(paused);
        }
    }

    /// Nguồn của dòng: ở chế độ trộn là nguồn nói nhiều nhất trong khoảng của đoạn, không có dữ liệu
    /// thì dùng nguồn mặc định của phiên.
    fn source_for(&self, offset_ms: Option<i64>, seg: &CompletedSegment) -> &'static str {
        self.source_for_range(offset_ms, seg.stream_start_ms, seg.stream_end_ms)
    }

    fn source_for_range(
        &self,
        offset_ms: Option<i64>,
        start_ms: Option<i64>,
        end_ms: Option<i64>,
    ) -> &'static str {
        let default = line_source(self.cfg.source_kind);
        let (Some(log), Some(start)) = (&self.cfg.activity, offset_ms) else {
            return default;
        };
        let dur = match (start_ms, end_ms) {
            (Some(s), Some(e)) if e > s => e - s,
            _ => 1,
        };
        log.dominant(start, start + dur)
            .map(|s| s.as_str())
            .unwrap_or(default)
    }

    fn close_pause(&mut self) {
        if let Some((at, audio_ms)) = self.pause_started.take() {
            self.ledger.add(audio_ms, at.elapsed().as_millis() as i64);
        }
    }

    async fn forward(&mut self, bytes: Vec<u8>, ms: i64) {
        if self.state != SessionState::Recording && self.state != SessionState::Stopping {
            return; // tạm dừng: bỏ khung (luồng Soniox đã đóng, không gửi gì)
        }
        if self.translation_lost {
            if let Some(w) = &mut self.local {
                if w.write(&bytes_to_samples(&bytes)).is_ok() {
                    self.audio_ms += ms;
                }
            }
            return;
        }
        if let Some(tx) = &self.soniox_audio_tx {
            if tx.send(bytes).await.is_ok() {
                self.audio_ms += ms;
            }
        }
    }

    /// Đẩy nốt khung còn trong hàng đợi nguồn âm sang Soniox (hoặc file cục bộ) trước khi đổi trạng thái.
    async fn flush_queued_audio(&mut self) {
        while let Ok(msg) = self.audio_rx.try_recv() {
            match msg {
                AudioMessage::Frame(f) => self.forward(f.to_le_bytes(), f.duration_ms()).await,
                AudioMessage::Event(e) => self.emit(CoreEvent::Device(e)).await,
            }
        }
    }

    /// Tạm dừng: đóng luồng Soniox CHỦ Ý. Đóng kênh audio làm `run_session` gửi khung TEXT rỗng (kết thúc luồng đúng giao
    /// thức), rồi ta rút nốt kết quả đang chờ cho tới `finished` hoặc hết hạn: đoạn đang nói dở được chốt và ghi, không
    /// mất câu cuối. Sau đó không còn luồng nào: không byte audio, không keepalive. Lỗi lúc đóng không làm chết phiên
    /// (luồng đằng nào cũng đóng; lỗi thật sẽ lộ ra khi Tiếp tục mở luồng mới).
    async fn close_soniox_stream(&mut self) {
        if self.translation_lost || !self.soniox_open {
            return;
        }
        self.soniox_audio_tx = None;
        let deadline = Instant::now() + self.cfg.drain_timeout;
        self.closed_clean = loop {
            match timeout_at(deadline, self.soniox_ev_rx.recv()).await {
                Err(_) => {
                    self.soniox_task.abort();
                    break false;
                }
                Ok(Some(Event::Finished)) | Ok(None) => break true,
                Ok(Some(Event::Failed(_))) => break false,
                Ok(Some(ev)) => self.on_soniox_event(ev).await,
            }
        };
        self.soniox_open = false;
        self.emit(CoreEvent::Partial(None)).await;
    }

    /// Tiếp tục: mở luồng Soniox MỚI (khoá tạm mới ở chế độ tài khoản, khoá BYOK dùng lại) với `stream_epoch` tăng
    /// một và mốc audio nối tiếp luồng cũ. Lỗi lấy khoá được trả về, không nuốt.
    async fn open_soniox_stream(&mut self) -> Result<(), SonioxError> {
        if self.translation_lost || self.soniox_open {
            return Ok(());
        }
        let auth = match &self.cfg.resume_auth {
            Some(provider) => provider().await?,
            None => self.cfg.auth.clone(),
        };
        let epoch = self.cur_epoch.saturating_add(1);
        let (audio_tx, audio_rx) = mpsc::channel(32);
        let (ev_tx, ev_rx) = mpsc::channel(64);
        self.soniox_task = tokio::spawn(run_session_from(
            self.cfg.soniox.clone(),
            auth,
            audio_rx,
            ev_tx,
            StreamStart {
                epoch,
                offset_ms: self.audio_ms,
            },
        ));
        self.soniox_audio_tx = Some(audio_tx);
        self.soniox_ev_rx = ev_rx;
        self.cur_epoch = epoch;
        self.soniox_open = true;
        Ok(())
    }

    /// Hết quota: mở file WAV, đóng luồng Soniox và ghi tiếp cục bộ. `false` = không mở được file (cắt phiên).
    async fn keep_recording_locally(&mut self) -> bool {
        let Some(dir) = self.cfg.local_audio_dir.clone() else {
            return false;
        };
        let path = dir.join("audio-local.wav");
        let Ok(w) = crate::wav::WavWriter::create(&path) else {
            return false;
        };
        self.local = Some(w);
        self.translation_lost = true;
        self.soniox_audio_tx = None;
        self.soniox_task.abort();
        self.emit(CoreEvent::Partial(None)).await;
        self.emit(CoreEvent::TranslationLost {
            local_audio_path: path.to_string_lossy().into_owned(),
        })
        .await;
        true
    }

    /// Dừng có drain: đóng nguồn, đẩy nốt khung còn trong hàng đợi, đóng luồng audio để Soniox gửi
    /// khung kết thúc, rồi nhận nốt đoạn cho tới `finished` hoặc hết hạn.
    async fn drain(&mut self) -> Ending {
        self.source.stop();
        while let Ok(msg) = self.audio_rx.try_recv() {
            if let AudioMessage::Frame(f) = msg {
                self.forward(f.to_le_bytes(), f.duration_ms()).await;
            }
        }
        if self.translation_lost {
            if let Some(w) = &mut self.local {
                let _ = w.finish();
            }
            return Ending::Stopped { drained: true };
        }
        if !self.soniox_open {
            // Đang tạm dừng: luồng đã đóng và rút hết lúc Pause, không còn gì để chờ và không gửi thêm gì.
            return Ending::Stopped {
                drained: self.closed_clean,
            };
        }
        self.soniox_audio_tx = None;
        let deadline = Instant::now() + self.cfg.drain_timeout;
        loop {
            match timeout_at(deadline, self.soniox_ev_rx.recv()).await {
                Err(_) => {
                    self.soniox_task.abort();
                    return Ending::Stopped { drained: false };
                }
                Ok(Some(Event::Finished)) | Ok(None) => return Ending::Stopped { drained: true },
                Ok(Some(Event::Failed(e))) => return Ending::Failed(CoreError::Soniox(e)),
                Ok(Some(ev)) => self.on_soniox_event(ev).await,
            }
        }
    }

    async fn on_soniox_event(&mut self, ev: Event) {
        match ev {
            Event::Segment {
                segment,
                offset_ms,
                stream_epoch,
            } => {
                self.cur_epoch = self.cur_epoch.max(stream_epoch);
                self.persist(segment, offset_ms, stream_epoch).await
            }
            Event::Partial { live, offset_ms } => self.partial(live, offset_ms).await,
            Event::Reconnecting {
                error,
                failures,
                delay,
            } => {
                self.emit(CoreEvent::Reconnecting {
                    error,
                    failures,
                    delay,
                })
                .await;
            }
            Event::ContextReduced {
                percent_kept,
                terms_kept,
            } => {
                self.emit(CoreEvent::ContextReduced {
                    percent_kept,
                    terms_kept,
                })
                .await;
            }
            Event::CatchupStarted { replay_ms, lost_ms } => {
                self.emit(CoreEvent::CatchupStarted { replay_ms, lost_ms })
                    .await;
            }
            Event::Connected { .. } | Event::Finished | Event::Failed(_) => {}
        }
    }

    /// Chữ tạm: không ghi store. Chữ rỗng sau khi cắt khoảng trắng coi như xoá. Bỏ khi đang tạm dừng.
    async fn partial(&mut self, live: Option<rlt_segment::LiveCaption>, offset_ms: Option<i64>) {
        let ev = live
            .filter(|l| !l.source.trim().is_empty() && self.state != SessionState::Paused)
            .map(|l| {
                let start = offset_ms
                    .map(|o| self.ledger.to_session_ms(o))
                    .unwrap_or(self.last_offset)
                    .max(0);
                PartialLine {
                    source: self.source_for_range(offset_ms, l.start_ms, l.end_ms),
                    offset_ms: start,
                    source_lang: l.lang.unwrap_or_else(|| "und".into()),
                    source_text: l.source.trim().to_string(),
                    translated_text: Some(l.translation.trim().to_string())
                        .filter(|t| !t.is_empty()),
                }
            });
        self.emit(CoreEvent::Partial(ev)).await;
    }

    async fn persist(&mut self, seg: CompletedSegment, offset_ms: Option<i64>, stream_epoch: u32) {
        let text = seg.source_text.trim().to_string();
        if text.is_empty() {
            return; // đoạn chỉ có chữ dịch: schema bắt speech phải có chữ gốc
        }
        let start = offset_ms
            .map(|o| self.ledger.to_session_ms(o))
            .unwrap_or(self.last_offset)
            .max(0);
        let end = match (seg.stream_start_ms, seg.stream_end_ms, offset_ms) {
            (Some(s), Some(e), Some(_)) if e >= s => Some(start + (e - s)),
            _ => None,
        };
        let lang = seg.source_lang.clone().unwrap_or_else(|| "und".into());
        let translated = Some(seg.translated_text.trim().to_string()).filter(|t| !t.is_empty());
        let seq = self.seq + 1;
        let source = self.source_for(offset_ms, &seg);
        let mut row = NewCaptionLine::speech(
            &self.cfg.session_id,
            seq,
            source,
            start,
            &lang,
            &text,
            translated.as_deref(),
            &self.cfg.target_lang,
        );
        row.end_offset_ms = end;
        let speaker_key = self.speaker_for(&seg, stream_epoch).await;
        let speaker_guess = if speaker_key.is_some() { seg.speaker_guess } else { 0 };
        if speaker_key.is_some() {
            row = row
                .with_speaker(speaker_key.clone(), speaker_spans_json(&seg))
                .with_guess(speaker_guess);
        }
        let res = self
            .store
            .lock()
            .map_err(|_| CoreError::Store("khoa bi hong".into()))
            .and_then(|s| s.insert_caption_line(&row).map_err(CoreError::from));
        match res {
            Ok(id) => {
                self.seq = seq;
                self.lines += 1;
                self.last_offset = start;
                self.emit(CoreEvent::Line(StoredLine {
                    caption_line_id: id,
                    seq,
                    source,
                    offset_ms: start,
                    end_offset_ms: end,
                    source_lang: lang,
                    source_text: text,
                    translated_text: translated,
                    speaker_key,
                    speaker_guess,
                }))
                .await;
            }
            Err(e) => self.emit(CoreEvent::StoreError(e.to_string())).await,
        }
    }

    /// Khoá người nói của câu (ADR-20): `{stream_tag}:{epoch}:{label}`. Khoá mới thì GHI `session_speakers` trước
    /// (trigger của schema đòi hàng này có trước dòng) rồi phát `SpeakerSeen`. Lỗi ghi: báo `StoreError` và dòng
    /// vẫn được lưu, chỉ không có người nói.
    async fn speaker_for(&mut self, seg: &CompletedSegment, stream_epoch: u32) -> Option<String> {
        if !self.cfg.speaker_labels {
            return None;
        }
        let label = seg.speaker_label.as_deref()?;
        let tag = if self.cfg.audio_mode == Some("mixed") {
            "mix"
        } else {
            line_source(self.cfg.source_kind)
        };
        let key = format!("{tag}:{stream_epoch}:{label}");
        if self.speakers.contains_key(&key) {
            return Some(key);
        }
        let ordinal = self.speakers.len() as i64 + 1;
        let new = NewSessionSpeaker {
            session_id: self.cfg.session_id.clone(),
            speaker_key: key.clone(),
            stream_tag: tag.into(),
            stream_epoch: i64::from(stream_epoch),
            soniox_label: label.into(),
            ordinal,
        };
        let res = self
            .store
            .lock()
            .map_err(|_| CoreError::Store("khoa bi hong".into()))
            .and_then(|s| s.insert_session_speaker(&new).map_err(CoreError::from));
        if let Err(e) = res {
            self.emit(CoreEvent::StoreError(e.to_string())).await;
            return None;
        }
        self.speakers.insert(key.clone(), ordinal);
        self.emit(CoreEvent::SpeakerSeen(SpeakerInfo {
            speaker_key: key.clone(),
            stream_tag: tag.into(),
            stream_epoch: i64::from(stream_epoch),
            soniox_label: label.into(),
            ordinal,
        }))
        .await;
        Some(key)
    }

    async fn finish(&mut self, ending: Ending) {
        self.source.stop();
        self.soniox_audio_tx = None;
        let duration_ms = self.began.elapsed().as_millis() as i64;
        let status = if matches!(ending, Ending::Stopped { .. }) {
            "stopped"
        } else {
            "interrupted"
        };
        if let Ok(s) = self.store.lock() {
            if let Err(e) = s.finish_session(&self.cfg.session_id, status, &iso_now(), duration_ms)
            {
                let _ = self.events.try_send(CoreEvent::StoreError(e.to_string()));
            }
        }
        match ending {
            Ending::Stopped { drained } => {
                self.set_state(Transition::Finish).await;
                self.emit(CoreEvent::Stopped {
                    lines: self.lines,
                    duration_ms,
                    drained,
                })
                .await;
            }
            Ending::Failed(e) => {
                self.soniox_task.abort();
                self.set_state(Transition::Finish).await;
                self.emit(CoreEvent::Failed(e)).await;
            }
        }
    }
}

/// Nhãn thô theo đoạn `[{"l":"1","s":0,"e":900,"c":14}]`, tối đa 2048 ký tự (CHECK của schema); dài hơn thì
/// không lưu thô (ADR-20 mục 2.4).
fn speaker_spans_json(seg: &CompletedSegment) -> Option<String> {
    if seg.speaker_spans.is_empty() {
        return None;
    }
    let v: Vec<serde_json::Value> = seg
        .speaker_spans
        .iter()
        .map(|s| serde_json::json!({ "l": s.label, "s": s.start_ms, "e": s.end_ms, "c": s.chars }))
        .collect();
    let json = serde_json::Value::Array(v).to_string();
    (json.chars().count() <= 2048).then_some(json)
}

fn bytes_to_samples(b: &[u8]) -> Vec<i16> {
    b.as_chunks::<2>()
        .0
        .iter()
        .map(|c| i16::from_le_bytes(*c))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pause_ledger_shifts_only_later_offsets() {
        let mut l = PauseLedger::default();
        l.add(1000, 300);
        l.add(2000, 200);
        assert_eq!(l.to_session_ms(500), 500);
        assert_eq!(l.to_session_ms(1000), 1300);
        assert_eq!(l.to_session_ms(1500), 1800);
        assert_eq!(l.to_session_ms(2000), 2500);
    }

    #[test]
    fn iso_now_has_schema_shape() {
        let s = iso_now();
        assert_eq!(s.len(), 24, "{s}");
        assert!(s.ends_with('Z') && s.as_bytes()[10] == b'T');
    }
}
