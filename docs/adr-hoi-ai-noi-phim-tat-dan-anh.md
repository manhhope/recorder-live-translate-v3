---
type: adr
status: draft (chờ Cổng 1)
created: 2026-12-05
author: solution-architect
job: t_b43049ae9209
inputs: projects/recorder-live-translate/docs/spec-phim-tat-hoi-ai-noi.md (US-69..73), projects/recorder-live-translate/docs/spec-hoi-ai-dan-anh.md (US-74..79), projects/recorder-live-translate-v3/docs/desktop-hoi-ai-noi-ghi-chu.md, projects/rlt-integration-r1/docs/phim-tat-dieu-tra.md
code: projects/rlt-integration-r1 (HEAD f7d38ff, worktree đã mở bằng lệnh đọc, không sửa)
mockup: CHƯA CÓ (ui-designer vẽ sau Cổng 1); sơ đồ Figma chưa vẽ vì việc này chỉ viết ADR
---

# ADR-22: Hỏi AI nổi thay popup, phím tắt mở rộng, và dán ảnh vào Hỏi AI

Phạm vi: CHỈ thiết kế. Không code, không chạy lệnh nào ngoài đọc mã. Mọi khẳng định về mã hiện có kèm `file:dòng` đã mở thật trong worktree `projects/rlt-integration-r1` (đường dẫn dưới đây tính từ gốc worktree). Chỗ chưa mở được ghi "chưa xác minh".

Nhãn bằng chứng: [ĐỌC MÃ] đã mở và thấy; [SUY LUẬN] rút ra từ mã đã đọc; [CHƯA KIỂM] cần chạy trên máy thật (macOS, Windows), chưa ai chạy; [GIẢ ĐỊNH] lấy từ spec, chưa xác nhận; [CHỐT] chủ đã quyết (theo spec). Chủ chưa duyệt ADR này: mọi quyết định bên dưới đang ở trạng thái "đề xuất" cho tới Cổng 1.

Số ADR: ADR-21 là số lớn nhất trong `projects/recorder-live-translate-v3/docs/` (`adr-ask-ai-documents.md`); `adr-popup-ask-ai-speaker-labels.md` mang ADR-19 và ADR-20. Lưu ý trùng số: thư mục `projects/recorder-live-translate/docs/adr/` có một `ADR-19-hoi-ai-ket-hop-wiki-brain.md` khác nghĩa. Trong ADR này, "ADR-19 phương án B" luôn là ADR-19 của file popup (v3), và "D-4" luôn là D-4 của ADR-21.

ADR này đánh dấu: ADR-19 (v3) phương án B (popup ở góc cửa sổ chính) BỊ THAY THẾ bởi phương án A (cửa sổ riêng), đúng yêu cầu ở `spec-phim-tat-hoi-ai-noi.md` mục 4.

## Mục lục

0. Tóm tắt quyết định
1. Hiện trạng đã đọc (có file:dòng)
2. Phần 1: Cửa sổ Hỏi AI nổi (QĐ-1, QĐ-2)
3. Phần 2: Phím tắt (QĐ-3, QĐ-4, QĐ-5)
4. Phần 3: Dán ảnh (QĐ-6, QĐ-7, QĐ-8, QĐ-9)
5. Bảng lệnh mới và quyền tối thiểu (QĐ-10)
6. Phần 4: Việc cho db-designer và danh sách spike
7. Bảng đối chiếu tên field, lệnh với hai spec
8. Điểm cần db-designer / ui-designer / developer tuân thủ
9. Vấn đề với spec và câu hỏi còn mở
10. Hạn chế của lần viết này

## 0. Tóm tắt quyết định

| Mã | Quyết định | Phương án đã loại (đánh đổi) | Bằng chứng |
|---|---|---|---|
| QĐ-1 | Một cửa sổ Tauri nhãn `ask-ai`, tạo ẩn sẵn lúc khởi động (như `quick::prewarm`), ẩn thay vì huỷ, panel mới `PanelKind::AskAi` (macOS: NSPanel không kích hoạt nhưng là key window; Windows: bỏ cờ `WS_EX_NOACTIVATE`, kích hoạt khi hiện), mức cửa sổ 26 | Tạo lười lúc bấm (chậm, khó đạt ≤300 ms); giữ `WS_EX_NOACTIVATE` trên Windows (không gõ được chữ) | [ĐỌC MÃ] + [CHƯA KIỂM] |
| QĐ-2 | Thay hẳn popup: xoá `AskBubble` (nút nổi, popup, viên thuốc thu nhỏ) khỏi cửa sổ chính; phím/tray/nút tròn/deeplink đều đi qua MỘT hàm Rust mở cửa sổ `ask-ai`, không còn chuyển tiếp qua cửa sổ chính; không giữ popup làm đường dự phòng | Giữ popup làm dự phòng (hai giao diện cùng làm một việc) | [ĐỌC MÃ] |
| QĐ-3 | Giữ bốn phím cũ (⌘/Ctrl+Shift+T, I, A, S); thêm 2 hành động `main_toggle`, `screenshot_translate` theo họ ⌘⌥/Ctrl+Alt (đã có `L`, `R`); chưa thêm `ask_ai_selection` (hoãn, Q3); lưu trong `shortcuts.json` kèm phiên bản, KHÔNG dùng bảng DB `hotkeys` | Đổi cả bộ sang họ ⌘⌥ (đụng AltGr pt-PT); chuyển sang bảng DB (bảng sai tên hành động, không dùng) | [ĐỌC MÃ] + [CHƯA KIỂM] |
| QĐ-4 | NỐI `record_toggle` (không bỏ): dừng ghi gọi thẳng `session_stop` từ lớp App; bắt đầu ghi đi qua một yêu cầu một lần mà `Record.svelte` tiêu thụ | Bỏ hành động (phải sửa spec, enum, kiểu TS, test 6 dòng) | [ĐỌC MÃ] + [SUY LUẬN] |
| QĐ-5 | Toast ở cửa sổ chính cho `shell://notice`; ánh xạ mã lỗi sang khoá i18n | Không toast (lỗi phím tắt, chụp vùng vẫn im lặng như hiện nay) | [ĐỌC MÃ] |
| QĐ-6 | Đường đọc clipboard: sự kiện `paste` của webview, chỉ ở ô chat; không thêm quyền clipboard. Dự phòng chỉ khi spike hỏng | Đọc clipboard ở Rust ngay (thêm quyền, thêm bề mặt tấn công) | [CHƯA KIỂM] |
| QĐ-7 | Một đường nhập ảnh phía Rust cho cả dán lẫn chụp vùng: `prepare` của `image_prep.rs` (kèm trần điểm ảnh thấp hơn cho đường chat), kho ảnh trong RAM theo `image_id`, lịch sử chỉ lưu số ảnh | Lưu ảnh vào SQLite (đã loại ở spec) | [ĐỌC MÃ] + [SUY LUẬN] |
| QĐ-8 | Chỉ `codex` cần tệp tạm: thư mục tạm riêng tiền tố mới, tệp đặt tên tự sinh, xoá tệp tường minh sau khi tiến trình con kết thúc rồi mới `Drop`, dọn mồ côi ngay khi khởi động | Dùng chung tiền tố `rlt-ai-cli-` và ngưỡng 1 giờ (trái AC-78.6) | [ĐỌC MÃ] + [SUY LUẬN] |
| QĐ-9 | `image_consent` là cột riêng theo nhà cung cấp trong `ai_provider_settings`, mô phỏng cặp cột `doc_consent_*`; CLI và Ollama từ xa KHÔNG được miễn | Dùng chung `doc_consented` (đã loại ở spec Q2) | [ĐỌC MÃ] |
| QĐ-10 | Thêm vào `ask-ai.json` đúng 5 quyền bắt buộc (3 lệnh ảnh, `ask_target`, `ask_ai_hide`) cộng 2 quyền có điều kiện (`allow-diag-js`, `core:window:allow-start-dragging`); 7 lệnh tài liệu (D-4 của ADR-21) giữ nguyên; thu hồi đồng ý ảnh và mọi lệnh phím tắt chỉ ở `main.json` | Cấp `core:window:allow-hide` hoặc quyền clipboard cho `ask-ai` | [ĐỌC MÃ] |

## 1. Hiện trạng đã đọc

Các sự kiện sau là nền của mọi quyết định; mỗi dòng đã mở trong worktree.

**Cửa sổ `ask-ai` đã có "vỏ" nhưng chưa có chỗ tạo.**
- Có trang vào `ask-ai.html:1-5` (nạp `/src/ai/main.ts`), mục vào của Vite `vite.config.ts:18`, thành phần `src/ai/AskAiWindow.svelte:1-12` (đọc mã phiên từ `?session=`), và capability `src-tauri/capabilities/ask-ai.json` (nhãn `ask-ai`, dòng 6-8).
- Tìm `"ask-ai"` trong `src-tauri/src` ngoài `shell/` không ra chỗ nào tạo cửa sổ [ĐỌC MÃ, kết quả `grep`]; trong `shell/` nhãn chỉ xuất hiện ở test `lifecycle.rs:73`. Tức là vỏ có nhưng cửa sổ chưa bao giờ được dựng.

**Popup hiện nằm trong cửa sổ chính.**
- `src/lib/AskBubble.svelte:1-108` dựng nút nổi (`:76-81`), popup (`:83-97`), viên thuốc thu nhỏ (`:99-107`), đóng khi bấm ra ngoài (`:35-44`) và Esc qua `pushLayer` (`:32`).
- Gắn ở `src/App.svelte:71`; phím tắt và deeplink tới giao diện bằng sự kiện `shell://deeplink` (`App.svelte:31`), gọi `openAskPopup` (`src/lib/app.svelte.ts:41-48`), chọn đích bằng `pickAskTarget` dựa trên trạng thái của cửa sổ chính (`app.svelte.ts:4,42-43`).
- Còn một chỗ dùng khác: `src/screens/Sessions.svelte:149-154` nhúng `AskAiPopup` trong "askdock", mở bởi nút Tóm tắt (`Sessions.svelte:135`).

