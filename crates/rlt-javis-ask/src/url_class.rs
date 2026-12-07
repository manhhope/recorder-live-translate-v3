//! ADR-25 D10: MOT ham phan loai dia chi may chu, dung chung cho Hoi AI Javis va dong bo Javis (A-11, A-29).
//! Phan loai bang IP/ten da duoc `url` phan tich, khong so tien to chuoi (F-1: `127.evil.com`).
//! Hai noi goi khac nhau o mot vai quy tac nho nen khac `UrlRules`; bang test o duoi chay cho CA HAI.

use url::{Host, Url};

/// Ket qua phan loai (chua tinh "da xac nhan LAN").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UrlClass {
    /// `https://...`: duoc ma hoa.
    Https,
    /// `http://` toi chinh may nay: dung chuoi `localhost`, 127.0.0.0/8 hoac `::1` (IP da phan tich thanh so).
    Loopback,
    /// `http://` toi mang noi bo: chi gui khi nguoi dung da xac nhan "khong ma hoa" cho DUNG dia chi nay.
    LanNeedsConfirm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UrlError {
    /// Khong phai URL http(s) hop le, co thong tin dang nhap, query, fragment, hoac IPv4 viet khong chuan.
    Invalid,
    /// `http://` toi may khong phai may nay hay mang noi bo.
    Insecure,
}

/// Cac quy tac khac nhau giua hai noi goi. Mac dinh cua moi noi goi la hang `ASK` va `SYNC`.
#[derive(Debug, Clone, Copy)]
pub struct UrlRules {
    /// Tu choi IPv4 viet khong chuan (`127.1`, `2130706433`, `0x7f000001`, `127.0.0.01`) o MOI giao thuc.
    /// Tat thi chi kiem khi `http` (hanh vi cua dong bo truoc ADR-25).
    pub strict_numeric_host: bool,
    /// `*.local` la mang noi bo.
    pub dot_local_is_lan: bool,
    /// `fc00::/7` (IPv6 ULA) la mang noi bo.
    pub ula_is_lan: bool,
    /// `169.254.0.0/16` la mang noi bo.
    pub link_local_is_lan: bool,
}

impl UrlRules {
    /// Hoi AI Javis: LAN = 10/8, 172.16/12, 192.168/16, fc00::/7. Khong `.local`, khong link-local.
    pub const ASK: UrlRules = UrlRules {
        strict_numeric_host: true,
        dot_local_is_lan: false,
        ula_is_lan: true,
        link_local_is_lan: false,
    };
    /// Dong bo Javis (khong doi hanh vi ngoai F-1): 10/8, 172.16/12, 192.168/16, 169.254/16 va `*.local`; khong ULA.
    pub const SYNC: UrlRules = UrlRules {
        strict_numeric_host: false,
        dot_local_is_lan: true,
        ula_is_lan: false,
        link_local_is_lan: true,
    };
}

/// Phan may chu nhu nguoi dung go (truoc khi crate `url` chuan hoa), de bat IPv4 viet khong chuan.
fn raw_host(input: &str) -> Option<&str> {
    let rest = &input[input.find("://")? + 3..];
    let auth = rest.split(['/', '\\', '?', '#']).next()?;
    Some(auth.rsplit_once(':').map_or(auth, |(h, _)| h))
}

fn host_flags(host: &Host<&str>, rules: &UrlRules) -> (bool, bool) {
    match host {
        Host::Ipv4(a) => (
            a.is_loopback(),
            a.is_private() || (rules.link_local_is_lan && a.is_link_local()),
        ),
        Host::Ipv6(a) => (
            a.is_loopback(),
            rules.ula_is_lan && (a.segments()[0] & 0xfe00) == 0xfc00,
        ),
        Host::Domain(d) => {
            let d = d.to_ascii_lowercase();
            (
                d == "localhost",
                rules.dot_local_is_lan && d.ends_with(".local"),
            )
        }
    }
}

