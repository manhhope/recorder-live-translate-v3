//! Ghép và đo mức âm cho nguồn âm thanh (chế độ system / mic / mixed của M3).
//!
//! - [`TappedSource`]: bọc một nguồn, chuyển nguyên khung sang sink và báo mức RMS (0..1) cho mỗi khung.
//! - [`MixedSource`]: nhận hai nguồn, cộng mẫu (bão hoà) thành một luồng cho Soniox. Nếu một nguồn im quá
//!   300 ms thì luồng kia được đẩy đi một mình để không bị kẹt.
//!
//! - [`SwitchableSource`]: như [`MixedSource`] nhưng từng nguồn bật/tắt được GIỮA PHIÊN (công tắc Micro / Âm thanh hệ thống).
//!
//! Thuần Rust, không chạm thiết bị; test dùng nguồn giả.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

use rlt_core::{
    ActivityLog, AudioError, AudioMessage, AudioSink, AudioSource, AudioSourceKind,
    AudioSourceProvider, LineSource, PcmFrame,
};
use std::sync::Mutex;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

use crate::audio_convert::rms_i16;

/// Gọi mỗi khung với mức RMS đã chuẩn hoá 0..1.
pub type LevelFn = Arc<dyn Fn(f32) + Send + Sync>;

const POLL: Duration = Duration::from_millis(5);
/// Số khung 100 ms để chờ nguồn kia trước khi đẩy một mình (300 ms).
const SOLO_AFTER_FRAMES: usize = 3;

/// Cộng hai khung, bão hoà ở i16. Khung ngắn hơn được coi là im lặng ở phần thiếu.
pub fn mix_frames(a: &PcmFrame, b: &PcmFrame) -> PcmFrame {
    let n = a.samples.len().max(b.samples.len());
    let samples = (0..n)
        .map(|i| {
            let x = *a.samples.get(i).unwrap_or(&0) as i32 + *b.samples.get(i).unwrap_or(&0) as i32;
            x.clamp(i16::MIN as i32, i16::MAX as i32) as i16
        })
        .collect();
    PcmFrame { samples }
}

pub fn frame_level(f: &PcmFrame) -> f32 {
    rms_i16(&f.samples).0 as f32
}

struct Pump {
    stop: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

impl Pump {
    fn finish(self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = self.thread.join();
    }
}

/// Bọc nguồn để đo mức. Khung đi qua nguyên vẹn.
pub struct TappedSource {
    inner: Box<dyn AudioSource>,
    on_level: LevelFn,
    pump: Option<Pump>,
}

impl TappedSource {
    pub fn new(inner: Box<dyn AudioSource>, on_level: LevelFn) -> Self {
        Self {
            inner,
            on_level,
            pump: None,
        }
    }
}

fn drain(rx: &mut UnboundedReceiver<AudioMessage>, mut f: impl FnMut(AudioMessage)) {
    while let Ok(m) = rx.try_recv() {
        f(m);
    }
}

impl AudioSource for TappedSource {
    fn start(&mut self, sink: AudioSink) -> Result<(), AudioError> {
        if self.pump.is_some() {
            return Ok(());
        }
        let (tx, mut rx) = unbounded_channel();
        self.inner.start(tx)?;
        let stop = Arc::new(AtomicBool::new(false));
        let (stop2, level) = (stop.clone(), self.on_level.clone());
        let thread = std::thread::Builder::new()
            .name("rlt-tap".into())
            .spawn(move || loop {
                let stopping = stop2.load(Ordering::SeqCst);
                drain(&mut rx, |m| {
                    if let AudioMessage::Frame(f) = &m {
                        level(frame_level(f));
                    }
                    let _ = sink.send(m);
                });
                if stopping {
                    break;
                }
                std::thread::sleep(POLL);
            })
            .map_err(|e| AudioError::Device(e.to_string()))?;
        self.pump = Some(Pump { stop, thread });
        Ok(())
    }

    fn stop(&mut self) {
        self.inner.stop();
        if let Some(p) = self.pump.take() {
            p.finish(); // vòng cuối vẫn chuyển nốt khung còn trong hàng
        }
    }

