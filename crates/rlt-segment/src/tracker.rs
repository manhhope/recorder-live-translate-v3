use crate::sentence::sentences;
use crate::speaker::{push_token, resolve_label_guess, PrevLabel, SmoothingConfig, SpeakerSpan};
use crate::token::{SttToken, TranslationStatus};

/// Một đoạn đã có endpoint, kèm mốc đo (ms). `stream_start_ms` = start_ms của token nguồn final đầu đoạn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletedSegment {
    pub segment_index: i32,
    pub source_lang: Option<String>,
    pub stream_end_ms: Option<i64>,
    pub stt_final_at: i64,
    pub translation_received_at: Option<i64>,
    pub source_text: String,
    pub translated_text: String,
    pub stream_start_ms: Option<i64>,
    /// Nhãn người nói đã làm mượt của cả câu (ADR-20). `None` khi cờ tắt, không có token nào mang nhãn,
    /// hoặc không kế thừa được. Nhãn chỉ có nghĩa trong MỘT luồng Soniox.
    pub speaker_label: Option<String>,
    /// Nhãn thô theo token (đã gộp đoạn liền nhau cùng nhãn) để lưu lại, chỉnh thuật toán sau khỏi thu âm lại.
    pub speaker_spans: Vec<SpeakerSpan>,
    /// Cờ "đoán" của nhãn (N-3, AC-N3-06.1): các bit `GUESS_*` của `speaker`. 0 = chắc hoặc không có nhãn.
    pub speaker_guess: u8,
}

/// Chữ đang nói dở (token non-final của Soniox) cộng phần đã final nhưng chưa thành đoạn hoàn chỉnh.
/// Soniox gửi lại TOÀN BỘ phần non-final mỗi lô, nên chữ tạm là thay thế chứ không phải nối thêm.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LiveCaption {
    pub source: String,
    pub translation: String,
    pub lang: Option<String>,
    pub start_ms: Option<i64>,
    pub end_ms: Option<i64>,
}

#[derive(Default)]
struct Open {
    source: String,
    translation: String,
    lang_counts: Vec<(String, u32)>, // giữ thứ tự xuất hiện đầu tiên như Dictionary của .NET
    first_lang: Option<String>,
    stream_start_ms: Option<i64>,
    stream_end_ms: Option<i64>,
    stt_final_at: Option<i64>,
    translation_at: Option<i64>,
    first_translation_at: Option<i64>,
    index: i32,
    speaker_spans: Vec<SpeakerSpan>,
}

/// Ghép token Soniox thành đoạn theo token `<end>` (port `SegmentTracker` của .NET, giữ nguyên B-15 và AC-24.4).
/// Dịch đến TRƯỚC `<end>`: đoạn đóng ở `<end>`. Dịch đến SAU `<end>`: đoạn chờ dịch, đóng khi đoạn kế bắt đầu,
/// khi gặp `<end>` của đoạn kế, hoặc khi `flush`.
#[derive(Default)]
pub struct SegmentTracker {
    next_index: i32,
    current: Open,
    awaiting: Option<Open>,
    held: Option<Open>,
    // Chữ tạm (non-final) của đoạn đang mở; xoá khi gặp `<end>` final.
    live_non_final: String,
    live_non_final_translation: String,
    live_lang: Option<String>,
    live_start_ms: Option<i64>,
    live_end_ms: Option<i64>,
    live_dirty: bool,
    last_live: Option<LiveCaption>,
    /// Câu liền trước (đã gán nhãn) trong luồng hiện tại; xoá ở `flush` vì luồng mới không liên hệ nhãn với luồng cũ.
    prev_speaker: Option<PrevLabel>,
    smoothing: SmoothingConfig,
}

