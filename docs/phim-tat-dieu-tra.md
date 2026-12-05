# Điều tra: phím tắt trong Cài đặt "chưa hoạt động"

Nhánh gốc: `feat/integration-r1` (HEAD `5b951d0`, bản chủ thử `integration-67d98b7`). Nhánh sửa: `fix/shortcuts-r1` (worktree `projects/rlt-fix-shortcuts`). Chưa merge `main`, chưa tag, chưa build bản mới.

## 1. Kết luận

**Nguyên nhân thật: tab Phím tắt hiện trống.** Rust trả về 6 hành động, giao diện chỉ biết 4. Với `subtitle_toggle` và `record_toggle`, `api.SHORTCUT_DEFAULTS[s.action]` là `undefined`, nên `canonicalAccel(undefined)` ném `TypeError: Cannot read properties of undefined (reading 'split')` ngay lúc vẽ (`src/screens/ShortcutsTab.svelte`, thuộc tính `disabled` của nút Đặt lại). Cả danh sách mất, chỉ còn tiêu đề "Phím tắt toàn cục" và dòng hướng dẫn. Người dùng không thấy phím nào để đặt, đổi hay tắt, nên cảm giác "tính năng không hoạt động".

Phần Rust (đăng ký, đổi, lưu, đăng ký lại) vốn đúng và đã có test. Phím toàn cục có thể vẫn được đăng ký khi khởi động; chỉ trang cài đặt hỏng.

Lỗi sinh ra do lệch hợp đồng: commit `2111757` (Rust thêm `SubtitleToggle`, `RecordToggle`) đến sau commit giao diện `8888a62` (4 hành động). Không test nào bắt được vì (a) mock e2e chỉ trả 4 hành động và phím `Shift+R` sai, (b) test `api.test.ts` chỉ so danh sách TS với chính nó.

## 2. Bằng chứng tái hiện

- Trước khi sửa: Playwright với mock trả đúng dạng thật của Rust (6 hành động). Kết quả: `getByText('Quick Translate')` không thấy trong 7 giây; `pageErrors = ["TypeError: Cannot read properties of undefined (reading 'split')"]`; ảnh chụp lỗi cho thấy tab chỉ có tiêu đề và dòng hướng dẫn, không có hàng nào.
- Sau khi sửa: cùng test hiện đủ 6 hàng, không lỗi trang, không lộ khóa i18n thô.
- Test chống lệch mới: đổi `SHORTCUT_DEFAULTS` bỏ `record_toggle` thì `node --test src/lib/api.test.ts` báo 2 test hỏng (đã thử rồi hoàn lại).

## 3. Trả lời từng câu hỏi

