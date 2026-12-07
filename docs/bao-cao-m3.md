# Báo cáo M3: dashboard quản trị, các thao tác GHI

Nhánh `feat/admin-dashboard`, xây trên M2 (5e7773f). Người làm: Developer. Chưa merge vào main, chưa tag, chưa push, chưa deploy.
Kết luận đạt hay không là việc của reviewer; báo cáo này chỉ ghi kết quả đo thật.

## 1. Đã làm

Mười bảy route ghi mới (`server/src/admin/write.rs`), trên listener 8788, đường dẫn `/admin/api/v1/...`. Không route ghi nào được thêm vào API app (8787).

| Route | Thao tác | Quyền | Ghi chú |
|---|---|---|---|
| R14, R15 | Khóa, mở khóa tài khoản | `acct.lock` | Khóa hủy phiên và (mặc định) kết thúc lease đang chạy; mở khóa không khôi phục phiên |
| R16 | Thu hồi phiên một tài khoản, hoặc một thiết bị | `session.revoke_account` | |
| R17 | Thu hồi mọi phiên (chỉ owner) | `session.revoke_all` | Cụm từ `THU HỒI TẤT CẢ` |
| R18, R18b | Đặt, xóa hạn mức ghi đè | `quota.override` | Admin tối đa gấp đôi mặc định (Q-AD3=B), lỗi `quota_above_admin_limit` (403) |
| R21 | Ngắt lease | `lease.terminate` | `reason_code` abuse/cost/support/other; hộp xác nhận ở giao diện (ADR không đòi cụm từ gõ cho R21) |
| R32, R33 | Dừng toàn bộ mức 1, 2, 3 và mở lại | `service.pause_soft`, `service.pause_hard`, `service.resume` | Mức 3 cần cụm từ `NGẮT TẤT CẢ`; hạ mức thì `409 already_paused` |
| R34b, R35, R36 | Trần chi, đơn giá, ghi chú số dư (chỉ owner) | `budget.write` | `expected_version` và `version_conflict`; trần 0 hoặc dưới chi đã có cần cụm từ `CHẶN NGAY` |
| R51, R52 | Thêm, xóa email allowlist (chỉ owner) | `allowlist.write` | Chuẩn hóa chữ hoa thường, email trùng thì `noop`, owner không xóa email của chính mình |
| R54, R55 | Bật (owner, admin), tắt (chỉ owner) `blocked_v1` | `blocked.enable`, `blocked.disable` | Tắt cần cụm từ `TẮT BLOCKED_V1` và `soniox_consent_ref` |
| R71 | Xuất audit CSV | `view.audit` | Ghi đúng một dòng audit có `row_count`; chống công thức CSV |

Cơ chế chung:

- **`with_audit`**: mỗi thao tác đổi trạng thái và dòng audit nằm trong một giao dịch. Ghi audit lỗi thì cả thay đổi bị hủy (test ép trigger làm hỏng việc ghi audit).
- **CSRF, Origin, kiểm quyền theo vai, lý do bắt buộc** đi qua bộ định tuyến của M1; thiếu hoặc sai thì không đổi gì.
- **App thực thi các công tắc** (`server/src/switches.rs`, `caps.rs`, `lease.rs`, `service.rs`): mức dừng 1 chặn lease mới; mức 2 chặn thêm gia hạn; mức 3 ngắt mọi lease. `blocked_v1` hiệu lực khi biến môi trường, CSDL hoặc tệp cờ bất kỳ nguồn nào bật; không đọc được bảng thì coi như bật (fail closed). Đăng nhập tra thêm `app_allowlist`; `caps_for` đọc `quota_override` còn hạn trước. Tất cả có hiệu lực không cần khởi động lại.
- **Trần chi 100%**: lượt quét nền (M1) tự dừng mức 1 một lần, nguồn `budget_day` hoặc `budget_month`, người thực hiện `system`. Lease mới bị chặn (`service_paused`), phiên đang chạy không bị cắt. Admin không mở lại (`403 forbidden_role`, `detail: budget_pause_owner_only`); owner mở lại khi còn chạm trần thì `409 budget_cap_reached`, còn tệp cờ thì `flag_active`. Owner nâng trần rồi mới mở lại được.
- **`blocked_v1` không tự đổi**: chỉ hai route R54 (owner, admin bật) và R55 (chỉ owner tắt) đổi được; lượt quét nền và trần chi không đụng tới. Biến môi trường hoặc tệp cờ ép bật thì dashboard không tắt được (`blocked_by_environment`, 409).
- **Giao diện** (`server/admin-ui/live.js`, `core.js`): nút ghi gọi API thật, có hộp xác nhận với cụm từ gõ, mã lỗi dịch sang tiếng Việt, gửi CSRF. Thay cho thông báo "chỉ đọc" của M2.

