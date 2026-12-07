//! Lop 3 cua tinh nang chong quen tat phien: han muc ghi am o may chu (spec US-QT07..QT10) va luat ADR-26 muc 19
//! (gia han som, request_id, nối lai, an han sau khoi dong, reported_seconds don dieu).
//!
//! Chay hoan toan tren Soniox GIA (backend mo phong, khoa `sim_...`, ws_url `.invalid`). Khong goi mang, khong doc file bi mat.
//! Dong ho la dong ho gia: moi test tu dat gio ve mot moc UTC co dinh de ranh gioi ngay/thang khong phu thuoc gio chay.

mod common;
use common::*;
use rlt_account_server::lease::RenewReq;
use rlt_account_server::service::AuthCtx;
use rlt_account_server::{Clock, Config, LeaseBackend, Service};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

/// 2027-03-15 12:00:00 UTC (giua thang, giua ngay).
const MID: i64 = 1_805_112_000;
/// 2027-03-15 00:00:00 UTC.
const DAY0: i64 = 1_805_068_800;
const DAY: i64 = 86_400;
/// 2027-12-31 23:50:00 UTC va 2028-01-01 00:00:00 UTC.
const NYE_2350: i64 = 1_830_297_000;
const NEW_YEAR: i64 = 1_830_297_600;
/// 2027-04-01 00:00:00 UTC.
const APRIL: i64 = 1_806_537_600;

/// Dong ho DONG BANG tai MID (RV-S1): khong cong gio that, nen ranh gioi giay khong the lech 1 giay giua cac buoc.
/// Che ban `svc_with` dung chung (dung gio that) chi trong file nay.
fn svc_with(c: Config) -> (Arc<Service>, Clock) {
    let clock = Clock::frozen(MID);
    (Arc::new(Service::in_memory(c, clock.clone())), clock)
}

fn svc() -> (Arc<Service>, Clock) {
    svc_with(cfg())
}

fn at(clock: &Clock, ts: i64) {
    clock.advance(ts - clock.now());
}

fn lid(v: &Value) -> String {
    v["lease_id"].as_str().unwrap().to_string()
}

/// Tai khoan co nhieu gio goi de han muc goi khong phai la cai chan.
fn rich(s: &Service, c: &AuthCtx) -> String {
    s.admin_grant_seconds(&c.account_id, 100_000).unwrap();
    c.account_id.clone()
}

fn put_usage(s: &Service, account: &str, day: i64, seconds: i64) {
    s.with_db(|c| {
        c.execute(
            "INSERT INTO usage_day (account_id, day, seconds, over_seconds) VALUES (?1,?2,?3,0)
             ON CONFLICT(account_id, day) DO UPDATE SET seconds = ?3",
            rusqlite::params![account, day, seconds],
        )
        .unwrap();
    });
}

fn used_day(s: &Service, account: &str, day: i64) -> i64 {
    s.with_db(|c| c.query_row("SELECT COALESCE(SUM(seconds),0) FROM usage_day WHERE account_id = ?1 AND day = ?2", rusqlite::params![account, day], |r| r.get(0)).unwrap())
}

fn used_total(s: &Service, account: &str) -> i64 {
    s.with_db(|c| c.query_row("SELECT COALESCE(SUM(seconds),0) FROM usage_day WHERE account_id = ?1", rusqlite::params![account], |r| r.get(0)).unwrap())
}

fn reserved_of(s: &Service, c: &AuthCtx) -> i64 {
    s.account_view(c).unwrap()["quota"]["reserved_seconds"].as_i64().unwrap()
}

/// Troi `step` giay roi gui nhip tim kem so giay tich luy `reported`.
fn beat(s: &Service, c: &AuthCtx, clock: &Clock, lease: &str, step: i64, reported: i64) -> Value {
    clock.advance(step);
    s.heartbeat(c, lease, Some(reported)).unwrap()
}

/// Troi `total` giay, nhip tim moi `step` giay, bao so giay tich luy theo dong ho (nhu app that).
fn run(s: &Service, c: &AuthCtx, clock: &Clock, lease: &str, from: i64, total: i64, step: i64) -> Value {
    let mut e = from;
    let mut last = Value::Null;
    while e < from + total {
        let d = step.min(from + total - e);
        e += d;
        last = beat(s, c, clock, lease, d, e);
    }
    last
}

// ======================================================================
// US-QT07: han muc ngay, thang
// ======================================================================

// AC-QT07.1: 100 nhip tim gia, tong khop
#[test]
fn ac_qt07_1_hundred_fake_heartbeats_add_up_to_used_day_and_month() {
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let acc = rich(&s, &c);
    let g = s.start_lease(&c).unwrap();
    for i in 1..=100 {
        beat(&s, &c, &clock, &lid(&g), 30, 30 * i);
    }
    assert_eq!(used_day(&s, &acc, MID / DAY), 3000);
    assert_eq!(used_total(&s, &acc), 3000);
    // /end khong cong them: so giay tinh la 3000, khong bi tinh hai lan
    let e = s.end_lease(&c, &lid(&g), Some(3000)).unwrap();
    assert_eq!(e["charged_seconds"], 3000);
    assert_eq!(used_total(&s, &acc), 3000);
    assert_eq!(s.account_view(&c).unwrap()["quota"]["used_seconds"], 3000);
}

// AC-QT07.1: nhip tim lap lai cung so khong cong hai lan; /end cong phan con thieu
#[test]
fn ac_qt07_1_repeated_report_is_not_counted_twice_and_end_adds_the_rest() {
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let acc = rich(&s, &c);
    let g = s.start_lease(&c).unwrap();
    beat(&s, &c, &clock, &lid(&g), 60, 60);
    s.heartbeat(&c, &lid(&g), Some(60)).unwrap();
    s.heartbeat(&c, &lid(&g), Some(60)).unwrap();
    assert_eq!(used_total(&s, &acc), 60);
    clock.advance(40);
    s.end_lease(&c, &lid(&g), Some(100)).unwrap();
    assert_eq!(used_total(&s, &acc), 100);
}

// AC-QT07.2: remaining = min(goi, ngay, thang); khoa co han min(L_max, remaining + 60)
#[test]
fn ac_qt07_2_lease_is_min_of_plan_day_and_month_plus_60() {
    // ngay con 120 giay -> khoa <= 180
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let acc = rich(&s, &c);
    put_usage(&s, &acc, MID / DAY, 10_800 - 120);
    let g = s.start_lease(&c).unwrap();
    assert_eq!(g["max_session_seconds"], 180);
    assert_eq!(g["limit_kind"], "day");
    s.end_lease(&c, &lid(&g), None).unwrap();

    // thang con 120 giay (trong khi ngay con rong) -> 180
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-2", "b@example.test", "dev-2");
    let acc = rich(&s, &c);
    put_usage(&s, &acc, MID / DAY - 5, 72_000 - 120);
    let g = s.start_lease(&c).unwrap();
    assert_eq!(g["max_session_seconds"], 180);
    assert_eq!(g["limit_kind"], "month");

    // goi con 100 -> 160, du ngay thang con nhieu
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-3", "c@example.test", "dev-3");
    let g = s.start_lease(&c).unwrap();
    run(&s, &c, &clock, &lid(&g), 0, 3500, 60);
    s.end_lease(&c, &lid(&g), None).unwrap();
    let g = s.start_lease(&c).unwrap();
    assert_eq!(g["max_session_seconds"], 160);

    // rong ca ba: tran L_max 3600
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-4", "d@example.test", "dev-4");
    rich(&s, &c);
    assert_eq!(s.start_lease(&c).unwrap()["max_session_seconds"], 3600);
}

