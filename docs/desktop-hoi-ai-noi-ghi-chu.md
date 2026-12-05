---
type: advisory-note
title: Ghi chú cố vấn desktop (Tauri) cho cửa sổ Hỏi AI nổi và phím tắt toàn cục
author: Kỹ sư ứng dụng máy tính (cố vấn, không thay solution-architect)
created: 2026-12-05
status: draft
job: t_ffd23583b3c5
inputs:
  - projects/recorder-live-translate/docs/spec-phim-tat-hoi-ai-noi.md (NHÁP, chủ đã duyệt Cổng 1 ngày 2026-12-05: Q1 thay hẳn popup, Q2 giữ 4 phím, Q3 hoãn AC-69.5)
  - projects/rlt-fix-shortcuts/docs/phim-tat-dieu-tra.md
  - mã nguồn trong projects/rlt-integration-r1 (working copy, HEAD a1d8bdb, 28 file đang sửa chưa commit)
  - mã thư viện trong cargo registry: global-hotkey 0.8.0, tauri-plugin-global-shortcut 2.4.1
---

# Ghi chú cố vấn desktop: cửa sổ Hỏi AI nổi và phím tắt toàn cục

## 0. Phạm vi và mức tin cậy

- Đây là ghi chú CỐ VẤN. Solution-architect quyết ADR cuối. Chủ thử thật trên macOS và Windows.
- **Mọi thứ dưới đây được rút ra từ ĐỌC MÃ. Chưa chạy lệnh nào, chưa thử trên máy thật.** Chỗ nào cần thử thật thì ghi "chưa chạy" hoặc "chưa xác minh".
- Số dòng lấy từ working copy `projects/rlt-integration-r1` (HEAD a1d8bdb, có file sửa chưa commit). Nếu code đổi thì số dòng lệch, cần đối chiếu lại. Các đường dẫn bên dưới, nếu không ghi tiền tố, nằm trong `projects/rlt-integration-r1/`. `src-tauri/...` và `crates/...` là trong thư mục đó.
- Chưa đọc kỹ: phần objc macOS của `crates/rlt-platform/src/panel.rs` dòng 125-330 (chỉ lướt), phần Windows của `src-tauri/src/capture/mod.rs`, `src/ai/AskAiPopup.svelte`, `ShortcutsTab.svelte`, `build.rs` ngoài dòng 54-63. Không rút kết luận từ các phần này.

## 1. Tóm tắt cho architect (đọc phần này trước)

1. **Cửa sổ `ask-ai` hiện chưa được tạo ở bất kỳ chỗ nào trong Rust.** Nhãn `ask-ai` chỉ xuất hiện trong test vòng đời (`src-tauri/src/shell/lifecycle.rs:73`), test capabilities (`src-tauri/src/shell/mod.rs:552`, `:563`, `:574`), capability `src-tauri/capabilities/ask-ai.json:6-8` và entry Vite `vite.config.ts:18`. Phải viết mới: hàm tạo (prewarm), lệnh hiện/ẩn, vị trí.
2. **Windows và macOS khác nhau căn bản về focus.** macOS có tiền lệ NSPanel không kích hoạt app nhưng nhận phím (`src-tauri/src/quick/panel.rs:13-30`, `:82-87`). Windows thì `win_plan` đang ép `WS_EX_NOACTIVATE` cho mọi loại panel (`crates/rlt-platform/src/panel.rs:115-124`), nên nếu tái dùng nguyên sẽ làm ô nhập KHÔNG nhận phím.
3. **macOS Carbon không báo lỗi khi app khác giữ phím** (chưa đo, nhưng mã thư viện không có đường báo lỗi cho trường hợp đó). Không được tuyên bố "đã đăng ký" chắc chắn trên macOS. Xem mục 4.
4. **`record_toggle` chưa nối** và **không ai nghe `shell://notice`**. Phải nối ở cấp `App.svelte` hoặc store dùng chung. Xem mục 5.
5. **D-4 (7 lệnh tài liệu) giữ được** nếu việc ẩn, đặt vị trí, kéo cửa sổ làm ở Rust. Chỉ cần thêm đúng một lệnh chỉ đọc `ask_target` theo spec (AC-73.5). Nếu giao diện phải tự gọi "ẩn cửa sổ" thì cần một lệnh hẹp nữa, và cần architect hoặc chủ duyệt rõ. Xem mục 6.
6. **Mức cửa sổ 26 theo spec chưa có hằng số** trong mã (chỉ có 25 và 101). Hiệu quả của 26 trên Space toàn màn hình chưa đo.

## 2. Mục 1: cửa sổ always-on-top và focus bàn phím cho ô nhập

### 2.1 Hiện trạng đã đọc

- Spec: Hỏi AI nổi, mức cửa sổ 26 (chụp vùng 101, phụ đề 25), mở bằng phím thì lấy focus, ẩn thì trả focus về cửa sổ trước, câu trả lời mới không lấy focus (`projects/recorder-live-translate/docs/spec-phim-tat-hoi-ai-noi.md:91-100`, AC-72.1 đến 72.10).
- Cửa sổ phụ đề: `focusable(false)`, `focused(false)`, `always_on_top`, `skip_taskbar` (`src-tauri/src/subtitle/mod.rs:127-139`). Không nhận phím. Không dùng làm khuôn cho Hỏi AI.
- Cửa sổ Quick (dịch nhanh) là tiền lệ gần nhất: tạo ẩn lúc khởi động (`src-tauri/src/quick/mod.rs:343-369`, `prewarm`), áp NSPanel trên macOS, ẩn bằng `order_out` (`:407-419`), bật bằng `toggle` (`:422-446`).
- macOS, lớp `RltQuickPanel`: `canBecomeKey = true`, `canBecomeMain = false` (`src-tauri/src/quick/panel.rs:13-30`), kiểu `STYLE_NONACTIVATING`, mức `LEVEL_STATUS = 25` (`:39-41`), `show_key` gọi `makeKeyAndOrderFront` (`:82-87`). Ghi chú ngay đầu file: hành vi thật trên Space toàn màn hình CHƯA ĐO (`:1-4`).
- Windows, `quick::toggle` hiện làm `w.show()` rồi `w.set_focus()` (`src-tauri/src/quick/mod.rs:441-442`), kèm comment "CHUA DO tren Win 11".
- Bộ cấu hình panel dùng chung: `PanelKind` chỉ có `Subtitle` và `CaptureOverlay` (`crates/rlt-platform/src/panel.rs:16-21`). Windows dùng chung một `win_plan` cho cả hai loại: `NOACTIVATE | TOOLWINDOW | TOPMOST`, `activate_on_show: false` (`:84-124`). Hằng mức: `LEVEL_STATUS = 25`, `LEVEL_POPUP_MENU = 101` (`:35`, `:37`). Chưa có mức 26.

