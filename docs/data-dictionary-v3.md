# Data dictionary v3 (Tauri + rusqlite)

- Người viết: db-designer. Task `t_45228328bc3b`. Ngày 2026-11-14.
- File schema: `docs/schema-v3.sql` (user_version 10). Đọc cùng `docs/spec-v3.md`, `docs/architecture-v3-tauri.md` (ADR-6) và `docs/data-dictionary.md` (bản .NET).
- Tên field giữ đúng bản .NET khi cùng khái niệm. Chỗ đổi tên ghi ở mục 7.

## 1. Quy ước chung

| Mục | Quy ước |
|---|---|
| Engine | SQLite >= 3.35, `rusqlite` bật `bundled`. FTS5 phải có trong bản bundled: **chưa xác minh**, kiểm ở spike S5. |
| Mỗi kết nối | `PRAGMA foreign_keys = ON; journal_mode = WAL; synchronous = NORMAL;` (Rust đặt, không nằm trong migration). |
| Thời gian | Mốc tuyệt đối: TEXT ISO 8601 UTC `2026-11-14T15:59:00.123Z`. Mốc tương đối: INTEGER mili giây `offset_ms` tính từ `sessions.started_at`. |
| Mã ngôn ngữ | BCP-47 đúng spec (`en`, `pt-PT`, `ja`). So sánh dùng `COLLATE NOCASE`. Bản .NET ép chữ thường, v3 bỏ ràng buộc đó vì `pt-PT` có chữ hoa. |
| Tiền | INTEGER đơn vị 1/1.000.000 USD (`est_cost_usd_micros`), không dùng số thực. |
| Cờ | INTEGER 0 hoặc 1. |
| Nhạy cảm | Đánh dấu `[NHẠY CẢM]` trong cột Ghi chú. Xem mục 9. |
| Khoá bí mật | **KHÔNG nằm trong DB.** Xem mục 5. |

## 2. Migration và PRAGMA user_version

- Phiên bản schema lưu bằng `PRAGMA user_version`. DB trống = 0. v3 bắt đầu ở **10**, vì bản .NET kết thúc ở 9 khi chạy cả `docs/schema.sql` (ADR-6 yêu cầu v3 >= mức .NET; đo thật ra 9). Nếu .NET lên 10 trước khi v3 phát hành, đổi số ở file SQL.
- File `schema-v3.sql` chia khối bằng hai dòng đánh dấu `-- @@MIGRATION <n> BEGIN` và `-- @@MIGRATION <n> END`. Bộ chạy migration trong `rlt-core`:
  1. Đọc `PRAGMA user_version` (gọi là `v`).
  2. Nếu có khối `n > v`: sao lưu trước bằng `VACUUM INTO 'app.db.bak-v<v>'` rồi mới chạy (AC-55.7).
  3. Chạy từng khối `n > v` theo thứ tự tăng dần, mỗi khối một transaction, kết thúc bằng `PRAGMA user_version = n;`.
  4. Khối lỗi: rollback, khôi phục bản sao, báo lỗi rõ cho người dùng. Không để DB nửa vời.
- Khối đã phát hành không bao giờ sửa. Thay đổi mới = thêm khối `n+1` ở cuối file. Bảng `schema_migrations` ghi lịch sử từng lần nâng cấp.
- DB mới (v = 0) chạy mọi khối. DB cũ của v3 (v = 10) chạy khối > 10.

## 3. Bảng, theo nhóm

### 3.1 `schema_migrations`
| Cột | Kiểu | Ràng buộc | Ghi chú |
|---|---|---|---|
| version | INTEGER | PK, >= 1 | Số khối migration đã chạy. |
| applied_at | TEXT | NOT NULL | UTC. |
| app_version | TEXT | NOT NULL | Phiên bản app lúc chạy. |
| backup_file | TEXT | NULL | Tên file sao lưu; NULL với DB mới. |
| note | TEXT | NULL | Mô tả ngắn. |

### 3.2 `sessions` (phiên họp)
| Cột | Kiểu | Ràng buộc | Ghi chú |
|---|---|---|---|
| session_id | TEXT | PK, độ dài 36 | UUID v4. |
| title | TEXT | NOT NULL, 1 đến 200 ký tự | [NHẠY CẢM]. Mặc định = ngày giờ bắt đầu. |
| started_at | TEXT | NOT NULL | Gốc của mọi `offset_ms`. |
| ended_at | TEXT | NULL khi đang ghi | CHECK: `status='recording'` khi và chỉ khi `ended_at IS NULL`. |
| duration_ms | INTEGER | NULL hoặc >= 0 | |
| status | TEXT | `recording`, `stopped`, `interrupted` | `interrupted` = app tắt đột ngột (AC-55.5). |
| audio_source_mode | TEXT | `mixed`, `system_only`, `mic_only` | |
| target_lang | TEXT | NOT NULL | Ngôn ngữ đích của phiên (US-28, US-44). |
| listen_langs | TEXT | JSON mảng, tối đa 60 | `[]` = Tự nhận (AC-44.2). |
| translation_mode | TEXT | `one_way` | `two_way` chờ CQ-v3-5, thêm bằng migration sau. |
| legacy_lang_a, legacy_lang_b | TEXT | NULL | Chỉ cho phiên nhập từ v2 (AC-55.9). |
| segment_pause_seconds | INTEGER | 1 đến 30 | Bản chụp lúc Bắt đầu (AC-21.6). NULL với phiên cũ. |
| segment_max_duration_seconds | INTEGER | 20 đến 120 | |
| segment_max_words | INTEGER | 30 đến 120 | Trần 70 từ (user chốt). |
| segment_merge_mode | TEXT | `sentence`, `pause`, `none` | |
| audio_recording_enabled | INTEGER | 0/1 | |
| vocabulary_sent_count, vocabulary_skipped_count | INTEGER | >= 0 | AC-04.1. |
| created_at, updated_at | TEXT | NOT NULL | |

Chỉ mục: `idx_sessions_started_at (started_at DESC, session_id DESC)` phục vụ danh sách phiên. `uq_sessions_one_recording` (unique, một phần `status='recording'`) bảo đảm tối đa một phiên đang ghi. Trigger `trg_sessions_create_sync` tạo hàng `session_syncs` cho mỗi phiên mới.

