# Báo cáo M11b: đóng 23 AC còn thiếu của báo cáo M9 mục 7

Nhánh `feat/admin-dashboard`, worktree `projects/rlt-admin-dashboard`. Giao việc: t_bf146d85556b.

- Commit trước M11b: `c029979` (M11a, báo cáo).
- Commit máy chủ M11b: `e5c2011`.
- Commit giao diện: `36e521c`. Commit báo cáo: ngay sau (xem git log).
- `main` không đổi: `f1095aa0`. Không merge, không push, không deploy, không đụng Cloudflare hay cổng 8788.

## 1. Bảng từng AC

Chú thích: "máy chủ" là test Rust `server/tests/admin_m11b.rs` (máy chủ thật trong bộ nhớ, đồng hồ đóng băng). "UI" là Playwright `server/ui-test/m11b.mjs` trên MÁY CHỦ LOOPBACK THẬT (`cargo test --test admin_ui_live`), chạy 3 vai. Chỗ ghi "giả lập phản hồi" nghĩa là test chặn một phản hồi API bằng `page.route` để ép điều kiện, và chỉ đo phần HIỂN THỊ của giao diện; số liệu phía máy chủ đã có test Rust riêng.

| AC | Trạng thái mới | Test | Vị trí |
|---|---|---|---|
| AD03.6 | Đủ | `ad03_6_nhat_ky_duoi_12_thang_khong_xoa_duoc_ke_ca_khi_don_dep_chi_dong_tren_12_thang_moi_xoa` (trigger chặn UPDATE/DELETE dòng dưới 12 tháng, kể cả khi quét dọn chạy) | `server/tests/admin_m11b.rs:279` |
| AD06.4 | Đủ (máy chủ: `is_test` và mức sự cố đã có; UI mới) | UI: "su co K dang mo hien banner Khan tren man tong-quan, lease, tai-khoan"; "khong co su co thi khong co banner"; "blocked_v1 dang bat that: banner hien" (trạng thái blocked_v1 THẬT của máy chủ thử). Sự cố K là giả lập phản hồi `/alerts/events` | `server/ui-test/m11b.mjs:100` đến `:115` |
| AD07.7 | CHƯA LÀM ĐƯỢC | Cần chạy đường backend THẬT (lease thật qua Soniox/DB thật). Máy dev chỉ có backend mô phỏng và test không được gọi Soniox thật. Không viết test giả để báo xong | không có |
| AD09.4 | CHƯA LÀM ĐƯỢC | Phía app (Tauri) không nằm trong repo máy chủ và không đo được trên máy dev | không có |
| AD10.5 | Đủ | UI: dòng u2 (9.180 giây / trần 10.800) hiện `85%`, dòng chưa dùng hiện `0%`, ở cả `tai-khoan` và `han-muc`. Đo số thật từ máy chủ, không giả lập | `server/ui-test/m11b.mjs:160` |
| AD10.7 | Đủ, đã sửa mã | UI: backend mô phỏng giữ nhãn MÔ PHỎNG, không hiện "DỮ LIỆU THẬT"; backend thật (giả lập `overview.backend=real`) hiện "DỮ LIỆU THẬT" và hết nhãn MÔ PHỎNG | `server/ui-test/m11b.mjs:122` |
| AD12.2 | Đủ | UI: chi ngày 80,0% trần thì có banner Cảnh báo (chữ R-01, biểu tượng, %); 79,0% thì không có; dải trạng thái hiện số và % bằng chữ. Giả lập `overview.est_cost_today_usd` | `server/ui-test/m11b.mjs:137` |
| AD13.1 | Đủ, đã sửa mã | UI: đúng 11 chỉ báo a đến k, mỗi cái có trạng thái chữ (Tốt/Chú ý/Lỗi), biểu tượng, "cập nhật hh:mm:ss UTC"; chỉ báo đo được là Tốt, chưa đo được là Chú ý "chưa đo được" (không bịa số); giả lập `/health` db không ghi được và thiếu bí mật thì b và k báo Lỗi | `server/ui-test/m11b.mjs:145` |
| AD13.5 | Đủ, đã sửa mã | máy chủ: `ad13_5_trang_thai_bi_mat_chi_co_quyen_tep_va_ngay_sua_khong_ro_gia_tri` (tệp 600 thì `file_mode_ok=true`, 644 thì `false`, có ngày sửa, không lộ giá trị) | `server/tests/admin_m11b.rs:358` |
| AD15.6 | Đủ, đã sửa mã | máy chủ: `ad15_6_su_co_co_tin_that_bai_het_luot_duoc_danh_dau_delivery_failed` (đường đọc; việc tạo trạng thái `failed` đã có test ở `admin_alerts`). UI: banner "Không gửi được cảnh báo" chỉ hiện khi `delivery_failed` (giả lập phản hồi) | `server/tests/admin_m11b.rs:534`; `server/ui-test/m11b.mjs:110` |
| AD15.11 | Đủ, đã sửa mã | UI: sự cố mức C hiện banner Cảnh báo có chữ và biểu tượng, không hiện banner Khẩn (giả lập phản hồi) | `server/ui-test/m11b.mjs:105` |
| AD17.3 | Đủ, đã sửa mã | máy chủ: `ad17_3_nhat_ky_dang_nhap_that_bai_giu_30_ngay_va_tran_10000_dong` (dòng 31 ngày bị quét, dòng 29 ngày còn, chèn 10.050 dòng còn 10.000, API `/auth-failures` báo 10000) | `server/tests/admin_m11b.rs:318` |
| AD20.1 | Đủ (hành vi sẵn có, chưa có mã mới) | máy chủ: `ad20_1_the_tong_quan_dau_bang_9_khi_40_tai_khoan_15_lease_hop_le_tu_9_tai_khoan` (DAU = 9, thêm tài khoản thì 10) | `server/tests/admin_m11b.rs:462` |
| AD21.2 | Đủ (hành vi sẵn có) | máy chủ: `ad21_2_giay_hieu_luc_uu_tien_doi_soat_roi_bao_cao_roi_quan_sat_va_nhan_nguon` | `server/tests/admin_m11b.rs:404` |
| AD21.4 | Đủ (hành vi sẵn có) | máy chủ: `ad21_4_chi_phi_m12_khoang_uoc_tinh_delta_va_phan_tram_so_voi_cung_khung_gio_hom_qua` (5400 giây so 3600 giây: khoảng 180000 đến 360000, tham chiếu 120000 đến 240000, delta 120000, 50,0%) | `server/tests/admin_m11b.rs:435` |
| AD21.7 | Đủ, đã sửa mã | UI: backend mô phỏng thì tiêu đề, ghi chú vẫn nói "mô phỏng"; backend thật thì banner blocked_v1 ghi "Máy chủ thật đang chặn" | `server/ui-test/m11b.mjs:123` |
| AD22.2 | Đủ, đã sửa mã | UI: cột hôm nay có `stroke-dasharray` (nét đứt) và tooltip "chưa trọn ngày, đến hh:mm UTC" theo giờ thật (trước đây cố định 16:27) | `server/ui-test/m11b.mjs:174` |
| AD22.4 | Đủ, đã sửa mã | UI: khung 90 ngày để trống phần trước ngày có dữ liệu đầu tiên (không điền 0), tooltip "mới có từ dd/mm/yyyy UTC", ghi chú nêu đúng số ngày (trước đây cố định "35 ngày") | `server/ui-test/m11b.mjs:180` |
| AD22.7 | Đủ | UI: đầu trang ghi "00:00 UTC = hh:mm giờ của bạn (Maputo, UTC+2)"; mọi tooltip cột có "UTC" | `server/ui-test/m11b.mjs:170` |
| AD22.8 | Đủ | UI: cả 5 biểu đồ trục tung có nhãn thấp nhất là 0, không có nhãn âm | `server/ui-test/m11b.mjs:176` |
| AD23.4 | Đủ, đã sửa mã | UI: chi phí tăng ra mũi tên ▲, chữ "tăng", dấu +, màu bất lợi (`t-bad`); giảm ra ▼, dấu -, `t-good`; giây dùng (polarity caution) trung tính. Giả lập `/analytics/summary` | `server/ui-test/m11b.mjs:196` |
| AD23.5 | Đủ, đã sửa mã | UI: ngày so sánh `data_status` khác `complete` thì mờ (`muted`, độ mờ nhỏ hơn 1), không tô màu tốt hay xấu, có nhãn "so với ngày chưa trọn hoặc số tái dựng" | `server/ui-test/m11b.mjs:208` |
| AD24.4 | Đủ (hành vi sẵn có) | máy chủ: `ad24_4_doanh_thu_thu_cong_va_kich_ban_la_hai_dong_rieng_khong_co_tong_cong_gop` (R1 thủ công 5.000.000 và R2 kịch bản 9.990.000 cùng tháng là hai dòng riêng, khác nhãn, không con số nào bằng tổng 14.990.000 ở bất kỳ đâu trong phản hồi, biên lợi nhuận tách hai dòng) | `server/tests/admin_m11b.rs:495` |

