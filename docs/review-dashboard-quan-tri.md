# Review nhánh `feat/admin-dashboard` sau M6 (dashboard quản trị RLT)

- Người review: Reviewer. Vòng review: **1/3**.
- Phạm vi: toàn nhánh, HEAD `4f234b9`, worktree `projects/rlt-admin-dashboard`.
- Tài liệu đối chiếu: `ke-hoach-code-dashboard.md`, `adr-dashboard-quan-tri.md` (ADR-27, mục 25 ưu tiên), `spec-dashboard-quan-tri.md`, `spec-dashboard-phan-tich.md`, `docs/bao-cao-m1..m6.md`.
- Nguyên tắc: không sửa code; mặc định NO-GO cho tới khi đủ bằng chứng; quyết định cổng cuối thuộc về chủ.

## 1. Tóm tắt

**Kết luận chung: FAIL (NO-GO) ở vòng 1**, vì có **1 mục 🔴** (hạn mức dùng thử đặt trên dashboard không có hiệu lực, trong khi báo cáo M6 ghi "Đã có test"). Ngoài mục này, phần lõi bảo mật rất chắc.

Ấn tượng chung: kiến trúc tách cổng, ma trận quyền, `with_audit`, trần chi, doanh thu ước tính đều làm đúng ADR và có test thật chạy xanh. Tôi không tìm thấy lỗ hổng bảo mật nào có thể khai thác trong phạm vi đọc được. Điểm làm tốt: audit cùng giao dịch với thao tác ghi, ma trận 27 thao tác x 3 vai có test, `Debug` của cấu hình che pepper, dùng thử bị chặn bằng sổ cái, doanh thu mặc định `null` thay vì số bịa.

Mối lo chính: (a) một hạn mức do dashboard đặt nhưng app bỏ qua; (b) báo cáo M6 tự khai 40 AC chưa có test và 32 AC chỉ có một phần, trong đó có vài AC an toàn (AC-AD03.3, AD12.6, AD13.3); (c) mặt ghi trên giao diện web chưa có, nên owner hiện chỉ ghi được qua API.

| Hạng mục | Kết quả |
|---|---|
| 1. Tách cổng admin với API app | PASS (phần tunnel: chưa kiểm chứng được từ repo, xem mục 4.1) |
| 2. Ma trận quyền 3 vai | PASS, có 🟡 |
| 3. CSRF, Origin, phiên, throttle đăng nhập | PASS, có 🟡 |
| 4. `with_audit` và audit chỉ thêm, 34 mã | PASS, có 🟡 (test quét chuỗi mồi AC-AD03.3 còn thiếu) |
| 5. Quét bí mật bằng grep | PASS |
| 6. Thao tác nguy hiểm cần xác nhận | PASS |
| 7. Trần chi, tạm dừng toàn cục, `blocked_v1` | PASS, có 🟡 |
| 8. Doanh thu chỉ là ước tính, có nhãn | PASS, có 🟡 |
| 9. Bảng AC của M6 | **FAIL** (AC-AD14.1 sai thực chất; nhiều AC chưa có test) |

## 2. Lệnh đã chạy lại và kết quả thật

Mọi lệnh tôi tự chạy, không dựa vào báo cáo của dev. Kết quả lưu ở `/tmp/rv-dash/` và `/tmp/rlt-ui/`.

### 2.1 `cargo test` toàn workspace

Kết quả lưu ở `/tmp/rv-dash/cargo-test.txt`. Tổng hợp từ 96 dòng `test result`:

```
tong passed=2161 failed=0 ignored=6
EXIT 0
```

Có 6 test mang `#[ignore]` (tôi chưa truy từng test để xác nhận nguồn gốc; không có test nào bị bỏ qua mới ở các tệp `admin_*`). Không có test hỏng. Riêng gói `rlt-account-server` có các tệp test `admin_dashboard.rs`, `admin_analytics.rs`, `admin_migration.rs` đều xanh.

### 2.2 `cargo clippy`