impl SegmentTracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Đổi ngưỡng làm mượt nhãn người nói (mặc định xem `SmoothingConfig::default`).
    pub fn with_smoothing(mut self, cfg: SmoothingConfig) -> Self {
        self.smoothing = cfg;
        self
    }

    /// Chữ dịch final đã nhận cho đoạn đang mở (chưa `<end>`).
    pub fn current_translation(&self) -> &str {
        &self.current.translation
    }

    pub fn on_tokens(&mut self, tokens: &[SttToken], now_ms: i64) -> Vec<CompletedSegment> {
        let mut done = Vec::new();
        self.track_live(tokens);
        for t in tokens {
            if !t.is_final {
                continue;
            }
            if t.is_endpoint() {
                if self.current.source.is_empty() {
                    continue;
                }
                if let Some(held) = self.held.take() {
                    done.push(resolve_held(held, &mut self.current));
                }
                self.current.index = self.next_index;
                self.next_index += 1;
                self.current.stt_final_at = Some(now_ms);
                if let Some(a) = self.awaiting.take() {
                    done.push(close(a));
                }
                let finished = std::mem::take(&mut self.current);
                if finished.translation_at.is_some() {
                    done.push(close(finished));
                } else {
                    self.awaiting = Some(finished);
                }
            } else if t.translation_status == TranslationStatus::Translation {
                let target = self.awaiting.as_mut().unwrap_or(&mut self.current);
                target.translation.push_str(&t.text);
                target.translation_at = Some(now_ms);
                target.first_translation_at.get_or_insert(now_ms);
            } else {
                if let Some(a) = self.awaiting.take() {
                    if a.translation_at.is_none() {
                        self.held = Some(a);
                    } else {
                        done.push(close(a));
                    }
                }
                let cur = &mut self.current;
                cur.source.push_str(&t.text);
                if let Some(lang) = &t.language {
                    cur.first_lang.get_or_insert_with(|| lang.clone());
                    match cur.lang_counts.iter_mut().find(|(l, _)| l == lang) {
                        Some((_, n)) => *n += 1,
                        None => cur.lang_counts.push((lang.clone(), 1)),
                    }
                }
                if cur.stream_start_ms.is_none() {
                    cur.stream_start_ms = t.start_ms;
                }
                if t.end_ms.is_some() {
                    cur.stream_end_ms = t.end_ms;
                }
                cur.stt_final_at = Some(now_ms);
                // Chỉ tin nhãn trên token nguồn (nhánh này không gồm token dịch); câu dịch kế thừa nhãn câu gốc.
                push_token(
                    &mut cur.speaker_spans,
                    t.speaker.as_deref(),
                    t.start_ms,
                    t.end_ms,
                    &t.text,
                );
            }
        }
        for seg in &mut done {
            self.assign_speaker(seg);
        }
        done
    }

    /// Gán nhãn cho đoạn vừa chốt theo thứ tự chốt, nhìn lùi (câu trước), không nhìn tới.
    fn assign_speaker(&mut self, seg: &mut CompletedSegment) {
        let resolved = resolve_label_guess(
            &seg.speaker_spans,
            seg.stream_start_ms,
            self.prev_speaker.as_ref(),
            &self.smoothing,
        );
        seg.speaker_guess = resolved.as_ref().map_or(0, |(_, g)| *g);
        seg.speaker_label = resolved.map(|(l, _)| l);
        if let Some(label) = &seg.speaker_label {
            self.prev_speaker = Some(PrevLabel {
                label: label.clone(),
                end_ms: seg.stream_end_ms,
            });
        }
    }

    /// Cập nhật chữ tạm theo lô token (port `HandleBatch` của .NET, AC-02.2 và AC-24.1). Lô không có token loại nào
    /// thì giữ phần non-final cũ của loại đó; `<end>` final xoá chữ tạm.
    fn track_live(&mut self, tokens: &[SttToken]) {
        let mut non_final = String::new();
        let mut non_final_tr = String::new();
        let (mut any_source, mut any_tr) = (false, false);
        for t in tokens {
            if t.translation_status == TranslationStatus::Translation {
                any_tr = true;
                if !t.is_final {
                    non_final_tr.push_str(&t.text);
                }
                continue;
            }
            if t.is_endpoint() {
                if t.is_final {
                    self.clear_live();
                    any_source = false;
                    any_tr = false;
                    non_final.clear();
                    non_final_tr.clear();
                    self.live_dirty = true;
                }
                continue;
            }
            if !t.is_final {
                non_final.push_str(&t.text);
            }
            if self.live_start_ms.is_none() {
                self.live_start_ms = t.start_ms;
            }
            if t.end_ms.is_some() {
                self.live_end_ms = t.end_ms;
            }
            if t.language.is_some() {
                self.live_lang = t.language.clone();
            }
            any_source = true;
        }
        if any_source {
            self.live_non_final = non_final;
        }
        if any_tr {
            self.live_non_final_translation = non_final_tr;
        }
        if any_source || any_tr {
            self.live_dirty = true;
        }
    }

    fn clear_live(&mut self) {
        self.live_non_final.clear();
        self.live_non_final_translation.clear();
        self.live_lang = None;
        self.live_start_ms = None;
        self.live_end_ms = None;
    }

    /// Chữ chưa thành đoạn hoàn chỉnh, theo thứ tự: đoạn giữ, đoạn chờ dịch, đoạn đang mở (cộng chữ non-final).
    /// Gọi SAU `on_tokens` (đoạn vừa hoàn chỉnh đã bị lấy ra nên không còn trong đây).
    pub fn live(&self) -> Option<LiveCaption> {
        let mut source: Vec<&str> = Vec::new();
        let mut translation: Vec<&str> = Vec::new();
        let mut start = None;
        for o in [self.held.as_ref(), self.awaiting.as_ref()]
            .into_iter()
            .flatten()
        {
            if start.is_none() {
                start = o.stream_start_ms;
            }
            source.push(o.source.trim());
            translation.push(o.translation.trim());
        }
        let cur_source = format!("{}{}", self.current.source, self.live_non_final);
        let cur_tr = format!(
            "{}{}",
            self.current.translation, self.live_non_final_translation
        );
        source.push(cur_source.trim());
        translation.push(cur_tr.trim());
        let join = |v: Vec<&str>| {
            v.into_iter()
                .filter(|p| !p.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        };
        let source = join(source);
        if source.is_empty() {
            return None;
        }
        Some(LiveCaption {
            source,
            translation: join(translation),
            lang: self
                .live_lang
                .clone()
                .or_else(|| self.current.first_lang.clone()),
            start_ms: start
                .or(self.live_start_ms)
                .or(self.current.stream_start_ms),
            end_ms: self.live_end_ms.or(self.current.stream_end_ms),
        })
    }

    /// Thay đổi chữ tạm kể từ lần gọi trước: `None` = không đổi; `Some(None)` = xoá; `Some(Some(l))` = chữ mới.
    /// Gọi SAU `on_tokens`. Chữ trùng lần trước thì không báo lại (tránh nhấp nháy và tin thừa).
    pub fn take_live_update(&mut self) -> Option<Option<LiveCaption>> {
        if !std::mem::take(&mut self.live_dirty) {
            return None;
        }
        let now = self.live();
        if now == self.last_live {
            return None;
        }
        self.last_live = now.clone();
        Some(now)
    }

    /// Gọi khi luồng kết thúc: trả đoạn giữ, đoạn chờ dịch và đoạn đang mở chưa có `<end>`.
    pub fn flush(&mut self) -> Vec<CompletedSegment> {
        let mut rest = Vec::new();
        if let Some(held) = self.held.take() {
            rest.push(resolve_held(held, &mut self.current));
        }
        if let Some(a) = self.awaiting.take() {
            rest.push(close(a));
        }
        if !self.current.source.is_empty() {
            self.current.index = self.next_index;
            self.next_index += 1;
            rest.push(close(std::mem::take(&mut self.current)));
        }
        self.current = Open::default();
        self.clear_live();
        self.live_dirty = true;
        for seg in &mut rest {
            self.assign_speaker(seg);
        }
        // Hết luồng: nhãn luồng sau không liên hệ với nhãn luồng này (R-S3), nên không kế thừa qua đây.
        self.prev_speaker = None;
        rest
    }
}

