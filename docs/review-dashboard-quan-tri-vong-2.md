# Review nhánh `feat/admin-dashboard` sau M7..M10 (vòng 2/3)

- Người review: Reviewer. Vòng review: **2/3**. Task `t_191ab73445a0`.
- Phạm vi: toàn nhánh, HEAD `bb29f82` ("M10: chuẩn bị mở dashboard quản trị ra ad.tapmenow.online"), worktree `projects/rlt-admin-dashboard`.
- Đối chiếu: `docs/review-dashboard-quan-tri.md` (vòng 1, FAIL vì R-01), `docs/bao-cao-m7.md` đến `bao-cao-m10.md`, ADR-27 mục 26 (`../recorder-live-translate-v3/docs/adr-dashboard-quan-tri.md`, từ dòng 1363).
- Góc nhìn vòng này (khác vòng 1): chạy lại mọi thứ từ đầu và đọc nguội phần M7..M10, không dựa vào lời kể của dev; thêm một lần thăm dò qua socket thật trên server loopback của bộ test UI.
- Ràng buộc đã giữ: không sửa code, không merge, không tag, không bật listener nào. Chỉ có hai thay đổi ngoài file này: thư mục tạm `/tmp/rv2` và tiến trình test loopback tạm (đã tắt).

## 1. Kết luận

**Kết luận vòng 2: PASS có điều kiện (GO), không còn mục 🔴.** R-01 đã được sửa thật và có hiệu lực (xem 3.1). C1..C5 có test chạy qua socket thật và hành vi đúng. Viewer không nhận trường doanh thu nào và không thấy nút ghi. Cổng 8788 trả 404 cho `/v1`, cổng 8787 không lộ `/admin`.

Có 5 mục 🟡 nên sửa (không chặn) và vài mục 💭. Mục đáng lo nhất là **S-01**: ô `trial_seconds` theo từng người ở API R18 nhận giá trị và hiện ra như "giờ dùng thử hiệu lực" nhưng app không đọc nó. Đây cùng họ lỗi với R-01 (điều khiển trên dashboard không có hiệu lực), nhưng giao diện không hề gửi trường này, nên tôi xếp 🟡 chứ không phải 🔴. Nên sửa hoặc bỏ trường trước khi chủ giao cho người thứ hai dùng API.

**Quan trọng cho chủ:** nhiều thứ chỉ kiểm được khi bật thật (Cloudflare Tunnel, `CF-Connecting-IP` thật, HTTPS và HSTS thật, Cloudflare Access, WAF). Mục 7 liệt kê từng cái và cách kiểm. PASS ở đây nghĩa là "phần code và hành vi đo được trong repo đạt", không có nghĩa là đường mở công khai đã được chứng minh.

| Hạng mục kiểm | Kết quả |
|---|---|
| R-01 (đổi giờ dùng thử mặc định có hiệu lực cho tài khoản mới) | PASS |
| Viewer không có trường doanh thu, không thấy nút ghi | PASS |
| Không còn điều khiển giả (UI 3 vai x 17 màn) | PASS (còn S-01 ở API, không có trong UI) |
| 8787 trả 404 cho `/admin`, 8788 trả 404 cho `/v1` | PASS (8788 đo qua socket thật, 8787 qua test tên) |
| C1 CF-Connecting-IP chỉ tin khi peer loopback và cờ bật | PASS |
| C2 giới hạn theo IP | PASS |
| C3 phiên ngắn (900 s nhàn rỗi, 14400 s tuyệt đối) | PASS |
| C4 đăng xuất mọi thiết bị, owner thu hồi tất cả | PASS |
| C5 HSTS chỉ khi origin là https | PASS |
| Tiêu đề `Tailscale-User-Login` giả không vào log | PASS |
| Từ chối khởi động khi cấu hình công khai không an toàn | PASS một phần (xem R-V2-02) |
| Quét bí mật bằng grep | PASS |
| Phần cần bật thật | CHƯA KIỂM ĐƯỢC (mục 7) |

## 2. Lệnh đã chạy lại và kết quả thật