Workspace (`/tmp/rv-dash/clippy.txt`):
```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.67s
EXIT 0
```
Chạy mới riêng gói server vào thư mục đích sạch (`/tmp/rv-dash/clippy-server.txt`):
```
    Checking rlt-account-server v3.0.5 (.../projects/rlt-admin-dashboard/server)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 12.46s
EXIT 0
```
Không có cảnh báo clippy. (Lưu ý trung thực: lần chạy workspace dùng bản dựng đã cache nên chỉ mất 0,67 giây; lần chạy riêng gói server là biên dịch mới.)

### 2.3 Migration lên và xuống trên BẢN SAO của DB

Dùng `sqlite3` trên bản sao `/tmp/rv-dash/mig2/b.db` (chép từ `/tmp/rv-dash/mig/base.db`, không đụng DB gốc). Số đối tượng trong `sqlite_master` ở từng bước:

```
ban dau (0001..0003)        : 35 doi tuong
UP   0004_admin_dashboard   : 140
UP   0005_alert_outbox      : 150
DOWN 0005_alert_outbox      : 140   integrity_check = ok
DOWN 0004_admin_dashboard   : 36    integrity_check = ok
```
Sau khi xuống về 0004 down còn 36 so với 35 ban đầu: dôi ra đúng 1 đối tượng là bảng hệ thống `sqlite_sequence` (do `AUTOINCREMENT` của bảng audit). Vô hại, ghi nhận ở 💭 mục 5.3. Dữ liệu bảng nghiệp vụ `0001..0003` không đổi.

### 2.4 Playwright

**Có chạy.** Bộ smoke `server/ui-test/smoke.mjs` dùng fixture xuất từ chính handler thật (`/tmp/rlt-ui/fixtures.json`), kết quả ở `/tmp/rlt-ui/playwright-m6.txt`. Phần cuối:

```
OK  viewer tinh-nang           Cờ tính năng
OK  none   tong-quan           #/dang-nhap

Tong: 52 lan mo, 0 lan co van de
```
Ý nghĩa: 4 vai (owner, admin, viewer, chưa đăng nhập) mở các màn hình, kiểm không lỗi console, không còn chữ rò rỉ khóa. Chụp màn hình ở `/tmp/rlt-ui/shots/`. Giới hạn: bộ này chỉ kiểm hiển thị và điều hướng; nó không kiểm thao tác ghi vì giao diện ghi chưa có (xem 🟡 Y-05).

## 3. Kết luận từng hạng mục (có bằng chứng)

### 3.1 Tách cổng admin với API app: PASS

- Cổng admin 8788 chỉ nhận loopback: `server/src/http.rs:329-330` (chú thích và kiểm), `admin/server.rs:251` từ chối địa chỉ không phải loopback.
- 8787 trả 404 cho `/admin`, 8788 trả 404 cho `/v1`: test `route_m6_khong_lo_ra_cong_app_va_route_app_cua_m6_khong_lo_ra_cong_admin` (`M::`) và `admin_dashboard.rs` xanh trong 2.1.
- Cookie riêng `rlt_admin` (`admin/mod.rs:262`: `HttpOnly; Secure (mặc định true, mod.rs:79); SameSite; Path=/admin`), bảng phiên riêng, khóa HMAC riêng cho CSRF (`"csrf|"+token`). Bearer của app bị bỏ qua ở router admin.
- Không có middleware xác thực dùng chung: router admin là `admin_routes()` riêng với `PermSpec`; ngoại lệ duy nhất là R87/R88 dùng token dịch vụ Javis (`perms.rs:143, 244-247`), không có phiên và không có vai; token chỉ lưu băm (`alerts.rs:181`, `mod.rs:357`).
- **Phần chưa kiểm chứng được:** "tunnel không trỏ tới 8788". Repo không chứa cấu hình tunnel (chỉ có chú thích ở `http.rs:330` và `config.rs`). Đây là kiểm tra ở máy chủ thật, ngoài tầm với của review mã. Đề nghị chủ hoặc dev-lead chạy lệnh liệt kê ingress của tunnel trên Mac mini và dán kết quả (xem 🟡 Y-07). Tôi ghi rõ là "đã làm hết phần kiểm được bằng mã".

### 3.2 Ma trận quyền: PASS