// AC-QT07.3: tu choi bang ma rieng cho ngay va thang, kem thoi diem dat lai (UTC)
#[test]
fn ac_qt07_3_day_and_month_have_their_own_error_code_and_resets_at() {
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let acc = rich(&s, &c);
    put_usage(&s, &acc, MID / DAY, 10_800);
    let e = s.start_lease(&c).unwrap_err();
    assert_eq!((e.status, e.code), (402, "cap_day"));
    let x = e.extra.unwrap();
    assert_eq!(x["resets_at"], DAY0 + DAY);
    assert_eq!(x["remaining_seconds"], 0);
    assert_eq!(x["cap_type"], "day");
    assert_eq!(count(&s, "lease"), 0);

    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-2", "b@example.test", "dev-2");
    let acc = rich(&s, &c);
    put_usage(&s, &acc, MID / DAY - 3, 72_000);
    let e = s.start_lease(&c).unwrap_err();
    assert_eq!((e.status, e.code), (402, "cap_month"));
    assert_eq!(e.extra.unwrap()["resets_at"], APRIL);
    // khac `quota_exhausted` cua goi
    let (s, _) = svc();
    let c = ctx(&s, "sub-3", "a@example.test", "dev-3");
    ctx(&s, "sub-4", "a@example.test", "dev-4");
    let c0 = ctx(&s, "sub-4", "a@example.test", "dev-5");
    let _ = c;
    assert_eq!(s.start_lease(&c0).unwrap_err().code, "quota_exhausted");
}

// AC-QT07.3: /renew cung bi tu choi khi het han muc
#[test]
fn ac_qt07_3_renew_is_refused_when_cap_reached() {
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    rich(&s, &c);
    let g = s.start_lease(&c).unwrap();
    beat(&s, &c, &clock, &lid(&g), 60, 60);
    s.admin_set_cap_config("owner", "cap_day_seconds", "60").unwrap(); // dung bang so da dung: con 0
    let e = s.renew(&c, &lid(&g)).unwrap_err();
    assert_eq!((e.status, e.code), (402, "cap_day"));
    assert_eq!(e.extra.unwrap()["resets_at"], DAY0 + DAY);
}

// AC-QT07.4: dung thu (goi) la tran nho hon thi ap tran do; thong diep neu dung tran dang chan
#[test]
fn ac_qt07_4_smaller_of_trial_and_cap_applies_and_names_the_blocking_one() {
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let g = s.start_lease(&c).unwrap();
    // dung thu 3600 < ngay 10800: tran dang chan la dung thu
    let h = beat(&s, &c, &clock, &lid(&g), 60, 60);
    assert_eq!(h["cap_type"], "trial");
    assert_eq!(h["cap_total_seconds"], 3600);
    assert_eq!(h["remaining_seconds"], 3540);
    s.end_lease(&c, &lid(&g), None).unwrap();
    // ha tran ngay duoi phan con lai cua dung thu: tran dang chan doi sang ngay
    s.admin_set_account_cap("owner", &c.account_id, Some(500), None).unwrap();
    let g = s.start_lease(&c).unwrap();
    assert_eq!(g["max_session_seconds"], 500 - 60 + 60);
    let h = beat(&s, &c, &clock, &lid(&g), 60, 60);
    assert_eq!(h["cap_type"], "day");
    assert_eq!(h["cap_total_seconds"], 500);
    // dung thu het truoc: tran dang chan la dung thu, ma loi la quota_exhausted
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-2", "b@example.test", "dev-2");
    let g = s.start_lease(&c).unwrap();
    run(&s, &c, &clock, &lid(&g), 0, 3540, 60);
    clock.advance(60); // dung moc het phan giu cho: may chu dong lease, tinh du 3600
    s.end_lease(&c, &lid(&g), None).unwrap();
    let e = s.start_lease(&c).unwrap_err();
    assert_eq!((e.status, e.code), (402, "quota_exhausted"));
    assert_eq!(e.extra.unwrap()["cap_type"], "trial");
}

// AC-QT07.5: cau hinh thieu hoac sai -> mac dinh, khong bao gio "khong gioi han"
#[test]
fn ac_qt07_5_missing_or_invalid_config_falls_back_to_default_never_unlimited() {
    use rlt_account_server::config::{parse_cap_ratio, parse_cap_seconds};
    for bad in ["", "abc", "-1", "1.5", "NaN", "1e3", " "] {
        assert_eq!(parse_cap_seconds(bad), None, "{bad:?}");
    }
    assert_eq!(parse_cap_seconds(" 900 "), Some(900));
    for bad in ["", "0", "-0.5", "1.5", "nan", "inf", "x"] {
        assert_eq!(parse_cap_ratio(bad), None, "{bad:?}");
    }
    assert_eq!(parse_cap_ratio("0.8"), Some(0.8));

    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let acc = rich(&s, &c);
    // ghi thang vao CSDL gia tri hong (bo qua cua admin) o ca ba tang
    s.with_db(|d| {
        for (k, v) in [("cap_day_seconds", "abc"), ("cap_month_seconds", "-5"), ("cap_warn_ratio", "7")] {
            d.execute("INSERT INTO cap_config (key, value, updated_at) VALUES (?1,?2,0)", rusqlite::params![k, v]).unwrap();
        }
        d.execute("INSERT INTO cap_override (account_id, cap_day_seconds, cap_month_seconds, updated_at) VALUES (?1,-1,-9,0)", [&acc]).unwrap();
    });
    put_usage(&s, &acc, MID / DAY, 10_800 - 100); // mac dinh ngay 10800 -> con 100
    let g = s.start_lease(&c).unwrap();
    assert_eq!(g["max_session_seconds"], 160);
    let h = beat(&s, &c, &clock, &lid(&g), 10, 10);
    assert_eq!(h["cap_warn_ratio"], 0.8);
    assert_eq!(h["cap_total_seconds"], 10_800);

    // xoa cau hinh ve mac dinh cung dung, va admin tu choi gia tri sai
    let (s, _) = svc();
    for (k, v) in [("cap_day_seconds", "-1"), ("cap_day_seconds", "abc"), ("cap_month_seconds", "1e3"), ("cap_warn_ratio", "0"), ("cap_warn_ratio", "1.5"), ("cap_warn_ratio", "nan")] {
        assert_eq!(s.admin_set_cap_config("owner", k, v).unwrap_err().code, "invalid_cap", "{k}={v}");
    }
    assert_eq!(s.admin_set_cap_config("owner", "khong_biet", "1").unwrap_err().code, "bad_request");
    assert_eq!(s.admin_set_cap_config("", "cap_day_seconds", "1").unwrap_err().code, "bad_request");
    assert_eq!(count(&s, "cap_config"), 0);
    assert_eq!(count(&s, "cap_audit"), 0, "gia tri sai khong ghi nhat ky");
}

#[test]
fn defaults_match_the_spec() {
    let c = Config::default();
    assert_eq!((c.cap_day_seconds, c.cap_month_seconds), (10_800, 72_000));
    assert_eq!(c.cap_warn_ratio, 0.8);
    assert_eq!((c.lease_max_seconds, c.heartbeat_ttl, c.trial_seconds), (3600, 180, 3600));
    assert!(c.blocked_v1, "blocked_v1 van bat mac dinh");
    assert_eq!(c.lease_backend, LeaseBackend::Simulated);
}

