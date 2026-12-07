//! Kho anh dinh kem Hoi AI, CHI TRONG BO NHO (ADR-22 QD-7, AC-75.11, AC-77.x). Anh khong bao gio vao SQLite hay dia.
//!
//! - Moi anh co `image_id` (so tang, khong doan duoc theo noi dung). Toi da `MAX_PENDING` anh CHUA gui (khay) va
//!   `MAX_TOTAL_BYTES` tong dung luong dang giu.
//! - Sau khi gui, anh gan voi `user_message_id` de "Thu lai" gan lai dung cac anh do (AC-77.4). Giai phong khi luot
//!   thanh cong (AC-77.3), khi xoa lich su / cuoc chat (AC-77.6) va khi thoat app (kho nam trong RAM).
//! - `Debug` khong in noi dung anh.

use crate::error::{AiError, Result};
use crate::provider::ImagePart;
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex};

/// Toi da bao nhieu anh trong khay truoc khi gui (AC-75.1).
pub const MAX_PENDING: usize = 4;
/// Tong dung luong toi da cac anh dang giu (AC-75.8). [GIA DINH, kiem o spike S7]
pub const MAX_TOTAL_BYTES: usize = 10 * 1024 * 1024;

struct Entry {
    part: Arc<ImagePart>,
    /// `Some(id tin nguoi dung)` sau khi da gui (giu de Thu lai); `None` = dang o khay.
    sent_to: Option<i64>,
}

#[derive(Default)]
struct Inner {
    next: u64,
    items: HashMap<u64, Entry>,
}

#[derive(Default)]
pub struct ImageStore {
    inner: Mutex<Inner>,
}

impl fmt::Debug for ImageStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let g = self.lock();
        write!(f, "ImageStore({} anh)", g.items.len())
    }
}

impl ImageStore {
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Them anh da chuan bi vao khay. Loi: `image_too_many` (da du 4 anh o khay), `image_total_too_big`.
    pub fn add(&self, mime: &str, data: Vec<u8>) -> Result<u64> {
        let mut g = self.lock();
        let pending = g.items.values().filter(|e| e.sent_to.is_none()).count();
        if pending >= MAX_PENDING {
            return Err(AiError::Image("image_too_many"));
        }
        let total: usize = g.items.values().map(|e| e.part.data.len()).sum();
        if total + data.len() > MAX_TOTAL_BYTES {
            return Err(AiError::Image("image_total_too_big"));
        }
        g.next += 1;
        let id = g.next;
        g.items.insert(
            id,
            Entry {
                part: Arc::new(ImagePart::new(mime, data)),
                sent_to: None,
            },
        );
        Ok(id)
    }

    /// Go mot anh (nut go, AC-74.5). `true` neu co anh bi go.
    pub fn remove(&self, id: u64) -> bool {
        self.lock().items.remove(&id).is_some()
    }

