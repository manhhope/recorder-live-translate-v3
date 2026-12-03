# Báo cáo vòng sửa 1: tài liệu Hỏi AI

Nhánh `feat/docs-core-r2`, rebase trên `feat/speaker-core` tại `f4d8a8c` (đã có `feat/ask-bubble`). Chưa push, merge, tag hay phát hành. Các commit vòng sửa: `70fda68` (D-1, D-2, D-4, D-5 và migration), `fdcfcdf` (căn test migration v16, cập nhật ảnh Playwright), `46f3ea4` (từ chối LZWDecode trước parser và test hồi quy), `ef6dd7b` (D-1 hoàn tất: converter chạy trong tiến trình helper riêng với trần bộ nhớ cứng). D-3 được giải quyết bởi thay đổi đã có trên nhánh nền.

## Kết quả theo review

- **D-1, đã sửa (vòng nghiệm thu lần 2, commit `ef6dd7b`):** converter nay chạy trong **tiến trình helper riêng** với trần bộ nhớ cứng và hạn chót bằng cách giết tiến trình. Các lớp cũ vẫn giữ (trần 64 MiB byte giải nén Flate, hạn 60 giây giữa các khối, từ chối `/LZWDecode` bằng quét byte), nhưng không còn là hàng rào duy nhất.
  - **Cách làm:** `rlt_docs::helper`. App chạy lại chính nó với cờ `--rlt-docs-helper` (không phải đóng gói thêm tệp; `main.rs` thoát vào chế độ helper trước mọi khởi tạo GUI, plugin, CSDL). Tệp gửi qua stdin, markdown trả qua stdout, không ghi đĩa, không mạng.
  - **Trần RAM cứng:** helper khai báo `#[global_allocator] CapAlloc`, đếm byte heap đang giữ. Vượt `Limits::max_memory_bytes` (mặc định 1 GiB) thì cấp phát thất bại, Rust huỷ tiến trình (abort) và ghi dấu `RLT_DOCS_MEM_CAP` ra stderr; cha đổi thành `doc_too_large`. Không dùng `RLIMIT_RSS` (Linux hiện đại không thực thi, macOS chỉ coi là mức ưu tiên). Cơ chế này giống nhau trên macOS, Windows và Linux. Thiếu cờ `--mem-limit=` thì helper từ chối chạy. Binary app thường (không có cờ) chỉ chuyển tiếp sang bộ cấp phát hệ thống.
  - **Hạn chót cứng:** cha chờ `timeout` + 5 giây ân hạn, quá hạn thì `kill` tiến trình rồi trả `doc_timeout`, kể cả khi parser kẹt giữa một trang (điều mà thread trong tiến trình không làm được).
  - **Fail-closed:** `AiService` mặc định `DocConverter::Unset`, nhập tài liệu trả `doc_corrupt` và không bao giờ ngầm chạy parser trong tiến trình app. App chính gọi `with_doc_helper(HelperCommand::current_exe()?)`; chạy trong tiến trình chỉ có qua `with_in_process_doc_converter_for_tests` (ẩn khỏi tài liệu).
  - **Giải quyết LZW:** thử nghiệm cho thấy bộ quét byte `/LZWDecode` **lọt** khi tên bộ lọc viết thoát `/LZW#44ecode` mà lopdf vẫn giải mã. Bom LZW 200 MiB với tên thoát nay bị chặn bởi trần bộ nhớ của helper (`doc_too_large`, lý do "memory limit"), không cần tin bộ quét chuỗi.
  - **Bằng chứng (đều chạy thật, không mock):** `crates/rlt-docs/tests/isolated.rs` (10 test): ba tệp mẫu thật cho markdown y hệt bản trong tiến trình; mã lỗi (`doc_encrypted`, `doc_empty_text`, `doc_unsupported`, `doc_corrupt`, `doc_too_large`) đi qua ranh giới tiến trình; bom Flate 96 MiB bị `doc_too_large`; bom Flate với trần byte giải nén bị gỡ (`u64::MAX`) vẫn bị trần heap 48 MiB giết helper và trả `doc_too_large` ("memory limit"); bom LZW tên thoát bị chặn; app tiếp tục chạy sau khi helper chết; helper không bao giờ trả lời bị giết ở `timeout + ân hạn` và trả `doc_timeout`; helper chết không có dấu trần là `doc_corrupt`, không phải `doc_too_large`. `src-tauri/tests/docs_helper.rs` (4 test) chạy đúng **tệp chạy của app** ở chế độ helper (xác nhận `main.rs` và bộ cấp phát toàn cục hoạt động) và `AiService::import_document` đi qua helper; không đặt helper thì từ chối.
  - **Đo RSS thật:** chạy test bom trong binary app dưới `/usr/bin/time -l`: RSS tối đa của cả cây tiến trình là **42,9 MB** với trần 48 MiB, trong khi bom đòi hơn 96 MiB; ca nhập tệp mẫu thật là 21,1 MB.
  - **Giới hạn còn lại, nói thẳng:** trần đếm byte heap Rust đang sống (mọi thư viện chuyển đổi là Rust thuần, không cấp phát ngoài). Một lần `realloc` của bộ đệm lớn nhất có thể tạm giữ cả bản cũ và mới nên RSS đỉnh có thể vượt trần đến khoảng 2 lần bộ đệm đó. Chưa có sandbox hệ điều hành (job object Windows, seccomp, App Sandbox) và chưa chạy trên Windows thật. Parser vẫn chạy cùng quyền người dùng như app.
