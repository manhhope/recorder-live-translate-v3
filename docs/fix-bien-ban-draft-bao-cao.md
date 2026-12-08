# Sửa lỗi: Biên bản luôn báo "No connection" và nút "Draft with AI" bị tắt khi chỉ kết nối Javis

Dự án: recorder-live-translate-v3 (Sayboth). Nhánh: `fix/bien-ban-draft-no-connection` (tách từ origin/main `cdb5f80`, worktree riêng `projects/rlt-fix-bien-ban`). Main cục bộ không bị động tới (vẫn `cdb5f80`).

Commit sửa lỗi: `1bef556`; commit `e59eeaf` (HEAD nhánh) chỉ ghi hash vào báo cáo. Hai commit cũ của lần trước: `533f176`, `0dc9c0d`. Bản này cùng nội dung với bản trong worktree `projects/rlt-fix-bien-ban/docs/` (nhánh).

Báo cáo này thay bản trước. Bản trước kết luận "Javis không phải nguồn soạn biên bản" và chỉ sửa ca "chọn Javis nhưng nhà cung cấp thường đã sẵn sàng". Chủ nhận không đạt vì ca thật là **chỉ kết nối Javis** (không có khoá Gemini/OpenAI/Ollama nào), nút Draft vẫn tắt. Lần này làm hết phần Rust còn thiếu.

## Nguyên nhân gốc (code ở origin/main cdb5f80)

Hai tầng, cả hai đều phải sửa:

1. Giao diện, `src/ai/AskAiPopup.svelte:714`: `canRun={ready && !needConsent && !useJv}`. Khi ô chọn là Javis thì `!useJv` luôn sai, nên `canRun` luôn sai. `ready`/`needConsent` (dòng 163-164) cũng mang trạng thái của Javis khi Javis đang chọn, không phải của nhà cung cấp thường mà thẻ biên bản dùng. `src/ai/MinutesCard.svelte:188` in "No connection" (`min.draft.offline`) cho mọi `!canRun`, kể cả khi nguyên nhân là Javis. Ô chọn vẫn chấm xanh và Ask AI chạy được vì Ask AI đi qua đường `ask_javis` riêng (ADR-25).
2. Backend, `crates/rlt-ai/src/service.rs`: `draft_minutes` (647), `translate_minutes` (675) và `resolve_provider` (720) chỉ nhận nhà cung cấp thường có khoá và đã đồng ý. `ProviderKind::Javis` không có khoá, model, hàng cài đặt nên `make_provider` trả `NotConfigured`. Nghĩa là dù sửa giao diện, bấm Draft khi chỉ có Javis vẫn lỗi. Đây chính là chỗ bản trước bỏ sót.

## Cách sửa

- Rust, `crates/rlt-ai/src/javis_ask.rs`: thêm `AiService::javis_oneshot` (dòng 1902) và bộ bọc `JavisLlm` (dòng 1988) implement `LlmProvider`. Mỗi lượt của biên bản đi qua đúng đường Javis của Ask AI: token trong keychain (chỉ ở header), brain mặc định, đã đồng ý gửi cho brain đó (`consent_current`), kiểm brain trả lời (`Wrong` bị từ chối, `Unconfirmed` chấp nhận như Ask AI), cắt phần suy luận và rò rỉ, không tạo hội thoại và không lưu tin nhắn. Hạn mức 6 lượt/60 giây của Javis được xử lý bằng chờ có thể huỷ (tối đa 90 lần x 1 giây), vì biên bản nhiều đoạn gọi nhiều lượt liên tiếp.
- Rust, `service.rs:658-662` và `696`: `draft_minutes` và `translate_minutes` rẽ sang `JavisLlm` khi `provider == Some(ProviderKind::Javis)`, trước `resolve_provider`. Phần `run_minutes`/`translate_texts` dùng chung, nên định dạng `### SUMMARY / KEY POINTS / ACTION ITEMS` vẫn được kiểm (sai định dạng thì `minutes_parse`, không lưu bản nháp).
- Giao diện, `src/ai/minutes-gate.ts`: hàm thuần `minutesGate({useJavis, javisReady, provider})` quyết định theo **nguồn đang chọn**. Javis chọn và sẵn sàng thì `canRun` đúng, `runWith: "javis"`. Javis chọn mà chưa sẵn sàng thì tắt nút, báo riêng `min.draft.javis_none` (không phải "No connection") và không tự lách sang Gemini. Nhà cung cấp thường (Gemini, OpenAI, Ollama, tương thích, các CLI) giữ nguyên điều kiện cũ: có khoá và đã đồng ý, còn không thì vẫn "No connection". Kiểm tra kết nối không bị bỏ.
- `AskAiPopup.svelte` (dòng 166, 717), `MinutesCard.svelte`, `minutes.ts`: truyền `runWith` xuống, gửi `provider: "javis"` cho `ai_minutes_draft`/`ai_minutes_translate`. Lỗi của Javis hiện đúng câu riêng (`javis-ui.ts` thêm `javis_wrong_brain`).
- i18n en, pt-PT, vi: `min.draft.javis_none` đổi nội dung; xoá `min.draft.javis_via` (không còn dòng "đang dùng nhà cung cấp khác").

