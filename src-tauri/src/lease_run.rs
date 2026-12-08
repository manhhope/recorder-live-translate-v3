//! Noi lease cua dich vu vao phien ghi (ADR-26 muc 19). Chi chay o che do tai khoan; BYOK khong bao gio vao day.
//!
//! - `begin` xin lease dau (thu lai theo 19.1) va tra khoa tam cho `SessionService::start_with`.
//! - `spawn` chay luong 0,5 giay: nhip tim moi 60 s, gia han som, canh bao, tu noi lai toi 30 phut, cong lop 2 qua `guard::gate`.
//! - Khoa tam chi nam trong bo nho (`KeyHandle`); khong luu dia, khong ghi nhat ky.
//! - Giao dien nhan `lease://changed` voi `LeaseView` (khong co khoa).

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use rlt_account::{
    start_with_retry, CapInfo, Host, LeaseApi, LeaseError, LeaseGrant, LeaseSession, RunnerEvent,
};
use rlt_guard::idle::RenewDecision;
use rlt_guard::lease::Tier;
use rlt_soniox::{Auth, KeyHandle};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::session::service::{LeaseStart, UiEvent};

pub const EVENT: &str = "lease://changed";
const TICK: Duration = Duration::from_millis(500);

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LeaseView {
    pub active: bool,
    /// `icon`, `notice`, `bar`, `urgent` (bac canh bao cua 19.5).
    pub warn: Option<&'static str>,
    /// Het lease ma chua noi lai duoc: dang ghi cuc bo / giu bo dem, dang tu thu lai.
    pub offline: bool,
    pub auto_retry_exhausted: bool,
    /// Ma loi dut khoat: `quota_exhausted`, `cap_day`, `cap_month`, `blocked_v1`, `session_revoked`, `account_locked`, `server_ended`.
    pub fatal: Option<String>,
    pub resets_at: Option<i64>,
    pub cap_type: Option<String>,
    pub cap_warn: bool,
    pub cap_warn5: bool,
    pub cap_reached: bool,
    pub remaining_seconds: Option<i64>,
}

fn tier_name(t: Tier) -> &'static str {
    match t {
        Tier::Icon => "icon",
        Tier::Notice => "notice",
        Tier::Bar => "bar",
        Tier::Urgent => "urgent",
    }
}

/// Dong ho tinh giay da ghi: tru thoi gian tam dung (tam dung khong bi tinh phi).
#[derive(Default)]
struct Clockwork {
    started: Mutex<Option<Instant>>,
    paused_at: Mutex<Option<Instant>>,
    paused_ms: AtomicU64,
}

impl Clockwork {
    fn seconds(&self) -> u64 {
        let Some(s) = *self.started.lock().unwrap_or_else(|e| e.into_inner()) else {
            return 0;
        };
        let mut total = s.elapsed().as_millis() as u64;
        total = total.saturating_sub(self.paused_ms.load(Ordering::Relaxed));
        if let Some(p) = *self.paused_at.lock().unwrap_or_else(|e| e.into_inner()) {
            total = total.saturating_sub(p.elapsed().as_millis() as u64);
        }
        total / 1000
    }
    fn pause(&self, on: bool) {
        let mut p = self.paused_at.lock().unwrap_or_else(|e| e.into_inner());
        match (on, *p) {
            (true, None) => *p = Some(Instant::now()),
            (false, Some(t)) => {
                self.paused_ms.fetch_add(t.elapsed().as_millis() as u64, Ordering::Relaxed);
                *p = None;
            }
            _ => {}
        }
    }
}

struct Running {
    stop: Arc<AtomicBool>,
    answers: mpsc::Sender<bool>,
    clock: Arc<Clockwork>,
}

#[derive(Default)]
pub struct LeaseRunState {
    cur: Mutex<Option<Running>>,
}

impl LeaseRunState {
    fn lock(&self) -> std::sync::MutexGuard<'_, Option<Running>> {
        self.cur.lock().unwrap_or_else(|e| e.into_inner())
    }
}

fn state(app: &AppHandle) -> tauri::State<'_, LeaseRunState> {
    app.state::<LeaseRunState>()
}

/// Ma gui ra giao dien khi khong xin duoc lease dau. Ma on dinh, khong chua khoa.
pub fn start_error_code(e: &LeaseError) -> String {
    match e.code.as_str() {
        "not_signed_in" | "reauth_required" => "lease_reauth".into(),
        c if e.is_network() => {
            let _ = c;
            "lease_network".into()
        }
        // Ma da mang tien to `lease_` (vd. `lease_active`, 409) thi giu nguyen, khong thanh `lease_lease_active`.
        c if c.starts_with("lease_") => c.to_string(),
        c => format!("lease_{c}"),
    }
}

