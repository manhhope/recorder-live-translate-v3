//! Drive qua may chu: app -> MAY CHU THAT (`rlt-account-server`) -> Google GIA. Khong mang that, khong khoa that.
//! Chung minh: client dung san khong giu/gui secret, secret chi o may chu; client rieng cua nguoi dung di thang Google.

#[path = "../../../server/tests/common/mock_drive_google.rs"]
mod mock_drive_google;

use mock_drive_google::{DRIVE_CLIENT_ID, DRIVE_RIGHT_SECRET, GOOD_CODE, GOOD_REFRESH, REVOKED_REFRESH};
use rlt_account_server::config::Secret;
use rlt_account_server::http::serve;
use rlt_account_server::{Clock, Config, Service};
use rlt_features::drive::{DriveClient, DriveError, UploadRequest};
use rlt_features::drive_google::*;
use rlt_secrets::{InMemorySecretStore, SecretKind, SecretStore, SecretValue};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Duration;

/// Drive gia toi thieu: about, mo phien resumable, PUT noi dung.
struct DriveFake {
    base: String,
}
fn drive_fake() -> DriveFake {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", l.local_addr().unwrap());
    let b2 = base.clone();
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            let b = b2.clone();
            std::thread::spawn(move || {
                let mut s: TcpStream = s;
                let mut buf = vec![0u8; 16384];
                let n = s.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let line = req.lines().next().unwrap_or("").to_string();
                let (status, head, body) = if line.contains("/drive/v3/about") {
                    (200, String::new(), r#"{"user":{"emailAddress":"chu@example.com"}}"#.into())
                } else if line.contains("uploadType=resumable") {
                    (200, format!("Location: {b}/session/1\r\n"), String::new())
                } else {
                    (200, String::new(), r#"{"id":"FILE-1"}"#.into())
                };
                let _ = write!(s, "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\n{head}Content-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            });
        }
    });
    DriveFake { base }
}

fn browser(url: &str, extra: &str) -> bool {
    let u = url::Url::parse(url).unwrap();
    let get = |k: &str| u.query_pairs().find(|(n, _)| n == k).map(|(_, v)| v.into_owned()).unwrap();
    let target = format!("{}?{}state={}", get("redirect_uri"), extra, get("state"));
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(50));
        let u = url::Url::parse(&target).unwrap();
        let mut c = TcpStream::connect((u.host_str().unwrap(), u.port().unwrap())).unwrap();
        let _ = write!(c, "GET {}?{} HTTP/1.1\r\nHost: x\r\n\r\n", u.path(), u.query().unwrap());
        let mut sink = String::new();
        let _ = c.read_to_string(&mut sink);
    });
    true
}

struct World {
    google: mock_drive_google::Mock,
    /// Diem token "that" ma app biet: neu app di thang Google thi no bi goi (phai la 0 voi client dung san).
    trap: mock_drive_google::Mock,
    server: rlt_account_server::http::ServerHandle,
    drive: DriveFake,
    secrets: Arc<InMemorySecretStore>,
}

fn world(server_secret: &str) -> World {
    let google = mock_drive_google::start();
    let trap = mock_drive_google::start();
    let svc = Arc::new(Service::in_memory(
        Config {
            drive_client_id: DRIVE_CLIENT_ID.into(),
            drive_client_secret: Secret::new(server_secret),
            google_token_url: google.url.clone(),
            ..Config::default()
        },
        Clock::system(),
    ));
    let server = serve(svc, "127.0.0.1:0", None).unwrap();
    World { google, trap, server, drive: drive_fake(), secrets: Arc::new(InMemorySecretStore::new()) }
}

