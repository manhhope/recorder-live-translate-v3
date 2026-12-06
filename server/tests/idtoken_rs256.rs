//! Kiem thu ID token Google that (RS256 theo JWKS) bang token GIA ky bang khoa THU.
//! Hai khoa RSA 2048 bit duoi day chi sinh ra de kiem thu, khong lien quan Google, khong phai bi mat.

use rlt_account_server::config::{GOOGLE_DESKTOP_CLIENT_ID, GOOGLE_ISSUERS};
use rlt_account_server::idtoken::verify;
use rlt_account_server::jwks::{Jwk, JwksCache, JwksSource, KeySet};
use rlt_account_server::service::{LoginOutcome, LoginReq};
use rlt_account_server::util::{b64url, b64url_decode, hmac_sha256};
use rlt_account_server::{Clock, Config, Service};
use ring::rand::SystemRandom;
use ring::signature::{RsaKeyPair, RSA_PKCS1_SHA256};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

const PK8_A: &str = "MIIEvgIBADANBgkqhkiG9w0BAQEFAASCBKgwggSkAgEAAoIBAQCuIgcNMY1_agQh2cdnOlevpxLcqv_0ZUuUq01LF7_Fs1O422pVkh2fVQPaWlVJj-db3j8-iEwHIIhAR09mfaD4_85XRtn7nQVgx1ein25231ZVigr3cCPh4tkL7GSzPFmbP5-Tj8w-OXwm9zY-43lJNzpNjWbG5QTPbhZu4KJjJCzjb0uyeRYMZHp0f2LW6ZgC6k1BVVfpifGbOevJZBlq6eVQC2tp8nbvmDygfN1uziheFOf2z2yQR278v_sh9M4jJFeRNYOogrL20CYwuiid4Gm7f0rSthP8vjX3klTz8_hDwrLE5zi5_9w0m4hik5dDKgA-AgmMbsto3uWBox17AgMBAAECggEACmirTj0XjbW7IIDhnAiPREcy5_Dq0uOZNH5W5PW692jkSMkI3quYzLTqwYsjzP1moYWz9xtzm_t0WY9JrkE1NZ0o6uunzRQSRbo0wVpRYpawFPXm-OqBopeKTN2pGVOysYaIlewDE_cgtj2RxwmW7ur3t7oLmjkHZBTbD26rFkzyQhXOYJ5DMiUVcUIE5F7334Z0DtID-yb5YqwHzCKZ4FK_iTMQewJ_VU983AZlRmJk2DlNcTtdWVWCEqkFp11Lfyy206sH6vDeq3Pwm0LvEnHH9oYr-3ZKOx18DsPpB43oJQMlutDySMF3bBoZ84--JFDPvmmJIskWILW9fmsnfQKBgQD1F6cSnuaS4Kwr98cCKX8p008IkXy8nmykjpWi-aSYLuhx3spgspU8arGLgCvu2JIMTxn9uzwyWBQBH6jcOMhP_Kvu3UoK10lLbgkzNGD-nZZ21VVzqXxQrZxm9ib32d9ICSMc_2dQorcGrZWp-CrCDHPThCamqUEdTA1AwU-nNwKBgQC14e5KXarmNh_o6hUQToo0x0HmVuco02Z0k0OBnt_iR-QNu2J0m4cHXUeGtvV1SHW7PPFUpjw-hP5wLCeqd-3ua3a-FmAlE2949ggQeiPiQdeg_5MuQsqgWq8-HPcwTust9qSAw7lGgVw7EszhzZhDF5vvBedPIaLrdG0gFbnV3QKBgQDc7v5fTbghrL_nPos5irijtmTnH2bnDJR43kNLT2is-pP0mdWqxzC57p-vVdHEk5tL1z5huBdydm1J-gUYx2Lin61JPFeTYDAk-8L1UoEg5GOPKY3HHn_-phF3yuqjv9WDtSDe8ehrCtKcBXwFZLz-gYUjpVvGHoqg4z6LIfcwjwKBgE94PyDZGmHqBjlDhh6Q4ow6_80_7VKGQ77t1VIec94v4TIqzNL8XZxXInh3Gnq7RU2hTCTbWXlLrMygTliKfDhvVfuqVSn9-vfUMCPa6jDi6e9bnBhbcKNt3CH8j_jYkqOLn8bvPdXTkdPx2_lRVpUCDMz8PFvz63aLcV7Sf1c1AoGBAMkNuZ0ytJ6wdej-qvPAXXJZxvBUH1cVI40Is588pGXxpQkxrdGIglgag-sDOJ1cbQnsOuvqht3WdzyuloDVjcoqqAMS8txea6ah2oYcPUmyVY7r-GXNpIHVelA1cPBafOtwBke-Lhm2dm2AWDDpNQp-tX7vhWR09Ympue6ikYYq";
const N_A: &str = "riIHDTGNf2oEIdnHZzpXr6cS3Kr_9GVLlKtNSxe_xbNTuNtqVZIdn1UD2lpVSY_nW94_PohMByCIQEdPZn2g-P_OV0bZ-50FYMdXop9udt9WVYoK93Aj4eLZC-xkszxZmz-fk4_MPjl8Jvc2PuN5STc6TY1mxuUEz24WbuCiYyQs429LsnkWDGR6dH9i1umYAupNQVVX6YnxmznryWQZaunlUAtrafJ275g8oHzdbs4oXhTn9s9skEdu_L_7IfTOIyRXkTWDqIKy9tAmMLooneBpu39K0rYT_L4195JU8_P4Q8KyxOc4uf_cNJuIYpOXQyoAPgIJjG7LaN7lgaMdew";
const PK8_B: &str = "MIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcwggSjAgEAAoIBAQCrwxuyrl4A2Ji7TpV_TLqtkXakgoaTbOmYs8Ks3Cu3LoA__P7BY-HKQ4PHYG5PkTjX26oonkkjgWECOSh9rg_4CGlJNhsuUidCTESPL2WMattK-zCM-C1d-RI1tRJFaaWxv6G3hTz3NO7vzl4TYKaImKz2AxQEmicwYaREt_lxno4WDhcllRuFjdgcI6nItrRu-LfTPro0NUJZmaLJBuw9EucAZS0JuSTMusOdpDsBo_DUdY1xuZa5OLUXTEj70xDhLzCHEVMM9PPEdi3hQ5jZY6Xv0MY7OboKatR5RtO4ENIkyuPIFpBroeFzkajBbQxBzMRMUenZAwc5xFmOn0CRAgMBAAECggEAI0b2Fh-Oco2J5vSHq2bis3ncHIMraTWWD7Uh73dj6iJcmGfZmfYt_mkZ9HXXijOJMXpuCxwhaO-ucTK0oIWCxZ5So4T_laatZgY8kYz6Rhn_UrnfGaDyTmn0xb-cElIVxDlX2VW99Qbz6SBhPYkdAxKaeYed0akokd0IDE4d5yoDUwprEMF80j0Lvzn0RkVv_nBhpRRG4FbswFGARY8GZ7LZ21mu6o1ciH5EOd7d0c4_TWQ8gU63RPh2kMzagkR2aFEbg3_9x959eY36iJzPytZJrVfihiG1p5zheQiN0rrE9HxRbunK6mHz789fxujp6dW3P9wB80NPNG2hWt8O_QKBgQDkHz32hpnspKL4s3IMOeR-x3ZXXbe0B_vh658dcufmMfgzuC2AJqlFVeuwwnYc28j-0cR6cZWhNg4mOm7vCCkidjd-uEBj2eojCyL2L9bXuCg2E3zegLcvlQ5saqba3J7oW_0aiEYdvNn9KR2zwzz4qXdtrvnFGJAdVnR6-0CYzQKBgQDAwKgZmYbH5WdaIhY7Avh9XiCCJHXpoyiCh9486Tti5jKojTQIa7Z1WIZl5SYqCnxWlbxvbVfYlyo-WbiO3XIIAKa5fBfTtJND3ScmIJf2adI_X8MKTzlpiQVpf9vI4tAk18pUut4N9uhyNwAKHhpNnf-gtgkZgGveImuIKbiW1QKBgQDKNt-IXnynhrFoYDkimVbxAwLmIw8qqUEgXOspAaiLJ5Rq1EKRLLQz4BwTDe4BWtpq96uBFpqa0v3r6TRY8xTzlXNQAygg2xRvh_mv3WxGwNn0RYYU_mhj529nr4rEy3iZZKGSGWZ-Cd_6R64qoVC05BQXyFlj24g0WWTbd0klqQKBgBztDI0C8CoRcCgjk2h5sqbFuGUvaY6NUKf-EcjcS3A1EYcf4Z4d4_zKMykZcVe_yRcJU4T5SMSVMt62gi7WZqVyy5JsX_sCT1NQ3e4n2AY_rTCbg16Jsxj2WhyR9n64IvpUc-WxQV-hHRL-0_-wssvRGSqaBtWP4yAr1C1T7YKdAoGAKKvoqxshGvRrHDZebKsZTG6pbbvp1zN-H2HB9GDo5osi0CgF28KedmVDRSPwdLGqDaaJOio4VWzAJc5nnnKfOD4nh7F0vCxA6iHlnFjxSEZsrdSyG5VQ99sxt_1cZxFBkNRD2m1RNYJAMlQ6_eL3W79qBpj5DCnMUKmXmBiKY0Y";
const N_B: &str = "q8Mbsq5eANiYu06Vf0y6rZF2pIKGk2zpmLPCrNwrty6AP_z-wWPhykODx2BuT5E419uqKJ5JI4FhAjkofa4P-AhpSTYbLlInQkxEjy9ljGrbSvswjPgtXfkSNbUSRWmlsb-ht4U89zTu785eE2CmiJis9gMUBJonMGGkRLf5cZ6OFg4XJZUbhY3YHCOpyLa0bvi30z66NDVCWZmiyQbsPRLnAGUtCbkkzLrDnaQ7AaPw1HWNcbmWuTi1F0xI-9MQ4S8whxFTDPTzxHYt4UOY2WOl79DGOzm6CmrUeUbTuBDSJMrjyBaQa6Hhc5GowW0MQczETFHp2QMHOcRZjp9AkQ";
const NOW: i64 = 1_800_000_000;
const NONCE: &str = "nonce-thu-0123456789abcdef";

