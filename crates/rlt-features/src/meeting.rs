//! N-5 giai doan G1: logic thuan cua viec nhac ghi khi co cuoc hop Zoom / Teams (spec-n5-phat-hien-cuoc-hop.md, US-N5-01 den 09).
//!
//! Module nay KHONG biet he dieu hanh, khong goi mang, khong doc dong ho: moi thoi diem do nguoi goi dua vao (mili giay),
//! nguon tin hieu la mot danh sach "app hop nao dang co am thanh hoat dong". Nho vay test bang tin hieu gia chay duoc
//! ca tren macOS lan Windows (AC-N5-02.6).
//!
//! Hai dieu kien rang buoc o day (khong co duong ma nao khac):
//! - `Detector::tick` chi tra ve `Alert` (mot loi nhac). Khong co ham nao o module nay bat dau ghi am (AC-N5-04.1).
//! - Mac dinh `MeetingPrefs::enabled == false` (AC-N5-01.1); loi moi bat tinh nang chi hien sau lan ghi thanh cong dau tien.

use serde::{Deserialize, Serialize};

/// Cac app hop duoc theo doi o v1 (danh sach cho phep co dinh, AC-N5-02.4). Khong mo rong tu cau hinh.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MeetingApp {
    Zoom,
    Teams,
}

impl MeetingApp {
    pub const ALL: [MeetingApp; 2] = [MeetingApp::Zoom, MeetingApp::Teams];

    /// Ten rieng (khong dich) hien trong thong bao va the.
    pub fn display(self) -> &'static str {
        match self {
            MeetingApp::Zoom => "Zoom",
            MeetingApp::Teams => "Teams",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            MeetingApp::Zoom => "zoom",
            MeetingApp::Teams => "teams",
        }
    }

    pub fn from_id(id: &str) -> Option<MeetingApp> {
        MeetingApp::ALL.into_iter().find(|a| a.id() == id)
    }
}

/// Ten tien trinh (Windows) va bundle id (macOS) cua app hop. So khop CHINH XAC, khong phan biet hoa thuong, khong khop mot phan.
/// Chi `ms-teams.exe` / `teams.exe` co nguon chinh thuc (spec muc 5.1); cac ten con lai la ten thuong gap, [CAN XAC MINH] tren may that (X1).
const ALLOWLIST: &[(&str, MeetingApp)] = &[
    ("zoom.exe", MeetingApp::Zoom),
    ("us.zoom.xos", MeetingApp::Zoom),
    ("ms-teams.exe", MeetingApp::Teams),
    ("teams.exe", MeetingApp::Teams),
    ("com.microsoft.teams2", MeetingApp::Teams),
    ("com.microsoft.teams", MeetingApp::Teams),
];

/// So khop mot ten tien trinh hoac bundle id voi danh sach cho phep. Ten nam ngoai danh sach tra `None` va khong duoc luu o dau ca (AC-N5-08.1).
pub fn match_process(name: &str) -> Option<MeetingApp> {
    let base = name.rsplit(['\\', '/']).next().unwrap_or(name);
    let low = base.trim().to_ascii_lowercase();
    ALLOWLIST.iter().find(|(n, _)| *n == low).map(|(_, a)| *a)
}

/// Mot lan do cua nguon tin hieu, da loc theo danh sach cho phep ngay o noi do (nguoi goi khong thay ten tien trinh khac).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sample {
    /// App hop dang chay (tien trinh ton tai).
    pub running: Vec<MeetingApp>,
    /// App hop co luong am thanh hoat dong cua CHINH tien trinh do (Windows). Rong tren macOS.
    pub audio_by_app: Vec<MeetingApp>,
    /// Thiet bi vao mac dinh dang duoc dung boi mot tien trinh nao do (macOS: `DeviceIsRunningSomewhere`). `None` khi nen tang khong do kieu nay.
    pub input_in_use: Option<bool>,
}

/// AC-N5-02.1: app "dang hop" khi tien trinh chay VA co am thanh hoat dong. Windows: am thanh cua chinh tien trinh.
/// macOS: thiet bi vao dang duoc dung kem tien trinh hop dang chay (yeu hon, X2 chua xac minh).
pub fn active_apps(s: &Sample) -> Vec<MeetingApp> {
    let mut out = Vec::new();
    for app in MeetingApp::ALL {
        let by_proc = s.audio_by_app.contains(&app);
        let by_device = s.input_in_use == Some(true) && s.running.contains(&app);
        if by_proc || by_device {
            out.push(app);
        }
    }
    out
}

/// Cac tham so cua spec muc 6 (mac dinh la gia dinh, chu doi duoc). Don vi mili giay.
#[derive(Clone, Debug)]
pub struct Params {
    pub t_hold_ms: i64,
    pub t_gap_ms: i64,
    pub n_per_hour: usize,
    pub n_per_day: usize,
    pub t_snooze_ms: i64,
    pub t_dismiss_ms: i64,
    pub k_ignore: u32,
    pub min_spacing_ms: i64,
    pub error_backoff_ms: i64,
}

impl Default for Params {
    fn default() -> Self {
        Params {
            t_hold_ms: 20_000,
            t_gap_ms: 120_000,
            n_per_hour: 3,
            n_per_day: 8,
            t_snooze_ms: 60 * 60_000,
            t_dismiss_ms: 5 * 60_000,
            k_ignore: 3,
            min_spacing_ms: 10 * 60_000,
            error_backoff_ms: 5 * 60_000,
        }
    }
}

