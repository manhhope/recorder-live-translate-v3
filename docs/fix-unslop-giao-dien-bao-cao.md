# Báo cáo sửa lỗi giao diện theo đánh giá unslop - Sayboth (recorder-live-translate-v3)

Người làm: Developer. Ngày: 2026-12-08. Chưa có reviewer duyệt, em KHÔNG tự kết luận "đạt".

Hai phần, hai nhánh, hai worktree riêng. Không gộp vào main, không tag, không đẩy lên repo phát hành.

| Phần | Nhánh | Worktree | Commit |
|---|---|---|---|
| 1 | `fix/cong-tac-nguon-am-thanh` | `projects/rlt-fix-cong-tac-nguon` | `6723e2a` |
| 1 (🟡 7.1) | `fix/n5-hien-thi` | `/Volumes/Node/rlt-fix-n5` | `09b65ad` |
| 2 | `fix/unslop-giao-dien` (từ `test/ban-thu-2` đầu `9a5cfbf`) | `/Volumes/Node/rlt-unslop` | `1fb2cc3`, `3db1703`, `6d3b378`, `fe0a146`, `c0c67b6`, `4a5b14b`, `64543c9` |

## PHẦN 1 - lỗi clippy `type_complexity` (review 2.1)

- Sửa bằng một alias kiểu `OpenedSources` ở `src-tauri/src/session/service.rs` (build_source). Commit mới `6723e2a` trên `fix/cong-tac-nguon-am-thanh`, không sửa commit cũ.
- Kết quả thật (log: `docs/fix-unslop-logs/phan1-clippy.txt`, `phan1-cargo-test-rlt-app.txt`):
  - `cargo clippy --workspace --all-targets -- -D warnings`: **EXIT 0**.
  - `cargo test` của crate `rlt-app`: **368 passed, 0 failed, 1 ignored** (bộ chính) và **4 passed** (bộ phụ), EXIT 0.

### Các mục 🟡 của review, theo nhánh

| Mục | Việc | Xử lý |
|---|---|---|
| 7.1 (`fix/n5-hien-thi`) | Test "thấy ngay khi mở Cài đặt" chỉ phân biệt bản cũ ở pt-PT | **Đã sửa** ở `09b65ad`: thêm ca cửa sổ thấp (cao 600) với `toBeInViewport()` cho công tắc nhắc họp. Đã kiểm: khôi phục `GeneralTab.svelte` cũ thì ca mới đỏ 3/3 (en, vi, pt-PT), trả lại thì xanh. |
| 4.2 (nhánh 3) | Bấm Dịch trong lúc Soạn có bị chặn song song không | **Đã đọc, không cần sửa:** `MinutesCard.svelte` có `busy`; `runDraft`/`translate` thoát sớm khi `busy`, nút Dịch `disabled` khi `busy`. Chưa chạy thử trên máy thật. |
| 2.2 (nhánh 2) | `set_enabled` chạy đồng bộ trong vòng actor | **Chỉ liệt kê:** đổi sang `spawn_blocking` là thay đổi thiết kế actor, cần đo độ trễ trên thiết bị thật (macOS hộp thoại quyền). Chưa đo. |
| 4.1 (nhánh 3) | Biên bản dùng chung hạn mức 6 lượt/phút với Hỏi AI | **Chỉ liệt kê:** cần quyết định sản phẩm (ghi chú giao diện hay nới hạn mức riêng). |
| 5.3, 5.4 (nhánh 4) | Hai liên kết EULA/PRIVACY 404, bản nháp pháp lý, tên "Nome" | **Chỉ liệt kê, theo đúng lệnh cấm:** cần chủ cho phép đẩy lên repo phát hành và chốt tên pháp lý. |
| 6.1, 6.4, 6.5 (`test/ban-thu-2`) | Nhánh chứa `feat/noi-lease` chưa review, `tailscale serve` loopback, máy chủ chạy bản cũ | **Chỉ liệt kê:** việc vận hành máy chủ và gộp nhánh, thuộc chủ. |

## PHẦN 2 - nhánh `fix/unslop-giao-dien`

