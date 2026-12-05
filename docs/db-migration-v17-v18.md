# Migration V17 và V18: đối chiếu với ADR-23 và ADR-22

Nhánh `db/v17-v18` (tách từ `feat/integration-r1`). Nguồn: `docs/adr-dong-bo-javis.md` (ADR-23, mục 5, 6, 11, 15) và `docs/adr-hoi-ai-noi-phim-tat-dan-anh.md` (ADR-22, mục 6, QĐ-7, QĐ-9). Hai file ADR hiện còn chưa commit ở checkout `recorder-live-translate-v3`.

Đã làm: khối `-- @@MIGRATION 17` và `18` ở cuối `docs/schema-v3.sql` (`user_version` cuối = 18). `crates/rlt-store/src/migrate.rs` KHÔNG cần sửa: nó nhúng cả file bằng `include_str!` và tự cắt theo cặp BEGIN/END, nên nhận cả hai khối.
**V19 (thêm session vào Hỏi AI) CHƯA làm**, chờ ADR.

## V17: `javis_sync_blocks` và cấu hình Javis

| ADR | Cột / đối tượng | Kiểu và ràng buộc đã chọn | Ghi chú |
|---|---|---|---|
| M1 | khóa | `PRIMARY KEY (session_id, block_start, part)`, `WITHOUT ROWID` | gồm `part` (T2) |
| M1 | `session_id` | TEXT NOT NULL, FK `sessions` ON DELETE CASCADE | M6, cascade theo phiên |
| M1 | `block_start` | TEXT NOT NULL, độ dài 10..40 | ISO 8601 giờ địa phương (ADR mục 8, không nêu kiểu) |
| M1, M7 | `part` | TEXT NOT NULL DEFAULT '' CHECK IN ('', 'b', 'c') | |
| M1, M7 | `state` | TEXT NOT NULL DEFAULT 'dirty' CHECK 5 giá trị | `dirty, inflight, waiting_network, failed, delivered` |
| M1 | `desired_hash` | TEXT NOT NULL DEFAULT '', rỗng hoặc 64 ký tự hex | có lưu bền (ADR cho db-designer cân nhắc) |
| M1, M7 | `delivered_hash` | TEXT NOT NULL DEFAULT '', rỗng hoặc 64 hex | rỗng = chưa gửi (M7) |
| M1 | `gen` | INTEGER NOT NULL DEFAULT 1, >= 1 | mục 6.1 |
| M1 | `first_seq`, `last_seq` | INTEGER NOT NULL, `first_seq >= 1`, `last_seq >= first_seq` | |
| M1 | `line_count` | INTEGER NOT NULL DEFAULT 0, >= 0 | |
| M1 | `split_seqs` | TEXT NOT NULL DEFAULT '[]', JSON array | |
| M1 | `final` | INTEGER NOT NULL DEFAULT 0, IN (0,1) | |
| M1, M7 | `attempts` | INTEGER NOT NULL DEFAULT 0, >= 0 | |
| M1 | `next_try_at` | TEXT, NULL = đến hạn | lưu bền (mục 5.1, 6.4) |
| M1 | `last_error_code`, `last_http_status` | TEXT 1..60 / INTEGER 100..599, đều NULL được | chỉ mã, không thân phản hồi |
| M1 | `updated_at`, `delivered_at` | TEXT NOT NULL / TEXT | |
| M1 | nội dung đã gửi, token | KHÔNG có cột nào | T1; test kiểm tên cột không chứa `token`, `content`, không BLOB |
| M2 | chỉ mục | `idx_javis_sync_blocks_due (state, next_try_at)` | xem điểm lệch 2 |
| M3 | phát hiện dòng đổi | hướng (b), cột `last_seq`, `line_count`, `last_probe_at` trong hàng đợi | xem điểm lệch 3 |
| M4 | đẩy bù | `settings.javis_backfill_session_id` (FK SET NULL), `_total`, `_done` (`<= total`), `_started_at` | cột trong bảng cấu hình |
| M5 | khóa `javis.*` | cột `settings.javis_*`: `enabled` (mặc định 0), `base_url` (<=500), `hook_id` (<=200), `brain_label` (<=200), `interval_sec` (5..60, mặc định 15), `block_minutes` (IN 10,15,20,30,60, mặc định 30), `send_title` (mặc định 1), `consent_version`, `consent_url_hash` (64 hex, đi cặp với `consent_version`) | xem điểm lệch 1. Không có cột token |
| M5 | `javis.send_speaker_names` | không thêm cột | tái dùng công tắc người nói sẵn có (ADR cho phép) |
| M6 | dọn dẹp | cascade theo phiên đã có; Ngắt kết nối = `DELETE FROM javis_sync_blocks` + đặt lại cột `javis_*` | logic ở mã app, không thuộc migration |
| M8 | `user_version` | 17 rồi 18, mỗi khối ghi một dòng `schema_migrations` | |

