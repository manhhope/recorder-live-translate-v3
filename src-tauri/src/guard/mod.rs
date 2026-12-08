//! Chong quen tat phien (spec qt-v1), phan app: noi `rlt-guard` (may trang thai thuan, dong ho tiem vao) voi phien ghi.
//!
//! - Dong ho la epoch ms THAT, nen may ngu qua han chot thi dung ngay (AC-QT02.6) va `deadlineMs` gui cho giao dien
//!   la moc tuyet doi: giao dien tu tinh so giay con lai.
//! - Hoat dong (token) lay tu `UiEvent::Line` / `Partial`; muc am thanh tu `UiEvent::Level`. Khong dung mang, khong ten tien trinh.
//! - Thong bao he thong / khay / taskbar la KENH RIENG, khong tinh vao bo dem N-5 cua `meeting` va khong cuop tieu diem, khong am thanh.
//! - Bo may lease (`rlt_guard::lease`) chay trong `crate::lease_run` (che do tai khoan); o day chi con cong lop 2 (`gate`).
//! - Du lieu luu cuc bo la `guard.json` (thiet lap theo che do). Hong hoac thieu thi mac dinh 10 phut, khong bao gio "tat" (NF-QT9).

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use rlt_guard::{prefs, Action, Body, Guard, Mode, Prefs, Prompt, PromptKind, StopReason};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State, UserAttentionType};
use tauri_plugin_notification::NotificationExt;

type Res<T> = Result<T, String>;