/// Trang thai cua loi moi bat tinh nang (AC-N5-01.2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Invite {
    /// Chua tung dung ghi thanh cong, hoac da bat san.
    #[default]
    None,
    /// Da ghi thanh cong lan dau: hien the moi mot lan.
    Pending,
    /// Da bam Bat hoac De sau: khong bao gio hien lai.
    Done,
}

/// Du lieu luu cuc bo duy nhat cua N-5 (AC-N5-08.4): cong tac, app bi tat, bo dem thong bao, mo K_ignore. Khong luu lich su hop.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MeetingPrefs {
    pub enabled: bool,
    /// Da xac nhan hop thoai nhac luat thu am (AC-N5-09.1).
    pub legal_ack: bool,
    pub invite: Invite,
    pub muted_apps: Vec<MeetingApp>,
    /// Thoi diem (epoch ms) cac thong bao he thong da gui trong 24 gio qua, de ap tran gio va ngay.
    pub recent: Vec<i64>,
    /// So thong bao lien tiep chua duoc phan hoi.
    pub unanswered: u32,
    /// Da chuyen sang nhac im lang (chi khay) sau `k_ignore` lan bi bo qua.
    pub silent: bool,
}

impl Default for MeetingPrefs {
    fn default() -> Self {
        MeetingPrefs {
            enabled: false, // AC-N5-01.1: tat mac dinh
            legal_ack: false,
            invite: Invite::None,
            muted_apps: Vec::new(),
            recent: Vec::new(),
            unanswered: 0,
            silent: false,
        }
    }
}

impl MeetingPrefs {
    /// Ghi nhan mot phien ghi vua dung thanh cong. Lan dau (chua bat, chua tung moi) thi dat the moi (AC-N5-01.2).
    /// Tra ve true neu trang thai doi (can luu).
    pub fn note_recording_success(&mut self) -> bool {
        if !self.enabled && self.invite == Invite::None {
            self.invite = Invite::Pending;
            true
        } else {
            false
        }
    }

    /// Dong the moi ("De sau"): khong hien lai. Tra ve true neu doi.
    pub fn dismiss_invite(&mut self) -> bool {
        if self.invite != Invite::Done {
            self.invite = Invite::Done;
            true
        } else {
            false
        }
    }

    /// Bat hoac tat. Bat chi duoc khi da xac nhan loi nhac luat (AC-N5-09.1); tra loi ma `legal_required` neu chua.
    /// Bat cung dong the moi (AC-N5-01.5). Tat thi xoa bo nho trang thai tam (AC-N5-08.6) nhung giu danh sach app bi tat.
    pub fn set_enabled(&mut self, on: bool, legal_ack: bool) -> Result<(), &'static str> {
        if on {
            if !self.legal_ack && !legal_ack {
                return Err("legal_required");
            }
            self.legal_ack = true;
            self.invite = Invite::Done;
        } else {
            self.recent.clear();
            self.unanswered = 0;
            self.silent = false;
        }
        self.enabled = on;
        Ok(())
    }

    pub fn is_muted(&self, app: MeetingApp) -> bool {
        self.muted_apps.contains(&app)
    }

    pub fn set_app_muted(&mut self, app: MeetingApp, muted: bool) {
        self.muted_apps.retain(|a| *a != app);
        if muted {
            self.muted_apps.push(app);
        }
    }

    /// Nut "Xoa du lieu nhac ghi" (AC-N5-08.6): xoa ca danh sach app bi tat; cong tac va xac nhan luat giu nguyen.
    pub fn clear_data(&mut self) {
        self.muted_apps.clear();
        self.recent.clear();
        self.unanswered = 0;
        self.silent = false;
    }

    /// Dua nhac ve che do thong bao he thong sau khi nguoi dung bam "Bat lai thong bao" (AC-N5-06.5).
    pub fn reset_silent(&mut self) {
        self.silent = false;
        self.unanswered = 0;
    }
}

/// Loi nhac ma bo phat hien yeu cau gui di.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Alert {
    pub app: MeetingApp,
    /// `true`: gui thong bao he thong (con cho phep). `false`: che do im lang, chi khay va the trong app (AC-N5-06.5, AC-N5-07.4).
    pub system: bool,
}

/// Nguoi dung phan hoi loi nhac nhu the nao.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Response {
    /// Mo the hoac bam Bat dau ghi.
    Opened,
    /// "De sau": im `t_snooze`.
    Snooze,
    /// Dong the bang Esc hoac bam ra ngoai: im `t_dismiss`, khong tinh vao `k_ignore` (AC-N5-04.5).
    Dismiss,
    /// "Khong nhac cho {app}".
    Mute(MeetingApp),
}

#[derive(Clone, Copy, Debug, Default)]
struct Track {
    /// Mot lan do lien tuc dau tien dang "hop" cua doan hien tai (de dem `t_hold`). Mat tin hieu thi xoa.
    hold_since: Option<i64>,
    /// Lan gan nhat con tin hieu; qua `t_gap` thi dot hop ket thuc.
    last_active: Option<i64>,
    /// Dot hop nay da duoc xu ly (da nhac, bi bo do tran, bi im, hoac da ghi): khong nhac lai trong dot nay (AC-N5-06.1).
    done: bool,
}

