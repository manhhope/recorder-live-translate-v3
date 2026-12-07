//! Nhãn người nói của một câu chốt (ADR-20, T-S3). Hàm thuần, không đọc đồng hồ, không đụng I/O.
//!
//! Soniox gắn `speaker` cho từng token. Nhãn có thể nhảy tạm ở phần chưa final nên bộ chốt câu chỉ gom nhãn của
//! token FINAL nguồn thành các [`SpeakerSpan`] rồi [`resolve_label`] chọn MỘT nhãn cho cả câu:
//!
//! 1. Nhãn chiếm đa số theo thời lượng (thiếu mốc thì theo số ký tự).
//! 2. Đoạn con ngắn kẹp giữa hai đoạn cùng nhãn thì hợp vào nhãn xung quanh (làm mượt).
//! 3. Cả câu ngắn mà nhãn khác nhãn câu trước cùng luồng thì giữ nhãn câu trước (chỉ nhìn lùi, không nhìn tới).
//! 4. Token thiếu nhãn: giữ nhãn câu trước nếu khoảng nghỉ không quá `pause_ms`, không thì `None` (không bịa).
//!
//! Các ngưỡng trong [`SmoothingConfig::default`] là mức khởi điểm CHƯA dựa trên số đo nào; spike T-S0 chỉnh.

/// Một đoạn liên tục cùng nhãn trong câu (cộng dần theo token nguồn final).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpeakerSpan {
    pub label: String,
    pub start_ms: Option<i64>,
    pub end_ms: Option<i64>,
    /// Số ký tự (không phải byte) của các token trong đoạn.
    pub chars: usize,
}

impl SpeakerSpan {
    /// Thời lượng khi biết cả hai mốc; `None` nếu thiếu mốc.
    pub fn duration_ms(&self) -> Option<i64> {
        Some((self.end_ms? - self.start_ms?).max(0))
    }
}

/// Nhãn của câu liền trước trong CÙNG một luồng Soniox (nhãn chỉ có nghĩa trong một luồng).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrevLabel {
    pub label: String,
    /// Mốc cuối của câu đó (`stream_end_ms`), để đo khoảng nghỉ cho quy tắc 4.
    pub end_ms: Option<i64>,
}

/// Ngưỡng làm mượt. Mặc định là mức khởi điểm của ADR-20 mục 2.3.2, chưa chỉnh bằng số đo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SmoothingConfig {
    /// Đoạn ngắn hơn mức này (ms) là "ngắn" (khi biết mốc).
    pub min_span_ms: i64,
    /// Đoạn ít ký tự hơn mức này là "ngắn" (xấp xỉ dưới 3 từ). Dùng cả khi thiếu mốc.
    pub min_span_chars: usize,
    /// Nghỉ tối đa (ms) để token thiếu nhãn còn kế thừa nhãn câu trước (`settings.segment_pause_seconds`, mặc định 10 s).
    pub pause_ms: i64,
}

impl Default for SmoothingConfig {
    fn default() -> Self {
        Self {
            min_span_ms: 1_000,
            min_span_chars: 12,
            pause_ms: 10_000,
        }
    }
}

impl SmoothingConfig {
    fn is_short(&self, duration_ms: Option<i64>, chars: usize) -> bool {
        duration_ms.is_some_and(|d| d < self.min_span_ms) || chars < self.min_span_chars
    }
}

/// Cộng một token nguồn vào danh sách đoạn: cùng nhãn với đoạn cuối thì nối dài, khác thì mở đoạn mới.
/// Token không có nhãn không làm gì (bỏ qua, không cắt đoạn).
pub fn push_token(
    spans: &mut Vec<SpeakerSpan>,
    speaker: Option<&str>,
    start_ms: Option<i64>,
    end_ms: Option<i64>,
    text: &str,
) {
    let Some(label) = speaker else { return };
    let chars = text.chars().count();
    match spans.last_mut() {
        Some(last) if last.label == label => {
            last.chars += chars;
            if last.start_ms.is_none() {
                last.start_ms = start_ms;
            }
            if end_ms.is_some() {
                last.end_ms = end_ms;
            }
        }
        _ => spans.push(SpeakerSpan {
            label: label.to_owned(),
            start_ms,
            end_ms,
            chars,
        }),
    }
}

