//! N-5 G1: nhac ghi khi co cuoc hop Zoom hoac Teams (spec-n5-phat-hien-cuoc-hop.md).
//!
//! Module nay CHI NHAC. Khong co duong ma nao o day bat dau mot phien ghi (AC-N5-04.1): the trong app goi lai luong
//! `Bat dau` co san khi nguoi dung bam. Chi doc trang thai phien (`SessionState::svc.state()`), khong goi lenh nao cua phien.
//!
//! Bo phat hien chi ton tai khi cong tac BAT (mac dinh tat, AC-N5-01.1): tat thi luong tham do ket thuc trong <= 2 s.
//! Khong mang, khong telemetry, khong ghi ten tien trinh (AC-N5-08.1..08.3). Du lieu luu cuc bo la `meeting_prefs.json`.

use rlt_features::meeting::{
    active_apps, match_process, Alert, Detector, Invite, MeetingApp, MeetingPrefs, Params,
    Response, Sample,
};
use rlt_platform::meeting_signal::{RawSignal, SignalError};
use rlt_platform::notify_permission::{self, NotifPermission};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::menu::{CheckMenuItem, Menu, MenuItem};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

const PREFS_FILE: &str = "meeting_prefs.json";
/// Chu ky tham do (AC-N5-02.3: >= 2 s).
const POLL: Duration = Duration::from_secs(2);
/// Cho toi da bay nhieu giay hop thoai xin quyen thong bao cua he dieu hanh.
const PERMISSION_WAIT: Duration = Duration::from_secs(90);
/// Su kien gui cua so chinh moi khi trang thai doi (payload = `MeetingView`).
pub const EV_CHANGED: &str = "meeting://changed";
/// Nguoi dung bam muc khay "Bat dau ghi cuoc hop {app}": cua so chinh hien the "Bat dau ghi?" (payload = id app).
pub const EV_OPEN_CARD: &str = "meeting://open-card";
/// Bat qua khay khi chua xac nhan loi nhac luat: cua so chinh hien hop thoai chan (AC-N5-09.1).
pub const EV_NEED_LEGAL: &str = "meeting://need-legal";

pub const TRAY_START_ID: &str = "tray-meeting-start";
pub const TRAY_TOGGLE_ID: &str = "tray-meeting-toggle";

// ---- Loi tham do thuan (khong Tauri) de test --------------------------------------------------------------

/// Loi nhac dang cho nguoi dung (the, khay). Het han khi khong con thay cuoc hop trong `t_gap`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pending {
    pub app: MeetingApp,
    pub last_seen_ms: i64,
}

/// Ket qua mot buoc tham do.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct StepOut {
    /// `prefs` doi: can luu xuong dia.
    pub save: bool,
    pub alert: Option<Alert>,
    /// `pending` doi: can cap nhat khay va the.
    pub pending_changed: bool,
}

pub struct Core {
    pub prefs: MeetingPrefs,
    pub detector: Detector,
    pub pending: Option<Pending>,
    t_gap_ms: i64,
}

impl Core {
    pub fn new(prefs: MeetingPrefs) -> Self {
        let params = Params::default();
        Core {
            t_gap_ms: params.t_gap_ms,
            detector: Detector::new(params),
            prefs,
            pending: None,
        }
    }

    /// Pha 1: co can doc nguon tin hieu o thoi diem nay khong? Dang ghi hoac tam dung thi KHONG doc (AC-N5-02.5) va xoa loi nhac.
    pub fn need_sample(&mut self, now_ms: i64, busy: bool) -> (bool, StepOut) {
        let mut out = StepOut::default();
        if !self.prefs.enabled {
            return (false, out);
        }
        if busy {
            self.detector.note_recording(now_ms);
            if self.pending.take().is_some() {
                out.pending_changed = true;
            }
            return (false, out);
        }
        (self.detector.should_sample(now_ms, false), out)
    }

