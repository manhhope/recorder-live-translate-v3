# Báo cáo gộp release/prep-1

Ngày 2026-12-07. Nhánh `release/prep-1`, worktree `/Volumes/Node/rlt-release-prep`. Chưa push, chưa tag, chưa merge vào main, chưa phát hành. Chưa qua reviewer; chưa qua Cổng 2.

## Tóm tắt

- **15 nhánh thành phần đã gộp** (13 nhánh đầu cộng `work/tac-gia-hope` và `feat/ux-2`, xem mục 8). Đoạn mô tả dưới đây là phần 13 nhánh đầu; kết quả cuối cho 15 nhánh nằm ở mục 8.
- **13 nhánh đầu đã gộp** bằng 13 merge commit `--no-ff` (không squash, không rebase, không force push) lên `origin/main` = `8441ae2d`.
- Đỉnh phần gộp (merge commit cuối, `chore/license-manhhope`): `010d502b55953855c4504139aa178d08ec410029`.
- Commit kế tiếp `2571bbe43686e13b628efba5c1b3dd780263477e` thêm script gộp lại (`scripts/release-prep/`). Toàn bộ kiểm thử bên dưới chạy trên cây sạch tại commit này. Commit tiếp theo (đỉnh HEAD của nhánh) chỉ thêm báo cáo này và log, không đổi mã sản phẩm; hash HEAD lấy bằng `git rev-parse release/prep-1`.
- Kiểm thử: **9/9 lệnh đạt** (cargo test, clippy, 4 bộ npm, check:caps, scan:i18n, Playwright cả hai project).
- Không có test nào bị mất. 15 tên test tĩnh "biến mất" đều là test cũ bị chính nhánh thành phần thay có chủ ý (mục 4).
- `feat/macos-native` không bị đụng tới (không có ref cục bộ tên đó trong repo này, lệnh gộp chỉ chạm các nhánh trong `plan.ORDER`).

## 1. Danh sách nhánh GỘP / KHÔNG GỘP

### Lưu ý về "main"

Nhánh `main` cục bộ cũ 258 commit (`b87381b1`), còn `origin/main` là `8441ae2d` (6/12). "Main hiện tại" được hiểu là `origin/main`. Vì vậy `git branch --no-merged main` cho danh sách dài hơn; các nhánh `feat/ask-bubble`, `fix/shortcuts-r1`, `feat/huong-dan-model`, `fix/truoc-ban-1`, `feat/hoi-ai-*`, `integration/v3-r2`... đã nằm trong lịch sử của `origin/main` (kiểm bằng `git merge-base --is-ancestor`), nên không cần gộp. Danh sách dưới đây dùng `git branch --no-merged origin/main`.

### GỘP (13 nhánh, theo thứ tự phụ thuộc)

| # | Nhánh | Đỉnh | Số commit trên main | Lý do |
|---|---|---|---|---|
| 01 | feat/hoan-thien-1 | d9da88df | 15 | Chủ yêu cầu. Nền: mục Nâng cao của cài đặt AI, nhiều thay đổi store. |
| 02 | feat/tai-khoan-khung | e19b8e1a | 5 | Chủ yêu cầu. Màn Tài khoản, khung đăng nhập Google. |
| 03 | feat/google-id-token | bc0042d0 | 6 | Chủ yêu cầu. Xác minh ID token Google ở server, xếp chồng lên tai-khoan-khung. |
| 04 | feat/google-server-exchange | 94e120c9 | 7 | Chủ yêu cầu. Server đổi code, client bỏ client_secret. |
| 05 | feat/pepper-file | dd3fee75 | 8 | Chủ yêu cầu. Pepper từ file. |
| 06 | feat/google-hardening | 8c14c77a | 10 | Chủ yêu cầu. Giới hạn tần suất nonce. |
| 07 | feat/drive-server-exchange | 7f3048cf | 16 | Chủ yêu cầu. Drive đổi code ở server, cuối chuỗi Google. |
| 08 | feat/n7-thuat-ngu | 1faf22c9 | 23 | Chủ yêu cầu. Thuật ngữ, đầu chuỗi N. |
| 09 | feat/n2-bien-ban | cb4f7260 | 36 | Chủ yêu cầu. Biên bản, xếp chồng lên n7. |
| 10 | feat/n5-cuoc-hop | 97ca5177 | 46 | Chủ yêu cầu. Cuộc họp, xếp chồng lên n2. |
| 11 | feat/doi-ten-sayboth | acdac9a6 | 49 | Chủ yêu cầu. Đổi tên SayBoth, xếp chồng lên n5. |
| 12 | feat/n3-nhan-nguoi-noi | 25520d0a | 51 | Chủ yêu cầu. Nhãn người nói, xếp chồng lên n2. Đặt sau n5 và sayboth để xung đột nhỏ nhất. |
| 13 | chore/license-manhhope | 8b8df689 | 1 | Chủ yêu cầu. Pháp nhân ManhHope trong LICENSE, NOTICE. |

