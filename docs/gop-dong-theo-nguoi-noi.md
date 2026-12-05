# Gộp dòng hiển thị theo người nói, và Cài đặt gộp dòng

Ngày: 2026-12-04. Nhánh: `feat/integration-r1` (chưa merge `main`, chưa tag, chưa phát hành). Việc: t_5242f41fb73c.

## Kết quả ngắn

- Đã merge `feat/dong-dai-do-tre` (31db2f9) vào `feat/integration-r1` bằng merge commit, không squash. Đã giải xung đột với speaker-core.
- Người nói khác nhau luôn ngắt dòng hiển thị, kể cả nghỉ ngắn hay chưa đủ 70 từ. Tắt nhãn người nói (mặc định) thì chạy như trước.
- Đã thêm thẻ "Gộp dòng hiển thị" ở tab Dịch trong Cài đặt: bật/tắt gộp, ngưỡng nghỉ, số từ tối đa, thời lượng tối đa. Đổi khi đang ghi được, có hiệu lực từ câu chốt kế tiếp.
- Nhánh đã chứa cả ba thay đổi (gộp dòng, bỏ nút Hỏi AI thừa, sửa kẹt đồng ý tài liệu). Bản build cuối build từ `7f98dd0`.

## Commit (trong `feat/integration-r1`)

| Commit | Nội dung |
|---|---|
| `391a86b` | Merge `feat/dong-dai-do-tre` vào nhánh tích hợp (2 cha: `1ed055d`, `31db2f9`), giải xung đột, thêm quy tắc người nói trên dòng hiển thị |
| `9ddac90` | Cài đặt gộp dòng: lệnh `segment_prefs_get/set`, thẻ giao diện, chuỗi en và pt-PT, test |
| `7f98dd0` | Merge nhánh tích hợp mới nhất (`aa918b1` bỏ mục Hỏi AI, `cab5055` tài liệu) vào kết quả trên, không xung đột. Làm vậy để không đè commit của hai việc kia |

Việc t_f73d02de9268 (nút Hỏi AI thừa) và t_5cb7b2911f4b (kẹt đồng ý tài liệu) đã nằm trong nhánh từ trước (`35cd877`, `4d49523`, `aa918b1`); tôi không sửa lại chúng.

Xung đột đã giải: `Record.svelte` (giữ bản refactor rec store của nhánh tích hợp, bỏ khối `onEvent` nội dòng của nhánh dòng dài), `api.ts` (cả hai bên thêm field vào `LineDto`), `feed.rs`, `SubtitleApp.svelte`, `service.rs`, `integration_tests.rs` (giữ test của cả hai nhánh).

## Quyết định gộp theo người nói hoạt động thế nào

- Lõi gộp (`TranscriptLineMerger::can_join` trong `crates/rlt-segment/src/merger.rs`) đã có sẵn quy tắc: hai câu có `speaker_key` khác nhau thì không gộp. `speaker_key` có dạng `{luồng}:{epoch}:{nhãn}`, ví dụ `mic:0:1`.
- Chỗ thiếu là lớp hiển thị: `DisplayMerger` (`src-tauri/src/session/display_merge.rs`) chưa chuyển `speaker_key` của câu vào mảnh đưa cho lõi gộp, nên lõi luôn thấy `None`. Đã sửa: `DisplayLine` mang `speaker_key`, mảnh đưa cho lõi mang `speaker_key` của câu, dòng ghép lấy khóa của câu đầu.
- So sánh khóa: `Some(a)` với `Some(b)` khác nhau thì ngắt. `Some` với `None` cũng coi là khác và ngắt (không đoán là cùng người). Tất cả `None` (nhãn người nói tắt) thì không có gì để so, chỉ còn quy tắc cũ: nguồn, ngôn ngữ, nghỉ, số từ, thời lượng.
- Hai chiều, đổi nguồn hoặc đổi ngôn ngữ vẫn ngắt như trước.
- Store vẫn một hàng `caption_lines` cho mỗi câu (AC-55.1). Dòng hiển thị gửi lại với cùng `caption_line_id` nên giao diện thay tại chỗ. Biên bản và xuất file không dùng bộ gộp nên không đổi.
- `active_lines` (khi màn Ghi gắn lại giữa phiên) trả lại đúng các dòng hiển thị đã gửi (`shown`), để không lệch với dòng đã gộp.
- `LineDto` có thêm `speaker_key` trong sự kiện dòng; hai cửa sổ phụ đề dùng chung luồng `UiEvent::Line` nên theo cùng quy tắc.