    /// Pha 2: ap ket qua doc (doc ngoai khoa de lenh giao dien khong bi chan boi mot lan doc cham).
    pub fn apply(
        &mut self,
        now_ms: i64,
        read: Result<RawSignal, SignalError>,
        local_offset_ms: i64,
    ) -> StepOut {
        let mut out = StepOut::default();
        if !self.prefs.enabled {
            return out; // da tat giua luc doc
        }
        let raw = match read {
            Ok(r) => r,
            Err(_) => {
                self.detector.on_error(now_ms); // tam nghi 5 phut, khong lam app sap (NF-7)
                if self.pending.take().is_some() {
                    out.pending_changed = true;
                }
                return out;
            }
        };
        let active = active_apps(&to_sample(&raw));
        let mut changed = false;
        let alert = self.detector.tick(
            now_ms,
            &active,
            &mut self.prefs,
            local_offset_ms,
            &mut changed,
        );
        out.save = changed;
        if let Some(p) = &mut self.pending {
            if active.contains(&p.app) {
                p.last_seen_ms = now_ms;
            } else if now_ms - p.last_seen_ms >= self.t_gap_ms {
                self.pending = None;
                out.pending_changed = true;
            }
        }
        if let Some(a) = alert {
            self.pending = Some(Pending {
                app: a.app,
                last_seen_ms: now_ms,
            });
            out.pending_changed = true;
            out.alert = Some(a);
        }
        out
    }

    /// Ghep hai pha (dung trong test, nguon tin hieu gia).
    #[cfg(test)]
    pub fn step(
        &mut self,
        now_ms: i64,
        busy: bool,
        local_offset_ms: i64,
        read: impl FnOnce() -> Result<RawSignal, SignalError>,
    ) -> StepOut {
        let (sample, early) = self.need_sample(now_ms, busy);
        if !sample {
            return early;
        }
        self.apply(now_ms, read(), local_offset_ms)
    }

    /// Phan hoi cua nguoi dung voi the (`kind`: `opened`, `snooze`, `dismiss`, `mute`).
    pub fn respond(
        &mut self,
        kind: &str,
        app: Option<MeetingApp>,
        now_ms: i64,
    ) -> Result<bool, &'static str> {
        let target = app.or(self.pending.map(|p| p.app));
        let r = match kind {
            "opened" => Response::Opened,
            "snooze" => Response::Snooze,
            "dismiss" => Response::Dismiss,
            "mute" => Response::Mute(target.ok_or("no_app")?),
            _ => return Err("bad_kind"),
        };
        let changed = self.detector.respond(r, now_ms, &mut self.prefs);
        if kind != "opened" {
            self.pending = None;
        }
        Ok(changed)
    }

    pub fn set_enabled(&mut self, on: bool, legal_ack: bool) -> Result<(), &'static str> {
        self.prefs.set_enabled(on, legal_ack)?;
        if !on {
            self.detector.reset(); // tat thi xoa moi bo nho trang thai (AC-N5-01.4)
            self.pending = None;
        }
        Ok(())
    }
}

/// Doi `RawSignal` (da loc theo danh sach cho phep o nguon) thanh `Sample` cua logic. Ten ngoai danh sach bi bo.
fn to_sample(raw: &RawSignal) -> Sample {
    let map = |names: &[String]| {
        let mut v: Vec<MeetingApp> = Vec::new();
        for n in names {
            if let Some(a) = match_process(n) {
                if !v.contains(&a) {
                    v.push(a);
                }
            }
        }
        v
    };
    Sample {
        running: map(&raw.running),
        audio_by_app: map(&raw.audio),
        input_in_use: raw.input_in_use,
    }
}

// ---- Luu tru --------------------------------------------------------------------------------------------------

fn load_prefs(path: &std::path::Path) -> MeetingPrefs {
    std::fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice::<MeetingPrefs>(&b).ok())
        .unwrap_or_default()
}

