---
type: bao-cao
project: recorder-live-translate-v3
task: t_0ac3fb265c8b
created: 2026-12-09
---

# Báo cáo merge main 09/12/2026 (Cổng 2: lệnh "ok merge hết đi nhé" lúc 21:20)

## 1. Kết quả

- `main` trước: `f1095aa08d42fe92bb51a8a4df90757b9876d8f4` (đã kiểm `origin/main` và `main` đều bằng hash này trước khi làm).
- `main` sau (ccuối chuỗi merge): `85f09b30a29f68b563eb364fb4a4a645dabbfe58`. Báo cáo này nằm ở một commit docs đẩy lên sau đó (xem `git log`).
- Làm trong worktree sạch `/Volumes/Node/rlt-integration-main-0912`, nhánh `integration/main-0912` tạo từ `origin/main`. `git merge --ff-only` vào main rồi `git push origin main` (`f1095aa..85f09b3`), không force push.
- Không deploy, không mở công khai dashboard, không bật công tắc Soniox, không gọi Soniox hay Google thật (test chạy offline với bản giả).

## 2. Nhánh nào vào, nhánh nào bỏ

| Thứ tự | Nhánh | Căn cứ | Kết quả |
|---|---|---|---|
| 1 | `feat/soniox-chan-chi-tieu` (eefea78) | `docs/review-soniox-chan-chi-tieu.md`: PASS có điều kiện | **Vào** (70b285e). Merge sạch. |
| 2 | `feat/ip-that-8787` (4867901, xếp chồng lên 1) | `docs/review-truoc-merge-0912.md` mục A: PASS | **Vào** (797664a). Merge sạch. |
| 3 | `feat/admin-dashboard` (be20e08) | `projects/rlt-admin-dashboard/docs/review-dashboard-quan-tri-vong-4.md`: PASS | **Vào** (85f09b3). 3 file xung đột, đã giải (mục 3). |
| 4 | `feat/tai-khoan-web` (2889ee6) | `docs/review-truoc-merge-0912.md` mục B: **FAIL** | **BỎ.** |

Vì sao bỏ `feat/tai-khoan-web`: reviewer kết luận FAIL vì (a) bản sửa lỗi Critical C-1 (deadlock `accept_terms`), dùng thử 600 giây, ghi `created_via`, bỏ route xoá web chỉ nằm trong cây làm việc `/Volumes/Node/rlt-tai-khoan-web` (16 file sửa, CHƯA commit), commit `2889ee6` vẫn mang lỗi cũ; (b) xung đột thật với main ở `config.rs` (6 khối) và `http.rs` (5 khối). Em kiểm lại lúc chạy: HEAD nhánh vẫn `2889ee6`, cây làm việc vẫn 16 file chưa commit. Em không commit hộ bản sửa của người khác (ngoài phạm vi, và bản sửa chưa qua review ở dạng commit). Cần developer commit bản sửa vào nhánh, rebase lên main mới (giữ cả phía `RLT_TRUST_CF_CONNECTING_IP` của main lẫn cơ chế IP web), rồi reviewer duyệt lại. Lưu ý thêm: nhánh này và `feat/admin-dashboard` cùng đặt tên migration `0004`, khi gộp phải đánh số lại.

Không đụng tới các nhánh bị cấm: `feat/docs-core`, `feat/javis-sync`, `db/speaker-labels-ai-docs`, `release/prep-1-*`, `test/ban-thu-2`, `spike/pause-billing`, `feat/macos-native`.

## 3. Xung đột đã giải (merge `feat/admin-dashboard`, commit 85f09b3)

Nguyên nhân chung: admin-dashboard dựng từ `cdb5f80` và có bản riêng của `client_ip` / `RLT_TRUST_CF_CONNECTING_IP` (commit 558f8c5), trong khi main đã có bản tương đương (b228737) cộng thêm phần F20 (ip-that) và Soniox. Quy tắc: giữ cả hai phía, khi hai phía trùng ý thì giữ bản đủ hơn của main.

`server/src/config.rs` (2 khối):
1. `impl Debug for Config`: giữ cả `.field("trust_cf_connecting_ip", ...)` (phía admin) và `.field("allowed_emails", ...)` (hai phía có).
2. `from_env()`: giữ phía main (`soniox_issue_enabled`, `soniox_max_session_seconds`, `soniox_max_concurrent`) cộng đọc `RLT_ACCOUNT_ALLOWED_EMAILS_FILE` (cả hai phía có, không nhân đôi).

