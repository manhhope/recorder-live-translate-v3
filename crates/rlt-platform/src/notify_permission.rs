//! Trang thai quyen thong bao he thong cho N-5 (spec-n5-phat-hien-cuoc-hop.md, US-N5-07).
//!
//! Ba trang thai that, khong gop "chua hoi" voi "da tu choi" (AC-N5-07.2). macOS doc `UNUserNotificationCenter` bang
//! `getNotificationSettings`; Windows khong co hop xin quyen cho app desktop, nen chi phan biet "dang chay voi quyen quan tri"
//! (khong gui duoc thong bao, AC-N5-07.6) voi cac truong hop con lai.
//!
//! TRANG THAI DO: phan anh xa ma trang thai co test. Cac loi goi he thong that CHUA do (worker khong co phien do hoa, app chua dong goi).
//! Co mot nghi van mo: plugin `tauri-plugin-notification` tren macOS gui bang duong khac `UNUserNotificationCenter`; neu hai duong
//! lech nhau thi trang thai o day co the khong phan anh dung viec thong bao co hien hay khong (xem docs/n5-bao-cao.md).

/// Trang thai quyen thong bao cua app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotifPermission {
    /// Chua hoi, hoac khong doc duoc (vd. chay khong dong goi o macOS): giao dien coi nhu "chua hoi", khong coi la da tu choi.
    Unknown,
    Denied,
    Granted,
    /// Windows: app chay voi quyen quan tri, he dieu hanh khong cho gui thong bao.
    Elevated,
}

impl NotifPermission {
    /// `UNAuthorizationStatus`: 0 notDetermined, 1 denied, 2 authorized, 3 provisional, 4 ephemeral. Gia tri la khong bao gio duoc coi la cho phep.
    pub fn from_un_status(raw: i64) -> Self {
        match raw {
            0 => NotifPermission::Unknown,
            2..=4 => NotifPermission::Granted,
            _ => NotifPermission::Denied,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            NotifPermission::Unknown => "unknown",
            NotifPermission::Denied => "denied",
            NotifPermission::Granted => "granted",
            NotifPermission::Elevated => "elevated",
        }
    }

    /// Co the gui thong bao he thong o trang thai nay khong.
    pub fn can_notify(self) -> bool {
        matches!(self, NotifPermission::Granted)
    }
}

/// Trang thai hien tai. Khong bao gio hien hop thoai he thong.
pub fn notification_permission() -> NotifPermission {
    imp::status()
}

/// Xin quyen (macOS: hop thoai he thong mot lan duy nhat; cac lan sau he thong khong hien lai). Cho toi da `wait` roi doc lai trang thai that.
pub fn request_notification_permission(wait: std::time::Duration) -> NotifPermission {
    imp::request(wait)
}

