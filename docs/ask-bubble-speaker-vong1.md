# Vòng 1: Hỏi AI (B-1, B-2) và tên người nói trên Drive (S-1)

Ngày 2026-12-04. Chưa gộp vào main, chưa gắn tag, chưa phát hành.

## Nhánh và commit

| Mục | Nhánh | Commit | Nội dung |
|---|---|---|---|
| B-1, B-2 | `feat/ask-bubble` | `273b10e` | Sửa popup Hỏi AI và 3 test Playwright mới |
| Gộp | `feat/speaker-core` | `32a2178` | Merge commit `--no-ff` (cha: `f4d8a8c` và `273b10e`), có giải xung đột tay |
| S-1 | `feat/speaker-core` | `073cc5a` | Tên người nói không lên Drive mặc định, thêm công tắc |
| Báo cáo | `feat/speaker-core` | commit chứa file này | Chỉ thêm tài liệu |

## B-1: bấm menu ngữ cảnh hoặc hộp thoại thuật ngữ không còn đóng popup

- Nguyên nhân: logic bấm ra ngoài của `AskBubble.svelte` coi `.ctxmenu` và `.tdlg` là "ngoài popup".
- Sửa: miễn trừ `[data-ask-trigger], .ctxmenu, .tdlg` trong `src/lib/AskBubble.svelte`.
- Test: `test/e2e/ask-bubble.spec.ts`, ca B-1. Đã thấy thất bại trước khi sửa, qua sau khi sửa.

## B-2: đổi mục tiêu không mất bản nháp và câu trả lời đang chạy

- Nguyên nhân: `{#key app.askTarget}` dựng lại toàn bộ popup nên mất bản nháp và câu trả lời đang chạy.
- Sửa: bỏ `{#key}`. `AskAiPopup.svelte` giữ phiên `active`. Khi đổi mục tiêu: nếu đang bận (`busy`) thì giữ phiên cũ, hiện dòng báo `ask.pop.switch.wait` và chỉ đổi khi xong; nếu rảnh thì đổi ngay mà vẫn giữ bản nháp.
- Test: 2 ca (đang bận, không bận) dùng `rlt.aiHold` và `rlt.aiRelease` trong `tauri-mock.ts`. Đã thấy thất bại trước khi sửa.
- Chuỗi mới: `ask.pop.switch.wait` ở en và pt-PT.

## S-1: tên người nói không lên Google Drive mặc định

- `export_session_drive(store, id, labels, include_names)` trong `export.rs`: khi tắt, bỏ `display_name` khỏi bản gửi, file chỉ có nhãn trung tính `Speaker N`. Không đụng dữ liệu trong DB.
- `drive::SyncOptions { include_speaker_names }`, mặc định `false`. `sync_session` và `run_job` cũ giữ nguyên hành vi và gọi bản mới với tuỳ chọn tắt.
- Lệnh `drive_sync` và `drive_sync_now` nhận `shareSpeakerNames` tuỳ chọn. Thiếu tham số nghĩa là tắt, nên lời gọi cũ không bao giờ đưa tên lên Drive.
- Giao diện: công tắc "Send speaker names to Drive" / "Enviar nomes dos oradores para o Drive" ở Cài đặt, thẻ Google Drive. Mặc định tắt, nhớ ở localStorage `rlt.drive.prefs`. Nút Sync ngay ở Cài đặt và nút Sync ở màn Phiên đều truyền giá trị này.
- Chuỗi mới: `set.drive.names`, `set.drive.names.hint`, chỉ en và pt-PT.
- Test chứng minh:
  - `drive_mac_dinh_khong_gui_ten_nguoi_noi`: payload gửi đi không chứa "Ana" hay "Ferreira", có "Speaker 1" và nội dung.
  - `drive_tuy_chon_mac_dinh_tat_va_tat_van_khong_co_ten`: `SyncOptions::default()` là tắt.
  - `drive_bat_cong_tac_moi_co_ten_nguoi_noi`: bật thì có tên.
  - `xoa_ten_chi_o_ban_gui_khong_dong_vao_csdl`: tên vẫn còn trong DB.
  - 4 test đơn vị `drive-prefs.test.ts` (mặc định tắt, giá trị hỏng cũng tắt).
  - Playwright: công tắc tắt mặc định, `drive_sync_now` nhận `shareSpeakerNames=false`, bật thì `true`, nhớ sau khi tải lại.

