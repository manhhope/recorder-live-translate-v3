# Báo cáo M7: sửa theo review vòng 1 của dashboard quản trị

Nhánh `feat/admin-dashboard`, gốc `4f234b9`. Nguồn: `docs/review-dashboard-quan-tri.md` (reviewer vòng 1: FAIL, một mục 🔴). Chưa merge main, chưa tag, chưa push, không triển khai Mac mini. `git rev-parse main` trước và sau đều là `cdb5f8062be98296bc95b2344157e2f4d3b16e9c`.

Báo cáo này không kết luận "đạt". Việc đó là của reviewer vòng 2.

## 1. Điều quan trọng nhất

- **R-01 🔴 đã nối.** `create_account` giờ lấy trial từ `cap_config.h_trial_seconds` (R42 ghi vào đây cùng `quota_default`), không còn cứng `cfg.trial_seconds`. Có 2 test hiệu lực, cả hai đỏ trên mã cũ rồi xanh sau sửa.
- **Ghi đè trial theo từng người chưa làm được, và không nên làm kiểu này.** `quota_override` có khóa ngoại `account(id)` nên không thể đặt trước khi tài khoản tồn tại; sau khi tài khoản đã tạo thì trial đã cấp xong. Test (b) chỉ kiểm: điều chỉnh tay R19 của một người không lọt sang tài khoản tạo sau. Xem câu hỏi ở mục 6.
- **Phát hiện Y-07 cần chủ quyết định:** tunnel Cloudflare có `ad.tapmenow.online -> :8788`, và 8788 là cổng mặc định của dashboard (`DEFAULT_BIND = 127.0.0.1:8788`). `api.tapme.space` thì chỉ trỏ tới 8787 và không có đường tới 8788 (đúng như đề bài). Nhưng hostname `ad.tapmenow.online` sẽ đưa dashboard ra Internet ngay khi nó chạy ở 8788, trái quyết định "chỉ qua tailnet". Hiện chưa có tiến trình nào nghe cổng 8788 trên máy này. Tôi không đổi tunnel.

## 2. Việc đã làm, theo thứ tự đề bài

| Mục | Làm gì | File | Test |
|---|---|---|---|
| R-01 | Nối trial hiệu lực vào `create_account`; hàm `caps::trial_seconds_default` | `server/src/caps.rs`, `server/src/service.rs` | `r01_doi_trial_mac_dinh_thi_tai_khoan_moi_nhan_so_moi_con_tai_khoan_cu_khong_doi`, `r01_dieu_chinh_tay_theo_nguoi_khong_ro_sang_tai_khoan_moi_va_trial_khong_the_am` |
| Y-02 | Quét toàn bảng `admin_audit_log` tìm chuỗi mồi (pepper, secret Google, Drive, Soniox, secret OAuth dashboard, 3 cookie phiên, 3 CSRF, fake secret) sau 8 thao tác ghi thành công và 4 thao tác bị từ chối/lỗi | `server/tests/admin_m6.rs` | `y02_khong_bi_mat_nao_lot_vao_bang_nhat_ky_quan_tri_quet_toan_bang` |
| Y-04 AD12.6 | Dừng dịch vụ, bỏ toàn bộ rig, mở lại CSDL từ tệp, lease mới vẫn `service_paused` | `server/tests/admin_m6.rs` | `y04_trang_thai_dung_dich_vu_luu_ben_qua_khoi_dong_lai` |
| Y-04 AD12.8 | Admin dừng tay rồi admin mở lại, lease chạy lại, có audit pause và resume | như trên | `y04_admin_mo_lai_cong_tac_dung_thu_cong` |
| Y-04 AD13.3 | Thêm `config_warnings` vào `GET /health` (trước đó chưa có): backend thật và (IdP giả bật hoặc `blocked_v1` tắt) thì có mục `level: error` | `server/src/admin/read.rs` | `y04_suc_khoe_canh_bao_cau_hinh_nguy_hiem_khi_chay_duong_that` |
| Y-04 AD13.9 | Viewer đọc mọi route GET không tham số (quét theo bảng route), không thấy đường dẫn thư mục dashboard, `flag_dir`, `admins.json`, thư mục tạm; `secrets_status` chỉ `set`/`missing` | `server/tests/admin_m6.rs` | `y04_viewer_khong_thay_duong_dan_tep_bi_mat_o_bat_ky_route_doc` |
| Y-01 | Hợp đồng theo tên khóa: mọi khóa "số tiền" trong phản hồi viewer phải thuộc danh sách cho phép (19 khóa chi phí quan sát được); khóa doanh thu không bao giờ xuất hiện | như trên | `y01_khoa_so_tien_trong_phan_hoi_viewer_chi_nam_trong_danh_sach_cho_phep` |
| Y-03 | `check_write_rate` chuyển sau bước kiểm quyền; viewer bị 403 không còn ăn hạn mức | `server/src/admin/mod.rs` | `y03_tu_choi_quyen_khong_an_han_muc_ghi_con_ghi_hop_le_van_bi_gioi_han` |
| Y-06 | Kiểm `cannot_remove_self` chuyển vào trong `with_audit` nên lần bị từ chối để lại dòng `error` | `server/src/admin/write.rs` | `y06_tu_go_minh_khoi_allowlist_bi_tu_choi_van_de_lai_dong_nhat_ky` |
| Y-07 | Chỉ đọc, xem mục 4 | không đổi mã | không áp dụng |