fn save_prefs(path: &std::path::Path, prefs: &MeetingPrefs) {
    match serde_json::to_vec(prefs) {
        Ok(b) => {
            if let Err(e) = crate::subtitle::settings::write_atomic(path, &b) {
                eprintln!("meeting: khong luu duoc thiet lap: {e}");
            }
        }
        Err(e) => eprintln!("meeting: khong ma hoa duoc thiet lap: {e}"),
    }
}

// ---- Trang thai Tauri -----------------------------------------------------------------------------------------

struct TrayBits {
    menu: Menu<tauri::Wry>,
    start: MenuItem<tauri::Wry>,
    toggle: CheckMenuItem<tauri::Wry>,
    start_inserted: bool,
}

pub struct MeetingState {
    dir: PathBuf,
    core: Mutex<Core>,
    /// Moi lan bat/tat tang len; luong tham do cu thay so khac thi tu thoat.
    generation: AtomicU64,
    tray: Mutex<Option<TrayBits>>,
}

impl MeetingState {
    pub fn load(dir: PathBuf) -> Self {
        let prefs = load_prefs(&dir.join(PREFS_FILE));
        MeetingState {
            core: Mutex::new(Core::new(prefs)),
            dir,
            generation: AtomicU64::new(0),
            tray: Mutex::new(None),
        }
    }

    fn core(&self) -> std::sync::MutexGuard<'_, Core> {
        self.core.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn save(&self, core: &Core) {
        save_prefs(&self.dir.join(PREFS_FILE), &core.prefs);
    }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn local_offset_ms(now_ms: i64) -> i64 {
    rlt_features::usage::local_utc_offset_secs(now_ms.div_euclid(1000)) * 1000
}

fn st(app: &AppHandle) -> tauri::State<'_, MeetingState> {
    app.state::<MeetingState>()
}

/// Dang co phien ghi, tam dung hoac dang dung (khong phai `idle`)?
fn session_busy(app: &AppHandle) -> bool {
    match app.try_state::<crate::session::SessionState>() {
        Some(s) => crate::session::service::state_name(s.svc.state()) != "idle",
        None => false,
    }
}

// ---- Giao dien ------------------------------------------------------------------------------------------------

/// Anh chup trang thai cho giao dien. Khong chua ten tien trinh hay tieu de cuoc hop.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MeetingView {
    pub enabled: bool,
    pub legal_ack: bool,
    /// `none` | `pending` | `done`
    pub invite: &'static str,
    /// Moi app duoc ho tro, theo thu tu co dinh; `muted` cho biet app co bi tat khong.
    pub apps: Vec<AppView>,
    pub silent: bool,
    /// Epoch ms het im lang sau "De sau" (hoac dong the), neu dang im.
    pub snoozed_until_ms: Option<i64>,
    /// App co loi nhac dang cho (the va khay), neu co.
    pub pending_app: Option<&'static str>,
    /// `unknown` | `denied` | `granted` | `elevated`
    pub permission: &'static str,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppView {
    pub id: &'static str,
    pub name: &'static str,
    pub muted: bool,
}

fn view_of(core: &Core, perm: NotifPermission, now: i64) -> MeetingView {
    MeetingView {
        enabled: core.prefs.enabled,
        legal_ack: core.prefs.legal_ack,
        invite: match core.prefs.invite {
            Invite::None => "none",
            Invite::Pending => "pending",
            Invite::Done => "done",
        },
        apps: MeetingApp::ALL
            .iter()
            .map(|a| AppView {
                id: a.id(),
                name: a.display(),
                muted: core.prefs.is_muted(*a),
            })
            .collect(),
        silent: core.prefs.silent,
        snoozed_until_ms: core.detector.snoozed_until(now),
        pending_app: core.pending.map(|p| p.app.id()),
        permission: perm.as_str(),
    }
}

fn view(app: &AppHandle) -> MeetingView {
    let perm = notify_permission::notification_permission();
    view_of(&st(app).core(), perm, now_ms())
}