- **D-2, đã sửa:** 13 kết quả của `scan:i18n` là chuỗi đã bọc trong biểu thức Svelte lồng nhau, không phải chuỗi thiếu khóa. Scanner nay bỏ qua biểu thức cân bằng và chuỗi literal bên trong; các bản dịch chỉ có `en` và `pt-PT`. `npm run scan:i18n` thoát 0, báo `So chuoi cung tim thay: 0`; `npm run test:i18n` qua 12/12.
- **D-3, đã sửa qua rebase:** nguyên nhân là nhánh docs thiếu cập nhật `app.lastSession` khi nhận sự kiện dừng ghi âm. Thay đổi ở `feat/speaker-core` khắc phục trạng thái này. `npx playwright test test/e2e/ask-ai.spec.ts` qua 9/9 sau rebase; toàn bộ Playwright cũng qua.
- **D-4, đã thu hẹp theo ADR:** cửa sổ `ask-ai` chỉ được cấp 7 lệnh cần cho nhập, liệt kê, xem trước, gắn/tháo tài liệu và đồng ý gửi. Lệnh thống kê, xóa kho và thu hồi đồng ý chỉ còn ở cửa sổ chính. Mô tả và `scripts/check-capabilities.mjs` ghi/kiểm chính xác tập quyền. `npm run check:caps` thoát 0, 83 lệnh trong manifest đều được cấp đúng. Cách xử lý cần chủ dự án duyệt như mục “Còn chủ dự án”.
- **D-5, đã sửa:** sanitizer loại thêm ký tự định dạng không nhìn thấy, gồm U+200B–U+200F, U+2060–U+2069, U+180E và U+FEFF. Test `removes_zero_width_format_characters` qua trong `cargo test --workspace`.
- **D-6, không đổi:** giữ `bytes.clone()` trong `ai_doc_import`; service hiện nhận quyền sở hữu `Vec<u8>` trong khi request đang được mượn. Bỏ clone sẽ cần đổi cách truyền dữ liệu rộng hơn, không còn là sửa nhỏ ít rủi ro.

## Rebase và kiểm chứng

Migration tài liệu là **16**, giữ migration speaker 15; schema SQL, test store và locale đã được hợp nhất. Test nâng từ user_version 14 lên 16, danh sách migration và số hàng được cập nhật. `package.json`, `AskAiPopup.svelte` và ảnh snapshot được hòa nhập với nhánh nền.

Các lệnh đã chạy lại sau commit `ef6dd7b` (kết quả thật):

- `cargo test --workspace` - thoát 0; 1105 test qua, 0 lỗi (gồm `isolated.rs` 10 test và `src-tauri/tests/docs_helper.rs` 4 test).
- `cargo clippy --workspace --all-targets -- -D warnings` - thoát 0.
- `npm run build` - thoát 0.
- `npm run test:unit` - 125 qua.
- `npm run test:i18n` - 12 qua.
- `npm run scan:i18n` - thoát 0, không còn chuỗi cứng.
- `npm run test:api` - 6 qua.
- `npm run check:caps` - thoát 0, quyền hợp lệ.
- `npx playwright test test/e2e/ask-ai.spec.ts --reporter=line` - 9 qua khi chạy riêng, gồm ca test dòng 29.
- `npx playwright test` - 377 qua, 204 bỏ qua (theo nền tảng), thoát 0.
- Kiểm tay trên `.app` release arm64 vừa build: `rlt-app --rlt-docs-helper --mem-limit=1073741824` chuyển `vi_report.docx` thoát 0 và trả khung kết quả (tag 0); cùng tệp với `--mem-limit=1048576` thì helper bị huỷ (SIGABRT) kèm dấu `RLT_DOCS_MEM_CAP` ở stderr.

Chưa mở PR nên không có kết quả CI từ PR.

## Bản Mac thử

Bản dựng từ commit `ef6dd7b` (chỉ khác sau đó là tài liệu): `cargo tauri build --target aarch64-apple-darwin --bundles app` tạo app arm64 (`lipo -archs`: arm64). Bước ký updater của Tauri báo có public key nhưng thiếu `TAURI_SIGNING_PRIVATE_KEY` (như các lần trước, không đọc hay thay đổi secret); app bundle vẫn tạo xong và được đóng gói bằng `ditto`:

- `projects/recorder-live-translate/builds/mac/recorder-live-translate-docs-test-ef6dd7b.zip` (9,99 MB)
- SHA-256: `278b9ec598d961ae7d65933b7b298a458c617561919c0bab7a4a8980a0eb5779`
- Tệp checksum: `projects/recorder-live-translate/builds/mac/recorder-live-translate-docs-test-ef6dd7b.zip.sha256`

Gói thử chưa ký, chưa chạy thủ công trên máy macOS khác. Bản zip cũ `...-46f3ea4.zip` không còn đại diện cho mã hiện tại (chưa có helper).

## Còn chủ dự án / chưa kiểm

- Duyệt cách cấp đúng 7 quyền tài liệu cho cửa sổ `ask-ai` (D-4).
- Chạy thử thực tế trên Windows và macOS rồi quyết định bước tiếp theo. Riêng Windows: helper chạy bằng `CREATE_NO_WINDOW`, chưa được thử thật; cần kiểm app khởi chạy lại chính nó không nháy cửa sổ và không bị phần mềm diệt virus chặn.
- Chưa có sandbox hệ điều hành cho helper (job object Windows, App Sandbox macOS); trần bộ nhớ là bộ đếm heap, nêu rõ giới hạn ở mục D-1.
- T-D12: kiểm với bộ tài liệu thật nhỏ. Test hiện dùng fixture tạo riêng, không dùng tài liệu thật.
- D-7: kéo thả tệp vào cửa sổ chính chưa được kiểm.
- CI xanh qua PR nháp chưa kiểm vì không tạo PR/push.
