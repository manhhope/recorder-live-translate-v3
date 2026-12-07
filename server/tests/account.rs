mod common;
use common::*;
use rlt_account_server::idtoken::{fake_claims, mint_fake};
use rlt_account_server::service::{LoginOutcome, LoginReq};
use serde_json::json;

fn session(o: LoginOutcome) -> (String, bool, i64) {
    match o {
        LoginOutcome::Session { token, created, trial_granted_seconds } => (token, created, trial_granted_seconds),
        o => panic!("mong doi Session, nhan {o:?}"),
    }
}

// AC-B18.6: chua dong y thi 0 hang
#[test]
fn first_login_needs_terms_and_creates_nothing_until_accepted() {
    let (s, _) = svc();
    let mut r = req(&s, "sub-1", "a@example.test", "dev-1");
    r.accept_terms = false;
    match s.login(&r).unwrap() {
        LoginOutcome::TermsRequired { terms_version } => assert_eq!(terms_version, s.cfg.terms_version),
        o => panic!("{o:?}"),
    }
    for t in ["account", "device", "session", "quota_cycle", "trial_ledger"] {
        assert_eq!(count(&s, t), 0, "bang {t} phai rong khi chua dong y");
    }
    // nonce chua bi dung nen gui lai voi dong y van duoc
    r.accept_terms = true;
    r.terms_version = Some(s.cfg.terms_version.clone());
    let (_, created, trial) = session(s.login(&r).unwrap());
    assert!(created);
    assert_eq!(trial, 3600); // AC-B04.1
    assert_eq!(count(&s, "account"), 1);
}

#[test]
fn terms_version_must_match() {
    let (s, _) = svc();
    let mut r = req(&s, "sub-1", "a@example.test", "dev-1");
    r.terms_version = Some("cu".into());
    assert_eq!(s.login(&r).unwrap_err().code, "terms_version_mismatch");
    assert_eq!(count(&s, "account"), 0);
}

// AC-B19.2 / B19.3
#[test]
fn same_sub_same_account_and_email_updates_but_email_does_not_merge() {
    let (s, _) = svc();
    let c1 = ctx(&s, "sub-1", "old@example.test", "dev-1");
    let before = s.account_view(&c1).unwrap()["quota"].clone();
    let (_, created, trial) = session(login(&s, "sub-1", "new@example.test", "dev-1").unwrap());
    assert!(!created);
    assert_eq!(trial, 0);
    assert_eq!(count(&s, "account"), 1);
    assert_eq!(s.account_view(&c1).unwrap()["email"], "new@example.test");
    assert_eq!(s.account_view(&c1).unwrap()["quota"], before);
    // sub khac, email trung: tai khoan rieng, khong gop
    session(login(&s, "sub-2", "new@example.test", "dev-9").unwrap());
    assert_eq!(count(&s, "account"), 2);
}

// AC-B18.4: 6 token sai
#[test]
fn six_bad_tokens_are_rejected_and_create_nothing() {
    let (s, _) = svc();
    let now = s.clock.now();
    let n = nonce(&s);
    let good = fake_claims(&s.cfg, "sub-1", "a@example.test", true, &n, now);
    let mk = |c: serde_json::Value, secret: &[u8]| mint_fake(&c, secret);
    let mut bad: Vec<(&str, String)> = vec![];
    bad.push(("chu ky", mk(good.clone(), b"bi-mat-khac")));
    let mut c = good.clone();
    c["iss"] = json!("https://evil.example");
    bad.push(("iss", mk(c, &s.cfg.fake_secret)));
    let mut c = good.clone();
    c["aud"] = json!("client-khac");
    bad.push(("aud", mk(c, &s.cfg.fake_secret)));
    let mut c = good.clone();
    c["exp"] = json!(now - 1);
    bad.push(("exp", mk(c, &s.cfg.fake_secret)));
    let mut c = good.clone();
    c["nonce"] = json!("nonce-khac");
    bad.push(("nonce", mk(c, &s.cfg.fake_secret)));
    let mut c = good.clone();
    c.as_object_mut().unwrap().remove("sub");
    bad.push(("sub", mk(c, &s.cfg.fake_secret)));
    for (what, tok) in bad {
        let r = LoginReq {
            id_token: tok,
            nonce: n.clone(),
            device_id: "dev-1".into(),
            device_name: "May".into(),
            accept_terms: true,
            terms_version: Some(s.cfg.terms_version.clone()),
            replace_device_id: None,
        };
        let e = s.login(&r).unwrap_err();
        assert_eq!(e.code, "invalid_token", "{what}");
    }
    assert_eq!(count(&s, "account"), 0);
    assert_eq!(count(&s, "session"), 0);
}

