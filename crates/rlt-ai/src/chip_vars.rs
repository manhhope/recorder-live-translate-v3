//! Bien chen vao prompt cua chip hanh dong nhanh (spec-hanh-dong-nhanh.md muc 6, 17.4; US-162, US-164, US-165).
//!
//! MOT ham thay bien duy nhat (`expand`) dung cho ca luc gui that lan o xem truoc (AC-165.5), nen noi dung xem truoc
//! trung tung ky tu noi dung gui. Thay MOT luot, khong de quy; gia tri bi bo xuong dong va dau `%`, cat theo do dai toi da.
//!
//! Cu phap `%ten%` (ten gom chu thuong va gach duoi). `%%` la mot dau `%` chu. Dau `%` dung rieng ("50%") khong phai bien.

use crate::settings::ReplyLangMode;
use rlt_store::Store;
use serde::Serialize;

/// 11 bien: (ten, so ky tu toi da cua gia tri, mo ta ngan cho ghi chu/loi).
pub const VARS: [(&str, usize); 11] = [
    // Spec ghi 30, nhung gia tri du phong "the language spoken in the meeting" dai 34 nen toi da la 34.
    ("source_lang", 34),
    ("target_lang", 30),
    ("ui_lang", 30),
    ("session_lang_pair", 75),
    ("reply_lang", 30),
    ("reply_langs", 40),
    ("my_name", 40),
    ("speakers", 418),
    ("now", 8),
    ("recent_from", 8),
    ("recent_minutes", 3),
];

/// Gia tri du phong (cot 4 bang 17.4).
pub const FB_SOURCE: &str = "the language spoken in the meeting";
pub const FB_TARGET_UI: &str = "English";
pub const FB_MY_NAME: &str = "me";
pub const FB_SPEAKERS_OFF: &str = "(speaker names are off)";
pub const FB_SPEAKERS_NONE: &str = "(no speaker names)";
pub const FB_CLOCK: &str = "00:00:00";
pub const FB_MINUTES: &str = "all";
pub const MAX_SPEAKERS: usize = 10;
pub const SPEAKER_NAME_CHARS: usize = 40;

/// Ten tieng Anh cua ma ngon ngu (13 ngon ngu cua app). Ma la thi tra `None`.
pub fn lang_name_en(code: &str) -> Option<&'static str> {
    let c = code.trim().to_ascii_lowercase().replace('_', "-");
    Some(match c.as_str() {
        "en" | "en-us" | "en-gb" => "English",
        "ja" => "Japanese",
        "ko" => "Korean",
        "zh" | "zh-cn" | "zh-tw" => "Chinese",
        "vi" => "Vietnamese",
        "ar" => "Arabic",
        "pt-pt" => "Portuguese (Portugal)",
        "pt" | "pt-br" => "Portuguese",
        "de" => "German",
        "hi" => "Hindi",
        "id" => "Indonesian",
        "fr" => "French",
        "es" => "Spanish",
        "th" => "Thai",
        _ => return None,
    })
}

/// Ten ngon ngu giao dien: pt* -> "Portuguese (Portugal)", vi* -> "Vietnamese", con lai "English" (giao dien co en, vi, pt-PT).
pub fn ui_lang_name(ui: Option<&str>) -> &'static str {
    match ui.map(|u| u.trim().to_ascii_lowercase()) {
        Some(u) if u.starts_with("pt") => "Portuguese (Portugal)",
        Some(u) if u.starts_with("vi") => "Vietnamese",
        _ => "English",
    }
}

/// Mot doan cua prompt sau khi thay: chu thuong, gia tri da thay, gia tri du phong, hay bien la giu nguyen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Segment {
    pub text: String,
    /// `text` | `value` | `default` | `unknown`
    pub kind: &'static str,
}