**Phím tắt.**
- `shell/shortcuts.rs`: 6 hành động (`:15-24`), `ALL: [ShortcutAction; 6]` (`:44-51`), mặc định `CommandOrControl+Shift+T/I/A/S` và `+Alt+L/R` (`:76-85`), `canonical_with` chỉ đòi ít nhất một phím bổ trợ (`:158-161`), `rebind` đăng ký phím mới trước rồi mới bỏ phím cũ (`:300-323`), `release_all` (`:377-384`), `ShortcutBackend` chỉ có `register` và `unregister` (`:111-114`).
- `shell/mod.rs:57-84` `run_action`: `AskAiOpen` gọi `show_main` rồi phát `shell://deeplink` tới `main` (`:61-65`); `record_toggle` là `Dispatch::EmitToMain` (`:80-82`); callback chỉ xử lý `Pressed` (`:44`).
- Không có mã nào ở `src/` lắng nghe `shell://shortcut` hay `shell://notice` (tên chỉ xuất hiện ở `shell/mod.rs:28-30` và comment `shortcuts.rs:22,39`) [ĐỌC MÃ, kết quả `grep`]. Biên bản điều tra `docs/phim-tat-dieu-tra.md` ghi cùng kết luận.
- Bảng DB `hotkeys` (`schema-v3.sql:828-837`) không dùng và sai tên: ràng buộc `CHECK` chỉ cho `quick_translate`, `inline_translate`, `ask_ai`, `capture_region`, `screenshot_translate` (`:830-831`), thiếu `region_capture`, `subtitle_toggle`, `record_toggle`.

**Panel nổi.**
- `crates/rlt-platform/src/panel.rs`: `PanelKind` có 2 loại `Subtitle`, `CaptureOverlay` (`:16-21`); mức cửa sổ 25 và 101 (`:35,37`); `plan()` quyết định cờ (`:54-76`); trên Windows `win_plan` dùng MỘT bộ cờ cho mọi loại: `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST`, `activate_on_show: false`, affinity `WDA_EXCLUDEFROMCAPTURE` (`:115-124`), và test khẳng định điều đó cho mọi loại (`:565-573`).
- `configure` đặt `sharingType` theo hằng của kế hoạch (`:332-342`); `reassert` gọi lại `configure` (`:327-330`), nên mọi lần `reassert` sẽ đặt lại cờ ẩn khỏi chụp về mặc định của kế hoạch.
- `set_hidden_from_capture` (`:368-372`), `window_number` (`:381-383`), `show_key` chỉ gọi `makeKeyAndOrderFront` khi `make_key_on_show` (`:352-359`).
- Tiền lệ panel nhận phím: `quick/panel.rs` (`RltQuickPanel` `:13-30`, `show_key` `:82-87`, `order_out` `:91-94`); tạo ẩn sẵn `quick/mod.rs:343-369` (`prewarm`), ẩn `:407-419`, bật/tắt `:422-446`, trong đó nhánh Windows `set_focus()` được chính mã đánh dấu "CHUA DO" (`:439-442`). Đầu `quick/panel.rs` (`:1-4`) ghi hành vi trên Space toàn màn hình chưa đo.

**Loại cửa sổ khỏi ảnh chụp.**
- `capture/mod.rs:259-282`: `own_hwnds` (Windows) và `own_window_numbers` (macOS) lấy MỌI cửa sổ từ `app.webview_windows()`; `commit_blocking` lấy danh sách này trước khi đóng lớp phủ (`:223-229`) rồi truyền cho `win::capture` / `sck::capture` (`capture/win.rs:53-60`, `capture/sck.rs:39-58`). Cửa sổ `ask-ai`, khi tồn tại, tự động bị loại khỏi ảnh chụp vùng mà không cần sửa gì.
- Lớp phủ chọn vùng dùng `content_protected(true)` (`capture/mod.rs:139`); phụ đề dùng `content_protected(cfg.hidden_from_capture)` và `set_content_protected(hidden)` (`subtitle/mod.rs:139,297`).

**Nhớ vị trí.**
- `subtitle/positions.rs:9-71`: `DEFAULT_SIZE = (640,140)`, `BOTTOM_MARGIN = 48` là hằng của phụ đề (`:9-10`); `resolve` chọn màn cuối còn cắm, nếu không thì phần tử đầu (`:41-45`); mặc định ở giữa dưới (`:89-90`, test "bottom_center_of_primary"). `panel_geometry.rs` CHƯA MỞ nên chưa xác minh hàm `remembered_placement` có hỗ trợ neo góc dưới phải không.

**Quyền cửa sổ.**
- `ask-ai.json` (31 dòng): lắng nghe và bỏ lắng nghe sự kiện (`:10-11`), 11 lệnh chat (`:12-22`), 7 lệnh tài liệu (`:23-29`); không có `core:window:*`, không có `allow-diag-js`. `quick-translate.json:19` và `overlay.json:21` có `allow-diag-js`; `overlay.json:10` có `core:window:allow-start-dragging`.
- `main.json`: `core:default` (`:10`), 5 lệnh phím tắt (`:21-25`), nhóm chat và tài liệu (`:50-86`, trong đó `ai-doc-delete :82`, `ai-doc-revoke-consent :85`, `ai-doc-stats :86`).
- `build.rs:9` `APP_COMMANDS`; chú thích `build.rs:1-5` nói lệnh app không thuộc capability nào đều bị chặn; `src-tauri/src/ai/mod.rs:19-57` `AI_COMMANDS` (chỉ trong `#[cfg(test)]`).
- Test Rust ràng buộc: `shell/mod.rs:550-559` (mọi lệnh được cấp phải có trong manifest), `:561-570` (mỗi loại cửa sổ có capability đúng nhãn), `:572-587` (cửa sổ phụ không được cấp lệnh chứa `shell-`, `shortcut`, `autostart`, `quit`, `api-key`, `core-version`, `plugin:`), `:597-606` (main được chạy lệnh chat Hỏi AI, comment nói "chạy ngay trong cửa sổ chính"), `:608-619` (CSP chặt).
- Vòng đời: `lifecycle.rs:13-19` chỉ `main` được `HideWindow`, còn lại `Destroy`; test `lifecycle.rs:73` liệt kê `ask-ai` trong nhóm `Destroy`. `shell/mod.rs:265-276` chặn đóng và ẩn chỉ khi quyết định là `HideWindow`, ngược lại gọi `restore_panel_class` (`:279-291`).

**Ảnh và AI.**
- `rlt-ai/src/provider.rs:120-141` `ImagePart` (Debug chỉ in mime và số byte), `:143-162` `ChatMessage.images` và `user_with_images`.
- `rlt-quick/src/image_prep.rs`: vào tối đa 32 MiB (`:9`), gửi đi tối đa 4 MiB (`:11`), cạnh dài 2048 (`:13`), 64 triệu điểm ảnh (`:15`), cạnh ngắn tối thiểu 400 (`:17`); `prepare` chỉ nhận PNG hoặc JPEG theo magic (`:35-53`); JPEG gửi nguyên nếu ≤4 MiB, lớn hơn thì từ chối vì không có bộ giải mã JPEG (`:2-3,44-49`); PNG nhỏ vẫn giải mã một lần để kiểm (`:72-77`), PNG lớn giải mã toàn bộ vào bộ đệm (`:78`).
- `rlt-ai/src/service.rs:53-66` `AskParams` (có `attach_document_ids` mặc định rỗng); `:559-565` `run_turn` dựng lịch sử CHỈ bằng chữ rồi thêm tin người dùng hiện tại bằng `ChatMessage::user(user.content)`; luồng Thử lại đọc lại tin người dùng từ DB (`:520-537`).
- `rlt-ai/src/cli.rs`: `codex_args` = `exec --skip-git-repo-check --sandbox read-only --ephemeral -` (`:253-256`), `compose_prompt` từ chối ảnh cho mọi CLI (`:288-292`), `TempWorkDir` tiền tố `rlt-ai-cli-` (`:393-396`), quyền 0700 trên unix (`:16-19` tính từ `:398`), xoá khi `Drop` (`:426-429`), `sweep_stale_workdirs` bỏ qua thư mục của chính pid hiện tại và chỉ xoá thư mục cũ hơn 1 giờ (`:433-459`, điều kiện ở `:47` và `:50-55` theo bản đọc), nơi dùng `TempWorkDir` khi chạy CLI `:748`.
- `rlt-ai/src/settings.rs`: `ProviderSettings` có `consented` và `doc_consented` (`:49-59`); `consented` của Ollama luôn `true` (`:127`); `doc_consented = doc_consent.is_some() || doc_needs_no_consent(kind, url)` (`:135`); cặp cột `doc_consent_version`, `doc_consented_at` được cập nhật bằng `UPDATE ai_provider_settings` (`:251`) và đặt NULL khi thu hồi (`:263`). Thân hàm `doc_needs_no_consent` (spec trích `:156-163`) CHƯA MỞ: chưa xác minh.
- `src/ai/api.ts:209-213` `docImport` gửi nhị phân thô qua `invoke` kèm header `x-file-name`; CSP `src-tauri/tauri.conf.json:27` có `img-src 'self' data:` (không `blob:`).

**Chưa mở được (vì vậy mọi tham chiếu tới chúng chỉ dựa vào spec và ghi "chưa xác minh"):** `rlt-platform/src/panel_geometry.rs`, `rlt-ai/src/{error,history,ollama,http,gemini,openai}.rs`, `src/lib/ask-target.ts`, thân `doc_needs_no_consent`, đoạn xử lý deeplink trong `shell/mod.rs` ngoài các dòng nêu trên.

## 2. Phần 1: Cửa sổ Hỏi AI nổi

### QĐ-1. Một cửa sổ, tạo ẩn sẵn, ẩn thay vì huỷ

**Bối cảnh.** Spec đòi luôn trên cùng, dùng được khi cửa sổ chính thu nhỏ, nhận phím, giữ cuộc trò chuyện khi ẩn (AC-71.1, 71.2, 71.5, 72.1).

**Phương án.**
- (A) Tạo lười khi bấm lần đầu, huỷ khi đóng. Dễ, nhưng WebView dựng mỗi lần: khó đạt ≤300 ms (AC-71.1) và mất bản nháp, câu trả lời đang chạy.
- (B) Tạo ẩn sẵn lúc khởi động, ẩn khi đóng, giữ webview sống. Đã có tiền lệ `quick::prewarm` (`quick/mod.rs:343-369`). Tốn một webview thường trú. **Chọn B.**

