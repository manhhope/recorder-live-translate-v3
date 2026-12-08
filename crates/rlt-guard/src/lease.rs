//! Bo may lease phia app (ADR thuong mai B muc 19): gia han som, thu lai co jitter, canh bao 3 nhip,
//! het lease thi `lease_expired_offline` va tu noi lai toi da 30 phut.
//!
//! Day la bo may TRANG THAI THUAN: moi `tick(now)` / `on(event)` tra ve danh sach `Cmd` ma ben goi phai
//! thuc hien (goi HTTP, doi luong, hien canh bao). Khong co mang o day, nen kiem duoc bang dong ho gia
//! va server lease gia (`testing.rs`). Viec noi voi `/v1/lease` that la viec cua chu (spec qt-v1).
//!
//! Cong "can co nguoi" (lop 2) la `Cmd::CheckGate`: truoc lan goi `/renew` dau tien, ben goi hoi
//! `Guard::renew_due` roi bao lai bang `Ev::Gate`. Khong doi bo so Q-M1.

use crate::idle::RenewDecision;

/// Gia han som khi con 600 giay (Q-M1).
pub const M_RENEW_MS: u64 = 600_000;
/// Jitter them cho moc gia han: U(0, 30 s).
pub const RENEW_JITTER_MS: u64 = 30_000;
/// Thoi han moi lan thu (bang connect_timeout hien co).
pub const ATTEMPT_TIMEOUT_MS: u64 = 10_000;
/// Toi da 10 lan thu o giai doan nhanh.
pub const FAST_ATTEMPTS: u32 = 10;
/// Nhip tim 60 giay, thoi han 10 giay.
pub const HEARTBEAT_MS: u64 = 60_000;
pub const HEARTBEAT_TIMEOUT_MS: u64 = 10_000;
/// Canh bao bac 1 sau 3 nhip tim loi lien tiep.
pub const HB_WARN_FAILS: u32 = 3;
/// Khoa gia han som song them 60 giay so voi M_renew: 660 giay.
pub const EARLY_KEY_EXTRA_S: u32 = 60;
/// Tu noi lai toi da 30 phut sau khi lease het.
pub const OFFLINE_AUTO_MS: u64 = 30 * 60_000;

const FAST_CAPS_S: [u64; 9] = [2, 4, 8, 16, 32, 60, 60, 60, 60];
const OFFLINE_CAPS_S: [u64; 4] = [15, 30, 60, 60];