| Câu hỏi | Trả lời | Bằng chứng |
|---|---|---|
| Tab cho đặt/đổi/xóa phím? | Đổi: có (bấm Change rồi bấm tổ hợp). Đặt lại mặc định: có. Bật/tắt từng phím: có (công tắc). "Xóa" (để trống) thì không có: phím phải có phím bổ trợ, chỉ tắt được | `ShortcutsTab.svelte:27-45`, `shortcuts.rs:300` (`rebind`), `:326` (`set_enabled`) |
| Lưu vào DB? | **Không.** Lưu ở tệp `shortcuts.json` trong thư mục dữ liệu. Bảng `hotkeys` của `docs/schema-v3.sql:828` không có dòng nào dùng trong mã (0 kết quả grep trong `src-tauri`, `crates`, `src`) | `shell/mod.rs:31,103,111`; grep `hotkeys` |
| Lưu thì đăng ký lại với HĐH? | Có. `rebind` đăng ký phím mới trước, gỡ phím cũ sau, lỗi thì giữ phím cũ và không lưu. `set_enabled` tắt = `unregister`, bật = `register` lại | `shortcuts.rs:300-325`; test `rebind_registers_new_first_then_drops_old`, `toggle_off_unregisters_and_on_reregisters` |
| Chạy lúc khởi động? | Có: `setup` nạp `shortcuts.json` rồi `register_all()` | `shell/mod.rs:296,311`; test `save_then_load_from_disk_and_reregister_after_restart` |
| Xung đột phím trong app | Chặn trước khi gọi HĐH (cả Rust và giao diện) | `shortcuts.rs` `conflict_with`; `ShortcutsTab.svelte:21`; test `internal_conflict_never_calls_the_os` |
| Phím bị HĐH hoặc app khác chiếm (Ctrl+Shift+S, Ctrl+2...) | Rust bắt lỗi của plugin và trả `Unavailable` kèm thông điệp; tab hiện "Chưa đăng ký" cùng khóa lỗi. Trên Windows `RegisterHotKey` trả lỗi khi phím đã bị chiếm nên được dùng được. **Chưa đo trên máy thật** (trên macOS Carbon có thể không báo lỗi khi app khác giữ phím: rủi ro đã ghi ở spike S9) | `shortcuts.rs` `try_register`; test `register_failure_is_reported_for_that_key_only`, `rebind_to_a_key_taken_by_another_app_keeps_old_key_and_does_not_save` |
| Lỗi hiển thị cho người dùng? | Có hai nơi: lỗi khi đổi phím hiện ngay dưới hàng; trạng thái đăng ký và lỗi lúc khởi động hiện ở tab (đọc từ `shortcuts_status`). **Không có** nơi nào nghe `shell://notice`, nên thông báo khi bấm phím (chụp vùng thiếu quyền, mở phụ đề lỗi, lỗi đăng ký lúc khởi động) không bao giờ thấy | grep `shell://notice` trong `src`: 0 kết quả |
| Phím trong cửa sổ so với toàn cục | Toàn cục: 6 phím ở bảng dưới. Trong cửa sổ: thanh bên in nhãn ⌘1, ⌘2, ⌘, (và ⌘N ở Sessions) nhưng **không có trình xử lý** nào (không có `keydown` kiểm `metaKey/ctrlKey` trong `App.svelte`, không có menu ứng dụng). Chỉ là nhãn | `App.svelte:7-9,48`, `Sessions.svelte:199`; grep `metaKey|ctrlKey` ngoài `accel.ts`: chỉ có `QuickWindow.svelte:74` (Ctrl/Cmd+Enter) |
| `CmdOrCtrl+2` và `ask_ai = NULL` trong DB? | Chỉ là **đề xuất trong schema**, mã không đọc. Phím mặc định thật nằm ở Rust: `ask_ai` có phím `CommandOrControl+Shift+A`, không phải NULL. "Ctrl+2" mà chủ thấy rất có thể là nhãn thanh bên (Sessions), vốn không hoạt động | `schema-v3.sql:913-918` so với `shortcuts.rs:76-85` |

## 4. Bảng hành động

`CommandOrControl` = Cmd trên macOS, Ctrl trên Windows (`canonical_with`, `shortcuts.rs:121`).