const PREFS_FILE: &str = "guard.json";
/// Su kien toan cuc cho moi cua so (cua so chinh va cua so phu de).
pub const EVENT: &str = "guard://changed";
/// Muc am thanh coi la co tieng (cung nguong "talk" cua thanh muc trong giao dien).
const LEVEL_ABOVE: f32 = 0.03;
const TICK: Duration = Duration::from_millis(500);
const NOTICE_MS: u64 = 3_000;

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PromptView {
    pub kind: &'static str,
    pub body: &'static str,
    pub silent_min: u32,
    /// Epoch ms tuyet doi.
    pub deadline_ms: u64,
    pub total_sec: u64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EndView {
    pub reason: &'static str,
    pub minutes: u32,
    pub at_ms: u64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GuardView {
    pub mode: &'static str,
    pub after_min: Option<u32>,
    pub options: Vec<u32>,
    pub can_turn_off: bool,
    pub channel_on: bool,
    pub clamped: bool,
    pub prompt: Option<PromptView>,
    pub last_end: Option<EndView>,
    pub notice: Option<&'static str>,
}

struct Inner {
    guard: Guard,
    prefs: Prefs,
    mode: Mode,
    clamped: bool,
    last_end: Option<EndView>,
    notice: Option<&'static str>,
    /// Moi lan dat/xoa `notice` tang len de lan xoa tre khong xoa nham thong bao moi hon.
    notice_seq: u64,
}

pub struct GuardState {
    dir: PathBuf,
    inner: Mutex<Inner>,
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn load_prefs(path: &std::path::Path) -> Prefs {
    std::fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        .map(|v| Prefs::from_json(&v))
        .unwrap_or_default()
}

impl GuardState {
    pub fn load(dir: PathBuf) -> Self {
        let prefs = load_prefs(&dir.join(PREFS_FILE));
        let mode = Mode::Byok;
        let eff = prefs.effective(mode);
        GuardState {
            dir,
            inner: Mutex::new(Inner {
                guard: Guard::new(mode, eff.minutes),
                prefs,
                mode,
                clamped: eff.clamped,
                last_end: None,
                notice: None,
                notice_seq: 0,
            }),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn save(&self, p: &Prefs) {
        match serde_json::to_vec(&p.to_json()) {
            Ok(b) => {
                if let Err(e) =
                    crate::subtitle::settings::write_atomic(&self.dir.join(PREFS_FILE), &b)
                {
                    eprintln!("guard: khong luu duoc thiet lap: {e}");
                }
            }
            Err(e) => eprintln!("guard: khong ma hoa duoc thiet lap: {e}"),
        }
    }
}

fn st(app: &AppHandle) -> State<'_, GuardState> {
    app.state::<GuardState>()
}

/// Che do tai khoan khi da dang nhap va KHONG co khoa Soniox rieng; con lai la BYOK (tam thoi, A-QT-mode).
fn detect_mode(app: &AppHandle) -> Mode {
    let signed_in = app.state::<crate::account::AccountApp>().is_signed_in();
    let has_key = app.state::<crate::session::SessionState>().svc.has_key();
    if signed_in && !has_key {
        Mode::Account
    } else {
        Mode::Byok
    }
}

/// Cong lop 2 cho bo chay lease: co hoat dong trong 300 s qua thi `Go`, khong thi hoi nguoi dung (`Ask`).
pub fn gate(app: &AppHandle, now: u64, lease_end_ms: Option<u64>) -> rlt_guard::idle::RenewDecision {
    let (d, acts) = {
        let state = st(app);
        let mut i = state.lock();
        i.guard.renew_due(now, lease_end_ms)
    };
    apply(app, acts);
    d
}

/// Che do tai khoan (da dang nhap, khong co khoa Soniox rieng): phien phai co lease.
pub fn is_account_mode(app: &AppHandle) -> bool {
    detect_mode(app) == Mode::Account
}

fn kind_name(k: PromptKind) -> &'static str {
    match k {
        PromptKind::Idle => "idle",
        PromptKind::Renew => "renew",
    }
}

fn prompt_view(p: Prompt) -> PromptView {
    PromptView {
        kind: kind_name(p.kind),
        body: match p.body {
            Body::Silent => "silent",
            Body::Noise => "noise",
        },
        silent_min: p.silent_min,
        deadline_ms: p.deadline_ms,
        total_sec: p.total_ms / 1000,
    }
}

fn view_of(i: &Inner) -> GuardView {
    let eff = i.prefs.effective(i.mode);
    GuardView {
        mode: match i.mode {
            Mode::Byok => "byok",
            Mode::Account => "account",
        },
        after_min: eff.minutes,
        options: prefs::options(i.mode).to_vec(),
        can_turn_off: i.mode == Mode::Byok,
        channel_on: rlt_platform::notify_permission::notification_permission().can_notify(),
        clamped: i.clamped,
        prompt: i.guard.prompt().map(prompt_view),
        last_end: i.last_end.clone(),
        notice: i.notice,
    }
}

fn announce(app: &AppHandle, view: &GuardView) {
    let _ = app.emit(EVENT, view);
}

fn announce_now(app: &AppHandle) {
    let v = view_of(&st(app).lock());
    announce(app, &v);
}

/// Dong thong bao "da tu dong tiep tuc" sau 3 giay (AC-QT02.3). Chi xoa neu chua co thong bao moi hon.
fn clear_notice_later(app: &AppHandle, seq: u64) {
    let app = app.clone();
    let _ = std::thread::Builder::new()
        .name("rlt-guard-notice".into())
        .spawn(move || {
            std::thread::sleep(Duration::from_millis(NOTICE_MS));
            let view = {
                let state = st(&app);
                let mut i = state.lock();
                if i.notice_seq != seq || i.notice.is_none() {
                    return;
                }
                i.notice = None;
                view_of(&i)
            };
            announce(&app, &view);
        });
}

fn secs_left(deadline_ms: u64) -> u64 {
    deadline_ms.saturating_sub(now_ms()).div_ceil(1000)
}

fn notify(app: &AppHandle, title: String, body: String) {
    if !rlt_platform::notify_permission::notification_permission().can_notify() {
        return;
    }
    if app
        .notification()
        .builder()
        .title(title)
        .body(body)
        .show()
        .is_err()
    {
        crate::diag::log("guard", "notify_failed");
    }
}

fn attention(app: &AppHandle, on: bool) {
    if let Some(w) = app.get_webview_window("main") {
        // Informational: nhay icon taskbar/Dock, khong cuop tieu diem, khong am thanh he thong do ung dung phat.
        let _ = w.request_user_attention(if on {
            Some(UserAttentionType::Informational)
        } else {
            None
        });
    }
    crate::shell::refresh_tray_tooltip(app);
}

/// Tooltip khay khi co hop thoai dang cho (uu tien cao hon "dang ghi").
pub fn tray_tip(app: &AppHandle, loc: &str) -> Option<String> {
    let p = st(app).lock().guard.prompt()?;
    Some(
        crate::shell::tr(loc, "guard.tray.attention")
            .replace("{seconds}", &secs_left(p.deadline_ms).to_string()),
    )
}

/// Xu ly cac hanh dong Guard tra ve. KHONG giu khoa Guard o day (dung phien va thong bao di qua he thong).
fn apply(app: &AppHandle, actions: Vec<Action>) {
    if actions.is_empty() {
        return;
    }
    let loc = crate::shell::locale(app);
    let mut stop_session = false;
    for a in actions {
        match a {
            Action::PromptShown(p) => {
                let secs = secs_left(p.deadline_ms).to_string();
                notify(
                    app,
                    crate::shell::tr(&loc, "guard.notif.title"),
                    crate::shell::tr(&loc, "guard.notif.body").replace("{seconds}", &secs),
                );
                attention(app, true);
            }
            Action::PromptClosed { autoclosed } => {
                attention(app, false);
                if autoclosed {
                    let state = st(app);
                    let mut i = state.lock();
                    i.notice = Some("autoclosed");
                    i.notice_seq += 1;
                    let seq = i.notice_seq;
                    drop(i);
                    clear_notice_later(app, seq);
                }
            }
            Action::Stop { reason, minutes } => {
                {
                    let state = st(app);
                    let mut i = state.lock();
                    i.last_end = Some(EndView {
                        reason: match reason {
                            StopReason::Idle => "idle",
                            StopReason::RenewDeclined => "renew_declined",
                        },
                        minutes,
                        at_ms: now_ms(),
                    });
                }
                attention(app, false);
                notify(
                    app,
                    crate::shell::tr(&loc, "guard.prompt.title"),
                    crate::shell::tr(&loc, "guard.end.notif")
                        .replace("{minutes}", &minutes.to_string()),
                );
                crate::diag::log("guard", reason.wire());
                stop_session = true;
            }
            // Nguoi dung (hoac co hoat dong) xac nhan: bo chay lease di gia han.
            Action::RenewNow => crate::lease_run::answer(app, true),
        }
    }
    announce_now(app);
    if stop_session {
        // `SessionService::stop` tra ngay; ban chep drain xong den qua `UiEvent::Stopped` nhu khi nguoi dung bam Dung.
        let _ = app.state::<crate::session::SessionState>().svc.stop();
    }
}

// ---- Cau noi voi phien ghi ---------------------------------------------------------------------------------

/// Goi sau khi `session_start` thanh cong.
pub fn on_started(app: &AppHandle) {
    let mode = detect_mode(app);
    {
        let state = st(app);
        let mut i = state.lock();
        let now = now_ms();
        i.mode = mode;
        let eff = i.prefs.effective(mode);
        i.clamped = eff.clamped;
        i.last_end = None;
        i.notice = None;
        i.guard.set_mode(now, mode, eff.minutes);
        i.guard.start(now);
    }
    announce_now(app);
}

/// Goi voi MOI su kien giao dien cua phien (tu sink). Nhe: chi khoa ngan, khong I/O.
pub fn on_event(app: &AppHandle, e: &crate::session::service::UiEvent) {
    use crate::session::service::UiEvent;
    let now = now_ms();
    let acts = {
        let state = st(app);
        let mut i = state.lock();
        match e {
            UiEvent::Line { .. } | UiEvent::Partial { partial: Some(_) } => i.guard.on_token(now),
            UiEvent::Level { level } => {
                i.guard.on_level(now, *level > LEVEL_ABOVE);
                vec![]
            }
            UiEvent::State { state } => {
                match *state {
                    "paused" => i.guard.set_paused(now, true),
                    "recording" => i.guard.set_paused(now, false),
                    _ => {}
                }
                vec![]
            }
            UiEvent::Status { code, .. } => {
                // Mat luong (mang, het gio cho): dong ho im lang dung; co lai thi chay tiep (AC-QT01.9).
                let open = !matches!(code, Some("network" | "timeout"));
                i.guard.set_stream_open(now, open);
                vec![]
            }
            UiEvent::Stopped { .. } => {
                i.guard.stop();
                vec![]
            }
            _ => vec![],
        }
    };
    apply(app, acts);
    if matches!(e, UiEvent::Stopped { .. }) {
        // Phien da dung: xoa hop thoai con treo, tooltip ve trang thai thuong.
        attention(app, false);
        announce_now(app);
    }
}

/// Luong dem 0,5 giay: dua dong ho Guard (epoch ms) va xu ly hanh dong den han.
pub fn start(app: &AppHandle) {
    let app = app.clone();
    let _ = std::thread::Builder::new()
        .name("rlt-guard-tick".into())
        .spawn(move || {
            let mut n: u64 = 0;
            loop {
                n += 1;
                std::thread::sleep(TICK);
                let (acts, showing) = {
                    let state = st(&app);
                    let mut i = state.lock();
                    if !i.guard.is_recording() {
                        (vec![], false)
                    } else {
                        (i.guard.tick(now_ms()), i.guard.prompt().is_some())
                    }
                };
                apply(&app, acts);
                if showing {
                    // Tooltip khay dem nguoc theo moc tuyet doi.
                    crate::shell::refresh_tray_tooltip(&app);
                    // Cua so phu de khong duoc cap `guard_get` (chi cho lenh subtitle_*): phat lai moi 5 giay de popup mo giua luc dem nguoc van thay.
                    if n.is_multiple_of(10) {
                        announce_now(&app);
                    }
                }
            }
        });
}

// ---- Lenh (chi cua so main va cua so phu de doc; xem capabilities) -----------------------------------------------

#[tauri::command]
pub fn guard_get(app: AppHandle) -> GuardView {
    // Dang khong ghi thi cap nhat che do de thiet lap hien dung loai tai khoan hien tai.
    let mode = detect_mode(&app);
    let state = st(&app);
    let mut i = state.lock();
    if !i.guard.is_recording() && i.mode != mode {
        i.mode = mode;
        let eff = i.prefs.effective(mode);
        i.clamped = eff.clamped;
        i.guard.set_mode(now_ms(), mode, eff.minutes);
    }
    view_of(&i)
}

/// Loi: `guard_confirm_required` (tat ma chua xac nhan), `guard_not_allowed` (ngoai khoang cho phep cua che do).
#[tauri::command]
pub fn guard_set_after(
    app: AppHandle,
    minutes: Option<u32>,
    confirm_off: Option<bool>,
) -> Res<GuardView> {
    let view = {
        let state = st(&app);
        let mut i = state.lock();
        let mode = i.mode;
        i.prefs
            .set(mode, minutes, confirm_off.unwrap_or(false))
            .map_err(|e| e.code().to_string())?;
        let eff = i.prefs.effective(mode);
        i.clamped = eff.clamped;
        // Dang ghi: ap dung trong <= 5 giay va KHONG dat lai dong ho (AC-QT04.5).
        i.guard.set_after(now_ms(), eff.minutes);
        state.save(&i.prefs);
        view_of(&i)
    };
    announce(&app, &view);
    Ok(view)
}

#[tauri::command]
pub fn guard_answer(app: AppHandle, keep: bool) -> GuardView {
    let acts = st(&app).lock().guard.answer(now_ms(), keep);
    apply(&app, acts);
    let state = st(&app);
    let i = state.lock();
    view_of(&i)
}

#[tauri::command]
pub fn guard_dismiss_end(app: AppHandle) -> GuardView {
    let view = {
        let state = st(&app);
        let mut i = state.lock();
        i.last_end = None;
        view_of(&i)
    };
    announce(&app, &view);
    view
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompt_view_dung_dang_camel_case_cho_giao_dien() {
        let v = prompt_view(Prompt {
            kind: PromptKind::Idle,
            body: Body::Noise,
            silent_min: 10,
            deadline_ms: 1_700_000_060_000,
            total_ms: 60_000,
        });
        let j = serde_json::to_value(&v).unwrap();
        assert_eq!(j["kind"], "idle");
        assert_eq!(j["body"], "noise");
        assert_eq!(j["silentMin"], 10);
        assert_eq!(j["deadlineMs"], 1_700_000_060_000u64);
        assert_eq!(j["totalSec"], 60);
    }

    #[test]
    fn view_co_du_khoa_giao_dien_can() {
        let dir = std::env::temp_dir().join(format!("rlt-guard-{}", now_ms()));
        let s = GuardState::load(dir);
        let j = serde_json::to_value(view_of(&s.lock())).unwrap();
        for k in [
            "mode",
            "afterMin",
            "options",
            "canTurnOff",
            "channelOn",
            "clamped",
            "prompt",
            "lastEnd",
            "notice",
        ] {
            assert!(j.get(k).is_some(), "thieu khoa {k}");
        }
        assert_eq!(j["afterMin"], 10);
        assert_eq!(j["mode"], "byok");
    }

    #[test]
    fn thiet_lap_hong_thi_mac_dinh_10_phut_khong_phai_tat() {
        let dir = std::env::temp_dir().join(format!("rlt-guard-bad-{}", now_ms()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(PREFS_FILE), b"{ khong phai json").unwrap();
        let s = GuardState::load(dir);
        assert_eq!(view_of(&s.lock()).after_min, Some(10));
    }

    #[test]
    fn tat_ma_chua_xac_nhan_bi_tu_choi_va_luu_dung_gia_tri() {
        let dir = std::env::temp_dir().join(format!("rlt-guard-set-{}", now_ms()));
        std::fs::create_dir_all(&dir).unwrap();
        let s = GuardState::load(dir.clone());
        {
            let mut i = s.lock();
            assert_eq!(
                i.prefs.set(Mode::Byok, None, false).unwrap_err().code(),
                "guard_confirm_required"
            );
            i.prefs.set(Mode::Byok, Some(45), false).unwrap();
            s.save(&i.prefs);
        }
        let again = GuardState::load(dir);
        assert_eq!(view_of(&again.lock()).after_min, Some(45));
    }
}
