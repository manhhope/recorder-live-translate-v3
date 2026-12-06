//! Canh dia day (D7, nguong DE XUAT cua dev, cho chu xac nhan): lenh `disk_status`, bo tham do 5 giay khi phien dang ghi,
//! su kien `disk://paused`, va chan `session_resume` bang ma `disk_low`.
//!
//! Phan quyet dinh la may trang thai thuan `rlt_platform::disk::DiskGuard`; o day chi noi vao phien (tam dung, tiep tuc), vao
//! o dia (ham do cho trong tiem duoc de test) va phat su kien. Phien chi bi TAM DUNG, khong bao gio bi dung hay huy: du lieu da
//! co van o do, khung am thanh luc tam dung bi bo (SessionHandle.pause) chu khong nhot vao dia day.

use rlt_core::SessionState;
use rlt_platform::disk::{self, Action, DiskGuard, Phase};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{Emitter, Manager};

pub const EVENT_PAUSED: &str = "disk://paused";

type FreeFn = Box<dyn Fn(&Path) -> Option<u64> + Send + Sync>;

pub struct DiskState {
    dir: PathBuf,
    guard: Mutex<DiskGuard>,
    free: FreeFn,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskStatus {
    /// `null` khi khong do duoc.
    pub free_bytes: Option<u64>,
    pub dir: String,
    pub warn_below_bytes: u64,
    pub resume_at_bytes: u64,
    pub pause_below_bytes: u64,
    /// Con it hon `warn_below_bytes`.
    pub low: bool,
    /// Con >= `resume_at_bytes` (hoac khong do duoc): tiep tuc duoc.
    pub can_resume: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PausedEvent {
    pub free_bytes: u64,
    /// Can toi thieu bao nhieu byte trong de tiep tuc (`RESUME_AT_BYTES`).
    pub need_bytes: u64,
    /// Do dai da ghi (ms) neu lay duoc, xap xi theo dong cuoi da luu.
    pub audio_ms: Option<i64>,
}

pub fn status_for(dir: &str, free: Option<u64>) -> DiskStatus {
    DiskStatus {
        free_bytes: free,
        dir: dir.to_string(),
        warn_below_bytes: disk::WARN_BELOW_BYTES,
        resume_at_bytes: disk::RESUME_AT_BYTES,
        pause_below_bytes: disk::PAUSE_BELOW_BYTES,
        low: free.is_some_and(|f| f < disk::WARN_BELOW_BYTES),
        can_resume: disk::resume_allowed(free),
    }
}

pub fn phase_of(s: SessionState) -> Phase {
    match s {
        SessionState::Recording => Phase::Recording,
        SessionState::Paused => Phase::Paused,
        SessionState::Idle | SessionState::Stopping => Phase::Idle,
    }
}

impl DiskState {
    pub fn new(dir: PathBuf) -> Self {
        Self::with_free(dir, Box::new(|p| disk::free_bytes(p)))
    }

    /// Diem tiem cho test: ham do cho trong gia.
    pub fn with_free(dir: PathBuf, free: FreeFn) -> Self {
        Self {
            dir,
            guard: Mutex::new(DiskGuard::new()),
            free,
        }
    }

    fn free_now(&self) -> Option<u64> {
        (self.free)(&self.dir)
    }

    pub fn status(&self) -> DiskStatus {
        status_for(&self.dir.to_string_lossy(), self.free_now())
    }

    /// `Err("disk_low")` khi cho trong con < `RESUME_AT_BYTES`.
    pub fn check_resume(&self) -> Result<(), String> {
        if disk::resume_allowed(self.free_now()) {
            Ok(())
        } else {
            Err("disk_low".into())
        }
    }

    /// Phien da tiep tuc: bo canh bat dau lai tu dau.
    pub fn on_resumed(&self) {
        self.guard.lock().unwrap_or_else(|e| e.into_inner()).reset();
    }

    /// Mot lan tham do. `pause` = tam dung phien that. Tra `Some(free)` khi VUA tam dung thanh cong (ben goi phat su kien).
    /// Khi khong co phien (Idle) khong cham o dia.
    pub fn tick(&self, phase: Phase, pause: impl FnOnce() -> Result<(), String>) -> Option<u64> {
        let mut g = self.guard.lock().unwrap_or_else(|e| e.into_inner());
        if phase == Phase::Idle {
            let _ = disk::take_write_failed();
            g.observe(phase, None, false);
            return None;
        }
        let write_failed = disk::take_write_failed();
        let free = self.free_now();
        match g.observe(phase, free, write_failed)? {
            Action::Pause { free } => match pause() {
                Ok(()) => Some(free),
                Err(_) => {
                    g.reset();
                    None
                }
            },
        }
    }
}

#[tauri::command]
pub async fn disk_status(d: tauri::State<'_, DiskState>) -> Result<DiskStatus, String> {
    Ok(d.status())
}

/// Tham do moi `POLL_SECS` giay khi phien dang ghi (hoac tam dung, de bo canh cap nhat trang thai).
pub fn spawn_watcher(
    app: tauri::AppHandle,
    svc: std::sync::Arc<crate::session::service::SessionService>,
) {
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(disk::POLL_SECS)).await;
            let phase = phase_of(svc.state());
            if phase == Phase::Idle && !app.state::<DiskState>().guard_holds() {
                continue;
            }
            let (a, s) = (app.clone(), svc.clone());
            let paused = tauri::async_runtime::spawn_blocking(move || {
                let d = a.state::<DiskState>();
                d.tick(phase, || s.pause())
            })
            .await
            .ok()
            .flatten();
            if let Some(free) = paused {
                let ev = PausedEvent {
                    free_bytes: free,
                    need_bytes: disk::RESUME_AT_BYTES,
                    audio_ms: svc.recorded_ms(),
                };
                crate::diag::log("disk", &format!("paused free_bytes={free}"));
                let _ = app.emit(EVENT_PAUSED, ev);
            }
        }
    });
}