Tổng: 23 dòng (AD24.4 đã có dòng ở lượt sửa này): 21 đạt, 2 chưa làm được (AD07.7, AD09.4).

## 2. Mã nguồn đã sửa vì test lộ ra thiếu (nêu rõ)

Máy chủ (`server/src/admin/mod.rs`, `read.rs`, commit `e5c2011`):
- AD17.3: `sweep()` chưa dọn nhật ký đăng nhập thất bại quá 30 ngày. Đã thêm.
- AD13.5: `secrets_status` chưa có quyền tệp và ngày sửa. Đã thêm `file_mode_ok`, `file_modified_on`, vẫn không lộ giá trị, độ dài hay băm.
- AD15.6: `/alerts/events` chưa cho biết sự cố gửi thất bại hết lượt. Đã thêm `delivery_failed`.

Giao diện (`server/admin-ui`):
- `live.js` `polish()`: trước đây luôn đổi "MÔ PHỎNG" thành "DỮ LIỆU THẬT" kể cả khi backend giả lập (AD10.7, AD21.7). Nay theo `X.backend`.
- `live.js`: banner toàn cục `#gbanner` (sự cố K, sự cố C, không gửi được cảnh báo, blocked_v1 đang bật), nạp `/alerts/events?active=true`.
- `live.js` `fillTrend`, `screens-c.js`: ngày trước ngày dữ liệu đầu tiên để trống thay vì 0; giờ trong tooltip hôm nay và số ngày ở ghi chú 30/90 ngày lấy theo dữ liệu thật thay vì chữ cố định.
- `render.js`: `healthIndicators()` (11 chỉ báo a đến k có trạng thái chữ, biểu tượng, giờ cập nhật); `anDelta()` (mũi tên, dấu, màu theo polarity, mờ khi chưa trọn). `style.css` thêm lớp `.hind`, `.dl.muted`.
- Hai tệp kiểm cũ chỉnh theo hành vi mới đúng: `ui-test/controls.mjs` chỉ coi chữ "MÔ PHỎNG" là nhãn giả khi backend là THẬT (backend giả lập thì nhãn đó là đúng, đó chính là AD10.7); `tests/admin_read.rs` thêm 2 URL mới vào bộ fixture của `smoke.mjs`.

