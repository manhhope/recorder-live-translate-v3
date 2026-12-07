//! Test lop 1 theo AC cua spec qt-v1 (chong quen tat phien). Moi test ghi ma AC o ten.
//! Dong ho gia, khong mang, khong Soniox, khong am thanh that.

use rlt_guard::idle::{Action, Body, Guard, PromptKind, StopReason, PROMPT_MS};
use rlt_guard::prefs::{Mode, Prefs, SetError};
use rlt_guard::testing::Sim;

const MIN: u64 = 60_000;

fn shown(acts: &[Action]) -> Option<rlt_guard::Prompt> {
    acts.iter().find_map(|a| {
        if let Action::PromptShown(p) = a {
            Some(*p)
        } else {
            None
        }
    })
}

fn guard_running(after_min: u32) -> Guard {
    let mut g = Guard::new(Mode::Byok, Some(after_min));
    g.start(0);
    g
}

#[test]
fn ac_qt01_1_het_t_idle_thi_hop_thoai_hien_trong_5_giay() {
    // 20 lan, buoc tick khac nhau (1 den 5 giay): hop thoai phai hien khong tre qua 5 giay.
    for i in 0..20u64 {
        let step = 1000 + (i % 5) * 1000;
        let mut g = guard_running(10);
        let mut t = 0;
        let mut at = None;
        while t < 20 * MIN {
            t += step;
            if shown(&g.tick(t)).is_some() {
                at = Some(t);
                break;
            }
        }
        let at = at.expect("phai hien hop thoai");
        assert!(at >= 10 * MIN, "khong duoc hien som hon T_idle, at={at}");
        assert!(at - 10 * MIN <= 5000, "tre qua 5 giay, at={at} step={step}");
    }
}

#[test]
fn ac_qt01_2_token_o_giay_599_dua_dong_ho_ve_0() {
    for i in 0..20u64 {
        let mut g = guard_running(10);
        let mut t = 0;
        while t < 599_000 {
            t += 1000;
            assert!(shown(&g.tick(t)).is_none());
        }
        // Hai nguon: luan phien micro va he thong (cung la token).
        let _ = i;
        g.on_token(t);
        // Sau do 599 giay nua van chua co hop thoai.
        let mut last = t;
        while last < t + 599_000 {
            last += 1000;
            assert!(g.tick(last).is_empty(), "khong duoc hien hop thoai");
        }
    }
}

#[test]
fn ac_qt01_3_nghe_nguoi_khac_3_gio_khong_bao_gio_dung_nham() {
    // Chi co nguon am thanh he thong, nguoi kia noi lien tuc; moi khoang nghi <= 9 phut 59 giay.
    for seed in 0..10u64 {
        let mut g = Guard::new(Mode::Account, Some(10));
        g.start(0);
        let mut t = 0u64;
        let mut next_token = 0u64;
        let mut x = seed
            .wrapping_mul(2862933555777941757)
            .wrapping_add(3037000493)
            | 1;
        let mut shown_count = 0;
        let mut stops = 0;
        while t < 3 * 60 * MIN {
            t += 1000;
            if t >= next_token {
                g.on_token(t);
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                // khoang nghi ngau nhien tu 1 giay den 9 phut 59 giay
                let gap = 1000 + x % (10 * MIN - 2000);
                next_token = t + gap;
            }
            for a in g.tick(t) {
                match a {
                    Action::PromptShown(_) => shown_count += 1,
                    Action::Stop { .. } => stops += 1,
                    _ => {}
                }
            }
        }
        assert_eq!(shown_count, 0, "seed {seed}");
        assert_eq!(stops, 0, "seed {seed}");
    }
}

#[test]
fn ac_qt01_4_loi_hop_thoai_im_lang_that_va_co_am_thanh_khong_loi() {
    for _ in 0..5 {
        let mut g = guard_running(10);
        let p = shown(&g.tick(10 * MIN)).unwrap();
        assert_eq!(p.body, Body::Silent);
        assert_eq!(p.silent_min, 10);
        assert_eq!(p.kind, PromptKind::Idle);
    }
    for _ in 0..5 {
        let mut g = guard_running(10);
        g.on_level(2 * MIN, true); // co am thanh vuot nguong ma khong co token
        let p = shown(&g.tick(10 * MIN)).unwrap();
        assert_eq!(p.body, Body::Noise);
    }
}

#[test]
fn ac_qt01_5_byok_khong_goi_endpoint_nao_cua_server_minh() {
    let mut s = Sim::byok(Some(10));
    s.run(30 * MIN, 1000);
    assert!(s.driver.is_none());
    assert!(
        s.server.log.is_empty(),
        "BYOK khong duoc co yeu cau nao: {:?}",
        s.server.log
    );
    assert!(s.stopped_at.is_some(), "van tu dung khi im lang");
}

