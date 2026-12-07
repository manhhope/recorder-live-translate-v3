# Chống quên tắt phiên: phần máy chủ, lớp 3 (hạn mức, lease, ADR §19)

Nhánh `feat/chong-quen-tat-phien-server`, tách từ `origin/main` `ba0ad90`. Không tag, không đẩy lên main. Soniox luôn là bản giả (backend mô phỏng, khoá `sim_...`, `ws_url` miền `.invalid`); cờ `blocked_v1` vẫn bật mặc định. Không đọc hay commit file bí mật thật.

## Đã làm

- `server/migrations/0002_chong_quen_tat_phien.sql`: bảng `usage_day`, `cap_hit`, `cap_config`, `cap_override`, `cap_audit`, `lease_request` và cột mới ở `lease`. Không có cột cho khoá lease, âm thanh, bản dịch hay nội dung họp.
- `server/src/caps.rs` (mới): ngày/tháng UTC, ba hạn mức (gói, tháng, ngày) lấy cái còn ít nhất, tầng cấu hình ghi đè tài khoản, cấu hình nóng, mặc định (sai thì về mặc định, không bao giờ "không giới hạn"), nhật ký đổi cấu hình, báo cáo ngày.
- `server/src/lease.rs` (viết lại): khoá sống `min(3600, còn lại + 60)`, cảnh báo 80% và còn 5 phút, cắt cứng sai số 60 giây, một lease hoạt động mỗi tài khoản, heartbeat 60 giây, `renew` và `end`, gia hạn sớm (khoá sống 660 giây, giữ chỗ cho luồng kế), `request_id` idempotent, nối lại (`resume_of_lease_id`, không tính vào 6 lần mỗi giờ), ân hạn 360 giây sau khi máy chủ khởi động, `reported_seconds` đơn điệu (giảm thì 422).
- `server/src/config.rs`, `service.rs`, `http.rs`, `db.rs`, `lib.rs`: cấu hình, giới hạn tần suất (gia hạn 30 lần mỗi giờ, API lease 30 mỗi phút mỗi tài khoản và 600 toàn cục), tham số HTTP mới, xoá dữ liệu hạn mức khi xoá tài khoản.
- Sổ ghi băm bằng pepper, giữ nguyên cách băm hiện có (không đụng tới).
- `server/README.md`: biến môi trường `RLT_CAP_DAY_SECONDS`, `RLT_CAP_MONTH_SECONDS`, `RLT_CAP_WARN_RATIO` và các trường API mới.
- Test mới `server/tests/chong_quen_tat_phien.rs` (37 test) cùng test đơn vị trong `caps.rs`.

## Bảng AC và test

| AC | Test |
|---|---|
| QT07.1 cộng đủ qua 100 nhịp tim giả, không tính hai lần | `ac_qt07_1_hundred_fake_heartbeats_...`, `ac_qt07_1_repeated_report_...` |
| QT07.2 min(gói, ngày, tháng) + 60 | `ac_qt07_2_lease_is_min_of_plan_day_and_month_plus_60` |
| QT07.3 mã lỗi riêng ngày/tháng, `resets_at` | `ac_qt07_3_day_and_month_...`, `ac_qt07_3_renew_is_refused_...` |
| QT07.4 dùng thử so với hạn mức, nêu đúng trần đang chặn | `ac_qt07_4_smaller_of_trial_and_cap_...` |
| QT07.5 cấu hình thiếu/sai về mặc định | `ac_qt07_5_missing_or_invalid_config_...`, `defaults_match_the_spec` |
| QT07.6 báo cáo ngày | `ac_qt07_6_daily_report_...` |
| QT08.1, 08.2, 08.4 cảnh báo 80%, còn 5 phút, đổi tỉ lệ có hiệu lực ngay | `ac_qt08_warns_at_80_percent_...`, `ac_qt08_4_changing_warn_ratio_...` |
| QT09.1 cắt cứng, vượt tối đa 60 giây | `ac_qt09_1_hard_cut_overshoot_is_at_most_60_seconds`, `ac_qt09_1_and_qt10_2_lowering_cap_...` |
| QT09.4 qua nửa đêm UTC giữa phiên | `ac_qt09_4_crossing_utc_midnight_...` |
| QT10.1 đến 10.5 đổi cấu hình, ghi đè theo tài khoản, nhật ký | `ac_qt10_config_change_...`, `ac_qt10_3_per_account_override_and_clear` |
| ADR §19.1 gia hạn sớm, `request_id`, lease cuối | `adr19_1_*` (5 test) |
| ADR §19.2 tần suất gia hạn, ân hạn 360 giây | `adr19_2_*` (3 test) |
| ADR §19.4 nối lại | `adr19_4_*` (2 test) |
| ADR §19.6 `reported_seconds` đơn điệu, `/end` idempotent | `adr19_6_reported_is_cumulative_...` |
| Biên: đúng tại trần | `exactly_at_the_cap_boundary` |
| Biên: hai lease đua nhau, đua giữa các tài khoản | `two_racing_leases_for_one_account_yield_exactly_one`, `racing_accounts_cannot_exceed_the_global_stream_cap` |
| Biên: đồng hồ lệch | `clock_skew_backwards_never_reduces_usage_...` |
| Biên: nhịp tim chậm | `slow_heartbeat_inside_ttl_is_counted_...` |
| Biên: sang tháng (cuối năm, tháng 2 nhuận) | `month_rollover_resets_the_month_cap_...` |
| Giới hạn tần suất | `lease_api_rate_limit_is_per_account_and_slides`, `adr19_2_renew_has_its_own_hourly_cap` |
| Nhật ký không lộ khoá hay token; CSDL không chứa khoá | `http_new_params_status_422_and_logs_never_contain_keys_or_tokens` |
| `blocked_v1` vẫn chặn mọi đường lease mới (backend thật) | `blocked_v1_still_blocks_every_new_lease_path_...` |