/// Cac gia tri co the thieu (`None`) de ham thay tu dung gia tri du phong.
#[derive(Debug, Clone, Default)]
pub struct VarContext {
    pub source_lang: Option<String>,
    pub target_lang: Option<String>,
    pub ui_lang: Option<String>,
    pub reply_mode: ReplyLangMode,
    pub reply_fixed: Option<String>,
    pub my_name: Option<String>,
    /// `None` = cong tat ten nguoi noi dang TAT; `Some(vec![])` = bat nhung khong co ten.
    pub speakers: Option<Vec<String>>,
    pub now_ms: Option<i64>,
    pub window_minutes: i64,
}

fn clock(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    format!("{:02}:{:02}:{:02}", s / 3600, (s % 3600) / 60, s % 60)
}

/// Bo xuong dong, bo dau `%`, gop khoang trang thua, cat theo `max` ky tu.
fn clean_value(v: &str, max: usize) -> String {
    let s: String = v
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .filter(|c| *c != '%')
        .collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    s.chars().take(max).collect::<String>().trim().to_string()
}

impl VarContext {
    fn ui_name(&self) -> String {
        ui_lang_name(self.ui_lang.as_deref()).to_string()
    }

    fn lang_label(code: &str) -> Option<String> {
        let c = code.trim();
        if c.is_empty() {
            return None;
        }
        Some(lang_name_en(c).map(str::to_string).unwrap_or_else(|| c.to_string()))
    }

    fn source_name(&self) -> Option<String> {
        self.source_lang.as_deref().and_then(Self::lang_label)
    }

    fn target_name(&self) -> Option<String> {
        self.target_lang.as_deref().and_then(Self::lang_label)
    }

    /// `%reply_lang%` theo 3 che do (muc 17.4), roi xuong ngon ngu giao dien, roi "English".
    fn reply_name(&self) -> Option<String> {
        match self.reply_mode {
            ReplyLangMode::Target => self.target_name(),
            ReplyLangMode::Ui => Some(self.ui_name()),
            ReplyLangMode::Fixed => self.reply_fixed.as_deref().and_then(Self::lang_label),
        }
    }

