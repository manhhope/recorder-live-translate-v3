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
        // `reported` cua phien la tich luy; may chu chi can so giay cua rieng lease hien tai (RV-L1).
        self.api.end(&self.current.lease_id, self.reported.saturating_sub(self.driver.reported_base()))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lease::{EndReply, HeartbeatReply, LeaseKey};
    use rlt_guard::lease::Tier;
    use std::sync::Mutex;

    fn grant(id: &str, secs: u64) -> LeaseGrant {
        LeaseGrant {
            lease_id: id.into(),
            ws_url: "wss://fake.invalid/".into(),
            key: LeaseKey::new("SECRET-KEY-VALUE"),
            expires_in_seconds: 660,
            max_session_seconds: secs,
            limit_kind: Some("day".into()),
            resets_at: None,
            replayed: false,
            cap: CapInfo::default(),
        }
    }

    fn lerr(status: u16, code: &str) -> LeaseError {
        LeaseError { status, code: code.into(), retry_after_ms: None, resets_at: None, cap_type: None }
    }

    #[derive(Default)]
    struct St {
        /// server "chet": moi goi mang loi.
        down: bool,
        renew_err: Option<LeaseError>,
        hb_ended: Option<String>,
        hb_lease_ended: bool,
        hb: Vec<(String, u64)>,
        renews: Vec<(String, String, Option<String>)>,
        /// dong ho gia (ms) do `run` cap nhat, de ghi thoi diem moi lan goi /renew.
        t: u64,
        renew_at: Vec<u64>,
        ends: Vec<(String, u64)>,
        starts: Vec<String>,
        start_errs: Vec<LeaseError>,
        n: u32,
    }

    #[derive(Default)]
    struct Fake(Mutex<St>);

    impl LeaseApi for Fake {
        fn start(&self, rid: &str) -> Result<LeaseGrant, LeaseError> {
            let mut s = self.0.lock().unwrap();
            s.starts.push(rid.into());
            if !s.start_errs.is_empty() {
                return Err(s.start_errs.remove(0));
            }
            Ok(grant("L0", 3600))
        }
        fn heartbeat(&self, id: &str, rep: u64) -> Result<HeartbeatReply, LeaseError> {
            let mut s = self.0.lock().unwrap();
            s.hb.push((id.into(), rep));
            if s.down {
                return Err(lerr(0, "network"));
            }
            if s.hb_lease_ended {
                return Err(lerr(410, "lease_ended"));
            }
            Ok(HeartbeatReply {
                remaining_seconds: 1000,
                should_renew: false,
                ended: s.hb_ended.is_some(),
                end_reason: s.hb_ended.clone(),
                cap: CapInfo::default(),
            })
        }
        fn renew(&self, id: &str, rid: &str, resume: Option<&str>) -> Result<LeaseGrant, LeaseError> {
            let mut s = self.0.lock().unwrap();
            s.renews.push((id.into(), rid.into(), resume.map(Into::into)));
            let t = s.t;
            s.renew_at.push(t);
            if s.down {
                return Err(lerr(0, "network"));
            }
            if let Some(e) = s.renew_err.clone() {
                return Err(e);
            }
            s.n += 1;
            Ok(grant(&format!("L{}", s.n), 3600))
        }
        fn end(&self, id: &str, rep: u64) -> Result<EndReply, LeaseError> {
            let mut s = self.0.lock().unwrap();
            s.ends.push((id.into(), rep));
            Ok(EndReply { charged_seconds: rep as i64, remaining_seconds: 0, cap: CapInfo::default() })
        }
    }

    struct H {
        decision: RenewDecision,
        gates: u32,
        ev: Vec<RunnerEvent>,
    }
    impl H {
        fn new() -> H {
            H { decision: RenewDecision::Go, gates: 0, ev: vec![] }
        }
        fn has(&self, f: impl Fn(&RunnerEvent) -> bool) -> bool {
            self.ev.iter().any(f)
        }
    }
    impl Host for H {
        fn gate(&mut self, _now: u64, _end: Option<u64>) -> RenewDecision {
            self.gates += 1;
            self.decision
        }
        fn event(&mut self, ev: RunnerEvent) {
            self.ev.push(ev);
        }
    }

    fn rig(secs: u64) -> (Arc<Fake>, LeaseSession, H) {
        let api = Arc::new(Fake::default());
        let s = LeaseSession::with_rng(api.clone(), grant("L0", secs), 0, Box::new(XorShift(7)));
        (api, s, H::new())
    }

    /// Chay tu `from` den `to` (ms), moi `step` ms.
    fn run(api: &Fake, s: &mut LeaseSession, h: &mut H, from: u64, to: u64, step: u64) {
        let mut t = from;
        while t <= to {
            api.0.lock().unwrap().t = t;
            s.tick(t, h);
            t += step;
        }
    }

    #[test]
    fn heartbeat_every_60s_with_cumulative_reported() {
        let (api, mut s, mut h) = rig(3600);
        s.set_reported(0, 30, &mut h);
        run(&api, &mut s, &mut h, 0, 185_000, 1000);
        let hb = api.0.lock().unwrap().hb.clone();
        assert_eq!(hb.len(), 3, "60, 120, 180 s");
        assert!(hb.iter().all(|(id, r)| id == "L0" && *r == 30));
        assert!(!h.has(|e| matches!(e, RunnerEvent::Warn(_))), "khong canh bao khi nhip tot: {:?}", h.ev);
    }

    #[test]
    fn three_failed_heartbeats_raise_notice_and_a_good_one_clears() {
        let (api, mut s, mut h) = rig(3600);
        api.0.lock().unwrap().down = true;
        run(&api, &mut s, &mut h, 0, 125_000, 1000);
        assert!(h.has(|e| matches!(e, RunnerEvent::Warn(Tier::Icon))), "1-2 nhip loi: bieu tuong");
        assert!(!h.has(|e| matches!(e, RunnerEvent::Warn(Tier::Notice))));
        run(&api, &mut s, &mut h, 126_000, 185_000, 1000);
        assert!(h.has(|e| matches!(e, RunnerEvent::Warn(Tier::Notice))), "3 nhip loi: thong bao");
        api.0.lock().unwrap().down = false;
        run(&api, &mut s, &mut h, 186_000, 250_000, 1000);
        assert!(h.has(|e| matches!(e, RunnerEvent::ClearWarn)));
    }

    #[test]
    fn early_renew_then_switch_stream_with_same_request_id_on_retry() {
        let (api, mut s, mut h) = rig(3600);
        // toi moc gia han som (~3000 s tru jitter) va qua bien lease
        run(&api, &mut s, &mut h, 0, 3_700_000, 1000);
        let st = api.0.lock().unwrap();
        assert!(!st.renews.is_empty(), "da gia han");
        assert_eq!(st.renews[0].0, "L0");
        assert!(st.renews[0].2.is_none(), "gia han som khong co resume_of");
        drop(st);
        assert!(h.has(|e| matches!(e, RunnerEvent::SwitchStream(g) if g.lease_id == "L1")));
        assert_eq!(s.lease_id(), "L1");
    }

    #[test]
    fn renew_retries_reuse_request_id_and_follow_equal_jitter_caps() {
        let (api, mut s, mut h) = rig(3600);
        api.0.lock().unwrap().renew_err = Some(lerr(0, "network"));
        run(&api, &mut s, &mut h, 0, 3_500_000, 1000);
        let st = api.0.lock().unwrap();
        assert!(st.renews.len() >= 11, "thu lai: {}", st.renews.len());
        let first = &st.renews[0].1;
        assert!(st.renews.iter().all(|r| &r.1 == first), "request_id idempotent giu nguyen");
        let gaps: Vec<u64> = st.renew_at.windows(2).map(|w| w[1] - w[0]).collect();
        // 9 lan cho nhanh (equal jitter, tran 2, 4, 8, 16, 32, 60, 60, 60, 60 s), buoc tick 1 s
        for (g, cap) in gaps.iter().zip([2u64, 4, 8, 16, 32, 60, 60, 60, 60]) {
            assert!(*g >= cap * 500 && *g <= cap * 1000 + 1000, "khoang {g} ngoai [{}, {}]", cap * 500, cap * 1000 + 1000);
        }
        // sau 10 lan nhanh: cham, khoang 60 s +- 10 s
        for g in &gaps[9..] {
            assert!(*g >= 50_000 && *g <= 71_000, "giai doan cham: {g}");
        }
    }

    #[test]
    fn layer2_gate_ask_blocks_renew_until_user_answers() {
        let (api, mut s, mut h) = rig(3600);
        h.decision = RenewDecision::Ask;
        run(&api, &mut s, &mut h, 0, 3_300_000, 1000);
        assert!(h.gates >= 1, "da hoi cong lop 2");
        assert!(api.0.lock().unwrap().renews.is_empty(), "chua tra loi thi KHONG goi /renew (khong gia han sau 300 s vang)");
        s.user_answer(3_300_000, true, &mut h);
        assert_eq!(api.0.lock().unwrap().renews.len(), 1, "co tra loi 'tiep tuc' moi gia han");
    }

    #[test]
    fn layer2_user_declines_never_renews() {
        let (api, mut s, mut h) = rig(3600);
        h.decision = RenewDecision::Ask;
        run(&api, &mut s, &mut h, 0, 3_300_000, 1000);
        s.user_answer(3_300_000, false, &mut h);
        run(&api, &mut s, &mut h, 3_301_000, 3_700_000, 1000);
        assert!(api.0.lock().unwrap().renews.is_empty());
        assert!(s.driver().is_declined());
    }

    #[test]
    fn cap_errors_are_final_and_not_retried_and_carry_reset_time() {
        for code in ["cap_day", "cap_month", "quota_exhausted", "blocked_v1", "session_revoked", "account_locked"] {
            let (api, mut s, mut h) = rig(3600);
            api.0.lock().unwrap().renew_err = Some(LeaseError {
                status: 402,
                code: code.into(),
                retry_after_ms: None,
                resets_at: Some(1_800_000_000),
                cap_type: Some("day".into()),
            });
            run(&api, &mut s, &mut h, 0, 3_700_000, 1000);
            assert_eq!(api.0.lock().unwrap().renews.len(), 1, "{code}: khong thu lai");
            assert!(
                h.has(|e| matches!(e, RunnerEvent::Fatal { code: c, resets_at: Some(1_800_000_000), .. } if c == code)),
                "{code}: Fatal mang ma goc va resets_at: {:?}",
                h.ev
            );
        }
    }

    #[test]
    fn server_closing_the_lease_stops_the_session() {
        let (api, mut s, mut h) = rig(3600);
        api.0.lock().unwrap().hb_ended = Some("cap_day".into());
        run(&api, &mut s, &mut h, 0, 70_000, 1000);
        assert!(h.has(|e| matches!(e, RunnerEvent::ServerEnded { reason } if reason == "cap_day")));
        let n = api.0.lock().unwrap().hb.len();
        run(&api, &mut s, &mut h, 71_000, 400_000, 1000);
        assert_eq!(api.0.lock().unwrap().hb.len(), n, "het nhip sau khi phien da ket thuc");
    }

    #[test]
    fn offline_after_lease_expiry_then_reconnects_with_resume_of() {
        let (api, mut s, mut h) = rig(900);
        api.0.lock().unwrap().down = true;
        // lease 900 s het ma may chu van chet
        run(&api, &mut s, &mut h, 0, 1_000_000, 1000);
        assert!(h.has(|e| matches!(e, RunnerEvent::Offline { .. })), "{:?}", h.ev);
        assert!(h.has(|e| matches!(e, RunnerEvent::Warn(Tier::Urgent) | RunnerEvent::Warn(Tier::Bar))));
        // may chu song lai: tu noi lai, mang resume_of_lease_id
        api.0.lock().unwrap().down = false;
        run(&api, &mut s, &mut h, 1_001_000, 1_200_000, 1000);
        let st = api.0.lock().unwrap();
        let last = st.renews.last().unwrap();
        assert_eq!(last.2.as_deref(), Some("L0"), "noi lai kem resume_of_lease_id");
        drop(st);
        assert!(h.has(|e| matches!(e, RunnerEvent::ResumeStream(_))));
    }

    #[test]
    fn offline_auto_retry_stops_after_30_minutes_then_manual_retry_works() {
        let (api, mut s, mut h) = rig(900);
        api.0.lock().unwrap().down = true;
        run(&api, &mut s, &mut h, 0, 900_000 + 31 * 60_000, 1000);
        assert!(h.has(|e| matches!(e, RunnerEvent::AutoRetryExhausted)), "het 30 phut tu thu");
        let n = api.0.lock().unwrap().renews.len();
        run(&api, &mut s, &mut h, 900_000 + 31 * 60_000 + 1000, 900_000 + 40 * 60_000, 1000);
        assert_eq!(api.0.lock().unwrap().renews.len(), n, "het tu thu thi khong goi them");
        api.0.lock().unwrap().down = false;
        let now = 900_000 + 41 * 60_000;
        s.manual_retry(now, &mut h);
        run(&api, &mut s, &mut h, now, now + 5000, 1000);
        assert!(h.has(|e| matches!(e, RunnerEvent::ResumeStream(_))), "thu thu cong noi lai duoc");
    }

    #[test]
    fn heartbeat_410_lease_ended_reconnects_with_resume_of() {
        let (api, mut s, mut h) = rig(3600);
        api.0.lock().unwrap().hb_lease_ended = true;
        run(&api, &mut s, &mut h, 0, 70_000, 1000);
        api.0.lock().unwrap().hb_lease_ended = false;
        run(&api, &mut s, &mut h, 71_000, 130_000, 1000);
        let st = api.0.lock().unwrap();
        assert_eq!(st.renews.first().and_then(|r| r.2.clone()).as_deref(), Some("L0"));
    }

    #[test]
    fn end_sends_cumulative_reported_seconds() {
        let (api, mut s, mut h) = rig(3600);
        s.set_reported(0, 125, &mut h);
        s.set_reported(0, 90, &mut h); // khong giam
        let r = s.end().unwrap();
        assert_eq!(r.charged_seconds, 125);
        assert_eq!(api.0.lock().unwrap().ends, vec![("L0".to_string(), 125)]);
        let n = api.0.lock().unwrap().hb.len();
        run(&api, &mut s, &mut h, 0, 200_000, 1000);
        assert_eq!(api.0.lock().unwrap().hb.len(), n, "sau end khong con nhip tim");
    }

    #[test]
    fn start_with_retry_gives_up_after_10_attempts_with_same_request_id() {
        let api = Fake::default();
        api.0.lock().unwrap().start_errs = (0..20).map(|_| lerr(0, "network")).collect();
        let mut waits: Vec<Duration> = vec![];
        let r = start_with_retry(&api, "rid-1", &mut |d| waits.push(d), &|| false);
        assert!(r.is_err());
        let st = api.0.lock().unwrap();
        assert_eq!(st.starts.len(), 10);
        assert!(st.starts.iter().all(|r| r == "rid-1"));
        assert_eq!(waits.len(), 9);
        // equal jitter: moi lan cho trong [cap/2, cap]
        let caps = [2u64, 4, 8, 16, 32, 60, 60, 60, 60];
        for (w, c) in waits.iter().zip(caps) {
            let ms = w.as_millis() as u64;
            assert!(ms >= c * 500 && ms <= c * 1000, "{ms} ngoai [{}, {}]", c * 500, c * 1000);
        }
    }

    #[test]
    fn start_with_retry_succeeds_on_third_try_and_does_not_retry_final_codes() {
        let api = Fake::default();
        api.0.lock().unwrap().start_errs = vec![lerr(0, "network"), lerr(503, "unavailable")];
        let g = start_with_retry(&api, "rid-2", &mut |_| {}, &|| false).unwrap();
        assert_eq!(g.lease_id, "L0");
        assert_eq!(api.0.lock().unwrap().starts.len(), 3);

        for code in ["quota_exhausted", "cap_day", "blocked_v1", "account_locked", "session_revoked", "lease_active"] {
            let api = Fake::default();
            api.0.lock().unwrap().start_errs = vec![lerr(402, code), lerr(402, code)];
            let e = start_with_retry(&api, "rid-3", &mut |_| {}, &|| false).unwrap_err();
            assert_eq!(e.code, code);
            assert_eq!(api.0.lock().unwrap().starts.len(), 1, "{code}: khong thu lai");
        }
    }

    #[test]
    fn start_with_retry_stops_when_cancelled() {
        let api = Fake::default();
        api.0.lock().unwrap().start_errs = (0..20).map(|_| lerr(0, "network")).collect();
        let e = start_with_retry(&api, "rid-4", &mut |_| {}, &|| true).unwrap_err();
        assert_eq!(e.code, "cancelled");
        assert!(api.0.lock().unwrap().starts.is_empty());
    }

    #[test]
    fn temp_key_never_shows_in_debug_output() {
        let g = grant("L0", 60);
        let s = format!("{g:?}");
        assert!(!s.contains("SECRET-KEY-VALUE"), "{s}");
        let ev = format!("{:?}", RunnerEvent::SwitchStream(g));
        assert!(!ev.contains("SECRET-KEY-VALUE"), "{ev}");
    }
}