// AC-QT07.6: bao cao hang ngay
#[test]
fn ac_qt07_6_daily_report_counts_day_hits_month_hits_and_over_seconds() {
    let (s, clock) = svc();
    at(&clock, MID);
    let a = ctx(&s, "sub-a", "a@example.test", "d1");
    let b = ctx(&s, "sub-b", "b@example.test", "d2");
    let m = ctx(&s, "sub-m", "m@example.test", "d3");
    for x in [&a, &b, &m] {
        rich(&s, x);
    }
    put_usage(&s, &a.account_id, MID / DAY, 10_800);
    put_usage(&s, &b.account_id, MID / DAY, 10_800);
    put_usage(&s, &m.account_id, MID / DAY - 2, 72_000);
    for x in [&a, &b, &m] {
        let _ = s.start_lease(x).unwrap_err();
        let _ = s.start_lease(x).unwrap_err(); // thu lai khong dem hai lan
    }
    // mot tai khoan bi cat khi het phan giu cho: vuot dung 60 giay
    let (s2, clock2) = svc();
    at(&clock2, MID);
    let o = ctx(&s2, "sub-o", "o@example.test", "d4");
    rich(&s2, &o);
    s2.admin_set_account_cap("owner", &o.account_id, Some(600), None).unwrap();
    let g = s2.start_lease(&o).unwrap();
    run(&s2, &o, &clock2, &lid(&g), 0, 600, 60);
    clock2.advance(60);
    assert_eq!(s2.heartbeat(&o, &lid(&g), None).unwrap_err().code, "lease_ended");
    let r = s.cap_report(MID / DAY);
    assert_eq!(r["accounts_hit_day_cap"], 2);
    assert_eq!(r["accounts_hit_month_cap"], 1);
    assert_eq!(r["over_quota_seconds"], 0);
    let r2 = s2.cap_report(MID / DAY);
    assert_eq!(r2["over_quota_seconds"], 60);
    assert_eq!(r2["accounts_hit_day_cap"], 1, "bi cat khi het phan giu cho cung tinh la cham tran ngay");
    // ngay khac khong lan
    assert_eq!(s.cap_report(MID / DAY + 1)["accounts_hit_day_cap"], 0);
}

// ======================================================================
// US-QT08: canh bao
// ======================================================================

// AC-QT08.1, AC-QT08.2, AC-QT08.4 (truong tong hop o phan hoi heartbeat)
#[test]
fn ac_qt08_warns_at_80_percent_and_when_5_minutes_left_with_aggregate_fields_only() {
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let acc = rich(&s, &c);
    s.admin_set_account_cap("owner", &acc, Some(3000), None).unwrap();
    let g = s.start_lease(&c).unwrap();
    assert_eq!(g["max_session_seconds"], 3060);
    let mut e = 0;
    let mut seen = vec![];
    while e < 3000 {
        e += 60;
        let h = beat(&s, &c, &clock, &lid(&g), 60, e);
        seen.push((e, h));
    }
    for (e, h) in &seen {
        assert_eq!(h["cap_type"], "day");
        assert_eq!(h["cap_total_seconds"], 3000);
        assert_eq!(h["remaining_seconds"], 3000 - e);
        // 80% cua 3000 la 2400
        assert_eq!(h["cap_warn"], *e >= 2400 && *e < 3000, "e={e}");
        // con <= 300 giay
        assert_eq!(h["cap_warn5"], *e >= 2700 && *e < 3000, "e={e}");
        assert_eq!(h["cap_reached"], *e >= 3000, "e={e}");
        // chi so tong hop, khong co noi dung hop hay khoa
        let keys: Vec<&String> = h.as_object().unwrap().keys().collect();
        assert!(keys.iter().all(|k| !k.contains("auth") && !k.contains("key") && !k.contains("transcript")), "{keys:?}");
    }
    // dung muc 3000: chua bi cat (vuot 0 <= 60), chua dong lease
    let (_, last) = seen.last().unwrap();
    assert_eq!(last["cap_reached"], true);
    assert!(last.get("ended").is_none());
}

// AC-QT08.4: doi cap_warn_ratio co hieu luc o nhip tim ke tiep
#[test]
fn ac_qt08_4_changing_warn_ratio_takes_effect_on_next_heartbeat() {
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let acc = rich(&s, &c);
    s.admin_set_account_cap("owner", &acc, Some(1000), None).unwrap();
    let g = s.start_lease(&c).unwrap();
    let h = beat(&s, &c, &clock, &lid(&g), 60, 500);
    assert_eq!((h["cap_warn"].clone(), h["cap_warn_ratio"].clone()), (json!(false), json!(0.8)));
    s.admin_set_cap_config("owner", "cap_warn_ratio", "0.5").unwrap();
    let h = beat(&s, &c, &clock, &lid(&g), 60, 500);
    assert_eq!((h["cap_warn"].clone(), h["cap_warn_ratio"].clone()), (json!(true), json!(0.5)));
}

// ======================================================================
// US-QT09: cat cung + 60 giay
// ======================================================================

// AC-QT09.1: cham tran giua phien: vuot toi da 60 giay roi lease dong, ghi over_quota_seconds
#[test]
fn ac_qt09_1_hard_cut_overshoot_is_at_most_60_seconds() {
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let acc = rich(&s, &c);
    s.admin_set_account_cap("owner", &acc, Some(3000), None).unwrap();
    let g = s.start_lease(&c).unwrap();
    run(&s, &c, &clock, &lid(&g), 0, 3000, 60);
    clock.advance(60); // dung het phan giu cho (3060)
    let e = s.heartbeat(&c, &lid(&g), Some(3060)).unwrap_err();
    assert_eq!((e.status, e.code), (410, "lease_ended"));
    assert_eq!(e.extra.as_ref().unwrap()["end_reason"], "cap_day");
    let end = s.end_lease(&c, &lid(&g), None).unwrap();
    assert_eq!(end["charged_seconds"], 3060);
    assert_eq!(end["over_quota_seconds"], 60);
    assert_eq!(s.cap_report(MID / DAY)["over_quota_seconds"], 60);
    assert_eq!(used_day(&s, &acc, MID / DAY), 3060);
    // khong tu thu lai: xin lai bi tu choi voi cap_day
    assert_eq!(s.start_lease(&c).unwrap_err().code, "cap_day");
}

// AC-QT09.1 / AC-QT10.2: ha tran xuong duoi muc da dung -> remaining <= 0; qua dung sai thi lease bi dong
#[test]
fn ac_qt09_1_and_qt10_2_lowering_cap_below_usage_stops_the_session_but_does_not_revoke_the_key() {
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    rich(&s, &c);
    let g = s.start_lease(&c).unwrap();
    run(&s, &c, &clock, &lid(&g), 0, 600, 60);
    // vuot 30 giay: trong dung sai, chi bao het han muc
    s.admin_set_cap_config("owner", "cap_day_seconds", "570").unwrap();
    let h = beat(&s, &c, &clock, &lid(&g), 0, 600);
    assert_eq!(h["remaining_seconds"], 0);
    assert_eq!(h["cap_reached"], true);
    assert!(h.get("ended").is_none());
    // vuot dung 60: van trong dung sai
    s.admin_set_cap_config("owner", "cap_day_seconds", "540").unwrap();
    let h = beat(&s, &c, &clock, &lid(&g), 0, 600);
    assert_eq!(h["cap_reached"], true);
    assert!(h.get("ended").is_none());
    // vuot 61: may chu dong lease
    let h = beat(&s, &c, &clock, &lid(&g), 1, 601);
    assert_eq!(h["ended"], true);
    assert_eq!(h["end_reason"], "cap_day");
    assert_eq!(s.heartbeat(&c, &lid(&g), None).unwrap_err().code, "lease_ended");
    assert_eq!(s.account_view(&c).unwrap()["active_lease"], false);
}

