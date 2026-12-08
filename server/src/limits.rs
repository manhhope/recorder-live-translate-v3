//! Gioi han tan suat va bo dem co can tren bo nho. Ca hai KHONG BAO GIO xoa het khi day.
//!
//! - `NonceLimiter`: cua so truot 60 giay, theo IP va toan cuc, cho `POST /v1/auth/nonce`.
//! - `ExchangeTracker`: so lan doi code theo nonce; muc nao qua han cua nonce thi bi loai, khi day ma van con muc
//!   dang song thi TU CHOI muc moi (fail closed) thay vi quen bo dem cua nonce da dung het luot.

use std::collections::{HashMap, VecDeque};

const WINDOW_SECS: i64 = 60;
/// So IP toi da theo doi cung luc. Day thi loai muc het han, roi muc it gan day nhat (LRU).
pub const MAX_TRACKED_IPS: usize = 4096;
/// So nonce toi da theo doi so lan doi code cung luc.
pub const MAX_TRACKED_NONCES: usize = 4096;

#[derive(Debug, PartialEq, Eq)]
pub enum LimitErr {
    /// IP nay da het luot trong cua so.
    PerIp,
    /// Toan he thong da het luot trong cua so.
    Global,
}

#[derive(Default)]
pub struct NonceLimiter {
    per_ip: HashMap<String, VecDeque<i64>>,
    global: VecDeque<i64>,
}

fn prune(q: &mut VecDeque<i64>, now: i64) {
    while q.front().is_some_and(|&t| t <= now - WINDOW_SECS) {
        q.pop_front();
    }
}

impl NonceLimiter {
    /// Ghi nhan mot lan cap nonce neu con luot. Lan bi tu choi KHONG tinh vao bo dem (ke gui don dap khong keo dai cua so).
    pub fn check(&mut self, ip: &str, now: i64, per_ip: i64, global: i64) -> Result<(), LimitErr> {
        prune(&mut self.global, now);
        if let Some(q) = self.per_ip.get_mut(ip) {
            prune(q, now);
            if q.len() as i64 >= per_ip {
                return Err(LimitErr::PerIp);
            }
        }
        if self.global.len() as i64 >= global {
            return Err(LimitErr::Global);
        }
        if !self.per_ip.contains_key(ip) && self.per_ip.len() >= MAX_TRACKED_IPS {
            self.make_room(now);
        }
        self.per_ip.entry(ip.to_string()).or_default().push_back(now);
        self.global.push_back(now);
        Ok(())
    }

    /// Loai muc het han; con day thi loai muc co lan cuoi cung cu nhat (LRU). Gioi han toan cuc van chan ke dung nhieu IP.
    fn make_room(&mut self, now: i64) {
        self.per_ip.retain(|_, q| q.back().is_some_and(|&t| t > now - WINDOW_SECS));
        if self.per_ip.len() >= MAX_TRACKED_IPS {
            if let Some(oldest) = self.per_ip.iter().min_by_key(|(_, q)| q.back().copied().unwrap_or(0)).map(|(k, _)| k.clone()) {
                self.per_ip.remove(&oldest);
            }
        }
    }