### 2.2 Đề xuất

**macOS**

- Làm lớp NSPanel riêng cho Hỏi AI theo khuôn `RltQuickPanel` (không kích hoạt app, `canBecomeKey = true`, `canBecomeMain = false`), gọi `makeKeyAndOrderFront` khi mở bằng phím. Lý do: bấm phím tắt khi đang gõ ở app khác thì app đó không bị mất trạng thái "đang hoạt động", vẫn gõ được vào ô của Hỏi AI. Đây là cách mà `quick/panel.rs` đã làm.
- Mức 26: thêm hằng mới cạnh `LEVEL_STATUS` ở `crates/rlt-platform/src/panel.rs:35`. **Chưa xác minh** mức 26 có đủ nổi trên Space toàn màn hình hay không. Cần thử với app đang toàn màn hình (Safari, Keynote) cùng lúc có phụ đề bật. Nếu không đủ, phương án dự phòng là `NSWindowCollectionBehaviorFullScreenAuxiliary | CanJoinAllSpaces`. Phương án này **chưa đọc, chưa chạy**, chỉ đề xuất để thử.
- Cần xem lại `restore_panel_class` (`src-tauri/src/shell/mod.rs:279-291`): đây là chỗ trả lớp NSPanel về lớp gốc trước khi huỷ cửa sổ để khỏi abort KVO. Mọi cửa sổ không phải `main` bị `Destroy` khi đóng đều đi qua đường này (`:265-276`). Nếu Hỏi AI dùng NSPanel mới thì phải dùng đúng đường đó, hoặc không bao giờ huỷ nó (xem mục 4 về ẩn thay vì đóng).

**Windows**

- **Không dùng nguyên `win_plan`.** `WS_EX_NOACTIVATE` làm cửa sổ không bao giờ trở thành cửa sổ foreground, nên ô nhập không nhận bàn phím. Hai hướng:
  1. Thêm `PanelKind::AskAi` với kế hoạch riêng: bỏ `NOACTIVATE`, giữ `TOOLWINDOW` (không hiện trên thanh tác vụ và Alt+Tab) và `TOPMOST`, `activate_on_show: true`.
  2. Giữ cờ `NOACTIVATE` lúc chạy, bỏ nó ngay trước khi hiện cửa sổ bằng phím, gắn lại khi ẩn. Phức tạp hơn, dễ lệch trạng thái. Không khuyến nghị.
- Windows chặn việc app tự giành foreground, trừ khi vừa nhận input. Một lần bấm phím toàn cục (`WM_HOTKEY`) thường cho phép gọi `SetForegroundWindow`. **Chưa xác minh trên Win 11** (cùng lý do `quick/mod.rs:441-442` còn ghi "CHUA DO"). Cần thử với cửa sổ foreground là app có quyền cao (chạy Administrator) vì khi đó UIPI có thể chặn.
- Trả focus khi ẩn (AC-72.1): trước khi hiện, lưu `GetForegroundWindow()` của app trước đó; khi ẩn thì `SetForegroundWindow(prev)` nếu cửa sổ đó còn tồn tại. Hiện **chưa có trong mã** (đã grep kết quả liên quan chỉ ở phụ đề và Quick, không có lưu foreground). **Chưa chạy.**
- Windows có thể tước `TOPMOST`: phụ đề đã có `reassert_panel` vì lý do này (`src-tauri/src/subtitle/mod.rs:154-198`, riêng `:191-193`). Hỏi AI cần gọi lại tương tự khi hiện và khi đổi màn hình hoặc DPI.

### 2.3 Câu trả lời mới không giành focus (AC-72.x)

Việc này nằm ở phía giao diện: khi có nội dung mới chỉ cuộn và cập nhật DOM, không gọi `focus()` trên ô nhập hoặc `window.setFocus`. Rust không nên gọi `set_focus` ngoài đường mở bằng phím. **Chưa kiểm** trong `AskAiWindow.svelte` (xem `src/ai/AskAiWindow.svelte:5-12`, mới đọc phần lấy `?session=`).

### 2.4 Việc cho architect

- Chốt `PanelKind::AskAi` hay làm module riêng như `quick/panel.rs`. Khuyến nghị: thêm `PanelKind::AskAi` vào `rlt-platform` để có kế hoạch cho cả hai hệ điều hành ở một chỗ, vì phụ đề đã có sẵn khung `plan`/`win_plan`/`reassert`.
- Chốt mức 26 làm hằng và cách thử.

## 3. Mục 2: đa màn hình và nhớ vị trí

### 3.1 Hiện trạng đã đọc

- Spec: cỡ mặc định 390x520, góc dưới phải, cách mép 16 px, kéo/đổi cỡ trong 320x360 đến 560x720, nhớ vị trí theo màn, rút màn thì kéo vào vùng nhìn thấy, mở ở màn có con trỏ (`spec-phim-tat-hoi-ai-noi.md:79-87`, AC-71.1 đến 71.9).
- `PositionBook` (`src-tauri/src/subtitle/positions.rs:9-71`) là sổ nhớ vị trí theo màn, nhưng **cố định** `DEFAULT_SIZE` 640x140 và `BOTTOM_MARGIN` 48 (cùng file), file `subtitle-positions.json`. Mặc định là giữa đáy (`crates/rlt-platform/src/panel_geometry.rs:122`, `default_rect`), không phải góc dưới phải.
- Hàm dùng chung có sẵn: `fit_into` (`crates/rlt-platform/src/panel_geometry.rs:96`), `Placement` (`:107`), `placement_of` (`:116`), `remembered_placement` (`:129-152`).
- Phụ đề lấy danh sách màn và rect hiện tại ở `src-tauri/src/subtitle/mod.rs:85-111` (toạ độ logic), lưu vị trí khi `Moved/Resized` (`:146-150`, `:203-212`), đặt lại vị trí ở `:317-329`.

### 3.2 Đề xuất