/// Gui trang thai moi toi cua so chinh va dong bo khay.
fn announce(app: &AppHandle) {
    let _ = app.emit_to("main", EV_CHANGED, view(app));
    refresh_tray(app);
}

// ---- Khay -----------------------------------------------------------------------------------------------------

/// Hai muc khay cua N-5: o bat/tat "Lenh nhac cuoc hop" va muc "Bat dau ghi cuoc hop {app}" (chi chen vao dau menu khi co loi nhac).
pub fn tray_items(
    app: &AppHandle,
    loc: &str,
) -> tauri::Result<(CheckMenuItem<tauri::Wry>, MenuItem<tauri::Wry>)> {
    let enabled = st(app).core().prefs.enabled;
    let toggle = CheckMenuItem::with_id(
        app,
        TRAY_TOGGLE_ID,
        crate::shell::tr(loc, "meet.tray.toggle"),
        true,
        enabled,
        None::<&str>,
    )?;
    let start = MenuItem::with_id(
        app,
        TRAY_START_ID,
        crate::shell::tr(loc, "meet.tray.start").replace("{app}", ""),
        true,
        None::<&str>,
    )?;
    Ok((toggle, start))
}

pub fn attach_tray(
    app: &AppHandle,
    menu: Menu<tauri::Wry>,
    toggle: CheckMenuItem<tauri::Wry>,
    start: MenuItem<tauri::Wry>,
) {
    *st(app).tray.lock().unwrap_or_else(|e| e.into_inner()) = Some(TrayBits {
        menu,
        start,
        toggle,
        start_inserted: false,
    });
    refresh_tray(app);
}

/// Tooltip cua khay khi co loi nhac (AC-N5-07.4a); `None` khi khong co.
pub fn tray_tip(app: &AppHandle, loc: &str) -> Option<String> {
    let st = app.try_state::<MeetingState>()?;
    let p = st.core().pending?;
    Some(crate::shell::tr(loc, "meet.tray.tip").replace("{app}", p.app.display()))
}

/// Cap nhat chu, o chon va muc "Bat dau ghi" theo trang thai hien tai (goi khi doi ngon ngu, bat/tat, loi nhac).
pub fn refresh_tray(app: &AppHandle) {
    let Some(state) = app.try_state::<MeetingState>() else {
        return;
    };
    let loc = crate::shell::locale(app);
    let (enabled, pending) = {
        let c = state.core();
        (c.prefs.enabled, c.pending)
    };
    let mut guard = state.tray.lock().unwrap_or_else(|e| e.into_inner());
    let Some(bits) = guard.as_mut() else { return };
    let _ = bits
        .toggle
        .set_text(crate::shell::tr(&loc, "meet.tray.toggle"));
    let _ = bits.toggle.set_checked(enabled);
    match pending {
        Some(p) => {
            let _ = bits.start.set_text(
                crate::shell::tr(&loc, "meet.tray.start").replace("{app}", p.app.display()),
            );
            if !bits.start_inserted && bits.menu.insert(&bits.start, 0).is_ok() {
                bits.start_inserted = true;
            }
        }
        None => {
            if bits.start_inserted && bits.menu.remove(&bits.start).is_ok() {
                bits.start_inserted = false;
            }
        }
    }
    drop(guard);
    crate::shell::refresh_tray_tooltip(app);
}

/// Menu khay: bam "Bat dau ghi cuoc hop {app}". Chi mo cua so chinh va hien the; khong bat dau ghi (AC-N5-04.1).
pub fn on_tray_start(app: &AppHandle) {
    let pending = st(app).core().pending;
    crate::shell::show_main(app);
    if let Some(p) = pending {
        let _ = app.emit_to("main", EV_OPEN_CARD, p.app.id());
    }
}

