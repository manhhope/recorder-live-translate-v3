//! M5: bang khoa phan tich va cong thuc chenh lech N-1, N-7 (ADR-27 muc 24.4.1 va 24.4.4). Chi la so hoc thuan, khong
//! cham CSDL, nen kiem thu duoc bang so nguyen. Khong dung so thuc: phan tram tinh bang so nguyen "phan muoi" (tenths).
//!
//! Quy tac (24.4.4): `delta = v - r`; `pct = (v - r) / r * 100` lam tron 1 so le; mot ben thieu -> `na`; `r = 0, v > 0` -> `new`;
//! `r = 0, v = 0` -> 0 va `ok`; mau nho (tham chieu < 5, chi khoa dem nguoi) -> `small_sample`; `|pct| > 999` -> chan tran `capped`;
//! khoa ty le khong co `pct`, `delta` tinh bang diem phan tram.

use super::money::micro_to_usd;
use super::read::num_from_text;
use serde_json::Value;

/// Mau nho: tham chieu nho hon so nay thi khong tinh phan tram (hang o ma, giao dien doc tu phan hoi).
pub const SMALL_SAMPLE_MIN: i64 = 5;
/// |pct| > 999 bi chan tran (don vi phan muoi).
pub const PCT_CAP_TENTHS: i64 = 9_990;
/// Mau so ty le: 10.000 = 100% (diem co so).
pub const BP: i64 = 10_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Unit {
    Count,
    Ratio,
    Seconds,
    MicroUsd,
}

impl Unit {
    pub fn name(self) -> &'static str {
        match self {
            Unit::Count => "count",
            Unit::Ratio => "ratio",
            Unit::Seconds => "seconds",
            Unit::MicroUsd => "micro_usd",
        }
    }
}

/// Mot khoa phan tich (bang 24.4.1).
pub struct KeyDef {
    pub key: &'static str,
    pub unit: Unit,
    /// `up_good`, `up_bad`, `neutral`, `caution`: giao dien chi anh xa ra mau.
    pub polarity: &'static str,
    /// Chi la khoa dem nguoi (hoac trung vi): ap luat mau nho.
    pub small: bool,
    /// Khoa chup tuc thoi: so voi so chup cuoi ngay tham chieu, khong cat gio.
    pub instant: bool,
}

const fn k(key: &'static str, unit: Unit, polarity: &'static str, small: bool, instant: bool) -> KeyDef {
    KeyDef { key, unit, polarity, small, instant }
}

pub const KEYS: [KeyDef; 18] = [
    k("accounts_total", Unit::Count, "up_good", true, true),
    k("accounts_registered", Unit::Count, "up_good", true, true),
    k("accounts_pending", Unit::Count, "neutral", true, true),
    k("dau", Unit::Count, "up_good", true, false),
    k("wau", Unit::Count, "up_good", true, false),
    k("mau", Unit::Count, "up_good", true, false),
    k("accounts_new", Unit::Count, "up_good", true, false),
    k("stickiness", Unit::Ratio, "up_good", false, false),
    k("leases_active", Unit::Count, "neutral", false, true),
    k("peak_concurrent", Unit::Count, "caution", false, false),
    k("accounts_locked", Unit::Count, "up_bad", true, true),
    k("accounts_deleted", Unit::Count, "up_bad", true, true),
    k("leases_started", Unit::Count, "neutral", false, false),
    k("leases_qual", Unit::Count, "up_good", false, false),
    k("seconds_eff", Unit::Seconds, "caution", false, false),
    k("adj_manual_seconds", Unit::Seconds, "neutral", false, false),
    k("session_median_seconds", Unit::Seconds, "neutral", true, false),
    k("cost_micro_usd", Unit::MicroUsd, "up_bad", false, false),
];

/// Khoa mac dinh cua R100: tat ca tru trung vi phien.
pub fn default_keys() -> Vec<&'static KeyDef> {
    KEYS.iter().filter(|d| d.key != "session_median_seconds").collect()
}

pub fn key_def(name: &str) -> Option<&'static KeyDef> {
    KEYS.iter().find(|d| d.key == name)
}

/// Ket qua so sanh hai gia tri.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cmp {
    pub delta: Option<i64>,
    /// Phan tram, don vi phan muoi (123 = 12.3%).
    pub pct: Option<i64>,
    pub state: &'static str,
}

/// Chia nguyen lam tron nua ra xa 0 (`den > 0`).
pub fn round_div(num: i128, den: i128) -> i128 {
    debug_assert!(den > 0);
    let q = (2 * num.abs() + den) / (2 * den);
    if num < 0 {
        -q
    } else {
        q
    }
}

