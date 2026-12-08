//! Test lop 2 va bo may lease theo spec qt-v1 (AC-QT06.x) va ADR thuong mai B muc 19 (T1..T14).
//! Server lease GIA, dong ho gia. Khong goi Soniox, khong mang that.

use rlt_guard::idle::{Action, PromptKind, StopReason};
use rlt_guard::lease::{
    equal_jitter_ms, m_renew_ms, Cmd, Ev, Lease, LeaseDriver, Rng, Tier, XorShift,
};
use rlt_guard::testing::{FixedRng, Sim};

const S: u64 = 1000;
const MIN: u64 = 60_000;

fn renew_cmds(s: &Sim) -> Vec<(u64, Cmd)> {
    s.cmds
        .iter()
        .filter(|(_, c)| matches!(c, Cmd::Renew { .. }))
        .cloned()
        .collect()
}

fn seeded(i: u64) -> Box<dyn Rng> {
    Box::new(XorShift(
        0x1234_5678_9ABC_DEF1 ^ i.wrapping_mul(0x9E37_79B9_7F4A_7C15),
    ))
}

/// Tien dong ho toi khi hop thoai dau tien hien (toi da 2 gio gia).
fn until_prompt(s: &mut Sim) {
    let limit = s.now + 7_200 * S;
    while s.prompts_shown() == 0 && s.now < limit && s.stopped_at.is_none() {
        s.step(S);
    }
    assert_eq!(s.prompts_shown(), 1, "hop thoai phai hien");
}

/// Cho phien chay toi `until`, dua token deu moi `every` ms de luon co hoat dong gan day.
fn run_active(s: &mut Sim, until: u64, every: u64) {
    while s.now < until && s.stopped_at.is_none() {
        if s.now.is_multiple_of(every) {
            s.token();
        }
        s.step(S);
    }
}

#[test]
fn t1_moc_gia_han_som_lease_3600_va_lease_900() {
    for i in 0..20 {
        let mut s = Sim::account(3_600_000, 30, seeded(i));
        run_active(&mut s, 3_600_000, 100 * S);
        let first = renew_cmds(&s).first().cloned().expect("phai goi renew");
        assert!(
            first.0 >= 3_000_000 - 30_000 && first.0 <= 3_000_000,
            "renew luc {}",
            first.0
        );
    }
    let mut s = Sim::account(900_000, 30, seeded(7));
    run_active(&mut s, 900_000, 100 * S);
    let first = renew_cmds(&s).first().cloned().unwrap();
    assert!(
        first.0 >= 450_000 - 30_000 && first.0 <= 450_000,
        "lease 900 s dung bien 450 s, luc {}",
        first.0
    );
    assert_eq!(m_renew_ms(900_000), 450_000);
    assert_eq!(m_renew_ms(3_600_000), 600_000);
    assert_eq!(m_renew_ms(120_000), 120_000);
}

#[test]
fn ac_qt06_1_co_hoat_dong_gan_day_thi_gia_han_tu_dong_khong_hoi() {
    for i in 0..20 {
        let mut s = Sim::account(3_600_000, 10, seeded(i));
        run_active(&mut s, 3_300_000, 100 * S);
        assert_eq!(s.prompts_shown(), 0, "lan {i}: khong duoc co hop thoai");
        assert!(s.server.renew_calls >= 1, "lan {i}: phai goi renew");
        assert!(s.stopped_at.is_none());
    }
}

#[test]
fn ac_qt06_2_khong_hoat_dong_thi_khong_goi_renew_va_hien_hop_thoai() {
    for i in 0..20 {
        let mut s = Sim::account(3_600_000, 20, seeded(i));
        // Token cuoi o giay 2400; moc gia han ~2970 den 3000 giay: 570 giay > 300 giay khong hoat dong.
        run_active(&mut s, 2_400 * S, 100 * S);
        s.token();
        s.run(700 * S, S); // toi 3100 giay
        let renew_prompt = s
            .actions
            .iter()
            .find_map(|(_, a)| {
                if let Action::PromptShown(p) = a {
                    Some(*p)
                } else {
                    None
                }
            })
            .expect("phai hien hop thoai gia han");
        assert_eq!(renew_prompt.kind, PromptKind::Renew);
        assert_eq!(
            s.server.renew_calls, 0,
            "lan {i}: KHONG duoc goi renew khi chua tra loi"
        );
        assert_eq!(renew_prompt.total_ms, 60_000);
    }
}