fn pair(pk8: &str) -> RsaKeyPair {
    RsaKeyPair::from_pkcs8(&b64url_decode(pk8).unwrap()).expect("khoa thu hop le")
}

fn jwk(kid: &str, n: &str) -> Jwk {
    Jwk { kid: kid.into(), n: b64url_decode(n).unwrap(), e: vec![1, 0, 1] }
}

/// Nguon JWKS gia: dem so lan tai, doi bo khoa, bat/tat loi.
#[derive(Default)]
struct FakeSource {
    keys: Mutex<Vec<Jwk>>,
    max_age: Mutex<Option<i64>>,
    fail: Mutex<bool>,
    calls: AtomicUsize,
}

struct Shared(Arc<FakeSource>);

impl JwksSource for Shared {
    fn fetch(&self) -> Result<KeySet, String> {
        self.0.calls.fetch_add(1, Ordering::SeqCst);
        if *self.0.fail.lock().unwrap() {
            return Err("mang hong".into());
        }
        Ok(KeySet { keys: self.0.keys.lock().unwrap().clone(), max_age: *self.0.max_age.lock().unwrap() })
    }
}

fn setup() -> (Arc<FakeSource>, JwksCache) {
    let src = Arc::new(FakeSource::default());
    *src.keys.lock().unwrap() = vec![jwk("kid-a", N_A)];
    *src.max_age.lock().unwrap() = Some(3600);
    let cache = JwksCache::new(Box::new(Shared(src.clone())));
    (src, cache)
}