**Quyết định cụ thể.**
- Nhãn cửa sổ: `ask-ai` (đã có ở `ask-ai.json:6-8`, `lifecycle.rs:73`, `ask-ai.html`). Trang nạp: `ask-ai.html` (đã có).
- Tạo bằng `run_on_main_thread` và dựng trong lệnh `async`, không dựng WebView ngay trong IPC đồng bộ, theo ghi chú ở `capture/mod.rs:103-108` ("nghi vấn treo A") và mẫu dựng ở `capture/mod.rs:127-142` (`diag::instrument`, `timed_build`). Dựng sau khi cửa sổ chính đã hiện, không chặn khởi động.
- Tuỳ chọn cửa sổ: không viền, luôn trên cùng, không hiện thanh tác vụ, nhận phím, nhận lần nhấn chuột đầu (`accept_first_mouse`), đổi cỡ được trong 320x360 đến 560x720, cỡ mở đầu 390x520 (AC-71.3), ẩn lúc tạo, bật `content_protected` mặc định (AC-72.6). Các giá trị cỡ là [GIẢ ĐỊNH] của spec.
- **Luôn trên cùng và mức 26.** Thêm hằng `LEVEL_ASK_AI = 26` (giữa 25 và 101, AC-72.5) vào `rlt-platform/src/panel.rs` cạnh `:35,37`. Tác động của mức 26 lên Space toàn màn hình của Zoom/Teams/Meet CHƯA ĐO (chính `panel.rs:8-10` ghi "CHƯA ĐO"): spike PS-3. Windows dùng `WS_EX_TOPMOST` (như `win_plan`, `:118`).
- **Tiêu điểm bàn phím cho ô nhập.**
  - macOS: thêm `PanelKind::AskAi` với `can_become_key = true` và `make_key_on_show = true` (giống `CaptureOverlay`, `panel.rs:66-74`), vẫn mang cờ `NonactivatingPanel` để hiện cửa sổ mà KHÔNG kích hoạt app họp đang chạy; `show_key` (`panel.rs:352-359`) đưa lên trước và thành key window. Lớp con NSPanel riêng cho `AskAi` giống `SubtitlePanel` và `CapturePanel` (`panel.rs:279-284`; lớp `RltQuickPanel` của quick là `quick/panel.rs:13-30`). Nhận phím khi app không được kích hoạt là hành vi mà chính tiền lệ quick-translate đang dựa vào, nhưng không có số đo trong mã: [CHƯA KIỂM] (PS-2).
  - Windows: `win_plan` hiện ép `WS_EX_NOACTIVATE` cho mọi loại (`panel.rs:115-124`, test `:565-573`). Cửa sổ có cờ này không nhận bàn phím khi bấm vào, nên ô nhập vô dụng. Quyết định: tách `win_plan` theo loại; `AskAi` KHÔNG có `WS_EX_NOACTIVATE`, có `WS_EX_TOOLWINDOW` và `WS_EX_TOPMOST`, gỡ `WS_EX_APPWINDOW`, `activate_on_show = true`. Khi hiện: nhớ cửa sổ foreground trước đó, kích hoạt cửa sổ này; khi ẩn: kích hoạt lại cửa sổ đã nhớ (AC-72.1). Quy tắc khoá foreground của Windows có thể chặn việc kích hoạt dù người dùng vừa bấm phím tắt toàn cục; chưa có số đo: PS-1. Test `panel.rs:565-573` ("mọi loại đều NOACTIVATE") phải sửa thành "mọi loại trừ AskAi".
- **Ẩn/hiện không mất cuộc trò chuyện.** (a) Cuộc trò chuyện và tài liệu sống trong kho `ai_*` phía Rust (AC-72.3), (b) bản nháp, khay ảnh và luồng câu trả lời sống trong webview, nên webview phải KHÔNG bị huỷ: đổi `on_close_requested("ask-ai")` thành `HideWindow` (`lifecycle.rs:13-19`) và sửa test `lifecycle.rs:73`. Khi `HideWindow` thì nhánh `CloseRequested` chỉ ẩn, không gọi `restore_panel_class` (`shell/mod.rs:265-276`). Khi thoát app phải khôi phục lớp NSWindow của `ask-ai` trước khi huỷ để tránh lỗi KVO mà `restore_panel_class` (`:279-291`) sinh ra để tránh; thứ tự gọi ở `RunEvent::Exit` (`:365-373`) là việc của developer, chưa xác minh được ở mức chi tiết.
  - Rủi ro: webview ẩn có thể bị hệ điều hành giảm tốc độ xử lý và làm chậm luồng `Channel` của `ai_ask` đang chạy. Chưa có số đo: PS-5.
- **Vị trí theo từng màn hình.** Tổng quát hoá `PositionBook` (`subtitle/positions.rs:9-71`): bỏ hai hằng của phụ đề (`:9-10`) khỏi thân, nhận một "hồ sơ" (cỡ mặc định, lề, neo) làm tham số; mỗi cửa sổ một tệp (`ask_ai_positions.json`, tách khỏi tệp phụ đề để không lẫn). Hồ sơ Hỏi AI: 390x520, lề 16 px, neo góc dưới phải (AC-71.3). Hàm `resolve` (`positions.rs:41-45`) hiện rơi về phần tử đầu (màn chính) khi màn đã nhớ bị rút, còn AC-71.6 nói "màn gần nhất": ghi ở mục 9 (V-4). Chưa mở `panel_geometry.rs` nên chưa xác minh `remembered_placement` có sẵn tham số neo; nếu chưa, thêm tham số neo ở đó. AC-71.7 (mở ở màn có con trỏ khi chưa có vị trí nhớ) là logic mới ở lớp gọi.
- **Loại khỏi ảnh chụp.** Hai lớp, cả hai đã có hạ tầng:
  1. Chụp vùng của chính app: tự động đúng vì `own_hwnds` và `own_window_numbers` lấy mọi `webview_windows()` (`capture/mod.rs:259-282`). Không cần sửa. AC-72.6 phần "không nằm trong ảnh chụp" thoả bằng mã sẵn có [ĐỌC MÃ].
  2. Chia sẻ màn hình của phần mềm họp: macOS `sharingType = None` (`panel.rs:340`, mức "cố gắng" theo ADR-8 quyết định 6, comment `panel.rs:46`); Windows `WDA_EXCLUDEFROMCAPTURE` (`panel.rs:121,132-134`). Kết quả thật với Zoom/Teams: PS-9.
  - **Bẫy cần tránh:** `reassert` (`panel.rs:327-330`) áp lại kế hoạch có sẵn, đặt `sharingType = None` vô điều kiện (`:340`). Nếu người dùng bật công tắc "cho phép Hỏi AI xuất hiện khi chia sẻ màn hình" (AC-72.6), mỗi lần đổi Space gọi `reassert` sẽ lặng lẽ tắt công tắc. Quyết định: với `AskAi`, cờ ẩn khỏi chụp là THAM SỐ lúc gọi `configure` và `reassert`, không phải hằng của `plan()`; lưu giá trị công tắc trong tệp tuỳ chọn của cửa sổ (`ask_ai_window.json`).
- **Thao tác phím trên cửa sổ.** Quy tắc bật/tắt của phím `ask_ai` (AC-71.2): đang ẩn thì hiện và đưa con trỏ vào ô nhập; đang hiện và có tiêu điểm thì ẩn; đang hiện nhưng không có tiêu điểm thì đưa tiêu điểm vào ô nhập. Cần đọc "cửa sổ có đang là key window" ở cả hai nền tảng, `is_focused()` của Tauri có đáng tin cho NSPanel không nhận kích hoạt hay không: chưa xác minh (PS-2).
- **Chụp vùng khi Hỏi AI đang mở** (AC-72.8): `capture_begin_now` (`capture/mod.rs:111`) tạm ẩn `ask-ai` rồi khôi phục chỉ khi nó đang hiện trước đó; lớp phủ ở mức 101 đã nằm trên mức 26 (`panel.rs:37`).
- **Không nhớ trạng thái hiện/ẩn khi thoát** (trái [GIẢ ĐỊNH] số 7 của spec mục 8): lúc khởi động cửa sổ luôn ẩn. Lý do: bật cửa sổ nhận phím ngay khi mở app là hành vi bất ngờ khi người dùng đang họp; không có dữ liệu ủng hộ điều ngược lại. Ghi ở mục 9 (V-5) để BA xác nhận ở Cổng 1.

**Hệ quả.** Dễ hơn: nối hai nền tảng vào cùng một cửa sổ, tái dùng `PositionBook`, `diag`, `quick::prewarm`. Khó hơn: thêm một lớp panel và một nhánh `win_plan`; webview thường trú tốn RAM; hành vi Windows phụ thuộc quy tắc foreground của hệ điều hành chưa đo.

### QĐ-2. Thay popup bằng cửa sổ, và đường chuyển tiếp mới

**Quyết định.**
1. Một hàm Rust duy nhất `ask_ai::open(app, target, mode)` / `toggle` / `hide` do phím tắt, tray, nút tròn, deeplink và nút Tóm tắt gọi. `Dispatch::AskAiOpen` (`shell/mod.rs:61-65`) KHÔNG còn gọi `show_main` và KHÔNG phát `shell://deeplink` (nếu còn, cửa sổ chính sẽ hiện lên mỗi lần bấm phím và phá AC-71.5). Đổi tên thành `AskAiToggle`.
2. Đích cuộc trò chuyện (AC-72.4). Hàm `pickAskTarget` (`src/lib/ask-target.ts`, chưa mở) chạy ở webview chính và đọc trạng thái `app.*` (`app.svelte.ts:4,42`); webview `ask-ai` là ngữ cảnh JS riêng, không đọc được. Quyết định: webview chính đẩy kết quả đã chọn xuống Rust bằng lệnh `ask_target_set` (chỉ `main.json`); cửa sổ `ask-ai` đọc bằng lệnh chỉ đọc `ask_target` (đúng AC-73.5), và Rust phát sự kiện `ask-ai://target` khi đích đổi lúc cửa sổ đang hiện (quyền `core:event:allow-listen` đã có, `ask-ai.json:10`). Đọc trực tiếp từ danh sách phiên ở Rust bị loại vì `pickAskTarget` có luật theo phiên đang xem và đang ghi mà Rust không biết.
3. Nút Tóm tắt ở Sessions (`Sessions.svelte:135`) và khối `askdock` (`:149-154`): bỏ khối nhúng, nút gọi `ask_ai_open` với cờ `summary = true`, đích trả về qua `ask_target` kèm `mode`. Spec không nói gì về `askdock`; đây là suy ra từ "thay hẳn popup" ở Q1: ghi ở mục 9 (V-3).
4. Deeplink `rlt://ask-ai` (`deeplink.rs:77`) đổi sang gọi thẳng `ask_ai::open` thay cho sự kiện tới giao diện; hợp đồng test `deeplink.rs:123-125` ("App.svelte lắng nghe `shell://deeplink` và so `ask_ai`") phải đổi. Chỗ phát deeplink ngoài `deeplink.rs` chưa xác minh.
5. Thêm mục "Hỏi AI" vào tray: `build_tray` hiện có đúng 4 mục (`shell/mod.rs:203-244`) và mảng cố định `[MenuItem;4]` (`:94`); đổi thành 5.
6. `AskAiWindow.svelte` (`:1-12`) bỏ `?session=`, lấy đích từ `ask_target`; `AskAiPopup` bỏ các thuộc tính chỉ có nghĩa trong cửa sổ chính (`floating`, `focusSeq`, `onMinimize` ở `AskBubble.svelte:86`). Nút tròn Hỏi AI ở cửa sổ chính chỉ bật/tắt (AC-72.3), gọi `ask_ai_toggle` (lệnh mới ở `main.json`).
7. Khi không tạo được cửa sổ (AC-73.2): KHÔNG giữ popup làm dự phòng. Hiện cửa sổ chính kèm toast lỗi (QĐ-5) và ghi nhật ký. Trái chữ của AC-73.2 ("mở lại bằng popup trong cửa sổ chính"): ghi ở mục 9 (V-2).
8. Quyền của cửa sổ chính sau khi bỏ popup: nhóm lệnh chat (`ai_ask`, `ai_retry`, `ai_cancel`, `ai_list_*`, `ai_summarize`... ở `main.json:50-86`) không còn người dùng ở webview chính, trừ phần đang dùng cho Cài đặt. Dọn quyền thừa nhưng CHỈ sau khi developer tìm chính xác các chỗ gọi trong `src/` ngoài `src/ai/AskAiPopup.svelte`; chưa xác minh cái nào còn dùng. Test `shell/mod.rs:597-606` đổi nghĩa tương ứng.