| # | Việc | Kết quả | Commit | Test mới |
|---|---|---|---|---|
| 3 | Thông báo "No connection" chỉ khi thật sự mất mạng | Tách hai chuỗi riêng `min.draft.nokey` (thiếu khoá) và `min.draft.noconsent` (chưa đồng ý), đủ en, vi, pt-PT. Bỏ khoá `min.draft.offline` vì ứng dụng không có phát hiện mạng thật để mà hiện nó (không bịa kiểm tra offline). Nhánh `fix/bien-ban-draft-no-connection` đã có chuỗi `javis_setup` riêng cho Javis, em không làm trùng. | `1fb2cc3` | `minutes-gate.test.ts` cập nhật; `bien-ban-javis.spec.ts` thêm ca noconsent |
| 4 | QuotaPill dùng biểu tượng trung tính cho `nodata` | `info` thay vì dấu tick | `3db1703` | 2 ca trong `hoan-thien-1-quota.spec.ts` |
| 5 | Nút ✕ thẻ nhắc họp ghi "snooze" nhưng gọi dismiss | Đọc `meeting.svelte.ts` và `crates/rlt-features/src/meeting.rs`: hành vi là **dismiss** (im 5 phút, không tính vào `k_ignore`, AC-N5-04.5); snooze (60 phút) là đáp ứng khác. Đã **đổi nhãn** thành `common.close` cho khớp hành vi, không thêm snooze. | `6d3b378` | ca "unslop #5" trong `n5-nhac-cuoc-hop.spec.ts` |
| 6 | Thẻ nhắc họp chỉ lấy focus khi focus đang ở body | Thêm `focusIsFree()` bảo vệ `startBtn?.focus()` | `6d3b378` | ca "unslop #6" |
| 7 | Thiếu `role="status"` ở vùng thông báo | `Sessions.svelte` (hai thông báo, nay có `data-testid="ses-notice"`), gợi ý xoá ở `AccountTab.svelte`, span xác nhận xoá ở `UpdatesTab.svelte` | `6d3b378` | ca role=status trong `sessions.spec.ts` |
| 8 | Tablist ngôn ngữ của MinutesCard theo WAI-ARIA | `id` cho tab, `aria-controls`, roving `tabindex`, phím mũi tên trái/phải (vòng lại), Home, End, bọc nội dung trong `role="tabpanel"` có `aria-labelledby` | `fe0a146` | ca mới trong `ai-summary.spec.ts` |
| 10 | Trạng thái trống ở Ghi lặp nút Bắt đầu, chữ `cl.perm` dang dở | Bỏ nút `cl-go` và dòng `cl.wait` (nút Bắt đầu chính ở thanh công cụ là nút primary duy nhất, nay có `data-testid="rec-start"`). Dòng "Quyền:" khi chưa cấp nay đọc "Quyền: Chưa cấp" (`cl.perm.no`, đủ 3 ngôn ngữ). Bỏ hai khoá không còn dùng `cl.go`, `cl.wait`. | `c0c67b6` | `ux-u02-lista-primeiro-uso.spec.ts` sửa theo: đúng một `.btn.primary`, `cl-go` không tồn tại, chữ `cl.perm.no` |
| 11 | `srcBusy` khoá nút nguồn | `srcBusy` thành `$state`, `SourceButton` nhận `disabled`; cả hai nút khoá trong lúc chờ Rust trả lời | `c0c67b6` | ca mới trong `cong-tac-nguon.spec.ts` (độ trễ 600 ms, bấm lần hai, chỉ một lệnh `session_set_source`). Đã kiểm: bỏ `disabled` thì ca đỏ. |
| DEV-F | Playwright focus bàn phím và axe cho Ghi, Biên bản, Giới thiệu | Spec mới `test/e2e/dev-f-a11y-ba-man.spec.ts`: 6 ca axe (3 màn x en, pt-PT) và 3 ca focus (vòng focus nhìn thấy, Enter, roving tab, mũi tên, Tab tới liên kết pháp lý). Vi phạm có sẵn được GHI vào `KNOWN`, không giấu (xem dưới). | `4a5b14b` | 9 ca |
| (phụ) | Lỗi clippy ở service.rs có sẵn trên nhánh nền | Nhánh `test/ban-thu-2` có cùng lỗi `type_complexity` của Phần 1, nên clippy của nhánh này đỏ. Em cherry-pick `6723e2a` thành `64543c9` (cùng nội dung). Khi gộp hai nhánh, hunk giống hệt nên không xung đột; chưa thử gộp thật. | `64543c9` | - |

### Vi phạm axe có sẵn, đã ghi lại (chưa sửa)

- `page-has-heading-one` (mức vừa, best-practice) ở cả 3 màn: ứng dụng không có `h1`, mỗi màn mở bằng `h3`. Trùng với vi phạm đã ghi ở `ux-2-a11y-axe-tab-motion.spec.ts`. Sửa cần đổi thứ bậc tiêu đề toàn app, để chủ quyết.
- `landmark-one-main` (mức vừa, best-practice) ở cửa sổ Hỏi AI (màn Biên bản): `ask-ai.html` không có thẻ `<main>`. Chưa sửa, cần bố cục lại khung cửa sổ.
- Ngoài hai điều trên axe không báo thêm vi phạm nào ở 3 màn, hai ngôn ngữ en và pt-PT (log: `docs/fix-unslop-logs/playwright.txt`, dòng `AXE ...`).

