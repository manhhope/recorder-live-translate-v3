//! Gop cac dong da chot thanh dong HIEN THI dai hon (cua so ghi va cua so phu de), khong dong vao store.
//!
//! Soniox chot mot dong moi lan co `<end>` nen dong thuong chi 5-12 tu. Store van giu DUNG mot hang moi mau (AC-55.1);
//! o day chi doi cach hien: cac mau lien nhau, cung nguon, cung ngon ngu, nghi khong qua `pause` va chua toi `max_words`
//! duoc noi vao mot dong, dong do duoc GUI LAI voi cung `caption_line_id` nen giao dien thay tai cho.
//! Dung `TranscriptLineMerger` cua rlt-segment (cung bo gop bien ban) nen hai noi cung quy tac; cau hinh doc tu
//! `settings.segment_*`. `merge_mode = none` tra ve dung hanh vi cu (mot mau = mot dong).

use rlt_core::StoredLine;
use rlt_segment::{
    MergeMode, TranscriptFragment, TranscriptLine, TranscriptLineMerger, LINE_TYPE_SPEECH,
};
use std::collections::HashSet;

/// Cau hinh gop dong hien thi (`settings.segment_*`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DisplayMergeCfg {
    pub max_words: usize,
    pub pause_seconds: f64,
    pub max_duration_seconds: f64,
    pub mode: MergeMode,
}

impl Default for DisplayMergeCfg {
    /// Giong mac dinh bien ban: 70 tu, nghi 10 giay, tran 60 giay, ghep theo cau.
    fn default() -> Self {
        Self {
            max_words: 70,
            pause_seconds: 10.0,
            max_duration_seconds: 60.0,
            mode: MergeMode::Sentence,
        }
    }
}

impl DisplayMergeCfg {
    /// Doc `settings`; thieu hang hoac loi thi dung mac dinh (khong lam hong phien ghi).
    pub fn from_settings(store: &rlt_store::Store) -> Self {
        let row = store.conn().query_row(
            "SELECT segment_max_words, segment_pause_seconds, segment_max_duration_seconds, segment_merge_mode FROM settings WHERE settings_id = 1",
            [],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?, r.get::<_, String>(3)?)),
        );
        match row {
            Ok((w, p, d, m)) => Self {
                max_words: w.max(1) as usize,
                pause_seconds: p as f64,
                max_duration_seconds: d as f64,
                mode: match m.as_str() {
                    "none" => MergeMode::None,
                    "pause" => MergeMode::Pause,
                    _ => MergeMode::Sentence,
                },
            },
            Err(_) => Self::default(),
        }
    }
}

/// Mot dong hien thi da gop. `fragment_*` la chu cua CHINH mau vua chot (de giao dien cat phan nay khoi chu tam).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayLine {
    pub caption_line_id: i64,
    pub seq: i64,
    pub offset_ms: i64,
    pub source_lang: String,
    pub source_text: String,
    pub translated_text: Option<String>,
    pub fragment_source: String,
    pub fragment_translation: Option<String>,
    /// Khoa nguoi noi cua dong (moi mau trong mot dong hien thi cung khoa, xem `TranscriptLineMerger`); `None` = khong nhan.
    pub speaker_key: Option<String>,
    /// Id cac dong da luu (caption_lines) cua dong hien thi nay: sua nhan nguoi noi ap cho tung dong da luu (N-3).
    pub fragment_ids: Vec<i64>,
    /// Gop bit (OR) cac co "doan" cua cac mau trong dong (SPEAKER_GUESS_*); 0 = chac chan.
    pub speaker_guess: u8,
}

pub struct DisplayMerger {
    merger: TranscriptLineMerger,
    guesses: std::collections::HashMap<i64, u8>,
    used: HashSet<i64>,
    open_id: i64,
    next_synthetic: i64,
}

impl DisplayMerger {
    pub fn new(cfg: DisplayMergeCfg) -> Self {
        Self {
            merger: TranscriptLineMerger::new(
                cfg.max_words,
                cfg.pause_seconds,
                cfg.max_duration_seconds,
                cfg.mode,
            ),
            guesses: std::collections::HashMap::new(),
            used: HashSet::new(),
            open_id: 0,
            next_synthetic: -1,
        }
    }