## 3. Mỗi test mới có đỏ khi bỏ tính năng không

Đột biến một chỗ rồi chạy test, sau đó khôi phục tệp gốc (đã kiểm `git diff` chỉ còn thay đổi hợp lệ).

| Đột biến | Kết quả |
|---|---|
| AD17.3: đổi 30 ngày thành 3000 ngày trong `sweep()` | `ad17_3...` ĐỎ (`admin_m11b.rs:334`) |
| AD15.6: `delivery_failed` luôn false | `ad15_6...` ĐỎ (`admin_m11b.rs:559`) |
| AD13.5: `file_mode_ok` luôn null | `ad13_5...` ĐỎ (`admin_m11b.rs:374`) |
| AD10.7/AD21.7: `simulated = false` | ĐỎ 3 (cả 3 vai) |
| AD06.4/AD15.11/AD15.6: tắt khối banner toàn cục | ĐỎ 21 |
| AD23.4: đảo màu theo polarity | ĐỎ 6 |
| AD23.5: bỏ nhánh mờ khi chưa trọn | ĐỎ 3 |
| AD13.1: bỏ `healthIndicators()` | ĐỎ 12 |
| AD22.4: điền 0 thay vì để trống | ĐỎ 3 (ghi chú số ngày thật) |
| AD22.2: tooltip giờ cố định 16:27 | ĐỎ 3 |
| AD12.2: ngưỡng banner 80 thành 95 | ĐỎ 3 |

