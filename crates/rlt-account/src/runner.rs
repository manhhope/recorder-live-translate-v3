//! Bo chay lease phia app (ADR-26 muc 19): noi `LeaseDriver` (may trang thai thuan cua `rlt-guard`) voi `LeaseApi` that.
//!
//! - Bo chay KHONG co luong rieng va KHONG co dong ho rieng: noi goi goi `tick(now_ms)` (app: moi 500 ms) nen test dung
//!   dong ho gia va server lease gia.
//! - Khoa tam chi nam trong `LeaseGrant` o bo nho; bo chay giu khoa cua luong HIEN TAI va luong KE TIEP (gia han som).
//! - Cong lop 2 ("can co nguoi truoc khi gia han") di qua `Host::gate`; nguoi dung tra loi qua `user_answer`.
//! - Loi cap ngay/thang (`cap_day`, `cap_month`) duoc dua vao may trang thai nhu `quota_exhausted` (khong thu lai) nhung
//!   `RunnerEvent::Fatal` van mang ma goc va `resets_at` de giao dien noi ro.

use std::sync::Arc;
use std::time::Duration;

use rlt_guard::idle::RenewDecision;
use rlt_guard::lease::{
    equal_jitter_ms, Cmd, Ev, Grant, Lease, LeaseDriver, Rng, Tier, XorShift, FAST_ATTEMPTS,
};

use crate::lease::{CapInfo, LeaseApi, LeaseError, LeaseGrant};

/// Nhung gi bo chay can tu app chu.
pub trait Host {
    /// Lop 2: hoi `Guard::renew_due` (xu ly luon cac `Action` hop thoai). `Go` = co hoat dong gan day.
    fn gate(&mut self, now_ms: u64, lease_end_ms: Option<u64>) -> RenewDecision;
    fn event(&mut self, ev: RunnerEvent);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunnerEvent {
    /// Canh bao bac 0..3 (xem `Tier`).
    Warn(Tier),
    ClearWarn,
    /// Toi bien lease: mo luong Soniox moi bang khoa nay (luong cu dong, khong mat chu).
    SwitchStream(LeaseGrant),
    /// Het lease ma chua noi lai duoc: dong luong, ghi am cuc bo, danh dau khoang trong phu de tu `since_ms`.
    Offline { since_ms: u64 },
    /// Noi lai duoc sau `Offline`: mo luong moi bang khoa nay va gui bu bo dem.
    ResumeStream(LeaseGrant),
    /// Het 30 phut tu thu: chuyen sang thu thu cong (`manual_retry`).
    AutoRetryExhausted,
    /// Khong the thu lai (`quota_exhausted`, `cap_day`, `cap_month`, `blocked_v1`, `session_revoked`, `account_locked`).
    Fatal {
        code: String,
        resets_at: Option<i64>,
        cap_type: Option<String>,
    },
    /// May chu da dong lease (het han muc, qua dung sai): dung phien.
    ServerEnded { reason: String },
    /// Han muc moi nhat tu may chu (nhip tim, gia han) de giao dien hien canh bao ngay/thang.
    Cap(CapInfo),
}

pub struct LeaseSession {
    api: Arc<dyn LeaseApi>,
    driver: LeaseDriver,
    current: LeaseGrant,
    next: Option<LeaseGrant>,
    /// Khoa vua nhan tu `/renew`, chua duoc driver xac nhan chuyen.
    pending: Option<LeaseGrant>,
    last_err: Option<LeaseError>,
    last_cap: Option<CapInfo>,
    ended: bool,
    reported: u64,
}

fn seed() -> u64 {
    let mut b = [0u8; 8];
    let _ = getrandom::fill(&mut b);
    u64::from_le_bytes(b)
}

fn guard_code(e: &LeaseError) -> Option<String> {
    if e.is_network() {
        return None;
    }
    Some(match e.code.as_str() {
        "cap_day" | "cap_month" => "quota_exhausted".to_string(),
        c => c.to_string(),
    })
}

impl LeaseSession {
    /// `grant` = ket qua `/v1/lease` (hoac `start_with_retry`). `now_ms` cung dong ho voi `tick`.
    pub fn new(api: Arc<dyn LeaseApi>, grant: LeaseGrant, now_ms: u64) -> Self {
        Self::with_rng(api, grant, now_ms, Box::new(XorShift(seed())))
    }

