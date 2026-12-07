# Màn Cài đặt > Giới thiệu: điền thông tin pháp lý và hỗ trợ

Nhánh `feat/gioi-thieu-thong-tin`, tạo từ `origin/main` (cdb5f80) trong worktree `projects/rlt-gioi-thieu`. Commit `47ebb53`. `main` cục bộ vẫn ở cdb5f80, không merge. Không push gì lên repo nào.

## Kết quả

- (a) Dòng bản quyền: `© 2026 Nome. Bảo lưu mọi quyền.` (vi), `© 2026 Nome. All rights reserved.` (en), `© 2026 Nome. Todos os direitos reservados.` (pt-PT). Lấy từ khóa `h1.ab.copy`.
- (b) Thỏa thuận cấp phép: nút "Xem" mở bằng trình duyệt mặc định tới `https://github.com/manhhope/recorder-live-translate-releases/blob/main/EULA.md`.
- (c) Chính sách quyền riêng tư: nút "Xem" riêng tới `https://github.com/manhhope/recorder-live-translate-releases/blob/main/PRIVACY.md`.
- (d) Liên hệ hỗ trợ: liên kết `mailto:nguyenmanh.ktpm@gmail.com`, hiện đúng địa chỉ email.
- Bản nháp `PRIVACY.md` và `EULA.md` (song ngữ vi/en, đầu file ghi rõ "BẢN NHÁP, chưa duyệt, chưa luật sư rà") nằm ở `docs/release-repo/`. Chưa push.

## URL repo release và nguồn

`https://github.com/manhhope/recorder-live-translate-releases` (công khai, nhánh mặc định `main`; `gh repo view` xác nhận, hiện chỉ có `README.md`). Tìm thấy ở:
- `src-tauri/tauri.conf.json` dòng 75: endpoint cập nhật `.../recorder-live-translate-releases/releases/latest/download/latest.json`
- `.github/workflows/release.yml` dòng 3, 142, 159: `RELEASES_REPO: manhhope/recorder-live-translate-releases`
- `README.md`: liên kết trang Releases

URL dự kiến sau khi chủ push hai file lên nhánh `main` của repo release (ở gốc repo):
- `https://github.com/manhhope/recorder-live-translate-releases/blob/main/EULA.md`
- `https://github.com/manhhope/recorder-live-translate-releases/blob/main/PRIVACY.md`

Cho tới lúc đó, bấm hai nút sẽ mở trang GitHub 404.

## File đã đổi

| File | Thay đổi |
| --- | --- |
| `src/lib/support.ts` | Bỏ `company`, `website`; điền `email`, `eulaUrl`, `privacyUrl` (URL dựng từ một hằng repo release) |
| `src/screens/AboutTab.svelte` | Bản quyền không còn chỗ giữ chỗ; hai nút "Xem" gọi `api.openExternal`, lỗi thì hiện `h1.ab.link.err`; email là thẻ `<a href="mailto:...">` |
| `src-tauri/src/external.rs` | `open_external` trước chỉ mở Soniox. Nay thêm đúng trang `.md` ở gốc nhánh main của repo release (host `github.com`, đường dẫn tiền tố cố định, không `..`, `%`, `?`, `#`). Thêm test |
| `src/locales/vi.json`, `en.json`, `pt-PT.json` | Sửa `h1.ab.copy`; thêm `h1.ab.link.err`; xóa 5 khóa giữ chỗ không còn dùng (`h1.ab.ph.link`, `h1.ab.company`, `h1.ab.sup.d`, `h1.ab.email`, `h1.ab.web`) |
| `src/styles/app.css` | Một dòng tô màu liên kết trong thẻ Pháp lý và hỗ trợ |
| `test/e2e/hoan-thien-1-about.spec.ts` | Thay test "ô gạch đứt" bằng test 3 ngôn ngữ kiểm bản quyền, hai URL gửi vào `open_external`, mailto; thêm test lỗi mở liên kết; sửa test Báo cáo sự cố (nay có email nên nút mở thư nháp bật, không còn cảnh báo thiếu email) |
| `docs/release-repo/PRIVACY.md`, `EULA.md` | Bản nháp cho repo release |

Không còn chuỗi hiển thị cứng trong code hay XAML/Svelte: `npm run scan:i18n` báo 0. Email và URL là dữ liệu trong `support.ts`, không phải chuỗi dịch.

## Kết quả test (chạy thật trên nhánh này)

```
npm run test:i18n        -> tests 20, pass 20, fail 0
npm run scan:i18n        -> Quet 175 tep, So chuoi cung tim thay: 0
npm run test:unit        -> tests 302, pass 302, fail 0
npm run build            -> built in 2.11s
npm run check:caps       -> OK (cac dong capability)
npx playwright test      -> 903 passed, 205 skipped, 0 failed (2.2m)
  (rieng hoan-thien-1-about: 10 passed)
cargo test -p rlt-app    -> 361 passed; 0 failed; 1 ignored (test moi accepts_only_release_repo_md_pages_on_github dat)
cargo clippy -p rlt-app --all-targets -- -D warnings -> Finished, 0 canh bao
```

205 test bị bỏ qua là các test có điều kiện theo nền tảng sẵn có của bộ test, không do thay đổi này. Chưa chạy `cargo test --workspace` đầy đủ (chỉ gói `rlt-app` có đổi mã Rust).

## Giả định

1. Tên công ty "Nome" cố định trong chuỗi dịch của cả 3 ngôn ngữ (không dịch).
2. Chính sách quyền riêng tư là một link khác Thỏa thuận cấp phép, cùng nằm ở gốc nhánh `main` của repo release: `PRIVACY.md` và `EULA.md`.
3. Liên kết `mailto` dùng thẻ `<a href>` chuẩn. Tôi cố ý KHÔNG mở rộng `rlt_platform::opener` cho `mailto:` vì danh sách cho phép đó chặn mọi thứ ngoài http, https và cài đặt hệ thống. Trong Tauri, `mailto:` có mở được trình thư mặc định trên cả macOS và Windows hay không chưa thử trên máy thật.
4. Không còn "trang web hỗ trợ", nên dòng hỗ trợ chỉ còn email.
5. Bản nháp pháp lý chỉ nêu những gì thấy trong mã và README: âm thanh gửi Soniox, khóa lưu Keychain hoặc Credential Manager, Hỏi AI gửi tới nhà cung cấp chủ chọn (Gemini, OpenAI, máy chủ tương thích OpenAI, Ollama cục bộ, công cụ dòng lệnh, Javis), Drive, DeepL, đăng nhập Google tùy chọn, không telemetry. Phần đăng nhập Google chỉ mô tả ở mức khung (email, gói, danh sách máy), vì mã ghi dịch vụ tài khoản vẫn là "KHUNG, chưa có dịch vụ thật". Chủ cần xác nhận phần này. Các mục luật áp dụng, giới hạn trách nhiệm, nơi giải quyết tranh chấp trong EULA để trống hoặc đánh dấu cần luật sư.

## Việc của chủ (không thuộc worker này)

- Rà `docs/release-repo/PRIVACY.md` và `EULA.md`, nhờ luật sư xem nếu cần.
- Cho phép rồi mới copy hai file lên gốc nhánh `main` của repo `manhhope/recorder-live-translate-releases` để hai link hoạt động.
- Xác nhận giả định 2 (Chính sách quyền riêng tư là link riêng).
- Mở màn Giới thiệu trên máy thật: kiểm nút "Xem" mở trình duyệt mặc định và mailto mở được trình thư.
- Tự merge nhánh `feat/gioi-thieu-thong-tin` vào `main` khi hài lòng.
