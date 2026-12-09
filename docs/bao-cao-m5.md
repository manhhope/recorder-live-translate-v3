# Báo cáo M5: Phân tích và doanh thu

Nhánh `feat/admin-dashboard`. Chưa merge main, chưa tag, chưa push.
Commit M5: ab60275 (bảng khoá và công thức chênh lệch), e02fb58 (bảng tổng hợp ngày, bộ quét, R100..R108), a60595b (R10 `pending` và sửa bộ quét), c612e12 (18 test).

## 1. Điều quan trọng nhất

- **Doanh thu chỉ là ƯỚC TÍNH / MÔ PHỎNG.** Không có nguồn thanh toán thật. Phản hồi luôn có nhãn `ƯỚC TÍNH / MÔ PHỎNG` và `tiers.real = {available:false, reason:"no_payment_source"}`. Không có trường "doanh thu thực" nào trong API (có test quét chuỗi).
- Ba tầng số liệu tách bạch: `real` (chưa có), `manual` (sổ cái do chủ nhập, nhãn `SỐ THU CÔNG DO CHỦ NHẬP`), `scenario` (giá kịch bản nhân số tài khoản gói, nhãn ước tính).
- Dữ liệu dùng backend giả lập nên mọi số có cờ `simulated`. Chưa có số đo từ Soniox thật.
- Trong lúc viết test phát hiện **một lỗi thật của chính M5**: ngày "missing" chèn 31 tham số thay vì 29, nên bộ quét lặng lẽ dừng ngay khi gặp một đêm bị bỏ. Đã sửa ở a60595b và có test phủ (`bo_quet_chot_tung_dem...`).

## 2. Đã làm

### Bảng tổng hợp ngày và bộ quét (US-AD20, ADR 24)
- Bảng `metric_daily` (đã có từ migration 0004) giờ được ghi bởi `AdminService::analytics_tick()`, gọi từ cuối `sweep()` (mỗi 15 giây). Chạy lại không đổi gì (`INSERT ... ON CONFLICT DO NOTHING`): ngày đã chốt không bao giờ bị ghi đè.
- Ngày UTC. Hôm nay không bao giờ được chốt.
- Ngày hôm qua chốt `complete` / `snapshot` nếu bộ quét chạy trong 3600 giây đầu sau nửa đêm (`SNAPSHOT_GRACE_SECS`). Chạy trễ hơn thì dựng lại từ lease: `partial` / `rebuilt`, các cột chụp tức thời để NULL. Không có bằng chứng nào (không lease, không tài khoản mới) thì `missing`, mọi cột số là NULL, không phải 0.
- Ngày bộ quét chạy mà không ai dùng là 0 thật (`complete`), khác với ngày thiếu.
- Chi phí lưu kèm đơn giá lúc chốt, nên đổi đơn giá không làm đổi số cũ. Hồi tố giới hạn 90 ngày.
- Bảng gộp theo người (`usage_daily_account`) cũng được điền khi chốt ngày.

### Trung bình và chênh lệch (US-AD21, US-AD22)
- Trung bình 7/30/90 ngày **chỉ tính ngày `complete` và không phải hôm nay**. Nếu số ngày đủ dưới nửa cửa sổ, trả `reason:"insufficient_days"` và không so sánh.
- Chênh lệch tuyệt đối và phần trăm (một chữ số lẻ, số nguyên chính xác, làm tròn nửa ra xa 0). Tham chiếu bằng 0 thì `pct = null`, trạng thái `new`, không chia cho 0. Ngày thiếu thì `na`.
- So N-1 và N-7. Hôm nay có hai kiểu: `cutoff` (so cùng khung giờ của ngày tham chiếu, dựng từ lease) và `full` (so cả ngày). Khoá tức thời so với ảnh chụp cuối ngày hôm qua.
- Quy tắc mẫu nhỏ: mẫu tham chiếu dưới 5 thì không tính % (trạng thái `small_sample`).

### Endpoint (đều dưới `/admin/api/v1`, tách khỏi API app)
| Mã | Route | Quyền |
|---|---|---|
| R100 | GET `/analytics/summary` | ViewCore |
| R101 | GET `/analytics/timeseries` | ViewCore |
| R102 | GET `/analytics/revenue` | ViewRevenue (Owner, Admin) |
| R103 | GET `/analytics/revenue/by-account` | ViewRevenueDetail (Owner) |
| R104 | GET `/config/revenue` | ViewRevenue |
| R105 | PUT `/config/revenue` | RevenueWrite (Owner) |
| R106 | GET `/revenue-entries` | ViewRevenue |
| R107 | POST `/revenue-entries` | RevenueWrite |
| R108 | POST `/revenue-entries/:entry_id/void` | RevenueWrite |