Kết quả lưu ở `/tmp/rv2/`. Mọi lệnh do tôi tự chạy.

### 2.1 `cargo test` toàn workspace

Tổng hợp từ các dòng `test result` trong `/tmp/rv2/cargo-test.txt`:

```
passed 2237 failed 0 ignored 6
EXIT 0
```

Vòng 1 là 2161 passed. Tăng 76 test, khớp với M7 (R-01) và M10 (38 test C1..C11).

Chạy lại theo tên để trích kết quả thật (`/tmp/rv2/named-tests.txt`):

```
test r01_doi_trial_mac_dinh_thi_tai_khoan_moi_nhan_so_moi_con_tai_khoan_cu_khong_doi ... ok
test r01_dieu_chinh_tay_theo_nguoi_khong_ro_sang_tai_khoan_moi_va_trial_khong_the_am ... ok
test result: ok. 2 passed; 0 failed        (admin_m6, bộ r01)

test result: ok. 38 passed; 0 failed       (admin_m10, c1..c11)

test route_m6_khong_lo_ra_cong_app_va_route_app_cua_m6_khong_lo_ra_cong_admin ... ok
test route_ghi_cua_admin_khong_lo_ra_cong_app_va_nguoc_lai ... ok
```

### 2.2 `cargo clippy`

```
workspace:  Finished `dev` profile ... EXIT 0   (/tmp/rv2/clippy.txt)
server crate (ép kiểm lại): Checking rlt-account-server v3.0.5 ... Finished ... EXIT 0   (/tmp/rv2/clippy-server.txt)
```

Không có cảnh báo.

### 2.3 Migration lên và xuống (0004, 0005) trên bản sao DB

Làm trên bản sao, không đụng DB thật (`/tmp/rv2/mig/`):

- `base.db` (schema 0003): 35 đối tượng.
- `b.db` (sau chạy 0004 và 0005 lên): schema đủ, có các bảng admin.
- `d.db` (sau chạy `.down.sql` của 0005 rồi 0004): 36 đối tượng, khác `base` đúng một dòng là `table|sqlite_sequence`. Đây là bảng nội bộ của SQLite tự sinh khi từng dùng AUTOINCREMENT, vô hại.
- Dữ liệu: `du lieu truoc=11 sau=11 integrity=ok` (`/tmp/rv2/mig-data.txt`). 11 dòng trước và sau, `PRAGMA integrity_check` = ok.

### 2.4 Playwright 3 vai x 17 màn

Chạy bằng Chromium thật 159 trên server loopback thật của `tests/admin_ui_live.rs` (không mock). Sáu bộ kịch bản trong `server/ui-test/`:

| Bộ | Kết quả thật |
|---|---|
| `smoke.mjs` | `Tong: 52 lan mo, 0 lan co van de` |
| `write.mjs` | `Tong 43 kiem tra, 0 hong` |
| `m10.mjs` | `Tong 19 kiem tra, 0 hong` |
| `audit.mjs` | `Tong 21 kiem tra, 0 hong` |
| `texts.mjs` | `Tong 17 dong, dat 17, hong 0` (có dòng "viewer khong xem doanh thu") |
| `controls.mjs` | `0 phat hien (GIA/HONG)` (không điều khiển giả) |

Ảnh chụp ở `/tmp/rv2/shots/` (controls, m10, texts, write).

### 2.5 Quét bí mật bằng grep (`/tmp/rv2/grep.txt`)