**Hệ quả.** Một giao diện duy nhất, không đồng bộ trạng thái hai bản. Đổi lại phải viết lại phần lớn bộ test e2e của popup (xem danh sách dưới).

### Danh sách test cũ phải đổi

**Rust.**
| Test / chỗ | Vì sao đổi |
|---|---|
| `shell/lifecycle.rs:73` (danh sách `Destroy` có `ask-ai`) và test `closing_main_hides_instead_of_quitting` quanh đó | `ask-ai` thành `HideWindow` (QĐ-1) |
| `shell/mod.rs:550-559`, `:561-570` | Thêm lệnh mới vào `APP_COMMANDS` và capability đúng nhãn; test hiện vẫn đúng nhưng danh sách lệnh phải khớp |
| `shell/mod.rs:572-587` | Giữ; ràng buộc đặt tên: lệnh cấp cho `ask-ai` không được chứa `shortcut`, `shell-`, `quit`, `autostart`, `api-key`, `core-version`; `ask_ai_hide`, `ask_target`, `ai_image_*` đều hợp lệ |
| `shell/mod.rs:597-606` (+ comment "chạy ngay trong cửa sổ chính") | Quyền chat không còn thuộc `main` (QĐ-2 mục 8) |
| `shell/mod.rs:608-619` | Không đổi: hình thu nhỏ dùng data URL, CSP giữ nguyên |
| `shell/shortcuts.rs` test danh sách hành động và mặc định (các dòng quanh `:650`, `:671-676`, `:717`), `ALL` kích thước 6 (`:44-51`), thông báo `expect("du 4 hanh dong")` (`:261`) | 8 hành động; quy tắc hai phím bổ trợ cho chữ (`:158-161`) |
| `shell/deeplink.rs:123-125`, `:198-205` | Hợp đồng `shell://deeplink` đổi (QĐ-2 mục 4) |
| `rlt-platform/src/panel.rs:565-573` | `win_plan` tách theo loại (QĐ-1) |
| `rlt-ai` test `cli.rs` (sử dụng CLI giả, quanh `:946,989,1019`) | `compose_prompt` không còn từ chối ảnh với `codex` nếu spike PS-11 đạt (QĐ-8) |

**Playwright (đếm theo `grep`; "tham chiếu" = số dòng chứa `ask-popup`, `ask-fab`, `ask-pill`, `askOpen`, `AskBubble`, `openAskPopup`, `ask_ai`, `shell://deeplink`).**
| Tệp | Tham chiếu | Việc |
|---|---|---|
| `ask-bubble.spec.ts` (14 test) | 5 | Viết lại hoặc xoá: kiểm nút nổi, popup, viên thuốc đều biến mất |
| `ask-ai-chi-nut-noi.spec.ts` (2 test) | 4 | Viết lại: nút tròn gọi `ask_ai_toggle`, không mở popup |
| `ask-ai.spec.ts` (9 test) | 10 | Chuyển trang đích sang `ask-ai.html` với tauri-mock |
| `ask-ai-popup-gon.spec.ts` (7 test) | 4 | Như trên; kiểm cỡ mới 390x520 |
| `ask-ai-copy.spec.ts` | 4 | Chuyển trang đích |
| `ask-ai-documents.spec.ts`, `ask-ai-doc-consent.spec.ts`, `ask-ai-can-trai.spec.ts`, `ai-cli.spec.ts`, `ai-summary.spec.ts`, `ux-shots.spec.ts` | 2, 1, 1, 1, 1, 2 | Đổi chỗ mở popup |
| `tauri-mock.ts` | 1 | Thêm lệnh mới vào lớp giả |
| `shortcuts.spec.ts` (dòng 1, 12-17 khẳng định đúng 6 dòng) | 1 | 8 dòng; thêm kiểm ghi phím |
| `popup-click-outside.spec.ts` (4 test) | 0 | `grep` không thấy tham chiếu; chưa xác minh có chạm popup Hỏi AI không |
| `src/ai/api.test.ts:121` (khẳng định danh sách tệp `src/ai` có `AskAiPopup.svelte`) | n/a | Đổi nếu đổi tên thành phần |

## 3. Phần 2: Phím tắt

### QĐ-3. Hành động mới, họ phím, nơi lưu

**Hành động mới.** `main_toggle` (⌘⌥O / Ctrl+Alt+O) và `screenshot_translate` (⌘⌥T / Ctrl+Alt+T), mỗi cái một biến thể mới của `ShortcutAction` và `Dispatch` (`shortcuts.rs:15-41`). `main_toggle`: đang hiện và có tiêu điểm thì ẩn, ngược lại gọi `show_main` (`shell/mod.rs:129-135`) (AC-69.4). `screenshot_translate`: chụp vùng rồi dịch chữ trong ảnh; luồng từ ảnh chụp tới `quick_ocr_translate` (có trong `build.rs:22`) CHƯA xác minh được (chưa mở `quick_ocr_translate` và đường kết quả chụp), ghi ở mục 9 (Q-ADR-1).
- `ask_ai_selection` KHÔNG thêm vào enum (Q3 = hoãn, AC-69.5). Lý do: thêm biến thể rồi để "Chưa gán" kéo theo `ALL`, `register_all`, tuỳ chọn UI và test cho một tính năng chưa làm. Khi làm lại thì chỉ thêm một biến thể. Trái chữ AC-69.1 (V-1).
- Tương thích ngược: `parse_saved` bỏ qua hành động lạ (`shortcuts.rs:185-190`) và `ShortcutRegistry::new` điền mặc định cho hành động còn thiếu (`:235-255`), nên tệp `shortcuts.json` cũ của người dùng mở được và hai hành động mới nhận phím mặc định. Phím mặc định mới bị chiếm thì hiện trạng thái lỗi theo AC-70.10 và KHÔNG tự đổi phím.

**Họ phím.** Giữ bốn phím cũ (Q2 = giữ, [CHỐT]); hành động mới và hai hành động đã dùng sẵn `⌘⌥/Ctrl+Alt` (`L`, `R`, `shortcuts.rs:80-85`) làm thành họ "ít xung đột" mặc định (O, T mới). Rủi ro đã biết: Ctrl+Alt trên Windows trùng AltGr; chữ nào trong L, R, O, T sinh ký tự trên bàn phím pt-PT: [CHƯA KIỂM] (PS-8). Nếu có trùng: đổi cả họ sang tổ hợp ba phím bổ trợ (Ctrl+Shift+Alt+chữ) cho Windows, không đổi bốn phím cũ.
- Phím cấm cứng và cảnh báo mềm (AC-70.3): là bảng dữ liệu trong `canonical_with`/`valid_key` (`shortcuts.rs:124-179`). Luật "chữ và số cần ≥2 phím bổ trợ" (spec) khác luật hiện tại "≥1" (`:158-161`): chỉ áp cho LẦN LƯU MỚI. Phím đã lưu vi phạm luật mới vẫn được nạp và chạy, hiện cảnh báo, không bị tự đổi (đúng nguyên tắc AC-70.10).

**Nơi lưu.** Giữ `shortcuts.json` (`shortcuts.rs:181-202`); KHÔNG chuyển sang bảng DB `hotkeys`, bảng này không dùng và `CHECK` của nó đã lệch tên hành động (`schema-v3.sql:830-831`). Spec đòi "giữ định dạng hiện có, thêm trường phiên bản" (AC-70.9) nhưng định dạng hiện có là một mảng bộ ba (`SavedShortcuts = Vec<(ShortcutAction, String, bool)>`, `:181`), không có chỗ cho trường phiên bản. Quyết định: ghi dạng đối tượng `{version, items}` và vẫn đọc được dạng mảng cũ; không có thay đổi DB (V-6).

**Lệnh thêm (chỉ `main.json`, chứa chữ `shortcut` nên không được cấp cho cửa sổ phụ theo `shell/mod.rs:572-587`):** `shortcut_clear` (AC-70.6), `shortcut_reset_all` (AC-70.8; `reset_all` đã có ở registry `:365-374` nhưng chưa là lệnh, `main.json:21-25`), `shortcut_suspend` và `shortcut_resume` (AC-70.1: dựng bằng `release_all` `:377-384` kiểu "gỡ đăng ký mà không xoá trạng thái", không cần đổi `ShortcutBackend` `:111-114`). Sự kiện mới `shell://shortcuts-changed` (AC-70.9; chưa tồn tại, chỉ có ba sự kiện ở `shell/mod.rs:28-30`). Chống lặp 400 ms (AC-69.3) đặt trong `run_action` theo hành động; không đổi tín hiệu `Pressed` (`:44`).

