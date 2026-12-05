//! Cửa sổ Hỏi AI nổi (ADR-22 QĐ-1, QĐ-2): thay hẳn popup trong cửa sổ chính. Một cửa sổ Tauri riêng, nhãn `ask-ai`,
//! dựng sẵn (ẩn) lúc khởi động để phím tắt mở tức thì. Kiểu cửa sổ là `PanelKind::AskAi` (nhận bàn phím, KHÔNG kích
//! hoạt app trên macOS). Logic quyết định hiện/ẩn/lấy tiêu điểm ở `Decision` (thuần, có test); phần còn lại là keo nối Tauri
//! mà chỉ máy thật mới kiểm được (tiêu điểm bàn phím, phím bị app khác giữ, nhiều màn hình): xem docs/hoi-ai-noi-phim-tat.md.

use crate::subtitle::positions::{PositionBook, Profile};
use rlt_platform::panel_geometry::MonitorInfo;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, State, WebviewUrl,
    WebviewWindowBuilder, WindowEvent,
};

pub const LABEL: &str = "ask-ai";
/// Cửa sổ chính đổi phiên hỏi (hoặc yêu cầu tóm tắt) khi cửa sổ Hỏi AI đang mở.
pub const EV_TARGET: &str = "ask-ai://target";
/// Mỗi lần mở/lấy tiêu điểm: giao diện đưa con trỏ vào ô nhập.
pub const EV_FOCUS: &str = "ask-ai://focus";
const POS_FILE: &str = "ask_ai_positions.json";
const PREFS_FILE: &str = "ask_ai_window.json";
/// Cỡ nhận (logic): AC-71.5.
pub const MIN_SIZE: (f64, f64) = (320.0, 360.0);
pub const MAX_SIZE: (f64, f64) = (560.0, 720.0);

/// Việc phải làm khi bấm phím `ask_ai` (AC-71.2). Thuần để test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// Đang ẩn (hoặc chưa dựng): hiện và đưa con trỏ vào ô nhập.
    Show,
    /// Đang hiện và có tiêu điểm: ẩn, trả tiêu điểm cho cửa sổ trước đó.
    Hide,
    /// Đang hiện nhưng không có tiêu điểm: lấy tiêu điểm, không ẩn.
    Focus,
}

pub fn decide(visible: bool, focused: bool) -> Decision {
    match (visible, focused) {
        (false, _) => Decision::Show,
        (true, true) => Decision::Hide,
        (true, false) => Decision::Focus,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
struct Prefs {
    /// Cho phép cửa sổ này hiện trong ảnh chụp/chia sẻ màn hình. Mặc định TẮT (ẩn khỏi chụp), AC-71.6.
    #[serde(default)]
    share_screen: bool,
}

impl Prefs {
    fn load(path: &std::path::Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }
    fn save(&self, path: &std::path::Path) {
        let bytes = serde_json::to_vec_pretty(self).unwrap_or_default();
        if let Err(e) = crate::subtitle::settings::write_atomic(path, &bytes) {
            eprintln!("ask_ai: khong luu duoc thiet lap: {e}");
        }
    }
}

/// Phiên đang hỏi. `summary` = mở bằng nút Tóm tắt ở Phiên: cửa sổ chạy luồng tóm tắt MỘT lần rồi tự xoá cờ.
#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AskTarget {
    pub session_id: Option<String>,
    pub summary: bool,
    /// Tăng mỗi lần đặt; giao diện dùng để không xử lý hai lần cùng một yêu cầu (sự kiện + đọc lại).
    pub seq: u64,
}

pub struct AskAiState {
    dir: PathBuf,
    prefs: Mutex<Prefs>,
    book: Mutex<PositionBook>,
    target: Mutex<AskTarget>,
    seq: AtomicU64,
    /// Windows: cửa sổ giữ foreground trước khi ta hiện (0 = không có), trả lại khi ẩn (AC-72.1).
    prev_fg: AtomicUsize,
    /// Đang ẩn tạm vì lớp chọn vùng chụp (AC-71.8): chỉ hiện lại nếu trước đó đang hiện.
    hidden_for_capture: AtomicBool,
}

impl AskAiState {
    pub fn load(dir: PathBuf) -> Self {
        Self {
            prefs: Mutex::new(Prefs::load(&dir.join(PREFS_FILE))),
            book: Mutex::new(PositionBook::load(&dir.join(POS_FILE))),
            target: Mutex::new(AskTarget::default()),
            seq: AtomicU64::new(0),
            prev_fg: AtomicUsize::new(0),
            hidden_for_capture: AtomicBool::new(false),
            dir,
        }
    }
    fn hidden_from_capture(&self) -> bool {
        !self
            .prefs
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .share_screen
    }
}

fn st(app: &AppHandle) -> State<'_, AskAiState> {
    app.state::<AskAiState>()
}

