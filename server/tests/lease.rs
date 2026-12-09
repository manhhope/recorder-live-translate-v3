mod common;
use common::*;
use rlt_account_server::{Config, LeaseBackend};

/// Troi `secs` giay, gui nhip tim moi 60 giay nhu app that (neu khong, TTL 180 giay se dong lease).
fn run(s: &rlt_account_server::Service, c: &rlt_account_server::service::AuthCtx, clock: &rlt_account_server::Clock, lease: &str, secs: i64) {
    let mut left = secs;
    while left > 0 {
        let step = left.min(60);
        clock.advance(step);
        left -= step;
        let _ = s.heartbeat(c, lease, None);
    }
}

fn lid(v: &serde_json::Value) -> String {
    v["lease_id"].as_str().unwrap().to_string()
}

// R-1: dung cac truong trung tinh, khoa la khoa GIA
#[test]
fn simulated_lease_returns_r1_fields_with_fake_key() {
    let (s, _) = svc();
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let g = s.start_lease(&c).unwrap();
    for k in ["ws_url", "auth", "expires_at", "max_session_seconds", "region"] {
        assert!(g.get(k).is_some(), "thieu truong {k}");
    }
    assert!(g["auth"].as_str().unwrap().starts_with("sim_"));
    assert!(g["ws_url"].as_str().unwrap().ends_with(".invalid/v1/stream"));
    assert_eq!(g["simulated"], true);
    assert_eq!(g["max_session_seconds"], 3600); // min(3600 + 60, 3600)
    assert_eq!(g["expires_at"].as_i64().unwrap(), s.clock.now() + 60);
    // ma lease la client_reference_id: ma mo, khong chua email hay sub
    let id = lid(&g);
    assert!(!id.contains("example.test") && !id.contains("sub-1"));
    assert_eq!(id.split(':').count(), 2);
    // khong luu khoa, chi tien to
    assert!(!dump(&s).contains(g["auth"].as_str().unwrap()));
}

#[test]
fn reservation_is_remaining_plus_60_capped_at_3600() {
    let (s, clock) = svc();
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    // du han muc: nap them de vuot tran 3600
    let id = s.account_id_by_sub("sub-1").unwrap();
    s.admin_grant_seconds(&id, 7200).unwrap();
    let g = s.start_lease(&c).unwrap();
    assert_eq!(g["max_session_seconds"], 3600);
    s.end_lease(&c, &lid(&g), None).unwrap();
    // dung 3500 giay, con 100: giu cho 160 (AC: min(con + 60, 3600))
    let (s2, clock2) = svc();
    let c2 = ctx(&s2, "sub-2", "b@example.test", "dev-2");
    let g = s2.start_lease(&c2).unwrap();
    run(&s2, &c2, &clock2, &lid(&g), 3500);
    let e = s2.end_lease(&c2, &lid(&g), None).unwrap();
    assert_eq!(e["charged_seconds"], 3500);
    assert_eq!(e["remaining_seconds"], 100);
    let g2 = s2.start_lease(&c2).unwrap();
    assert_eq!(g2["max_session_seconds"], 160);
    let _ = clock;
}

#[test]
fn exhausted_quota_is_refused_with_402() {
    let (s, clock) = svc();
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let g = s.start_lease(&c).unwrap();
    run(&s, &c, &clock, &lid(&g), 3599);
    clock.advance(1);
    let e = s.end_lease(&c, &lid(&g), None).unwrap();
    assert_eq!(e["charged_seconds"], 3600);
    assert_eq!(e["remaining_seconds"], 0);
    let err = s.start_lease(&c).unwrap_err();
    assert_eq!((err.status, err.code), (402, "quota_exhausted"));
    // admin cap them: dung lai duoc
    s.admin_grant_seconds(&s.account_id_by_sub("sub-1").unwrap(), 600).unwrap();
    assert_eq!(s.start_lease(&c).unwrap()["max_session_seconds"], 600 + 60);
}

#[test]
fn account_with_zero_trial_cannot_start() {
    let (s, _) = svc();
    ctx(&s, "sub-1", "a@example.test", "dev-1");
    let c = ctx(&s, "sub-2", "a@example.test", "dev-2"); // cung email chuan hoa: 0 dung thu
    assert_eq!(s.start_lease(&c).unwrap_err().code, "quota_exhausted");
}

#[test]
fn one_active_lease_per_account() {
    let (s, _) = svc();
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let c_b = ctx(&s, "sub-1", "a@example.test", "dev-2"); // thiet bi khac, cung tai khoan
    let g = s.start_lease(&c).unwrap();
    let e = s.start_lease(&c_b).unwrap_err();
    assert_eq!((e.status, e.code), (409, "lease_active"));
    s.end_lease(&c, &lid(&g), None).unwrap();
    s.start_lease(&c_b).unwrap();
}

