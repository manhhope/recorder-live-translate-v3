//! Dung luong trong cua o dia chua du lieu app va bo canh dia day khi dang ghi.
//!
//! - `free_bytes(path)`: byte con trong cho NGUOI DUNG HIEN TAI (ton trong quota): unix `statvfs` (f_bavail * f_frsize),
//!   Windows `GetDiskFreeSpaceExW` (FreeBytesAvailableToCaller). Duong dan chua ton tai thi do o thu muc cha gan nhat con ton tai.
//! - Cac nguong dat MOT CHO O DAY. De xuat cua dev (chua duoc chu xac nhan, di cung quyet dinh D7): canh bao duoi 500 MB,
//!   tiep tuc duoc khi con >= 200 MB, tam dung khi con < 50 MB. 1 MB = 1 MiB (1_048_576 byte).
//! - `DiskGuard`: may trang thai thuan (khong I/O, khong dong ho) Ok -> Paused -> Resumable voi hysteresis giua
//!   `PAUSE_BELOW_BYTES` va `RESUME_AT_BYTES` de khong nhap nhay quanh mot muc. Ben goi cap so lieu do duoc (hoac gia lap khi test).

use std::path::Path;

pub const MIB: u64 = 1024 * 1024;
/// Duoi muc nay: giao dien canh bao "sap het cho".
pub const WARN_BELOW_BYTES: u64 = 500 * MIB;
/// Tu muc nay tro len moi cho tiep tuc sau khi da tam dung vi het cho.
pub const RESUME_AT_BYTES: u64 = 200 * MIB;
/// Duoi muc nay khi dang ghi: tu tam dung phien (khong dung, khong huy).
pub const PAUSE_BELOW_BYTES: u64 = 50 * MIB;

/// Chu ky tham do khi phien dang ghi.
pub const POLL_SECS: u64 = 5;

/// Phan tinh toan thuan: `blocks_avail * frag_size`, khong tran so.
pub fn bytes_from_blocks(blocks_avail: u64, frag_size: u64) -> u64 {
    blocks_avail.saturating_mul(frag_size)
}

/// Thu muc con ton tai gan nhat cua `p` (chinh `p` neu ton tai). None neu khong co ancestor nao.
fn nearest_existing(p: &Path) -> Option<&Path> {
    p.ancestors()
        .find(|a| !a.as_os_str().is_empty() && a.exists())
}

/// Byte con trong cho nguoi dung hien tai o o dia chua `path`. None neu khong do duoc.
pub fn free_bytes(path: &Path) -> Option<u64> {
    free_bytes_os(nearest_existing(path)?)
}

#[cfg(unix)]
fn free_bytes_os(p: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(p.as_os_str().as_bytes()).ok()?;
    // SAFETY: `c` ket thuc bang 0 va song hon loi goi; `st` la bo nho ghi duoc dung kich thuoc, chi doc sau khi rc == 0.
    let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::statvfs(c.as_ptr(), &mut st) };
    if rc != 0 {
        return None;
    }
    // Cac truong rong khac nhau theo he dieu hanh (u32 tren macOS, u64 tren Linux): doi ve u64.
    #[allow(clippy::unnecessary_cast)]
    Some(bytes_from_blocks(st.f_bavail as u64, st.f_frsize as u64))
}

#[cfg(windows)]
fn free_bytes_os(p: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetDiskFreeSpaceExW(
            directory: *const u16,
            free_to_caller: *mut u64,
            total: *mut u64,
            total_free: *mut u64,
        ) -> i32;
    }
    let wide: Vec<u16> = p
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut free: u64 = 0;
    // SAFETY: `wide` ket thuc bang 0 va song hon loi goi; con tro thu hai tro toi u64 hop le, hai con tro con lai cho phep NULL
    // theo tai lieu (khong can tong dung luong). Tra ve BOOL: 0 la that bai.
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut free,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    (ok != 0).then_some(free)
}

#[cfg(not(any(unix, windows)))]
fn free_bytes_os(_p: &Path) -> Option<u64> {
    None
}

// ---------------------------------------------------------------- may trang thai

/// Pha cua phien tu goc nhin cua bo canh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Khong co phien (hoac dang dung/dong).
    Idle,
    Recording,
    Paused,
}

/// Trang thai cua bo canh. `Paused`/`Resumable` chi dung khi chinh bo canh da tam dung phien.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardState {
    Ok,
    /// Da tu tam dung vi het cho, con thap hon `RESUME_AT_BYTES`.
    Paused,
    /// Da tu tam dung, nay co lai >= `RESUME_AT_BYTES`: nguoi dung bam Tiep tuc duoc.
    Resumable,
}