## 2. Commit trên nhánh (từ đầu nhánh M2)

| Commit | Nội dung |
|---|---|
| 2d90b50 | App thực thi mức dừng, `blocked_v1` hiệu lực, allowlist trong DB và `quota_override` |
| acf74e0 | 17 route ghi qua `with_audit` |
| 7e8ca67 | Bộ test thao tác ghi: ma trận quyền, CSRF, cụm từ, audit hủy khi lỗi, gấp đôi, trần chi, đua điều kiện, AC-AD09.5 |
| c7aa861 | Giao diện gọi API ghi thật (CSRF, hộp xác nhận, mã lỗi tiếng Việt) |
| 8655a57 | Đưa clippy về 0 cảnh báo (hai `type` alias, bỏ `allow(dead_code)` trùng) và bỏ hai dòng thừa trong test |
| (commit kế tiếp) | Báo cáo này |

Danh sách file đổi, tính từ 5e7773f đến c7aa861 (19 file, +2319 -45), cộng 8655a57 (`write.rs`, `tests/admin_write.rs`):

```
server/admin-ui/core.js
server/admin-ui/live.js
server/src/admin/mod.rs
server/src/admin/perms.rs
server/src/admin/read.rs
server/src/admin/write.rs            (mới, ~980 dòng)
server/src/caps.rs
server/src/config.rs
server/src/lease.rs
server/src/lib.rs
server/src/service.rs
server/src/switches.rs               (mới)
server/tests/admin_dashboard.rs
server/tests/admin_read.rs
server/tests/admin_write.rs          (mới, ~980 dòng)
server/tests/common/mock_admin_google.rs
server/tests/common/mod.rs
server/tests/internal_test.rs
server/tests/lease.rs
docs/bao-cao-m3.md
```

## 3. Kết quả kiểm thử thật (máy dev, bản debug)

Chạy ở HEAD 8655a57 (lệnh chạy hai lần liên tiếp cho cùng kết quả).

`cargo test --workspace` (đầu ra đầy đủ: `/tmp/rlt-m3-test.txt`), thoát mã 0, tổng cộng dòng `test result` của 93 suite:

```
suites=93 passed=2075 failed=0 ignored=6
```

(M2: 2044 passed. Tăng 31: 28 test ghi mới ở `tests/admin_write.rs`, 3 test đơn vị mới trong `write.rs`. 6 test ignored có từ trước, không phải của M3.)

Các suite liên quan:

```
unittests src/lib.rs (account-server)  64 passed
tests/admin_write.rs                   28 passed   (mới ở M3)
tests/admin_read.rs                    19 passed
tests/admin_dashboard.rs               31 passed
tests/admin_migration.rs                5 passed
tests/lease.rs                         18 passed
tests/allowlist.rs                      3 passed
tests/internal_test.rs                 19 passed
```

`cargo clippy --workspace --all-targets`: thoát mã 0, **0 cảnh báo, 0 lỗi** (`/tmp/rlt-m3-clippy.txt`, dòng cuối `Finished dev profile`). Lần chạy đầu ở HEAD c7aa861 có 3 cảnh báo (hai `type_complexity` trong `write.rs`, một `duplicated_attributes` trong `tests/admin_write.rs`); đã sửa ở 8655a57.

28 test của `tests/admin_write.rs`, đều pass:

