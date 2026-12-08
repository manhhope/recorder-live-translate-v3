# Báo cáo M11a (nhánh feat/admin-dashboard, chưa merge, chưa deploy)

Commit: trước `bb29f82`, sau `5d6843f` (4 commit: 2871577, 7228df6, 7cd40ec, 5d6843f). `main` không đổi: `f1095aa0`.

| AC | Trạng thái | Test | Mã nguồn |
|---|---|---|---|
| AD05.5 | xong | `ad05_5_kho_danh_sach_loi_tu_choi_dang_nhap_va_mo_canh_bao_khan` | server/src/admin/alerts.rs:558, admin/mod.rs:400 |
| AD09.2 | xong | `ad09_2_capacity_full_24h_dem_dung_so_lan_bi_tu_choi_vi_day`; Playwright m11a | src/lease.rs:432, admin/read.rs:254,541; admin-ui/render.js:82 |
| AD11.6 | xong | `ad11_6_nhap_so_du_soniox_uoc_tinh_con_lai_...`; Playwright m11a | admin/read.rs:192; admin-ui/live.js (balance.edit) |
| AD13.2 | xong | Playwright m11a (healthAt tăng, healthMs=15000) | admin-ui/live.js:734; render.js:115 |
| AD14.7 | xong | `ad14_7_loc_tai_khoan_da_dung_tu_80_phan_tram_han_muc`; Playwright m11a | admin/read.rs:352; admin-ui/live.js:200 |
| AD20.5 | xong, kiểm giới hạn | Playwright m11a (chặn phản hồi null) | admin-ui/render.js:88 |
| AD21.3 | xong | `ad21_3_ky_tron_nguon_tra_ty_le_tung_nguon_khong_tron_ngam`; Playwright | admin/analytics.rs:575; render.js:94 |
| AD23.7 | xong | `ad23_7_so_lieu_co_computed_at_...`; Playwright (121 s, 119 s) | admin-ui/live.js:256; render.js:100 |
| AD12.9 | để chủ | không làm | |

## Bằng chứng
- `cargo test --workspace --no-fail-fast`: 2244 passed, 0 failed, 6 ignored.
- `cargo clippy --workspace --all-targets`: 0 cảnh báo.
- Playwright 3 vai: smoke 52 lượt mở 0 lỗi; write 43 kiểm 0 hỏng; controls 1540 nút 0 giả, 0 hỏng; m11a đạt hết; 0 lỗi JS.
- Migration trên bản sao DB: lên v6 (bảng có, integrity ok), lùi v5 (bảng mất, integrity ok), `.schema` trùng bản trước 0006. Test `down_0006_ve_dung_schema_sau_0005` cũng đạt.
- Quét secret trên diff: chỉ trùng tên giả trong test (mock), không có giá trị thật.

## Nói thẳng
- AD20.5: máy chủ luôn có nguồn (tombstone) nên trường hợp "không có nguồn" chỉ kiểm được bằng Playwright chặn phản hồi trả null, chưa có dữ liệu thật tạo ra nó.
- AD12.9 là việc của chủ, không làm. Không merge, push, deploy; không đụng Cloudflare hay cổng 8788.
- `docs/chay-thu-admin-bao-cao.md` và `review-dashboard-quan-tri-vong-2.md` đang untracked từ trước, không thuộc commit của em.