### 3.3 `caption_lines` (dòng transcript, mỗi dòng một hàng, AC-55.1)
| Cột | Kiểu | Ràng buộc | Ghi chú |
|---|---|---|---|
| caption_line_id | INTEGER | PK | Là `content_rowid` của FTS5. |
| session_id | TEXT | FK `sessions` ON DELETE CASCADE | |
| seq | INTEGER | >= 1, duy nhất theo phiên | |
| line_type | TEXT | `speech`, `gap` | `gap` = quãng nghỉ, không có chữ. |
| source | TEXT | `system`, `mic` | |
| offset_ms, end_offset_ms | INTEGER | >= 0; end >= offset | |
| source_lang | TEXT | NULL với gap | Ngôn ngữ THẬT của câu gốc. |
| source_text | TEXT | speech: NOT NULL | [NHẠY CẢM]. |
| translated_text | TEXT | NULL nếu dịch lỗi | [NHẠY CẢM]. |
| target_lang | TEXT | NULL với gap | **Mới ở v3**: AC-55.1 yêu cầu ngôn ngữ đích trên từng dòng. |
| created_at | TEXT | NOT NULL | |
| line_group_seq | INTEGER | NULL hoặc 1 đến seq | Dòng đầu của nhóm đoạn. |
| translation_status | TEXT | `pending`, `final`, `missing`, `none` | Trigger tự đặt khi bên ghi để trống. |

Chỉ mục: `uq_caption_lines_session_seq`, `idx_caption_lines_session_offset (session_id, offset_ms)`, `idx_caption_lines_translation_pending` (một phần).

### 3.4 `caption_lines_fts` (FTS5, bảng ảo, biên bản)
- `fts5(source_text, translated_text, content='caption_lines', content_rowid='caption_line_id', tokenize='unicode61 remove_diacritics 2')`.
- External content: không lưu thêm bản chữ trong FTS, nên tổng dung lượng giữ được trong ngưỡng AC-55.6 (<= 3 lần chữ thô). Ba trigger `trg_caption_lines_fts_ai/ad/au` giữ chỉ mục đồng bộ.
- `remove_diacritics 2`: gõ `traducao` ra `tradução`, `trien khai` ra `triển khai` (đã thử, mục 8).
- Chữa lỗi chỉ mục: `INSERT INTO caption_lines_fts(caption_lines_fts) VALUES('rebuild');` (dùng sau khi nhập dữ liệu v2). Kiểm: `VALUES('integrity-check')`.

### 3.5 `caption_line_group_translations`, `session_events`
- `caption_line_group_translations(caption_line_id PK/FK CASCADE, translated_text NOT NULL, created_at)`: bản dịch cả đoạn khi dịch lại lúc chốt câu (US-24). [NHẠY CẢM].
- `session_events(session_event_id, session_id FK CASCADE, event_type, offset_ms, detail_json, created_at)`: sự kiện trong phiên. `event_type` thuộc danh sách đóng: `audio_source_changed`, `audio_device_fallback`, `audio_recording_started`, `audio_recording_stopped`, `audio_recording_failed`, `segmentation_changed`.

### 3.6 `screen_captures` (ảnh chụp, US-48)
| Cột | Kiểu | Ràng buộc | Ghi chú |
|---|---|---|---|
| screen_capture_id | INTEGER | PK | |
| session_id | TEXT | FK CASCADE | Xoá phiên xoá hàng; app xoá luôn thư mục `captures/` của phiên. |
| offset_ms | INTEGER | >= 0 | Mốc lúc nhả chuột, lệch <= 1 giây (AC-48.4). |
| file_path | TEXT | UNIQUE, bắt đầu `sessions/<session_id>/captures/` | [NHẠY CẢM]. Đường dẫn TƯƠNG ĐỐI thư mục dữ liệu app. |
| thumb_path | TEXT | NULL | Ảnh thu nhỏ cho transcript. |
| image_sha256 | TEXT | 64 ký tự hex thường | Băm file đã lưu; đối chiếu khi gửi AI (AC-48.5). |
| mime_type | TEXT | `image/png`, `image/jpeg` | |
| width_px, height_px | INTEGER | >= 50 | Vùng nhỏ hơn 50x50 không lưu (AC-48.4). |
| byte_size | INTEGER | 1 đến 2.097.152 | <= 2 MB sau nén (AC-48.11). |
| is_attached, attached_at | INTEGER, TEXT | `is_attached=1` khi và chỉ khi có `attached_at` | "Đính kèm" vào biên bản (AC-48.6). |
| note | TEXT | NULL hoặc 1 đến 500 | [NHẠY CẢM]. Ghi chú chữ (AC-48.9, **đề xuất, chờ chủ xác nhận**). |
| created_at | TEXT | NOT NULL | |

Trigger `trg_screen_captures_limit` chặn ảnh thứ 201 của một phiên (AC-48.11).

### 3.7 `highlights` + `highlights_fts`
Đánh dấu một dòng hoặc một ảnh (đúng một đích, CHECK `(caption_line_id IS NULL) <> (screen_capture_id IS NULL)`). Trigger kiểm đích cùng phiên và không đánh dấu dòng `gap`. `note` [NHẠY CẢM], <= 500 ký tự, có FTS5 riêng.

### 3.8 `session_audio_files`, `session_audio_file_syncs` (US-22)
File ghi âm nằm ngoài DB. `file_path` bắt đầu `sessions/<session_id>/audio/`, [NHẠY CẢM: giọng người họp]. `file_status`: `recording`, `completed`, `failed`, `truncated`. Tối đa một file `recording` mỗi phiên. Trigger tạo hàng sync khi thêm file. View `v_audio_storage_usage` tính dung lượng đã dùng so với 500 MB tổng. View `v_caption_line_audio_positions` cho biết vị trí phát lại của từng dòng.

### 3.9 Thuật ngữ: `glossary_terms` + `glossary_terms_fts`, `vocabulary_suggestions`
- `glossary_terms`: `term_source`, `term_target` (NULL khi `is_keep_original=1`), `is_keep_original`, `term_kind` (`term`, `person`, `organization`, `product`), `added_from` (`manual`, `csv`, `quick_save`, `suggestion`), `source_lang`, `target_lang`, `last_used_at`, `created_at`, `updated_at`. Duy nhất theo `(source_lang, target_lang, term_source)` không phân biệt hoa thường. FTS5 trên hai cột chữ.
- `vocabulary_suggestions`: gợi ý từ mới theo phiên. `suggestion_status` `new|saved|dismissed`, `origin` `auto|manual`; tự động cần >= 3 lần gặp, thủ công >= 1 (US-27). Duy nhất theo `(session_id, term)`.
- View `v_new_words` gom theo chữ.