#[test]
fn ac_qt06_3_dong_y_thi_goi_renew_ngay_voi_khoa_660_giay_va_cung_request_id() {
    let mut s = Sim::account(3_600_000, 20, seeded(1));
    run_active(&mut s, 2_400 * S, 100 * S);
    s.token();
    until_prompt(&mut s);
    assert_eq!(s.server.renew_calls, 0);
    // Server chet 20 giay ngay luc nguoi dung dong y de buoc thu lai chay: request_id khong doi.
    s.server.down.push((s.now, s.now + 20 * S));
    s.answer(true);
    s.run(120 * S, S);
    let r = renew_cmds(&s);
    assert!(r.len() >= 2, "phai thu lai, co {}", r.len());
    let ids: Vec<String> = r
        .iter()
        .map(|(_, c)| match c {
            Cmd::Renew { request_id, .. } => request_id.clone(),
            _ => unreachable!(),
        })
        .collect();
    assert!(
        ids.iter().all(|x| x == &ids[0]),
        "request_id phai giu nguyen khi thu lai"
    );
    match &r[0].1 {
        Cmd::Renew {
            expires_in_seconds,
            resume_of,
            ..
        } => {
            assert_eq!(*expires_in_seconds, 660);
            assert!(resume_of.is_none());
        }
        _ => unreachable!(),
    }
    assert_eq!(s.server.mints, 1, "idempotent: chi mint mot lan");
    assert_eq!(s.count_cmd(|c| matches!(c, Cmd::NextLeaseReady { .. })), 1);
}

#[test]
fn ac_qt06_3b_co_token_trong_luc_dem_nguoc_gia_han_thi_goi_renew_ngay() {
    let mut s = Sim::account(3_600_000, 20, seeded(2));
    run_active(&mut s, 2_400 * S, 100 * S);
    s.token();
    until_prompt(&mut s);
    assert_eq!(s.server.renew_calls, 0);
    s.step(10 * S);
    s.token();
    assert_eq!(s.server.renew_calls, 1);
    assert!(s
        .actions
        .iter()
        .any(|(_, a)| matches!(a, Action::PromptClosed { autoclosed: true })));
    assert!(s.stopped_at.is_none());
}

#[test]
fn ac_qt06_4_tu_choi_hoac_het_60_giay_thi_dung_voi_ly_do_renew_declined() {
    // Het 60 giay.
    let mut s = Sim::account(3_600_000, 20, seeded(3));
    run_active(&mut s, 2_400 * S, 100 * S);
    s.token();
    s.run(700 * S, S);
    let stop = s.actions.iter().find_map(|(t, a)| {
        if let Action::Stop { reason, .. } = a {
            Some((*t, *reason))
        } else {
            None
        }
    });
    let (_, reason) = stop.expect("phai dung");
    assert_eq!(reason, StopReason::RenewDeclined);
    assert_eq!(reason.wire(), "renew_declined");
    assert_eq!(s.server.renew_calls, 0);
    // Bam Dung ngay.
    let mut s = Sim::account(3_600_000, 20, seeded(4));
    run_active(&mut s, 2_400 * S, 100 * S);
    s.token();
    // chay toi khi hop thoai hien roi bam dung
    while s.prompts_shown() == 0 {
        s.step(S);
    }
    s.answer(false);
    assert!(s.stopped_at.is_some());
    assert_eq!(s.server.renew_calls, 0);
    assert!(s.driver.as_ref().unwrap().is_declined());
}

