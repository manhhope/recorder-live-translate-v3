# Báo cáo đổi tên hiển thị sang Sayboth (phương án A1)

- **Thẻ:** t_27da38e7ac71. **Ngày:** 2026-12-06. **Người làm:** developer.
- **Nhánh:** `feat/doi-ten-sayboth` (worktree `/Volumes/Node/rlt-doi-ten-sayboth`). Chưa merge, không tag.
- **Theo:** `docs/adr-doi-ten-sayboth.md` phương án A, bước A1 (chỉ đổi chuỗi người dùng thấy). Chủ đã chốt tên Sayboth nên không kiểm nhãn hiệu (ADR mục 0 vẫn nhắc: chưa gắn tag phát hành tới khi nhãn hiệu xác nhận).

## 1. Nhánh base đã chọn

**Base: `feat/n5-cuoc-hop`, commit `903ea41`** ("N-5 G1: bao cao developer va bang chung kiem tra sau cung").

Lưu ý quan trọng: `feat/n3-nhan-nguoi-noi` (`5df10b5`) và `feat/n5-cuoc-hop` (`903ea41`) **không xếp chồng**. Cả hai cùng rẽ từ đầu `feat/n2-bien-ban` (`2e90316`); n3 hơn n2 13 commit, n5 hơn n2 8 commit; `feat/n7-thuat-ngu` là tổ tiên của n5. Thử gộp n3 với n5 bằng `git merge-tree` cho xung đột ở `package.json` và `crates/rlt-store/tests/store.rs`, nên tôi không tự gộp. Tôi chọn n5 vì nó đứng cuối trong danh sách thẻ. Tập chuỗi "Recorder Live Translate" ngoài `docs/` ở n3 và n5 **giống hệt nhau** (cùng file, cùng số dòng), nên nhánh này khi merge sau cùng với n3 hoặc n5 chỉ có thể xung đột ở các dòng chuỗi vừa đổi (nếu n3 sửa đúng các dòng đó, hiện không thấy).

## 2. Đã đổi (chuỗi người dùng thấy)

| Nơi | Ghi chú |
|---|---|
| `src/locales/en.json`, `src/locales/pt-PT.json` | 11 khoá mỗi file: `page.title.suffix`, `shell.tray.open`, `set.gen.autostart.hint`, `set.perm.axhelp`, `set.perm.screenhelp`, `set.about.app`, `pw.intro`, `pw.screen.settings`, `rec.perm.todo`, `h1.fr.title`, `h1.ab.name` |
| `src-tauri/tauri.conf.json` | chỉ `app.windows[0].title` (dòng 17) |
| `src-tauri/Info.plist` | 2 chuỗi quyền, và **thêm** `CFBundleDisplayName=Sayboth` (theo ADR A1) |
| `src-tauri/lproj/{en,pt-PT}.lproj/InfoPlist.strings` | 2 chuỗi quyền mỗi file |
| `crates/rlt-features/src/drive_google.rs` | `<title>` hai trang kết quả OAuth Drive |
| `index.html` | tiêu đề trang |
| `src-tauri/src/shell/mod.rs:208` | lý do giữ máy không ngủ |
| `src-tauri/src/support.rs` | dòng đầu của `diag.txt` (hiện trong báo lỗi), `src/lib/ReportDialog.svelte` tiêu đề thư báo lỗi |
| `README.md`, `README.vi.md` | tiêu đề và câu hướng dẫn quyền |
| `.github/workflows/release.yml` | `-volname` DMG và 2 ghi chú phát hành |
| `scripts/gen-notice.mjs`, `about.hbs` | nguồn sinh NOTICE |
| `NOTICE`, `third-party/cargo-about-licenses.txt` | xem mục 3 |
| `test/e2e/hoan-thien-1-about.spec.ts`, `test/e2e/tauri-mock.ts` | chuỗi mong đợi `Sayboth 0.1.0` cho khớp `diag_text` giả |
| `docs/adr-doi-ten-sayboth.md` | chép vào nhánh (trước đó chỉ là file chưa theo dõi ở cây chính) để báo cáo có chỗ dẫn tới |

