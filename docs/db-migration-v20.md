# Migration V20: Hỏi AI gọi Javis bằng token chat (ADR-25, US-100..US-112)

Nhánh `db/v20` (worktree `projects/rlt-db-v20`, tách từ `74678ac` của `integration/v3-r2`, **chưa merge, chưa tag**). Nguồn: `docs/adr-hoi-ai-javis.md` mục 2, 4, 5, 6, 10 (D9 phương án a), 12, 14, 18, 21 (file ADR hiện nằm ở checkout `recorder-live-translate-v3`, chưa commit, nên không có trong nhánh này).

`crates/rlt-store/src/migrate.rs` KHÔNG phải sửa: nó nhúng `docs/schema-v3.sql` và tự cắt theo cặp BEGIN/END. Việc gắn `SchemaVersion` vào mã app thuộc developer (ngoài phạm vi).

## 0. Số migration đã xác minh từ thư mục thật

- Ở `74678ac`, `docs/schema-v3.sql` (file migration duy nhất của dự án, không có thư mục `migrations/` riêng) có các khối `@@MIGRATION 10` đến `19`; khối cuối là 19 (`grep -n "@@MIGRATION" docs/schema-v3.sql`).
- Quét mọi nhánh cục bộ và remote đã fetch (`git show <nhánh>:docs/schema-v3.sql | grep "@@MIGRATION 20 BEGIN"`): **không nhánh nào** có V20. Số 20 còn trống tại thời điểm viết.
- Nếu một nhánh khác (ví dụ nhánh US-33, đồng bộ Drive) chiếm V20 trước khi `db/v20` merge, phải đánh số lại ở file SQL, các assert `user_version` trong `crates/rlt-store/tests/store.rs` và `documents.rs`, và `data-dictionary-v3.md`.

## 1. Đã làm

Khối `-- @@MIGRATION 20` ở cuối `docs/schema-v3.sql` (`user_version` cuối = 20). CHỈ THÊM: 4 bảng, 6 trigger, 2 chỉ mục, 1 dòng cấu hình mặc định, 1 dòng `schema_migrations`. Không dựng lại bảng, không `ALTER` bảng cũ, **không đụng `ai_provider_settings`** (D1).

| ADR | Đối tượng | Chi tiết |
|---|---|---|
| 14, D3 | `javis_ask_brains` | `path` 1..500 [NHẠY CẢM vừa], `path_norm` 1..500 với **UNIQUE** (`uq_javis_ask_brains_path_norm`), `server_path` NULL ban đầu, `verify_state` 4 giá trị, `label` 1..80. Trigger `trg_javis_ask_brains_limit_bi`: trần **10**, lỗi `javis_brain_limit_reached`. |
| 14, D4 | trigger đặt lại | `trg_javis_ask_brains_path_au` (đổi `path_norm` thì brain về `unverified` và xoá ba cờ đồng ý); `trg_javis_ask_settings_url_au` (đổi `base_url` thì xoá các cờ đồng ý và đưa mọi brain về `unverified`, AC-108.3, AC-113.20). Chọn làm bằng trigger, ADR cho phép chọn giữa trigger và mã. |
| 14, D1 | `javis_ask_settings` | Một dòng `id = 1`, tạo sẵn lúc migrate. Đủ các cột ADR liệt kê; `default_brain_id` FK SET NULL. **Không cột token**, chỉ `token_saved`/`token_saved_at`. Không cột `agent_required` (D9 a). |
| 14, D5 | `ai_javis_chats` | PK = FK `ai_conversations` CASCADE; `session_key` 8 ký tự `[a-z0-9]` UNIQUE [NHẠY CẢM]; `session_id_hex` NULL hoặc 32 hex; `brain_id` SET NULL + `brain_path_snapshot`; `agent_snapshot`, `project_snapshot`. Trigger chỉ cho chat `provider = 'javis'`. |
| 14, mục 12 | `ai_javis_turns` | PK = FK `ai_messages` CASCADE; `turn_state` 13 giá trị lấy từ máy trạng thái mục 12; `brain_check` 5 giá trị; `server_brain_seen` [NHẠY CẢM vừa]; `elapsed_ms`, `chars_sent`, `is_verify`. Không cột nội dung. |
| 14 | `schema_migrations` | dòng `version = 20`, ghi chú bắt đầu "ADR-25". |
| 14 | `ai_messages.error_code`, `remote_request_id` | Không đổi bảng (không có CHECK liệt kê); danh sách mã mới ghi vào `data-dictionary-v3.md` mục 3.17. `remote_request_id` để NULL. |

Test: `crates/rlt-store/tests/store.rs` thêm `nang_cap_tu_user_version_19_len_20_giu_du_lieu_cu_tran_10_brain_va_path_norm_duy_nhat`; sửa các assert `user_version` 19 thành 20, danh sách migration thêm 20, số dòng `schema_migrations` 10 thành 11 (cả `store.rs`, `documents.rs`). Test nâng cấp: dựng DB tới V19 có dữ liệu (kể cả chat `provider = 'javis'` kiểu ADR-12), so **từng dòng** mọi bảng cũ trước và sau V20 (bằng nhau, riêng `schema_migrations` thêm đúng 1 dòng), `integrity_check` ok, `foreign_key_check` rỗng; rồi kiểm trần 10 (kể cả `INSERT OR REPLACE`), `path_norm` UNIQUE (INSERT và UPDATE), mọi CHECK, hai trigger đặt lại (kể cả trường hợp đổi địa chỉ và đồng ý trong cùng một UPDATE), CASCADE và SET NULL, chat không phải `javis` bị từ chối, và quét tên cột: không token/secret/content/BLOB.

