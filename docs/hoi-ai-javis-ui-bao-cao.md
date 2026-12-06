# Báo cáo giao diện "Hỏi AI qua Javis" (ADR-25, US-103..108)

Nhánh `feat/hoi-ai-javis-ui` (rẽ từ `feat/hoi-ai-javis` 1471743), worktree `projects/rlt-hoi-ai-javis-ui`. Developer, 2026-12-06. Chưa merge, chưa tag, chưa build phát hành. Không dùng Javis thật, không token thật, không đọc file `.javis-*-token`.

## 1. Đã làm

**Cài đặt, tab Javis: thẻ "Ask AI through Javis"** (`src/screens/AskJavisCard.svelte`, gắn trong `JavisTab.svelte`)
- Địa chỉ máy chủ, lưu có kiểm IP thật; mạng nội bộ (http) hỏi xác nhận ngay trong luồng lưu (không thêm bước, quyết định F-2): thử `javis_ask_save_config(lanAck=false)`, gặp `javis_lan_confirm_required` mới mở hộp, đồng ý thì gọi lại với `lanAck=true`. `http://example.com` bị chặn bằng `javis_url_insecure`.
- Token: ô nhập một chiều, hộp "token mở mọi brain" trước khi lưu, sau khi lưu ô nhập biến mất và chỉ còn "Token saved" + "Remove token". Webview không bao giờ nhận lại token.
- Danh sách brain (tối đa 10): thêm, sửa, xoá có xác nhận, đặt mặc định, nhãn trạng thái chưa xác minh / đã xác minh / sai brain, kiểm đường dẫn tuyệt đối, báo trùng, báo tên quá ngắn. Brain đầu tiên tự thành mặc định.
- Agent và Project: tuỳ chọn, để trống lưu `null`.
- Test connection: ok / không có phiên bản / 401 / 403 / 5xx / mất mạng / agent không thấy; 429 khoá nút 60 giây có đếm ngược (đếm ở phía giao diện).
- Verify brain: hộp đồng ý nêu đường dẫn, kết quả đã xác minh / sai brain (kèm "Use this brain") / chưa xác nhận.
- Hộp cố định "This token can open every brain on this Javis server, not only the one you choose here." và dòng nhắc "Javis keeps its own record..." luôn hiện. Có dòng "Javis answers text only" và "full answer at once".

**Cửa sổ Hỏi AI** (`src/ai/AskAiPopup.svelte`, `src/ai/JavisSheets.svelte`)
- Nhà cung cấp "Javis (your assistant)" với nhãn "Runs on your Javis", chip brain, chuyển nhóm nhà cung cấp thì mở chat mới.
- Hộp đồng ý: năm ý của AC-108.2 cộng quyền `full` và vết ghi; từ chối thì quay lại nhà cung cấp trước, không gửi gì.
- Dòng chờ **thay thế** nhau (một dòng duy nhất), sau 60 giây đổi thành "Still working" kèm nút "Cancel waiting"; huỷ chờ hiện "Cancelled" kèm ghi chú Javis có thể vẫn đang chạy, có "Try again" nếu thử lại có ích.
- Nhãn "Agent: {slug}" (chỉ khi có đặt), thẻ xanh "Brain: X confirmed", cảnh báo đỏ sai brain (kèm đường máy chủ báo và "Use this brain"; câu trả lời không được lưu), cảnh báo vàng chưa xác nhận (kèm nút Verify brain), hộp "Verify first / Send anyway".
- Ảnh, tệp, thêm session: tắt (menu đính kèm `aria-disabled`, dán ảnh bị chặn có thông báo, request luôn gửi `attach_*_ids: []`). Chỉ chữ.
- Không streaming giả, không hiệu ứng gõ: câu trả lời đến một lần (`text`), có test quan sát DOM chứng minh không có tiền tố nào của câu trả lời xuất hiện trước bản đầy đủ.
- Lỗi hiện bằng chữ của khoá i18n (`ask.jv.err.*`, `ai.err.javis_*`), không bao giờ là chữ thô từ máy chủ.

**Nối 13 lệnh `javis_ask_*` và `StreamUpdate`** (`src/ai/api.ts`): 13 hàm bọc, kiểu DTO; `ai_ask` nhận thêm các loại `status`, `still_working`, `brain_check` qua Channel.

## 2. D-4 và ADR-21 (cho reviewer kiểm lại)

**D-4 (quyết định của chủ, 2026-12-06).** Cửa sổ `ask-ai` được gọi ĐÚNG 4 lệnh: `javis_ask_status`, `javis_ask_accept_consent`, `javis_ask_verify_brain`, `javis_ask_use_brain_anyway`. Không lệnh nào trong bốn lệnh này trả token hay cấu hình. 9 lệnh còn lại (`get_config`, `save_config`, `set_token`, `clear_token`, `brain_save`, `brain_remove`, `brain_set_default`, `test_connection`, `revoke_consent`) chỉ có ở `main.json`. Các cửa sổ phụ khác (`overlay`, `quick-toolbar`, `quick-translate`, `capture-overlay`, `region-capture`) không có lệnh `javis*` nào.