    fn set_enabled(&mut self, kind: AudioSourceKind, on: bool) -> Result<(), AudioError> {
        self.inner.set_enabled(kind, on)
    }
}

impl Drop for TappedSource {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Ghép hai nguồn thành một.
pub struct MixedSource {
    a: Box<dyn AudioSource>,
    b: Box<dyn AudioSource>,
    pump: Option<Pump>,
}

impl MixedSource {
    pub fn new(a: Box<dyn AudioSource>, b: Box<dyn AudioSource>) -> Self {
        Self { a, b, pump: None }
    }
}

impl AudioSource for MixedSource {
    fn start(&mut self, sink: AudioSink) -> Result<(), AudioError> {
        if self.pump.is_some() {
            return Ok(());
        }
        let (ta, mut ra) = unbounded_channel();
        let (tb, mut rb) = unbounded_channel();
        self.a.start(ta)?;
        if let Err(e) = self.b.start(tb) {
            self.a.stop();
            return Err(e);
        }
        let stop = Arc::new(AtomicBool::new(false));
        let stop2 = stop.clone();
        let thread = std::thread::Builder::new()
            .name("rlt-mix".into())
            .spawn(move || {
                let (mut qa, mut qb): (VecDeque<PcmFrame>, VecDeque<PcmFrame>) =
                    (VecDeque::new(), VecDeque::new());
                let t0 = std::time::Instant::now();
                let (mut first, mut solo_logged) = ([false; 2], [false; 2]);
                loop {
                    let stopping = stop2.load(Ordering::SeqCst);
                    for (rx, q) in [(&mut ra, &mut qa), (&mut rb, &mut qb)] {
                        drain(rx, |m| match m {
                            AudioMessage::Frame(f) => q.push_back(f),
                            ev @ AudioMessage::Event(_) => {
                                let _ = sink.send(ev);
                            }
                        });
                    }
                    for (i, q) in [&qa, &qb].into_iter().enumerate() {
                        if !first[i] && !q.is_empty() {
                            first[i] = true;
                            crate::diag_hook::emit(
                                "mix",
                                &format!(
                                    "first_frame side={} at_ms={}",
                                    ["system", "mic"][i],
                                    t0.elapsed().as_millis()
                                ),
                            );
                        }
                    }
                    while let (Some(x), Some(y)) = (qa.front(), qb.front()) {
                        let m = mix_frames(x, y);
                        qa.pop_front();
                        qb.pop_front();
                        let _ = sink.send(AudioMessage::Frame(m));
                    }
                    // Một nguồn im: đẩy nguồn còn lại một mình khi đã chờ đủ lâu (hoặc khi dừng).
                    for (i, q) in [&mut qa, &mut qb].into_iter().enumerate() {
                        if q.len() > SOLO_AFTER_FRAMES && !solo_logged[i] {
                            solo_logged[i] = true;
                            // Mot nguon khong phat khung trong ~300 ms: nguon con lai bi day mot minh (nghi mic/system im).
                            crate::diag_hook::emit(
                                "mix",
                                &format!(
                                    "solo side={} at_ms={} other_first_frame={}",
                                    ["system", "mic"][i],
                                    t0.elapsed().as_millis(),
                                    first[1 - i]
                                ),
                            );
                        }
                        while q.len() > SOLO_AFTER_FRAMES || (stopping && !q.is_empty()) {
                            if let Some(f) = q.pop_front() {
                                let _ = sink.send(AudioMessage::Frame(f));
                            }
                        }
                    }
                    if stopping {
                        break;
                    }
                    std::thread::sleep(POLL);
                }
            })
            .map_err(|e| AudioError::Device(e.to_string()))?;
        self.pump = Some(Pump { stop, thread });
        Ok(())
    }

