use super::*;

const MIN: i64 = 60_000;
const DAY: i64 = 24 * 60 * MIN;

fn zoom_call() -> Result<RawSignal, SignalError> {
    Ok(RawSignal {
        running: vec!["zoom.exe".into()],
        audio: vec!["zoom.exe".into()],
        input_in_use: None,
    })
}

fn silence() -> Result<RawSignal, SignalError> {
    Ok(RawSignal::default())
}

fn enabled_core() -> Core {
    let mut c = Core::new(MeetingPrefs::default());
    c.set_enabled(true, true).unwrap();
    c
}

/// Chay `secs` giay tin hieu `sig` moi 2 giay tu `t0`; tra ve cac loi nhac nhan duoc.
fn run(
    c: &mut Core,
    t0: i64,
    secs: i64,
    busy: bool,
    sig: fn() -> Result<RawSignal, SignalError>,
) -> Vec<Alert> {
    let mut out = Vec::new();
    let mut t = t0;
    while t <= t0 + secs * 1000 {
        if let Some(a) = c.step(t, busy, 0, sig).alert {
            out.push(a);
        }
        t += 2000;
    }
    out
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rlt-meet-{}-{}", std::process::id(), name));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn feature_is_off_by_default_and_nothing_runs() {
    // AC-N5-01.1: mac dinh tat, o ca loi, kho luu va trang thai tai len tu thu muc trong.
    assert!(!MeetingPrefs::default().enabled);
    let st = MeetingState::load(tmp("default"));
    let c = st.core();
    assert!(!c.prefs.enabled && !c.prefs.legal_ack);
    assert_eq!(c.prefs.invite, Invite::None);
    drop(c);
    // chua bat thi khong doc tin hieu, du co cuoc hop that
    let mut c = Core::new(MeetingPrefs::default());
    let mut read_calls = 0;
    for i in 0..100 {
        c.step(i * 2000, false, 0, || {
            read_calls += 1;
            zoom_call()
        });
    }
    assert_eq!(read_calls, 0);
    assert!(c.pending.is_none());
}

#[test]
fn enabling_requires_the_legal_ack_and_turning_off_clears_state() {
    let mut c = Core::new(MeetingPrefs::default());
    assert_eq!(c.set_enabled(true, false), Err("legal_required"));
    assert!(!c.prefs.enabled);
    c.set_enabled(true, true).unwrap();
    assert!(c.prefs.enabled && c.prefs.legal_ack);
    run(&mut c, 0, 60, false, zoom_call);
    assert!(c.pending.is_some());
    c.set_enabled(false, false).unwrap();
    assert!(!c.prefs.enabled && c.pending.is_none() && c.prefs.recent.is_empty());
    // lan bat sau da xac nhan roi: khong can xac nhan lai
    c.set_enabled(true, false).unwrap();
}

#[test]
fn a_meeting_raises_one_reminder_after_t_hold_and_never_a_recording() {
    // AC-N5-02.1 + AC-N5-06.1: du 20 s thi mot loi nhac, ca cuoc hop dai 3 gio chi mot.
    let mut c = enabled_core();
    let alerts = run(&mut c, 0, 3 * 3600, false, zoom_call);
    assert_eq!(alerts.len(), 1);
    assert_eq!(alerts[0].app, MeetingApp::Zoom);
    assert!(alerts[0].system);
    assert_eq!(c.pending.map(|p| p.app), Some(MeetingApp::Zoom));
}

#[test]
fn a_hundred_detections_only_raise_reminders_and_no_code_path_starts_a_session() {
    // AC-N5-04.1: 100 phat hien gia lap cho 100 loi nhac (khi khong bi tran chan) va khong dong nao bat dau ghi.
    let mut c = enabled_core();
    c.prefs.silent = true; // nhac im lang: tran gio/ngay khong ap, de dem du 100
    let mut alerts = 0;
    let mut t = 0;
    for _ in 0..100 {
        alerts += run(&mut c, t, 60, false, zoom_call).len();
        t += 60_000 + 3 * MIN;
        run(&mut c, t - 3 * MIN, 3 * 60, false, silence);
    }
    assert_eq!(alerts, 100);
    // Phan ma san xuat cua module (truoc `mod tests`) khong goi bat ky ham bat dau ghi nao cua phien.
    let src = include_str!("mod.rs");
    let prod = &src[..src.find("#[cfg(test)]\nmod tests;").unwrap()];
    for forbidden in [
        "session_start",
        "start_session",
        "svc.start",
        ".start(",
        "recStartReq",
        "SessionService::start",
    ] {
        assert!(
            !prod.contains(forbidden),
            "module N-5 khong duoc goi `{forbidden}`"
        );
    }
    assert!(
        prod.contains("svc.state()"),
        "module chi duoc doc trang thai phien"
    );
}