/// Số câu dịch vượt số câu gốc của đoạn kế thì các câu thừa ở đầu thuộc đoạn giữ (AC-24.4).
fn resolve_held(mut held: Open, next: &mut Open) -> CompletedSegment {
    let parts = sentences(&next.translation);
    let src_count = sentences(&next.source).len().max(1);
    if parts.len() > src_count {
        let extra = parts.len() - src_count;
        held.translation.push_str(&parts[..extra].join(" "));
        held.translation_at = next.first_translation_at;
        next.translation = parts[extra..].join(" ");
    }
    close(held)
}

fn close(o: Open) -> CompletedSegment {
    CompletedSegment {
        segment_index: o.index,
        source_lang: segment_lang(&o),
        stream_end_ms: o.stream_end_ms,
        stt_final_at: o.stt_final_at.unwrap_or_default(),
        translation_received_at: o.translation_at,
        source_text: o.source,
        translated_text: o.translation,
        stream_start_ms: o.stream_start_ms,
        speaker_label: None,
        speaker_spans: o.speaker_spans,
        speaker_guess: 0,
    }
}

/// Ngôn ngữ đoạn = ngôn ngữ của đa số token nguồn; hoà thì lấy ngôn ngữ xuất hiện trước.
fn segment_lang(o: &Open) -> Option<String> {
    let mut best = o.first_lang.clone();
    let mut best_count = best
        .as_ref()
        .and_then(|b| o.lang_counts.iter().find(|(l, _)| l == b))
        .map_or(0, |(_, n)| *n);
    for (lang, count) in &o.lang_counts {
        if *count > best_count {
            best = Some(lang.clone());
            best_count = *count;
        }
    }
    best
}

