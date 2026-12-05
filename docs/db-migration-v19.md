# Migration V19: thêm session khác vào Hỏi AI (ADR-24, US-68)

Nhánh `db/v19` (worktree `projects/rlt-db-v19`, tách từ `db/v17-v18` tại 8672948, **chưa merge**). Nguồn: `docs/adr-hoi-ai-nhieu-session.md` mục 2, 9, 13 (hiện chưa commit ở checkout `recorder-live-translate-v3`) và `projects/recorder-live-translate/docs/spec-hoi-ai-nhieu-session.md` AC-68.5, 68.19, 68.21, 68.22c.

`crates/rlt-store/src/migrate.rs` KHÔNG phải sửa: nó nhúng cả `docs/schema-v3.sql` và tự cắt theo cặp BEGIN/END. Việc gắn `SchemaVersion` vào mã app thuộc developer khi làm US-68 (ngoài phạm vi).

## 1. Đã làm

Khối `-- @@MIGRATION 19` ở cuối `docs/schema-v3.sql` (`user_version` cuối = 19). Khối CHỈ THÊM, không dựng lại bảng.

| ADR | Đối tượng | Chi tiết |
|---|---|---|
| 2.1, AC-68.19 | bảng `ai_conversation_sessions` | PK `(conversation_id, session_id)` WITHOUT ROWID; FK tới `ai_conversations` và `sessions`, cả hai CASCADE (xoá chat hay xoá phiên chỉ gỡ liên kết, không xoá session); `attached_at`; chỉ mục `idx_ai_conversation_sessions_session` |
| 2.1, AC-68.5 | trần 3 | `trg_ai_conversation_sessions_limit_bi` và `_bu`, lỗi `ai_ses_limit_reached` |
| 2.1, AC-68.19 | cấm gắn chính phiên chủ | `trg_ai_conversation_sessions_self_bi` và `_bu` (chặn cả INSERT lẫn UPDATE session_id/conversation_id), lỗi `ai_ses_self` |
| 2.2 | bảng `ai_message_sessions` | PK `(message_id, label)` WITHOUT ROWID; `label` IN S2,S3,S4; `session_id` SET NULL; `session_name` NOT NULL 1..200 [NHẠY CẢM]; `chars_sent`, `lines_used/total`, `chunks_used/total` (>= 0, `used <= total`); chỉ mục một phần theo session. Không cột nội dung, đường dẫn, BLOB |
| 2.3, QĐ-9 | `ai_provider_settings.ses_consent_version`, `ses_consented_at` | TEXT; CHECK `(version IS NULL) = (consented_at IS NULL)` |
| 2.3, QĐ-3 | `settings.ai_ses_context_max_chars` | INTEGER NOT NULL DEFAULT 40000, CHECK `typeof = 'integer'` và 5000..200000 |
| 2.3, QĐ-6 | `settings.ai_send_speaker_names` | INTEGER NOT NULL DEFAULT 0, CHECK 0/1. Cột này CHƯA có ở V10..V18 (kiểm bằng grep `schema-v3.sql`: chỉ có một dòng chú thích ở V17), nên thêm mới |
| M8 | `schema_migrations` | một dòng `version = 19`, ghi chú bắt đầu bằng "ADR-24" |

Cũng sửa: `crates/rlt-store/tests/store.rs` và `documents.rs` (assert `user_version` 18 thành 19, danh sách migration thêm 19, số dòng `schema_migrations` 9 thành 10), thêm test `nang_cap_tu_user_version_18_len_19_giu_du_lieu_cu_tran_3_va_cam_chinh_phien`.

Tài liệu: `docs/schema-v3.sql` (khối V19), `data-dictionary-v3.md` (mục 3.16 mới, hàng "Hỏi AI" của mục 3.14, 4 hàng mới ở mục 9 "Dữ liệu nhạy cảm", trong đó cột nhạy cảm chính là `ai_message_sessions.session_name`).

## 2. Quyết định thiết kế và điểm lệch (cần Chủ hoặc Reviewer duyệt)