Đột biến bổ sung (lượt sửa nghiệm thu), cũng khôi phục tệp gốc sau mỗi lần (`git status` sạch):

| Đột biến | Kết quả |
|---|---|
| AD03.6: ngưỡng trigger xoá `366*86400` thành `1*86400` (migration 0004) | `ad03_6...` ĐỎ (`admin_m11b.rs:298`, xoá dòng 300 ngày không còn bị chặn) |
| AD20.1: `w.dau = people.len()` thành `w.dau = w.qual` (đếm lease thay vì tài khoản) | `ad20_1...` ĐỎ (`admin_m11b.rs:477`, 15 khác 9) |
| AD21.2: view `v_lease_eff` gán nhãn `reported` cho nhánh provider | `ad21_2...` ĐỎ (`admin_m11b.rs:414`) |
| AD21.4a: `cost_micro` chia 7200 thay vì 3600 | `ad21_4...` ĐỎ (`admin_m11b.rs:445`, khoảng 0,18 đến 0,36 sai) |
| AD21.4b: `delta_basis` "high" thành "low" | `ad21_4...` ĐỎ (`admin_m11b.rs:448`) |
| AD24.4a: doanh thu kịch bản cộng thêm số thu thủ công | `ad24_4...` ĐỎ (`admin_m11b.rs:513`) |
| AD24.4b: nhãn R1 thủ công đổi thành nhãn ước tính | `ad24_4...` ĐỎ (`admin_m11b.rs:515`) |
| AD10.5: ô tỉ lệ hiện `?` thay vì `n%` (tai-khoan, han-muc) | `m11b.mjs:160` ĐỎ ở 3 vai (4 kiểm tra mỗi vai tách theo màn) |
| AD22.7: bỏ phần quy đổi "giờ của bạn (Maputo, UTC+2)" khỏi `UTCNOTE` | `m11b.mjs:170` ĐỎ cả 3 vai |
| AD22.8: nhãn trục tung trừ 7 (không bắt đầu từ 0) ở 3 tệp vẽ biểu đồ | `m11b.mjs:176` ĐỎ cả 3 vai (nhãn -7, -6...) |

Hết mục nào chưa đột biến: không còn (cả 21 AC đã đo có bằng chứng đỏ).

## 4. Bằng chứng chạy

- `cargo test --workspace --no-fail-fast`: 2252 passed, 0 failed, 6 ignored (M11a là 2244, thêm 8). Nhật ký: `/tmp/m11b/test2.log` (lần cuối, sau mọi sửa).
- `cargo clippy --workspace --all-targets`: 0 cảnh báo. Nhật ký: `/tmp/m11b/clippy2.log`.
- Playwright 3 vai trên máy chủ loopback thật:
  - `smoke.mjs`: 52 lần mở, 0 lần có vấn đề.
  - `write.mjs`: 43 PASS, 0 hỏng.
  - `controls.mjs`: 1540 điều khiển, 0 điều khiển giả hay hỏng (lần đầu có 48 "nhãn giả" do quy tắc cũ, đã chỉnh như mục 2).
  - `audit.mjs`: 21 PASS, 0 hỏng.
  - `m10.mjs`: 19 PASS. `m11a.mjs`: 56 PASS. `m11b.mjs`: 114 PASS, 0 hỏng.
  - Lỗi JS: mỗi kịch bản kiểm "khong co loi JS", 0 lỗi.
- Quét bí mật: xem mục 5.

## 5. Quét bí mật và main

Quét diff tìm secret, api key, khoá riêng, token Google (GOCSPX, ya29): sạch; một dòng khớp chữ `secrets_status` chỉ là tên biến trong `render.js`. `main` vẫn là `f1095aa0` (đã kiểm `git rev-parse main`).

## 6. Việc để lại cho chủ

- Duyệt báo cáo này và các commit rồi quyết định merge.
- Đo AD07.7 (đường backend thật) và AD09.4 (phía app).
- Huỷ thẻ cũ t_5ac717791f09 ở trang Nhiệm vụ.
- Còn một chỗ lệch cũ, ngoài 23 AC: màn Tổng quan vẫn còn nhãn cứng "N hôm nay (07/12, đến 18:27)" ở chú giải biểu đồ và tiêu đề cột "N 07/12" (mẫu mockup). Chưa sửa vì không thuộc 23 AC.
