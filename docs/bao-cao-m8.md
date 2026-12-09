# Báo cáo M8: mặt ghi của giao diện web và app gửi app_version

Nhánh `feat/admin-dashboard`, gốc `a5447dc` (cuối M7). Chưa merge main, chưa tag, chưa push, không triển khai Mac mini. `git rev-parse main` trước và sau đều là `cdb5f8062be98296bc95b2344157e2f4d3b16e9c`.

Báo cáo này không kết luận "đạt". Việc đó là của reviewer.

## 1. Điều quan trọng nhất

- **Mặt ghi của giao diện đã nối API thật** (Y-05). Mọi nút ghi của bản thiết kế v3a gọi API quản trị thật, kèm CSRF, hộp thoại xác nhận, cụm từ xác nhận cho thao tác nguy hiểm và thông báo lỗi tiếng Việt. Viewer không thấy nút ghi nào trên 17 màn hình.
- **Playwright 3 vai (owner, admin, viewer) chạy trên máy chủ dashboard thật**: 43 kiểm tra, 0 hỏng (mục 4).
- **Tìm ra và sửa một lỗi thật nhờ chạy trên máy chủ thật:** id lease thật có dấu `:` (`<opaque>:<hex>`), giao diện gửi `%3A`, máy chủ không giải mã `%XX` ở tham số đường dẫn nên `Ngắt lease` luôn báo `not_found` với lease thật. Dữ liệu mẫu và test Rust cũ dùng id không có dấu `:` nên không bắt được. Đã sửa ở `match_pattern` (có test).
- **App gửi `platform` và `app_version` khi xin lease**, test chứng minh R93 và 426 có hiệu lực với client thật và máy chủ thật (mục 5). **Chưa làm được:** app chưa có luồng nào gọi `start_lease`. Bộ máy lease (`rlt_guard::lease`) vốn chưa nối vào app (ghi ở `src-tauri/src/guard/mod.rs`). Xem mục 6.

## 2. Việc đã làm

| Mục | Làm gì | File |
|---|---|---|
| Nối ghi | `usage.adjust` (R19), `quota.default` (R42, khóa lạc quan), `version.edit` (R93, cụm từ NÂNG BẢN TỐI THIỂU), `feature.toggle` (R91, cụm từ TẮT CẤP LEASE), `rev.price` (R105), `rev.add` (R107), `rev.void` (R108), `rule.edit`, `rule.toggle`, `alert.snooze`, `recipient.add`, `recipient.remove`, `alert.test`, `antispam.edit` | `server/admin-ui/live.js`, `data.js`, `screens-c.js` |
| Nút chưa nối | Mọi hành động mẫu chưa nối hiện "Thao tác này chưa nối với máy chủ." (không còn giả vờ thành công). Hiện không còn nút ghi nào rơi vào trường hợp này, trừ `nk.tz` và `retry` (chỉ đọc, chạy cục bộ) | `live.js` |
| Viewer | `polish()` xóa mọi `button[data-act]` thuộc thao tác thật và nút khóa | `live.js` |
| Lỗi giải mã đường dẫn | `percent_decode` cho tham số `:name`; test `tham_so_duong_dan_duoc_giai_ma_phan_tram` | `server/src/admin/perms.rs` |
| `recipient.add` | Địa chỉ Zalo nhận mã cuộc trò chuyện, không ép dạng email | `live.js` |
| Bộ kiểm 3 vai | Harness dựng máy chủ dashboard thật (người dùng app thật qua luồng đăng nhập và `start_lease`) rồi chờ Playwright; kịch bản 43 kiểm tra | `server/tests/admin_ui_live.rs`, `server/ui-test/write.mjs` |
| App gửi phiên bản | `ClientConfig.platform`, `ClientConfig.app_version` (mặc định theo phiên bản workspace), `AccountClient::start_lease` | `crates/rlt-account/src/client.rs` |
| Test app và R93 | `start_lease_sends_app_version_and_required_min_blocks_old_app` | `crates/rlt-account/tests/flow.rs` |
| Test cũ cập nhật | Test giao diện tĩnh nay yêu cầu đủ 14 thao tác ghi mới | `server/tests/admin_dashboard.rs` |

