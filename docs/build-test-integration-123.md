# Bản thử Windows tích hợp 1+2+3 (test/integration-123)

**CHƯA qua reviewer.** Đây là bản THỬ KHÔNG KÝ, không phải bản phát hành. Không tag, không GitHub Release, không merge vào `main`, version trong app vẫn **3.0.5**.

## 1. Nhánh và commit

| Mục | Giá trị |
|---|---|
| Nhánh thử | `test/integration-123` (worktree `projects/rlt-integration-123`, đã push lên origin để Actions checkout được) |
| Commit đã build | `47194d3c137c98281e2d5ce5a548ddd081ac26e5` (sha7 `47194d3`) |
| Cách gộp | 3 merge commit, không squash: `ba0c5b4` gộp `feat/integration-r1` (tip `f7d38ff`), `8a06089` gộp `feat/hoi-ai-dan-anh` (tip `aa472f6`, đã chứa `feat/hoi-ai-noi` và db V17/V18), `47194d3` gộp `feat/javis-sync` (tip `4954868`) |
| Nhánh build phụ | `test/win-build-integration-123-47194d3` (chỉ chứa `.github/workflows/win-test-build.yml` ghim `ref: 47194d3c...`) |
| Run GitHub Actions | 47505095653, workflow `win-test-build`, sự kiện `push`, kết quả `success`; log xác nhận checkout đúng `47194d3c137c98281e2d5ce5a548ddd081ac26e5` |
| Commit docs | Báo cáo này nằm trong một commit docs sau `47194d3`; commit đó KHÔNG đổi mã, nên exe khớp `47194d3` |

Nhánh nguồn `feat/integration-r1`, `feat/hoi-ai-dan-anh`, `feat/javis-sync` và `main` không bị đổi hay xoá. Xác nhận: `git merge-base --is-ancestor` cho cả ba nhánh nguồn đều đúng với `47194d3`.

## 2. Giải xung đột

Xung đột nằm ở `src-tauri/src/main.rs`, `src/App.svelte`, `src/locales/en.json`, `src/locales/pt-PT.json` (gộp khoá i18n của Javis vào bản Hỏi AI/dán ảnh, giữ cả hai bên). Migration giữ nguyên thứ tự V17 (đồng bộ Javis, ADR-23) rồi V18 (ảnh Hỏi AI, ADR-22): `docs/schema-v3.sql` có `PRAGMA user_version = 17;` rồi `= 18;`, không trùng số. Quyền ở `ask-ai.json` giữ D-4 của ADR-21: 7 lệnh tài liệu không đổi, `ask-ai.json` KHÔNG có lệnh Javis; ba lệnh `javis_get_config`, `javis_save_config`, `javis_action` chỉ ở `main.json` (xem output `check:caps` bên dưới). `tauri.conf.json` và các `capabilities/*.json` parse hợp lệ (`jq empty`: ok), version 3.0.5 ở cả `tauri.conf.json` và `package.json`. `git grep` dấu xung đột (`<<<<<<<`, `>>>>>>>`) ngoài `docs/`: 0 kết quả.

## 3. Kết quả kiểm tra (chạy thật trên tip `47194d3`, máy macOS arm64 của dev)

Tất cả ĐẠT. Ghi chú trung thực: chạy trên macOS, không phải Windows; không test nào tự kiểm trên Windows thật (xem mục 8).

### 3.1 `cargo clippy --workspace --all-targets -- -D warnings`
```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.16s
EXIT=0
```

### 3.2 `cargo test --workspace`
```
tong 52 nhom ket qua: passed=1205 failed=0 ignored=2
  13 test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   2 test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
   1 test result: ok. 99 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 25.50s
   1 test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.82s
   1 test result: ok. 89 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.18s
   1 test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.16s
   1 test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.38s
   1 test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.06s
so nhom co test fail: 0
EXIT=0
```
Hai test `ignored` là test có sẵn của dự án (đánh dấu `#[ignore]`), không phải do việc này thêm.