### NOTICE
Đã sửa nguồn sinh (`gen-notice.mjs`, `about.hbs`) và 3 dòng tiêu đề của `NOTICE` cùng dòng đầu `third-party/cargo-about-licenses.txt`. **Không chạy lại `node scripts/gen-notice.mjs` để ghi đè**: thử chạy thì bản sinh mất toàn bộ văn bản giấy phép npm (thiếu file `third-party/license-checker-npm-production.json` trong worktree này), nên tôi hoàn tác và sửa đúng 3 dòng. Kết quả giống với những gì lần sinh lại đầy đủ sẽ cho ở phần tên. Cần chạy lại đầy đủ chuỗi lệnh ở đầu `gen-notice.mjs` ở lần phát hành kế tiếp để chắc chắn.

## 3. Cố ý KHÔNG đổi (đúng phương án A)

- `productName` = `Recorder Live Translate` (`tauri.conf.json:3`): quyết định tên `.app`, bộ cài NSIS, mục tự khởi động. Thuộc A2.
- `identifier` `com.mmola.recorderlivetranslate` và mọi bản sao cứng, thư mục dữ liệu.
- Dịch vụ Keychain `com.recorder.livetranslate.v3` (11 `SecretKind`), scheme `rlt://`.
- Endpoint và `pubkey` cập nhật tự động, tên asset `RLT-*`, repo `recorder-live-translate-releases` và repo mã nguồn.
- Tên crate `rlt-*`, `RLT_*`, `rlt.db`, chứng chỉ `RLT Local Signing`.
- Tên cửa sổ phụ (`Subtitles`, `Quick Translate`).
- Chú thích mã và mô tả gói: `crates/rlt-ai/src/lib.rs:1`, `crates/rlt-features/src/lib.rs:1`, `crates/rlt-store/src/lib.rs:1`, `src-tauri/Cargo.toml:6`, hai file `third-party/cargo-license-*.tsv` (mô tả crate, sinh từ Cargo.toml).
- Fixture .NET (`dotnet-schema.sql`) và `scripts/check-sig-version.test.mjs` (tên `.app.tar.gz` cũ là dữ liệu mẫu).
- `LICENSE` (chủ thể bản quyền, chờ chủ), toàn bộ `docs/` lịch sử.
- Chưa làm: hằng `APP_NAME`/`{app}` trong i18n, gom hằng `identifier`, `npm run check:brand` và pt-PT rà bởi người bản ngữ (ADR bước 1, 3, 4). Không nằm trong thẻ này.

## 4. Kiểm tra

**Grep sau đổi** (`git grep "Recorder Live Translate" -- . ':!docs'`): `src/locales/en.json` 0, `src/locales/pt-PT.json` 0 (mỗi file có 11 dòng `Sayboth`). Các chỗ còn lại đúng danh sách "cố ý không đổi" ở mục 3 (9 dòng, 9 file).

**Lệnh đã chạy (nguyên văn kết quả):**

| Lệnh | Kết quả |
|---|---|
| `npm run scan:i18n` | Quet 149 tep trong src/; So chuoi cung tim thay: 0 |
| `npm run test:i18n` | 12 pass, 0 fail |
| `npm run test:unit` | 247 pass, 0 fail |
| `npm run test:api` | 7 pass, 0 fail |
| `npm run test:release` | 11 pass, 0 fail |
| `cargo test -p rlt-app` | 345 passed, 0 failed, 1 ignored (gồm 15 test `support::`) |
| `cargo test -p rlt-features --lib drive_google` | 2 passed, 0 failed |
| `npx playwright test hoan-thien-1-about.spec.ts settings.spec.ts` | **22 failed** (lỗi `lenh Tauri khong co trong lop gia`) |