Commit (đều kết thúc bằng dòng `Co-Authored-By`), từ `a5447dc` đến `HEAD`: `b12f8bb` (nối ghi), `5696c85` (giải mã đường dẫn), `89a0519` (`recipient.add`), `d9606de` (bộ kiểm 3 vai), `6b24f3e` (app gửi phiên bản), `9d58fc1` (khóa phiên bản harness), `e61f449` (test giao diện tĩnh), kèm commit tài liệu này.

## 3. Quyết định kỹ thuật

- **Cụm từ xác nhận làm theo vòng "gửi trước, hỏi sau"**: gửi yêu cầu, nếu máy chủ trả 400 `confirm_phrase_mismatch` thì mở hộp thoại nhập cụm từ rồi gửi lại. Máy chủ vẫn là nơi quyết định; giao diện không biết cụm từ trước (test kiểm máy chủ không lộ cụm từ).
- **Sửa ở máy chủ chứ không ở giao diện** cho lỗi `%3A`: tham số đường dẫn nào cũng nên giải mã, không chỉ id lease. Chuỗi `%` hỏng giữ nguyên.
- **`app_version` chỉ gửi ở xin lease**, không gửi ở đăng nhập: máy chủ chỉ đọc hai trường này ở `POST /v1/lease` và `GET /v1/app/config`. Gửi thêm ở đăng nhập sẽ là trường không ai đọc.
- **Giá trị mặc định `app_version`** lấy `CARGO_PKG_VERSION` của crate `rlt-account`, bằng phiên bản workspace (`3.0.5`), cùng số với `tauri.conf.json`. Nếu sau này hai số tách nhau thì `src-tauri` phải gán lại `cfg.app_version`.
- **Khóa phiên bản đúng công thức** `a*1e6 + b*1e3 + c` (hàm `version_key`). Hai chỗ seed cũ của tôi dùng khóa sai nên chính sách không chặn gì; đã sửa trong test và harness.

## 4. Playwright 3 vai: đầu ra thật

Lệnh: `RLT_UI_LIVE_DIR=/tmp/rlt-live cargo test --test admin_ui_live -- --nocapture` (máy chủ thật) rồi `PLAYWRIGHT_DIR=<playwright 1.65.1> node server/ui-test/write.mjs <thư mục ảnh>`.

