//! Do kiem: server lease GIA (khong mang), dong ho gia va mot bo `Sim` noi `Guard` voi `LeaseDriver`.
//! Khong goi Soniox, khong am thanh that. Dung cho test cua crate nay va co the dung lai o noi khac.

use std::collections::HashMap;

use crate::idle::{Action, Guard, RenewDecision};
use crate::lease::{Cmd, Ev, Grant, Lease, LeaseDriver, Rng, Tier, XorShift};
use crate::prefs::Mode;

/// Rng co dinh: luon tra cung mot so thuc (0 = chon can duoi cua jitter, ~1 = can tren).
pub struct FixedRng(pub f64);

impl Rng for FixedRng {
    fn next_u64(&mut self) -> u64 {
        (self.0.clamp(0.0, 0.999_999) * (1u64 << 53) as f64) as u64 * 2048
    }
}

#[derive(Clone, Debug)]
pub struct ReqLog {
    pub at_ms: u64,
    pub kind: &'static str,
}

/// Server lease gia theo API muc 10 cua ADR. Kich ban: chet theo khoang, mat phan hoi sau khi mint,
/// tra ma loi, `retry_after`.
pub struct MockServer {
    /// Cac khoang thoi gian server chet [tu, den).
    pub down: Vec<(u64, u64)>,
    pub max_session_ms: u64,
    /// So khoa da mint that su (idempotent theo request_id).
    pub mints: u32,
    pub renew_calls: u32,
    pub heartbeat_calls: u32,
    pub log: Vec<ReqLog>,
    /// Lan renew dau tien mint xong nhung phan hoi bi mat (de thu request_id).
    pub lose_first_renew_response: bool,
    /// Tra ma loi nghiep vu cho moi renew (vd quota_exhausted).
    pub renew_error: Option<(String, Option<u64>)>,
    minted: HashMap<String, Grant>,
    seq: u32,
}

pub enum RenewReply {
    Ok(Grant),
    Fail {
        code: Option<String>,
        retry_after_ms: Option<u64>,
    },
    /// Khong co phan hoi (mat sau khi mint): driver tu het han 10 s.
    Lost,
}

impl MockServer {
    pub fn new(max_session_ms: u64) -> Self {
        MockServer {
            down: vec![],
            max_session_ms,
            mints: 0,
            renew_calls: 0,
            heartbeat_calls: 0,
            log: vec![],
            lose_first_renew_response: false,
            renew_error: None,
            minted: HashMap::new(),
            seq: 0,
        }
    }

    pub fn is_down(&self, now: u64) -> bool {
        self.down.iter().any(|(a, b)| now >= *a && now < *b)
    }

    pub fn heartbeat(&mut self, now: u64) -> bool {
        self.log.push(ReqLog {
            at_ms: now,
            kind: "heartbeat",
        });
        if self.is_down(now) {
            return false;
        }
        self.heartbeat_calls += 1;
        true
    }

    pub fn renew(&mut self, now: u64, request_id: &str) -> RenewReply {
        self.log.push(ReqLog {
            at_ms: now,
            kind: "renew",
        });
        if self.is_down(now) {
            return RenewReply::Fail {
                code: None,
                retry_after_ms: None,
            };
        }
        self.renew_calls += 1;
        if let Some((c, r)) = &self.renew_error {
            return RenewReply::Fail {
                code: Some(c.clone()),
                retry_after_ms: *r,
            };
        }
        let (g, fresh) = match self.minted.get(request_id) {
            Some(g) => (g.clone(), false),
            None => {
                self.seq += 1;
                self.mints += 1;
                let g = Grant {
                    lease_id: format!("lease-{}", self.seq + 1),
                    max_session_ms: self.max_session_ms,
                };
                self.minted.insert(request_id.to_string(), g.clone());
                (g, true)
            }
        };
        if fresh && self.lose_first_renew_response {
            self.lose_first_renew_response = false;
            return RenewReply::Lost;
        }
        RenewReply::Ok(g)
    }
}

/// Bo mo phong: dong ho gia + Guard + LeaseDriver + MockServer.
pub struct Sim {
    pub now: u64,
    pub guard: Guard,
    pub driver: Option<LeaseDriver>,
    pub server: MockServer,
    pub actions: Vec<(u64, Action)>,
    pub cmds: Vec<(u64, Cmd)>,
    pub stopped_at: Option<u64>,
    pub warns: Vec<(u64, Tier)>,
}