fn cfg() -> Config {
    // Khong bat nha cung cap gia: day la duong Google that.
    Config::default()
}

fn good_claims() -> Value {
    json!({
        "iss": GOOGLE_ISSUERS[0], "aud": GOOGLE_DESKTOP_CLIENT_ID, "sub": "1234567890",
        "email": "chu@example.test", "email_verified": true, "nonce": NONCE,
        "iat": NOW - 10, "exp": NOW + 3600,
    })
}

fn sign_with(key: &RsaKeyPair, header: &Value, claims: &Value) -> String {
    let signing = format!("{}.{}", b64url(header.to_string().as_bytes()), b64url(claims.to_string().as_bytes()));
    let mut sig = vec![0u8; key.public().modulus_len()];
    key.sign(&RSA_PKCS1_SHA256, &SystemRandom::new(), signing.as_bytes(), &mut sig).expect("ky");
    format!("{signing}.{}", b64url(&sig))
}

fn rs256(kid: &str, key_pk8: &str, claims: &Value) -> String {
    sign_with(&pair(key_pk8), &json!({"alg": "RS256", "typ": "JWT", "kid": kid}), claims)
}

fn err_of(r: Result<rlt_account_server::idtoken::IdClaims, rlt_account_server::ApiError>) -> (u16, &'static str) {
    let e = r.expect_err("phai bi tu choi");
    (e.status, e.code)
}