| Mẫu | Kết quả |
|---|---|
| G1 macro log in khoá hoặc token | 0 dòng |
| G2 `format!` có khoá | chỉ thông báo lỗi cấu hình và đường dẫn file test tạm, không có giá trị bí mật |
| G3 `Debug` bị che | `Secret(***)`, `pepper ***(N byte)`, `fake_secret ***(N byte)` |
| G4 giá trị khoá trong test | chỉ chuỗi giả (`GOCSPX-gia-lap-...`, `GOCSPX-sai-bi-mat-...`), không phải khoá thật |
| G5 `INSERT` audit | chỉ một chỗ: `admin/audit.rs:156` |
| G6 cờ cookie | `admin/mod.rs:433` có `HttpOnly`, `Secure` theo cấu hình, `SameSite` và `Path` |
| G7 file bí mật trong git | chỉ khoá TLS test `crates/rlt-soniox/tests/tls/*.pem` (có từ trước, là fixture) và `docs/m1-secrets-bao-cao.md` (tài liệu) |
| G8 `tailscale` trong log | xem 3.5 |
| G9 `X-Forwarded` | 0 dòng, không đọc `X-Forwarded-For` ở đâu |
| G10 bind | `http.rs:198` (tin CF chỉ khi peer loopback), `http.rs:334` (admin từ chối địa chỉ không loopback) |

Không có bí mật thật trong repo.

### 2.6 Thăm dò qua socket thật (bổ sung, tôi tự làm)

Khởi động server loopback của `admin_ui_live` rồi gọi bằng `urllib` với cookie thật của 3 vai, tiền tố `/admin/api/v1`:

```
/analytics/revenue              viewer 403 {"revenue_hidden"}   admin 200   owner 200
/analytics/revenue/by-account   viewer 403 revenue_detail_owner_only   admin 403 (cùng mã)   owner 200
/config/revenue                 viewer 403 revenue_hidden       admin 200   owner 200
/revenue-entries                viewer 403 revenue_hidden       admin 200   owner 200
/me                             viewer 200 (348 byte, không trường tiền)
không cookie /me                401
cổng admin: /v1/health 404, /v1/auth/start 404, /v1/me 404, /health 404
```

Ghi chú: `/overview` và `/analytics/summary` trả về cho viewer các trường **chi phí** (`est_cost_*_usd`, `cost_micro_usd`...). Đây là chi phí nhà cung cấp, không phải doanh thu, và khớp ma trận quyền (viewer có `ViewCore`). Không có khóa doanh thu hay giá gói nào trong hai phản hồi này. Server đã tắt sau khi thăm dò.

## 3. Từng yêu cầu đã kiểm

### 3.1 R-01 có hiệu lực thật

- Vòng 1: `h_trial_seconds` ghi được ở R42 nhưng app không đọc.
- Nay: `service.rs:438` gọi `crate::caps::trial_seconds_default(tx, &self.cfg)` cho tài khoản mới (`seen == false`). `caps.rs:66-68` đọc `cap_config.h_trial_seconds` (chỉ nhận số nguyên >= 0), nếu không có thì dùng `cfg.trial_seconds`. `admin/config_api.rs:266-273` ghi `quota_default.h_trial_seconds` và khoá `cap_config` **trong cùng một giao dịch**, nên hai nơi không lệch nhau.
- Test `r01_doi_trial_mac_dinh_thi_tai_khoan_moi_nhan_so_moi_con_tai_khoan_cu_khong_doi` chứng minh: đổi mặc định thì tài khoản mới nhận số mới, tài khoản cũ giữ nguyên. Chạy xanh (2.1).
- Kết luận: **đạt**. Còn họ hàng của lỗi này ở S-01.

### 3.2 Viewer không có trường doanh thu, không thấy nút ghi

- API: 2.6 cho thấy 4 route doanh thu trả 403 với viewer, `by-account` chỉ owner. Lớp `strip_revenue` lọc theo tên trường là lớp thứ hai; lớp đầu là bảng quyền `perms.rs:239-244`.
- Giao diện: `texts.mjs` dòng "viewer khong xem doanh thu" đạt; `smoke.mjs` và `controls.mjs` mở 17 màn bằng cookie viewer, không thấy nút ghi.
- Kết luận: **đạt**.

### 3.3 Không còn điều khiển giả

`controls.mjs`: 0 phát hiện trên 3 vai x 17 màn, bao gồm bấm thử từng nút. Phần UI sạch. Tuy nhiên đọc mã tìm thấy một trường API không có hiệu lực (S-01), UI không gửi nên bộ test UI không thể thấy.

### 3.4 Tách cổng 8787 và 8788