### 3.10 Hỏi AI (US-46, US-47): `ai_conversations`, `ai_messages` (+ FTS), `ai_message_citations`, `ai_provider_settings`, `ai_chips`
- `ai_conversations`: nhiều cuộc chat mỗi phiên (AC-46.8). `provider` (`gemini`, `openai`, `ollama`; `javis` chỉ để nhập chat cũ của v2), `model_name` cố định lúc tạo (AC-47.2), `title`, `conversation_ref` (nhánh Javis, ADR-12). FK CASCADE theo `sessions` (AC-46.8).
- `ai_messages`: `role` `user|assistant`; `chip_kind` (`summary`, `explain`, `action_items`, `what_now`, `custom`, NULL nếu gõ tay; AC-46.3, US-160), `chip_label` (tên chip chụp lúc gửi); `retry_of_message_id` (AC-46.7); `content` [NHẠY CẢM] (lượt user <= 1000 ký tự); `message_status` `pending|streaming|completed|failed`; nhóm cột `context_*` ghi khoảng biên bản đã gửi và cờ cắt (AC-47.5); `screen_capture_id`, `image_sha256` cho ảnh gửi kèm (AC-48.5; băm giữ lại kể cả khi ảnh bị xoá); `not_found`; `model_name`, `input_tokens`, `output_tokens` (AC-47.7); `error_code` chỉ khi `failed`. Trigger `trg_ai_messages_check_bi` kiểm cuộc chat và ảnh cùng phiên và chặn lượt user thứ 101 của một phiên.
- `ai_message_citations(ai_message_id, caption_line_id)` PK ghép, WITHOUT ROWID: trích dẫn tới dòng biên bản (nhảy tới mốc, AC-46.5).
- `ai_provider_settings(provider PK, model_name, base_url, consent_version, consent_accepted_at, updated_at)`: cấu hình từng nhà cung cấp, **không có cột khoá**. `base_url` chỉ dùng cho Ollama.
- `ai_chips(ai_chip_id PK, position, origin, name, prompt_text, window_minutes, created_at, updated_at)` (migration 24, US-160..165): tối đa 8 dòng; `origin` NULL = chip tự tạo, `summary|explain|action_items|what_now` = chip có nguồn; `name` NULL = theo chuỗi giao diện, `prompt_text` NULL = prompt mặc định tiếng Anh trong lõi. Bảng `ai_chip_prompts` đã bỏ; `settings` thêm `ai_my_name`, `ai_reply_lang_mode`, `ai_reply_lang_fixed`.

### 3.11 `quick_translations` (US-31 AC-31.7)
`origin` (`quick_translate`, `inline_translate`, `ocr_translate`), `source_text` (1 đến 5000, [NHẠY CẢM]), `translated_text`, `source_lang` (NULL = chưa biết), `detected_lang`, `target_lang`, `created_at`. Trigger giữ 50 mục gần nhất mỗi `origin`. Xoá theo tuổi 30 ngày do app chạy lúc mở và hằng ngày (truy vấn mục 8). Tách hẳn khỏi biên bản: không có khoá ngoại tới `sessions`.

### 3.12 `usage_logs` (US-32)
| Cột | Ghi chú |
|---|---|
| usage_log_id | PK. |
| occurred_at | UTC. |
| local_date | `YYYY-MM-DD` theo múi giờ máy lúc ghi, để gom theo ngày và tuần Thứ Hai đến Chủ Nhật (AC-32.1). |
| provider | `soniox`, `gemini`, `openai`, `ollama`. |
| usage_kind | `session`, `quick_translate`, `inline_translate`, `ocr_translate`, `ai_assistant`. |
| session_id | FK `sessions` **ON DELETE SET NULL**: xoá phiên không xoá số liệu chi phí. |
| audio_ms, chars_translated, input_tokens, output_tokens | >= 0. Sai số cho phép: audio 2 giây, ký tự 0 (AC-32.2). |
| est_cost_usd_micros | Chi phí ước tính lúc ghi. |
| price_table_date | Ngày bảng giá đã dùng (AC-32.3). NULL khi $0 (Ollama). |
| created_at | |

Đơn giá nằm ở file dữ liệu ngoài DB có ngày cập nhật (AC-32.3), không lưu trong DB. View `v_usage_daily` là nguồn chung cho thẻ Usage Logs và tab Mức dùng (AC-32.9). Chỉ mục: `(local_date, provider, usage_kind)`, `(session_id)` một phần, `(occurred_at)` cho trần chi phí mỗi giờ họp (AC-24.9).

### 3.13 Đồng bộ Drive: `session_syncs`, `sync_jobs`
`session_syncs` một hàng mỗi phiên (PK = `session_id`, CASCADE; file trên Drive không bị xoá theo). `sync_jobs` hàng đợi, tối đa một việc mở mỗi phiên, `attempt_count` 0 đến 6 (1 lần gửi đầu + 5 lần thử lại, chốt Q-B1). `last_error` chỉ chứa mã lỗi, không ghi token hay nội dung họp.

### 3.14 `settings` (một hàng, `settings_id = 1`, US-49, 44, 21, 22, 32, 47, 33, 51, 54)
| Nhóm | Cột (mặc định) |
|---|---|
| Giao diện | `ui_language` (`pt-PT`, hoặc `en`; mặc định `pt-PT`, AC-49.5) |
| Màn Ghi | `record_target_lang` (`pt-PT`), `record_listen_langs` (`["en"]`), `audio_source_mode` (`mixed`), `render_device_id/name`, `capture_device_id/name` |
| Quick Translate | `quick_source_lang` (NULL = Tự nhận), `quick_target_lang` (`pt-PT`); lưu độc lập với màn Ghi (AC-44.5) |
| Ngắt đoạn | `segment_pause_seconds` (10), `segment_max_duration_seconds` (60), `segment_max_words` (70), `segment_merge_mode` (`sentence`) |
| Dịch | `show_provisional_translation` (1), `retranslate_paragraph_enabled` (0) |
| Ghi âm | `audio_recording_default` (0), `audio_recording_consent_at`, `audio_storage_limit_bytes` (524288000) |
| Chi phí | `cost_cap_usd_cents_per_hour` (100), `cost_cap_usd_cents_per_day` (NULL = tắt, AC-32.5). Chỉ cảnh báo, không chặn. |
| Đồng ý | `consent_version`, `consent_accepted_at` (cùng NULL hoặc cùng có giá trị) |
| Drive | `sync_enabled` (1), `drive_folder_id`, `drive_account_email` ([NHẠY CẢM - PII], xoá khi Ngắt kết nối) |
| Hỏi AI | `ai_default_provider` (NULL = Chưa cấu hình), `ai_context_max_chars` (60000, 2000 đến 200000), `ai_context_max_turns` (10, 0 đến 20); V19 (ADR-24): `ai_ses_context_max_chars` (40000, 5000 đến 200000), `ai_send_speaker_names` (0, IN 0/1) |
| Ứng dụng | `auto_update_enabled` (1, cần xác nhận AC-33.1), `launch_at_login` (0; trạng thái thật lấy từ hệ điều hành, AC-51.5), `keep_awake_while_recording` (1, AC-54.5) |