#[test]
fn global_stream_cap_grants_only_below_cap_minus_one() {
    let mut cf = cfg();
    cf.stream_cap = 3; // cap khi dang < 2
    let (s, _) = svc_with(cf);
    let a = ctx(&s, "sub-a", "a@example.test", "d1");
    let b = ctx(&s, "sub-b", "b@example.test", "d2");
    let c = ctx(&s, "sub-c", "c@example.test", "d3");
    let ga = s.start_lease(&a).unwrap();
    s.start_lease(&b).unwrap();
    let e = s.start_lease(&c).unwrap_err();
    assert_eq!((e.status, e.code), (503, "capacity_full"));
    s.end_lease(&a, &lid(&ga), None).unwrap();
    s.start_lease(&c).unwrap();
}

// R-2 + TTL nhip tim: dong tu dong, tinh bao thu
#[test]
fn heartbeat_ttl_expiry_closes_lease_and_charges_conservatively() {
    let (s, clock) = svc();
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let g = s.start_lease(&c).unwrap();
    clock.advance(60);
    s.heartbeat(&c, &lid(&g), None).unwrap();
    clock.advance(179);
    assert_eq!(s.sweep(), 0, "chua het 180 giay thi chua dong");
    clock.advance(2); // 181 giay ke tu nhip cuoi
    assert_eq!(s.sweep(), 1);
    let v = s.account_view(&c).unwrap();
    assert_eq!(v["active_lease"], false);
    // tinh den nhip cuoi + TTL = 60 + 180 = 240 giay
    assert_eq!(v["quota"]["used_seconds"], 240);
    assert_eq!(v["quota"]["reserved_seconds"], 0);
    let e = s.heartbeat(&c, &lid(&g), None).unwrap_err();
    assert_eq!((e.status, e.code), (410, "lease_ended"));
    s.start_lease(&c).unwrap(); // mo duoc phien moi
}

#[test]
fn expiry_is_applied_lazily_by_the_next_start_without_sweep() {
    let (s, clock) = svc();
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    s.start_lease(&c).unwrap();
    clock.advance(400);
    let g = s.start_lease(&c).unwrap(); // khong 409: lease cu da het nhip tim
    assert!(g["lease_id"].is_string());
}

#[test]
fn regular_heartbeats_keep_the_lease_alive() {
    let (s, clock) = svc();
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let g = s.start_lease(&c).unwrap();
    for _ in 0..6 {
        clock.advance(60);
        let h = s.heartbeat(&c, &lid(&g), None).unwrap();
        assert_eq!(h["ok"], true);
    }
    assert_eq!(s.sweep(), 0);
    assert_eq!(s.account_view(&c).unwrap()["active_lease"], true);
}

#[test]
fn lease_closes_itself_when_reservation_is_used_up() {
    let (s, clock) = svc();
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let g = s.start_lease(&c).unwrap();
    for _ in 0..60 {
        clock.advance(60);
        let _ = s.heartbeat(&c, &lid(&g), None);
    }
    // 3600 giay da troi qua
    let e = s.heartbeat(&c, &lid(&g), None).unwrap_err();
    assert_eq!(e.code, "lease_ended");
    assert_eq!(s.account_view(&c).unwrap()["quota"]["used_seconds"], 3600);
}

// R-2: tinh max(may chu thay, app bao)
#[test]
fn charge_is_max_of_server_observation_and_app_report() {
    let (s, clock) = svc();
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let g = s.start_lease(&c).unwrap();
    clock.advance(100);
    s.heartbeat(&c, &lid(&g), Some(500)).unwrap(); // app bao nhieu hon may chu thay
    let e = s.end_lease(&c, &lid(&g), None).unwrap();
    assert_eq!(e["charged_seconds"], 500);
    let g = s.start_lease(&c).unwrap();
    clock.advance(100);
    let e = s.end_lease(&c, &lid(&g), Some(10)).unwrap(); // app bao it hon: giu so may chu thay
    assert_eq!(e["charged_seconds"], 100);
    // app khong the bao vuot phan giu cho
    let g = s.start_lease(&c).unwrap();
    clock.advance(10);
    let e = s.end_lease(&c, &lid(&g), Some(999_999)).unwrap();
    assert!(e["charged_seconds"].as_i64().unwrap() <= g["max_session_seconds"].as_i64().unwrap());
}