- Tổng quát hoá `PositionBook` theo **nhãn cửa sổ** (file `window-positions.json` hoặc thêm khoá `ask-ai`) thay vì copy một bản thứ hai. Mặc định, kích thước tối thiểu/tối đa và lề phải truyền vào như tham số. Giữ tương thích file cũ `subtitle-positions.json`, tránh làm mất vị trí phụ đề đã lưu của người dùng. Test có sẵn ở `positions.rs:89-147` là khuôn tốt cho test mới.
- Mặc định "góc dưới phải, cách mép 16" là hàm mới, không dùng `default_rect` (giữa đáy). Lưu ý vùng làm việc (work area) khác vùng màn hình: Dock/thanh tác vụ phải được trừ ra. **Chưa xác minh** `monitors()` ở `subtitle/mod.rs:85-111` trả vùng làm việc hay vùng đầy đủ, cần đọc thêm trước khi tái dùng.
- AC-71.7 (mở ở màn có con trỏ): cần lấy vị trí con trỏ rồi tìm màn tương ứng. Chưa có trong mã. Tauri có `cursor_position` và `available_monitors`, nhưng **tôi chưa đọc** API này trong phiên bản đang dùng (tauri 2.12.5 theo `Cargo.lock`).
- Đổi DPI giữa hai màn: toạ độ logic của phụ đề đã tránh được lỗi quy đổi (`subtitle/mod.rs:85-111`). Giữ nguyên quy ước toạ độ logic cho Hỏi AI. **Chưa chạy** thử kéo qua hai màn khác DPI.
- Rút màn (AC-71.x): khi cửa sổ nằm ở màn đã biến mất thì `remembered_placement` + `fit_into` phải kéo vào vùng nhìn thấy. Logic đã có (`panel_geometry.rs:129-152`), cần test với trường hợp màn thứ hai bị rút lúc cửa sổ đang ẩn.
- Cửa sổ đang ẩn thì không nhận sự kiện `Moved/Resized`. Vì vậy phải kiểm lại vị trí lúc **hiện**, không chỉ lúc khởi động.

## 4. Mục 3: ẩn/hiện không mất hội thoại

### 4.1 Hiện trạng đã đọc

- Spec: Esc ẩn và giữ bản nháp (`spec-phim-tat-hoi-ai-noi.md:91-100`).
- Vòng đời: mọi cửa sổ không phải `main` bị `Destroy` khi `CloseRequested` (`src-tauri/src/shell/lifecycle.rs:13-19`, và test liệt kê `ask-ai` là `Destroy` ở `:73`). Trong `src-tauri/src/shell/mod.rs:265-276` đúng như vậy, rồi gọi `restore_panel_class`.
- `subtitle_close` gọi `w.close()` tức là huỷ cửa sổ (`src-tauri/src/subtitle/mod.rs:244-249`). `subtitle_set_hidden` mới là hành vi ẩn (`:293-315`).
- Hội thoại Hỏi AI lưu ở kho `ai_*` phía Rust (lệnh `ai_list_messages`, `ai_ask`... trong `src-tauri/capabilities/ask-ai.json:12-22`), nên nội dung đã gửi nạp lại được dù webview bị huỷ.

### 4.2 Đề xuất

- **Không dùng `close()` cho Esc hoặc phím tắt.** Dùng `hide()` (Windows) và `orderOut` (macOS, qua đường `quick/panel.rs:91-94`). Cửa sổ tạo một lần ở khởi động (prewarm theo `quick/mod.rs:343-369`) và sống suốt phiên app.
- Vì sao không để huỷ rồi nạp lại: bản nháp ô nhập, vị trí cuộn, và trạng thái đang stream câu trả lời nằm ở webview, không ở kho `ai_*`. Huỷ webview làm mất chúng. (Bản nháp có nằm ở kho hay không: **chưa xác minh**.)
- Để `lifecycle.rs` khỏi `Destroy` cửa sổ này khi người dùng bấm nút đóng (nếu có nút), đổi `on_close_requested` cho `ask-ai` thành `HideWindow` như `main` (`lifecycle.rs:13-19`) và sửa test ở `:73`. Đây là thay đổi hành vi có test hiện có, cần cập nhật.
- Cái giá: prewarm thêm một WebView2 hoặc WKWebView thường trực. Phạm vi bộ nhớ **chưa đo**. Có hai lựa chọn: (a) prewarm lúc khởi động như Quick (nhanh khi bấm phím, tốn bộ nhớ ngay), (b) tạo lười lần đầu bấm phím rồi giữ lại (tiết kiệm, lần đầu trễ). Quy chuẩn spec ≤300 ms (`spec-phim-tat-hoi-ai-noi.md:38-42`, AC-69.2) nghiêng về (a) nhưng chưa đo thời gian tạo WebView lạnh. Đề xuất đo cả hai trước khi chốt.
- Webview ẩn có thể bị hệ điều hành làm chậm hoặc đóng băng timer (WKWebView, WebView2 có chế độ tiết kiệm). Dòng stream câu trả lời chạy khi cửa sổ đang ẩn sẽ không tiện hiển thị lại. **Chưa xác minh**, cần thử: bắt đầu hỏi, ẩn cửa sổ, đợi 30 giây, hiện lại, xem có mất đoạn nào không.
- Nếu đổi lớp NSPanel (như `RltQuickPanel`) thì khi huỷ cửa sổ phải đi qua `restore_panel_class` (`shell/mod.rs:279-291`). Nếu cửa sổ không bao giờ bị huỷ ngoài lúc thoát app thì rủi ro này nhỏ lại nhưng vẫn còn lúc thoát. `RunEvent::Exit` đang gọi `release_all` cho phím (`shell/mod.rs:365-373`), cần đảm bảo thứ tự với huỷ cửa sổ. **Chưa chạy.**

## 5. Mục 4: chiếm phím toàn cục macOS và Windows

### 5.1 Kiến trúc đã đọc

- Hành động: 6 trong `ShortcutAction` (`src-tauri/src/shell/shortcuts.rs:15-24`), `ALL: [ShortcutAction; 6]` (`:44-51`). Phím mặc định ở `:76-85`.
- Trait `ShortcutBackend` chỉ có `register` và `unregister` (`:111-114`). **Không có "tạm ngưng tất cả"** (cần cho AC-70.1).
- Thứ tự `rebind`: đăng ký phím mới trước, gỡ phím cũ sau (`:300-323`). Đăng ký thất bại thì không lưu (khớp AC-70.5).
- `register_all` trả lỗi từng phím, `setup` báo bằng `notice` (`src-tauri/src/shell/mod.rs:311-316`).
- Plugin gọi `RegisterEventHotKey` / `RegisterHotKey` trên **luồng chính** và chờ kết quả (`tauri-plugin-global-shortcut-2.4.1/src/lib.rs:111-122`, macro `run_main_thread`).