## Lệnh đã chạy và kết quả thật

`cargo test --workspace` (trong `/Volumes/Node/rlt-qt-server`): tổng cộng dồn các dòng `test result` là **1834 passed, 0 failed, 6 ignored**. Các dòng liên quan máy chủ:

```
Running unittests src/lib.rs (rlt_account_server)   test result: ok. 32 passed; 0 failed
Running tests/account.rs                            test result: ok. 18 passed; 0 failed
Running tests/chong_quen_tat_phien.rs               test result: ok. 37 passed; 0 failed
Running tests/drive_exchange.rs                     test result: ok. 14 passed; 0 failed
Running tests/google_exchange.rs                    test result: ok. 15 passed; 0 failed
Running tests/http.rs                               test result: ok. 5 passed; 0 failed
Running tests/idtoken_rs256.rs                      test result: ok. 19 passed; 0 failed
Running tests/lease.rs                              test result: ok. 18 passed; 0 failed
```

Clippy:

```
$ cargo clippy --workspace --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 19s
$ (cd server && cargo clippy --all-targets -- -D warnings)
    Checking rlt-account-server v3.0.5 (/Volumes/Node/rlt-qt-server/server)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 32.27s
```

Không có cảnh báo nào.

## Điểm lệch so với spec/ADR (cần chủ duyệt)

1. Khi đóng lease vì mất nhịp tim (TTL 180 giây), số giây tính là `nhịp cuối + 180 - bắt đầu`, thận trọng hơn chữ "+60" trong ADR. Giữ nguyên để không phá hành vi cũ.
2. `reported_seconds` giảm cũng bị từ chối ở `/end` (422 `reported_decreased`), không chỉ ở heartbeat.
3. Tên trường phản hồi hạn mức: `cap_type`, `cap_total_seconds`, `cap_warn`, `cap_warn5`, `cap_reached`, `resets_at`, `remaining_seconds`; mã 422 là `reported_decreased`. Spec chưa chốt tên, cần app dùng đúng các tên này.
4. Số giây tính vào ngày của thời điểm nhịp tim hoặc settle, nên phiên qua nửa đêm UTC được tách đúng theo ngày.
5. Phát lại `request_id` sau khi máy chủ khởi động lại: khoá không được lưu xuống CSDL, nên cấp khoá mới cho cùng lượt và không giữ chỗ thêm.
6. Nhịp tim đến đúng mốc hết phần giữ chỗ bị coi là hết phần giữ chỗ (đóng lease với lý do hạn mức), không phải thêm một nhịp hợp lệ.

## AC chưa làm (không thuộc phía máy chủ)

- QT08.3 (hiện cảnh báo trên giao diện), QT09.2 (hộp thoại khi bị cắt), QT09.5 và phần của QT09.3 (hành vi app khi lease bị đóng, lưu biên bản), QT09.1 "không tự thử lại" của app: đều là việc phía ứng dụng Windows/macOS, không làm ở nhánh này.
- Máy chủ phần còn lại: không có AC nào thuộc phía máy chủ bị bỏ.

## Việc còn lại cho chủ

- Review và merge vào main.
- Thử Soniox thật và gỡ `blocked_v1` (chưa làm, đúng yêu cầu).
