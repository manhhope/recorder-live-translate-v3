# Báo cáo Hỏi AI qua Javis (ADR-25): lõi Rust và lệnh Tauri

Nhánh `feat/hoi-ai-javis`, tách từ `db/v20` tại 90a9a13. Phạm vi: lõi Rust và lệnh Tauri, KHÔNG có giao diện Svelte.
Không dùng Javis thật, không dùng token thật, không đọc file `.javis-*-token`. Mọi test chạy với máy chủ Javis giả trên 127.0.0.1.

## Cơ chế đẩy sự kiện và điểm rẽ nhánh

- Cơ chế đẩy sự kiện: `tauri::ipc::Channel<StreamUpdate>` (tham số `on_update` của `ai_ask` / `ai_retry`, src-tauri/src/ai/mod.rs). Không thêm quyền `core:event` rộng.
- `StreamUpdate` có thêm trường `kind`: `text` (mặc định, giữ hành vi cũ), `status`, `still_working`, `brain_check`.
- Điểm rẽ nhánh: ngay đầu `AiService::ask` và `AiService::retry` (crates/rlt-ai/src/service.rs). Rẽ sang nhánh Javis khi `provider == Javis` hoặc cuộc trò chuyện đã có dòng `ai_javis_chats`. Lệnh Tauri `ai_ask` / `ai_retry` không đổi chữ ký.
- `ai_cancel` dùng cờ huỷ toàn cục sẵn có (`CancelFlag`). Nhánh Javis kiểm cờ mỗi 250 ms nên huỷ dừng trong chưa tới 1 giây (có test).
- `ProviderKind::Javis` KHÔNG nằm trong `ProviderKind::ALL`, nên danh sách nhà cung cấp và `ai_provider_settings` không đổi.

## Đã làm

1. Crate `crates/rlt-javis-ask` (logic thuần, 70 test): phân loại địa chỉ, dựng form, parser SSE, chuẩn hoá và so sánh đường dẫn brain, khoá phiên `cli:rlt-<8 a-z0-9>`, khung dữ liệu chặn thẻ đóng giả, máy trạng thái lượt, ánh xạ lỗi.
2. `SecretKind::JavisAskToken` (rlt-secrets). Đồng bộ Javis (`rlt-features/javis_sync.rs`) dùng chung `classify_base_url` với `UrlRules::SYNC`.
3. Lớp I/O trong `crates/rlt-ai/src/javis_ask.rs`: reqwest `redirect(none)`, `set_sensitive` cho header Authorization, chỉ 4 đường dẫn (`/chat/stream`, `/sessions*`, `/version`, `/health`), hạn 900 s (+5 s), 1 lượt đồng thời mỗi chat, 6 lượt mỗi phút, tự đóng ngay sau gói `response`.
4. 13 lệnh `javis_ask_*` (src-tauri/src/ai/javis.rs), có trong `APP_COMMANDS` và `capabilities/main.json`, KHÔNG ở cửa sổ phụ nào.
5. Ghép phiên D5 (dấu `[rlt-<khoá>]` ở tin đầu, ghép qua `GET /sessions`, dự phòng `GET /sessions/search`, chỉ giữ id đã ghép), Verify brain D4 (tin cố định, không kèm dữ liệu cuộc họp), kiểm brain bằng `GET /sessions/{id}` sau mỗi lượt, brain sai chặn lượt kế tiếp.
6. Chuỗi i18n chỉ en và pt-PT: `ai.err.javis_*`, `ask.jv.*`, `set.javis.ask.*`.
7. `scripts/check-capabilities.mjs` mở rộng: báo THỪA quyền `allow-javis-ask-*` ở cửa sổ phụ, báo lỗi khi api.ts gọi `javis_ask_*` không có trong manifest, bắt buộc đủ đúng 13 lệnh và đủ quyền ở main.json.

## Bằng chứng (output thật)

- `cargo clippy --workspace --all-targets -- -D warnings`: exit 0, không cảnh báo.
- `cargo test --workspace`: exit 0, tổng 1357 test qua, 0 hỏng (69 dòng ghi "ignored" là các bài ignore sẵn có của repo, không phải của việc này).
  - `crates/rlt-ai/tests/javis_ask.rs`: 28 test qua với máy chủ Javis giả. Kịch bản: SSE thường, gói lạ bị bỏ qua, 3 gói hỏng liên tiếp, ngắt kết nối giữa chừng, im lặng (còn làm việc rồi hết hạn), `ok:false`, 400/401/403/429/500/503 (không thử lại), 3xx với máy thứ hai nhận 0 yêu cầu, lọc khoá phiên, brain sai và chặn lượt kế, huỷ dưới 1 giây, tự đóng sau `response` khi máy chủ còn giữ kết nối, 1 lượt đồng thời, 6 lượt mỗi phút, ảnh và phiên khác bị từ chối khi chưa chạm mạng, mất đồng ý thì không gửi gì, đổi brain mặc định hoặc địa chỉ thì mất đồng ý, mở Cài đặt = 0 lần đọc Keychain, token canary, phiên canary `CANARY-PHIEN` với 50 phiên.
  - `rlt-app`: `thirteen_commands_in_manifest_and_main_json_only` và `no_command_returns_the_token_and_source_never_reads_it` qua.