Tệp tài liệu: `docs/review-dashboard-quan-tri.md` (đã untracked, nay commit), `docs/bao-cao-m6.md` (sửa 3 chỗ nói `trial_seconds` chưa nối).

Tôi cũng tách `rig_with` thành `rig_with` + `rig_on(svc, clock)` trong tệp test để dựng rig trên CSDL dạng tệp (cần cho AD12.6). Hành vi `rig_with` không đổi.

## 3. Quyết định kỹ thuật

- **Đọc `cap_config`, không đọc `quota_default`.** Hàng gốc của `quota_default` có sẵn 3600 nên sẽ đè giá trị đặt qua biến môi trường `cfg.trial_seconds`. R42 ghi cả hai bảng cùng một giao dịch và `caps_for` đã đọc theo cách này, nên làm cùng mẫu. Hệ quả cũ còn lại: màn R40/R41 hiện giá trị của `quota_default`, có thể khác giá trị đang hiệu lực nếu chủ đặt qua biến môi trường mà chưa từng bấm R42. Không sửa trong vòng này.
- **Trial chỉ áp cho tài khoản tạo sau thay đổi** (AC-B04.5). Tài khoản cũ giữ nguyên, test (a) kiểm cả hai chiều. Email từng có tài khoản đã xóa vẫn không được cấp lại trial (nhánh `seen` giữ nguyên là 0).
- **Không thêm cảnh báo pepper ở `/health`.** Dashboard tự từ chối khởi động nếu pepper < 16 ký tự (`pepper qua ngan cho dashboard`), nên cảnh báo đó không bao giờ hiện.
- **Y-03:** quyền kiểm trước, hạn mức ghi sau; CSRF và Origin giữ nguyên chỗ cũ.
- **Test AD13.3 không có ca "backend thật, IdP thật, mọi thứ tốt"** vì đăng nhập dashboard trong test cần IdP giả. Ca "sạch" được kiểm bằng backend giả lập (không cảnh báo) và backend thật với `blocked_v1` bật (chỉ còn `fake_idp_on`).

## 4. Y-07: ingress của tunnel Cloudflare (chỉ đọc, trên Mac mini)

Lệnh: `docker ps`, rồi `docker logs cloudflared | grep "Updated to new configuration" | tail -1`. Tunnel được quản lý từ xa (remote-managed), cloudflared chạy trong Docker. Đầu ra qua bộ lọc che chuỗi `eyJ...` và `token=`; trong dòng này không có token hay bí mật nào cần che (chỉ hostname và cổng nội bộ). Không đọc tệp bí mật nào.

```
2026-12-07T21:58:37Z INF Updated to new configuration version=7
ingress:
  api.tapme.space      -> http://host.docker.internal:8787
  ad.tapmenow.online   -> http://host.docker.internal:8788
  sayboth.tapme.space  -> http://host.docker.internal:8789
  tapme.space          -> http://host.docker.internal:8790
  tapmenow.online      -> http://host.docker.internal:8791
  (mặc định)           -> http_status:404
warp-routing: enabled=false
```

Kết luận có bằng chứng:
- `api.tapme.space` chỉ trỏ tới 8787. Không có quy tắc `path` nào, nên không có đường từ `api.tapme.space` tới 8788. Ý "app không với tới dashboard qua tên miền API" đứng vững.
- Quy tắc cho `ad.tapmenow.online` -> 8788 tồn tại ở phiên bản 7 (bản cấu hình mới nhất log thấy, log ghi 7 lần cập nhật). Cổng 8788 là cổng mặc định của dashboard.
- Kiểm cổng 8788 bằng `lsof -iTCP:8788 -sTCP:LISTEN` trả rỗng (tôi chạy không `sudo` nên chỉ thấy tiến trình của tài khoản hiện tại, kết luận "chưa có ai nghe" là có điều kiện).