1. **Trần 3 không tính lần gắn lại cặp đã có.** Trigger của tài liệu (V16) chạy `BEFORE INSERT` và đếm trước khi SQLite xét khoá trùng, nên `INSERT OR IGNORE` của một cặp đã có khi chat đã đủ 3 sẽ báo lỗi trần thay vì im lặng. AC-68.6 đòi gắn lại là idempotent, nên trigger V19 có `WHEN NOT EXISTS (cặp đó)`. Đã kiểm trên dữ liệu thật (mục 4, bước 5). Ở bảng tài liệu V16 lỗi tương tự vẫn còn, không sửa ở đây vì khối đã phát hành không được sửa.
2. **`ai_message_sessions` khoá theo `(message_id, label)`**, không theo tên như `ai_message_documents` (ADR 2.2, chủ ý): hai phiên có thể trùng tên.
3. **`label` giới hạn S2..S4.** S1 là phiên chính, không ghi vào bảng này. Nếu sau này đổi trần 3, phải đổi cả CHECK này và cả hai trigger bằng migration mới.
4. **Có thêm số đếm dòng và đoạn** (`lines_used/total`, `chunks_used/total`, `chars_sent`) đúng ADR 2.2 ("số dòng/đoạn đã dùng"); AC-68.22a nói số dòng của lần Thử lại ghi đè, việc đó do mã app làm (UPSERT), không cần ràng buộc.
5. **`ses_consent_*` là cột TEXT theo mẫu V16/V18**, không có CHECK độ dài. Giữ đồng bộ với `doc_*` và `image_*`.
6. **Trigger tự gắn kiểm cả UPDATE `session_id`**, vì UPDATE đổi session sang chính phiên chủ cũng là đường lách.
7. **Không có chỉ mục lọc ngày.** ADR mục 13 hỏi có cần chỉ mục hỗ trợ liệt kê phiên theo `started_at` (AC-68.32) không. Chưa thêm vì V18 đã có chỉ mục theo thời gian bắt đầu của `sessions` [CHƯA KIỂM bằng EXPLAIN QUERY PLAN với 1.000 phiên; thuộc spike SP-1, ngoài phạm vi migration này]. Nếu SP-1 đo thấy chậm thì thêm chỉ mục ở V20.
8. **Hạn chế V19 không có "xuống" (down migration)**, đúng như V16..V18 (bộ chạy khôi phục từ bản sao `VACUUM INTO` khi lỗi).
9. **Số 3 ở trigger phải bằng `MAX_AUX_SESSIONS` trong lõi** (ADR 2.1). Test Rust chưa đối chiếu được vì hằng đó chưa tồn tại (developer làm US-68). Việc cho developer: thêm test so hai số.
10. **Ba bảng đồng bộ Drive của ADR-23 không liệt kê hai bảng mới** (AC-68.22c): V17 chỉ tạo `javis_sync_blocks`, không có bảng nào tự quét mọi bảng, nên không cần làm gì thêm trong migration. Developer ADR-23 vẫn phải giữ danh sách đồng bộ là danh sách cho phép.

## 3. Về "bản sao dữ liệu thật"

Dữ liệu thật tìm thấy trên máy dev: `~/Library/Application Support/com.mmola.recorderlivetranslate/rlt.db` (app bản đã cài, **user_version 14**, 25 phiên, 791 dòng phụ đề, 8 cuộc chat AI, 38 tin AI). Không có bản thật nào ở V18. Cách làm: sao chép chỉ đọc bằng `sqlite3 ".backup"` (file gốc không bị chạm), đưa lên V18 bằng chính các khối V15..V18 trong `schema-v3.sql` (cùng cách bộ chạy làm: `foreign_keys=OFF`, `legacy_alter_table=ON`, mỗi khối một transaction), chụp số dòng mọi bảng, rồi mới áp V19. Nên "V18 lên V19 trên bản sao thật" ở đây là bản thật 14 đi qua 15..18 rồi 19. Không in nội dung bản thật vào báo cáo, chỉ số đếm.

## 4. Bằng chứng

Thư mục chạy: `/tmp/rlt-v19-proof/` (bản sao, xoá được). SQLite 3.54.0.

### 4.1 Dựng V18 lên V19 trên bản sao dữ liệu thật

```
user_version copy: 14
(áp V15 V16 V17 V18)  user_version: 18, foreign_key_check: rỗng
(áp V19)              user_version: 19
PRAGMA integrity_check -> ok ; PRAGMA foreign_key_check -> (rỗng, không dòng nào)
```

Số dòng mọi bảng (trước = ngay sau V18, sau = ngay sau V19), diff đúng như sau, MỌI bảng cũ bằng nhau:

```
2a3  > ai_conversation_sessions 0     (bảng mới, 0 dòng)
6a8  > ai_message_sessions 0          (bảng mới, 0 dòng)
17c19 < schema_migrations 9  ->  > schema_migrations 10   (thêm dòng ADR-24)
```

