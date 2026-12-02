---
type: report
status: draft
created: 2026-12-02
branch: feat/speaker-core
---

# Báo cáo: lõi nhãn người nói (ADR-20, T-S1 đến T-S5)

Nhánh `feat/speaker-core` (từ `main` b87381b), worktree `projects/rlt-speaker-core`. **Chưa merge.**
ADR gốc: `docs/adr-popup-ask-ai-speaker-labels.md` Phần 2 và bảng task Phần 3 (tệp này còn untracked ở cây `recorder-live-translate-v3`, không nằm trong nhánh này).

## CHƯA KIỂM (đọc trước)

- **Chưa chạy Soniox thật.** Không có khoá API và không có mẫu âm thanh. Mọi kiểm tra dùng `fake_server` (WebSocket giả trên loopback) và token tổng hợp.
- Chưa biết bằng thực nghiệm: token dịch có mang `speaker` không (code bỏ qua nhãn trên token dịch nên không phụ thuộc), nhãn final có đổi không, nhãn có đặt lại sau `next_stream()` không, độ trễ và chi phí diarization, hành vi quá 15 người.
- **Các ngưỡng làm mượt (1000 ms, 12 ký tự, nghỉ 10 s) là mức khởi điểm của ADR, chưa chỉnh bằng số đo nào.** T-S0 (spike) quyết định.
- Cờ chưa nối vào cài đặt người dùng nên chưa bật được trong app: `speaker_diarization` luôn `false` ở chỗ mở phiên (cột `settings.speaker_labels_default` thuộc T-S6).
- Chưa chạy `npm run test:unit`, `npm run test:i18n`, Playwright (không đụng giao diện ở lô này).

## Đã làm

| Task | Nội dung | Tệp chính |
|---|---|---|
| T-S1 | `SttToken.speaker: Option<String>`; parser nhận chuỗi hoặc số, rỗng/thiếu/kiểu khác = `None`; sửa mọi chỗ dựng literal | `rlt-segment/src/token.rs`, `rlt-soniox/src/parser.rs`, `tracker.rs` (test), `tests/common/mod.rs` |
| T-S2 | `SonioxConfig.speaker_diarization` (mặc định `false`); `start_message()` chỉ thêm `enable_speaker_diarization:true` khi bật; `soniox_settings` nhận cờ; `test_connection` dùng `connection_test_settings` luôn tắt | `rlt-soniox/src/config.rs`, `src-tauri/src/session/service.rs` |
| T-S3 | `speaker.rs` (`SpeakerSpan`, `push_token`, `resolve_label`, `SmoothingConfig`, `PrevLabel`); tracker gom span từ token nguồn final, gán `CompletedSegment.speaker_label` và `speaker_spans` | `rlt-segment/src/speaker.rs`, `tracker.rs`, `lib.rs` |
| T-S4 | `TranscriptFragment.speaker_key`; `can_join` không gộp khác khoá (kể cả Some/None); `continues` (chữ tạm) giữ nguyên | `rlt-segment/src/merger.rs` |
| T-S5 | `Event::Segment { .., stream_epoch: u32 }`, epoch tăng cùng `comp.next_stream()`; đoạn flush ở cuối luồng mang epoch của luồng đó | `rlt-soniox/src/session.rs`, `rlt-core/src/session.rs` (chỉ thêm `..` vào pattern), `tests/fake_server.rs` |

Tổng: 11 tệp sửa + 1 tệp mới (`speaker.rs`) + báo cáo này, khoảng +490/-26 dòng (xem `git diff main..feat/speaker-core`).

## Bằng chứng cờ tắt = tin nhắn cũ, và test_connection tắt