`server/src/http.rs` (4 khối):
1. Hàm `client_ip`: giữ phía main (có thêm `rate_key_ip` gộp IPv6 /64 của F20; phía admin chỉ có `client_ip`, giống hệt).
2. Vòng đọc header: giữ phía main (đếm `cf_count` để chống tiêu đề `CF-Connecting-IP` lặp).
3. Tính `peer`: giữ phía main (`client_ip(...).map(rate_key_ip)` sau khi bỏ tiêu đề lặp).
4. Cuối file: giữ hàm `serve_admin` (phía admin, cổng 8788 chỉ loopback) và module test `client_ip_tests` bản đủ của main (có test `rate_key_groups_ipv6_by_64_and_unmaps_v4`); bỏ bản test cũ ngắn hơn của admin.

`server/src/service.rs` (1 khối): `login_inner` giữ phía admin vì là tập cha của phía main: có `*verified_email = Some(claims.email.clone());` cộng kiểm `email_allowed` (cả hai phía có kiểm này).

## 4. Test và clippy sau từng nhánh (output thật, file gốc trong `/tmp/m0912/`)

Lệnh: `cargo test --offline --workspace --no-fail-fast` và `cargo clippy --offline --workspace --all-targets -- -D warnings`.

| Sau nhánh | Commit | cargo test --workspace | clippy -D warnings |
|---|---|---|---|
| soniox-chan-chi-tieu | 70b285e | 91 nhóm `test result: ok`, **2026 passed, 0 failed**, exit 0 | `Finished dev profile`, CLIPPY_EXIT=0 |
| ip-that-8787 | 797664a | 92 nhóm, **2034 passed, 0 failed**, exit 0 | `Finished dev profile`, CLIPPY_EXIT=0 |
| admin-dashboard | 85f09b3 | 105 nhóm, **2330 passed, 0 failed**, exit 0 | `Finished dev profile`, CLIPPY_EXIT=0, 0 cảnh báo |

Trích đuôi file thật: `TEST_EXIT=0` ... `CLIPPY_EXIT=0` (ba lần). `ignored` là 7 ở cả ba lần (không đổi).

`npm run test:unit` và `npm run test:i18n`: không chạy vì diff `f1095aa..85f09b3` không đụng `src/` hay `package.json`; chỉ có `server/`, `docs/` và hai file Rust `crates/rlt-account/src/client.rs`, `crates/rlt-account/tests/flow.rs` (đã nằm trong `cargo test --workspace`). Playwright của dashboard (`server/ui-test/*.mjs`) em không chạy lại, dựa vào kết quả vòng 4 của reviewer (52/43/1540/21/19 và m11a-c, 0 hỏng).

## 5. Cấu hình mặc định an toàn

- `RLT_SONIOX_ISSUE_ENABLED`: mặc định tắt (`config.rs`: `soniox_issue_enabled: false`; chỉ `1/true/yes/on` mới bật). Không đổi.
- `RLT_WEB_ENABLED`: không có trong main vì `feat/tai-khoan-web` không được merge.
- Dashboard quản trị chỉ chạy khi có cấu hình `RLT_ADMIN_*` (bind loopback 8788); merge không bật gì. Nghe công khai vẫn cần Cloudflare Access và các bước ở `docs/bao-cao-m10.md`, việc của chủ.

## 6. Trạng thái CI (`gh run list`, lúc 21:5x ngày 09/12)

```
completed success  Merge feat/admin-dashboard ...   auto-tag  main push 48389552511  13s
queued             Merge feat/admin-dashboard ...   ci        main push 48389552463  (job windows: X sau 11s, bước Run actions/checkout@v4, git exit 128; job rust: đang chạy/hàng đợi)
completed success  docs: bao cao gop integration/main-0812 ...  auto-tag  main push 48337031677
completed failure  docs: bao cao gop integration/main-0812 ...  ci        main push 48337031623  15m4s
```

Ghi chú trung thực: CI trên `f1095aa` (trước khi merge) đã đỏ sẵn, job `windows` hỏng ngay bước `actions/checkout@v4` (git exit 128) và hai job `web`, `rust` bị huỷ sau 15 phút. Lần chạy cho 85f09b3 cũng hỏng đúng bước checkout của job windows sau 11 giây, tức là lỗi hạ tầng/checkout có từ trước, không phải do mã vừa merge (mã đã xanh ở máy: mục 4). Kết quả cuối của job `rust` chưa có lúc ghi báo cáo; cần chủ hoặc developer xem lại `gh run view 48389552463`.

## 7. Việc để chủ

- Deploy máy chủ, mở công khai dashboard, bật công tắc Soniox: chưa làm, chờ chủ. Điều kiện bật Soniox ở mục 9 của `docs/review-soniox-chan-chi-tieu.md` (2 điều kiện bắt buộc của chủ).
- `feat/tai-khoan-web`: cần developer commit bản sửa, rebase, reviewer duyệt lại (mục 2).
- Điều tra lỗi checkout của job windows trong CI (git exit 128), có từ trước merge này.
- V4-03 của reviewer: `docs/adr-dashboard-quan-tri.md` (mục 28) vẫn chưa theo dõi bằng git ở repo gốc, merge này không mang theo.