#[test]
fn ac_qt06_5_should_renew_chi_la_goi_y_khong_ra_lenh_gia_han() {
    let l = Lease {
        id: "l".into(),
        end_ms: 3_600_000,
        len_ms: 3_600_000,
    };
    let mut d = LeaseDriver::new(0, l, Box::new(FixedRng(0.0)));
    let out = d.on(
        100 * S,
        Ev::HeartbeatOk {
            remaining_seconds: 500,
            should_renew: true,
        },
    );
    assert!(out.is_empty());
    assert!(!d
        .tick(101 * S)
        .iter()
        .any(|c| matches!(c, Cmd::Renew { .. } | Cmd::CheckGate { .. })));
}

#[test]
fn ac_qt06_6_lease_ngan_thi_dem_nguoc_la_min_60_giay_va_con_lai_tru_60() {
    use rlt_guard::idle::Guard;
    use rlt_guard::prefs::Mode;
    let mut g = Guard::new(Mode::Account, Some(30));
    g.start(0);
    // Con lai toi lease_end = 100 giay, khong hoat dong 400 giay.
    let (d, acts) = g.renew_due(400 * S, Some(500 * S));
    assert_eq!(d, rlt_guard::RenewDecision::Ask);
    match acts[0] {
        Action::PromptShown(p) => {
            assert_eq!(p.total_ms, 40_000, "min(60, 100-60)");
            assert_eq!(p.deadline_ms, 440_000);
        }
        _ => panic!(),
    }
    // Con lai 3000 giay: 60 giay.
    let mut g = Guard::new(Mode::Account, Some(30));
    g.start(0);
    let (_, acts) = g.renew_due(400 * S, Some(3_400 * S));
    match acts[0] {
        Action::PromptShown(p) => assert_eq!(p.total_ms, 60_000),
        _ => panic!(),
    }
}

#[test]
fn ac_qt02_5_hai_lop_cung_toi_han_chi_mot_hop_thoai_va_giu_ghi_thoa_ca_hai() {
    use rlt_guard::idle::Guard;
    use rlt_guard::prefs::Mode;
    let mut g = Guard::new(Mode::Account, Some(5));
    g.start(0);
    let shown = g.tick(5 * MIN);
    assert_eq!(shown.len(), 1);
    // Lop 2 toi moc khi hop thoai lop 1 dang hien: khong them hop thoai, han chot la han som hon.
    let (d, acts) = g.renew_due(5 * MIN + 10 * S, Some(5 * MIN + 100 * S));
    assert_eq!(d, rlt_guard::RenewDecision::Ask);
    assert!(acts.is_empty(), "khong hien hop thoai thu hai");
    assert_eq!(
        g.prompt().unwrap().deadline_ms,
        5 * MIN + 10 * S + 30 * S,
        "min(60, 90-60) = 30 giay, som hon han cu"
    );
    // Giu ghi: thoa ca hai => RenewNow.
    let acts = g.answer(5 * MIN + 20 * S, true);
    assert!(acts.contains(&Action::RenewNow));
}

#[test]
fn t2_lich_backoff_equal_jitter_va_toi_da_402_giay() {
    // Bo sinh so luon chon can tren (~1.0): cho = tran. Tong cho 9 khoang + 10 lan x 10 s = 402.
    let mut hi = FixedRng(0.999_999);
    let caps = [2u64, 4, 8, 16, 32, 60, 60, 60, 60];
    let mut total = 0;
    for c in caps {
        let w = equal_jitter_ms(c, &mut hi);
        assert!(
            w >= c * 500 && w <= c * 1000,
            "{w} ngoai [{}, {}]",
            c * 500,
            c * 1000
        );
        total += w;
    }
    assert!(
        total + 10 * 10 * 1000 <= 402_000 + 10,
        "tong = {}",
        total + 100_000
    );
    // Can duoi: cho = tran/2.
    let mut lo = FixedRng(0.0);
    assert_eq!(equal_jitter_ms(60, &mut lo), 30_000);
}