## File đã đổi (13 file, +366/-73 so với commit trước)

`crates/rlt-ai/src/javis_ask.rs`, `crates/rlt-ai/src/service.rs`, `crates/rlt-ai/tests/javis_ask.rs`, `src/ai/AskAiPopup.svelte`, `src/ai/MinutesCard.svelte`, `src/ai/javis-ui.ts`, `src/ai/minutes-gate.ts`, `src/ai/minutes-gate.test.ts`, `src/ai/minutes.ts`, `src/locales/en.json`, `src/locales/pt-PT.json`, `src/locales/vi.json`, `test/e2e/bien-ban-javis.spec.ts` (viết lại).

## Test đã thêm

- Rust (`crates/rlt-ai/tests/javis_ask.rs`, 6 test, máy chủ Javis giả trên 127.0.0.1, không nhà cung cấp thường nào được cấu hình): soạn biên bản chỉ qua Javis (1 POST, token chỉ ở header, đúng brain, 0 hội thoại tạo ra); chưa đồng ý thì `consent_required` và 0 request; không có brain mặc định thì `javis_no_brain`; brain trả lời sai thì `javis_wrong_brain` và không có bản nháp; sai định dạng thì `minutes_parse`; dịch biên bản qua Javis với cùng các cổng.
- Playwright (`test/e2e/bien-ban-javis.spec.ts`, 10 ca x en và pt-PT = 20): **chỉ có Javis kết nối, không khoá nào: Draft bật, không có "No connection", bấm gọi `ai_minutes_draft` với `provider: "javis"`**; Javis chọn và Gemini cũng sẵn sàng thì vẫn dùng Javis; dịch qua Javis; Javis chưa đồng ý và chưa có token thì tắt kèm câu riêng; đổi lại Gemini thì gọi Gemini; lỗi sai brain hiện đúng câu; Gemini, OpenAI không đổi; nhà cung cấp thường không khoá vẫn "No connection".
- Unit (`src/ai/minutes-gate.test.ts`, 7 test): Javis sẵn sàng / chưa sẵn sàng, mọi nhà cung cấp thường, các ca offline, thẻ `<MinutesCard` phải dùng `minGate`, khoá i18n đủ ba ngôn ngữ.

## Bằng chứng chạy thật

Tất cả chạy trong worktree này, trên máy dev (macOS), chưa phải app thật.

### Test mới phải HỎNG trên code cũ (commit trước 0dc9c0d, chỉ chép file test mới vào)

```
== UNIT (minutes-gate.test.ts)
ℹ pass 1
ℹ fail 6
== PLAYWRIGHT (bien-ban-javis.spec.ts)
  8 failed
  12 passed
  (4 ca x 2 ngôn ngữ hỏng: "CHI co Javis ket noi" -> expect(draft).toBeEnabled() failed; "Javis + Gemini";
   dich qua Javis; loi sai brain)
== RUST (cargo test -p rlt-ai --test javis_ask minutes)
test minutes_through_javis_reject_an_answer_from_the_wrong_brain ... FAILED
test minutes_translation_through_javis_works_and_needs_the_same_gates ... FAILED
test minutes_run_through_javis_with_no_regular_provider_configured ... FAILED
test minutes_through_javis_without_a_default_brain_fail_with_a_clear_code ... FAILED
test minutes_through_javis_bad_format_is_a_parse_error_not_a_draft ... FAILED
test minutes_through_javis_still_need_consent_and_send_nothing_without_it ... FAILED
test result: FAILED. 0 passed; 6 failed
```