    pub fn tracked_ips(&self) -> usize {
        self.per_ip.len()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum AttemptErr {
    /// Nonce nay da dung het so luot.
    TooMany,
    /// Bo dem day toan muc con song: khong the theo doi nonce moi mot cach an toan.
    Busy,
}

#[derive(Default)]
pub struct ExchangeTracker {
    /// nonce -> (so lan da thu, thoi diem nonce het han)
    m: HashMap<String, (u8, i64)>,
}

impl ExchangeTracker {
    /// Tinh them mot lan thu cho `nonce` (het han luc `expires_at`).
    pub fn attempt(&mut self, nonce: &str, expires_at: i64, now: i64, max: u8) -> Result<(), AttemptErr> {
        if !self.m.contains_key(nonce) && self.m.len() >= MAX_TRACKED_NONCES {
            // chi loai muc cua nonce da het han (khong con dung duoc nua, quen no la an toan)
            self.m.retain(|_, (_, exp)| *exp > now);
            if self.m.len() >= MAX_TRACKED_NONCES {
                return Err(AttemptErr::Busy);
            }
        }
        let e = self.m.entry(nonce.to_string()).or_insert((0, expires_at));
        if e.0 >= max {
            return Err(AttemptErr::TooMany);
        }
        e.0 += 1;
        Ok(())
    }

    pub fn tracked(&self) -> usize {
        self.m.len()
    }
}


/// Cua so truot theo khoa (IP), do rong tuy chon, bo nho co gioi han (dashboard C2). Khi day thi loai muc het han,
/// roi muc cu nhat (LRU); khong bao gio xoa het.
pub struct IpWindow {
    window: i64,
    hits: HashMap<String, VecDeque<i64>>,
}

impl IpWindow {
    pub fn new(window_secs: i64) -> IpWindow {
        IpWindow { window: window_secs, hits: HashMap::new() }
    }

    fn live(&mut self, key: &str, now: i64) -> usize {
        let w = self.window;
        match self.hits.get_mut(key) {
            Some(q) => {
                while q.front().is_some_and(|&t| t <= now - w) {
                    q.pop_front();
                }
                q.len()
            }
            None => 0,
        }
    }

    /// Da du `max` lan trong cua so thi tra so giay phai doi (>= 1). KHONG ghi them.
    pub fn blocked(&mut self, key: &str, now: i64, max: usize) -> Option<i64> {
        if self.live(key, now) < max {
            return None;
        }
        let first = self.hits.get(key).and_then(|q| q.front().copied()).unwrap_or(now);
        Some((first + self.window - now).max(1))
    }

    /// Ghi mot lan neu con luot (tra None) hoac tu choi (tra so giay phai doi). Lan bi tu choi khong keo dai cua so.
    pub fn hit(&mut self, key: &str, now: i64, max: usize) -> Option<i64> {
        if let Some(wait) = self.blocked(key, now, max) {
            return Some(wait);
        }
        self.record(key, now);
        None
    }

    /// Ghi khong kiem tra (dung cho lan sai da xay ra).
    pub fn record(&mut self, key: &str, now: i64) {
        if !self.hits.contains_key(key) && self.hits.len() >= MAX_TRACKED_IPS {
            let w = self.window;
            self.hits.retain(|_, q| q.back().is_some_and(|&t| t > now - w));
            if self.hits.len() >= MAX_TRACKED_IPS {
                if let Some(oldest) = self.hits.iter().min_by_key(|(_, q)| q.back().copied().unwrap_or(0)).map(|(k, _)| k.clone()) {
                    self.hits.remove(&oldest);
                }
            }
        }
        self.hits.entry(key.to_string()).or_default().push_back(now);
    }

    pub fn tracked(&self) -> usize {
        self.hits.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn per_ip_limit_and_window_slides() {
        let mut l = NonceLimiter::default();
        for _ in 0..3 {
            l.check("1.1.1.1", 100, 3, 100).unwrap();
        }
        assert_eq!(l.check("1.1.1.1", 100, 3, 100), Err(LimitErr::PerIp));
        l.check("2.2.2.2", 100, 3, 100).unwrap(); // IP khac khong bi anh huong
        l.check("1.1.1.1", 160, 3, 100).unwrap(); // het cua so 60 giay
    }

    #[test]
    fn global_limit_holds_across_many_ips() {
        let mut l = NonceLimiter::default();
        for i in 0..10 {
            l.check(&format!("ip{i}"), 50, 5, 10).unwrap();
        }
        assert_eq!(l.check("ip-moi", 50, 5, 10), Err(LimitErr::Global));
    }

    #[test]
    fn ip_table_is_bounded_without_clear() {
        let mut l = NonceLimiter::default();
        for i in 0..(MAX_TRACKED_IPS + 500) {
            l.check(&format!("ip{i}"), 10 + (i as i64 / 1000), 5, i64::MAX).unwrap();
        }
        assert!(l.tracked_ips() <= MAX_TRACKED_IPS, "{}", l.tracked_ips());
        assert!(l.tracked_ips() > MAX_TRACKED_IPS / 2, "khong duoc xoa het: {}", l.tracked_ips());
    }

    #[test]
    fn exchange_tracker_expires_by_deadline_and_fails_closed_when_full_of_live_entries() {
        let mut t = ExchangeTracker::default();
        for i in 0..MAX_TRACKED_NONCES {
            t.attempt(&format!("n{i}"), 1000, 0, 3).unwrap();
        }
        // day toan muc con song: tu choi muc moi, khong xoa muc cu
        assert_eq!(t.attempt("moi", 1000, 0, 3), Err(AttemptErr::Busy));
        assert_eq!(t.tracked(), MAX_TRACKED_NONCES);
        // qua han: duoc loai, nonce moi vao duoc
        t.attempt("moi", 3000, 1001, 3).unwrap();
        assert_eq!(t.tracked(), 1);
    }

    #[test]
    fn ip_window_blocks_at_max_reopens_after_window_and_is_bounded() {
        let mut w = IpWindow::new(60);
        for _ in 0..10 {
            assert_eq!(w.hit("a", 100, 10), None);
        }
        assert_eq!(w.hit("a", 100, 10), Some(60));
        assert_eq!(w.hit("b", 100, 10), None, "IP khac khong bi anh huong");
        assert_eq!(w.blocked("a", 159, 10), Some(1));
        assert_eq!(w.hit("a", 160, 10), None, "het cua so thi mo lai");
        let mut w = IpWindow::new(60);
        for i in 0..(MAX_TRACKED_IPS + 300) {
            w.record(&format!("ip{i}"), 10);
        }
        assert!(w.tracked() <= MAX_TRACKED_IPS && w.tracked() > MAX_TRACKED_IPS / 2, "{}", w.tracked());
    }
}