#[test]
fn t3_server_chet_luc_con_1000_giay_hoi_phuc_sau_300_giay() {
    let mut s = Sim::account(3_600_000, 30, seeded(5));
    s.server.down.push((2_600 * S, 2_900 * S)); // lease con 1000 s, chet 300 s
    run_active(&mut s, 3_300 * S, 100 * S);
    assert!(s.stopped_at.is_none(), "phien khong duoc dung");
    assert_eq!(s.server.mints, 1);
    assert!(s.count_cmd(|c| matches!(c, Cmd::NextLeaseReady { .. })) == 1);
    // Toi bien lease thi chuyen luong, khong offline.
    run_active(&mut s, 3_650 * S, 100 * S);
    assert_eq!(s.count_cmd(|c| matches!(c, Cmd::SwitchStream { .. })), 1);
    assert_eq!(s.count_cmd(|c| matches!(c, Cmd::Offline { .. })), 0);
}

#[test]
fn t4_nhip_tim_loi_bac_0_o_nhip_1_va_2_bac_1_o_nhip_3_va_khong_dung_phien() {
    let mut s = Sim::account(3_600_000, 30, seeded(6));
    s.server.down.push((0, 400 * S));
    run_active(&mut s, 500 * S, 100 * S);
    let tiers: Vec<Tier> = s.warns.iter().map(|w| w.1).collect();
    assert_eq!(tiers.first(), Some(&Tier::Icon));
    assert!(tiers.contains(&Tier::Notice));
    let t_notice = s.warns.iter().find(|w| w.1 == Tier::Notice).unwrap().0;
    // Nhip 1 luc 60 s; 3 nhip loi o 60, 120, 180 s; thong bao tai nhip loi thu 3 (<= 180 s + 10 s het han).
    assert!(
        (180 * S..=200 * S).contains(&t_notice),
        "notice luc {t_notice}"
    );
    assert!(s.stopped_at.is_none());
    // Server ve: canh bao xoa.
    assert!(s.cmds.iter().any(|(_, c)| matches!(c, Cmd::ClearWarn)));
}

#[test]
fn t5_server_chet_suot_lease_het_thi_offline_va_tu_noi_lai_toi_da_30_phut() {
    let mut s = Sim::account(900_000, 120, seeded(8));
    s.server.down.push((0, u64::MAX));
    // Giu hoat dong de cong "can nguoi" cho qua (am thanh cuc bo tinh la hoat dong).
    while s.now < 3_000 * S {
        if s.now.is_multiple_of(30 * S) {
            s.guard.on_level(s.now, true);
            s.guard.set_stream_open(s.now, false);
        }
        s.step(S);
    }
    assert_eq!(s.count_cmd(|c| matches!(c, Cmd::Offline { .. })), 1);
    assert_eq!(s.count_cmd(|c| matches!(c, Cmd::AutoRetryExhausted)), 1);
    let resumes = renew_cmds(&s)
        .iter()
        .filter(|(_, c)| {
            matches!(
                c,
                Cmd::Renew {
                    resume_of: Some(_),
                    ..
                }
            )
        })
        .count();
    assert!(resumes >= 20, "so lan thu noi lai {resumes}");
    // Het 30 phut tu thu: khong thu them (tru thu cong).
    let n = renew_cmds(&s).len();
    s.run(300 * S, S);
    assert_eq!(renew_cmds(&s).len(), n);
}

#[test]
fn t6_ac_qt06_7_server_ve_sau_khi_lease_het_co_hoat_dong_thi_resume_tu_dong() {
    let mut s = Sim::account(900_000, 120, seeded(9));
    s.server.down.push((0, 1_200 * S)); // chet den 20 phut, lease het luc 900 s
    while s.now < 1_500 * S {
        if s.driver.as_ref().unwrap().is_offline() {
            // Luong da dong: am thanh cuc bo vuot nguong la hoat dong.
            s.guard.set_stream_open(s.now, false);
            s.guard.on_level(s.now, true);
        } else if s.now.is_multiple_of(100 * S) {
            s.token();
        }
        s.step(S);
    }
    assert_eq!(s.prompts_shown(), 0, "co hoat dong thi khong hoi");
    assert_eq!(s.count_cmd(|c| matches!(c, Cmd::ResumeStream { .. })), 1);
    let first_resume = renew_cmds(&s)
        .into_iter()
        .find(|(_, c)| {
            matches!(
                c,
                Cmd::Renew {
                    resume_of: Some(_),
                    ..
                }
            )
        })
        .unwrap();
    match first_resume.1 {
        Cmd::Renew { resume_of, .. } => assert_eq!(resume_of.as_deref(), Some("lease-1")),
        _ => unreachable!(),
    }
}