Đổi tên so với .NET: `ui_language` mới; `target_lang`/`listen_langs` của màn Ghi nay là `record_target_lang`/`record_listen_langs` để khỏi lẫn với cột cùng tên của `sessions`.

### 3.16 Hỏi AI nhiều session (ADR-24, migration V19, US-68)
Khối V19 CHỈ THÊM, không dựng lại bảng. `PRAGMA user_version = 19`, `schema_migrations` có dòng `version = 19` ghi chú "ADR-24". Chi tiết kiểm chứng: `docs/db-migration-v19.md` (nhánh `db/v19`).
- `ai_conversation_sessions(conversation_id, session_id, attached_at)` PK ghép `(conversation_id, session_id)`, WITHOUT ROWID: các session phụ gắn vào một cuộc chat (AC-68.19). FK `conversation_id` -> `ai_conversations` CASCADE, FK `session_id` -> `sessions` CASCADE (xoá chat hoặc xoá phiên chỉ gỡ liên kết, không xoá session, AC-68.21). Nhãn `S2..S4` không có cột, sinh theo `(attached_at, session_id)`. Chỉ mục `idx_ai_conversation_sessions_session (session_id)`.
  - Trigger `trg_ai_conversation_sessions_limit_bi` / `_bu`: tối đa **3** session phụ mỗi chat, lỗi `ai_ses_limit_reached`. Gắn lại cặp đã có không tính vào trần (INSERT OR IGNORE vẫn idempotent khi đã đủ 3). Số 3 phải bằng `MAX_AUX_SESSIONS` trong lõi.
  - Trigger `trg_ai_conversation_sessions_self_bi` / `_bu`: cấm gắn chính phiên chủ (`ai_conversations.session_id`) của chat, lỗi `ai_ses_self`.
- `ai_message_sessions(message_id, label, session_id, session_name, chars_sent, lines_used, lines_total, chunks_used, chunks_total)` PK `(message_id, label)`, WITHOUT ROWID: phiên đã dùng cho từng tin hỏi, theo mẫu `ai_message_documents` nhưng khoá theo nhãn (hai phiên có thể trùng tên). `label` IN (`S2`,`S3`,`S4`). `message_id` -> `ai_messages` CASCADE; `session_id` -> `sessions` **SET NULL** khi xoá phiên (tin cũ giữ `session_name`, chip hiện "(deleted)"). `session_name` [NHẠY CẢM] 1 đến 200 ký tự. `lines_used <= lines_total`, `chunks_used <= chunks_total`. **Chỉ tên và số đếm**, không có cột nội dung, đường dẫn hay BLOB. Chỉ mục một phần `idx_ai_message_sessions_session (session_id) WHERE session_id IS NOT NULL`.
- `ai_provider_settings`: thêm `ses_consent_version` TEXT và `ses_consented_at` TEXT, CHECK cùng NULL hoặc cùng có giá trị (đồng ý gửi session, tách khỏi `consent_*`, `doc_consent_*`, `image_consent_*`; NULL = chưa đồng ý).
- `settings`: thêm `ai_ses_context_max_chars` (mặc định **40000**, hợp lệ 5000 đến 200000, `typeof` = integer; ngân sách phiên phụ mỗi lượt hỏi) và `ai_send_speaker_names` (mặc định **0**, IN (0, 1); công tắc gửi tên người nói cho AI, chung cho phiên chính và phiên phụ). Con số 8.000 của Ollama là hằng trong mã, không phải cột.
- Hai bảng mới KHÔNG nằm trong danh sách đồng bộ Drive (AC-68.22c).

