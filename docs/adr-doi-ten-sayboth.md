# ADR-SB: Đổi tên thương mại sang Sayboth (tên hiển thị khác định danh kỹ thuật)

- **Trạng thái:** Đề xuất (chờ chủ duyệt phương án).
- **Ngày:** 2026-12-06. **Người lập:** solution-architect. **Thẻ:** t_a26f4c7068dc.
- **Nguồn quyết định:** chủ chọn tên **Sayboth** lúc 17:56 (`docs/status.md` của dự án, `docs/ten-thuong-mai-tieng-anh.md`).
- **Phạm vi:** phân tích tác động. **Không đổi mã.** Việc thực hiện giao developer ở thẻ riêng sau khi chủ duyệt.

## 0. Cảnh báo nhãn hiệu (đọc trước)

Nhãn hiệu **Sayboth CHƯA được xác nhận** ở EUIPO, INPI Portugal, USPTO, và tên miền `.pt` chưa kiểm được (`docs/ten-thuong-mai-tieng-anh.md`). Đây không phải tư vấn pháp lý. Hệ quả cho kế hoạch:

- **Chưa đổi mọi thứ công khai:** tên repo GitHub, repo `recorder-live-translate-releases`, tên miền, cửa hàng ứng dụng, trang hướng dẫn công khai.
- **Cả bản phát hành có chữ "Sayboth" trong ứng dụng cũng là dùng công khai** (bản cập nhật tự động đẩy tới người đang cài qua repo releases công khai). Vì vậy đề xuất: làm xong trên nhánh, merge, nhưng **chưa gắn tag phát hành** tới khi đại diện sở hữu trí tuệ xác nhận (hoặc chủ chấp nhận rủi ro bằng văn bản).
- Thiết kế bên dưới làm cho việc đổi tên (hoặc đổi lại tên khác nếu nhãn hiệu bị từ chối) **chỉ là sửa một hằng số**, nên không khoá chủ vào "Sayboth".

## 1. Bối cảnh

Ứng dụng v3 (Tauri 2, macOS và Windows) hiện mang tên "Recorder Live Translate" ở nhiều lớp. Có hai loại tên khác bản chất:

1. **Tên hiển thị:** chữ người dùng thấy (cửa sổ, About, thông báo quyền macOS, README).
2. **Định danh kỹ thuật:** chuỗi máy dùng để nhận ra ứng dụng (bundle id, đường dẫn dữ liệu, dịch vụ Keychain, scheme deep-link, khoá và endpoint cập nhật). Người dùng đang cài bản cũ **phụ thuộc vào các chuỗi này** để giữ dữ liệu, khoá API, quyền hệ thống và chuỗi cập nhật tự động.

Đổi nhầm loại thứ hai là cách nhanh nhất để làm mất dữ liệu hoặc làm gãy cập nhật của người đang dùng.

**Cơ sở kiểm kê.** Kho `projects/recorder-live-translate-v3` đang checkout nhánh `fix-subtitle-autohide` (3.0.2, còn cũ, chưa có bộ cập nhật). Số liệu dưới đây lấy từ ref **`merge/main-2-1206` (8441ae2)**, tức `origin/main` 555618f (v3.0.5) cộng `fix/truoc-ban-1` và `feat/huong-dan-model` mà chủ đã duyệt merge, là bản gần phát hành nhất. Lệnh chạy lại được (bash, trong thư mục kho; thay `<mẫu>`):

```
git grep -I -c -E '<mẫu>' merge/main-2-1206 -- . ':!docs' ':!package-lock.json' ':!Cargo.lock' ':!test/e2e/screenshots' ':!third-party'
```

Loại trừ: `docs/` (báo cáo lịch sử, không sửa; xem dòng riêng), hai file khoá, ảnh chụp test, `third-party/` (sinh tự động).

## 2. Bảng mọi nơi mang tên cũ (số đếm grep thật)

Ký hiệu cột quyết định: **ĐỔI** = đổi ở bước A1; **GIỮ** = giữ nguyên; **SAU** = để sau, có điều kiện. "dòng/file" là số dòng khớp và số file khớp.

