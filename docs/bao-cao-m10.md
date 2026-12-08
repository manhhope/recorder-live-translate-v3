# Báo cáo M10: chuẩn bị mở dashboard ra `https://ad.tapmenow.online` (ADR 26.9, C1 đến C11)

Nhánh `feat/admin-dashboard`, worktree `projects/rlt-admin-dashboard`. Ngày chạy: 2026-12-08.
Căn cứ: `projects/recorder-live-translate-v3/docs/adr-dashboard-quan-tri.md` mục 26.9 và 26.12.
Ràng buộc đã giữ: chủ chấp nhận mở công khai, Access do chủ cấu hình trên Cloudflare; **không sửa Cloudflare, không bật bộ nghe 8788 thật, không đụng tunnel**. Mọi test qua socket dùng cổng tạm `127.0.0.1:0`.

## 1. Kết luận ngắn

- **C1 đến C11 đều có code và test hiệu lực** (38 test mới trong `server/tests/admin_m10.rs`, mỗi test đo hiệu lực của lớp bảo vệ chứ không chỉ kiểm cấu hình). Không có mục nào bỏ.
- `cargo test --workspace --no-fail-fast`: 99 dòng `test result`, **2237 test qua, 0 hỏng, 6 bỏ qua** (6 test `#[ignore]` có từ trước). Lần chạy chưa có M10 trước đó là 2198 (báo cáo M9).
- `cargo clippy --workspace --all-targets`: xanh, không cảnh báo.
- Playwright 3 vai trên máy chủ thật loopback: bộ mới `ui-test/m10.mjs` 19/19; bộ cũ `write` 43/43, `smoke` 0 lần có vấn đề trên 52 lần mở, `controls` 1535 điều khiển, `texts` 17/17, `audit` 21/21.
- `main` không đổi: trước `cdb5f8062be98296bc95b2344157e2f4d3b16e9c`, sau `cdb5f8062be98296bc95b2344157e2f4d3b16e9c`. Không merge, không tag, không triển khai, không push.

## 2. Hai chỗ sửa test cũ (nói rõ)

1. `tests/admin_dashboard.rs`: hai khẳng định `SameSite=Strict` của cookie phiên đổi thành `SameSite=Lax` theo C5. Lý do: Strict làm cookie không gửi khi quay về từ Google qua điều hướng chéo trang, nên sau đăng nhập trang đầu tiên luôn thấy chưa đăng nhập. Cookie trạng thái đăng nhập vốn đã là Lax. Chống CSRF vẫn do token CSRF theo phiên và kiểm Origin bảo đảm, không đổi.
2. `tests/admin_read.rs`: danh sách cho phép các route ghi thêm `R02b` và `R02c` (hai route C4 mới, cả hai là `Write`).
3. `ui-test/write.mjs` (Playwright, không phải Rust): kiểm "viewer không thấy nút ghi" nay loại riêng nút `dash.logout_all` ở thanh đầu trang và chỉ đếm nút trong nội dung chính. Viewer vẫn không thấy nút thu hồi phiên quản trị và không thấy nút ghi nào khác.

## 3. Bảng C1 đến C11