// ---- cửa sổ -------------------------------------------------------------------------------------------------

/// Dựng cửa sổ (ẩn). Phải chạy trên luồng chính. Đã có thì trả lại cửa sổ đó.
fn ensure_window(app: &AppHandle) -> Result<tauri::WebviewWindow, String> {
    if let Some(w) = app.get_webview_window(LABEL) {
        return Ok(w);
    }
    let hidden = st(app).hidden_from_capture();
    let (w0, h0) = Profile::ASK_AI.size;
    let builder = crate::diag::instrument(WebviewWindowBuilder::new(
        app,
        LABEL,
        WebviewUrl::App("ask-ai.html".into()),
    ))
    .title("Ask AI")
    .inner_size(w0, h0)
    .min_inner_size(MIN_SIZE.0, MIN_SIZE.1)
    .max_inner_size(MAX_SIZE.0, MAX_SIZE.1)
    .decorations(false)
    .shadow(true)
    .resizable(true)
    .always_on_top(true)
    .skip_taskbar(true)
    .visible(false)
    .focused(false)
    .content_protected(hidden);
    let w = crate::diag::timed_build(LABEL, "ask-ai.html", || builder.build())
        .map_err(|e| e.to_string())?;
    apply_panel(&w, hidden);
    let handle = app.clone();
    w.on_window_event(move |ev| {
        if matches!(ev, WindowEvent::Moved(_) | WindowEvent::Resized(_)) {
            crate::crashlog::guard("ask_ai_window_event", || remember_position(&handle));
        }
    });
    Ok(w)
}

#[cfg(target_os = "macos")]
fn apply_panel(w: &tauri::WebviewWindow, hidden: bool) {
    if let Ok(ptr) = w.ns_window() {
        // SAFETY: con trỏ NSWindow do Tauri cấp, còn sống; đang ở luồng chính.
        if let Err(e) = unsafe {
            rlt_platform::panel::apply_hidden(ptr, rlt_platform::panel::PanelKind::AskAi, hidden)
        } {
            eprintln!("ask_ai: khong dung duoc NSPanel: {e:?}");
        }
    }
}