#[test]
fn nothing_is_read_while_recording_or_paused() {
    // AC-N5-02.5
    let mut c = enabled_core();
    let mut reads = 0;
    for i in 0..100 {
        let out = c.step(i * 2000, true, 0, || {
            reads += 1;
            zoom_call()
        });
        assert!(out.alert.is_none());
    }
    assert_eq!(reads, 0);
}

#[test]
fn recording_in_a_meeting_does_not_remind_for_that_meeting_but_a_later_one_does() {
    // F8: ghi roi dung giua cuoc hop, khong nhac them; cuoc hop SAU do van duoc nhac.
    let mut c = enabled_core();
    run(&mut c, 0, 10, true, zoom_call); // dang ghi
    assert!(run(&mut c, 12_000, 120, false, zoom_call).is_empty());
    run(&mut c, 140_000, 5 * 60, false, silence); // het cuoc hop
    let later = run(&mut c, 20 * MIN, 60, false, zoom_call);
    assert_eq!(later.len(), 1);
}

#[test]
fn a_new_recording_clears_the_pending_card() {
    let mut c = enabled_core();
    run(&mut c, 0, 60, false, zoom_call);
    assert!(c.pending.is_some());
    let out = c.step(70_000, true, 0, zoom_call);
    assert!(out.pending_changed && c.pending.is_none());
}

#[test]
fn processes_outside_the_allowlist_never_raise_anything() {
    // AC-N5-02.4
    let mut c = enabled_core();
    let names = [
        "chrome.exe",
        "msedge.exe",
        "Safari",
        "firefox.exe",
        "spotify.exe",
        "zoom.exe.bak",
        "notzoom.exe",
    ];
    for n in names {
        let sig = move || {
            Ok(RawSignal {
                running: vec![n.into()],
                audio: vec![n.into()],
                input_in_use: Some(true),
            })
        };
        let mut t = 0;
        while t < 10 * MIN {
            assert!(c.step(t, false, 0, sig).alert.is_none(), "{n}");
            t += 2000;
        }
    }
}

#[test]
fn a_signal_error_backs_off_five_minutes_and_does_not_panic() {
    // NF-7
    let mut c = enabled_core();
    let out = c.step(0, false, 0, || Err(SignalError("boom".into())));
    assert!(out.alert.is_none());
    let mut reads = 0;
    let mut t = 2000;
    while t < 5 * MIN {
        c.step(t, false, 0, || {
            reads += 1;
            zoom_call()
        });
        t += 2000;
    }
    assert_eq!(reads, 0, "khong doc lai trong 5 phut nghi");
    assert_eq!(run(&mut c, 5 * MIN + 2000, 60, false, zoom_call).len(), 1);
}

#[test]
fn pending_expires_when_the_meeting_is_gone_for_t_gap() {
    let mut c = enabled_core();
    run(&mut c, 0, 60, false, zoom_call);
    assert!(c.pending.is_some());
    run(&mut c, 62_000, 60, false, silence);
    assert!(c.pending.is_some(), "chua qua t_gap");
    run(&mut c, 122_000, 100, false, silence);
    assert!(c.pending.is_none());
}

#[test]
fn snooze_dismiss_and_mute_clear_the_pending_reminder_and_mute_persists() {
    let mut c = enabled_core();
    run(&mut c, 0, 60, false, zoom_call);
    c.respond("opened", None, 61_000).unwrap();
    assert!(c.pending.is_some(), "mo the thi con the");
    c.respond("snooze", None, 62_000).unwrap();
    assert!(c.pending.is_none());
    assert!(c.detector.snoozed_until(63_000).is_some());
    assert!(c.respond("bogus", None, 0).is_err());
    assert!(c.respond("mute", None, 0).is_err(), "khong co app de tat");
    c.respond("mute", Some(MeetingApp::Zoom), 64_000).unwrap();
    assert!(c.prefs.is_muted(MeetingApp::Zoom));
}