| Mã | Việc | Code | Test hiệu lực |
|---|---|---|---|
| C1 | IP nguồn tin cậy ở cổng 8788 | `admin/server.rs` đọc `CF-Connecting-IP` qua `http::client_ip`, chỉ khi kết nối từ loopback và cờ `RLT_ADMIN_TRUST_CF_CONNECTING_IP` bật (mặc định tắt); nhiều tiêu đề thì bỏ cả; không bao giờ đọc `X-Forwarded-For` | 5 test `c1_*`, kể cả qua socket thật: cờ tắt thì tiêu đề giả bị bỏ, cờ bật thì dùng, IP sai định dạng rơi về địa chỉ kết nối, tiêu đề lặp bị bỏ, `X-Forwarded-For`/`X-Real-IP` vô hiệu |
| C2 | Giới hạn đăng nhập theo IP | `limits::IpWindow` (cửa sổ trượt có chặn LRU), hai bộ: 10 yêu cầu/phút/IP và 5 lần sai/10 phút/IP, IPv6 gộp theo /64 | 5 test `c2_*`: yêu cầu thứ 11 nhận 429 `rate_limited` kèm `retry_after` và `Retry-After`; IP khác không ảnh hưởng; mở lại sau cửa sổ; khóa IP không khóa email và ngược lại; IPv6 cùng /64 dùng chung; qua socket với cờ tắt thì tiêu đề giả không đổi được IP |
| C3 | Phiên ngắn, chỉnh được | `RLT_ADMIN_IDLE_SECS`, `RLT_ADMIN_ABSOLUTE_SECS`; mặc định 900 và 14400 khi origin công khai, giữ 1800 và 28800 cho tailnet; kiểm biên khi khởi động | 3 test `c3_*`: hết nhàn rỗi và hết tuyệt đối đều 401 (đo bằng đồng hồ đóng băng), `Max-Age` đúng giá trị cấu hình, giá trị sai bị từ chối lúc khởi động, đọc từ biến môi trường |
| C4 | Đăng xuất mọi thiết bị | `R02b POST /auth/logout-all` (mọi vai) và `R02c POST /auth/dashboard-sessions/revoke-all` (chỉ owner, cần lý do và cụm `THU HỒI PHIÊN QUẢN TRỊ`), ghi audit `admin.logout` với `detail.scope`; hai nút ở thanh đầu trang (nút thứ hai chỉ owner thấy) | 4 test `c4_*` và 19 kiểm Playwright: chỉ thu hồi phiên của chính mình, admin/viewer nhận 403 kèm dòng audit `denied`, thiếu lý do/cụm sai nhận 400, không đụng bảng `session` của app, vẫn đúng 34 mã audit |
| C5 | HSTS và cookie | Header `Strict-Transport-Security: max-age=15552000` khi origin là https (không `preload`, không `includeSubDomains`); cookie phiên `HttpOnly; Secure; SameSite=Lax; Path=/admin` | 2 test `c5_*` |
| C6 | Cloudflare Access làm lớp thứ hai | `admin/cfaccess.rs`: xác minh RS256 qua JWKS (chỉ https), `iss`, `aud`, `exp`, `nbf`, email phải có trong danh sách quản trị; cổng chạy trước mọi route (cả giao diện tĩnh và đường không tồn tại); tắt mặc định, bật bằng `RLT_ADMIN_CF_ACCESS_TEAM_DOMAIN` và `RLT_ADMIN_CF_ACCESS_AUD` (phải đặt cùng nhau) | 8 test `c6_*`: thiếu tiêu đề, chữ ký sai, `aud` sai, `iss` sai, hết hạn, `alg` HS256 và `none`, thiếu email, email ngoài danh sách đều 403 `access_denied`; không lấy được khóa thì 503 chứ không cho qua; audit ghi `access_email`; qua socket thật |
| C7 | Không tin tiêu đề Tailscale ở đường công khai | Khi công khai, bật cờ tin IP hoặc bật Access thì bỏ `Tailscale-User-Login` | `c7_c8_*` và `c7_tren_duong_tailnet_*` |
| C8 | IP trong nhật ký | Cột `admin_login_failure.source` chứa IP đã xác minh; màn "Đăng nhập lỗi" vốn đã hiện cột này | `c7_c8_*`, `c8_man_log_*` (đọc lại qua `/auth-failures`) |
| C9 | Phương thức HTTP | Chỉ GET, HEAD, POST, PUT, DELETE; còn lại 405 kèm `Allow`, không có header CORS | 2 test `c9_*`, kể cả TRACE, CONNECT, PATCH, OPTIONS qua socket |
| C10 | Kiểm khi khởi động và cảnh báo | Origin công khai mà cookie không `Secure`, tệp quản trị không có hoặc không mode 600, thì **từ chối khởi động**; `/health` hiện cảnh báo mức error `cf_access_off`, `cf_ip_not_trusted` | 3 test `c10_*`: các mode 644, 640, 660, 604 đều bị từ chối, cảnh báo xuất hiện rồi biến mất khi bật đủ, chẩn đoán không lộ bí mật hay đường dẫn tệp |
| C11 | Một origin mỗi lần chạy | Chọn phương án (b): mỗi tiến trình một origin, in tóm tắt cấu hình lúc khởi động; header `Host` không bao giờ được đọc nên `redirect_uri` không giả được | 3 test `c11_*`: bảng nhận diện origin công khai, `Host`/`X-Forwarded-Host`/`Forwarded` giả không đổi `redirect_uri`, Origin lạ bị 403 ở thao tác ghi, dòng tóm tắt không lộ bí mật |

## 4. Bằng chứng lệnh thật

### 4.1 Bộ test mới

```
$ cargo test --test admin_m10
test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.93s
```

Tên 38 test: `c1_*` (5), `c2_*` (5), `c3_*` (3), `c4_*` (4), `c5_*` (2), `c6_*` (8), `c7_*`/`c8_*` (3), `c9_*` (2), `c10_*` (3), `c11_*` (3).