/// Menu khay: o bat/tat. Bat lan dau khi chua xac nhan loi nhac luat thi KHONG bat, hien hop thoai chan o cua so chinh.
pub fn on_tray_toggle(app: &AppHandle) {
    let state = st(app);
    let (enabled, ack) = {
        let c = state.core();
        (c.prefs.enabled, c.prefs.legal_ack)
    };
    if !enabled && !ack {
        refresh_tray(app); // tra o chon ve trang thai that
        crate::shell::show_main(app);
        let _ = app.emit_to("main", EV_NEED_LEGAL, ());
        return;
    }
    let _ = set_enabled_inner(app, !enabled, false);
}

// ---- Bat tat va luong tham do ---------------------------------------------------------------------------------

fn set_enabled_inner(app: &AppHandle, on: bool, legal_ack: bool) -> Result<MeetingView, String> {
    let state = st(app);
    {
        let mut c = state.core();
        c.set_enabled(on, legal_ack).map_err(|e| e.to_string())?;
        state.save(&c);
    }
    restart_poller(app);
    if on && notify_permission::notification_permission() == NotifPermission::Unknown {
        spawn_permission_request(app); // xin quyen sau khi nguoi dung bat (AC-N5-07.1)
    }
    announce(app);
    Ok(view(app))
}

/// Khoi dong: neu cong tac da bat tu truoc thi chay luong tham do. Tat (mac dinh) thi khong tao luong nao.
pub fn start(app: &AppHandle) {
    restart_poller(app);
}

fn restart_poller(app: &AppHandle) {
    let state = st(app);
    let generation = state.generation.fetch_add(1, Ordering::SeqCst) + 1;
    let on = state.core().prefs.enabled;
    if !on {
        return;
    }
    let app = app.clone();
    let spawned = std::thread::Builder::new()
        .name("rlt-meeting".into())
        .spawn(move || poll_loop(app, generation));
    if let Err(e) = spawned {
        eprintln!("meeting: khong tao duoc luong tham do: {e}");
    }
}

fn poll_loop(app: AppHandle, generation: u64) {
    loop {
        std::thread::sleep(POLL);
        if st(&app).generation.load(Ordering::SeqCst) != generation {
            return;
        }
        crate::crashlog::guard("meeting_poll", || poll_once(&app));
    }
}

fn poll_once(app: &AppHandle) {
    let now = now_ms();
    let busy = session_busy(app);
    let (sample, early) = st(app).core().need_sample(now, busy);
    if early.pending_changed {
        announce(app);
    }
    if !sample {
        return;
    }
    let read = rlt_platform::meeting_signal::read(&|n| match_process(n).is_some());
    if read.is_err() {
        crate::diag::log("meeting", "signal_error");
    }
    let out = {
        let state = st(app);
        let mut c = state.core();
        let out = c.apply(now, read, local_offset_ms(now));
        if out.save {
            state.save(&c);
        }
        out
    };
    if out.pending_changed || out.save {
        announce(app);
    }
    if let Some(alert) = out.alert {
        deliver(app, alert);
    }
}

/// Thong bao he thong (neu duoc phep) cho mot loi nhac. Noi dung chi gom ten app; khong tieu de cuoc hop, khong cau phap ly (AC-N5-03.1, AC-N5-09.3).
/// Khay va the da duoc cap nhat boi `announce`, nen khi khong gui duoc thong bao van con hai kenh du phong (AC-N5-07.4).
fn deliver(app: &AppHandle, alert: Alert) {
    if !alert.system || !notify_permission::notification_permission().can_notify() {
        return;
    }
    let loc = crate::shell::locale(app);
    let res = app
        .notification()
        .builder()
        .title(crate::shell::tr(&loc, "meet.notif.title"))
        .body(crate::shell::tr(&loc, "meet.notif.body").replace("{app}", alert.app.display()))
        .show();
    if res.is_err() {
        crate::diag::log("meeting", "notify_failed");
    }
}

fn spawn_permission_request(app: &AppHandle) {
    let app = app.clone();
    let _ = std::thread::Builder::new()
        .name("rlt-meeting-perm".into())
        .spawn(move || {
            notify_permission::request_notification_permission(PERMISSION_WAIT);
            announce(&app);
        });
}