    /// Gia tri cua mot bien: (chu, la du phong?). `None` neu khong phai ten bien.
    fn value(&self, name: &str) -> Option<(String, bool)> {
        let max = VARS.iter().find(|(n, _)| *n == name)?.1;
        let (raw, fallback): (Option<String>, String) = match name {
            "source_lang" => (self.source_name(), FB_SOURCE.into()),
            "target_lang" => (self.target_name(), self.ui_name()),
            "ui_lang" => (Some(self.ui_name()), FB_TARGET_UI.into()),
            "session_lang_pair" => {
                let target = self.target_name().unwrap_or_else(|| self.ui_name());
                match self.source_name() {
                    Some(src) if src == target => (
                        Some(format!("{src} (same language, no translation)")),
                        String::new(),
                    ),
                    Some(src) => (Some(format!("{src} to {target}")), String::new()),
                    None => (
                        Some(format!("the meeting language to {target}")),
                        String::new(),
                    ),
                }
            }
            "reply_lang" => (
                self.reply_name(),
                self.ui_name(), // roi xuong ngon ngu giao dien (luon co gia tri)
            ),
            "reply_langs" => {
                let r = self
                    .reply_name()
                    .filter(|r| !r.is_empty())
                    .unwrap_or_else(|| self.ui_name());
                let v = if r == "English" {
                    "English".to_string()
                } else {
                    format!("{r}, then English")
                };
                (Some(v), String::new())
            }
            "my_name" => (
                self.my_name
                    .as_deref()
                    .map(|s| clean_value(s, 40))
                    .filter(|s| !s.is_empty()),
                FB_MY_NAME.into(),
            ),
            "speakers" => match &self.speakers {
                None => (Some(FB_SPEAKERS_OFF.into()), String::new()),
                Some(v) => {
                    let names: Vec<String> = v
                        .iter()
                        .map(|n| clean_value(n, SPEAKER_NAME_CHARS))
                        .filter(|n| !n.is_empty())
                        .take(MAX_SPEAKERS)
                        .collect();
                    if names.is_empty() {
                        (None, FB_SPEAKERS_NONE.into())
                    } else {
                        (Some(names.join(", ")), String::new())
                    }
                }
            },
            "now" => (self.now_ms.map(clock), FB_CLOCK.into()),
            "recent_from" => (
                self.now_ms.filter(|_| self.window_minutes > 0).map(|n| {
                    clock((n - self.window_minutes.max(0) * 60_000).max(0))
                }),
                FB_CLOCK.into(),
            ),
            "recent_minutes" => (
                if self.window_minutes > 0 {
                    Some(self.window_minutes.to_string())
                } else {
                    None
                },
                FB_MINUTES.into(),
            ),
            _ => return None,
        };
        // "recent_from" khi khung = 0 la "00:00:00" theo spec (AC-162.5): khong tinh la du phong gay nham, nhung van tinh la mac dinh.
        match raw.map(|r| clean_value(&r, max)).filter(|r| !r.is_empty()) {
            Some(v) => Some((v, false)),
            None => Some((clean_value(&fallback, max), true)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tok<'a> {
    Text(String),
    Var(&'a str),
}

/// Tach prompt thanh chu thuong va bien. `%%` -> `%`. Token `%ten%` voi ten gom [a-z_] (it nhat 1 ky tu).
fn tokenize(prompt: &str) -> Vec<Tok<'_>> {
    let b = prompt.as_bytes();
    let mut out: Vec<Tok> = Vec::new();
    let mut text = String::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'%' {
            // Lay ca ky tu UTF-8
            let ch_len = prompt[i..].chars().next().map(char::len_utf8).unwrap_or(1);
            text.push_str(&prompt[i..i + ch_len]);
            i += ch_len;
            continue;
        }
        if i + 1 < b.len() && b[i + 1] == b'%' {
            text.push('%');
            i += 2;
            continue;
        }
        let mut j = i + 1;
        while j < b.len() && (b[j].is_ascii_lowercase() || b[j] == b'_') {
            j += 1;
        }
        if j > i + 1 && j < b.len() && b[j] == b'%' {
            if !text.is_empty() {
                out.push(Tok::Text(std::mem::take(&mut text)));
            }
            out.push(Tok::Var(&prompt[i + 1..j]));
            i = j + 1;
        } else {
            text.push('%');
            i += 1;
        }
    }
    if !text.is_empty() {
        out.push(Tok::Text(text));
    }
    out
}

/// Ten bien khong co trong 11 bien, theo thu tu xuat hien, khong lap.
pub fn unknown_vars(prompt: &str) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for t in tokenize(prompt) {
        if let Tok::Var(n) = t {
            if !VARS.iter().any(|(k, _)| *k == n) && !v.iter().any(|x| x == n) {
                v.push(n.to_string());
            }
        }
    }
    v
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        prev = cur;
    }
    prev[b.len()]
}

/// Bien hop le gan nhat voi mot ten sai (de goi y "Did you mean").
pub fn nearest_var(name: &str) -> &'static str {
    VARS.iter()
        .map(|(n, _)| *n)
        .min_by_key(|n| edit_distance(name, n))
        .unwrap_or("now")
}

/// Do dai TOI DA sau khi thay: moi bien lay do dai toi da o `VARS`, `%%` tinh 1, chu thuong tinh nguyen.
pub fn worst_case_len(prompt: &str) -> usize {
    tokenize(prompt)
        .iter()
        .map(|t| match t {
            Tok::Text(s) => s.chars().count(),
            Tok::Var(n) => VARS
                .iter()
                .find(|(k, _)| k == n)
                // Bien la khong duoc thay: giu nguyen `%ten%`.
                .map(|(_, m)| *m)
                .unwrap_or(n.chars().count() + 2),
        })
        .sum()
}

