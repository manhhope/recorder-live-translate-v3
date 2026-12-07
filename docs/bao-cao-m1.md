# Báo cáo M1: dashboard quản trị, phần server

Nhánh `feat/admin-dashboard` (tách từ origin/main). Người làm: Developer. Chưa merge, chưa tag, chưa push, chưa deploy.
Kết luận đạt hay không là việc của reviewer, báo cáo này chỉ ghi kết quả đo thật.

## 1. Đã làm

- **Cổng và router riêng**: `http::serve_admin` nghe `127.0.0.1:8788` (mặc định, đổi bằng `RLT_ADMIN_BIND`, từ chối địa chỉ không phải loopback). Router riêng nằm ở `server/src/admin/`, đường dẫn `/admin/api/v1/...`, cookie `rlt_admin`. Không đọc header `Authorization`, không dùng token phiên của app, không dùng chung middleware xác thực với `http.rs`. Chỉ dùng chung `Service` (CSDL, đồng hồ, pepper, JWKS). Không có ingress tunnel nào cho 8788.
- **Đăng nhập Google** bằng code + PKCE S256 (R01 start, R01b callback, R02 logout, R03 `/me`). Máy chủ giữ bí mật OAuth, đổi code ở phía server, kiểm `aud` đúng client Web của dashboard (`idtoken::verify_aud`), nonce, `email_verified`. State dùng một lần, hết hạn sau 5 phút, giữ trong bộ nhớ.
- **Danh sách quản trị** là một tệp JSON quyền 600, đọc lại khi tệp đổi, hỏng thì mọi route trả 503 `admin_unavailable`. Vai đọc lại ở mỗi yêu cầu; người bị gỡ khỏi tệp bị thu hồi phiên ở lần gọi kế tiếp.
- **Phiên**: 30 phút không hoạt động, 8 giờ tuyệt đối, cập nhật `last_seen_at` tối đa mỗi 60 giây. Token và mã CSRF không lưu bản rõ (chỉ băm HMAC).
- **Khoá thử đăng nhập theo email** (không theo IP): 5 lần sai trong 10 phút thì khoá 10 phút, trả 429 `rate_limited`. Ghi `admin_login_failure` (scope dashboard).
- **3 vai, 26 quyền, 27 thao tác** (`admin/perms.rs`), gắn với bảng route. Route chưa khai báo quyền, trùng, ghi mà thiếu mã audit, hoặc cho viewer ghi thì `AdminService::new` trả lỗi và `main` thoát mã 2 (server không khởi động).
- **`with_audit`** + `enum AuditAction` 34 mã (`admin/audit.rs`): thay đổi và dòng audit cùng một giao dịch IMMEDIATE; chèn audit lỗi thì rollback toàn bộ và trả 500; thao tác bị từ chối ghi dòng `denied`.
- **Module `money`** (`admin/money.rs`): micro-USD ↔ USD bằng số nguyên theo ADR 25.4, từ chối số âm, số mũ, quá 6 chữ số lẻ, tràn.
- **CSRF và Origin**: `X-CSRF-Token` + `Origin` đúng `RLT_ADMIN_ORIGIN` + `Sec-Fetch-Site` same-origin (nếu có) cho mọi phương thức không phải GET/HEAD. Header an toàn trên mọi phản hồi, không có CORS. Giới hạn 60 thao tác ghi mỗi phút mỗi phiên, tối đa 32 kết nối đồng thời.
- **Chọn owner đầu tiên bằng CLI**: `rlt-account-server admin-init-owner <email>` (cần `RLT_ADMIN_USERS_FILE`), chạy trước khi mở CSDL, tạo tệp 600 với đúng một owner, không ghi đè tệp có sẵn.
- **Migration 0004** (user_version 4, kèm `.down.sql`): xem mục 4.

Biến môi trường mới: `RLT_ADMIN_USERS_FILE` (không đặt = dashboard tắt), `RLT_ADMIN_ORIGIN`, `RLT_ADMIN_GOOGLE_CLIENT_ID`, `RLT_ADMIN_GOOGLE_CLIENT_SECRET` hoặc `..._SECRET_FILE`, `RLT_ADMIN_BIND`. Không có bí mật nào trong mã hay trong tài liệu này.

## 2. Commit trên nhánh (từ origin/main)

| Commit | Nội dung |
|---|---|
| cdb421c | Danh sách email cho phép (allowlist 37e9069), chặn đăng nhập email ngoài danh sách |
| 558f8c5 | `client_ip` và cờ `RLT_TRUST_CF_CONNECTING_IP` (mặc định tắt), chỉ lấy phần `server/` của fb1b2ce |
| 5cea8d9 | Migration 0004 + down, `db.rs`, test migration |
| 637e55c | Dashboard M1 (cổng 8788, đăng nhập, quyền, audit, money, CSRF/Origin, CLI, test) |