/// Phan tram cua (v - r) tren |r| theo phan muoi, kem trang thai (chua xet mau nho). `r = 0` xu ly rieng.
pub fn pct_core(v: i128, r: i128) -> (Option<i64>, &'static str) {
    if r == 0 {
        return if v == 0 { (Some(0), "ok") } else { (None, "new") };
    }
    let t = round_div((v - r) * 1000, r.abs());
    if t > PCT_CAP_TENTHS as i128 {
        (Some(PCT_CAP_TENTHS), "capped")
    } else if t < -(PCT_CAP_TENTHS as i128) {
        (Some(-PCT_CAP_TENTHS), "capped")
    } else {
        (Some(t as i64), "ok")
    }
}

/// So sanh khoa dem/giay/tien: `small` = ap luat mau nho len THAM CHIEU.
pub fn compare(v: Option<i64>, r: Option<i64>, small: bool) -> Cmp {
    let (Some(v), Some(r)) = (v, r) else {
        return Cmp { delta: None, pct: None, state: "na" };
    };
    let delta = Some(v - r);
    if small && r != 0 && r.abs() < SMALL_SAMPLE_MIN {
        return Cmp { delta, pct: None, state: "small_sample" };
    }
    let (pct, state) = pct_core(v as i128, r as i128);
    Cmp { delta, pct, state }
}

/// So sanh khoa ty le (diem co so): khong co phan tram, `delta` la diem co so (chia 100 ra diem phan tram).
pub fn compare_ratio(v: Option<i64>, r: Option<i64>) -> Cmp {
    match (v, r) {
        (Some(v), Some(r)) => Cmp { delta: Some(v - r), pct: None, state: "na" },
        _ => Cmp { delta: None, pct: None, state: "na" },
    }
}

/// So thap phan tu so nguyen da nhan `10^digits`: `(-125, 1)` -> `-12.5`.
pub fn dec(n: i64, digits: u32) -> Value {
    let scale = 10_u64.pow(digits);
    let abs = n.unsigned_abs();
    let sign = if n < 0 { "-" } else { "" };
    num_from_text(&format!("{sign}{}.{:0w$}", abs / scale, abs % scale, w = digits as usize))
}

/// Phan tram phan muoi -> so JSON (hoac null).
pub fn pct_json(p: Option<i64>) -> Value {
    p.map(|t| dec(t, 1)).unwrap_or(Value::Null)
}

/// Gia tri diem co so -> ty le 4 so le (3000 -> 0.3).
pub fn ratio_json(bp: Option<i64>) -> Value {
    bp.map(|b| dec(b, 4)).unwrap_or(Value::Null)
}

/// Chenh lech diem co so -> diem phan tram 2 so le (150 -> 1.5).
pub fn pp_json(bp: Option<i64>) -> Value {
    bp.map(|b| dec(b, 2)).unwrap_or(Value::Null)
}

/// Ty le dau/mau theo diem co so; `None` khi mau so thieu hoac 0.
pub fn stickiness_bp(dau: Option<i64>, mau: Option<i64>) -> Option<i64> {
    match (dau, mau) {
        (Some(d), Some(m)) if m > 0 => Some(round_div(d as i128 * BP as i128, m as i128) as i64),
        _ => None,
    }
}

/// So nguyen gia tri khoa (don vi goc) -> JSON dung don vi hien thi (tien chi qua `money`, o phan tien khong dung ham nay).
pub fn value_json(unit: Unit, v: Option<i64>) -> Value {
    match (unit, v) {
        (_, None) => Value::Null,
        (Unit::Ratio, Some(b)) => ratio_json(Some(b)),
        (_, Some(n)) => Value::from(n),
    }
}

/// So tien micro -> `{"low_micro_usd", "high_micro_usd"}`; thieu mot can thi null ca khoi.
pub fn range_json(low: Option<i64>, high: Option<i64>) -> Value {
    match (low, high) {
        (Some(l), Some(h)) => serde_json::json!({"low_micro_usd": l, "high_micro_usd": h}),
        _ => Value::Null,
    }
}