Số commit là đếm `git rev-list --count origin/main..<nhánh>` (chuỗi xếp chồng nên đếm trùng nhau; nhánh chồng chứa luôn nhánh dưới, nên merge sau thường chỉ thêm phần mới).

### KHÔNG GỘP (kiểm bằng `git branch --no-merged origin/main`, đã thử gộp khô bằng `git merge-tree`)

| Nhánh | Kết luận | Lý do |
|---|---|---|
| feat/ux-2 | KHÔNG GỘP | Không nằm trong danh sách chủ. 10 commit chưa có trong prep-1 (khoá vị trí phụ đề, tách tab Giới thiệu/Quyền/Cập nhật, axe-core, sr-only), đụng 50 tệp src. Gộp khô cho 8 xung đột (index.html, package.json, App.svelte, app.svelte.ts...). Đang có worktree riêng `/Volumes/Node/rlt-ux-2`, nghĩa là còn đang làm. Cần chủ quyết định riêng và rebase lên prep-1. |
| feat/docs-core | KHÔNG GỘP | Bản đời đầu của ADR-21; bản làm lại `feat/docs-core-r2` đã vào `origin/main`. Gộp khô cho 66 xung đột. Gộp sẽ kéo lại mã cũ. |
| db/speaker-labels-ai-docs | KHÔNG GỘP | Chỉ 1 commit thêm migration 14, 15 vào schema. Gộp khô có 1 xung đột ở `docs/schema-v3.sql` và chưa ai duyệt riêng; migration của nhãn người nói đã đi cùng `feat/n3-nhan-nguoi-noi` (tệp `crates/rlt-store`). Cần chủ hoặc DB designer xác nhận có cần tách riêng không. |
| feat/javis-sync | KHÔNG GỘP | Còn đúng 1 commit đổi `split(|c| matches!(...))` sang `split([...])` để vá clippy. `origin/main` đã có đúng sửa đổi này trong `javis_sync.rs` (qua `74678ac`, patch id khác nên git cherry vẫn thấy); clippy `-D warnings` trên prep-1 đạt. Gộp sẽ xung đột vô ích. |
| fix-subtitle-autohide | KHÔNG GỘP | Nhánh cũ 15/11; main đã có bản sửa tương đương (`e1079c0` "Popup phu de: thanh cong cu tu an lai..."); phần còn lại là báo cáo, xung đột `test/e2e/tauri-mock.ts` và báo cáo. |
| work/tac-gia-hope | KHÔNG GỘP | Tác giả "Hope" ở Giới thiệu và Welcome; 4 xung đột add/add (`author.ts`, `AboutTab.svelte`, `tac-gia.spec.ts`...) vì `origin/main` đã có sẵn `author.ts`, `tac-gia.spec.ts`, `tac-gia-about-permissions.md` (cùng tên, nội dung khác). Cần chủ chốt tên hiển thị (`chore/license-manhhope` ghi ManhHope). |
| win-ci | KHÔNG GỘP | Nhánh 15/11: job Windows CI và spike S2 (cross-compile); 3 xung đột (ci.yml, Cargo.lock, rlt-platform). Không thuộc tính năng của bản phát hành. |
| ci-rust-cache | KHÔNG GỘP | Chỉ đổi CI (Swatinem/rust-cache). Gộp sạch được (không xung đột) nhưng không nằm trong danh sách chủ và không phải mã sản phẩm; để chủ quyết. |
| docs/quet-bi-mat-bao-cao | KHÔNG GỘP | Chỉ 1 tệp báo cáo quét bí mật lịch sử git. Gộp sạch được, nhưng là tài liệu ngoài phạm vi bản phát hành. |
| review/ai-login-v2, review/ai-login-v3 | KHÔNG GỘP | Nhánh chỉ chứa báo cáo review PR #14 đã đóng. |
| test/win-build-* (14 nhánh), test/win-build-main-555618f | KHÔNG GỘP | Nhánh ghim ref để build Windows thử (mỗi nhánh 1 đến 2 commit sửa workflow). Không phải mã sản phẩm. |
| release/prep-1-manual, release/prep-1-verify | KHÔNG GỘP | Nhánh tạm của lần chạy trước (dựng tay và kiểm chứng script), không phải thành phần. Chủ có thể xoá. |
| feat/macos-native | KHÔNG ĐỤNG | Theo yêu cầu. Không có ref cục bộ cùng tên trong repo này; không lệnh nào chạm tới. |