**Báo xung đột trên macOS.** Windows `RegisterHotKey` trả `AlreadyRegistered` khi phím bị chiếm; macOS `RegisterEventHotKey` (Carbon) có thể KHÔNG báo khi app khác giữ phím [CHƯA KIỂM] (PS-4). Nếu đúng như vậy thì AC-70.5 ("báo đang bị phần mềm khác dùng, không lưu") chỉ thoả trên Windows; macOS dựa vào nút "Thử phím" (`set.sc.test`, spec mục 5) để người dùng tự kiểm. Ghi ở mục 9 (V-7).

### QĐ-4. `record_toggle`: nối, không bỏ

**Căn cứ.**
- Không nối thì phím mặc định ⌘⌥R / Ctrl+Alt+R được đăng ký, hiện trong tab, nhấn thì không làm gì: `shell/mod.rs:80-82` phát `shell://shortcut` tới `main` nhưng không có người nghe nào ở `src/` (mục 1). Đây là lỗi người dùng thấy được.
- Bỏ thì phải sửa spec (US-69 ghi P0 "đã có"), enum Rust (`shortcuts.rs:15-24,44-51,60,71,83`), kiểu TS `api.ts:188` và mặc định `api.ts:195-200`, test 6 dòng `shortcuts.spec.ts:12-17`, test Rust (`shortcuts.rs:650,671-676,717`). Cả hai hướng đều có chi phí; nối hợp lý hơn vì dừng/bắt đầu ghi bằng phím là đúng nhu cầu của người đang họp.
- Chi phí nối nằm ở chỗ logic bắt đầu ghi sống trong thành phần `Record.svelte` và phụ thuộc trạng thái cục bộ (`start` `:105-109` đòi `hasKey`, `consent`; `begin()` dùng `openChannel()` `:96`), và thành phần `Record` chỉ được dựng khi màn "Ghi" đang hiện (`App.svelte:61`). Do đó một người nghe đặt trong `Record.svelte` không đủ.

**Quyết định.**
- Một người nghe `shell://shortcut` ở `App.svelte` (cạnh `shell://deeplink` `:31`), lọc `record_toggle`.
- Dừng: gọi thẳng `session_stop` (cùng lệnh `Record.svelte:133` dùng), không cần thành phần `Record`. Tình trạng ghi lấy từ kho `rec` (`rec.svelte.ts:10`), và đồng bộ `sync()` (`:93`) khi lệch.
- Bắt đầu: đặt `app.screen = "rec"` và một bộ đếm yêu cầu `rec.startRequested++` mà `Record.svelte` tiêu thụ MỘT lần khi dựng hoặc khi bộ đếm đổi, rồi chạy chính `start()` hiện có (kiểm khoá và đồng ý như trước). Không trích logic ra ngoài vì nó dùng ~10 trạng thái cục bộ (`mode`, `spkOn`, `hasKey`, `consent`...). Chỉ khi thiếu khoá hoặc chưa đồng ý (cần hộp thoại) mới hiện cửa sổ chính.
- Phản hồi: toast "Đã bắt đầu ghi" / "Đã dừng ghi" (QĐ-5) và tooltip tray đã có (`shell.tray.idle`, `mod.rs:208-213`).
- Rủi ro: cửa sổ chính ẩn có chạy JS và dựng `Record` được không, và cách `start()` mở `openChannel()` khi cửa sổ không hiện: [CHƯA KIỂM] (PS-6). Nếu không chạy được thì lùi về `show_main` trước khi bắt đầu, và ghi nhận là hạn chế.

### QĐ-5. Toast cho `shell://notice`

- Hiện trạng: `notice()` chỉ phát tới `main` (`shell/mod.rs:119-122`); `notify_capture_error` và lỗi đăng ký phím lúc khởi động đều đi qua nó (`:125-127`, `:310-316`); `quick/mod.rs:448-451` cũng có `notice` riêng tới `main`. Không có giao diện nào hiện chúng, nên các lỗi này im lặng (điều tra `docs/phim-tat-dieu-tra.md`).
- Quyết định: thêm `Toast.svelte` cùng kho `toast.svelte.ts`, gắn ở `App.svelte` cạnh `AskBubble` cũ (vị trí `:71`), vùng `role="status"`, tự tắt sau khoảng 5 giây [GIẢ ĐỊNH, cần ui-designer], người nghe `shell://notice` ánh xạ MÃ lỗi sang khoá i18n `notice.*` (mã lạ rơi về thông báo chung, không in mã thô). Hình dạng payload của `notice` chưa mở, developer xác định; ADR này chỉ cố định "mã, không văn bản".
- Khi cửa sổ chính đang ẩn thì toast không ai thấy. Với lỗi mở Hỏi AI nổi, chính hàm mở sẽ `show_main` rồi hiện toast. Phát `shell://notice` tới cả `ask-ai` khi nó đang hiện là mở rộng tuỳ chọn, chưa quyết (Q-ADR-2).

## 4. Phần 3: Dán ảnh

### QĐ-6. Đường đọc clipboard

**Quyết định.** Dùng sự kiện `paste` của webview, gắn vào ô nhập chat (không phải toàn trang, AC-74.8), đọc `clipboardData.files` rồi `.items`; nếu `text/plain` không rỗng thì để hành vi dán mặc định (AC-74.3); nếu không có ảnh PNG/JPEG hợp lệ thì không làm gì (AC-74.4); có ảnh thì chặn mặc định và gửi nhị phân thô cho `ai_image_add`. Không thêm quyền clipboard (AC-79.1). Phương án đã loại: đọc clipboard ở Rust ngay từ đầu (thêm quyền `clipboard-manager:*` hoặc lệnh tự viết; mở bề mặt đọc clipboard cho một webview).

**Kiểm Cmd+V trên macOS không kích hoạt app (PS-2, cũng là spike S2 của spec ảnh).** Chuẩn "đạt" cần ĐỒNG THỜI:
1. Sau khi hiện cửa sổ bằng phím tắt, app đang chạy phía trước (ví dụ Zoom) vẫn là ứng dụng ở phía trước: so định danh ứng dụng phía trước trước và sau khi hiện, trước và sau khi bấm Cmd+V.
2. Bấm Cmd+V với ảnh PNG từ `Cmd+Ctrl+Shift+4` trong ô chat thì sự kiện `paste` phát ra và `clipboardData.files[0].type` là `image/png`.
3. Ký tự gõ vào ô chat tới đúng ô (kiểm bàn phím nhận được khi app không kích hoạt).
- Mã không đặt menu ứng dụng nào ngoài menu tray (`.menu(` chỉ ở `shell/mod.rs:211`), nên việc Cmd+V có chạy hay không phụ thuộc hành vi mặc định của Tauri/WebKit mà ADR không xác minh được: [CHƯA KIỂM].
- Nếu (2) hỏng, thứ tự lùi: (a) bắt `keydown` Cmd/Ctrl+V trong ô chat rồi gọi `navigator.clipboard.read()` (cần cử chỉ người dùng; WKWebView có thể hiện bong bóng "Dán": chưa xác minh); (b) lệnh Rust tự viết đọc ảnh clipboard, chỉ cấp cho `ask-ai`, và BA viết lại AC-79.1 đến AC-79.3 (đúng như spec ảnh đã cảnh báo). Không dùng plugin clipboard.

**Kiểm Windows/WebView2 (PS-4, spike S1).** Chuẩn đạt: sau Windows+Shift+S rồi Ctrl+V trong ô chat của cửa sổ `ask-ai` (đã gỡ `WS_EX_NOACTIVATE`, QĐ-1) sự kiện `paste` có `files[0].type = image/png`; ghi cả trường hợp có kèm `text/plain`. Phụ thuộc QĐ-1: nếu ô nhập không nhận phím thì không bàn tiếp được.

### QĐ-7. Nhập ảnh, nén, kho trong RAM, lịch sử

**Quyết định.**
- Một hàm nhập ảnh phía Rust dùng chung cho `ai_image_add` và đường chụp vùng (AC-79.6): kiểm byte, gọi `prepare` (`image_prep.rs:35-53`), cấp `image_id`, trả kích thước, dung lượng và data URL hình thu nhỏ (cạnh dài ≤160 px, AC-75.11). Không có `blob:` trong CSP (`tauri.conf.json:27`) nên hình thu nhỏ BẮT BUỘC là data URL; CSP giữ nguyên.
- `ai_image_add` là lệnh `async` chạy việc nặng trong `spawn_blocking`, theo mẫu `capture_commit` (`capture/mod.rs:202-221`), để giao diện không treo (AC-75.10).
- Nén theo `prepare`: PNG ≤2048 cạnh dài và ≤4 MiB gửi nguyên (`image_prep.rs:72-77`), lớn hơn thì thu nhỏ rồi mã hoá lại; JPEG ≤4 MiB giữ nguyên, lớn hơn thì BÁO LỖI vì không có bộ giải mã JPEG (`:2-3,44-49`). Nghĩa là ảnh chụp điện thoại dạng JPEG trên 4 MiB sẽ bị từ chối, không tự thu nhỏ: ghi vào mục 9 (V-8) và vào thông báo `ask.img.too_big`.
- **Trần điểm ảnh riêng cho đường chat.** `MAX_PIXELS = 64 triệu` (`image_prep.rs:15`) nhưng `prepare_png` giải mã toàn bộ vào bộ đệm (`:78`) rồi `to_rgb` (`:80`): tính thô ~4 byte/điểm ảnh cho bộ giải mã cộng ~3 byte/điểm ảnh cho bản RGB, tức khoảng 7 byte/điểm ảnh [SUY LUẬN]. Ở 64 triệu điểm ảnh là ~450 MB, vượt xa ngưỡng "không tăng quá 150 MB" của AC-75.3. Để thoả AC-75.3, cần một giới hạn thấp hơn cho đường chat (khoảng 20 triệu điểm ảnh, đủ cho 3840x2160 = 8,3 triệu), do wrapper truyền vào, không đổi hằng của `rlt-quick`. Con số 150 MB và 20 triệu đều là ƯỚC TÍNH, đo ở PS-12 (spike S9 của spec ảnh).
- **Kho ảnh trong RAM** đặt ở lớp dịch vụ AI: bảng `image_id` → ảnh đã chuẩn bị, giới hạn 4 ảnh mỗi khay và tổng 10 MiB [GIẢ ĐỊNH, kiểm ở spike S7]. Khi gửi, `AskParams` có thêm `attach_image_ids` (mẫu: `attach_document_ids`, `service.rs:53-66`, mặc định rỗng để tương thích); id không tồn tại thì lỗi `image_expired` (AC-79.4). Ảnh gắn vào đúng tin người dùng hiện tại bằng `ChatMessage::user_with_images` (`provider.rs:143-162`) ở chỗ `run_turn` thêm tin cuối (`service.rs:564`); lịch sử cũ vẫn dựng bằng chữ như hiện nay (`:559-563`), đúng AC-77.5.
- **Thử lại.** Luồng retry đọc tin người dùng từ DB (`service.rs:520-537`), nên ảnh phải gắn được lại theo `user_message_id`: kho giữ ánh xạ `user_message_id → [image_id]` sau khi gửi. Giải phóng khi lượt thành công (≤500 ms, AC-77.3), GIỮ khi lượt lỗi (để Thử lại, AC-77.4), giải phóng khi xoá/xoá sạch cuộc chat (`history.rs:236-245` theo spec, chưa mở) và khi thoát app.
- **Chip ảnh KHÔNG lưu vào lịch sử.** Lịch sử lưu chữ và một số nguyên "số ảnh" của tin người dùng (một cột mới, mục 6); không BLOB, không hình thu nhỏ, không đường dẫn. Chip `img-chip` ("k ảnh đã gửi") dựng từ số này; hình thu nhỏ chỉ sống trong giao diện tới khi đóng cuộc chat. Sao chép/xuất cuộc chat chỉ có chữ kèm "[k ảnh]" (AC-77.7).
- **Thứ tự kiểm khi gửi** (để không bao giờ gửi byte ảnh ra ngoài sai chỗ, AC-76.7, AC-78.8): (1) id còn tồn tại, (2) nhà cung cấp nhận ảnh (CLI `claude`, `agy` từ chối ngay tại chỗ, không tạo tiến trình), (3) `image_consent`, (4) mới gọi mạng. Kiểm tra `provider_no_vision` khi nhà cung cấp trả lỗi 400 (spec trích `http.rs:67-81`) và `check_vision` của Ollama (`ollama.rs:37-51`) đều chưa mở: chưa xác minh.