### 5.2 macOS

**Sự thật đọc được từ mã thư viện** (`global-hotkey-0.8.0/src/platform_impl/macos/mod.rs`):

- Đăng ký dùng Carbon `RegisterEventHotKey` (`:98-133`).
- Chỉ trả lỗi `FailedToRegister` khi `result != noErr` (`:125-130`).
- Lỗi `AlreadyRegistered` chỉ có trong nhánh **phím đa phương tiện** (`:143-145`).
- Nghĩa là: nếu app khác đã giữ cùng tổ hợp phím, việc Carbon trả `noErr` hay mã lỗi là **chưa đo**. Điều tra nội bộ cũng ghi vậy: "macOS Carbon có thể không báo, rủi ro S9, chưa đo" (`projects/rlt-fix-shortcuts/docs/phim-tat-dieu-tra.md:28`) và ghi chú tại chỗ trong mã (`src-tauri/src/shell/shortcuts.rs:3-8`).
- Hệ quả ghi nhận: Carbon cho phép nhiều app cùng đăng ký một tổ hợp ở những tình huống nhất định, khi đó chỉ một app nhận sự kiện (thường là app đăng ký sau cùng hoặc tuỳ thứ tự xử lý). **Phần "thường là" này là kiến thức nền, tôi chưa kiểm trong mã hay trên máy**, cần đo.

**Cách PHÁT HIỆN (đề xuất, đều chưa chạy):**

1. **Phát hiện chủ động bằng xác nhận nhận phím** (khuyến nghị chính): sau khi đăng ký phím, giao diện hiển thị trạng thái "Đã đăng ký, chưa xác nhận". Lần đầu `on_shortcut` thật sự nhận `Pressed` cho phím đó (`src-tauri/src/shell/mod.rs:43-46`) thì đánh dấu "Đã xác nhận". Nút "Thử phím" (nằm ở AC-70.2 trong spec) yêu cầu người dùng bấm tổ hợp rồi thông báo kết quả bằng đúng thông điệp thật. Không nhận được phím trong N giây thì nói "Phím có thể đang bị app khác giữ", không nói "đã bị chiếm" chắc chắn.
2. **Phát hiện bằng thử hai tiến trình lúc phát triển**: một script thử đăng ký cùng tổ hợp từ hai tiến trình trên macOS thật để đo Carbon trả gì. Đây là thử nghiệm cần chủ hoặc người dùng macOS chạy. **Chưa chạy.** Đây chính là spike S9 đã được ghi nhận nhưng chưa đo.
3. **Phát hiện tương đối**: dùng `CGEventTap` hoặc `IOHIDManager` để biết phím có xuất hiện toàn hệ thống hay không đòi hỏi quyền Input Monitoring/Accessibility. **Không khuyến nghị** vì thêm một quyền nhạy cảm chỉ để biết điều này, trái nguyên tắc quyền tối thiểu. Ghi nhận để architect biết đã cân nhắc.

**Cách GIẢM THIỂU:**

- Chọn mặc định ít xung đột (mục 8 bên dưới).
- Luôn cho đổi phím dễ dàng và hiển thị phím hiện hành. Tab Phím tắt hiện chỉ biết 4 trong 6 hành động (`phim-tat-dieu-tra.md:7`), cần sửa.
- Trạng thái trung thực: macOS hiển thị "Đã đăng ký" chứ không "Sẵn sàng" cho đến khi có xác nhận ở trên.
- Một số tổ hợp hệ điều hành có thể nuốt trước (ví dụ phím Mission Control, Spotlight, phím gõ tiếng Việt, hoặc app như Raycast, Alfred). Khi đó người dùng thấy "đăng ký thành công" nhưng bấm không có gì xảy ra: đây đúng là kịch bản Carbon không báo lỗi, và trạng thái "chưa xác nhận" là lớp bảo vệ.

### 5.3 Windows

- `RegisterHotKey` báo lỗi rõ ràng: `ERROR_HOTKEY_ALREADY_REGISTERED` thành `AlreadyRegistered` (`global-hotkey-0.8.0/src/platform_impl/windows/mod.rs:95-111`). Đây là lợi thế: có thể báo thẳng "phím đang bị app khác dùng" (khớp `phim-tat-dieu-tra.md:28`).
- `MOD_NOREPEAT` bật (`windows/mod.rs:78`): hệ điều hành đã chống lặp khi giữ phím. Spec vẫn đòi chống lặp 400 ms ở tầng ứng dụng (AC-69.3), cần giữ như lớp thứ hai vì có thể nhấn nhanh liên tiếp.
- Cửa sổ nhận `WM_HOTKEY` là cửa sổ ẩn `WS_EX_NOACTIVATE | TRANSPARENT | LAYERED | TOOLWINDOW` (`windows/mod.rs:47-56`) và có thread poll `GetAsyncKeyState` mỗi 50 ms (`:152-171`). **Chưa xác minh** thread này dùng cho việc gì ở đây (có vẻ để phát sự kiện nhả phím). Cần đọc kỹ hơn nếu muốn dùng trạng thái `Released`.
- Hạn chế ở mức hệ điều hành: phím có Win, Alt+Tab, Ctrl+Alt+Del không đăng ký được hoặc không nên. Spec đã có danh sách cấm cứng (`spec-phim-tat-hoi-ai-noi.md:48-53`).
- **AltGr trên bàn phím pt-PT**: AltGr được Windows xử lý như Ctrl+Alt. Tổ hợp `Ctrl+Alt+O` và `Ctrl+Alt+T` có thể trùng ký tự gõ được qua AltGr trên một số bố cục. Spec đã có cảnh báo mềm (`spec-phim-tat-hoi-ai-noi.md:53`, và điều tra `phim-tat-dieu-tra.md:88`). Đây là rủi ro thật vì thị trường mục tiêu là Bồ Đào Nha. **Chưa thử** trên bàn phím pt-PT.

### 5.4 Tạm ngưng khi ghi phím (AC-70.1)