// "Chinh xac tai tran": con dung 1 giay thi cap duoc, con 0 thi tu choi
#[test]
fn exactly_at_the_cap_boundary() {
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let acc = rich(&s, &c);
    put_usage(&s, &acc, MID / DAY, 10_799);
    let g = s.start_lease(&c).unwrap();
    assert_eq!(g["max_session_seconds"], 61);
    let h = beat(&s, &c, &clock, &lid(&g), 1, 1);
    assert_eq!((h["remaining_seconds"].clone(), h["cap_reached"].clone()), (json!(0), json!(true)));
    s.end_lease(&c, &lid(&g), Some(1)).unwrap();
    assert_eq!(s.start_lease(&c).unwrap_err().code, "cap_day");
    // thang: cung ranh gioi
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-2", "b@example.test", "dev-2");
    let acc = rich(&s, &c);
    put_usage(&s, &acc, MID / DAY - 1, 72_000 - 1);
    assert_eq!(s.start_lease(&c).unwrap()["max_session_seconds"], 61);
}

// AC-QT09.4: qua nua dem UTC giua phien: lan gia han ke tiep thay han muc ngay moi
#[test]
fn ac_qt09_4_crossing_utc_midnight_mid_session_splits_usage_and_resets_the_day_cap() {
    let (s, clock) = svc();
    at(&clock, DAY0 + 23 * 3600 + 1800); // 23:30
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let acc = rich(&s, &c);
    s.admin_set_account_cap("owner", &acc, Some(3600), None).unwrap();
    let g = s.start_lease(&c).unwrap();
    assert_eq!(g["max_session_seconds"], 3600);
    // 23:30 -> 23:59, moi phut mot nhip
    run(&s, &c, &clock, &lid(&g), 0, 1740, 60);
    assert_eq!(used_day(&s, &acc, DAY0 / DAY), 1740);
    // 00:00 -> 00:01 cua ngay moi
    let h = run(&s, &c, &clock, &lid(&g), 1740, 120, 60);
    assert_eq!(used_day(&s, &acc, DAY0 / DAY), 1740);
    assert_eq!(used_day(&s, &acc, DAY0 / DAY + 1), 120, "so giay sau nua dem tinh vao ngay moi");
    assert_eq!(h["cap_type"], "day");
    assert_eq!(h["remaining_seconds"], 3600 - 120, "han muc ngay da dat lai");
    assert_eq!(h["resets_at"], DAY0 + 2 * DAY);
    // gia han thay ngay moi
    let r = s.renew(&c, &lid(&g)).unwrap();
    assert_eq!(r["remaining_seconds"], 3480);
    assert_eq!(r["resets_at"], DAY0 + 2 * DAY);
}

// Thang moi: qua 31/12 sang 1/1 thi han muc thang dat lai, tran thang tinh theo thang UTC
#[test]
fn month_rollover_resets_the_month_cap_at_utc_midnight_of_the_first() {
    let (s, clock) = svc();
    at(&clock, NYE_2350);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let acc = rich(&s, &c);
    put_usage(&s, &acc, NYE_2350 / DAY - 10, 72_000);
    let e = s.start_lease(&c).unwrap_err();
    assert_eq!((e.status, e.code), (402, "cap_month"));
    assert_eq!(e.extra.unwrap()["resets_at"], NEW_YEAR);
    // het nua dem: thang moi, ngay moi
    at(&clock, NEW_YEAR + 30);
    let g = s.start_lease(&c).unwrap();
    assert_eq!(g["max_session_seconds"], 3600);
    let h = beat(&s, &c, &clock, &lid(&g), 60, 90);
    assert_eq!(h["cap_total_seconds"].as_i64().unwrap(), 10_800);
    assert!(h["remaining_seconds"].as_i64().unwrap() > 10_000);
    // thang 2 nam nhuan 2028 co 29 ngay: dung het thang 2 thi chi thang 3 moi dat lai
    let (s, clock) = svc();
    let feb_end = 1_835_481_600 - 3600; // 2028-02-29 23:00 UTC
    at(&clock, feb_end);
    let c = ctx(&s, "sub-2", "b@example.test", "dev-2");
    let acc = rich(&s, &c);
    put_usage(&s, &acc, feb_end / DAY - 20, 72_000);
    let e = s.start_lease(&c).unwrap_err();
    assert_eq!(e.code, "cap_month");
    assert_eq!(e.extra.unwrap()["resets_at"], 1_835_481_600); // 2028-03-01
}

// ======================================================================
// US-QT10: doi cau hinh o may chu
// ======================================================================

// AC-QT10.1 + AC-QT10.5: doi cau hinh co hieu luc ngay cho moi tai khoan; AC-QT10.4: nhat ky
#[test]
fn ac_qt10_config_change_applies_to_every_account_at_once_and_is_audited() {
    let (s, clock) = svc();
    at(&clock, MID);
    let a = ctx(&s, "sub-a", "a@example.test", "d1");
    let b = ctx(&s, "sub-b", "b@example.test", "d2");
    rich(&s, &a);
    rich(&s, &b);
    let ga = s.start_lease(&a).unwrap();
    assert_eq!(ga["max_session_seconds"], 3600);
    s.admin_set_cap_config("chu-dich-vu", "cap_day_seconds", "900").unwrap();
    // lease moi cua tai khoan khac: 900 + 60
    assert_eq!(s.start_lease(&b).unwrap()["max_session_seconds"], 960);
    // nhip tim ke tiep cua lease dang chay thay tran moi
    let h = beat(&s, &a, &clock, &lid(&ga), 30, 30);
    assert_eq!(h["cap_total_seconds"], 900);
    // nhat ky: nguoi doi, luc nao, gia tri cu va moi
    let (actor, at_, scope, key, old, new): (String, i64, String, String, String, String) = s.with_db(|d| {
        d.query_row("SELECT actor, at, scope, key, old_value, new_value FROM cap_audit", [], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?))
        })
        .unwrap()
    });
    assert_eq!((actor.as_str(), scope.as_str(), key.as_str(), old.as_str(), new.as_str()), ("chu-dich-vu", "global", "cap_day_seconds", "10800", "900"));
    assert!(at_ >= MID);
    // xoa -> ve mac dinh, cung ghi nhat ky
    s.admin_clear_cap_config("chu-dich-vu", "cap_day_seconds").unwrap();
    assert_eq!(count(&s, "cap_audit"), 2);
    let h = beat(&s, &a, &clock, &lid(&ga), 30, 60);
    assert_eq!(h["cap_total_seconds"], 10_800);
}

// AC-QT10.3: ghi de theo tai khoan; nhat ky dung ma mo chu khong dung email/sub
#[test]
fn ac_qt10_3_per_account_override_and_clear() {
    let (s, clock) = svc();
    at(&clock, MID);
    let a = ctx(&s, "sub-a", "a@example.test", "d1");
    let b = ctx(&s, "sub-b", "b@example.test", "d2");
    rich(&s, &a);
    rich(&s, &b);
    s.admin_set_account_cap("owner", &a.account_id, Some(7200), Some(36_000)).unwrap();
    let ga = s.start_lease(&a).unwrap();
    let h = beat(&s, &a, &clock, &lid(&ga), 60, 60);
    // tran dang chan la tran thang cua a (36000 con 35940) hay tran ngay (7200 con 7140): ngay nho hon
    assert_eq!((h["cap_type"].clone(), h["cap_total_seconds"].clone()), (json!("day"), json!(7200)));
    let gb = s.start_lease(&b).unwrap();
    let hb = beat(&s, &b, &clock, &lid(&gb), 60, 60);
    assert_eq!(hb["cap_total_seconds"], 10_800, "tai khoan khac khong bi anh huong");
    s.admin_set_account_cap("owner", &a.account_id, None, None).unwrap(); // bo ghi de
    let h = beat(&s, &a, &clock, &lid(&ga), 60, 120);
    assert_eq!(h["cap_total_seconds"], 10_800);
    assert_eq!(count(&s, "cap_override"), 0);
    assert_eq!(s.admin_set_account_cap("owner", "khong-co", Some(1), None).unwrap_err().status, 404);
    assert_eq!(s.admin_set_account_cap("owner", &a.account_id, Some(-1), None).unwrap_err().code, "invalid_cap");
    let audit: String = s.with_db(|d| {
        let mut st = d.prepare("SELECT actor || '|' || scope || '|' || key || '|' || old_value || '|' || new_value FROM cap_audit").unwrap();
        st.query_map([], |r| r.get::<_, String>(0)).unwrap().map(|x| x.unwrap()).collect::<Vec<_>>().join("\n")
    });
    assert!(!audit.contains("example.test") && !audit.contains("sub-a"), "nhat ky han muc khong chua email hay sub: {audit}");
    assert!(audit.contains("owner|"), "nhat ky ghi nguoi doi: {audit}");
    assert!(count(&s, "cap_audit") >= 4);
}

