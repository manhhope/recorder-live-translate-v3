# Báo cáo M4: Cảnh báo qua Zalo

Nhánh `feat/admin-dashboard`. Chưa merge main, chưa tag, chưa push.
Commit M4: 313c2de (ADR), 3b5b8e9 (migration 0005), 17d46cc (bộ luật và 8 route), 63ffe73 (lệnh token), 70c43de (test và clippy).

## 1. Điều quan trọng nhất: Zalo thật CHƯA được kiểm

- Trong crate **không có một dòng code gửi tin thật**. Mọi test dùng adapter mock, không có lệnh gửi tin thật và không có mạng thật.
- Adapter đang là mock:
  - `MockZalo`: máy khách tham chiếu của Javis, chỉ ghi lại tin "đã gửi" trong bộ nhớ.
  - `MockEmail`: giả lập email dự phòng (có công tắc làm hỏng).
  - `NoEmail`: mặc định khi chạy thật. Email dự phòng báo `email_not_configured`. Email là việc chủ làm sau.
  - `StaticTelemetry` (test) và `NoTelemetry` (mặc định): nguồn số đo chưa nối.
- Cách gọi Javis (xem `docs/adr-gui-zalo-qua-javis.md`): **Javis kéo**, server không đẩy. Javis gọi `GET /alerts/outbox` (R87) rồi `POST /alerts/outbox/ack` (R88) bằng token dịch vụ `rlts_...`. Server không giữ khóa Zalo nào. Khóa Zalo nằm ở Javis (`javis-zalo`).
- Chủ cần làm để chạy thật:
  1. Cung cấp **threadId và threadType** (0 = người, 1 = nhóm) của cuộc trò chuyện nhận tin. Nhập qua màn người nhận (R82). Server không tự đoán.
  2. Tạo token: đặt `RLT_ACCOUNT_DB` rồi chạy `rlt-account-server service-token new javis-mac-mini`. Token hiện **một lần**, DB chỉ giữ bản băm SHA-256. Thu hồi bằng `service-token revoke <id>`, xem bằng `service-token list`.
  3. Cấu hình Javis trên Mac mini gọi R87/R88 theo ADR rồi bấm "Gửi thử" để kiểm đường thật.
  4. Duyệt báo cáo này.

## 2. Đã làm

- 23 luật R-01..R-23 với ngưỡng và mức Thông tin/Cảnh báo/Khẩn chỉnh được (R80). R-10 và R-18 tắt mặc định vì cần dữ liệu nhập tay hoặc sao lưu thật.
- Chống spam: im lặng 60 phút (Cảnh báo), 15 phút (Khẩn), tối đa 20 tin/giờ/người nhận kèm một tin tóm tắt khi hết chặn, tối đa 4 tin Khẩn mỗi sự cố, tóm tắt ngày một lần. Giờ im lặng chỉ chặn Cảnh báo/Thông tin, không chặn Khẩn.
- Tạm hoãn tối đa 24 giờ (API và trigger CSDL cùng chặn). **R-19 không tắt, không hạ mức, không tạm hoãn được** (API trả 409 `rule_always_on`, CSDL có CHECK).
- Tin luôn-báo (tắt `blocked_v1`, thu hồi toàn bộ phiên, tạm dừng cứng) bỏ qua mọi cổng chống spam.
- Gửi thử (R86) ghi audit `alert.test_send`. Javis không trả lời sau 120 giây thì báo lỗi rõ `javis_no_response` ("Javis không phản hồi...") và ghi audit lỗi. Nếu có email dự phòng thì tin thử đi bằng email. Chặn gửi chồng (`test_pending` 409) và quá 6 lần/giờ (`test_rate_limited` 429).
- Hàng đợi: thuê 120 giây, tối đa 3 lần giao, `recipient_not_found` thất bại ngay, báo kết quả idempotent, email dự phòng sau 120 giây không phản hồi.
- **Không lưu nội dung tin**: chữ tin được dựng lúc Javis kéo từ `payload_json` (chỉ mã luật, đối tượng đã ẩn danh). Không có cột nào chứa nội dung. Test quét tên cột, payload, ngữ cảnh và audit để chắc không có địa chỉ, token hay chữ tin.
- **Không có khóa Zalo trong code hay cấu hình mặc định**. Cấu hình chỉ nhận tên tham chiếu (`env:TEN`), từ chối giá trị có dấu `@` hay hai dấu hai chấm.
- Phần admin vẫn tách khỏi API app: mọi route nằm dưới `/admin/api/v1`, test xác nhận cổng app trả 404 cho các đường dẫn cảnh báo. Token dịch vụ chỉ gọi được R87/R88, mọi route khác trả 401 và không ghi gì.

