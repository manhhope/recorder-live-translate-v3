# Báo cáo merge release/prep-1 vào main

Ngày 2026-12-07. Repo `recorder-live-translate-v3`, worktree merge `/Volumes/Node/rlt-merge-final-main`, worktree test nhánh `/Volumes/Node/rlt-release-prep`.

## Kết luận

**ĐÃ MERGE** `release/prep-1` vào `main` bằng merge commit hai cha, đã push `main` lên `origin`. Không tag, không phát hành, không xoá nhánh, không đụng nhánh .NET.

- Hash `main` trước (origin/main): `8441ae2d823064abcb64361ae4852be47521f140` (8441ae2).
- Hash `main` sau (merge commit): `60ae4d83a7fd8224bd80638eddb6d866fabd68b1` (60ae4d8). `origin/main` = `60ae4d8` sau khi push, đẩy kiểu fast-forward (`8441ae2..60ae4d8`), không force.
- Hai cha của merge commit: `750797e` (cha thứ nhất, xem ghi chú dưới) và `64da4a4` (đỉnh `release/prep-1`).
- Cây (tree) của `main` sau merge trùng khít `release/prep-1` (`git diff release/prep-1 main` rỗng).

### Ghi chú cần chủ biết: commit 750797e có sẵn trên main cục bộ

Trước khi tôi bắt đầu, nhánh `main` cục bộ (worktree `/Volumes/Node/rlt-merge-final-main`) đã đi trước `origin/main` một commit chưa push: `750797e` "Merge branch 'release/prep-1' into main", tạo lúc 09:12 bởi một lượt chạy trước. Commit đó gộp `8f9d229` (bản 13 nhánh của `release/prep-1`), vốn là tổ tiên của đỉnh nhánh hiện tại. Tôi không đặt lại (reset) `main` vì sẽ vứt một commit chưa push của người khác. Tôi merge đỉnh `release/prep-1` chồng lên đó. Hệ quả: lịch sử `main` có hai merge commit liên tiếp từ cùng một nhánh (`750797e`, rồi `60ae4d8`); không có squash hay rebase. Khi push, cả hai lên `origin/main` cùng lúc (`8441ae2..60ae4d8`).

## 1. Kết quả đọc hai tài liệu điều kiện

| Tài liệu | Kết quả |
|---|---|
| `docs/review-prep-ux2-tacgia.md` | Reviewer độc lập: **PASS**. Duyệt `release/prep-1` HEAD `33f2cf7`, không có mục chặn (🔴), chạy lại toàn bộ lệnh kiểm: cargo 1795 passed, test:unit 279, i18n 14, api 7, release 11, Playwright chromium 719 + chromium-win 73 passed (204 skipped là `ux-shots.spec.ts`, đúng thiết kế), check:caps 171 lệnh khớp, scan:i18n 0 chuỗi cứng, axe 23 passed. Không mất test so với bản 13 nhánh. |
| `docs/release-prep-1-bao-cao.md` | Test xanh: 9/9 lệnh mã thoát 0 (bản 13 nhánh) và bản mục 8 (15 nhánh, thêm `work/tac-gia-hope`, `feat/ux-2`) được reviewer chạy lại, xanh. Còn lại chỉ là việc của chủ (Cổng 2, phát hành, máy Windows thật). |

Reviewer PASS và test xanh, nên điều kiện dừng không xảy ra, tiếp tục merge.

## 2. Bước 1: NOTICE và cảnh báo authors

- `node scripts/gen-notice.mjs` chạy trong `/Volumes/Node/rlt-release-prep`: in `NOTICE: 416 crates, 52 npm packages`. So với NOTICE đang commit, khác biệt duy nhất là kết thúc dòng (CRLF/LF) ở vài khối; `git diff --ignore-space-at-eol --stat` rỗng. Tôi chạy thêm `cargo license` cho Windows x86_64 và macOS aarch64 và so với `third-party/*.tsv`: chỉ khác dòng crate nội bộ `rlt-account`, mà `gen-notice.mjs` loại (regex `^rlt-`). Kết luận: NOTICE đã khớp lock cuối về nội dung, nên **không commit thay đổi NOTICE** (đã `git checkout NOTICE` để khỏi tạo nhiễu CRLF).
- Cảnh báo `unused field authors in workspace.package` (`Cargo.toml:9`): sửa bằng một dòng `authors.workspace = true` trong `src-tauri/Cargo.toml` (crate ứng dụng `rlt-app`). Giữ nguyên `authors = ["ManhHope"]`. Sau sửa, `cargo clippy --workspace --all-targets -- -D warnings` không còn dòng `warning`.
- Commit `64da4a4` trên `release/prep-1`: sửa `src-tauri/Cargo.toml` và thêm `docs/review-prep-ux2-tacgia.md` (tệp của reviewer đang chưa theo dõi). `64da4a4` là đỉnh `release/prep-1` đã kiểm và đã merge.

## 3. Bước 2: test ở đỉnh release/prep-1 (64da4a4)

Chạy bằng `/tmp/mm-logs/run.sh` (từng lệnh một, Playwright mỗi project một cổng riêng: chromium 4821, chromium-win 4822). Log: `/Volumes/Node/rlt-merge-final-logs/mm/prep1-64da4a4/`. Sau khi chạy đã `git checkout -- test/e2e/screenshots` để khôi phục ảnh chụp Playwright ghi đè; `git status` sạch.

