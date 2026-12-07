//! Bo dem bu 10 phut (quyet dinh Q-M2) va A-QT11: dung thi bo dem, khong gui bu.

use rlt_guard::catchup::{CatchupBuffer, BYTES_PER_SEC, CAP_BYTES};

#[test]
fn q_m2_tran_khoang_10_phut_la_19_2_mb() {
    assert_eq!(CAP_BYTES, 19_200_000);
}

#[test]
fn q_m2_gui_bu_khi_noi_lai_giu_thu_tu_va_moc() {
    let mut b = CatchupBuffer::default();
    let one_sec = vec![1u8; BYTES_PER_SEC];
    for i in 0..30u64 {
        b.push(i * 1000, &one_sec);
    }
    let r = b.take_replay().unwrap();
    assert_eq!(r.pcm.len(), 30 * BYTES_PER_SEC);
    assert_eq!((r.from_ms, r.to_ms), (0, 30_000));
    assert_eq!(r.gap_before_ms, None);
    assert!(b.take_replay().is_none(), "da gui roi");
}

#[test]
fn q_m2_day_thi_bo_phan_cu_nhat_va_danh_dau_khoang_trong_phu_de() {
    let mut b = CatchupBuffer::with_cap(10 * BYTES_PER_SEC);
    let one_sec = vec![2u8; BYTES_PER_SEC];
    for i in 0..15u64 {
        b.push(i * 1000, &one_sec);
    }
    assert!(b.len_bytes() <= 10 * BYTES_PER_SEC);
    let r = b.take_replay().unwrap();
    assert_eq!(r.from_ms, 5_000);
    assert_eq!(r.gap_before_ms, Some((0, 5_000)));
}

#[test]
fn a_qt11_nguoi_dung_dung_trong_luc_mat_lien_lac_thi_bo_dem_khong_gui_bu() {
    let mut b = CatchupBuffer::default();
    b.push(0, &vec![3u8; BYTES_PER_SEC * 5]);
    b.user_stopped();
    assert_eq!(b.len_bytes(), 0);
    b.push(5_000, &vec![3u8; BYTES_PER_SEC]);
    assert!(b.take_replay().is_none(), "khong gui bu sau lenh dung");
}
