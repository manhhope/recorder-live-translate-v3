//! Tien ich nho: dong ho, ngau nhien, bam, base64url, HMAC-SHA256 (khong them phu thuoc moi).

use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// Dong ho co the "xoay" de kiem thu het han phien, TTL nhip tim (AC-B02.1, AC-B19.1).
#[derive(Clone, Debug, Default)]
pub struct Clock {
    offset: Arc<AtomicI64>,
    /// Dong ho dong bang (chi dung trong kiem thu): khong cong gio that, chi doi khi goi `advance`.
    frozen: bool,
}

impl Clock {
    pub fn system() -> Self {
        Self::default()
    }
    /// Dong ho dong bang tai `ts` (giay UTC): khong phu thuoc gio that, chi nhich khi goi `advance`. Chi dung trong kiem thu.
    pub fn frozen(ts: i64) -> Self {
        Clock { offset: Arc::new(AtomicI64::new(ts)), frozen: true }
    }
    pub fn now(&self) -> i64 {
        if self.frozen {
            return self.offset.load(Ordering::SeqCst);
        }
        let real = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        real + self.offset.load(Ordering::SeqCst)
    }
    /// Chi dung trong kiem thu.
    pub fn advance(&self, secs: i64) {
        self.offset.fetch_add(secs, Ordering::SeqCst);
    }
}

pub fn random_bytes<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).expect("nguon ngau nhien cua he dieu hanh");
    b
}

pub fn hex(bytes: &[u8]) -> String {
    const H: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(H[(b >> 4) as usize] as char);
        s.push(H[(b & 15) as usize] as char);
    }
    s
}

/// Chuoi hex ngau nhien tu `N` byte (do dai chuoi = 2N).
pub fn random_hex<const N: usize>() -> String {
    hex(&random_bytes::<N>())
}

pub fn sha256(data: &[u8]) -> [u8; 32] {
    Sha256::digest(data).into()
}

pub fn hmac_sha256(key: &[u8], msg: &[u8]) -> [u8; 32] {
    let mut k = [0u8; 64];
    if key.len() > 64 {
        k[..32].copy_from_slice(&sha256(key));
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for i in 0..64 {
        ipad[i] ^= k[i];
        opad[i] ^= k[i];
    }
    let mut h = Sha256::new();
    h.update(ipad);
    h.update(msg);
    let inner = h.finalize();
    let mut h = Sha256::new();
    h.update(opad);
    h.update(inner);
    h.finalize().into()
}

/// So sanh thoi gian hang so (chu ky HMAC).
pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut d = 0u8;
    for (x, y) in a.iter().zip(b) {
        d |= x ^ y;
    }
    d == 0
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

pub fn b64url(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len() * 4 / 3 + 3);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        out.push(B64[(n >> 18) as usize & 63] as char);
        out.push(B64[(n >> 12) as usize & 63] as char);
        if c.len() > 1 {
            out.push(B64[(n >> 6) as usize & 63] as char);
        }
        if c.len() > 2 {
            out.push(B64[n as usize & 63] as char);
        }
    }
    out
}

pub fn b64url_decode(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let mut buf = 0u32;
    let mut bits = 0u32;
    for ch in s.bytes() {
        let v = B64.iter().position(|&c| c == ch)? as u32;
        buf = buf << 6 | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
            buf &= (1 << bits) - 1;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hmac_rfc4231_case2() {
        let mac = hmac_sha256(b"Jefe", b"what do ya want for nothing?");
        assert_eq!(hex(&mac), "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843");
    }

    #[test]
    fn b64url_roundtrip() {
        for n in 0..40 {
            let data: Vec<u8> = (0..n).map(|i| (i * 7 + 3) as u8).collect();
            assert_eq!(b64url_decode(&b64url(&data)).unwrap(), data);
        }
        assert_eq!(b64url(b"\xfb\xff"), "-_8");
    }

    #[test]
    fn frozen_clock_ignores_real_time() {
        let c = Clock::frozen(1_000);
        assert_eq!(c.now(), 1_000);
        std::thread::sleep(std::time::Duration::from_millis(1100));
        assert_eq!(c.now(), 1_000, "gio that troi qua khong duoc lam dong ho nhich");
        c.advance(30);
        assert_eq!(c.now(), 1_030);
        assert_eq!(c.clone().now(), 1_030, "ban sao chia se cung dong ho");
    }

    #[test]
    fn clock_advances() {
        let c = Clock::system();
        let a = c.now();
        c.advance(100);
        assert!(c.now() >= a + 100);
    }
}