### QĐ-8. Tệp tạm cho `codex`

- Chỉ `codex` cần tệp (`codex exec -i <FILE>`, theo spec ảnh mục 2, chạy bản 0.166.0 trên máy dev; `cli.rs:253` ghi tên cờ "CHƯA kiểm chứng"). Claude và agy tiếp tục báo "không hỗ trợ ảnh": `compose_prompt` từ chối ảnh cho mọi CLI (`cli.rs:288-292`), phải đổi thành từ chối theo loại CLI.
- Thứ tự đối số: `codex_args` hiện kết thúc bằng `-` (đọc prompt từ stdin, `cli.rs:253-256`). Cờ `-i` nhận danh sách nên `-` có thể bị nuốt thành tên tệp: PS-11 (spike S4). Đến khi PS-11 đạt, `codex` KHÔNG bật ảnh (như spec Q3 = A).
- **Vòng đời tệp.** Mỗi lượt có thư mục tạm riêng với tiền tố MỚI (ví dụ `rlt-ai-img-`), không dùng chung `rlt-ai-cli-`. Tên tệp tự sinh (`img-1.png`...), không bao giờ dùng tên tệp của người dùng (AC-78.7).
- AC-78.6 đòi tệp bị xoá "trong mọi trường hợp". Mã hiện có KHÔNG đủ: `TempWorkDir::drop` chỉ `remove_dir_all` và bỏ qua lỗi (`cli.rs:426-429`); trên Windows, nếu tiến trình con còn giữ tệp mở thì xoá thất bại im lặng; `sweep_stale_workdirs` bỏ qua thư mục của chính tiến trình và chỉ xoá thư mục cũ hơn 1 giờ (`cli.rs:433-459`), nên tệp mồ côi mới hơn 1 giờ có thể ở lại qua lần khởi động kế tiếp, trái AC-78.6. Quyết định: (a) xoá tệp ảnh tường minh SAU KHI đã chờ hoặc giết tiến trình con rồi mới `Drop`, thử lại vài lần ngắn khi bị khoá; (b) lúc khởi động, thư mục tiền tố ảnh của pid khác bị xoá ngay (ngưỡng tuổi ngắn, khoảng 60 giây [GIẢ ĐỊNH]) thay vì 1 giờ; (c) test dùng CLI giả có sẵn (`cli.rs:946,989,1019` cho thấy hạ tầng CLI giả) với các kịch bản: thành công, thoát mã khác 0, quá hạn, bấm Huỷ, bị giết.
- Quyền thư mục 0700 chỉ có trên unix (`cli.rs:16-19` tính từ `:398`); Windows dựa vào quyền mặc định của thư mục `%TEMP%` của người dùng, không thiết lập riêng: chưa xác minh đủ cho AC-78.6, ghi vào PS-11.

### QĐ-9. `image_consent` theo nhà cung cấp

- Cờ mới `image_consented: bool` trong `ProviderSettings` (`settings.rs:49-59`), tính như `doc_consented` (`:135`): có bản ghi đồng ý, hoặc nhà cung cấp là loopback. Lưu bằng cặp cột mới trong `ai_provider_settings` mô phỏng `doc_consent_version` và `doc_consented_at` (`settings.rs:251`, `:263`): phiên bản chữ đồng ý (để hỏi lại khi đổi lời) và thời điểm (mục 6).
- Miễn đồng ý chỉ cho Ollama và Compat chạy ở địa chỉ loopback (AC-78.3). Điểm cần coi chừng: `consented` của Ollama LUÔN `true` (`settings.rs:127`) vì Ollama được xem là cục bộ, trong khi spec ảnh gọi Ollama "cục bộ hoặc Cloud". Với ảnh, Ollama có URL ra ngoài (Cloud) KHÔNG được miễn. Thân `doc_needs_no_consent` (`settings.rs:156-163` theo spec) chưa mở nên chưa xác minh nó đã phân biệt trường hợp này; developer phải đọc và viết hàm riêng cho ảnh nếu cần. CLI không được miễn, kể cả `codex`.
- `image_consent` độc lập với `consented` và `doc_consented` (AC-78.4): test khẳng định đồng ý biên bản hoặc tài liệu không kéo theo đồng ý ảnh.
- Ghi đồng ý: lệnh `ai_image_accept_consent` ở `ask-ai.json` (mẫu `ai_doc_accept_consent`); thu hồi `ai_image_revoke_consent` chỉ ở `main.json` (mẫu `ai_doc_revoke_consent` ở `main.json:85`), cạnh nút "Thu hồi đồng ý gửi ảnh" (AC-78.5) ở Cài đặt.

## 5. Bảng lệnh mới và quyền tối thiểu (QĐ-10)

Quy ước: mọi lệnh mới thêm vào `APP_COMMANDS` (`build.rs:9`) VÀ capability cần dùng (chú thích `build.rs:1-5`); lệnh `ai_*` thêm cả vào `AI_COMMANDS` (`ai/mod.rs:19-57`). Quyền ở `ask-ai.json` giữ D-4 của ADR-21: 7 lệnh tài liệu (`ask-ai.json:23-29`) KHÔNG đổi; `ai_doc_delete`, `ai_doc_revoke_consent`, `ai_doc_stats` vẫn chỉ ở `main.json`.

### Thêm vào `ask-ai.json`

| Lệnh / quyền | Bắt buộc? | Vì sao cần | Phương án rẻ hơn đã loại |
|---|---|---|---|
| `allow-ai-image-add` | Bắt buộc | Webview không tự kiểm, nén ở mức này được; CSP không cho `blob:`; nhận nhị phân thô như `docImport` (`api.ts:209-213`), không đường dẫn tệp từ giao diện | Gửi base64 qua IPC (phình 33%, trái AC-79.3) |
| `allow-ai-image-remove` | Bắt buộc | Nút gỡ từng ảnh và dọn khi chuyển cuộc chat (AC-74.5, 74.9); nếu không có thì RAM giữ ảnh đã gỡ | Chỉ gỡ ở giao diện (rò RAM, ảnh gỡ rồi vẫn gửi được bằng id cũ) |
| `allow-ai-image-accept-consent` | Bắt buộc | Hộp đồng ý nằm trong cửa sổ này (AC-78.1) | Bắt người dùng mở cửa sổ chính để đồng ý (phá luồng) |
| `allow-ask-target` | Bắt buộc | Lệnh chỉ đọc duy nhất AC-73.5 cho phép, để biết cuộc trò chuyện đích (QĐ-2) | Truyền đích qua URL (không đổi được khi cửa sổ đã dựng sẵn) |
| `allow-ask-ai-hide` | Bắt buộc | Esc và nút Đóng phải ẩn đúng cách (không huỷ) và trả tiêu điểm cho cửa sổ trước (AC-71.2, 72.1, 72.9); việc trả tiêu điểm chỉ làm được ở Rust | `core:window:allow-hide` (quyền cửa sổ chung, không trả tiêu điểm, mở cho JS mọi thao tác ẩn) |
| `allow-diag-js` | Không bắt buộc, đề xuất | Cửa sổ dựng bằng `diag::instrument` (như `capture/mod.rs:130`) và `quick-translate.json:19`, `overlay.json:21` đều cấp; thiếu thì lệnh chẩn đoán bị chặn ở cửa sổ phụ (`build.rs:4-5`). Chỉ ghi nhật ký (nội dung tham số chưa xác minh). Cần chủ ghi nhận ở Cổng 1 vì D-4 chỉ cho phép lệnh bắt buộc | Dựng cửa sổ không qua `instrument` (mất chẩn đoán) |
| `core:window:allow-start-dragging` | Có điều kiện | Cửa sổ không viền cần kéo bằng thanh tiêu đề; đã có tiền lệ `overlay.json:10`. Nếu thử nghiệm PS-7 cho thấy cần đổi cỡ bằng cạnh thì thêm `core:window:allow-start-resize-dragging` | Viền hệ điều hành (mất kiểu cửa sổ nổi) |

Không thêm: `clipboard-manager:*`, `fs:*`, `shell:*`, `dialog:*`, `http:*` (AC-79.1, 73.5), `core:window:allow-hide`, `core:window:allow-set-focus`.

### Thêm vào `main.json`

