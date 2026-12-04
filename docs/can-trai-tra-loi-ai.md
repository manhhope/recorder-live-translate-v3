# Chữ AI trả lời trong popup Hỏi AI căn trái

Nhánh `feat/integration-r1`, commit sửa `67d98b7`. Chưa merge `main`, chưa tag.

## Nguyên nhân gốc

`src/styles/app.css` có lớp toàn cục `.fl{font-size:16px;width:20px;text-align:center;line-height:1}` dành cho lá cờ ngôn ngữ. Popup nổi (`AskAiPopup.svelte`) dùng cùng tên `fl` cho biến thể "nổi" (`class:fl={floating}`, `.ask.fl{width:100%...}`). Hậu quả: thẻ `<section class="ask fl">` nhận `text-align:center` toàn cục, mọi chữ bên trong kế thừa (bong bóng AI, câu hỏi, lỗi, dòng tài liệu đã dùng). Đo bằng Playwright: chuỗi `.bub`, `.bw`, `.msg`, `.log`, `.ask` đều `center`.

Sửa tại gốc, không chồng ghi đè: đổi tên biến thể thành `flt` (2 chỗ trong `AskAiPopup.svelte`). Lớp `.fl` của cờ ngôn ngữ (`LangSelect.svelte`) giữ nguyên.

Hệ quả phụ cần biết: cũng nhờ đó popup nổi thôi bị `line-height:1` và `font-size:16px` rò từ `.fl`, nên khoảng cách dòng trong popup nổi về 1,4 như thiết kế (thoáng hơn trước một chút). Câu hỏi của người dùng vẫn nằm bên phải (`align-self:flex-end` không đổi); chữ trong bong bóng đó giờ cũng căn trái.

Chip trích dẫn là `<button>` nên chữ trong chính nút giữ căn giữa (đúng cho nhãn nút), không đổi.

## Test

`test/e2e/ask-ai-can-trai.spec.ts`: en và pt-PT, cửa sổ 1100x760 và 640x480, 4 tình huống mỗi bên (16 test): trả lời xong kèm vị trí (câu hỏi sát mép phải, trả lời sát mép trái), đang stream, trả lời lỗi, có chip trích dẫn tài liệu (kèm dòng "tài liệu đã dùng"). Kiểm computed `text-align` là `left`/`start`. Đã chạy khi chưa sửa: các ca đỏ; sau sửa: 16/16 xanh. Không có ảnh baseline popup nên không cập nhật ảnh nào (các PNG trong `test/e2e/screenshots` do test ghi lại mỗi lần chạy; đã khôi phục, không đưa vào commit).

## Kiểm chứng

- `npm run test:unit`: 135 pass, 0 fail
- `npm run test:i18n`: 12 pass, 0 fail
- `npm run scan:i18n`: 0 chuỗi cứng
- `npm run check:caps`: OK (85/85 lệnh, quyền updater đúng)
- Playwright toàn bộ: 417 passed, 204 skipped (đặc thù nền tảng), 0 fail
- Rust không đổi nên không chạy clippy/cargo test.

## Bản build thử (không ký thật, không phát hành, hiển thị 3.0.5)

Ba việc cùng nhánh (t_f73d02de9268, t_5cb7b2911f4b, t_5242f41fb73c) đã xong và nằm trong nhánh trước commit này; bản dưới chứa mọi thay đổi trên nhánh, build từ `67d98b7`.

- Mac arm64: `projects/recorder-live-translate/builds/mac/Recorder-Live-Translate-mac-3.0.5-test-integration-67d98b7-arm64.zip`, 9.838.001 byte, SHA-256 `706f624bdd4f4a2fc88739f6c007cf455f2f01e4421d669e0d2ef468d681bae5` (`shasum -a 256 -c`: OK). Ký ad-hoc, `codesign --verify --deep --strict` đạt trước và sau khi giải nén, `lipo` = arm64. Kèm `.sha256` và `HUONG-DAN-MAC-integration-67d98b7.txt`.
- Windows x64: `projects/recorder-live-translate/builds/windows/Recorder-Live-Translate-win-3.0.5-test-integration-67d98b7-setup.exe`, 8.491.001 byte, SHA-256 `ae70583bc373e04ba7cae56cf072bbc2b59acd7672098bc3ba31440962130757` (`shasum -a 256 -c` trên file đã chép: OK; `.sha256` nằm cạnh). Build bằng GitHub Actions `win-test-build` (run 47328828682, thành công) trên nhánh thử `test/win-build-integration-67d98b7`, ghim `ref` về `67d98b791d60749e41f00cefedd8fca983d8a954`; bộ cài NSIS không ký, PE32 Nullsoft installer. Nhánh thử đã đẩy lên origin, không có tag hay Release.

## Chưa kiểm chứng

- Chưa chạy bản Mac và Windows trên máy thật; kiểm bằng mắt nằm ở phần chủ.

## Còn lại cho chủ

- Mở popup Hỏi AI trên bản build thử: chữ AI phải căn trái, câu hỏi của bạn vẫn nằm bên phải.
- Quyết định khi nào merge `feat/integration-r1` vào `main`.
