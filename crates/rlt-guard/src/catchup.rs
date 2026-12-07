//! Bo dem bu am thanh (quyet dinh Q-M2): giu khoang 10 phut am thanh cuoi khi mat lien lac voi server
//! lease, de khi noi lai thi gui bu phu de. PCM 16 kHz mono 16 bit = 32.000 byte moi giay.
//!
//! Gioi han cung cua spec qt-v1 (A-QT11, C-3): neu nguoi dung dung (hoac tu dung) trong luc dang mat
//! lien lac thi bo dem BI BO, khong gui bu, vi gui bu la mo them luong tinh tien sau lenh dung.

use std::collections::VecDeque;

/// Byte moi giay cua PCM 16 kHz mono s16.
pub const BYTES_PER_SEC: usize = 32_000;
/// Khoang 10 phut = 19,2 MB (Q-M2).
pub const CAP_BYTES: usize = 10 * 60 * BYTES_PER_SEC;

/// Ke hoach gui bu khi noi lai.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replay {
    /// Am thanh can gui (cu nhat truoc).
    pub pcm: Vec<u8>,
    /// Moc bat dau (ms tu dau phien) cua `pcm`.
    pub from_ms: u64,
    /// Moc ket thuc (ms).
    pub to_ms: u64,
    /// Phan bi mat vi bo dem day: dau "khoang trong phu de" tu `gap_from_ms` den `from_ms`.
    pub gap_before_ms: Option<(u64, u64)>,
}

pub struct CatchupBuffer {
    chunks: VecDeque<(u64, Vec<u8>)>,
    bytes: usize,
    cap: usize,
    /// Moc ms ma bo dem bat dau ghi (luc mat lien lac).
    started_ms: Option<u64>,
    /// Phan bi day ra khoi dau bo dem, tinh theo ms.
    dropped_from_ms: Option<u64>,
    user_stopped: bool,
}

impl Default for CatchupBuffer {
    fn default() -> Self {
        Self::with_cap(CAP_BYTES)
    }
}

impl CatchupBuffer {
    pub fn with_cap(cap: usize) -> Self {
        CatchupBuffer {
            chunks: VecDeque::new(),
            bytes: 0,
            cap,
            started_ms: None,
            dropped_from_ms: None,
            user_stopped: false,
        }
    }

    pub fn len_bytes(&self) -> usize {
        self.bytes
    }

    /// Them mot khoi PCM bat dau o `at_ms` (ms tu dau phien). Vuot tran thi bo phan cu nhat.
    pub fn push(&mut self, at_ms: u64, pcm: &[u8]) {
        if self.user_stopped || pcm.is_empty() {
            return;
        }
        if self.started_ms.is_none() {
            self.started_ms = Some(at_ms);
        }
        self.chunks.push_back((at_ms, pcm.to_vec()));
        self.bytes += pcm.len();
        while self.bytes > self.cap {
            let Some((t, front)) = self.chunks.pop_front() else {
                break;
            };
            self.bytes -= front.len();
            let end = t + (front.len() * 1000 / BYTES_PER_SEC) as u64;
            self.dropped_from_ms = Some(end);
        }
    }

    /// Nguoi dung dung / tu dung: bo toan bo dem va khong nhan them (A-QT11).
    pub fn user_stopped(&mut self) {
        self.user_stopped = true;
        self.chunks.clear();
        self.bytes = 0;
        self.started_ms = None;
        self.dropped_from_ms = None;
    }

    /// Server ve ma phien van tiep tuc: lay ke hoach gui bu. None neu da dung hoac khong co gi.
    pub fn take_replay(&mut self) -> Option<Replay> {
        if self.user_stopped || self.chunks.is_empty() {
            return None;
        }
        let started = self.started_ms.take()?;
        let from = self.chunks.front().map(|c| c.0).unwrap_or(started);
        let mut pcm = Vec::with_capacity(self.bytes);
        let mut to = from;
        for (t, c) in self.chunks.drain(..) {
            to = t + (c.len() * 1000 / BYTES_PER_SEC) as u64;
            pcm.extend_from_slice(&c);
        }
        self.bytes = 0;
        let gap = if from > started {
            Some((started, from))
        } else {
            None
        };
        self.dropped_from_ms = None;
        Some(Replay {
            pcm,
            from_ms: from,
            to_ms: to,
            gap_before_ms: gap,
        })
    }
}