### 3.17 Hỏi AI gọi Javis bằng token chat (ADR-25, migration V20, US-100..US-112)
Khối V20 CHỈ THÊM: 4 bảng, 6 trigger, 2 chỉ mục; không dựng lại bảng, **không đụng `ai_provider_settings`** (D1). `PRAGMA user_version = 20`, `schema_migrations` có dòng `version = 20` ghi chú "ADR-25". Chi tiết và điểm lệch ADR: `docs/db-migration-v20.md` (nhánh `db/v20`). **Không cột token, không cột nội dung hỏi đáp, không BLOB** ở cả bốn bảng; token chỉ ở Keychain (`SecretKind::JavisAskToken`), DB giữ cờ `token_saved`. Không có cờ `agent_required` (D9 phương án a). Bốn bảng không nằm trong danh sách đồng bộ Drive.
- `javis_ask_brains(brain_id PK, label, path, path_norm, server_path, verify_state, verified_at, created_at)`: danh sách brain người dùng dán (D3). `label` 1 đến 80; `path` 1 đến 500 **[NHẠY CẢM vừa]** (cấu trúc thư mục máy chủ Javis; gửi đi đúng chuỗi lưu, AC-102.3); `path_norm` 1 đến 500, **UNIQUE** (`uq_javis_ask_brains_path_norm`; hàm chuẩn hoá nằm trong mã, bảng chỉ giữ kết quả); `server_path` **[NHẠY CẢM vừa]** (đường máy chủ báo sau lần xác nhận đầu), NULL ban đầu; `verify_state` IN (`unverified`, `verified`, `mismatch`, `unconfirmed`) mặc định `unverified`; CHECK `unverified` thì `verified_at` và `server_path` đều NULL. Trigger `trg_javis_ask_brains_limit_bi`: tối đa **10** dòng, lỗi `javis_brain_limit_reached` (chạy trước khoá UNIQUE, nên ở 10 dòng thì thêm trùng cũng báo lỗi trần). Trigger `trg_javis_ask_brains_path_au`: `path_norm` đổi thì brain về `unverified` (xoá `server_path`, `verified_at`) và đặt lại các cờ đồng ý ở `javis_ask_settings`.
- `javis_ask_settings(id, base_url, lan_confirmed_url_hash, agent, project, default_brain_id, token_saved, token_saved_at, consent_version, consent_at, doc_consent_version, doc_consent_at, image_consent_version, image_consent_at, consent_dest_hash, verify_consent_version, verify_consent_at, last_check_at, last_server_version, updated_at)`: một dòng cố định (`CHECK id = 1`, có sẵn lúc migrate). `base_url` NULL hoặc 1 đến 500, không chứa `://...@` (chốt phụ cho thông tin đăng nhập; D10 kiểm thật ở mã). `lan_confirmed_url_hash` và `consent_dest_hash`: NULL hoặc 64 ký tự hex thường (sha256). `agent`, `project` NULL hoặc 1 đến 200 (NULL = không dùng). `default_brain_id` FK `javis_ask_brains` **SET NULL**. `token_saved` IN (0, 1) và `(token_saved = 1) = (token_saved_at IS NOT NULL)`. Bốn cặp đồng ý (`consent_*`, `doc_consent_*`, `image_consent_*` giữ chỗ vì v1 chỉ chữ, `verify_consent_*`) mỗi cặp `(version IS NULL) = (at IS NULL)`; `consent_dest_hash` chỉ có khi có `consent_version`. Trigger `trg_javis_ask_settings_url_au`: `base_url` đổi (và câu lệnh không tự đặt lại cột đồng ý) thì cả bốn cặp đồng ý và `consent_dest_hash` về NULL, mọi brain về `unverified` (AC-108.3, AC-113.20). **Không cột token.**
- `ai_javis_chats(ai_conversation_id PK, session_key, session_id_hex, brain_id, brain_path_snapshot, agent_snapshot, project_snapshot)`: bám cuộc chat đi bằng token chat (D5). Có dòng ở đây = chat token chat; `ai_conversations.provider = 'javis'` còn dùng cho chat webhook ADR-12 và chat nhập từ v2. `ai_conversation_id` FK `ai_conversations` **CASCADE** (xoá chat ở app không xoá phiên ở Javis). `session_key` **[NHẠY CẢM]**, **UNIQUE**, đúng 8 ký tự `[a-z0-9]` (phần sau `cli:rlt-`; không phải bí mật nhưng là chìa ghép phiên, không đưa vào log hay báo lỗi). `session_id_hex` NULL hoặc 32 hex thường. `brain_id` FK `javis_ask_brains` **SET NULL**; `brain_path_snapshot` **[NHẠY CẢM vừa]** 1 đến 500 (đường đã dùng lúc tạo chat, giữ nghĩa khi brain bị xoá). Trigger `trg_ai_javis_chats_provider_bi` / `_bu` và `trg_ai_conversations_javis_provider_bu`: chỉ chat `provider = 'javis'` có dòng bám, và chat đã có dòng bám không đổi provider (lỗi `ai_javis_chat_provider`). Chỉ mục một phần `idx_ai_javis_chats_brain`.
- `ai_javis_turns(ai_message_id PK, turn_state, brain_check, server_brain_seen, elapsed_ms, chars_sent, is_verify)`: bám từng lượt (D4, mục 12 của ADR). `ai_message_id` FK `ai_messages` **CASCADE**. `turn_state` IN 13 trạng thái (`queued`, `connecting`, `waiting`, `still_working`, `answered`, `brain_ok`, `brain_wrong`, `brain_unconfirmed`, `failed_server`, `failed_http`, `cancelled`, `timed_out`, `lost`). `brain_check` IN (`pending`, `match`, `mismatch`, `unconfirmed`, `not_checked`) mặc định `pending`. `server_brain_seen` **[NHẠY CẢM vừa]** NULL hoặc 1 đến 500 (đường brain máy chủ báo). `elapsed_ms` NULL hoặc >= 0; `chars_sent` >= 0 (số ký tự, **không** nội dung); `is_verify` IN (0, 1). Nội dung hỏi và trả lời ở `ai_messages` như các nhà cung cấp khác (trả lời chỉ lưu khi `completed`, `brain_wrong` thì `failed`/`javis_wrong_brain`).
- Mã lỗi mới của `ai_messages.error_code` (cột không có CHECK liệt kê, không đổi bảng): `javis_wrong_brain`, `javis_timeout`, `javis_connection_lost`, `javis_server_error`, `javis_forbidden`, `javis_agent_not_found`, `javis_bad_stream`. `ai_messages.remote_request_id` để NULL cho nhánh token chat.

### 3.15 `overlay_settings`, `window_states`, `hotkeys`
- `overlay_settings` (một hàng): chế độ hiển thị, cỡ chữ, màu (`#RRGGBB`), độ trong, vị trí cửa sổ S01. Giữ nguyên bản .NET.
- `window_states(window_key PK, x, y, width, height, is_maximized, updated_at)`: vị trí cửa sổ `main`, `quick_translate`, `ask_ai`, `inline_preview`. Thay cho bảng `ui_state` ADR-6 đề xuất, vì dữ liệu có cấu trúc cố định nên dùng cột thay vì JSON.
- `hotkeys(action PK, accelerator, enabled, updated_at)`: `action` thuộc danh sách đóng (`quick_translate`, `inline_translate`, `ask_ai`, `capture_region`, `screenshot_translate`); `accelerator` theo cú pháp Tauri; duy nhất không phân biệt hoa thường (AC-50.3). Phím mặc định trong file SQL là **đề xuất**, ui-designer và chủ chốt.

## 4. Ảnh chụp: lưu file ngoài DB hay BLOB

**Quyết định: file ngoài DB.** DB chỉ giữ `file_path` tương đối, `image_sha256`, `byte_size`, `mime_type`, kích thước điểm ảnh và mốc thời gian.

Lý do:
1. **Kích thước DB và WAL.** Tối đa 200 ảnh mỗi phiên, mỗi ảnh <= 2 MB, tức tới 400 MB một phiên. Nhét BLOB vào DB làm phình file, phình WAL mỗi lần ghi và làm `VACUUM`/sao lưu migration (mục 2) chậm theo.
2. **Mở danh sách nhanh.** Danh sách phiên và transcript không phải đọc qua trang chứa BLOB. SQLite lưu BLOB lớn thành chuỗi trang tràn, đọc hàng cạnh nó vẫn chạm trang đó khi quét.
3. **Xoá dễ và an toàn.** Xoá phiên là xoá thư mục `sessions/<id>/captures/` một lần, và có thể xoá an toàn từng ảnh. BLOB cần `VACUUM` mới trả dung lượng.
4. **Gửi AI và hiển thị.** Webview tải ảnh trực tiếp từ file, không cần giải mã BLOB sang bộ nhớ. Băm SHA-256 để đối chiếu với ảnh đã gửi (AC-48.5).
5. **Giữ nhất quán với bản .NET** (cùng cách lưu) và với file ghi âm (cùng dạng `file_path`), nên nhập dữ liệu v2 chỉ cần chép đường dẫn.