- Bảng `admin_routes()` R01..R108, mỗi route có `PermSpec`; 26 `Perm`, 27 thao tác, 3 vai; vai được đọc lại từ tệp admin ở MỖI yêu cầu (đổi vai/thu hồi có hiệu lực ngay).
- Test `ma_tran_quyen_3_vai_tren_tung_route_doc` và `ma_tran_quyen_m6_viewer_khong_ghi_gi_admin_khong_dung_vao_phien_ban_han_muc_mac_dinh_va_khoa` (`M::`) kiểm 27 x 3.
- viewer không nhận doanh thu từ máy chủ: `admin/read.rs:40-64` `strip_revenue` loại khóa doanh thu khỏi JSON trước khi trả; test `phan_tich_khong_bao_gio_co_khoa_doanh_thu_va_viewer_khong_thay_doanh_thu` (`N::`) và fixture xuất ở vai viewer sạch khóa doanh thu (grep ở mục 4).
- Kết quả theo ADR: `ViewRevenue` = owner + admin, `ViewRevenueDetail`, `RevenueWrite`, `AdminList` = owner; R91 (cờ tính năng) và R71 (xuất audit CSV) cho owner + admin, khớp bảng ADR dù khác chữ "chỉ owner" trong đề bài (ADR ưu tiên).

### 3.3 CSRF, Origin, phiên, throttle: PASS

- `check_origin` (Origin + `Sec-Fetch-Site`), `check_csrf` (HMAC theo token phiên), `authenticate` với idle 1800 giây và tuyệt đối 28800 giây: `admin/mod.rs` (khoảng 196-533).
- Hạn mức ghi 60 lần/phút/phiên: `check_write_rate`. Throttle đăng nhập theo email 5/600/600. Google đăng nhập có PKCE S256, state dùng một lần, nonce: `admin/handlers.rs`.
- Test đã xanh trong 2.1 (`D::` cho đăng nhập, `M::` cho thất bại ghi scope).

### 3.4 `with_audit` và audit chỉ thêm: PASS

- Toàn bộ handler ghi nằm trong `with_audit` (`admin/audit.rs:167`, giao dịch IMMEDIATE, ghi audit CÙNG giao dịch). Có 35 chỗ gọi `with_audit(` trong `admin/*.rs`. Câu `INSERT INTO admin_audit_log` chỉ xuất hiện ở một nơi (`audit.rs:156`).
- 34 mã `AuditAction` có trong enum; trigger cấm UPDATE/DELETE trên bảng audit; CHECK độ dài 4096 cho `detail_json`. Test `audit_chi_them_va_ma_la_bi_tu_choi` (`G::`) xanh.
- Còn thiếu test quét đối chiếu (xem 🟡 Y-02).

### 3.5 Quét bí mật: PASS (xem mục 4)

### 3.6 Thao tác nguy hiểm cần xác nhận: PASS

Cụm từ xác nhận có trong `admin/write.rs`: `THU HỒI TẤT CẢ`, `NGẮT TẤT CẢ`, `TẮT BLOCKED_V1`, `CHẶN NGAY`, `NÂNG BẢN TỐI THIỂU`, `TẮT CẤP LEASE`. Test `tat_lease_issue_la_muc_nguy_hiem_can_cum_tu_...`, `cham_tran_thang_dat_nguon_budget_month_va_tran_khong_cao_hon_chi_phai_go_cum_tu`, `r93_nang_ban_toi_thieu_phai_go_cum_tu_...` đều xanh.

### 3.7 Trần chi, tạm dừng toàn cục, `blocked_v1`: PASS

- `evaluate_budget` tự bật dừng mức 1 khi chạm trần, chỉ owner mở lại, nếu chi vẫn >= trần thì từ chối (`W::cham_tran_chi_chan_lease_moi_khong_cat_phien_dang_chay_chi_owner_mo_lai_va_blocked_v1_khong_doi`). Dừng mức 3 (ngắt hết) cần quyền owner.
- `blocked_v1` = env OR db OR tệp; không có đường mã nào tự đổi (test trên khẳng định `blocked_v1` không đổi). Tệp khẩn cấp còn thì không mở lại được từ dashboard (`W::tep_co_khan_cap_van_dang_thi_khong_mo_lai_duoc_tu_dashboard`).

### 3.8 Doanh thu chỉ là ước tính: PASS