    pub fn with_rng(api: Arc<dyn LeaseApi>, grant: LeaseGrant, now_ms: u64, rng: Box<dyn Rng>) -> Self {
        let len = grant.max_session_seconds * 1000;
        let lease = Lease { id: grant.lease_id.clone(), end_ms: now_ms + len, len_ms: len };
        LeaseSession {
            api,
            driver: LeaseDriver::new(now_ms, lease, rng),
            current: grant,
            next: None,
            pending: None,
            last_err: None,
            last_cap: None,
            ended: false,
            reported: 0,
        }
    }

    pub fn lease_id(&self) -> &str {
        &self.current.lease_id
    }

    pub fn driver(&self) -> &LeaseDriver {
        &self.driver
    }

    /// So giay luong da gui (tich luy, chi tang).
    pub fn set_reported(&mut self, now_ms: u64, seconds: u64, host: &mut dyn Host) {
        self.reported = self.reported.max(seconds);
        let cmds = self.driver.on(now_ms, Ev::Reported(seconds));
        self.run(now_ms, cmds, host);
    }

    pub fn tick(&mut self, now_ms: u64, host: &mut dyn Host) {
        if self.ended {
            return;
        }
        let cmds = self.driver.tick(now_ms);
        self.run(now_ms, cmds, host);
    }

    /// Nguoi dung tra loi hop thoai lop 2 (`Action::RenewNow` -> true, `Action::Stop` -> false).
    pub fn user_answer(&mut self, now_ms: u64, keep: bool, host: &mut dyn Host) {
        let cmds = self.driver.on(now_ms, Ev::UserAnswer(keep));
        self.run(now_ms, cmds, host);
    }

    /// Nut "Thu lai ngay" / lay lai tieu diem / mang doi.
    pub fn manual_retry(&mut self, now_ms: u64, host: &mut dyn Host) {
        let cmds = self.driver.on(now_ms, Ev::ManualRetry);
        self.run(now_ms, cmds, host);
    }

    /// Ket thuc lease khi nguoi dung dung. Tra `Err` neu khong toi duoc may chu: noi goi dua vao hang doi gui lai.
    pub fn end(&mut self) -> Result<crate::lease::EndReply, LeaseError> {
        self.ended = true;
        self.api.end(&self.current.lease_id, self.reported)
    }

    pub fn reported(&self) -> u64 {
        self.reported
    }

    fn run(&mut self, now: u64, cmds: Vec<Cmd>, host: &mut dyn Host) {
        let mut queue: std::collections::VecDeque<Cmd> = cmds.into();
        while let Some(c) = queue.pop_front() {
            let more = self.exec(now, c, host);
            queue.extend(more);
        }
    }

