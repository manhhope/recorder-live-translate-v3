# Sửa lỗi "UNIQUE constraint failed: sessions.status" khi bấm phiên mới (bản test-integration-123)

**CHƯA qua reviewer.** Đây là bản THỬ KHÔNG KÝ, không phải bản phát hành. Không tag, không GitHub Release, không merge vào `main`, version trong app vẫn **3.0.5**.

## 1. Nhánh, commit, bản build

| Mục | Giá trị |
|---|---|
| Nhánh sửa | `fix/recording-stuck`, tách từ `test/integration-123` (tip `3991967`), worktree riêng `projects/rlt-fix-recording-stuck` |
| Commit sửa | `f41218a` |
| Gộp vào nhánh test | `05b7f8e` (merge commit, `--no-ff`) trên `test/integration-123`; đã push |
| `main` | KHÔNG đổi (local `b87381b`, `origin/main` `8bc2a77` giữ nguyên); không tag; version vẫn 3.0.5 |
| Nhánh build phụ | `test/win-build-integration-123-fix-05b7f8e` (chỉ chứa `.github/workflows/win-test-build.yml` ghim `ref: 05b7f8eb72a5b74652f0a1647f3578df3fdad80f`) |
| Run GitHub Actions | 47510940042, workflow `win-test-build`, kết quả `success`; log xác nhận checkout đúng `05b7f8eb72a5b74652f0a1647f3578df3fdad80f` và `git rev-parse HEAD` in lại đúng SHA đó |
| File cài | `projects/recorder-live-translate/builds/windows/Recorder-Live-Translate-win-3.0.5-test-integration-123-fix-05b7f8e-setup.exe` (8.689.102 byte, NSIS không ký, Windows x64) |
| SHA-256 | `35e4fb762439b6df43e28be0ae067b318c4b860e59130a869cd2eaa72855c4f1` (file `.sha256` cạnh file exe) |

Commit docs chứa báo cáo này nằm SAU `05b7f8e` và không đổi mã, nên exe khớp `05b7f8e`.

## 2. Nguyên nhân

`docs/schema-v3.sql:114` có chỉ mục duy nhất một phần:

```sql
CREATE UNIQUE INDEX uq_sessions_one_recording ON sessions (status) WHERE status = 'recording';
```

Tối đa một hàng `status='recording'`. Phiên chỉ rời `recording` khi `finish_session` chạy (Dừng, hoặc lỗi mở nguồn). Nếu app chết giữa phiên (crash, tắt nguồn, kill tiến trình), hàng đó kẹt ở `recording` mãi. Lần mở app sau, mọi `create_session` đều vấp chỉ mục này và hiện lỗi thô `UNIQUE constraint failed: sessions.status`.

Schema ghi sẵn ý đồ ở dòng 113 ("mở app tìm nhanh phiên recording mồ côi để chuyển sang interrupted (AC-55.5)") nhưng mã Rust KHÔNG có bước đó: `git grep` không thấy chỗ nào đổi `recording` sang `interrupted` lúc khởi động. Cùng lý do với `uq_session_audio_files_one_recording` (dòng 258): file audio đang ghi của phiên kẹt cũng kẹt `file_status='recording'`.

### Output tái hiện (trước khi sửa, db có phiên `recording` kẹt rồi chèn phiên mới)

Test `tai_hien_phien_ket_chan_phien_moi` chạy trên mã chưa sửa:

```
running 1 test
TAI HIEN (sqlite tho): UNIQUE constraint failed: sessions.status
test tai_hien_phien_ket_chan_phien_moi ... ok
```

Tái hiện thứ hai bằng `sqlite3` 3.54.0 trên db dựng từ `docs/schema-v3.sql` (phiên `aaaaaaaa-...` kẹt `recording`, chèn thêm phiên `bbbbbbbb-...`):

```
Error in 2nd command line argument: UNIQUE constraint failed: sessions.status
```