impl World {
    fn client(&self, base: Option<&str>) -> GoogleDrive {
        let ep = Endpoints {
            auth: "http://127.0.0.1:1/auth".into(),
            token: self.trap.url.clone(),
            revoke: "http://127.0.0.1:1/revoke".into(),
            upload: format!("{}/upload/drive/v3/files", self.drive.base),
            about: format!("{}/drive/v3/about", self.drive.base),
        };
        GoogleDrive::with_endpoints(self.secrets.clone(), ep).with_builtin_client_id(Some(DRIVE_CLIENT_ID)).with_exchange_server(base)
    }
}

fn up() -> UploadRequest {
    UploadRequest { name: "r.txt".into(), content: "ola".into(), existing_file_id: None }
}

#[test]
fn builtin_client_connects_via_server_and_the_app_never_touches_google_or_a_secret() {
    let w = world(DRIVE_RIGHT_SECRET);
    let d = w.client(Some(&w.server.url()));
    d.connect(|u| browser(u, &format!("code={GOOD_CODE}&")), Duration::from_secs(5)).expect("ket noi qua may chu");
    assert_eq!(d.connection(), Connection::Connected);
    assert_eq!(d.account_email().as_deref(), Some("chu@example.com"));
    // Refresh token di tu Google -> may chu -> app -> kho bi mat
    assert_eq!(w.secrets.get(SecretKind::DriveRefreshToken).unwrap().unwrap().expose(), GOOD_REFRESH);
    // Google gia chi thay MAY CHU: co secret va PKCE verifier; app khong goi diem token cua Google
    assert_eq!(w.google.count(), 1);
    assert_eq!(w.google.field(0, "client_secret"), DRIVE_RIGHT_SECRET);
    assert!(!w.google.field(0, "code_verifier").is_empty());
    assert_eq!(w.trap.count(), 0, "client dung san khong duoc goi thang diem token");
    // Client moi (chua co access token trong bo nho): upload phai lam moi qua /v1/drive/refresh cua may chu
    let d2 = {
        let w2 = &w;
        GoogleDrive::with_endpoints(
            w2.secrets.clone(),
            Endpoints {
                auth: String::new(),
                token: w2.trap.url.clone(),
                revoke: String::new(),
                upload: format!("{}/upload/drive/v3/files", w2.drive.base),
                about: format!("{}/drive/v3/about", w2.drive.base),
            },
        )
        .with_builtin_client_id(Some(DRIVE_CLIENT_ID))
        .with_exchange_server(Some(&w2.server.url()))
    };
    let f = d2.upload(&up()).expect("upload sau khi lam moi qua may chu");
    assert_eq!(f.file_id, "FILE-1");
    assert_eq!(w.google.count(), 2, "lan 2 la lam moi");
    assert_eq!(w.google.field(1, "grant_type"), "refresh_token");
    assert_eq!(w.google.field(1, "client_secret"), DRIVE_RIGHT_SECRET);
    assert_eq!(w.trap.count(), 0);
}

#[test]
fn revoked_refresh_via_server_clears_the_connection() {
    let w = world(DRIVE_RIGHT_SECRET);
    w.secrets.set(SecretKind::DriveRefreshToken, &SecretValue::new(REVOKED_REFRESH)).unwrap();
    let d = w.client(Some(&w.server.url()));
    assert_eq!(d.upload(&up()).unwrap_err(), DriveError::TokenRevoked);
    assert_eq!(d.connection(), Connection::Disconnected);
    assert_eq!(w.trap.count(), 0);
}

#[test]
fn wrong_secret_on_the_server_surfaces_a_stable_error_without_leaking_it() {
    let w = world("GIA-DRIVE-BI-MAT-SAI-0099");
    let d = w.client(Some(&w.server.url()));
    let e = d.connect(|u| browser(u, &format!("code={GOOD_CODE}&")), Duration::from_secs(5)).unwrap_err();
    assert_eq!(e, ConnectError::Token("drive_token_idp_client_rejected".into()));
    assert!(!format!("{e:?}").contains("0099"));
    assert_eq!(d.connection(), Connection::Disconnected);
    assert_eq!(w.trap.count(), 0);
}