| Lệnh | Vì sao |
|---|---|
| `allow-ai-image-revoke-consent` | Thu hồi đồng ý ảnh (AC-78.5), đặt cạnh `main.json:85` |
| `allow-ask-ai-toggle`, `allow-ask-ai-open` | Nút tròn bật/tắt (AC-72.3); nút Tóm tắt mở với `summary = true` (QĐ-2) |
| `allow-ask-target-set` | Webview chính báo đích đã chọn xuống Rust (QĐ-2) |
| `allow-ask-ai-prefs-get`, `allow-ask-ai-prefs-set`, `allow-ask-ai-reset-position` | Công tắc "cho phép xuất hiện khi chia sẻ màn hình" (AC-72.6) và nút "Đặt lại vị trí" (AC-71.8) ở Cài đặt Hỏi AI |
| `allow-shortcut-clear`, `allow-shortcut-reset-all`, `allow-shortcut-suspend`, `allow-shortcut-resume` | AC-70.1, 70.6, 70.8 (QĐ-3) |

Sự kiện mới (không cần lệnh; quyền nghe đã có): `ask-ai://target`, `ask-ai://image-added` (ảnh chụp vùng vào khay, AC-79.6), `shell://shortcuts-changed`.

## 6. Phần 4: Việc cho db-designer và danh sách spike

### Migration cho db-designer (sau khi chủ duyệt Cổng 1)

1. `ai_provider_settings`: thêm hai cột cho đồng ý ảnh, mô phỏng đúng cặp `doc_consent_version` và `doc_consented_at` (`settings.rs:251`): số phiên bản (cho phép NULL) và thời điểm (cho phép NULL). Tên cột đề xuất: `image_consent_version`, `image_consented_at`. NULL = chưa đồng ý.
2. Bảng tin nhắn của lịch sử (tên bảng theo `history.rs`, chưa mở nên db-designer xác định): thêm cột số nguyên `image_count` mặc định 0, ràng buộc 0 đến 4 (AC-77.1; giới hạn 4 là [GIẢ ĐỊNH], đối chiếu spike S7). KHÔNG có BLOB, không có thumbnail, không có đường dẫn.
3. Số phiên bản schema: db-designer lấy số kế tiếp từ `user_version` hiện hành; ADR không đoán số.
4. Phím tắt: KHÔNG có migration (QĐ-3). Bảng `hotkeys` (`schema-v3.sql:828-837`) giữ nguyên là bảng chết; nếu db-designer muốn dọn thì là một việc riêng, không nằm trong ADR này.

### Danh sách spike (chưa chạy cái nào; việc chạy thuộc người có máy macOS và Windows thật)

| Mã | Câu hỏi | Máy | Đạt khi | Phụ thuộc |
|---|---|---|---|---|
| PS-1 | Windows: sau phím tắt toàn cục, `AskAi` có kích hoạt được cửa sổ và nhận phím không, và trả tiêu điểm về cửa sổ trước khi ẩn? | Windows | Gõ được vào ô nhập ngay; khi ẩn, tiêu điểm về đúng app trước | QĐ-1, AC-72.1 |
| PS-2 | macOS: panel `AskAi` là key window mà KHÔNG kích hoạt app: nhận phím, Cmd+V ra sự kiện `paste` ảnh, app phía trước không đổi | macOS | Đủ 3 điều kiện ở QĐ-6 | QĐ-1, QĐ-6, spike S2 |
| PS-3 | Mức 26 và `collectionBehavior` trên Space toàn màn hình của Zoom/Teams/Meet | macOS | Cửa sổ hiện trên cả app họp toàn màn hình | QĐ-1, AC-72.5 |
| PS-4 | Windows+Shift+S rồi Ctrl+V ra `image/png` ở WebView2; macOS Carbon có báo phím bị chiếm không | Windows, macOS | Theo QĐ-6 và QĐ-3 | QĐ-3, QĐ-6, spike S1 |
| PS-5 | Câu trả lời đang chảy khi cửa sổ bị ẩn 30 giây: hiện lại có đủ chữ, không mất không lặp | Cả hai | Nội dung bằng lần chạy không ẩn | QĐ-1 |
| PS-6 | Phím `record_toggle` khi cửa sổ chính ẩn: `Record` có dựng và `start()` chạy không | Cả hai | Bắt đầu và dừng ghi được mà không `show_main` | QĐ-4 |
| PS-7 | Cửa sổ không viền: kéo bằng thanh tiêu đề, đổi cỡ bằng cạnh trong 320x360 đến 560x720 | Cả hai | Làm được; nếu không, ghi quyền bổ sung | QĐ-10 |
| PS-8 | Bàn phím pt-PT: Ctrl+Alt+L, R, O, T có sinh ký tự (AltGr) không | Windows | Không sinh ký tự; nếu có thì đổi họ phím | QĐ-3 |
| PS-9 | Công tắc "xuất hiện khi chia sẻ màn hình" và `reassert` sau đổi Space; cửa sổ có thật sự vắng khỏi chia sẻ của Zoom/Teams | Cả hai | Giữ đúng giá trị công tắc; vắng trong chia sẻ | QĐ-1 |
| PS-10 | Từ lúc bấm phím tới lúc có con trỏ trong ô nhập, cửa sổ dựng sẵn | Cả hai | ≤300 ms (AC-71.1) | QĐ-1 |
| PS-11 | `codex exec -i` cùng prompt qua stdin: thứ tự đối số, sandbox read-only, tệp trong thư mục tạm; quyền thư mục tạm trên Windows; xoá tệp ở 5 kịch bản | Cả hai | Chạy được và không còn tệp | QĐ-8, spike S4 |
| PS-12 | Bộ nhớ và thời gian xử lý PNG 1920x1080 và 3840x2160; kiểm trần điểm ảnh đường chat | Windows | Tăng RAM trong ngưỡng đã đặt; ≤3000 ms | QĐ-7, spike S9 |

Các spike S3, S5 đến S8 của `spec-hoi-ai-dan-anh.md` mục 7.4 (claude/agy stream-json, Ollama máy chủ cũ, trần dung lượng request, Compat) không bị ADR này thay đổi và vẫn là việc của developer; chúng không chặn thiết kế ở đây vì mặc định an toàn là "không hỗ trợ ảnh" cho tới khi đạt.

## 7. Bảng đối chiếu tên field và lệnh với hai spec

Ký hiệu: KHỚP = ADR dùng đúng tên và nghĩa của spec; LỆCH = tên hoặc nghĩa khác hoặc spec và mã mâu thuẫn, kèm cách xử lý; MỚI-NGOÀI-SPEC = ADR thêm thứ spec chưa nói.

