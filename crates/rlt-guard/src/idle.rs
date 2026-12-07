//! Lop 1 (tu dung khi im lang) va cong "can co nguoi" cua lop 2 (spec qt-v1 muc 5 va 6).
//!
//! Logic thuan: moi ham nhan `now_ms` (dong ho tuong) do ben goi cap, khong doc dong ho he thong,
//! nen test dung dong ho gia. Thoi gian la ms theo dong ho tuong (wall clock) de may ngu day
//! thi han chot tuyet doi da qua (AC-QT02.6).

use crate::prefs::Mode;

/// Dem nguoc cua hop thoai: co dinh 60 giay (A-QT3).
pub const PROMPT_MS: u64 = 60_000;
/// "Co hoat dong gan day" cho cong gia han: 300 giay (A-QT4).
pub const RENEW_RECENT_MS: u64 = 300_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromptKind {
    /// "Con ghi khong?" (lop 1).
    Idle,
    /// "Tiep tuc ghi them mot gio?" (lop 2).
    Renew,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    /// Khong token va ca hai nguon duoi nguong am luong.
    Silent,
    /// Co nguon vuot nguong am luong nhung khong co token.
    Noise,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopReason {
    /// `idle_auto_stop`
    Idle,
    /// `renew_declined`
    RenewDeclined,
}

impl StopReason {
    /// Chuoi liet ke gui len server o `/end` (AC-QT06.8, chi la chuoi, khong them truong nao).
    pub fn wire(self) -> &'static str {
        match self {
            StopReason::Idle => "idle_auto_stop",
            StopReason::RenewDeclined => "renew_declined",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prompt {
    pub kind: PromptKind,
    pub body: Body,
    /// So phut im lang de hien trong loi (= T_idle).
    pub silent_min: u32,
    /// Han chot TUYET DOI (ms dong ho tuong). Giao dien tinh so giay con lai tu day, khong dem nhip.
    pub deadline_ms: u64,
    pub total_ms: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    PromptShown(Prompt),
    /// `autoclosed` = dong vi co token toi (AC-QT02.3): giao dien hien dong bao 3 giay.
    PromptClosed {
        autoclosed: bool,
    },
    /// Dung phien ngay (dong luong chu y, luu ban chep). `minutes` de ghi nhan ket thuc.
    Stop {
        reason: StopReason,
        minutes: u32,
    },
    /// Goi `/renew` ngay (nguoi dung dong y hoac co token trong luc dem nguoc, AC-QT06.3).
    RenewNow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenewDecision {
    /// Co hoat dong trong 300 giay cuoi: goi `/renew` tu dong (AC-QT06.1).
    Go,
    /// Khong co: da mo hop thoai, KHONG goi `/renew` (AC-QT06.2).
    Ask,
}

#[derive(Clone, Copy, Debug)]
struct PromptState {
    view: Prompt,
    /// Lop 2 den moc trong luc hop thoai lop 1 dang hien: mot hop thoai, thoa ca hai (AC-QT02.5).
    renew_pending: bool,
}

pub struct Guard {
    mode: Mode,
    after_ms: Option<u64>,
    recording: bool,
    paused: bool,
    stream_open: bool,
    /// Thoi gian im lang da tich luy, chi cong khi dong ho dang chay (muc 5.2).
    idle_ms: u64,
    last_tick: u64,
    /// Moc hoat dong lon nhat (muc 5.1), None neu chua tung co.
    last_activity: Option<u64>,
    /// Co am thanh vuot nguong ma khong co token tu hoat dong gan nhat.
    sound_since_activity: bool,
    prompt: Option<PromptState>,
}

impl Guard {
    pub fn new(mode: Mode, after_min: Option<u32>) -> Self {
        Guard {
            mode,
            after_ms: after_min.map(|m| m as u64 * 60_000),
            recording: false,
            paused: false,
            stream_open: false,
            idle_ms: 0,
            last_tick: 0,
            last_activity: None,
            sound_since_activity: false,
            prompt: None,
        }
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn after_min(&self) -> Option<u32> {
        self.after_ms.map(|m| (m / 60_000) as u32)
    }

    pub fn is_recording(&self) -> bool {
        self.recording
    }

    pub fn prompt(&self) -> Option<Prompt> {
        self.prompt.map(|p| p.view)
    }

    pub fn last_activity(&self) -> Option<u64> {
        self.last_activity
    }

    fn running(&self) -> bool {
        self.recording && !self.paused && self.stream_open && self.prompt.is_none()
    }

    /// Cong don thoi gian da troi qua vao dong ho im lang (neu dang chay), roi cap nhat moc tick.
    fn advance(&mut self, now: u64) {
        let dt = now.saturating_sub(self.last_tick);
        if self.running() {
            self.idle_ms = self.idle_ms.saturating_add(dt);
        }
        if now > self.last_tick {
            self.last_tick = now;
        }
    }

    fn mark_activity(&mut self, now: u64) {
        self.idle_ms = 0;
        self.last_activity = Some(now);
        self.sound_since_activity = false;
    }

    /// Bat dau phien ghi (nguoi dung bam Ghi). Tinh la hoat dong (muc 5.1 so 2).
    pub fn start(&mut self, now: u64) {
        self.recording = true;
        self.paused = false;
        self.stream_open = true;
        self.prompt = None;
        self.last_tick = now;
        self.mark_activity(now);
    }

    /// Dung phien (nguoi dung hoac tu dung): xoa hop thoai, khong con dong ho.
    pub fn stop(&mut self) {
        self.recording = false;
        self.paused = false;
        self.stream_open = false;
        self.prompt = None;
        self.idle_ms = 0;
    }

    pub fn set_paused(&mut self, now: u64, paused: bool) {
        self.advance(now);
        if self.paused && !paused {
            // Tiep tuc sau tam dung: tinh la hoat dong (muc 5.1 so 2).
            self.mark_activity(now);
        }
        self.paused = paused;
    }

    pub fn set_stream_open(&mut self, now: u64, open: bool) {
        self.advance(now);
        self.stream_open = open;
    }

    /// Co token (ban chep hoac ban dich, ke ca chua chot) tu bat ky nguon nao.
    pub fn on_token(&mut self, now: u64) -> Vec<Action> {
        self.advance(now);
        if !self.recording {
            return vec![];
        }
        self.mark_activity(now);
        let mut out = vec![];
        if let Some(p) = self.prompt.take() {
            out.push(Action::PromptClosed { autoclosed: true });
            // Lop 2: co token trong luc dem nguoc thi goi /renew ngay (AC-QT06.3).
            if p.view.kind == PromptKind::Renew || p.renew_pending {
                out.push(Action::RenewNow);
            }
        }
        out
    }

    /// Muc am thanh cuc bo cua bat ky nguon nao. `above` = vuot nguong (A-QT12, chua do).
    /// Chi la hoat dong khi KHONG co luong mo (muc 5.1 so 3); neu co luong thi chi dung de phan loai loi.
    pub fn on_level(&mut self, now: u64, above: bool) {
        self.advance(now);
        if !self.recording || self.paused || !above {
            return;
        }
        if !self.stream_open {
            self.mark_activity(now);
        } else {
            self.sound_since_activity = true;
        }
    }

    /// Doi thoi gian tu dung; ap dung trong <= 5 giay va KHONG dat lai ve 0 (AC-QT04.5).
    pub fn set_after(&mut self, now: u64, after_min: Option<u32>) {
        self.advance(now);
        self.after_ms = after_min.map(|m| m as u64 * 60_000);
        // Ha nguong xuong duoi muc im lang da troi qua: cho du 60 giay dem nguoc, khong dung ngay.
        if let Some(a) = self.after_ms {
            self.idle_ms = self.idle_ms.min(a);
        }
    }

    pub fn set_mode(&mut self, now: u64, mode: Mode, after_min: Option<u32>) {
        self.advance(now);
        self.mode = mode;
        self.after_ms = after_min.map(|m| m as u64 * 60_000);
        if let Some(a) = self.after_ms {
            self.idle_ms = self.idle_ms.min(a);
        }
    }

    /// Nguoi dung tra loi hop thoai. `keep` = "Tiep tuc ghi".
    pub fn answer(&mut self, now: u64, keep: bool) -> Vec<Action> {
        self.advance(now);
        let Some(p) = self.prompt.take() else {
            return vec![];
        };
        if keep {
            self.mark_activity(now);
            let mut out = vec![Action::PromptClosed { autoclosed: false }];
            if p.view.kind == PromptKind::Renew || p.renew_pending {
                out.push(Action::RenewNow);
            }
            out
        } else {
            let reason = reason_of(p.view.kind);
            self.recording = false;
            vec![
                Action::PromptClosed { autoclosed: false },
                Action::Stop {
                    reason,
                    minutes: p.view.silent_min,
                },
            ]
        }
    }

    /// Lop 2: toi moc gia han. `lease_end_ms` = het lease hien tai (None khi sap xin lease moi sau
    /// `lease_expired_offline`, AC-QT06.7: han chot khi do la 60 giay day du).
    pub fn renew_due(
        &mut self,
        now: u64,
        lease_end_ms: Option<u64>,
    ) -> (RenewDecision, Vec<Action>) {
        self.advance(now);
        let recent = self
            .last_activity
            .map(|t| now.saturating_sub(t) <= RENEW_RECENT_MS)
            .unwrap_or(false);
        if recent {
            return (RenewDecision::Go, vec![]);
        }
        // AC-QT06.6: dem nguoc = min(60 s, con lai toi lease_end tru 60 s), de con cho goi /renew.
        let total = match lease_end_ms {
            Some(end) => PROMPT_MS.min(end.saturating_sub(now).saturating_sub(60_000)),
            None => PROMPT_MS,
        };
        let deadline = now + total;
        if let Some(p) = self.prompt.as_mut() {
            // AC-QT02.5: chi mot hop thoai; han chot la han den som hon.
            p.renew_pending = true;
            if deadline < p.view.deadline_ms {
                p.view.deadline_ms = deadline;
                p.view.total_ms = total;
            }
            return (RenewDecision::Ask, vec![]);
        }
        let view = Prompt {
            kind: PromptKind::Renew,
            body: self.body(),
            silent_min: self.silent_min_from(now),
            deadline_ms: deadline,
            total_ms: total,
        };
        self.prompt = Some(PromptState {
            view,
            renew_pending: true,
        });
        (RenewDecision::Ask, vec![Action::PromptShown(view)])
    }

    fn body(&self) -> Body {
        if self.sound_since_activity {
            Body::Noise
        } else {
            Body::Silent
        }
    }

    fn silent_min_from(&self, now: u64) -> u32 {
        let since = match self.last_activity {
            Some(t) => now.saturating_sub(t),
            None => self.idle_ms,
        };
        (since / 60_000) as u32
    }

    /// Goi dinh ky (moi <= 1 giay). Mo hop thoai khi het T_idle; dung khi qua han chot.
    pub fn tick(&mut self, now: u64) -> Vec<Action> {
        self.advance(now);
        if !self.recording {
            return vec![];
        }
        if let Some(p) = self.prompt {
            if now >= p.view.deadline_ms {
                let reason = reason_of(p.view.kind);
                self.prompt = None;
                self.recording = false;
                return vec![
                    Action::PromptClosed { autoclosed: false },
                    Action::Stop {
                        reason,
                        minutes: p.view.silent_min,
                    },
                ];
            }
            return vec![];
        }
        let Some(after) = self.after_ms else {
            return vec![];
        };
        if self.paused || !self.stream_open || self.idle_ms < after {
            return vec![];
        }
        // Het T_idle. Phan vuot qua T_idle da troi qua (may ngu, app treo) tru vao 60 giay dem nguoc.
        let over = self.idle_ms - after;
        if over >= PROMPT_MS {
            // AC-QT02.6: da qua han chot tuyet doi thi dung ngay, khong mo dem nguoc moi.
            self.recording = false;
            return vec![Action::Stop {
                reason: StopReason::Idle,
                minutes: (after / 60_000) as u32,
            }];
        }
        let view = Prompt {
            kind: PromptKind::Idle,
            body: self.body(),
            silent_min: (after / 60_000) as u32,
            deadline_ms: now + PROMPT_MS - over,
            total_ms: PROMPT_MS,
        };
        self.prompt = Some(PromptState {
            view,
            renew_pending: false,
        });
        vec![Action::PromptShown(view)]
    }
}

fn reason_of(kind: PromptKind) -> StopReason {
    match kind {
        PromptKind::Idle => StopReason::Idle,
        PromptKind::Renew => StopReason::RenewDeclined,
    }
}