/// Phan loai dia chi goc. Tra loi KHONG phu thuoc vao mang (khong phan giai ten).
pub fn classify_base_url(input: &str, rules: &UrlRules) -> Result<UrlClass, UrlError> {
    let input = input.trim();
    let u = Url::parse(input).map_err(|_| UrlError::Invalid)?;
    let host = u.host().ok_or(UrlError::Invalid)?;
    if !u.username().is_empty()
        || u.password().is_some()
        || u.query().is_some()
        || u.fragment().is_some()
    {
        return Err(UrlError::Invalid);
    }
    let scheme = u.scheme();
    if scheme != "https" && scheme != "http" {
        return Err(UrlError::Invalid);
    }
    if let Host::Ipv4(a) = &host {
        // `url` doi `0x7f.1` thanh 127.0.0.1; dang viet khuat khong duoc chap nhan.
        let check = rules.strict_numeric_host || scheme == "http";
        if check && raw_host(input) != Some(a.to_string().as_str()) {
            return Err(if scheme == "http" && !rules.strict_numeric_host {
                UrlError::Insecure
            } else {
                UrlError::Invalid
            });
        }
    }
    if scheme == "https" {
        return Ok(UrlClass::Https);
    }
    let (loopback, lan) = host_flags(&host, rules);
    if loopback {
        Ok(UrlClass::Loopback)
    } else if lan {
        Ok(UrlClass::LanNeedsConfirm)
    } else {
        Err(UrlError::Insecure)
    }
}