Đường lỗi trong app (trước khi sửa): `Store::create_session` trả `StoreError::Sqlite`, `CoreError::Store("sqlite: UNIQUE constraint failed: sessions.status")`, giao diện nhận `storage|loi luu tru: sqlite: UNIQUE constraint failed: sessions.status`, tức đúng thông báo chủ gặp.

## 3. Cách sửa

1. `crates/rlt-store/src/store.rs`, `Store::recover_interrupted_sessions()` (một transaction, chạy lại là no-op):
   - Mọi phiên `status='recording'` đổi thành `interrupted`.
   - `duration_ms` = mốc hoạt động cuối (lớn nhất của `end_offset_ms`/`offset_ms` dòng biên bản và `end_offset_ms`/`start_offset_ms` file audio; không có gì thì 0). `ended_at` = `started_at` + `duration_ms` (thỏa CHECK: phiên không `recording` phải có `ended_at`).
   - `session_audio_files` còn `recording` của các phiên đó đổi thành `truncated`, đặt `end_offset_ms`/`duration_ms`, ghi `last_error='recovered_on_startup: ...'`; giữ nguyên `byte_size` và `file_path`.
   - KHÔNG xoá hàng nào, không đụng dòng biên bản, ảnh chụp, đánh dấu.
2. `src-tauri/src/main.rs`: gọi `session::service::recover_stuck_sessions` ngay sau khi mở kết nối phiên, TRƯỚC khi `SessionState` nhận lệnh ghi. Có kết quả thì ghi một dòng log `stuck_sessions_recovered sessions=.. audio_files_closed=.. session_ids=..` vào `session-errors.log` và `diag.log`; lỗi phục hồi chỉ ghi log `stuck_sessions_recover_failed`, không chặn mở app.
3. Lỗi rõ ràng khi vẫn vấp UNIQUE: `StoreError::RecordingExists` (map từ lỗi UNIQUE đúng cột `sessions.status`), `CoreError::RecordingExists`, `SessionService::start` trả mã `session_stuck`. Giao diện hiện khoá `err.sessionstuck` (en và pt-PT): "Một phiên trước vẫn còn mở sau khi app đóng bất ngờ. Khởi động lại app để tự đóng, rồi bắt đầu lại. Biên bản cũ được giữ." (bản gốc tiếng Anh/Bồ trong `src/locales`).

Diff: 11 file, +352/-3 (trong đó 190 dòng là file test mới).

## 4. Test

Test mới `crates/rlt-store/tests/recording_stuck.rs`:

| Trường hợp | Test | Kết quả |
|---|---|---|
| Không có phiên kẹt | `khong_co_phien_ket_thi_khong_doi_gi` | pass |
| Một phiên kẹt (mốc cuối 65 s thì `ended_at` = bắt đầu + 65 s, giữ 2 dòng biên bản) | `mot_phien_ket_duoc_chuyen_interrupted_va_giu_du_lieu` | pass |
| Phiên kẹt kèm audio đang ghi (file thành `truncated`, `byte_size` giữ 4096) | `phien_ket_kem_audio_dang_ghi_thi_dong_ca_file` | pass |
| Chạy hai lần liên tiếp, kể cả sau khi mở lại file db | `chay_hai_lan_lien_tiep_la_idempotent` | pass |
| Lỗi rõ ràng thay vì sqlite thô | `bat_dau_phien_moi_khi_con_phien_ket_tra_loi_ro_rang` | pass |
| Tái hiện | `tai_hien_phien_ket_chan_phien_moi` | pass |

Thêm test cấp dịch vụ trong `src-tauri/src/session/integration_tests.rs`: `stuck_recording_session_gives_clear_code_then_startup_recovery_unblocks_start` (có phiên kẹt thì `start` trả đúng `session_stuck`, sau khi phục hồi lúc khởi động thì `start` chạy được và phiên cũ là `interrupted`): pass.

