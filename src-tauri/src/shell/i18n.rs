//! Chuỗi giao diện phía Rust (hộp thoại Thoát, khay hệ thống, thông báo). Nguồn duy nhất là ba file
//! locale của frontend (`src/locales/{en,vi,pt-PT}.json`), nhúng lúc biên dịch: không có chuỗi cứng trong Rust.

use std::collections::HashMap;
use std::sync::OnceLock;

const EN: &str = include_str!("../../../src/locales/en.json");
const VI: &str = include_str!("../../../src/locales/vi.json");
const PT_PT: &str = include_str!("../../../src/locales/pt-PT.json");

pub const DEFAULT_LOCALE: &str = "pt-PT";

/// Mọi khóa mà mã Rust dùng. Test bảo đảm cả ba locale đều có.
#[cfg(test)]
pub const KEYS: &[&str] = &[
    "shell.tray.open",
    "shell.tray.quit",
    "shell.tray.subtitle",
    "shell.tray.capture",
    "shell.tray.recording",
    "shell.tray.idle",
    "shell.tray.stop",
    "shell.quit.title",
    "shell.quit.body",
    "shell.quit.confirm",
    "shell.quit.cancel",
    "shell.deeplink.unsupported",
    "shell.shortcut.err.invalid",
    "shell.shortcut.err.conflict.app",
    "shell.shortcut.err.unavailable",
    "shell.shortcut.err.unknown",
    "shell.shortcut.err.modifiers",
    "shell.tray.askai",
    "shell.power.err",
    "cap.err.nopermission",
    "cap.err.nomonitor",
    "cap.err.empty",
    "cap.err.toosmall",
    "cap.err.allblack",
    "cap.err.limitreached",
    "cap.err.unknown",
    "meet.notif.title",
    "meet.notif.body",
    "meet.tray.tip",
    "meet.tray.start",
    "meet.tray.toggle",
    "guard.notif.title",
    "guard.notif.body",
    "guard.tray.attention",
    "guard.end.notif",
    "guard.prompt.title",
];

type Table = HashMap<String, String>;

/// (en, vi, pt-PT)
fn tables() -> &'static (Table, Table, Table) {
    static T: OnceLock<(Table, Table, Table)> = OnceLock::new();
    T.get_or_init(|| {
        let p = |s: &str| serde_json::from_str::<Table>(s).expect("locale JSON hop le");
        (p(EN), p(VI), p(PT_PT))
    })
}

/// Tra khóa theo locale; thiếu thì rơi về English, thiếu nữa thì trả chính khóa (không bao giờ panic).
/// `en*` và `vi*` chọn đúng bảng của mình; mọi giá trị khác (kể cả lạ) về pt-PT như trước.
pub fn t(locale: &str, key: &str) -> String {
    let (en, vi, pt) = tables();
    let l = locale.to_ascii_lowercase();
    let primary = if l == "en" || l.starts_with("en-") {
        en
    } else if l == "vi" || l.starts_with("vi-") {
        vi
    } else {
        pt
    };
    primary
        .get(key)
        .or_else(|| en.get(key))
        .cloned()
        .unwrap_or_else(|| key.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_rust_key_exists_in_all_locales() {
        let (en, vi, pt) = tables();
        for k in KEYS {
            assert!(en.contains_key(*k), "en thieu {k}");
            assert!(vi.contains_key(*k), "vi thieu {k}");
            assert!(pt.contains_key(*k), "pt-PT thieu {k}");
            assert!(!en[*k].is_empty() && !vi[*k].is_empty() && !pt[*k].is_empty());
        }
    }

    #[test]
    fn locales_differ_and_fallback_works() {
        assert_ne!(t("en", "shell.quit.title"), t("pt-PT", "shell.quit.title"));
        assert_ne!(t("vi", "shell.quit.title"), t("en", "shell.quit.title"));
        assert_ne!(t("vi", "shell.quit.title"), t("pt-PT", "shell.quit.title"));
        assert_eq!(t("vi-VN", "shell.quit.title"), t("vi", "shell.quit.title"));
        assert_eq!(t("xx", "shell.quit.title"), t("pt-PT", "shell.quit.title"));
        assert_eq!(t("en", "khong.ton.tai"), "khong.ton.tai");
    }
}
