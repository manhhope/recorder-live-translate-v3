//! N-5 G1: doc tin hieu "co cuoc hop dang dien ra" tu he dieu hanh (spec-n5-phat-hien-cuoc-hop.md, muc 5, US-N5-02).
//!
//! Chi doc TEN TIEN TRINH / bundle id va trang thai am thanh; khong doc tieu de cua so, noi dung man hinh hay luong am thanh
//! (AC-N5-08.1). Ten khong khop `is_meeting` bi bo ngay tai day, khong bao gio roi khoi ham nay.
//!
//! TRANG THAI DO: ca hai nen tang CHUA do tren may that voi Zoom/Teams that (X1, X2 trong spec). Windows chi duoc kiem bien dich.
//! Logic quyet dinh (nguong, tran, im lang) nam o `rlt_features::meeting` va test bang tin hieu gia.

/// Ket qua mot lan doc, da loc theo danh sach cho phep.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct RawSignal {
    /// Tien trinh khop danh sach cho phep dang chay (macOS: bundle id; Windows: de trong vi ten chi lay tu phien am thanh).
    pub running: Vec<String>,
    /// Tien trinh khop danh sach cho phep co phien am thanh dang hoat dong (Windows).
    pub audio: Vec<String>,
    /// Thiet bi vao mac dinh dang duoc dung boi mot tien trinh nao do (macOS). `None` neu nen tang khong do kieu nay.
    pub input_in_use: Option<bool>,
}

/// Loi doc tin hieu. Bo phat hien tam dung 5 phut khi gap loi (NF-7), khong bao gio lam app sap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignalError(pub String);

impl std::fmt::Display for SignalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Doc tin hieu hien tai. `is_meeting(ten)` cho biet ten co nam trong danh sach cho phep khong.
pub fn read(is_meeting: &dyn Fn(&str) -> bool) -> Result<RawSignal, SignalError> {
    imp::read(is_meeting)
}

#[cfg(target_os = "macos")]
mod imp {
    use super::{RawSignal, SignalError};
    use objc2::msg_send;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2_foundation::NSString;
    use std::ffi::c_void;

    #[link(name = "CoreAudio", kind = "framework")]
    extern "C" {
        fn AudioObjectGetPropertyData(
            object: u32,
            address: *const Address,
            qualifier_size: u32,
            qualifier: *const c_void,
            size: *mut u32,
            data: *mut c_void,
        ) -> i32;
    }

    #[link(name = "AppKit", kind = "framework")]
    extern "C" {}

    #[repr(C)]
    struct Address {
        selector: u32,
        scope: u32,
        element: u32,
    }

    const SYSTEM_OBJECT: u32 = 1; // kAudioObjectSystemObject
    const SCOPE_GLOBAL: u32 = u32::from_be_bytes(*b"glob");
    const DEFAULT_INPUT_DEVICE: u32 = u32::from_be_bytes(*b"dIn "); // kAudioHardwarePropertyDefaultInputDevice
    const IS_RUNNING_SOMEWHERE: u32 = u32::from_be_bytes(*b"gone"); // kAudioDevicePropertyDeviceIsRunningSomewhere

    fn get_u32(object: u32, selector: u32) -> Result<u32, SignalError> {
        let addr = Address {
            selector,
            scope: SCOPE_GLOBAL,
            element: 0,
        };
        let mut value: u32 = 0;
        let mut size = std::mem::size_of::<u32>() as u32;
        // SAFETY: `addr`, `value` va `size` song trong ham; kich thuoc khop kieu u32 ma CoreAudio tra cho hai thuoc tinh nay.
        let status = unsafe {
            AudioObjectGetPropertyData(
                object,
                &addr,
                0,
                std::ptr::null(),
                &mut size,
                (&mut value as *mut u32).cast(),
            )
        };
        if status == 0 {
            Ok(value)
        } else {
            Err(SignalError(format!("CoreAudio status {status}")))
        }
    }

    fn input_in_use() -> Result<bool, SignalError> {
        let device = get_u32(SYSTEM_OBJECT, DEFAULT_INPUT_DEVICE)?;
        if device == 0 {
            return Ok(false); // khong co thiet bi vao
        }
        Ok(get_u32(device, IS_RUNNING_SOMEWHERE)? != 0)
    }

    fn running_bundle_ids(is_meeting: &dyn Fn(&str) -> bool) -> Result<Vec<String>, SignalError> {
        let cls =
            AnyClass::get(c"NSWorkspace").ok_or_else(|| SignalError("NSWorkspace thieu".into()))?;
        // SAFETY: cac selector deu la API cong khai cua AppKit, tra ve doi tuong ObjC hop le hoac nil.
        unsafe {
            let ws: Option<Retained<AnyObject>> = msg_send![cls, sharedWorkspace];
            let ws = ws.ok_or_else(|| SignalError("sharedWorkspace nil".into()))?;
            let apps: Option<Retained<AnyObject>> = msg_send![&*ws, runningApplications];
            let apps = apps.ok_or_else(|| SignalError("runningApplications nil".into()))?;
            let n: usize = msg_send![&*apps, count];
            let mut out = Vec::new();
            for i in 0..n {
                let app: Option<Retained<AnyObject>> = msg_send![&*apps, objectAtIndex: i];
                let Some(app) = app else { continue };
                let bid: Option<Retained<NSString>> = msg_send![&*app, bundleIdentifier];
                if let Some(bid) = bid {
                    let s = bid.to_string();
                    if is_meeting(&s) {
                        out.push(s);
                    }
                }
            }
            Ok(out)
        }
    }