### 3.3 `npm run scan:i18n`
```
$ npm run scan:i18n

> recorder-live-translate-v3@3.0.5 scan:i18n
> node scripts/scan-hardcoded.mjs src

Quet 109 tep trong src/ (bo qua locales, i18n)
```

### 3.4 `npm run check:caps`
```
EXIT=

$ npm run check:caps

> recorder-live-translate-v3@3.0.5 check:caps
> node scripts/check-capabilities.mjs

OK: 99 lenh goi tu api.ts, 99 nam trong manifest va deu duoc cap quyen
OK: quyen cap nhat chi o capabilities/main.json (cua so main), khong cap updater:* / process:*
OK: ask-ai chi co 7 quyen tai lieu can cho upload/xem/gan, khong co quyen thong ke/xoa/thu hoi
OK: ask-ai chi co 3 quyen anh (them, go, dong y gui anh), khong clipboard/fs/shell/dialog/http; thu hoi dong y gui anh chi o main
EXIT=
```

### 3.5 `npm run test:unit`
```
✔ changelog that: mergeNotes tu ban da xem 3.0.0 len 3.0.1 chi gop muc 3.0.1, du hai ngon ngu (0.209917ms)
ℹ tests 150
ℹ suites 0
ℹ pass 150
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 1555.663167
EXIT=0
```

### 3.6 `npx playwright test` (toàn bộ, hai project `chromium` và `chromium-win`)
```
  204 skipped
  527 passed (1.2m)
EXIT=0 (khong co test fail)
```
204 test bị bỏ qua là test của dự án chỉ chạy ở một project (`chromium` hoặc `chromium-win`) hoặc cần cờ môi trường như `UX_SHOTS=1`. Tôi chưa đối chiếu từng test bị bỏ qua. Lần chạy làm đổi 17 ảnh chụp trong `test/e2e/screenshots`; tôi đã `git checkout` lại, không commit.

## 4. Bản cài Windows

| Mục | Giá trị |
|---|---|
| File | `projects/recorder-live-translate/builds/windows/Recorder-Live-Translate-win-3.0.5-test-integration-123-47194d3-setup.exe` |
| Kích thước | 8.692.700 byte |
| SHA-256 | `68d79792ee1abd8755d40701026d5201c754521dd039d993d9d4b7d9283b6ee0` (cạnh file có `.sha256`) |
| Loại | NSIS x64, KHÔNG ký, `createUpdaterArtifacts=false` |
| Kiểm | Tải từ artifact `win-test-integration-123-47194d3` của run 47505095653, tính SHA-256 trên máy dev; `file` nhận ra là PE32 GUI cho Windows. Chưa cài hay chạy trên Windows |

## 5. CHƯA qua reviewer, chưa chạy trên Windows thật

- **CHƯA qua reviewer.** Reviewer cần duyệt `test/integration-123` trước khi có ý định merge vào `main`.
- Chưa có ai cài và chạy bản này trên Windows. Mọi test ở mục 3 chạy trên macOS (Playwright dùng giả lập Tauri).
- Đồng bộ Javis chỉ được thử với **server giả** (test Rust và Playwright). Hook thật phía Javis chưa có hành động nhận nội dung, nên bản này chưa chứng minh được việc đẩy lên một Javis thật.

## 6. Cờ tính năng trong bản thử

- **Tab Javis**: luôn hiện trong Cài đặt (không có cờ biên dịch). Công tắc đồng bộ bên trong mặc định **TẮT**; chủ tự bật. Token chỉ ghi vào Keychain.
- **Dán ảnh vào Hỏi AI**: luôn bật cho nhà cung cấp đọc được ảnh (Gemini, OpenAI, Ollama có vision, compat). Có hộp đồng ý gửi ảnh ở lần gửi đầu.
- **Hỏi AI nổi và 8 phím tắt**: luôn bật. Công tắc "hiện khi chia sẻ màn hình" ở tab Chung.
- **Sẽ KHÔNG hoạt động**: ảnh qua Codex CLI. Hằng `CODEX_IMAGES = false` (`crates/rlt-ai/src/cli.rs`) chờ spike S4 qua; tôi không đổi vì đó là sửa mã chưa kiểm. Claude CLI và agy cũng báo "không đọc được ảnh" (đã thiết kế sẵn). Codex CLI cho chữ vẫn bật mặc định (`codex-cli` trong `default` của `rlt-ai`).
- Nhãn người nói và tên người nói lên Drive vẫn **TẮT** mặc định (Cài đặt > Dịch > "Label speakers (Experimental)").