- `admin/revenue.rs`: ba tầng (thật chưa có / thủ công / kịch bản), nhãn "ƯỚC TÍNH / MÔ PHỎNG", `null` khi chưa cấu hình giá, biên lợi nhuận `n/a` khi doanh thu bằng 0. Test `doanh_thu_chua_cau_hinh_gia_thi_kich_ban_khong_co_so_va_bien_loi_nhuan_khong_kha_dung` và `doanh_thu_thang_chi_la_uoc_tinh_co_nhan_khong_co_doanh_thu_thuc_...` (`N::`) xanh.
- Tiền lưu số nguyên micro-USD, không dùng số thực (`D::tien_vong_tron_micro_usd`, `D::khong_co_phep_doi_tien_ngoai_module_money`).

### 3.9 Bảng AC của M6: FAIL

Xem mục 6.

## 4. Mục 5: các lệnh grep quét bí mật và kết quả

Chạy tại `projects/rlt-admin-dashboard`:

| # | Lệnh (rút gọn) | Kết quả |
|---|---|---|
| G1 | `grep -rnE "(println\|eprintln\|log::\|tracing::\|info!\|warn!\|error!\|debug!)\(.*(pepper\|secret\|token\|api_key\|rlts_)" server/src` | **0 dòng**: không macro log nào in khóa/token |
| G2 | `grep -rnE "format!\(.*(pepper\|client_secret\|api_key)" server/src` | 4 dòng, đều là THÔNG BÁO lỗi tĩnh hoặc đường dẫn tệp tạm trong test (`config.rs:331, 435, 482, 563`), không chứa giá trị khóa |
| G3 | che `Debug` của cấu hình: `config.rs:27, 141, 152` | `Secret(***)`, `pepper: ***(N byte)`, `fake_secret: ***(N byte)`; có test khẳng định (`config.rs:563-566`) |
| G4 | `grep -rniE "pepper\|client_secret\|rlts_[0-9a-f]{8}\|sk-\|-----BEGIN" server/admin-ui /tmp/rlt-ui/fixtures.json` | Chỉ khớp tên trường trạng thái (`"pepper": "set"`, `"google_client_secret": "missing"`) và chữ giao diện R-19; **không có giá trị khóa** |
| G5 | `INSERT INTO admin_audit_log` | đúng 1 nơi: `admin/audit.rs:156` (đi qua `with_audit`) |
| G6 | token dịch vụ Javis | chỉ lưu `token_hash`: `alerts.rs:181`, tra cứu theo băm `mod.rs:357` |
| G7 | `grep -rn "HttpOnly" server/src` | `admin/mod.rs:262`, kèm `Secure` mặc định bật (`mod.rs:79`) |
| G8 | `grep -c pepper fixtures.json` | 3 dòng, đều là `"pepper": "set"` (trạng thái, không phải giá trị) |

Kết luận: không phát hiện rò rỉ pepper, token, khóa trong mã, log, audit hay phản hồi API. Dò hậu kiểm bằng test mồi trên toàn bảng audit (AC-AD03.3) chưa có, nên mức bảo đảm là "đã soi bằng grep và đọc mã", chưa là "chứng minh bằng test tự động" (xem 🟡 Y-02).

Tôi không mượn agent `agency-security-secrets-credential-engineer`: các grep trên trả sạch nên không cần thêm vòng độc lập ở lần này.

## 5. Phát hiện

### 5.1 🔴 Chặn