// ======================================================================
// ADR-26 muc 19: gia han som, request_id, nối lai, an han, reported don dieu
// ======================================================================

// 19.1: gia han som khi con <= 600 giay; khoa song 660 giay; giu cho khong dem hai lan; request_id idempotent
#[test]
fn adr19_1_early_renew_reserves_next_stream_and_is_idempotent_by_request_id() {
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    rich(&s, &c);
    let g = s.start_lease(&c).unwrap();
    assert_eq!(g["expires_in_seconds"], 60);
    // con 660 giay: chua bao should_renew
    let h = run(&s, &c, &clock, &lid(&g), 0, 2940, 60);
    assert_eq!(h["should_renew"], false);
    assert_eq!(h["lease_remaining_seconds"], 660);
    // con 600 giay: bao
    let h = beat(&s, &c, &clock, &lid(&g), 60, 3000);
    assert_eq!(h["should_renew"], true);
    assert_eq!(h["lease_remaining_seconds"], 600);

    let r = s.renew_with(&c, &lid(&g), RenewReq { request_id: Some("req-0001"), resume_of: None }).unwrap();
    assert_eq!(r["early"], true);
    assert_eq!(r["expires_in_seconds"], 660);
    assert_eq!(r["expires_at"].as_i64().unwrap(), clock.now() + 660);
    assert_eq!(r["max_session_seconds"], 3600);
    assert_eq!(r["reserved_added"], 3600);
    assert!(r["auth"].as_str().unwrap().starts_with("sim_"));
    assert_eq!(reserved_of(&s, &c), 7200);

    // gui lai cung request_id (mat phan hoi): cung khoa, khong giu them
    let again = s.renew_with(&c, &lid(&g), RenewReq { request_id: Some("req-0001"), resume_of: None }).unwrap();
    assert_eq!(again["auth"], r["auth"]);
    assert_eq!(again["replayed"], true);
    assert_eq!(reserved_of(&s, &c), 7200);
    assert_eq!(s.with_db(|d| d.query_row::<i64, _, _>("SELECT COUNT(*) FROM lease_request WHERE kind = 'early'", [], |r| r.get(0)).unwrap()), 1);

    // sau khi giu cho, lease con 4200 giay: khong con la gia han som; request_id khac chi noi lai luong
    let h = beat(&s, &c, &clock, &lid(&g), 60, 3060);
    assert_eq!(h["lease_remaining_seconds"], 4140);
    assert_eq!(h["should_renew"], false);
    let r2 = s.renew_with(&c, &lid(&g), RenewReq { request_id: Some("req-0002"), resume_of: None }).unwrap();
    assert_eq!(r2["early"], false);
    assert_eq!(r2["reserved_added"], 0);
    assert_eq!(r2["expires_in_seconds"], 60);
    assert_eq!(reserved_of(&s, &c), 7200);
    // khoa khong bi luu xuong CSDL
    assert!(!dump(&s).contains(r["auth"].as_str().unwrap()));
}

// 19.1: phan giu cho cho khoa gia han = min(con lai - phan lease hien tai con dung + 60, 3600)
#[test]
fn adr19_1_early_reservation_is_capped_by_what_is_really_left() {
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let acc = rich(&s, &c);
    s.admin_set_account_cap("owner", &acc, Some(4000), None).unwrap();
    let g = s.start_lease(&c).unwrap();
    assert_eq!(g["max_session_seconds"], 3600);
    let h = run(&s, &c, &clock, &lid(&g), 0, 3000, 60);
    assert_eq!(h["should_renew"], true);
    // ngay con 1000; lease hien tai con dung 600; sau do con 400 -> khoa tiep theo 460
    let r = s.renew(&c, &lid(&g)).unwrap();
    assert_eq!((r["early"].clone(), r["max_session_seconds"].clone(), r["reserved_added"].clone()), (json!(true), json!(460), json!(460)));
    assert_eq!(reserved_of(&s, &c), 3600 + 460);
}

// 19.1: lease cuoi (khong con han muc sau no): khong bao should_renew, renew chi noi lai luong, khong giu them
#[test]
fn adr19_1_last_lease_has_no_early_renew_but_can_reconnect() {
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1"); // dung thu 3600
    let g = s.start_lease(&c).unwrap();
    let h = run(&s, &c, &clock, &lid(&g), 0, 3000, 60);
    assert_eq!(h["should_renew"], false);
    let r = s.renew(&c, &lid(&g)).unwrap();
    assert_eq!(r["early"], false);
    assert_eq!(r["max_session_seconds"], 600);
    assert_eq!(r["reserved_added"], 0);
    assert_eq!(reserved_of(&s, &c), 3600);
    // gioi han ngay cung vay
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-2", "b@example.test", "dev-2");
    let acc = rich(&s, &c);
    s.admin_set_account_cap("owner", &acc, Some(1000), None).unwrap();
    let g = s.start_lease(&c).unwrap();
    let h = run(&s, &c, &clock, &lid(&g), 0, 900, 60);
    assert_eq!(h["lease_remaining_seconds"], 160);
    assert_eq!(h["should_renew"], false);
}

// 19.1: lease sap het hong noi lai: gia han khi con 700 giay la noi lai thuong, khong phai gia han som
#[test]
fn adr19_1_renew_outside_the_window_is_a_plain_reconnect() {
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    rich(&s, &c);
    let g = s.start_lease(&c).unwrap();
    run(&s, &c, &clock, &lid(&g), 0, 2900, 60);
    let r = s.renew(&c, &lid(&g)).unwrap();
    assert_eq!(r["early"], false);
    assert_eq!(r["max_session_seconds"], 700);
    assert_eq!(r["reconnect_count"], 1);
    assert_eq!(reserved_of(&s, &c), 3600);
}

// 19.2: `renew` co tran moi gio rieng
#[test]
fn adr19_2_renew_has_its_own_hourly_cap() {
    let mut cf = cfg();
    cf.renew_per_hour = 3;
    let (s, clock) = svc_with(cf);
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let g = s.start_lease(&c).unwrap();
    for _ in 0..3 {
        clock.advance(10);
        s.renew(&c, &lid(&g)).unwrap();
    }
    let e = s.renew(&c, &lid(&g)).unwrap_err();
    assert_eq!((e.status, e.code), (429, "rate_limited"));
    // gui lai request_id da xu ly khong tinh vao tran
    let (s, clock) = svc_with({
        let mut cf = cfg();
        cf.renew_per_hour = 1;
        cf
    });
    at(&clock, MID);
    let c = ctx(&s, "sub-2", "b@example.test", "dev-2");
    let g = s.start_lease(&c).unwrap();
    let rq = RenewReq { request_id: Some("same-id"), resume_of: None };
    s.renew_with(&c, &lid(&g), rq).unwrap();
    s.renew_with(&c, &lid(&g), rq).unwrap();
    assert_eq!(s.renew(&c, &lid(&g)).unwrap_err().code, "rate_limited");
    // het gio thi duoc lai
    clock.advance(3600);
    s.heartbeat(&c, &lid(&g), None).ok();
}