## Cài đặt (tab Dịch, thẻ "Gộp dòng hiển thị")

| Tham số | Cột trong settings | Khoảng | Mặc định |
|---|---|---|---|
| Bật/tắt gộp | `segment_merge_mode` (`sentence` bật, `none` tắt; `pause` giữ nguyên nếu đang là `pause`) | bật/tắt | bật |
| Ngưỡng nghỉ | `segment_pause_seconds` | 1 đến 30 giây | 10 |
| Số từ tối đa mỗi dòng | `segment_max_words` | 30 đến 120, bội của 5 | 70 |
| Thời lượng tối đa mỗi dòng | `segment_max_duration_seconds` | 20 đến 120 giây, bội của 5 | 60 |

- Mặc định giữ đúng spec (70 từ, nghỉ 10 giây, 60 giây). **Không đề xuất đổi mặc định.**
- Lệnh `segment_prefs_set` kiểm khoảng giá trị ở phía Rust (khớp ràng buộc CHECK của schema) và trả lỗi `prefs_invalid` nếu sai; ô nhập bên giao diện kẹp giá trị bằng `clampSegment`.
- **Áp dụng khi đang ghi**: có. Bơm sự kiện đọc lại cài đặt ở mỗi câu chốt và dựng lại bộ gộp nếu có đổi. Dòng đang mở giữ nguyên, câu kế tiếp theo quy tắc mới. Dòng đã hiện không bị viết lại. Thẻ ghi rõ điều này (`seg.set.apply`).
- Chỉ ảnh hưởng dòng hiển thị trên màn Ghi và hai cửa sổ phụ đề. Biên bản và xuất file luôn một hàng mỗi câu.
- Chuỗi chỉ có `en` và `pt-PT` (12 khóa `seg.set.*`).

## Bằng chứng kiểm chứng (cây `7f98dd0`, đầu ra thật)

| Lệnh | Kết quả |
|---|---|
| `cargo test --workspace` | EXIT 0, 1125 test đạt, 0 lỗi (51 mục `test result`) |
| `cargo clippy --workspace --all-targets -- -D warnings` | EXIT 0, không cảnh báo |
| `npm run test:unit` | 135/135 đạt |
| `npm run test:i18n` | 12/12 đạt |
| `npm run scan:i18n` | "Số chuỗi cứng tìm thấy: 0" (100 tệp) |
| `npm run test:api` | 6/6 đạt |
| `npm run check:caps` | OK: 85 lệnh gọi từ api.ts, cả 85 nằm trong manifest và được cấp quyền |
| `npx playwright test` | 401 đạt, 204 bỏ qua (dự án khác), 0 lỗi |

Test chứng minh quy tắc:
- Đơn vị (`display_merge.rs`): `alternating_speakers_never_share_a_display_line_even_with_short_pauses`, `consecutive_sentences_of_one_speaker_join_and_a_new_speaker_cuts_the_open_line`, `lines_without_speaker_keys_keep_merging_as_before`, `reconfigure_applies_from_the_next_sentence_and_keeps_the_open_line_as_it_was`.
- Tích hợp (`integration_tests.rs`, qua Soniox giả, 5 lượt người nói): `alternating_speakers_never_share_a_display_line_but_the_same_speaker_joins`, `without_speaker_labels_sentences_still_merge_by_source_pause_and_words_only`, `merge_mode_none_with_speaker_labels_is_one_line_per_sentence`, `segment_prefs_roundtrip_validation_and_defaults`.
- Playwright (`test/e2e/gop-dong.spec.ts`, 4 test) và `src/lib/segment-prefs.test.ts` cho thẻ Cài đặt.

