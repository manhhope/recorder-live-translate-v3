# Báo cáo triển khai: Đồng bộ trực tiếp nội dung dịch lên Javis (ADR-23, US-80..86)

- Task: `t_42ef5a5c3508`, vai Developer.
- Nhánh: `feat/javis-sync` (từ `feat/integration-r1`, gốc merge 1226db8). Worktree `projects/rlt-javis-sync`.
- Chưa push, chưa merge, chưa tag, chưa build installer. Việc đó chờ Cổng 2 của chủ.

## 1. Đã làm

| US | Nội dung | Nơi |
|---|---|---|
| US-80 | Vòng đẩy nền: thread `javis-sync` riêng (mở `Store` riêng), không chặn STT hay dịch. Hàng đợi bền trong SQLite (bảng V17 `javis_sync_blocks`), trạng thái dirty, inflight, waiting_network, failed, delivered. Khoá idempotency `<session_id>:<block_start>:<part_no>:<final>:<gen>:<hash8>` có băm nội dung. Backoff 5/15/30/60/120 giây, jitter ±20%, lỗi sau 6 lần, trần 500 khối. Gom khối mặc định 30 phút (chỉnh 10..60), tách phần khi khối quá 200 KiB. | `crates/rlt-features/src/javis_sync.rs`, `src-tauri/src/session/javis.rs` |
| US-81 | Dựng nội dung file theo `javis-hook-dong-bo-cau-hinh.md`: gói 8 trường chuỗi (`schema="rlt-live-v1"`, `y`, `mo`, `d`, `hm`, `sid`, `part`, `content`), không có dòng `status` (Q-J1), gửi cả SRC và TGT (Q-J2). | `javis_sync.rs` (`render_session`) |
| US-82 | Phân loại phản hồi: 202 nhận, 200 `duplicate:true` tính thành công, 401 không thử lại, 429 theo `retry_after`, 413 tách khối, 5xx và mất mạng thì backoff (mất mạng không tính lần thử). Không theo redirect. Bắt buộc HTTPS, trừ loopback hoặc LAN đã được chủ đồng ý. | `javis_sync.rs` (`classify`, `endpoint_url`) |
| US-83 | Tab "Javis" trong Cài đặt: công tác (mặc định TẮT), địa chỉ và mã hook, nhãn brain, chu kỳ, độ dài khối, gửi tiêu đề, đồng ý đích đến, ô token (chỉ ghi, giao diện chỉ thấy `hasToken`), Thử kết nối, Thử lại ngay, Ngắt kết nối, danh sách 20 khối gần nhất, tiến độ đẩy bù. i18n en và pt-PT. | `src/screens/JavisTab.svelte`, `src/locales/*.json` |
| US-84 | Đẩy bù (backfill) chỉ phần đã ghi của phiên đang chạy khi bật công tác (Q-J3). | `begin_backfill` |
| US-85 | Token nằm trong Keychain qua `rlt-secrets` (`SecretKind::JavisToken`, tài khoản `javis-sync-token`). Công tác TẮT thì thread không đọc token. Lệnh Tauri `javis_get_config`, `javis_save_config`, `javis_action` chỉ mở cho cửa sổ `main`. Sự kiện `javis://status` chỉ gửi tới `main`, không mang token, địa chỉ hay nội dung. `scrub_log` che thêm Bearer ngắn và `Authorization`. | `session/javis.rs`, `capabilities/main.json`, `build.rs`, `service.rs` |
| US-86 | Dừng phiên thì đẩy khối cuối ngay; thread hồi phục sau panic và đưa `inflight` về `dirty`. | `javis_sync.rs` (`spawn_worker`) |

Lệnh Tauri thêm vào theo mục 10 của ADR. `ask-ai.json` không đổi (grep "javis" trong file đó ra 0 dòng); test `javis_commands_are_main_window_only` giữ điều này.

## 2. Kết quả kiểm thử (output thật)

Tất cả chạy trong worktree, sau commit cuối của mã nguồn.

### 2.1 cargo clippy

```
$ cargo clippy --workspace --all-targets -- -D warnings
    Checking rlt-features v3.0.5 (.../rlt-javis-sync/crates/rlt-features)
    Checking rlt-app v3.0.5 (.../rlt-javis-sync/src-tauri)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.83s
clippy exit 0
```

### 2.2 cargo test

```
$ cargo test --workspace
cargo test exit 0
Tổng cộng các dòng "test result": passed = 1155, failed = 0
```

Riêng mô-đun đồng bộ (26 test, trong đó 1 test mới thêm ở lượt này: `save_config_default_input_is_a_noop_and_keeps_toggle_off`):