| # | Spec | Mục trong spec | Kết quả | Ghi chú |
|---|---|---|---|---|
| 1 | phím tắt | Mã hành động `ask_ai`, `region_capture`, `subtitle_toggle`, `quick_translate`, `inline_translate`, `record_toggle` | KHỚP | Trùng `api.ts:188` và `shortcuts.rs` |
| 2 | phím tắt | `main_toggle`, `screenshot_translate` | KHỚP | Hành động mới, đúng tên spec; bảng DB `hotkeys` dùng `capture_region` thay `region_capture` (`schema-v3.sql:830-831`): LỆCH nhưng bảng không dùng |
| 3 | phím tắt | `ask_ai_selection` (P2) và AC-69.1 "hành động P2 hiện Chưa gán" | LỆCH | Q3 = hoãn: ADR không thêm vào enum; BA sửa AC-69.1 (V-1) |
| 4 | phím tắt | Phím mặc định 6 hành động cũ | KHỚP | `shortcuts.rs:76-85` |
| 5 | phím tắt | AC-70.3 luật ≥2 phím bổ trợ | LỆCH | Mã đòi ≥1 (`shortcuts.rs:158-161`); đổi chỉ cho lần lưu mới |
| 6 | phím tắt | AC-70.9 "giữ định dạng hiện có, thêm trường phiên bản" | LỆCH | Định dạng hiện có là mảng bộ ba (`:181`); ADR dùng `{version, items}` đọc được cả bản cũ (V-6) |
| 7 | phím tắt | AC-70.9 sự kiện `shell://shortcuts-changed` | MỚI | Chưa có trong mã (`shell/mod.rs:28-30`) |
| 8 | phím tắt | AC-70.5 đăng ký phím mới thành công mới bỏ cũ | KHỚP | `shortcuts.rs:300-323` |
| 9 | phím tắt | AC-70.8 "Khôi phục tất cả" | KHỚP một nửa | Registry có `reset_all` (`:365-374`) nhưng chưa là lệnh; ADR thêm `shortcut_reset_all` |
| 10 | phím tắt | AC-70.11 bật/tắt từng hành động | KHỚP | `shortcuts.rs:326-350`, lệnh đã có ở `main.json:21-25` |
| 11 | phím tắt | AC-70.5 báo phím bị chiếm | LỆCH (macOS) | Carbon có thể không báo [CHƯA KIỂM] (V-7) |
| 12 | phím tắt | AC-71.4 tái dùng `PositionBook` | LỆCH | Hằng 640x140 và lề 48 của phụ đề (`positions.rs:9-10`); tổng quát hoá theo hồ sơ |
| 13 | phím tắt | AC-71.6 "màn gần nhất" | LỆCH | `resolve` rơi về màn chính (`positions.rs:41-45`); ADR giữ "màn chính", BA xác nhận (V-4) |
| 14 | phím tắt | AC-72.5 mức 101 > 26 > 25 | KHỚP | Hằng 25 và 101 ở `panel.rs:35,37`; 26 là hằng mới |
| 15 | phím tắt | AC-72.6 loại khỏi ảnh chụp và `content_protected` mặc định bật | KHỚP | `capture/mod.rs:259-282` cho chụp vùng; chia sẻ màn hình dùng `panel.rs:121,340`; bẫy `reassert` đã ghi ở QĐ-1 |
| 16 | phím tắt | AC-72.3 nút tròn chỉ bật/tắt | KHỚP | `AskBubble.svelte:76-81` bị thay |
| 17 | phím tắt | AC-73.2 dự phòng bằng popup | LỆCH | ADR không giữ popup (V-2) |
| 18 | phím tắt | AC-73.5 "lệnh mới duy nhất là chỉ đọc" cho `ask-ai` | LỆCH nhẹ | Bên cạnh `ask_target` còn cần `ask_ai_hide` (trả tiêu điểm) và hai quyền có điều kiện; mục 5 giải thích từng cái |
| 19 | phím tắt | AC-72.1 trả tiêu điểm khi ẩn | KHỚP | Thực hiện ở Rust qua `ask_ai_hide`; cách làm trên Windows chờ PS-1 |
| 20 | phím tắt | AC-71.9 nhớ trạng thái khi thoát [GIẢ ĐỊNH 7] | LỆCH | ADR chọn không nhớ (V-5) |
| 21 | phím tắt | Mục 4: ADR-19 phương án B bị thay | KHỚP | Đã đánh dấu ở đầu ADR |
| 22 | ảnh | `ai_image_add`, `ai_image_remove`, `ai_image_accept_consent` | KHỚP | Giữ tên spec |
| 23 | ảnh | `ai_image_revoke_consent` ở `main.json` | KHỚP | Mục 5 |
| 24 | ảnh | `AskParams.attach_image_ids` qua `ai_ask` | KHỚP | Theo mẫu `attach_document_ids` (`service.rs:53-66`) |
| 25 | ảnh | Mã lỗi `image_too_many`, `image_too_big`, `image_format`, `image_expired`, `image_consent_required`, `provider_no_vision` | KHỚP một phần | `provider_no_vision` có sẵn theo spec (`error.rs:51-52,77`, chưa mở); các mã còn lại là mới |
| 26 | ảnh | Giới hạn 32 MiB, 4 MiB, 2048, 64 triệu, 400 | KHỚP | `image_prep.rs:9-17` |
| 27 | ảnh | AC-75.3 "RAM không tăng quá 150 MB" | LỆCH | Với 64 triệu điểm ảnh, giải mã cần khoảng 450 MB [SUY LUẬN]; ADR thêm trần thấp hơn cho đường chat (V-9) |
| 28 | ảnh | AC-75.7 PNG từ Windows+Shift+S | CHƯA XÁC MINH | PS-4 |
| 29 | ảnh | AC-75.x JPEG lớn | KHỚP kèm hạn chế | JPEG >4 MiB bị từ chối, không tự thu nhỏ (`image_prep.rs:44-49`) (V-8) |
| 30 | ảnh | AC-77.5 lịch sử cũ chỉ chữ | KHỚP | `service.rs:559-565` |
| 31 | ảnh | AC-77.1 cột số ảnh | KHỚP | Mục 6; tên bảng chờ db-designer |
| 32 | ảnh | AC-76.1 CLI từ chối ảnh | KHỚP | `cli.rs:288-292`; ngoại lệ `codex` chờ PS-11 |
| 33 | ảnh | AC-78.3 miễn đồng ý loopback | CHƯA XÁC MINH | Thân `doc_needs_no_consent` chưa mở; `consented` của Ollama luôn `true` (`settings.rs:127`) có thể che Ollama Cloud |
| 34 | ảnh | AC-78.6 xoá tệp tạm trong mọi trường hợp, dọn lần khởi động kế tiếp | LỆCH | `Drop` bỏ qua lỗi, sweep chỉ xoá >1 giờ và bỏ qua pid hiện tại (`cli.rs:426-429,433-459`); QĐ-8 sửa |
| 35 | ảnh | AC-79.1 không quyền clipboard | KHỚP | QĐ-6 |
| 36 | ảnh | AC-79.2 7 lệnh tài liệu giữ nguyên, lệnh mới vào `ask-ai.json` và `AI_COMMANDS` | KHỚP | `ask-ai.json:23-29`, `ai/mod.rs:19-57` |
| 37 | ảnh | AC-79.3 nhị phân thô, header mime và tên | KHỚP | `api.ts:209-213` |
| 38 | ảnh | AC-79.6 một khay, một đường nhập Rust, sự kiện tới `ask-ai`, không thêm lệnh | KHỚP | QĐ-7; sự kiện `ask-ai://image-added` |
| 39 | ảnh | AC-75.11 hình thu nhỏ data URL ≤160 px | KHỚP | CSP `tauri.conf.json:27` chỉ cho `data:` |
| 40 | ảnh | Chip `img-chip`, khay `img-tray`, `img-consent`, tiền tố i18n `ask.img.*` | KHỚP | Chỉ là tên giao diện, ADR không đổi |
| 41 | ảnh | Spike S1 đến S9 | KHỚP | Hợp nhất S1, S2, S4, S9 vào PS-4, PS-2, PS-11, PS-12; S3, S5 đến S8 không đổi |
| 42 | cả hai | `ask_target` (phím tắt) và quyền `ask-ai.json` (ảnh) | MỚI-NGOÀI-SPEC | Cần thêm `ask_target_set` ở `main.json` (QĐ-2); spec không nói bên nào ghi đích |
| 43 | cả hai | Nút Tóm tắt ở Sessions và khối `askdock` | MỚI-NGOÀI-SPEC | Spec không nhắc; QĐ-2 mục 3 |

## 8. Điểm cần db-designer / ui-designer / developer tuân thủ

| Vai | Điều phải tuân thủ | Nguồn |
|---|---|---|
| db-designer | Hai cột đồng ý ảnh trên `ai_provider_settings`; một cột số ảnh trên bảng tin nhắn; không BLOB, không bảng phím tắt; lấy số `user_version` kế tiếp từ hiện hành | QĐ-9, QĐ-7, mục 6 |
| ui-designer | Vẽ cửa sổ Hỏi AI nổi (390x520, nhận 320x360 đến 560x720; thanh tiêu đề kéo được; nút Ẩn; chỉ báo trạng thái chưa cấu hình AC-69.6), khay ảnh (≤1 hàng 64 px cuộn ngang, AC-74.11), hộp đồng ý ảnh, chip ảnh, toast, mục tray "Hỏi AI", nút Tóm tắt mở cửa sổ nổi, công tắc chia sẻ màn hình và nút Đặt lại vị trí, tab Phím tắt 8 dòng | QĐ-1, QĐ-2, QĐ-5, QĐ-7 |
| developer | Không `WS_EX_NOACTIVATE` cho `AskAi` trên Windows; `ask-ai` là `HideWindow`; cờ ẩn khỏi chụp là tham số của `configure` và `reassert`; `shell/mod.rs` không còn `show_main` cho `ask_ai`; không tạo WebView trong IPC đồng bộ | QĐ-1, QĐ-2 |
| developer | `ai_image_add` là `async` + `spawn_blocking`; lệnh mới thêm đồng thời vào `APP_COMMANDS`, `AI_COMMANDS` và capability; không đặt tên lệnh của `ask-ai` có chữ `shortcut`, `shell-`, `quit`, `autostart`, `api-key`, `core-version` | QĐ-10, `shell/mod.rs:572-587` |
| developer | Kiểm theo thứ tự: id, nhà cung cấp có nhận ảnh, `image_consent`, rồi mới gọi mạng; nhật ký không chứa nội dung ảnh, base64, tên tệp tạm | QĐ-7, AC-78.7 |
| developer | Tệp tạm của `codex`: tiền tố riêng, xoá tường minh trước `Drop`, dọn mồ côi lúc khởi động, test 5 kịch bản bằng CLI giả; `codex` chỉ bật sau PS-11 | QĐ-8 |
| qa-tester | Viết lại bộ e2e popup theo danh sách ở mục 2; thêm test capabilities cho `ask-ai.json` (không có `clipboard-manager:*`, `fs`, `shell`, `dialog`, `http`); test tay theo PS-1 đến PS-12 trên máy thật | mục 2, mục 6 |

## 9. Vấn đề với spec và câu hỏi còn mở

Không tự sửa spec; ghi cho dev-lead và BA.

| Mã | Vấn đề | Đề xuất của ADR |
|---|---|---|
| V-1 | AC-69.1 nói "hành động P2 hiện Chưa gán" trong khi Q3 hoãn `ask_ai_selection` | Bỏ dòng P2 khỏi tab ở bản này; sửa AC-69.1 |
| V-2 | AC-73.2 giữ popup làm dự phòng, mâu thuẫn "thay hẳn popup" | Bỏ dự phòng popup; lỗi mở cửa sổ hiện toast ở cửa sổ chính |
| V-3 | Spec không nhắc khối Hỏi AI nhúng ở chi tiết Phiên (`Sessions.svelte:149-154`) | Chuyển nút Tóm tắt sang mở cửa sổ nổi với cờ `summary` |
| V-4 | AC-71.6 "màn gần nhất"; mã rơi về màn chính (`positions.rs:41-45`) | Giữ "màn chính"; BA xác nhận |
| V-5 | AC-71.9 và [GIẢ ĐỊNH 7]: nhớ trạng thái hiện khi thoát | Không nhớ, luôn ẩn lúc khởi động |
| V-6 | AC-70.9 đòi trường phiên bản mà định dạng hiện có là mảng bộ ba | `{version, items}` đọc được cả dạng cũ |
| V-7 | AC-70.5 phụ thuộc việc macOS báo phím bị chiếm, chưa chắc | Dựa vào nút "Thử phím" ở macOS cho tới khi PS-4 có kết quả |
| V-8 | JPEG >4 MiB bị từ chối, không tự thu nhỏ (`image_prep.rs:44-49`) | Ghi rõ trong thông báo lỗi; thêm bộ giải mã JPEG là việc riêng, ngoài ADR này |
| V-9 | AC-75.3 "không quá 150 MB" không thoả ở 64 triệu điểm ảnh | Trần điểm ảnh riêng cho đường chat, giá trị ước tính, đo ở PS-12 |

Câu hỏi còn mở không chặn thiết kế (developer có thể bắt đầu phần không phụ thuộc):
- Q-ADR-1: luồng `screenshot_translate` đi từ ảnh chụp tới `quick_ocr_translate` như thế nào (chưa mở hai đường này).
- Q-ADR-2: có phát `shell://notice` tới cả `ask-ai` khi nó đang hiện hay không.

## 10. Hạn chế của lần viết này

- Chưa chạy gì trên macOS hay Windows. Mọi hành vi giao diện (tiêu điểm, Cmd+V, Space toàn màn hình, chia sẻ màn hình, hàng đợi foreground của Windows) là [CHƯA KIỂM]; không có số đo nào được nêu như sự thật.
- Chưa mở các tệp ghi ở cuối mục 1; mọi tham chiếu tới chúng chỉ là lời của spec và được đánh dấu "chưa xác minh".
- Các con số cỡ cửa sổ, trần 150 MB, 20 triệu điểm ảnh, 60 giây, 5 giây toast là [GIẢ ĐỊNH] hoặc ước tính, không phải số đo.
- Chủ chưa duyệt Cổng 1. Chưa có thiết kế Figma cho cửa sổ nổi; sơ đồ Figma chưa vẽ.