/// Xin lease dau. Chan luong goi toi 10 lan thu (19.1) nen chay trong `spawn_blocking`.
pub async fn begin(app: &AppHandle) -> Result<(LeaseGrant, Arc<dyn LeaseApi>), String> {
    let api = app
        .state::<crate::account::AccountApp>()
        .lease_api()
        .ok_or_else(|| "lease_unavailable".to_string())?;
    let api2 = api.clone();
    let grant = tokio::task::spawn_blocking(move || {
        let mut b = [0u8; 16];
        let _ = getrandom::fill(&mut b);
        let rid: String = b.iter().map(|x| format!("{x:02x}")).collect();
        start_with_retry(&*api2, &rid, &mut |d| std::thread::sleep(d), &|| false)
    })
    .await
    .map_err(|_| "lease_internal".to_string())?
    .map_err(|e| {
        crate::diag::log("lease", &format!("start_failed code={}", e.code));
        start_error_code(&e)
    })?;
    Ok((grant, api))
}

/// Chia khoa cua grant thanh `LeaseStart` (khoa doi duoc) va `KeyHandle` cho luong chay.
pub fn lease_start_of(g: &LeaseGrant) -> (LeaseStart, KeyHandle) {
    let (auth, handle) = Auth::refreshable(g.key.expose());
    (LeaseStart { auth, ws_url: Some(g.ws_url.clone()) }, handle)
}

struct AppHost {
    app: AppHandle,
    key: KeyHandle,
    view: LeaseView,
    last_end_ms: Option<u64>,
    fatal: bool,
}

impl AppHost {
    fn push(&mut self) {
        let _ = self.app.emit(EVENT, self.view.clone());
    }
    fn cap(&mut self, c: &CapInfo) {
        self.view.cap_warn = c.cap_warn;
        self.view.cap_warn5 = c.cap_warn5;
        self.view.cap_reached = c.cap_reached;
        self.view.remaining_seconds = c.remaining_seconds;
        if c.resets_at.is_some() {
            self.view.resets_at = c.resets_at;
        }
        if c.cap_type.is_some() {
            self.view.cap_type = c.cap_type.clone();
        }
    }
}

impl Host for AppHost {
    fn gate(&mut self, now_ms: u64, lease_end_ms: Option<u64>) -> RenewDecision {
        self.last_end_ms = lease_end_ms;
        crate::guard::gate(&self.app, now_ms, lease_end_ms)
    }

    fn event(&mut self, ev: RunnerEvent) {
        match ev {
            RunnerEvent::Warn(t) => {
                self.view.warn = Some(tier_name(t));
                self.view.offline = false;
            }
            RunnerEvent::ClearWarn => self.view.warn = None,
            RunnerEvent::SwitchStream(g) | RunnerEvent::ResumeStream(g) => {
                // Luong dang chay noi lai bang khoa moi o lan nho nhat (khoa cu het han thi cho + gui bu).
                self.key.set(g.key.expose());
                self.cap(&g.cap);
                self.view.offline = false;
                self.view.auto_retry_exhausted = false;
                self.view.warn = None;
            }
            RunnerEvent::Offline { .. } => self.view.offline = true,
            RunnerEvent::AutoRetryExhausted => self.view.auto_retry_exhausted = true,
            RunnerEvent::Fatal { code, resets_at, cap_type } => {
                self.view.fatal = Some(code);
                self.view.resets_at = resets_at.or(self.view.resets_at);
                self.view.cap_type = cap_type.or_else(|| self.view.cap_type.take());
                self.fatal = true;
            }
            RunnerEvent::ServerEnded { reason } => {
                self.view.fatal = Some(if reason.is_empty() { "server_ended".into() } else { reason });
                self.fatal = true;
            }
            RunnerEvent::Cap(c) => self.cap(&c),
        }
        self.push();
    }
}