```
$ cargo test -p rlt-features --lib javis_sync
test javis_sync::tests::classify_and_backoff ... ok
test javis_sync::tests::endpoint_rules ... ok
test javis_sync::tests::disabled_toggle_does_nothing_and_never_reads_the_token ... ok
test javis_sync::tests::gap_line_is_rendered ... ok
test javis_sync::tests::duplicate_200_counts_as_delivered_and_retry_after_crash_does_not_duplicate ... ok
test javis_sync::tests::new_line_in_delivered_block_resends_with_new_key_and_no_duplicate_lines ... ok
test javis_sync::tests::disconnect_deletes_queue_and_javis_settings ... ok
test javis_sync::tests::backfill_pushes_recorded_part_of_running_session_and_tracks_progress ... ok
test javis_sync::tests::happy_path_delivers_each_block_once_and_second_round_is_quiet ... ok
test javis_sync::tests::test_connection_maps_codes_and_never_writes ... ok
test javis_sync::tests::time_helpers_roundtrip ... ok
test javis_sync::tests::network_loss_waits_without_counting_attempts ... ok
test javis_sync::tests::queue_cap_drops_oldest_failed_blocks ... ok
test javis_sync::tests::big_block_is_split_into_parts_without_losing_or_duplicating_lines ... ok
test javis_sync::tests::save_config_default_input_is_a_noop_and_keeps_toggle_off ... ok
test javis_sync::tests::render_follows_hook_doc_no_status_line ... ok
test javis_sync::tests::save_config_rules_consent_and_destination_change ... ok
test javis_sync::tests::title_hidden_and_speaker_names_follow_switch ... ok
test javis_sync::tests::rate_limit_uses_retry_after_then_succeeds ... ok
test javis_sync::tests::stopping_the_session_sends_final_block_immediately ... ok
test javis_sync::tests::server_errors_back_off_then_fail_after_six_attempts_and_retry_now_recovers ... ok
test javis_sync::tests::token_canary_never_leaks_over_a_full_cycle ... ok
test javis_sync::tests::too_large_413_splits_and_resends ... ok
test javis_sync::tests::unauthorized_stops_without_retry_until_retry_now ... ok
test javis_sync::tests::worker_thread_delivers_wakes_on_stop_and_does_not_block_the_pipeline ... ok
test javis_sync::tests::worker_survives_a_panic_logs_it_and_recovers ... ok
test result: ok. 26 passed; 0 failed; 0 ignored; 0 measured; 7 filtered out; finished in 5.19s
```

Máy chủ Javis giả (`Fake`) phủ đủ: 202, 200 trùng, 401, 429 có `retry_after`, 413, 5xx, mất mạng, panic. "Không trùng dòng" được kiểm bằng hai test: gửi lại sau sập giữa chừng, và thêm dòng mới vào khối đã giao (khoá mới, không lặp dòng). "App bị kill giữa chừng" được mô phỏng bằng đưa `inflight` về `dirty` và chạy lại vòng.

### 2.3 Playwright (giao diện, lớp Tauri giả)

```
452 passed (56.3s)   204 skipped
```

Toàn bộ bộ test, không test nào fail. 204 test bị bỏ qua đến từ test có sẵn của dự án chỉ chạy ở một project (`chromium` hoặc `chromium-win`) hoặc cần cờ môi trường như `UX_SHOTS=1`; `javis.spec.ts` không có test nào bị bỏ qua. Tôi chưa đối chiếu từng test bị bỏ qua với bản gốc `feat/integration-r1`. `test/e2e/javis.spec.ts` có 12 test mới (công tác mặc định tắt, không hiện token, trạng thái, Thử kết nối, đồng ý đích đến, đẩy bù, ngắt kết nối, v.v.).

Chạy bằng file cấu hình tạm cổng 4193 vì cổng 4173 đang bị tiến trình khác giữ. File tạm đã xoá. Ảnh chụp có sẵn trong repo bị test ghi đè đã hoàn lại bằng `git checkout`.

### 2.4 Các kiểm tra khác

```
$ npm run check:caps
OK: 88 lenh goi tu api.ts, 88 nam trong manifest va deu duoc cap quyen
OK: quyen cap nhat chi o capabilities/main.json (cua so main), khong cap updater:* / process:*
OK: ask-ai chi co 7 quyen tai lieu can cho upload/xem/gan, khong co quyen thong ke/xoa/thu hoi

$ npm run scan:i18n
Quet 103 tep trong src/ (bo qua locales, i18n)
So chuoi cung tim thay: 0

$ npm run test:i18n     -> tests 12, pass 12, fail 0
$ npm run test:unit     -> tests 139, pass 139, fail 0
$ npx vite build        -> built in 401ms
```

Không có script `npm run check` (svelte-check) trong `package.json`, nên kiểm kiểu phía giao diện dựa vào `vite build` cộng bộ test trên.

`cargo fmt` không sạch trên toàn workspace từ trước (nó định dạng lại 28 file không liên quan). Vì vậy chỉ `rustfmt --edition 2021` trên file mới `javis_sync.rs` và `session/javis.rs`; file này `--check` sạch.

## 3. Bài test thật trên `localhost:7777`: KHÔNG chạy

Điều kiện của task: chỉ chạy khi hook đồng bộ đã qua spike lượt 3. Đọc lại **chỉ đọc** (SQLite `mode=ro`, token đọc trong tiến trình, chỉ in khớp hay không và nội dung `actions`):