```
May chu that: http://127.0.0.1:59254
PASS owner  /me tra vai owner va csrf_token
PASS owner  rev.price: dat gia kich ban 12,50 USD
PASS owner  rev.price: man hinh hien gia that tu may chu
PASS owner  rev.add: ghi khoan thu thu cong
PASS owner  rev.add: khoan thu co trong so cai o may chu (25 USD = 25000000 micro)
PASS owner  rev.void: huy bang but toan dao
PASS owner  chuan bi xung dot: PUT /config/revenue thanh cong qua API
PASS owner  loi tieng Viet: version_conflict hien thanh thong bao dung ngon ngu
PASS owner  doanh-thu: man hinh doanh thu that khong cho cho viewer, owner thay the tag uoc tinh
PASS owner  version.edit: nang ban bat buoc hien hop thoai cum tu xac nhan
PASS owner  cum tu sai: nut xac nhan van bi khoa
PASS owner  cum tu dung: nut xac nhan mo
PASS owner  version.edit: luu phien ban sau khi nhap dung cum tu
PASS owner  version.edit: may chu da luu required_min_version = 3.0.0
PASS owner  may chu: cum tu sai tra 400 confirm_phrase_mismatch, khong lo cum tu
PASS owner  feature.toggle: tat lease_issue qua cum tu xac nhan
PASS owner  feature.toggle: bat lai lease_issue
PASS owner  quota.default: luu han muc mac dinh (gui expected_version that)
PASS owner  usage.adjust: cong 600 giay cho tai khoan a2
PASS owner  rule.edit: luu luat R-01
PASS owner  rule.toggle: tat luat R-02
PASS owner  recipient.add: them nguoi nhan email
PASS owner  recipient.add: may chu co nguoi nhan moi
PASS owner  antispam.edit: luu chong spam
PASS owner  allow.add (M3) van chay
PASS owner  owner: khong co loi JS trong trang
PASS admin  khong thay nut owner-only (phien ban, allowlist, gia, tran chi)
PASS admin  phien-ban: khong co nut sua, chi nut khoa
PASS admin  gia-kich-ban: khong co nut dat gia va ghi thu
PASS admin  feature.toggle: admin bat drive_sync (khong can cum tu)
PASS admin  usage.adjust: admin hoan 300 giay
PASS admin  alert.snooze: admin cho luat R-03 im lang 1 gio
PASS admin  canh-bao: khong co nut Sua luat (chi owner)
PASS admin  lease.terminate: admin ngat lease cua tai khoan a4
PASS admin  account.lock: admin khoa tai khoan a2
PASS admin  may chu: admin dat gia kich ban bi 403
PASS admin  admin: khong co loi JS trong trang
PASS viewer viewer khong thay nut ghi (button[data-act]) o 17 man hinh
PASS viewer gia-kich-ban: viewer thay thong bao chi chu va quan tri xem
PASS viewer may chu: viewer ghi bi 403 forbidden
PASS viewer viewer: khong co loi JS trong trang
PASS admin  CSRF: ghi khong co X-CSRF-Token bi 403
PASS admin  CSRF: giao dien gui token sai thi nhan thong bao tieng Viet, khong thanh cong

Tong 43 kiem tra, 0 hong. Anh va ket-qua.json o /tmp/rlt-live-shots
```

Ảnh chụp: `docs/m8-shots/` (`owner-phien-ban.png`, `owner-gia-kich-ban.png`, `owner-doanh-thu.png`, `owner-canh-bao-nguoi-nhan.png`, `admin-tinh-nang.png`, `viewer-tran-chi.png`); kết quả máy đọc được: `docs/m8-shots/ket-qua.json`.

Điều kiện "viewer không thấy nút ghi": kiểm bằng `button[data-act]` và nút khóa trên 17 route (cả các tab của Cảnh báo), cộng một lệnh ghi trực tiếp của viewer bị máy chủ trả 403.

## 5. Cargo: đầu ra thật

```
$ cargo test --workspace
97 binary, 2174 passed, 0 failed, 6 ignored   (exit 0)
```

Các bộ liên quan:

```
Running tests/admin_alerts.rs     ok. 33 passed; 0 failed
Running tests/admin_analytics.rs  ok. 18 passed; 0 failed
Running tests/admin_dashboard.rs  ok. 31 passed; 0 failed
Running tests/admin_m6.rs         ok. 32 passed; 0 failed
Running tests/admin_migration.rs  ok. 7 passed; 0 failed
Running tests/admin_read.rs       ok. 19 passed; 0 failed
Running tests/admin_ui_live.rs    ok. 1 passed (bỏ qua nếu thiếu RLT_UI_LIVE_DIR)
Running tests/admin_write.rs      ok. 28 passed; 0 failed
Running tests/flow.rs (rlt-account) ok. 26 passed; 0 failed
```

```
$ cargo clippy --workspace --all-targets
    Checking rlt-app v3.0.5 (.../src-tauri)
    Finished `dev` profile [unoptimized + debuginfo] target(s)
0 dòng "warning", exit 0
```

R93 và 426 có hiệu lực (client thật, máy chủ thật, chính sách Windows `required_min = 2.9.0`):

```
test start_lease_sends_app_version_and_required_min_blocks_old_app ... ok
```

- App `2.0.0`: `start_lease` trả `AccountError::Server { status: 426, code: "app_update_required" }` và bảng `lease` vẫn 0 dòng.
- App `3.0.5`: được cấp lease.
- `device_app_version` ghi cả `2.0.0` và `3.0.5` (nên số thiết bị theo phiên bản không còn "không biết", AC-AD18.2).