/// Bat luong lease cho phien vua mo. `grant` la lease dau.
pub fn spawn(app: &AppHandle, api: Arc<dyn LeaseApi>, grant: LeaseGrant, key: KeyHandle) {
    let stop = Arc::new(AtomicBool::new(false));
    let (tx, rx) = mpsc::channel::<bool>();
    let clock = Arc::new(Clockwork::default());
    *clock.started.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
    {
        let st = state(app);
        let mut cur = st.lock();
        if let Some(old) = cur.take() {
            old.stop.store(true, Ordering::SeqCst);
        }
        *cur = Some(Running { stop: stop.clone(), answers: tx, clock: clock.clone() });
    }
    let app = app.clone();
    let _ = std::thread::Builder::new().name("rlt-lease".into()).spawn(move || {
        let now0 = crate::guard::now_ms();
        let mut host = AppHost {
            app: app.clone(),
            key,
            view: LeaseView { active: true, ..Default::default() },
            last_end_ms: None,
            fatal: false,
        };
        host.cap(&grant.cap);
        host.push();
        let mut s = LeaseSession::new(api, grant, now0);
        let mut last_push = Instant::now();
        loop {
            std::thread::sleep(TICK);
            // Phat lai ban chup moi 5 s de cua so mo giua chung (khong co lenh `lease_get`) van nhan duoc trang thai.
            if last_push.elapsed() >= Duration::from_secs(5) {
                host.push();
                last_push = Instant::now();
            }
            if stop.load(Ordering::SeqCst) {
                break;
            }
            let now = crate::guard::now_ms();
            while let Ok(keep) = rx.try_recv() {
                s.user_answer(now, keep, &mut host);
            }
            s.set_reported(now, clock.seconds(), &mut host);
            s.tick(now, &mut host);
            if host.fatal {
                // May chu da dong lease hoac han muc het: dung phien (ban chep van duoc luu).
                let _ = app.state::<crate::session::SessionState>().svc.stop();
                break;
            }
        }
        end_lease(&mut s);
        host.view.active = false;
        host.view.warn = None;
        host.view.offline = false;
        host.push();
        let st = app.state::<LeaseRunState>();
        let mut cur = st.lock();
        if cur.as_ref().is_some_and(|r| Arc::ptr_eq(&r.stop, &stop)) {
            *cur = None;
        }
    });
}

/// `/end` voi 3 lan thu lai (2, 4, 8 s). Khong toi duoc may chu thi may chu tu dong dong lease theo TTL 180 s
/// va tinh den nhip tim cuoi cung.
fn end_lease(s: &mut LeaseSession) {
    let mut wait = 2u64;
    for attempt in 0..4 {
        match s.end() {
            Ok(_) => return,
            Err(e) if e.is_final() || e.code == "lease_ended" || attempt == 3 => {
                crate::diag::log("lease", &format!("end_failed code={}", e.code));
                return;
            }
            Err(_) => {
                std::thread::sleep(Duration::from_secs(wait));
                wait *= 2;
            }
        }
    }
}

/// Tra lease khi phien khong mo duoc. Chay nen, loi thi bo qua (may chu tu dong dong theo TTL).
pub fn release(api: Arc<dyn LeaseApi>, lease_id: String) {
    let _ = std::thread::Builder::new().name("rlt-lease-release".into()).spawn(move || {
        if let Err(e) = api.end(&lease_id, 0) {
            crate::diag::log("lease", &format!("release_failed code={}", e.code));
        }
    });
}

/// Nguoi dung tra loi hop thoai lop 2 "gia han" (tu `guard::apply`).
pub fn answer(app: &AppHandle, keep: bool) {
    let st = state(app);
    let cur = st.lock();
    if let Some(r) = cur.as_ref() {
        let _ = r.answers.send(keep);
    }
}

/// Moi `UiEvent` cua phien (tu sink): dung/tam dung.
pub fn on_event(app: &AppHandle, e: &UiEvent) {
    let st = state(app);
    let guard = st.lock();
    let Some(r) = guard.as_ref() else { return };
    match e {
        UiEvent::State { state: "paused" } => r.clock.pause(true),
        UiEvent::State { state: "recording" } => r.clock.pause(false),
        UiEvent::Stopped { .. } => r.stop.store(true, Ordering::SeqCst),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn err(status: u16, code: &str) -> LeaseError {
        LeaseError { status, code: code.into(), retry_after_ms: None, resets_at: None, cap_type: None }
    }

    #[test]
    fn start_error_codes_map_to_stable_ui_codes() {
        assert_eq!(start_error_code(&err(0, "offline")), "lease_network");
        assert_eq!(start_error_code(&err(401, "reauth_required")), "lease_reauth");
        assert_eq!(start_error_code(&err(402, "cap_day")), "lease_cap_day");
        // RV-L3: 409 co thong diep rieng (`err.leaseactive`), khong con `lease_lease_active` roi ve `err.generic`.
        assert_eq!(start_error_code(&err(409, "lease_active")), "lease_active");
    }
}
