# Sửa ba lỗi review NO-GO của nhánh `feat/noi-lease` (RV-L1, RV-L2, RV-L3)

- Nhánh: `feat/noi-lease` (worktree `/Volumes/Node/rlt-noi-lease`), sửa trên đầu nhánh `0aca14b` (sau thẻ t_3b8c33118b95). Không merge main, không push, không sửa VERSION hay CHANGELOG, server không bị sửa.
- Nguồn: `docs/review-noi-lease.md` (reviewer, commit 8615883).
- Việc còn lại của chủ: giao lại reviewer duyệt vòng 2; chủ duyệt Cổng 2 rồi quyết định merge.

## RV-L1 (chặn): tính tiền gấp sau khi nối lại bằng `resume_of`

**Nguyên nhân.** `reported` của app là số giây tích luỹ của CẢ PHIÊN (đồng hồ không reset). Server coi `reported_seconds` là số giây của RIÊNG từng lease và lease mới (tạo từ `resume_of`) bắt đầu từ 0. App vẫn gửi con số tích luỹ cho lease mới nên bị tính lại cả phần lease cũ (lease cũ đã bị tính bảo thủ theo TTL).

**Cách sửa (chỉ phía app).**
- `crates/rlt-guard/src/lease.rs`: `LeaseDriver` thêm `reported_base`. Khi `renew_ok` có `resume_of`, `reported_base = reported` (số giây tích luỹ lúc lease mới bắt đầu). Nhịp tim và renew gửi `lease_reported() = reported - reported_base`. Thêm `reported_base()` và `lease_reported()`.
- `crates/rlt-account/src/runner.rs`: `LeaseSession::end` gửi `reported - driver.reported_base()`.
- Gia hạn sớm (không `resume_of`) giữ nguyên lease_id ở server (cộng thêm `reserved_seconds` cho CÙNG lease) nên không đổi mốc, đúng như trước.
- Server không bị sửa.

**Test hồi quy.**
- `crates/rlt-account/tests/lease_flow.rs::rv_l1_resume_after_ttl_close_does_not_double_charge`: chạy `LeaseSession` thật qua máy chủ trong tiến trình (dùng chung `Rig`), ghi 600 s, mất kết nối 400 s (app vẫn ghi), nối lại bằng `resume_of`, ghi tiếp tới ~1081 s, `end`. Khẳng định lease cũ `expired`, lease mới chỉ bị tính vài chục giây, và tổng `charged` <= audio thật + 180 (phần bảo thủ của TTL), khác 1840.
- `crates/rlt-guard/tests/lease_ac.rs::rv_l1_sau_noi_lai_nhip_tim_gui_so_giay_rieng_cua_lease_moi`: máy trạng thái thuần, kiểm `reported_base` và nhịp tim sau nối lại gửi số giây riêng.

Xác nhận test bắt được lỗi: tạm gỡ bản sửa (`git apply -R`) thì test tích hợp thất bại với:

```
# TRƯỚC khi sửa (bug)
audio that = 1081 s; charged tung lease = [("...:7c9edeeeb0d089c0", "expired", 780, 600), ("...:6d8c9e3b010d8cd1", "ended", 1081, 1081)]; tong = 1861; lease moi charged = 1081
test result: FAILED. 0 passed; 1 failed
# SAU khi sửa
audio that = 1081 s; charged tung lease = [("...:f7df1b2bf78efd19", "expired", 780, 600), ("...:59cf1701a8b43775", "ended", 60, 60)]; tong = 840; lease moi charged = 60
test rv_l1_resume_after_ttl_close_does_not_double_charge ... ok
```

Tổng 840 s thấp hơn audio thật 1081 s vì 400 s lúc mất kết nối không bị tính (lease cũ chỉ bị tính tới hết TTL: 600 + 180 = 780). Tức không còn tính gấp. (Bản sửa chỉ đổi mốc của lease mới; cách tính bảo thủ của server cho lease cũ giữ nguyên.)

## RV-L2: danh sách cho phép `ws_url` bị vượt bằng `#`

**Sửa.** `src-tauri/src/session/service.rs::is_soniox_ws_url` giờ phân tích bằng `url::Url::parse` (thêm `url = "2"` vào `[dependencies]` của `src-tauri`; crate đã có sẵn trong `Cargo.lock`, chỉ thêm một dòng phụ thuộc). Chấp nhận khi: scheme `wss`, host là tên miền đúng bằng `soniox.com` hoặc đuôi `.soniox.com`, không có userinfo, không fragment, không cổng lạ.

**Test** (`only_real_soniox_hosts_receive_the_temp_key`): thêm ca bị từ chối `wss://evil.example#.soniox.com/x`, `wss://evil.example?.soniox.com/x`, `wss://evil.example\@stt-rt.soniox.com/x`, `wss://stt-rt.soniox.com@evil.example/x`, `wss://evil.example@stt-rt.soniox.com/x`, `wss://user:pw@stt-rt.soniox.com/x`, cổng `:8443`, fragment, host có dấu chấm cuối, `wss://evil.example/#@stt-rt.soniox.com/x`, IP v4/v6. Vẫn chấp nhận `wss://stt-rt.soniox.com/transcribe-websocket`, `wss://soniox.com/x` và dạng chữ hoa `wss://STT-RT.Soniox.com/...?x=1` (parser chuẩn hoá chữ thường).