#[cfg(test)]
mod live_tests {
    use super::*;

    fn src(text: &str, fin: bool, start: i64) -> SttToken {
        SttToken {
            text: text.into(),
            start_ms: Some(start),
            end_ms: Some(start + 100),
            is_final: fin,
            language: Some("en".into()),
            translation_status: TranslationStatus::Original,
            speaker: None,
        }
    }
    fn tr(text: &str, fin: bool) -> SttToken {
        SttToken {
            text: text.into(),
            start_ms: None,
            end_ms: None,
            is_final: fin,
            language: Some("pt".into()),
            translation_status: TranslationStatus::Translation,
            speaker: None,
        }
    }
    fn end() -> SttToken {
        SttToken {
            text: END_TEXT.into(),
            start_ms: None,
            end_ms: None,
            is_final: true,
            language: None,
            translation_status: TranslationStatus::None,
            speaker: None,
        }
    }
    fn live(t: &mut SegmentTracker) -> Option<(String, String)> {
        t.take_live_update()
            .flatten()
            .map(|l| (l.source, l.translation))
    }

    use crate::token::END_TEXT;

    #[test]
    fn non_final_source_and_translation_show_immediately_and_are_replaced_not_appended() {
        let mut t = SegmentTracker::new();
        assert!(t.on_tokens(&[src("Hel", false, 0)], 1).is_empty());
        assert_eq!(live(&mut t), Some(("Hel".into(), "".into())));
        t.on_tokens(&[src("Hello wor", false, 0), tr("Ol", false)], 2);
        assert_eq!(live(&mut t), Some(("Hello wor".into(), "Ol".into())));
        // Soniox gửi lại cả phần non-final: thay chứ không nối.
        t.on_tokens(&[src("Hello world", false, 0), tr("Olá mun", false)], 3);
        assert_eq!(live(&mut t), Some(("Hello world".into(), "Olá mun".into())));
    }

    #[test]
    fn final_tokens_stay_and_non_final_tail_follows() {
        let mut t = SegmentTracker::new();
        t.on_tokens(&[src("Good ", true, 0), src("morn", false, 100)], 1);
        assert_eq!(live(&mut t), Some(("Good morn".into(), "".into())));
        t.on_tokens(&[src("morning", true, 100), src(" every", false, 200)], 2);
        assert_eq!(live(&mut t), Some(("Good morning every".into(), "".into())));
    }

    #[test]
    fn batch_without_a_kind_keeps_the_previous_non_final_of_that_kind() {
        let mut t = SegmentTracker::new();
        t.on_tokens(&[src("Hello", false, 0), tr("Ola", false)], 1);
        t.take_live_update();
        // Lô chỉ có chữ gốc mới: dịch tạm cũ được giữ.
        t.on_tokens(&[src("Hello there", false, 0)], 2);
        assert_eq!(live(&mut t), Some(("Hello there".into(), "Ola".into())));
    }

    #[test]
    fn identical_partial_is_not_reported_twice() {
        let mut t = SegmentTracker::new();
        t.on_tokens(&[src("Hi", false, 0)], 1);
        assert!(t.take_live_update().is_some());
        t.on_tokens(&[src("Hi", false, 0)], 2);
        assert_eq!(t.take_live_update(), None);
    }

    #[test]
    fn end_with_translation_completes_segment_and_clears_live() {
        let mut t = SegmentTracker::new();
        t.on_tokens(&[src("Hello", false, 0)], 1);
        t.take_live_update();
        let done = t.on_tokens(&[src("Hello.", true, 0), tr("Ola.", true), end()], 2);
        assert_eq!(done.len(), 1);
        assert_eq!(
            t.take_live_update(),
            Some(None),
            "chữ tạm phải bị xoá sau khi đoạn chốt"
        );
    }

