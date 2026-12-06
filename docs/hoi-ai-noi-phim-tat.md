# Hỏi AI nổi và phím tắt: báo cáo triển khai ADR-22

Nhánh `feat/hoi-ai-noi` (từ `feat/integration-r1`). Phạm vi: phần 1 (cửa sổ Hỏi AI nổi thay hẳn popup, QĐ-1, QĐ-2) và phần 2 (họ phím tắt và 2 hành động mới QĐ-3, nối `record_toggle` QĐ-4, toast cho `shell://notice` QĐ-5). **Dán ảnh nằm ngoài phạm vi** (nhánh sau).

Tài liệu gốc: `adr-hoi-ai-noi-phim-tat-dan-anh.md`, spec `spec-phim-tat-hoi-ai-noi.md` (AC-69.5 hoãn sang P2), ghi chú `desktop-hoi-ai-noi-ghi-chu.md`.

## 1. Đã làm

- Cửa sổ Hỏi AI nổi (`ask-ai.html`, Rust `src-tauri/src/ask_ai/mod.rs`, panel mức 26 qua `PanelKind::AskAi` ở `rlt-platform`). Popup cũ (`AskBubble`, pill, nút thu nhỏ) đã bỏ; giao diện chat dùng chung `AskAiPopup.svelte` ở chế độ `floating`.
- 8 phím tắt (thêm `main_toggle` = CommandOrControl+Alt+O và `screenshot_translate` = CommandOrControl+Alt+T), xoá phím, "Chưa gán", khôi phục tất cả, chiếm phím khi trùng, luật 2 phím bổ trợ, chặn tổ hợp hệ điều hành giữ riêng, tạm ngưng phím toàn cục khi đang gán phím, chống lặp 400 ms.
- `record_toggle` có bộ xử lý ở cửa sổ chính (đang ghi thì dừng; chưa ghi thì sang màn Ghi và bắt đầu; thiếu khoá/đồng ý/quyền/nguồn thì `shell_show_main`).
- Toast cho `shell://notice` (hiện ~5 giây, nút đóng, câu chung khi không có chữ, không bao giờ lộ khoá thô).
- Tab Chung: công tắc "hiện khi chia sẻ màn hình" (`ask_ai_prefs_set`) và nút đặt lại vị trí (`ask_ai_reset_position`).
- `ask-ai.json` giữ D-4 (chỉ 7 quyền tài liệu, không thống kê/xoá/thu hồi). `check:caps` qua.
- i18n chỉ `en` và `pt-PT`.

Commit (chỉ nhánh này, không push/merge/tag): `56c7fae`, `50c4dcf`, `a94eead`, `85b941b`, `4a80430`, `301a937`.

## 2. Test cũ chuyển sang cửa sổ nổi (không bỏ test nào)

Các spec popup đã chuyển sang trang `ask-ai.html` bằng helper `rlt.openAsk(...)`: `ask-ai`, `ask-ai-can-trai`, `ask-ai-chi-nut-noi`, `ask-ai-copy`, `ask-ai-doc-consent`, `ask-ai-documents`, `ask-ai-popup-gon`, `ai-summary`, `ai-cli`, `ask-bubble`, `sessions`, `ux-shots`. Điểm đổi hành vi theo thiết kế (QĐ-1):

- Nút thu nhỏ và pill (`ask-pill`) không còn. Thay bằng "bấm ra ngoài KHÔNG ẩn; chỉ Esc hoặc nút đóng gọi `ask_ai_hide`".
- Deeplink `ask_ai` do Rust xử lý; cửa sổ chính chỉ nhận deeplink `settings`.
- Trần cao popup 430 px thành "không vượt khung nhìn".
- Test chuột phải thêm thuật ngữ (B-1) không còn phần popup.
- Test mới: `shortcuts.spec.ts` (13 test, 8 hàng; 9 với `future_action`), `phim-tat-record-toast.spec.ts` (9 test: `record_toggle` 5 ca, toast 3 ca, tab Chung 1 ca).

## 3. Kết quả kiểm tra (đầu ra thật, máy macOS dev, `cargo 1.100.0`, `rustc 1.100.0`, `node v26.13.0`)

### cargo fmt --all -- --check
```
exit=0
```

### cargo clippy --workspace --all-targets -- -D warnings
```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.18s
exit=0 (0 cảnh báo, 0 lỗi)
```

### cargo test --workspace
```
tổng 51 bộ test: passed=1143 failed=0 ignored=1
exit=0
```

### Playwright (npx playwright test, toàn bộ)
```
  204 skipped
  473 passed (53.6s)
chromium: 467 qua; chromium-win: 4 qua (windows.spec); 0 hỏng
```

Ghi chú: 204 test bị bỏ qua có chủ ý, toàn bộ thuộc `ux-shots.spec.ts` (công cụ chụp ảnh, cần `UX_SHOTS=1`); tổng 677 = 473 qua + 204 bỏ qua. `known-bugs.spec.ts` có 2 dòng ✘ là test `test.fail()` (lỗi đã biết P-02, P-06), tổng kết vẫn "6 passed". Riêng `ux-shots` đã chạy thử với `UX_SHOTS=1` cho nhóm `hoi-ai-man`: 12/12 qua, không dòng FAIL (ảnh đã xoá, không đưa vào commit).

### npm run check:caps
```
OK: 96 lenh goi tu api.ts, 96 nam trong manifest va deu duoc cap quyen
OK: quyen cap nhat chi o capabilities/main.json (cua so main), khong cap updater:* / process:*
OK: ask-ai chi co 7 quyen tai lieu can cho upload/xem/gan, khong co quyen thong ke/xoa/thu hoi
```

### npm run scan:i18n
```
Quet 107 tep trong src/ (bo qua locales, i18n)
So chuoi cung tim thay: 0
```