#[test]
fn ac_qt01_6_khong_tra_loi_thi_dung_sau_t_idle_cong_60_giay() {
    for _ in 0..10 {
        let mut g = guard_running(10);
        let p = shown(&g.tick(10 * MIN)).unwrap();
        assert_eq!(p.deadline_ms, 10 * MIN + PROMPT_MS);
        // Giua chung chua dung.
        assert!(g.tick(10 * MIN + 59_000).is_empty());
        let acts = g.tick(10 * MIN + 60_000);
        assert!(acts.contains(&Action::PromptClosed { autoclosed: false }));
        assert!(acts.contains(&Action::Stop {
            reason: StopReason::Idle,
            minutes: 10
        }));
        assert_eq!(StopReason::Idle.wire(), "idle_auto_stop");
        // Da dung: khong phat them gi.
        assert!(g.tick(20 * MIN).is_empty());
        assert!(!g.is_recording());
    }
}

#[test]
fn ac_qt01_9_tam_dung_hoac_luong_khong_mo_thi_dong_ho_khong_chay() {
    let mut g = guard_running(10);
    g.set_paused(MIN, true);
    let mut t = MIN;
    while t < MIN + 30 * MIN {
        t += 1000;
        assert!(g.tick(t).is_empty());
    }
    // Tiep tuc: tinh la hoat dong, dem lai tu 0.
    g.set_paused(t, false);
    assert!(g.tick(t + 9 * MIN).is_empty());
    let mut g = guard_running(10);
    g.set_stream_open(MIN, false);
    assert!(g.tick(MIN + 30 * MIN).is_empty());
    // Mo lai luong: dong ho tinh tiep, khong ve 0 (muc 5.2). 1 phut da troi qua truoc khi mat luong.
    g.set_stream_open(MIN + 30 * MIN, true);
    assert!(g.tick(MIN + 30 * MIN + 8 * MIN).is_empty());
    assert!(shown(&g.tick(MIN + 30 * MIN + 9 * MIN)).is_some());
}

#[test]
fn ac_qt01_9b_mat_luong_ma_con_am_thanh_cuc_bo_la_hoat_dong() {
    // Muc 5.1 so 3: khong co luong thi am thanh cuc bo vuot nguong tinh la hoat dong.
    let mut g = guard_running(10);
    g.set_stream_open(MIN, false);
    g.on_level(5 * MIN, true);
    g.set_stream_open(5 * MIN, true);
    assert!(
        g.tick(5 * MIN + 9 * MIN).is_empty(),
        "dong ho phai ve 0 sau am thanh cuc bo"
    );
    assert!(shown(&g.tick(5 * MIN + 10 * MIN)).is_some());
}

#[test]
fn ac_qt02_1_hop_thoai_co_du_thong_tin() {
    let mut g = guard_running(10);
    let p = shown(&g.tick(10 * MIN)).unwrap();
    assert_eq!(p.total_ms, 60_000);
    assert_eq!(p.deadline_ms - 10 * MIN, 60_000);
    assert_eq!(p.silent_min, 10);
}

#[test]
fn ac_qt02_2_tiep_tuc_ghi_dua_dong_ho_ve_0_khong_dung_toi_luong_va_lease() {
    for _ in 0..10 {
        let mut s = Sim::account(3_600_000, 10, Sim::default_rng());
        s.run(10 * MIN, 1000);
        assert_eq!(s.prompts_shown(), 1);
        s.answer(true);
        assert!(s.stopped_at.is_none());
        let before = s.server.log.iter().filter(|r| r.kind == "renew").count();
        // Sau khi tiep tuc, 9 phut khong hien lai hop thoai.
        s.run(9 * MIN, 1000);
        assert_eq!(s.prompts_shown(), 1);
        // Khong co RenewNow cho hop thoai lop 1, nen khong them lenh /renew nao (con chua toi moc).
        let after = s.server.log.iter().filter(|r| r.kind == "renew").count();
        assert_eq!(before, after);
    }
}

#[test]
fn ac_qt02_3_co_token_trong_luc_dem_nguoc_thi_tu_dong_va_bao_autoclosed() {
    for _ in 0..10 {
        let mut g = guard_running(10);
        g.tick(10 * MIN);
        let acts = g.on_token(10 * MIN + 20_000);
        assert_eq!(acts, vec![Action::PromptClosed { autoclosed: true }]);
        assert!(g.prompt().is_none());
        assert!(g.tick(10 * MIN + 61_000).is_empty());
    }
}

#[test]
fn ac_qt02_4_dung_ngay_khong_cho_het_dem_nguoc() {
    let mut g = guard_running(10);
    g.tick(10 * MIN);
    let acts = g.answer(10 * MIN + 5_000, false);
    assert_eq!(
        acts[1],
        Action::Stop {
            reason: StopReason::Idle,
            minutes: 10
        }
    );
}