#[test]
fn valid_token_is_accepted() {
    let (_, cache) = setup();
    let t = rs256("kid-a", PK8_A, &good_claims());
    let c = verify(&t, &cfg(), NOW, NONCE, &cache).expect("hop le");
    assert_eq!(c.sub, "1234567890");
    assert_eq!(c.email, "chu@example.test");
}

#[test]
fn both_google_issuer_spellings_are_accepted() {
    let (_, cache) = setup();
    let mut cl = good_claims();
    cl["iss"] = json!("accounts.google.com");
    assert!(verify(&rs256("kid-a", PK8_A, &cl), &cfg(), NOW, NONCE, &cache).is_ok());
}

#[test]
fn expired_token_is_rejected() {
    let (_, cache) = setup();
    let mut cl = good_claims();
    cl["exp"] = json!(NOW - 1);
    assert_eq!(err_of(verify(&rs256("kid-a", PK8_A, &cl), &cfg(), NOW, NONCE, &cache)), (401, "invalid_token"));
    // exp dung bang `now` cung la het han
    cl["exp"] = json!(NOW);
    assert_eq!(err_of(verify(&rs256("kid-a", PK8_A, &cl), &cfg(), NOW, NONCE, &cache)), (401, "invalid_token"));
    // thieu exp
    cl.as_object_mut().unwrap().remove("exp");
    assert_eq!(err_of(verify(&rs256("kid-a", PK8_A, &cl), &cfg(), NOW, NONCE, &cache)), (401, "invalid_token"));
}

#[test]
fn wrong_audience_is_rejected() {
    let (_, cache) = setup();
    for aud in [json!("client-khac.apps.googleusercontent.com"), json!(["a", "b"]), json!(""), json!(null)] {
        let mut cl = good_claims();
        cl["aud"] = aud;
        assert_eq!(err_of(verify(&rs256("kid-a", PK8_A, &cl), &cfg(), NOW, NONCE, &cache)), (401, "invalid_token"));
    }
    // aud dang mang co chua dung client ID thi hop le theo dac ta JWT
    let mut cl = good_claims();
    cl["aud"] = json!(["khac", GOOGLE_DESKTOP_CLIENT_ID]);
    assert!(verify(&rs256("kid-a", PK8_A, &cl), &cfg(), NOW, NONCE, &cache).is_ok());
}

#[test]
fn empty_configured_client_id_rejects_everything() {
    let (_, cache) = setup();
    let mut c = cfg();
    c.google_client_id = String::new();
    let mut cl = good_claims();
    cl["aud"] = json!("");
    assert_eq!(err_of(verify(&rs256("kid-a", PK8_A, &cl), &c, NOW, NONCE, &cache)), (401, "invalid_token"));
}

#[test]
fn wrong_issuer_is_rejected() {
    let (_, cache) = setup();
    for iss in ["https://evil.example", "http://accounts.google.com", "https://accounts.google.com.evil.test", ""] {
        let mut cl = good_claims();
        cl["iss"] = json!(iss);
        assert_eq!(err_of(verify(&rs256("kid-a", PK8_A, &cl), &cfg(), NOW, NONCE, &cache)), (401, "invalid_token"), "iss={iss}");
    }
}

#[test]
fn wrong_signature_is_rejected() {
    let (_, cache) = setup();
    // ky bang khoa B nhung khai kid cua khoa A
    let forged = rs256("kid-a", PK8_B, &good_claims());
    assert_eq!(err_of(verify(&forged, &cfg(), NOW, NONCE, &cache)), (401, "invalid_token"));
    // sua payload sau khi ky (doi email)
    let t = rs256("kid-a", PK8_A, &good_claims());
    let mut parts: Vec<String> = t.split('.').map(String::from).collect();
    let mut cl = good_claims();
    cl["email"] = json!("ke-gian@example.test");
    parts[1] = b64url(cl.to_string().as_bytes());
    assert_eq!(err_of(verify(&parts.join("."), &cfg(), NOW, NONCE, &cache)), (401, "invalid_token"));
    // chu ky rong / cat ngan
    let t = rs256("kid-a", PK8_A, &good_claims());
    let cut = &t[..t.rfind('.').unwrap() + 1];
    assert_eq!(err_of(verify(cut, &cfg(), NOW, NONCE, &cache)), (401, "invalid_token"));
}