#[test]
fn prefs_survive_three_restarts_and_the_invite_is_shown_once() {
    // AC-N5-01.2 + AC-N5-06.4: 3 lan khoi dong lai.
    let dir = tmp("restart");
    let path = dir.join(PREFS_FILE);
    let mut p = MeetingPrefs::default();
    assert!(p.note_recording_success());
    save_prefs(&path, &p);
    assert_eq!(load_prefs(&path).invite, Invite::Pending);
    // Bam "De sau"
    let mut p = load_prefs(&path);
    assert!(p.dismiss_invite());
    p.set_app_muted(MeetingApp::Teams, true);
    save_prefs(&path, &p);
    for _ in 0..3 {
        let mut p = load_prefs(&path);
        assert_eq!(p.invite, Invite::Done);
        assert!(!p.note_recording_success(), "khong dat lai the moi");
        assert!(p.is_muted(MeetingApp::Teams));
        assert!(!p.enabled);
        save_prefs(&path, &p);
    }
}

#[test]
fn corrupt_prefs_file_falls_back_to_off() {
    let dir = tmp("corrupt");
    std::fs::write(dir.join(PREFS_FILE), b"{ not json").unwrap();
    assert!(!load_prefs(&dir.join(PREFS_FILE)).enabled);
}

#[test]
fn prefs_file_holds_only_the_minimum_and_no_meeting_history() {
    // AC-N5-08.4
    let mut p = MeetingPrefs::default();
    p.set_enabled(true, true).unwrap();
    p.set_app_muted(MeetingApp::Zoom, true);
    let v: serde_json::Value = serde_json::to_value(&p).unwrap();
    let mut keys: Vec<_> = v.as_object().unwrap().keys().cloned().collect();
    keys.sort();
    assert_eq!(
        keys,
        [
            "enabled",
            "invite",
            "legal_ack",
            "muted_apps",
            "recent",
            "silent",
            "unanswered"
        ]
    );
}

#[test]
fn the_view_names_only_allowlisted_apps_and_no_titles() {
    let mut c = enabled_core();
    run(&mut c, 0, 60, false, zoom_call);
    let v = view_of(&c, NotifPermission::Denied, 61_000);
    assert_eq!(v.pending_app, Some("zoom"));
    assert_eq!(v.permission, "denied");
    let json = serde_json::to_string(&v).unwrap();
    for banned in ["zoom.exe", "title", "window"] {
        assert!(!json.contains(banned), "{banned}");
    }
}

#[test]
fn to_sample_drops_unknown_names_and_dedups() {
    let raw = RawSignal {
        running: vec![
            "zoom.exe".into(),
            "ZOOM.EXE".into(),
            "evil.exe".into(),
            "us.zoom.xos".into(),
        ],
        audio: vec![
            "C:\\Program Files\\Microsoft\\ms-teams.exe".into(),
            "x".into(),
        ],
        input_in_use: Some(true),
    };
    let s = to_sample(&raw);
    assert_eq!(s.running, vec![MeetingApp::Zoom]);
    assert_eq!(s.audio_by_app, vec![MeetingApp::Teams]);
}

#[test]
fn caps_hold_through_the_core_loop() {
    // AC-N5-06.2: 10 cuoc hop lien tiep trong 1 gio -> dung 3 thong bao he thong. Dat lai K_ignore moi lan nguoi dung phan hoi.
    let mut c = enabled_core();
    let mut system_alerts = 0;
    for i in 0..10 {
        let t0 = i * 6 * MIN;
        for a in run(&mut c, t0, 60, false, zoom_call) {
            if a.system {
                system_alerts += 1;
            }
            c.respond("opened", Some(MeetingApp::Zoom), t0 + 61_000)
                .unwrap();
        }
        run(&mut c, t0 + 3 * MIN, 150, false, silence);
    }
    assert_eq!(system_alerts, 3);
    let _ = DAY;
}