- `config::tests::start_message_is_byte_identical_to_the_pre_diarization_one_when_flag_off`: so chuỗi JSON đầy đủ, hai cấu hình (đầy đủ có hint + context, và tối thiểu). Chuỗi mong đợi là đầu ra của `start_message()` trước khi thêm cờ.
- `fake_server::scenario_flag_off_first_message_on_the_wire_is_the_old_one`: tin nhắn Soniox đầu tiên NHẬN TRÊN DÂY khi cờ tắt bằng đúng chuỗi cũ, không chứa "diarization".
- `config::tests::flag_on_adds_only_the_diarization_key`: bật cờ chỉ thêm đúng một khoá, vẫn giữ `enable_endpoint_detection` và `max_endpoint_delay_ms: 700` (ADR quyết định 2).
- `service::tests::test_connection_never_enables_speaker_diarization` và `session_settings_pass_the_diarization_flag_through_and_default_to_the_old_message`.
- `fake_server::scenario_flag_on_sends_the_flag_and_segments_carry_the_speaker_of_source_tokens`: cờ bật thì tin đầu có khoá; nhãn "9" trên token dịch bị bỏ, segment mang nhãn "1" của token gốc.
- `fake_server::scenario_epoch_increases_on_every_new_stream_and_labels_do_not_cross_streams`: đứt luồng hai lần, epoch 0, 1, 2. Test cũ `network_cut` cũng kiểm epoch 0 rồi 1.

## Lệnh đã chạy (trong worktree, `CARGO_TARGET_DIR` dùng chung với cây chính để tái dùng bộ nhớ đệm biên dịch)

```
cargo test --workspace                              -> exit=0, 774 passed, 0 failed (38 tệp kiểm thử)
cargo clippy --workspace --all-targets -- -D warnings -> exit=0, không cảnh báo
```

Dòng "Rust cannot catch foreign exceptions, aborting" trong log là đầu ra của một test cố ý (kiểm bắt panic), không phải lỗi. `cargo fmt --check` báo khác biệt ở `merger.rs` dòng 76: định dạng có sẵn từ trước, tôi không sửa (ngoài phạm vi).

## Điểm lệch / quyết định nhỏ cần chủ biết

1. **Token trạng thái `None` cũng được tính nguồn.** ADR ghi `translation_status == Original`. Tôi lấy "mọi token không phải dịch" vì khi Soniox không bật dịch, token nguồn có trạng thái `None`. Với cấu hình hiện nay (luôn bật dịch) hai cách cho kết quả như nhau.
2. **Quy tắc 3 (câu ngắn giữ nhãn trước) không giới hạn bằng khoảng nghỉ**, đúng chữ ADR. Hệ quả: câu ngắn sau một quãng nghỉ dài vẫn bị kéo về nhãn câu trước. Nếu thấy sai khi đo thì thêm giới hạn nghỉ.
3. **`prev` bị xoá ở `flush()`** (cuối mỗi luồng Soniox), vì nhãn luồng mới không liên hệ luồng cũ (R-S3). ADR nói "cùng luồng" nhưng không nói cách cài; đây là cách cài.
4. **Quy tắc 4 cần cả hai mốc** (`stream_start_ms` của câu và `stream_end_ms` của câu trước); thiếu một thì trả `None` thay vì đoán.
5. **Ngưỡng "dưới 3 từ" cài bằng số ký tự (12)** vì span chỉ lưu số ký tự theo ADR, không lưu số từ.
6. **Hoà phiếu**: ưu tiên nhãn câu trước (ổn định), sau đó nhãn xuất hiện trước. ADR không nói.
7. `Event::Segment` có thêm trường `stream_epoch`; chỗ duy nhất tiêu thụ ngoài test là `rlt-core/src/session.rs` (thêm `..`, T-S7 sẽ dùng).
8. ADR đếm 12 literal `SttToken {` trong 4 tệp; thực tế trên `main` là 5 (parser, tracker test x3, tests/common) và 1 `CompletedSegment {`. Chỉ ghi nhận, không ảnh hưởng.
9. `SpeakerSpan` không có `Serialize` (chưa thêm phụ thuộc serde vào `rlt-segment`); T-S6/T-S7 lo việc lưu `speaker_spans_json`.

## Chưa làm (đúng phạm vi)

- T-S0 (spike cần khoá + mẫu âm thanh của chủ), T-S6 trở đi (đợi db-designer: schema, `rlt-core` phát `SpeakerSeen`, DTO, UI, xuất file).
- Chưa tạo `speaker_key` dạng `"{stream_tag}:{epoch}:{label}"` (thuộc T-S7); lô này mới cung cấp nguyên liệu (`speaker_label`, `stream_epoch`, `TranscriptFragment.speaker_key`).

## Việc của chủ

1. Xem diff và báo cáo này, quyết định merge `feat/speaker-core`.
2. Cấp khoá Soniox và mẫu âm thanh để chạy T-S0, chỉnh ngưỡng làm mượt theo số đo.
3. Giao T-S6 trở đi sau khi db-designer xong schema.