Còn nhiều nhánh khác (`feat/ask-bubble`, `fix/shortcuts-r1`, `feat/huong-dan-model`, `feat/hoi-ai-*`, `db/v17..v20`, `integration/v3-r2`, `feat/ai-*`, `us33-updater`, `win-final`...) hiện hiện trong `git branch --no-merged main` (main cục bộ cũ) nhưng đã là tổ tiên của `origin/main`, nên mặc định "đã vào main". Nhiều nhánh `win-*`, `release-3.0.x`, `popup-outside`, `fix-release-x64`, `fix/doc-consent-box` cũng vậy (không có trong `--no-merged origin/main`).

## 2. Xung đột và cách giải

Nguyên tắc: giữ cả hai ý định, không xoá tính năng hay test. Giải bằng luật tự động trong `scripts/release-prep/resolvers.py` (gộp hợp, báo lỗi nếu hai phía mâu thuẫn thay vì chọn bừa một phía) hoặc bằng tệp đã giải tay lưu trong `scripts/release-prep/resolutions/`.

Log lần chạy lại thật: `docs/release-prep-1-logs/merge-replay.txt`. Chạy lại cho cây trùng khít (cùng tree hash `376541c698d9c6be0a0880a7f3549f70bcec347d`).

| Bước | Nhánh | Tệp xung đột | Cách giải |
|---|---|---|---|
| 01 | hoan-thien-1 | package.json | `pkg-unit`: hợp danh sách tệp ở dòng `test:unit` (`node --test a b c`). |
| 01 | hoan-thien-1 | src/locales/en.json, pt-PT.json | `json-union`: hợp khoá hai phía; khoá trùng bắt buộc cùng giá trị, khác giá trị thì dừng. |
| 01 | hoan-thien-1 | src/ai/AiSettingsTab.svelte | Giải tay (lưu `files/`): hai phía cùng sửa tệp này (hoan-thien-1 thêm mục Nâng cao, `origin/main` có thay đổi riêng về cài đặt AI); bản giải chứa cả hai thay đổi. |
| 01 | hoan-thien-1 | test/e2e/settings.spec.ts, settings-compat.spec.ts | Giải tay: giữ test của cả hai phía; không xoá test nào. |
| 01 | hoan-thien-1 | (không xung đột, đi kèm) test/e2e/huong-dan-model.spec.ts | `extra.patch`: thêm `await rlt.aiAdv()` vì danh sách model đầy đủ nay nằm trong Nâng cao. Chỉ thêm một dòng, không xoá test. |
| 02 | tai-khoan-khung | Cargo.lock | `lock-union`: hợp dòng phụ thuộc hai phía, sắp lại. |
| 02 | tai-khoan-khung | package.json, en.json, pt-PT.json, src/lib/api.ts | `pkg-unit`, `json-union`, `concat` (api.ts: giữ khối của HEAD rồi khối nhánh gộp, bỏ dòng trùng). |
| 03 đến 07 | Chuỗi Google | (sạch) | Không xung đột. |
| 08 | n7-thuat-ngu | package.json, en.json, pt-PT.json, api.ts | Như trên. |
| 08 | n7-thuat-ngu | playwright.config.ts | `superset`: một phía là tập cha của phía kia, lấy phía đầy đủ. |
| 09 | n2-bien-ban | package.json | `pkg-unit`. |
| 10 | n5-cuoc-hop | package.json | `pkg-unit`. |
| 11 | doi-ten-sayboth | (sạch) | Không xung đột. |
| 12 | n3-nhan-nguoi-noi | package.json | `pkg-unit`. |
| 12 | n3-nhan-nguoi-noi | crates/rlt-store/src/lib.rs | Giải tay: giữ `mod speakers` và `pub use speakers::...` của n3 cùng các `mod` và `pub use` đã có từ n2, n5. |
| 12 | n3-nhan-nguoi-noi | crates/rlt-store/tests/store.rs | Giải tay: hai bên cùng thêm test vào cuối tệp; giữ cả hai khối (tệp 1941 dòng). |
| 13 | license-manhhope | NOTICE, scripts/gen-notice.mjs | Giải tay: hai phía cùng sinh lại `NOTICE` (143 so 156 dòng đổi); bản giải giữ pháp nhân ManhHope của nhánh license và danh sách gói phụ thuộc của cây đã gộp. Nên chạy lại `node scripts/gen-notice.mjs` khi chốt bản phát hành để NOTICE khớp `Cargo.lock` và `package-lock.json` cuối. |