/// May trang thai phat hien. Thuan tuy: moi lan `tick` nhan thoi diem va tin hieu, tra ve toi da mot `Alert`.
#[derive(Debug)]
pub struct Detector {
    params: Params,
    tracks: [Track; 2],
    snooze_until: i64,
    disabled_until: i64,
}

fn idx(app: MeetingApp) -> usize {
    match app {
        MeetingApp::Zoom => 0,
        MeetingApp::Teams => 1,
    }
}

impl Detector {
    pub fn new(params: Params) -> Self {
        Detector {
            params,
            tracks: [Track::default(); 2],
            snooze_until: i64::MIN,
            disabled_until: i64::MIN,
        }
    }

    /// Thoi diem (epoch ms) het im lang sau "De sau" hoac dong the; `None` neu khong dang im (hien o Cai dat).
    pub fn snoozed_until(&self, now_ms: i64) -> Option<i64> {
        (self.snooze_until > now_ms).then_some(self.snooze_until)
    }

    /// Xoa moi bo nho trang thai (khi tat tinh nang, AC-N5-01.4).
    pub fn reset(&mut self) {
        *self = Detector::new(self.params.clone());
    }

    /// Nguon tin hieu bao loi: tam dung `error_backoff_ms`, khong bao gio lam app sap (NF-7).
    pub fn on_error(&mut self, now_ms: i64) {
        self.disabled_until = now_ms + self.params.error_backoff_ms;
        self.tracks = [Track::default(); 2];
    }

    /// Co the doc nguon tin hieu o thoi diem nay khong? Khong doc khi dang ghi/tam dung (AC-N5-02.5) hay dang tam nghi sau loi.
    pub fn should_sample(&self, now_ms: i64, recording: bool) -> bool {
        !recording && now_ms >= self.disabled_until
    }

    /// Dang ghi: moi dot hop dang co (hoac sap thay) duoc coi la da xu ly. Khong doc tin hieu nen khong biet khi nao hop ket thuc;
    /// dot nay chi mo lai sau khi thay im lang du `t_gap` ke tu lan goi cuoi (F8: ghi roi dung giua cuoc hop, khong nhac them cho cuoc hop do;
    /// ghi khi khong co cuoc hop thi cuoc hop SAU do van duoc nhac).
    pub fn note_recording(&mut self, now_ms: i64) {
        for t in &mut self.tracks {
            t.done = true;
            t.hold_since = None;
            t.last_active = Some(now_ms);
        }
    }

    /// Ap phan hoi cua nguoi dung. Tra ve true neu `prefs` doi (can luu).
    pub fn respond(&mut self, r: Response, now_ms: i64, prefs: &mut MeetingPrefs) -> bool {
        let mut changed = false;
        if prefs.unanswered != 0 {
            prefs.unanswered = 0;
            changed = true;
        }
        match r {
            Response::Opened => {}
            Response::Snooze => self.silence_until(now_ms + self.params.t_snooze_ms),
            Response::Dismiss => self.silence_until(now_ms + self.params.t_dismiss_ms),
            Response::Mute(app) => {
                if !prefs.is_muted(app) {
                    prefs.set_app_muted(app, true);
                    changed = true;
                }
                self.tracks[idx(app)] = Track::default();
            }
        }
        changed
    }

    fn silence_until(&mut self, until: i64) {
        self.snooze_until = self.snooze_until.max(until);
        // Cuoc hop dang dien ra khong duoc nhac lai khi het han (AC-N5-06.3).
        for t in &mut self.tracks {
            if t.hold_since.is_some() || t.last_active.is_some() {
                t.done = true;
            }
        }
    }

    /// Mot lan do. `local_day` la so ngay dia phuong (de ap tran moi ngay). Tra ve loi nhac neu co.
    /// Chi doc `prefs.recent`, `prefs.unanswered`, `prefs.silent` va ghi `recent`, `unanswered`, `silent`; nguoi goi luu lai khi `*changed`.
    pub fn tick(
        &mut self,
        now_ms: i64,
        active: &[MeetingApp],
        prefs: &mut MeetingPrefs,
        local_offset_ms: i64,
        changed: &mut bool,
    ) -> Option<Alert> {
        if !prefs.enabled || now_ms < self.disabled_until {
            return None;
        }
        let mut alert = None;
        for app in MeetingApp::ALL {
            let i = idx(app);
            let present = active.contains(&app) && !prefs.is_muted(app);
            if !present {
                let t = &mut self.tracks[i];
                t.hold_since = None;
                if let Some(last) = t.last_active {
                    if now_ms - last >= self.params.t_gap_ms {
                        *t = Track::default(); // het dot hop
                    }
                }
                continue;
            }
            // Khong doc tin hieu qua `t_gap` (dang ghi hoac tam nghi sau loi) nghia la khong biet cuoc hop cu con khong: coi la dot moi.
            if let Some(last) = self.tracks[i].last_active {
                if now_ms - last >= self.params.t_gap_ms {
                    self.tracks[i] = Track::default();
                }
            }
            let hold = {
                let t = &mut self.tracks[i];
                t.last_active = Some(now_ms);
                *t.hold_since.get_or_insert(now_ms)
            };
            if self.tracks[i].done {
                continue;
            }
            if now_ms < self.snooze_until {
                self.tracks[i].done = true; // dot hop bat dau trong luc im: khong nhac sau khi het han
                continue;
            }
            if now_ms - hold < self.params.t_hold_ms || alert.is_some() {
                continue;
            }
            // Du dieu kien nhac: dot hop nay chi duoc xu ly mot lan, du bi chan boi tran hay khong.
            self.tracks[i].done = true;
            if prefs.silent {
                alert = Some(Alert { app, system: false });
                continue;
            }
            if self.blocked_by_caps(now_ms, prefs, local_offset_ms) {
                continue; // bo, khong xep hang (AC-N5-06.2)
            }
            prefs.recent.push(now_ms);
            prefs.unanswered += 1;
            if prefs.unanswered >= self.params.k_ignore {
                prefs.silent = true; // tu thong bao tiep theo tro di chi nhac im lang (AC-N5-06.5)
            }
            *changed = true;
            alert = Some(Alert { app, system: true });
        }
        if prune_recent(prefs, now_ms) {
            *changed = true;
        }
        alert
    }