| Lệnh | Mã thoát | Output thật |
|---|---|---|
| `cargo test --workspace` | 0 | 78 nhóm, `1795 passed; 0 failed; 6 ignored` (cộng dòng `test result`) |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 | `Finished dev profile [unoptimized + debuginfo] target(s) in 0.69s`, 0 cảnh báo |
| `npm run test:unit` | 0 | `tests 279, pass 279, fail 0, skipped 0` |
| `npm run test:i18n` | 0 | `tests 14, pass 14, fail 0, skipped 0` |
| `npm run test:api` | 0 | `tests 7, pass 7, fail 0, skipped 0` |
| `npm run test:release` | 0 | `tests 11, pass 11, fail 0, skipped 0` |
| `RLT_E2E_PORT=4821 npx playwright test --project=chromium` | 0 | `719 passed (1.5m)`, `204 skipped`. 2 dòng ✘ là `known-bugs.spec.ts` P-02, P-06: `test.fail()` có chủ ý, tính vào passed |
| `RLT_E2E_PORT=4822 npx playwright test --project=chromium-win` | 0 | `73 passed (12.3s)` |
| `npm run check:caps` | 0 | `OK: 171 lenh goi tu api.ts, 171 nam trong manifest va deu duoc cap quyen` (kèm 6 dòng OK về quyền) |
| `npm run scan:i18n` | 0 | `Quet 163 tep trong src/ (bo qua locales, i18n)`, `So chuoi cung tim thay: 0` |

## 4. Bước 3: merge

```
cd /Volumes/Node/rlt-merge-final-main      # worktree của main
git merge --no-ff release/prep-1           # merge commit, không squash, không rebase, không force push
```

`git log -1 --format='%H %p' main` -> `60ae4d83a7fd8224bd80638eddb6d866fabd68b1 750797e... 64da4a4...` (hai cha). Không xung đột.

## 5. Bước 4: test trên main rồi push

Chạy trên `main` tại `60ae4d8`. Log: `/Volumes/Node/rlt-merge-final-logs/mm/main2-60ae4d8/`. Cổng Playwright 4841 (chromium) và 4842 (chromium-win).

**Lần chạy đầu trên main (log `main-lan1-do-thieu-axe/`) đỏ ở Playwright chromium (mã thoát 1).** Nguyên nhân là môi trường, không phải mã: `node_modules` của worktree main dựng trước merge nên thiếu `@axe-core/playwright` (devDependency mới của `feat/ux-2`), lỗi `Cannot find package '@axe-core/playwright' imported from .../ux-2-a11y-axe-tab-motion.spec.ts`. Tôi chạy `npm ci` (theo `package-lock.json`, không đổi tệp theo dõi) rồi chạy lại **toàn bộ** 10 lệnh; lần này xanh hết:

| Lệnh | Mã thoát | Output thật |
|---|---|---|
| `cargo test --workspace` | 0 | 78 nhóm, `1795 passed; 0 failed; 6 ignored` |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 | `Finished dev profile ... in 0.69s`, 0 cảnh báo |
| `npm run test:unit` | 0 | `tests 279, pass 279, fail 0, skipped 0` |
| `npm run test:i18n` | 0 | `tests 14, pass 14, fail 0, skipped 0` |
| `npm run test:api` | 0 | `tests 7, pass 7, fail 0, skipped 0` |
| `npm run test:release` | 0 | `tests 11, pass 11, fail 0, skipped 0` |
| `RLT_E2E_PORT=4841 npx playwright test --project=chromium` | 0 | `719 passed (1.5m)`, `204 skipped` |
| `RLT_E2E_PORT=4842 npx playwright test --project=chromium-win` | 0 | `73 passed (12.2s)` |
| `npm run check:caps` | 0 | `OK: 171 lenh goi tu api.ts, 171 nam trong manifest ...` |
| `npm run scan:i18n` | 0 | `Quet 163 tep trong src/ ...`, `So chuoi cung tim thay: 0` |

Push: `git push origin main` (không `--force`) -> `8441ae2..60ae4d8  main -> main`. Sau `git fetch`, `origin/main` = `main` = `60ae4d83a7fd8224bd80638eddb6d866fabd68b1`.

## 6. Việc không làm (đúng yêu cầu)

- Không tag: `git ls-remote --tags origin` chỉ có `v3.0.4`, `v3.0.5` đã có từ trước; không thêm tag nào.
- Không xoá nhánh nào. Nhánh `release/prep-1` giữ nguyên (đỉnh `64da4a4`), các nhánh thành phần giữ nguyên.
- Không đụng nhánh .NET.
- Không phát hành.

## 7. Lệnh hoàn tác

Hoàn tác merge `60ae4d8` (giữ lịch sử, tạo commit đảo):

```
git revert -m 1 60ae4d83a7fd8224bd80638eddb6d866fabd68b1
```

`-m 1` giữ cha thứ nhất (`750797e`), bỏ phần mà `release/prep-1` (`64da4a4`) thêm vào. Lưu ý: `750797e` cũng là một merge của cùng nhánh (bản 13 nhánh). Muốn trả `main` về đúng `8441ae2`, cần hoàn tác cả hai theo thứ tự:

```
git revert -m 1 60ae4d83a7fd8224bd80638eddb6d866fabd68b1
git revert -m 1 750797e89f2c962361eb4ef0f47df219d96f3b8c
```

Không nên reset hay force push `main` đã công khai.

## 8. Việc còn lại của chủ

- Xem báo cáo này, rồi quyết định tag và phát hành.
- Quyết định có kiểm trên máy Windows thật không (Playwright chromium-win chỉ giả lập UA Windows).
- `node_modules` ở các worktree dựng trước merge có thể thiếu `@axe-core/playwright`; chạy `npm ci` trước khi chạy Playwright ở đó.