```
co_dung_17_route_ghi_cua_m3_va_chung_deu_la_route_ghi
ma_tran_quyen_ghi_3_vai_tren_17_route
thieu_csrf_hoac_origin_sai_bi_chan_va_khong_doi_gi
ly_do_bat_buoc_theo_adr_va_khong_doi_gi_khi_thieu
cum_tu_xac_nhan_theo_adr
khoa_tai_khoan_thu_hoi_phien_ket_thuc_lease_va_mo_khoa_khong_hoi_phuc_phien
khoa_tai_khoan_giu_lai_khi_chon_khong_thu_hoi_khong_ngat
thu_hoi_phien_theo_thiet_bi_va_theo_tai_khoan
audit_loi_thi_huy_ca_thay_doi_khong_con_dau_vet
loi_nghiep_vu_de_lai_dong_denied_hoac_error_va_khong_doi_du_lieu
han_muc_ghi_de_admin_toi_da_gap_doi_mac_dinh
ghi_de_han_muc_co_hieu_luc_o_phia_app_va_xoa_thi_het
ngat_lease_ket_thuc_o_server_va_ghi_ro_gioi_han_khong_cat_websocket_soniox
muc_dung_chan_lease_moi_o_muc_1_chan_them_gia_han_o_muc_2_va_ngat_het_o_muc_3
tep_co_khan_cap_van_dang_thi_khong_mo_lai_duoc_tu_dashboard
cham_tran_chi_chan_lease_moi_khong_cat_phien_dang_chay_chi_owner_mo_lai_va_blocked_v1_khong_doi
cham_tran_thang_dat_nguon_budget_month_va_tran_khong_cao_hon_chi_phai_go_cum_tu
tien_te_chi_di_qua_money_va_loi_dau_vao_bi_tu_choi
hai_yeu_cau_cung_expected_version_chi_mot_thang
them_allowlist_dong_thoi_cung_email_chi_mot_dong_va_mot_lan_ok
ngat_lease_dua_voi_app_ket_thuc_lease_chi_ket_thuc_mot_lan
allowlist_them_xoa_chuan_hoa_va_ap_vao_dang_nhap_that
allowlist_dau_tien_nap_danh_sach_cau_hinh_de_khong_khoa_het_nguoi_con_lai
blocked_v1_chi_doi_khi_nguoi_co_quyen_bam_va_luot_quet_khong_dung_den
bien_moi_truong_ep_blocked_v1_thi_dashboard_khong_tat_duoc
khong_co_duong_ma_nao_ngoai_hai_route_owner_admin_tu_doi_blocked_v1
xuat_audit_csv_tu_ghi_mot_dong_va_chong_cong_thuc
route_ghi_cua_admin_khong_lo_ra_cong_app_va_nguoc_lai
```

Đối chiếu điều kiện hoàn thành:

| Điều kiện | Nằm ở |
|---|---|
| Mọi thao tác ghi qua `with_audit`, audit hủy khi lỗi | `audit_loi_thi_huy_ca_thay_doi_khong_con_dau_vet` (ép trigger làm hỏng audit của `account.lock` và `service.pause` mức 3: tài khoản vẫn active, lease vẫn active, phiên không bị thu hồi, không còn dòng audit) |
| CSRF, vai, lý do, cụm từ | `ma_tran_quyen_ghi_3_vai_tren_17_route`, `thieu_csrf_hoac_origin_sai_...`, `ly_do_bat_buoc_...`, `cum_tu_xac_nhan_theo_adr` |
| Gấp đôi mặc định bị từ chối | `han_muc_ghi_de_admin_toi_da_gap_doi_mac_dinh`, và `loi_nghiep_vu_...` (403 `quota_above_admin_limit`, dòng audit `denied`, không ghi vào `quota_override`) |
| Trần chi 100% chặn lease mới, không cắt phiên chạy, chỉ owner mở lại | `cham_tran_chi_chan_lease_moi_khong_cat_phien_dang_chay_chi_owner_mo_lai_...` |
| `blocked_v1` không tự đổi | cùng test trên (giá trị trước và sau khớp), `blocked_v1_chi_doi_khi_nguoi_co_quyen_bam_...`, `khong_co_duong_ma_nao_ngoai_hai_route_...` |
| Đua điều kiện | `hai_yeu_cau_cung_expected_version_chi_mot_thang` (8 luồng, 1 thắng, 7 `409`, version tăng một lần), `them_allowlist_dong_thoi_...` (8 luồng, 1 `added`, 7 `noop`), `ngat_lease_dua_voi_app_...` (admin ngắt cùng lúc app kết thúc: lease `ended` một lần, tiền không tính hai lần) |
| AC-AD09.5 | `ngat_lease_ket_thuc_o_server_va_ghi_ro_gioi_han_khong_cat_websocket_soniox`; xem mục 4 |
| Admin tách khỏi API app | `route_ghi_cua_admin_khong_lo_ra_cong_app_va_nguoc_lai` (hai máy chủ thật) |
| Không dùng Soniox thật | Test chỉ dùng mock Google và đồng hồ giả; không có khóa Soniox nào được đọc hay gọi |