    fn stop(&mut self) {
        self.a.stop();
        self.b.stop();
        if let Some(p) = self.pump.take() {
            p.finish();
        }
    }
}

impl Drop for MixedSource {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Chỉ số bên trong [`SwitchableSource`]: 0 = âm thanh hệ thống, 1 = micro (cùng thứ tự với [`MixedSource`]).
fn side_of(kind: AudioSourceKind) -> usize {
    match kind {
        AudioSourceKind::System => 0,
        AudioSourceKind::Microphone => 1,
    }
}

fn line_of(side: usize) -> LineSource {
    if side == 0 {
        LineSource::System
    } else {
        LineSource::Mic
    }
}

#[derive(Default)]
struct SwitchState {
    enabled: [bool; 2],
    q: [VecDeque<PcmFrame>; 2],
}

/// Nguồn có công tắc Micro / Âm thanh hệ thống BẬT/TẮT GIỮA PHIÊN. Khi cả hai bật thì cộng mẫu như [`MixedSource`]; chỉ
/// một bật thì khung của nguồn đó đi thẳng, không chờ. Tắt một nguồn: dừng thu thiết bị, bỏ khung còn xếp hàng và khung
/// trễ về sau (không bao giờ lên Soniox). Bật: mở lại thiết bị qua `provider`, lỗi (vd thiếu quyền macOS) trả nguyên.
///
/// Nhật ký hoạt động (`log`) được ghi tại đây để trục thời gian của hai nguồn luôn khớp trục audio: nguồn đang tắt được
/// ghi khoảng lặng cùng độ dài với khung của nguồn còn lại.
pub struct SwitchableSource {
    provider: Arc<dyn AudioSourceProvider>,
    log: Option<Arc<ActivityLog>>,
    srcs: [Option<Box<dyn AudioSource>>; 2],
    shared: Arc<Mutex<SwitchState>>,
    txs: Option<[UnboundedSender<AudioMessage>; 2]>,
    pump: Option<Pump>,
}

impl SwitchableSource {
    /// `initial` = nguồn đã mở sẵn (`None` = tắt lúc bắt đầu), thứ tự [hệ thống, micro].
    pub fn new(
        provider: Arc<dyn AudioSourceProvider>,
        initial: [Option<Box<dyn AudioSource>>; 2],
        log: Option<Arc<ActivityLog>>,
    ) -> Self {
        let enabled = [initial[0].is_some(), initial[1].is_some()];
        Self {
            provider,
            log,
            srcs: initial,
            shared: Arc::new(Mutex::new(SwitchState {
                enabled,
                ..Default::default()
            })),
            txs: None,
            pump: None,
        }
    }
}

fn lock(s: &Mutex<SwitchState>) -> std::sync::MutexGuard<'_, SwitchState> {
    s.lock().unwrap_or_else(|e| e.into_inner())
}

impl AudioSource for SwitchableSource {
    fn start(&mut self, sink: AudioSink) -> Result<(), AudioError> {
        if self.pump.is_some() {
            return Ok(());
        }
        let (t0, mut r0) = unbounded_channel();
        let (t1, mut r1) = unbounded_channel();
        let txs = [t0, t1];
        for i in 0..2 {
            if let Some(src) = self.srcs[i].as_mut() {
                if let Err(e) = src.start(txs[i].clone()) {
                    for s in self.srcs.iter_mut().flatten() {
                        s.stop();
                    }
                    return Err(e);
                }
            }
        }
        let stop = Arc::new(AtomicBool::new(false));
        let (stop2, shared, log) = (stop.clone(), self.shared.clone(), self.log.clone());
        let thread = std::thread::Builder::new()
            .name("rlt-switch".into())
            .spawn(move || loop {
                let stopping = stop2.load(Ordering::SeqCst);
                let mut got: [Vec<AudioMessage>; 2] = [Vec::new(), Vec::new()];
                drain(&mut r0, |m| got[0].push(m));
                drain(&mut r1, |m| got[1].push(m));
                {
                    // Mọi việc trong một lần khoá: công tắc tắt xong thì không còn khung nào của nguồn đó đi tiếp.
                    let mut st = lock(&shared);
                    for (i, msgs) in got.into_iter().enumerate() {
                        for m in msgs {
                            match m {
                                AudioMessage::Frame(f) => {
                                    if st.enabled[i] {
                                        if let Some(l) = &log {
                                            l.record(line_of(i), &f);
                                        }
                                        st.q[i].push_back(f);
                                    }
                                }
                                ev @ AudioMessage::Event(_) => {
                                    let _ = sink.send(ev);
                                }
                            }
                        }
                    }
                    while let (Some(x), Some(y)) = (st.q[0].front(), st.q[1].front()) {
                        let m = mix_frames(x, y);
                        st.q[0].pop_front();
                        st.q[1].pop_front();
                        let _ = sink.send(AudioMessage::Frame(m));
                    }
                    for i in 0..2 {
                        let other_on = st.enabled[1 - i];
                        // Nguồn kia đã tắt: đi thẳng. Nguồn kia bật nhưng im quá 300 ms (hoặc đang dừng): cũng đẩy một mình.
                        while !st.q[i].is_empty()
                            && (!other_on || st.q[i].len() > SOLO_AFTER_FRAMES || stopping)
                        {
                            let Some(f) = st.q[i].pop_front() else { break };
                            if !other_on {
                                if let Some(l) = &log {
                                    l.record(
                                        line_of(1 - i),
                                        &PcmFrame {
                                            samples: vec![0; f.samples.len()],
                                        },
                                    );
                                }
                            }
                            let _ = sink.send(AudioMessage::Frame(f));
                        }
                    }
                }
                if stopping {
                    break;
                }
                std::thread::sleep(POLL);
            })
            .map_err(|e| AudioError::Device(e.to_string()))?;
        self.txs = Some(txs);
        self.pump = Some(Pump { stop, thread });
        Ok(())
    }

