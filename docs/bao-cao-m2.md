# Báo cáo M2: dashboard quản trị, API chỉ đọc và giao diện tĩnh 17 màn

Nhánh `feat/admin-dashboard`, tiếp từ đầu nhánh M1 (10706fd). Người làm: Developer. Chưa merge, chưa tag, chưa push, chưa deploy.
Kết luận đạt hay không là việc của reviewer, báo cáo này chỉ ghi kết quả đo thật.

## 1. Đã làm

- **API quản trị chỉ đọc, đúng 25 route** (`server/src/admin/read.rs`), trên listener 8788, đường dẫn `/admin/api/v1/...`, cookie `rlt_admin`: R10, R11, R12, R13, R20, R22, R23, R24, R30, R34, R40, R41, R50, R53, R60, R61, R70, R72, R73, R81, R83, R90, R92, R95, R97. Mọi route đi qua bảng quyền của M1; không có route ghi nào mới.
- **Quy ước phản hồi**: snake_case, thời gian ISO UTC, tiền là số JSON qua module `money` (`micro_to_usd`), phân trang `{items,page,page_size,total}` tối đa 100 dòng, dữ liệu không đo được là `null` (không bao giờ là 0), `/health` có danh sách `not_measured`. Công thức chi phí `(giây * giá_mỗi_giờ + 1800) / 3600` bằng số nguyên.
- **Vai viewer không nhận trường doanh thu**: gỡ ở phía máy chủ (test duyệt mọi phản hồi của mọi route). Viewer chỉ có ViewCore và ViewConfig; audit, auth-failures và danh sách admin trả 403 `forbidden_role`.
- **Không lộ bí mật**: phản hồi không chứa bí mật OAuth, `google_sub` hay email tombstone (test quét rò rỉ). Không xử lý `CF-Connecting-IP` ở 8788.
- **Giao diện tĩnh 17 màn v3a** (`server/admin-ui/`, 31 tệp nhúng bằng `include_bytes!`, phục vụ bởi `server/src/admin/ui.rs`), chỉ từ 8788. Cổng 8787 trả 404 cho `/admin`, và 8788 trả 404 cho `/v1`. CSP riêng cho giao diện: `default-src 'self'; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'`. Trang tĩnh không cần phiên; dữ liệu qua API mới cần.
- **`admin-ui/live.js`**: lớp nối giữa bộ giao diện mock của bản thiết kế và API thật. Ghi đè kho dữ liệu mock bằng dữ liệu API, gắn thiết bị, phiên và lease 90 ngày vào chi tiết tài khoản, đổi nhãn "MÔ PHỎNG" thành "DỮ LIỆU THẬT", liệt kê `not_measured` ở cuối trang, 401 thì chuyển về `#/dang-nhap`. Mọi nút ghi hiện thông báo "Thao tác ghi chưa mở ở mốc M2 (giao diện chỉ đọc)". Viewer không gọi audit và auth-failures.
- **Sửa lỗi thật khi chạy `cargo test --workspace`**: bản đầu của `read.rs` dùng `f64` để đổi USD và tỉ lệ, vi phạm test quét nguồn của M1 (cấm `f64`, `as f64`, `1_000_000`, `1e6` ngoài `money.rs`). Đã sửa ở 4089f3a: `usd()` và `ratio()` đi qua `num_from_text`, `cap_warn_ratio` đọc dạng TEXT.

## 2. Commit trên nhánh (từ đầu nhánh M1)

| Commit | Nội dung |
|---|---|
| 98aa845 | Thêm 25 route đọc R10 đến R97 (`admin/read.rs`) |
| 9ae5132 | Test tích hợp M2: 25 route, ma trận 3 vai, phân trang, công thức chi phí, quét rò rỉ, 1000 tài khoản |
| 4089f3a | Bỏ `f64` khỏi đổi tiền và tỉ lệ trong API đọc |
| 3895312 | Phục vụ giao diện tĩnh từ listener 8788 (`admin-ui/`, `ui.rs`, `live.js`) |
| fc9a5f3 | Test giao diện tĩnh và Playwright smoke test trên dữ liệu thật của handler |