**R-01. Hạn mức dùng thử (`trial_seconds`) đặt trên dashboard không có hiệu lực.**
- Vị trí: `server/src/service.rs:438` (`let trial = if seen { 0 } else { self.cfg.trial_seconds };`); ghi cấu hình ở `admin/write.rs:340-391` và `admin/read.rs:409-421`.
- Vì sao là vấn đề: R42 và R19 cho owner/admin sửa mặc định `trial_seconds` và ghi đè theo người, giao diện/API đọc lại thấy giá trị mới, audit ghi đã đổi, nhưng `create_account` vẫn đọc `cfg.trial_seconds` cứng từ cấu hình lúc khởi động. Người dùng mới nhận thời lượng dùng thử SAI so với giá trị đang hiển thị. Báo cáo M6 đánh dấu AC-AD14.1 là "Đã có test" nhưng chính ghi chú của dòng đó thừa nhận `trial_seconds ghi được nhưng create_account vẫn dùng cfg.trial_seconds`; test chỉ kiểm việc ghi, không kiểm hiệu lực. Đây là điều khiển hoạt động giả (hiển thị đổi mà hành vi không đổi) trên tham số liên quan tới chi phí.
- Tái hiện: (1) owner gọi R42 đặt `trial_seconds` = 7200; (2) đăng nhập một tài khoản Google mới chưa từng dùng thử; (3) đọc `quota_cycle.total_seconds` của tài khoản đó: vẫn 3600 (giá trị `cfg.trial_seconds` mặc định, `config.rs:214`).
- Cách sửa đề xuất: trong `create_account` đọc `trial_seconds` hiệu lực từ `quota_default.h_trial_seconds` (có ghi đè theo người nếu đã tạo trước theo email), rơi về `cfg.trial_seconds` khi chưa có dòng; thêm test: đổi mặc định rồi tạo tài khoản mới, kiểm `total_seconds`; thêm test cho ghi đè theo người. Cập nhật lại cột trạng thái của AC-AD14.1 trong báo cáo M6 sau khi có test hiệu lực.

### 5.2 🟡 Nên sửa

**Y-01. `strip_revenue` là danh sách chặn theo tên khóa, không phải danh sách cho phép.**
`admin/read.rs:40-64`, hàm `is_revenue_key` khớp "revenue", "doanh_thu", "mrr", "arpu", "paying", "paid_customers". Một khóa doanh thu đặt tên khác trong tương lai (vd `income_usd`, `gross`) sẽ lọt qua viewer. Hiện không có lỗi (fixture viewer sạch, đã kiểm), nhưng đây là điểm dễ vỡ ở handler mới. Sửa: giữ danh sách chặn nhưng thêm test hợp đồng "mọi khóa số tiền trong phản hồi viewer phải nằm trong danh sách cho phép", hoặc tách riêng route doanh thu và cấm viewer ở `PermSpec` (đã làm cho phần chính; thêm test theo tên khóa).

**Y-02. Thiếu test quét chuỗi mồi toàn bảng audit (AC-AD03.3).**
Báo cáo M6 tự nhận chưa có. Đây là test duy nhất chứng minh "không bí mật nào lọt vào audit" ở mức tự động. Sửa: tạo một bí mật mồi (pepper/khóa giả có tiền tố độc nhất), chạy toàn bộ các thao tác ghi, rồi `SELECT` mọi cột bảng `admin_audit_log` tìm tiền tố; phải 0 dòng.

**Y-03. Hạn mức ghi 60/phút bị trừ trước khi kiểm quyền.**
`admin/mod.rs`, hàm `check_write_rate` chạy trước kiểm quyền. Một viewer bị từ chối 403 vẫn tiêu hao hạn mức ghi của CHÍNH phiên viewer đó (không chạm phiên người khác), nên tác động nhỏ; nhưng phản hồi sẽ là 429 thay vì 403 khi vượt. Sửa: kiểm quyền trước, trừ hạn mức sau, hoặc chỉ tính các yêu cầu đã qua kiểm quyền.

**Y-04. Một số AC an toàn chưa có test: AC-AD12.6 (trạng thái dừng lưu bền qua `kill -9`), AC-AD12.8 (admin mở lại dừng thủ công), AC-AD13.3 (cảnh báo cấu hình nguy hiểm khi chạy thật), AC-AD13.9 (viewer không thấy đường dẫn tệp bí mật).**
Mã có vẻ đúng (trạng thái nằm trong DB, đường dẫn tệp không có trong phản hồi mẫu) nhưng không có bằng chứng tự động. Sửa: thêm bốn test nhỏ; AC-AD12.6 có thể mở lại `Connection` trên cùng tệp DB sau khi ghi để mô phỏng khởi động lại.

**Y-05. Mặt ghi của giao diện web chưa có; app chưa gửi `app_version`.**
M6 chỉ làm giao diện đọc (Playwright 52/52 chỉ kiểm hiển thị). Mọi thao tác ghi hiện chỉ gọi được bằng API. Ngoài ra AC-AD18.2: app không gửi `app_version`/`platform`, nên số thiết bị theo phiên bản luôn "không biết" (đã ghi trung thực trong báo cáo). Cả hai là phạm vi còn nợ chứ không phải lỗi mã, nhưng chủ cần biết trước khi coi dashboard là "xong".