#[cfg(windows)]
fn apply_panel(w: &tauri::WebviewWindow, hidden: bool) {
    if let Ok(h) = w.hwnd() {
        // SAFETY: HWND do Tauri cấp, còn sống; luồng chính.
        if let Err(e) = unsafe {
            rlt_platform::panel::apply_hidden(h.0, rlt_platform::panel::PanelKind::AskAi, hidden)
        } {
            eprintln!("ask_ai: khong dat duoc co cua so: {e}");
        }
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
fn apply_panel(_w: &tauri::WebviewWindow, _hidden: bool) {}

/// Hiện cửa sổ và (nếu hệ điều hành cho) lấy bàn phím. `hidden` = ẩn khỏi chụp màn hình.
fn show_key(w: &tauri::WebviewWindow, hidden: bool) {
    #[cfg(target_os = "macos")]
    if let Ok(ptr) = w.ns_window() {
        // SAFETY: như `apply_panel`.
        let _ = unsafe {
            rlt_platform::panel::show_key_hidden(ptr, rlt_platform::panel::PanelKind::AskAi, hidden)
        };
        return;
    }
    #[cfg(windows)]
    {
        let _ = w.show();
        if let Ok(h) = w.hwnd() {
            // SAFETY: như `apply_panel`.
            let _ = unsafe {
                rlt_platform::panel::show_key_hidden(
                    h.0,
                    rlt_platform::panel::PanelKind::AskAi,
                    hidden,
                )
            };
        }
        let _ = w.set_focus();
        return;
    }
    #[allow(unreachable_code)]
    {
        let _ = hidden;
        let _ = w.show();
        let _ = w.set_focus();
    }
}

fn current_foreground() -> usize {
    #[cfg(windows)]
    {
        rlt_platform::panel::foreground_hwnd()
    }
    #[cfg(not(windows))]
    {
        0
    }
}

fn restore_foreground(app: &AppHandle) {
    let prev = st(app).prev_fg.swap(0, Ordering::SeqCst);
    #[cfg(windows)]
    if prev != 0 {
        let _ = rlt_platform::panel::activate_hwnd(prev);
    }
    #[cfg(not(windows))]
    let _ = prev;
}

/// Chỉ số (trong `monitors`) của màn đang có con trỏ; None nếu không xác định được.
fn cursor_monitor(app: &AppHandle, mons: &[MonitorInfo]) -> Option<usize> {
    let c = app.cursor_position().ok()?;
    let m = app.available_monitors().ok()?.into_iter().find(|m| {
        let (p, s) = (m.position(), m.size());
        c.x >= p.x as f64
            && c.x < p.x as f64 + s.width as f64
            && c.y >= p.y as f64
            && c.y < p.y as f64 + s.height as f64
    })?;
    let key = rlt_platform::panel_geometry::monitor_key(
        m.name().map(String::as_str),
        m.size().width,
        m.size().height,
        m.scale_factor(),
    );
    mons.iter().position(|x| x.key == key)
}

/// Đặt vị trí/cỡ khi mở: nơi đã nhớ; chưa nhớ thì góc dưới phải của màn có con trỏ (AC-71.7).
fn place(app: &AppHandle, w: &tauri::WebviewWindow) {
    let mons = crate::subtitle::monitors(app);
    let prefer = cursor_monitor(app, &mons);
    let Some((_, r)) = st(app)
        .book
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .resolve_with(&mons, &Profile::ASK_AI, prefer)
    else {
        return;
    };
    let (cw, ch) = (
        r.w.clamp(MIN_SIZE.0, MAX_SIZE.0),
        r.h.clamp(MIN_SIZE.1, MAX_SIZE.1),
    );
    let _ = w.set_size(LogicalSize::new(cw, ch));
    let _ = w.set_position(LogicalPosition::new(r.x, r.y));
}

fn remember_position(app: &AppHandle) {
    let Some(w) = app.get_webview_window(LABEL) else {
        return;
    };
    if !w.is_visible().unwrap_or(false) {
        return;
    }
    let Some(r) = crate::subtitle::current_rect(&w) else {
        return;
    };
    let s = st(app);
    let mons = crate::subtitle::monitors(app);
    let mut book = s.book.lock().unwrap_or_else(|e| e.into_inner());
    if book.record(&mons, &r) {
        let _ = book.save(&s.dir.join(POS_FILE));
    }
}

/// Dựng sẵn lúc khởi động (ẩn) để lần bấm phím đầu tiên không phải chờ WebView. Lỗi thì mở lần sau thử lại.
pub fn prewarm(app: &AppHandle) {
    let a = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Err(e) = ensure_window(&a) {
            eprintln!("ask_ai: khong dung san duoc cua so: {e}");
        }
    });
}

// ---- hiện / ẩn ----------------------------------------------------------------------------------------------

/// Hiện cửa sổ (trên luồng chính). Lỗi mở: hiện cửa sổ chính kèm thông báo, KHÔNG có popup dự phòng (ADR-22, AC-73.2).
fn show_now(app: &AppHandle) {
    let w = match ensure_window(app) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("ask_ai: khong mo duoc cua so: {e}");
            crate::shell::show_main(app);
            crate::shell::notice(app, "ask.err.open", Some(e));
            return;
        }
    };
    let s = st(app);
    if !w.is_visible().unwrap_or(false) {
        let fg = current_foreground();
        // Không nhớ chính cửa sổ này (đang foreground vì lý do nào đó).
        #[cfg(windows)]
        let own = w.hwnd().map(|h| h.0 as usize).unwrap_or(0);
        #[cfg(not(windows))]
        let own = 0usize;
        s.prev_fg
            .store(if fg == own { 0 } else { fg }, Ordering::SeqCst);
        place(app, &w);
    }
    show_key(&w, s.hidden_from_capture());
    let _ = app.emit_to(LABEL, EV_FOCUS, ());
}

fn hide_now(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(LABEL) {
        if w.is_visible().unwrap_or(false) {
            remember_position(app);
            let _ = w.hide();
        }
    }
    restore_foreground(app);
}