## V18: ảnh trong Hỏi AI

| ADR-22 | Cột | Kiểu và ràng buộc | Ghi chú |
|---|---|---|---|
| mục 6 mục 1, QĐ-9 | `ai_provider_settings.image_consent_version` | TEXT, NULL = chưa đồng ý | mô phỏng `doc_consent_version` |
| mục 6 mục 1, QĐ-9 | `ai_provider_settings.image_consented_at` | TEXT, CHECK cặp NULL cùng `image_consent_version` | mô phỏng V16 |
| mục 6 mục 2, QĐ-7 | `ai_messages.image_count` | INTEGER NOT NULL DEFAULT 0, kiểm kiểu integer, 0..4, và `image_count = 0 OR role = 'user'` | bảng tin nhắn lịch sử là `ai_messages` (ADR chưa xác định tên); xem điểm lệch 4 |
| QĐ-7 | BLOB, hình thu nhỏ, đường dẫn | không có | test kiểm không có cột BLOB trên `ai_messages` |
| QĐ-3 | bảng `hotkeys` | giữ nguyên | ADR nói không migration |

## Các điểm lệch so với ADR và lý do (cần Chủ hoặc Reviewer duyệt)

1. **Khóa `javis.*` thành cột trong `settings`.** ADR M5 nói "chỉ khoá, không bảng mới", nhưng `settings` thực tế là bảng một hàng theo cột (không phải key-value), nên mỗi khóa thành cột `javis_*` có CHECK. Cách khác (bảng key-value mới) bị loại vì trái "không bảng mới". Đổi lại, thêm khóa sau này cần migration. Mặc định `javis.block_minutes` = 30 theo mục 8.2 của ADR (ADR M5 ghi "mặc định theo chủ chốt H2", chưa thấy chốt).
2. **M2 chỉ có một chỉ mục.** ADR liệt kê ba chỉ mục. `(session_id, block_start)` đã là tiền tố của khóa chính, và "đếm theo trạng thái" dùng được tiền tố `state` của `(state, next_try_at)`; thêm hai chỉ mục chỉ tốn ghi.
3. **M3 chọn hướng (b), không đổi `caption_lines`.** Đúng ưu tiên của ADR. Phát hiện dòng mới nhờ `last_seq`, `line_count` trong hàng đợi so với `caption_lines` (đã có `uq_caption_lines_session_seq` và `idx_caption_lines_session_offset`); phát hiện dòng dịch lại bằng cách thread tính lại băm khối rồi so `desired_hash` (`last_probe_at` để thấy lần tính gần nhất). Nếu đo thấy đắt thì chuyển sang hướng (a) bằng migration riêng (cột `rev` trên `caption_lines`).
4. **`image_count` ràng buộc thêm `role = 'user'`.** ADR chỉ nói 0..4, nhưng nói rõ đây là số ảnh của tin người dùng; ràng buộc theo mẫu `chip_kind`, `context_*` của `ai_messages`. Tin trợ lý luôn 0.
5. **Hai ràng buộc chéo ở `javis_sync_blocks` ADR không nêu:** `state = 'delivered'` buộc `delivered_hash` khác rỗng, và `(delivered_hash = '') = (delivered_at IS NULL)`. Mục đích: chặn trạng thái "đã nhận" mà không có băm để so ở mục 5.2. Nếu mã phía app cần ghi `delivered` trước khi có băm, bỏ ràng buộc này.
6. **`block_start` là TEXT**, vì ADR không nêu kiểu; chọn chuỗi giờ địa phương để khóa đọc được và khớp mục 8 (khối căn đồng hồ địa phương). Developer phải dùng cùng một định dạng ổn định khi ghi.
7. **Giới hạn 500 khối chờ (mục 5.3) KHÔNG đưa vào schema** (là việc của mã, xử lý khi vượt và ghi `javis.queue_overflow`). Việc đưa `javis_*` vào danh sách khóa mà "xoá dữ liệu cục bộ" dọn thuộc mã app (M6), chưa kiểm ở đây.
8. **ADR-22 mục 6 mục 3** bảo lấy số `user_version` kế tiếp: V18 chạy sau V17 (cùng nhánh). Nếu hai ADR gộp vào `main` theo thứ tự khác, số phải đánh lại.

## Kiểm chứng

`cargo test -p rlt-store` (xem báo cáo). Test mới: `nang_cap_tu_user_version_16_len_17_roi_18_giu_du_lieu_cu_va_cot_moi_mac_dinh_dung` (DB V16 có dòng, đi V17 rồi V18, kiểm dữ liệu cũ, mặc định cột mới, các ràng buộc và cascade) và `migration_18_chi_nhan_tin_nguoi_dung_co_anh`. Các assert cũ `user_version = 16` và đếm `schema_migrations` đã đổi thành 18 và 9.