- 8788 (đo thật, 2.6): `/v1/health`, `/v1/auth/start`, `/v1/me`, `/health` đều 404. `http.rs:334` (`serve_admin`) từ chối bind địa chỉ không loopback.
- 8787 (test tên): `route_m6_khong_lo_ra_cong_app_va_route_app_cua_m6_khong_lo_ra_cong_admin` và `route_ghi_cua_admin_khong_lo_ra_cong_app_va_nguoc_lai` xanh. Tôi chưa gọi bằng curl vào một cổng 8787 thật vì harness chỉ mở cổng admin; chấp nhận bằng test.
- Kết luận: **đạt**.

### 3.5 C1..C5 và tiêu đề giả

- **C1** (`http.rs:197-204`, `client_ip`): chỉ tin `CF-Connecting-IP` khi `trust_cf` bật **và** peer là loopback; IP không hợp lệ thì dùng địa chỉ kết nối; nhiều tiêu đề CF thì không bị lừa; `X-Forwarded-For` không bao giờ được đọc. Test: `c1_co_bat_tat_mac_dinh_la_tat_va_doc_tu_moi_truong`, `c1_dung_tieu_de_cf_khi_co_bat_va_ket_noi_tu_loopback`, `c1_tieu_de_cf_bi_bo_qua_khi_co_tat`, `c1_nhieu_tieu_de_cf_thi_khong_bi_lua_...`, `c1_ip_khong_hop_le_...`, thêm `c2_qua_socket_ke_gui_cf_connecting_ip_gia_khi_co_tat_khong_doi_duoc_ip` (qua socket thật). Đạt.
- **C2** (`limits.rs:111-169`, `IpWindow`): mỗi IP một xô; IPv6 gộp theo /64; yêu cầu thứ 11 trong một phút bị 429 có `Retry-After`; IP khác không bị ảnh hưởng; IP bị khoá không khoá email và ngược lại. Test `c2_*` (5 test, có qua socket). Đạt. Lưu ý trạng thái nằm trong bộ nhớ (R-V2-03).
- **C3** (`admin/mod.rs:104-112`, 229-236): công khai 900 s nhàn rỗi, 14400 s tuyệt đối; giá trị sai định dạng thì lỗi khi khởi động. Test `c3_*` (3 test). Đạt.
- **C4**: logout-all cần phiên và CSRF, chỉ thu hồi phiên của chính mình; owner thu hồi tất cả cần lý do và cụm xác nhận, có audit; vẫn đúng 34 mã audit. Test `c4_*` (4 test). Đạt.
- **C5** (`admin/mod.rs:445-465`): HSTS `max-age=15552000` chỉ khi origin là https, không `preload`, không `includeSubDomains`. Test `c5_hsts_chi_khi_origin_la_https_khong_preload_khong_include_subdomains`. Cookie: `SameSite=Lax`, `HttpOnly`, `Secure`, `Path=/admin` (`admin/mod.rs:425-438`), test `c5_cookie_phien_la_lax_...`. Đạt.
- **Tiêu đề `Tailscale-User-Login` giả**: ở đường công khai `handle` xoá nó (`admin/mod.rs:450`, `ignore_tailscale_header` ở dòng 224), nên `failure_source` (`admin/mod.rs:511`) dùng IP đã xác minh và `handlers.rs:141-142` không ghi `tailscale_user` vào audit. Test `c7_c8_tren_duong_cong_khai_tieu_de_tailscale_gia_khong_vao_log_va_audit_nguon_la_ip_da_xac_minh` và `c8_man_log_dang_nhap_that_bai_tra_ip_o_cot_nguon` xanh. Nhật ký truy cập chỉ ghi `METHOD path status`. Đạt.
- Bổ sung: C6 (Cloudflare Access, mặc định tắt, 9 test), C9 (chỉ GET, HEAD, POST, PUT, DELETE, còn lại 405 có `Allow`, 2 test), C10, C11: đều xanh.

### 3.6 Từ chối khởi động khi cấu hình công khai không an toàn