**Y-06. `allowlist_remove` kiểm "không tự xóa mình" TRƯỚC `with_audit`.**
`admin/write.rs`: trường hợp bị từ chối 409 không để lại dòng audit. Không ảnh hưởng an toàn nhưng làm mất dấu vết một lần thử bất thường. Sửa: đưa kiểm vào trong `with_audit` hoặc ghi một dòng `result = rejected`.

**Y-07. Chưa có bằng chứng "tunnel không trỏ tới 8788".**
Xem 3.1. Cần dán đầu ra liệt kê ingress của tunnel trên máy chủ thật; ngoài tầm review mã.

### 5.3 💭 Gợi ý nhỏ

- `sqlite_sequence` còn lại sau khi chạy `0004 ... .down.sql` (35 -> 36 đối tượng). Ghi vào ghi chú migration cho khỏi hoang mang.
- `admin/write.rs`: `rows.filter_map(Result::ok)` nuốt lỗi dòng; nên ghi cảnh báo khi bỏ qua.
- R19 (cộng/trừ giờ) và việc kẹp theo hạn mức: sổ cái ghi đúng giá trị nhập nhưng kết quả hiển thị có thể bị kẹp; nên có một câu giải thích trên giao diện để vận hành không hiểu lầm.
- `paid_seconds` trong `read.rs:598` không bị `strip_revenue` loại (đúng: đó là lượng dùng chứ không phải tiền). Ghi chú trong mã để người sau không "sửa nhầm".

## 6. Bảng AC của M6 (US-AD10 đến US-AD25)

Nguồn: `docs/bao-cao-m6.md` dòng 235-357, tôi đối chiếu với tên test và chạy thật ở 2.1. "PASS" = có test chạy xanh phủ đúng ý; "MỘT PHẦN" = test phủ phần logic nhưng thiếu phần còn lại (thường là giao diện/chưa đo); "THIẾU TEST" = không có test; "FAIL" = ghi nhận "đã có test" nhưng thực chất sai (R-01).

