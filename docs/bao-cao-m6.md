# Báo cáo M6: Phiên bản app, cờ tính năng, hạn mức theo người

Nhánh `feat/admin-dashboard`, gốc `5f6ebfd` (sau M5). Chưa merge main, chưa tag, chưa push. Không sửa crate client nào.
Commit M6: 02156a0 (R93, R91, R42, R19, R96), 9798b1d (app đọc cấu hình, 426, `lease_issue`, R90), 45da0d1 (nhật ký đăng nhập thất bại scope app), 76bcf7e (21 test), d7f700d (chỉnh clippy trong test), a4c7fac (sửa nghiệm thu: test trigger `expires_at`, Playwright 3 vai).

## 1. Điều quan trọng nhất

- **App chưa gửi `app_version`.** Phía server đã nhận `platform` và `app_version` ở thân `POST /v1/lease` và đếm thiết bị theo phiên bản, nhưng client chưa gửi nên số thật là "không biết" (`devices_by_version` rỗng hoặc null) cho tới khi có việc riêng sửa client. Chính sách 426 chỉ chặn khi app có gửi; thiếu thông tin thì không chặn.
- 426 `app_update_required` chỉ chặn **lease mới**; lease đang chạy và gia hạn không bị cắt (ADR 14.8). App cũ chưa gửi phiên bản không bao giờ bị chặn.
- **R91 cho cả Owner và Admin** (theo ADR và test cũ), khác câu "chỉ owner" trong đề bài. Xem mục 3. Cờ nguy hiểm `lease_issue` tắt cần cụm từ `TẮT CẤP LEASE`.
- Hạn mức R42 ghi vào `quota_default` và phản chiếu vào `cap_config` nên có hiệu lực ngay ở phía app. **(Đã sửa ở vòng 2, xem `bao-cao-m7.md`) `trial_seconds` ban đầu ghi được nhưng `create_account` chưa dùng; nay đã nối.**
- **Playwright 3 vai đã chạy** bằng `server/ui-test/smoke.mjs` (owner, admin, viewer, cộng một lượt chưa đăng nhập): **52 lần mở, 0 lần có vấn đề** (mục 6). Bản trước của báo cáo này nói sai là không có bộ Playwright. Đã sửa bộ này một lỗi cũ: đóng băng đồng hồ trình duyệt theo `now_utc` của dữ liệu xuất, vì khoá `/usage?from&to` phụ thuộc ngày hôm nay.
- **Test trigger `expires_at <= updated_at`** đã có (`M::trigger_chan_ghi_de_han_muc_co_expires_at_khong_sau_updated_at_ca_insert_lan_update`, mục 6).
- Bảng AC: 187 AC của US-AD01..25, **115 đã có test, 32 một phần, 40 chưa có test**. Phần lớn "chưa có test" là hành vi nằm ở giao diện tĩnh hoặc mốc [CHƯA ĐO].

## 2. Đã làm

### Phiên bản app (US-AD18, R90 đọc, R93 ghi)
- `PUT /admin/api/v1/app-versions/:platform` (R93), Owner. Khoá phiên bản dạng x.y.z, mỗi phần < 1000, so sánh theo số (`major*1000000+minor*1000+patch`), không so chuỗi: `1.10.0 > 1.9.0`.
- Ràng buộc `required_min <= recommended_min <= latest`; `download_url` phải là https; `expected_version` lệch thì 409 `version_conflict` kèm `current_version`.
- Nâng `required_min` (kể cả lần tạo đầu có `required_min` lớn hơn 0.0.0) cần `confirm_phrase` = `NÂNG BẢN TỐI THIỂU`, sai thì 400 `confirm_phrase_mismatch`. Hạ thì không cần.
- Audit `app_version.update` trong cùng giao dịch, có `before_json`/`after_json` và số thiết bị ước tính bị chặn.
- App đọc chính sách qua cổng hiện có: `GET /v1/app/config` (cần đăng nhập app), trả `service`, `update{state: unknown|required|recommended|ok,...}`, các cờ phạm vi app và `poll_seconds` = 900. Không mở cổng mới.
- `POST /v1/lease` nhận thêm `platform` và `app_version` (tuỳ chọn). Dưới `required_min` thì 426 cho lease **mới**. `GET /v1/app/config` cũng ghi nhận thiết bị.

### Cờ tính năng (US-AD19, R91 ghi, R92 đọc)
- `PUT /admin/api/v1/features/:key` (R91), Owner và Admin. Khoá phải nằm trong danh mục; bốn khoá lõi (`local_recording`, `byok`, `history_view`, `data_export`) trả 404, không tắt được.
- Cờ phạm vi app: `ask_ai_javis`, `drive_sync`, `meeting_detect`, `ai_summary`. Cờ máy chủ: `lease_issue`.
- Tắt `lease_issue` là mức nguy hiểm: cần cụm từ `TẮT CẤP LEASE`, chặn **lease mới** bằng 503 `feature_disabled`, không cắt lease đang chạy.
- Audit `feature.set` có trước/sau. Chưa có dòng trong bảng thì lấy mặc định theo danh mục; lỗi đọc không chặn app.

### Hạn mức theo người (US-AD14)
- R42 `PUT /config/quota-defaults`, Owner: `cap_day_seconds`, `cap_month_seconds`, `cap_warn_ratio`, `trial_seconds`. Kiểm số nguyên, `cap_day <= 86400`, `cap_day <= cap_month <= 2678400`, tỉ lệ trong (0,1) dạng chuỗi (test cũ cấm `f64` trong `src/admin/*.rs`). Có `expected_version`, audit `quota.default_update` có trước/sau.
- R19 `POST /accounts/:account_ref/usage-adjustments` (cộng/trừ giờ): luôn mang `account_id`, lý do >= 10 ký tự, `|delta| <= 2678400`, tài khoản đã xoá thì 409, chưa có chu kỳ thì 409 `no_quota_cycle`. Ghi sổ `usage_adjustment` nguồn `manual`. Admin: tổng các lần **cộng** trong một tháng UTC không quá 2 lần `cap_month_seconds` mặc định (144000 giây theo mặc định), vượt thì 403 `quota_above_admin_limit` kèm giới hạn và số xin; Owner không giới hạn; trừ giờ không bị giới hạn.
- Ghi đè theo người (đã có từ M3) đi qua `caps_for`: `quota_override` (chưa hết hạn) rồi `cap_override`, `cap_config`, config. Có test `expires_at` hết hạn đúng thời điểm thì quay về mặc định.
- `account_erase_children` vẫn chạy: xoá tài khoản thì sổ điều chỉnh tay chuyển thành ẩn danh (có test).
- Mã 0 chặn dùng: hạn mức 0 trả `remaining_seconds <= 0`.

### Sổ điều chỉnh và bí mật (R96)
- R96 `POST /secrets/:name/rotation-noted`, Owner: chỉ ghi `rotated_on` cho tên khoá trong danh sách và audit `secret.rotation_noted`; ngày tương lai bị từ chối. Dashboard không xoay khoá.

### Nhật ký đăng nhập thất bại (US-AD17)
- Đăng nhập app thất bại ghi `scope='app'`, gộp theo (nơi, mã lỗi, email) trong cùng phút. Email chỉ lưu khi id_token đã qua kiểm chữ ký; không lưu id_token, code, nonce hay khoá thô. Ghi lỗi thì không đổi kết quả đăng nhập (nỗ lực tốt nhất). Mã lỗi `nonce` bị giới hạn tần suất lưu IP; các mã còn lại ghi nguồn `unknown` vì `LoginReq` không có IP.

### Tách cổng
- 5 route ghi mới (R19, R42, R91, R93, R96) và R90 mở rộng (đọc). Chúng không có trên cổng app 8787; `GET /v1/app/config` không có trên cổng admin 8788. Test hai chiều qua socket thật trả 404.

## 3. Điểm lệch và quyết định do tôi chọn

1. **R91 là Owner+Admin**, đề bài ghi "chỉ owner". Ma trận ADR và test cũ (`ma_tran_quyen_ghi_3_vai_tren_17_route`, ma trận 27x3) ghi Owner+Admin cho `FeatureSet` nên tôi giữ. Nếu chủ muốn chỉ owner thì đổi một dòng ở `perms.rs` và đảo một assert.
2. Đề bài ghi "R41, R42" cho cờ; trong bảng route thật cờ là **R91 (ghi), R92 (đọc)**. R42 là hạn mức mặc định.
3. **Giới hạn Admin của R19:** hiểu là tổng các lần cộng dương trong tháng UTC không quá 2 lần hạn mức tháng mặc định (Q-AD3 = B). Trừ giờ thì không giới hạn.
4. **R42 phản chiếu vào `cap_config`** để có hiệu lực ngay ở phía app mà không sửa `caps_for`.
5. Mã lỗi/cụm từ: `confirm_phrase` (trường), `confirm_phrase_mismatch` (400), `NÂNG BẢN TỐI THIỂU`, `TẮT CẤP LEASE`, 503 `feature_disabled`, 426 `app_update_required`, 403 `quota_above_admin_limit`.
6. `GET /v1/app/config` trả `poll_seconds = 900` (ADR nói app lấy lúc mở và định kỳ; 900 là con số tôi chọn).
7. `app_version`/`platform` lấy từ thân `POST /v1/lease` và cũng ghi khi gọi `GET /v1/app/config`.
8. Tạo chính sách lần đầu mà `required_min > 0.0.0` được tính là "nâng" nên cần cụm từ.
9. `rotated_on` ở tương lai bị từ chối.
10. Nguồn đăng nhập thất bại ghi `unknown` (trừ đường nonce bị giới hạn tần suất có IP), vì `LoginReq` không mang IP và tôi không đổi chữ ký hàm công khai.
11. **Sửa một test cũ**: `tests/admin_read.rs` thêm 5 dòng (hằng `M6_ROUTES` và `|| M6_ROUTES.contains(&r.code)` trong `co_dung_25_route_doc_cua_m2`) vì test đó đếm cứng số route đọc; cùng cách M5 đã làm. Không xoá hay nới assert nào.