`admin/mod.rs:229-257` (`validate`) từ chối khi: thời gian phiên ngoài khoảng, nhàn rỗi lớn hơn tuyệt đối, giới hạn đăng nhập không hợp lệ, công khai mà không có cookie `Secure`, thiếu `RLT_ADMIN_USERS_FILE`, hoặc file đó không phải quyền 600. Test `c10_che_do_cong_khai_tu_choi_khoi_dong_khi_cau_hinh_toi_thieu_khong_du`, `c3_gia_tri_bat_hop_le_bi_tu_choi_khi_khoi_dong`. Đạt. **Nhưng** xem R-V2-02: thiếu Access hoặc chưa tin IP chỉ cảnh báo, không từ chối.

## 4. Phát hiện

### 🔴 Chặn

Không có.

### 🟡 Nên sửa

**S-01 (R-V2-01): trường `trial_seconds` theo từng người là trường chết, nhưng được hiển thị như hiệu lực.**
- Vị trí: `server/src/admin/write.rs:334-400` (R18 `quota_override_set` nhận `trial_seconds`, kiểm không âm ở dòng 351, lưu ở dòng 388-391), `server/src/admin/read.rs:421` (`"trial_seconds": ov...unwrap_or(dt)` được hiện là giờ dùng thử hiệu lực) và `read.rs:486`.
- Vì sao: ở `caps.rs:84+`, `caps_for` bỏ qua `trial_seconds` của từng người; `service.rs:438` chỉ dùng mặc định chung. Vậy một quản trị viên gọi API R18 với `trial_seconds` sẽ thấy hệ thống "ghi nhận" và hiển thị số đó, nhưng tài khoản không bao giờ nhận. Đây chính là họ lỗi R-01 (điều khiển trên dashboard không có hiệu lực, báo cáo lại đẹp).
- Giảm nhẹ: `live.js:492-498` (form UI) không gửi `trial_seconds`, nên người dùng giao diện không chạm được; vì vậy không phải 🔴.
- Sửa đề xuất: hoặc làm `service.rs` đọc override theo người cho tài khoản mới (nhưng trial chỉ áp lúc tạo, nên có thể không có nghĩa), hoặc **bỏ trường** khỏi R18 và khỏi `read.rs:421/486`, kèm test đảm bảo R18 từ chối trường lạ.

**S-02 (R-V2-02): chế độ công khai chỉ cảnh báo, không từ chối khi thiếu Cloudflare Access hoặc chưa tin `CF-Connecting-IP`.**
- Vị trí: `admin/mod.rs:229-257` (`validate`) so với `admin/mod.rs:260-267` (`public_warnings`, chỉ ra `cf_access_off` và `cf_ip_not_trusted` ở `/health`).
- Vì sao: nếu quên bật `RLT_ADMIN_TRUST_CF_CONNECTING_IP`, mọi khách công khai nhìn như IP loopback (`127.0.0.1`), nên giới hạn C2 theo IP biến thành giới hạn chung toàn cầu (một kẻ gửi 10 yêu cầu/phút khoá hết mọi người đăng nhập, tự gây từ chối dịch vụ). Thiếu Access thì chỉ còn một lớp xác thực. Chủ đã chấp nhận rủi ro mở công khai (ADR 26.5), và `/health` có cảnh báo mức `error`, nhưng không ai xem `/health` đều đặn.
- Sửa đề xuất: ít nhất đưa `cf_ip_not_trusted` thành lỗi khởi động khi `is_public()` (hoặc hỏi chủ có muốn cờ "cho phép công khai không Access" rõ ràng). Chi phí sửa nhỏ.

**S-03 (R-V2-03): giới hạn IP nằm trong bộ nhớ.**
- Vị trí: `limits.rs:111-169`. Khởi động lại tiến trình xoá bộ đếm; kẻ tấn công vừa gây khởi động lại (hoặc đợi lần triển khai) thì có thêm một lượt thử. Báo cáo M10 mục 6 cũng tự nhận. Rủi ro thấp vì có thêm khoá theo email, Access và Google OAuth phía sau, nhưng cần ghi vào runbook.