#[test]
fn ac_qt06_7b_khong_hoat_dong_sau_khi_mat_lien_lac_thi_hoi_nguoi_truoc_khi_xin_lease_moi() {
    let mut s = Sim::account(900_000, 30, seeded(10));
    s.server.down.push((0, 1_500 * S));
    // Gia han som luc ~450 s co hoat dong (token luc 400 s) nen khong hoi; sau do im lang toi het lease 900 s.
    run_active(&mut s, 400 * S, 100 * S);
    s.token();
    until_prompt(&mut s);
    assert!(s.driver.as_ref().unwrap().is_offline());
    assert!(s.now >= 900 * S);
    assert_eq!(s.count_cmd(|c| matches!(c, Cmd::Offline { .. })), 1);
    assert!(
        !renew_cmds(&s).iter().any(|(_, c)| matches!(
            c,
            Cmd::Renew {
                resume_of: Some(_),
                ..
            }
        )),
        "khong goi renew noi lai truoc khi hoi nguoi"
    );
    let p = s
        .actions
        .iter()
        .find_map(|(_, a)| {
            if let Action::PromptShown(p) = a {
                Some(*p)
            } else {
                None
            }
        })
        .unwrap();
    assert_eq!(p.kind, PromptKind::Renew);
    assert_eq!(p.total_ms, 60_000);
    s.answer(true);
    s.run(900 * S, S); // server ve luc 1500 s
    assert_eq!(s.count_cmd(|c| matches!(c, Cmd::ResumeStream { .. })), 1);
}

#[test]
fn t7_mat_phan_hoi_sau_khi_mint_thi_thu_lai_cung_request_id_chi_mint_mot_lan() {
    let mut s = Sim::account(3_600_000, 30, seeded(11));
    s.server.lose_first_renew_response = true;
    run_active(&mut s, 3_300 * S, 100 * S);
    assert_eq!(s.server.mints, 1, "server gia dem dung 1 lan mint");
    assert!(s.server.renew_calls >= 2);
    assert!(s.count_cmd(|c| matches!(c, Cmd::NextLeaseReady { .. })) == 1);
}

#[test]
fn t8_bao_hoi_phuc_9_app_gia_tong_yeu_cau_60_giay_dau_khong_vuot_40() {
    // 9 app, server chet tu 2600 s toi 2900 s (sau 300 s). Dem yeu cau trong 60 giay dau sau khi ve.
    let mut counts = vec![];
    let mut sims: Vec<Sim> = (0..9u64)
        .map(|i| Sim::account(3_600_000, 30, seeded(100 + i)))
        .collect();
    for s in sims.iter_mut() {
        s.server.down.push((2_600 * S, 2_900 * S));
        run_active(s, 3_100 * S, 100 * S);
    }
    for s in &sims {
        let n = s
            .server
            .log
            .iter()
            .filter(|r| r.at_ms >= 2_900 * S && r.at_ms < 2_960 * S)
            .count();
        counts.push(n);
    }
    let total: usize = counts.iter().sum();
    assert!(
        total <= 40,
        "tong yeu cau 60 giay dau = {total} ({counts:?})"
    );
    assert!(sims.iter().all(|s| s.server.mints <= 1));
}

#[test]
fn t12_byok_khi_server_chet_khong_goi_server_lease() {
    let mut s = Sim::byok(Some(10));
    s.server.down.push((0, u64::MAX));
    s.run(20 * MIN, S);
    assert!(s.server.log.is_empty());
}