Số dòng trước và sau (mẫu tổng hợp, năm lượt người nói 1, 1, 2, 1, 2, khoảng nghỉ ngắn):
- Store: 5 hàng ở cả ba trường hợp.
- Nhãn người nói bật, gộp bật: 4 dòng hiển thị (hai câu liền của người 1 gộp, các lần đổi người đều ngắt).
- Nhãn tắt, gộp bật: 1 dòng (15 từ, cùng nguồn, nghỉ ngắn).
- Gộp tắt (`none`): 5 dòng, mỗi câu một dòng.
- Mẫu đo thật của nhánh dòng dài (41 câu, không có nhãn người nói): chế độ `sentence` ra 2 dòng hiển thị (41,0 từ/dòng trung bình, tối đa 70 từ); chế độ `none` ra 41 dòng (2,0 từ/dòng). Mẫu này không có người nói nên không dùng để đo quy tắc người nói.

## Kiểm tra hai cửa sổ phụ đề và xuất file

- Hai cửa sổ phụ đề dùng chung `UiEvent::Line` và thêm `afterLine` (cắt chữ đang hiện theo câu vừa chốt); `feed.rs` có test với `LineDto` đầy đủ và Playwright cửa sổ phụ đề đều đạt.
- Xuất file và biên bản không đi qua `DisplayMerger`, vẫn một hàng mỗi câu; test xuất trong `cargo test --workspace` đạt.

## Bản build thử (không ký thật, không phát hành, phiên bản hiển thị 3.0.5)

Chứa cả ba thay đổi, build từ đúng `7f98dd0`:

- Mac arm64: `projects/recorder-live-translate/builds/mac/Recorder-Live-Translate-mac-3.0.5-test-integration-7f98dd0-arm64.zip`, 9.837.973 byte, SHA-256 `113207fdfef763e89e4e5a572861f9154b703cdaac7a10b088ee6e1eb45b5bf5` (`shasum -a 256 -c`: OK; `.sha256` và `HUONG-DAN-MAC-integration-7f98dd0.txt` nằm cạnh). Build: `cargo tauri build --target aarch64-apple-darwin --bundles app --config '{"bundle":{"createUpdaterArtifacts":false}}'`, ký ad-hoc, nén bằng `ditto`. `codesign --verify --deep --strict` đạt trên .app và sau khi giải nén; `lipo` = arm64; nhị phân chứa lệnh `segment_prefs_get`, gói JS chứa `seg-card`.
- Windows x64: `projects/recorder-live-translate/builds/windows/Recorder-Live-Translate-win-3.0.5-test-integration-7f98dd0-setup.exe`, 8.491.301 byte, SHA-256 `815fc244f25b7b0f803d78e9ccf80e4d3448648e9e940194074f73d1805936f6` (`shasum -a 256 -c` trên file đã chép: OK; `.sha256` nằm cạnh). Build bằng GitHub Actions `win-test-build` (run 47324993378, thành công) trên nhánh thử `test/win-build-integration-7f98dd0`, chỉ thêm commit workflow ghim `ref` về `7f98dd0`; bộ cài NSIS không ký, `file` nhận là PE32 Nullsoft installer. Nhánh thử này đã đẩy lên origin, không có tag hay Release.

## Chưa kiểm chứng

- Chưa chạy bản Mac và Windows trên máy thật.
- Chưa thử với âm thanh thật nhiều người nói qua Soniox thật. Test dùng Soniox giả có `speaker_key` dựng sẵn; việc Soniox nhận diện đúng người (diarization) ngoài đời chưa đo.
- Khi nhận diện người nói sai (hai người bị gán chung nhãn hoặc một người bị tách), dòng hiển thị sẽ theo nhãn sai đó; đây là giới hạn của nhãn, không phải của bộ gộp.

## Còn lại cho chủ

- Thử bản Mac và Windows với cuộc ghi nhiều người nói thật: bật "Nhãn người nói", nói xen kẽ, xem mỗi lần đổi người có sang dòng mới không; tắt nhãn thì dòng phải gộp như trước; mở thẻ "Gộp dòng hiển thị", đổi thông số khi đang ghi và xem câu kế tiếp theo quy tắc mới.
- Duyệt (nếu muốn) đổi mặc định; hiện tôi không đề xuất đổi.
- Quyết định khi nào merge `feat/integration-r1` vào `main`.