- Cần thêm `suspend_all` / `resume_all` vào `ShortcutBackend` (`shortcuts.rs:111-114`). Plugin có `unregister_all` (`tauri-plugin-global-shortcut-2.4.1/src/lib.rs:260`), nhưng nó gỡ cả phím `Esc` của lớp chọn vùng (`src-tauri/src/capture/overlay.rs:11`, `EscScope` ở `capture/mod.rs:60-69`). Vì vậy **không dùng `unregister_all` mù**: chỉ gỡ các phím do `Shortcuts` quản lý.
- Phải đảm bảo `resume` luôn chạy: khi người dùng bấm Esc, đóng cửa sổ Cài đặt, hoặc app lỗi giữa chừng. Dùng kiểu "guard" (Drop) ở Rust, cộng thêm hạn chờ phía giao diện (ví dụ tự resume sau 30 giây không có hoạt động). Nếu app chết trong lúc đang tạm ngưng thì hệ điều hành tự gỡ đăng ký khi tiến trình thoát (đúng với `RegisterHotKey` và Carbon theo hành vi chuẩn của hệ điều hành, **chưa kiểm**).
- Gỡ rồi đăng ký lại cũng có thể thất bại nếu app khác chiếm trong lúc đó. Cần xử lý như `rebind` lỗi: báo trạng thái, không âm thầm bỏ phím.

### 5.5 Chống lặp và an toàn khi bấm liên tục

- Chỉ xử lý `ShortcutState::Pressed` (`src-tauri/src/shell/mod.rs:43-46`). Đúng. Giữ nguyên.
- Mọi xử lý nặng (mở cửa sổ, tạo webview) không được chạy trong callback phím. Chuyển sang luồng chính bằng `run_on_main_thread` hoặc phát sự kiện. Việc tạo cửa sổ trên Windows trong callback đã gây deadlock ở một số app Tauri nếu làm đồng bộ. **Đây là kinh nghiệm chung, chưa kiểm trong repo này.** Prewarm (mục 4) tránh được rủi ro này.

## 6. Mục 5: nối `record_toggle` và toast `shell://notice`

### 6.1 Hiện trạng đã đọc

- `record_toggle` chỉ làm `EmitToMain`, tức là phát `shell://shortcut` tới cửa sổ `main` (`src-tauri/src/shell/mod.rs:80-82`). **Không có `listen("shell://shortcut")` ở bất kỳ đâu trong `src`** (`phim-tat-dieu-tra.md:44`). Chủ chưa quyết "nối hay bỏ" (`:55-56`).
- `shell://notice` được phát từ Rust (`shell/mod.rs:119-122`, `quick/mod.rs:449`) nhưng giao diện không nghe (`phim-tat-dieu-tra.md:29`). Khoá i18n `shell.shortcut.err.capture` và `shell.shortcut.err.subtitle` chưa có trong locales (`:56`).
- Phím Hỏi AI hiện đi qua `show_main` rồi phát `shell://deeplink` và `shell://shortcut` (`shell/mod.rs:61-65`). `App.svelte` bắt `deeplink` với `action === "ask_ai"` và gọi `openAskPopup` (`src/App.svelte:32`). Sau Q1 (thay hẳn popup), đường này phải bị thay: phím Hỏi AI phải mở cửa sổ nổi bằng Rust, không còn đi qua `main`.
- Store phiên ghi **toàn cục** đã có: `src/lib/rec.svelte.ts:10` (`rec`), `setState`, `onEvent`, `openChannel`, `sync` (`:30`, `:50`, `:83`, `:93`). Nhưng hàm bắt đầu/dừng ghi **nằm trong `Record.svelte`**, không nằm trong store: `start()` (`src/screens/Record.svelte:105-109`) kiểm `hasKey` và `consent` là biến cục bộ của component (`:24-25`), `begin()` (`:90-103`) dùng `app.dst`, `app.src`, `mode` và `prefsSet`, còn `stop` là `act(api.sessionStop)` (`:133`) và `toggle()` ở `:148`.
- `app.dst`, `app.src`, `app.sysOn`, `app.micOn` được nạp từ prefs khi `Record.svelte` mount (`:73-86`), nghĩa là nếu chưa từng mở màn Ghi thì chúng chưa có giá trị đã nạp.

### 6.2 Đề xuất nối `record_toggle`

- Gỡ logic khởi động/dừng ra khỏi `Record.svelte` thành một hàm dùng chung (ví dụ `rec.svelte.ts` hoặc `lib/record-actions.ts`): đọc prefs (`api.prefsGet`), kiểm khoá API và đồng ý (`api.hasApiKey`, `api.consentGet`), tính `mode`, gọi `api.sessionStart`. `Record.svelte` và phím tắt cùng gọi hàm này.
- Lắng nghe `shell://shortcut` ở `src/App.svelte` (luôn mount, cạnh `shell://deeplink` ở `:32`), không ở `Record.svelte`: màn Ghi có thể không mount lúc bấm phím.
- Trường hợp không bắt đầu được qua phím (thiếu khoá API, chưa đồng ý, thiếu quyền ghi âm): không mở hộp thoại trong cửa sổ bị ẩn. Hiện toast qua `shell://notice` và, nếu cần, hiện cửa sổ chính (`show_main`, `shell/mod.rs:129-135`). Đây là quyết định sản phẩm, cần chủ hoặc architect chốt.
- Phản hồi trạng thái: `rec.state` đã đồng bộ với backend (`shellSetRecording` ở `rec.svelte.ts:30-37`). Toast "Đã bắt đầu ghi" hoặc "Đã dừng" nên dựa vào kết quả thật của `sessionStart`/`sessionStop`, không dựa vào việc đã bấm phím.
- Cần có test tự động cho `run_action` (hiện chưa có, `phim-tat-dieu-tra.md:47`).

### 6.3 Đề xuất nối `shell://notice`

- Thêm một bộ nghe toast ở `App.svelte` và thêm khoá i18n còn thiếu (`phim-tat-dieu-tra.md:56`) cho cả pt-PT và en.
- **Vấn đề đặc thù Hỏi AI nổi:** `notice()` chỉ gửi tới cửa sổ `main` (`shell/mod.rs:119-122`). Nếu cửa sổ chính đang ẩn trong khay, người dùng bấm phím thì không thấy gì. Cần quyết: (a) phát tới cả cửa sổ đang nhìn thấy, hoặc (b) dùng thông báo hệ điều hành cho lỗi quan trọng (kết quả đăng ký phím lỗi lúc khởi động, AC-70.10). Cửa sổ `ask-ai` đã có `core:event:allow-listen` (`src-tauri/capabilities/ask-ai.json:10-11`) nên nghe được sự kiện nếu phát tới nó.
- AC-69.6 (spec): chưa cấu hình (thiếu khoá) thì hiện thẻ trong cửa sổ Hỏi AI, không toast.
- Tránh toast lặp khi người dùng bấm phím nhiều lần (chống lặp 400 ms đã nêu).