Chữ ký sha256 của nội dung xung đột được lưu cùng mỗi tệp giải tay; nếu nhánh thành phần đổi thì script dừng và báo "chữ ký không khớp" thay vì dùng bản giải cũ.

## 3. Kết quả chạy kiểm thử (trên 2571bbe, cây sạch)

Log thật nằm trong `docs/release-prep-1-logs/` (cũng trong `/Volumes/Node/rlt-release-logs/`). Chạy bằng `scripts/release-prep/run-checks.sh`, `RLT_E2E_PORT=4781` (cổng riêng cho Playwright; cổng mặc định 4173 dành cho worktree khác).

| Lệnh | Mã thoát | Kết quả nguyên văn (trích) |
|---|---|---|
| `cargo test --workspace` | 0 | 78 nhóm test, tổng `1792 passed; 0 failed; 6 ignored` |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 | `Finished dev profile ... in 30.50s`, không lỗi |
| `npm run test:unit` | 0 | `tests 270, pass 270, fail 0` |
| `npm run test:i18n` | 0 | `tests 12, pass 12, fail 0` |
| `npm run test:api` | 0 | `tests 7, pass 7, fail 0` |
| `npm run test:release` | 0 | `tests 11, pass 11, fail 0` |
| `npm run check:caps` | 0 | `OK: 169 lenh goi tu api.ts, 169 nam trong manifest va deu duoc cap quyen` (kèm 6 dòng OK về quyền) |
| `npm run scan:i18n` | 0 | `Quet 159 tep trong src/ ... So chuoi cung tim thay: 0` |
| `npx playwright test` (chromium và chromium-win cùng một lần) | 0 | `754 passed (1.5m)`, `204 skipped` |

Chi tiết Playwright:

- 679 test chromium + 73 chromium-win có dấu ✓ (752), cộng 2 test `known-bugs.spec.ts` (P-02, P-06) in dấu ✘ nhưng là `test.fail()` có chủ ý (bug đã biết, test đạt khi bug còn tồn tại); tệp này không đổi so với `origin/main`. Tổng 754 passed.
- 204 skipped: 100% là `test/e2e/ux-shots.spec.ts`, công cụ chụp ảnh, mặc định bỏ qua khi không đặt `UX_SHOTS=1` (đúng thiết kế, không phải test bị tắt do gộp).
- Cảnh báo cargo (không phải lỗi clippy): `unused field authors in workspace.package` ở `Cargo.toml:9` (`authors = ["ManhHope"]`, từ `chore/license-manhhope`: không crate nào kế thừa trường này). Không làm lệnh đỏ. Đề xuất cho chủ nhánh license: bỏ dòng hoặc cho các crate dùng `authors.workspace = true`.
- Không đo Windows thật: Playwright chromium-win chỉ giả lập UA Windows. Cần máy Windows cho phần gốc.

## 4. So sánh số test với các nhánh thành phần

Cách làm: `scripts/release-prep/test-inventory.py` liệt kê tên test tĩnh (Rust `#[test]`, `#[tokio::test]`, Node `test(`/`it(`, Playwright `test(`) cho `origin/main`, từng nhánh thành phần và bản gộp, rồi in tên nào có ở thành phần mà không có ở bản gộp. Log: `docs/release-prep-1-logs/test-inventory.txt`.

| Ref | Rust | Unit Node | Playwright |
|---|---|---|---|
| origin/main | 1378 | 233 | 439 |
| feat/hoan-thien-1 | 1452 | 241 | 462 |
| feat/tai-khoan-khung | 1451 | 223 | 433 |
| feat/google-id-token | 1474 | 223 | 433 |
| feat/google-server-exchange | 1497 | 223 | 433 |
| feat/pepper-file | 1506 | 223 | 433 |
| feat/google-hardening | 1518 | 223 | 433 |
| feat/drive-server-exchange | 1541 | 223 | 433 |
| feat/n7-thuat-ngu | 1494 | 248 | 466 |
| feat/n2-bien-ban | 1549 | 264 | 469 |
| feat/n5-cuoc-hop | 1604 | 274 | 469 |
| feat/doi-ten-sayboth | 1604 | 274 | 469 |
| feat/n3-nhan-nguoi-noi | 1578 | 274 | 476 |
| chore/license-manhhope | 1378 | 233 | 439 |
| **release/prep-1** | **1806** | **297** | **501** |