Ghi chú xử lý xung đột khi lấy base:
- Lấy 37e9069 nguyên (cdb421c). Từ fb1b2ce chỉ lấy phần `server/`, không kéo cả nhánh. `config.rs` xung đột giữa hai bên (đều thêm field vào `Config`), giữ cả hai bên.
- Kế hoạch ghi migration "user_version 1" là sai so với thực tế (xem mục 4); đã đánh số lại thành 0004.

Commit báo cáo này nằm ngay sau bảng trên.

## 3. Kết quả kiểm thử thật (máy dev, bản debug)

Lệnh: `cargo test -p rlt-account-server` (kết quả ghi ở `/tmp/m1-test.txt`, đã tóm tắt dưới đây):

```
unittests src/lib.rs        57 passed
tests/account.rs            18 passed
tests/admin_dashboard.rs    28 passed
tests/admin_migration.rs     5 passed
tests/allowlist.rs           3 passed
tests/chong_quen_tat_phien  37 passed
tests/drive_exchange.rs     14 passed
tests/google_exchange.rs    15 passed
tests/http.rs                5 passed
tests/idtoken_rs256.rs      19 passed
tests/internal_test.rs      19 passed
tests/lease.rs              18 passed
Tổng gói server: 238 passed, 0 failed
```

`cargo test --workspace`: thoát mã 0, tổng 2018 test passed, 0 failed.

`cargo clippy -p rlt-account-server --all-targets` và `cargo clippy --workspace --all-targets`: không còn cảnh báo (lần đầu có 3 cảnh báo `type_complexity` trong code test, đã sửa bằng `type` alias).

Đối chiếu 12 điều kiện xong của việc này:

| Test bắt buộc | Nằm ở |
|---|---|
| Migration lên trên DB trống, DB có dữ liệu app, chạy lại, down về sau 0003 | `tests/admin_migration.rs` |
| Ma trận 27 thao tác × 3 vai = 81 ô (200 hoặc 403 `forbidden_role`), sinh từ cùng bảng `OPERATIONS` với route | `ma_tran_quyen_27_x_3_sinh_tu_cung_bang_voi_route` |
| Route thiếu quyền thì server không khởi động; ghi thiếu audit cũng vậy | `route_khong_co_quyen_...`, `route_ghi_thieu_audit_...` |
| Thiếu `X-CSRF-Token` 403; Origin lạ, thiếu Origin, `Sec-Fetch-Site` cross-site bị từ chối; mã CSRF của phiên khác bị từ chối | `csrf_va_origin`, `ma_csrf_cua_phien_khac_...` |
| Cookie có HttpOnly, Secure, SameSite=Strict, Path=/admin (qua socket thật) | `dang_nhap_day_du_qua_socket_va_cookie_dung_co` |
| Phiên hết hạn tuyệt đối, hết hạn không hoạt động, logout thu hồi, người bị gỡ khỏi tệp bị từ chối | `phien_het_han_...`, `dang_xuat_...`, `nguoi_bi_go_...` |
| Khoá thử theo email (không theo IP), tự mở khoá | `khoa_tam_theo_email_...` |
| `with_audit` rollback khi chèn audit lỗi, trigger chặn UPDATE/DELETE, mã lạ bị DB từ chối, enum và bảng tra khớp 2 chiều = 34 | unit test trong `admin/audit.rs`, `tests/admin_migration.rs` |
| Tách cổng: 8787 trả 404 cho `/admin/...`, 8788 trả 404 cho `/v1/...` | `cong_tach_biet_8787_...` (hai máy chủ thật trên socket) |
| Đăng nhập code + PKCE với Google giả (kiểm client_id, bí mật, redirect_uri, code, `sha256(verifier) == challenge`) | `dang_nhap_google_code_pkce_ok_va_me_dung` và các ca sai state, PKCE, aud, nonce, email chưa xác minh |
| Money: vòng đổi, từ chối theo 25.4 (a)(b)(c), quét nguồn không có phép đổi tiền ngoài `money.rs` | unit test `admin/money.rs`, `khong_co_phep_doi_tien_ngoai_module_money` |
| CLI `admin-init-owner` (tệp 600, một owner, không ghi đè, từ chối email sai) | `cli_admin_init_owner_...` (chạy binary thật) |
| Không rò bí mật OAuth, code, verifier, token phiên ra phản hồi hay DB | `khong_ro_ri_bi_mat_oauth_code_hay_verifier` |

## 4. P2: kiểm trên DB thật (chỉ đọc)