## 4. Việc chưa đo, chưa kiểm hoặc còn thiếu

- `[CHƯA ĐO]` **App chưa gửi `app_version`.** Chỉ kiểm phía máy chủ bằng yêu cầu giả. Cần một việc riêng sửa client (tôi không đụng crate client).
- `[CHƯA ĐO]` **Giao diện ghi của M6 chưa có.** Bộ Playwright `server/ui-test/smoke.mjs` chạy được và xanh, nhưng chỉ kiểm các màn **đọc** (17 màn x 3 vai, không NaN/undefined/null, viewer không thấy số doanh thu, chưa đăng nhập về màn đăng nhập) trên dữ liệu thật xuất từ handler Rust. Màn `phien-ban` và `tinh-nang` mới đọc `/app-versions` và `/features`, **chưa có nút ghi R93/R91**, nên thao tác ghi chỉ được kiểm qua test Rust. `test/e2e` ở gốc là bộ của app desktop, không liên quan admin.
- `[CHƯA ĐO]` Thử tay giao diện trên tailnet với tài khoản Google thật: chưa làm.
- `[CHƯA ĐO]` Độ trễ hiệu lực 15 phút của cờ phạm vi app khi app thật hỏi cấu hình: chưa đo bằng app thật.
- `trial_seconds`: lúc viết báo cáo này chưa nối; đã nối ở vòng 2 (M7, R-01).
- Nhiều AC ở giao diện tĩnh (nhãn, biểu tượng, banner, nét đứt, múi giờ) chưa có test tự động: xem cột "Chưa có test" ở mục 6.
- Bảng AC ở mục 6 do tôi **ánh xạ theo tên và mục đích test**, không đọc lại từng assert của test cũ. Test cũ gần như không ghi mã AC. Nếu chủ nghi ngờ dòng nào thì nên kiểm lại dòng đó.
- Lease đang chạy bị ngắt: không cắt WebSocket Soniox (khoá tạm tự hết hạn), đúng như ADR.

## 5. Còn lại cho chủ

1. Duyệt báo cáo M6 và bảng AC.
2. Chốt R91 là Owner+Admin hay chỉ Owner (mục 3, điểm 1).
3. Merge `feat/admin-dashboard` vào main và gắn tag (tôi không làm).
4. Mở việc riêng để **app gửi `app_version` và `platform`**, và (nếu cần) nối `trial_seconds` vào `create_account`.
5. Mở việc riêng cho giao diện ghi M6 (nút R93, R91, R42, R19) và mở rộng bộ Playwright cho thao tác ghi.
6. Thử tay trên tailnet với tài khoản Google thật.

## 6. Kết quả chạy thật

Lệnh: `cargo test --workspace` (gốc workspace `rlt-admin-dashboard`).

- Toàn workspace (chạy lại sau lượt sửa): **2161 passed, 0 failed, 6 ignored** (M5 là 2137; thêm 24: 22 ở `admin_m6.rs` và 2 unit test ở `config_api.rs`). Output: `/tmp/rlt-ui/cargo-test-m6b.txt`.
- `cargo test -p rlt-account-server --test admin_m6`: **22 passed, 0 failed**.
- `cargo clippy --workspace --all-targets`: exit 0, 0 dòng `warning`/`error` (`/tmp/rlt-ui/clippy-m6b.txt`).
- Crate `rlt-account-server` (trích từ kết quả thật):

```
unit tests (src/lib.rs)          75 passed
tests/account.rs                 18 passed
tests/admin_alerts.rs            33 passed
tests/admin_analytics.rs         18 passed
tests/admin_dashboard.rs         31 passed
tests/admin_m6.rs                22 passed   (mới, M6)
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

- `cargo clippy --workspace --all-targets`: không cảnh báo (kết thúc `Finished dev profile`). Một hàm trợ giúp test có nhiều tham số được gắn `#[allow(clippy::too_many_arguments)]` (d7f700d).
- Chỉ sửa file trong `server/` (`git diff 5f6ebfd --stat`: 12 file, +1539, -16). Crate client không đổi.

### Playwright 3 vai (đã chạy)

Lệnh (từ `server/`):

```
RLT_UI_FIXTURE_DIR=/tmp/rlt-ui cargo test --test admin_read xuat_du_lieu_that_cho_kiem_giao_dien   # 1 passed
PLAYWRIGHT_DIR=/Volumes/Node/rlt-qt-client node ui-test/smoke.mjs /tmp/rlt-ui                      # Playwright 1.65.1, chromium
```

Kết quả: `Tong: 52 lan mo, 0 lan co van de` (17 màn x owner, admin, viewer = 51, cộng 1 lượt chưa đăng nhập về `#/dang-nhap`), exit 0. Output nguyên văn: `/tmp/rlt-ui/playwright-m6.txt`; ảnh: `/tmp/rlt-ui/shots/`.
Lần chạy đầu (trước khi sửa) ra 51/52 lần có vấn đề, đều là `404 /admin/api/v1/usage?by=day&from=2026-11-04&to=2026-12-08`: dữ liệu xuất đóng băng ở 2026-12-07 còn trình duyệt dùng ngày thật 2026-12-08. Sửa trong `smoke.mjs` bằng `ctx.clock.setFixedTime(fx.now_utc)`, không đụng giao diện hay test Rust.

### Test trigger `expires_at`

`M::trigger_chan_ghi_de_han_muc_co_expires_at_khong_sau_updated_at_ca_insert_lan_update`: INSERT với `expires_at = updated_at` và `expires_at < updated_at` bị chặn (`expires_at phai sau updated_at`), không lọt dòng nào; `updated_at + 1` và `NULL` hợp lệ; UPDATE lùi `expires_at` về `<= updated_at` (3 cách) bị chặn và dòng cũ không đổi.

### Về mã lỗi 2x + 1 giây
Đề bài ghi `forbidden_role`; ADR (AC-AD14.6) và code dùng **HTTP 403 `quota_above_admin_limit`** kèm `limit` và `requested`. Test `W::han_muc_ghi_de_admin_toi_da_gap_doi_mac_dinh` và `M::r19_admin_toi_da_gap_doi_han_muc_thang_trong_mot_thang_owner_khong_gioi_han` kiểm đúng 2x được, 2x + 1 bị 403, owner vượt được, `0` chặn dùng. `forbidden_role` là mã của lỗi sai vai, một việc khác. Tôi giữ mã của ADR.

### Bảng phủ AC theo US

Ký hiệu test: `W` = `admin_write.rs`, `R` = `admin_read.rs`, `D` = `admin_dashboard.rs`, `A` = `admin_alerts.rs`, `N` = `admin_analytics.rs`, `M` = `admin_m6.rs`, `G` = `admin_migration.rs`, `U` = unit test trong `src/admin/delta.rs`. Cột trạng thái: "Đã có test", "Một phần" (có test cho một phần, ghi chú nói phần còn thiếu), "Chưa có test".

| US | Số AC | Đã có | Một phần | Chưa có |
|---|---|---|---|---|
| US-AD01 | 10 | 8 | 2 | 0 |
| US-AD02 | 5 | 5 | 0 | 0 |
| US-AD03 | 7 | 5 | 1 | 1 |
| US-AD04 | 7 | 7 | 0 | 0 |
| US-AD05 | 7 | 4 | 2 | 1 |
| US-AD06 | 7 | 4 | 2 | 1 |
| US-AD07 | 7 | 5 | 0 | 2 |
| US-AD08 | 5 | 3 | 1 | 1 |
| US-AD09 | 9 | 6 | 3 | 0 |
| US-AD10 | 7 | 3 | 1 | 3 |
| US-AD11 | 7 | 4 | 0 | 3 |
| US-AD12 | 11 | 6 | 2 | 3 |
| US-AD13 | 9 | 1 | 3 | 5 |
| US-AD14 | 8 | 6 | 1 | 1 |
| US-AD15 | 11 | 8 | 2 | 1 |
| US-AD16 | 7 | 4 | 1 | 2 |
| US-AD17 | 6 | 4 | 2 | 0 |
| US-AD18 | 6 | 4 | 2 | 0 |
| US-AD19 | 6 | 5 | 1 | 0 |
| US-AD20 | 7 | 3 | 1 | 3 |
| US-AD21 | 9 | 2 | 3 | 4 |
| US-AD22 | 8 | 4 | 0 | 4 |
| US-AD23 | 7 | 4 | 0 | 3 |
| US-AD24 | 8 | 5 | 1 | 2 |
| US-AD25 | 6 | 5 | 1 | 0 |

Tổng: **187 AC, 115 đã có test, 32 một phần, 40 chưa có test.**

### Bảng chi tiết từng AC