/// Dia chi da chuan hoa de ghep duong (khong gach cheo cuoi). Goi sau khi `classify_base_url` dat.
pub fn normalized_base(input: &str) -> Result<String, UrlError> {
    let u = Url::parse(input.trim()).map_err(|_| UrlError::Invalid)?;
    Ok(u.as_str().trim_end_matches('/').to_string())
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub type ClassResult = Result<UrlClass, UrlError>;

    /// Bang dung chung (A-11, AC-113.23): (dia chi, ket qua voi ASK, ket qua voi SYNC).
    /// Hai cot ket qua chi khac nhau o dong ghi ro ly do.
    pub const TABLE: &[(&str, ClassResult, ClassResult)] = &[
        // F-1: ten mien co tien to giong IP
        (
            "http://127.evil.com",
            Err(UrlError::Insecure),
            Err(UrlError::Insecure),
        ),
        (
            "http://127.0.0.1.evil.com",
            Err(UrlError::Insecure),
            Err(UrlError::Insecure),
        ),
        (
            "http://localhost.evil.com",
            Err(UrlError::Insecure),
            Err(UrlError::Insecure),
        ),
        (
            "http://10.evil.com",
            Err(UrlError::Insecure),
            Err(UrlError::Insecure),
        ),
        (
            "http://192.168.1.1.evil.com",
            Err(UrlError::Insecure),
            Err(UrlError::Insecure),
        ),
        // thong tin dang nhap, duong, fragment gia
        (
            "http://127.0.0.1@evil.com",
            Err(UrlError::Invalid),
            Err(UrlError::Invalid),
        ),
        (
            "http://evil.com/127.0.0.1",
            Err(UrlError::Insecure),
            Err(UrlError::Insecure),
        ),
        (
            "http://evil.com#127.0.0.1",
            Err(UrlError::Invalid),
            Err(UrlError::Invalid),
        ),
        (
            "http://user:pw@127.0.0.1:8080",
            Err(UrlError::Invalid),
            Err(UrlError::Invalid),
        ),
        (
            "http://127.0.0.1:8080?x=1",
            Err(UrlError::Invalid),
            Err(UrlError::Invalid),
        ),
        // IPv4 viet khong chuan
        (
            "http://127.1",
            Err(UrlError::Invalid),
            Err(UrlError::Insecure),
        ),
        (
            "http://2130706433",
            Err(UrlError::Invalid),
            Err(UrlError::Insecure),
        ),
        (
            "http://0x7f000001",
            Err(UrlError::Invalid),
            Err(UrlError::Insecure),
        ),
        (
            "http://017700000001",
            Err(UrlError::Invalid),
            Err(UrlError::Insecure),
        ),
        (
            "http://127.0.0.01",
            Err(UrlError::Invalid),
            Err(UrlError::Insecure),
        ),
        // https: ma hoa
        (
            "https://javis.example.com",
            Ok(UrlClass::Https),
            Ok(UrlClass::Https),
        ),
        (
            "https://127.0.0.1:8443",
            Ok(UrlClass::Https),
            Ok(UrlClass::Https),
        ),
        // loopback that
        (
            "http://127.0.0.1:8080",
            Ok(UrlClass::Loopback),
            Ok(UrlClass::Loopback),
        ),
        (
            "http://127.5.5.5",
            Ok(UrlClass::Loopback),
            Ok(UrlClass::Loopback),
        ),
        (
            "http://[::1]:8080",
            Ok(UrlClass::Loopback),
            Ok(UrlClass::Loopback),
        ),
        (
            "http://localhost:8080",
            Ok(UrlClass::Loopback),
            Ok(UrlClass::Loopback),
        ),
        (
            "http://LOCALHOST:8080",
            Ok(UrlClass::Loopback),
            Ok(UrlClass::Loopback),
        ),
        // `*.localhost` KHONG phai loopback (khac compat.rs cua BYOK)
        (
            "http://app.localhost",
            Err(UrlError::Insecure),
            Err(UrlError::Insecure),
        ),
        // LAN
        (
            "http://192.168.1.20:8080",
            Ok(UrlClass::LanNeedsConfirm),
            Ok(UrlClass::LanNeedsConfirm),
        ),
        (
            "http://10.0.0.5",
            Ok(UrlClass::LanNeedsConfirm),
            Ok(UrlClass::LanNeedsConfirm),
        ),
        (
            "http://172.16.0.1",
            Ok(UrlClass::LanNeedsConfirm),
            Ok(UrlClass::LanNeedsConfirm),
        ),
        (
            "http://172.31.255.254",
            Ok(UrlClass::LanNeedsConfirm),
            Ok(UrlClass::LanNeedsConfirm),
        ),
        (
            "http://172.32.0.1",
            Err(UrlError::Insecure),
            Err(UrlError::Insecure),
        ),
        // khac nhau co chu dich giua hai noi goi
        (
            "http://[fd00::1]:8080",
            Ok(UrlClass::LanNeedsConfirm),
            Err(UrlError::Insecure),
        ),
        (
            "http://javis.local",
            Err(UrlError::Insecure),
            Ok(UrlClass::LanNeedsConfirm),
        ),
        (
            "http://169.254.1.1",
            Err(UrlError::Insecure),
            Ok(UrlClass::LanNeedsConfirm),
        ),
        // giao thuc la
        (
            "ftp://127.0.0.1",
            Err(UrlError::Invalid),
            Err(UrlError::Invalid),
        ),
        (
            "javis.example.com",
            Err(UrlError::Invalid),
            Err(UrlError::Invalid),
        ),
        ("", Err(UrlError::Invalid), Err(UrlError::Invalid)),
    ];

    #[test]
    fn address_table_for_ask() {
        for (input, ask, _) in TABLE {
            assert_eq!(
                classify_base_url(input, &UrlRules::ASK),
                *ask,
                "ASK {input}"
            );
        }
    }

    #[test]
    fn address_table_for_sync() {
        for (input, _, sync) in TABLE {
            assert_eq!(
                classify_base_url(input, &UrlRules::SYNC),
                *sync,
                "SYNC {input}"
            );
        }
    }

    #[test]
    fn table_has_at_least_15_rows() {
        assert!(TABLE.len() >= 15);
    }

    #[test]
    fn normalized_base_drops_trailing_slash() {
        assert_eq!(
            normalized_base("http://127.0.0.1:8080/").unwrap(),
            "http://127.0.0.1:8080"
        );
        assert_eq!(
            normalized_base(" https://j.example.com ").unwrap(),
            "https://j.example.com"
        );
    }
}