Trong lần chạy đầu có 4 test hỏng và đã sửa đúng nguyên nhân (không nới test): ba test C1 hỏng vì nhật ký lỗi gộp theo (phút, nguồn) nên gọi lặp cùng nguồn không sinh dòng mới (test nay nhảy cửa sổ thời gian giữa các lần gọi); một test C9 khẳng định `HEAD` trên đường API trả 401, trong khi router chỉ khai báo GET cho đường API nên trả 405 từ trước M10 (test nay kiểm `HEAD /admin/` trả 200).

### 4.2 `cargo test --workspace --no-fail-fast`

```
exit=0
passed=2237 failed=0 ignored=6 suites=99
```

Dòng `bad: ExitStatus(unix_wait_status(6)) fatal runtime error: Rust cannot catch foreign exceptions` trong log là do `panel_real_window` chủ động chạy một tiến trình con để kiểm hành vi abort; cuối nó in `panel_real_window: ok`.

### 4.3 `cargo clippy --workspace --all-targets`

```
    Checking rlt-account-server v3.0.5 (.../server)
    Checking rlt-features v3.0.5 (.../crates/rlt-features)
    Checking rlt-account v3.0.5 (.../crates/rlt-account)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.97s
```

### 4.4 Playwright 3 vai (`ui-test/m10.mjs`, máy chủ thật loopback do `admin_ui_live` dựng)

```
PASS viewer co nut Dang xuat moi thiet bi
PASS viewer khong thay nut Thu hoi moi phien quan tri
PASS admin  co nut Dang xuat moi thiet bi
PASS admin  khong thay nut Thu hoi moi phien quan tri
PASS owner  co nut Dang xuat moi thiet bi
PASS owner  owner thay nut Thu hoi moi phien quan tri
PASS viewer logout-all: thong bao da thu hoi phien
PASS viewer logout-all: ve man dang nhap
PASS viewer logout-all: phien cu bi tu choi (401)
PASS owner  logout-all cua viewer khong dong phien owner
PASS owner  revoke_all: cum tu sai thi nut xac nhan bi khoa
PASS owner  revoke_all: cum tu dung thi nut xac nhan mo
PASS owner  revoke_all: thong bao da thu hoi
PASS owner  revoke_all: phien owner bi thu hoi (401)
PASS admin  revoke_all: phien admin cung bi thu hoi (401)
... (cộng 4 dòng "không có lỗi JS")
Tong 19 kiem tra, 0 hong.
```

Bộ cũ chạy lại sau khi đổi giao diện: `write` 43 kiểm 0 hỏng (sau khi chỉnh nhỏ nêu ở mục 2), `smoke` 52 lần mở 0 vấn đề, `controls` 1535 điều khiển, `texts` 17/17, `audit` 21/21. Ảnh ở `/tmp/rlt-m10-shots` (không đưa vào git).

Một lỗi giao diện đã gặp và sửa: hai nút mới bị đoạn "thao tác chưa nối máy chủ" cuối `live.js` thay bằng thông báo giả; đã thêm vào danh sách ngoại lệ `READ_OK`, và Playwright xác nhận hộp thoại mở được.

## 5. Điểm lệch và lưu ý cho chủ (đọc trước khi cấu hình Cloudflare)

