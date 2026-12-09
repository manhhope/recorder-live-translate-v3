# Báo cáo M11c (Dev Lead Backend), 09/12/2026

Nhánh `feat/admin-dashboard`. Trước: `326d2a4`. Sau: xem `git log` (3 commit mã: `0f3189a`, `81e61ea`, `d52e695`, cộng commit tài liệu cuối). Chưa merge, chưa push, chưa deploy, không đụng Cloudflare hay cổng 8788. `main` vẫn là `f1095aa08d42fe92bb51a8a4df90757b9876d8f4`. Schema không đổi nên không có migration.

## Kết quả theo mục

| Mục | Trạng thái | Test (file:dòng) |
|---|---|---|
| R3-01 AD06.4 | Xong: backend thật + blocked_v1 TẮT phát sự cố K bền (R-19 `blocked_v1_off`) và banner Khẩn ở mọi màn, hết khi bật lại; cờ BẬT hoặc backend giả lập thì không có | `server/tests/admin_m11c.rs:303`, `:335`, `:346`; `server/ui-test/m11c.mjs:99-115` |
| R3-02 AD13.1 | Sửa lời báo cáo, không làm thêm đo lường: 6/11 chỉ báo đo thật, 5/11 hiển thị "chưa đo được" (không bịa số). Bản m11b ghi "Đủ" là quá lời; trạng thái đúng là **Một phần (6/11)**. Đo 5 chỉ báo còn lại để M12 nếu chủ muốn | `server/ui-test/m11b.mjs:145`, `docs/bao-cao-m9.md:156` |
| R3-03 AD23.4 | Xong: ngưỡng 5% (`FLAT_PCT_TENTHS=50`), `trend_1d/7d`, UI "▬ không đổi" | `admin_m11c.rs:358`; `m11c.mjs:139-153` |
| R3-04 AD21.4 | Xong: `delta_low_1d/7d_micro_usd`, UI hiện "+thấp đến +cao" | `admin_m11c.rs:379`; `m11c.mjs:156-161` |
| R3-05 AD15.6 | Xong: một dòng nhật ký vận hành khi gửi thất bại hết lượt, không lộ địa chỉ | `admin_m11c.rs:412` |
| R3-06 | Xong: ADR mục 28 (ngoài repo worktree, `recorder-live-translate-v3/docs/adr-dashboard-quan-tri.md`) và `lien-lac-lead.md` | tài liệu |
| R3-07 | Xong: bỏ giờ cứng "18:27", dải "Cập nhật" dùng giờ thật | `m11c.mjs:131-137` |
| R3-08 | Xong: banner làm mới mỗi 15 giây trên mọi route, không cần điều hướng | `m11c.mjs:117-128` |
| R3-09 AD20.5, AD10.5 | Xong: cột đã xóa không nguồn là `null` (không phải 0); 100% và 111% đỏ; chưa có hạn mức thì "chưa có hạn mức" | `server/tests/admin_analytics.rs:796`; `m11c.mjs:164-184` |
| R3-10 S-03, S-05 | Xong, chỉ runbook (ADR 28.3), không đổi mã | ADR mục 28.3 |
| S-01 | Xong: R18 bỏ `trial_seconds`, trường lạ 400 | `admin_m11c.rs:451` |
| S-02 | Xong: công khai không tin CF-Connecting-IP thì lỗi khởi động, trừ cờ `RLT_ADMIN_ALLOW_PUBLIC_WITHOUT_CF_IP` | `admin_m11c.rs:475` |
| S-04 | Xong ở tài liệu: ADR P2, C9, 26.10 bước 3 cho phép PUT và DELETE; tên biến `RLT_ADMIN_TRUST_CF_CONNECTING_IP` đã sửa | ADR dòng 1403, 1434, 1484, 1496 |

Sửa kèm: `admin_m6.rs` (y01) thêm hai khóa `delta_low_*` vào danh sách cho phép (chi phí của chính ta, không phải doanh thu); `admin_m10.rs` cấu hình mẫu đặt `allow_public_without_cf_ip: true`; `admin_write.rs` bỏ `trial_seconds` khỏi test R18; `m11b.mjs` đảo kiểm tra cũ theo spec.

## Bảng đột biến R3-01 (gỡ tính năng thì test đỏ)

| Đột biến | Kết quả |
|---|---|
| `alerts.rs` R-19: `real && !blocked` đổi thành `real && blocked` | Rust: 2/3 test R3-01 ĐỎ |
| `live.js:690` tắt banner (`if (false && off)`) | Playwright m11c: 15 FAIL (banner Khẩn ở 4 màn, 3 vai) |

Hoàn nguyên cả hai sau khi thử (`git status` sạch cho `live.js`).

## Bằng chứng chạy

- `cargo test --workspace --no-fail-fast`: lần 1 có 1 lỗi (y01, nêu trên), sau sửa `admin_m6` 34 passed 0 failed. Tổng trước sửa: 2260 passed, 1 failed, 6 ignored; sau sửa y01 thành 2261 passed, 0 failed, 6 ignored (nền 2252, không giảm).
- `cargo clippy --workspace --all-targets`: 0 cảnh báo.
- Playwright (`PLAYWRIGHT_DIR=/Volumes/Node/rlt-review/r2`): smoke 52 lần mở, 0 vấn đề; write 43/0 hỏng; controls 1540 điều khiển, 0 giả/hỏng; audit 21/0 hỏng; m10 19/0 hỏng; m11a, m11b, m11c "TẤT CẢ ĐẠT" (m11c 69 PASS); texts 17/17. 0 lỗi JS ở mọi bộ.
- Quét bí mật trên diff `326d2a4..HEAD`: chỉ có tên mô phỏng trong test (`ADMIN_SECRET`, `secret_files`), không có giá trị thật.

## Chưa làm, dành cho chủ
- Đo thật 5 chỉ báo AD13.1 còn lại (M12 nếu cần).
- Nhật ký vận hành là log tiến trình (stderr) cộng vòng đệm trong bộ nhớ cho test; chưa có tệp log bền.
- Review vòng 4, Cổng 2, merge, push, deploy, kiểm tay trên backend thật.