// ---- Lenh (chi cua so main; xem capabilities/main.json) ------------------------------------------------------

#[tauri::command]
pub fn meeting_get(app: AppHandle) -> MeetingView {
    view(&app)
}

/// Bat/tat. Bat lan dau phai kem `legal_ack = true` (nguoi dung da bam xac nhan o hop thoai chan); thieu thi tra `legal_required`.
#[tauri::command]
pub fn meeting_set_enabled(
    app: AppHandle,
    on: bool,
    legal_ack: bool,
) -> Result<MeetingView, String> {
    set_enabled_inner(&app, on, legal_ack)
}

#[tauri::command]
pub fn meeting_dismiss_invite(app: AppHandle) -> MeetingView {
    {
        let state = st(&app);
        let mut c = state.core();
        if c.prefs.dismiss_invite() {
            state.save(&c);
        }
    }
    announce(&app);
    view(&app)
}

/// Goi khi mot phien ghi vua dung thanh cong: lan dau thi dat the moi (AC-N5-01.2).
#[tauri::command]
pub fn meeting_note_recording_success(app: AppHandle) -> MeetingView {
    {
        let state = st(&app);
        let mut c = state.core();
        if c.prefs.note_recording_success() {
            state.save(&c);
        }
    }
    view(&app)
}

#[tauri::command]
pub fn meeting_set_app_muted(
    app: AppHandle,
    app_id: String,
    muted: bool,
) -> Result<MeetingView, String> {
    let which = MeetingApp::from_id(&app_id).ok_or_else(|| "bad_app".to_string())?;
    {
        let state = st(&app);
        let mut c = state.core();
        c.prefs.set_app_muted(which, muted);
        state.save(&c);
    }
    announce(&app);
    Ok(view(&app))
}

/// Phan hoi voi the: `opened`, `snooze`, `dismiss`, `mute` (kem `app_id` hoac dung app dang cho).
#[tauri::command]
pub fn meeting_respond(
    app: AppHandle,
    kind: String,
    app_id: Option<String>,
) -> Result<MeetingView, String> {
    let which = match app_id {
        Some(id) => Some(MeetingApp::from_id(&id).ok_or_else(|| "bad_app".to_string())?),
        None => None,
    };
    {
        let state = st(&app);
        let mut c = state.core();
        let changed = c
            .respond(&kind, which, now_ms())
            .map_err(|e| e.to_string())?;
        if changed {
            state.save(&c);
        }
    }
    announce(&app);
    Ok(view(&app))
}

#[tauri::command]
pub fn meeting_clear_data(app: AppHandle) -> MeetingView {
    {
        let state = st(&app);
        let mut c = state.core();
        c.prefs.clear_data();
        c.pending = None;
        state.save(&c);
    }
    announce(&app);
    view(&app)
}

#[tauri::command]
pub fn meeting_reset_silent(app: AppHandle) -> MeetingView {
    {
        let state = st(&app);
        let mut c = state.core();
        c.prefs.reset_silent();
        state.save(&c);
    }
    announce(&app);
    view(&app)
}

/// Xin quyen thong bao (nut "Cho phep thong bao"). Chay tren luong rieng vi cho hop thoai he dieu hanh.
/// Da tu choi thi giao dien dung nut "Mo Cai dat He thong" (AC-N5-07.3); lenh nay khong goi lai hop thoai khi trang thai khong phai `unknown`.
#[tauri::command]
pub async fn meeting_request_permission(app: AppHandle) -> MeetingView {
    if notify_permission::notification_permission() == NotifPermission::Unknown {
        let _ = tauri::async_runtime::spawn_blocking(|| {
            notify_permission::request_notification_permission(PERMISSION_WAIT)
        })
        .await;
    }
    announce(&app);
    view(&app)
}

#[cfg(test)]
mod tests;