Đánh đổi và cách xử lý: file và DB có thể lệch (file mất, hàng còn). Khi mở phiên, app kiểm file tồn tại; thiếu file thì hiện chỗ trống có chữ "Ảnh không còn" và không báo lỗi. Ghi file trước, rồi mới `INSERT`; lỗi ghi DB thì xoá file vừa ghi. Đường dẫn bị ràng buộc `LIKE 'sessions/' || session_id || '/captures/%'` để không trỏ ra ngoài thư mục dữ liệu app (chống path traversal).

## 5. Khoá API: ở Keychain, không ở DB

**Không bảng nào, cột nào trong DB giữ khoá hay token.** Cụ thể:
- Khoá Soniox, Gemini, OpenAI, token Google Drive, secret webhook Javis: lưu ở Keychain của hệ điều hành qua crate `keyring` (ADR-5). Giao diện lệnh Tauri chỉ có `has_api_key` và `set_api_key`, **không có `get_api_key`** trả khoá về webview.
- DB chỉ giữ những thứ KHÔNG phải bí mật: tên model, URL Ollama (`ai_provider_settings.base_url`), id thư mục Drive, dấu đồng ý.
- `last_error` ở `session_syncs`, `sync_jobs`, `session_audio_file_syncs`, `ai_messages.error_code` chỉ chứa mã lỗi, không chứa khoá, token hay nội dung họp.
- Đã kiểm: truy vấn `pragma_table_info` trên mọi bảng không thấy cột nào tên chứa `api_key` (kết quả 0, mục 8).

## 6. Ma trận user story và bảng

| US | Nội dung | Bảng chính |
|---|---|---|
| US-31 | Quick Translate | `quick_translations`, `settings` (`quick_*`), `hotkeys`, `usage_logs` |
| US-32 | Mức dùng và chi phí | `usage_logs`, view `v_usage_daily`, `settings` (`cost_cap_*`) |
| US-44 | Chọn ngôn ngữ nghe và đích | `sessions` (`target_lang`, `listen_langs`), `settings` (`record_*`, `quick_*`) |
| US-46 | Hỏi AI trên biên bản | `ai_conversations`, `ai_messages`, `ai_message_citations`, `ai_messages_fts` |
| US-100..US-112 | Hỏi AI gọi Javis bằng token chat (ADR-25) | `javis_ask_settings`, `javis_ask_brains`, `ai_javis_chats`, `ai_javis_turns`, `ai_conversations`, `ai_messages` |
| US-47 | Cấu hình nhà cung cấp AI | `ai_provider_settings`, `ai_chips`, `settings` (`ai_*`) |
| US-48 | Ảnh chụp vùng màn hình | `screen_captures`, `highlights`, `ai_messages` (`screen_capture_id`, `image_sha256`) |
| US-49 | Ngôn ngữ giao diện | `settings.ui_language` |
| US-50 | Phím tắt toàn cục | `hotkeys` |
| US-51, US-54 | Khởi động cùng máy, giữ máy thức | `settings` (`launch_at_login`, `keep_awake_while_recording`) |
| US-55 | Lưu trữ cục bộ | `sessions`, `caption_lines`, `caption_lines_fts`, `schema_migrations` |
| US-33 | Cập nhật tự động | `settings.auto_update_enabled` |
| US-03, US-04, US-27 | Thuật ngữ, từ mới | `glossary_terms`, `glossary_terms_fts`, `vocabulary_suggestions`, `v_new_words` |
| US-05 | Cửa sổ phụ đề nổi | `overlay_settings`, `window_states` |
| US-17 | Đánh dấu | `highlights`, `highlights_fts` |
| US-21 | Ngắt đoạn | `settings`/`sessions` (`segment_*`), `caption_lines.line_group_seq` |
| US-22 | Ghi âm | `session_audio_files`, `session_audio_file_syncs`, `v_audio_storage_usage` |
| US-10 | Đồng bộ Drive | `session_syncs`, `sync_jobs`, `settings` (Drive) |

## 7. Ánh xạ field v2 (.NET) sang v3 (AC-55.9)

Quy tắc chung: v3 **mặc định bắt đầu trống**, 0 file của bản 2 bị sửa hay xoá. Nhập là tuỳ chọn, người dùng bấm "Nhập dữ liệu từ bản 2". Cách nhập: sao chép `app.db` cũ sang file tạm, `ATTACH` file tạm, chạy `INSERT ... SELECT` theo thứ tự khoá ngoại (`sessions`, `caption_lines`, `caption_line_group_translations`, `session_events`, `session_audio_files`, `screen_captures`, `highlights`, `glossary_terms`, `vocabulary_suggestions`, `ai_conversations`, `ai_messages`, `ai_message_citations`), rồi `INSERT INTO caption_lines_fts(caption_lines_fts) VALUES('rebuild');` và các FTS khác tương tự.