#[test]
fn alg_none_is_rejected() {
    let (_, cache) = setup();
    let h = b64url(json!({"alg": "none", "typ": "JWT", "kid": "kid-a"}).to_string().as_bytes());
    let p = b64url(good_claims().to_string().as_bytes());
    for tok in [format!("{h}.{p}."), format!("{h}.{p}.AAAA")] {
        assert_eq!(err_of(verify(&tok, &cfg(), NOW, NONCE, &cache)), (401, "invalid_token"));
    }
    for alg in ["None", "NONE", "", "HS256", "RS384", "ES256"] {
        let h = b64url(json!({"alg": alg, "kid": "kid-a"}).to_string().as_bytes());
        assert_eq!(err_of(verify(&format!("{h}.{p}.AAAA"), &cfg(), NOW, NONCE, &cache)), (401, "invalid_token"), "alg={alg}");
    }
}

#[test]
fn hs256_signed_with_public_modulus_is_rejected() {
    // Tan cong doi thuat toan kinh dien: ky HS256 bang chinh khoa cong khai lam bi mat HMAC.
    let (_, cache) = setup();
    let h = b64url(json!({"alg": "HS256", "kid": "kid-a"}).to_string().as_bytes());
    let p = b64url(good_claims().to_string().as_bytes());
    let secret = b64url_decode(N_A).unwrap();
    let sig = b64url(&hmac_sha256(&secret, format!("{h}.{p}").as_bytes()));
    assert_eq!(err_of(verify(&format!("{h}.{p}.{sig}"), &cfg(), NOW, NONCE, &cache)), (401, "invalid_token"));
}

#[test]
fn fake_hs256_provider_is_off_on_the_real_path() {
    // Co fake_provider tu dong tat o ban phat hanh; o ban debug phai bat co moi co.
    let c = cfg();
    assert!(!c.fake_provider && !c.fake_idp_active());
}

#[test]
fn unverified_email_and_nonce_mismatch_are_rejected() {
    let (_, cache) = setup();
    let mut cl = good_claims();
    cl["email_verified"] = json!(false);
    assert_eq!(err_of(verify(&rs256("kid-a", PK8_A, &cl), &cfg(), NOW, NONCE, &cache)), (403, "email_unverified"));
    cl.as_object_mut().unwrap().remove("email_verified");
    assert_eq!(err_of(verify(&rs256("kid-a", PK8_A, &cl), &cfg(), NOW, NONCE, &cache)), (403, "email_unverified"));
    let t = rs256("kid-a", PK8_A, &good_claims());
    assert_eq!(err_of(verify(&t, &cfg(), NOW, "nonce-khac", &cache)), (401, "invalid_token"));
    let mut cl = good_claims();
    cl.as_object_mut().unwrap().remove("nonce");
    assert_eq!(err_of(verify(&rs256("kid-a", PK8_A, &cl), &cfg(), NOW, NONCE, &cache)), (401, "invalid_token"));
}

#[test]
fn missing_or_unknown_kid_is_rejected() {
    let (_, cache) = setup();
    let no_kid = sign_with(&pair(PK8_A), &json!({"alg": "RS256"}), &good_claims());
    assert_eq!(err_of(verify(&no_kid, &cfg(), NOW, NONCE, &cache)), (401, "invalid_token"));
    let t = rs256("kid-la", PK8_A, &good_claims());
    assert_eq!(err_of(verify(&t, &cfg(), NOW, NONCE, &cache)), (401, "invalid_token"));
}

#[test]
fn malformed_tokens_are_rejected() {
    let (_, cache) = setup();
    for t in ["", "a.b", "a.b.c.d", "!!!.???.***", &"x".repeat(9000)] {
        assert_eq!(err_of(verify(t, &cfg(), NOW, NONCE, &cache)).0, 401, "token={}", &t[..t.len().min(12)]);
    }
}

#[test]
fn jwks_is_cached_between_verifications() {
    let (src, cache) = setup();
    let t = rs256("kid-a", PK8_A, &good_claims());
    for i in 0..5 {
        assert!(verify(&t, &cfg(), NOW + i, NONCE, &cache).is_ok());
    }
    assert_eq!(src.calls.load(Ordering::SeqCst), 1);
}

#[test]
fn cache_expires_after_max_age_and_refetches() {
    let (src, cache) = setup();
    *src.max_age.lock().unwrap() = Some(300);
    let t = rs256("kid-a", PK8_A, &good_claims());
    assert!(verify(&t, &cfg(), NOW, NONCE, &cache).is_ok());
    assert!(verify(&t, &cfg(), NOW + 299, NONCE, &cache).is_ok());
    assert_eq!(src.calls.load(Ordering::SeqCst), 1);
    assert!(verify(&t, &cfg(), NOW + 301, NONCE, &cache).is_ok());
    assert_eq!(src.calls.load(Ordering::SeqCst), 2);
}