Hợp tập tên test của `origin/main` và 13 thành phần: Rust 1811, Node 300, Playwright 508. Bản gộp: 1806, 297, 501. **Thiếu 5 Rust, 3 Node, 7 Playwright (15 tên), mới chỉ có ở bản gộp: 0.** Cả 15 đều là test bị thay chủ ý bởi chính nhánh thành phần hoặc bởi `origin/main` mới hơn (kiểm bằng `git log -S` và `git grep` trên từng ref):

| Tên thiếu | Vì sao không phải mất test |
|---|---|
| `rlt-account client.rs::google_demanding_client_secret_is_its_own_error`, `other_token_errors_stay_denied` (chỉ ở google-id-token) | `feat/google-server-exchange` (94e120c) bỏ `client_secret`, hai test này thuộc luồng cũ bị thay bởi test của luồng server đổi code. |
| `settings_pane.rs::whitelist_maps_the_three_panes`, `windows_whitelist_has_only_microphone` | `feat/n5-cuoc-hop` thêm ngăn Thông báo: test đổi tên thành `whitelist_maps_the_four_panes` và `windows_whitelist_has_only_microphone_and_notifications` (có trong bản gộp). |
| `subtitle/settings.rs::opacity_is_clamped_to_0_80`; unit `model.test.ts::background alpha follows opacity and clamps to 0..80` (chỉ ở tai-khoan-khung và chuỗi Google, nền cũ 555618f) | `fix/truoc-ban-1` đã ở `origin/main` đổi trần độ trong nền sang 0..28 (alpha ≥ 0,72), test mới `opacity_is_clamped_to_0_28_so_background_alpha_stays_at_least_0_72` có trong bản gộp. Các nhánh dựng trên main cũ còn giữ tên cũ. |
| unit `whats-new.test.ts` (2 test lần mở đầu) và e2e `whats-new.spec.ts` (2 test) | Cùng lý do: `fix/truoc-ban-1` ở main (commit `7f50b48`, mục 3) đổi hành vi lần mở đầu của What's New; nhánh dựng trên main cũ giữ test cũ. Bản gộp còn 10 test e2e whats-new và 17 test unit. |
| e2e `ai-summary.spec.ts` (5 test dịch tóm tắt, huỷ giữa chừng, lỗi giữa chừng, nút Tóm tắt, trần 200.000 ký tự) | `feat/n2-bien-ban` (cb4f726, "viết lại ai-summary theo MinutesCard", sửa review R-1, R-2) viết lại tệp theo thẻ Biên bản mới. Bản gộp còn 10 test ai-summary. |

Kết luận: **không mất test**. Lưu ý: đây là so sánh theo tên viết trong mã nguồn (không mở rộng vòng lặp trong Playwright), không thay cho số chạy thật. Số chạy thật của bản gộp: cargo 1792 passed + 6 ignored, Node 270+12+7+11, Playwright 754 passed. Không chạy lại từng nhánh thành phần để lấy số chạy thật (rất tốn thời gian và nhiều nhánh dựng trên main cũ nên đỏ vì lý do khác).

## 5. Số nhánh và hash

- Số nhánh đã gộp: **13** (13 merge commit, đếm `git log --merges --first-parent origin/main..release/prep-1`).
- Đỉnh phần gộp: `010d502b55953855c4504139aa178d08ec410029`.
- Commit script: `2571bbe43686e13b628efba5c1b3dd780263477e` (mã chạy kiểm thử).
- HEAD của nhánh: commit báo cáo ngay sau đó, xem `git rev-parse release/prep-1`.
- So với `origin/main`: 343 tệp đổi, +40902, −1214 (tại 010d502).
- Gốc: `origin/main` = `8441ae2d823064abcb64361ae4852be47521f140`.

## 6. Gộp lại khi nhánh thành phần bị sửa

Tất cả nằm trong `scripts/release-prep/`:

- `plan.py`: thứ tự nhánh (`ORDER`) và luật xung đột tự động (`RULES`). Sửa ở đây khi chủ đổi thứ tự hay thêm nhánh.
- `merge.py`: dựng lại nhánh, gộp từng nhánh bằng `--no-ff`, giải xung đột theo luật hoặc tệp đã ghi, dừng và nói rõ tệp nào nếu không chắc.
- `resolvers.py`: bộ giải xung đột giữ cả hai ý định.
- `record.py`: ghi lại bản giải tay mới (kèm chữ ký) khi script báo "chữ ký không khớp".
- `run-checks.sh`: chạy cả 9 lệnh kiểm thử, ghi log vào thư mục.
- `test-inventory.py`: kiểm kê tên test để chứng minh không mất test.