    pub fn read(is_meeting: &dyn Fn(&str) -> bool) -> Result<RawSignal, SignalError> {
        let in_use = input_in_use()?;
        // Chi liet ke tien trinh khi thiet bi vao dang dung: tranh cong viec thua moi 2 giay.
        let running = if in_use {
            running_bundle_ids(is_meeting)?
        } else {
            Vec::new()
        };
        Ok(RawSignal {
            running,
            audio: Vec::new(),
            input_in_use: Some(in_use),
        })
    }
}

#[cfg(windows)]
mod imp {
    use super::{RawSignal, SignalError};
    use windows::core::{Interface, PWSTR};
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::Media::Audio::{
        eCapture, eConsole, eRender, AudioSessionStateActive, EDataFlow, IAudioSessionControl2,
        IAudioSessionManager2, IMMDeviceEnumerator, MMDeviceEnumerator,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED,
    };
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };

    fn err(what: &str, e: windows::core::Error) -> SignalError {
        SignalError(format!("{what}: {e}"))
    }

    fn process_image(pid: u32) -> Option<String> {
        // SAFETY: handle mo roi dong ngay; bo dem 1024 u16 va `size` khop nhau.
        unsafe {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
            let mut buf = [0u16; 1024];
            let mut size = buf.len() as u32;
            let r = QueryFullProcessImageNameW(
                h,
                PROCESS_NAME_WIN32,
                PWSTR(buf.as_mut_ptr()),
                &mut size,
            );
            let _ = CloseHandle(h);
            r.ok()?;
            Some(String::from_utf16_lossy(&buf[..size as usize]))
        }
    }

    fn active_processes(
        flow: EDataFlow,
        is_meeting: &dyn Fn(&str) -> bool,
        out: &mut Vec<String>,
    ) -> Result<(), SignalError> {
        // SAFETY: goi COM tren luong da khoi tao COM; moi giao dien tra ve duoc windows crate giai phong khi het pham vi.
        unsafe {
            let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .map_err(|e| err("MMDeviceEnumerator", e))?;
            let dev = match en.GetDefaultAudioEndpoint(flow, eConsole) {
                Ok(d) => d,
                Err(_) => return Ok(()), // khong co thiet bi o huong nay: khong phai loi
            };
            let mgr: IAudioSessionManager2 = dev
                .Activate(CLSCTX_ALL, None)
                .map_err(|e| err("IAudioSessionManager2", e))?;
            let sessions = mgr
                .GetSessionEnumerator()
                .map_err(|e| err("GetSessionEnumerator", e))?;
            let n = sessions.GetCount().map_err(|e| err("GetCount", e))?;
            for i in 0..n {
                let Ok(ctl) = sessions.GetSession(i) else {
                    continue;
                };
                if ctl
                    .GetState()
                    .map(|s| s != AudioSessionStateActive)
                    .unwrap_or(true)
                {
                    continue;
                }
                let Ok(ctl2) = ctl.cast::<IAudioSessionControl2>() else {
                    continue;
                };
                let Ok(pid) = ctl2.GetProcessId() else {
                    continue;
                };
                if pid == 0 {
                    continue; // phien he thong
                }
                if let Some(img) = process_image(pid) {
                    if is_meeting(&img) {
                        out.push(img);
                    }
                }
            }
        }
        Ok(())
    }

    pub fn read(is_meeting: &dyn Fn(&str) -> bool) -> Result<RawSignal, SignalError> {
        // SAFETY: khoi tao COM tren luong goi; neu luong da khoi tao kieu khac thi bo qua ket qua (van dung duoc).
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        let mut audio = Vec::new();
        active_processes(eRender, is_meeting, &mut audio)?;
        active_processes(eCapture, is_meeting, &mut audio)?;
        audio.sort();
        audio.dedup();
        Ok(RawSignal {
            running: Vec::new(),
            audio,
            input_in_use: None,
        })
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
mod imp {
    use super::{RawSignal, SignalError};

    pub fn read(_is_meeting: &dyn Fn(&str) -> bool) -> Result<RawSignal, SignalError> {
        Err(SignalError(
            "nen tang chua ho tro phat hien cuoc hop".into(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_leaves_the_module_when_the_filter_rejects_everything() {
        // AC-N5-08.1: ten tien trinh ngoai danh sach cho phep khong bao gio duoc tra ve. Loi he thong (vd. may khong co thiet bi am thanh) chap nhan duoc.
        if let Ok(sig) = read(&|_| false) {
            assert!(sig.running.is_empty());
            assert!(sig.audio.is_empty());
        }
    }
}