Hệ quả đã xử lý:
1. `AskStatusDto` thêm ba trường CHỈ ĐỂ HIỂN THỊ: `default_brain_label`, `default_brain_path`, `agent` (không có token, không có địa chỉ máy chủ, không có `project`).
2. `StreamUpdate` thêm `detail` (tuỳ chọn): với `brain_check` kiểu `mismatch`, `detail` là đường dẫn brain do máy chủ báo, để "Use this brain" truyền vào `javis_ask_use_brain_anyway(brainId, serverPath)` mà không cần `get_config`. Các loại khác để trống.
3. Thẻ trạng thái brain trên từng tin và đường sai brain chỉ sống trong bộ nhớ của lần mở popup hiện tại (không lưu DB).
4. Cửa sổ Hỏi AI không có đường vào Cài đặt Javis ngoài nút "Open Settings" (mở cửa sổ chính, lệnh `ask_ai_open_settings` đã có).

**ADR-21 (điểm tuân thủ của developer, đã áp dụng):**
- Token chỉ qua `javisSetToken` (một chiều), không DTO nào có trường token (unit test quét `api.ts` và mã nguồn thẻ), webview không bao giờ nhận lại token.
- Lệnh cấu hình và bí mật chỉ ở `main.json`; `check:caps` bắt quyền thừa (mục 5 cho thấy THỪA thật).
- Chỉ chữ ở v1, không ảnh/tệp, không chữ chạy từng phần, không streaming giả (D8).
- Chuỗi giao diện chỉ en và pt-PT, không em dash, không tiếng Việt trong UI (`scan:i18n` 0 phát hiện).
- Câu "token mở mọi brain" cố định và dòng nhắc luôn hiện; không câu nào ngụ ý token gắn một brain.
- Hiện đủ: cảnh báo đỏ sai brain, vàng chưa xác nhận, "Still working" 60 giây, nút huỷ, nhãn Agent, hộp "Verify first / Send anyway", hộp đồng ý (năm ý + quyền `full` + vết ghi), thông báo "xoá chat ở đây không xoá ở Javis".

Đã sửa test cũ phản ánh tiền đề cũ ("ask-ai không có quyền javis nào"): `session::tests::javis_commands_are_main_window_only` (`src-tauri/src/session/mod.rs`) nay khẳng định `ask-ai.json` có đúng bốn quyền `allow-javis-ask-*` và các cửa sổ phụ khác không có quyền `javis` nào.

## 3. Lệch so với mockup và ADR

Đổi tên khoá i18n so với danh sách mockup (các khoá cũ đã bỏ vì không còn nơi dùng):

| Khoá cũ (từ lõi Rust) | Khoá dùng |
|---|---|
| `ask.jv.status.thinking` | bỏ; dòng chờ lấy chữ từ `status` của máy chủ qua `ask.jv.status_line` |
| `ask.jv.brain.match` / `.mismatch` | `ask.jv.brain_ok`, `ask.jv.wrong_brain`, `ask.jv.wrong_brain_tag` |
| `ask.jv.use_anyway` | `ask.jv.use_brain` |
| `set.javis.ask.brains` | `set.javis.ask.brain` |
| `set.javis.ask.verify` | `set.javis.ask.verify_title` và `ask.jv.verify_brain` |
| `set.javis.ask.guide` (ADR 15) | `set.javis.ask.token_guide`, `set.javis.ask.agent_guide` |

Khoá thêm: `ask.jv.brand` ("Javis") và `set.javis.ask.addr_ph` (placeholder địa chỉ) để `scan:i18n` không báo chuỗi cứng. Không dùng: `set.javis.ask.agent_required` (Agent là tuỳ chọn theo chủ), `ask.jv.consent.overlap` (có trong locale nhưng chưa hiển thị, xem mục 4).

Khác với mockup: nút trong thẻ cho phép xuống dòng (ghi đè `white-space:nowrap` của `.btn`) để chữ pt-PT dài không tràn.

## 4. Giới hạn đã biết

- Thẻ kiểm brain trên từng tin và đường sai brain chỉ ở bộ nhớ của lần mở popup này (mở lại lịch sử sẽ không còn thẻ).
- Dòng đồng ý "overlap" (`ask.jv.consent.overlap`) chưa hiển thị.
- Chế độ tóm tắt tắt với Javis. Tài liệu Rust vẫn nhận kỹ thuật nhưng giao diện chặn.
- Không có `svelte-check` trong dự án; `vite build` không kiểm kiểu. Kiểu của `.ts` chỉ được chạy qua `node --test` (loại bỏ kiểu) và Playwright.

## 5. Chưa kiểm được (không được coi là xong)