Việc để chủ làm (tôi không đụng vào): gỡ hoặc đổi quy tắc `ad.tapmenow.online` trong Cloudflare Zero Trust trước khi dashboard chạy ở 8788, hoặc đổi `RLT_ADMIN_BIND` sang cổng khác.

## 5. Kết quả chạy thật

Tất cả chạy ở thư mục worktree `projects/rlt-admin-dashboard`, lúc code đã sửa xong.

```
$ cargo test --workspace
96 bộ test, 2171 passed, 0 failed, 6 ignored
```

Riêng bộ của dashboard:

```
Running tests/admin_m6.rs
test result: ok. 32 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
Running tests/admin_alerts.rs     ok. 33 passed; 0 failed
Running tests/admin_analytics.rs  ok. 18 passed; 0 failed
Running tests/admin_dashboard.rs  ok. 31 passed; 0 failed
Running tests/admin_migration.rs  ok. 7 passed; 0 failed
Running tests/admin_read.rs       ok. 19 passed; 0 failed
Running tests/admin_write.rs      ok. 28 passed; 0 failed
Running unittests (lib)           ok. 75 passed; 0 failed
```

`admin_m6` trước vòng 2 có 22 test, nay 32 (10 test mới). Bằng chứng test đỏ trước sửa: tôi hoàn lại tạm `src/` về `4f234b9` và chạy `cargo test --test admin_m6`:

```
test r01_doi_trial_mac_dinh_thi_tai_khoan_moi_nhan_so_moi_con_tai_khoan_cu_khong_doi ... FAILED
test r01_dieu_chinh_tay_theo_nguoi_khong_ro_sang_tai_khoan_moi_va_trial_khong_the_am ... FAILED
test y04_suc_khoe_canh_bao_cau_hinh_nguy_hiem_khi_chay_duong_that ... FAILED
test y03_tu_choi_quyen_khong_an_han_muc_ghi_con_ghi_hop_le_van_bi_gioi_han ... FAILED
test y06_tu_go_minh_khoi_allowlist_bi_tu_choi_van_de_lai_dong_nhat_ky ... FAILED
test result: FAILED. 27 passed; 5 failed
```

Y-02, Y-01, hai test AD12.x và AD13.9 xanh cả trên mã cũ vì chúng chứng minh một tính chất đã đúng (đúng như review nói "mã có vẻ đúng, thiếu bằng chứng"). Tôi không tuyên bố chúng bắt được lỗi.

```
$ cargo clippy --workspace --all-targets
    Checking rlt-account-server v3.0.5 ...
    Finished `dev` profile [unoptimized + debuginfo] target(s)
0 dòng "warning"
```

## 6. Chưa làm hoặc còn hở

- **AC-AD13.3 phần "tệp bí mật không có quyền 600"** chưa có kiểm ở máy chủ nên chưa cảnh báo được. Mới có 2 trong 3 điều kiện.
- **Y-05 (giao diện chưa có mặt ghi) và việc app gửi `app_version`** để làm việc tồn, chưa nằm trong vòng này theo đề bài.
- **Test Y-02 chạy qua `AdminService::handle`, không qua socket**, và bait gồm 12 chuỗi cụ thể, không phải mọi bí mật có thể có.
- **Lệch hiển thị R40/R41** so với `cap_config` khi cấu hình đặt qua biến môi trường (mục 3).

Một câu hỏi cho chủ: trial theo từng người (ghi đè trước khi tài khoản có) có cần không? Nếu cần, phương án gọn nhất là một bảng "trial chờ theo email" tra cứu lúc tạo tài khoản; đó là thay đổi schema (V9) nên cần quyết định riêng. Nếu không cần, mặc định toàn hệ thống như hiện tại là đủ cho AC-AD14.1.

## 7. Bước tiếp theo (của chủ, không phải của tôi)

- Gửi reviewer vòng 2 sau báo cáo này.
- Sau khi reviewer PASS: chủ quyết định merge vào main, gắn tag và triển khai Mac mini.
- Xử lý quy tắc `ad.tapmenow.online -> 8788` (mục 4) trước khi triển khai.