## 7. Cách gỡ cảnh báo SmartScreen (bản không ký)

1. Tải file, chuột phải file `.exe` > **Properties** > tick **Unblock** > OK (nếu có), rồi chạy.
2. Khi hiện "Windows protected your PC": bấm **More info** > **Run anyway**.
3. Nên đối chiếu SHA-256 trước khi chạy: PowerShell `Get-FileHash .\Recorder-Live-Translate-win-3.0.5-test-integration-123-47194d3-setup.exe -Algorithm SHA256` phải ra `68d79792ee1abd8755d40701026d5201c754521dd039d993d9d4b7d9283b6ee0`.
4. Nếu trình diệt virus chặn, thêm ngoại lệ cho file này (bản không ký hay bị chặn nhầm). Chỉ làm cho file có SHA-256 khớp.

## 8. Chủ nên thử trên Windows

1. Cài và mở app, màn hình đầu và quyền (mic, loopback) hiện bình thường. Icon app (B) ở thanh tác vụ và cửa sổ. Tên tác giả Hope ở **Giới thiệu** và màn cấp quyền.
2. Thanh bên và màn **Sessions** không còn nhãn `⌘1`/`⌘2`.
3. **Cài đặt > Phím tắt**: hiện đủ 8 hàng; gán, xoá, "Chưa gán", khôi phục tất cả, báo trùng phím. Thử `record_toggle` (bắt đầu và dừng ghi), `main_toggle` (Ctrl+Alt+O) và `screenshot_translate` (Ctrl+Alt+T). Toast khi phím lỗi.
4. **Hỏi AI nổi**: mở bằng phím tắt, popup gọn (tiêu đề một hàng, một dòng tài liệu +N, nút (i), Clear history có xác nhận), kéo được, ẩn trả tiêu điểm. Kiểm tab Chung "hiện khi chia sẻ màn hình" khi share Zoom/Teams.
5. **Dán ảnh** (PNG/JPEG, tối đa 5) vào ô chat Hỏi AI với nhà cung cấp có vision: hộp đồng ý, ảnh thu nhỏ khi quá lớn, tin cũ chỉ ghi số ảnh, thu hồi đồng ý ở Cài đặt. Với Claude/Codex/agy thì phải thấy cảnh báo "không đọc được ảnh".
6. **Cài đặt > Javis**: công tắc mặc định tắt, ô token chỉ ghi, **Thử kết nối** với địa chỉ Javis (nếu có server thử thì mới thấy tác dụng; hook thật chưa có hành động nên có thể báo lỗi), Ngắt kết nối, trạng thái 20 khối gần nhất.
7. Gộp dòng theo người nói, đồng bộ Drive, tóm tắt và đăng nhập CLI (Claude/Codex/agy) vẫn như bản thử trước.
8. Kiểm tra mở lại app sau khi tắt: dữ liệu cũ vẫn còn (migration V17, V18 chạy trên cơ sở dữ liệu cũ). Sao lưu cơ sở dữ liệu trước nếu đang có dữ liệu quan trọng.
9. Gỡ cài đặt thấy sạch (Settings > Apps).

## 9. Dọn dẹp

- Đã xoá nhánh phụ `test/win-build-integration-123-47194d3` (local và origin) và worktree tạm `/tmp/rlt123-winbr` sau khi tải xong artifact. Không nhánh nào khác bị xoá (các nhánh `test/win-build-*` của việc trước giữ nguyên).
- `test/integration-123` giữ nguyên, chưa merge vào `main`.