    fn exec(&mut self, now: u64, c: Cmd, host: &mut dyn Host) -> Vec<Cmd> {
        match c {
            Cmd::CheckGate { lease_end_ms } => {
                let d = host.gate(now, lease_end_ms);
                self.driver.on(now, Ev::Gate(d))
            }
            Cmd::Heartbeat { lease_id, reported_seconds } => match self.api.heartbeat(&lease_id, reported_seconds) {
                Ok(r) => {
                    self.note_cap(&r.cap, host);
                    if r.ended {
                        self.ended = true;
                        host.event(RunnerEvent::ServerEnded { reason: r.end_reason.unwrap_or_else(|| "ended".into()) });
                        return vec![];
                    }
                    self.driver.on(now, Ev::HeartbeatOk { remaining_seconds: r.remaining_seconds, should_renew: r.should_renew })
                }
                // 410 `lease_ended`: server dong lease theo TTL luc app mat lien lac (19.4): noi lai kem `resume_of_lease_id`.
                Err(e) if e.code == "lease_ended" => self.driver.on(now, Ev::HeartbeatLeaseEnded),
                Err(e) if e.is_final() => {
                    self.fatal(&e, host);
                    vec![]
                }
                Err(_) => self.driver.on(now, Ev::HeartbeatFail),
            },
            Cmd::Renew { lease_id, request_id, resume_of, .. } => {
                match self.api.renew(&lease_id, &request_id, resume_of.as_deref()) {
                    Ok(g) => {
                        self.note_cap(&g.cap, host);
                        let grant = Grant { lease_id: g.lease_id.clone(), max_session_ms: g.max_session_seconds * 1000 };
                        self.pending = Some(g);
                        self.driver.on(now, Ev::RenewOk(grant))
                    }
                    Err(e) => {
                        let ev = Ev::RenewFail { code: guard_code(&e), retry_after_ms: e.retry_after_ms };
                        self.last_err = Some(e);
                        self.driver.on(now, ev)
                    }
                }
            }
            Cmd::NextLeaseReady { .. } => {
                self.next = self.pending.take();
                vec![]
            }
            Cmd::SwitchStream { .. } => {
                if let Some(g) = self.next.take() {
                    self.current = g.clone();
                    host.event(RunnerEvent::SwitchStream(g));
                }
                vec![]
            }
            Cmd::ResumeStream { .. } => {
                if let Some(g) = self.pending.take() {
                    self.current = g.clone();
                    self.next = None;
                    host.event(RunnerEvent::ResumeStream(g));
                }
                vec![]
            }
            Cmd::Warn(t) => {
                host.event(RunnerEvent::Warn(t));
                vec![]
            }
            Cmd::ClearWarn => {
                host.event(RunnerEvent::ClearWarn);
                vec![]
            }
            Cmd::Offline { since_ms } => {
                host.event(RunnerEvent::Offline { since_ms });
                vec![]
            }
            Cmd::AutoRetryExhausted => {
                host.event(RunnerEvent::AutoRetryExhausted);
                vec![]
            }
            Cmd::Fatal { code } => {
                let e = self.last_err.clone().unwrap_or(LeaseError { status: 0, code, retry_after_ms: None, resets_at: None, cap_type: None });
                self.fatal(&e, host);
                vec![]
            }
        }
    }

    fn fatal(&mut self, e: &LeaseError, host: &mut dyn Host) {
        self.ended = true;
        host.event(RunnerEvent::Fatal { code: e.code.clone(), resets_at: e.resets_at, cap_type: e.cap_type.clone() });
    }

    fn note_cap(&mut self, cap: &CapInfo, host: &mut dyn Host) {
        if self.last_cap.as_ref() != Some(cap) {
            self.last_cap = Some(cap.clone());
            host.event(RunnerEvent::Cap(cap.clone()));
        }
    }
}

/// Xin lease dau tien theo luat 19.1: thu lai equal jitter (2, 4, 8, 16, 32, 60 s), toi da `FAST_ATTEMPTS` lan, `request_id`
/// giu nguyen qua cac lan (idempotent). Khong thu lai ma dut khoat. `sleep` tiem vao de test khong phai cho that.
pub fn start_with_retry(
    api: &dyn LeaseApi,
    request_id: &str,
    sleep: &mut dyn FnMut(Duration),
    cancelled: &dyn Fn() -> bool,
) -> Result<LeaseGrant, LeaseError> {
    const CAPS_S: [u64; 9] = [2, 4, 8, 16, 32, 60, 60, 60, 60];
    let mut rng = XorShift(seed());
    let mut last = None;
    for attempt in 0..FAST_ATTEMPTS {
        if cancelled() {
            break;
        }
        match api.start(request_id) {
            Ok(g) => return Ok(g),
            Err(e) => {
                // 409 `lease_active` khong thu lai: tai khoan dang co phien khac dang chay.
                if e.is_final() || e.code == "lease_active" || e.status == 403 || e.status == 501 {
                    return Err(e);
                }
                let wait = equal_jitter_ms(CAPS_S[(attempt as usize).min(CAPS_S.len() - 1)], &mut rng).max(e.retry_after_ms.unwrap_or(0));
                last = Some(e);
                if attempt + 1 < FAST_ATTEMPTS {
                    sleep(Duration::from_millis(wait));
                }
            }
        }
    }
    Err(last.unwrap_or(LeaseError { status: 0, code: "cancelled".into(), retry_after_ms: None, resets_at: None, cap_type: None }))
}