### npm run test:i18n
```
ℹ pass 12
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 340.06175
```

### npm run test:unit
```
ℹ pass 148
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 492.790958
```

### npm run test:api
```
ℹ pass 7
ℹ fail 0
```

### npm run build (kiểm giao diện thay cho `npm run check`)
```
dist/assets/ask-ai-BpkzEQHX.js      47.61 kB │ gzip: 14.68 kB
dist/assets/main-C10rgZib.js       185.05 kB │ gzip: 55.55 kB
dist/assets/core-_fdtH0sv.js       234.56 kB │ gzip: 74.17 kB

✓ built in 389ms
```

**Về "tương đương `npm run check`":** dự án không có script `check`, và `npx tsc --noEmit` đứng riêng không dùng được vì nhiễu cấu hình có sẵn từ trước (TS5097, TS2591, không do thay đổi này). Phép kiểm kiểu thực tế là `npm run build` (Vite + svelte compile) cộng `test:unit`, `test:api`, `test:i18n`, `scan:i18n`. Chưa chạy `svelte-check` vì không có trong `package.json`.

## 4. CHƯA KIỂM (chỉ thử được trên máy thật; chủ chạy theo kịch bản PS trong ADR mục "Spike")

Chưa có kết luận nào dưới đây. Test tự động chỉ kiểm hợp đồng IPC, giao diện và logic thuần; không thay được các điểm này.

| Mã | Cần thử gì | Máy |
|---|---|---|
| PS-1 | Sau phím toàn cục, cửa sổ nổi nhận bàn phím ngay và trả tiêu điểm về app trước khi ẩn. Nhánh Windows bỏ `WS_EX_NOACTIVATE` cho `AskAi` | Windows |
| PS-2 | Panel macOS là key window mà không kích hoạt app đang chạy (3 điều kiện QĐ-6, trừ phần dán ảnh) | macOS |
| PS-3 | Mức 26 và `collectionBehavior` trên Space toàn màn hình của Zoom/Teams/Meet | macOS |
| PS-4 | macOS Carbon `RegisterEventHotKey` có báo khi app khác giữ phím không (nếu không thì AC-70.5 chỉ báo được khi đăng ký thất bại rõ ràng) | macOS, Windows |
| PS-5 | Câu trả lời đang chảy khi cửa sổ ẩn 30 giây: hiện lại đủ chữ, không mất, không lặp | Cả hai |
| PS-6 | `record_toggle` khi cửa sổ chính ẩn: `Record` có dựng và `start()` chạy; nếu không, lùi về `shell_show_main` | Cả hai |
| PS-7 | Cửa sổ không viền: kéo bằng thanh tiêu đề, đổi cỡ bằng cạnh trong 320x360 đến 560x720 (nếu cần thì thêm quyền `start-resize-dragging`) | Cả hai |
| PS-8 | Bàn phím pt-PT: Ctrl+Alt+L, R, O, T có sinh ký tự (AltGr) không; nếu có thì đổi họ phím | Windows |
| PS-9 | Công tắc "hiện khi chia sẻ màn hình" và `reassert` sau đổi Space; cửa sổ có thật vắng trong chia sẻ Zoom/Teams | Cả hai |
| PS-10 | Từ lúc bấm phím đến lúc có con trỏ trong ô nhập ≤ 300 ms (AC-71.1) | Cả hai |

PS-11 và PS-12 thuộc nhánh dán ảnh, không làm ở đây.

**Windows chưa được biên dịch.** `cargo check --target x86_64-pc-windows-msvc` không chạy được trên máy này vì `libsqlite3-sys` cần trình biên dịch C chéo. Mọi mã `#[cfg(windows)]` (`rlt-platform/src/panel.rs`, nhánh Windows của cửa sổ Hỏi AI) mới chỉ được đọc lại, chưa qua `rustc`. CI trên Windows phải là cổng đầu tiên.

## 5. Chưa làm hoặc lệch so với ADR (nêu thẳng)

- **Q-ADR-1:** `screenshot_translate` chỉ hiện cửa sổ chính và phát thông báo "đang chờ"; luồng chụp, OCR, dịch chưa nối. Cần quyết định của chủ về phạm vi.
- Huy hiệu Hỏi AI trên nút tròn hoặc khay (AC-72.2): chưa làm.
- Cảnh báo mềm của phím và nút "Thử phím" (AC-70.x phần mềm): chưa làm. Danh sách tổ hợp bị cấm cứng được kiểm ở giao diện (`src/lib/accel.ts`), Rust vẫn là cổng cuối.
- Thêm 2 lệnh ngoài ADR: `ask_ai_open_settings` và `shell_show_main` (cả hai đã có quyền, `check:caps` qua). Cửa sổ chính xử lý deeplink `settings`.
- Cửa sổ nổi không có nút thu nhỏ (theo QĐ-1).
- Còn khoá locale không dùng: `ask.fab.busy`, `ask.fab.ready`, `ask.pop.bg`, `ask.pop.answering`, `ask.pop.ready`, `ask.pop.restore` (không gây lỗi; dọn ở lượt sau).
- Ảnh chụp tham chiếu `test/e2e/screenshots/ghi-dang-ghi.png` bị chạy test ghi đè; tôi đã khôi phục bản gốc, không đưa vào commit.

## 6. Việc để chủ

1. Thử trên máy thật theo bảng PS ở mục 4, đặc biệt PS-1, PS-2, PS-6 trước (quyết định hướng đi nếu hỏng).
2. Quyết định Q-ADR-1 (phạm vi `screenshot_translate`).
3. Quyết định merge, tag và bản cài; đẩy CI Windows để biên dịch nhánh Windows.
4. Sau đó mới mở nhánh dán ảnh.