#[test]
fn ac_qt02_6_may_ngu_qua_han_chot_thi_dung_ngay_khong_mo_dem_nguoc_moi() {
    // Dang chay, im lang 9 phut, may ngu 5 phut: da qua T_idle + 60 giay nen dung ngay.
    let mut g = guard_running(10);
    g.tick(9 * MIN);
    let acts = g.tick(9 * MIN + 5 * MIN);
    assert!(shown(&acts).is_none());
    assert_eq!(
        acts,
        vec![Action::Stop {
            reason: StopReason::Idle,
            minutes: 10
        }]
    );
    // Dang dem nguoc, may ngu qua han chot: dung ngay.
    let mut g = guard_running(10);
    g.tick(10 * MIN);
    let acts = g.tick(10 * MIN + 5 * MIN);
    assert!(acts.contains(&Action::Stop {
        reason: StopReason::Idle,
        minutes: 10
    }));
    // Ngu mot phan (con trong han): hop thoai mo voi so giay con lai tinh tu han chot tuyet doi.
    let mut g = guard_running(10);
    g.tick(9 * MIN);
    let p = shown(&g.tick(10 * MIN + 30_000)).unwrap();
    assert_eq!(p.deadline_ms, 10 * MIN + 60_000);
}

#[test]
fn ac_qt04_5_doi_gia_tri_khi_dang_ghi_khong_dat_lai_ve_0() {
    let mut g = guard_running(30);
    g.tick(20 * MIN);
    g.set_after(20 * MIN, Some(15));
    // 20 phut im lang da troi qua >= 15 phut moi: hop thoai hien ngay o tick ke tiep.
    assert!(shown(&g.tick(20 * MIN + 1000)).is_some());
}

#[test]
fn ac_qt04_1_mac_dinh_bat_10_phut() {
    let p = Prefs::default();
    assert_eq!(p.effective(Mode::Byok).minutes, Some(10));
    assert_eq!(p.effective(Mode::Account).minutes, Some(10));
}

#[test]
fn ac_qt04_2_che_do_tai_khoan_chi_5_den_30_va_khong_tat() {
    let mut p = Prefs::default();
    assert_eq!(p.set(Mode::Account, None, true), Err(SetError::NotAllowed));
    assert_eq!(
        p.set(Mode::Account, Some(45), true),
        Err(SetError::NotAllowed)
    );
    assert_eq!(p.set(Mode::Account, Some(30), false), Ok(()));
    assert_eq!(p.effective(Mode::Account).minutes, Some(30));
    assert_eq!(
        rlt_guard::prefs::options(Mode::Account),
        &[5, 10, 15, 20, 30]
    );
    assert_eq!(
        rlt_guard::prefs::options(Mode::Byok),
        &[5, 10, 15, 20, 30, 45, 60, 90, 120]
    );
}

#[test]
fn ac_qt04_3_tat_o_byok_can_xac_nhan() {
    let mut p = Prefs::default();
    assert_eq!(
        p.set(Mode::Byok, None, false),
        Err(SetError::ConfirmRequired)
    );
    assert_eq!(
        p.effective(Mode::Byok).minutes,
        Some(10),
        "huy thi giu nguyen"
    );
    assert_eq!(p.set(Mode::Byok, None, true), Ok(()));
    assert_eq!(p.effective(Mode::Byok).minutes, None);
}

#[test]
fn ac_qt04_6_chuyen_sang_tai_khoan_gia_tri_ngoai_khoang_bi_ep_30_va_byok_con_nguyen() {
    let mut p = Prefs::default();
    p.set(Mode::Byok, Some(90), false).unwrap();
    let e = p.effective(Mode::Account);
    assert_eq!((e.minutes, e.clamped), (Some(30), true));
    let mut p2 = Prefs::default();
    p2.set(Mode::Byok, None, true).unwrap();
    assert_eq!(p2.effective(Mode::Account).minutes, Some(30));
    assert!(p2.effective(Mode::Account).clamped);
    // Quay lai BYOK: gia tri cu con nguyen.
    assert_eq!(p.effective(Mode::Byok).minutes, Some(90));
    // Gia tri trong khoang thi giu nguyen, khong bao ep.
    let mut p3 = Prefs::default();
    p3.set(Mode::Byok, Some(20), false).unwrap();
    let e = p3.effective(Mode::Account);
    assert_eq!((e.minutes, e.clamped), (Some(20), false));
}

#[test]
fn nf_qt9_cau_hinh_hong_thi_dung_mac_dinh_khong_phai_tat() {
    let v = serde_json::json!({"byok_after_min": "abc", "account_after_min": 999});
    let p = Prefs::from_json(&v);
    assert_eq!(p.byok, Some(10));
    assert_eq!(p.account, None);
    let p = Prefs::from_json(&serde_json::json!({}));
    assert_eq!(p, Prefs::default());
    let p = Prefs::from_json(&serde_json::json!({"byok_after_min": null}));
    assert_eq!(p.byok, None, "null ghi ro la Tat");
    let rt = Prefs::from_json(&p.to_json());
    assert_eq!(rt, p);
}