## Bằng chứng chạy thật (trên `fix/unslop-giao-dien`; clippy và `cargo test` chạy ở HEAD `64543c9`, các bộ JS và Playwright chạy ở `4a5b14b`, commit sau đó chỉ đổi một kiểu Rust)

Log nằm trong `docs/fix-unslop-logs/`.

| Lệnh | Kết quả | Log |
|---|---|---|
| `cargo clippy --workspace --all-targets -- -D warnings` | **EXIT 0** (sau cherry-pick `64543c9`). Trước đó EXIT 101 đúng một lỗi `type_complexity` ở `service.rs:851`, cùng lỗi Phần 1 | `clippy.txt`, `clippy-truoc-cherry-pick.txt` |
| `cargo test --workspace` | **EXIT 0**, cộng các dòng `test result`: 2018 passed, 0 failed. Chạy hai lần: ở `4a5b14b` (`cargo-test.txt`) và lại ở HEAD `64543c9` sau cherry-pick (`cargo-test-sau-cherry-pick.txt`), cùng kết quả | `cargo-test.txt`, `cargo-test-sau-cherry-pick.txt` |
| `npm run test:unit` | **319 pass, 0 fail**, EXIT 0 | `test-unit.txt` |
| `npm run test:i18n` | **20 pass, 0 fail**, EXIT 0 | `test-i18n.txt` |
| `npm run check:caps` | EXIT 0 | `check-caps.txt` |
| `npx playwright test` (cả hai project `chromium` và `chromium-win`) | **1007 passed, 205 skipped, 0 failed**, EXIT 0, 2,3 phút | `playwright.txt` |

Ghi chú về Playwright:
- Hai dòng `✘` trong log (`known-bugs.spec.ts` P-02 và P-06) là test đánh dấu `test.fail` (lỗi đã biết, được kỳ vọng đỏ), tính là passed.
- 205 test bị skip: em CHƯA đối chiếu từng cái. Dự kiến là các ca chỉ chạy ở một nền tảng, nhưng đó là suy đoán, không phải số đo.
- Ca mới của #3 đến #11 và DEV-F đều đã chạy riêng trước và nằm trong lượt chạy đầy đủ này. Một số ca đã được kiểm "đỏ khi dùng mã cũ" (n5 600 px, #11 `disabled`).
- Ảnh chụp `test/e2e/screenshots/ghi-cho.png` và `ghi-dang-ghi.png` được bộ `ux-shots` ghi lại mỗi lần chạy; ảnh trạng thái trống đổi vì #10 nên em commit bản mới.
- Em đã kiểm: không có ký tự em dash trong ba file locale.

## Việc KHÔNG làm (theo lệnh cấm)

- #1 liên kết EULA/PRIVACY 404: chờ chủ cho phép đẩy lên repo phát hành.
- #2 "Nome": là tên công ty chủ đã chốt, không đổi.
- #9 zoom 200%, #12, #13: không thuộc phạm vi.
- Không đổi phương án A, không bỏ nút Hỏi AI nổi.

## CHƯA ĐO / chưa kiểm

- Hành vi thật trên Windows và macOS (webview Tauri thật): mọi test giao diện chạy trên lớp Tauri giả (`tauri-mock.ts`) với Chromium.
- Vòng focus thật và tương phản thật: test chỉ kiểm có `outline` hoặc `box-shadow` trên phần tử đang focus, không đo độ tương phản.
- Zoom 200% (#9): chủ tự thử tay.
- `set_enabled` blocking trên thiết bị thật (review 2.2).
- Gộp thật `fix/unslop-giao-dien` với `fix/cong-tac-nguon-am-thanh` và `fix/n5-hien-thi`.

## Việc còn lại thuộc về chủ

- Reviewer duyệt hai phần (em không tự kết luận "đạt").
- Chủ quyết gộp vào main, và quyết định đẩy EULA/PRIVACY lên repo phát hành (#1).
- Chủ thử tay zoom 200% (#9).
- Chủ quyết hai vi phạm axe đã ghi: thứ bậc `h1`, thẻ `<main>` cửa sổ Hỏi AI.
- Khi gộp: nhánh `test/ban-thu-2` chứa `feat/noi-lease` chưa review (xem review 6.1), nên `fix/unslop-giao-dien` (xuất phát từ đó) cần được cherry-pick từng commit thay vì gộp nguyên nhánh.