Lệnh (chạy từ một checkout khác với `--worktree`, ví dụ từ repo chính):

```
# dựng lại release/prep-1 từ origin/main (nhánh chưa push, --rebuild đặt lại)
python3 scripts/release-prep/merge.py --worktree /Volumes/Node/rlt-release-prep --rebuild
# nếu báo "chữ ký không khớp": giải tay tệp xung đột rồi ghi lại bản giải
python3 scripts/release-prep/record.py --from <commit-da-giai-dung> --scratch /tmp/rp-record
# kiểm thử đầy đủ, ghi log
cd /Volumes/Node/rlt-release-prep
RLT_E2E_PORT=4781 bash scripts/release-prep/run-checks.sh /Volumes/Node/rlt-release-logs
# kiểm kê test
python3 scripts/release-prep/test-inventory.py --merged release/prep-1
```

Lưu ý: `--rebuild` đặt lại nhánh về `origin/main` rồi gộp, nên mất commit thêm tay trên nhánh đó (kể cả commit báo cáo và script, vì script nằm trên nhánh). Muốn giữ, đặt script ở nhánh khác hoặc chạy với `--branch release/prep-2`. Đã chứng minh lặp lại được: một lần dựng lại trên worktree tạm cho cây trùng khít với bản này (tree `376541c698d9c6be0a0880a7f3549f70bcec347d`), log ở `docs/release-prep-1-logs/merge-replay.txt`; nhánh tạm đó đã xoá.

## 7. Việc còn lại (của chủ)

- Reviewer duyệt `release/prep-1`, kèm kết quả hai việc reviewer vòng 2 `t_7035fe97fdb2`, `t_89d4e67f3a83`.
- Chủ duyệt Cổng 2, rồi quyết định merge vào main, tag, phát hành. Việc này không làm ở đây.
- Nếu reviewer trả FAIL và nhánh thành phần được sửa: chạy lại `merge.py --rebuild` rồi `run-checks.sh`.
- Chủ quyết định cho `feat/ux-2`, `work/tac-gia-hope`, `ci-rust-cache` (mục 1) có vào đợt này không.
- Máy Windows thật chưa chạy bản này (chỉ giả lập UA Windows trong Playwright).

## 8. Bổ sung: gộp `work/tac-gia-hope` và `feat/ux-2` (lượt 2, 2026-12-07)

Hai nhánh gộp bằng merge `--no-ff` thật lên `release/prep-1` (không squash, không rebase, không force push, hai nhánh nguồn không bị sửa). Đã thêm vào `plan.ORDER` ở vị trí 14 và 15.

| # | Nhánh | Đỉnh | Merge commit |
|---|---|---|---|
| 14 | work/tac-gia-hope | 7f304f9 | `8168129` |
| 15 | feat/ux-2 | d080406 | `854b9c0` |

Kiểm: `git merge-base --is-ancestor work/tac-gia-hope release/prep-1` và `... feat/ux-2 release/prep-1` đều đúng. Merge commit đầu tiên thuộc dải `origin/main..release/prep-1` có 15 merge `--first-parent`. Không push, không tag mới (chỉ có sẵn `v3.0.3`, `v3.0.4`, `v3.0.5`), `origin/main` vẫn `8441ae2`.

### Tên tác giả
`APP_AUTHOR = "Hope"` trong `src/lib/author.ts`. `ManhHope` chỉ còn là pháp nhân trong `LICENSE` và `NOTICE` (mỗi tệp đếm được 1 lần), không đổi.

### Xung đột và cách giải từng tệp

Bản giải tay nằm ở `scripts/release-prep/resolutions/14-work__tac-gia-hope/` và `15-feat__ux-2/` (mỗi tệp kèm chữ ký sha256 `.sig`); nhánh nguồn đổi thì script dừng báo "chữ ký không khớp". Log chạy lại: `docs/release-prep-1-logs/merge-replay-15.txt`.