| Bảng.cột v2 (.NET) | Bảng.cột v3 | Cách chuyển |
|---|---|---|
| sessions.session_id, title, started_at, ended_at, duration_ms, status, created_at, updated_at | cùng tên | Chép nguyên. |
| sessions.translation_option | (bỏ) | v3 chỉ Soniox. Bỏ giá trị. |
| sessions.capture_mode | (bỏ) | Không còn khái niệm. |
| sessions.lang_a | sessions.legacy_lang_a, sessions.listen_langs | `legacy_lang_a = lang_a`; `listen_langs = json_array(lang_a)`. Mã chuyển sang BCP-47 (xem dòng dưới). |
| sessions.lang_b | sessions.legacy_lang_b, sessions.target_lang | `legacy_lang_b = lang_b`; `target_lang = COALESCE(target_lang v2, lang_b)`. |
| sessions.target_lang (v2, có thể NULL) | sessions.target_lang | Chép; nếu NULL dùng `lang_b`. NOT NULL ở v3. |
| sessions.listen_langs (v2) | sessions.listen_langs | Chép; nếu NULL dùng `json_array(lang_a)`. |
| mã ngôn ngữ chữ thường (`pt-pt`) | BCP-47 (`pt-PT`) | Chuẩn hoá khi nhập: phần vùng viết hoa. Chưa có bảng ánh xạ đầy đủ, **cần xác minh** ở spike nhập dữ liệu. |
| sessions.audio_source_mode, segment_*, audio_recording_enabled, vocabulary_*_count | cùng tên | Chép nguyên. |
| caption_lines.* (mọi cột) | cùng tên | Chép nguyên. Cột mới `target_lang` điền = `sessions.target_lang` của phiên chứa, trừ dòng `gap` (NULL). |
| caption_line_group_translations.*, session_events.* | cùng tên | Chép nguyên. |
| session_audio_files.*, session_audio_file_syncs.* | cùng tên | Chép nguyên; chép luôn file âm thanh vào `sessions/<id>/audio/` rồi sửa `file_path`. |
| screen_captures.* | cùng tên | Chép nguyên; cột mới `note` để NULL. Chép file ảnh. |
| highlights.* | cùng tên | Chép nguyên. |
| glossary_terms.term_en | glossary_terms.term_source | Đổi tên; `source_lang` lấy theo cột v2, nếu v2 cố định `en` thì điền `en`. |
| glossary_terms.term_vi | glossary_terms.term_target | Đổi tên; `target_lang` lấy theo cột v2, nếu v2 cố định `vi` thì điền `vi`. |
| glossary_terms.(term_kind, added_from, last_used_at, is_keep_original, source_lang, target_lang) | cùng tên | Chép. |
| vocabulary_suggestions.* | cùng tên | Chép nguyên. |
| ai_conversations.* | cùng tên | Chép; cột mới `provider` điền `javis` (chat cũ đi qua webhook Javis), `model_name`, `title` để NULL. |
| ai_messages.* | cùng tên | Chép; cột mới (`chip_kind`, `retry_of_message_id`, `input_tokens`, `output_tokens`) để NULL. |
| ai_message_citations.* | cùng tên | Chép nguyên. |
| session_syncs.*, sync_jobs.* | cùng tên | Chép nguyên (nếu người dùng giữ kết nối Drive). |
| settings.ui_language `'vi'` (hoặc giá trị khác `pt-PT`/`en`) | settings.ui_language | **Không nhập được**: v3 chỉ `pt-PT` và `en`. Dùng mặc định `pt-PT`. |
| settings.target_lang / listen_langs (v2 màn Ghi) | settings.record_target_lang / record_listen_langs | Đổi tên; chuẩn hoá BCP-47. |
| settings.(segment_*, audio_*, cost_cap_usd_cents_per_hour, sync_enabled, drive_*, consent_*, show_provisional_translation, retranslate_paragraph_enabled, render/capture_device_*) | cùng tên | Chép nguyên. |
| settings.* mới ở v3 | (không có ở v2) | `cost_cap_usd_cents_per_day`, `quick_*`, `ai_*`, `auto_update_enabled`, `launch_at_login`, `keep_awake_while_recording`: dùng mặc định. |
| overlay_settings.* | cùng tên | Chép nguyên. |
| (không có ở v2) | quick_translations, usage_logs, hotkeys, window_states, ai_provider_settings, ai_chips | Bảng mới, bắt đầu trống hoặc theo giá trị khởi tạo. Số liệu chi phí cũ (nếu có) không nhập. |
| Khoá bí mật (Soniox, Drive, Javis) | (Keychain) | Không nằm trong DB v2 hay v3; v3 đọc lại từ Keychain nếu bản 2 đã dùng Windows Credential Manager hoặc Keychain, nếu không thì hỏi lại người dùng. [CHƯA XÁC MINH cách bản 2 lưu] |

## 8. Truy vấn mẫu cho các tiêu chí đo được

Mọi truy vấn dưới đây đã chạy trên SQLite 3.54.0 với schema thật (kết quả trong báo cáo của task). Phép đo thời gian ở dữ liệu lớn (100 phiên, 100.000 dòng) **chưa chạy**: thuộc spike S5.

**Mở danh sách 100 phiên, <= 2 giây (AC-08.1 / AC-55.3).** Phải dùng chỉ mục, không quét và sắp xếp lại:
```sql
SELECT s.session_id, s.title, s.started_at, s.duration_ms, s.status,
       (SELECT count(*) FROM caption_lines c WHERE c.session_id = s.session_id) AS line_count
FROM sessions s
ORDER BY s.started_at DESC, s.session_id DESC
LIMIT 100 OFFSET 0;

EXPLAIN QUERY PLAN
SELECT session_id, title, started_at, duration_ms, status
FROM sessions ORDER BY started_at DESC, session_id DESC LIMIT 100;
-- kết quả thật: SCAN sessions USING INDEX idx_sessions_started_at (không có USE TEMP B-TREE)
```
Gợi ý đo ở S5: nạp 100 phiên, mỗi phiên 1.000 dòng, dùng `.timer on`; mục tiêu < 2.000 ms gồm cả đếm dòng. Nếu `count(*)` chậm, lưu `line_count` thành cột đệm bằng trigger.

**Tìm toàn văn FTS5 (AC-55.2, AC-55.3 p95 <= 300 ms trên 100.000 dòng).** Tìm không dấu, trả đoạn trích, xếp theo độ liên quan:
```sql
SELECT c.session_id, c.caption_line_id, c.offset_ms,
       snippet(caption_lines_fts, 1, '[', ']', '...', 12) AS translated_snippet,
       snippet(caption_lines_fts, 0, '[', ']', '...', 12) AS source_snippet
FROM caption_lines_fts
JOIN caption_lines c ON c.caption_line_id = caption_lines_fts.rowid
WHERE caption_lines_fts MATCH 'traducao'
ORDER BY bm25(caption_lines_fts)
LIMIT 50;
```
Tìm theo cụm: `MATCH '"trien khai"'`; tiền tố: `MATCH 'trien*'`; chỉ một cột: `MATCH 'translated_text:traducao'`. Kết quả thật: `traducao` khớp `tradução` (1 hàng), `trien khai` khớp `triển khai` (1 hàng).

**Kiểm đúng chỉ mục FTS sau khi nhập:**
```sql
INSERT INTO caption_lines_fts(caption_lines_fts) VALUES('integrity-check');
```

**Mức dùng theo ngày trong một tuần (AC-32.1).**
```sql
SELECT local_date, provider, sum(est_cost_usd_micros) / 1000000.0 AS usd, sum(audio_ms) / 1000 AS audio_s
FROM usage_logs
WHERE local_date BETWEEN ?1 AND ?2
GROUP BY local_date, provider
ORDER BY local_date;
```
Chi phí một giờ họp (trần AC-24.9): `SELECT sum(est_cost_usd_micros) FROM usage_logs WHERE session_id = ?1 AND occurred_at >= ?2;`