```
wh_70430c3a6de7 Recorder Đồng bộ phiên họp match True actions: [] level: auto approve: []
```

Hook khớp token nhưng `actions` vẫn là mảng rỗng, tức không có hành động `javis_write_file`; gói nào gửi vào cũng chỉ được nhận, không ghi file. Khớp với mục 13 của `spike-javis-sync.md`. Vì vậy tôi **không gửi gói nào**, không tạo file nào trong EMBA, không có gì để dọn. File tạm của lần đọc (`/tmp/rlt-hookchk`) đã xoá.

Hệ quả: chưa có bằng chứng thật rằng một gói của app làm hook ghi đúng file `sources/live-translate/{y}-{mo}-{d}/{hm}-{sid}-{part}.md`, và độ trễ ghi (S1), ghi đè nguyên file, chặn `..` (S3) vẫn là các mục [CẦN SPIKE]. Chủ cần dán khối "Hành động" (mục 2.4 của `javis-hook-dong-bo-cau-hinh.md`, `kind: tool`, `tool: javis_write_file`, `approve: false`) vào hook `wh_70430c3a6de7` rồi chạy lại test thật.

## 4. Bằng chứng không lộ token

- Quét toàn bộ cây mã nguồn (trừ `target`, `node_modules`, `.git`, `dist`), thư mục output `/tmp/rlt-final` và `/tmp/pw-full.log` bằng nội dung thật của `/Volumes/Node/JavisOS/.javis-sync-token` (đọc trong tiến trình, chỉ in số file khớp): **0 file chứa token**.
- Trong mã chỉ có tên tài khoản Keychain `javis-sync-token` (`crates/rlt-secrets/src/lib.rs:64`), không phải giá trị.
- Các test dùng chuỗi giả `TOKEN-CANARY-<ngẫu nhiên>`; test `token_canary_never_leaks_over_a_full_cycle` kiểm canary không lọt vào log, cơ sở dữ liệu, sự kiện hay phản hồi giao diện.
- Giao diện chỉ nhận `hasToken` (bool). Lệnh `javis_get_config` không trả token.

## 5. Điểm lệch so với ADR và giới hạn đã biết

1. **Cờ tên người nói** (`sendSpeakerNames`) nằm ở `localStorage` phía giao diện (`drive-prefs`, dùng chung với Drive), được đẩy sang `AtomicBool` của Rust qua `javis_save_config` khi khởi động app và khi đổi. Chưa có cột trong DB. Test đơn vị mới xác nhận rằng gọi `save_config` với đầu vào mặc định là không làm gì và giữ công tác TẮT.
2. **Đổi `block_minutes` giữa chừng** có thể làm đường dẫn file trùng với khối đã giao (khoá idempotency khác nên vẫn gửi, nhưng hook ghi đè file cũ). Nên đổi độ dài khối khi không có phiên đang chạy. Chưa xử lý.
3. **Mã trả về của Thử kết nối** (ping không ghi) là [CẦN SPIKE]: chưa biết hook trả mã nào cho gói rỗng. Hiện app map 202, 200 và 401 thành kết quả, còn lại là lỗi chung.
4. **Địa chỉ LAN dùng http** không thử kết nối được trước khi chủ đồng ý đích đến.
5. Khối vẫn quá lớn sau 3 phần thì kết thúc ở trạng thái `javis.too_large` (không gửi tiếp).
6. Khoá i18n không dùng gạch dưới (test `moi khoa deu hop le` bắt buộc).

## 6. Điều kiện hoàn thành

| Điều kiện | Kết quả |
|---|---|
| File báo cáo có output thật | Có (file này) |
| Máy chủ giả phủ 202, 200 trùng, 401, 429, 5xx, mất mạng; không trùng dòng; có đẩy bù | Đạt (mục 2.2) |
| Grep xác nhận token không có trong mã, test, tài liệu, log | Đạt (mục 4) |
| Công tác mặc định TẮT; `ask-ai.json` không thêm lệnh Javis | Đạt (test mới, `check:caps`, grep) |
| Bài test thật qua hook | KHÔNG chạy: hook chưa có hành động ghi (mục 3) |

## 7. Việc còn lại cho chủ

1. Sửa hook `wh_70430c3a6de7`: dán khối "Hành động" ghi file (và nên đặt `limits`, `notify` theo mục 2.1), rồi giao lại lượt test thật 2099-01-01.
2. Duyệt Cổng review trước khi merge `feat/javis-sync` vào nhánh tích hợp.
3. Thử tab Javis trên Windows và macOS thật với Javis đang chạy (Keychain, hộp thoại đồng ý, mạng LAN).
4. Cho Reviewer độc lập và QA chạy vòng của họ.

## 8. Commit

- `dd5ceea` lõi đồng bộ (US-80..84, US-86)
- `417d840` lệnh Tauri, thread nền, che Bearer trong log (US-80, US-85)
- `7683fb1` tab Javis, i18n, mock và Playwright (US-83, US-85)
- Commit tiếp theo: test `save_config` mặc định và báo cáo này.