impl Sim {
    /// Phien tai khoan voi lease `lease_ms`, bat dau luc `now = 0`.
    pub fn account(lease_ms: u64, after_min: u32, rng: Box<dyn Rng>) -> Self {
        let mut guard = Guard::new(Mode::Account, Some(after_min));
        guard.start(0);
        let lease = Lease {
            id: "lease-1".into(),
            end_ms: lease_ms,
            len_ms: lease_ms,
        };
        Sim {
            now: 0,
            guard,
            driver: Some(LeaseDriver::new(0, lease, rng)),
            server: MockServer::new(lease_ms),
            actions: vec![],
            cmds: vec![],
            stopped_at: None,
            warns: vec![],
        }
    }

    /// Phien BYOK: khong co lease, khong goi server nao.
    pub fn byok(after_min: Option<u32>) -> Self {
        let mut guard = Guard::new(Mode::Byok, after_min);
        guard.start(0);
        Sim {
            now: 0,
            guard,
            driver: None,
            server: MockServer::new(3_600_000),
            actions: vec![],
            cmds: vec![],
            stopped_at: None,
            warns: vec![],
        }
    }

    pub fn default_rng() -> Box<dyn Rng> {
        Box::new(XorShift(0x9E37_79B9_7F4A_7C15))
    }

    /// Tien dong ho `dt_ms`, chay tick cua Guard va driver, xu ly lenh qua server gia.
    pub fn step(&mut self, dt_ms: u64) {
        self.now += dt_ms;
        let now = self.now;
        let acts = self.guard.tick(now);
        self.take_guard(acts);
        if let Some(d) = self.driver.as_mut() {
            let cmds = d.tick(now);
            self.handle(cmds);
        }
    }

    pub fn run(&mut self, total_ms: u64, step_ms: u64) {
        let end = self.now + total_ms;
        while self.now < end && self.stopped_at.is_none() {
            self.step(step_ms);
        }
    }

    pub fn token(&mut self) {
        let now = self.now;
        let acts = self.guard.on_token(now);
        self.take_guard(acts);
    }

    pub fn answer(&mut self, keep: bool) {
        let now = self.now;
        let acts = self.guard.answer(now, keep);
        self.take_guard(acts);
    }

    fn take_guard(&mut self, acts: Vec<Action>) {
        let now = self.now;
        for a in acts {
            self.actions.push((now, a));
            match a {
                Action::RenewNow => {
                    if let Some(d) = self.driver.as_mut() {
                        let c = d.on(now, Ev::UserAnswer(true));
                        self.handle(c);
                    }
                }
                Action::Stop { .. } => {
                    self.stopped_at = Some(now);
                    if let Some(d) = self.driver.as_mut() {
                        let c = d.on(now, Ev::UserAnswer(false));
                        self.handle(c);
                    }
                }
                _ => {}
            }
        }
    }

    fn handle(&mut self, cmds: Vec<Cmd>) {
        let now = self.now;
        for c in cmds {
            self.cmds.push((now, c.clone()));
            match c {
                Cmd::CheckGate { lease_end_ms } => {
                    let (d, acts) = self.guard.renew_due(now, lease_end_ms);
                    self.take_guard(acts);
                    let more = self
                        .driver
                        .as_mut()
                        .map(|dr| dr.on(now, Ev::Gate(d)))
                        .unwrap_or_default();
                    self.handle(more);
                }
                Cmd::Heartbeat { .. } => {
                    let ok = self.server.heartbeat(now);
                    let ev = if ok {
                        Ev::HeartbeatOk {
                            remaining_seconds: 1,
                            should_renew: false,
                        }
                    } else {
                        Ev::HeartbeatFail
                    };
                    let more = self
                        .driver
                        .as_mut()
                        .map(|dr| dr.on(now, ev))
                        .unwrap_or_default();
                    self.handle(more);
                }
                Cmd::Renew { request_id, .. } => {
                    let ev = match self.server.renew(now, &request_id) {
                        RenewReply::Ok(g) => Some(Ev::RenewOk(g)),
                        RenewReply::Fail {
                            code,
                            retry_after_ms,
                        } => Some(Ev::RenewFail {
                            code,
                            retry_after_ms,
                        }),
                        RenewReply::Lost => None,
                    };
                    if let Some(ev) = ev {
                        let more = self
                            .driver
                            .as_mut()
                            .map(|dr| dr.on(now, ev))
                            .unwrap_or_default();
                        self.handle(more);
                    }
                }
                Cmd::Warn(t) => self.warns.push((now, t)),
                _ => {}
            }
        }
    }

    pub fn count_cmd(&self, f: impl Fn(&Cmd) -> bool) -> usize {
        self.cmds.iter().filter(|(_, c)| f(c)).count()
    }

    pub fn prompts_shown(&self) -> usize {
        self.actions
            .iter()
            .filter(|(_, a)| matches!(a, Action::PromptShown(_)))
            .count()
    }
}

pub fn decision_name(d: RenewDecision) -> &'static str {
    match d {
        RenewDecision::Go => "go",
        RenewDecision::Ask => "ask",
    }
}