| Bước | Tệp | Cách giải |
|---|---|---|
| 14 tac-gia | src/lib/author.ts | Giải tay: `APP_AUTHOR = "Hope"` (phía `origin/main` còn `"hope"` viết thường). `ManhHope` không đụng tới. |
| 14 tac-gia | src/screens/AboutTab.svelte | Giải tay: lấy nền AboutTab của prep-1 (202 dòng: Pháp lý, Giấy phép, Trợ giúp, xuất log, thẻ dữ liệu) và giữ dòng tác giả `about-author` đọc từ `APP_AUTHOR`. Không bỏ phần nào của prep-1. |
| 14 tac-gia | test/e2e/tac-gia.spec.ts | Giải tay: giữ test của CẢ HAI phía; tiêu đề và kỳ vọng đổi `hope` thành `Hope` (hằng số, Giới thiệu, Welcome cấp quyền), vẫn đủ các test, không xoá test nào. |
| 14 tac-gia | docs/tac-gia-about-permissions.md | Giải tay: viết `Hope` ở tiêu đề, mô tả hai màn và hằng số. |
| 15 ux-2 | index.html | Giải tay: `<html lang="pt-PT" data-title-key="doc.title.main">` của ux-2 cùng `<title>Sayboth</title>` của prep-1 (đổi tên). |
| 15 ux-2 | package.json | Luật `pkg-unit`: hợp danh sách tệp ở `test:unit`; thêm `@axe-core/playwright` của ux-2. |
| 15 ux-2 | src/App.svelte | Giải tay: danh sách `SETTINGS_TABS` có đủ `account` (prep-1) và `permissions`, `updates` (ux-2); nút đổi ngôn ngữ dùng `aria-label` có tiền tố PT/EN của ux-2. |
| 15 ux-2 | src/lib/app.svelte.ts | Giải tay: kiểu `SettingsTabId` gồm cả `javis`, `account` (prep-1) và `permissions`, `updates` (ux-2). |
| 15 ux-2 | src/locales/en.json, pt-PT.json | Luật `json-3way`: hợp ba chiều theo khoá; khoá mới của ux-2 có đủ en và pt-PT (hai tệp cùng 2037 khoá, `scan:i18n` và `test:i18n` đạt). |
| 15 ux-2 | src/screens/Record.svelte | Giải tay: giữ vùng đọc `rec-latest` (`sr-only`, `role=log`), `use:modal` cho hai hộp thoại và `$locale` của ux-2, cùng nhãn người nói (n3), ngăn Cuộc họp (n5), nút nguồn âm thanh của prep-1. |
| 15 ux-2 | src/screens/Settings.svelte | Giải tay: dải tab hợp lại thành 12 tab. Cơ bản: Chung, Dịch, Phím tắt, Thuật ngữ, Phụ đề. Nâng cao: Mức dùng Soniox, Drive, Javis, **Tài khoản** (prep-1). Thêm: **Giới thiệu, Quyền, Cập nhật** tách tab theo ux-2 (`PermissionsTab`, `UpdatesTab`). Mục Nâng cao AI và ngăn Thông báo (n5) nằm trong tab con của chúng nên còn nguyên. Thẻ dữ liệu và kiểm tra cập nhật của AboutTab chuyển sang tab Cập nhật theo ux-2. |
| 15 ux-2 | (đi kèm) test/e2e/ux-2-hop-thoai-va-vung-doc.spec.ts | `extra.patch`: test "nhãn tab Cài đặt không xuống dòng" của ux-2 đếm 11 tab; bản gộp có 12 (thêm Tài khoản của prep-1) nên đổi kỳ vọng 11 thành 12, giữ nguyên các kiểm chiều cao và tràn chữ. Không xoá hay nới test. |

### Kết quả kiểm thử cho 15 nhánh

Lần chạy đầy đủ 1 (`/Volumes/Node/rlt-release-logs/prep-1b`, `run-checks.sh`, `RLT_E2E_PORT=4793`): cargo, clippy, 4 bộ npm, check:caps, scan:i18n đều mã thoát 0. Playwright lần này đỏ 2 test (`ux-2-hop-thoai-va-vung-doc.spec.ts:98`, đếm 11 tab thay vì 12, xem dòng `extra.patch` ở trên); đã sửa và chạy lại.

Lần chạy 2, Playwright đầy đủ trên HEAD sau sửa (`/Volumes/Node/rlt-release-logs/prep-1c`, `RLT_E2E_PORT=4797`).

| Lệnh | Mã thoát | Kết quả |
|---|---|---|
| `cargo test --workspace` | 0 | 78 nhóm, `1795 passed; 0 failed; 6 ignored` |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 | `Finished dev profile ... in 33.40s`, không cảnh báo thành lỗi |
| `npm run test:unit` | 0 | `tests 279, pass 279, fail 0` |
| `npm run test:i18n` | 0 | `tests 14, pass 14, fail 0` |
| `npm run test:api` | 0 | `tests 7, pass 7, fail 0` |
| `npm run test:release` | 0 | `tests 11, pass 11, fail 0` |
| `npm run check:caps` | 0 | đạt (log `check-caps.log`) |
| `npm run scan:i18n` | 0 | `Quet 163 tep trong src/ ... So chuoi cung tim thay: 0` |
| `npx playwright test` (chromium và chromium-win cùng một lần) | 0 | `792 passed (1.7m)`, `204 skipped` |

