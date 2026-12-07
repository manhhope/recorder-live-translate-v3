mod common;
use common::*;
use rlt_account_server::service::LoginOutcome;
use rlt_account_server::Config;

fn cfg_allow(list: &[&str]) -> Config {
    Config { allowed_emails: list.iter().map(|e| e.to_string()).collect(), ..cfg() }
}

#[test]
fn email_outside_allowlist_is_rejected_and_creates_nothing() {
    let (s, _) = svc_with(cfg_allow(&["noi.bo@example.test"]));
    let e = login(&s, "sub-ngoai", "nguoi.la@example.test", "dev-1").unwrap_err();
    assert_eq!((e.status, e.code), (403, "email_not_allowed"));
    for t in ["account", "device", "session", "trial_ledger"] {
        assert_eq!(count(&s, t), 0, "bang {t} phai rong khi email bi chan");
    }
    // nonce chua bi dung: cung nonce, dang nhap hop le van duoc
    assert!(matches!(login(&s, "sub-trong", "noi.bo@example.test", "dev-2").unwrap(), LoginOutcome::Session { .. }));
    assert_eq!(count(&s, "account"), 1);
}

#[test]
fn allowlist_compares_normalized_email_and_is_case_insensitive() {
    let (s, _) = svc_with(cfg_allow(&["annguyen@gmail.com"]));
    assert!(matches!(login(&s, "sub-1", "AnNguyen+rlt@Gmail.com", "dev-1").unwrap(), LoginOutcome::Session { .. }));
}

#[test]
fn empty_allowlist_keeps_old_behaviour() {
    let (s, _) = svc_with(cfg_allow(&[]));
    assert!(matches!(login(&s, "sub-1", "bat.ky@example.test", "dev-1").unwrap(), LoginOutcome::Session { .. }));
}