Phần "khách hàng" mở rộng R10: `customers.pending` nay lấy từ allowlist (`analytics::pending_count`), không còn số cố định.

### Phân quyền Q-AD4 = A
- Viewer: không thấy doanh thu hay biên lợi nhuận. R102..R108 trả 403 kèm `detail` (`revenue_hidden`, `revenue_detail_owner_only`, `revenue_write_owner_only`). R100/R101 chỉ trả khoá chi phí và dùng, bị lọc phía server các khoá có `revenue`, `doanh_thu`, `mrr`, `arpu`, `paying`, `paid_customers`.
- Admin: xem tổng (R102, R104, R106), **không** xem theo người (R103), không ghi. Ở R106 admin thấy `account_ref` và `note` bị che (`redacted:true`).
- Owner: nhập, xem theo từng người.
- Lần ghi bị từ chối có dòng nhật ký `denied` và không đổi gì trong CSDL.

### Giá kịch bản có phiên bản (US-AD24)
- `PUT /config/revenue` nhận `plan_price_micro_usd_per_month` (1..10 tỷ micro-USD hoặc `null`), `expected_version`, `reason`. Phiên bản cũ trả 409 `version_conflict` kèm giá trị hiện hành. Cùng giá trị thì `noop` (không tăng phiên bản, vẫn có dòng nhật ký `noop`).

### Sổ cái thủ công chỉ thêm (US-AD25)
- Mỗi dòng có `client_request_id` duy nhất: gửi lại trả dòng cũ (200, `noop`), không thêm.
- Loại `receipt`, `refund` (lưu số âm). Sửa chỉ bằng dòng đảo (`void`): số tiền ngược dấu, cùng ngày ghi nhận, cùng tài khoản. Đảo hai lần trả 409 `entry_already_voided`, đảo dòng đảo trả 409 `entry_is_void`. Trigger CSDL từ chối sửa và xoá.
- Nhật ký không lưu nội dung `note`.
- Tài khoản đã xoá (bia mộ): 409 `account_deleted`. `account_ref` không có thật: 404.
- Ngày ghi nhận không được ở tương lai và không quá 366 ngày về trước.

### Tiền (US-AD23)
- Mọi số tiền là micro-USD nguyên. Đổi micro/USD chỉ qua module `money`. Test quét mã nguồn của `src/admin/*.rs` (trừ `money.rs`) xác nhận không có `1_000_000`, `1e6` hay `f64` ở nơi khác.
- Chi phí theo người chia theo sàn (floor): tổng các dòng cộng `unattributed` luôn đúng bằng tổng tháng.

## 3. Điểm lệch và quyết định do tôi chọn (chủ cần biết)

- **Ví dụ ADR có trường `n`, còn câu chữ quy tắc mẫu nhỏ nói mẫu tham chiếu dưới 5 thì bỏ %.** Hai chỗ không khớp nhau; tôi theo câu chữ quy tắc (áp cho mẫu tham chiếu).
- **Hạn chốt chụp 1 giờ** sau nửa đêm (`SNAPSHOT_GRACE_SECS`). ADR không nêu con số này; đó là lựa chọn của tôi.
- **Khung giờ `cutoff` cho hôm nay là xấp xỉ**: dựng lại từ lease nên bỏ qua tài khoản đã xoá và lease đã hết hạn lưu giữ.
- R104 (đọc giá kịch bản) cho Admin xem, vì Admin xem được tổng doanh thu ước tính.
- Tháng ngoài khoảng dữ liệu trả 400 `analytics_range_invalid` kèm `min`/`max`.
- Số tài khoản gói của kịch bản: tháng hiện tại lấy tức thời (`plan` và `active`), tháng cũ lấy `accounts_paying` của ảnh chụp cuối cùng.
- Gói `pack` (mua thêm phút) **không được tính** vào doanh thu kịch bản (`pack: "not_counted"`).
- `customers.pending` ở R10 và `accounts_pending` ở R100 dùng allowlist; allowlist trống thì dùng `cfg.allowed_emails`.
- `capacity_full_24h` vẫn là `null` (chưa có nguồn số đo, như M4).

## 4. Chưa kiểm hoặc còn thiếu