- Giao diện thật trên Windows và macOS (mới chạy Chromium headless với lớp Tauri giả). Chưa kiểm VoiceOver / đọc màn hình.
- Chưa chạy với Javis thật: giả định ADR-18 (một lượt `one_way`, hình dạng `/sessions`, khoá đường brain) và hành vi "brain sai thì máy chủ dùng brain mặc định" chưa xác minh.
- Đếm ngược 60 giây của Test connection và 60 giây "Still working" được kiểm bằng sự kiện giả (`rlt.jvStill()`), không chờ đồng hồ thật; hạn chót 900 giây thật chưa chạy.
- D-4 cần reviewer kiểm lại (phía Rust và `check:caps`); chủ cần xem giao diện thật.

## 6. Bằng chứng (output thật, chạy trong worktree)

`cargo clippy --workspace --all-targets -- -D warnings`:
```
    Checking rlt-ai v3.0.5 (.../crates/rlt-ai)
    Checking rlt-quick v3.0.5 (.../crates/rlt-quick)
    Checking rlt-app v3.0.5 (.../src-tauri)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.28s
```
(lần chạy đầy đủ trước đó: `EXIT 0`).

`cargo test --workspace`: `EXIT 0`, mọi dòng `test result: ok`; gói app: `263 passed; 0 failed; 1 ignored` (gồm `session::tests::javis_commands_are_main_window_only` đã cập nhật theo D-4). Lần chạy đầu bắt được đúng test cũ đó ("ask-ai.json khong duoc co quyen javis"), đã sửa rồi chạy lại xanh.

`npm run test:unit`: `tests 177, pass 177, fail 0`.

Playwright đầy đủ (`npx playwright test`, hai project chromium và chromium-win): **616 passed, 0 failed, 204 skipped**. 204 skipped là toàn bộ `ux-shots.spec.ts` (công cụ chụp ảnh, chỉ chạy khi `UX_SHOTS=1`, có sẵn từ trước). Hai dòng `✘` trong `known-bugs.spec.ts` là các test "lỗi đã biết" đánh dấu mong đợi thất bại, tính vào số passed, có sẵn từ trước. `ask-javis.spec.ts`: 41 test (en và pt-PT) đều qua.

`npm run check:caps`:
```
OK: 99 lenh goi tu api.ts, 99 nam trong manifest va deu duoc cap quyen
...
OK: 13 lenh javis_ask_* co trong manifest, du quyen o main.json; ask-ai co dung 4 (status, accept_consent, verify_brain, use_brain_anyway); khong quyen thua o cua so phu (giao dien goi 13 lenh)
```
Thử cấp thừa (đã hoàn lại ngay): thêm `allow-javis-ask-get-config`, `allow-javis-ask-set-token` vào `ask-ai.json` và `allow-javis-ask-status` vào `overlay.json`:
```
THUA quyen javis_ask_* ngoai main.json (ask-ai chi duoc 4 lenh cua D-4): ask-ai.json: allow-javis-ask-get-config | ask-ai.json: allow-javis-ask-set-token | overlay.json: allow-javis-ask-status
exit=1
```

`npm run scan:i18n`: `Quet 118 tep trong src/ ... So chuoi cung tim thay: 0`. `npm run test:i18n`: `pass 12, fail 0`.

### Các điều kiện hoàn thành, kiểm ở đâu
- Token không bao giờ về webview, giao diện chỉ hiện "Token saved": `ask-javis.spec.ts` "token chi di mot chieu" (chuỗi mồi `FAKE-ASK-TOKEN-...` không có trong DOM, localStorage, sessionStorage, giá trị trả về của `get_config`, `status`, `test_connection`) và `javis-ui.test.ts` (quét `api.ts` và thẻ).
- Agent tuỳ chọn: test "brain: them, ... Agent va Project la tuy chon" (`agent: null, project: null` khi để trống).
- Không hiệu ứng gõ: test "brain chua xac minh ..." (MutationObserver, không tiền tố nào của câu trả lời xuất hiện).
- Cửa sổ Hỏi AI chỉ gọi trong bốn lệnh: test "D-4: cua so Hoi AI chi goi dung 4 lenh javis_ask_*".
- pt-PT không tràn nút: "the pt-PT khong tran nut" (thẻ Cài đặt ở 640 và 460 px) và "cua so nho 360x480" (hộp đồng ý, xác minh trước, sai brain).

### Ảnh chụp
`docs/hoi-ai-javis-ui-img/` (41 ảnh, en và pt-PT): thẻ Cài đặt trống, xác nhận token, đã lưu token, xác nhận LAN, danh sách brain, test ok và 429, hộp Verify, kết quả sai brain; cửa sổ Hỏi AI: đồng ý, chưa cấu hình, hỏi "Verify first", đang chờ, "Still working", câu trả lời, đã huỷ chờ, sai brain, chưa xác nhận, menu đính kèm tắt, 360x480.

## 7. Phần để chủ làm
Xem giao diện thật trên Windows hoặc macOS và kiểm lại D-4; duyệt, merge, tag, phát hành; thử với Javis thật và token thật.