/// Cờ "đoán" (N-3, AC-N3-06.1): bit 1 = câu ngắn mà nhãn riêng khác nhãn câu trước (nhãn bị kéo về nhãn trước),
/// bit 2 = nhãn kế thừa vì token thiếu `speaker`, bit 4 = trong câu có nhãn thiểu số chiếm từ 30% trở lên.
/// Trùng giá trị với `rlt_store::SPEAKER_GUESS_*`; hai crate không phụ thuộc nhau nên giữ hằng riêng và có test khớp.
pub const GUESS_SHORT: u8 = 1;
pub const GUESS_INHERITED: u8 = 2;
pub const GUESS_MINORITY: u8 = 4;
/// Ngưỡng nhãn thiểu số (phần trăm của tổng). Mức khởi điểm CHƯA dựa trên số đo (spec mục 8).
pub const MINORITY_PERCENT: i64 = 30;

/// Chọn nhãn cho một câu. `segment_start_ms` là mốc đầu câu (để đo nghỉ so với `prev`).
pub fn resolve_label(
    spans: &[SpeakerSpan],
    segment_start_ms: Option<i64>,
    prev: Option<&PrevLabel>,
    cfg: &SmoothingConfig,
) -> Option<String> {
    resolve_label_guess(spans, segment_start_ms, prev, cfg).map(|(l, _)| l)
}

/// Như [`resolve_label`] kèm cờ "đoán". Nhãn trả về GIỐNG HỆT `resolve_label` (cờ không đổi nhãn).
pub fn resolve_label_guess(
    spans: &[SpeakerSpan],
    segment_start_ms: Option<i64>,
    prev: Option<&PrevLabel>,
    cfg: &SmoothingConfig,
) -> Option<(String, u8)> {
    if spans.is_empty() {
        return inherit_after_gap(segment_start_ms, prev, cfg).map(|l| (l, GUESS_INHERITED));
    }
    let spans = smooth(spans, cfg);
    let label = majority(&spans, prev);
    let mut guess = 0u8;
    if minority_share_percent(&spans, &label) >= MINORITY_PERCENT {
        guess |= GUESS_MINORITY;
    }
    // Quy tắc 3: câu ngắn mà khác nhãn câu trước thì giữ nhãn câu trước.
    let total_chars: usize = spans.iter().map(|s| s.chars).sum();
    let total_ms = spans
        .iter()
        .map(SpeakerSpan::duration_ms)
        .sum::<Option<i64>>();
    if cfg.is_short(total_ms, total_chars) {
        if let Some(p) = prev {
            if p.label != label {
                return Some((p.label.clone(), guess | GUESS_SHORT));
            }
        }
    }
    Some((label, guess))
}

/// Phần trăm (làm tròn xuống) của nhãn thiểu số LỚN NHẤT so với tổng, tính theo thời lượng nếu mọi đoạn có mốc,
/// không thì theo số ký tự. 0 khi chỉ có một nhãn.
fn minority_share_percent(spans: &[SpeakerSpan], chosen: &str) -> i64 {
    let by_time = spans.iter().all(|s| s.duration_ms().is_some());
    let w = |s: &SpeakerSpan| {
        if by_time {
            s.duration_ms().unwrap_or(0)
        } else {
            s.chars as i64
        }
    };
    let total: i64 = spans.iter().map(w).sum();
    if total <= 0 {
        return 0;
    }
    let mut per: Vec<(&str, i64)> = Vec::new();
    for s in spans.iter().filter(|s| s.label != chosen) {
        match per.iter_mut().find(|(l, _)| *l == s.label) {
            Some((_, t)) => *t += w(s),
            None => per.push((&s.label, w(s))),
        }
    }
    per.iter().map(|(_, t)| *t).max().unwrap_or(0) * 100 / total
}