### Lệch so với yêu cầu, cần chủ biết

- Nhãn trung tính trên Drive luôn là **"Speaker 1" bằng tiếng Anh**, kể cả khi app chạy pt-PT. Lý do: file Drive hiện luôn dùng nhãn tiếng Anh (`Labels::en()`), và bộ nhãn pt-PT của xuất file ghi "Participante", không phải "Orador". Muốn "Orador 1" trên Drive thì phải đổi ngôn ngữ của cả file Drive, tôi chưa làm vì vượt phạm vi. Câu chữ ở màn Cài đặt pt-PT đã ghi đúng là "Speaker 1".
- Công tắc lưu ở máy (localStorage), không lưu trong DB, nên không cần migration.

## Migration với docs-core-r2

- Không sửa migration của speaker (15).
- Gộp thử `feat/speaker-core` với `feat/docs-core-r2` trong worktree tạm (đã xoá). `docs/schema-v3.sql` tự gộp sạch: khối 15 (speaker) rồi khối 16 (docs, bảng `ai_documents` và các bảng liên quan), không trùng bảng.
- `cargo test --workspace` trên bản gộp thử: 1109 qua, 0 hỏng.
- **Xung đột còn lại ở phần giao diện** (3 file): `package.json`, `src/ai/AskAiPopup.svelte`, `test/e2e/tauri-mock.ts`. Cần người giải khi gộp thật; tôi không giải vì không gộp vào nhánh khác trong vòng này.

## Kiểm chứng trên `feat/speaker-core` tại `073cc5a`

| Lệnh | Kết quả |
|---|---|
| `cargo test --workspace` | exit 0, 978 qua, 0 hỏng |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `npm run test:unit` | exit 0, 121 qua, 0 hỏng |
| `npm run test:i18n` | exit 0, 12 qua |
| `npm run scan:i18n` | exit 0, 0 chuỗi cứng |
| `npm run test:api` | exit 0, 6 qua |
| `npm run check:caps` | exit 0, 83 lệnh khớp manifest |
| Playwright đầy đủ (chromium và chromium-win) | exit 0, 375 qua, 204 bỏ qua (bỏ qua theo cấu hình có sẵn, tôi không đổi) |

Playwright chạy bằng bản cấu hình cục bộ (cổng 4373, thư mục dựng riêng) vì cổng 4173 đang bị một tiến trình `vite preview` cũ chiếm; tôi không tắt tiến trình đó. File cấu hình cục bộ không được commit.

## Bản thử Mac

- Dựng từ `073cc5a` (sau đó chỉ thêm file tài liệu này), arm64, ký bằng chứng chỉ nội bộ "RLT Local Signing" (không notarize).
- File: `projects/recorder-live-translate/builds/mac/Recorder-Live-Translate-mac-3.0.5-test-speaker-073cc5a-arm64.zip`, nén bằng `ditto`.
- SHA-256: `1465db7b4a5d7e690c28215627004b8e66323d3232ee165529e5f95a5a42fc68`

## Chưa kiểm, để chủ làm

- Chạy tay bản zip: popup Hỏi AI (bấm menu và hộp thoại thuật ngữ), đổi mục tiêu khi đang gõ nháp và khi đang chờ trả lời, công tắc tên người nói rồi xem file thật trên Drive.
- Chưa gửi lên Google Drive thật: bằng chứng "không có tên" là test Rust với client Drive giả đọc đúng nội dung `UploadRequest`, không phải file thật trên Drive.
- Giải 3 xung đột giao diện với docs-core-r2, rồi quyết định gộp, gắn tag, phát hành.
- `svelte-check` báo 282 lỗi sẵn có (cấu hình đuôi `.ts` trong import), không thuộc cổng yêu cầu và không do vòng này gây ra.