    #[test]
    fn sentence_waiting_for_translation_stays_visible_until_its_segment_closes() {
        let mut t = SegmentTracker::new();
        // `<end>` đến trước bản dịch: đoạn chờ dịch, chữ của nó vẫn hiện (không biến mất rồi hiện lại).
        let done = t.on_tokens(&[src("One.", true, 0), end()], 1);
        assert!(done.is_empty());
        assert_eq!(live(&mut t), Some(("One.".into(), "".into())));
        // Dịch non-final của câu đó, rồi câu sau bắt đầu nói: hai câu cùng hiện, đúng thứ tự.
        t.on_tokens(&[tr("Um", false), src("Two", false, 500)], 2);
        let l = t.take_live_update().flatten().unwrap();
        assert!(
            l.source.starts_with("One.") && l.source.ends_with("Two"),
            "{}",
            l.source
        );
        // Dịch final tới: đoạn 1 chốt, phần còn lại chỉ là câu 2.
        let done = t.on_tokens(&[tr("Um.", true), src("Two.", true, 500), end()], 3);
        assert_eq!(done.len(), 1);
        assert_eq!(done[0].source_text, "One.");
    }

    fn spk(text: &str, start: i64, end: i64, speaker: Option<&str>) -> SttToken {
        SttToken {
            text: text.into(),
            start_ms: Some(start),
            end_ms: Some(end),
            is_final: true,
            language: Some("en".into()),
            translation_status: TranslationStatus::Original,
            speaker: speaker.map(Into::into),
        }
    }
    fn label_of(t: &mut SegmentTracker, toks: &[SttToken]) -> Option<String> {
        let mut all = toks.to_vec();
        all.push(tr("Ok.", true));
        all.push(end());
        let done = t.on_tokens(&all, 1);
        assert_eq!(done.len(), 1);
        done[0].speaker_label.clone()
    }

    #[test]
    fn segment_gets_the_majority_label_and_keeps_raw_spans() {
        let mut t = SegmentTracker::new();
        let done = t.on_tokens(
            &[
                spk("Good ", 0, 2000, Some("1")),
                spk("morning ", 2000, 4000, Some("1")),
                spk("sir.", 4000, 4300, Some("2")),
                tr("Bom dia.", true),
                end(),
            ],
            1,
        );
        assert_eq!(done.len(), 1);
        assert_eq!(done[0].speaker_label.as_deref(), Some("1"));
        assert_eq!(done[0].speaker_spans.len(), 2, "luu tho: hai doan 1 va 2");
        assert_eq!(done[0].speaker_spans[0].label, "1");
        assert_eq!(done[0].speaker_spans[0].end_ms, Some(4000));
    }

    #[test]
    fn segment_carries_the_guess_flag_and_it_is_zero_without_a_label() {
        let done = SegmentTracker::new().on_tokens(
            &[spk("Hi there friend ", 0, 4000, Some("1")), tr("Ola.", true), end()],
            1,
        );
        assert_eq!(done[0].speaker_guess, 0, "mot nhan ro rang: khong doan");
        let done = SegmentTracker::new().on_tokens(
            &[
                spk("Hi there friend of mine ", 0, 3000, Some("1")),
                spk("ok then sure ", 3000, 4300, Some("2")),
                tr("Ola.", true),
                end(),
            ],
            1,
        );
        assert_eq!(done[0].speaker_guess, crate::speaker::GUESS_MINORITY);
        let done = SegmentTracker::new().on_tokens(&[spk("Hi ", 0, 400, None), tr("Ola.", true), end()], 1);
        assert_eq!(done[0].speaker_label, None);
        assert_eq!(done[0].speaker_guess, 0);
    }

    #[test]
    fn without_speaker_tokens_there_is_no_label_and_no_spans() {
        let mut t = SegmentTracker::new();
        let done = t.on_tokens(&[src("Hello.", true, 0), tr("Ola.", true), end()], 1);
        assert_eq!(done[0].speaker_label, None);
        assert!(done[0].speaker_spans.is_empty());
    }

    #[test]
    fn speaker_on_translation_tokens_is_ignored() {
        let mut t = SegmentTracker::new();
        let mut translated = tr("Ola.", true);
        translated.speaker = Some("7".into());
        let done = t.on_tokens(&[spk("Hello.", 0, 3000, Some("1")), translated, end()], 1);
        assert_eq!(done[0].speaker_label.as_deref(), Some("1"));
        assert_eq!(done[0].speaker_spans.len(), 1);
        assert_eq!(done[0].translated_text, "Ola.");
    }

