//! May trang thai mot luot hoi Javis (ADR-25 D4, D7) va hai bo gioi han: 1 luot dong thoi moi cuoc tro chuyen,
//! 6 luot moi phut. Ham thuan, nhan thoi gian tu ben goi (de test bang dong ho gia).

use std::collections::{HashSet, VecDeque};

pub const STILL_WORKING_AFTER_MS: u64 = 60_000;
pub const DEADLINE_MS: u64 = 905_000; // 900 s + 5 s
pub const MAX_TURNS_PER_MINUTE: usize = 6;
pub const RATE_WINDOW_MS: u64 = 60_000;
pub const TURN_LIMIT_PER_CHAT: u32 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnState {
    Queued,
    Connecting,
    Waiting,
    StillWorking,
    Answered,
    BrainOk,
    BrainWrong,
    BrainUnconfirmed,
    FailedServer,
    FailedHttp,
    Cancelled,
    TimedOut,
    Lost,
}

impl TurnState {
    /// Gia tri luu o cot `ai_javis_turns.turn_state` (CHECK cua V20).
    pub fn as_db(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Connecting => "connecting",
            Self::Waiting => "waiting",
            Self::StillWorking => "still_working",
            Self::Answered => "answered",
            Self::BrainOk => "brain_ok",
            Self::BrainWrong => "brain_wrong",
            Self::BrainUnconfirmed => "brain_unconfirmed",
            Self::FailedServer => "failed_server",
            Self::FailedHttp => "failed_http",
            Self::Cancelled => "cancelled",
            Self::TimedOut => "timed_out",
            Self::Lost => "lost",
        }
    }

    /// `answered` chua la cuoi: con buoc kiem brain sau luot (D4).
    pub fn is_terminal(self) -> bool {
        !matches!(
            self,
            Self::Queued | Self::Connecting | Self::Waiting | Self::StillWorking | Self::Answered
        )
    }

    /// Cac chuyen hop le. Moi trang thai cuoi khong chuyen di dau nua.
    pub fn can_go(self, to: TurnState) -> bool {
        use TurnState::*;
        if self.is_terminal() {
            return false;
        }
        match self {
            Queued => matches!(to, Connecting | Cancelled),
            Connecting => matches!(to, Waiting | FailedHttp | Lost | Cancelled | TimedOut),
            Waiting => matches!(
                to,
                StillWorking | Answered | FailedServer | Lost | Cancelled | TimedOut
            ),
            StillWorking => matches!(to, Answered | FailedServer | Lost | Cancelled | TimedOut),
            Answered => matches!(to, BrainOk | BrainWrong | BrainUnconfirmed),
            _ => false,
        }
    }
}