**Về 22 test Playwright hỏng (CẬP NHẬT: đã xử lý ở vòng sửa sau review, xem cuối báo cáo):** không do đổi tên. Chạy cùng hai file ở nhánh base `feat/n5-cuoc-hop` (cây `/Volumes/Node/rlt-n5-cuoc-hop`, chưa có thay đổi của tôi) cho đúng **22 failed, cùng lỗi**. Nguyên nhân gần đúng: lớp Tauri giả của e2e ở n5 thiếu một lệnh mà giao diện n5 gọi. Chưa sửa vì ngoài phạm vi; cần người sửa n5 xử lý. Do đó e2e chưa chứng minh được "identifier không đổi" như ADR mục 7 mong. Rust (không đổi identifier) và các test unit đã xanh.

Đã chạy `cargo` với `CARGO_TARGET_DIR=/Volumes/Node/rlt-doi-ten-sayboth-target` (ngoài repo). Không tạo tag, không merge.

## 5. Việc để chủ

- Xem báo cáo này rồi quyết định merge `feat/doi-ten-sayboth`; cân nhắc thứ tự merge với n3, n5 vì n3 và n5 xung đột nhau.
- **Kiểm giao diện thật trên Windows và macOS.** Điểm chưa kiểm được: danh sách Quyền riêng tư và Bảo mật của macOS lấy tên từ gói ứng dụng, mà `productName` vẫn là tên cũ. Văn bản trong app giờ bảo người dùng "bật Sayboth", nên nếu `CFBundleDisplayName` không làm danh sách quyền hiện "Sayboth" thì người dùng sẽ thấy lệch tên. Cần thử thật; nếu lệch thì cần A2 hoặc sửa câu hướng dẫn.
- Trên Windows tên mục Start menu, Thêm hoặc Gỡ chương trình, tên bộ cài vẫn là tên cũ ở A1.
- pt-PT: nhờ người bản ngữ rà "O Sayboth", "ao Sayboth", "do Sayboth".
- Quyết định có làm A2 (đổi `productName`) hoặc B (đổi cả tên file và identifier) ở lượt sau hay không.
- Chạy lại chuỗi sinh NOTICE đầy đủ ở lần phát hành kế tiếp.

## 6. Vòng sửa sau review NO-GO (vòng 1/3, 2026-12-07)

Nguồn: `docs/review-n7-n2-n5-doi-ten.md` mục 3, 4 và phản hồi chi tiết ở mục 9 của file đó. Nhánh này nhận bằng merge `feat/n5-cuoc-hop` (commit `97ca517`), trong đó có đủ mock e2e của N-7, N-2, N-5 và bản sửa bố cục hàng chọn dự án của N-7.

- 22 test Playwright hỏng nói ở mục 4 là CON SỐ SAI về quy mô (chỉ đếm 2 file spec); thật ra thiếu mock làm 463 test đỏ ở chuỗi. Đã xử lý hết ở các nhánh bên dưới.
- **Playwright toàn bộ ở đầu nhánh này (`RLT_E2E_PORT=4414`, chromium và chromium-win): 686 qua, 0 đỏ, 204 bỏ qua.** Nghĩa là e2e nay đã chứng minh được "identifier không đổi" theo ADR mục 7 như mục 4 mong.
- `npm run test:unit` 247 qua, `npm run test:i18n` 12 qua, `npm run scan:i18n` 0 chuỗi cứng.
- R-4: chủ chốt tên pháp nhân là **ManhHope**; `LICENSE` nay là `Copyright (c) 2026 ManhHope`; ADR dòng 21 đã cập nhật. `src/lib/support.ts` `company` vẫn để trống có chủ ý (chờ chủ nói rõ, vì điền sẽ đổi dòng bản quyền ở màn Giới thiệu).
- Không merge vào `main`, không tag, không push.