| AC | Kết quả | Bằng chứng / ghi chú |
|---|---|---|
| AD10.1 | PASS | `su_dung_r22_ba_cach_nhom_cung_tong` |
| AD10.2 | PASS | `r19_cong_tru_gio_luon_mang_account_id_ly_do_bat_buoc_...` |
| AD10.3, AD10.4, AD10.5 | THIẾU TEST | nhãn múi giờ, độ trễ 60 giây, tỉ lệ đã dùng |
| AD10.6 | PASS | `ma_tran_quyen_3_vai_tren_tung_route_doc` |
| AD10.7 | MỘT PHẦN | cờ simulated có test; huy hiệu chữ ở UI chưa test |
| AD11.1, AD11.3, AD11.4, AD11.7 | PASS | `chi_phi_r23_khop_cong_thuc_tinh_tay`, `tien_te_chi_di_qua_money_...` |
| AD11.2, AD11.5, AD11.6 | THIẾU TEST | nhãn "ước tính, không phải hóa đơn", dòng "chi thật Soniox", số dư nhập tay (mục NÊN) |
| AD12.1, AD12.3, AD12.4, AD12.5, AD12.7, AD12.11 | PASS | `muc_dung_chan_lease_moi_o_muc_1_...`, `cham_tran_...` |
| AD12.2, AD12.6, AD12.8 | THIẾU TEST | thanh tiến độ/banner 80%, bền qua `kill -9`, admin mở lại thủ công (xem Y-04) |
| AD12.9, AD12.10 | MỘT PHẦN | phía đọc tệp khẩn cấp có test, lệnh `rltctl` chưa có; chưa đối chiếu đủ 3 mã audit |
| AD13.1, AD13.5, AD13.9 | MỘT PHẦN | có route /health và test không rò rỉ khóa; chưa kiểm từng chỉ báo và đường dẫn ẩn với viewer |
| AD13.2, AD13.3, AD13.4, AD13.7, AD13.8 | THIẾU TEST | dữ liệu cũ, cấu hình nguy hiểm, sao lưu, máy chết, p95 lease [CHƯA ĐO] |
| AD13.6 | PASS | `r96_chi_owner_ghi_ngay_xoay_khoa_...` |
| AD14.1 | **FAIL** | Test chỉ kiểm việc ghi; `create_account` bỏ qua giá trị (R-01) |
| AD14.2, AD14.3, AD14.4, AD14.5, AD14.6 | PASS | `r42_kiem_tra_dau_vao_...`, `han_muc_ghi_de_admin_toi_da_gap_doi_mac_dinh`, `trigger_chan_ghi_de_...` |
| AD14.7 | THIẾU TEST | lọc "đã dùng >= 80%" |
| AD14.8 | MỘT PHẦN | chưa assert audit `quota.override_clear` |
| AD15.1, AD15.2, AD15.3, AD15.4, AD15.5, AD15.8, AD15.9, AD15.10 | PASS | nhóm test `A::` (luật mặc định, gửi thử, chống spam, tóm tắt ngày, ma trận quyền, không lưu nội dung tin) |
| AD15.6, AD15.7 | MỘT PHẦN | banner "không gửi được" ở UI; độ trễ 3 phút [CHƯA ĐO] |
| AD15.11 | THIẾU TEST | banner Khẩn/Cảnh báo trên giao diện |
| AD16.1, AD16.2, AD16.3, AD16.5 | PASS | `phan_trang_gioi_han_va_trang_qua_tong`, `xuat_audit_csv_tu_ghi_mot_dong_va_chong_cong_thuc` |
| AD16.4, AD16.6 | THIẾU TEST | 100.000 dòng giả [CHƯA ĐO], múi giờ hiển thị |
| AD16.7 | MỘT PHẦN | mã lạ bị từ chối; chưa đối chiếu đủ mã phụ lục A |
| AD17.1, AD17.2, AD17.4, AD17.6 | PASS | `dang_nhap_app_that_bai_ghi_scope_app_...` (nguồn IP app = "unknown" vì LoginReq không có IP) |
| AD17.3, AD17.5 | MỘT PHẦN | gộp theo phút có test; trần 30 ngày/10.000 dòng chưa; biểu đồ theo giờ chưa có UI |
| AD18.1, AD18.3, AD18.5, AD18.6 | PASS | `r93_...`, `lease_moi_duoi_ban_bat_buoc_bi_426_...` |
| AD18.2, AD18.4 | MỘT PHẦN | phía server có test; app chưa gửi `app_version` |
| AD19.1, AD19.3, AD19.4, AD19.5, AD19.6 | PASS | `r91_chi_khoa_trong_danh_muc_cot_loi_...`, `co_tinh_nang_mac_dinh_theo_danh_muc_...` |
| AD19.2 | MỘT PHẦN | lease_issue hiệu lực ngay; mốc 15 phút phía app [CHƯA ĐO] |
| AD20.1 | MỘT PHẦN | có `dau` trong tổng quan; chưa có kịch bản 40 tài khoản/15 lease |
| AD20.2, AD20.3, AD20.5 | THIẾU TEST | ngưỡng eff_s 59/60, lease không `account_id`, M-08b "không có nguồn" |
| AD20.4, AD20.6, AD20.7 | PASS | `thieu_du_lieu_la_na_khong_phai_khong`, `khach_hang_cho_dang_ky_...` |
| AD21.1, AD21.9 | PASS | `su_dung_r22_ba_cach_nhom_cung_tong` |
| AD21.2, AD21.4, AD21.7 | MỘT PHẦN | nhãn nguồn giây, khoảng ước tính chưa kiểm đúng số, huy hiệu UI |
| AD21.3, AD21.5, AD21.6, AD21.8 | THIẾU TEST | nhãn nhiều nguồn, trung vị M-11, M-10, dòng "chi thật Soniox" |
| AD22.1, AD22.3, AD22.5, AD22.6 | PASS | `chuoi_thoi_gian_trung_binh_chi_tinh_ngay_tron_...`, `trung_binh_ky_truoc_khong_du_ngay_...` |
| AD22.2, AD22.4, AD22.7, AD22.8 | THIẾU TEST | thuộc phần vẽ giao diện (nét đứt, "mới có dữ liệu từ", nhãn UTC, trục từ 0) |
| AD23.1, AD23.2, AD23.3, AD23.6 | PASS | `cong_thuc_co_ban_va_lam_tron_...`, `bang_khoa_khop_adr` |
| AD23.4, AD23.5, AD23.7 | THIẾU TEST | màu tốt/xấu, màu muted, "dữ liệu cũ" 120 giây |
| AD24.1, AD24.2, AD24.3, AD24.7, AD24.8 | PASS | nhóm test `N::doanh_thu_...`, `ghi_doanh_thu_chi_owner_...` |
| AD24.4, AD25.5 | MỘT PHẦN | hai tầng tách bạch; chưa quét dữ liệu khởi tạo/bản dựng |
| AD24.5, AD24.6 | THIẾU TEST | doanh thu 0 cho trial, so tháng với tháng trước |
| AD25.1, AD25.2, AD25.3, AD25.4, AD25.6 | PASS | `gia_kich_ban_409_...`, `dao_dong_chi_mot_lan_...`, `tien_vong_tron_micro_usd` |

