# Icon app phương án B (Live caption) - bộ icon Tauri

Nhánh `feat/integration-r1`. Commit icon: `5652641` (sau `ae825ae`, tức sau việc t_16de86cfd803). Chưa qua reviewer. Không phát hành, không tag, không merge `main`.

## Việc đã làm

- Nguồn: `projects/recorder-live-translate-v3/docs/icon/app-icon-B.svg` (viewBox 256, nền bo góc rx 58 màu #0f172a, 9 thanh sóng #6ea8fe, chấm đỏ #ef4444, 3 thanh chữ vàng/trắng). Không sửa SVG, không đổi thiết kế.
- Dựng PNG 1024 từ SVG bằng Chromium của Playwright (`omitBackground: true`, nền ngoài bo trong suốt). Máy không có rsvg/inkscape/magick.
- Chạy `cargo tauri icon /tmp/icon-work/icon-1024.png -o /tmp/icon-out` (tauri-cli 2.12.4), rồi chép đúng các tệp trùng tên với thư mục cũ vào `src-tauri/icons`. Bỏ thư mục `android/` và `ios/` do lệnh sinh thêm (app không dùng). `icon.png` đặt là bản 1024 gốc (lệnh tự sinh chỉ ra 512; icon cũ trong repo cũng là 512).
- `tauri.conf.json` không đổi (vẫn trỏ `icons/32x32.png`, `128x128.png`, `icon.icns`, `icon.ico`).

## Bằng chứng 1: tệp và kích thước

```
128x128.png                PNG image data, 128 x 128, 8-bit/color RGBA, non-interlaced
128x128@2x.png             PNG image data, 256 x 256, 8-bit/color RGBA, non-interlaced
32x32.png                  PNG image data, 32 x 32, 8-bit/color RGBA, non-interlaced
64x64.png                  PNG image data, 64 x 64, 8-bit/color RGBA, non-interlaced
icon.icns                  Mac OS X icon, 98345 bytes, "ic07" type
icon.ico                   MS Windows icon resource - 6 icons, 16x16 with PNG image data, 16 x 16, 8-bit/color RGBA, non-interlaced, 32 b
icon.png                   PNG image data, 1024 x 1024, 8-bit/color RGBA, non-interlaced
Square107x107Logo.png      PNG image data, 107 x 107, 8-bit/color RGBA, non-interlaced
Square142x142Logo.png      PNG image data, 142 x 142, 8-bit/color RGBA, non-interlaced
Square150x150Logo.png      PNG image data, 150 x 150, 8-bit/color RGBA, non-interlaced
Square284x284Logo.png      PNG image data, 284 x 284, 8-bit/color RGBA, non-interlaced
Square30x30Logo.png        PNG image data, 30 x 30, 8-bit/color RGBA, non-interlaced
Square310x310Logo.png      PNG image data, 310 x 310, 8-bit/color RGBA, non-interlaced
Square44x44Logo.png        PNG image data, 44 x 44, 8-bit/color RGBA, non-interlaced
Square71x71Logo.png        PNG image data, 71 x 71, 8-bit/color RGBA, non-interlaced
Square89x89Logo.png        PNG image data, 89 x 89, 8-bit/color RGBA, non-interlaced
StoreLogo.png              PNG image data, 50 x 50, 8-bit/color RGBA, non-interlaced

128x128.png                sips: 128x128 bytes=4758
128x128@2x.png             sips: 256x256 bytes=8660
32x32.png                  sips: 32x32 bytes=1559
64x64.png                  sips: 64x64 bytes=2688
icon.png                   sips: 1024x1024 bytes=28957
Square107x107Logo.png      sips: 107x107 bytes=5314
Square142x142Logo.png      sips: 142x142 bytes=6849
Square150x150Logo.png      sips: 150x150 bytes=7116
Square284x284Logo.png      sips: 284x284 bytes=13515
Square30x30Logo.png        sips: 30x30 bytes=1471
Square310x310Logo.png      sips: 310x310 bytes=14751
Square44x44Logo.png        sips: 44x44 bytes=2256
Square71x71Logo.png        sips: 71x71 bytes=3583
Square89x89Logo.png        sips: 89x89 bytes=4405
StoreLogo.png              sips: 50x50 bytes=2481

ico sizes: [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (256, 256)]
icon.png corner alpha (0,0),(1023,0),(0,1023),(1023,1023): [0, 0, 0, 0] centre-edge pixel (15, 23, 42, 255) = #0f172a
icon_128x128.png icon_128x128@2x.png icon_16x16.png icon_16x16@2x.png icon_256x256.png icon_256x256@2x.png icon_32x32.png icon_32x32@2x.png icon_512x512.png icon_512x512@2x.png 
```

Đối chiếu với thư mục cũ (cùng tên, cùng cỡ ảnh): 17 tệp đổi, không thêm, không bớt, trừ `icon.png` tăng từ 512 lên 1024 theo yêu cầu. `icon.ico` cũ cũng chứa 6 cỡ, `icon.icns` cũ chỉ 12 KB nay là 98 KB (đủ 16 đến 512@2x).

Góc ảnh `icon.png` có alpha 0 ở cả 4 góc; điểm giữa cạnh trên là (15, 23, 42, 255) = #0f172a.

## Bằng chứng 2: ảnh xem thử 16 px và 32 px

Tệp trong `docs/icon-app-b/`: `preview-16.png` (16x16 lấy từ `icon.ico`), `preview-32.png` (= `32x32.png`), `preview-16-x16-nearest.png`, `preview-32-x8-nearest.png` (phóng to không làm mịn để thấy từng điểm ảnh), `preview-16-32-sheet.png` (cả hai cỡ, nền sáng và nền tối, kèm bản phóng to và kích thước thật).

Nhận xét của tôi khi nhìn ảnh (chủ cần tự xem lại bằng mắt thường):

- **32 px: đọc được.** Thấy nền xanh đen bo góc, dải sóng xanh với các thanh phân biệt, chấm đỏ góc phải trên, thanh vàng rồi hai thanh trắng bên dưới.
- **16 px: rối ở chi tiết, còn nhận ra hình khối.** Các thanh sóng nhập thành một vệt xanh mờ, chấm đỏ thành một ô đỏ sẫm không tròn, ba thanh chữ thành khối xám có một dải vàng nhạt. Bố cục chung (nền tối bo góc, vệt xanh ở trên, các thanh ngang ở dưới) vẫn còn. Trên nền tối của khay hệ thống, viền bo góc gần như chìm.
- Theo yêu cầu: không đổi thiết kế. Nếu chủ thấy 16 px quá rối, cần một bản đơn giản riêng cho cỡ nhỏ (ví dụ ít thanh sóng và bỏ chấm đỏ); đó là quyết định thiết kế của chủ, chưa làm.

## Bằng chứng 3: chỗ khác còn dùng icon

Lệnh (loại `node_modules`, `target`, `dist`, `.git`, `test-results`, `docs`, lock file):

```
grep -rn -I -i -E "icons/|\.icns|\.ico\b|favicon|default_window_icon|TrayIconBuilder|installerIcon|apple-touch|rel=\"icon\"|CFBundleIcon" .
crates/rlt-features/src/drive_google.rs:638:/// `Some(Ok(code))` / `Some(Err(..))` khi day la lan goi lai that; `None` khi la yeu cau la (favicon...) can bo qua.
src-tauri/tauri.conf.json:43:      "icons/32x32.png",
src-tauri/tauri.conf.json:44:      "icons/128x128.png",
src-tauri/tauri.conf.json:45:      "icons/icon.icns",
src-tauri/tauri.conf.json:46:      "icons/icon.ico"
src-tauri/src/shell/mod.rs:21:use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
src-tauri/src/shell/mod.rs:210:    let mut b = TrayIconBuilder::with_id("main-tray")
src-tauri/src/shell/mod.rs:236:    if let Some(icon) = app.default_window_icon() {
```

```
grep -n -i "icon" index.html quick.html ask-ai.html capture.html subtitle.html
exit=1 (1 = khong co dong nao)
find src -iname "*.svg" -o -iname "*.png" -o -iname "*.ico" | wc -l  ->         0
```

Kết luận từng nơi:

| Nơi | Dùng gì | Xử lý |
|---|---|---|
| Biểu tượng app Mac (.app) | `icons/icon.icns` qua `bundle.icon` | Đã thay; kiểm `cmp` bản trong .app giống `icon.icns` mới |
| Tray | `src-tauri/src/shell/mod.rs:236`: `app.default_window_icon()` tức ảnh trong `bundle.icon` | Tự theo icon mới, không sửa mã. Lưu ý: ảnh màu, không phải ảnh mẫu một màu (template) của macOS nên trên thanh menu sẽ hiện nguyên màu |
| Favicon | Không có: các file html không có thẻ `<link rel="icon">`, `src/` không có svg/png/ico | Không cần thay |
| Giới thiệu (About) | Không có ảnh; chỉ chữ (`set.about.*` trong locales) | Không cần thay |
| Trình cài NSIS (Windows) | `tauri.conf.json` không đặt `installerIcon`/`headerImage`/`sidebarImage`, nên NSIS lấy `icons/icon.ico` | Đã thay qua `icon.ico` |
| Windows (.exe, taskbar, Start) | `icon.ico` và `Square*Logo.png` | Đã thay |

Mã logic không bị sửa dòng nào (`git show --stat 5652641`: 17 tệp, tất cả nhị phân trong `src-tauri/icons`).

## Bản build thử (CHƯA qua reviewer, không ký thật, không phát hành, hiển thị 3.0.5)

Icon vào nhánh SAU khi t_16de86cfd803 đã build xong (bản `acd56ee`), nên đã build lại từ `5652641`. Tên tệp mang sha7 `5652641`.

| Nền tảng | Tệp | Byte | SHA-256 |
|---|---|---|---|
| Mac arm64 | `projects/recorder-live-translate/builds/mac/Recorder-Live-Translate-mac-3.0.5-test-integration-icon-5652641-arm64.zip` | 9.934.470 | `a58ce57acdb98922d801d9c014ec46cdca6af77ce0540d6d933787138f83761b` |
| Windows x64 | `projects/recorder-live-translate/builds/windows/Recorder-Live-Translate-win-3.0.5-test-integration-icon-5652641-setup.exe` | 8.504.717 | `45bb9e3b1ad2204561fb11940879c98e3a771698d354ed1ad3d06e4fc1fff752` |

- Mac: lệnh `APPLE_SIGNING_IDENTITY=- cargo tauri build --target aarch64-apple-darwin --bundles app --config '{"bundle":{"createUpdaterArtifacts":false}}'` kết thúc EXIT=0; `lipo -archs` = arm64; `codesign --verify --deep --strict` đạt trước và sau khi giải nén (ký ad-hoc); `shasum -a 256 -c` OK; `ditto -c -k --keepParent`. Build từ cây làm việc ở HEAD `5652641`.
- Windows: không build được trên máy Mac này, nên build bằng GitHub Actions `win-test-build` (run 47475098983, `success`) trên nhánh thử `test/win-build-integration-5652641` (đã đẩy lên origin, không tag, không Release), ghim `ref` về `56526411f9482e1629087ade17fc4ed4fa6f7b02` (log xác nhận `git rev-parse HEAD` = giá trị này). `shasum -a 256 -c` OK; `file`: PE32 Nullsoft installer, không ký. Tệp tải về từ artifact `win-test-integration-5652641`.
- Mỗi tệp có `.sha256` cạnh nó.
- Bản này có icon mới; ngoài ra giống bản `acd56ee` (cùng mã, chỉ khác ảnh icon).

## Chưa kiểm chứng / còn lại cho chủ

- Chưa qua reviewer. Chưa chạy bản Mac và Windows trên máy thật; tôi chưa tự xem icon trong Dock, tray, thanh tác vụ, trình cài NSIS.
- Chủ xem mắt thường icon ở 16, 32 và 128 px để duyệt chất lượng cuối (xem mục 16 px ở trên).
- Phát hành, gắn tag, merge `main`: việc khác.

## Bằng chứng 4: git log

```
85862be docs: bao cao icon app phuong an B, anh xem thu 16/32 px, ban build icon-5652641
5652641 feat(icon): bo icon app moi tu phuong an B (Live caption), nen #0f172a bo goc, ngoai bo trong suot
ae825ae docs: bo chuoi dau xung dot trong bao cao
f22c7cc docs: bao cao gop phim tat, bo nhan phim, ban build integration-acd56ee
acd56ee Anh doi chieu e2e: cap nhat sau khi bo nhan phim thanh ben
```

`git tag --points-at HEAD` trống; không merge `main`; nhánh thử Windows `test/win-build-integration-5652641` chỉ trên origin.