Số dòng các bảng cũ (giống nhau ở cả hai bản): sessions 25, caption_lines 791, ai_conversations 8, ai_messages 38, ai_provider_settings 7, settings 1, screen_captures 13, session_syncs 25, sync_jobs 9, usage_logs 12, usage_soniox_cache 6, hotkeys 5, ai_chip_prompts 3, overlay_settings 1; các bảng còn lại 0.

`schema_migrations` sau V19:
```
16|ADR-21: tài liệu PDF/PPTX/DOCX cho Hỏi AI (...)
17|ADR-23: đồng bộ Javis (javis_sync_blocks, cột javis_* trên settings)
18|ADR-22: đồng ý gửi ảnh (image_consent_*) và ai_messages.image_count
19|ADR-24: thêm session khác vào Hỏi AI (ai_conversation_sessions, ai_message_sessions, ses_consent_*, ai_ses_context_max_chars, ai_send_speaker_names)
```
Mặc định cột mới trên dữ liệu thật: `ai_ses_context_max_chars = 40000`, `ai_send_speaker_names = 0`.

### 4.2 Test trigger và CHECK trên bản sao dữ liệu thật (sqlite3, `foreign_keys=ON`)

Chat 1 có chủ là phiên 2198c704. Kết quả thật:
```
[1..3] gắn 3 phiên phụ                             -> OK, số liên kết = 3
[4] gắn phiên phụ thứ 4                            -> Error: ai_ses_limit_reached   (bị từ chối)
[5] INSERT OR IGNORE gắn lại cặp đã có (đã đủ 3)   -> không lỗi, vẫn 3
[7] chat 4 (chủ 8887d77d) gắn chính 8887d77d       -> Error: ai_ses_self            (bị từ chối)
[8] UPDATE session_id của liên kết thành phiên chủ -> Error: ai_ses_self            (bị từ chối)
[9] xoá phiên phụ f804... rồi đếm                  -> liên kết còn lại của chat 1 = 2, foreign_key_check rỗng
```
CHECK cột mới, mỗi câu lệnh đều bị từ chối:
```
UPDATE settings SET ai_ses_context_max_chars=4999    => CHECK constraint failed (5000..200000)
UPDATE settings SET ai_ses_context_max_chars=200001  => CHECK constraint failed
UPDATE settings SET ai_ses_context_max_chars='x'     => CHECK constraint failed (typeof)
UPDATE settings SET ai_send_speaker_names=2          => CHECK constraint failed (IN 0,1)
UPDATE ai_provider_settings SET ses_consent_version='1' ...  => CHECK constraint failed (cặp NULL)
UPDATE ai_provider_settings SET ses_consented_at='t' ...     => CHECK constraint failed (cặp NULL)
```
Giá trị hợp lệ (5000, 200000, cặp consent cùng có) thì được ghi.

### 4.3 cargo test (`cargo test -p rlt-store`)

Test Rust mới chạy cùng các kiểm tra trên (cộng ràng buộc của `ai_message_sessions`, SET NULL, cascade xoá chat, không cột BLOB/nội dung/đường dẫn) trên DB dựng từ V18 có dữ liệu thật dạng mẫu. Output:

```
     Running unittests src/lib.rs (target/debug/build/rlt-store/09987648abdf9a25/out/rlt_store-09987648abdf9a25)
test documents::tests::file_names_are_recognised_strictly ... ok
test documents::tests::abs_rejects_escapes ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/documents.rs (target/debug/build/rlt-store/14f628b87eef1634/out/documents-14f628b87eef1634)
test trung_noi_dung_goc_bi_tu_choi_boi_unique ... ok
test xoa_cuoc_hoi_thoai_chi_go_gan_xoa_tai_lieu_thi_xoa_dong_va_tep_con_lich_su_giu_ten ... ok
test nang_cap_tu_15_len_16_giu_du_lieu_cu_va_them_cot_moi ... ok
test them_that_bai_khong_de_lai_dong_hay_tep ... ok
test them_tai_lieu_ghi_tep_md_va_dong_db_khop_nhau ... ok
test tep_bi_sua_tay_hoac_mat_thi_bao_doc_missing ... ok
test quet_mo_coi_xoa_tmp_va_md_khong_co_dong_db_va_giu_tep_la ... ok
test gioi_han_nam_tai_lieu_moi_cuoc_hoi_thoai_va_gan_lap_lai_khong_sao ... ok
test thong_ke_va_ghi_message_documents_thay_the ... ok
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.00s
     Running tests/store.rs (target/debug/build/rlt-store/d01c75d5e9541dc0/out/store-d01c75d5e9541dc0)
test chi_con_mot_file_schema_v3_trong_repo ... ok
test fts_tra_dung_ket_qua_va_theo_doi_cap_nhat_xoa ... ok
test migration_14_cho_phep_antigravity_cli ... ok
test migration_18_chi_nhan_tin_nguoi_dung_co_anh ... ok
test migration_ap_dung_dung_mot_lan_va_bang_ton_tai ... ok
test khoa_ngoai_tu_choi_dong_mo_coi_va_cascade_khi_xoa_phien ... ok
test auto_update_enabled_mac_dinh_bat_va_ghi_duoc ... ok
test anh_chup_ton_trong_khoa_ngoai_va_rang_buoc ... ok
test dem_anh_dinh_kem_gop_theo_phien_bang_mot_truy_van ... ok
test anh_chup_va_ghi_chu_tao_doc_tim ... ok
test migration_13_cho_phep_claude_cli_va_codex_cli_va_giu_du_lieu_cu ... ok
test dong_gan_nguoi_noi_phai_co_hang_nguoi_noi_truoc_va_cascade_khi_xoa_phien ... ok
test file_db_bat_wal_va_foreign_keys_va_mo_lai_khong_chay_lai_migration ... ok
test quick_debug_khong_lo_noi_dung ... ok
test moi_doan_la_mot_hang_rieng_va_doc_lai_dung_thu_tu ... ok
test nang_cap_tu_user_version_13_giu_du_lieu_cu_va_nhan_antigravity_cli ... ok
test quick_5000_ky_tu_duoc_5001_bi_tu_choi_va_origin_la_la_bi_chan ... ok
test nang_cap_tu_user_version_14_len_16_giu_du_lieu_cu_va_tinh_nang_nguoi_noi_tat ... ok
test nang_cap_tu_v11_len_v12_giu_nguyen_chat_cu_va_cho_phep_compat ... ok
test schema_nhung_giong_het_file_duy_nhat_o_docs ... ok
test nang_cap_tu_user_version_16_len_17_roi_18_giu_du_lieu_cu_va_cot_moi_mac_dinh_dung ... ok
test phien_chup_co_nhan_luc_mo ... ok
test nguoi_noi_ghi_doc_doi_ten_va_xoa_ten ... ok
test nang_cap_tu_user_version_18_len_19_giu_du_lieu_cu_tran_3_va_cam_chinh_phien ... ok
test quick_giu_toi_da_50_muc_gan_nhat_moi_origin ... ok
test quick_them_va_liet_ke_moi_nhat_truoc_khong_lan_vao_bien_ban ... ok
test quick_xoa_lich_su_va_xoa_theo_tuoi ... ok
test rang_buoc_check_tu_choi_du_lieu_sai ... ok
test tao_doc_phien_va_danh_sach_moi_nhat_truoc ... ok
test tieng_bo_dao_nha_co_dau_luu_va_tim_dung ... ok
test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.92s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Gồm `migration_ap_dung_dung_mot_lan_va_bang_ton_tai` (user_version 19, migrations [10..19]), `schema_nhung_giong_het_file_duy_nhat_o_docs` (schema nhúng khớp file), `nang_cap_tu_user_version_16_len_17_roi_18...` (đường nâng cấp cũ vẫn qua), và test mới `nang_cap_tu_user_version_18_len_19_giu_du_lieu_cu_tran_3_va_cam_chinh_phien`. Kết quả: 2 + 9 + 30 test, 0 lỗi.

## 5. Việc còn lại cho Chủ hoặc Reviewer

- Xem báo cáo này và duyệt trước khi merge `db/v19`; nhánh nằm trên `db/v17-v18` nên phải merge sau nhánh đó (và đánh lại số nếu thứ tự ADR khác, như điểm lệch 8 của báo cáo V17/V18).
- Developer: gắn V19 vào `SchemaVersion` của app, thêm `MAX_AUX_SESSIONS = 3` kèm test đối chiếu với trigger, UPSERT `ai_message_sessions` khi Thử lại.
- `data-dictionary-v3.md` nằm ở `projects/recorder-live-translate/docs/` (không có trong git của repo v3, và vốn đã cũ, vẫn ghi `user_version 10`). Bản cập nhật V19 đã sửa tại chỗ và có một bản sao trong nhánh `db/v19` ở `docs/data-dictionary-v3.md`. Các mục V11..V18 vẫn thiếu trong từ điển (chỉ V19 được bổ sung ở đây).