```
running 6 tests
test khong_co_phien_ket_thi_khong_doi_gi ... ok
test bat_dau_phien_moi_khi_con_phien_ket_tra_loi_ro_rang ... ok
test phien_ket_kem_audio_dang_ghi_thi_dong_ca_file ... ok
test mot_phien_ket_duoc_chuyen_interrupted_va_giu_du_lieu ... ok
test tai_hien_phien_ket_chan_phien_moi ... ok
test chay_hai_lan_lien_tiep_la_idempotent ... ok
test result: ok. 6 passed; 0 failed; 0 ignored
```

Máy chạy: macOS arm64 của dev, KHÔNG phải Windows. Mã sửa không phụ thuộc hệ điều hành (chỉ SQL qua `rusqlite`).

### 4.1 `cargo clippy --workspace --all-targets -- -D warnings`

```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.17s
CLIPPY_EXIT=0
```

### 4.2 `cargo test --workspace`

```
53 nhom ket qua: passed=1212 failed=0 ignored=2 (khong nhom nao khac "ok")
CARGO_TEST_EXIT=0
```

Trước khi sửa (báo cáo bản `47194d3`): 1205 passed, 2 ignored. Chênh +7 đúng bằng 6 test store mới và 1 test dịch vụ mới. Hai test `ignored` là của dự án từ trước.

### 4.3 Playwright (toàn bộ, `npx playwright test`)

```
  204 skipped
  527 passed (58.5s)
PW_EXIT=0
```

`204 skipped` là các test bị `test.skip` theo project (chromium / chromium-win) có sẵn trong bộ test, không phải do việc này. Playwright ghi đè các ảnh chụp tham chiếu `test/e2e/screenshots/*.png` đang được git theo dõi; tôi đã `git checkout` lại chúng, KHÔNG đưa vào commit.

### 4.4 Kiểm tra giao diện khác

```
npm run scan:i18n   -> Quet 109 tep trong src/ (khong co chuoi cung)
npm run check:caps  -> OK: 99 lenh ... (4 dong OK)
npm run test:api    -> tests 7, pass 7, fail 0   (da them "session_stuck" vao danh sach ma co khoa i18n)
npm run test:unit   -> tests 150, pass 150, fail 0
```

**Lỗi có sẵn, KHÔNG do bản sửa này:** `npm run test:i18n` báo 1 test fail (`ask.img.tray_label` vi phạm quy ước đặt khoá). Lỗi này có y hệt trên `test/integration-123` tip `3991967` trước khi tôi sửa gì. Không nằm trong phạm vi nên tôi không đụng; đề xuất sửa riêng (đổi tên khoá thành `ask.img.trayLabel` hoặc theo quy ước test, kèm cập nhật chỗ dùng).

## 5. Lệch và giới hạn

- CHƯA chạy trên Windows thật: chưa kiểm cài bản mới trên máy có phiên kẹt rồi bấm phiên mới (việc của chủ, xem mục 7).
- `ended_at` của phiên kẹt là ước lượng theo mốc hoạt động cuối trong db, không phải lúc app thật sự chết (db không ghi lúc đó). Phiên kẹt không có dòng biên bản nào sẽ có `duration_ms=0`.
- `byte_size` của file audio bị cắt giữ nguyên số trong db (có thể nhỏ hơn dung lượng file thật trên đĩa). Không quét đĩa để cập nhật, vì lớp store không biết thư mục dữ liệu; file `.wav` trên đĩa vẫn còn và không bị xoá.
- Phục hồi chỉ chạy lúc khởi động. Nếu vì lý do nào đó vẫn còn phiên kẹt trong lúc app chạy (ví dụ phục hồi lỗi), bấm phiên mới sẽ hiện thông báo `session_stuck`, khởi động lại app là xử lý.
- Hai kết nối khác trong `main.rs` (Javis sync, v.v.) không bị ảnh hưởng: phục hồi chạy một lần ở kết nối phiên, trước khi nhận lệnh ghi.

