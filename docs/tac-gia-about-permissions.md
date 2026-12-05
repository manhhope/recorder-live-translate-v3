# Tác giả "hope" ở Giới thiệu và Quyền

Ngày: 2026-12-05. Nhánh: `feat/integration-r1`, commit tác giả **77b96b6** (cherry-pick tay từ 6b52669, cùng tree `00ba3cf`, nên kết quả kiểm bên dưới áp dụng nguyên cho 77b96b6). Chưa merge main, chưa tag.

## Đã làm

- Màn Giới thiệu và quyền (Cài đặt > "About and permissions") thêm một dòng ngay dưới Phiên bản: nhãn **Author** (en) hoặc **Autor** (pt-PT), giá trị **hope**. Nằm ở `src/screens/AboutTab.svelte`.
- Màn Welcome cấp quyền (cửa sổ hiện ở lần mở đầu và nút "Review permissions") thêm dòng cuối thân hộp thoại: **Author: hope** hoặc **Autor: hope**. Nằm ở `src/lib/PermWelcome.svelte`.
- Tên lấy từ MỘT hằng số: `APP_AUTHOR = "hope"` trong `src/lib/author.ts`. Hai màn cùng đọc hằng số này, không lặp chuỗi cứng. Chữ "hope" viết thường đúng như chủ ghi, không tự viết hoa.
- Khóa i18n mới, chỉ en và pt-PT: `set.about.author` ("Author" / "Autor") và `pw.author` ("Author: {name}" / "Autor: {name}").
- Không thêm email, không thêm liên kết. Một dòng CSS nhỏ `.pw-author` để có khoảng cách.

## Kiểm chứng (chạy ở cây sạch tại commit tác giả 6b52669, tree trùng 77b96b6)

- `npm run test:i18n`: 12/12 đạt.
- `npm run scan:i18n`: 0 chuỗi cứng.
- `npm run check:caps`: OK (85 lệnh trong manifest, quyền cập nhật đúng).
- `npm run test:unit`: 135/135 đạt.
- Playwright toàn bộ: 422 đạt, 0 lỗi, 204 bỏ qua (số bỏ qua có sẵn của bộ test, không do thay đổi này).
- Test mới `test/e2e/tac-gia.spec.ts` (5 test): hằng số bằng "hope"; About hiện "hope" ở en và pt-PT; Welcome hiện "Author: hope" / "Autor: hope"; kiểm nhãn đúng khóa.
- Đã xem ảnh chụp bố cục: About en và Welcome pt-PT, dòng tác giả nằm gọn, không đè nút.
- Không động đến Rust nên không chạy cargo test/clippy.

## Chưa kiểm

- Chưa nhìn trên bản build thật Mac và Windows (chủ kiểm bằng mắt).
- Chưa xem ảnh Welcome en và About pt-PT bằng mắt (test tự động đạt, cùng bố cục).

## Đề xuất cho chủ (chưa tự đổi)

- `LICENSE`: dòng bản quyền đang là "Copyright (c) 2026 manhhope". Chủ chưa chốt tên chủ bản quyền nên không sửa. Đề xuất: nếu muốn khớp với "hope" hiển thị trong app thì đổi thành "Copyright (c) 2026 hope", hoặc giữ "manhhope" nếu đó là tên pháp lý. Chủ chốt một cách rồi mới sửa.
- Metadata gói: `package.json` và `Cargo.toml` (workspace) hiện KHÔNG có trường `author` / `authors` (không phải trống, mà vắng mặt); chỉ có `license = "MIT"`. Chưa thêm gì. Đề xuất: thêm `"author": "hope"` vào `package.json` và `authors = ["hope"]` vào `[workspace.package]` của `Cargo.toml` nếu chủ đồng ý, rồi các crate kế thừa bằng `authors.workspace = true`. `tauri.conf.json` không có trường tác giả; `identifier` giữ nguyên.