#[test]
fn bad_code_via_server_is_invalid_grant() {
    let w = world(DRIVE_RIGHT_SECRET);
    let d = w.client(Some(&w.server.url()));
    let e = d.connect(|u| browser(u, "code=4%2F0AMaSai&"), Duration::from_secs(5)).unwrap_err();
    assert_eq!(e, ConnectError::Token("drive_token_invalid_grant".into()));
}

#[test]
fn builtin_client_without_a_server_cannot_exchange_and_does_not_fall_back_to_google() {
    let w = world(DRIVE_RIGHT_SECRET);
    let d = w.client(None);
    assert_eq!(d.connection(), Connection::Disconnected);
    let e = d.connect(|u| browser(u, &format!("code={GOOD_CODE}&")), Duration::from_secs(5)).unwrap_err();
    assert_eq!(e, ConnectError::Token("drive_exchange_server_missing".into()));
    w.secrets.set(SecretKind::DriveRefreshToken, &SecretValue::new(GOOD_REFRESH)).unwrap();
    assert!(matches!(d.upload(&up()), Err(DriveError::Transient(m)) if m == "drive_exchange_server_missing"));
    assert_eq!(w.trap.count(), 0, "khong tu y goi Google khi thieu may chu");
    assert_eq!(w.google.count(), 0);
}

#[test]
fn plain_http_to_a_remote_server_is_refused() {
    let w = world(DRIVE_RIGHT_SECRET);
    for bad in ["http://api.example.com", "ftp://x", "https://u:p@api.example.com", "https://api.example.com?x=1", "", "   ", "khong-phai-url"] {
        let d = w.client(Some(bad));
        let e = d.connect(|u| browser(u, &format!("code={GOOD_CODE}&")), Duration::from_secs(5)).unwrap_err();
        assert_eq!(e, ConnectError::Token("drive_exchange_server_missing".into()), "{bad:?}");
    }
    assert_eq!(w.google.count(), 0);
}

#[test]
fn users_own_client_goes_straight_to_google_with_their_own_secret_and_never_to_our_server() {
    let w = world(DRIVE_RIGHT_SECRET);
    // Nguoi dung dan Client ID + secret CUA HO. Dung CHINH client Drive gia de Google gia chap nhan; may chu bao hieu 0 lan goi.
    w.secrets.set(SecretKind::DriveClientId, &SecretValue::new(DRIVE_CLIENT_ID)).unwrap();
    w.secrets.set(SecretKind::DriveClientSecret, &SecretValue::new(DRIVE_RIGHT_SECRET)).unwrap();
    let d = w.client(Some(&w.server.url()));
    // token endpoint cua client la `trap` (Google gia thu hai) -> dong vai Google that cua nguoi dung
    d.connect(|u| browser(u, &format!("code={GOOD_CODE}&")), Duration::from_secs(5)).expect("di thang Google");
    assert_eq!(w.trap.count(), 1, "client rieng goi thang diem token");
    assert_eq!(w.trap.field(0, "client_secret"), DRIVE_RIGHT_SECRET, "secret CUA NGUOI DUNG di toi Google cua ho");
    assert_eq!(w.google.count(), 0, "khong bao gio qua may chu Sayboth (va secret khong roi may ho)");
}

#[test]
fn users_own_client_id_alone_also_skips_the_server() {
    let w = world(DRIVE_RIGHT_SECRET);
    w.secrets.set(SecretKind::DriveClientId, &SecretValue::new(DRIVE_CLIENT_ID)).unwrap();
    let d = w.client(Some(&w.server.url()));
    let _ = d.connect(|u| browser(u, &format!("code={GOOD_CODE}&")), Duration::from_secs(5));
    assert_eq!(w.google.count(), 0);
    assert_eq!(w.trap.count(), 1);
    assert!(w.trap.field(0, "client_secret").is_empty(), "khong tu y them secret nao");
}