Thống kê của tôi khớp với tự khai của M6 (cùng nguồn): khoảng 40 AC chưa có test, 32 AC một phần. Phần lớn "thiếu test" là AC thuộc giao diện vẽ (nét đứt, màu, nhãn UTC) vì mặt UI chưa có test hành vi, cộng một số ngưỡng [CHƯA ĐO]. Chỉ AD14.1 là FAIL thực chất; các AC an toàn thiếu test nằm ở Y-02 và Y-04.

## 7. Danh sách sửa theo thứ tự ưu tiên (giao developer, vòng 2)

Đề xuất dev-lead giao developer; sau đó review lại. Tối đa còn 2 vòng.

1. **R-01 (🔴):** nối `trial_seconds` hiệu lực vào `create_account` (và ghi đè theo người nếu có), kèm 2 test hiệu lực (mặc định và ghi đè); sửa trạng thái AC-AD14.1 trong `bao-cao-m6.md`.
2. **Y-02:** test quét chuỗi mồi toàn bảng `admin_audit_log` (AC-AD03.3).
3. **Y-04:** bốn test: bền qua khởi động lại (AD12.6), admin mở lại thủ công (AD12.8), cảnh báo cấu hình nguy hiểm (AD13.3), đường dẫn tệp bí mật ẩn với viewer (AD13.9).
4. **Y-01:** test hợp đồng khóa số tiền với vai viewer (danh sách cho phép).
5. **Y-03, Y-06:** đổi thứ tự kiểm quyền/hạn mức ghi; ghi audit cho trường hợp tự xóa mình bị từ chối.
6. **Y-07:** dán đầu ra ingress của tunnel trên máy chủ thật để đóng hạng mục 1.
7. Ghi rõ với chủ: mặt ghi của giao diện (Y-05) và việc app gửi `app_version` là việc tồn, cần quyết định có đưa vào phạm vi đợt này không.

## 8. Điều đã làm và chưa làm được

- Đã làm: chạy lại test, clippy, migration lên/xuống trên bản sao, Playwright; đọc mã các tệp `admin/*.rs`, `service.rs`, `http.rs`, `config.rs`, `appconfig.rs`; đọc ADR mục 4, 6-9, 24; đọc báo cáo M1..M6; đối chiếu bảng AC.
- Chưa làm được hoặc chỉ làm một phần: (a) kiểm tunnel ở máy chủ thật; (b) chưa đọc kỹ toàn bộ ADR mục 14, 15, 25 và `ui.rs`/`cli.rs`/`adminlist.rs`; các điểm chính của chúng đã được kiểm qua test chạy xanh; (c) clippy workspace dùng bản dựng cache (nêu ở 2.2); (d) kiểm `git diff` cuối cùng: nhánh không bị tôi sửa mã nguồn, chỉ thêm tệp báo cáo này.

## 9. Kết luận

Vòng 1: có 1 mục 🔴 (R-01) nên chưa đạt. Phần lõi bảo mật (tách cổng, quyền, CSRF, audit, bí mật, trần chi, doanh thu ước tính) đạt. Sau khi sửa R-01 và bổ sung các test ở mục 7 (ưu tiên 2 đến 4), tôi kỳ vọng vòng 2 có thể GO. Quyết định cổng cuối thuộc về chủ.

NO-GO
