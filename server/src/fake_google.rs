//! Nha cung cap OAuth GIA (chi ban debug, chi khi bat `RLT_ACCOUNT_FAKE_IDP`).
//! Co `authorize` va `token` giong Google (PKCE S256), tra ID token ky HS256 bang bi mat kiem thu.
//! Dem so lan goi `revoke` de test chung minh dang xuat va xoa tai khoan KHONG goi thu hoi (AC-B20.3, AC-B23.5).

use crate::idtoken::{fake_claims, mint_fake};
use crate::service::{ApiError, ApiResult, Service};
use crate::util::{b64url, random_hex, sha256};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Clone, Debug)]
pub struct FakeIdentity {
    pub sub: String,
    pub email: String,
    pub verified: bool,
}

struct CodeEntry {
    identity: FakeIdentity,
    nonce: String,
    challenge: String,
    redirect_uri: String,
    expires_at: i64,
}

#[derive(Default)]
struct State {
    codes: HashMap<String, CodeEntry>,
    next: Option<FakeIdentity>,
    deny_next: bool,
    last_authorize: Vec<(String, String)>,
    authorize_calls: usize,
    token_calls: usize,
    revoke_calls: usize,
}

#[derive(Default)]
pub struct FakeProvider {
    st: Mutex<State>,
}

impl FakeProvider {
    /// Chon danh tinh se dang nhap o lan `authorize` ke tiep (kiem thu).
    pub fn set_next(&self, id: FakeIdentity) {
        self.st.lock().unwrap().next = Some(id);
    }
    /// Gia lap nguoi dung bam "Tu choi" o trang Google (AC-B18.10).
    pub fn deny_next(&self) {
        self.st.lock().unwrap().deny_next = true;
    }
    pub fn last_authorize(&self) -> Vec<(String, String)> {
        self.st.lock().unwrap().last_authorize.clone()
    }
    pub fn authorize_calls(&self) -> usize {
        self.st.lock().unwrap().authorize_calls
    }
    pub fn revoke_calls(&self) -> usize {
        self.st.lock().unwrap().revoke_calls
    }
    pub fn token_calls(&self) -> usize {
        self.st.lock().unwrap().token_calls
    }
    pub fn note_revoke(&self) {
        self.st.lock().unwrap().revoke_calls += 1;
    }
}

fn q<'a>(query: &'a [(String, String)], k: &str) -> &'a str {
    query.iter().find(|(a, _)| a == k).map(|(_, v)| v.as_str()).unwrap_or("")
}

impl Service {
    fn need_fake(&self) -> ApiResult<()> {
        if self.cfg.fake_idp_active() {
            Ok(())
        } else {
            Err(ApiError::new(404, "not_found", "khong co"))
        }
    }

    /// Tra ve URL de trinh duyet chuyen huong ve vong lap 127.0.0.1.
    pub fn fake_authorize(&self, query: &[(String, String)]) -> ApiResult<String> {
        self.need_fake()?;
        let redirect = q(query, "redirect_uri");
        if q(query, "client_id") != self.cfg.google_client_id
            || q(query, "response_type") != "code"
            || q(query, "code_challenge_method") != "S256"
            || q(query, "code_challenge").is_empty()
            || q(query, "nonce").is_empty()
            || q(query, "state").is_empty()
            || !redirect.starts_with("http://127.0.0.1:")
        {
            return Err(ApiError::new(400, "invalid_request", "yeu cau OAuth khong hop le"));
        }
        let now = self.clock.now();
        let mut st = self.fake.st.lock().unwrap();
        st.authorize_calls += 1;
        st.last_authorize = query.to_vec();
        let sep = if redirect.contains('?') { '&' } else { '?' };
        let state = q(query, "state");
        if std::mem::take(&mut st.deny_next) {
            return Ok(format!("{redirect}{sep}error=access_denied&state={state}"));
        }
        let identity = st.next.clone().unwrap_or(FakeIdentity {
            sub: "fake-sub-1".into(),
            email: "user1@example.test".into(),
            verified: true,
        });
        let code = random_hex::<16>();
        st.codes.insert(
            code.clone(),
            CodeEntry {
                identity,
                nonce: q(query, "nonce").into(),
                challenge: q(query, "code_challenge").into(),
                redirect_uri: redirect.into(),
                expires_at: now + 600,
            },
        );
        Ok(format!("{redirect}{sep}code={code}&state={state}"))
    }

    pub fn fake_token(&self, form: &[(String, String)]) -> ApiResult<Value> {
        self.need_fake()?;
        let now = self.clock.now();
        let mut st = self.fake.st.lock().unwrap();
        st.token_calls += 1;
        let entry = st
            .codes
            .remove(q(form, "code"))
            .ok_or_else(|| ApiError::new(400, "invalid_grant", "ma khong hop le"))?;
        if entry.expires_at <= now
            || q(form, "redirect_uri") != entry.redirect_uri
            || b64url(&sha256(q(form, "code_verifier").as_bytes())) != entry.challenge
        {
            return Err(ApiError::new(400, "invalid_grant", "ma khong hop le"));
        }
        let claims = fake_claims(&self.cfg, &entry.identity.sub, &entry.identity.email, entry.identity.verified, &entry.nonce, now);
        Ok(json!({
            "id_token": mint_fake(&claims, &self.cfg.fake_secret),
            "access_token": format!("fake-at-{}", random_hex::<8>()),
            "token_type": "Bearer", "expires_in": 3600,
        }))
    }

    pub fn fake_revoke(&self) -> ApiResult<Value> {
        self.need_fake()?;
        self.fake.note_revoke();
        Ok(json!({}))
    }
}