    /// Doi cau hinh giua phien: bo gop moi bat dau tu cau ke tiep (dong dang mo giu nguyen, khong bi goi lai), id da dung van nho.
    pub fn reconfigure(&mut self, cfg: DisplayMergeCfg) {
        self.merger = TranscriptLineMerger::new(
            cfg.max_words,
            cfg.pause_seconds,
            cfg.max_duration_seconds,
            cfg.mode,
        );
    }

    /// Nhan mot dong da ghi vao store, tra cac dong hien thi can gui (dong dang mo duoc gui lai cung id, roi dong moi).
    pub fn push(&mut self, l: &StoredLine) -> Vec<DisplayLine> {
        let frag = TranscriptFragment {
            id: l.caption_line_id,
            seq: l.seq as i32,
            line_type: LINE_TYPE_SPEECH.to_string(),
            source: l.source.to_string(),
            offset_ms: l.offset_ms,
            end_offset_ms: l.end_offset_ms,
            source_lang: Some(l.source_lang.clone()),
            source_text: Some(l.source_text.clone()),
            translated_text: l.translated_text.clone(),
            speaker_key: l.speaker_key.clone(),
        };
        self.guesses.insert(l.caption_line_id, l.speaker_guess);
        let update = self.merger.push(frag);
        let mut out = Vec::new();
        let guesses = &self.guesses;
        let mk = |id: i64, line: &TranscriptLine| DisplayLine {
            caption_line_id: id,
            seq: line.last().seq as i64,
            offset_ms: line.offset_ms(),
            source_lang: line
                .first()
                .source_lang
                .clone()
                .unwrap_or_else(|| l.source_lang.clone()),
            source_text: line.source_text.clone().unwrap_or_default(),
            translated_text: line.translated_text.clone(),
            fragment_source: l.source_text.clone(),
            fragment_translation: l.translated_text.clone(),
            speaker_key: line.first().speaker_key.clone(),
            fragment_ids: line.fragments.iter().map(|f| f.id).collect(),
            speaker_guess: line
                .fragments
                .iter()
                .fold(0u8, |a, f| a | guesses.get(&f.id).copied().unwrap_or(0)),
        };
        if let Some(r) = &update.replaced {
            out.push(mk(self.open_id, r));
        }
        for line in &update.appended {
            // Id nguyen mau dau tien; mau bi tach thanh nhieu dong (hoac trung id) thi cap id am de khong de len nhau.
            let first = line.first().id;
            let id = if self.used.insert(first) {
                first
            } else {
                let id = self.next_synthetic;
                self.next_synthetic -= 1;
                id
            };
            self.open_id = id;
            out.push(mk(id, line));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sl(
        id: i64,
        source: &'static str,
        lang: &str,
        off: i64,
        end: i64,
        text: &str,
        tr: Option<&str>,
    ) -> StoredLine {
        StoredLine {
            caption_line_id: id,
            seq: id,
            source,
            offset_ms: off,
            end_offset_ms: Some(end),
            source_lang: lang.into(),
            source_text: text.into(),
            translated_text: tr.map(Into::into),
            speaker_key: None,
            speaker_guess: 0,
        }
    }

    fn spk(mut l: StoredLine, key: &str) -> StoredLine {
        l.speaker_key = Some(key.into());
        l
    }

    #[test]
    fn short_lines_join_in_place_with_the_same_id() {
        let mut m = DisplayMerger::new(DisplayMergeCfg::default());
        let a = m.push(&sl(1, "mic", "en", 0, 2_000, "Hello there.", Some("Ola.")));
        assert_eq!(a.len(), 1);
        assert_eq!(
            (a[0].caption_line_id, a[0].source_text.as_str()),
            (1, "Hello there.")
        );
        let b = m.push(&sl(
            2,
            "mic",
            "en",
            2_500,
            4_000,
            "How are you?",
            Some("Como esta?"),
        ));
        assert_eq!(b.len(), 1, "gop vao dong dang mo, khong them dong");
        assert_eq!(
            b[0].caption_line_id, 1,
            "cung id nen giao dien thay tai cho"
        );
        assert_eq!(b[0].source_text, "Hello there. How are you?");
        assert_eq!(b[0].translated_text.as_deref(), Some("Ola. Como esta?"));
        assert_eq!(
            b[0].fragment_source, "How are you?",
            "giao dien chi cat mau vua chot khoi chu tam"
        );
        assert_eq!(b[0].fragment_translation.as_deref(), Some("Como esta?"));
    }

    #[test]
    fn long_pause_starts_a_new_line() {
        let mut m = DisplayMerger::new(DisplayMergeCfg::default());
        m.push(&sl(1, "mic", "en", 0, 2_000, "One.", None));
        let b = m.push(&sl(2, "mic", "en", 13_000, 14_000, "Two.", None));
        assert_eq!(b.len(), 1);
        assert_eq!(
            (b[0].caption_line_id, b[0].source_text.as_str()),
            (2, "Two.")
        );
    }

    #[test]
    fn different_source_or_language_never_join() {
        let mut m = DisplayMerger::new(DisplayMergeCfg::default());
        m.push(&sl(1, "mic", "en", 0, 1_000, "From mic.", None));
        let b = m.push(&sl(2, "system", "en", 1_500, 2_500, "From system.", None));
        assert_eq!(b[0].caption_line_id, 2);
        let c = m.push(&sl(3, "system", "pt", 3_000, 4_000, "Do sistema.", None));
        assert_eq!(c[0].caption_line_id, 3);
    }

    #[test]
    fn alternating_speakers_never_share_a_display_line_even_with_short_pauses() {
        let mut m = DisplayMerger::new(DisplayMergeCfg::default());
        let a1 = m.push(&spk(
            sl(1, "mic", "en", 0, 1_000, "Hello.", None),
            "mix:0:1",
        ));
        let b1 = m.push(&spk(
            sl(2, "mic", "en", 1_200, 2_000, "Hi there.", None),
            "mix:0:2",
        ));
        let a2 = m.push(&spk(
            sl(3, "mic", "en", 2_200, 3_000, "How are you?", None),
            "mix:0:1",
        ));
        let b2 = m.push(&spk(
            sl(4, "mic", "en", 3_200, 4_000, "Fine.", None),
            "mix:0:2",
        ));
        for (d, id) in [(&a1, 1), (&b1, 2), (&a2, 3), (&b2, 4)] {
            assert_eq!(d.len(), 1, "moi cau mot dong moi, khong thay the dong cu");
            assert_eq!(d[0].caption_line_id, id);
        }
        assert_eq!(b1[0].source_text, "Hi there.");
        assert_eq!(a2[0].speaker_key.as_deref(), Some("mix:0:1"));
        assert_eq!(b2[0].speaker_key.as_deref(), Some("mix:0:2"));
    }

    #[test]
    fn consecutive_sentences_of_one_speaker_join_and_a_new_speaker_cuts_the_open_line() {
        let mut m = DisplayMerger::new(DisplayMergeCfg::default());
        m.push(&spk(
            sl(1, "mic", "en", 0, 1_000, "One.", Some("Um.")),
            "mix:0:1",
        ));
        let b = m.push(&spk(
            sl(2, "mic", "en", 1_500, 2_500, "Two.", Some("Dois.")),
            "mix:0:1",
        ));
        assert_eq!(
            (
                b[0].caption_line_id,
                b[0].source_text.as_str(),
                b[0].speaker_key.as_deref()
            ),
            (1, "One. Two.", Some("mix:0:1"))
        );
        let c = m.push(&spk(
            sl(3, "mic", "en", 2_800, 3_500, "Three.", None),
            "mix:0:2",
        ));
        assert_eq!(
            (c.len(), c[0].caption_line_id, c[0].source_text.as_str()),
            (1, 3, "Three.")
        );
        let d = m.push(&spk(
            sl(4, "mic", "en", 3_700, 4_500, "Four.", None),
            "mix:0:2",
        ));
        assert_eq!(
            (d[0].caption_line_id, d[0].source_text.as_str()),
            (3, "Three. Four.")
        );
    }

    #[test]
    fn reconfigure_applies_from_the_next_sentence_and_keeps_the_open_line_as_it_was() {
        let mut m = DisplayMerger::new(DisplayMergeCfg::default());
        m.push(&sl(1, "mic", "en", 0, 1_000, "One.", None));
        m.reconfigure(DisplayMergeCfg {
            mode: MergeMode::None,
            ..Default::default()
        });
        let b = m.push(&sl(2, "mic", "en", 1_500, 2_500, "Two.", None));
        assert_eq!(
            (b.len(), b[0].caption_line_id, b[0].source_text.as_str()),
            (1, 2, "Two."),
            "tat gop giua phien: cau ke tiep la dong moi"
        );
        m.reconfigure(DisplayMergeCfg::default());
        let c = m.push(&sl(3, "mic", "en", 3_000, 4_000, "Three.", None));
        assert_eq!(
            (c[0].caption_line_id, c[0].source_text.as_str()),
            (3, "Three."),
            "bat lai: dong moi, khong noi nguoc vao dong cu"
        );
        let d = m.push(&sl(4, "mic", "en", 4_500, 5_500, "Four.", None));
        assert_eq!(
            (d[0].caption_line_id, d[0].source_text.as_str()),
            (3, "Three. Four.")
        );
    }

    #[test]
    fn lines_without_speaker_keys_keep_merging_as_before() {
        let mut m = DisplayMerger::new(DisplayMergeCfg::default());
        m.push(&sl(1, "mic", "en", 0, 1_000, "A.", None));
        let b = m.push(&sl(2, "mic", "en", 1_500, 2_500, "B.", None));
        assert_eq!((b[0].caption_line_id, b[0].speaker_key.clone()), (1, None));
    }

    #[test]
    fn mode_none_keeps_one_line_per_segment() {
        let mut m = DisplayMerger::new(DisplayMergeCfg {
            mode: MergeMode::None,
            ..Default::default()
        });
        m.push(&sl(1, "mic", "en", 0, 1_000, "A.", None));
        let b = m.push(&sl(2, "mic", "en", 1_500, 2_500, "B.", None));
        assert_eq!(
            (b.len(), b[0].caption_line_id, b[0].source_text.as_str()),
            (1, 2, "B.")
        );
    }

    #[test]
    fn a_line_that_would_pass_the_cap_starts_a_new_line_instead_of_growing() {
        let cfg = DisplayMergeCfg {
            max_words: 30,
            ..Default::default()
        };
        let mut m = DisplayMerger::new(cfg);
        let words = |n: usize, p: &str| {
            (0..n)
                .map(|i| format!("{p}{i}"))
                .collect::<Vec<_>>()
                .join(" ")
        };
        m.push(&sl(
            1,
            "mic",
            "en",
            0,
            5_000,
            &format!("{}.", words(20, "a")),
            None,
        ));
        let b = m.push(&sl(
            2,
            "mic",
            "en",
            5_500,
            10_000,
            &format!("{}.", words(20, "b")),
            None,
        ));
        assert_eq!(b.len(), 1);
        assert_eq!(
            b[0].caption_line_id, 2,
            "20 + 20 > 30 nen cau sau mo dong moi, dong 1 giu nguyen"
        );
        assert_eq!(b[0].source_text.split_whitespace().count(), 20);
    }

    #[test]
    fn one_segment_over_the_cap_splits_into_distinct_ids() {
        let cfg = DisplayMergeCfg {
            max_words: 30,
            ..Default::default()
        };
        let mut m = DisplayMerger::new(cfg);
        let text = (0..75)
            .map(|i| format!("w{i}"))
            .collect::<Vec<_>>()
            .join(" ");
        let out = m.push(&sl(1, "mic", "en", 0, 20_000, &text, None));
        assert!(out.len() >= 3);
        let ids: HashSet<i64> = out.iter().map(|d| d.caption_line_id).collect();
        assert_eq!(ids.len(), out.len(), "moi dong mot id rieng");
        assert_eq!(out[0].caption_line_id, 1);
        assert!(
            out[1..].iter().all(|d| d.caption_line_id < 0),
            "id am cho phan tach de khong dung id store"
        );
    }
}