## RV-L3: lỗi `lease_active` (409) có thông điệp riêng

- `src-tauri/src/lease_run.rs::start_error_code`: mã đã có tiền tố `lease_` (như `lease_active`) giữ nguyên, thay vì thành `lease_lease_active` (khoá i18n không tồn tại, rơi về `err.generic`). Khoá i18n là `err.leaseactive`.
- Thêm `err.leaseactive` vào `src/locales/en.json`, `vi.json`, `pt-PT.json`.
- Test: `lease_run::tests::start_error_codes_map_to_stable_ui_codes` (Rust), `src/lib/lease.test.ts` (danh sách mã Rust có khoá `err.*` thật, thêm `lease_active`, kiểm cả 3 ngôn ngữ qua test i18n), `test/e2e/lease.spec.ts` ca mới `lease_active (409): thong diep rieng, khong roi ve loi chung` cho en và pt-PT (spec này chỉ lặp hai ngôn ngữ đó, vi được kiểm bằng unit và i18n).
- Ghi chú: client vốn đã không thử lại 409 `lease_active` (`start_with_retry`), nên người dùng thấy ngay thông điệp riêng.

## Kết quả chạy lệnh (log thật, worktree `/Volumes/Node/rlt-noi-lease`, nhánh `feat/noi-lease`)

| # | Lệnh | Exit | Kết quả |
|---|---|---|---|
| 1 | `cargo test --workspace` | 0 | 1996 passed, 0 failed, 7 ignored (trước đó 1993; thêm 3 test: guard, lease_flow, lease_run) |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | 0 | không cảnh báo |
| 3 | `npm run test:unit` | 0 | tests 312, pass 312, fail 0 |
| 4 | `npm run test:i18n` | 0 | tests 20, pass 20, fail 0 |
| 5 | `RLT_E2E_PORT=4391 npx playwright test` (2 project: chromium và chromium-win) | 0 | 931 passed, 205 skipped, 0 failed (2.0 phút) |

Đuôi log nguyên văn:

```
# cargo test --workspace (tổng hợp từ các dòng "test result")
passed 1996 failed 0 ignored 7
   Doc-tests rlt_store
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
EXIT=0

# cargo clippy -D warnings
    Checking rlt-guard v3.0.5 (/Volumes/Node/rlt-noi-lease/crates/rlt-guard)
    Checking rlt-account v3.0.5 (/Volumes/Node/rlt-noi-lease/crates/rlt-account)
    Checking rlt-app v3.0.5 (/Volumes/Node/rlt-noi-lease/src-tauri)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.93s
EXIT=0

# test:unit
ℹ tests 312
ℹ pass 312
ℹ fail 0
ℹ duration_ms 1838.819875
EXIT=0

# test:i18n
ℹ tests 20
ℹ pass 20
ℹ fail 0
ℹ duration_ms 352.73475
EXIT=0

# playwright
  ✓  1136 [chromium-win] › test/e2e/windows.spec.ts:34:3 › Windows: cap nhat (US-33) › chu ky sai: khong cai (313ms)
  205 skipped
  931 passed (2.0m)
EXIT=0
```

Các test mới chạy riêng:

```
test rv_l1_resume_after_ttl_close_does_not_double_charge ... ok
test rv_l1_sau_noi_lai_nhip_tim_gui_so_giay_rieng_cua_lease_moi ... ok
test session::service::tests::only_real_soniox_hosts_receive_the_temp_key ... ok
test lease_run::tests::start_error_codes_map_to_stable_ui_codes ... ok
✓ [chromium] › test/e2e/lease.spec.ts:90:5 › Lease dich vu en › lease_active (409): thong diep rieng, khong roi ve loi chung en
✓ [chromium] › test/e2e/lease.spec.ts:90:5 › Lease dich vu pt-PT › lease_active (409): thong diep rieng, khong roi ve loi chung pt-PT
```

## Chưa làm / ngoài phạm vi

- RV-L4 (HTTP 20 s so với 10 s trong spec, hàng đợi `/end` không bền, `saturating_mul` cho `retry_after`, `getrandom` lỗi) không nằm trong ba mục được giao nên không đụng tới; reviewer đã xếp là xác nhận hoặc nit.
- Test gọi Soniox thật và đăng nhập Google thật vẫn chưa chạy (cần khoá và tiền).
- Đề xuất cho vòng review 2: chạy kịch bản nối lại bằng `lease_run` với đồng hồ giả (test mới chạy ở tầng `LeaseSession` + server trong tiến trình, chưa qua `lease_run.rs`).