// request_id cho /lease: gui lai tra cung khoa, khong mo lease thu hai
#[test]
fn adr19_1_start_is_idempotent_by_request_id_and_validates_it() {
    let (s, _) = svc();
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let g = s.start_lease_with(&c, Some("11111111-2222-3333-4444-555555555555")).unwrap();
    let again = s.start_lease_with(&c, Some("11111111-2222-3333-4444-555555555555")).unwrap();
    assert_eq!(again["auth"], g["auth"]);
    assert_eq!(again["lease_id"], g["lease_id"]);
    assert_eq!(again["replayed"], true);
    assert_eq!(count(&s, "lease"), 1);
    assert_eq!(reserved_of(&s, &c), 3600, "khong giu cho hai lan");
    // request_id khac: van la phien thu hai -> 409
    assert_eq!(s.start_lease_with(&c, Some("another-id")).unwrap_err().code, "lease_active");
    for bad in ["co khoang trang", "x\ny", &"a".repeat(65), "dau/gach"] {
        assert_eq!(s.start_lease_with(&c, Some(bad)).unwrap_err().code, "bad_request", "{bad:?}");
    }
    // khoa khong nam trong CSDL
    assert!(!dump(&s).contains(g["auth"].as_str().unwrap()));
}

// 19.4: noi lai sau khi may chu chet
#[test]
fn adr19_4_resume_after_server_death_is_not_counted_and_not_blocked() {
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    rich(&s, &c);
    let g1 = s.start_lease(&c).unwrap();
    beat(&s, &c, &clock, &lid(&g1), 60, 60);
    // may chu "chet" 300 giay khong ai gui nhip: lease bi dong theo TTL
    clock.advance(300);
    assert_eq!(s.sweep(), 1);
    assert_eq!(s.heartbeat(&c, &lid(&g1), None).unwrap_err().code, "lease_ended");
    // 5 phien nua trong gio: tong 6 lan cap -> lan thu 7 bi tu choi
    for _ in 0..5 {
        let g = s.start_lease(&c).unwrap();
        clock.advance(5);
        s.end_lease(&c, &lid(&g), None).unwrap();
    }
    assert_eq!(s.start_lease(&c).unwrap_err().code, "rate_limited");
    // noi lai lease cu: duoc, khong tinh vao 6 lan
    clock.advance(1200);
    let r = s.renew_with(&c, "", RenewReq { request_id: Some("resume-1"), resume_of: Some(&lid(&g1)) }).unwrap();
    assert_eq!(r["resumed"], true);
    assert_eq!(r["resume_of"], g1["lease_id"]);
    assert_ne!(r["lease_id"], g1["lease_id"]);
    assert_eq!(s.account_view(&c).unwrap()["active_lease"], true);
    // van chi mot phien mot tai khoan: lease dang chay thi khong noi lai them
    let e = s.renew_with(&c, "", RenewReq { request_id: Some("resume-2"), resume_of: Some(&lid(&g1)) }).unwrap_err();
    assert_eq!((e.status, e.code), (409, "lease_active"));
    // gui lai cung request_id tra cung ket qua
    let rr = s.renew_with(&c, "", RenewReq { request_id: Some("resume-1"), resume_of: Some(&lid(&g1)) }).unwrap();
    assert_eq!(rr["lease_id"], r["lease_id"]);
    assert_eq!(rr["auth"], r["auth"]);
    assert_eq!(count(&s, "lease"), 7);
}

#[test]
fn adr19_4_resume_window_is_3600_seconds_after_the_lease_expiry_and_not_after_a_client_end() {
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    rich(&s, &c);
    let g1 = s.start_lease(&c).unwrap(); // het han luc MID + 3600
    clock.advance(300);
    s.sweep();
    // het han + 3600 giay: con duoc; +1 giay: het
    at(&clock, MID + 3600 + 3600 + 1);
    let e = s.renew_with(&c, "", RenewReq { request_id: None, resume_of: Some(&lid(&g1)) }).unwrap_err();
    assert_eq!((e.status, e.code), (410, "lease_ended"));
    at(&clock, MID + 3600 + 3600);
    s.renew_with(&c, "", RenewReq { request_id: None, resume_of: Some(&lid(&g1)) }).unwrap();
    // nguoi dung chu dong dung thi khong noi lai
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-2", "b@example.test", "dev-2");
    let g = s.start_lease(&c).unwrap();
    clock.advance(10);
    s.end_lease(&c, &lid(&g), None).unwrap();
    let e = s.renew_with(&c, "", RenewReq { request_id: None, resume_of: Some(&lid(&g)) }).unwrap_err();
    assert_eq!(e.code, "lease_ended");
    // lease cua nguoi khac
    let o = ctx(&s, "sub-3", "c@example.test", "dev-3");
    assert_eq!(s.renew_with(&o, "", RenewReq { request_id: None, resume_of: Some(&lid(&g)) }).unwrap_err().code, "lease_not_found");
    // resume cung kiem han muc
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-4", "d@example.test", "dev-4");
    let acc = rich(&s, &c);
    let g = s.start_lease(&c).unwrap();
    clock.advance(300);
    s.sweep();
    put_usage(&s, &acc, MID / DAY, 10_800);
    assert_eq!(s.renew_with(&c, "", RenewReq { request_id: None, resume_of: Some(&lid(&g)) }).unwrap_err().code, "cap_day");
}

// 19.6: reported_seconds tich luy don dieu; giam bi tu choi; gui lai khong tinh hai lan; /end idempotent
#[test]
fn adr19_6_reported_is_cumulative_monotonic_and_end_is_idempotent() {
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let acc = rich(&s, &c);
    let g = s.start_lease(&c).unwrap();
    beat(&s, &c, &clock, &lid(&g), 60, 100);
    let e = s.heartbeat(&c, &lid(&g), Some(50)).unwrap_err();
    assert_eq!((e.status, e.code), (422, "reported_decreased"));
    assert_eq!(e.extra.unwrap()["reported_seconds"], 100);
    assert_eq!(used_total(&s, &acc), 100, "bao giam khong lam doi so da dem");
    s.heartbeat(&c, &lid(&g), Some(100)).unwrap(); // bang nhau: chap nhan
    s.heartbeat(&c, &lid(&g), None).unwrap(); // khong bao: giu nguyen
    assert_eq!(s.end_lease(&c, &lid(&g), Some(10)).unwrap_err().code, "reported_decreased");
    let a = s.end_lease(&c, &lid(&g), Some(100)).unwrap();
    assert_eq!(a["charged_seconds"], 100);
    clock.advance(1000);
    let b = s.end_lease(&c, &lid(&g), Some(5)).unwrap(); // da dong: tra ket qua cu, khong kiem lai
    assert_eq!(a["charged_seconds"], b["charged_seconds"]);
    assert_eq!(used_total(&s, &acc), 100);
    assert_eq!(s.account_view(&c).unwrap()["quota"]["used_seconds"], 100);
}