DB thật trên Mac mini (`/Users/Shared/rlt-server/data/account.sqlite3`) mở bằng `sqlite3 -readonly`, không ghi:
- `user_version` = **3**, chưa có bảng `admin_user`, `integrity_check` = ok, 14 bảng app, 1 tài khoản.
- Vì vậy kế hoạch ghi "user_version 1" là sai; migration dashboard là bản thứ 4 (`user_version` 4), gộp phần db-designer 0002 + 0003. Down đưa về đúng schema sau 0003.
- Thử trên **bản sao** (`.backup` sang thư mục tạm, đã xoá sau khi thử): lên 0004 thì `user_version` 4, `integrity_check` ok, `foreign_key_check` rỗng, 34 mã audit, dữ liệu tài khoản còn nguyên; chạy down thì về `user_version` 3 và không còn bảng `admin*`.
- DB thật không bị ghi hay đổi gì. Máy chủ thật chưa được chạy bản mới (không deploy).

## 5. Chưa đo, chưa làm, và lệch so với thiết kế

Chưa đo:
- **Google thật**: chỉ thử với Google giả. Việc P4 (tạo OAuth Web client và đặt bí mật) là của chủ nên chưa chạy luồng thật.
- **`tailscale serve` trên 8444** (P5) và trình duyệt thật: chưa có. Cookie `Secure` + `SameSite=Strict` mới chỉ kiểm ở mức header trả về.
- **Bản release**: test chạy ở bản debug. Ở bản release, `google_token_post` từ chối `http://127.0.0.1` và IdP giả bị tắt (đúng chủ ý), nên các test đăng nhập không chạy ở bản release.
- Tải và đồng thời (giới hạn 32 kết nối chỉ có mã, chưa có test tải), Windows, Postgres.
- Phần giao diện web dashboard: không thuộc M1. Chuyển hướng `302 /admin/` sau đăng nhập hiện chưa có trang phía sau.

Lệch hoặc thu hẹp so với thiết kế (cần reviewer xem):
1. **Đúng một owner** (chỉ mục duy nhất của DB `admin_user_one_owner`), ADR ghi "ít nhất một". Tệp có hai owner bị từ chối.
2. **Không có mã audit riêng cho CLI** (34 mã đã chốt). CLI chỉ tạo tệp, không ghi audit.
3. **`name` trong `/me` là null** ở M1 (chưa lưu tên Google).
4. **State đăng nhập giữ trong bộ nhớ**: khởi động lại server làm hỏng các lượt đăng nhập đang dở (người dùng chỉ cần bấm lại). Chưa có bảng trong DB cho việc này; không đổi schema vì ngoài phạm vi.
5. Ngưỡng 5 lần/10 phút chỉ đếm lần email **không thuộc danh sách** (và lần đăng nhập thành công xoá bộ đếm); lỗi code/PKCE/aud không tăng bộ đếm theo email vì lúc đó chưa biết email. Chúng vẫn được ghi vào `admin_login_failure`.
6. Route thử `/_op/<n>` (dùng cho ma trận 81 ô) chỉ nạp khi test gọi `AdminService::with_routes`, `AdminService::new` không bao giờ nạp.
7. Mã CSRF sinh từ token phiên (HMAC với pepper) thay vì lưu ngẫu nhiên; bản băm vẫn nằm ở `admin_session.csrf_hash` đúng schema.

Đề xuất ngoài phạm vi (chưa làm): bảng lưu state OAuth để sống qua khởi động lại; trang `/admin/`; mã audit cho CLI; test tải cho giới hạn kết nối.

## 6. Việc chủ phải làm tay

1. **P4**: tạo OAuth client loại Web trong Google Cloud, redirect URI đúng `https://<tên-máy>.<tailnet>.ts.net:8444/admin/api/v1/auth/google/callback`. Ghi client ID vào `RLT_ADMIN_GOOGLE_CLIENT_ID`, đặt bí mật vào tệp riêng (quyền 600) rồi trỏ `RLT_ADMIN_GOOGLE_CLIENT_SECRET_FILE` tới đó. Không dán bí mật vào chat hay commit.
2. **P5**: `tailscale serve` cho cổng 8444 chuyển vào `127.0.0.1:8788` (chỉ trong tailnet, không dùng Funnel), và đặt `RLT_ADMIN_ORIGIN` đúng địa chỉ đó.
3. Đặt `RLT_ADMIN_USERS_FILE` rồi chạy `rlt-account-server admin-init-owner <email-của-chủ>` để chọn owner đầu tiên; thêm admin/viewer bằng cách sửa tay tệp JSON (quyền 600).
4. Reviewer duyệt nhánh trước khi merge hay deploy. Trước khi deploy lên DB thật: sao lưu `account.sqlite3` (migration 0004 chạy tự động lúc mở DB và `user_version` lên 4).
5. Kiểm tay sau deploy: đăng nhập thật bằng Google, thử email lạ (phải 403), thử đăng xuất.
