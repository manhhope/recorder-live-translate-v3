//! Tien cua dashboard: DB va API v2 la so nguyen micro-USD, API v1 la so thap phan USD toi da 6 chu so le (ADR-27 25.4).
//! Day la NOI DUY NHAT doi `micro` va `usd`: khong co phep `* 1_000_000` hay `/ 1_000_000` o noi khac trong `src/admin/`
//! (test `khong_co_phep_doi_tien_ngoai_module_money` quet ma nguon). Doi bang so hoc nguyen, khong dung so thuc nhi phan.

/// 1 USD = 1.000.000 micro-USD.
const MICRO_PER_USD: i64 = 1_000_000;
/// So chu so le toi da cua USD.
const MAX_DECIMALS: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoneyError {
    /// Rong, co dau, co chu, so mu (`1e3`), nhieu dau cham, hoac dau/cuoi la dau cham.
    Malformed,
    /// Hon 6 chu so thap phan: tu choi, khong lam tron.
    TooManyDecimals,
    /// Vuot khoang cua i64 micro.
    OutOfRange,
}

/// micro -> chuoi USD thap phan chinh xac, bo so 0 thua o cuoi phan le (`450000` -> `"0.45"`, `3000000` -> `"3"`).
/// Am duoc chap nhan (khoan dieu chinh co dau).
pub fn micro_to_usd(micro: i64) -> String {
    let neg = micro < 0;
    let abs = micro.unsigned_abs();
    let whole = abs / MICRO_PER_USD as u64;
    let frac = abs % MICRO_PER_USD as u64;
    let mut out = String::new();
    if neg {
        out.push('-');
    }
    out.push_str(&whole.to_string());
    if frac != 0 {
        let f = format!("{frac:0width$}", width = MAX_DECIMALS);
        out.push('.');
        out.push_str(f.trim_end_matches('0'));
    }
    out
}

/// Chuoi USD khong dau -> micro. Chi nhan `digits` hoac `digits.digits`; tu choi am, so mu, rong, qua 6 chu so le.
pub fn usd_to_micro(s: &str) -> Result<i64, MoneyError> {
    let (whole, frac) = match s.split_once('.') {
        Some((w, f)) => (w, f),
        None => (s, ""),
    };
    let digits = |x: &str| x.bytes().all(|b| b.is_ascii_digit());
    if whole.is_empty() || !digits(whole) || !digits(frac) || (s.contains('.') && frac.is_empty()) {
        return Err(MoneyError::Malformed);
    }
    if frac.len() > MAX_DECIMALS {
        return Err(MoneyError::TooManyDecimals);
    }
    let w: i64 = whole.parse().map_err(|_| MoneyError::OutOfRange)?;
    let mut f: i64 = 0;
    if !frac.is_empty() {
        f = frac.parse().map_err(|_| MoneyError::OutOfRange)?;
        for _ in frac.len()..MAX_DECIMALS {
            f *= 10;
        }
    }
    w.checked_mul(MICRO_PER_USD).and_then(|m| m.checked_add(f)).ok_or(MoneyError::OutOfRange)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vong_doi_usd_micro_usd() {
        for (usd, micro) in [("0", 0), ("0.000001", 1), ("0.45", 450_000), ("3", 3_000_000), ("10", 10_000_000), ("9999.999999", 9_999_999_999)] {
            assert_eq!(usd_to_micro(usd), Ok(micro), "{usd}");
            assert_eq!(micro_to_usd(micro), usd, "{micro}");
        }
        // vong nguoc micro -> usd -> micro cho vai gia tri bat ky
        for m in [0, 1, 999_999, 1_000_000, 1_000_001, 123_456_789, 9_007_199_254_740_991] {
            assert_eq!(usd_to_micro(&micro_to_usd(m)), Ok(m));
        }
    }

    #[test]
    fn tu_choi_dau_vao_sai() {
        assert_eq!(usd_to_micro("0.0000001"), Err(MoneyError::TooManyDecimals));
        for bad in ["-1", "+1", "1e3", "", ".", ".5", "3.", "1.2.3", " 1", "1 ", "abc", "0x10", "1,5", "1_0"] {
            assert_eq!(usd_to_micro(bad), Err(MoneyError::Malformed), "{bad:?}");
        }
        assert_eq!(usd_to_micro("99999999999999"), Err(MoneyError::OutOfRange));
    }

    #[test]
    fn micro_am_hien_thi_co_dau() {
        assert_eq!(micro_to_usd(-450_000), "-0.45");
        assert_eq!(micro_to_usd(i64::MIN), "-9223372036854.775808");
    }

    /// Quet ma nguon `src/admin/`: phep doi tien chi duoc o `money.rs`.
    #[test]
    fn khong_co_phep_doi_tien_ngoai_module_money() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/admin");
        let mut seen = 0;
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.extension().is_some_and(|x| x == "rs") && p.file_name().is_some_and(|n| n != "money.rs") {
                seen += 1;
                let text = std::fs::read_to_string(&p).unwrap();
                for (i, line) in text.lines().enumerate() {
                    let l = line.trim_start();
                    if l.starts_with("//") {
                        continue;
                    }
                    assert!(!l.contains("1_000_000") && !l.contains("1000000") && !l.contains("1e6"), "{}:{} doi tien ngoai money: {line}", p.display(), i + 1);
                }
            }
        }
        assert!(seen >= 3, "quet it nhat vai file");
    }
}