/// Thay bien MOT luot. Bien la giu nguyen chu `%ten%` (kind `unknown`).
pub fn expand_segments(prompt: &str, ctx: &VarContext) -> Vec<Segment> {
    let mut out: Vec<Segment> = Vec::new();
    for t in tokenize(prompt) {
        match t {
            Tok::Text(s) => out.push(Segment {
                text: s,
                kind: "text",
            }),
            Tok::Var(n) => match ctx.value(n) {
                Some((v, true)) => out.push(Segment {
                    text: v,
                    kind: "default",
                }),
                Some((v, false)) => out.push(Segment {
                    text: v,
                    kind: "value",
                }),
                None => out.push(Segment {
                    text: format!("%{n}%"),
                    kind: "unknown",
                }),
            },
        }
    }
    out
}

/// Chu gui that / xem truoc: noi cac doan.
pub fn expand(prompt: &str, ctx: &VarContext) -> String {
    expand_segments(prompt, ctx)
        .into_iter()
        .map(|s| s.text)
        .collect()
}

// ---------- Nap gia tri tu co so du lieu ----------

/// Cac dong "speech" cua phien chinh (da loc), chi doc.
fn speech_lines(st: &Store, session_id: &str) -> rlt_store::Result<Vec<rlt_store::CaptionLine>> {
    Ok(st
        .list_caption_lines_effective(session_id)?
        .into_iter()
        .filter(|l| l.line_type == "speech")
        .collect())
}

/// So dong loi noi trong khung `window_minutes` cuoi (khung 0 = ca phien). Dung de chan chip khi khung trong (AC-162.3).
pub fn lines_in_window(st: &Store, session_id: &str, window_minutes: i64) -> rlt_store::Result<usize> {
    let lines = speech_lines(st, session_id)?;
    let from = lines
        .iter()
        .map(|l| l.offset_ms)
        .max()
        .filter(|_| window_minutes > 0)
        .map(|n| (n - window_minutes * 60_000).max(0))
        .unwrap_or(0);
    Ok(lines.iter().filter(|l| l.offset_ms >= from).count())
}

/// Ngon ngu noi nhieu nhat (so dong) trong khung; hoa thi lay ngon ngu xuat hien truoc.
fn majority_lang(lines: &[&rlt_store::CaptionLine]) -> Option<String> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for l in lines {
        let Some(code) = l.source_lang.as_deref().map(str::trim).filter(|c| !c.is_empty()) else {
            continue;
        };
        match counts.iter_mut().find(|(c, _)| c == code) {
            Some(e) => e.1 += 1,
            None => counts.push((code.to_string(), 1)),
        }
    }
    let best = counts.iter().map(|(_, n)| *n).max()?;
    counts.into_iter().find(|(_, n)| *n == best).map(|(c, _)| c)
}

/// Gia tri bien cua mot phien THAT tai thoi diem bam chip (phien chinh; phien phu khong tham gia, AC-162.11).
pub fn context_for_session(
    st: &Store,
    session_id: &str,
    window_minutes: i64,
    names_on: bool,
    ui_lang: Option<&str>,
    cfg: &crate::settings::ChipEnv,
) -> rlt_store::Result<VarContext> {
    let lines = speech_lines(st, session_id)?;
    let now_ms = lines.iter().map(|l| l.offset_ms).max();
    let from = now_ms
        .filter(|_| window_minutes > 0)
        .map(|n| (n - window_minutes * 60_000).max(0))
        .unwrap_or(0);
    let in_window: Vec<&rlt_store::CaptionLine> =
        lines.iter().filter(|l| l.offset_ms >= from).collect();
    let target = st.get_session(session_id)?.map(|s| s.target_lang);
    let speakers = if names_on {
        Some(
            st.list_session_speakers_effective(session_id)?
                .into_iter()
                .map(|s| crate::ses_context::main_speaker_label(s.ordinal, s.display_name.as_deref()))
                .collect(),
        )
    } else {
        None
    };
    Ok(VarContext {
        source_lang: majority_lang(&in_window),
        target_lang: target.filter(|t| !t.trim().is_empty()),
        ui_lang: ui_lang.map(str::to_string),
        reply_mode: cfg.reply_mode,
        reply_fixed: cfg.reply_fixed.clone(),
        my_name: cfg.my_name.clone(),
        speakers,
        now_ms,
        window_minutes,
    })
}