Commit báo cáo này nằm ngay sau bảng trên.

## 3. Kết quả kiểm thử thật (máy dev, bản debug)

`cargo test --workspace` (ghi ở `/tmp/rlt-ui/cargo-test.txt`): 92 suite, **2044 passed, 0 failed, 6 ignored**.

Các suite của gói server:

```
unittests src/lib.rs          61 passed
tests/account.rs              18 passed
tests/admin_dashboard.rs      31 passed   (M1 28, thêm 3 test giao diện tĩnh)
tests/admin_migration.rs       5 passed
tests/admin_read.rs           19 passed   (mới ở M2)
tests/allowlist.rs             3 passed
tests/chong_quen_tat_phien.rs 37 passed
```

`cargo clippy --workspace --all-targets`: 0 cảnh báo.

Đối chiếu yêu cầu M2:

| Yêu cầu | Nằm ở |
|---|---|
| Đúng 25 route đọc, không thiếu không thừa | `co_dung_25_route_doc_cua_m2` |
| Ma trận quyền 3 vai trên từng route đọc (owner, admin 200; viewer 200 hoặc 403 đúng bảng) | `ma_tran_quyen_3_vai_tren_tung_route_doc`, `ma_tran_quyen_27_x_3_...` (M1) |
| Viewer không nhận trường doanh thu ở mọi phản hồi | `viewer_khong_nhan_truong_doanh_thu_o_moi_phan_hoi` |
| 8787 trả 404 cho `/admin`, 8788 trả 404 cho `/v1` (hai máy chủ thật) | `cong_app_tra_404_cho_admin_va_nguoc_lai`, `cong_tach_biet_8787_...` |
| Giao diện tĩnh phục vụ từ 8788 với CSP riêng, không cần phiên | `giao_dien_tinh_phuc_vu_tu_cong_admin_voi_csp_rieng_va_khong_can_phien` |
| Mọi tệp giao diện có trong bảng, font đúng kiểu | `giao_dien_tinh_moi_tep_co_trong_bang_va_font_dung_kieu` |
| Giao diện chỉ gọi API quản trị và chặn thao tác ghi | `giao_dien_tinh_chi_goi_api_quan_tri_va_chan_thao_tac_ghi` |
| Không đổi tiền ngoài `money.rs` (nay gồm cả `read.rs`) | `khong_co_phep_doi_tien_ngoai_module_money` |
| 1000 tài khoản: danh sách và tổng quan trả về nhanh, đúng tổng | `hieu_nang_1000_tai_khoan_danh_sach_va_tong_quan` |

**Playwright** (`server/ui-test/smoke.mjs`, kết quả `/tmp/rlt-ui/playwright.txt`, ảnh chụp `/tmp/rlt-ui/shots/*.png`): 52 lượt mở màn (17 màn cho owner, các màn cho admin và viewer, màn đăng nhập khi chưa có phiên), **0 lượt có vấn đề**, thoát mã 0. Kế hoạch M2 không yêu cầu Playwright; em chạy thêm để có bằng chứng. Cần nói rõ giới hạn: bài này dùng máy chủ tĩnh Node (không phải listener Rust 8788) cùng dữ liệu xuất từ handler thật (`xuat_du_lieu_that_cho_kiem_giao_dien`), không có đăng nhập Google thật.

Cách chạy lại: `RLT_UI_FIXTURE_DIR=/tmp/rlt-ui cargo test --test admin_read xuat_du_lieu`, sau đó `PLAYWRIGHT_DIR=<thư mục có playwright> node server/ui-test/smoke.mjs /tmp/rlt-ui`.

## 4. Chưa đo, chưa làm, và lệch so với thiết kế