## 7. Mục 6: quyền capabilities tối thiểu, giữ D-4 là 7 lệnh tài liệu

### 7.1 Hiện trạng đã đọc

- `src-tauri/capabilities/ask-ai.json`: windows `["ask-ai"]` (`:6-8`), `core:event:allow-listen` và `allow-unlisten` (`:10-11`), các lệnh chat (`:12-22`: get-settings, accept-consent, list-conversations, list-messages, ask, retry, cancel, summary-plan, summarize, clear-history, delete-conversation), đúng 7 lệnh tài liệu (`:23-29`: doc-import, doc-list, doc-list-attached, doc-attach, doc-detach, doc-preview, doc-accept-consent). **Không có** quyền `core:window:*` nào, và chưa có `ask_target`.
- D-4 ghi ở `projects/recorder-live-translate-v3/docs/adr-ask-ai-documents.md:32` và `:281`. Chủ duyệt D-4 ở `projects/recorder-live-translate/docs/status.md:1316`: cửa sổ Hỏi AI chỉ gọi 7 lệnh tài liệu; `ai_doc_delete`, `revoke_consent`, `stats` (10 lệnh `ai_doc_*` ở `build.rs:54-63`) chỉ dành cho `main`.
- D-4 nói về lệnh TÀI LIỆU. Các lệnh chat đã nằm sẵn trong capability.
- Spec AC-73.5: cửa sổ `ask-ai` chỉ giữ quyền hiện có và lệnh mới duy nhất là `ask_target()` chỉ đọc, kèm test capabilities (`spec-phim-tat-hoi-ai-noi.md:104-109`).
- Test capabilities đối chiếu 5 file capability với `APP_COMMANDS` trong `build.rs` (`src-tauri/src/shell/mod.rs:552`), ánh xạ nhãn cửa sổ ở `:563`, cấm cửa sổ phụ có quyền `shell-`, `shortcut`, `autostart`, `quit`, `api-key`, `core-version`, `plugin:` (`:573-587`). `main` được gọi lệnh chat (`:598-606`).
- Kéo cửa sổ không viền: overlay dùng `core:window:allow-start-dragging` (`src-tauri/capabilities/overlay.json:10`).

### 7.2 Đề xuất

| Nhu cầu | Cách làm đề xuất | Quyền cần thêm cho `ask-ai` |
|---|---|---|
| Biết session đang hỏi | Lệnh `ask_target()` chỉ đọc (spec AC-73.5). Hiện giao diện cũ tự chọn bằng `pickAskTarget` ở `src/lib/app.svelte.ts:41-49`, còn `AskAiWindow.svelte:5-12` đang đọc `?session=` | một lệnh `ask_target` (chỉ đọc) |
| Ẩn cửa sổ bằng Esc hoặc nút | Chặn phím Esc ở Rust (phím toàn cục có phạm vi, như `EscScope`) hoặc lệnh hẹp `ask_hide` | tốt nhất là **không thêm gì** nếu Esc xử lý ở Rust. Nếu giao diện phải gọi thì thêm một lệnh `ask_hide` hẹp, KHÔNG dùng `core:window:allow-hide` |
| Kéo cửa sổ bằng thanh tiêu đề | Thanh tiêu đề tự vẽ cần `core:window:allow-start-dragging` như `overlay.json:10`. Cách `data-tauri-drag-region` có cần quyền này hay không **chưa xác minh** | `core:window:allow-start-dragging` (tiền lệ có sẵn) |
| Đặt vị trí, đổi cỡ, nhớ vị trí | Làm ở Rust, sự kiện `Moved/Resized` như phụ đề (`subtitle/mod.rs:146-150`) | không |
| Hiện cửa sổ bằng phím | Rust | không |
| Nhận `shell://notice`, `shell://shortcuts-changed` | `listen` | đã có (`ask-ai.json:10-11`) |

- **Trung thực về D-4:** nếu thêm `ask_target`, `ask_hide` hoặc quyền kéo cửa sổ thì danh sách quyền của `ask-ai` vượt ra ngoài "7 lệnh tài liệu và lệnh chat hiện có". Các lệnh này không phải lệnh tài liệu nên **về chữ nghĩa D-4 không bị phá**, nhưng ý định của D-4 (cửa sổ phụ bị giới hạn chặt) cần được architect hoặc chủ xác nhận lại bằng văn bản. Ghi vào ADR.
- Cập nhật test: lệnh mới phải có trong `APP_COMMANDS` của `build.rs` (cấu trúc ở `build.rs:54-63`, **chưa đọc ngoài đoạn này**), và `src-tauri/src/shell/mod.rs:552`, `:563` đã có `ask-ai`. Thêm test khẳng định `ask-ai` KHÔNG có `ai_doc_delete`, `ai_doc_revoke_consent`, `ai_doc_stats` và KHÔNG có `core:window:allow-set-position|allow-hide|allow-close|allow-destroy`.
- Cửa sổ không bao giờ được gọi `shell_*`, `shortcut_*` (cấm ở `shell/mod.rs:573-587`). Giữ test này.
- `content_protected`: spec đặt mặc định BẬT (`spec-phim-tat-hoi-ai-noi.md:91-100`). Khác Quick: `quick/panel.rs:70-76` đặt `setSharingType(None)` luôn luôn, không có công tắc. Cần thêm cấu hình cho Hỏi AI và test.

## 8. Mục 7: họ phím ít xung đột cho hành động mới

### 8.1 Đã đọc

- Phím mặc định 4 hành động cũ ở `shortcuts.rs:76-85`. Spec giữ 4 phím này (Q2).
- Hành động mới theo spec: `main_toggle` ⌘⌥O / Ctrl+Alt+O (P1), `screenshot_translate` ⌘⌥T / Ctrl+Alt+T (P1), `ask_ai_selection` chưa gán (P2, hoãn theo Q3) (`spec-phim-tat-hoi-ai-noi.md:25-35`).
- Quy tắc hợp lệ và danh sách cấm cứng ở `:48-53`.
- `canonical_with` chỉ đòi ≥1 phím bổ trợ (`shortcuts.rs:159`), trong khi spec đòi ≥2 (AC-70.3). Phải siết, nếu không cho phép tổ hợp một phím bổ trợ, kể cả chỉ Shift hoặc chỉ Alt, đúng lỗ hổng spec nêu ở `:14`.