Bằng chứng test đỏ khi app không gửi: bỏ `app_version` khỏi thân yêu cầu thì test đỏ (`unwrap_err() on an Ok value`), trả lại thì xanh.

## 6. Chưa làm hoặc còn hở (nói thẳng)

- **App chưa có luồng gọi `start_lease`.** Phương thức client và test đã có, nhưng chưa có lệnh Tauri hay vòng lease nào dùng nó, vì bộ máy lease chưa nối vào app (đã ghi từ trước). Nghĩa là trên máy người dùng thật, 426 chỉ xảy ra khi phần ghi âm gọi `start_lease`; việc nối đó thuộc chủ. Mã app nằm cùng repo, trên cùng nhánh này, không cần nhánh riêng.
- **`antispam.edit`** nhận giờ tóm tắt `hh:mm` nhưng máy chủ chỉ lưu giờ (`digest_hour_local`), phút bị bỏ.
- **Chưa có test Playwright cho `alert.test`** (gửi thử) và `recipient.remove`. Chúng được phủ ở Rust (`admin_alerts.rs`), không ở trình duyệt.
- **Chưa kiểm bằng mắt trên trình duyệt thật của chủ** (xem mục 8).

### Bảng AC còn chưa phủ

| Mục | Tình trạng | Ghi chú |
|---|---|---|
| R36 ghi chú số dư nhà cung cấp (`PUT /balance-note`) | CHƯA CÓ UI | API có và có test Rust; bản thiết kế v3a không có nút. Không nối trong vòng này |
| R96 ghi nhận xoay bí mật (`POST /secrets/:name/rotation-noted`) | CHƯA CÓ UI | Như trên |
| R103 bảng doanh thu theo người (`/analytics/revenue/by-account`) | CHƯA CÓ UI | Chỉ có API và test Rust |
| Bộ lọc tháng của sổ doanh thu | THIẾU TEST trình duyệt | Chỉ kiểm bằng dữ liệu mặc định |
| Trường dự phòng của người nhận cảnh báo (kênh phụ) | CHƯA KIỂM | Không có ca nào trong 43 kiểm tra |
| `alert.test` e2e trong Playwright | THIẾU TEST trình duyệt | Phủ ở Rust |
| `recipient.remove` e2e trong Playwright | THIẾU TEST trình duyệt | Nút nối API thật (`active:false`) nhưng chưa có ca trình duyệt |
| `antispam.edit` phần phút của giờ tóm tắt | CHƯA ĐÚNG | Mục trên |
| Ghi đè trial theo từng người | KHÔNG LÀM | Câu hỏi cũ từ M7 mục 6, vẫn chờ chủ |
| Tunnel `ad.tapmenow.online -> 8788` | VIỆC CỦA CHỦ | Y-07 ở M7, chưa đổi |
| 426 qua luồng ghi âm của app | CHƯA CÓ | Mục trên |

## 7. Điều kiện hoàn thành

- (a) Playwright 3 vai chạy, viewer không thấy nút ghi, đầu ra thật nằm ở mục 4: **đạt**.
- (b) `cargo test --workspace` và `cargo clippy --workspace --all-targets` xanh, đầu ra ở mục 5: **đạt**.
- (c) `app_version` được gửi và có test chứng minh 426: **đạt cho tầng client và máy chủ**; chưa có luồng ghi âm gọi nó (mục 6).
- (d) `git rev-parse main` = `cdb5f8062be98296bc95b2344157e2f4d3b16e9c` trước và sau: **đạt**.

## 8. Việc để chủ làm (không đụng vào)

- Mở giao diện ghi trên trình duyệt thật và duyệt trước khi merge `feat/admin-dashboard` (ảnh ở `docs/m8-shots/` chỉ là tham khảo).
- Quyết định nối `AccountClient::start_lease` vào luồng ghi âm để 426 có hiệu lực trên máy người dùng.
- Quyết định merge main, gắn tag và triển khai Mac mini. Xử lý quy tắc Cloudflare `ad.tapmenow.online -> 8788` (M7 mục 4) trước khi triển khai.