impl DiskState {
    fn guard_holds(&self) -> bool {
        self.guard
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .holds_pause()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rlt_platform::disk::{MIB, PAUSE_BELOW_BYTES, RESUME_AT_BYTES, WARN_BELOW_BYTES};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Arc;

    /// `tick` doc va xoa co loi ghi TOAN CUC: test nao goi `tick` deu phai noi tiep nhau.
    static SERIAL: Mutex<()> = Mutex::new(());
    fn serial() -> std::sync::MutexGuard<'static, ()> {
        SERIAL.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn fake(mb: &Arc<AtomicU64>) -> DiskState {
        let m = mb.clone();
        DiskState::with_free(
            PathBuf::from("/data"),
            Box::new(move |_| Some(m.load(Ordering::SeqCst) * MIB)),
        )
    }

    #[test]
    fn status_json_has_exact_camel_case_keys_and_flags() {
        let s = status_for("/d", Some(300 * MIB));
        assert!(s.low && s.can_resume);
        let v = serde_json::to_value(&s).unwrap();
        for k in [
            "freeBytes",
            "dir",
            "warnBelowBytes",
            "resumeAtBytes",
            "pauseBelowBytes",
            "low",
            "canResume",
        ] {
            assert!(v.get(k).is_some(), "thieu {k}");
        }
        assert_eq!(v["warnBelowBytes"], WARN_BELOW_BYTES);
        let big = status_for("/d", Some(WARN_BELOW_BYTES));
        assert!(!big.low && big.can_resume);
        let tight = status_for("/d", Some(RESUME_AT_BYTES - 1));
        assert!(tight.low && !tight.can_resume);
        let unknown = status_for("/d", None);
        assert!(!unknown.low && unknown.can_resume);
        assert!(serde_json::to_value(&unknown).unwrap()["freeBytes"].is_null());
    }

    #[test]
    fn paused_event_json_keys() {
        let v = serde_json::to_value(PausedEvent {
            free_bytes: 1,
            need_bytes: 2,
            audio_ms: None,
        })
        .unwrap();
        assert_eq!(v["freeBytes"], 1);
        assert_eq!(v["needBytes"], 2);
        assert!(v["audioMs"].is_null());
    }

    #[test]
    fn full_cycle_ok_paused_resumable_resume_with_hysteresis() {
        let _g = serial();
        let mb = Arc::new(AtomicU64::new(900));
        let d = fake(&mb);
        let pauses = std::cell::Cell::new(0);
        let pause = || {
            pauses.set(pauses.get() + 1);
            Ok(())
        };
        // du cho: khong tam dung
        assert_eq!(d.tick(Phase::Recording, pause), None);
        assert!(d.check_resume().is_ok());
        // tut duoi 50 MB: tam dung dung 1 lan, bao free
        mb.store(49, Ordering::SeqCst);
        assert_eq!(d.tick(Phase::Recording, pause), Some(49 * MIB));
        assert_eq!(pauses.get(), 1);
        // phien da tam dung; cho nhich len nhung < 200 MB: van bi chan
        for f in [60, 150, 199] {
            mb.store(f, Ordering::SeqCst);
            assert_eq!(d.tick(Phase::Paused, pause), None);
            assert_eq!(d.check_resume(), Err("disk_low".to_string()), "free={f}");
            assert!(!d.status().can_resume);
        }
        assert_eq!(pauses.get(), 1);
        // du 200 MB: tiep tuc duoc
        mb.store(RESUME_AT_BYTES / MIB, Ordering::SeqCst);
        assert_eq!(d.tick(Phase::Paused, pause), None);
        assert!(d.check_resume().is_ok());
        assert!(d.status().can_resume);
        // nguoi dung tiep tuc: dang ghi voi 210 MB khong tam dung lai
        d.on_resumed();
        mb.store(210, Ordering::SeqCst);
        assert_eq!(d.tick(Phase::Recording, pause), None);
        assert_eq!(pauses.get(), 1);
        // het phien: bo canh ve Ok, khong tam dung
        mb.store(1, Ordering::SeqCst);
        assert_eq!(d.tick(Phase::Idle, pause), None);
        assert_eq!(pauses.get(), 1);
    }

    #[test]
    fn pause_failure_resets_guard_so_next_tick_can_try_again() {
        let _g = serial();
        let mb = Arc::new(AtomicU64::new(PAUSE_BELOW_BYTES / MIB - 1));
        let d = fake(&mb);
        assert_eq!(
            d.tick(Phase::Recording, || Err("invalid_state".into())),
            None
        );
        assert!(!d.guard_holds());
        assert_eq!(
            d.tick(Phase::Recording, || Ok(())),
            Some(PAUSE_BELOW_BYTES - MIB)
        );
        assert!(d.guard_holds());
    }

    #[test]
    fn unknown_free_does_not_pause_or_block_resume() {
        let _g = serial();
        let d = DiskState::with_free(PathBuf::from("/d"), Box::new(|_| None));
        assert_eq!(
            d.tick(Phase::Recording, || panic!("khong duoc tam dung")),
            None
        );
        assert!(d.check_resume().is_ok());
    }

    #[test]
    fn write_failure_pauses_even_when_free_looks_fine() {
        let _g = serial();
        let mb = Arc::new(AtomicU64::new(5000));
        let d = fake(&mb);
        let _ = disk::take_write_failed();
        disk::note_write_failed();
        assert_eq!(d.tick(Phase::Recording, || Ok(())), Some(0));
        assert!(d.guard_holds());
        // co da duoc lay: tick sau khong tam dung lai
        d.on_resumed();
        assert_eq!(d.tick(Phase::Recording, || Ok(())), None);
    }

    #[test]
    fn phase_mapping() {
        assert_eq!(phase_of(SessionState::Recording), Phase::Recording);
        assert_eq!(phase_of(SessionState::Paused), Phase::Paused);
        assert_eq!(phase_of(SessionState::Idle), Phase::Idle);
        assert_eq!(phase_of(SessionState::Stopping), Phase::Idle);
    }
}