pub trait Rng {
    fn next_u64(&mut self) -> u64;
    /// So thuc trong [0, 1).
    fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Bo sinh so gia ngau nhien xorshift64*, du cho jitter va request_id (khong dung cho bi mat).
pub struct XorShift(pub u64);

impl Rng for XorShift {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0.max(1);
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

/// equal jitter: cho = tran/2 + U(0, tran/2).
pub fn equal_jitter_ms(cap_s: u64, rng: &mut dyn Rng) -> u64 {
    let cap = cap_s * 1000;
    cap / 2 + (rng.unit() * (cap / 2) as f64) as u64
}

/// Bien gia han som theo do dai lease: 600 s, lease < 1200 s thi max(120 s, mot nua).
pub fn m_renew_ms(lease_ms: u64) -> u64 {
    if lease_ms >= 2 * M_RENEW_MS {
        M_RENEW_MS
    } else {
        (lease_ms / 2).max(120_000)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lease {
    pub id: String,
    pub end_ms: u64,
    pub len_ms: u64,
}

/// Ket qua `renew` thanh cong. Khoa tam nam o ben goi (bo nho, khong ghi dia).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grant {
    pub lease_id: String,
    pub max_session_ms: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    /// Bac 0: 1 den 2 nhip loi, chi bieu tuong nho.
    Icon,
    /// Bac 1: 3 nhip loi, thong bao khong chan.
    Notice,
    /// Bac 2: lease con <= 600 s ma chua gia han duoc.
    Bar,
    /// Bac 3: nhu bac 2 nhung con < 120 s.
    Urgent,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Hoi `Guard::renew_due`, tra loi bang `Ev::Gate`.
    CheckGate {
        lease_end_ms: Option<u64>,
    },
    Heartbeat {
        lease_id: String,
        reported_seconds: u64,
    },
    /// Goi `/renew`. `request_id` giu nguyen qua cac lan thu (idempotent).
    Renew {
        lease_id: String,
        request_id: String,
        resume_of: Option<String>,
        reported_seconds: u64,
        expires_in_seconds: u32,
    },
    /// Co khoa cho luong ke tiep (giu trong bo nho).
    NextLeaseReady {
        lease_id: String,
    },
    /// Toi bien lease: chuyen sang luong ke tiep.
    SwitchStream {
        lease_id: String,
    },
    /// Server ve sau `lease_expired_offline`: mo luong moi (phien van la mot trong lich su).
    ResumeStream {
        lease_id: String,
    },
    Warn(Tier),
    ClearWarn,
    /// Het lease ma chua co khoa moi: luong dong, ghi tiep am thanh cuc bo, dau khoang trong phu de.
    Offline {
        since_ms: u64,
    },
    /// Het 30 phut tu thu: chuyen sang thu thu cong.
    AutoRetryExhausted,
    /// Ma khong thu lai (quota_exhausted, blocked_v1, session_revoked, account_locked).
    Fatal {
        code: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ev {
    Gate(RenewDecision),
    /// Nguoi dung tra loi hop thoai lop 2 (hoac co token: `true`).
    UserAnswer(bool),
    HeartbeatOk {
        remaining_seconds: i64,
        should_renew: bool,
    },
    HeartbeatFail,
    /// `lease_ended`: server dong lease theo TTL trong luc chet.
    HeartbeatLeaseEnded,
    RenewOk(Grant),
    RenewFail {
        code: Option<String>,
        retry_after_ms: Option<u64>,
    },
    /// So giay luong da gui (tich luy, don dieu tang).
    Reported(u64),
    /// Thu thu cong (nut "Thu lai ngay", lay lai tieu diem, mang doi).
    ManualRetry,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum St {
    /// Dang cho toi moc gia han.
    Active,
    /// Da phat `CheckGate`, cho `Ev::Gate`.
    Gate,
    /// Hop thoai lop 2 dang hien.
    Asking,
    /// Mot lan goi `/renew` dang bay.
    Renewing {
        started: u64,
    },
    Backoff {
        until: u64,
    },
    /// `lease_expired_offline`.
    Offline,
    /// Nguoi dung tu choi (guard se dung phien).
    Declined,
    Failed,
}

const NONE_CODES: [&str; 4] = [
    "quota_exhausted",
    "blocked_v1",
    "session_revoked",
    "account_locked",
];

pub struct LeaseDriver {
    cur: Lease,
    next: Option<Grant>,
    st: St,
    due_ms: u64,
    request_id: String,
    resume_of: Option<String>,
    attempts: u32,
    /// So giay luong tich luy cua CA PHIEN (tang theo dong ho app, khong reset khi sang lease moi).
    reported: u64,
    /// Moc `reported` luc lease hien tai bat dau (0 voi lease dau; gan `reported` sau khi noi lai bang
    /// `resume_of`). May chu coi `reported_seconds` la so giay cua RIENG lease do, nen chi gui `reported - base`.
    reported_base: u64,
    next_hb: u64,
    hb_inflight: Option<u64>,
    hb_fails: u32,
    tier: Option<Tier>,
    offline_since: u64,
    offline_retries: u32,
    next_retry: u64,
    gate_passed: bool,
    auto_exhausted: bool,
    manual: bool,
    rng: Box<dyn Rng>,
}

impl LeaseDriver {
    pub fn new(now: u64, lease: Lease, mut rng: Box<dyn Rng>) -> Self {
        let due = due_for(&lease, &mut *rng);
        let req = new_request_id(&mut *rng);
        LeaseDriver {
            cur: lease,
            next: None,
            st: St::Active,
            due_ms: due,
            request_id: req,
            resume_of: None,
            attempts: 0,
            reported: 0,
            reported_base: 0,
            next_hb: now + HEARTBEAT_MS,
            hb_inflight: None,
            hb_fails: 0,
            tier: None,
            offline_since: 0,
            offline_retries: 0,
            next_retry: 0,
            gate_passed: false,
            auto_exhausted: false,
            manual: false,
            rng,
        }
    }

    pub fn lease(&self) -> &Lease {
        &self.cur
    }
    pub fn due_ms(&self) -> u64 {
        self.due_ms
    }
    pub fn has_next(&self) -> bool {
        self.next.is_some()
    }
    /// Dang trong tinh trang het lease chua noi lai (ke ca luc dang hoi nguoi hoac dang goi renew noi lai).
    pub fn is_offline(&self) -> bool {
        self.resume_of.is_some()
    }
    pub fn is_declined(&self) -> bool {
        self.st == St::Declined
    }
    pub fn heartbeat_fails(&self) -> u32 {
        self.hb_fails
    }
    /// Moc `reported` luc lease hien tai bat dau.
    pub fn reported_base(&self) -> u64 {
        self.reported_base
    }
    /// So giay luong cua RIENG lease hien tai (cumulative `reported` tru moc luc lease nay bat dau).
    pub fn lease_reported(&self) -> u64 {
        self.reported.saturating_sub(self.reported_base)
    }

    pub fn on(&mut self, now: u64, ev: Ev) -> Vec<Cmd> {
        let mut out = vec![];
        match ev {
            Ev::Reported(s) => self.reported = self.reported.max(s),
            Ev::Gate(d) => {
                if self.st == St::Gate {
                    match d {
                        RenewDecision::Go => self.begin_attempt(now, &mut out),
                        RenewDecision::Ask => self.st = St::Asking,
                    }
                }
            }
            Ev::UserAnswer(keep) => {
                if self.st == St::Asking {
                    if keep {
                        self.begin_attempt(now, &mut out);
                    } else {
                        self.st = St::Declined;
                    }
                }
            }
            Ev::HeartbeatOk { .. } => {
                // should_renew chi la goi y (AC-QT06.5): dong ho trong app moi la chuan, khong ra lenh gia han.
                self.hb_inflight = None;
                self.hb_fails = 0;
            }
            Ev::HeartbeatFail => {
                if self.hb_inflight.take().is_some() {
                    self.hb_fails += 1;
                }
            }
            Ev::HeartbeatLeaseEnded => {
                self.hb_inflight = None;
                // Lease bi dong theo TTL trong luc server chet: gia han kem resume_of_lease_id (19.4).
                if self.st != St::Offline {
                    self.enter_offline(now, now, &mut out);
                }
            }
            Ev::RenewOk(g) => {
                if matches!(self.st, St::Renewing { .. }) {
                    self.renew_ok(now, g, &mut out);
                }
            }
            Ev::RenewFail {
                code,
                retry_after_ms,
            } => {
                if matches!(self.st, St::Renewing { .. }) {
                    self.renew_fail(now, code, retry_after_ms, &mut out);
                }
            }
            Ev::ManualRetry => {
                if self.st == St::Offline {
                    self.next_retry = now;
                    self.auto_exhausted = false;
                    self.manual = true;
                }
            }
        }
        self.update_warn(now, &mut out);
        out
    }

    pub fn tick(&mut self, now: u64) -> Vec<Cmd> {
        let mut out = vec![];
        // Nhip tim: thoi han 10 s, khong thu lai giua hai nhip.
        if let Some(t) = self.hb_inflight {
            if now.saturating_sub(t) >= HEARTBEAT_TIMEOUT_MS {
                self.hb_inflight = None;
                self.hb_fails += 1;
            }
        }
        if self.st != St::Offline && self.hb_inflight.is_none() && now >= self.next_hb {
            self.next_hb = now + HEARTBEAT_MS;
            self.hb_inflight = Some(now);
            out.push(Cmd::Heartbeat {
                lease_id: self.cur.id.clone(),
                reported_seconds: self.lease_reported(),
            });
        }
        // Bien lease.
        if !matches!(self.st, St::Offline | St::Declined | St::Failed) && now >= self.cur.end_ms {
            if let Some(g) = self.next.take() {
                let start = self.cur.end_ms;
                self.cur = Lease {
                    id: g.lease_id.clone(),
                    end_ms: start + g.max_session_ms,
                    len_ms: g.max_session_ms,
                };
                self.due_ms = due_for(&self.cur, &mut *self.rng);
                self.st = St::Active;
                self.attempts = 0;
                self.hb_fails = 0;
                out.push(Cmd::SwitchStream {
                    lease_id: g.lease_id,
                });
            } else {
                let since = self.cur.end_ms;
                self.enter_offline(now, since, &mut out);
            }
        }
        match self.st.clone() {
            St::Active => {
                if self.next.is_none() && now >= self.due_ms {
                    self.st = St::Gate;
                    out.push(Cmd::CheckGate {
                        lease_end_ms: Some(self.cur.end_ms),
                    });
                }
            }
            St::Renewing { started } => {
                if now.saturating_sub(started) >= ATTEMPT_TIMEOUT_MS {
                    self.renew_fail(now, None, None, &mut out);
                }
            }
            St::Backoff { until } => {
                if now >= until {
                    self.send_renew(now, &mut out);
                }
            }
            St::Offline => self.tick_offline(now, &mut out),
            St::Gate | St::Asking | St::Declined | St::Failed => {}
        }
        self.update_warn(now, &mut out);
        out
    }

    fn enter_offline(&mut self, now: u64, since: u64, out: &mut Vec<Cmd>) {
        self.st = St::Offline;
        self.offline_since = since;
        self.offline_retries = 0;
        self.next_retry = now;
        self.gate_passed = false;
        self.auto_exhausted = false;
        self.manual = false;
        self.resume_of = Some(self.cur.id.clone());
        self.attempts = 0;
        self.request_id = new_request_id(&mut *self.rng);
        out.push(Cmd::Offline { since_ms: since });
    }

    fn tick_offline(&mut self, now: u64, out: &mut Vec<Cmd>) {
        if self.auto_exhausted || now < self.next_retry {
            return;
        }
        if !self.manual && now.saturating_sub(self.offline_since) > OFFLINE_AUTO_MS {
            self.auto_exhausted = true;
            out.push(Cmd::AutoRetryExhausted);
            return;
        }
        if !self.gate_passed {
            // AC-QT06.7: khong co hoat dong (ke ca am thanh cuc bo) thi hoi nguoi truoc khi xin lease moi.
            self.st = St::Gate;
            out.push(Cmd::CheckGate { lease_end_ms: None });
            return;
        }
        self.send_renew(now, out);
    }

    fn begin_attempt(&mut self, now: u64, out: &mut Vec<Cmd>) {
        if self.resume_of.is_some() {
            self.gate_passed = true;
        }
        self.send_renew(now, out);
    }

    fn send_renew(&mut self, now: u64, out: &mut Vec<Cmd>) {
        self.st = St::Renewing { started: now };
        self.manual = false;
        let early = self.resume_of.is_none();
        let m = m_renew_ms(self.cur.len_ms);
        out.push(Cmd::Renew {
            lease_id: self.cur.id.clone(),
            request_id: self.request_id.clone(),
            resume_of: self.resume_of.clone(),
            reported_seconds: self.lease_reported(),
            // Khoa gia han som song du lau de dung: M_renew + 60 = 660 s; lease dau/noi lai thi 60 s.
            expires_in_seconds: if early {
                (m / 1000) as u32 + EARLY_KEY_EXTRA_S
            } else {
                60
            },
        });
    }

    fn renew_ok(&mut self, now: u64, g: Grant, out: &mut Vec<Cmd>) {
        self.attempts = 0;
        self.hb_fails = 0;
        self.request_id = new_request_id(&mut *self.rng);
        if self.resume_of.take().is_some() {
            // Noi lai sau khi het lease: mo luong moi ngay. Lease moi bat dau tu 0 giay o may chu (RV-L1).
            self.reported_base = self.reported;
            self.cur = Lease {
                id: g.lease_id.clone(),
                end_ms: now + g.max_session_ms,
                len_ms: g.max_session_ms,
            };
            self.due_ms = due_for(&self.cur, &mut *self.rng);
            self.st = St::Active;
            self.next_hb = now + HEARTBEAT_MS;
            self.hb_inflight = None;
            self.gate_passed = false;
            out.push(Cmd::ResumeStream {
                lease_id: g.lease_id,
            });
        } else {
            out.push(Cmd::NextLeaseReady {
                lease_id: g.lease_id.clone(),
            });
            self.next = Some(g);
            self.st = St::Active;
        }
    }

    fn renew_fail(
        &mut self,
        now: u64,
        code: Option<String>,
        retry_after_ms: Option<u64>,
        out: &mut Vec<Cmd>,
    ) {
        if let Some(c) = &code {
            if NONE_CODES.contains(&c.as_str()) {
                self.st = St::Failed;
                out.push(Cmd::Fatal { code: c.clone() });
                return;
            }
        }
        self.attempts += 1;
        let backoff = if self.resume_of.is_some() {
            let cap = OFFLINE_CAPS_S[(self.offline_retries as usize).min(OFFLINE_CAPS_S.len() - 1)];
            self.offline_retries += 1;
            equal_jitter_ms(cap, &mut *self.rng)
        } else if self.attempts < FAST_ATTEMPTS {
            equal_jitter_ms(
                FAST_CAPS_S[(self.attempts as usize - 1).min(FAST_CAPS_S.len() - 1)],
                &mut *self.rng,
            )
        } else {
            // Giai doan cham: moi 60 s cong tru 10 s.
            50_000 + (self.rng.unit() * 20_000.0) as u64
        };
        let wait = backoff.max(retry_after_ms.unwrap_or(0));
        if self.resume_of.is_some() {
            self.st = St::Offline;
            self.next_retry = now + wait;
        } else {
            self.st = St::Backoff { until: now + wait };
        }
    }

    fn update_warn(&mut self, now: u64, out: &mut Vec<Cmd>) {
        let remaining = self.cur.end_ms.saturating_sub(now);
        let waiting_user = matches!(self.st, St::Gate | St::Asking);
        let want = if self.st == St::Offline || self.st == St::Failed {
            None
        } else if self.next.is_none()
            && !waiting_user
            && remaining <= M_RENEW_MS
            && self.attempts > 0
        {
            Some(if remaining < 120_000 {
                Tier::Urgent
            } else {
                Tier::Bar
            })
        } else if self.hb_fails >= HB_WARN_FAILS {
            Some(Tier::Notice)
        } else if self.hb_fails >= 1 {
            Some(Tier::Icon)
        } else {
            None
        };
        if want != self.tier {
            self.tier = want;
            out.push(match want {
                Some(t) => Cmd::Warn(t),
                None => Cmd::ClearWarn,
            });
        }
    }
}

fn due_for(l: &Lease, rng: &mut dyn Rng) -> u64 {
    let m = m_renew_ms(l.len_ms);
    let jit = (rng.unit() * RENEW_JITTER_MS as f64) as u64;
    l.end_ms.saturating_sub(m + jit)
}

fn new_request_id(rng: &mut dyn Rng) -> String {
    format!("{:016x}{:016x}", rng.next_u64(), rng.next_u64())
}