#[test]
fn alg_none_and_garbage_tokens_are_rejected() {
    let (s, _) = svc();
    let n = nonce(&s);
    for tok in ["", "a.b", "a.b.c", "eyJhbGciOiJub25lIn0.e30."] {
        let mut r = req(&s, "sub-1", "a@example.test", "dev-1");
        r.id_token = tok.into();
        r.nonce = n.clone();
        assert!(s.login(&r).is_err());
    }
    assert_eq!(count(&s, "account"), 0);
}

// Khi khong bat nha cung cap gia (ban that), token HS256 cua nha cung cap gia bi tu choi: chi RS256 cua Google duoc nhan
#[test]
fn without_fake_idp_nothing_is_accepted() {
    let mut c = cfg();
    c.fake_provider = false;
    // duong that can bi mat o may chu de cap nonce (gia tri thu, khong phai bi mat that)
    c.google_client_secret = rlt_account_server::config::Secret::new("bi-mat-thu-khong-co-that");
    let (s, _) = svc_with(c);
    let n = nonce(&s);
    let tok = mint_fake(&fake_claims(&s.cfg, "sub-1", "a@example.test", true, &n, s.clock.now()), &s.cfg.fake_secret);
    let mut r = req(&s, "sub-1", "a@example.test", "dev-1");
    r.id_token = tok;
    r.nonce = n;
    assert_eq!(s.login(&r).unwrap_err().code, "invalid_token");
    assert_eq!(count(&s, "account"), 0);
}

// AC-B18.5
#[test]
fn unverified_or_missing_email_creates_nothing() {
    let (s, _) = svc();
    let n = nonce(&s);
    let mut r = req(&s, "sub-1", "a@example.test", "dev-1");
    r.nonce = n.clone();
    r.id_token = id_token(&s, "sub-1", "a@example.test", false, &n);
    assert_eq!(s.login(&r).unwrap_err().code, "email_unverified");
    let mut c = fake_claims(&s.cfg, "sub-1", "", true, &n, s.clock.now());
    c.as_object_mut().unwrap().remove("email");
    r.id_token = mint_fake(&c, &s.cfg.fake_secret);
    assert_eq!(s.login(&r).unwrap_err().code, "email_unverified");
    assert_eq!(count(&s, "account"), 0);
    assert_eq!(count(&s, "trial_ledger"), 0);
}

#[test]
fn nonce_is_single_use_but_same_sub_may_replay_within_60s() {
    let (s, clock) = svc();
    let r = req(&s, "sub-1", "a@example.test", "dev-1");
    let (t1, _, _) = session(s.login(&r).unwrap());
    // gui lai cung yeu cau trong 60 giay: khong tao hai tai khoan (AC-B22.3)
    clock.advance(30);
    let (t2, created, _) = session(s.login(&r).unwrap());
    assert!(!created);
    assert_eq!(count(&s, "account"), 1);
    assert_ne!(t1, t2);
    assert_eq!(s.authenticate(&t1).unwrap_err().code, "session_invalid");
    s.authenticate(&t2).unwrap();
    // qua 60 giay thi khong gui lai duoc
    clock.advance(40);
    assert_eq!(s.login(&r).unwrap_err().code, "nonce_used");
}

#[test]
fn nonce_expires_after_five_minutes_and_unknown_nonce_fails() {
    let (s, clock) = svc();
    let r = req(&s, "sub-1", "a@example.test", "dev-1");
    clock.advance(301);
    // token Google cung het han khi do (exp = +3600 nen van hop le); nonce phai la thu chan
    assert_eq!(s.login(&r).unwrap_err().code, "nonce_expired");
    let mut r2 = req(&s, "sub-1", "a@example.test", "dev-1");
    r2.nonce = "khong-co".into();
    r2.id_token = id_token(&s, "sub-1", "a@example.test", true, "khong-co");
    assert_eq!(s.login(&r2).unwrap_err().code, "nonce_unknown");
    assert_eq!(count(&s, "account"), 0);
}