## 6. Cứu db hiện tại nếu bản cũ để lại phiên kẹt

**Cách chính (khuyên dùng): chỉ cần cài bản mới và mở app.** Bản mới tự đổi phiên kẹt thành `interrupted` ngay lúc mở, không cần làm gì thêm. Phiên cũ vẫn xem được trong danh sách phiên (nhãn bị ngắt), biên bản còn nguyên. Kiểm tra: trong `session-errors.log` có dòng `event=stuck_sessions_recovered`.

**Cách thủ công (nếu muốn xử trước khi cài):** cần `sqlite3` (tải từ sqlite.org, gói "sqlite-tools" cho Windows).

1. Đóng hẳn app (kiểm Task Manager không còn `rlt-app`).
2. Sao lưu: thư mục dữ liệu là `%APPDATA%\com.mmola.recorderlivetranslate\`. Chép cả ba file `rlt.db`, `rlt.db-wal`, `rlt.db-shm` (nếu có) sang chỗ khác.
3. Lưu đoạn SQL dưới đây thành `rescue.sql`, rồi chạy `sqlite3 "%APPDATA%\com.mmola.recorderlivetranslate\rlt.db" ".read rescue.sql"`.
4. Kiểm: `sqlite3 rlt.db "SELECT session_id,status,ended_at FROM sessions WHERE status='recording';"` phải trả rỗng. Mở app và bấm phiên mới.

```sql
BEGIN IMMEDIATE;
CREATE TEMP TABLE stuck AS
  SELECT s.session_id AS id,
         MAX(0,
             COALESCE((SELECT MAX(COALESCE(c.end_offset_ms, c.offset_ms)) FROM caption_lines c WHERE c.session_id = s.session_id), 0),
             COALESCE((SELECT MAX(COALESCE(a.end_offset_ms, a.start_offset_ms)) FROM session_audio_files a WHERE a.session_id = s.session_id), 0)) AS dur
    FROM sessions s WHERE s.status = 'recording';
UPDATE session_audio_files
   SET file_status = 'truncated',
       end_offset_ms = MAX(start_offset_ms, (SELECT dur FROM stuck WHERE id = session_id)),
       duration_ms = MAX(start_offset_ms, (SELECT dur FROM stuck WHERE id = session_id)) - start_offset_ms,
       last_error = 'manual_rescue: app closed before the recording was stopped',
       updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
 WHERE file_status = 'recording' AND session_id IN (SELECT id FROM stuck);
UPDATE sessions
   SET status = 'interrupted',
       duration_ms = (SELECT dur FROM stuck WHERE id = session_id),
       ended_at = COALESCE(strftime('%Y-%m-%dT%H:%M:%fZ', started_at, '+' || ((SELECT dur FROM stuck WHERE id = session_id) / 1000.0) || ' seconds'), started_at),
       updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
 WHERE status = 'recording';
DROP TABLE stuck;
COMMIT;
```

Đoạn SQL này đã chạy thử bằng `sqlite3` 3.54.0 trên db dựng từ `docs/schema-v3.sql` có một phiên kẹt kèm file audio và một dòng biên bản ở mốc 65 000 ms:

```
interrupted|2026-12-01T08:01:05.000Z|65000
truncated|65000|65000|10
```

Chạy lại lần hai không đổi gì. Không có lệnh `DELETE`, nên không mất dữ liệu.

## 7. Việc còn lại của chủ

- Chạy thử exe mới trên Windows (cài đè, mở app, bấm phiên mới) và xác nhận không còn lỗi UNIQUE; nếu trước đó db đang kẹt, kiểm thêm phiên cũ hiện là "bị ngắt" với biên bản còn nguyên.
- Gửi reviewer duyệt bản sửa (`f41218a`, merge `05b7f8e`) trước khi coi là đạt.
- Cứu db hiện tại theo mục 6 nếu muốn xử trước khi cài bản mới.