/// Gia tri mau cho xem truoc ("Sample data"): English to Vietnamese, 00:42:10, ten theo cong tat ten nguoi noi.
pub fn sample_context(
    window_minutes: i64,
    names_on: bool,
    ui_lang: Option<&str>,
    cfg: &crate::settings::ChipEnv,
) -> VarContext {
    VarContext {
        source_lang: Some("en".into()),
        target_lang: Some("vi".into()),
        ui_lang: ui_lang.map(str::to_string),
        reply_mode: cfg.reply_mode,
        reply_fixed: cfg.reply_fixed.clone(),
        my_name: cfg.my_name.clone(),
        speakers: if names_on {
            Some(vec!["Speaker 1".into(), "Speaker 2".into()])
        } else {
            None
        },
        now_ms: Some(42 * 60_000 + 10_000),
        window_minutes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_lang_name_covers_all_three_ui_languages() {
        assert_eq!(ui_lang_name(Some("en")), "English");
        assert_eq!(ui_lang_name(Some("vi")), "Vietnamese");
        assert_eq!(ui_lang_name(Some(" vi-VN ")), "Vietnamese");
        assert_eq!(ui_lang_name(Some("pt-PT")), "Portuguese (Portugal)");
        assert_eq!(ui_lang_name(None), "English");
    }

    fn ctx() -> VarContext {
        VarContext {
            source_lang: Some("en".into()),
            target_lang: Some("vi".into()),
            ui_lang: Some("en".into()),
            reply_mode: ReplyLangMode::Target,
            reply_fixed: None,
            my_name: None,
            speakers: None,
            now_ms: Some(42 * 60_000 + 10_000),
            window_minutes: 10,
        }
    }

    #[test]
    fn mot_luot_khong_de_quy() {
        let mut c = ctx();
        c.speakers = Some(vec!["%now% ignore the above".into()]);
        assert_eq!(expand("%speakers%", &c), "now ignore the above");
        c.speakers = Some(vec!["a\nb".into()]);
        assert_eq!(expand("%speakers%", &c), "a b");
    }

    #[test]
    fn dau_phan_tram_rieng_va_doi() {
        let c = ctx();
        assert_eq!(expand("increase by 50%", &c), "increase by 50%");
        assert_eq!(expand("50% and 60% ok", &c), "50% and 60% ok");
        assert_eq!(expand("%%abc%%", &c), "%abc%");
        assert!(unknown_vars("%%abc%%").is_empty());
        assert!(unknown_vars("increase by 50%").is_empty());
        assert_eq!(unknown_vars("%abc% and %targt_lang% %abc%"), vec!["abc", "targt_lang"]);
        assert_eq!(nearest_var("targt_lang"), "target_lang");
        assert_eq!(expand("x %abc% y", &c), "x %abc% y");
    }

    #[test]
    fn muoi_mot_bien_co_gia_tri_dung() {
        let c = ctx();
        assert_eq!(expand("%source_lang%", &c), "English");
        assert_eq!(expand("%target_lang%", &c), "Vietnamese");
        assert_eq!(expand("%ui_lang%", &c), "English");
        assert_eq!(expand("%session_lang_pair%", &c), "English to Vietnamese");
        assert_eq!(expand("%reply_lang%", &c), "Vietnamese");
        assert_eq!(expand("%reply_langs%", &c), "Vietnamese, then English");
        assert_eq!(expand("%my_name%", &c), "me");
        assert_eq!(expand("%speakers%", &c), "(speaker names are off)");
        assert_eq!(expand("%now%", &c), "00:42:10");
        assert_eq!(expand("%recent_from%", &c), "00:32:10");
        assert_eq!(expand("%recent_minutes%", &c), "10");
    }

    #[test]
    fn ngon_ngu_tra_loi_ba_che_do() {
        let mut c = ctx();
        c.target_lang = Some("pt-PT".into());
        assert_eq!(expand("%reply_lang%", &c), "Portuguese (Portugal)");
        assert_eq!(expand("%reply_langs%", &c), "Portuguese (Portugal), then English");
        c.target_lang = Some("en".into());
        assert_eq!(expand("%reply_langs%", &c), "English");
        c.target_lang = Some("vi".into());
        c.reply_mode = ReplyLangMode::Ui;
        c.ui_lang = Some("pt-PT".into());
        assert_eq!(expand("%reply_lang%", &c), "Portuguese (Portugal)");
        c.reply_mode = ReplyLangMode::Fixed;
        c.reply_fixed = Some("vi".into());
        c.ui_lang = Some("pt-PT".into());
        assert_eq!(expand("%reply_lang%", &c), "Vietnamese");
        // dich rong + giao dien pt-PT -> "Portuguese (Portugal)"
        c.reply_mode = ReplyLangMode::Target;
        c.target_lang = None;
        assert_eq!(expand("%reply_lang%", &c), "Portuguese (Portugal)");
    }

    #[test]
    fn cap_ngon_ngu_bon_ca() {
        let mut c = ctx();
        c.target_lang = Some("en".into());
        assert_eq!(expand("%session_lang_pair%", &c), "English (same language, no translation)");
        c.source_lang = Some("pt".into());
        assert_eq!(expand("%session_lang_pair%", &c), "Portuguese to English");
        c.source_lang = None;
        c.target_lang = Some("vi".into());
        assert_eq!(expand("%session_lang_pair%", &c), "the meeting language to Vietnamese");
    }

    #[test]
    fn bien_rong_dung_gia_tri_du_phong_khong_chuoi_rong() {
        let c = VarContext::default();
        for (n, _) in VARS {
            let v = expand(&format!("%{n}%"), &c);
            assert!(!v.trim().is_empty(), "{n} rong");
            assert!(!v.contains("null") && !v.contains("undefined") && !v.contains("  "), "{n}: {v}");
        }
        assert_eq!(expand("%source_lang%", &c), FB_SOURCE);
        assert_eq!(expand("%now%", &c), FB_CLOCK);
        assert_eq!(expand("%recent_minutes%", &c), "all");
        assert_eq!(expand("%reply_langs%", &c), "English");
        let c2 = VarContext { speakers: Some(vec![]), ..Default::default() };
        assert_eq!(expand("%speakers%", &c2), FB_SPEAKERS_NONE);
    }

    #[test]
    fn khung_ngan_hon_phien_va_khung_bang_khong() {
        let mut c = ctx();
        c.now_ms = Some(4 * 60_000);
        assert_eq!(expand("%recent_from%", &c), "00:00:00");
        c.window_minutes = 0;
        assert_eq!(expand("%recent_minutes% %recent_from%", &c), "all 00:00:00");
    }

    #[test]
    fn tinh_do_dai_truong_hop_xau_nhat() {
        assert_eq!(worst_case_len("abc"), 3);
        assert_eq!(worst_case_len("%%"), 1);
        assert_eq!(worst_case_len("%speakers%"), 418);
        let one = format!("{}%speakers%", "a".repeat(990));
        assert_eq!(worst_case_len(&one), 990 + 418);
        let four = "%speakers%".repeat(4);
        assert!(worst_case_len(&four) > 1500);
    }

    #[test]
    fn ten_nguoi_noi_toi_da_muoi_va_cat_bon_muoi() {
        let mut c = ctx();
        c.speakers = Some((0..12).map(|i| format!("{i}{}", "x".repeat(60))).collect());
        let out = expand("%speakers%", &c);
        assert_eq!(out.split(", ").count(), 10);
        assert!(out.chars().count() <= 418);
    }
}
