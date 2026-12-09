//! F20: IP that sau tunnel. Test qua socket that (cong tam 127.0.0.1:0), khong goi Soniox/Google that.
mod common;
use common::*;
use rlt_account_server::http::serve;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};

fn start(trust: bool) -> (rlt_account_server::http::ServerHandle, std::sync::Arc<rlt_account_server::Service>) {
    let mut c = cfg();
    c.trust_cf_connecting_ip = trust;
    c.nonce_per_ip_per_min = 2;
    c.nonce_global_per_min = 1000;
    let (s, _) = svc_with(c);
    let h = serve(s.clone(), "127.0.0.1:0", Some(Default::default())).unwrap();
    (h, s)
}

/// Gui POST /v1/auth/nonce voi cac dong header tho tuy y; tra ve ma trang thai.
fn nonce_with(addr: SocketAddr, headers: &[&str]) -> u16 {
    let mut s = TcpStream::connect(addr).unwrap();
    let extra: String = headers.iter().map(|h| format!("{h}\r\n")).collect();
    let msg = format!("POST /v1/auth/nonce HTTP/1.1\r\nHost: x\r\n{extra}Content-Length: 0\r\nConnection: close\r\n\r\n");
    s.write_all(msg.as_bytes()).unwrap();
    let mut raw = String::new();
    s.read_to_string(&mut raw).unwrap();
    raw.split_whitespace().nth(1).unwrap().parse().unwrap()
}

/// Dung can 2 luot cua mot xo roi kiem tra luot thu 3 bi 429.
fn exhaust(addr: SocketAddr, h: &[&str]) {
    assert_eq!(nonce_with(addr, h), 200);
    assert_eq!(nonce_with(addr, h), 200);
    assert_eq!(nonce_with(addr, h), 429);
}

#[test]
fn flag_off_ignores_forged_header_one_shared_bucket() {
    let (h, _s) = start(false);
    // Hai "IP" gia khac nhau van chung MOT xo (dia chi ket noi 127.0.0.1).
    assert_eq!(nonce_with(h.addr, &["CF-Connecting-IP: 203.0.113.1"]), 200);
    assert_eq!(nonce_with(h.addr, &["CF-Connecting-IP: 203.0.113.2"]), 200);
    assert_eq!(nonce_with(h.addr, &["CF-Connecting-IP: 203.0.113.3"]), 429);
}

#[test]
fn flag_on_loopback_uses_header_and_two_ips_have_separate_buckets() {
    let (h, _s) = start(true);
    exhaust(h.addr, &["CF-Connecting-IP: 203.0.113.1"]);
    // IP khac khong bi anh huong, du da khoa IP thu nhat.
    exhaust(h.addr, &["CF-Connecting-IP: 203.0.113.2"]);
    // IP thu nhat van bi khoa.
    assert_eq!(nonce_with(h.addr, &["CF-Connecting-IP: 203.0.113.1"]), 429);
}

#[test]
fn malformed_header_falls_back_to_socket_address() {
    let (h, _s) = start(true);
    for bad in ["not-an-ip", "1.2.3.4, 5.6.7.8", "1.2.3.4:80", ""] {
        // moi gia tri sai deu roi ve 127.0.0.1 => chung xo; kiem o cuoi vong.
        let _ = nonce_with(h.addr, &[&format!("CF-Connecting-IP: {bad}")]);
    }
    // 4 lan da dung xo 127.0.0.1 (gioi han 2), nen luot nay 429 du header hop le khac.
    assert_eq!(nonce_with(h.addr, &["Host: y"]), 429);
}

#[test]
fn duplicate_header_is_dropped_and_falls_back() {
    let (h, _s) = start(true);
    let dup = ["CF-Connecting-IP: 203.0.113.50", "CF-Connecting-IP: 203.0.113.51"];
    assert_eq!(nonce_with(h.addr, &dup), 200);
    assert_eq!(nonce_with(h.addr, &dup), 200);
    assert_eq!(nonce_with(h.addr, &dup), 429); // chung xo 127.0.0.1
    // Xo cua IP that 203.0.113.50 van trong => header lap KHONG duoc tinh vao no.
    assert_eq!(nonce_with(h.addr, &["CF-Connecting-IP: 203.0.113.50"]), 200);
}

#[test]
fn x_forwarded_for_is_never_read() {
    let (h, _s) = start(true);
    assert_eq!(nonce_with(h.addr, &["X-Forwarded-For: 203.0.113.60"]), 200);
    assert_eq!(nonce_with(h.addr, &["X-Forwarded-For: 203.0.113.61"]), 200);
    assert_eq!(nonce_with(h.addr, &["X-Forwarded-For: 203.0.113.62"]), 429); // van chung xo 127.0.0.1
    // ca khi di kem CF header hop le, XFF khong anh huong:
    exhaust(h.addr, &["CF-Connecting-IP: 203.0.113.70", "X-Forwarded-For: 9.9.9.9"]);
    assert_eq!(nonce_with(h.addr, &["CF-Connecting-IP: 203.0.113.71", "X-Forwarded-For: 9.9.9.9"]), 200);
}

#[test]
fn ipv6_in_same_64_shares_bucket_different_64_does_not() {
    let (h, _s) = start(true);
    assert_eq!(nonce_with(h.addr, &["CF-Connecting-IP: 2001:db8:1:2::1"]), 200);
    assert_eq!(nonce_with(h.addr, &["CF-Connecting-IP: 2001:db8:1:2:ffff::7"]), 200);
    assert_eq!(nonce_with(h.addr, &["CF-Connecting-IP: 2001:db8:1:2:abcd::9"]), 429);
    assert_eq!(nonce_with(h.addr, &["CF-Connecting-IP: 2001:db8:1:3::1"]), 200);
}

/// Dia chi ket noi khong phai loopback (IP LAN cua may): khong bao gio tin header, du co bat.
#[test]
fn non_loopback_connection_never_trusts_header_even_if_flag_on() {
    let lan = {
        let u = std::net::UdpSocket::bind("0.0.0.0:0").unwrap();
        // connect UDP khong gui goi nao; chi de he dieu hanh chon dia chi ra ngoai.
        if u.connect("192.0.2.1:9").is_err() {
            eprintln!("bo qua: may khong co giao dien non-loopback");
            return;
        }
        u.local_addr().unwrap().ip()
    };
    if lan.is_loopback() || lan.is_unspecified() {
        eprintln!("bo qua: khong co IP non-loopback");
        return;
    }
    let mut c = cfg();
    c.trust_cf_connecting_ip = true;
    c.nonce_per_ip_per_min = 2;
    c.nonce_global_per_min = 1000;
    let (s, _) = svc_with(c);
    let h = serve(s, &format!("{lan}:0"), Some(Default::default())).unwrap();
    // Ket noi toi dia chi LAN => peer la dia chi LAN (khong loopback): header gia bi bo qua, chung MOT xo.
    assert_eq!(nonce_with(h.addr, &["CF-Connecting-IP: 203.0.113.1"]), 200);
    assert_eq!(nonce_with(h.addr, &["CF-Connecting-IP: 203.0.113.2"]), 200);
    assert_eq!(nonce_with(h.addr, &["CF-Connecting-IP: 203.0.113.3"]), 429);
}