    fn blocked_by_caps(&self, now_ms: i64, prefs: &MeetingPrefs, local_offset_ms: i64) -> bool {
        let day_len = 86_400_000;
        let today = (now_ms + local_offset_ms).div_euclid(day_len);
        let last = prefs.recent.iter().copied().max();
        if let Some(l) = last {
            if now_ms - l < self.params.min_spacing_ms {
                return true;
            }
        }
        let hour = prefs
            .recent
            .iter()
            .filter(|t| now_ms - **t < 3_600_000)
            .count();
        let day = prefs
            .recent
            .iter()
            .filter(|t| (**t + local_offset_ms).div_euclid(day_len) == today)
            .count();
        hour >= self.params.n_per_hour || day >= self.params.n_per_day
    }
}

/// Bo moc cu hon 24 gio (khong luu lich su, AC-N5-08.4). Tra ve true neu co moc bi bo.
fn prune_recent(prefs: &mut MeetingPrefs, now_ms: i64) -> bool {
    let before = prefs.recent.len();
    prefs
        .recent
        .retain(|t| now_ms - *t < 86_400_000 && *t <= now_ms);
    before != prefs.recent.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: i64 = 1_000;
    const M: i64 = 60_000;

    fn on() -> MeetingPrefs {
        let mut p = MeetingPrefs::default();
        p.set_enabled(true, true).unwrap();
        p
    }

    /// Chay mot dot tin hieu: `active` co trong [from, to) moi 2 giay. Tra ve cac Alert.
    fn feed(
        d: &mut Detector,
        p: &mut MeetingPrefs,
        app: MeetingApp,
        from: i64,
        to: i64,
    ) -> Vec<Alert> {
        let mut out = Vec::new();
        let mut t = from;
        while t < to {
            let mut ch = false;
            if let Some(a) = d.tick(t, &[app], p, 0, &mut ch) {
                out.push(a);
            }
            t += 2 * S;
        }
        out
    }

    /// Im lang (khong app nao) trong [from, to).
    fn quiet(d: &mut Detector, p: &mut MeetingPrefs, from: i64, to: i64) -> Vec<Alert> {
        let mut out = Vec::new();
        let mut t = from;
        while t < to {
            let mut ch = false;
            if let Some(a) = d.tick(t, &[], p, 0, &mut ch) {
                out.push(a);
            }
            t += 2 * S;
        }
        out
    }

    #[test]
    fn default_is_off() {
        // AC-N5-01.1: ban cai moi hoac nang cap, cong tac N-5 tat; file cu khong co truong nay cung tat.
        assert!(!MeetingPrefs::default().enabled);
        let from_empty: MeetingPrefs = serde_json::from_str("{}").unwrap();
        assert!(!from_empty.enabled);
        assert_eq!(from_empty.invite, Invite::None);
        let broken: MeetingPrefs = serde_json::from_str(r#"{"unknown":1}"#).unwrap();
        assert!(!broken.enabled);
    }

    #[test]
    fn detector_does_nothing_while_disabled() {
        let mut d = Detector::new(Params::default());
        let mut p = MeetingPrefs::default();
        let alerts = feed(&mut d, &mut p, MeetingApp::Zoom, 0, 10 * M);
        assert!(alerts.is_empty());
        assert!(p.recent.is_empty());
    }

    #[test]
    fn enable_needs_the_legal_acknowledgement() {
        // AC-N5-09.1: 10/10 lan khong the bat neu chua xac nhan.
        for _ in 0..10 {
            let mut p = MeetingPrefs::default();
            assert_eq!(p.set_enabled(true, false), Err("legal_required"));
            assert!(!p.enabled);
        }
        let mut p = MeetingPrefs::default();
        assert!(p.set_enabled(true, true).is_ok());
        assert!(p.enabled && p.legal_ack);
        // Da xac nhan mot lan: bat lai khong hoi lai.
        p.set_enabled(false, false).unwrap();
        assert!(p.set_enabled(true, false).is_ok());
    }

    #[test]
    fn invite_appears_only_after_first_successful_recording_and_once() {
        // AC-N5-01.2
        let mut p = MeetingPrefs::default();
        assert_eq!(p.invite, Invite::None, "chua ghi lan nao thi chua moi");
        assert!(p.note_recording_success());
        assert_eq!(p.invite, Invite::Pending);
        // Lan ghi thanh cong thu hai khi the dang cho: khong doi.
        assert!(!p.note_recording_success());
        // "De sau": khong hien lai, du ghi tiep bao nhieu lan.
        assert!(p.dismiss_invite());
        for _ in 0..3 {
            assert!(!p.note_recording_success());
            assert_eq!(p.invite, Invite::Done);
        }
    }

    #[test]
    fn invite_is_not_shown_when_already_enabled() {
        let mut p = on();
        assert!(!p.note_recording_success());
        assert_eq!(p.invite, Invite::Done);
    }

    #[test]
    fn enabling_clears_the_invite_and_disabling_clears_state() {
        let mut p = MeetingPrefs::default();
        p.note_recording_success();
        p.set_enabled(true, true).unwrap();
        assert_eq!(p.invite, Invite::Done);
        p.recent.push(5);
        p.unanswered = 2;
        p.silent = true;
        p.set_app_muted(MeetingApp::Zoom, true);
        p.set_enabled(false, false).unwrap();
        assert!(p.recent.is_empty() && p.unanswered == 0 && !p.silent);
        // AC-N5-08.6: danh sach app bi tat con lai; "Xoa du lieu" moi xoa.
        assert!(p.is_muted(MeetingApp::Zoom));
        p.clear_data();
        assert!(!p.is_muted(MeetingApp::Zoom));
    }

    #[test]
    fn allowlist_is_exact_and_closed() {
        // AC-N5-02.4
        assert_eq!(match_process("Zoom.exe"), Some(MeetingApp::Zoom));
        assert_eq!(
            match_process(r"C:\Users\x\AppData\Roaming\Zoom\bin\zoom.exe"),
            Some(MeetingApp::Zoom)
        );
        assert_eq!(match_process("ms-teams.exe"), Some(MeetingApp::Teams));
        assert_eq!(match_process("us.zoom.xos"), Some(MeetingApp::Zoom));
        assert_eq!(
            match_process("com.microsoft.teams2"),
            Some(MeetingApp::Teams)
        );
        for n in [
            "chrome.exe",
            "msedge.exe",
            "Safari",
            "firefox.exe",
            "msedgewebview2.exe",
            "spotify.exe",
            "zoomify.exe",
            "zoom.exe.bak",
            "myzoom.exe",
            "",
            "teams",
            "com.apple.Safari",
            "slack.exe",
            "discord.exe",
        ] {
            assert_eq!(match_process(n), None, "{n}");
        }
        // 50 ten ngau nhien (co dinh) khong khop.
        for i in 0..50 {
            assert_eq!(match_process(&format!("proc{i}.exe")), None);
        }
    }

    #[test]
    fn active_requires_process_and_audio() {
        // Windows: am thanh cua chinh tien trinh.
        let win = Sample {
            running: vec![MeetingApp::Zoom],
            audio_by_app: vec![MeetingApp::Zoom],
            input_in_use: None,
        };
        assert_eq!(active_apps(&win), vec![MeetingApp::Zoom]);
        // Chay nen khong am thanh: khong hop (F1).
        let idle = Sample {
            running: vec![MeetingApp::Zoom, MeetingApp::Teams],
            ..Default::default()
        };
        assert!(active_apps(&idle).is_empty());
        // macOS: thiet bi vao dang dung kem app dang chay.
        let mac = Sample {
            running: vec![MeetingApp::Teams],
            audio_by_app: vec![],
            input_in_use: Some(true),
        };
        assert_eq!(active_apps(&mac), vec![MeetingApp::Teams]);
        // Thiet bi vao dung boi app khac, khong co app hop chay: khong hop.
        let other = Sample {
            running: vec![],
            audio_by_app: vec![],
            input_in_use: Some(true),
        };
        assert!(active_apps(&other).is_empty());
        // Thiet bi vao khong dung: khong hop du app dang chay.
        let off = Sample {
            running: vec![MeetingApp::Zoom],
            audio_by_app: vec![],
            input_in_use: Some(false),
        };
        assert!(active_apps(&off).is_empty());
    }

    #[test]
    fn f5_real_meeting_gives_exactly_one_alert_after_hold() {
        let mut d = Detector::new(Params::default());
        let mut p = on();
        let a = feed(&mut d, &mut p, MeetingApp::Zoom, 0, 3 * M);
        assert_eq!(
            a,
            vec![Alert {
                app: MeetingApp::Zoom,
                system: true
            }]
        );
        assert_eq!(p.recent.len(), 1);
    }

    #[test]
    fn alert_comes_within_t_latency() {
        // AC-N5-02.2 (phan logic): tu luc co tieng toi luc nhac <= 30 s voi chu ky 2 s.
        let mut d = Detector::new(Params::default());
        let mut p = on();
        let mut t = 0;
        loop {
            let mut ch = false;
            if d.tick(t, &[MeetingApp::Teams], &mut p, 0, &mut ch)
                .is_some()
            {
                break;
            }
            t += 2 * S;
            assert!(t <= 30 * S, "qua 30 giay chua nhac");
        }
        assert!(t >= 20 * S);
    }

    #[test]
    fn f1_background_app_never_alerts() {
        let mut d = Detector::new(Params::default());
        let mut p = on();
        assert!(quiet(&mut d, &mut p, 0, 60 * M).is_empty());
    }

    #[test]
    fn f2_short_sounds_never_alert() {
        // AC-N5-05.2: 200 doan tieng dai 1 den 19 giay: 0 thong bao.
        let mut d = Detector::new(Params::default());
        let mut p = on();
        let mut t = 0;
        for i in 0..200i64 {
            let len = (1 + (i % 19)) * S;
            assert!(
                feed(&mut d, &mut p, MeetingApp::Teams, t, t + len).is_empty(),
                "doan {i}"
            );
            t += len;
            // Nghi 4 giay roi tieng lai (chuong lap lai), de mat lien tuc.
            assert!(quiet(&mut d, &mut p, t, t + 4 * S).is_empty());
            t += 4 * S;
        }
        assert!(p.recent.is_empty());
    }

    #[test]
    fn f6_short_dropout_inside_a_meeting_keeps_one_alert() {
        let mut d = Detector::new(Params::default());
        let mut p = on();
        let mut all = feed(&mut d, &mut p, MeetingApp::Zoom, 0, 60 * S);
        all.extend(quiet(&mut d, &mut p, 60 * S, 90 * S)); // mat 30 s < T_gap
        all.extend(feed(&mut d, &mut p, MeetingApp::Zoom, 90 * S, 10 * M));
        assert_eq!(all.len(), 1);
    }

    #[test]
    fn f7_second_meeting_after_gap_alerts_again() {
        let mut d = Detector::new(Params::default());
        let mut p = on();
        let mut all = feed(&mut d, &mut p, MeetingApp::Zoom, 0, 3 * M);
        all.extend(quiet(&mut d, &mut p, 3 * M, 6 * M)); // 3 phut > T_gap
                                                         // Cach thong bao truoc >= 10 phut (AC-N5-06.6): dot hop moi bat dau o 12 phut.
        all.extend(quiet(&mut d, &mut p, 6 * M, 12 * M));
        all.extend(feed(&mut d, &mut p, MeetingApp::Zoom, 12 * M, 15 * M));
        assert_eq!(all.len(), 2);
    }

    #[test]
    fn long_meeting_gets_one_alert_only() {
        // AC-N5-06.1: dot 3 gio gia lap: 1 thong bao.
        let mut d = Detector::new(Params::default());
        let mut p = on();
        let a = feed(&mut d, &mut p, MeetingApp::Teams, 0, 3 * 60 * M);
        assert_eq!(a.len(), 1);
    }

    /// `n` cuoc hop 40 giay, moi cuoc cach nhau `period`; nguoi dung luon phan hoi (de khong vao che do im lang).
    /// Tra ve cac thoi diem co thong bao he thong.
    fn meetings(d: &mut Detector, p: &mut MeetingPrefs, n: usize, period: i64) -> Vec<i64> {
        let mut got = Vec::new();
        let mut t = 0;
        for _ in 0..n {
            for a in feed(d, p, MeetingApp::Zoom, t, t + 40 * S) {
                if a.system {
                    got.push(t);
                }
                d.respond(Response::Opened, t + 40 * S, p);
            }
            quiet(d, p, t + 40 * S, t + period);
            t += period;
        }
        got
    }

    #[test]
    fn hourly_cap_is_three_and_not_queued() {
        // AC-N5-06.2: 10 cuoc hop lien tiep trong 1 gio (moi 5 phut): dung 3 thong bao (tai 0, 10, 20 phut), cac cuoc con lai bi bo.
        let mut d = Detector::new(Params::default());
        let mut p = on();
        let got = meetings(&mut d, &mut p, 10, 5 * M);
        assert_eq!(got, vec![0, 10 * M, 20 * M]);
    }

    #[test]
    fn hourly_cap_allows_again_after_the_hour() {
        let mut d = Detector::new(Params::default());
        let mut p = on();
        // Moi 10 phut mot cuoc hop trong 2 gio: 3 thong bao dau, roi tran gio chan den khi moc dau het 60 phut.
        let got = meetings(&mut d, &mut p, 12, 10 * M);
        assert_eq!(got.len(), 6, "{got:?}");
        assert_eq!(&got[..3], &[0, 10 * M, 20 * M]);
        assert!(got[3] >= 60 * M);
    }

    #[test]
    fn daily_cap_is_eight() {
        // AC-N5-06.2: 20 cuoc hop cach nhau 65 phut (khong cham tran gio) trong cung ngay: 8 thong bao.
        let mut d = Detector::new(Params::default());
        let mut p = on();
        let got = meetings(&mut d, &mut p, 20, 65 * M);
        assert_eq!(got.len(), 8, "{got:?}");
    }

    #[test]
    fn min_spacing_of_ten_minutes() {
        // AC-N5-06.6
        let mut d = Detector::new(Params::default());
        let mut p = on();
        let mut got = feed(&mut d, &mut p, MeetingApp::Zoom, 0, 60 * S);
        quiet(&mut d, &mut p, 60 * S, 5 * M);
        got.extend(feed(&mut d, &mut p, MeetingApp::Zoom, 5 * M, 6 * M)); // 5 phut sau: bi bo
        assert_eq!(got.len(), 1);
    }

    #[test]
    fn snooze_silences_for_an_hour_and_not_the_ongoing_meeting() {
        // AC-N5-06.3
        let mut d = Detector::new(Params::default());
        let mut p = on();
        assert_eq!(feed(&mut d, &mut p, MeetingApp::Zoom, 0, 60 * S).len(), 1);
        d.respond(Response::Snooze, 60 * S, &mut p);
        // Cuoc hop dang dien ra keo qua 60 phut: van khong nhac.
        assert!(feed(&mut d, &mut p, MeetingApp::Zoom, 60 * S, 120 * M).is_empty());
        // Cuoc hop moi sau do (sau khi het im 1 gio) thi nhac.
        quiet(&mut d, &mut p, 120 * M, 125 * M);
        assert_eq!(
            feed(&mut d, &mut p, MeetingApp::Zoom, 125 * M, 126 * M).len(),
            1
        );
    }

    #[test]
    fn meeting_that_starts_during_snooze_is_not_reminded_later() {
        let mut d = Detector::new(Params::default());
        let mut p = on();
        d.respond(Response::Snooze, 0, &mut p);
        assert!(feed(&mut d, &mut p, MeetingApp::Teams, 10 * S, 90 * M).is_empty());
    }

    #[test]
    fn dismiss_is_five_minutes_and_not_an_ignore() {
        // AC-N5-04.5
        let mut d = Detector::new(Params::default());
        let mut p = on();
        feed(&mut d, &mut p, MeetingApp::Zoom, 0, 60 * S);
        assert_eq!(p.unanswered, 1);
        d.respond(Response::Dismiss, 60 * S, &mut p);
        assert_eq!(p.unanswered, 0, "da phan hoi thi khong tinh bo qua");
        assert!(feed(&mut d, &mut p, MeetingApp::Zoom, 60 * S, 20 * M).is_empty());
    }

    #[test]
    fn mute_app_persists_and_other_app_still_alerts() {
        // AC-N5-06.4
        let mut d = Detector::new(Params::default());
        let mut p = on();
        assert!(d.respond(Response::Mute(MeetingApp::Zoom), 0, &mut p));
        assert!(feed(&mut d, &mut p, MeetingApp::Zoom, S, 30 * M).is_empty());
        // Qua "khoi dong lai": luu roi doc lai ba lan, van tat.
        for _ in 0..3 {
            let json = serde_json::to_string(&p).unwrap();
            p = serde_json::from_str(&json).unwrap();
            let mut d2 = Detector::new(Params::default());
            assert!(feed(&mut d2, &mut p, MeetingApp::Zoom, 0, 5 * M).is_empty());
        }
        let mut d3 = Detector::new(Params::default());
        assert_eq!(feed(&mut d3, &mut p, MeetingApp::Teams, 0, 60 * S).len(), 1);
        // Bat lai o Cai dat.
        p.set_app_muted(MeetingApp::Zoom, false);
        let mut d4 = Detector::new(Params::default());
        assert_eq!(
            feed(&mut d4, &mut p, MeetingApp::Zoom, 30 * M, 31 * M).len(),
            1
        );
    }

    #[test]
    fn three_unanswered_alerts_switch_to_silent_mode() {
        // AC-N5-06.5
        let mut d = Detector::new(Params::default());
        let mut p = on();
        let mut t = 0;
        let mut alerts = Vec::new();
        for _ in 0..5 {
            alerts.extend(feed(&mut d, &mut p, MeetingApp::Zoom, t, t + 60 * S));
            t += 60 * S;
            quiet(&mut d, &mut p, t, t + 12 * M);
            t += 12 * M;
        }
        assert!(alerts[..3].iter().all(|a| a.system), "{alerts:?}");
        assert!(
            alerts[3..].iter().all(|a| !a.system),
            "tu thong bao thu 4: chi im lang"
        );
        assert!(p.silent);
        // Bat lai thong bao.
        p.reset_silent();
        quiet(&mut d, &mut p, t, t + 3 * M);
        t += 3 * M;
        let a = feed(&mut d, &mut p, MeetingApp::Zoom, t, t + 60 * S);
        assert_eq!(a.len(), 1);
        assert!(a[0].system);
    }

    #[test]
    fn a_response_resets_the_ignore_streak() {
        let mut d = Detector::new(Params::default());
        let mut p = on();
        feed(&mut d, &mut p, MeetingApp::Zoom, 0, 60 * S);
        assert_eq!(p.unanswered, 1);
        d.respond(Response::Opened, 61 * S, &mut p);
        assert_eq!(p.unanswered, 0);
    }

    #[test]
    fn f8_recording_then_stop_mid_meeting_gives_no_more_alert() {
        let mut d = Detector::new(Params::default());
        let mut p = on();
        // Nguoi dung bam ghi: trong luc ghi, vong lap goi `note_recording` moi 2 giay, den phut 30 thi dung ghi.
        for k in 0..900 {
            d.note_recording(k * 2 * S);
        }
        // Cuoc hop van dien ra ngay sau khi dung ghi: khong nhac them.
        assert!(feed(&mut d, &mut p, MeetingApp::Zoom, 30 * M, 60 * M).is_empty());
        // Cuoc hop ket thuc roi cuoc hop moi: nhac lai.
        quiet(&mut d, &mut p, 60 * M, 70 * M);
        assert_eq!(
            feed(&mut d, &mut p, MeetingApp::Zoom, 70 * M, 71 * M).len(),
            1
        );
    }

    #[test]
    fn recording_without_a_meeting_does_not_silence_the_next_meeting() {
        let mut d = Detector::new(Params::default());
        let mut p = on();
        // Ghi 30 phut ma khong co cuoc hop nao (bo phat hien khong doc tin hieu, chi bao "dang ghi").
        for k in 0..=900 {
            d.note_recording(k * 2 * S);
        }
        assert_eq!(
            feed(&mut d, &mut p, MeetingApp::Zoom, 34 * M, 35 * M).len(),
            1
        );
    }

    #[test]
    fn no_sampling_while_recording_or_after_an_error() {
        // AC-N5-02.5 va NF-7.
        let mut d = Detector::new(Params::default());
        assert!(d.should_sample(0, false));
        assert!(
            !d.should_sample(0, true),
            "dang ghi hoac tam dung: khong doc tin hieu"
        );
        d.on_error(1000);
        assert!(!d.should_sample(1000 + 4 * M, false));
        assert!(d.should_sample(1000 + 5 * M, false));
    }

    #[test]
    fn error_injection_never_panics_and_pauses_detection() {
        // NF-7: 100 lan tiem loi, khong panic.
        let mut d = Detector::new(Params::default());
        let mut p = on();
        let mut ch = false;
        for i in 0..100i64 {
            d.on_error(i * 1000);
            assert!(d
                .tick(i * 1000 + 1, &[MeetingApp::Zoom], &mut p, 0, &mut ch)
                .is_none());
        }
    }

    #[test]
    fn simulated_100_detections_never_start_a_recording() {
        // AC-N5-04.1: bo phat hien chi sinh `Alert`; khong co kieu tra ve nao la "bat dau ghi".
        // Kiem tra o muc kieu: moi ket qua cua `tick` la `Option<Alert>` va `Alert` chi co `app` + `system`.
        for k in 0..100 {
            let mut d = Detector::new(Params::default());
            let mut p = on();
            let alerts = feed(&mut d, &mut p, MeetingApp::Zoom, k * 1000, k * 1000 + 5 * M);
            for a in alerts {
                // Dong bo cau truc: them mot truong kieu "start" vao `Alert` se lam test nay khong bien dich.
                let Alert { app: _, system: _ } = a;
            }
        }
    }

    #[test]
    fn silent_alerts_do_not_count_toward_caps() {
        let mut d = Detector::new(Params::default());
        let mut p = on();
        p.silent = true;
        let mut ch = false;
        let mut t = 0;
        let mut got = 0;
        while t < 60 * S {
            if let Some(a) = d.tick(t, &[MeetingApp::Zoom], &mut p, 0, &mut ch) {
                assert!(!a.system);
                got += 1;
            }
            t += 2 * S;
        }
        assert_eq!(got, 1);
        assert!(p.recent.is_empty());
    }

    #[test]
    fn recent_older_than_a_day_is_pruned() {
        let mut p = on();
        let mut d = Detector::new(Params::default());
        p.recent = vec![0, 1000];
        let mut ch = false;
        d.tick(25 * 3_600_000, &[], &mut p, 0, &mut ch);
        assert!(p.recent.is_empty());
        assert!(ch);
    }

    #[test]
    fn disabling_resets_detector_state() {
        // AC-N5-01.4
        let mut d = Detector::new(Params::default());
        let mut p = on();
        feed(&mut d, &mut p, MeetingApp::Zoom, 0, 10 * S);
        d.reset();
        let mut p2 = on();
        // Sau reset, tinh lai t_hold tu dau: o giay 10 chua du 20 giay.
        assert!(feed(&mut d, &mut p2, MeetingApp::Zoom, 12 * S, 30 * S).is_empty());
        assert_eq!(
            feed(&mut d, &mut p2, MeetingApp::Zoom, 30 * S, 40 * S).len(),
            1
        );
    }

    #[test]
    fn same_scenarios_give_same_result_on_either_platform() {
        // AC-N5-02.6: nguon gia kieu Windows va kieu macOS cho cung ket qua.
        let win = |on: bool| Sample {
            running: vec![MeetingApp::Zoom],
            audio_by_app: if on { vec![MeetingApp::Zoom] } else { vec![] },
            input_in_use: None,
        };
        let mac = |on: bool| Sample {
            running: vec![MeetingApp::Zoom],
            audio_by_app: vec![],
            input_in_use: Some(on),
        };
        for src in [&win as &dyn Fn(bool) -> Sample, &mac] {
            let mut d = Detector::new(Params::default());
            let mut p = on();
            let mut n = 0;
            let mut ch = false;
            for k in 0..60 {
                let t = k * 2 * S;
                if d.tick(t, &active_apps(&src(true)), &mut p, 0, &mut ch)
                    .is_some()
                {
                    n += 1;
                }
            }
            assert_eq!(n, 1);
        }
    }

    #[test]
    fn alert_texts_never_contain_titles() {
        // AC-N5-03.1: chi co ten app (khong dich), khong tieu de cuoc hop hay ten nguoi.
        for a in MeetingApp::ALL {
            assert!(matches!(a.display(), "Zoom" | "Teams"));
            assert_eq!(MeetingApp::from_id(a.id()), Some(a));
        }
        assert_eq!(MeetingApp::from_id("webex"), None);
    }
}