| Hành động | Phím mặc định (Mac / Windows) | Handler thật? | Test | Trạng thái |
|---|---|---|---|---|
| `quick_translate` | Cmd+Shift+T / Ctrl+Shift+T | Có: `Dispatch::QuickToggle` -> `quick::toggle` (`shell/mod.rs:59`, `quick/mod.rs:422`) | Bảng ánh xạ + đăng ký (`every_action_has_a_distinct_name_default_and_a_dispatch`, `shortcuts.rs:635`). Bấm thật: chưa đo | **Chạy** (mã), chưa thử máy thật. Tab hỏng đã sửa |
| `inline_translate` | Cmd+Shift+I / Ctrl+Shift+I | Có: `InlineRun` -> `quick::inline_run` (`mod.rs:60`, `quick/mod.rs:454`), cần quyền Accessibility trên macOS | Chỉ ánh xạ/đăng ký | **Chạy** (mã), chưa đo; thiếu quyền thì báo qua `shell://notice` mà không ai nghe |
| `ask_ai` | Cmd+Shift+A / Ctrl+Shift+A | Có: `AskAiOpen` -> `show_main` + `shell://deeplink` (`mod.rs:61-65`); giao diện nghe ở `App.svelte:32` và mở popup | Chỉ ánh xạ. Đường nghe sự kiện có test e2e ở nhánh khác (`ask-ai.spec.ts` qua deeplink) | **Chạy** (mã), chưa đo |
| `region_capture` | Cmd+Shift+S / Ctrl+Shift+S | Có: `RegionCaptureBegin` -> `capture::capture_begin_now` (`mod.rs:66`, `capture/mod.rs:111`); lỗi chỉ qua `shell://notice` | Chỉ ánh xạ | **Chạy** (mã), chưa đo. Ctrl+Shift+S còn bị nhiều app chiếm (không đo) |
| `subtitle_toggle` | Cmd+Alt+L / Ctrl+Alt+L | Có: `SubtitleToggle` -> `subtitle_open_now` / `subtitle_close` (`mod.rs:72`, `subtitle/mod.rs:234`) | Chỉ ánh xạ | **Chạy** (mã). Trước sửa: không hiện trong tab (cả tab trống). Sau sửa: hiện được |
| `record_toggle` | Cmd+Alt+R / Ctrl+Alt+R | **Không.** `Dispatch::EmitToMain` chỉ phát `shell://shortcut`; không có `listen("shell://shortcut")` trong `src` (grep: 0). Bắt đầu/dừng ghi chạy ở `Record.svelte:148 toggle()` | Chỉ ánh xạ | **Chưa nối.** Phím vẫn bị app giữ toàn hệ thống và bấm không làm gì |
| (Ngoài danh sách) `screenshot_translate` | không có | Không có hành động tương ứng trong Rust, dù schema có chỗ | không | **Chưa có** |

Tất cả `run_action` (hành vi thật khi bấm) **chưa có test tự động** vì cần một `AppHandle` Tauri. Chỉ phần ánh xạ phím -> `Dispatch` và logic đăng ký (backend giả) có test: `cargo test -p rlt-app shell::` = 55 passed, 0 failed.

## 5. Cái gì cần sửa, cái gì là thiếu tính năng

| # | Mục | Loại | Cỡ | Tình trạng |
|---|---|---|---|---|
| 1 | Tab Phím tắt trống (giao diện không biết 2 hành động Rust mới) | **Lỗi** | Nhỏ | **Đã sửa** ở commit `eecf494` |
| 2 | Không có test bắt lệch hợp đồng giao diện <-> Rust | Lỗi quy trình | Nhỏ | **Đã sửa** (test đối chiếu `shortcuts.rs`, mock đúng dạng thật) |
| 3 | `record_toggle` không có handler: bấm không làm gì, vẫn chiếm phím | Thiếu tính năng (nối dây) | Vừa: cần `listen("shell://shortcut")`, gọi `rec` start/stop khi màn Ghi chưa chắc đang mở, xử lý tham số phiên. Hoặc bỏ hành động khỏi Rust (nhỏ) | Chưa làm, cần chủ quyết |
| 4 | Không nghe `shell://notice`: lỗi bấm phím (thiếu quyền chụp màn hình, mở phụ đề lỗi, Inline thiếu Accessibility) im lặng | Thiếu tính năng | Nhỏ đến vừa (một toast nghe sự kiện, dùng chuỗi i18n đã có từ Rust; `shell.shortcut.err.capture/subtitle` chưa có trong locales) | Chưa làm |
| 5 | Nhãn ⌘1, ⌘2, ⌘, ⌘N trong cửa sổ không có handler | Thiếu tính năng (hoặc bỏ nhãn) | Nhỏ | Chưa làm |
| 6 | Hành động "dịch ảnh chụp" (`screenshot_translate`) trong schema; cửa sổ Hỏi AI nổi toàn cục; thêm hành động mới | Tính năng mới (ngoài phạm vi, theo yêu cầu) | Lớn | Không làm |
| 7 | Bảng `hotkeys` trong DB không dùng; phím thật nằm ở `shortcuts.json`. Quyết định: bỏ bảng hoặc chuyển lưu vào DB | Quyết định kiến trúc | Vừa | Chưa làm, cần chủ quyết |
| 8 | `set.sc.conflict` trong locale còn cứng "⌘⇧T" và có vẻ không dùng | Dọn dẹp | Nhỏ | Không đụng |