- Chưa có kết nối chỉ-đọc thứ hai: mọi đọc dùng chung khoá CSDL với phần ghi, nên truy vấn nặng có thể chặn tạm thời.
- **Hiệu năng với 1000 tài khoản chưa đo.** Chỉ chạy dữ liệu hai người dùng.
- Không có Google thật, không có Zalo thật, không có Soniox thật. Backend giả lập (`simulated`).
- Giao diện cho phân tích và doanh thu **chưa làm** trong mốc này. Mốc này chỉ có API.
- Bộ quét nuốt lỗi trong `analytics_tick` (trả 0 khi lỗi), nên lỗi như bug ở mục 1 chỉ lộ qua test. Đề xuất ngoài phạm vi: ghi log lỗi bộ quét (chưa làm).
- Số WAU/MAU của ngày dựng lại là NULL nếu cửa sổ lùi trước mốc có dữ liệu đầu tiên.

## 5. Còn lại cho chủ

1. Duyệt báo cáo M5.
2. Cho phép M6.
3. Merge `feat/admin-dashboard` vào main và gắn tag (tôi không làm).
4. Trả lời hai chỗ lệch mục 3: có giữ hạn chụp 1 giờ không, và quy tắc mẫu nhỏ theo câu chữ hay theo ví dụ ADR.

## 6. Kết quả chạy thật

Lệnh: `cargo test --workspace` (chạy ở gốc workspace)

- Toàn workspace: **2137 passed, 0 failed, 6 ignored** (6 ignored có sẵn từ trước; M4 là 2111 passed, thêm 26 test M5: 18 ở `admin_analytics.rs`, 8 unit test ở `delta.rs`).
- Crate `rlt-account-server`:

```
unit tests (src/lib.rs)          73 passed   (+8, delta.rs)
tests/account.rs                 18 passed
tests/admin_alerts.rs            33 passed
tests/admin_analytics.rs         18 passed   (mới, M5)
tests/admin_dashboard.rs         31 passed   (gồm test quét mã nguồn về tiền micro-USD)
tests/admin_migration.rs          7 passed
tests/admin_read.rs              19 passed
tests/admin_write.rs             28 passed
tests/allowlist.rs                3 passed
tests/chong_quen_tat_phien.rs    37 passed
tests/drive_exchange.rs          14 passed
tests/google_exchange.rs         15 passed
tests/http.rs                     5 passed
tests/idtoken_rs256.rs           19 passed
tests/internal_test.rs           19 passed
tests/lease.rs                   18 passed
```

Lệnh: `cargo clippy --workspace --all-targets`

```
    Checking rlt-account-server v3.0.5
    Checking rlt-features v3.0.5
    Checking rlt-account v3.0.5
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.80s
```

0 cảnh báo, 0 lỗi (trong lúc làm có 1 cảnh báo `bool_assert_comparison` ở test M5, đã sửa).

`cargo fmt --check -p rlt-account-server` báo lệch ở gần như mọi file của crate (có từ trước M5, kể cả file chưa động tới như `adminlist.rs`). Tôi không chạy `cargo fmt` để giữ diff nhỏ. Đề xuất riêng cho chủ: một commit định dạng toàn crate.

Test `admin_analytics.rs` phủ (18 test): bộ quét chốt từng đêm và ngày thiếu là `missing` (NULL, không phải 0); ranh giới UTC 23:59:59 và 00:00:00; chạy lại không ghi đè và chi phí lưu khớp đơn giá lưu; bộ quét trễ dựng `partial/rebuilt` và `sweep()` có gọi bộ quét; chuỗi thời gian và trung bình chỉ trên ngày trọn; kỳ trước không đủ ngày thì không so sánh; tóm tắt N-1/N-7, tham chiếu bằng 0 là `new`, ngày thiếu là `na`; hôm nay so cùng khung giờ hoặc cả ngày; tham số sai trả 400 rõ ràng; `pending` từ allowlist; phân quyền Q-AD4=A (viewer, admin, owner, không lộ khoá doanh thu ở R100/R101); ghi bị 403 và không đổi CSDL; giá kịch bản 409, noop, kiểm tra đầu vào; sổ cái thêm, trùng yêu cầu là noop, kiểm tra đầu vào; đảo dòng một lần, không đảo dòng đảo, CSDL từ chối sửa và xoá; doanh thu tháng chỉ là ước tính, có nhãn, không có trường doanh thu thực, chi phí khớp bảng tổng hợp; chưa cấu hình giá thì biên lợi nhuận không khả dụng; doanh thu theo người chỉ owner, tổng các dòng cộng phần không gán bằng tổng tháng, kể cả sau khi xoá tài khoản.