/// Quy tắc 4: câu không có token nào mang nhãn.
fn inherit_after_gap(
    segment_start_ms: Option<i64>,
    prev: Option<&PrevLabel>,
    cfg: &SmoothingConfig,
) -> Option<String> {
    let p = prev?;
    let gap = segment_start_ms? - p.end_ms?;
    (gap <= cfg.pause_ms).then(|| p.label.clone())
}

/// Quy tắc 2: đoạn ngắn kẹp giữa hai đoạn cùng nhãn (khác nhãn nó) hợp vào nhãn xung quanh. Lặp tới khi ổn định.
fn smooth(spans: &[SpeakerSpan], cfg: &SmoothingConfig) -> Vec<SpeakerSpan> {
    let mut v = spans.to_vec();
    loop {
        let mut changed = false;
        for i in 1..v.len().saturating_sub(1) {
            let around = v[i - 1].label.clone();
            if v[i + 1].label == around
                && v[i].label != around
                && cfg.is_short(v[i].duration_ms(), v[i].chars)
            {
                v[i].label = around;
                changed = true;
            }
        }
        if !changed {
            return v;
        }
        // Gộp các đoạn liền nhau đã cùng nhãn để vòng sau xét đúng "đoạn kẹp".
        let mut merged: Vec<SpeakerSpan> = Vec::with_capacity(v.len());
        for s in v {
            match merged.last_mut() {
                Some(last) if last.label == s.label => {
                    last.chars += s.chars;
                    last.end_ms = s.end_ms.or(last.end_ms);
                    if last.start_ms.is_none() {
                        last.start_ms = s.start_ms;
                    }
                }
                _ => merged.push(s),
            }
        }
        v = merged;
    }
}