#[test]
fn ma_loi_khong_thu_lai_thi_di_thang_toi_thong_bao() {
    let mut s = Sim::account(3_600_000, 30, seeded(12));
    s.server.renew_error = Some(("quota_exhausted".into(), None));
    run_active(&mut s, 3_300 * S, 100 * S);
    assert_eq!(s.server.renew_calls, 1, "khong vong lap thu lai");
    assert_eq!(s.count_cmd(|c| matches!(c, Cmd::Fatal { .. })), 1);
}

#[test]
fn retry_after_duoc_ton_trong() {
    let mut s = Sim::account(3_600_000, 30, seeded(13));
    s.server.renew_error = Some(("rate_limited".into(), Some(90 * S)));
    run_active(&mut s, 3_300 * S, 100 * S);
    let r = renew_cmds(&s);
    assert!(r.len() >= 2);
    assert!(r[1].0 - r[0].0 >= 90 * S, "cho {} < 90 s", r[1].0 - r[0].0);
}

#[test]
fn nhip_tim_gui_so_giay_tich_luy_don_dieu_tang() {
    let l = Lease {
        id: "l".into(),
        end_ms: 3_600_000,
        len_ms: 3_600_000,
    };
    let mut d = LeaseDriver::new(0, l, Box::new(FixedRng(0.0)));
    d.on(10, Ev::Reported(100));
    d.on(10, Ev::Reported(50)); // giam bi bo qua
    let c = d.tick(60 * S);
    assert!(c.iter().any(|c| matches!(
        c,
        Cmd::Heartbeat {
            reported_seconds: 100,
            ..
        }
    )));
}

/// RV-L1: sau khi noi lai bang `resume_of` (lease moi o may chu bat dau tu 0 giay), nhip tim va `end` chi duoc gui
/// so giay cua RIENG lease moi, khong phai so tich luy ca phien.
#[test]
fn rv_l1_sau_noi_lai_nhip_tim_gui_so_giay_rieng_cua_lease_moi() {
    use rlt_guard::idle::RenewDecision;
    use rlt_guard::lease::Grant;
    let l = Lease {
        id: "l1".into(),
        end_ms: 3_600_000,
        len_ms: 3_600_000,
    };
    let mut d = LeaseDriver::new(0, l, Box::new(FixedRng(0.0)));
    d.on(60 * S, Ev::Reported(600));
    let hb = d.tick(60 * S);
    assert!(hb.iter().any(|c| matches!(c, Cmd::Heartbeat { reported_seconds: 600, .. })));
    // May chu da dong lease theo TTL: 410 lease_ended, vao che do noi lai.
    let mut now = 1000 * S;
    d.on(now, Ev::Reported(1000));
    d.on(now, Ev::HeartbeatLeaseEnded);
    let mut resumed = false;
    for _ in 0..600 {
        now += S;
        d.on(now, Ev::Reported(now / S));
        let mut cmds = d.tick(now);
        if cmds.iter().any(|c| matches!(c, Cmd::CheckGate { .. })) {
            cmds.extend(d.on(now, Ev::Gate(RenewDecision::Go)));
        }
        for c in cmds {
            if let Cmd::Renew { resume_of: Some(_), .. } = c {
                resumed = true;
            }
        }
        if resumed {
            break;
        }
    }
    assert!(resumed, "phai thu noi lai kem resume_of");
    let at_resume = now / S;
    d.on(
        now,
        Ev::RenewOk(Grant {
            lease_id: "l2".into(),
            max_session_ms: 3_600_000,
        }),
    );
    assert_eq!(d.reported_base(), at_resume, "moc la so giay tich luy luc lease moi bat dau");
    // 61 s sau, app da ghi them 61 s: lease moi chi bao 61, khong phai at_resume + 61.
    d.on(now + 61 * S, Ev::Reported(at_resume + 61));
    assert_eq!(d.lease_reported(), 61);
    let hb = d.tick(now + 61 * S);
    assert!(
        hb.iter().any(|c| matches!(c, Cmd::Heartbeat { lease_id, reported_seconds: 61 } if lease_id == "l2")),
        "{hb:?}"
    );
}