// 19.2: an han 360 giay sau khi may chu khoi dong lai (CSDL tep, hai the hien Service)
#[test]
fn adr19_2_restart_grace_does_not_ttl_expire_leases_for_360_seconds() {
    let dir = std::env::temp_dir().join(format!("rlt-grace-{}-{}", std::process::id(), Clock::system().now()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("t.sqlite3");
    let p = path.to_str().unwrap();
    let clock = Clock::frozen(MID);
    let s1 = Service::new(cfg(), clock.clone(), rlt_account_server::db::open(Some(p)).unwrap());
    let c = ctx(&s1, "sub-1", "a@example.test", "dev-1");
    let g = s1.start_lease(&c).unwrap();
    clock.advance(60);
    s1.heartbeat(&c, &lid(&g), Some(60)).unwrap(); // nhip cuoi truoc khi may chu chet
    drop(s1);
    clock.advance(1000); // may chu chet 1000 giay
    let s2 = Service::new(cfg(), clock.clone(), rlt_account_server::db::open(Some(p)).unwrap());
    assert_eq!(s2.sweep(), 0, "vua len: chua dong theo TTL");
    clock.advance(359);
    assert_eq!(s2.sweep(), 0, "van trong 360 giay");
    // app ve kip trong an han: song tiep
    s2.heartbeat(&c, &lid(&g), Some(1400)).unwrap();
    // may chu len lai lan nua; nhip cuoi (truoc luc len) duoc an han, sau do het an han thi dong dung luat TTL
    clock.advance(50);
    let s3 = Service::new(cfg(), clock.clone(), rlt_account_server::db::open(Some(p)).unwrap());
    clock.advance(100);
    assert_eq!(s3.sweep(), 0, "nhip cuoi truoc luc len: con trong an han");
    clock.advance(270); // 370 giay sau khi s3 len, het an han
    assert_eq!(s3.sweep(), 1);
    let _ = s3.heartbeat(&c, &lid(&g), None).unwrap_err();
    drop((s2, s3));
    std::fs::remove_dir_all(&dir).ok();
}

// 19.2 phu: ngoai an han, TTL van dung nhu cu (doi chieu voi test san co)
#[test]
fn adr19_2_ttl_still_applies_to_leases_whose_heartbeat_is_after_server_start() {
    let (s, clock) = svc();
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let g = s.start_lease(&c).unwrap();
    clock.advance(181);
    assert_eq!(s.sweep(), 1, "nhip cuoi sau luc may chu len: khong duoc an han");
    let _ = g;
}

// ======================================================================
// Canh gioi: dong ho lech, nhip tim cham, hai lease dua nhau
// ======================================================================

#[test]
fn clock_skew_backwards_never_reduces_usage_and_fast_app_clock_is_clamped() {
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let acc = rich(&s, &c);
    let g = s.start_lease(&c).unwrap();
    beat(&s, &c, &clock, &lid(&g), 100, 100);
    clock.advance(-40); // dong ho may chu lui (NTP chinh)
    let h = s.heartbeat(&c, &lid(&g), None).unwrap();
    assert_eq!(used_total(&s, &acc), 100, "khong giam");
    assert_eq!(h["lease_remaining_seconds"], 3600 - 60);
    // dong ho app chay nhanh: bao lon hon nhieu so voi may chu thay -> ep ve phan giu cho, khong vuot
    at(&clock, MID + 200);
    s.heartbeat(&c, &lid(&g), Some(1_000_000)).unwrap();
    assert_eq!(used_total(&s, &acc), 3600);
    let e = s.end_lease(&c, &lid(&g), None).unwrap();
    assert!(e["charged_seconds"].as_i64().unwrap() <= 3600);
    // lui qua ca thoi diem bat dau lease: khong am, khong giam
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-0", "z@example.test", "dev-0");
    let acc = rich(&s, &c);
    let g = s.start_lease(&c).unwrap();
    clock.advance(-5000);
    let h = s.heartbeat(&c, &lid(&g), None).unwrap();
    assert_eq!(used_total(&s, &acc), 0);
    assert_eq!(h["lease_remaining_seconds"], 3600);
    // dong ho nhay toi truoc qua TTL: lease dong theo luat TTL, tinh den nhip cuoi + 180
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-2", "b@example.test", "dev-2");
    let g = s.start_lease(&c).unwrap();
    beat(&s, &c, &clock, &lid(&g), 30, 30);
    clock.advance(10_000);
    assert_eq!(s.heartbeat(&c, &lid(&g), Some(40)).unwrap_err().code, "lease_ended");
    assert_eq!(s.account_view(&c).unwrap()["quota"]["used_seconds"], 30 + 180);
}

#[test]
fn slow_heartbeat_inside_ttl_is_counted_by_server_observation_and_beyond_ttl_closes() {
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let acc = rich(&s, &c);
    let g = s.start_lease(&c).unwrap();
    clock.advance(170); // nhip cham 170 giay (< 180): app khong bao gi (reported 0)
    let h = s.heartbeat(&c, &lid(&g), Some(0)).unwrap();
    assert_eq!(h["ok"], true);
    assert_eq!(used_total(&s, &acc), 170, "may chu thay 170 giay: tinh du, khong tin app bao 0");
    clock.advance(181); // lan nay qua TTL
    let e = s.heartbeat(&c, &lid(&g), Some(351)).unwrap_err();
    assert_eq!(e.code, "lease_ended");
    // tinh den nhip cuoi + TTL = 170 + 180
    assert_eq!(s.account_view(&c).unwrap()["quota"]["used_seconds"], 350);
    assert_eq!(used_total(&s, &acc), 350);
}

#[test]
fn two_racing_leases_for_one_account_yield_exactly_one() {
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    rich(&s, &c);
    let mut ctxs = vec![];
    for i in 0..8 {
        ctxs.push(ctx(&s, "sub-1", "a@example.test", &format!("dev-race-{i}")));
        if i >= 2 {
            break;
        }
    }
    ctxs.push(c);
    let barrier = Arc::new(std::sync::Barrier::new(ctxs.len()));
    let results = Arc::new(Mutex::new(vec![]));
    let hs: Vec<_> = ctxs
        .into_iter()
        .map(|cx| {
            let (s, b, r) = (s.clone(), barrier.clone(), results.clone());
            std::thread::spawn(move || {
                b.wait();
                let out = s.start_lease(&cx).map(|g| lid(&g)).map_err(|e| (e.status, e.code));
                r.lock().unwrap().push(out);
            })
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
    let r = results.lock().unwrap();
    assert_eq!(r.iter().filter(|x| x.is_ok()).count(), 1, "{r:?}");
    assert!(r.iter().filter_map(|x| x.as_ref().err()).all(|e| *e == (409, "lease_active")), "{r:?}");
    assert_eq!(count(&s, "lease"), 1);
    assert_eq!(s.with_db(|d| d.query_row::<i64, _, _>("SELECT SUM(reserved_seconds) FROM quota_cycle", [], |r| r.get(0)).unwrap()), 3600);
}

#[test]
fn racing_accounts_cannot_exceed_the_global_stream_cap() {
    let mut cf = cfg();
    cf.stream_cap = 4; // cap khi dang < 3
    let (s, clock) = svc_with(cf);
    at(&clock, MID);
    let ctxs: Vec<_> = (0..8).map(|i| ctx(&s, &format!("sub-{i}"), &format!("u{i}@example.test"), &format!("dev-{i}"))).collect();
    let barrier = Arc::new(std::sync::Barrier::new(ctxs.len()));
    let ok = Arc::new(Mutex::new(0));
    let hs: Vec<_> = ctxs
        .into_iter()
        .map(|cx| {
            let (s, b, ok) = (s.clone(), barrier.clone(), ok.clone());
            std::thread::spawn(move || {
                b.wait();
                if s.start_lease(&cx).is_ok() {
                    *ok.lock().unwrap() += 1;
                }
            })
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
    assert_eq!(*ok.lock().unwrap(), 3);
    assert_eq!(count(&s, "lease"), 3);
}

// ======================================================================
// Gioi han tan suat, nhat ky khong lo khoa, blocked_v1
// ======================================================================

#[test]
fn lease_api_rate_limit_is_per_account_and_slides() {
    let mut cf = cfg();
    cf.lease_api_per_min = 5;
    let (s, clock) = svc_with(cf);
    at(&clock, MID);
    let a = ctx(&s, "sub-a", "a@example.test", "d1");
    let b = ctx(&s, "sub-b", "b@example.test", "d2");
    rich(&s, &a);
    let g = s.start_lease(&a).unwrap(); // 1
    for _ in 0..4 {
        s.heartbeat(&a, &lid(&g), None).unwrap(); // 2..5
    }
    let e = s.heartbeat(&a, &lid(&g), None).unwrap_err();
    assert_eq!((e.status, e.code), (429, "rate_limited"));
    assert_eq!(e.extra.unwrap()["retry_after"], 30);
    // tai khoan khac khong bi anh huong
    s.start_lease(&b).ok();
    assert_ne!(s.end_lease(&b, "x", None).unwrap_err().code, "rate_limited");
    // het cua so 60 giay
    clock.advance(61);
    s.heartbeat(&a, &lid(&g), None).unwrap();
    // gioi han toan cuc
    let mut cf = cfg();
    cf.lease_api_global_per_min = 3;
    let (s, clock) = svc_with(cf);
    at(&clock, MID);
    let cs: Vec<_> = (0..4).map(|i| ctx(&s, &format!("g{i}"), &format!("g{i}@example.test"), &format!("dg{i}"))).collect();
    for cx in &cs[..3] {
        let _ = s.end_lease(cx, "x", None);
    }
    assert_eq!(s.end_lease(&cs[3], "x", None).unwrap_err().code, "rate_limited");
}

#[test]
fn http_new_params_status_422_and_logs_never_contain_keys_or_tokens() {
    use rlt_account_server::http::serve;
    let (s, clock) = svc();
    at(&clock, MID);
    let log = Arc::new(Mutex::new(vec![]));
    let h = serve(s.clone(), "127.0.0.1:0", Some(log.clone())).unwrap();
    let tok = token(&s, "sub-1", "a@example.test", "dev-1");
    let c = s.authenticate(&tok).unwrap();
    rich(&s, &c);
    let j = |t: &str| -> Value { serde_json::from_str(t).unwrap() };

    let rid = "11111111-aaaa-bbbb-cccc-222222222222";
    let (st, body, _) = http(h.addr, "POST", "/v1/lease", Some(&tok), Some(&json!({"request_id": rid}).to_string()));
    assert_eq!(st, 200, "{body}");
    let g = j(&body);
    let key = g["auth"].as_str().unwrap().to_string();
    let l = lid(&g);
    // gui lai: cung khoa
    let (_, body, _) = http(h.addr, "POST", "/v1/lease", Some(&tok), Some(&json!({"request_id": rid}).to_string()));
    assert_eq!(j(&body)["auth"], g["auth"]);
    clock.advance(60);
    let (st, body, _) = http(h.addr, "POST", "/v1/lease/heartbeat", Some(&tok), Some(&json!({"lease_id": l, "reported_seconds": 60}).to_string()));
    assert_eq!(st, 200, "{body}");
    let hb = j(&body);
    for k in ["should_renew", "remaining_seconds", "cap_type", "cap_total_seconds", "cap_warn", "cap_warn5", "cap_reached", "reported_seconds"] {
        assert!(hb.get(k).is_some(), "thieu {k}: {body}");
    }
    // ten cu `elapsed_seconds` van duoc nhan
    let (st, _, _) = http(h.addr, "POST", "/v1/lease/heartbeat", Some(&tok), Some(&json!({"lease_id": l, "elapsed_seconds": 60}).to_string()));
    assert_eq!(st, 200);
    // giam -> 422
    let (st, body, _) = http(h.addr, "POST", "/v1/lease/heartbeat", Some(&tok), Some(&json!({"lease_id": l, "reported_seconds": 10}).to_string()));
    assert_eq!(st, 422, "{body}");
    assert_eq!(j(&body)["error"], "reported_decreased");
    let (st, body, _) = http(h.addr, "POST", "/v1/lease/renew", Some(&tok), Some(&json!({"lease_id": l, "request_id": "rn-1"}).to_string()));
    assert_eq!(st, 200, "{body}");
    let renewed_key = j(&body)["auth"].as_str().unwrap().to_string();
    let (st, body, _) = http(h.addr, "POST", "/v1/lease/end", Some(&tok), Some(&json!({"lease_id": l, "reported_seconds": 60}).to_string()));
    assert_eq!(st, 200);
    assert!(j(&body).get("over_quota_seconds").is_some());
    // han muc: 402 voi ma rieng va resets_at qua HTTP
    put_usage(&s, &c.account_id, MID / DAY, 10_800);
    let (st, body, _) = http(h.addr, "POST", "/v1/lease", Some(&tok), Some("{}"));
    assert_eq!(st, 402);
    assert_eq!((j(&body)["error"].clone(), j(&body)["resets_at"].clone()), (json!("cap_day"), json!(DAY0 + DAY)));

    // nhat ky truy cap: khong khoa, khong token, khong request_id, khong than yeu cau
    let lines = log.lock().unwrap().join("\n");
    assert!(!lines.is_empty());
    for secret in [key.as_str(), renewed_key.as_str(), tok.as_str(), rid, "rn-1", "sim_", "rltsess_", "reported_seconds"] {
        assert!(!lines.contains(secret), "nhat ky lo {secret:?}:\n{lines}");
    }
    // Debug cua dich vu va cau hinh khong in khoa
    let dbg = format!("{s:?} {:?}", s.cfg);
    assert!(!dbg.contains(&key) && !dbg.contains(&tok));
    // CSDL khong chua khoa da cap
    let d = dump(&s);
    assert!(!d.contains(&key) && !d.contains(&renewed_key));
}

#[test]
fn blocked_v1_still_blocks_every_new_lease_path_and_calls_nothing_real() {
    let mut cf = cfg();
    cf.lease_backend = LeaseBackend::Real;
    assert!(cf.blocked_v1);
    let (s, _) = svc_with(cf);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    for e in [
        s.start_lease_with(&c, Some("rid-1")).unwrap_err(),
        s.renew_with(&c, "x", RenewReq { request_id: Some("rid-2"), resume_of: None }).unwrap_err(),
        s.renew_with(&c, "", RenewReq { request_id: Some("rid-3"), resume_of: Some("y") }).unwrap_err(),
        s.heartbeat(&c, "x", Some(5)).unwrap_err(),
        s.end_lease(&c, "x", Some(5)).unwrap_err(),
    ] {
        assert_eq!((e.status, e.code), (403, "blocked_v1"));
    }
    assert_eq!(count(&s, "lease"), 0);
    assert_eq!(count(&s, "lease_request"), 0);
    // duong gia khong bao gio tro toi mang: ws_url luon la ten mien .invalid, khoa luon bat dau bang sim_
    let (s, _) = svc();
    let c = ctx(&s, "sub-2", "b@example.test", "dev-2");
    let g = s.start_lease(&c).unwrap();
    assert!(g["ws_url"].as_str().unwrap().contains(".invalid"));
    assert!(g["auth"].as_str().unwrap().starts_with("sim_"));
}

#[test]
fn deleting_an_account_purges_cap_state_but_keeps_nothing_linkable() {
    let (s, clock) = svc();
    at(&clock, MID);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let acc = rich(&s, &c);
    s.admin_set_account_cap("owner", &acc, Some(5000), None).unwrap();
    let g = s.start_lease_with(&c, Some("rid-del")).unwrap();
    beat(&s, &c, &clock, &lid(&g), 60, 60);
    let _ = s.start_lease(&c).unwrap_err();
    put_usage(&s, &acc, MID / DAY, 10_800);
    let n = nonce(&s);
    s.delete_reauth(&c, &id_token(&s, "sub-1", "a@example.test", true, &n), &n).unwrap();
    s.delete_account(&c).unwrap();
    for t in ["usage_day", "cap_hit", "cap_override", "lease_request"] {
        assert_eq!(count(&s, t), 0, "{t}");
    }
    assert!(!dump(&s).contains(&acc));
}