### 8.2 Ý kiến cố vấn

- **Họ `Ctrl+Alt+<chữ>` trên Windows có rủi ro AltGr** (mục 5.3): ở nhiều bố cục (kể cả pt-PT, theo cảnh báo trong spec), `Ctrl+Alt` được hệ điều hành xem như AltGr và có thể gõ ký tự. Với chữ `O` và `T` thì ít có ký tự gán sẵn, nhưng **chưa kiểm** trên pt-PT thật.
- **Họ `Ctrl+Shift+<F-key>`** thường ít va chạm hơn với app gõ chữ và không dính AltGr, nhưng nhiều app dev đã dùng F-key. Đề xuất cho architect cân nhắc làm họ thứ hai để người dùng chọn.
- **Họ `⌘⌥<chữ>` trên macOS** ít bị hệ điều hành chiếm hơn `⌘<chữ>` hay `⌘⇧<chữ>`. Nhưng một số app (Raycast, Alfred, trình quản lý cửa sổ) dùng `⌥⌘` rất nhiều. **Chưa đo.**
- Tránh: `Alt+Space` (menu hệ thống cửa sổ Windows, và launcher thông dụng trên macOS), `Ctrl+Space`/`⌃Space` (chuyển bộ gõ), mọi tổ hợp có `Win`/`Cmd+Tab`, `Cmd+Space`, `Cmd+Shift+3/4/5` (chụp màn hình macOS). Một số nằm trong danh sách cấm cứng của spec (`:52`), kiểm lại cho khớp.
- Phím cho `ask_ai_selection` (P2, hoãn): **không gán sẵn** là đúng. Gán mặc định khi chưa có phản hồi dùng thật chỉ làm tăng xung đột.
- Nguyên tắc chung nên ghi vào ADR: mỗi nền tảng có bảng mặc định riêng (không ép chung "Ctrl hay Cmd"), và `CommandOrControl` đã tự phân giải theo nền tảng (`shortcuts.rs:134-136`).
- Nhãn trong giao diện ⌘1/⌘2/⌘, chưa có handler (`src/App.svelte:20-21` và `phim-tat-dieu-tra.md:30`). Nếu giữ nhãn mà không làm phím tắt trong app thì đó là "hứa mà không làm". Cần quyết định: nối hoặc bỏ nhãn.

## 9. Mục 8: checklist cho ADR

Architect nên trả lời rõ từng mục khi viết ADR-22 (spec đánh dấu ADR-19 phương án B bị thay thế, `spec-phim-tat-hoi-ai-noi.md:115-121`):

**Cửa sổ**
- [ ] Cửa sổ `ask-ai` tạo ở đâu, khi nào (prewarm lúc khởi động hay tạo lười), ai giữ tham chiếu.
- [ ] Hành vi `close`: `Destroy` (hiện tại, `lifecycle.rs:13-19`) hay `HideWindow`. Cập nhật test `lifecycle.rs:73`.
- [ ] `PanelKind::AskAi` hay module riêng. Kế hoạch riêng cho Windows (bỏ `NOACTIVATE`).
- [ ] Mức cửa sổ 26: hằng ở `rlt-platform`, cách thử trên Space toàn màn hình.
- [ ] Cách trả focus về app trước (macOS: tự nhiên nhờ panel không kích hoạt; Windows: lưu HWND).
- [ ] Hành vi khi chia sẻ màn hình, chụp vùng: ẩn khi chụp (AC-72.8), `content_protected` mặc định BẬT.
- [ ] Hành vi trên Space toàn màn hình và nhiều Space (macOS), nhiều desktop ảo (Windows).

**Vị trí**
- [ ] Tổng quát hoá `PositionBook` theo nhãn cửa sổ, giữ tương thích file cũ.
- [ ] Mặc định góc dưới phải cách mép 16, kẹp 320x360 đến 560x720.
- [ ] Mở ở màn có con trỏ, rút màn thì kéo vào.

**Phím tắt**
- [ ] Siết `canonical_with` theo AC-70.3 (≥2 phím bổ trợ) và bù thế nào với cấu hình cũ đã lưu.
- [ ] `suspend_all`/`resume_all` trong `ShortcutBackend`, không dùng `unregister_all` làm rơi phím `Esc` của chụp vùng.
- [ ] Trạng thái phím trung thực trên macOS ("đã đăng ký, chưa xác nhận"). Quyết định có làm nút "Thử phím" ở v1 hay không.
- [ ] Chọn họ phím mặc định, chính sách AltGr cho pt-PT.
- [ ] Sự kiện `shell://shortcuts-changed` (AC-70.9) nằm ở đâu và ai nghe.

**Nối giao diện**
- [ ] Hàm khởi động/dừng ghi chuyển ra store dùng chung; nghe `shell://shortcut` ở `App.svelte`.
- [ ] Chủ quyết nối hay bỏ `record_toggle` (`phim-tat-dieu-tra.md:55`).
- [ ] Bộ nghe `shell://notice` và nơi hiện toast khi cửa sổ chính đang ẩn.
- [ ] Khoá i18n còn thiếu cho pt-PT và en.
- [ ] Đường `ask_ai` cũ qua `shell://deeplink` (`shell/mod.rs:61-65`, `src/App.svelte:32`) bị gỡ hay giữ cho deeplink `rlt://ask-ai`.

**Quyền**
- [ ] Danh sách quyền cuối của `ask-ai` (mục 7). Xác nhận lại D-4 bằng văn bản.
- [ ] Test capabilities: thêm lệnh vào `APP_COMMANDS`, thêm test "không có" cho lệnh nguy hiểm.

**Kiểm thử** (mục 10 liệt kê rủi ro)
- [ ] Test tự động cho `run_action` (hiện chưa có).
- [ ] Danh sách thử tay trên macOS và Windows do chủ chạy (mục 11).

## 10. Mục 9: rủi ro