/// Viec ben goi can lam sau mot lan tham do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Goi `pause()` cua phien roi phat su kien `disk://paused`. Neu pause that bai thi goi `DiskGuard::reset`.
    Pause { free: u64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiskGuard {
    state: GuardState,
}

impl Default for DiskGuard {
    fn default() -> Self {
        Self::new()
    }
}

impl DiskGuard {
    pub const fn new() -> Self {
        Self {
            state: GuardState::Ok,
        }
    }

    pub fn state(&self) -> GuardState {
        self.state
    }

    /// Bo canh dang giu phien trong trang thai tam dung vi het cho.
    pub fn holds_pause(&self) -> bool {
        self.state != GuardState::Ok
    }

    /// Quay ve Ok (phien da tiep tuc, da ket thuc, hoac pause that bai).
    pub fn reset(&mut self) {
        self.state = GuardState::Ok;
    }

    /// Mot lan tham do. `free = None` (khong do duoc) khong doi trang thai. `write_failed` = vua gap loi ghi het cho
    /// (SQLITE_FULL...): coi nhu 0 byte con lai. Tra `Some(Action::Pause)` khi phai tam dung phien.
    pub fn observe(
        &mut self,
        phase: Phase,
        free: Option<u64>,
        write_failed: bool,
    ) -> Option<Action> {
        let free = if write_failed { Some(0) } else { free };
        match phase {
            Phase::Idle => {
                self.state = GuardState::Ok;
                None
            }
            Phase::Recording => {
                // Dang ghi ma bo canh tuong la dang tam dung: nguoi dung da tiep tuc, bat dau lai tu dau.
                self.state = GuardState::Ok;
                match free {
                    Some(f) if f < PAUSE_BELOW_BYTES => {
                        self.state = GuardState::Paused;
                        Some(Action::Pause { free: f })
                    }
                    _ => None,
                }
            }
            Phase::Paused => {
                if let Some(f) = free {
                    match self.state {
                        GuardState::Paused if f >= RESUME_AT_BYTES => {
                            self.state = GuardState::Resumable
                        }
                        GuardState::Resumable if f < RESUME_AT_BYTES => {
                            self.state = GuardState::Paused
                        }
                        _ => {}
                    }
                }
                None
            }
        }
    }
}

/// Co the tiep tuc phien khong: chi khi con trong >= `RESUME_AT_BYTES` (du ai tam dung: bo canh hay nguoi dung).
/// Khong do duoc (`None`) thi KHONG chan (khong nhot nguoi dung vi loi do).
pub fn resume_allowed(free: Option<u64>) -> bool {
    free.is_none_or(|f| f >= RESUME_AT_BYTES)
}

// ---------------------------------------------------------------- loi ghi do het cho

static WRITE_FAILED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Thong diep loi (SQLite, he dieu hanh) co phai la "het cho tren dia" khong: SQLITE_FULL ("database or disk is full"),
/// ENOSPC ("No space left on device", os error 28), ERROR_DISK_FULL ("There is not enough space on the disk", os error 112).
pub fn is_disk_full_text(msg: &str) -> bool {
    let m = msg.to_ascii_lowercase();
    m.contains("disk is full")
        || m.contains("no space left")
        || m.contains("not enough space on the disk")
        || m.contains("os error 28")
        || m.contains("os error 112")
}

/// Noi ghi bao "vua gap loi ghi do het cho". Bo canh se coi nhu 0 byte con lai o lan tham do ke tiep.
pub fn note_write_failed() {
    WRITE_FAILED.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// Lay va xoa co "vua gap loi ghi do het cho".
pub fn take_write_failed() -> bool {
    WRITE_FAILED.swap(false, std::sync::atomic::Ordering::SeqCst)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_times_fragment_size_saturates() {
        assert_eq!(bytes_from_blocks(1000, 4096), 4_096_000);
        assert_eq!(bytes_from_blocks(0, 4096), 0);
        assert_eq!(bytes_from_blocks(u64::MAX, 4096), u64::MAX);
    }

    #[test]
    fn thresholds_are_ordered() {
        const { assert!(PAUSE_BELOW_BYTES < RESUME_AT_BYTES && RESUME_AT_BYTES < WARN_BELOW_BYTES) };
        assert_eq!(WARN_BELOW_BYTES, 500 * 1024 * 1024);
    }

    #[test]
    fn free_bytes_of_real_dir_and_of_missing_child() {
        let t = std::env::temp_dir();
        let real = free_bytes(&t).expect("do duoc o dia chua thu muc tam");
        assert!(real > 0);
        // Thu muc chua ton tai: do o thu muc cha gan nhat con ton tai.
        let missing = t.join("rlt-khong-ton-tai-xyz").join("con");
        assert!(free_bytes(&missing).is_some());
        assert!(free_bytes(Path::new("")).is_none());
    }

    #[test]
    fn ok_to_paused_to_resumable_with_hysteresis() {
        let mut g = DiskGuard::new();
        // Du cho: khong lam gi.
        assert_eq!(g.observe(Phase::Recording, Some(300 * MIB), false), None);
        // Giua 50 va 200 MB khi dang ghi: chua tam dung.
        assert_eq!(g.observe(Phase::Recording, Some(60 * MIB), false), None);
        assert_eq!(g.state(), GuardState::Ok);
        // Duoi 50 MB: tam dung.
        assert_eq!(
            g.observe(Phase::Recording, Some(40 * MIB), false),
            Some(Action::Pause { free: 40 * MIB })
        );
        assert_eq!(g.state(), GuardState::Paused);
        // Da tam dung, dao dong 50..200 MB: van Paused (hysteresis), khong Resumable.
        for f in [45, 55, 100, 199] {
            assert_eq!(g.observe(Phase::Paused, Some(f * MIB), false), None);
            assert_eq!(g.state(), GuardState::Paused, "free={f}");
        }
        // Dat 200 MB: Resumable.
        g.observe(Phase::Paused, Some(200 * MIB), false);
        assert_eq!(g.state(), GuardState::Resumable);
        // Tut lai duoi 200 MB: ve Paused, khong nhap nhay len xuong o 200.
        g.observe(Phase::Paused, Some(150 * MIB), false);
        assert_eq!(g.state(), GuardState::Paused);
        g.observe(Phase::Paused, Some(400 * MIB), false);
        assert_eq!(g.state(), GuardState::Resumable);
        // Nguoi dung tiep tuc: pha Recording -> ve Ok, khong tam dung lai khi cho van >= 50 MB.
        assert_eq!(g.observe(Phase::Recording, Some(210 * MIB), false), None);
        assert_eq!(g.state(), GuardState::Ok);
    }

    #[test]
    fn user_pause_without_guard_never_becomes_resumable() {
        let mut g = DiskGuard::new();
        g.observe(Phase::Paused, Some(10 * MIB), false);
        assert_eq!(g.state(), GuardState::Ok);
        assert!(!g.holds_pause());
    }

    #[test]
    fn unknown_free_does_not_change_state_and_write_failure_forces_pause() {
        let mut g = DiskGuard::new();
        assert_eq!(g.observe(Phase::Recording, None, false), None);
        assert_eq!(
            g.observe(Phase::Recording, None, true),
            Some(Action::Pause { free: 0 })
        );
        g.observe(Phase::Paused, None, false);
        assert_eq!(g.state(), GuardState::Paused);
        g.reset();
        assert_eq!(g.state(), GuardState::Ok);
    }

    #[test]
    fn idle_clears_guard() {
        let mut g = DiskGuard::new();
        g.observe(Phase::Recording, Some(MIB), false);
        assert!(g.holds_pause());
        g.observe(Phase::Idle, Some(MIB), false);
        assert!(!g.holds_pause());
    }

    #[test]
    fn resume_refused_below_resume_threshold_whoever_paused() {
        assert!(!resume_allowed(Some(MIB)));
        assert!(!resume_allowed(Some(100 * MIB)));
        assert!(!resume_allowed(Some(RESUME_AT_BYTES - 1)));
        assert!(resume_allowed(Some(RESUME_AT_BYTES)));
        assert!(resume_allowed(Some(10_000 * MIB)));
        assert!(resume_allowed(None), "khong do duoc thi khong chan");
    }

    #[test]
    fn disk_full_messages_are_recognised_and_others_are_not() {
        for m in [
            "sqlite: database or disk is full",
            "io: No space left on device (os error 28)",
            "There is not enough space on the disk. (os error 112)",
            "write failed: os error 28",
        ] {
            assert!(is_disk_full_text(m), "{m}");
        }
        for m in [
            "sqlite: database is locked",
            "permission denied (os error 13)",
            "",
        ] {
            assert!(!is_disk_full_text(m), "{m}");
        }
    }

    #[test]
    fn write_failed_flag_is_taken_once() {
        let _ = take_write_failed();
        assert!(!take_write_failed());
        note_write_failed();
        assert!(take_write_failed());
        assert!(!take_write_failed());
    }

    /// Mo phong dia day: free_bytes gia di qua chuoi gia tri, dung dung vong lap cua bo canh.
    #[test]
    fn simulated_full_disk_sequence() {
        let seq = [900u64, 120, 49, 30, 80, 190, 250, 250];
        let mut g = DiskGuard::new();
        let mut phase = Phase::Recording;
        let mut pauses = 0;
        let mut states = vec![];
        for mb in seq {
            if let Some(Action::Pause { .. }) = g.observe(phase, Some(mb * MIB), false) {
                pauses += 1;
                phase = Phase::Paused;
            }
            states.push(g.state());
        }
        assert_eq!(pauses, 1);
        use GuardState::*;
        assert_eq!(
            states,
            [Ok, Ok, Paused, Paused, Paused, Paused, Resumable, Resumable]
        );
    }
}