| # | Nơi | Chuỗi cũ | Số đếm (dòng/file) | Vị trí chính | Quyết định (đề xuất A) |
|---|---|---|---|---|---|
| 1 | `productName` | `Recorder Live Translate` | 1 | `src-tauri/tauri.conf.json:3` | **GIỮ ở A1**, SAU ở A2 (xem 4.2): quyết định tên `.app`, tên bộ cài NSIS, thư mục cài, khoá gỡ cài đặt, tên mục tự khởi động |
| 2 | Tên cửa sổ chính | `Recorder Live Translate` | 1 | `tauri.conf.json:17` (`title`) | **ĐỔI** |
| 2b | Tên cửa sổ phụ | `Subtitles`, `Quick Translate`, `Quick Translate toolbar` | 3 | `subtitle/mod.rs:173`, `quick/mod.rs:447,701` | **GIỮ** (tên tính năng, không phải thương hiệu) |
| 3 | `identifier` (bundle id, Tauri) | `com.mmola.recorderlivetranslate` | 9 dòng / 9 file | `tauri.conf.json:5`; bản sao cứng ở `crates/rlt-platform/src/paths.rs:55`, `src-tauri/src/crashlog.rs:18`, `src-tauri/src/session/service.rs:379`, `diag.rs:3` (chú thích), `scripts/sign-local.sh:9`, `crates/rlt-platform/tests/w3_windows_logic.rs:11`, `test/e2e/settings.spec.ts:57`, `test/e2e/tauri-mock.ts:329` | **GIỮ** |
| 4 | Tên bộ cài và artefact phát hành | `RLT-<nền tảng>.app.tar.gz`, `RLT-<nền tảng>.dmg`, `RLT-windows-x86_64-setup.exe` | 13 dòng / 3 file (`release.yml` 7, `README.md` 3, `README.vi.md` 3) | `.github/workflows/release.yml:100-117,150-152` | **GIỮ** tên tệp (tiền tố `RLT` trung tính); **ĐỔI** nhãn ổ đĩa DMG `-volname "Recorder Live Translate"` (`release.yml:102`) và ghi chú phát hành (`release.yml:153,163`) |
| 5 | Đường dẫn dữ liệu | `<identifier>` làm tên thư mục: macOS `~/Library/Application Support/<id>`, Windows `%APPDATA%\<id>` | suy ra từ #3 | `paths.rs`; Tauri `app_data_dir()` | **GIỮ** |
| 6 | CSDL và tệp dữ liệu | `rlt.db` (+ `-wal`, `-shm`), `subtitle-settings.json`, `subtitle-positions.json`, `shortcuts.json`, `crash.log`, `session-errors.log`, `logs/diag.log`, `sessions/<id>/audio/*` | `rlt.db`: 9 dòng / 3 file (`main.rs` 6, `integration_tests.rs` 2, `recording_stuck.rs` 1) | `src-tauri/src/main.rs:29-35` | **GIỮ** (tên tệp là `rlt`, trung tính). Đường dẫn tệp âm thanh trong CSDL là **tương đối** thư mục dữ liệu (`docs/schema-v3.sql:233-243`) |
| 7 | Dịch vụ Keychain (macOS) và Credential Manager (Windows), tức `SecretKind` | service `com.recorder.livetranslate.v3` | 4 dòng / 3 file (`rlt-secrets/src/lib.rs` 2, `README.md` 1, `README.vi.md` 1) | `crates/rlt-secrets/src/lib.rs:14`, test khoá `:435` | **GIỮ**. 11 mục `SecretKind` dùng chung service này: `soniox-api-key`, `gemini-api-key`, `openai-api-key`, `drive-refresh-token`, `drive-client-id`, `drive-client-secret`, `deepl-api-key`, `drive-account-email`, `compat-ai-key`, `javis-sync-token`, `javis-ask-token` |
| 8 | Scheme deep-link | `rlt://` | 47 dòng / 3 file (`deeplink.rs` 45, `lifecycle.rs` 1, `shell/mod.rs` 1) + `tauri.conf.json` (`schemes: ["rlt"]`) | `src-tauri/src/shell/deeplink.rs:16` | **GIỮ** (tiền tố `rlt` trung tính). Nếu muốn, thêm `sayboth` làm scheme thứ hai ở bước SAU, không thay thế |
| 9 | Cập nhật tự động: endpoint | `https://github.com/manhhope/recorder-live-translate-releases/releases/latest/download/latest.json` | 1 | `tauri.conf.json` (`plugins.updater.endpoints`) | **GIỮ** |
| 9b | Cập nhật tự động: khoá công khai minisign | chuỗi `pubkey` | 1 | `tauri.conf.json` (`plugins.updater.pubkey`) | **GIỮ** (đổi khoá làm mọi bản đã cài từ chối bản mới) |
| 9c | Cập nhật tự động: tên asset trong repo releases | `RLT-darwin-aarch64.app.tar.gz(.sig)`, `RLT-darwin-x86_64.app.tar.gz(.sig)`, `RLT-windows-x86_64-setup.exe(.sig)`, `latest.json` | gộp vào #4 | `release.yml:139-153`, `scripts/make-latest-json.mjs`, `scripts/pack-updater-mac.sh` | **GIỮ** |
| 10 | Tên repo releases | `manhhope/recorder-live-translate-releases` | 9 dòng / 4 file (`release.yml` 4, `README.md` 2, `README.vi.md` 2, `tauri.conf.json` 1) | `release.yml:159` (`RELEASES_REPO`) | **GIỮ** (đổi tên công khai khi nhãn hiệu chưa xác nhận, và bản đã cài trỏ cứng tới URL này) |
| 11 | Tên repo mã nguồn | `manhhope/recorder-live-translate-v3` | 5 dòng / 5 file (`README.md` 1, `README.vi.md` 1, `rlt-ai/src/http.rs:12` User-Agent, `package.json` `name`, `spikes/s1/KICH-BAN.md` 1) + remote git | cấu hình git | **GIỮ** (repo riêng tư/nội bộ; đổi tên là việc công khai, chờ nhãn hiệu) |
| 12 | Chuỗi giao diện en | `Recorder Live Translate` | 9 | `src/locales/en.json`: `page.title.suffix`(117), `shell.tray.open`(368), `set.gen.autostart.hint`(618), `set.perm.axhelp`(694), `set.perm.screenhelp`(698), `set.about.app`(702), `pw.intro`(844), `pw.screen.settings`(854), `rec.perm.todo`(1005) | **ĐỔI** |
| 13 | Chuỗi giao diện pt-PT | `Recorder Live Translate` | 9 | `src/locales/pt-PT.json`, cùng 9 khoá | **ĐỔI** (cần người bản ngữ pt-PT rà, nhất là mạo từ "O Sayboth") |
| 14 | Chuỗi quyền macOS | `Recorder Live Translate` | 6 dòng / 3 file (`Info.plist` 2, `lproj/en.lproj/InfoPlist.strings` 2, `lproj/pt-PT.lproj/InfoPlist.strings` 2) | `src-tauri/Info.plist`, `src-tauri/lproj/*` | **ĐỔI** |
| 15 | Trang kết quả OAuth Google Drive (hiện trong trình duyệt người dùng) | `<title>Recorder Live Translate</title>` | 2 | `crates/rlt-features/src/drive_google.rs:681-682` | **ĐỔI** |
| 16 | Tiêu đề trang gốc | `Recorder Live Translate` | 1 | `index.html:3` | **ĐỔI** |
| 17 | Lý do giữ máy không ngủ (hiện ở hệ điều hành) | `"Recorder Live Translate: dang ghi am"` | 1 | `src-tauri/src/shell/mod.rs:198` | **ĐỔI** |
| 18 | About | `set.about.app` (đã tính ở #12 và #13), phiên bản, bản quyền | 0 thêm | `src/locales/*.json:702` | **ĐỔI** (cùng #12, #13). Chủ thể bản quyền chờ quyết định pháp nhân (D4) |
| 19 | README | `# Recorder Live Translate` + câu nhắc tên | `README.md` 2, `README.vi.md` 2 (tên) và 3+3 (URL repo, xem #10, #11) | gốc kho | **ĐỔI** tiêu đề và câu; **GIỮ** URL, mục Keychain `com.recorder.livetranslate.v3`, `RLT-*` |
| 20 | NOTICE | `Recorder Live Translate` | 3 (`NOTICE`), sinh từ `scripts/gen-notice.mjs` (2) và `about.hbs` (1) | `NOTICE`, `about.hbs`, `scripts/gen-notice.mjs:40-42` | **ĐỔI** ở nguồn sinh (`gen-notice.mjs`, `about.hbs`) rồi chạy sinh lại; **không sửa tay** `NOTICE` |
| 21 | LICENSE | `Copyright (c) 2026 manhhope` | 1 | `LICENSE` | **ĐỔI** (chủ chốt R-4): tên pháp nhân trong LICENSE là `ManhHope` (viết hoa như vậy). Là chủ thể bản quyền, không phải tên thương mại |
| 22 | Workflow CI | `Recorder Live Translate` (ghi chú, `-volname`), `manhhope/recorder-live-translate-releases`, `RLT-*`, `RLT Local Signing` | `release.yml`: 3 + 4 + 7 + 2; `ci.yml` 0; `auto-tag.yml` 0 | `.github/workflows/release.yml` | **ĐỔI** chỉ #4 (nhãn DMG, ghi chú); **GIỮ** còn lại |
| 23 | Chứng chỉ ký nội bộ | `RLT Local Signing` | 7 dòng / 4 file (`release.yml` 2, `make-local-signing-cert.sh` 2, `pack-updater-mac.sh` 1, `sign-local.sh` 2) | `scripts/*.sh` | **GIỮ** (đổi chứng chỉ làm TCC và Keychain của bản cũ mất hiệu lực, đã ghi ở `docs/ky-so-bao-cao.md:25`) |
| 24 | Tên mã nội bộ `rlt` | tên crate `rlt-*`, biến `RLT_*`, binary `rlt-app`, tệp `rlt.db` | tham chiếu crate: 519 dòng / 146 file; biến `RLT_*`: 36 dòng / 18 file | toàn kho | **GIỮ** (nội bộ, người dùng không thấy; đổi tên làm hàng trăm dòng nhiễu mà không có lợi) |
| 25 | Chú thích tài liệu trong mã và mô tả gói | `Recorder Live Translate v3` | `rlt-ai/src/lib.rs` 1, `rlt-features/src/lib.rs` 1, `rlt-store/src/lib.rs` 1, `src-tauri/Cargo.toml:6` 1 | các file nêu | **GIỮ** (chú thích nội bộ, đổi dần khi chạm tới file; không làm thành việc riêng) |
| 26 | Fixture và test của bản .NET | `Recorder Live Translate` | `rlt-features/tests/fixtures/dotnet-schema.sql` 2; `scripts/check-sig-version.test.mjs` 1; `scripts/npm-notice-data.mjs`, `scripts/shots-m3.mjs`, `rlt-segment/tools/golden-dotnet/*` (đường dẫn tới thư mục bản .NET) | đã nêu | **GIỮ** (dữ liệu mẫu của bản .NET đóng băng, đường dẫn kho anh em `../recorder-live-translate`) |
| 27 | Bản .NET đóng băng (kho `projects/recorder-live-translate`, solution `RecorderLiveTranslate.*`) | `RecorderLiveTranslate.*` | ngoài kho v3 | kho anh em | **NGOÀI PHẠM VI**, không đổi |
| 28 | Tài liệu lịch sử trong `docs/` của v3 | các biến thể tên cũ | 243 dòng / 89 file (đếm trên `docs/` của ref) | `docs/*.md` | **GIỮ** (báo cáo theo thời điểm; sửa là làm sai lịch sử). Chỉ thêm ghi chú đổi tên ở `docs/phat-hanh.md` khi thực hiện |

Tổng "Recorder Live Translate" (đúng cụm này) ngoài `docs/`: **50 dòng / 21 file**. Phân loại: ĐỔI 41 dòng (i18n 18, chuỗi quyền macOS 6, README 4, NOTICE và nguồn sinh 6, `release.yml` 3, `drive_google.rs` 2, `tauri.conf.json` title 1, `index.html` 1, `shell/mod.rs` 1; riêng `NOTICE` 3 dòng chạy lại bằng script), GIỮ 9 dòng (`productName` 1, fixture .NET và test 3, chú thích mã 4, `Cargo.toml` 1; con số này làm tròn theo bảng trên, chi tiết từng dòng ở cột "Số đếm").

## 3. Hai phương án

### Phương án A: đổi tên hiển thị, giữ nguyên định danh kỹ thuật (khuyến nghị)

Gồm hai bước tách rời:

- **A1 (làm ngay, rủi ro rất thấp):** đổi mọi **chuỗi người dùng thấy** (mục 2: #2, #12 đến #20, #22 phần nhãn DMG). Giữ `productName`, `identifier`, Keychain, thư mục dữ liệu, scheme, khoá và endpoint cập nhật, tên asset. Trên macOS, Dock và menu lấy tên từ `CFBundleName`/`CFBundleDisplayName` trong `Info.plist`; đề xuất đặt `CFBundleDisplayName=Sayboth` (và bản dịch trong `InfoPlist.strings`) mà **không** đổi `productName`. Cần xác nhận bằng thử thật rằng Finder, Dock, và danh sách quyền Quyền riêng tư và Bảo mật hiển thị tên mới.
- **A2 (SAU, chỉ khi cần tên mới ở Finder, Start menu, Thêm hoặc Gỡ chương trình):** đổi `productName`. Phải qua spike (mục 4.2) vì đổi `productName` trên Windows tạo một "sản phẩm" mới cho bộ cài NSIS.

### Phương án B: đổi hết, có migration

Đổi `productName`, `identifier`, thư mục dữ liệu, dịch vụ Keychain, scheme deep-link, có thể cả repo releases và tên asset, kèm mã di chuyển dữ liệu và khoá.

### So sánh

| Tiêu chí | A (A1, rồi A2 có điều kiện) | B (đổi hết) |
|---|---|---|
| Người dùng thấy tên mới | Có, ở mọi chữ trong ứng dụng, thông báo quyền, README. Tên tệp `.app` và bộ cài Windows còn tên cũ ở A1 | Có, ở mọi nơi kể cả tên tệp |
| Mất dữ liệu (CSDL, âm thanh) | Không | Có khả năng, nếu bước sao chép lỗi hoặc người dùng mở bản cũ và mới song song |
| Mất khoá API (11 `SecretKind`) | Không | Có khả năng: khoá nằm dưới service cũ; đọc để chép sang service mới trên macOS gây hộp thoại Keychain (mục 4.3) |
| Quyền macOS (Micro, Ghi màn hình, Trợ năng) bị hỏi lại | Không (chữ ký và identifier giữ nguyên) | **Có chắc chắn**: yêu cầu chỉ định (designated requirement) chứa `identifier "com.mmola.recorderlivetranslate"` (`docs/build-3.0.2-bao-cao.md:13`); đổi identifier thì macOS coi là ứng dụng mới, cả ba quyền cấp lại |
| Cập nhật tự động gãy | Không | Không gãy nếu giữ pubkey và endpoint, nhưng bản cập nhật tại chỗ đổi identifier nên kéo theo hai dòng trên |
| Tự khởi động | A1: không đổi. A2: phải ghim tên (4.2) | Mục cũ mồ côi, mục mới tạo lại, có thể khởi động hai lần |
| Deep-link `rlt://` đã nằm trong ghi chú người dùng | Còn hoạt động | Hỏng nếu bỏ scheme cũ |
| Khối lượng test và QA | Nhỏ: test chuỗi, quét còn sót, thử thủ công một lần | Lớn: ma trận nâng cấp trên máy sạch cho macOS arm64, macOS x64, Windows, mỗi hướng cũ lên mới |
| Khả năng đảo lại nếu nhãn hiệu bị từ chối | Dễ (một hằng số) | Khó (phải migration lần hai, hoặc kẹt với định danh của một tên đã bỏ) |
| Lộ tên cũ cho người rành kỹ thuật | Còn: thư mục dữ liệu `com.mmola.recorderlivetranslate`, Keychain service, scheme `rlt` | Hết |

**Điểm yếu thật của A (nói thẳng):** tên cũ vẫn lộ ở thư mục dữ liệu, mục Keychain, scheme `rlt://` và, ở A1, tên tệp `.app` và bộ cài. Đây là các nơi chỉ người rành kỹ thuật nhìn thấy. Nếu sau này chủ vẫn muốn sạch hoàn toàn, B vẫn làm được như một việc **độc lập** (không buộc vào nhãn hiệu), trên cơ sở dữ liệu và chuỗi cập nhật đã ổn định.

## 4. Rủi ro với người đang cài bản cũ, và cách di chuyển an toàn

Nền tảng đang phát hành: macOS (arm64, x64) ký bằng chứng chỉ nội bộ `RLT Local Signing`, Windows NSIS `installMode: currentUser`, cả hai cập nhật qua `latest.json` ở repo releases (`release.yml`, `tauri.conf.json`). Chưa có số liệu số người đang cài (cần lấy từ lượt tải ở GitHub Releases).

Các khẳng định về hành vi của Tauri dưới đây đã đối chiếu mã nguồn trong bản `tauri-plugin-updater 2.14.1` và `tauri-plugin-autostart 2.7.0` (đúng phiên bản trong `Cargo.lock` của ref) và mẫu `tauri-bundler 2.10.4/src/bundle/windows/nsis/installer.nsi` (bản cục bộ, có thể lệch bản CLI dùng trong CI). **Chưa chạy bản dựng hay máy thật nào**; mọi mục ghi "cần spike" là chưa kiểm.

### 4.1 A1 (chỉ đổi chuỗi hiển thị)

- Dữ liệu, khoá, quyền, cập nhật, tự khởi động, deep-link: **không đổi gì**, nên không có rủi ro mới.
- Rủi ro duy nhất: chuỗi sai chính tả hoặc lệch nghĩa pt-PT, và sót tên cũ trong một chỗ. Cách chặn: placeholder và `check:brand` (mục 6).
- macOS: nếu chỉ đặt `CFBundleDisplayName` mà `productName` giữ, danh sách quyền hệ thống có thể vẫn hiện tên cũ ở một số phiên bản macOS (cần thử). Nếu có, đó là hạn chế chấp nhận được ở A1.

### 4.2 A2 (đổi `productName`) và B

| Rủi ro | Cơ chế (đã đối chiếu nguồn) | Hệ quả với người đang cài | Cách chặn hoặc di chuyển |
|---|---|---|---|
| **Windows: hai bản cài song song** | `installer.nsi` đặt thư mục cài mặc định, khoá gỡ cài (`UNINSTKEY`), khoá nhà sản xuất (`MANUPRODUCTKEY`) đều theo `${PRODUCTNAME}` (dòng 67-69, 116, 547) | Cập nhật tự động chạy bộ cài mới (`passive`) nhưng bộ cài thấy "sản phẩm khác": cài vào `%LOCALAPPDATA%\Sayboth`, **không gỡ** bản cũ. Hai mục trong Thêm hoặc Gỡ chương trình, hai lối tắt Start menu. Hai bản dùng chung thư mục dữ liệu và Credential Manager (vì `identifier` giữ nguyên), chỉ không chạy cùng lúc nhờ single-instance | Bắt buộc có hook NSIS tiền cài đặt: đọc `UNINSTKEY` cũ, chạy bộ gỡ cũ ở chế độ im lặng **không xoá dữ liệu**, rồi cài. Cần spike trên Windows sạch: cài 3.0.5, cập nhật lên bản đổi tên, kiểm một thư mục cài, một mục gỡ, dữ liệu còn nguyên |
| **Tự khởi động bị bỏ rơi hoặc nhân đôi** | `tauri-plugin-autostart` lấy `app_name` từ `package_info().name` nếu không đặt riêng (`lib.rs:225-229`); macOS ghi `~/Library/LaunchAgents/<app_name>.plist`, Windows dùng khoá Run đặt theo tên đó (`auto-launch 0.6.0 macos.rs:241`) | Người đã bật tự khởi động: mục cũ vẫn chạy (trỏ đường dẫn cũ) trong khi ứng dụng báo "tắt" (vì tìm theo tên mới); bật lại tạo mục thứ hai | Ghim tên bằng `tauri_plugin_autostart::Builder::new().app_name("<tên cũ>")` (API có trong 2.7.0, dòng 209). Hiện mã dùng `init(MacosLauncher::LaunchAgent, ...)` (`shell/mod.rs:261`) nên cần đổi sang `Builder`. Test: bật tự khởi động ở bản cũ, cập nhật, trạng thái phải vẫn "bật" |
| **macOS: cập nhật tại chỗ giữ tên tệp cũ** | `install_inner` macOS bỏ thành phần đầu của đường dẫn trong `.tar.gz` (`skip(1)`) rồi đổi chỗ với `.app` hiện tại tại **đường dẫn đang chạy** (`updater.rs:1505-1560`) | Người đang cài vẫn thấy `Recorder Live Translate.app` ở `/Applications` dù nội dung đã là bản mới. Chỉ là tên tệp, không mất gì | Chấp nhận, ghi vào ghi chú phát hành; người cài mới thấy `Sayboth.app` |
| **Đổi `identifier`: quyền macOS** | Yêu cầu chỉ định gồm identifier và chứng chỉ (`docs/ky-so-bao-cao.md:8`, `docs/build-3.0.2-bao-cao.md:13`) | Micro, Ghi màn hình và Âm thanh hệ thống, Trợ năng đều bị hỏi lại; hướng dẫn phải kèm bước `tccutil reset` (đã từng xảy ra khi đổi chứng chỉ, `docs/build-3.0.2-bao-cao.md:37-39`) | Chỉ xảy ra ở B. Giữ identifier (phương án A) là cách duy nhất để tránh |
| **Đổi `identifier`: thư mục dữ liệu** | `app_data_dir()` của Tauri suy từ identifier (`paths.rs` mô tả khớp) | Bản mới mở thư mục trống: người dùng thấy "mất" hết phiên, thuật ngữ, cài đặt | Chỉ ở B: bản đổi identifier phải **chép** (không di chuyển) thư mục cũ sang mới trước khi mở CSDL: đóng ứng dụng, checkpoint WAL hoặc chép `rlt.db`, `-wal`, `-shm` cùng nhau, chép `sessions/`, `*.json`; kiểm `PRAGMA integrity_check`; ghi tệp dấu hoàn tất; giữ thư mục cũ 30 ngày (khớp chính sách sao lưu D5 đã duyệt). Âm thanh dùng đường dẫn tương đối nên không phải sửa CSDL |
| **Đổi dịch vụ Keychain** | Khoá nằm dưới service `com.recorder.livetranslate.v3`; mỗi mục có ACL theo chữ ký ứng dụng | macOS: đọc 11 mục cũ để ghi sang service mới có thể hiện tới 11 hộp thoại mật khẩu, hoặc từ chối; nếu không chép được, người dùng phải nhập lại khoá Soniox, DeepL, Gemini, OpenAI, Drive (đã từng phải làm vậy ở build 3.0.2, `docs/build-3.0.2-bao-cao.md:37`). Windows: Credential Manager đọc và ghi lại im lặng được | Chỉ ở B. Đọc cũ rồi ghi mới, kiểm đọc lại, chỉ xoá mục cũ sau vài bản. Nếu không đọc được: hiện hướng dẫn nhập lại, không xoá gì. **Khuyến nghị: không đổi**, vì khoá là thứ mất công và rủi ro nhất để người dùng lấy lại |
| **Đổi scheme `rlt`** | Hệ điều hành đăng ký scheme lúc cài | Liên kết `rlt://` trong ghi chú, trang hướng dẫn, trình duyệt ngừng mở app | Nếu cần scheme mới: **thêm** `sayboth` làm scheme thứ hai, giữ `rlt`; sửa `SCHEME` thành danh sách và cập nhật 45 dòng test |
| **Đổi pubkey minisign** | `requireSignedVersion: true` và pubkey nhúng trong bản đã cài | Mọi bản đã cài từ chối bản cập nhật (báo "Invalid update"), phải cài tay lại | **Không đổi** trong mọi phương án |
| **Đổi tên hoặc chuyển repo releases** | Bản đã cài trỏ cứng tới `.../manhhope/recorder-live-translate-releases/releases/latest/download/latest.json` | GitHub chuyển hướng URL repo đổi tên, nhưng chuyển hướng hết hiệu lực nếu có repo mới chiếm tên cũ, và `latest` chỉ trỏ release mới nhất của repo đó | **Không đổi** tới khi mọi bản cài cũ đã lên bản có endpoint mới và nhãn hiệu đã xác nhận. Nếu tách repo công khai mang tên Sayboth: giữ repo cũ làm kênh cập nhật, hoặc phát hành một bản cầu nối đổi endpoint rồi mới đổi tên |
| **Tên asset trong `latest.json`** | `latest.json` chứa URL đầy đủ từng nền tảng; bản đã cài chỉ đọc URL, không suy tên | Đổi tên asset không làm gãy cập nhật nếu `latest.json` sinh đúng | **Giữ** `RLT-*` cho đơn giản; kiểm `scripts/check-sig-version.mjs` (kiểm `version:<VERSION>` trong chữ ký, chuỗi tên tệp trong chữ ký chỉ có ở test) nếu sau này đổi |
| **Chứng chỉ ký** | `RLT Local Signing` hiện được mọi bản dùng | Đổi chứng chỉ (sang Developer ID chẳng hạn) mất Keychain ACL và TCC một lần | Không liên quan tới đổi tên; nếu trùng đợt thì gộp một lần thông báo người dùng |

### 4.3 Di chuyển an toàn: nguyên tắc chung nếu sau này làm B

1. Phát hành trước một bản **cầu nối** chỉ **đọc được cả hai nơi** (đường dữ liệu và service cũ lẫn mới), chưa đổi gì hiển thị.
2. Bản đổi identifier: chép chứ không di chuyển; kiểm toàn vẹn; ghi dấu hoàn tất; không xoá nguồn.
3. Không bao giờ xoá khoá hay thư mục cũ trong cùng bản đã chép (giữ tối thiểu một chu kỳ phát hành, tối thiểu 30 ngày).
4. Có đường quay lại: nếu migration lỗi, bản mới tiếp tục chạy từ nơi cũ và báo người dùng, không chặn khởi động.

## 5. Phương án đề xuất: **A, theo hai bước**

**Chọn A1 ngay, A2 chỉ khi chủ thật sự muốn tên mới ở tên tệp và Start menu và sau spike Windows. Không làm B.**

Lý do:

- Người dùng chỉ **thấy** chữ hiển thị; định danh kỹ thuật không đem lại giá trị thương hiệu mà mang rủi ro lớn nhất (quyền macOS, khoá API, dữ liệu, chuỗi cập nhật).
- Tên Sayboth **chưa được xác nhận nhãn hiệu**: cần cách đổi rẻ và đảo được. A1 làm tên chỉ còn một hằng số.
- Phương án B buộc ma trận nâng cấp trên ba nền tảng và hai hướng, tốn công nhiều lần hơn lợi ích.

### Thiết kế để việc đổi tên (và đổi lại) rẻ

- **Một nguồn cho tên hiển thị:** hằng `APP_NAME` ở Rust và biến `{app}` trong chuỗi i18n (svelte-i18n hỗ trợ nội suy), nên lần sau đổi tên chỉ sửa một chỗ. Chuỗi `InfoPlist.strings` và `Info.plist` không nội suy được: sinh bằng bước build hoặc sửa tay có kiểm.
- **Một nguồn cho định danh:** gom 5 bản sao cứng của `com.mmola.recorderlivetranslate` trong mã (`paths.rs`, `crashlog.rs`, `session/service.rs`, `sign-local.sh`, test) về **một hằng** và một test so khớp với `tauri.conf.json`. Việc này không đổi hành vi, làm riêng và làm trước.
- **Test khoá:** test hiện có `service_is_v3_specific` (`rlt-secrets`) giữ nguyên làm lan can; thêm test khoá `identifier` và scheme.

## 6. Thứ tự thực hiện (giao developer sau khi chủ duyệt)

| Bước | Việc | Gate |
|---|---|---|
| 0 | Chủ trả lời 3 câu ở mục 8; chủ giao đại diện sở hữu trí tuệ tra nhãn hiệu | Chủ |
| 1 | Refactor không đổi hành vi: gom `identifier` về một hằng và test khoá; thêm `APP_NAME` | Test Rust xanh, ảnh chụp e2e không đổi |
| 2 | **A1**: đổi chuỗi (mục 2 bảng, cột ĐỔI): `tauri.conf.json` title, `en.json`, `pt-PT.json` (qua `{app}`), `Info.plist`, `InfoPlist.strings` (en, pt-PT), `drive_google.rs`, `shell/mod.rs:198`, `index.html`, README, `gen-notice.mjs` và `about.hbs` rồi sinh lại `NOTICE`, `release.yml` (`-volname`, ghi chú) | Review, test chuỗi |
| 3 | Thêm `npm run check:brand`: quét tên cũ ngoài danh sách cho phép (định danh, `rlt`, fixture .NET, `docs/` lịch sử) và cho vào `ci.yml` | CI |
| 4 | Pt-PT: người bản ngữ rà chữ (mạo từ, "do Sayboth", câu hướng dẫn quyền) | Người ngoài |
| 5 | QA nâng cấp thủ công (mục 7) trên một máy macOS và một máy Windows đã cài 3.0.5 | QA |
| 6 | Merge vào `main`. **Chưa gắn tag** (gate nhãn hiệu, mục 0) | Chủ |
| 7 | Sau xác nhận nhãn hiệu: phát hành bằng quy trình `docs/phat-hanh.md`; cập nhật README của repo releases và trang hướng dẫn công khai | Chủ |
| 8 | (Tùy chọn, SAU) **A2**: spike Windows (NSIS hook gỡ bản cũ) và macOS (tên tệp, tự khởi động ghim tên), rồi mới đổi `productName` | Chủ, spike xanh |
| 9 | (Không đề xuất) B | Cần ADR mới |

## 7. Kế hoạch test

**Tự động (A1):**

- `npm run test:i18n` và `npm run scan:i18n`: khoá en và pt-PT khớp nhau, không chuỗi cứng.
- `check:brand` (mới): không còn `Recorder Live Translate` ngoài danh sách cho phép; **có** đúng `Sayboth` ở các chỗ ĐỔI.
- Playwright e2e (đang có): `test/e2e/settings.spec.ts:57` và `tauri-mock.ts:329` mong `com.mmola.recorderlivetranslate` trong đường dẫn nhật ký, phải **vẫn xanh** (chứng minh identifier không đổi). Chụp lại ảnh nếu tiêu đề đổi.
- Rust: `service_is_v3_specific` (service Keychain), test deep-link 45 dòng, test đường dẫn `w3_windows_logic.rs`: **không sửa**, phải xanh. Test mới: hằng `identifier` bằng giá trị trong `tauri.conf.json`; `SCHEME == "rlt"`.
- `scripts/check-sig-version.test.mjs`, `scripts/make-latest-json.mjs`: chạy lại, tên asset không đổi.

**Thủ công trên máy thật (bắt buộc trước khi phát hành, đây là phần chưa kiểm):**

1. Cài bản 3.0.5 đã ký trên máy sạch; tạo dữ liệu: vài phiên có âm thanh, thuật ngữ, cài đặt phụ đề; lưu khoá Soniox và DeepL; cấp Micro, Ghi màn hình; bật tự khởi động.
2. Cập nhật tự động lên bản A1 (qua kênh thật hoặc `latest.json` thử).
3. Kiểm: toàn bộ dữ liệu còn; khoá đọc được không hỏi lại (hoặc đúng một lần Always Allow như hiện nay); quyền không bị hỏi lại; tự khởi động vẫn một mục; `rlt://open` mở được ứng dụng; chữ hiển thị là Sayboth ở cửa sổ, tray, About, hộp thoại quyền (en và pt-PT); danh sách Quyền riêng tư và Bảo mật hiện tên nào.
4. Lặp lại trên Windows (Credential Manager, thư mục `%APPDATA%\com.mmola.recorderlivetranslate`, một mục Thêm hoặc Gỡ chương trình).
5. Với A2: thêm kiểm "chỉ một bản cài sau cập nhật" và "tự khởi động giữ nguyên".

## 8. Câu hỏi cho chủ (tối đa 3, kèm khuyến nghị)

1. **Chọn phương án nào?** A (A1 ngay, A2 để sau) hay B (đổi hết, có migration). **Khuyến nghị: A.**
2. **Cho phép bản có chữ "Sayboth" ra công khai khi nào?** Khuyến nghị: làm và merge A1 ngay, **chưa gắn tag phát hành** cho tới khi đại diện sở hữu trí tuệ xác nhận nhãn hiệu (EUIPO, INPI, USPTO, lớp Nice 9, 38, 42, cả cách viết "Say Both") và `.pt`. Nếu chủ chấp nhận rủi ro thì nói rõ để phát hành sớm hơn.
3. **Tên tệp `.app`, bộ cài Windows, Start menu có cần đổi ngay (A2) hay chấp nhận ở bản đầu vẫn là "Recorder Live Translate"?** Khuyến nghị: chấp nhận ở bản đầu (A1), làm A2 sau khi spike Windows xanh, vì đổi `productName` trên Windows làm hai bản cài song song nếu thiếu hook NSIS.

## 9. Hệ quả

- **Dễ hơn:** đổi (và đổi lại) tên hiển thị chỉ ở một hằng; dữ liệu, khoá, quyền, cập nhật của người đang cài không bị động tới; QA nhỏ.
- **Khó hơn:** còn tên cũ ở các nơi chỉ kỹ thuật thấy (thư mục dữ liệu, Keychain, scheme); ở A1 tên tệp `.app` và bộ cài Windows chưa đổi; thêm bước `check:brand` vào CI.
- **Chưa kiểm và còn mở:** hiển thị tên ở danh sách quyền macOS khi chỉ đặt `CFBundleDisplayName`; hành vi NSIS khi đổi `productName` (đã đối chiếu mẫu NSIS, chưa chạy máy thật); tên tệp thực thi trong thư mục cài Windows (theo `productName` hay tên crate `rlt-app`); số người đang cài; chủ thể bản quyền thay "manhhope" (mục 21, chờ D4 về pháp nhân); nhãn hiệu Sayboth.