## 3. Điểm lệch so với kế hoạch (cần chủ biết)

- Kế hoạch ghi "migration 0002 gộp"; thực tế là 0004. db-designer chưa giao cột token và hàng đợi nên tôi thêm **migration 0005** (`alert_outbox`, `admin_service_token`, `alert_state`).
- `alert_outbox` là bảng riêng, không sửa `alert_delivery`.
- ADR ban đầu có cột `text`; đã bỏ, chữ tin dựng lúc kéo.
- R-19 được định nghĩa: IdP giả đang bật (bản debug) trong khi `blocked_v1` tắt hoặc backend lease là Real.
- R-11 dùng `alert_state` giữ mốc bắt đầu của cửa sổ `for_seconds`.
- Tin Khẩn thất bại (không giao được) **không** tính vào hạn mức 4 tin/sự cố, nên khi Javis chết, cứ 15 phút lại thử một tin.

## 4. Chưa nối nguồn số đo (luật tồn tại, chưa chạy thật)

R-12, R-13, R-14, R-16, R-17, R-18 và nhánh "bộ quét im" của R-15 trả `Unknown` cho đến khi có thành phần nạp số đo (đếm từ chối vì đầy, tỷ lệ lỗi lease, /healthz, 5xx, đĩa, tuổi bản sao lưu, nhịp bộ quét). `Unknown` giữ nguyên sự cố đang mở, không tự đóng. Test dùng `StaticTelemetry` để kiểm ngưỡng. Các luật R-01..R-11, R-15 (phần lease treo), R-19..R-23 chạy thẳng từ CSDL.

## 5. Còn lại cho chủ

- AC-AD15.3 (gửi thử trả kết quả trong 15 giây) **chỉ đạt khi Javis kéo liên tục** (giữ yêu cầu `wait_seconds` đến 25 giây). Nếu Javis chỉ kéo mỗi 60 giây thì chỉ đạt "trong 60 giây". Xem ADR.
- Đề xuất ngoài phạm vi, chưa làm: nạp số đo thật cho mục 4; `cargo fmt --check` báo lệch ở `server/src/admin/adminlist.rs` (có từ trước, không phải của M4).

## 6. Kết quả chạy thật

Lệnh: `cargo test --workspace`

- Toàn workspace: **2111 passed, 0 failed, 6 ignored** (6 ignored có sẵn từ trước).
- Crate `rlt-account-server`:

```
unit tests (src/lib.rs)          65 passed
tests/account.rs                 18 passed
tests/admin_alerts.rs            33 passed   (mới, M4)
tests/admin_dashboard.rs         31 passed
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.12s
```

0 cảnh báo, 0 lỗi (lần đầu có 5 cảnh báo ở code M4, đã sửa).

Test `admin_alerts.rs` phủ: 23 luật (dưới, đúng, trên ngưỡng, hết), im lặng 60/15 phút, trần 4 tin Khẩn, trần 20 tin/giờ và tin tóm tắt, tóm tắt ngày, giờ im lặng, tin luôn-báo, hàng đợi (limit, thuê, giao lại, 3 lần, `javis_no_response`, email dự phòng, thành công/thất bại), token (chỉ lưu băm, thu hồi, sai, cookie phiên không dùng được), R-19, tạm hoãn 24 giờ, gửi thử, ma trận quyền (viewer/admin/owner), không lưu nội dung/khóa, tách cổng app.