#[test]
fn end_is_idempotent_and_foreign_lease_is_not_found() {
    let (s, clock) = svc();
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let other = ctx(&s, "sub-2", "b@example.test", "dev-2");
    let g = s.start_lease(&c).unwrap();
    clock.advance(30);
    assert_eq!(s.heartbeat(&other, &lid(&g), None).unwrap_err().code, "lease_not_found");
    assert_eq!(s.end_lease(&other, &lid(&g), None).unwrap_err().code, "lease_not_found");
    let a = s.end_lease(&c, &lid(&g), None).unwrap();
    clock.advance(500);
    let b = s.end_lease(&c, &lid(&g), None).unwrap();
    assert_eq!(a["charged_seconds"], b["charged_seconds"]);
    let used = s.account_view(&c).unwrap()["quota"]["used_seconds"].clone();
    assert_eq!(used, 30);
}

#[test]
fn renew_gives_new_fake_key_for_same_lease_without_extra_reservation() {
    let (s, clock) = svc();
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let g = s.start_lease(&c).unwrap();
    clock.advance(100);
    let r = s.renew(&c, &lid(&g)).unwrap();
    assert_eq!(r["lease_id"], g["lease_id"]);
    assert_ne!(r["auth"], g["auth"]);
    assert_eq!(r["max_session_seconds"], 3500);
    assert_eq!(r["reconnect_count"], 1);
    assert_eq!(s.account_view(&c).unwrap()["quota"]["reserved_seconds"], 3600);
}

#[test]
fn six_new_leases_per_hour_per_account() {
    let (s, clock) = svc();
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    for _ in 0..6 {
        let g = s.start_lease(&c).unwrap();
        clock.advance(5);
        s.end_lease(&c, &lid(&g), None).unwrap();
    }
    let e = s.start_lease(&c).unwrap_err();
    assert_eq!((e.status, e.code), (429, "rate_limited"));
    clock.advance(3600);
    s.start_lease(&c).unwrap();
}

// ===== blocked_v1 (ADR-26 muc 12) =====

#[test]
fn blocked_v1_is_on_by_default_and_backend_is_simulated() {
    let c = Config::default();
    assert!(c.blocked_v1);
    assert_eq!(c.lease_backend, LeaseBackend::Simulated);
    assert!(!c.fake_provider, "nha cung cap gia khong duoc bat mac dinh");
}

#[test]
fn blocked_v1_blocks_every_real_lease_path_with_clear_error() {
    let mut cf = cfg();
    cf.lease_backend = LeaseBackend::Real;
    assert!(cf.blocked_v1);
    let (s, _) = svc_with(cf);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    for e in [
        s.start_lease(&c).unwrap_err(),
        s.heartbeat(&c, "x", None).unwrap_err(),
        s.renew(&c, "x").unwrap_err(),
        s.end_lease(&c, "x", None).unwrap_err(),
    ] {
        assert_eq!((e.status, e.code), (403, "blocked_v1"));
        assert!(e.message.contains("V-1"));
    }
    assert_eq!(count(&s, "lease"), 0, "khong cap lease nao");
    let v = s.account_view(&c).unwrap();
    assert_eq!(v["blocked_v1"], true);
    assert_eq!(v["backend"], "real");
}

#[test]
fn even_with_flag_off_real_backend_is_not_implemented() {
    let mut cf = cfg();
    cf.lease_backend = LeaseBackend::Real;
    cf.blocked_v1 = false;
    let (s, _) = svc_with(cf);
    unblock_v1_in_db(&s);
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let e = s.start_lease(&c).unwrap_err();
    assert_eq!((e.status, e.code), (501, "real_backend_not_implemented"));
    assert_eq!(count(&s, "lease"), 0);
}

#[test]
fn account_deletion_anonymises_lease_ledger() {
    let (s, clock) = svc();
    let c = ctx(&s, "sub-1", "a@example.test", "dev-1");
    let g = s.start_lease(&c).unwrap();
    clock.advance(40);
    let n = nonce(&s);
    s.delete_reauth(&c, &id_token(&s, "sub-1", "a@example.test", true, &n), &n).unwrap();
    s.delete_account(&c).unwrap(); // dong so lease dang chay roi go lien ket
    let (acc, dev, state, charged): (Option<String>, Option<String>, String, i64) = s.with_db(|d| {
        d.query_row("SELECT account_id, device_id, state, charged_seconds FROM lease WHERE id = ?1", [lid(&g)], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .unwrap()
    });
    assert!(acc.is_none() && dev.is_none());
    assert_eq!(state, "ended");
    assert_eq!(charged, 40);
}