Ca "Draft bật khi chỉ có Javis" hỏng trên code cũ ở đúng chỗ chủ báo (`toBeEnabled` thất bại).

### Trên code mới thì QUA

Unit:
```
✔ providerReady: co khoa la san sang; tuong thich can ten model; khong co gi thi chua (0.367125ms)
✔ o chon la Javis va Javis san sang: chay duoc, gui provider=javis, khong can nha cung cap thuong nao (0.278458ms)
✔ o chon la Javis nhung Javis chua san sang (chua cai dat hoac chua dong y): khong chay, noi rieng cho Javis, khong lach sang nha cung cap khac (0.052375ms)
✔ nha cung cap thuong dang chon (Gemini, OpenAI, Ollama, tuong thich, CLI): co khoa va da dong y thi chay, gui dung nha cung cap (0.229667ms)
✔ nha cung cap thuong: thieu khoa hoac chua dong y thi van bao 'No connection' nhu cu (0.184291ms)
✔ AskAiPopup dua the bien ban qua minutesGate: khong con `!useJv` gan cung va khong doc ready/needConsent cua o chon (0.805333ms)
✔ chuoi moi cua the bien ban co du en, pt-PT, vi va cung tham so (3.267958ms)
ℹ tests 7
ℹ pass 7
ℹ fail 0
-- npm run test:unit (tat ca):
ℹ tests 309
ℹ pass 309
ℹ fail 0
```

Playwright (bien-ban-javis + ask-javis + ai-summary):
```
  84 passed (12.5s)
```

Rust, 6 test biên bản qua Javis:
```
test minutes_through_javis_without_a_default_brain_fail_with_a_clear_code ... ok
test minutes_translation_through_javis_works_and_needs_the_same_gates ... ok
test minutes_through_javis_still_need_consent_and_send_nothing_without_it ... ok
test minutes_through_javis_reject_an_answer_from_the_wrong_brain ... ok
test minutes_run_through_javis_with_no_regular_provider_configured ... ok
test minutes_through_javis_bad_format_is_a_parse_error_not_a_draft ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 30 filtered out; finished in 1.76s
```

Rust, toàn bộ `cargo test -p rlt-ai` (không hỏng test cũ nào):
```
     Running unittests src/lib.rs
test result: ok. 165 passed; 0 failed; 4 ignored; 0 measured; 0 filtered out; finished in 5.05s
     Running tests/chips.rs
test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.29s
     Running tests/docs_ask.rs
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.27s
     Running tests/docs_integration.rs
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
     Running tests/images_ask.rs
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.56s
     Running tests/javis_ask.rs
test result: ok. 36 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.04s
     Running tests/providers.rs
test result: ok. 52 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.61s
     Running tests/ses_ask.rs
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.79s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

`cargo check --workspace` qua. `npx svelte-check` báo 571 lỗi sẵn có của cấu hình (tệp test dùng `node:*`, đuôi `.ts` trong import) trên cả các file không đụng tới; các file đã sửa không có lỗi mới ngoài loại đó.

## Chưa kiểm chứng được

- **Chưa chạy với máy chủ Javis thật.** Rust dùng máy chủ giả; Playwright dùng lớp Tauri giả. Chưa thử trong app Tauri đã build.
- Chưa biết agent Javis thật có trả đúng định dạng `### SUMMARY / KEY POINTS / ACTION ITEMS` không. Nếu không, người dùng sẽ thấy lỗi `minutes_parse` (không có bản nháp hỏng) và cần chỉnh prompt.
- Độ trễ và hạn mức 6 lượt/phút trong thực tế: biên bản dài (map-reduce) sẽ chờ nhiều giây giữa các lượt; chưa đo.
- Chưa thử trên Windows hay macOS bản build thật, chưa thử với brain thật bị lệch đường dẫn (`Unconfirmed`).

## Phần để lại cho chủ

- Xem diff và gộp nhánh `fix/bien-ban-draft-no-connection` vào main (tôi không gộp, không đẩy).
- Thử lại trên app thật với Javis đã kết nối: mở Biên bản từ màn Xuất, chọn Javis ở ô chọn, bấm "Draft with AI".