    fn stop(&mut self) {
        for s in self.srcs.iter_mut().flatten() {
            s.stop();
        }
        if let Some(p) = self.pump.take() {
            p.finish();
        }
        self.txs = None;
    }

    fn set_enabled(&mut self, kind: AudioSourceKind, on: bool) -> Result<(), AudioError> {
        let i = side_of(kind);
        let Some(tx) = self.txs.as_ref().map(|t| t[i].clone()) else {
            return Err(AudioError::Unsupported("phien chua bat dau".into()));
        };
        if lock(&self.shared).enabled[i] == on {
            return Ok(());
        }
        if on {
            let mut src = self.provider.open(kind)?;
            // Bật cờ TRƯỚC khi thu để khung đầu không bị bỏ; lỗi thì gỡ lại.
            lock(&self.shared).enabled[i] = true;
            if let Err(e) = src.start(tx) {
                let mut st = lock(&self.shared);
                st.enabled[i] = false;
                st.q[i].clear();
                return Err(e);
            }
            self.srcs[i] = Some(src);
        } else {
            {
                let mut st = lock(&self.shared);
                st.enabled[i] = false;
                st.q[i].clear();
            }
            if let Some(mut src) = self.srcs[i].take() {
                src.stop();
            }
        }
        Ok(())
    }
}

impl Drop for SwitchableSource {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// Nguồn giả: giữ sink để test đẩy khung.
    #[derive(Clone, Default)]
    struct Fake(Arc<Mutex<Option<AudioSink>>>);
    impl Fake {
        fn push(&self, v: i16) {
            if let Some(s) = &*self.0.lock().unwrap() {
                let _ = s.send(AudioMessage::Frame(PcmFrame {
                    samples: vec![v; 1600],
                }));
            }
        }
    }
    impl AudioSource for Fake {
        fn start(&mut self, sink: AudioSink) -> Result<(), AudioError> {
            *self.0.lock().unwrap() = Some(sink);
            Ok(())
        }
        fn stop(&mut self) {}
    }

    #[test]
    fn mix_adds_and_saturates() {
        let a = PcmFrame {
            samples: vec![30000, -30000, 5],
        };
        let b = PcmFrame {
            samples: vec![30000, -30000],
        };
        assert_eq!(mix_frames(&a, &b).samples, vec![i16::MAX, i16::MIN, 5]);
    }

    #[test]
    fn tap_forwards_frames_and_reports_level() {
        let fake = Fake::default();
        let levels = Arc::new(Mutex::new(Vec::new()));
        let l2 = levels.clone();
        let mut t = TappedSource::new(
            Box::new(fake.clone()),
            Arc::new(move |l| l2.lock().unwrap().push(l)),
        );
        let (tx, mut rx) = unbounded_channel();
        t.start(tx).unwrap();
        fake.push(16384);
        t.stop();
        let mut got = 0;
        drain(&mut rx, |m| {
            assert!(matches!(m, AudioMessage::Frame(_)));
            got += 1;
        });
        assert_eq!(got, 1);
        let lv = levels.lock().unwrap();
        assert_eq!(lv.len(), 1);
        assert!((lv[0] - 0.5).abs() < 0.01, "{lv:?}");
    }

    #[test]
    fn mixed_sums_both_and_flushes_solo_on_stop() {
        let (fa, fb) = (Fake::default(), Fake::default());
        let mut m = MixedSource::new(Box::new(fa.clone()), Box::new(fb.clone()));
        let (tx, mut rx) = unbounded_channel();
        m.start(tx).unwrap();
        fa.push(100);
        fb.push(200);
        fa.push(7); // chỉ nguồn A: được đẩy một mình khi dừng
        m.stop();
        let mut frames = Vec::new();
        drain(&mut rx, |msg| {
            if let AudioMessage::Frame(f) = msg {
                frames.push(f.samples[0]);
            }
        });
        assert_eq!(frames, vec![300, 7]);
    }