- `npm run check:caps`: exit 0 (xem dòng cuối "OK: 13 lenh javis_ask_*...").
- Chứng minh check:caps bắt quyền thừa: thêm tạm `allow-javis-ask-set-token` vào ask-ai.json, chạy, kết quả `THUA quyen javis_ask_* ngoai main.json: ask-ai.json: allow-javis-ask-set-token` và exit 1. Thêm tạm một lệnh `invoke("javis_ask_khong_co")` vào api.ts, kết quả `api.ts goi lenh javis_ask_* khong co trong APP_COMMANDS` và exit 1. Đã hoàn lại cả hai.
- `npm run scan:i18n`: 0 chuỗi cứng. `npm run test:i18n`: 12/12 qua (chạy qua symlink tạm tới node_modules của bản v3, đã gỡ; worktree này chưa có node_modules).

## Điều kiện hoàn thành

- (a) Có crate `rlt-javis-ask`, `SecretKind::JavisAskToken`, 13 lệnh ở APP_COMMANDS và main.json, không có Svelte UI mới.
- (b) Output thật đủ xanh, check:caps bắt được quyền thừa.
- (c) Test máy chủ giả và canary: token không có trong DB, lỗi, sự kiện đẩy ra giao diện, DTO cài đặt và trạng thái; phiên khác và `files`/`ctx_path` của máy chủ không lọt ra.
- (d) Không dùng Javis thật hay token thật; có test khung chặn thẻ đóng giả (`fake_closing_tag_in_data_cannot_escape_the_frame`); không dùng `agent_required` (có test).
- (e) Báo cáo này.

## Lệch so với ADR và xung đột cần chủ quyết

- ADR có đoạn liệt kê 4 lệnh `javis_ask_*` cho `ask-ai.json`; đề bài giao việc nói CHỈ main.json. Đã làm theo đề bài. Hệ quả: cửa sổ Hỏi AI nổi (`ask-ai`) chưa gọi được `javis_ask_status`, `accept_consent`, `verify_brain`, `use_brain_anyway`. **Đã quyết (D-4, chủ 2026-12-06) và đã làm ở nhánh `feat/hoi-ai-javis-ui`:** cấp đúng 4 lệnh đó cho ask-ai; check:caps báo THỪA với mọi lệnh `javis_ask_*` khác ở ask-ai và cửa sổ phụ. Xem `docs/hoi-ai-javis-ui-bao-cao.md`.
- Lớp I/O (reqwest và truy cập DB) nằm ở `rlt-ai/src/javis_ask.rs` thay vì lớp mỏng trong src-tauri, để test được với máy chủ giả cục bộ. src-tauri chỉ giữ 13 lệnh.
- Verify brain không có dòng tin nhắn nên không có dòng `ai_javis_turns`; kết quả ghi vào dòng brain (`verify_state`).
- Test im lặng và hạn chót dùng thời gian ngắn cấu hình được (`set_javis_timings`), không dùng đồng hồ giả; đường 900 s thật chưa chạy.
- `on_ev` của luồng SSE đổi thành `dyn FnMut(Ev) + Send` để lệnh Tauri biên dịch được.
- `ProviderKind::Javis` thêm nhánh vào `rlt-quick/src/ocr_ai.rs` (chỉ để `match` đầy đủ; Javis không bao giờ đọc ảnh).

## Chưa kiểm (không được coi là xong)

- Chưa chạy với Javis thật: hình dạng thật của `/sessions` và định dạng `created_at` chưa biết (spike S-T2 chưa chạy; parser đang dung nạp nhiều dạng). Spike S-T3, S-T5 chưa chạy.
- Giới hạn 120.000 ký tự của một tin nhắn chưa xác minh với máy chủ thật.
- Chưa thử trên Windows. Chưa thử Keychain thật (test dùng kho trong bộ nhớ).
- Chưa kiểm hành vi thật "brain sai thì máy chủ im lặng dùng brain mặc định" (chỉ mô phỏng bằng `GET /sessions/{id}` báo brain khác).
- Tham chiếu tài liệu (doc refs) chưa ánh xạ cho Javis. Chưa có giao diện Svelte nên chưa kiểm bằng mắt, chưa kiểm VoiceOver.
- `/sessions/{id}` có trả đường dẫn brain dưới khoá nào (`brain` hay khoá khác) là giả định từ spike, cần xác minh khi có Javis thật.