// AC-B18.7: khong giu token Google, khong co cot token
#[test]
fn no_google_token_is_stored_anywhere() {
    let (s, _) = svc();
    let r = req(&s, "sub-1", "a@example.test", "dev-1");
    let tok = r.id_token.clone();
    let (session_token, _, _) = session(s.login(&r).unwrap());
    let d = dump(&s);
    assert!(!d.contains("eyJ"), "khong duoc co chuoi dang JWT trong CSDL");
    assert!(!d.contains(&tok));
    assert!(!d.contains(&session_token), "token phien cua minh chi luu ban bam");
    // schema
    let cols: Vec<(String, String)> = s.with_db(|c| {
        let tables: Vec<String> = c.prepare("SELECT name FROM sqlite_master WHERE type='table'").unwrap()
            .query_map([], |r| r.get(0)).unwrap().map(|x| x.unwrap()).collect();
        let mut v = vec![];
        for t in tables {
            let mut st = c.prepare(&format!("PRAGMA table_info({t})")).unwrap();
            for col in st.query_map([], |r| r.get::<_, String>(1)).unwrap() {
                v.push((t.clone(), col.unwrap()));
            }
        }
        v
    });
    for (t, c) in &cols {
        for bad in ["id_token", "access_token", "refresh", "audio", "transcript", "translation", "content", "picture", "name_full"] {
            assert!(!c.contains(bad), "cot {t}.{c} khong duoc phep");
        }
    }
    let account_cols: Vec<&str> = cols.iter().filter(|(t, _)| t == "account").map(|(_, c)| c.as_str()).collect();
    assert_eq!(
        account_cols,
        ["id", "google_sub", "email", "opaque_ref", "plan", "status", "terms_version", "terms_accepted_at", "delete_reauth_until", "created_at", "email_verified"]
    );
}

// AC-B02.1 / B19.1
#[test]
fn session_rolls_for_30_days_expires_and_has_90_day_cap() {
    let (s, clock) = svc();
    let t = token(&s, "sub-1", "a@example.test", "dev-1");
    clock.advance(29 * 86_400);
    s.authenticate(&t).unwrap(); // cuon them 30 ngay
    clock.advance(29 * 86_400);
    s.authenticate(&t).unwrap();
    clock.advance(29 * 86_400); // tong 87 ngay
    s.authenticate(&t).unwrap();
    clock.advance(4 * 86_400); // 91 ngay: vuot tran tuyet doi
    assert_eq!(s.authenticate(&t).unwrap_err().code, "session_expired");
    // het 30 ngay khong dung
    let t2 = token(&s, "sub-1", "a@example.test", "dev-1");
    clock.advance(31 * 86_400);
    assert_eq!(s.authenticate(&t2).unwrap_err().code, "session_expired");
    // du lieu tai khoan con nguyen, dang nhap lai vao dung tai khoan
    assert_eq!(count(&s, "account"), 1);
    let (_, created, _) = session(login(&s, "sub-1", "a@example.test", "dev-1").unwrap());
    assert!(!created);
}

// AC-B20.1 / B02.4 / B20.5
#[test]
fn sign_out_revokes_session_and_all_devices_option_revokes_every_session() {
    let (s, _) = svc();
    let t1 = token(&s, "sub-1", "a@example.test", "dev-1");
    let t2 = token(&s, "sub-1", "a@example.test", "dev-2");
    let c1 = s.authenticate(&t1).unwrap();
    s.sign_out(&c1, false).unwrap();
    assert_eq!(s.authenticate(&t1).unwrap_err().code, "session_invalid");
    let c2 = s.authenticate(&t2).unwrap(); // thiet bi kia khong bi anh huong
    let t3 = token(&s, "sub-1", "a@example.test", "dev-1");
    let _ = t3;
    s.sign_out(&c2, true).unwrap();
    assert_eq!(s.authenticate(&t2).unwrap_err().code, "session_invalid");
    assert_eq!(s.authenticate(&t3).unwrap_err().code, "session_invalid");
    // dang xuat khong dong vao tai khoan hay han muc (AC-B19.2)
    assert_eq!(count(&s, "account"), 1);
}

// AC-B02.3 / B19.6
#[test]
fn sixth_device_is_rejected_until_user_removes_one() {
    let (s, _) = svc();
    for i in 1..=5 {
        token(&s, "sub-1", "a@example.test", &format!("dev-{i}"));
    }
    match login(&s, "sub-1", "a@example.test", "dev-6").unwrap() {
        LoginOutcome::DeviceLimit { devices } => assert_eq!(devices.len(), 5),
        o => panic!("{o:?}"),
    }
    assert_eq!(count(&s, "device"), 5);
    assert_eq!(count(&s, "session"), 5);
    // chon go dev-2: dang nhap duoc, phien cua dev-2 mat hieu luc, khong thay am tham thiet bi khac
    let old = token(&s, "sub-1", "a@example.test", "dev-2"); // dang nhap lai tren dev-2 (da co), khong tang so thiet bi
    let mut r = req(&s, "sub-1", "a@example.test", "dev-6");
    r.replace_device_id = Some("dev-2".into());
    let (t6, _, _) = session(s.login(&r).unwrap());
    s.authenticate(&t6).unwrap();
    assert_eq!(s.authenticate(&old).unwrap_err().code, "session_invalid");
    assert_eq!(count(&s, "device") - count_revoked(&s), 5);
    // go thiet bi khong ton tai
    let c = s.authenticate(&t6).unwrap();
    assert_eq!(s.remove_device(&c, "khong-co").unwrap_err().code, "device_not_found");
}