| AC | Nội dung (rút gọn) | Trạng thái | Test | Ghi chú |
|---|---|---|---|---|
| AC-AD01.1 | Given email Google đã xác minh nằm trong danh sách quản trị, When đăng nhập, Then vào dash... | Đã có test | `D::dang_nhap_google_code_pkce_ok_va_me_dung`<br>`D::dang_nhap_day_du_qua_socket_va_cookie_dung_co` | mốc 3 giây chưa đo |
| AC-AD01.2 | Given email không có trong danh sách quản trị (kể cả email có trong allowlist của app), Th... | Đã có test | `D::dang_nhap_email_khong_trong_danh_sach_bi_403_va_ghi_that_bai` |  |
| AC-AD01.3 | Given id_token sai chữ ký, hết hạn, nonce dùng lại hoặc email_verified = sai, Then 401, kh... | Đã có test | `D::dang_nhap_id_token_sai_aud_nonce_email_chua_xac_minh`<br>`D::dang_nhap_state_sai_va_dung_lai_bi_tu_choi` |  |
| AC-AD01.4 | Given danh sách quản trị thiếu, không đọc được, rỗng hoặc có vai không hợp lệ, Then API qu... | Một phần | `D::tep_danh_sach_hong_thi_moi_route_503` | chưa có test riêng cho "API app vẫn chạy" khi file hỏng |
| AC-AD01.5 | Given phiên quản trị, When 30 phút không có yêu cầu hoặc qua 8 giờ kể từ lúc đăng nhập, Th... | Đã có test | `D::phien_het_han_tuyet_doi_va_khong_hoat_dong`<br>`D::dang_xuat_thu_hoi_phien_va_ghi_audit` |  |
| AC-AD01.6 | Given đổi vai hoặc xóa email trong file danh sách quản trị, Then có hiệu lực <= 60 giây kể... | Đã có test | `D::nguoi_bi_go_khoi_danh_sach_bi_tu_choi_o_lan_goi_ke_tiep`<br>`D::vai_doi_trong_tep_co_hieu_luc_ngay_o_lan_goi_ke_tiep` |  |
| AC-AD01.7 | Given token phiên của app, When gọi API quản trị, Then 401; Given token phiên quản trị, Wh... | Đã có test | `D::authorization_bearer_cua_app_bi_bo_qua`<br>`W::route_ghi_cua_admin_khong_lo_ra_cong_app_va_nguoc_lai`<br>`R::cong_app_tra_404_cho_admin_va_nguoc_lai` |  |
| AC-AD01.8 | Given 5 lần đăng nhập quản trị thất bại cho cùng một email trong 10 phút, Then lần thứ 6 t... | Đã có test | `D::khoa_tam_theo_email_sau_5_lan_khong_theo_ip` |  |
| AC-AD01.9 | Given kết nối tới cổng dashboard từ thiết bị ngoài tailnet, Then không kết nối được (hết t... | Một phần | `D::cong_dashboard_chi_nhan_loopback`<br>`D::cong_tach_biet_8787_khong_phuc_vu_admin_va_8788_khong_phuc_vu_app` | chỉ kiểm loopback và tách cổng; chưa thử từ máy ngoài tailnet |
| AC-AD01.10 | Given yêu cầu ghi tới API quản trị thiếu hoặc sai mã chống CSRF, hoặc từ nguồn lạ, Then bị... | Đã có test | `D::csrf_va_origin`<br>`D::ma_csrf_cua_phien_khac_khong_dung_duoc`<br>`W::thieu_csrf_hoac_origin_sai_bi_chan_va_khong_doi_gi` |  |
| AC-AD02.1 | Given ma trận mục 5, Then mỗi cặp (vai, thao tác ghi) đều có test tự động; vai không đủ qu... | Đã có test | `W::ma_tran_quyen_ghi_3_vai_tren_17_route`<br>`M::ma_tran_quyen_m6_viewer_khong_ghi_gi_admin_khong_dung_vao_phien_ban_han_muc_mac_dinh_va_khoa`<br>`A::ma_tran_quyen_canh_bao_owner_cau_hinh_owner_va_admin_tam_hoan_va_gui_thu_viewer_chi_doc` |  |
| AC-AD02.2 | Given vai viewer, Then mọi phương thức ghi (POST, PUT, PATCH, DELETE) tới API quản trị đều... | Đã có test | `D::ma_tran_quyen_27_x_3_sinh_tu_cung_bang_voi_route`<br>`W::ma_tran_quyen_ghi_3_vai_tren_17_route`<br>`M::ma_tran_quyen_m6_viewer_khong_ghi_gi_admin_khong_dung_vao_phien_ban_han_muc_mac_dinh_va_khoa` |  |
| AC-AD02.3 | Given nút ẩn hoặc xám ở giao diện theo vai, When gọi thẳng API bằng phiên không đủ quyền, ... | Đã có test | `W::ma_tran_quyen_ghi_3_vai_tren_17_route`<br>`M::ma_tran_quyen_m6_viewer_khong_ghi_gi_admin_khong_dung_vao_phien_ban_han_muc_mac_dinh_va_khoa` | test gọi thẳng API, không qua giao diện |
| AC-AD02.4 | Given thao tác có điều kiện ở ma trận (dòng 10 và 12), Then điều kiện được kiểm ở server (... | Đã có test | `W::cham_tran_chi_chan_lease_moi_khong_cat_phien_dang_chay_chi_owner_mo_lai_va_blocked_v1_khong_doi`<br>`W::han_muc_ghi_de_admin_toi_da_gap_doi_mac_dinh`<br>`M::r19_admin_toi_da_gap_doi_han_muc_thang_trong_mot_thang_owner_khong_gioi_han` |  |
| AC-AD02.5 | Given route quản trị mới chưa khai báo quyền, Then mặc định chỉ owner; test build thất bại... | Đã có test | `D::route_khong_co_quyen_thi_server_khong_khoi_dong`<br>`M::nam_route_m6_co_trong_bang_va_la_route_ghi` |  |
| AC-AD03.1 | Given một thao tác ghi (thành công, bị từ chối hay lỗi), Then đúng một dòng audit được ghi... | Đã có test | `W::audit_loi_thi_huy_ca_thay_doi_khong_con_dau_vet`<br>`D::route_ghi_thieu_audit_thi_server_khong_khoi_dong`<br>`M::r93_audit_cung_giao_dich_co_truoc_sau_va_so_thiet_bi_bi_chan_uoc_tinh` |  |
| AC-AD03.2 | Mỗi dòng có: thời điểm (UTC), email và vai người làm, mã hành động (phụ lục A), đối tượng ... | Đã có test | `W::loi_nghiep_vu_de_lai_dong_denied_hoac_error_va_khong_doi_du_lieu`<br>`R::hop_dong_json_nhat_ky_va_dang_nhap_that_bai` |  |
| AC-AD03.3 | Given dữ liệu chứa secret giả (pepper, token, khóa giả đặt làm mồi), When chạy toàn bộ bộ ... | Một phần | `R::khong_ro_ri_khoa_bi_mat_google_sub_hay_token`<br>`A::khong_luu_noi_dung_tin_va_khong_co_khoa_hay_dia_chi_ro_trong_nhat_ky_hang_doi_su_co`<br>`M::dang_nhap_app_that_bai_ghi_scope_app_gop_theo_phut_va_khong_ro_ri_gi_nhay_cam` | chưa có một test quét chuỗi mồi trên toàn bộ bảng audit sau cả bộ thao tác |
| AC-AD03.4 | Given API quản trị, Then không có route sửa hoặc xóa dòng audit; rà mã: không có đường nào... | Đã có test | `G::audit_chi_them_va_ma_la_bi_tu_choi` | chặn UPDATE/DELETE ở mức CSDL; chưa có test rà mã tĩnh |
| AC-AD03.5 | Given thao tác đọc nhạy cảm: mở chi tiết một tài khoản (AC-AD04.4) và xuất dữ liệu, Then g... | Đã có test | `R::ba_lan_mo_chi_tiet_chi_ghi_mot_dong_nhat_ky`<br>`W::xuat_audit_csv_tu_ghi_mot_dong_va_chong_cong_thuc` |  |
| AC-AD03.6 | Dòng audit giữ tối thiểu 12 tháng; không tự xóa dòng nào dưới hạn đó. Dung lượng ước tính ... | Chưa có test | - | giữ 12 tháng chưa có test; dung lượng [CHƯA ĐO] |
| AC-AD03.7 | Đăng nhập và đăng xuất quản trị thành công cũng ghi audit (admin.login, admin.logout). | Đã có test | `D::dang_nhap_tao_dong_nhat_ky_va_chi_co_dung_mot_phien_hoat_dong_moi_lan`<br>`D::dang_xuat_thu_hoi_phien_va_ghi_audit` |  |
| AC-AD04.1 | Danh sách có cột: mã mờ, email, gói, trạng thái (hoạt động, khóa, đã xóa), ngày tạo, lần t... | Đã có test | `R::hop_dong_json_danh_sach_tai_khoan_r11` |  |
| AC-AD04.2 | Tìm theo một phần email (không phân biệt hoa thường) hoặc mã mờ; lọc theo trạng thái; sắp ... | Đã có test | `R::phan_trang_gioi_han_va_trang_qua_tong`<br>`R::tim_kiem_an_toan_ky_tu_dieu_khien_va_chen_sql` |  |
| AC-AD04.3 | Danh sách 1.000 tài khoản giả tải <= 2 giây [CHƯA ĐO] (quy mô thực tế hiện chỉ vài chục). | Đã có test | `R::hieu_nang_1000_tai_khoan_danh_sach_va_tong_quan` | đo trên máy dev, chưa trên Mac mini |
| AC-AD04.4 | Chi tiết một tài khoản: thiết bị (tên, lần cuối thấy, đã thu hồi hay chưa), số phiên đang ... | Đã có test | `R::hop_dong_json_chi_tiet_tai_khoan_r12_va_da_xoa`<br>`R::hop_dong_json_lease_r20_va_phien_r13` |  |
| AC-AD04.5 | Given SEC-05, Then danh sách và chi tiết không chứa token phiên, băm token, google_sub, bă... | Đã có test | `R::khong_ro_ri_khoa_bi_mat_google_sub_hay_token` |  |
| AC-AD04.6 | Given tài khoản đã xóa (POST /v1/account/delete), Then chỉ hiện mã mờ và trạng thái "đã xó... | Đã có test | `R::hop_dong_json_chi_tiet_tai_khoan_r12_va_da_xoa` |  |
| AC-AD04.7 | Cả ba vai xem được danh sách và chi tiết. | Đã có test | `R::ma_tran_quyen_3_vai_tren_tung_route_doc` |  |
| AC-AD05.1 | Given allowlist, Then hiện danh sách email (đã chuẩn hóa như mã hiện có, kể cả quy tắc Gma... | Đã có test | `W::allowlist_them_xoa_chuan_hoa_va_ap_vao_dang_nhap_that` |  |
| AC-AD05.2 | Given owner thêm email hợp lệ, Then đăng nhập app bằng email đó được chấp nhận trong <= 60... | Đã có test | `W::allowlist_them_xoa_chuan_hoa_va_ap_vao_dang_nhap_that`<br>`W::them_allowlist_dong_thoi_cung_email_chi_mot_dong_va_mot_lan_ok` |  |
| AC-AD05.3 | Given owner xóa email, Then hộp xác nhận hiện tùy chọn "đồng thời thu hồi phiên và ngắt le... | Một phần | `W::allowlist_them_xoa_chuan_hoa_va_ap_vao_dang_nhap_that` | tuỳ chọn thu hồi kèm khi xoá chưa có test riêng |
| AC-AD05.4 | Given thao tác sẽ làm allowlist rỗng, Then bị từ chối. Danh sách rỗng không bao giờ được h... | Một phần | `W::allowlist_dau_tien_nap_danh_sach_cau_hinh_de_khong_khoa_het_nguoi_con_lai` | chưa có test xoá email cuối cùng bị từ chối |
| AC-AD05.5 | Given kho lưu danh sách đọc lỗi tại thời điểm đăng nhập, Then từ chối đăng nhập (fail clos... | Chưa có test | - | fail closed khi kho allowlist lỗi + cảnh báo Khẩn chưa có test |
| AC-AD05.6 | Given admin hoặc viewer thử sửa, Then 403 (ma trận dòng 14). Cả ba vai xem được. | Đã có test | `W::ma_tran_quyen_ghi_3_vai_tren_17_route` |  |
| AC-AD05.7 | Mỗi thay đổi ghi audit gồm email và hành động (allowlist.add, allowlist.remove). | Đã có test | `W::allowlist_them_xoa_chuan_hoa_va_ap_vao_dang_nhap_that` |  |
| AC-AD06.1 | Given màn hình blocked_v1, Then hiện trạng thái hiện hành, backend (simulated hay real), v... | Một phần | `R::hop_dong_json_cau_hinh_va_the_con_lai` | chưa kiểm câu chữ "cờ chưa có hiệu lực" khi backend simulated |
| AC-AD06.2 | Given owner hoặc admin bật cờ (chặn), Then hiệu lực <= 60 giây, ghi audit, không cần lý do... | Đã có test | `W::blocked_v1_chi_doi_khi_nguoi_co_quyen_bam_va_luot_quet_khong_dung_den` |  |
| AC-AD06.3 | Given owner muốn tắt cờ, Then phải: gõ cụm từ xác nhận, nhập lý do, nhập mã tham chiếu văn... | Đã có test | `W::cum_tu_xac_nhan_theo_adr`<br>`W::blocked_v1_chi_doi_khi_nguoi_co_quyen_bam_va_luot_quet_khong_dung_den` |  |
| AC-AD06.4 | Given cờ tắt khi backend là real, Then phát cảnh báo Khẩn ngay (GĐ2 gửi tới chủ) và hiển t... | Một phần | `A::r19_khong_the_tat_ha_muc_hay_tam_hoan_ca_o_api_lan_o_csdl_va_bat_khi_blocked_v1_tat` | luật cảnh báo có test; banner mọi màn hình chưa có test |
| AC-AD06.5 | Given biến môi trường RLT_ACCOUNT_BLOCKED_V1 = bật lúc khởi động, Then dashboard không thể... | Đã có test | `W::bien_moi_truong_ep_blocked_v1_thi_dashboard_khong_tat_duoc`<br>`W::tep_co_khan_cap_van_dang_thi_khong_mo_lai_duoc_tu_dashboard` |  |
| AC-AD06.6 | Given không đọc được trạng thái cờ, Then coi là BẬT (chặn). | Chưa có test | - | lỗi đọc cờ coi như BẬT chưa có test |
| AC-AD06.7 | Cờ này không bao giờ do hệ thống tự đổi (kể cả công tắc chạm trần chi). | Đã có test | `W::khong_co_duong_ma_nao_ngoai_hai_route_owner_admin_tu_doi_blocked_v1`<br>`W::cham_tran_chi_chan_lease_moi_khong_cat_phien_dang_chay_chi_owner_mo_lai_va_blocked_v1_khong_doi` |  |
| AC-AD07.1 | Given khóa tài khoản kèm lý do (bắt buộc, từ 5 ký tự), Then trong <= 60 giây (AC-B16.3): /... | Đã có test | `W::khoa_tai_khoan_thu_hoi_phien_ket_thuc_lease_va_mo_khoa_khong_hoi_phuc_phien`<br>`W::ly_do_bat_buoc_theo_adr_va_khong_doi_gi_khi_thieu` |  |
| AC-AD07.2 | Given hộp khóa có hai tùy chọn "thu hồi phiên" và "ngắt lease đang chạy", mặc định bật cả ... | Đã có test | `W::khoa_tai_khoan_giu_lai_khi_chon_khong_thu_hoi_khong_ngat` |  |
| AC-AD07.3 | Given mở khóa (lý do bắt buộc), Then lease mới cấp được trong <= 60 giây; phiên đã thu hồi... | Đã có test | `W::khoa_tai_khoan_thu_hoi_phien_ket_thuc_lease_va_mo_khoa_khong_hoi_phuc_phien` |  |
| AC-AD07.4 | Given khóa hoặc mở một tài khoản đã ở trạng thái đó, Then kết quả noop, không đổi dữ liệu,... | Đã có test | `W::khoa_tai_khoan_thu_hoi_phien_ket_thuc_lease_va_mo_khoa_khong_hoi_phuc_phien` | noop khoá lần hai + audit noop |
| AC-AD07.5 | Khóa tài khoản app không ảnh hưởng đăng nhập dashboard của cùng email (hai danh sách riêng... | Chưa có test | - | khoá tài khoản app không đụng đăng nhập dashboard cùng email: chưa có test riêng |
| AC-AD07.6 | viewer thử khóa → 403. | Đã có test | `W::ma_tran_quyen_ghi_3_vai_tren_17_route` |  |
| AC-AD07.7 | Cơ chế khóa phải hoạt động ở cả đường mô phỏng lẫn đường thật [CẦN XÁC MINH] mã hiện tại (... | Chưa có test | - | chỉ kiểm đường mô phỏng; đường backend real chưa có test [CHƯA ĐO] |
| AC-AD08.1 | Given thu hồi phiên của một thiết bị hoặc mọi thiết bị của một tài khoản, Then yêu cầu kế ... | Đã có test | `W::thu_hoi_phien_theo_thiet_bi_va_theo_tai_khoan` | mốc 5 giây chưa đo |
| AC-AD08.2 | Given tài khoản đang có lease chạy, Then hộp xác nhận ghi: "Thu hồi phiên không dừng lease... | Chưa có test | - | câu chữ hộp xác nhận ở giao diện: chưa có test |
| AC-AD08.3 | owner thu hồi mọi phiên của mọi người: gõ cụm từ, nhập lý do; hiệu lực <= 60 giây; không đ... | Đã có test | `W::cum_tu_xac_nhan_theo_adr`<br>`W::ma_tran_quyen_ghi_3_vai_tren_17_route` |  |
| AC-AD08.4 | Thu hồi phiên không xóa tài khoản, không làm mất hạn mức đã dùng, không đổi số thiết bị tố... | Một phần | `W::thu_hoi_phien_theo_thiet_bi_va_theo_tai_khoan` | chưa kiểm hạn mức đã dùng giữ nguyên sau thu hồi |
| AC-AD08.5 | Ghi audit mã hành động session.revoke_device, session.revoke_account hoặc session.revoke_a... | Đã có test | `W::thu_hoi_phien_theo_thiet_bi_va_theo_tai_khoan` |  |
| AC-AD09.1 | Danh sách lease đang chạy có: mã lease, tài khoản (mã mờ và email), thiết bị, bắt đầu, thờ... | Đã có test | `R::hop_dong_json_lease_r20_va_phien_r13` |  |
| AC-AD09.2 | Hiện bộ đếm "luồng đồng thời X/10" kèm chữ và biểu tượng (không chỉ màu) khi X >= 8; hiện ... | Một phần | `R::hop_dong_json_tong_quan_r10` | đếm capacity_full_24h trả null (chưa có nguồn); biểu tượng/chữ ở giao diện chưa test |
| AC-AD09.3 | Given ngắt khẩn cấp một lease kèm lý do (chọn từ danh sách và ghi chú tự do), Then trong <... | Đã có test | `W::ngat_lease_ket_thuc_o_server_va_ghi_ro_gioi_han_khong_cat_websocket_soniox` |  |
| AC-AD09.4 | Given app còn đang chạy lease đó, When gửi nhịp tim kế tiếp, Then nhận lease_ended (hoặc r... | Một phần | `W::ngat_lease_dua_voi_app_ket_thuc_lease_chi_ket_thuc_mot_lan` | phía server; hành vi dừng gọn của app chưa có test (client) |
| AC-AD09.5 | Giới hạn phải ghi trên hộp xác nhận: ngắt lease dừng việc tính và cấp ở server, không đảm ... | Đã có test | `W::ngat_lease_ket_thuc_o_server_va_ghi_ro_gioi_han_khong_cat_websocket_soniox` |  |
| AC-AD09.6 | Given lease đã bị ngắt, When app gọi /renew, Then bị từ chối lease_ended; When tài khoản x... | Một phần | `W::ngat_lease_ket_thuc_o_server_va_ghi_ro_gioi_han_khong_cat_websocket_soniox` | chưa kiểm riêng cấp lease mới sau khi ngắt |
| AC-AD09.7 | Ngắt lease đã kết thúc → noop, vẫn ghi audit. | Đã có test | `W::ngat_lease_ket_thuc_o_server_va_ghi_ro_gioi_han_khong_cat_websocket_soniox` | noop lần hai |
| AC-AD09.8 | viewer xem được danh sách, thử ngắt → 403. Audit mã lease.terminate. | Đã có test | `W::ma_tran_quyen_ghi_3_vai_tren_17_route`<br>`R::ma_tran_quyen_3_vai_tren_tung_route_doc` |  |
| AC-AD09.9 | Danh sách không chứa nội dung họp, không chứa khóa tạm, không chứa tiền tố khóa. | Đã có test | `R::khong_ro_ri_khoa_bi_mat_google_sub_hay_token` |  |
| AC-AD10.1 | Hiển thị phút (và giờ) dùng: theo ngày (30 ngày gần nhất, UTC), theo tháng (12 tháng, UTC)... | Đã có test | `R::su_dung_r22_ba_cach_nhom_cung_tong` | một phần bị ad-v2 thay thế |
| AC-AD10.2 | Nguồn số liệu là tổng reported_seconds của lease cộng usage_adjustment; khi reported_secon... | Đã có test | `M::r19_cong_tru_gio_luon_mang_account_id_ly_do_bat_buoc_va_doi_tong_gio_cua_ky` | đã bị ad-v2 thay thế một phần; điều chỉnh tay cộng vào tổng giờ của kỳ ở M6 |
| AC-AD10.3 | Mốc ngày và tháng là UTC (A-QT8). Dashboard ghi rõ múi giờ đang hiển thị và thời điểm đặt ... | Chưa có test | - | nhãn múi giờ ở giao diện: chưa có test |
| AC-AD10.4 | Số liệu kỳ hiện tại chậm hơn thực tế <= 60 giây (theo nhịp tim 60 giây). | Chưa có test | - | độ trễ 60 giây [CHƯA ĐO] |
| AC-AD10.5 | Mỗi người hiển thị tỉ lệ đã dùng so với hạn mức ngày, tháng, dùng thử; khi F9 chưa có hiện... | Chưa có test | - | tỉ lệ đã dùng/"chưa có hạn mức": chưa có test |
| AC-AD10.6 | Cả ba vai xem được. | Đã có test | `R::ma_tran_quyen_3_vai_tren_tung_route_doc` |  |
| AC-AD10.7 | Khi backend là simulated, mọi con số phút và tiền có nhãn "MÔ PHỎNG" nổi rõ (chữ, không ch... | Một phần | `R::hop_dong_json_tong_quan_r10`<br>`N::doanh_thu_thang_chi_la_uoc_tinh_co_nhan_khong_co_doanh_thu_thuc_va_chi_phi_khop_bang_tong_hop` | cờ simulated có test; huy hiệu chữ trên giao diện chưa test |
| AC-AD11.1 | Tiền ước tính = giây/3600 × đơn giá, tính lúc xem từ số giây (không lưu tiền cố định). Hai... | Đã có test | `R::chi_phi_r23_khop_cong_thuc_tinh_tay`<br>`R::hop_dong_json_cau_hinh_va_the_con_lai` |  |
| AC-AD11.2 | Mọi số tiền có nhãn "ước tính, không phải hóa đơn", ghi giả định "giây gồm cả khoảng im lặ... | Chưa có test | - | nhãn "ước tính, không phải hóa đơn": chưa có test |
| AC-AD11.3 | Hiển thị theo ngày, tháng, người, và tổng tháng so với ngân sách tháng (US-AD12). | Đã có test | `R::chi_phi_r23_khop_cong_thuc_tinh_tay` |  |
| AC-AD11.4 | owner đổi đơn giá; áp dụng ngay cho hiển thị (vì tiền tính lúc xem); ghi audit giá trị cũ ... | Đã có test | `W::tien_te_chi_di_qua_money_va_loi_dau_vao_bi_tu_choi` | đơn giá <= 0 bị từ chối, đổi giá ghi audit |
| AC-AD11.5 | Dòng "Chi thật theo Soniox" hiện "chưa có dữ liệu" cho tới khi có đối soát F17; không điền... | Chưa có test | - | dòng "Chi thật theo Soniox": chưa có test |
| AC-AD11.6 | owner nhập tay "số dư Soniox hiện tại" kèm ngày; dashboard hiện "ước tính còn lại = số nhậ... | Chưa có test | - | mục NÊN, chưa làm |
| AC-AD11.7 | Cả ba vai xem được tiền ước tính. | Đã có test | `R::ma_tran_quyen_3_vai_tren_tung_route_doc` |  |
| AC-AD12.1 | Cấu hình budget_day_usd và budget_month_usd (mặc định 3 USD và 10 USD, [ĐỀ XUẤT] [CHƯA ĐO]... | Đã có test | `W::cham_tran_thang_dat_nguon_budget_month_va_tran_khong_cao_hon_chi_phai_go_cum_tu` |  |
| AC-AD12.2 | Thanh tiến độ ngày và tháng hiện số và phần trăm bằng chữ; từ 80% hiện banner Cảnh báo (ch... | Chưa có test | - | thanh tiến độ và banner 80%: chưa có test |
| AC-AD12.3 | Given chi ước tính chạm 100% ngân sách ngày hoặc tháng, Then trong <= 60 giây công tắc dừn... | Đã có test | `W::cham_tran_chi_chan_lease_moi_khong_cat_phien_dang_chay_chi_owner_mo_lai_va_blocked_v1_khong_doi`<br>`W::cham_tran_thang_dat_nguon_budget_month_va_tran_khong_cao_hon_chi_phai_go_cum_tu` |  |
| AC-AD12.4 | Công tắc dừng toàn bộ có ba mức: M1 chặn lease mới; M2 = M1 cộng chặn gia hạn (phiên đang ... | Đã có test | `W::muc_dung_chan_lease_moi_o_muc_1_chan_them_gia_han_o_muc_2_va_ngat_het_o_muc_3` |  |
| AC-AD12.5 | Given công tắc bật, When app xin lease, Then nhận mã service_paused kèm thông điệp "dịch v... | Đã có test | `W::muc_dung_chan_lease_moi_o_muc_1_chan_them_gia_han_o_muc_2_va_ngat_het_o_muc_3` | mã service_paused; app coi đây không phải lỗi: chưa có test (client) |
| AC-AD12.6 | Trạng thái công tắc lưu bền: bật, kill -9 server, chạy lại, lease mới vẫn bị từ chối. Lỗi ... | Chưa có test | - | lưu bền qua kill -9: chưa có test |
| AC-AD12.7 | Given công tắc do chạm trần chi tự bật, When mở lại mà chi vẫn >= trần, Then từ chối với g... | Đã có test | `W::cham_tran_chi_chan_lease_moi_khong_cat_phien_dang_chay_chi_owner_mo_lai_va_blocked_v1_khong_doi` |  |
| AC-AD12.8 | Công tắc bật thủ công do admin: admin mở lại được khi chi chưa chạm trần. | Chưa có test | - | admin mở lại công tắc thủ công: chưa có test riêng |
| AC-AD12.9 | Đường khẩn cấp ngoài dashboard ([Chưa có], rltctl.sh hiện chỉ có status/stop/start/restart... | Một phần | `W::tep_co_khan_cap_van_dang_thi_khong_mo_lai_duoc_tu_dashboard` | phía đọc tệp khẩn cấp; lệnh rltctl chưa có |
| AC-AD12.10 | Mọi lần đổi trần, bật, mở lại công tắc ghi audit (budget.update, service.pause, service.re... | Một phần | `W::muc_dung_chan_lease_moi_o_muc_1_chan_them_gia_han_o_muc_2_va_ngat_het_o_muc_3`<br>`W::cham_tran_thang_dat_nguon_budget_month_va_tran_khong_cao_hon_chi_phai_go_cum_tu` | service.pause/resume/budget.update có audit; chưa đối chiếu đủ 3 mã |
| AC-AD12.11 | Đặt trần bằng 0 hoặc nhỏ hơn chi đã có trong kỳ → hộp xác nhận gõ cụm từ vì sẽ chặn ngay. | Đã có test | `W::cham_tran_thang_dat_nguon_budget_month_va_tran_khong_cao_hon_chi_phai_go_cum_tu` |  |
| AC-AD13.1 | Có các chỉ báo, mỗi chỉ báo trạng thái Tốt, Chú ý, Lỗi bằng chữ và biểu tượng, kèm "cập nh... | Một phần | `R::hop_dong_json_cau_hinh_va_the_con_lai` | có route /health; chưa kiểm từng chỉ báo a.. |
| AC-AD13.2 | Dữ liệu sức khỏe làm mới <= 15 giây; dữ liệu cũ hơn 60 giây hiện chữ "dữ liệu cũ". | Chưa có test | - | chưa có test |
| AC-AD13.3 | Given backend real và (fake_idp bật, hoặc blocked_v1 tắt, hoặc file bí mật không có quyền ... | Chưa có test | - | chưa có test |
| AC-AD13.4 | Given chưa có kịch bản sao lưu (hiện trạng Mac mini), Then dòng sao lưu ghi "chưa có kịch ... | Chưa có test | - | chưa có test |
| AC-AD13.5 | Với bí mật (pepper, secret Google, secret Drive, khóa Soniox) chỉ hiện: "đã đặt / chưa đặt... | Một phần | `R::khong_ro_ri_khoa_bi_mat_google_sub_hay_token` | chưa kiểm riêng đường dẫn file ẩn với viewer |
| AC-AD13.6 | owner bấm "ghi nhận đã xoay khóa X" kèm ngày: chỉ ghi audit secret.rotation_noted và ngày ... | Đã có test | `M::r96_chi_owner_ghi_ngay_xoay_khoa_ten_ngoai_danh_sach_va_ngay_tuong_lai_bi_tu_choi` |  |
| AC-AD13.7 | Dashboard chạy cùng máy nên không tự báo được khi cả máy hoặc tiến trình chết; trang sức k... | Chưa có test | - | chưa có test |
| AC-AD13.8 | Việc dựng màn hình sức khỏe và tổng quan không làm độ trễ p95 của /v1/lease tăng quá 10% [... | Chưa có test | - | chưa có test [CHƯA ĐO] p95 lease |
| AC-AD13.9 | Cả ba vai xem được. viewer không thấy đường dẫn file bí mật (chỉ trạng thái). | Một phần | `R::ma_tran_quyen_3_vai_tren_tung_route_doc` | đường dẫn file bí mật ẩn với viewer chưa có test |
| AC-AD14.1 | owner chỉnh giá trị mặc định: cap_day_seconds (10.800), cap_month_seconds (72.000), cap_wa... | Đã có test | `M::r42_kiem_tra_dau_vao_409_va_chi_owner_ghi`<br>`M::r42_co_hieu_luc_ngay_o_phia_app_va_audit_co_truoc_sau` | Đã sửa ở vòng 2 (M7, R-01): `create_account` đọc trial hiệu lực từ `cap_config.h_trial_seconds` (fallback `cfg.trial_seconds`); hai test `r01_*` ở `server/tests/admin_m6.rs`, xem `docs/bao-cao-m7.md` |
| AC-AD14.2 | Ràng buộc: số nguyên, cap_day_seconds <= 86.400, cap_month_seconds >= cap_day_seconds và <... | Đã có test | `M::r42_kiem_tra_dau_vao_409_va_chi_owner_ghi` |  |
| AC-AD14.3 | owner và admin đặt ghi đè theo người cho cap_day_seconds, cap_month_seconds và dùng thử (A... | Đã có test | `W::han_muc_ghi_de_admin_toi_da_gap_doi_mac_dinh`<br>`W::ghi_de_han_muc_co_hieu_luc_o_phia_app_va_xoa_thi_het`<br>`M::ghi_de_han_muc_dat_han_se_het_hieu_luc_dung_thoi_diem_va_quay_ve_mac_dinh`<br>`M::trigger_chan_ghi_de_han_muc_co_expires_at_khong_sau_updated_at_ca_insert_lan_update` |  |
| AC-AD14.4 | Given hạ hạn mức xuống dưới mức đã dùng, Then nhịp tim kế tiếp trả remaining_seconds <= 0 ... | Đã có test | `M::r42_co_hieu_luc_ngay_o_phia_app_va_audit_co_truoc_sau`<br>`W::ghi_de_han_muc_co_hieu_luc_o_phia_app_va_xoa_thi_het` | mốc 60 giây của app chưa đo |
| AC-AD14.5 | Cộng hoặc trừ giờ cho một người (hỗ trợ vận hành): lý do bắt buộc (>= 10 ký tự), ghi vào s... | Đã có test | `M::r19_cong_tru_gio_luon_mang_account_id_ly_do_bat_buoc_va_doi_tong_gio_cua_ky`<br>`M::so_cai_dieu_chinh_tay_thieu_account_id_bi_csdl_chan_va_xoa_tai_khoan_an_danh_so_cai` |  |
| AC-AD14.6 | (v1.1, theo Q-AD3 = B): Given admin đặt ghi đè hạn mức theo người, Then server so từng giá... | Đã có test | `W::han_muc_ghi_de_admin_toi_da_gap_doi_mac_dinh`<br>`M::r19_admin_toi_da_gap_doi_han_muc_thang_trong_mot_thang_owner_khong_gioi_han` |  |
| AC-AD14.7 | Danh sách tài khoản lọc được theo "đã dùng >= 80% hạn mức" và hiện tỉ lệ dùng. | Chưa có test | - | lọc "đã dùng >= 80%": chưa có test |
| AC-AD14.8 | Mọi thay đổi ghi audit (quota.default_update, quota.override_set, quota.override_clear, qu... | Một phần | `M::r42_co_hieu_luc_ngay_o_phia_app_va_audit_co_truoc_sau`<br>`M::r19_cong_tru_gio_luon_mang_account_id_ly_do_bat_buoc_va_doi_tong_gio_cua_ky`<br>`W::han_muc_ghi_de_admin_toi_da_gap_doi_mac_dinh` | chưa assert audit quota.override_clear |
| AC-AD15.1 | Bảng luật ở mục 10 là mặc định lúc cài; mỗi luật bật/tắt, đổi ngưỡng, đổi mức (Thông tin, ... | Đã có test | `A::co_dung_23_luat_mac_dinh_voi_muc_va_trang_thai_khop_ke_hoach`<br>`A::nguong_luat_doi_duoc_qua_r80_va_chi_owner_va_luat_giu_nguyen_khi_gia_tri_sai` |  |
| AC-AD15.2 | Kênh: chọn Zalo hoặc email cho từng người nhận. Zalo cần mã cuộc trò chuyện và loại (người... | Đã có test | `A::nguoi_nhan_toi_da_10_zalo_can_loai_nguoi_hoac_nhom_va_du_phong_chi_la_email`<br>`A::cai_dat_canh_bao_kiem_tra_khoang_gia_tri_va_chi_luu_ten_tham_chieu_khoa` |  |
| AC-AD15.3 | Nút "gửi thử" tới từng người nhận; kết quả ok hoặc lỗi kèm lý do ngắn hiện trong <= 15 giâ... | Đã có test | `A::gui_thu_ghi_nhat_ky_alert_test_send_va_javis_giao_xong_thi_bao_thanh_cong`<br>`A::gui_thu_ma_javis_khong_tra_loi_bao_loi_ro_sau_120_giay_va_ghi_nhat_ky_loi`<br>`A::gui_thu_khong_duoc_qua_6_lan_moi_gio_va_email_du_phong_cuu_tin_thu` |  |
| AC-AD15.4 | Chống spam (mặc định, đổi được, [ĐỀ XUẤT] [CHƯA ĐO]): | Đã có test | `A::im_lang_60_phut_cho_canh_bao_va_15_phut_cho_khan`<br>`A::mot_su_co_khan_nhan_toi_da_4_tin_roi_dung`<br>`A::tran_20_tin_moi_gio_roi_gui_mot_tin_tom_tat_khi_het_chan`<br>`A::gio_im_lang_chan_tin_canh_bao_nhung_khong_chan_tin_khan` |  |
| AC-AD15.5 | Tóm tắt ngày: một tin mỗi ngày vào giờ cấu hình (mặc định 08:00 theo múi giờ hiển thị) gồm... | Đã có test | `A::tom_tat_ngay_gui_dung_mot_lan_moi_ngay_sau_gio_da_dat` |  |
| AC-AD15.6 | Gửi kênh chính lỗi → thử kênh phụ nếu người nhận có; cả hai lỗi → banner trên dashboard "k... | Một phần | `A::zalo_khong_phan_hoi_sau_120_giay_thi_gui_email_du_phong_va_ghi_ly_do` | banner "không gửi được cảnh báo" ở giao diện chưa có test |
| AC-AD15.7 | Bộ đánh giá luật chạy mỗi <= 60 giây; độ trễ từ lúc điều kiện thành lập tới lúc tin được g... | Một phần | `A::luot_quet_dua_vao_sweep_chung_va_chay_lai_nhieu_lan_khong_nhan_doi_tin` | độ trễ 3 phút [CHƯA ĐO] |
| AC-AD15.8 | Chỉ owner sửa luật, ngưỡng, kênh, người nhận, khoảng im lặng. admin chỉ tạm im lặng một lu... | Đã có test | `A::ma_tran_quyen_canh_bao_owner_cau_hinh_owner_va_admin_tam_hoan_va_gui_thu_viewer_chi_doc`<br>`A::tam_hoan_toi_da_24_gio_ghi_nhat_ky_va_dat_ve_0_la_bo_tam_hoan` |  |
| AC-AD15.9 | Tin cảnh báo không chứa email đầy đủ, token, secret hay số liệu cá nhân thừa; dùng mã mờ t... | Đã có test | `A::khong_luu_noi_dung_tin_va_khong_co_khoa_hay_dia_chi_ro_trong_nhat_ky_hang_doi_su_co` |  |
| AC-AD15.10 | Sự kiện luôn báo tới owner (mục 10.3), không cần luật, không bị tắt bằng snooze. | Đã có test | `A::thao_tac_nhay_cam_luon_bao_khan_bo_qua_moi_cong_chong_spam_va_khong_gui_lai` |  |
| AC-AD15.11 | Cảnh báo Khẩn và Cảnh báo đồng thời hiện thành banner trên dashboard (GĐ1 đã có banner; GĐ... | Chưa có test | - | banner trên giao diện: chưa có test |
| AC-AD16.1 | Danh sách mới nhất trước, phân trang 50; lọc theo người làm, mã hành động, đối tượng, khoả... | Đã có test | `R::hop_dong_json_nhat_ky_va_dang_nhap_that_bai`<br>`R::phan_trang_gioi_han_va_trang_qua_tong` |  |
| AC-AD16.2 | Hiện giá trị trước và sau của cấu hình. Vì secret không bao giờ được lưu (AC-AD03.3), khôn... | Đã có test | `R::hop_dong_json_nhat_ky_va_dang_nhap_that_bai`<br>`M::r93_audit_cung_giao_dich_co_truoc_sau_va_so_thiet_bi_bi_chan_uoc_tinh` |  |
| AC-AD16.3 | Xuất CSV theo bộ lọc (owner, admin); việc xuất tự ghi audit audit.export. | Đã có test | `W::xuat_audit_csv_tu_ghi_mot_dong_va_chong_cong_thuc` |  |
| AC-AD16.4 | 100.000 dòng giả, một trang đã lọc trả <= 2 giây [CHƯA ĐO]. | Chưa có test | - | 100.000 dòng giả [CHƯA ĐO] |
| AC-AD16.5 | viewer bị từ chối (ma trận dòng 3). Không có nút sửa hoặc xóa. | Đã có test | `R::ma_tran_quyen_3_vai_tren_tung_route_doc`<br>`G::audit_chi_them_va_ma_la_bi_tu_choi` |  |
| AC-AD16.6 | Thời gian hiển thị theo múi giờ chọn, kèm UTC khi rê chuột hoặc ở chi tiết. | Chưa có test | - | múi giờ hiển thị ở giao diện: chưa có test |
| AC-AD16.7 | Danh mục mã hành động ở phụ lục A; mọi thao tác ghi của mục 7 và 8 xuất hiện đúng mã trong... | Một phần | `G::audit_chi_them_va_ma_la_bi_tu_choi` | mã lạ bị từ chối; chưa có test đối chiếu đủ mã ở phụ lục A |
| AC-AD17.1 | Ghi nhận các loại lỗi: ở app email_not_allowed, invalid_token, nonce_invalid, nonce_expire... | Đã có test | `M::dang_nhap_app_that_bai_ghi_scope_app_gop_theo_phut_va_khong_ro_ri_gi_nhay_cam`<br>`D::dang_nhap_email_khong_trong_danh_sach_bi_403_va_ghi_that_bai` |  |
| AC-AD17.2 | Mỗi dòng có: thời điểm, nơi (app hay dashboard), mã lỗi, email chỉ khi id_token đã qua kiể... | Đã có test | `M::dang_nhap_app_that_bai_ghi_scope_app_gop_theo_phut_va_khong_ro_ri_gi_nhay_cam` | nguồn kết nối của app ghi "unknown" vì LoginReq không có IP |
| AC-AD17.3 | Gộp và trần: cùng (nơi, mã lỗi, email) trong cùng phút thành một dòng có bộ đếm; giữ 30 ng... | Một phần | `M::dang_nhap_app_that_bai_ghi_scope_app_gop_theo_phut_va_khong_ro_ri_gi_nhay_cam` | gộp theo phút có test; trần 30 ngày/10.000 dòng chưa có test |
| AC-AD17.4 | Ghi log đăng nhập thất bại là nỗ lực tốt nhất: ghi lỗi thì không đổi kết quả đăng nhập (kh... | Đã có test | `M::dang_nhap_thanh_cong_khong_ghi_that_bai_va_loi_ghi_nhat_ky_khong_doi_ket_qua_dang_nhap` |  |
| AC-AD17.5 | Hiển thị biểu đồ đếm theo giờ trong 24 giờ và bộ lọc theo mã lỗi; luật R-21 đến R-23 dùng ... | Một phần | `A::luat_bao_mat_r20_den_r23_dung_nguong_va_het` | luật R20..R23 có test; biểu đồ theo giờ ở giao diện chưa có |
| AC-AD17.6 | owner và admin xem được; viewer không (ma trận dòng 3). | Đã có test | `R::ma_tran_quyen_3_vai_tren_tung_route_doc` |  |
| AC-AD18.1 | Cấu hình theo nền tảng (windows, macos): latest_version, recommended_min_version, required... | Đã có test | `M::r93_rang_buoc_phien_ban_so_sanh_theo_so_va_chi_owner_ghi`<br>`M::r93_nang_ban_toi_thieu_phai_go_cum_tu_ha_xuong_thi_khong_va_409_khi_lech_phien_ban` |  |
| AC-AD18.2 | App gửi app_version và platform ở các yêu cầu tới API app (chỉ thêm hai trường này, nằm tr... | Một phần | `M::app_doc_chinh_sach_va_co_qua_cong_hien_co_khong_can_cong_moi`<br>`M::lease_moi_duoi_ban_bat_buoc_bi_426_lease_dang_chay_va_app_cu_khong_bi_chan` | phía server có test; app CHƯA gửi app_version/platform (không sửa client) |
| AC-AD18.3 | Chính sách này không chặn BYOK, ghi âm cục bộ, xem lại và xuất dữ liệu cũ (chỉ chặn chế độ... | Đã có test | `M::lease_moi_duoi_ban_bat_buoc_bi_426_lease_dang_chay_va_app_cu_khong_bi_chan` | chỉ chặn lease mới; BYOK/ghi âm cục bộ thuộc client |
| AC-AD18.4 | Hiển thị số thiết bị theo phiên bản trong 30 ngày qua từ các yêu cầu đã nhận ([Chưa có] ở ... | Một phần | `M::thiet_bi_duoc_dem_theo_phien_ban_phia_may_chu_va_app_chua_gui_thi_la_khong_biet` | đếm phía server; app chưa gửi nên số liệu thật là "không biết" |
| AC-AD18.5 | Chỉ owner đặt; admin, viewer chỉ xem. Audit app_version.update có giá trị trước và sau. Hộ... | Đã có test | `M::r93_audit_cung_giao_dich_co_truoc_sau_va_so_thiet_bi_bi_chan_uoc_tinh`<br>`M::r93_rang_buoc_phien_ban_so_sanh_theo_so_va_chi_owner_ghi` |  |
| AC-AD18.6 | Dashboard không phát hành bản, không ký, không sửa manifest của cơ chế tự cập nhật; nơi đặ... | Đã có test | `M::nam_route_m6_co_trong_bang_va_la_route_ghi` | không có route phát hành/ký/sửa manifest |
| AC-AD19.1 | Danh sách tính năng điều khiển được là danh mục khai báo trong mã (khóa, mô tả, mặc định, ... | Đã có test | `M::co_tinh_nang_mac_dinh_theo_danh_muc_khi_chua_co_dong_va_loi_doc_khong_chan_app`<br>`M::r91_chi_khoa_trong_danh_muc_cot_loi_khong_tat_duoc_va_audit_co_truoc_sau` |  |
| AC-AD19.2 | Hiệu lực: tính năng thuộc server (như cấp lease) <= 60 giây; tính năng thuần phía app theo... | Một phần | `M::tat_lease_issue_la_muc_nguy_hiem_can_cum_tu_va_chan_lease_moi_khong_cat_lease_dang_chay` | lease_issue có hiệu lực ngay; mốc 15 phút phía app [CHƯA ĐO] |
| AC-AD19.3 | Mỗi tính năng khai báo giá trị khi app không lấy được cấu hình (on_error_default): tính nă... | Đã có test | `M::co_tinh_nang_mac_dinh_theo_danh_muc_khi_chua_co_dong_va_loi_doc_khong_chan_app` |  |
| AC-AD19.4 | Tính năng cốt lõi không tắt được từ xa: ghi âm cục bộ, BYOK, xem lại lịch sử, xuất dữ liệu... | Đã có test | `M::r91_chi_khoa_trong_danh_muc_cot_loi_khong_tat_duoc_va_audit_co_truoc_sau` |  |
| AC-AD19.5 | Tắt một tính năng cần lý do và xác nhận; audit feature.set ghi trước và sau. owner và admi... | Đã có test | `M::r91_chi_khoa_trong_danh_muc_cot_loi_khong_tat_duoc_va_audit_co_truoc_sau`<br>`M::tat_lease_issue_la_muc_nguy_hiem_can_cum_tu_va_chan_lease_moi_khong_cat_lease_dang_chay`<br>`M::ma_tran_quyen_m6_viewer_khong_ghi_gi_admin_khong_dung_vao_phien_ban_han_muc_mac_dinh_va_khoa` |  |
| AC-AD19.6 | Phụ thuộc phía app: app hiện chưa có đường lấy cấu hình từ xa [Chưa có]; cần một endpoint ... | Đã có test | `M::app_doc_chinh_sach_va_co_qua_cong_hien_co_khong_can_cong_moi`<br>`M::route_m6_khong_lo_ra_cong_app_va_route_app_cua_m6_khong_lo_ra_cong_admin` |  |
| AC-AD20.1 | Given dữ liệu giả 40 tài khoản, 15 lease qual hôm nay (đến 14:30 UTC) từ 9 tài khoản khác ... | Một phần | `R::hop_dong_json_tong_quan_r10` | có dau=4 trong tổng quan; chưa có test theo kịch bản 40 tài khoản/15 lease |
| AC-AD20.2 | Given lease của một tài khoản có eff_s = 59 giây, Then không tính vào DAU; eff_s = 60 thì ... | Chưa có test | - | ngưỡng eff_s 59/60 cho DAU: chưa có test |
| AC-AD20.3 | Given lease có account_id IS NULL, Then không vào DAU/WAU/MAU và không vào "khách" (nhưng ... | Chưa có test | - | lease không account_id ngoài DAU/WAU/MAU: chưa có test |
| AC-AD20.4 | Given M-01 và M-08 chưa có số chụp cho ngày N-1, Then delta1, pct1 hiện n/a (không phải 0,... | Đã có test | `N::tom_tat_ngay_qua_khu_n1_n7_cong_thuc_va_tham_chieu_bang_0_la_moi`<br>`U::thieu_du_lieu_la_na_khong_phai_khong` |  |
| AC-AD20.5 | Given M-08b (đã xóa) chưa có nguồn, Then ô hiện "không có nguồn", không hiện 0. | Chưa có test | - | M-08b "không có nguồn": chưa có test |
| AC-AD20.6 | Given tài khoản có trong allowlist chưa đăng nhập, Then tính vào M-01 và M-02b, không tính... | Đã có test | `N::khach_hang_cho_dang_ky_la_so_tu_allowlist_cau_hinh_khi_bang_trong` |  |
| AC-AD20.7 | Cả ba vai xem được. | Đã có test | `R::ma_tran_quyen_3_vai_tren_tung_route_doc` |  |
| AC-AD21.1 | Given 100 lease giả, Then tổng M-09 theo người = theo ngày = theo tháng lịch UTC cùng kỳ, ... | Đã có test | `R::su_dung_r22_ba_cach_nhom_cung_tong` |  |
| AC-AD21.2 | Given lease có provider_seconds = 4000, reported_seconds = 3900, Then eff_s = 4000, nhãn r... | Một phần | `R::hop_dong_json_lease_r20_va_phien_r13` | nhãn nguồn giây có test cho observed; reconciled/reported chưa đủ |
| AC-AD21.3 | Given một kỳ trộn nguồn giây khác nhau, Then thẻ hiện nhãn "gồm nhiều nguồn: x% reconciled... | Chưa có test | - | nhãn "gồm nhiều nguồn": chưa có test |
| AC-AD21.4 | Given 5.400 giây hôm nay (đến 14:30) và 3.600 giây cùng giờ hôm qua, Then M-12 hiện khoảng... | Một phần | `N::tom_tat_hom_nay_so_cung_khung_gio_hoac_ca_ngay_hom_qua` | khung giờ có test; khoảng 0,18..0,36 USD chưa kiểm đúng số |
| AC-AD21.5 | Given 12 lease đã kết thúc với độ dài [60,120,300,300,600,900,900,1200,1800,1800,2400,3000... | Chưa có test | - | trung vị M-11: chưa có test |
| AC-AD21.6 | Given M-10, Then hiện số lease hợp lệ làm giá trị chính và số tất cả trong chú thích; một ... | Chưa có test | - | M-10 phiên hợp lệ/tất cả: chưa có test |
| AC-AD21.7 | Given lease.backend = 'simulated', Then mọi con số phút, phiên, tiền có huy hiệu MÔ PHỎNG ... | Một phần | `R::hop_dong_json_tong_quan_r10` | cờ simulated có test; huy hiệu chữ MÔ PHỎNG ở giao diện chưa có |
| AC-AD21.8 | Given dòng "Chi thật theo Soniox", Then hiện "chưa có dữ liệu" (ad-v1 AC-AD11.5), không đi... | Chưa có test | - | dòng "Chi thật theo Soniox": chưa có test |
| AC-AD21.9 | Cả ba vai xem được. | Đã có test | `R::ma_tran_quyen_3_vai_tren_tung_route_doc` |  |
| AC-AD22.1 | Given chọn 7, 30, hoặc 90, Then biểu đồ có đúng 7, 30, 90 điểm ngày UTC kết thúc ở hôm nay... | Đã có test | `N::chuoi_thoi_gian_trung_binh_chi_tinh_ngay_tron_ngay_thieu_la_null`<br>`N::tham_so_phan_tich_sai_tra_loi_ro_rang` | chế độ bảng/biểu đồ ở giao diện chưa test |
| AC-AD22.2 | Given ngày hôm nay chưa trọn, Then điểm hôm nay vẽ nét đứt/sọc và tooltip ghi "chưa trọn n... | Chưa có test | - | nét đứt hôm nay: giao diện, chưa có test |
| AC-AD22.3 | Given ngày thiếu dữ liệu (null), Then biểu đồ để khoảng trống, không nối, không tô 0; tool... | Đã có test | `N::chuoi_thoi_gian_trung_binh_chi_tinh_ngay_tron_ngay_thieu_la_null` |  |
| AC-AD22.4 | Given hệ thống mới có 12 ngày dữ liệu và chọn 90, Then 78 ngày đầu để trống và có chữ "mới... | Chưa có test | - | chữ "mới có dữ liệu từ": giao diện, chưa có test |
| AC-AD22.5 | Given chọn 30, Then thẻ so "30 ngày này" với "30 ngày liền trước" bằng trung bình mỗi ngày... | Đã có test | `N::trung_binh_ky_truoc_khong_du_ngay_thi_khong_so_sanh`<br>`N::tom_tat_ngay_qua_khu_n1_n7_cong_thuc_va_tham_chieu_bang_0_la_moi` |  |
| AC-AD22.6 | Given khoảng 90 ngày và mốc N-7 của ngày thứ 1 cần dữ liệu quá 90 ngày chưa có bảng gộp, T... | Đã có test | `N::trung_binh_ky_truoc_khong_du_ngay_thi_khong_so_sanh` |  |
| AC-AD22.7 | Mọi nhãn ngày kèm "UTC"; đầu trang ghi quy đổi 00:00 UTC sang display_tz. | Chưa có test | - | nhãn UTC và quy đổi display_tz: giao diện, chưa có test |
| AC-AD22.8 | Given trục tung của cột (phút, phiên, chi phí), Then bắt đầu từ 0. | Chưa có test | - | trục tung bắt đầu từ 0: giao diện, chưa có test |
| AC-AD23.1 | Given bảng ví dụ mục 2.2, Then mỗi dòng cho ra đúng delta và pct (bộ test vàng, chạy tự độ... | Đã có test | `U::cong_thuc_co_ban_va_lam_tron_mot_so_le`<br>`U::tham_chieu_bang_khong_la_moi_hoac_khong_doi`<br>`U::chan_tran_999_phan_tram`<br>`U::bang_khoa_khop_adr` |  |
| AC-AD23.2 | Given compare=cutoff (mặc định), Then v(D-1), v(D-7) cắt cùng giờ-phút với now; Given comp... | Đã có test | `N::tom_tat_hom_nay_so_cung_khung_gio_hoac_ca_ngay_hom_qua` |  |
| AC-AD23.3 | Given mốc nhỏ hơn ngưỡng mục 3.5, Then ẩn %, hiện mẫu nhỏ, màu muted. | Đã có test | `U::mau_nho_chi_ap_len_tham_chieu_khac_khong` |  |
| AC-AD23.4 | Given bảng mục 4, Then chi phí tăng → negative, giảm → positive; doanh thu và biên tăng → ... | Chưa có test | - | màu tốt/xấu theo loại chỉ số: chưa có test |
| AC-AD23.5 | Given data_status != complete hoặc số tái dựng, Then màu muted và có nhãn. | Chưa có test | - | màu muted khi dữ liệu chưa trọn: chưa có test |
| AC-AD23.6 | Cách tính delta và % nằm ở máy chủ (một nơi), giao diện chỉ hiển thị; cùng một đầu vào cho... | Đã có test | `U::cong_thuc_co_ban_va_lam_tron_mot_so_le`<br>`U::dinh_dang_so_thap_phan_khong_qua_so_thuc` | tính ở máy chủ; giao diện chỉ hiển thị |
| AC-AD23.7 | Số liệu có computed_at; cũ hơn 120 giây hiện "dữ liệu cũ". | Chưa có test | - | computed_at và "dữ liệu cũ": chưa có test |
| AC-AD24.1 | Given chưa nhập giá kịch bản, Then thẻ doanh thu hiện "chưa đặt giá kịch bản" (không hiện ... | Đã có test | `N::doanh_thu_chua_cau_hinh_gia_thi_kich_ban_khong_co_so_va_bien_loi_nhuan_khong_kha_dung` |  |
| AC-AD24.2 | Given giá thử 9,00 USD/tháng, 3 tài khoản plan, chi phí Soniox tháng 1,20 đến 2,40 USD (dữ... | Đã có test | `N::doanh_thu_thang_chi_la_uoc_tinh_co_nhan_khong_co_doanh_thu_thuc_va_chi_phi_khop_bang_tong_hop` |  |
| AC-AD24.3 | Given doanh thu = 0 và chi phí > 0, Then biên % hiện n/a, biên USD hiện -chi phí với nhãn ... | Đã có test | `N::doanh_thu_chua_cau_hinh_gia_thi_kich_ban_khong_co_so_va_bien_loi_nhuan_khong_kha_dung` |  |
| AC-AD24.4 | Given R1 và R2 cùng có trong tháng, Then hiển thị hai dòng riêng, không cộng thành một số. | Một phần | `N::doanh_thu_thang_chi_la_uoc_tinh_co_nhan_khong_co_doanh_thu_thuc_va_chi_phi_khop_bang_tong_hop` | hai tầng tách bạch có test; chưa kiểm riêng R1 và R2 cùng tháng |
| AC-AD24.5 | Given tài khoản trial, Then đóng góp doanh thu 0; chi phí của họ hiện ở dòng "chi phí dùng... | Chưa có test | - | doanh thu 0 cho tài khoản trial: chưa có test riêng |
| AC-AD24.6 | Given so sánh tháng này (đến ngày d) với tháng trước (đến ngày d); tháng trước chưa có dữ ... | Chưa có test | - | so tháng với tháng trước (n/a, mới): chưa có test |
| AC-AD24.7 | Phân quyền: viewer gọi API doanh thu → 403 và UI hiện "Chỉ chủ và quản trị xem"; admin xem... | Đã có test | `N::phan_tich_khong_bao_gio_co_khoa_doanh_thu_va_viewer_khong_thay_doanh_thu`<br>`N::doanh_thu_theo_nguoi_chi_owner_tong_cac_dong_cong_khong_phan_bo_bang_tong_thang`<br>`N::ghi_doanh_thu_chi_owner_viewer_va_admin_bi_403_khong_doi_gi` |  |
| AC-AD24.8 | Khi backend simulated, mọi thẻ doanh thu và biên thêm huy hiệu MÔ PHỎNG. | Đã có test | `N::doanh_thu_thang_chi_la_uoc_tinh_co_nhan_khong_co_doanh_thu_thuc_va_chi_phi_khop_bang_tong_hop` |  |
| AC-AD25.1 | Given owner nhập giá kịch bản gói/tháng (số > 0, tiền tệ USD ở ad-v2), Then lưu, hiệu lực ... | Đã có test | `N::gia_kich_ban_409_khi_phien_ban_cu_noop_khong_tang_phien_ban_va_kiem_tra_dau_vao` |  |
| AC-AD25.2 | Given owner ghi nhận một khoản thu thủ công (số tiền, ngày thu, tài khoản tùy chọn, ghi ch... | Đã có test | `N::so_cai_them_hoan_tien_trung_yeu_cau_la_noop_va_kiem_tra_dau_vao` |  |
| AC-AD25.3 | Khoản đã ghi không sửa trực tiếp; sai thì hủy bằng bút toán đảo (revenue.entry_void, lý do... | Đã có test | `N::dao_dong_chi_mot_lan_khong_dao_dong_dao_khong_sua_khong_xoa` |  |
| AC-AD25.4 | Hai người chỉnh cùng giá kịch bản: người lưu sau nhận version_conflict (NF-AD12). | Đã có test | `N::gia_kich_ban_409_khi_phien_ban_cu_noop_khong_tang_phien_ban_va_kiem_tra_dau_vao` |  |
| AC-AD25.5 | Dữ liệu kiểm (giá thử, khoản thử) không có trong dữ liệu khởi tạo, bản dựng, hoặc mặc định... | Một phần | `N::doanh_thu_chua_cau_hinh_gia_thi_kich_ban_khong_co_so_va_bien_loi_nhuan_khong_kha_dung` | khởi tạo từ trạng thái trống có kiểm; chưa quét dữ liệu khởi tạo/bản dựng |
| AC-AD25.6 | Số tiền lưu bằng số nguyên micro-USD (khớp quy ước của spend_cap), không dùng số thực dấu ... | Đã có test | `D::tien_vong_tron_micro_usd`<br>`D::khong_co_phep_doi_tien_ngoai_module_money` |  |