## 6. Thay đổi trong commit `eecf494` (nhánh `fix/shortcuts-r1`)

- `src/lib/api.ts`: thêm `subtitle_toggle`, `record_toggle` vào kiểu, danh sách và phím mặc định.
- `src/screens/ShortcutsTab.svelte`: `defaultOf()` dự phòng, một hành động lạ từ Rust không còn làm vỡ cả tab.
- `src/locales/en.json`, `pt-PT.json`: nhãn `set.sc.a.subtitletoggle`, `set.sc.a.recordtoggle`.
- `src/lib/api.test.ts`: test đối chiếu danh sách hành động và phím mặc định với `shortcuts.rs`.
- `test/e2e/tauri-mock.ts`: `shortcuts_status` trả đúng dạng thật của Rust, thêm `shortcut_rebind`, `shortcut_set_enabled`.
- `test/e2e/shortcuts.spec.ts` (mới): 4 test (đủ 6 hàng, đổi phím qua bàn phím, tắt phím, hành động lạ không làm trống tab).
- Không sửa Rust.

Kết quả kiểm trên máy dev (macOS):

```
node --test src/lib/api.test.ts                -> pass 7, fail 0
npm run test:i18n                              -> pass 12, fail 0
npm run scan:i18n                              -> 0 chuoi cung
npm run check:caps                             -> OK
npx playwright test (chromium + chromium-win)  -> 421 passed, 204 skipped (skipped có sẵn)
cargo test -p rlt-app shell::                  -> 55 passed, 0 failed
```

Lần chạy toàn bộ Playwright ghi đè 20 ảnh tham chiếu trong `test/e2e/screenshots/`; tôi đã hoàn lại (`git checkout`), commit không chứa chúng.

## 7. Điều chưa kiểm

- **Chưa thử trên Windows và macOS thật.** Không có bằng chứng thực nghiệm rằng phím toàn cục nhận được lúc bấm, rằng `Ctrl+Shift+S`, `Ctrl+Shift+T`, `Ctrl+Alt+L/R` có bị app khác hoặc HĐH chiếm, hoặc plugin báo lỗi khi phím bị chiếm (đặc biệt macOS).
- Trên bàn phím có AltGr (Ctrl+Alt) như bố cục Bồ Đào Nha, `Ctrl+Alt+L` và `Ctrl+Alt+R` có thể va chạm với gõ ký tự: chưa đo.
- `run_action` (hành vi bấm thật) không có test tự động; chỉ đọc mã.
- Lần chạy Playwright dùng mock IPC trên Chromium, không phải WebView2 hay WKWebView.
- Nguyên nhân "tab trống" được tái hiện bằng mock có dạng dữ liệu đúng hợp đồng Rust; chưa mở bản `integration-67d98b7` thật để xác nhận bằng mắt.

## 8. Việc để chủ

1. Mở bản có sửa trên Windows và macOS: tab Phím tắt phải hiện 6 hàng; thử đổi một phím, tắt/bật, đóng mở lại app xem phím còn không.
2. Bấm từng phím: Quick (T), Inline (I, cần Accessibility ở Mac), Hỏi AI (A), Chụp vùng (S), Phụ đề (Alt+L). Ghi lại phím nào bị chiếm: tab phải ghi "Chưa đăng ký" kèm lỗi.
3. Quyết định mục 3 (record_toggle: nối hay bỏ), mục 4 (toast lỗi), mục 7 (bảng `hotkeys`).
4. Duyệt và merge `fix/shortcuts-r1` nếu đồng ý.