    pub fn len(&self) -> usize {
        self.lock().items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Lay cac anh theo dung thu tu `ids`. Thieu bat ky id nao thi `image_expired`: KHONG tra mot phan (khong bao
    /// gio gui chu rieng khi anh mat, AC-76 nguyen tac bat bien).
    pub fn get(&self, ids: &[u64]) -> Result<Vec<ImagePart>> {
        let g = self.lock();
        ids.iter()
            .map(|id| {
                g.items
                    .get(id)
                    .map(|e| (*e.part).clone())
                    .ok_or(AiError::Image("image_expired"))
            })
            .collect()
    }

    /// Lay cac anh CON O KHAY (chua gui) de gui kem mot tin moi. Trung id, qua 4 anh, hoac id da het/da gui:
    /// loi, khong tra mot phan.
    pub fn get_pending(&self, ids: &[u64]) -> Result<Vec<ImagePart>> {
        if ids.len() > MAX_PENDING {
            return Err(AiError::Image("image_too_many"));
        }
        let g = self.lock();
        let mut seen = Vec::with_capacity(ids.len());
        let mut out = Vec::with_capacity(ids.len());
        for id in ids {
            let e = g
                .items
                .get(id)
                .filter(|e| e.sent_to.is_none() && !seen.contains(id))
                .ok_or(AiError::Image("image_expired"))?;
            seen.push(*id);
            out.push((*e.part).clone());
        }
        Ok(out)
    }

    /// Co du moi id khong (dung de kiem truoc, khong sao chep anh).
    pub fn contains_all(&self, ids: &[u64]) -> bool {
        let g = self.lock();
        ids.iter().all(|id| g.items.contains_key(id))
    }

    /// Danh dau cac anh da gui kem tin `user_message_id`: roi khoi khay, nhung duoc giu cho "Thu lai".
    pub fn mark_sent(&self, ids: &[u64], user_message_id: i64) {
        let mut g = self.lock();
        for id in ids {
            if let Some(e) = g.items.get_mut(id) {
                e.sent_to = Some(user_message_id);
            }
        }
    }

    /// Id cac anh da gui kem tin nay (theo thu tu id tang dan = thu tu trong khay).
    pub fn ids_of_message(&self, user_message_id: i64) -> Vec<u64> {
        let g = self.lock();
        let mut v: Vec<u64> = g
            .items
            .iter()
            .filter(|(_, e)| e.sent_to == Some(user_message_id))
            .map(|(id, _)| *id)
            .collect();
        v.sort_unstable();
        v
    }

    /// Giai phong anh cua cac tin (luot thanh cong, xoa lich su, xoa cuoc chat). Tra so anh da giai phong.
    pub fn release_messages(&self, user_message_ids: &[i64]) -> usize {
        let mut g = self.lock();
        let before = g.items.len();
        g.items
            .retain(|_, e| !e.sent_to.is_some_and(|m| user_message_ids.contains(&m)));
        before - g.items.len()
    }

    /// Giai phong cac anh con o khay (chua gui) theo danh sach id: dung khi gui thanh cong ma khay van giu id.
    pub fn release_ids(&self, ids: &[u64]) -> usize {
        let mut g = self.lock();
        ids.iter().filter(|id| g.items.remove(id).is_some()).count()
    }

    /// Don sach (thoat app, hoac doi cuoc chat o khay).
    pub fn clear(&self) {
        self.lock().items.clear();
    }

    pub fn total_bytes(&self) -> usize {
        self.lock().items.values().map(|e| e.part.data.len()).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toi_da_4_anh_o_khay_va_anh_da_gui_khong_tinh() {
        let s = ImageStore::new();
        let ids: Vec<u64> = (0..4)
            .map(|_| s.add("image/png", vec![1; 10]).unwrap())
            .collect();
        assert_eq!(
            s.add("image/png", vec![1]).unwrap_err().code(),
            "image_too_many"
        );
        s.mark_sent(&ids, 7);
        // khay trong lai: them duoc anh moi du anh cu van duoc giu de Thu lai
        assert!(s.add("image/png", vec![1]).is_ok());
        assert_eq!(s.ids_of_message(7), ids);
    }

    #[test]
    fn tong_dung_luong_toi_da_10_mib() {
        let s = ImageStore::new();
        s.add("image/png", vec![0; 4 * 1024 * 1024]).unwrap();
        s.add("image/png", vec![0; 4 * 1024 * 1024]).unwrap();
        let e = s.add("image/png", vec![0; 3 * 1024 * 1024]).unwrap_err();
        assert_eq!(e.code(), "image_total_too_big");
        assert_eq!(s.len(), 2);
    }

    #[test]
    fn id_thieu_thi_het_han_ca_lo_khong_tra_mot_phan() {
        let s = ImageStore::new();
        let a = s.add("image/png", vec![1]).unwrap();
        let b = s.add("image/jpeg", vec![2]).unwrap();
        assert_eq!(s.get(&[a, b]).unwrap().len(), 2);
        assert!(s.remove(b));
        assert!(!s.remove(b));
        assert_eq!(s.get(&[a, b]).unwrap_err().code(), "image_expired");
        assert_eq!(s.get(&[999]).unwrap_err().code(), "image_expired");
    }

    #[test]
    fn giai_phong_theo_tin_va_debug_khong_lo_noi_dung() {
        let s = ImageStore::new();
        let a = s.add("image/png", vec![9; 5]).unwrap();
        let b = s.add("image/png", vec![9; 5]).unwrap();
        s.mark_sent(&[a], 1);
        s.mark_sent(&[b], 2);
        assert_eq!(s.release_messages(&[1]), 1);
        assert_eq!(s.len(), 1);
        assert_eq!(format!("{s:?}"), "ImageStore(1 anh)");
        s.clear();
        assert!(s.is_empty());
    }
}