#[cfg(target_os = "macos")]
mod imp {
    use super::NotifPermission;
    use block2::RcBlock;
    use objc2::msg_send;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject, Bool};
    use std::sync::mpsc;
    use std::time::Duration;

    #[link(name = "UserNotifications", kind = "framework")]
    extern "C" {}

    /// `currentNotificationCenter` nem NSException khi tien trinh khong co bundle id (chay tran, khong dong goi): chan truoc.
    fn has_bundle_id() -> bool {
        let Some(cls) = AnyClass::get(c"NSBundle") else {
            return false;
        };
        // SAFETY: `mainBundle` va `bundleIdentifier` la API cong khai, tra ve doi tuong ObjC hoac nil.
        unsafe {
            let bundle: *mut AnyObject = msg_send![cls, mainBundle];
            if bundle.is_null() {
                return false;
            }
            let id: *mut AnyObject = msg_send![bundle, bundleIdentifier];
            !id.is_null()
        }
    }

    fn center() -> Option<Retained<AnyObject>> {
        if !has_bundle_id() {
            return None;
        }
        let cls = AnyClass::get(c"UNUserNotificationCenter")?;
        // SAFETY: phuong thuc lop khong tham so, tra ve doi tuong don le.
        unsafe { msg_send![cls, currentNotificationCenter] }
    }

    pub fn status() -> NotifPermission {
        let Some(c) = center() else {
            return NotifPermission::Unknown;
        };
        let (tx, rx) = mpsc::channel::<i64>();
        let block = RcBlock::new(move |settings: *mut AnyObject| {
            // SAFETY: `settings` la UNNotificationSettings* hop le trong thoi gian goi lai (hoac nil).
            let raw: isize = if settings.is_null() {
                -1
            } else {
                unsafe { msg_send![settings, authorizationStatus] }
            };
            let _ = tx.send(raw as i64);
        });
        // SAFETY: chu ky la (void(^)(UNNotificationSettings*)).
        unsafe {
            let _: () = msg_send![&*c, getNotificationSettingsWithCompletionHandler: &*block];
        }
        match rx.recv_timeout(Duration::from_secs(2)) {
            Ok(raw) => NotifPermission::from_un_status(raw),
            Err(_) => NotifPermission::Unknown,
        }
    }

    pub fn request(wait: Duration) -> NotifPermission {
        let Some(c) = center() else {
            return NotifPermission::Unknown;
        };
        if status() != NotifPermission::Unknown {
            return status();
        }
        let (tx, rx) = mpsc::channel::<bool>();
        let block = RcBlock::new(move |granted: Bool, _err: *mut AnyObject| {
            let _ = tx.send(granted.as_bool());
        });
        // UNAuthorizationOptionAlert = 1 << 2. Chi xin "hien thong bao": khong am thanh, khong huy hieu.
        let options: usize = 1 << 2;
        // SAFETY: chu ky la (UNAuthorizationOptions, void(^)(BOOL, NSError*)).
        unsafe {
            let _: () = msg_send![&*c, requestAuthorizationWithOptions: options, completionHandler: &*block];
        }
        let _ = rx.recv_timeout(wait);
        status()
    }
}

#[cfg(windows)]
mod imp {
    use super::NotifPermission;
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Security::{
        GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
    };
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    fn is_elevated() -> bool {
        // SAFETY: token mo roi dong ngay; bo dem la TOKEN_ELEVATION dung kich thuoc.
        unsafe {
            let mut token = HANDLE::default();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
                return false;
            }
            let mut elev = TOKEN_ELEVATION::default();
            let mut ret = 0u32;
            let ok = GetTokenInformation(
                token,
                TokenElevation,
                Some((&mut elev as *mut TOKEN_ELEVATION).cast()),
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut ret,
            )
            .is_ok();
            let _ = CloseHandle(token);
            ok && elev.TokenIsElevated != 0
        }
    }

    pub fn status() -> NotifPermission {
        if is_elevated() {
            NotifPermission::Elevated
        } else {
            NotifPermission::Granted
        }
    }

    pub fn request(_wait: std::time::Duration) -> NotifPermission {
        status()
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
mod imp {
    use super::NotifPermission;

    pub fn status() -> NotifPermission {
        NotifPermission::Granted
    }

    pub fn request(_wait: std::time::Duration) -> NotifPermission {
        NotifPermission::Granted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_status_maps_to_three_real_states() {
        assert_eq!(NotifPermission::from_un_status(0), NotifPermission::Unknown);
        assert_eq!(NotifPermission::from_un_status(1), NotifPermission::Denied);
        for ok in [2, 3, 4] {
            assert_eq!(
                NotifPermission::from_un_status(ok),
                NotifPermission::Granted
            );
        }
        // Gia tri la hoac loi doc khong bao gio duoc coi la cho phep.
        for bad in [-1, 5, 99] {
            assert_eq!(
                NotifPermission::from_un_status(bad),
                NotifPermission::Denied
            );
        }
    }

    #[test]
    fn only_granted_can_notify() {
        assert!(NotifPermission::Granted.can_notify());
        for p in [
            NotifPermission::Unknown,
            NotifPermission::Denied,
            NotifPermission::Elevated,
        ] {
            assert!(!p.can_notify());
        }
        assert_eq!(NotifPermission::Unknown.as_str(), "unknown");
    }
}