/// Quy tắc 1: nhãn nặng nhất. Nặng = tổng thời lượng nếu MỌI đoạn có mốc, không thì tổng số ký tự.
/// Hoà: ưu tiên nhãn của câu trước (ổn định), rồi nhãn xuất hiện trước.
fn majority(spans: &[SpeakerSpan], prev: Option<&PrevLabel>) -> String {
    let by_time = spans.iter().all(|s| s.duration_ms().is_some());
    let mut totals: Vec<(&str, i64)> = Vec::new();
    for s in spans {
        let w = if by_time {
            s.duration_ms().unwrap_or(0)
        } else {
            s.chars as i64
        };
        match totals.iter_mut().find(|(l, _)| *l == s.label) {
            Some((_, t)) => *t += w,
            None => totals.push((&s.label, w)),
        }
    }
    let best = totals.iter().map(|(_, t)| *t).max().unwrap_or(0);
    let tied: Vec<&str> = totals
        .iter()
        .filter(|(_, t)| *t == best)
        .map(|(l, _)| *l)
        .collect();
    let pick = prev
        .and_then(|p| tied.iter().find(|l| **l == p.label))
        .or_else(|| tied.first())
        .copied()
        .unwrap_or_default();
    pick.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(label: &str, start: i64, end: i64, chars: usize) -> SpeakerSpan {
        SpeakerSpan {
            label: label.into(),
            start_ms: Some(start),
            end_ms: Some(end),
            chars,
        }
    }
    fn no_marks(label: &str, chars: usize) -> SpeakerSpan {
        SpeakerSpan {
            label: label.into(),
            start_ms: None,
            end_ms: None,
            chars,
        }
    }
    fn prev(label: &str, end: i64) -> PrevLabel {
        PrevLabel {
            label: label.into(),
            end_ms: Some(end),
        }
    }
    fn resolve(spans: &[SpeakerSpan], start: i64, p: Option<&PrevLabel>) -> Option<String> {
        resolve_label(spans, Some(start), p, &SmoothingConfig::default())
    }

    #[test]
    fn single_label_wins() {
        assert_eq!(
            resolve(&[span("1", 0, 4000, 60)], 0, None).as_deref(),
            Some("1")
        );
    }

    #[test]
    fn majority_by_duration_not_by_span_count() {
        // "2" có hai đoạn ngắn nhưng tổng 2,4 s; "1" một đoạn 3 s: "1" thắng theo thời lượng.
        let s = [
            span("2", 0, 1200, 20),
            span("1", 1200, 4200, 40),
            span("2", 4200, 5400, 20),
        ];
        assert_eq!(resolve(&s, 0, None).as_deref(), Some("1"));
    }

    #[test]
    fn majority_falls_back_to_chars_when_any_mark_is_missing() {
        // Thiếu mốc ở một đoạn: cả câu tính theo ký tự. "2" nhiều ký tự hơn dù đoạn "1" có mốc dài.
        let s = [span("1", 0, 5000, 30), no_marks("2", 80)];
        assert_eq!(resolve(&s, 0, None).as_deref(), Some("2"));
    }

    #[test]
    fn short_blip_sandwiched_between_same_label_is_absorbed() {
        let s = [
            span("1", 0, 3000, 40),
            span("2", 3000, 3400, 5),
            span("1", 3400, 6000, 35),
        ];
        assert_eq!(resolve(&s, 0, None).as_deref(), Some("1"));
    }

    #[test]
    fn a_long_middle_span_is_not_absorbed() {
        // "2" kẹp giữa hai đoạn "1" nhưng dài 2,5 s (không ngắn) nên giữ nguyên và thắng (2500 > 1000 + 1000).
        let s = [
            span("1", 0, 1000, 20),
            span("2", 1000, 3500, 40),
            span("1", 3500, 4500, 20),
        ];
        assert_eq!(resolve(&s, 0, None).as_deref(), Some("2"));
    }

    #[test]
    fn smoothing_changes_the_outcome_when_it_applies() {
        // Hai đoạn "2" ngắn (900 ms) kẹp bởi "1": cộng thẳng thì "2" = 1800 ms thắng "1" = 1500 ms.
        // Làm mượt hợp cả hai vào "1" nên "1" thắng.
        let s = [
            span("1", 0, 500, 15),
            span("2", 500, 1400, 14),
            span("1", 1400, 1900, 15),
            span("2", 1900, 2800, 14),
            span("1", 2800, 3300, 15),
        ];
        assert_eq!(
            majority(&s, None),
            "2",
            "gia dinh cua test: khong lam muot thi 2 thang"
        );
        assert_eq!(resolve(&s, 0, None).as_deref(), Some("1"));
    }

    #[test]
    fn short_blip_at_the_edge_is_not_absorbed_but_loses_by_majority() {
        let s = [span("2", 0, 300, 4), span("1", 300, 5000, 70)];
        assert_eq!(resolve(&s, 0, None).as_deref(), Some("1"));
    }

    #[test]
    fn short_sentence_with_a_different_label_keeps_the_previous_one() {
        let p = prev("1", 5000);
        // "Yes." 600 ms do Soniox gán "2": giữ "1" (nhìn lùi).
        assert_eq!(
            resolve(&[span("2", 5200, 5800, 4)], 5200, Some(&p)).as_deref(),
            Some("1")
        );
        // Câu đủ dài thì nhãn mới được tin.
        assert_eq!(
            resolve(&[span("2", 5200, 9200, 60)], 5200, Some(&p)).as_deref(),
            Some("2")
        );
        // Không có câu trước thì chấp nhận nhãn đang có.
        assert_eq!(
            resolve(&[span("2", 5200, 5800, 4)], 5200, None).as_deref(),
            Some("2")
        );
    }

    #[test]
    fn short_sentence_uses_chars_when_marks_are_missing() {
        let p = prev("1", 5000);
        assert_eq!(
            resolve(&[no_marks("2", 5)], 5200, Some(&p)).as_deref(),
            Some("1")
        );
        assert_eq!(
            resolve(&[no_marks("2", 50)], 5200, Some(&p)).as_deref(),
            Some("2")
        );
    }

    #[test]
    fn never_looks_forward() {
        // Hàm không nhận câu sau nên nhãn của câu hiện tại độc lập với câu tới: cùng đầu vào, cùng kết quả.
        let p = prev("1", 5000);
        let a = resolve(&[span("2", 5200, 5800, 4)], 5200, Some(&p));
        let b = resolve(&[span("2", 5200, 5800, 4)], 5200, Some(&p));
        assert_eq!(a, b);
    }

    #[test]
    fn tie_prefers_previous_label_then_first_seen() {
        let s = [span("1", 0, 2000, 30), span("2", 2000, 4000, 30)];
        assert_eq!(resolve(&s, 0, Some(&prev("2", 0))).as_deref(), Some("2"));
        assert_eq!(resolve(&s, 0, Some(&prev("9", 0))).as_deref(), Some("1"));
        assert_eq!(resolve(&s, 0, None).as_deref(), Some("1"));
    }

    #[test]
    fn missing_labels_inherit_previous_only_within_the_pause() {
        let p = prev("1", 5000);
        assert_eq!(
            resolve(&[], 8000, Some(&p)).as_deref(),
            Some("1"),
            "nghi 3 s: ke thua"
        );
        assert_eq!(
            resolve(&[], 15_000, Some(&p)).as_deref(),
            Some("1"),
            "dung 10 s: van ke thua"
        );
        assert_eq!(
            resolve(&[], 15_001, Some(&p)),
            None,
            "nghi qua 10 s: khong bia"
        );
        assert_eq!(
            resolve(&[], 8000, None),
            None,
            "khong co cau truoc: khong bia"
        );
        // Thiếu mốc nên không đo được khoảng nghỉ: không bịa.
        let p2 = PrevLabel {
            label: "1".into(),
            end_ms: None,
        };
        assert_eq!(resolve(&[], 8000, Some(&p2)), None);
        assert_eq!(
            resolve_label(&[], None, Some(&p), &SmoothingConfig::default()),
            None
        );
    }

    #[test]
    fn pause_threshold_follows_the_config() {
        let cfg = SmoothingConfig {
            pause_ms: 2_000,
            ..SmoothingConfig::default()
        };
        let p = prev("1", 5000);
        assert_eq!(
            resolve_label(&[], Some(6500), Some(&p), &cfg).as_deref(),
            Some("1")
        );
        assert_eq!(resolve_label(&[], Some(7500), Some(&p), &cfg), None);
    }

    #[test]
    fn push_token_extends_same_label_and_ignores_unlabelled() {
        let mut v = Vec::new();
        push_token(&mut v, Some("1"), Some(0), Some(100), "He");
        push_token(&mut v, None, Some(100), Some(150), "x"); // không nhãn: bỏ qua, không cắt đoạn
        push_token(&mut v, Some("1"), Some(150), Some(300), "llo");
        push_token(&mut v, Some("2"), Some(300), Some(500), "Há");
        assert_eq!(v, vec![span("1", 0, 300, 5), span("2", 300, 500, 2)]);
    }

    #[test]
    fn push_token_counts_chars_not_bytes_and_fills_missing_start() {
        let mut v = Vec::new();
        push_token(&mut v, Some("1"), None, None, "ôi");
        push_token(&mut v, Some("1"), Some(40), Some(90), "à");
        assert_eq!(v[0].chars, 3);
        assert_eq!(v[0].start_ms, Some(40));
        assert_eq!(v[0].end_ms, Some(90));
    }

    #[test]
    fn empty_spans_and_no_prev_is_none() {
        assert_eq!(
            resolve_label(&[], None, None, &SmoothingConfig::default()),
            None
        );
    }

    fn guess(spans: &[SpeakerSpan], start: i64, p: Option<&PrevLabel>) -> Option<(String, u8)> {
        resolve_label_guess(spans, Some(start), p, &SmoothingConfig::default())
    }

    #[test]
    fn guess_flag_never_changes_the_chosen_label() {
        let p = prev("1", 5000);
        let cases: Vec<(Vec<SpeakerSpan>, i64, Option<&PrevLabel>)> = vec![
            (vec![span("2", 5200, 5800, 4)], 5200, Some(&p)),
            (vec![span("2", 5200, 9200, 60)], 5200, Some(&p)),
            (vec![], 8000, Some(&p)),
            (vec![], 20_000, Some(&p)),
            (vec![span("1", 0, 2000, 30), span("2", 2000, 4000, 30)], 0, None),
        ];
        for (s, start, pv) in cases {
            assert_eq!(
                resolve(&s, start, pv),
                guess(&s, start, pv).map(|(l, _)| l)
            );
        }
    }

    #[test]
    fn guess_a_short_line_pulled_back_to_previous_label() {
        let p = prev("1", 5000);
        assert_eq!(
            guess(&[span("2", 5200, 5800, 4)], 5200, Some(&p)),
            Some(("1".into(), GUESS_SHORT))
        );
        // Dòng ngắn nhưng cùng nhãn câu trước, hay không có câu trước: chắc chắn, không đoán.
        assert_eq!(guess(&[span("1", 5200, 5800, 4)], 5200, Some(&p)), Some(("1".into(), 0)));
        assert_eq!(guess(&[span("2", 5200, 5800, 4)], 5200, None), Some(("2".into(), 0)));
        // Dòng dài đổi nhãn: nhãn mới được tin, không đoán.
        assert_eq!(guess(&[span("2", 5200, 9200, 60)], 5200, Some(&p)), Some(("2".into(), 0)));
    }

    #[test]
    fn guess_b_inherited_label() {
        let p = prev("1", 5000);
        assert_eq!(guess(&[], 8000, Some(&p)), Some(("1".into(), GUESS_INHERITED)));
        assert_eq!(guess(&[], 20_000, Some(&p)), None, "khong ke thua duoc: khong chip, khong co co");
    }

    #[test]
    fn guess_c_minority_at_least_thirty_percent() {
        // 3000 ms nhãn 1, 1300 ms nhãn 2 (30,2%): nhãn thiểu số >= 30%.
        let s = [span("1", 0, 3000, 40), span("2", 3000, 4300, 20)];
        assert_eq!(guess(&s, 0, None), Some(("1".into(), GUESS_MINORITY)));
        // 3000 ms và 1000 ms (25%): không đoán.
        let s = [span("1", 0, 3000, 40), span("2", 3000, 4000, 20)];
        assert_eq!(guess(&s, 0, None), Some(("1".into(), 0)));
        // Đúng ranh giới 30%: 7000 ms và 3000 ms.
        let s = [span("1", 0, 7000, 90), span("2", 7000, 10_000, 40)];
        assert_eq!(guess(&s, 0, None), Some(("1".into(), GUESS_MINORITY)));
        // Thiếu mốc: tính theo ký tự (70 và 30).
        let s = [no_marks("1", 70), no_marks("2", 30)];
        assert_eq!(guess(&s, 0, None), Some(("1".into(), GUESS_MINORITY)));
    }

    #[test]
    fn guess_c_ignores_a_blip_that_smoothing_absorbed() {
        // Đoạn "2" 400 ms kẹp giữa hai đoạn "1": làm mượt hợp vào "1", câu chỉ còn một nhãn nên không đoán.
        let s = [span("1", 0, 3000, 40), span("2", 3000, 3400, 5), span("1", 3400, 6000, 35)];
        assert_eq!(guess(&s, 0, None), Some(("1".into(), 0)));
    }

    #[test]
    fn guess_bits_can_combine() {
        let p = prev("1", 5000);
        // Ngắn (dưới 1 s), nhãn riêng "2" thắng (500 ms so 300 ms): thiểu số 300/800 = 37% và bị kéo về "1".
        let s = [span("2", 5200, 5700, 4), span("3", 5700, 6000, 3)];
        assert_eq!(guess(&s, 5200, Some(&p)), Some(("1".into(), GUESS_SHORT | GUESS_MINORITY)));
    }
}