| # | Rủi ro | Mức | Vì sao | Giảm thiểu |
|---|---|---|---|---|
| R1 | Ô nhập không nhận phím trên Windows | Cao | `win_plan` ép `NOACTIVATE` (`crates/rlt-platform/src/panel.rs:115-124`) | Kế hoạch riêng cho Hỏi AI, thử trên Win 11 |
| R2 | Windows từ chối `SetForegroundWindow` | Trung bình | Quy tắc foreground của hệ điều hành. `quick/mod.rs:441-442` cũng "CHUA DO" | Thử, có phương án dự phòng. App chạy quyền cao chặn UIPI: chưa xác minh |
| R3 | macOS không báo khi app khác giữ phím | Cao | Carbon, `macos/mod.rs:125-130` | Trạng thái "chưa xác nhận", nút Thử phím, đo thật (spike S9) |
| R4 | Mất TOPMOST trên Windows | Trung bình | Phụ đề đã có `reassert_panel` (`subtitle/mod.rs:191-193`) | Gọi lại khi hiện và khi đổi màn hình |
| R5 | Mức 26 không đủ nổi trên Space toàn màn hình | Trung bình | Chưa có hằng 26, hành vi Space chưa đo (`quick/panel.rs:1-4`) | Thử với app toàn màn hình |
| R6 | Abort KVO khi huỷ NSPanel | Cao nếu huỷ | `restore_panel_class` (`shell/mod.rs:279-291`) | Không huỷ cửa sổ, hoặc luôn đi qua đường khôi phục lớp |
| R7 | Bộ nhớ tăng do prewarm thêm một webview | Trung bình | Chưa đo | Đo, có chế độ tạo lười, ngân sách bộ nhớ trong CI |
| R8 | Webview ẩn bị hệ điều hành làm chậm, mất đoạn stream | Trung bình | Chưa xác minh | Đọc lại từ kho `ai_*` khi hiện |
| R9 | Đổi DPI/rút màn làm cửa sổ ra ngoài vùng nhìn | Trung bình | Khuôn đã có (`panel_geometry.rs:96-152`) | Kiểm lại vị trí lúc hiện, test rút màn |
| R10 | AltGr trên bàn phím pt-PT nuốt `Ctrl+Alt+<chữ>` | Trung bình | Cảnh báo ở spec `:53` | Cảnh báo mềm, họ phím thay thế |
| R11 | Kẹt phím nếu app chết khi đang tạm ngưng | Thấp | `suspend_all` chưa có | Guard Drop, hệ điều hành tự dọn khi tiến trình thoát (chưa kiểm) |
| R12 | `record_toggle` bắt đầu ghi mà thiếu khoá/đồng ý, im lặng thất bại | Trung bình | Logic nằm trong `Record.svelte:105-109` | Đưa ra store, toast lỗi |
| R13 | Toast không tới được vì cửa sổ chính ẩn | Trung bình | `notice` chỉ gửi `main` (`shell/mod.rs:119-122`) | Phát tới cửa sổ đang nhìn thấy hoặc thông báo hệ điều hành |
| R14 | Cấu hình phím cũ đã lưu trái với luật mới (siết ≥2 phím bổ trợ) | Thấp | `shortcuts.rs:159` | Khi nạp, phím không hợp lệ về mặc định kèm cảnh báo (đã có cơ chế cho trùng, `:235-255`) |
| R15 | Cửa sổ Hỏi AI bị lộ trong ảnh chụp vùng hoặc chia sẻ màn hình | Trung bình | AC-72.8 | macOS: `own_window_numbers` đã loại cửa sổ app khỏi SCK (`capture/mod.rs:267-290`, `sck.rs:57-58`), cửa sổ mới tự được loại nếu nằm trong `webview_windows()`. Windows: `WDA_EXCLUDEFROMCAPTURE`. Cả hai **chưa chạy**. Ẩn tạm khi chụp là lớp bảo đảm thứ hai |
| R16 | Thêm quyền ngoài D-4 mà không ai duyệt | Trung bình | Mục 7 | Ghi vào ADR và test |

### Lệch tài liệu và mã đã thấy trong lúc đọc (báo để architect biết, không sửa)

- `canonical_with` (`shortcuts.rs:159`) lệch với AC-70.3 (≥2 phím bổ trợ).
- `register_all` còn chuỗi `expect` ghi "du 4 hanh dong" trong khi có 6 hành động (`shortcuts.rs:261`).
- Bảng `hotkeys` trong `schema-v3.sql` lệch so với `shortcuts.json` (ghi nhận từ đọc trước đó, **chưa đọc lại** trong phiên này).
- Mức cửa sổ 26 của spec chưa có hằng số trong `rlt-platform`.
- Nhãn ⌘1/⌘2/⌘, chưa có handler.

## 11. Danh sách thử tay đề xuất cho chủ (tất cả CHƯA CHẠY)

**macOS**
1. Đăng ký cùng một tổ hợp phím từ Recorder và từ app thứ hai (Raycast hoặc một script nhỏ). Quan sát: Recorder có nhận lỗi không? Phím gửi tới app nào? (đo S9).
2. Hiện Hỏi AI khi app khác đang gõ chữ: ô nhập có nhận phím không, app cũ có mất trạng thái hoạt động không?
3. Hiện Hỏi AI trên Space toàn màn hình (Safari, Keynote), với phụ đề bật: mức 26 có nằm trên không?
4. Ẩn rồi hiện sau 30 giây khi đang stream câu trả lời.
5. Kéo sang màn thứ hai, rút màn, mở lại.

**Windows**
1. Hiện Hỏi AI từ phím khi foreground là Notepad: gõ ngay có vào ô nhập không? Lặp lại khi foreground là app chạy Administrator.
2. Ẩn bằng Esc: focus trả về Notepad không?
3. Bàn phím pt-PT: `Ctrl+Alt+O` và `Ctrl+Alt+T` có ra ký tự không?
4. Bật phụ đề rồi mở app toàn màn hình, kiểm TOPMOST của Hỏi AI.
5. Hai màn khác DPI: kéo qua lại, ẩn/hiện.
6. Chia sẻ màn hình (Teams/Zoom): Hỏi AI có lộ không khi `content_protected` BẬT/TẮT?

## 12. Phần việc của ai

- **Solution-architect**: quyết ADR cuối theo checklist mục 9, chốt `PanelKind::AskAi`, mức 26, danh sách quyền `ask-ai`.
- **Chủ**: quyết "nối hay bỏ `record_toggle`" (`phim-tat-dieu-tra.md:55`), xác nhận tinh thần D-4 khi thêm lệnh, thử tay theo mục 11 trên macOS và Windows.
- **Ghi chú này**: chỉ cố vấn từ đọc mã. Không sửa mã, không sửa file đầu vào.