## 4. Giới hạn đã biết

- **AC-AD09.5 (ngắt lease không đảm bảo cắt WebSocket Soniox)**: ngắt lease chỉ kết thúc lease ở máy chủ của mình. Máy khách đã nhận khóa tạm thời của Soniox có thể giữ luồng đang mở cho tới khi khóa hết hạn (tối đa khoảng 61 phút sau lúc cấp). Phản hồi R21 và R32 mức 3 mang đúng câu ghi chú của ADR; dòng audit ghi `soniox_stream_cut: false`; test khẳng định cả hai. Giới hạn này chỉ chứng minh được ở mức máy chủ; việc luồng Soniox thật có tự đóng hay không **chưa đo** (cấm dùng Soniox thật trong M3).
- **Giao diện chưa kiểm bằng trình duyệt thật.** Các test là test Rust trên bộ xử lý thật và test tĩnh của tệp giao diện. Chưa chạy Playwright ở M3, chưa đăng nhập Google thật, chưa bấm nút trên 8788 thật. Hộp xác nhận và cụm từ trên màn hình cần chủ thử bằng mắt.
- **Cụm từ xác nhận hiển thị**: các cụm từ có dấu tiếng Việt (`THU HỒI TẤT CẢ`, `NGẮT TẤT CẢ`, `TẮT BLOCKED_V1`) so khớp đúng từng ký tự sau khi cắt khoảng trắng hai đầu; không so không dấu, không đổi hoa thường. Test khẳng định bản không dấu và bản thường bị từ chối. Người dùng gõ bằng bộ gõ khác (ký tự tổ hợp) có thể bị từ chối; chưa chuẩn hóa Unicode.
- **R21 không có cụm từ gõ** vì ADR (dòng R21) chỉ yêu cầu `reason_code` và lý do; xác nhận ở đây là hộp thoại giao diện. Nếu chủ muốn thêm cụm từ gõ cho ngắt lease thì phải sửa ADR trước.
- **Hạn mức hai nguồn đã hợp nhất ở phía đọc của app** (`quota_override` còn hạn thắng `cap_override` cũ), nhưng bảng cũ `cap_override` và API nội bộ cũ vẫn tồn tại; chưa gỡ. Việc dọn là đề xuất, chưa làm.
- **Chưa đo**: bản release, tải thật, Windows, Postgres, tailscale 8444 thật; các số `not_measured` của M2 vẫn như cũ.
- **Việc ngoài phạm vi M3** (không làm): R80 đến R88 và cảnh báo Zalo (M4); doanh thu, giá kịch bản (M5); nối hạn mức vào ứng dụng desktop (M6).

## 5. Việc chủ phải làm tay

1. Xem báo cáo này và nhánh `feat/admin-dashboard` (HEAD là commit chứa báo cáo), rồi quyết định merge hay giao Reviewer. Em không merge, không tag, không push.
2. Thử các thao tác ghi trên dashboard thật (cần P4, P5 của M1): khóa và mở khóa tài khoản thử, dừng mức 1, 2, mức 3 với cụm từ, tắt rồi bật `blocked_v1`, đổi trần chi. Kiểm cụm từ xác nhận hiển thị đúng và gõ được bằng bộ gõ của chủ.
3. Trước khi triển khai lên DB thật: sao lưu `account.sqlite3`. M3 không thêm migration mới (vẫn `user_version` 4 của M1).
4. Quyết định có cần cụm từ gõ cho ngắt lease (R21) hay giữ hộp thoại như ADR.
