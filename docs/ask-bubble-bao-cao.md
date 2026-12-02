# Báo cáo: Hỏi AI thành nút nổi và popup (ADR-19, T-P1 đến T-P5, T-P7)

Nhánh `feat/ask-bubble` (từ main b87381b). Chưa merge, chưa push, không đụng nhánh .NET.
Phần của chủ: T-P6 (kiểm tay trên máy thật), duyệt và merge, T-P8.

## Đã làm

| Task | Kết quả |
|---|---|
| T-P1 | `src/lib/layers.svelte.ts`: ngăn xếp lớp Esc (capture trên `window`, bỏ qua IME `isComposing`). Chuyển PermWelcome, TermContext, TranscriptPrefs sang dùng nó. 6 test đơn vị. |
| T-P2 | `app.svelte.ts`: `askOpen`, `askMounted`, `askMin`, `askTarget`, `askFocus`, `viewingSession`, `askFabHidden`, `openAskPopup`, `closeAskPopup`, `toggleAskPopup`. `src/lib/ask-target.ts` chọn phiên (chỉ định rõ, đang xem ở màn Phiên, đang ghi, vừa ghi, mới nhất) kèm 3 test. Sessions đặt `app.viewingSession`. |
| T-P3 | `src/lib/AskBubble.svelte` gắn trong `App.svelte`. Nút 44px, popup 360 x tối đa 430, z-index 38 và 46, neo `right:16px`, đáy cách `.foot` 14px (đo `.foot` bằng ResizeObserver). Có thanh thu nhỏ, vòng quay khi đang trả lời, chấm xanh khi có câu trả lời mới. Popup được giữ sống và chỉ ẩn (`hidden` + `inert`), nên bản nháp và câu trả lời đang chạy không mất. `AskAiPopup` thêm `floating`, `busy` (bindable), `focusSeq`, hàng tiêu đề với nút thu nhỏ và đóng. Công tắc ẩn nút nổi ở Cài đặt > Chung (localStorage `rlt.ask.fab.hidden`). |
| T-P4 | Nút ở màn Ghi, mục thanh bên (nay có `aria-expanded`, không đổi màn) và deeplink `ask_ai` đều gọi popup. Bấm ngoài đóng, bấm trong giữ, Esc đóng đúng một lớp (danh sách cuộc trò chuyện trước, popup sau), đóng bằng Esc trả tiêu điểm về nút nổi. Popup không đổi `app.screen`. |
| T-P5 | Chuỗi en và pt-PT: `ask.fab.*`, `ask.pop.*`, `set.gen.askfab(.hint)`. |
| T-P7 | `src/lib/record-store.svelte.ts` giữ trạng thái ghi, các dòng chữ, chữ tạm, mức âm và một bộ đếm 1 giây duy nhất ở cấp ứng dụng. `Record.svelte` chỉ đọc store, kênh sự kiện ghi thẳng vào store, nên đổi màn không làm mất dòng chữ và đồng hồ. Không đổi hợp đồng với Rust. |

Không thêm lệnh Rust, không đổi capability.

## Bằng chứng (chạy trong worktree `/Volumes/Node/rlt-ask-bubble`)

- `cargo test --workspace`: `EXIT=0`, mọi dòng `test result: ok` (ví dụ 168, 158, 93 passed, 0 failed). Rust không đổi so với main.
- `cargo clippy --workspace --all-targets -- -D warnings`: `Finished dev profile`, `EXIT=0`, không cảnh báo.
- `npm run test:unit`: tests 79, pass 79, fail 0 (gồm `layers.test.ts` và `ask-target.test.ts`).
- `npm run test:i18n`: tests 12, pass 12, fail 0. `npm run scan:i18n`: 0 chuỗi cứng.
- `npx vite build`: build thành công.
- Playwright toàn bộ: **216 passed**. Ba dòng "✘" trong log là các test P-02, P-05, P-06 của `known-bugs.spec.ts` (lỗi đã biết, kiểm bằng test.fail), không phải lỗi mới. Spec mới `test/e2e/ask-bubble.spec.ts` (11 test) và `ask-ai.spec.ts` đã cập nhật.

Điều kiện hoàn thành, mỗi ý có test:
- Đang ghi, mở rồi đóng popup: đồng hồ vẫn chạy (lớn hơn lúc trước khi mở) và các dòng chữ giữ nguyên.
- Rời màn Ghi sang Phiên rồi quay lại: còn dòng cũ, có cả dòng đến lúc đang ở màn khác, đồng hồ đi tiếp (T-P7).
- Bấm ngoài đóng, bấm trong (kể cả gõ nháp) giữ mở, nháp còn nguyên khi mở lại.
- Esc: danh sách trước, popup sau; không có lớp nào thì Esc không làm gì.
- Không đè `.foot`, kể cả cửa sổ nhỏ nhất 720x520.
- aria: `role="dialog"` không `aria-modal`, nút có `aria-expanded`, tên truy cập đúng, pt-PT đúng chuỗi.

Ảnh chụp tham chiếu `test/e2e/screenshots/*.png` được sinh lại (nút nổi xuất hiện trong ảnh); không có test so sánh điểm ảnh.

## Lệch so với ADR và những chỗ sửa thêm

- Kích thước, z-index, aria theo mockup khi mockup và ADR khác nhau.
- Mockup có thanh trực tiếp riêng; ứng dụng thật không có, nên neo theo thanh trạng thái `.foot` (nút "Aa").
- Chưa làm nhánh "cửa sổ thấp hơn 420px" của mockup vì cửa sổ nhỏ nhất là 720x520, không đạt tới.
- Sửa thêm ngoài danh sách ADR để Esc đúng một lớp: `WhatsNew.svelte` và chế độ bắt phím của `ShortcutsTab.svelte` cũng dùng ngăn xếp lớp.
- Màn `AskAi.svelte` không còn lối vào (không code nào đặt `screen = "ask"`). Em giữ file để diff nhỏ; đề xuất xoá cùng các khóa `ask.screen.*` ở một lượt riêng.
- Từ popup "Mở Cài đặt" thì popup đóng lại rồi nhảy tới mục Dịch và AI.
- Các mặc định đã dùng cho câu hỏi mở: popup ở góc cửa sổ chính, giữ mục thanh bên, có công tắc ẩn nút nổi.

## Chưa kiểm tra

- T-P6: chạy trên máy thật (macOS, Tauri thật, IME, cửa sổ phụ đề). Mọi bằng chứng Playwright chạy trên lớp Tauri giả.
- Chưa kiểm tay bằng trình duyệt thật: vòng quay `busy` và chấm xanh `ready` chỉ kiểm bằng đọc code, mock không giả lập trả lời chậm. Nhãn hợp lý nhưng chưa có test.
- Ô đổi tên phiên ở màn Phiên vẫn tự bắt Esc, nên khi popup đang mở, Esc đóng popup trước rồi mới tới ô đổi tên.
- Chưa chạy `cargo test` lại sau thay đổi giao diện (Rust không đổi; kết quả lấy từ lần chạy trước trên cùng mã Rust).
- Chưa thử với công cụ đọc màn hình.