**S-04 (R-V2-04): WAF của ADR không khớp mã.**
- ADR 26 (P2) ghi chỉ cho phép GET, POST, HEAD, nhưng dashboard dùng PUT và DELETE (R18, R105 là PUT; có route DELETE). M10 mục 5 đã nói: bộ lọc WAF phải cho phép cả PUT và DELETE. Nếu chủ làm theo chữ ADR, các thao tác ghi sẽ hỏng sau khi mở. Cần sửa ADR hoặc ghi vào checklist 26.10.

**S-05 (R-V2-05): R87 và R88 được miễn Cloudflare Access.**
- Vị trí: test `c6_route_token_dich_vu_r87_r88_duoc_mien_vi_javis_goi_khong_qua_trinh_duyet`. Hai route dùng token dịch vụ cho Javis gọi, không qua trình duyệt nên không thể có cookie Access. Hợp lý, nhưng khi mở công khai thì hai route này trở thành bề mặt chỉ dựa vào token. Cần chắc token đủ dài, đã xoay vòng được, và Cloudflare WAF nên chặn theo đường dẫn nếu có thể.

### 💭 Gợi ý nhỏ

- **N-01:** tên biến môi trường thực là `RLT_ADMIN_TRUST_CF_CONNECTING_IP`; ADR 26.9 nên ghi đúng tên này để chủ không đặt nhầm (rơi vào S-02).
- **N-02:** cookie đổi sang `SameSite=Lax` (M10 mục 5) vì luồng Google OAuth cần trả về. Hợp lý và có test (`c5_cookie_phien_la_lax...`), có CSRF HMAC và kiểm Origin che phía sau. Nên ghi vào ADR là quyết định chủ động.
- **N-03:** `read.rs` hiện `R40/R41` theo `quota_default` còn app đọc `cap_config`; hai nơi giữ đồng bộ nhờ cùng giao dịch ở `config_api.rs:266-273`, nhưng không có ràng buộc ở mức DB. Nếu sau này có đường ghi thứ hai vào một trong hai thì lại lệch như R-01. Cân nhắc một nguồn duy nhất.
- **N-04:** U13 (khi qua Docker bridge, peer có phải loopback không) M10 chưa đo. Xem mục 7, đây là điều kiện bật thật.
- **N-05:** các khoảng trống AC của vòng 1 (AC-AD03.3, AD12.6, AD13.3 và nhóm chỉ có một phần) M7..M10 đã thu hẹp (`bao-cao-m9.md` có bảng AC), nhưng tôi không chấm lại từng AC trong vòng này; chỉ kiểm các AC liên quan R-01 và C1..C5. Nếu chủ muốn, vòng 3 có thể chấm lại bảng AC đầy đủ.

## 5. Bảng kiểm yêu cầu của task

| Yêu cầu | Bằng chứng | Kết quả |
|---|---|---|
| Cargo test workspace thật | 2.1: 2237 passed, 0 failed, 6 ignored | Đạt |
| Clippy thật | 2.2: EXIT 0, không cảnh báo | Đạt |
| Migration lên và xuống thật | 2.3: dữ liệu 11 = 11, integrity ok | Đạt |
| Playwright 3 vai, 17 màn | 2.4: 6 bộ, 0 hỏng | Đạt |
| Grep bí mật | 2.5 | Đạt |
| R-01 có hiệu lực | 3.1, `service.rs:438`, `caps.rs:66-68`, 2 test | Đạt |
| C1..C5 có test và đúng hành vi | 3.5 | Đạt |
| Viewer không doanh thu, không nút ghi | 2.6, 3.2 | Đạt |
| Không điều khiển giả | `controls.mjs` 0 phát hiện; còn S-01 ở API | Đạt (có S-01) |
| 8787/8788 tách | 2.6, 3.4 | Đạt |
| Tiêu đề Tailscale giả không vào log | 3.5 | Đạt |
| Từ chối khởi động khi công khai không an toàn | 3.6 | Đạt một phần (S-02) |