1. **Cổng WAF P2 trong ADR chỉ cho GET/POST/HEAD, nhưng giao diện và API thật dùng cả `PUT` và `DELETE`** (đổi ngân sách, đổi hạn mức, xóa người nhận cảnh báo...). Code C9 vì vậy cho phép GET, HEAD, POST, PUT, DELETE. Quy tắc WAF của chủ trên Cloudflare phải cho cả PUT và DELETE, nếu không các thao tác đó sẽ hỏng từ phía Cloudflare. Đây là lệch so với văn bản ADR, cần chủ biết.
2. **Tên biến môi trường:** ADR (P7) ghi `RLT_TRUST_CF_CONNECTING_IP` (đã có cho cổng 8787). Cho 8788 em dùng biến riêng **`RLT_ADMIN_TRUST_CF_CONNECTING_IP`** để cổng quản trị và cổng app không bật nhầm cùng lúc. Cần cập nhật chữ trong ADR.
3. **Route dịch vụ R87 và R88 (token dịch vụ của Javis) được miễn cổng Access (C6)**, vì Javis gọi không qua trình duyệt nên không có JWT của Access. Hai route này vẫn đòi token dịch vụ đúng, không phiên, không CSRF. Nếu chủ muốn Access chặn luôn hai route này thì phải cấp Access Service Token cho Javis, việc ngoài phạm vi M10.
4. Cổng C6 **không miễn trừ gì khác**: kể cả giao diện tĩnh, `/health` và đường không tồn tại đều 403 khi thiếu tiêu đề Access hợp lệ.
5. **U13 (cloudflared trong Docker tới 8788 có hiện là loopback không): chỉ là giả thuyết, chưa đo.** Em không bật bộ nghe 8788 thật nên không đo được. Giả thuyết: nếu cloudflared chạy trong Docker với `network_mode: host` hoặc kết nối tới `127.0.0.1:8788` qua mạng host thì địa chỉ ngang hàng là loopback và C1 hoạt động; nếu qua cầu Docker (`host.docker.internal` hay `172.17.0.1`) thì địa chỉ ngang hàng không phải loopback, `client_ip` sẽ bỏ tiêu đề `CF-Connecting-IP` và mọi giới hạn C2 sẽ dồn vào một xô (an toàn nhưng gộp chung mọi người). Cảnh báo `cf_ip_not_trusted` ở `/health` giúp phát hiện cấu hình thiếu cờ nhưng **không** phát hiện được trường hợp cầu Docker. Chủ cần đo khi bật thật.
6. **U15:** cookie phiên đổi sang Lax (mục 2). Nếu chủ muốn Strict thì phải đổi luồng quay về Google (không thuộc M10).
7. **C11, runbook cho nhu cầu hai đường (tailnet và công khai):** mỗi đường là một tiến trình riêng, mỗi tiến trình một `RLT_ADMIN_ORIGIN`, một cổng nghe, một cookie. Khởi động in dòng tóm tắt (origin, chế độ công khai hay không, cờ tin IP, trạng thái Access) để đối chiếu bằng mắt. Không có chế độ nhiều origin trong một tiến trình.

## 6. Chưa làm (nói thẳng)

- **Chưa bật bộ nghe 8788 thật, chưa chạy với Cloudflare thật.** Tất cả hiệu lực được chứng minh bằng test trên loopback cổng tạm, đồng hồ đóng băng, JWKS giả. Chưa có bằng chứng chạy thật qua tunnel và Access.
- **Chưa đo U13** (xem mục 5.5).
- **Chưa có test với khóa công khai thật của Cloudflare Access.** Việc kiểm RS256, `iss`, `aud` được chứng minh bằng khóa giả cùng cơ chế; đường lấy khóa thật `https://<team>.cloudflareaccess.com/cdn-cgi/access/certs` chưa chạy mạng thật (cố ý, theo ràng buộc không đụng Cloudflare).
- Chưa cập nhật chữ trong ADR (tên biến, PUT/DELETE); em không sửa tài liệu ADR trong lượt này.
- Giới hạn C2 đang lưu trong bộ nhớ tiến trình, mất khi khởi động lại (đúng với yêu cầu M10; bộ lưu bền là việc riêng nếu chủ muốn).
- `docs/chay-thu-admin-bao-cao.md` đang là tệp chưa theo dõi từ trước, không thuộc lượt này, em không đưa vào commit.

## 7. Việc để lại cho chủ (em không làm)

1. Cấu hình Cloudflare Access và tunnel cho `ad.tapmenow.online`: chính sách chỉ cho email quản trị, lấy `team domain` và `AUD tag`, rồi đặt `RLT_ADMIN_CF_ACCESS_TEAM_DOMAIN`, `RLT_ADMIN_CF_ACCESS_AUD`.
2. Cho phép PUT và DELETE ở quy tắc WAF (mục 5.1).
3. Quyết định bật bộ nghe 8788 thật, đặt `RLT_ADMIN_TRUST_CF_CONNECTING_IP=true`, rồi đo U13 và xem `/health` không còn cảnh báo error.
4. Duyệt merge, tag, triển khai.

## 8. Tệp đã đổi (nhánh `feat/admin-dashboard`, chưa merge)

Mới: `server/src/admin/cfaccess.rs`, `server/tests/admin_m10.rs`, `server/ui-test/m10.mjs`, `docs/bao-cao-m10.md`.
Sửa: `server/src/admin/{mod,handlers,perms,read,server}.rs`, `server/src/{http,jwks,limits,main}.rs`, `server/admin-ui/live.js`, `server/tests/{admin_dashboard,admin_read}.rs`, `server/ui-test/write.mjs`.
Không đổi: lược đồ DB (không có migration mới; lý do thu hồi `revoke_all` đã nằm sẵn trong CHECK), số mã audit (vẫn 34), ma trận quyền (không thêm quyền mới, route owner dùng lại `Perm::SessionRevokeAll`).
