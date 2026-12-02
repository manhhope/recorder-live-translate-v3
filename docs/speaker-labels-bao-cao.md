# Nhãn người nói (ADR-20): báo cáo T-S6 đến T-S10

Nhánh `feat/speaker-core`, CHƯA gộp vào main. T-S1 đến T-S5 đã xong từ trước; T-S0 và T-S11 bỏ qua theo giao việc.

## Đã làm

| Việc | Commit | Nội dung |
|---|---|---|
| T-S6 | f67c160 | Migration khối 15 (ADR-20) nối vào `rlt-store`: `settings.speaker_labels_default`, `sessions.speaker_labels`, `caption_lines.speaker_key/speaker_spans_json`, bảng `session_speakers`. Có test nâng cấp 14 -> 15. |
| T-S7 | e84b76c | `rlt-core` tạo khoá `{stream_tag}:{epoch}:{label}`, ghi `session_speakers` TRƯỚC dòng, phát `SpeakerSeen` trước dòng đầu của khoá đó. |
| T-S8 | 67a222a | Lệnh `speaker_rename`, `speakers_list` (chỉ cửa sổ chính, có trong `capabilities/main.json`), `speakerLabels` trong `RecordPrefs` (khoá khi đang ghi, Rust trả `recording_locked`), DTO và `api.ts`. |
| T-S9 | 99f4a64 | Chip người nói ở màn Ghi và màn Phiên; hộp đổi tên là một lớp trong sổ lớp Esc; công tắc "Speaker labels (experimental)" mặc định TẮT, khoá khi đang ghi; chuỗi en và pt-PT. |
| T-S10 | 0624e0f | Xuất TXT, MD, SRT, DOCX có tên người nói; ô chọn `exp.speakers`. |

### Quy tắc ADR 4.3 (đều có test)
- Khoá người nói = (stream_tag, stream_epoch, label), không bao giờ theo `source` của dòng. Test: `speaker_key_uses_mix_tag_for_mixed_sessions_and_not_the_line_source`.
- Lệnh mới chỉ cho cửa sổ chính; `non_main_windows_cannot_touch_shell_secrets_or_quit` vẫn qua; `npm run check:caps` OK (83 lệnh).
- Tin nhắn Soniox đầu tiên giống hệt khi cờ TẮT, và `test_connection` không bật diarization (test ở T-S1 đến T-S5, vẫn xanh).

### Xuất file (T-S10)
- Nhãn TXT: `[00:00:01] System · Ana: ...`. MD: `**System · Ana**: ...` (tên đi qua `md_escape`). SRT: chỉ tên, `Ana: ...` ở dòng đầu của cue. DOCX: tên in đậm trong dòng tiêu đề, tên được escape XML.
- Đầu file TXT, MD, DOCX có dòng `Speakers: Ana, Speaker 2` (nhãn `exp.lbl.speakers`). Tên mặc định theo ngôn ngữ lúc xuất: `Speaker N` hoặc `Participante N`.
- Hộp xuất: ô "Include speaker names" mặc định BẬT khi phiên có nhãn, ẩn khi không có. Tắt ô = file y hệt phiên cũ (test so sánh từng ký tự).
- `Labels` thêm `speakers` và `speaker`, khớp khoá phẳng `exp.lbl.speakers`, `exp.lbl.speaker` (test `export_labels_match_flat_locale_keys`).
- Lệnh `session_export` thêm tham số tuỳ chọn `withSpeakers` (mặc định true).

### Quyết định bám mockup thay vì ADR
- pt-PT dùng "Participante" (mockup), ADR ghi "Orador".
- Tên tối đa 24 ký tự, không trùng người khác trong cùng phiên (không phân biệt hoa thường); lỗi `speaker_name_invalid`, `speaker_name_duplicate`. Kiểm ở cả Rust lẫn giao diện.
- Công tắc lưu qua `RecordPrefs.speakerLabels`, không thêm lệnh mới cho cờ.

## Bằng chứng (chạy trên nhánh, macOS)
- `cargo test --workspace --no-fail-fast`: 974 pass, 0 fail (dòng `fatal runtime error: Rust cannot catch foreign exceptions` trong log là tiến trình con cố ý của `panel_real_window`, không phải lỗi). Test `rlt-soniox` `start_message_is_byte_identical...` có kỳ vọng `language_hints` cũ (`["pt","en"]`) lệch với quy tắc hint của main sau khi gộp (giữ thứ tự ngôn ngữ nghe, không chèn đích); đã sửa kỳ vọng thành `["en","pt"]`, vẫn khoá việc cờ diarization tắt không thêm khoá mới. Chi tiết: (rlt-features 84 + 49, rlt-app 219, rlt-core 93, ...). Có 6 test snapshot mới ở `crates/rlt-features/tests/export_speakers.rs`: TXT, MD, SRT, DOCX, mỗi định dạng có và không nhãn, cộng SRT chỉ-dịch và phiên cũ không đổi.
- `cargo clippy --workspace --all-targets -- -D warnings`: sạch. (Sửa luôn 3 chỗ `await_holding_lock` trong test T-S7 của chính tôi và thêm `allow(too_many_arguments)` cho `session_export`.)
- `npm run test:unit` 117 pass; `npm run test:i18n` 12 pass; `npm run scan:i18n` 0 chuỗi cứng; `npm run check:caps` OK; `vite build` OK.
- Playwright (`npx playwright test`): 371 pass, 204 skipped, 0 fail. Lỗi `ask-ai.spec.ts:29` trước đó (nhận `s-weekly`, mong `sess-live`) đã sửa: `src/lib/rec.svelte.ts` không gán `app.lastSession` (bản ask-bubble gán trong `record-store.svelte.ts`, file này không còn sau khi gộp), nay gán ở ba chỗ có session id (sự kiện `state`, `stopped`, `sync`).
- Migration: test nâng cấp 14 -> 15 trong `rlt-store`.

## CHƯA KIỂM
- Chưa chạy với khoá Soniox thật và giọng người thật. Mọi thứ về nhãn là test với server giả (`fake_server`) và lớp Tauri giả của Playwright. Độ chính xác nhãn, chi phí, độ trễ: chưa đo, các ngưỡng trong ADR chưa được kiểm.
- ADR-18 (`one_way` của Soniox) vẫn chưa xác minh thực nghiệm.
- Chưa so mắt giao diện với mockup `popup-ask-ai-speaker-labels.html` (chỉ đọc bản `.md`); màu chip, khoảng cách, bố cục chưa được người nhìn.
- Chưa chạy trên Windows (chỉ macOS).
- Chưa làm từ mockup: chip "đoán", "chưa rõ", "đang nói"; gộp người nói; chip và công tắc ở cửa sổ phụ đề; bảng người nói SP-17; các phần của popup Hỏi AI. Chỉ làm chip + đổi tên + công tắc + xuất file.
- Câu chữ pt-PT "Participante", "Participantes" cần người bản ngữ xem lại (ADR/giao việc ghi "Orador").
- Migration được đánh số khối 15 (do xung đột số). Tài liệu ADR-21 hiện ghi số khác, phải đổi thành 16 khi làm.
- Chưa kiểm khả năng bong bóng Hỏi AI chồng lên banner cập nhật trong khung hình khi có chip.
- Trần ký tự và hành vi khi tên có ký tự RTL, emoji ghép: chưa thử ở DOCX/Word thật; chưa mở file .docx bằng Word.
- Test e2e `ask-ai.spec.ts:29` đang đỏ (xem trên).

## Việc để lại cho chủ
- So mắt với mockup bằng giọng thật; duyệt báo cáo và quyết định gộp; Reviewer và QA.
