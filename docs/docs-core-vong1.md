# Báo cáo vòng sửa 1: tài liệu Hỏi AI

Nhánh `feat/docs-core-r2`, rebase trên `feat/speaker-core` tại `f4d8a8c` (đã có `feat/ask-bubble`). Chưa push, merge, tag hay phát hành. Các commit vòng sửa: `70fda68` (D-1, D-2, D-4, D-5 và migration), `fdcfcdf` (căn test migration v16, cập nhật ảnh Playwright), `46f3ea4` (từ chối LZWDecode trước parser và test hồi quy). D-3 được giải quyết bởi thay đổi đã có trên nhánh nền.

## Kết quả theo review

- **D-1, còn thiếu điều kiện RSS cứng:** FlateDecode bị giới hạn tổng đầu ra 64 MiB, với deadline 60 giây được kiểm trong vòng đọc theo khối 8 KiB. Bổ sung quét từ điển LZW trước `Document::load_mem`, từ chối `/LZWDecode` bằng `doc_unsupported`; test `pdf_lzw_filter_is_rejected_before_unbounded_decoder_runs` xác nhận nhánh đó. Test bom Flate 4 MiB với ngưỡng 1 MiB trả `doc_too_large`; test timeout trả `doc_timeout`. Tuy vậy, đây là trần dữ liệu giải nén, không phải giới hạn RSS cấp tiến trình. Converter hiện chạy trong thread của app. Không thể thay thế bằng `RLIMIT_RSS`: Linux hiện đại chỉ thực thi giới hạn này trên kernel 2.4.x trước 2.4.30; tài liệu macOS mô tả nó như mức ưu tiên lấy RAM khi hệ thống thiếu bộ nhớ, không phải chặn cấp phát cứng. Để đạt D-1 cần đưa parser vào helper process được đóng gói cùng app, giới hạn bộ cấp phát của helper (bao gồm cả các cấp phát Rust của parser) và cưỡng chế timeout bằng cách kết thúc helper. Phần helper, đóng gói và kiểm chứng RSS chưa được triển khai, vì vậy D-1 vẫn chưa đạt yêu cầu nghiệm thu.
- **D-2, đã sửa:** 13 kết quả của `scan:i18n` là chuỗi đã bọc trong biểu thức Svelte lồng nhau, không phải chuỗi thiếu khóa. Scanner nay bỏ qua biểu thức cân bằng và chuỗi literal bên trong; các bản dịch chỉ có `en` và `pt-PT`. `npm run scan:i18n` thoát 0, báo `So chuoi cung tim thay: 0`; `npm run test:i18n` qua 12/12.
- **D-3, đã sửa qua rebase:** nguyên nhân là nhánh docs thiếu cập nhật `app.lastSession` khi nhận sự kiện dừng ghi âm. Thay đổi ở `feat/speaker-core` khắc phục trạng thái này. `npx playwright test test/e2e/ask-ai.spec.ts` qua 9/9 sau rebase; toàn bộ Playwright cũng qua.
- **D-4, đã thu hẹp theo ADR:** cửa sổ `ask-ai` chỉ được cấp 7 lệnh cần cho nhập, liệt kê, xem trước, gắn/tháo tài liệu và đồng ý gửi. Lệnh thống kê, xóa kho và thu hồi đồng ý chỉ còn ở cửa sổ chính. Mô tả và `scripts/check-capabilities.mjs` ghi/kiểm chính xác tập quyền. `npm run check:caps` thoát 0, 83 lệnh trong manifest đều được cấp đúng. Cách xử lý cần chủ dự án duyệt như mục “Còn chủ dự án”.
- **D-5, đã sửa:** sanitizer loại thêm ký tự định dạng không nhìn thấy, gồm U+200B–U+200F, U+2060–U+2069, U+180E và U+FEFF. Test `removes_zero_width_format_characters` qua trong `cargo test --workspace`.
- **D-6, không đổi:** giữ `bytes.clone()` trong `ai_doc_import`; service hiện nhận quyền sở hữu `Vec<u8>` trong khi request đang được mượn. Bỏ clone sẽ cần đổi cách truyền dữ liệu rộng hơn, không còn là sửa nhỏ ít rủi ro.

## Rebase và kiểm chứng

Migration tài liệu là **16**, giữ migration speaker 15; schema SQL, test store và locale đã được hợp nhất. Test nâng từ user_version 14 lên 16, danh sách migration và số hàng được cập nhật. `package.json`, `AskAiPopup.svelte` và ảnh snapshot được hòa nhập với nhánh nền.

Các lệnh đã chạy sau rebase:

- `cargo test --workspace` - thoát 0; toàn bộ workspace qua, gồm mẫu PDF/PPTX/DOCX nhỏ trong `crates/rlt-docs/tests/fixtures`, test bom Flate và test LZW.
- `cargo clippy --workspace -- -D warnings` - thoát 0.
- `npm run build` - thoát 0.
- `npm run test:unit` - 125 qua.
- `npm run test:i18n` - 12 qua.
- `npm run scan:i18n` - thoát 0, không còn chuỗi cứng.
- `npm run test:api` - 6 qua.
- `npm run check:caps` - thoát 0, quyền hợp lệ.
- `npx playwright test test/e2e/ask-ai.spec.ts --reporter=line` - 9 qua khi chạy riêng, gồm ca test dòng 29.
- `npx playwright test` - 377 qua, 204 bỏ qua, tiến trình thoát 0. Trên macOS, kiểm tra P-06 được đánh dấu expected-fail theo điều kiện nền tảng của test; không làm suite thất bại.

Chưa mở PR nên không có kết quả CI từ PR.

## Bản Mac thử

`cargo tauri build --target aarch64-apple-darwin --bundles app` đã tạo app arm64. Bước ký updater của Tauri báo có public key nhưng thiếu `TAURI_SIGNING_PRIVATE_KEY`; app bundle vừa tạo được đóng gói thử bằng `ditto`, không đọc hay thay đổi secret. `shasum -a 256` xác nhận:

- `projects/recorder-live-translate/builds/mac/recorder-live-translate-docs-test-46f3ea4.zip`
- SHA-256: `06247d9327172f0cd9ad53ee16f29d1796042e06533c7b8d054037cc4184c4e2`
- Tệp checksum tương ứng: `projects/recorder-live-translate/builds/mac/recorder-live-translate-docs-test-46f3ea4.zip.sha256`

Đây là gói thử chưa ký, chưa được chạy kiểm tra thủ công trên máy macOS khác.

## Còn chủ dự án / chưa kiểm

- Duyệt cách cấp đúng 7 quyền tài liệu cho cửa sổ `ask-ai` (D-4).
- Chạy thử thực tế trên Windows và macOS rồi quyết định bước tiếp theo.
- T-D12: kiểm với bộ tài liệu thật nhỏ. Test hiện dùng fixture tạo riêng, không dùng tài liệu thật.
- D-7: kéo thả tệp vào cửa sổ chính chưa được kiểm.
- CI xanh qua PR nháp chưa kiểm vì không tạo PR/push.