Chưa đo:
- **Đăng nhập Google thật, `tailscale serve` 8444, trình duyệt thật** trên listener 8788 thật: chưa có. Phần giao diện mới được kiểm bằng Playwright trên máy chủ tĩnh giả, chưa phải bằng mắt người trên 8788.
- **Bản release** và **tải thật** (chỉ có test 1000 tài khoản ở bản debug), Windows, Postgres.
- **Các số không đo được ở M2** (trả `null` và liệt kê trong `not_measured` của `/health`): lần chạy cuối của sweeper, dung lượng đĩa trống, cỡ nhật ký, số lỗi 5xx trong 15 phút, lần sao lưu cuối, số lần đầy sức chứa trong 24 giờ, cờ tạm dừng `pause_m1` và `pause_m2` (tệp cờ), `version` của allowlist, `customers.pending`.
- Các chuỗi chỉ có ở dữ liệu mock (phiên, DAU, tài khoản mới, khách hàng) hiện hiển thị "n/a", không bịa số.

Lệch hoặc thu hẹp so với thiết kế (cần reviewer xem):
1. **Hạn mức hai nguồn**: app vẫn thực thi theo bảng cũ `cap_config` và `cap_override`, còn dashboard đọc `quota_default` và `quota_override` của migration 0004. Hai bên chưa nối nhau, nên màn "Hạn mức từng người" có thể lệch với thực tế thực thi cho tới khi M3 thống nhất nguồn.
2. **Màn Doanh thu và Giá kịch bản** thay bằng "Chưa có ở mốc này" (thuộc M5).
3. **Mọi thao tác ghi tắt ở giao diện** (hiện thông báo chỉ đọc). Giao diện chỉ có liên kết sang màn đăng nhập, không có nút đăng xuất ở M2.
4. **Màn Phiên bản app**: nền tảng chưa có chính sách thì giao diện dựng chính sách tạm `0.0.0` để không vỡ màn; đây là giá trị giữ chỗ, không phải dữ liệu thật.
5. **CSP cho giao diện cho phép `style-src 'unsafe-inline'`** vì bộ thiết kế dùng thuộc tính `style=` rất nhiều. Script vẫn chỉ `'self'`. Nên cân nhắc dọn style inline ở mốc sau để siết CSP.
6. **Múi giờ**: giao diện hiển thị giờ Maputo (UTC+2), nhưng ranh giới ngày tính theo UTC trong API; số liệu quanh 22:00 đến 24:00 Maputo có thể rơi sang ngày UTC kế tiếp.
7. Lỗi test M1 (`khong_co_phep_doi_tien_ngoai_module_money`) bị bản đầu của M2 làm hỏng do dùng `f64`; đã sửa ở 4089f3a, giờ cả workspace xanh.

Đề xuất ngoài phạm vi (chưa làm): nối app và dashboard về cùng một bảng hạn mức; đo thật các giá trị `not_measured` (đọc tệp cờ, `statvfs`, đếm 5xx); bỏ style inline để siết CSP.

## 5. Việc chủ phải làm tay

1. **Mở 17 màn bằng trình duyệt thật** trên 8788 (cần P4 và P5 của M1: OAuth Web client, `tailscale serve` 8444 vào `127.0.0.1:8788`, `RLT_ADMIN_USERS_FILE`, `admin-init-owner`). Đăng nhập Google thật bằng owner, rồi thử thêm một tài khoản viewer: viewer không được thấy doanh thu, audit, đăng nhập thất bại.
2. Đối chiếu bằng mắt các màn với bộ thiết kế v3a, nhất là các màn có chuỗi "n/a" và ghi chú `not_measured` ở cuối trang.
3. **Duyệt báo cáo này** và quyết định merge hay tag. Em không merge, không tag, không push.
4. Trước khi deploy lên DB thật: sao lưu `account.sqlite3` (migration 0004 chạy khi mở DB, `user_version` lên 4). M2 không thêm migration mới.
5. Nếu muốn có số liệu thật cho các mục `not_measured`, cần quyết định nguồn đo (tệp cờ tạm dừng ở đâu, đường dẫn đĩa và nhật ký nào) rồi giao ở mốc kế tiếp.