    #[test]
    fn non_final_speaker_tokens_do_not_count() {
        let mut t = SegmentTracker::new();
        let mut flicker = spk("Hello ", 0, 3000, Some("2"));
        flicker.is_final = false;
        t.on_tokens(&[flicker], 1);
        let done = t.on_tokens(
            &[spk("Hello.", 0, 3000, Some("1")), tr("Ola.", true), end()],
            2,
        );
        assert_eq!(done[0].speaker_label.as_deref(), Some("1"));
        assert_eq!(done[0].speaker_spans.len(), 1);
    }

    #[test]
    fn short_sentence_keeps_the_previous_label_and_unlabelled_sentence_inherits_within_pause() {
        let mut t = SegmentTracker::new();
        assert_eq!(
            label_of(
                &mut t,
                &[spk("A long first sentence here.", 0, 5000, Some("1"))]
            )
            .as_deref(),
            Some("1")
        );
        // "Yes." 500 ms nhãn "2": câu ngắn khác nhãn câu trước nên giữ "1".
        assert_eq!(
            label_of(&mut t, &[spk("Yes.", 5200, 5700, Some("2"))]).as_deref(),
            Some("1")
        );
        // Câu không mang nhãn, nghỉ 1,3 s: kế thừa.
        assert_eq!(
            label_of(&mut t, &[spk("No label here at all.", 7000, 9000, None)]).as_deref(),
            Some("1")
        );
        // Câu dài nhãn "2": được tin.
        assert_eq!(
            label_of(
                &mut t,
                &[spk(
                    "A long answer from someone else.",
                    9500,
                    14000,
                    Some("2")
                )]
            )
            .as_deref(),
            Some("2")
        );
        // Nghỉ 20 s rồi câu không nhãn: không bịa.
        assert_eq!(
            label_of(&mut t, &[spk("Much later.", 34_000, 36_000, None)]),
            None
        );
    }

    #[test]
    fn flush_ends_the_stream_so_the_next_stream_does_not_inherit_labels() {
        let mut t = SegmentTracker::new();
        assert_eq!(
            label_of(&mut t, &[spk("First stream sentence.", 0, 5000, Some("1"))]).as_deref(),
            Some("1")
        );
        // Cuối luồng: đoạn dở chưa có <end> vẫn được gán nhãn khi flush.
        t.on_tokens(&[spk("Dangling words here.", 5100, 7000, Some("1"))], 2);
        let rest = t.flush();
        assert_eq!(rest.len(), 1);
        assert_eq!(rest[0].speaker_label.as_deref(), Some("1"));
        // Luồng mới: nhãn "1" ở đây có thể là người khác. Câu ngắn nhãn "2" KHÔNG bị kéo về "1" của luồng cũ,
        // và câu không nhãn không kế thừa qua luồng.
        assert_eq!(
            label_of(&mut t, &[spk("Yes.", 100, 600, Some("2"))]).as_deref(),
            Some("2")
        );
        let mut t2 = SegmentTracker::new();
        label_of(&mut t2, &[spk("Old stream.", 0, 3000, Some("1"))]);
        t2.flush();
        assert_eq!(
            label_of(&mut t2, &[spk("Nothing labelled.", 3500, 5000, None)]),
            None
        );
    }

    #[test]
    fn waiting_for_translation_segments_are_labelled_in_closing_order() {
        let mut t = SegmentTracker::new();
        // `<end>` đến trước bản dịch: đoạn chờ dịch, chưa có nhãn cho tới khi đóng.
        let done = t.on_tokens(
            &[spk("One sentence long enough.", 0, 4000, Some("3")), end()],
            1,
        );
        assert!(done.is_empty());
        let done = t.on_tokens(
            &[tr("Um.", true), spk("Two.", 4100, 4500, Some("4")), end()],
            2,
        );
        assert_eq!(done[0].speaker_label.as_deref(), Some("3"));
        let rest = t.flush();
        // Câu hai ngắn nhãn khác nhãn câu một nên giữ "3".
        assert_eq!(rest[0].speaker_label.as_deref(), Some("3"));
    }

    #[test]
    fn flush_clears_live() {
        let mut t = SegmentTracker::new();
        t.on_tokens(&[src("Dangling", false, 0)], 1);
        t.take_live_update();
        let rest = t.flush();
        assert!(rest.is_empty(), "token non-final không bao giờ thành đoạn");
        assert_eq!(t.take_live_update(), Some(None));
    }
}