fn set_target(app: &AppHandle, session_id: Option<String>, summary: bool) {
    let s = st(app);
    let t = AskTarget {
        session_id,
        summary,
        seq: s.seq.fetch_add(1, Ordering::SeqCst) + 1,
    };
    *s.target.lock().unwrap_or_else(|e| e.into_inner()) = t.clone();
    let _ = app.emit_to(LABEL, EV_TARGET, t);
}

/// Phím tắt/nút tròn/tray: hiện, ẩn hoặc lấy tiêu điểm tuỳ trạng thái (AC-71.2).
pub fn toggle(app: &AppHandle) {
    let a = app.clone();
    let _ = app.run_on_main_thread(move || {
        let (visible, focused) = a
            .get_webview_window(LABEL)
            .map(|w| {
                (
                    w.is_visible().unwrap_or(false),
                    w.is_focused().unwrap_or(false),
                )
            })
            .unwrap_or((false, false));
        match decide(visible, focused) {
            Decision::Show | Decision::Focus => show_now(&a),
            Decision::Hide => hide_now(&a),
        }
    });
}

/// Mở (không bao giờ ẩn), kèm phiên muốn hỏi. `session_id` None = giữ phiên hiện có.
pub fn open(app: &AppHandle, session_id: Option<String>, summary: bool) {
    let a = app.clone();
    let _ = app.run_on_main_thread(move || {
        if session_id.is_some() || summary {
            set_target(&a, session_id, summary);
        }
        show_now(&a);
    });
}

pub fn hide(app: &AppHandle) {
    let a = app.clone();
    let _ = app.run_on_main_thread(move || hide_now(&a));
}

/// Chụp vùng (AC-71.8): ẩn cửa sổ trước khi mở lớp chọn, ghi nhớ nó đã hiện để trả lại sau.
pub fn suspend_for_capture(app: &AppHandle) {
    let visible = app
        .get_webview_window(LABEL)
        .and_then(|w| w.is_visible().ok())
        .unwrap_or(false);
    st(app).hidden_for_capture.store(visible, Ordering::SeqCst);
    if visible {
        let a = app.clone();
        let _ = app.run_on_main_thread(move || {
            if let Some(w) = a.get_webview_window(LABEL) {
                let _ = w.hide();
            }
        });
    }
}

/// Lớp chọn vùng đã đóng: hiện lại cửa sổ CHỈ nếu nó đang hiện trước khi chụp.
pub fn resume_after_capture(app: &AppHandle) {
    if st(app).hidden_for_capture.swap(false, Ordering::SeqCst) {
        let a = app.clone();
        let _ = app.run_on_main_thread(move || show_now(&a));
    }
}