## 6. Việc tôi đã làm và chưa làm

Đã làm: chạy lại test, clippy, migration, 6 bộ Playwright, grep, đọc mã R-01 và C1..C11, thăm dò socket thật bằng 3 cookie.
Chưa làm và không làm: sửa code, merge, tag, bật listener, gọi Cloudflare hay Google thật, gọi cổng 8787 thật bằng curl (chỉ có test tên), chấm lại toàn bộ bảng AC US-AD01..25.

Ghi chú về môi trường: thư mục `/tmp/rv2` đã tồn tại từ trước và dùng chung, có thể đã ghi đè tệp trùng tên của một lần chạy khác. Một tệp `docs/chay-thu-admin-bao-cao.md` chưa theo dõi (untracked) xuất hiện trong worktree trong lúc review, không phải của tôi.

## 7. Chỉ kiểm được khi bật thật (việc của chủ sau khi mở)

Các mục dưới đây không thể chứng minh offline. Chủ kiểm lại sau khi bật listener `ad.tapmenow.online`, theo thứ tự ADR 26.6, và rollback theo 26.7 nếu bất kỳ mục nào sai.

| # | Việc cần kiểm khi bật thật | Cách kiểm | Vì sao không kiểm được ở đây |
|---|---|---|---|
| 1 | Cloudflare Tunnel đưa `ad.tapmenow.online` vào cổng 8788 (ingress: `ad.tapmenow.online` về `host.docker.internal:8788`) | `curl -I https://ad.tapmenow.online/admin/` từ ngoài tailnet, phải ra trang đăng nhập; `/v1/...` phải 404 | Cần tunnel thật và DNS thật |
| 2 | `CF-Connecting-IP` thật tới được app, và peer có là loopback không (U13: qua Docker bridge peer có thể không phải `127.0.0.1`, khi đó `client_ip` bỏ qua tiêu đề và S-02 xảy ra) | Đăng nhập sai vài lần, xem cột `source` của `admin_login_failure` phải là IP thật của bạn chứ không phải `127.0.0.1` | Cần lưu lượng qua Cloudflare thật |
| 3 | HTTPS và HSTS thật | `curl -sI https://ad.tapmenow.online/admin/ \| grep -i strict` phải thấy `max-age=15552000`, không `preload`, không `includeSubDomains`; cookie có `Secure` | Test dùng origin giả; cần chứng chỉ thật |
| 4 | Cloudflare Access (C6) bật, JWKS thật | Gọi không có tiêu đề Access phải 403; có tiêu đề hợp lệ nhưng email ngoài danh sách phải 403 | Chưa có test với JWKS thật (M10 mục 6 tự nhận); test hiện dùng khoá giả |
| 5 | WAF và giới hạn tốc độ ở Cloudflare | Gửi 100 yêu cầu/phút từ một IP, phải bị chặn sớm hơn app; PUT và DELETE phải qua (xem S-04) | Cấu hình nằm trên Cloudflare |
| 6 | Google OAuth redirect `https://ad.tapmenow.online/admin/auth/callback` đã đăng ký đúng | Đăng nhập thật bằng Google | Cần Google client thật |
| 7 | Bảng nghiệm thu `curl` 26.8 từ ngoài tailnet | Chạy từng dòng của 26.8 | Cần mạng ngoài |
| 8 | Hành vi khởi động lại (S-03): bộ đếm IP về 0 | Khởi động lại rồi thử | Cần chạy thật |

## 8. Kết luận cuối

**PASS có điều kiện, GO về phần code.** Không còn mục 🔴. Điều kiện đề nghị trước khi chủ bật listener công khai: xử lý S-02 (ít nhất tin `CF-Connecting-IP` phải bật và đã đo ở mục 7.2) và sửa chữ WAF (S-04); S-01 nên sửa sớm vì cùng họ lỗi R-01. Phần "chỉ kiểm khi bật thật" ở mục 7 là việc của chủ, tôi không chứng nhận.

Quyết định merge, tag và bật listener công khai thuộc về chủ.

Dòng kết luận: `GO`