fn count_revoked(s: &rlt_account_server::Service) -> i64 {
    s.with_db(|c| c.query_row("SELECT COUNT(*) FROM device WHERE revoked_at IS NOT NULL", [], |r| r.get(0)).unwrap())
}

// AC-B16.3 / B19.6
#[test]
fn locked_account_gets_no_session_and_existing_session_stops() {
    let (s, _) = svc();
    let t = token(&s, "sub-1", "a@example.test", "dev-1");
    let id = s.account_id_by_sub("sub-1").unwrap();
    s.admin_lock(&id, true).unwrap();
    assert_eq!(s.authenticate(&t).unwrap_err().code, "account_locked");
    assert_eq!(login(&s, "sub-1", "a@example.test", "dev-1").unwrap_err().code, "account_locked");
    assert_eq!(count(&s, "session"), 1);
    s.admin_lock(&id, false).unwrap();
    s.authenticate(&t).unwrap();
}

// AC-B23.x
#[test]
fn delete_account_needs_fresh_google_login_with_same_sub() {
    let (s, _) = svc();
    let t = token(&s, "sub-1", "a@example.test", "dev-1");
    let c = s.authenticate(&t).unwrap();
    // chua dang nhap lai: tu choi
    assert_eq!(s.delete_account(&c).unwrap_err().code, "reauth_required");
    // chon nham tai khoan Google khac: tu choi, khong xoa gi
    let n = nonce(&s);
    let wrong = id_token(&s, "sub-KHAC", "khac@example.test", true, &n);
    assert_eq!(s.delete_reauth(&c, &wrong, &n).unwrap_err().code, "wrong_account");
    assert_eq!(s.delete_account(&c).unwrap_err().code, "reauth_required");
    assert_eq!(count(&s, "account"), 1);
    // dung tai khoan
    let n = nonce(&s);
    let right = id_token(&s, "sub-1", "a@example.test", true, &n);
    s.delete_reauth(&c, &right, &n).unwrap();
    // het han sau 5 phut
    s.clock.advance(301);
    assert_eq!(s.delete_account(&c).unwrap_err().code, "reauth_required");
}

#[test]
fn deleted_account_leaves_no_clear_sub_or_email_and_gets_no_second_trial() {
    let (s, _) = svc();
    let t = token(&s, "sub-NHAY-CAM", "nguoi.dung@example.test", "dev-1");
    let c = s.authenticate(&t).unwrap();
    let n = nonce(&s);
    s.delete_reauth(&c, &id_token(&s, "sub-NHAY-CAM", "nguoi.dung@example.test", true, &n), &n).unwrap();
    s.delete_account(&c).unwrap();
    for tb in ["account", "device", "session", "quota_cycle"] {
        assert_eq!(count(&s, tb), 0, "{tb}");
    }
    let d = dump(&s);
    assert!(!d.contains("sub-NHAY-CAM"), "sub o dang ro con trong CSDL");
    assert!(!d.contains("nguoi.dung@example.test"), "email o dang ro con trong CSDL");
    assert_eq!(s.authenticate(&t).unwrap_err().code, "session_invalid");
    // dang nhap lai: tai khoan moi hoan toan, 0 giay dung thu (AC-B23.4)
    let (_, created, trial) = session(login(&s, "sub-NHAY-CAM", "nguoi.dung@example.test", "dev-1").unwrap());
    assert!(created);
    assert_eq!(trial, 0);
    let c2 = ctx(&s, "sub-NHAY-CAM", "nguoi.dung@example.test", "dev-1");
    assert_eq!(s.account_view(&c2).unwrap()["quota"]["total_seconds"], 0);
    // khong goi thu hoi cua Google (AC-B20.3, AC-B23.5)
    assert_eq!(s.fake.revoke_calls(), 0);
}

#[test]
fn trial_is_also_blocked_by_normalized_email_or_device() {
    let (s, _) = svc();
    session(login(&s, "sub-1", "a.b+x@gmail.com", "dev-1").unwrap());
    // sub khac, email gmail chuan hoa trung, may khac: khong co dung thu
    let (_, _, trial) = session(login(&s, "sub-2", "ab@gmail.com", "dev-2").unwrap());
    assert_eq!(trial, 0);
    // sub va email moi nhung cung may: khong co dung thu
    let (_, _, trial) = session(login(&s, "sub-3", "khac@example.test", "dev-1").unwrap());
    assert_eq!(trial, 0);
    // hoan toan moi
    let (_, _, trial) = session(login(&s, "sub-4", "moi@example.test", "dev-9").unwrap());
    assert_eq!(trial, 3600);
}

#[test]
fn nonce_requires_client_id_configured() {
    let mut c = cfg();
    c.google_client_id = String::new();
    let (s, _) = svc_with(c);
    assert_eq!(s.new_nonce().unwrap_err().code, "idp_not_configured");
}