/// Cửa sổ sắp bị huỷ (thoát app): trả lớp gốc trước, tránh KVO abort (docs/crash-mo-app-bao-cao.md).
pub fn release_panel(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    if let Some(w) = app.get_webview_window(LABEL) {
        if let Ok(ptr) = w.ns_window() {
            // SAFETY: luồng chính, cửa sổ còn sống.
            let _ = unsafe { rlt_platform::panel::restore_class(ptr) };
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = app;
}

// ---- lệnh Tauri ---------------------------------------------------------------------------------------------

/// `async` vì cùng lý do với `subtitle_open`: không dựng WebView2 ngay trong trận xử lý IPC.
#[tauri::command]
pub async fn ask_ai_toggle(app: AppHandle) {
    toggle(&app);
}

#[tauri::command]
pub async fn ask_ai_open(app: AppHandle, session_id: Option<String>, summary: Option<bool>) {
    open(&app, session_id, summary.unwrap_or(false));
}

#[tauri::command]
pub fn ask_ai_hide(app: AppHandle) {
    hide(&app);
}

/// Phiên đang hỏi. Cờ `summary` chỉ trả đúng MỘT lần (cửa sổ mới dựng đọc lại mà không chạy tóm tắt hai lần).
#[tauri::command]
pub fn ask_target(state: State<'_, AskAiState>) -> AskTarget {
    let mut t = state.target.lock().unwrap_or_else(|e| e.into_inner());
    let out = t.clone();
    t.summary = false;
    out
}

/// Thẻ "Chưa cấu hình" (AC-69.6) có nút mở Cài đặt: đưa cửa sổ chính lên và bảo nó nhảy tới mục "Dịch và AI".
/// Cửa sổ nổi không có quyền gọi `show`/`set_focus` hay tự phát sự kiện, nên đi qua đúng một lệnh hẹp này.
#[tauri::command]
pub fn ask_ai_open_settings(app: AppHandle) {
    crate::shell::show_main(&app);
    let _ = app.emit_to(
        "main",
        crate::shell::EV_DEEPLINK,
        serde_json::json!({ "action": "settings", "tab": "translate" }),
    );
}

/// Cửa sổ chính báo phiên nên hỏi (đang ghi, đang xem, mới nhất...). KHÔNG mở cửa sổ.
#[tauri::command]
pub fn ask_target_set(app: AppHandle, session_id: Option<String>) {
    let s = st(&app);
    let cur = s.target.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if cur.session_id == session_id {
        return;
    }
    set_target(&app, session_id, false);
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AskAiPrefs {
    pub share_screen: bool,
}

#[tauri::command]
pub fn ask_ai_prefs_get(state: State<'_, AskAiState>) -> AskAiPrefs {
    AskAiPrefs {
        share_screen: state
            .prefs
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .share_screen,
    }
}

/// Bật/tắt cho phép cửa sổ hiện trong ảnh chụp (AC-71.6). Áp ngay cả khi cửa sổ đang mở.
#[tauri::command]
pub fn ask_ai_prefs_set(app: AppHandle, share_screen: bool) -> AskAiPrefs {
    let s = st(&app);
    {
        let mut p = s.prefs.lock().unwrap_or_else(|e| e.into_inner());
        p.share_screen = share_screen;
        p.save(&s.dir.join(PREFS_FILE));
    }
    let a = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(w) = a.get_webview_window(LABEL) {
            let hidden = !share_screen;
            let _ = w.set_content_protected(hidden);
            apply_panel(&w, hidden);
        }
    });
    AskAiPrefs { share_screen }
}

/// "Đặt lại vị trí" (AC-71.7): quên vị trí đã nhớ; lần mở sau về góc dưới phải của màn có con trỏ.
#[tauri::command]
pub fn ask_ai_reset_position(app: AppHandle) {
    let s = st(&app);
    {
        let mut b = s.book.lock().unwrap_or_else(|e| e.into_inner());
        b.forget();
        let _ = b.save(&s.dir.join(POS_FILE));
    }
    let a = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(w) = a.get_webview_window(LABEL) {
            if w.is_visible().unwrap_or(false) {
                place(&a, &w);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotkey_decision_follows_ac_71_2() {
        assert_eq!(decide(false, false), Decision::Show);
        assert_eq!(
            decide(false, true),
            Decision::Show,
            "an roi thi co tieu diem cu cung khong tinh"
        );
        assert_eq!(decide(true, true), Decision::Hide);
        assert_eq!(decide(true, false), Decision::Focus);
    }

    #[test]
    fn size_limits_match_the_spec_and_the_default_fits_them() {
        let (w, h) = Profile::ASK_AI.size;
        assert_eq!((w, h), (390.0, 520.0));
        assert!((MIN_SIZE.0..=MAX_SIZE.0).contains(&w) && (MIN_SIZE.1..=MAX_SIZE.1).contains(&h));
        assert_eq!((MIN_SIZE, MAX_SIZE), ((320.0, 360.0), (560.0, 720.0)));
    }

    #[test]
    fn screen_share_is_off_by_default_and_prefs_roundtrip() {
        assert!(
            !Prefs::default().share_screen,
            "mac dinh an khoi chup man hinh"
        );
        let dir = std::env::temp_dir().join(format!("rlt-askai-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join(PREFS_FILE);
        assert_eq!(Prefs::load(&path), Prefs::default(), "chua co tep");
        Prefs { share_screen: true }.save(&path);
        assert!(Prefs::load(&path).share_screen);
        std::fs::write(&path, "rac").unwrap();
        assert_eq!(
            Prefs::load(&path),
            Prefs::default(),
            "tep hong -> mac dinh an"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn target_serializes_camel_case_for_the_window() {
        let v = serde_json::to_value(AskTarget {
            session_id: Some("s1".into()),
            summary: true,
            seq: 3,
        })
        .unwrap();
        assert_eq!(
            v,
            serde_json::json!({ "sessionId": "s1", "summary": true, "seq": 3 })
        );
    }
}