#[test]
fn key_rotation_new_kid_triggers_one_refetch_and_old_kid_is_dropped() {
    let (src, cache) = setup();
    let old = rs256("kid-a", PK8_A, &good_claims());
    assert!(verify(&old, &cfg(), NOW, NONCE, &cache).is_ok());
    // Google xoay: bo khoa moi chi con kid-b
    *src.keys.lock().unwrap() = vec![jwk("kid-b", N_B)];
    let new = rs256("kid-b", PK8_B, &good_claims());
    // chua du 60 giay: khong tai lai, kid la bi tu choi (chong dap Google bang kid gia)
    assert_eq!(err_of(verify(&new, &cfg(), NOW + 30, NONCE, &cache)), (401, "invalid_token"));
    assert_eq!(src.calls.load(Ordering::SeqCst), 1);
    // du 60 giay: tai lai dung mot lan, token moi vao duoc
    assert!(verify(&new, &cfg(), NOW + 61, NONCE, &cache).is_ok());
    assert_eq!(src.calls.load(Ordering::SeqCst), 2);
    // khoa cu da bi go khoi bo nho dem
    assert_eq!(err_of(verify(&old, &cfg(), NOW + 62, NONCE, &cache)), (401, "invalid_token"));
    assert_eq!(src.calls.load(Ordering::SeqCst), 2);
}

#[test]
fn unreachable_jwks_never_lets_a_token_through() {
    let (src, cache) = setup();
    *src.fail.lock().unwrap() = true;
    let t = rs256("kid-a", PK8_A, &good_claims());
    assert_eq!(err_of(verify(&t, &cfg(), NOW, NONCE, &cache)), (503, "idp_unavailable"));
    // dang trong khoang nghi sau loi: khong goi lai
    assert_eq!(err_of(verify(&t, &cfg(), NOW + 1, NONCE, &cache)), (503, "idp_unavailable"));
    assert_eq!(src.calls.load(Ordering::SeqCst), 1);
    // het khoang nghi, mang tro lai
    *src.fail.lock().unwrap() = false;
    assert!(verify(&t, &cfg(), NOW + 10, NONCE, &cache).is_ok());
    // bo nho het han ma Google that bai: khong dung khoa cu
    *src.fail.lock().unwrap() = true;
    assert_eq!(err_of(verify(&t, &cfg(), NOW + 10 + 7200, NONCE, &cache)), (503, "idp_unavailable"));
}

#[test]
fn full_login_through_service_with_rs256_token() {
    let (_, cache) = setup();
    let mut c = cfg();
    c.google_client_secret = rlt_account_server::config::Secret::new("bi-mat-thu-khong-co-that");
    let svc = Service::in_memory(c, Clock::system()).with_jwks(cache);
    let n = svc.new_nonce().expect("nonce");
    assert_eq!(n["client_id"], GOOGLE_DESKTOP_CLIENT_ID);
    assert!(n.get("fake_idp").is_none());
    let nonce = n["nonce"].as_str().unwrap().to_string();
    let now = svc.clock.now();
    let mut cl = good_claims();
    cl["nonce"] = json!(nonce);
    cl["iat"] = json!(now);
    cl["exp"] = json!(now + 3600);
    let req = |tok: String| LoginReq { id_token: tok, nonce: nonce.clone(), device_id: "may-1".into(), device_name: "May 1".into(), accept_terms: true, terms_version: Some(svc.cfg.terms_version.clone()), replace_device_id: None };
    // token ky sai khong tao duoc tai khoan
    let bad = rs256("kid-a", PK8_B, &cl);
    assert_eq!(svc.login(&req(bad)).expect_err("sai chu ky").status, 401);
    // token dung: tao phien
    let out = svc.login(&req(rs256("kid-a", PK8_A, &cl))).expect("hop le");
    assert!(matches!(out, LoginOutcome::Session { created: true, .. }));
}

#[test]
fn defaults_keep_blocked_v1_on_and_use_the_single_client_id() {
    let c = Config::default();
    assert!(c.blocked_v1);
    assert_eq!(c.google_client_id, GOOGLE_DESKTOP_CLIENT_ID);
    assert!(GOOGLE_DESKTOP_CLIENT_ID.ends_with(".apps.googleusercontent.com"));
}