/// Dung cho nhat ky/thong bao: micro -> chuoi USD qua `money`.
pub fn usd_text(micro: i64) -> String {
    micro_to_usd(micro)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cong_thuc_co_ban_va_lam_tron_mot_so_le() {
        // 5 -> 4: +25.0%; 5 -> 3: +66.7%
        assert_eq!(compare(Some(5), Some(4), false), Cmp { delta: Some(1), pct: Some(250), state: "ok" });
        assert_eq!(compare(Some(5), Some(3), false), Cmp { delta: Some(2), pct: Some(667), state: "ok" });
        // giam
        assert_eq!(compare(Some(3), Some(4), false), Cmp { delta: Some(-1), pct: Some(-250), state: "ok" });
        // lam tron nua ra xa 0: 1/8 = 12.5% -> 125 phan muoi; 1/16 = 6.25% -> 63
        assert_eq!(compare(Some(9), Some(8), false).pct, Some(125));
        assert_eq!(compare(Some(17), Some(16), false).pct, Some(63));
        assert_eq!(compare(Some(15), Some(16), false).pct, Some(-63));
    }

    #[test]
    fn tham_chieu_bang_khong_la_moi_hoac_khong_doi() {
        let c = compare(Some(3), Some(0), false);
        assert_eq!((c.delta, c.pct, c.state), (Some(3), None, "new"));
        let c = compare(Some(0), Some(0), false);
        assert_eq!((c.delta, c.pct, c.state), (Some(0), Some(0), "ok"));
        // r = 0 thang luat mau nho
        assert_eq!(compare(Some(2), Some(0), true).state, "new");
        // v = 0, r > 0: giam het
        assert_eq!(compare(Some(0), Some(8), false), Cmp { delta: Some(-8), pct: Some(-1000), state: "ok" });
    }

    #[test]
    fn thieu_du_lieu_la_na_khong_phai_khong() {
        for (v, r) in [(None, Some(1)), (Some(1), None), (None, None)] {
            let c = compare(v, r, false);
            assert_eq!((c.delta, c.pct, c.state), (None, None, "na"));
        }
    }

    #[test]
    fn mau_nho_chi_ap_len_tham_chieu_khac_khong() {
        let c = compare(Some(9), Some(4), true);
        assert_eq!((c.delta, c.pct, c.state), (Some(5), None, "small_sample"));
        assert_eq!(compare(Some(9), Some(5), true).state, "ok");
        assert_eq!(compare(Some(9), Some(4), false).state, "ok", "khoa khong phai dem nguoi khong ap mau nho");
    }

    #[test]
    fn chan_tran_999_phan_tram() {
        let c = compare(Some(100_000), Some(10), false);
        assert_eq!((c.pct, c.state), (Some(9_990), "capped"));
        let c = compare(Some(-100_000), Some(10), false);
        assert_eq!((c.pct, c.state), (Some(-9_990), "capped"));
        // vua du 999.0% thi van la ok
        let c = compare(Some(10_990), Some(1_000), false);
        assert_eq!((c.pct, c.state), (Some(9_990), "ok"));
    }

    #[test]
    fn khoa_ty_le_khong_co_phan_tram_va_delta_la_diem() {
        let (v, r) = (stickiness_bp(Some(3), Some(10)), stickiness_bp(Some(1), Some(10)));
        assert_eq!((v, r), (Some(3_000), Some(1_000)));
        let c = compare_ratio(v, r);
        assert_eq!((c.delta, c.pct, c.state), (Some(2_000), None, "na"));
        assert_eq!(pp_json(c.delta).as_f64(), Some(20.0));
        assert_eq!(ratio_json(v).as_f64(), Some(0.3));
        assert_eq!(stickiness_bp(Some(3), Some(0)), None);
        assert_eq!(stickiness_bp(None, Some(3)), None);
    }

    #[test]
    fn dinh_dang_so_thap_phan_khong_qua_so_thuc() {
        assert_eq!(dec(-125, 1).as_f64(), Some(-12.5));
        assert_eq!(dec(5, 1).as_f64(), Some(0.5));
        assert_eq!(dec(-5, 1).as_f64(), Some(-0.5));
        assert_eq!(pct_json(None), Value::Null);
    }

    #[test]
    fn bang_khoa_khop_adr() {
        assert_eq!(KEYS.len(), 18);
        assert_eq!(default_keys().len(), 17);
        assert!(default_keys().iter().all(|d| d.key != "session_median_seconds"));
        assert_eq!(key_def("cost_micro_usd").unwrap().polarity, "up_bad");
        assert_eq!(key_def("accounts_pending").unwrap().polarity, "neutral");
        assert!(key_def("leases_active").unwrap().instant);
        assert!(key_def("revenue").is_none(), "khong khoa doanh thu nao trong R100");
    }
}