Tài liệu: `docs/data-dictionary-v3.md` mục 3.17 mới, hàng US-100..US-112 ở mục 6, ba hàng mới ở mục 9 đánh **[NHẠY CẢM]** cho `path` (và `path_norm`, `server_path`, `brain_path_snapshot`), `server_brain_seen`, `session_key`.

## 2. Điểm lệch và điều cần architect cập nhật ADR-25

1. **`provider = 'javis'` không phân biệt được chat token chat với chat webhook ADR-12 và chat nhập từ v2.** ADR D1 nói "provider = 'javis'", nhưng cột này đã có chat cũ (ADR-12, có `conversation_ref`) và `ai_conversations.provider = 'javis'` hiện có sẵn trong DB người dùng. Vì vậy V20 **không** thể ép "chat javis phải có dòng `ai_javis_chats`" bằng trigger trên `ai_messages` (sẽ làm hỏng chat cũ). Cách phân biệt trong V20: **có dòng `ai_javis_chats` = chat token chat**. ADR mục 14 cho phép chọn "trigger hoặc kiểm ở mã": chọn **kiểm ở mã**. Architect nên ghi rõ quy tắc này vào ADR; developer phải rẽ nhánh theo dòng `ai_javis_chats`, không chỉ theo `provider`.
2. **Lượt Verify (D4) và `ai_javis_turns.ai_message_id` NOT NULL.** ADR mục 14 đặt `ai_message_id` là PK và FK `ai_messages` (cột `is_verify` 0/1). Nhưng `ai_messages` cần `ai_conversation_id` và `session_id` NOT NULL, mà Verify chạy từ màn Cài đặt, không có phiên họp. V20 giữ đúng ADR (không tách bảng). Nếu Verify không tạo tin trong một chat thật thì `is_verify = 1` sẽ không bao giờ dùng được; architect cần chốt: (a) Verify không lưu dòng nào ở DB (chỉ cập nhật `verify_state` của brain, bỏ `is_verify`), hoặc (b) Verify tạo chat ẩn gắn một phiên. Chưa đổi gì ở V20; cột `is_verify` vẫn có sẵn nên (b) không cần migration mới.
3. **Ràng buộc thêm so với ADR (phòng thủ, đã có test; architect xác nhận hoặc yêu cầu bỏ):**
   - `base_url` không chứa dạng `://...@` (thông tin đăng nhập). ADR chỉ ghi "không chứa thông tin đăng nhập".
   - `(token_saved = 1) = (token_saved_at IS NOT NULL)`: mã đặt lại cờ thì phải xoá luôn `token_saved_at` (D6 điểm 3, "đặt lại cờ" khi Keychain lệch).
   - `consent_dest_hash` chỉ có khi `consent_version` có; `lan_confirmed_url_hash`, `consent_dest_hash` phải là sha256 hex thường 64 ký tự.
   - `verify_state = 'unverified'` thì `verified_at` và `server_path` phải NULL.
   - `elapsed_ms` cho phép NULL (lượt chưa xong); ADR không nói.
   - `ai_conversations.provider` của chat đã có dòng bám không đổi sang provider khác (`trg_ai_conversations_javis_provider_bu`). Đây là trigger trên bảng cũ nhưng không đổi bảng.
4. **Đã chọn:** trần 10 chạy `BEFORE INSERT` trước khoá UNIQUE, nên khi đã đủ 10 brain, thêm một đường trùng sẽ báo `javis_brain_limit_reached` chứ không phải UNIQUE. Mã app nên kiểm trùng `path_norm` **trước** khi thêm để thông báo đúng; đã ghi trong test.
5. **Chuẩn hoá `path_norm` ở mã, không ở SQL** (D3: bỏ `/` cuối, `\` thành `/`, Windows so không phân biệt hoa thường; không gọi hệ thống tệp). SQL chỉ bảo đảm duy nhất. Không có CHECK về dạng tuyệt đối của `path` (D3 còn [GIẢ ĐỊNH] về đường UNC); thêm CHECK sau này cần dựng lại bảng, nên để mã kiểm.
6. **Hạn chế:** V20 không có "xuống" (down migration), như V16..V19.
7. **Chưa kiểm:** mã app chưa gắn `SchemaVersion` 20 và chưa có mã nào ghi vào bốn bảng mới (thuộc developer). Chưa chạy trên bản sao dữ liệu thật của app đã cài như V19 (máy dev không có DB ở V19; test dùng DB dựng từ V10..V19 có dữ liệu mẫu).

## 3. Kết quả chạy

Lệnh và kết quả: `cargo test -p rlt-store` (6 nhóm, 54 test, 0 lỗi), `cargo test -p rlt-features` (đạt, schema nhúng chung), `cargo clippy -p rlt-store --all-targets -- -D warnings` (exit 0). Output thật dán trong báo cáo của việc (t_5a5ae132a9c9).