Chi tiết Playwright:
- 204 skipped vẫn là 100% `ux-shots.spec.ts` (công cụ chụp ảnh, chỉ chạy khi đặt `UX_SHOTS=1`), không phải test bị tắt do gộp.
- 2 dòng ✘ của `known-bugs.spec.ts` (P-02, P-06) là `test.fail()` có chủ ý, tính vào passed.
- Bộ kiểm axe-core của ux-2 (`ux-2-a11y-axe-tab-motion.spec.ts`, 6 màn en và pt-PT cùng chế độ tối và reduced-motion) chạy và đạt: 23 test.
- Cổng Playwright dùng `RLT_E2E_PORT` riêng, không đụng cổng mặc định 4173. Chỉ `src` không đổi giữa lần 1 và lần 2; lần 2 chỉ khác một tệp test (đếm tab). Vì vậy cargo, clippy và các bộ npm của lần 1 vẫn áp dụng, không chạy lại (cargo test mất ~5 phút).
- Playwright chỉ chạy trên macOS; chromium-win chỉ giả lập UA Windows. Không đo Windows thật.

### Kiểm kê test (test-inventory.py)

Log: `docs/release-prep-1-logs/test-inventory.txt`. `test-inventory.py` nay in tên test "thiếu" thành hai nhóm: không lý do (lệnh đỏ) và đã đổi tên hoặc thay chủ ý (khai báo trong `plan.REPLACED_TESTS`, mỗi mục có lý do).

| Ref | Rust | Unit Node | Playwright |
|---|---|---|---|
| work/tac-gia-hope | 1134 | 174 | 322 |
| feat/ux-2 | 1455 | 252 | 480 |
| **release/prep-1 (15 nhánh)** | **1809** | **308** | **519** |

Trước lượt này bản gộp có 1806 / 297 / 501; sau gộp 1809 / 308 / 519, không thấp hơn ở loại nào.
- Rust: hợp tập 1815, bản gộp 1809, thiếu không lý do **0**, 6 tên đã đổi tên hoặc thay có lý do.
- Unit: hợp tập 311, bản gộp 308, thiếu không lý do **0**, 3 tên thay có lý do.
- Playwright: hợp tập 554, bản gộp 519, thiếu không lý do **0**, 35 tên thay có lý do: 23 test Hỏi AI của tac-gia (dựng trên nền cũ 5b951d0; `origin/main` ADR-22 đã viết lại sang cửa sổ nổi, bản gộp giữ bản mới), 5 test ai-summary (n2 viết lại theo MinutesCard), 3 tiêu đề tac-gia `hope` đổi thành `Hope` (đủ 3 test), 1 test thông báo ghi âm của ux-2 (U-19 gỡ công tắc, test đổi tên và có trong bản gộp), 2 test What's New lần mở đầu, 1 test `windows.spec.ts` (main đổi tiêu đề).
- Lưu ý: kiểm kê theo tên viết trong mã nguồn, các "thay có lý do" đã đối chiếu với `git log -S` và `git grep` trên từng ref (lý do ghi ở `plan.py`). Không có test nào bị xoá để cho xanh.

### Dựng lại lặp lại được
`merge.py --rebuild` chạy trên worktree tạm với `plan.ORDER` 15 nhánh cho kết quả: cây mã sản phẩm trùng khít `release/prep-1` (so `git diff release/prep-1-replay release/prep-1` loại trừ `scripts/` và `docs/`: rỗng; hai cây khác nhau chỉ ở thư mục `scripts/release-prep` và `docs` là phần commit công cụ nằm trên nhánh, không nằm trong lần dựng lại từ `origin/main`). Nhánh tạm `release/prep-1-replay` ở `/private/tmp/rp-replay` chưa xoá, chỉ tồn tại cục bộ.

### Việc còn lại của chủ
- Duyệt kết quả gộp và báo cáo này trước khi push hay phát hành.
- Nếu muốn, tự xem bằng mắt màn Cài đặt (Giới thiệu, Quyền, Cập nhật, Tài khoản) trên bản chạy thật.
- `NOTICE` nên sinh lại bằng `node scripts/gen-notice.mjs` khi chốt bản phát hành (như mục 2).