**Dọn lịch sử Quick Translate (AC-31.7).**
```sql
DELETE FROM quick_translations WHERE created_at < strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '-30 days');
-- trần 50 mục mỗi origin do trigger trg_quick_translations_cap tự giữ
```

**Số ảnh mỗi phiên và ảnh chưa đính kèm (AC-48.11).**
```sql
SELECT session_id, count(*) AS n, sum(byte_size) AS bytes FROM screen_captures GROUP BY session_id;
```

**Xoá lịch sử chat của một phiên (AC-46.4, AC-46.8).**
```sql
DELETE FROM ai_conversations WHERE session_id = ?1;   -- ai_messages, citations xoá theo CASCADE
```

**Kiểm toàn vẹn sau nâng cấp (AC-55.7).**
```sql
PRAGMA integrity_check;        -- kết quả thật: ok
PRAGMA foreign_key_check;      -- kết quả thật: không có dòng
PRAGMA user_version;           -- kết quả thật: 10
```

## 9. Dữ liệu nhạy cảm

| Dữ liệu | Nơi | Xử lý đề xuất |
|---|---|---|
| Nội dung họp (chữ gốc, bản dịch, tiêu đề, ghi chú, chat AI) | `sessions.title`, `caption_lines`, `caption_line_group_translations`, `highlights.note`, `screen_captures.note`, `ai_messages.content`, `quick_translations` | Chỉ lưu cục bộ. Không đưa vào log, báo lỗi hay đo lường. Không mã hoá cấp cột (cần cho FTS); bảo vệ bằng quyền thư mục dữ liệu người dùng. Mã hoá cả DB (SQLCipher) **chưa quyết**, nằm ngoài phạm vi, hỏi chủ nếu cần. |
| Giọng người họp | `session_audio_files.file_path` (file ngoài DB) | Cần đồng ý ghi âm (`settings.audio_recording_consent_at`). Xoá phiên xoá file. |
| Ảnh màn hình họp | `screen_captures.file_path` (file ngoài DB) | Xoá phiên xoá thư mục. Băm SHA-256 không lộ nội dung. |
| Email tài khoản Google | `settings.drive_account_email` | PII. Xoá khi Ngắt kết nối. |
| Tên session chụp lại lúc hỏi (ADR-24, V19) | `ai_message_sessions.session_name` | Dữ liệu nhạy cảm (tên cuộc họp). Chỉ cục bộ, không vào nhật ký chẩn đoán, không đồng bộ Drive (AC-68.22c). Xoá lịch sử chat cascade xoá. Bảng này không có cột nội dung dòng chữ. |
| Liên kết chat với session phụ (V19) | `ai_conversation_sessions` | Chỉ id, không có nội dung; cho biết cuộc họp nào đã được hỏi cùng nhau, nên coi là siêu dữ liệu riêng tư. Không đồng bộ Drive. |
| Dấu đồng ý gửi session (V19) | `ai_provider_settings.ses_consent_version`, `ses_consented_at` | Không phải bí mật, nhưng là bằng chứng đồng ý riêng tư; thu hồi chỉ ở cửa sổ chính. |
| Công tắc gửi tên người nói (V19) | `settings.ai_send_speaker_names` | Mặc định 0: khi tắt, tên do chủ đặt (`session_speakers.display_name`) không được đọc ra để gửi AI. |
| Đường dẫn brain trên máy Javis (ADR-25, V20) | `javis_ask_brains.path`, `path_norm`, `server_path`; `ai_javis_chats.brain_path_snapshot`; `ai_javis_turns.server_brain_seen` | **[NHẠY CẢM vừa]**: lộ cấu trúc thư mục máy chủ. Chỉ trong DB cục bộ, không vào log, báo lỗi, đo lường hay đồng bộ Drive. Xoá chat cascade xoá `server_brain_seen` và snapshot. |
| Khoá phiên Javis (ADR-25, V20) | `ai_javis_chats.session_key` | **[NHẠY CẢM]**: không phải bí mật xác thực nhưng là chìa ghép phiên Javis của người dùng (kèm `session_id_hex`). Không đưa vào log, báo lỗi hay đo lường. |
| Cờ token và đồng ý Ask Javis (ADR-25, V20) | `javis_ask_settings.token_saved`, `token_saved_at`, `consent_*`, `consent_dest_hash`, `lan_confirmed_url_hash` | Không phải bí mật; **giá trị token không bao giờ vào DB** (Keychain, `SecretKind::JavisAskToken`). Băm địa chỉ/brain chỉ để biết đồng ý còn hiệu lực, không đảo ngược ra địa chỉ. |
| Khoá, token | Keychain | Không vào DB (mục 5). |

## 10. Điểm lệch và việc còn mở cho dev-lead

1. **user_version 10** là suy ra từ .NET (cuối ở 9), không phải số do kiến trúc sư chốt. Dev-lead xác nhận hoặc đổi số ở đầu file SQL.
2. **Giới hạn 100 lượt user mỗi phiên** (`trg_ai_messages_check_bi`) giữ từ .NET. Với nhiều cuộc chat mỗi phiên (US-46) có thể quá chặt; cần chủ xác nhận hoặc đổi sang giới hạn theo cuộc chat.
3. **AC-48.9 `screen_captures.note`** là đề xuất, chờ chủ xác nhận.
4. **Phím tắt mặc định** (`CmdOrCtrl+2`, `CmdOrCtrl+Shift+S`) là đề xuất, ui-designer và chủ chốt.
5. **FTS5 có sẵn trong `rusqlite` bundled** chưa xác minh trên mọi nền tảng (Windows, macOS). Kiểm ở spike S5.
6. **AC-55.3** (100.000 dòng, p95 <= 300 ms) và **AC-55.6** (dung lượng DB <= 3 lần chữ thô) chưa đo; cần dữ liệu thật ở S5.
7. **Bảng ánh xạ mã ngôn ngữ** v2 chữ thường sang BCP-47 chưa đầy đủ (mục 7).
8. **`translation_mode`** chỉ có `one_way`; `two_way` chờ CQ-v3-5.
9. **Một luồng ghi, đọc qua kết nối riêng** (WAL cho phép đọc song song): bên ghi duy nhất là `rlt-core`; truy vấn danh sách và tìm kiếm dùng kết nối chỉ đọc để khỏi chặn ghi phụ đề.