/// Dong ho trong luot: "Still working" sau 60 s im lang, het han sau 905 s.
pub fn phase_for_elapsed(elapsed_ms: u64) -> Option<TurnState> {
    if elapsed_ms >= DEADLINE_MS {
        Some(TurnState::TimedOut)
    } else if elapsed_ms >= STILL_WORKING_AFTER_MS {
        Some(TurnState::StillWorking)
    } else {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LimitError {
    /// Da co mot luot dang chay trong cuoc tro chuyen nay.
    Busy,
    /// Qua 6 luot trong 60 s; `retry_after_ms` la thoi gian cho.
    RateLimited { retry_after_ms: u64 },
    /// Cuoc tro chuyen da du 100 luot.
    ChatFull,
}

#[derive(Debug, Default)]
pub struct Limits {
    active: HashSet<i64>,
    starts: VecDeque<u64>,
}

impl Limits {
    pub fn new() -> Self {
        Self::default()
    }

    /// Dang ky bat dau mot luot; neu duoc, phai goi `finish(chat)` khi luot ket thuc (kieu RAII do ben goi lo).
    pub fn try_start(
        &mut self,
        chat: i64,
        turns_so_far: u32,
        now_ms: u64,
    ) -> Result<(), LimitError> {
        if turns_so_far >= TURN_LIMIT_PER_CHAT {
            return Err(LimitError::ChatFull);
        }
        if self.active.contains(&chat) {
            return Err(LimitError::Busy);
        }
        while self
            .starts
            .front()
            .is_some_and(|t| now_ms.saturating_sub(*t) >= RATE_WINDOW_MS)
        {
            self.starts.pop_front();
        }
        if self.starts.len() >= MAX_TURNS_PER_MINUTE {
            let oldest = *self.starts.front().expect("non-empty");
            return Err(LimitError::RateLimited {
                retry_after_ms: RATE_WINDOW_MS - now_ms.saturating_sub(oldest),
            });
        }
        self.starts.push_back(now_ms);
        self.active.insert(chat);
        Ok(())
    }

    pub fn finish(&mut self, chat: i64) {
        self.active.remove(&chat);
    }

    pub fn is_active(&self, chat: i64) -> bool {
        self.active.contains(&chat)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use TurnState::*;

    const ALL: [TurnState; 13] = [
        Queued,
        Connecting,
        Waiting,
        StillWorking,
        Answered,
        BrainOk,
        BrainWrong,
        BrainUnconfirmed,
        FailedServer,
        FailedHttp,
        Cancelled,
        TimedOut,
        Lost,
    ];

    #[test]
    fn db_strings_are_unique_and_match_the_v20_check_list() {
        let allowed = [
            "queued",
            "connecting",
            "waiting",
            "still_working",
            "answered",
            "brain_ok",
            "brain_wrong",
            "brain_unconfirmed",
            "failed_server",
            "failed_http",
            "cancelled",
            "timed_out",
            "lost",
        ];
        let got: HashSet<&str> = ALL.iter().map(|s| s.as_db()).collect();
        assert_eq!(got.len(), 13);
        for g in got {
            assert!(allowed.contains(&g), "{g}");
        }
    }

    #[test]
    fn happy_path_is_valid_and_terminal_states_are_final() {
        assert!(Queued.can_go(Connecting));
        assert!(Connecting.can_go(Waiting));
        assert!(Waiting.can_go(StillWorking));
        assert!(StillWorking.can_go(Answered));
        assert!(Answered.can_go(BrainOk));
        assert!(Answered.can_go(BrainWrong));
        assert!(Answered.can_go(BrainUnconfirmed));
        for t in ALL.into_iter().filter(|s| s.is_terminal()) {
            for to in ALL {
                assert!(!t.can_go(to), "{t:?} -> {to:?}");
            }
        }
    }

    #[test]
    fn answered_is_not_terminal_and_cannot_fail_or_cancel() {
        assert!(!Answered.is_terminal());
        for to in [Cancelled, TimedOut, Lost, FailedServer, FailedHttp] {
            assert!(!Answered.can_go(to), "{to:?}");
        }
    }

    #[test]
    fn cannot_skip_connecting_or_go_backwards() {
        assert!(!Queued.can_go(Waiting));
        assert!(!Waiting.can_go(Connecting));
        assert!(!StillWorking.can_go(Waiting));
    }

    #[test]
    fn clock_thresholds() {
        assert_eq!(phase_for_elapsed(59_999), None);
        assert_eq!(phase_for_elapsed(60_000), Some(StillWorking));
        assert_eq!(phase_for_elapsed(904_999), Some(StillWorking));
        assert_eq!(phase_for_elapsed(905_000), Some(TimedOut));
    }

    #[test]
    fn one_turn_at_a_time_per_chat_but_other_chats_are_free() {
        let mut l = Limits::new();
        assert!(l.try_start(1, 0, 0).is_ok());
        assert_eq!(l.try_start(1, 0, 1), Err(LimitError::Busy));
        assert!(l.try_start(2, 0, 2).is_ok());
        l.finish(1);
        assert!(l.try_start(1, 1, 3).is_ok());
    }

    #[test]
    fn seventh_turn_in_a_minute_is_rate_limited_then_frees_up() {
        let mut l = Limits::new();
        for i in 0..6 {
            assert!(l.try_start(i, 0, i as u64 * 1000).is_ok());
            l.finish(i);
        }
        assert_eq!(
            l.try_start(99, 0, 6_000),
            Err(LimitError::RateLimited {
                retry_after_ms: 54_000
            })
        );
        assert!(l.try_start(99, 0, 60_000).is_ok());
    }

    #[test]
    fn chat_with_100_turns_is_full() {
        let mut l = Limits::new();
        assert_eq!(l.try_start(1, 100, 0), Err(LimitError::ChatFull));
        assert!(l.try_start(1, 99, 0).is_ok());
    }

    #[test]
    fn rejected_start_does_not_consume_a_rate_slot() {
        let mut l = Limits::new();
        l.try_start(1, 0, 0).unwrap();
        for _ in 0..20 {
            assert_eq!(l.try_start(1, 0, 10), Err(LimitError::Busy));
        }
        l.finish(1);
        for i in 0..5 {
            l.try_start(10 + i, 0, 20).unwrap();
            l.finish(10 + i);
        }
        assert!(l.try_start(50, 0, 30).is_err());
    }
}