    #[test]
    fn late_mic_makes_system_go_solo_then_pairs_again_when_mic_catches_up() {
        // Tai hien diag_1.log: mic ra khung dau roi cham >300 ms (xrun lam mat du lieu). System di mot minh, mic van
        // khong bi bo: khi no ra khung tro lai thi khung duoc cong voi system.
        let (fa, fb) = (Fake::default(), Fake::default());
        let mut m = MixedSource::new(Box::new(fa.clone()), Box::new(fb.clone()));
        let (tx, mut rx) = unbounded_channel();
        m.start(tx).unwrap();
        for _ in 0..5 {
            fa.push(100); // system lien tuc, mic im
        }
        let mut out: Vec<i16> = Vec::new();
        let wait = |rx: &mut UnboundedReceiver<AudioMessage>, out: &mut Vec<i16>, n: usize| {
            let deadline = std::time::Instant::now() + Duration::from_secs(3);
            while out.len() < n && std::time::Instant::now() < deadline {
                drain(rx, |m| {
                    if let AudioMessage::Frame(f) = m {
                        out.push(f.samples[0]);
                    }
                });
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        wait(&mut rx, &mut out, 2);
        assert_eq!(
            out,
            vec![100, 100],
            "system di mot minh khi mic tre qua 300 ms"
        );
        for _ in 0..3 {
            fb.push(200); // mic bat kip
        }
        wait(&mut rx, &mut out, 5);
        m.stop();
        drain(&mut rx, |m| {
            if let AudioMessage::Frame(f) = m {
                out.push(f.samples[0]);
            }
        });
        assert_eq!(
            out[2..],
            [300, 300, 300],
            "mic tro lai thi duoc cong voi system, khong bi mat"
        );
    }

    // ---------------------------------------------------------------- SwitchableSource (cong tac giua phien)

    /// Nguon gia co the mo/dong: chi co khung khi dang thu; giu sink de test day khung tre sau khi dung.
    #[derive(Default)]
    struct Dev {
        sink: Mutex<Option<AudioSink>>,
        on: AtomicBool,
        fail: Mutex<Option<AudioError>>,
    }
    impl Dev {
        fn push(&self, v: i16) {
            if let Some(s) = &*self.sink.lock().unwrap() {
                let _ = s.send(AudioMessage::Frame(PcmFrame {
                    samples: vec![v; 1600],
                }));
            }
        }
    }
    struct DevSrc(Arc<Dev>);
    impl AudioSource for DevSrc {
        fn start(&mut self, sink: AudioSink) -> Result<(), AudioError> {
            if let Some(e) = self.0.fail.lock().unwrap().clone() {
                return Err(e);
            }
            *self.0.sink.lock().unwrap() = Some(sink);
            self.0.on.store(true, Ordering::SeqCst);
            Ok(())
        }
        fn stop(&mut self) {
            self.0.on.store(false, Ordering::SeqCst);
        }
    }
    struct DevProvider {
        sys: Arc<Dev>,
        mic: Arc<Dev>,
    }
    impl AudioSourceProvider for DevProvider {
        fn open(&self, kind: AudioSourceKind) -> Result<Box<dyn AudioSource>, AudioError> {
            let d = match kind {
                AudioSourceKind::System => &self.sys,
                AudioSourceKind::Microphone => &self.mic,
            };
            Ok(Box::new(DevSrc(d.clone())))
        }
    }

    fn switchable(
        sys_on: bool,
        mic_on: bool,
        log: Option<Arc<ActivityLog>>,
    ) -> (SwitchableSource, Arc<Dev>, Arc<Dev>) {
        let (sys, mic) = (Arc::new(Dev::default()), Arc::new(Dev::default()));
        let prov = Arc::new(DevProvider {
            sys: sys.clone(),
            mic: mic.clone(),
        });
        let initial: [Option<Box<dyn AudioSource>>; 2] = [
            sys_on.then(|| Box::new(DevSrc(sys.clone())) as Box<dyn AudioSource>),
            mic_on.then(|| Box::new(DevSrc(mic.clone())) as Box<dyn AudioSource>),
        ];
        (SwitchableSource::new(prov, initial, log), sys, mic)
    }

    fn collect(rx: &mut UnboundedReceiver<AudioMessage>, ms: u64) -> Vec<i16> {
        std::thread::sleep(Duration::from_millis(ms));
        let mut out = Vec::new();
        drain(rx, |m| {
            if let AudioMessage::Frame(f) = m {
                out.push(f.samples[0]);
            }
        });
        out
    }

    #[test]
    fn switchable_single_source_passes_through_without_waiting_for_the_other() {
        let (mut sw, sys, _mic) = switchable(true, false, None);
        let (tx, mut rx) = unbounded_channel();
        sw.start(tx).unwrap();
        sys.push(100);
        assert_eq!(collect(&mut rx, 60), vec![100], "mot nguon bat: khung di thang");
        sw.stop();
    }

    #[test]
    fn switchable_enable_opens_the_device_and_mixes_it_in() {
        let (mut sw, sys, mic) = switchable(true, false, None);
        let (tx, mut rx) = unbounded_channel();
        sw.start(tx).unwrap();
        assert!(!mic.on.load(Ordering::SeqCst), "micro tat: chua mo thiet bi");
        sw.set_enabled(AudioSourceKind::Microphone, true).unwrap();
        assert!(mic.on.load(Ordering::SeqCst), "bat micro: phai mo thiet bi");
        sys.push(100);
        mic.push(200);
        assert_eq!(collect(&mut rx, 60), vec![300], "hai nguon duoc cong lai");
        sw.stop();
    }

    #[test]
    fn switchable_disable_stops_the_device_and_drops_late_and_queued_frames() {
        let (mut sw, sys, mic) = switchable(true, true, None);
        let (tx, mut rx) = unbounded_channel();
        sw.start(tx).unwrap();
        sys.push(100);
        mic.push(200);
        assert_eq!(collect(&mut rx, 60), vec![300]);
        mic.push(7); // dang cho cap, chua duoc cong
        sw.set_enabled(AudioSourceKind::Microphone, false).unwrap();
        assert!(!mic.on.load(Ordering::SeqCst), "tat micro: phai dung thu");
        mic.push(9); // khung tre sau khi da tat
        sys.push(100);
        let got = collect(&mut rx, 80);
        assert_eq!(got, vec![100], "khung cua nguon da tat khong duoc di tiep: {got:?}");
        sw.stop();
    }

    #[test]
    fn switchable_enable_failure_is_reported_and_leaves_the_source_off() {
        let (mut sw, sys, mic) = switchable(true, false, None);
        let (tx, mut rx) = unbounded_channel();
        sw.start(tx).unwrap();
        *mic.fail.lock().unwrap() = Some(AudioError::Device("permission denied".into()));
        let err = sw
            .set_enabled(AudioSourceKind::Microphone, true)
            .unwrap_err();
        assert!(err.to_string().contains("permission"), "{err}");
        mic.push(5); // khong co sink: khong the vao
        sys.push(100);
        assert_eq!(collect(&mut rx, 60), vec![100], "mic van tat, he thong van chay");
        // Gap lai khi quyen da co: bat duoc.
        *mic.fail.lock().unwrap() = None;
        sw.set_enabled(AudioSourceKind::Microphone, true).unwrap();
        sw.stop();
    }

    #[test]
    fn switchable_keeps_the_activity_log_aligned_when_a_source_is_off() {
        // He thong thu tu dau, micro chi bat o giua. Moc audio cua micro phai khop truc chung (khong lech ve 0).
        let log = ActivityLog::new();
        let (mut sw, sys, mic) = switchable(true, false, Some(log.clone()));
        let (tx, mut rx) = unbounded_channel();
        sw.start(tx).unwrap();
        for _ in 0..4 {
            sys.push(8000); // 400 ms, micro tat
        }
        assert_eq!(collect(&mut rx, 60).len(), 4);
        sw.set_enabled(AudioSourceKind::Microphone, true).unwrap();
        for _ in 0..2 {
            sys.push(100);
            mic.push(20000); // 200 ms micro to hon he thong
        }
        assert_eq!(collect(&mut rx, 60).len(), 2);
        sw.stop();
        assert_eq!(log.dominant(0, 400), Some(LineSource::System));
        assert_eq!(
            log.dominant(400, 600),
            Some(LineSource::Mic),
            "micro bat sau 400 ms phai duoc gan dung khoang 400-600 ms"
        );
    }
}
