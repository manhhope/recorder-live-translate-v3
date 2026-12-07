# Review độc lập release/prep-1: phần gộp work/tac-gia-hope và feat/ux-2

**KẾT LUẬN: PASS (GO về mặt kiểm thử và đối chiếu; không có mục chặn).**

- Nhánh duyệt: `release/prep-1`, HEAD `33f2cf7c215ee1a12b5347daf950733a9e9f2af4` (worktree `/Volumes/Node/rlt-release-prep`).
- Hai merge được soi: `8168129` (work/tac-gia-hope, đỉnh `7f304f9`) và `854b9c0` (feat/ux-2, đỉnh `d080406`). `origin/main` = `8441ae2`.
- Ngày duyệt: 2026-12-07. Reviewer duyệt sau thẻ `t_77aa4deefdd9`. Không merge, không sửa mã, không đổi nhánh.
- Cách duyệt: chạy lại toàn bộ lệnh kiểm từ đầu (không dùng log của developer), đọc nguội các tệp xung đột, đối chiếu từng dòng thêm của mỗi phía với bản gộp. Log thô của lần chạy này nằm trong `/tmp/rv-prep2/` và `/tmp/rv-*.log` (ngoài repo).
- Trong bản này không có mục 🔴. Có vài ghi chú 🟡/💭 ở mục 9, không chặn.

## 1. Kết quả chạy lại từng bộ

Cổng Playwright riêng cho mỗi bộ (4811, 4812, 4813); không dùng cổng mặc định 4173.

| # | Lệnh | Mã thoát | Output (số thật) |
|---|---|---|---|
| 1 | `cargo test --workspace` | 0 | 78 nhóm, `1795 passed; 0 failed; 6 ignored` (cộng dòng `test result` của 78 nhóm; 0 dòng FAILED hay panicked) |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | 0 | `Finished dev profile ... in 0.18s` (kết quả đã đệm, nguồn không đổi), 1 cảnh báo manifest không phải lỗi clippy: `unused field authors in workspace.package` (`Cargo.toml:9`) |
| 3 | `npm run test:unit` | 0 | `tests 279, pass 279, fail 0, skipped 0` |
| 4 | `npm run test:i18n` | 0 | `tests 14, pass 14, fail 0, skipped 0` |
| 5 | `npm run test:api` | 0 | `tests 7, pass 7, fail 0, skipped 0` |
| 6 | `npm run test:release` | 0 | `tests 11, pass 11, fail 0, skipped 0` |
| 7 | `RLT_E2E_PORT=4811 npx playwright test --project=chromium` | 0 | `719 passed (1.5m)`, `204 skipped`. Trong đó 2 dòng ✘ là `known-bugs.spec.ts` P-02, P-06: `test.fail()` có chủ ý, tính vào passed |
| 8 | `RLT_E2E_PORT=4812 npx playwright test --project=chromium-win` | 0 | `73 passed (12.3s)` |
| 9 | `npm run check:caps` | 0 | `OK: 171 lenh goi tu api.ts, 171 nam trong manifest va deu duoc cap quyen`, thêm 6 dòng OK về quyền (updater/process, ask-ai tài liệu 7, ảnh 3, session phụ 5, 13 lệnh `javis_ask_*`, `ai_help_open_link`) |
| 10 | `npm run scan:i18n` | 0 | `Quet 163 tep trong src/ (bo qua locales, i18n)`, `So chuoi cung tim thay: 0` |
| 11 | axe-core: `RLT_E2E_PORT=4813 npx playwright test test/e2e/ux-2-a11y-axe-tab-motion.spec.ts` | 0 | `23 passed (7.1s)`; dùng `AxeBuilder` với thẻ wcag2a, wcag2aa, wcag21a, wcag21aa, best-practice (dòng 44) trên 6 màn, en và pt-PT, chế độ tối, giảm chuyển động |

Ghi chú:
- 719 + 73 = 792 passed, trùng số developer báo (`792 passed`, `204 skipped`). 204 skipped là toàn bộ `ux-shots.spec.ts` (công cụ chụp ảnh, chỉ chạy khi đặt `UX_SHOTS=1`); không phải test bị tắt do gộp.
- Playwright ghi đè 19 ảnh tham chiếu trong `test/e2e/screenshots/` khi chạy; đã `git checkout -- test/e2e/screenshots` khôi phục ngay sau khi chạy xong.
- Chạy chromium-win chỉ giả lập UA Windows. Chưa kiểm trên máy Windows thật (ngoài tầm với của việc này).

## 2. So số test với bản trước

"Trước" = bản `release/prep-1` ở lượt 1 (13 nhánh, commit `2571bbe`) theo báo cáo `docs/release-prep-1-bao-cao.md` mục 3 và 4 (số chạy thật của developer, tôi không dựng lại bản cũ). "Sau" = số tôi vừa chạy trên `33f2cf7`.

| Bộ | Trước (13 nhánh) | Sau (15 nhánh) | Chênh |
|---|---|---|---|
| cargo test (passed) | 1792 | 1795 | +3 |
| test:unit | 270 | 279 | +9 |
| test:i18n | 12 | 14 | +2 |
| test:api | 7 | 7 | 0 |
| test:release | 11 | 11 | 0 |
| Playwright passed (chromium + chromium-win) | 754 | 792 | +38 |
| Playwright skipped | 204 | 204 | 0 |
| check:caps (lệnh khớp manifest) | 169 | 171 | +2 |
| scan:i18n (tệp quét) | 159 | 163 | +4 |
| Kiểm kê tên test tĩnh: Rust / Node / Playwright | 1806 / 297 / 501 | 1809 / 308 / 519 | +3 / +11 / +18 |

**Không mất test ở bộ nào.** Không bộ nào có số thấp hơn bản trước.

Tôi kiểm riêng, độc lập với script của developer:
1. Chạy lại `scripts/release-prep/test-inventory.py --merged release/prep-1`: Rust, Node, e2e đều "thiếu không lý do: 0", "mới chỉ ở bản gộp: 0".
2. Tự lập bộ tiêu đề test e2e (đọc `test(...)` của từng tệp spec, `/tmp/rv-prep2/titles.py`) rồi so từng nhánh với bản gộp:
   - `feat/ux-2` (480 tiêu đề): thiếu 8 ở bản gộp, cả 8 đều có trong `origin/main` ở dạng tiêu đề cũ (ux-2 dựng trên nền cũ). **0 test của ux-2 bị mất.** Test U-19 (`Thong bao ghi am (U-19): khong con cong tat vo hieu o tab Chung`, `settings-loi-ipc.spec.ts:114`) có trong bản gộp.
   - `work/tac-gia-hope` (322 tiêu đề): thiếu 32, trong đó 26 không có ở `origin/main`. Đối chiếu `git diff 5b951d0 work/tac-gia-hope` (nền của nhánh này): nhánh chỉ đổi 8 tệp, +76 dòng (`author.ts`, `AboutTab.svelte`, `PermWelcome.svelte`, 2 tệp locale, `app.css`, `tac-gia.spec.ts`, 1 tài liệu) và **không đụng** `ask-ai.spec.ts`, `ask-bubble.spec.ts`, `ask-ai-chi-nut-noi.spec.ts`, `whats-new.spec.ts`, `windows.spec.ts`. 26 tiêu đề kia do nền cũ của nhánh, `origin/main` (ADR-22) đã viết lại sang cửa sổ nổi. Cả 3 test của chính `tac-gia.spec.ts` có đủ (đổi `hope` thành `Hope`).
   - `origin/main` còn 9 tiêu đề không có ở bản gộp: 5 test `ai-summary` (n2 viết lại theo MinutesCard), 1 test công tắc thông báo ghi âm (ux-2 U-19 gỡ công tắc), 3 test tác giả `hope` đổi thành `Hope`. Đều có lý do, khớp báo cáo của developer.

## 3. Kiểm từng tệp xung đột đã giải

Phương pháp: với mỗi tệp, lấy mọi dòng mà phía X thêm so với nền chung với `origin/main` (phía prep-1 cũ lấy từ `2571bbe`; tac-gia, ux-2 lấy từ merge-base) rồi tìm dòng đó trong bản gộp (`/tmp/rv-prep2/lost.py`). Dòng không còn nguyên văn được xem tay.

| Tệp | Kết quả | Bằng chứng |
|---|---|---|
| `index.html` | Đạt, giữ cả hai | Dòng 2: `<html lang="pt-PT" data-title-key="doc.title.main">` (ux-2); dòng 3: `<title>Sayboth</title>` (đổi tên Sayboth). 0 dòng thêm bị mất |
| `package.json` | Đạt | `test:unit` là hợp danh sách tệp test của hai phía (dòng đổi vì hợp, không phải mất). 279 test unit chạy, kể cả `speakers-n3`, `meeting`, `glossary-ui`, `account-ui`, `minutes`. `@axe-core/playwright` có ở devDependencies. `"author": "ManhHope"` giữ nguyên |
| `src/App.svelte` | Đạt | Dòng 54: `SETTINGS_TABS` = general, translate, shortcuts, glossary, subtitle, usage, drive, javis, **account**, about, **permissions**, **updates**. Dòng 72 giữ `stopUpd(); stopDisk()` cùng cleanup `focus` |
| `src/lib/app.svelte.ts` | Đạt | Dòng 11: `SettingsTabId` có đủ `javis`, `account`, `about`, `permissions`, `updates` |
| `src/locales/en.json`, `pt-PT.json` | Đạt | Cùng 2037 khoá, 0 khoá lệch giữa hai tệp. Khoá ux-2 thêm mới: 0 khoá thiếu trong bản gộp. Khoá bị bỏ so với trước là 26 khoá của tab Giới thiệu cũ (`set.about.*`), `set.gen.notify*` (công tắc thông báo ghi âm) và `set.perm.s.*`, đều do ux-2 gỡ có chủ ý (U-19, tách tab). Giá trị đổi (5 khoá): `sub.font.unit`, `set.tab.sonioxusage`, `set.tab.permissions`, `set.sub.size`, `pw.intro` (ux-2 đổi, kèm lời đổi tên Sayboth) |
| `src/screens/Record.svelte` | Đạt | `rec-latest` vùng đọc (dòng 358, `sr-only`, `role=log`), `use:modal` ở 2 hộp thoại (dòng 322, 333), `$locale` (dòng 107, 138) của ux-2; nhãn người nói (`SpeakerChip` dòng 367, `SpeakerHints` 345, `SpeakerUndoBar` 346, `speakerLabels` dòng 123, 138) của n3; ngăn Cuộc họp và thuật ngữ cuộc họp (dòng 285 đến 292) của n5/n7. Dòng `dec` cũ (đọc `document.documentElement.lang`) đổi thành `$locale === "pt-PT"`: thay có chủ ý của ux-2 |
| `src/screens/Settings.svelte` | Đạt | Dải 12 tab (dòng 21 đến 32): Cơ bản (general, translate, shortcuts, glossary, subtitle), Nâng cao (usage, drive, javis, **account**), Thêm (**about, permissions, updates**). Render dòng 53 đến 56: `AccountTab`, `JavisTab`, `PermissionsTab`, `UpdatesTab`. 0 dòng thêm bị mất |
| `src/screens/AboutTab.svelte` | Đạt | 69 dòng (trước 202). 28 dòng "mất" của prep-1 là thẻ dữ liệu, xoá bản sao, kiểm cập nhật: đã chuyển sang `UpdatesTab.svelte` (có `dinfo`, `delState`, `bkBytes`, `bkUntil`, `formatBytes`, `data-testid="data-dir"`, `data-bk` ở dòng 8 đến 42) đúng theo ux-2 V10. Dòng tác giả `about-author` giữ (dòng 39) |
| `src/lib/author.ts` | Đạt | `export const APP_AUTHOR = "Hope";`. Dùng ở `AboutTab.svelte:39` và `PermWelcome.svelte:83` |
| `test/e2e/tac-gia.spec.ts` | Đạt | Đủ 3 khối test (hằng số, Giới thiệu en và pt-PT, Welcome en và pt-PT). 1 dòng cũ (bấm tab Quyền để tìm tác giả) đổi thành bấm tab `set.tab.about`, đúng với tab đã tách (tác giả nằm ở Giới thiệu) |

Mỗi tính năng:

| Tính năng | Còn | Bằng chứng |
|---|---|---|
| Tài khoản (đăng nhập Google, màn Tài khoản) | Còn | Tab `account` ở `Settings.svelte:29,53`; `src/screens/AccountTab.svelte` tồn tại; `account-ui.test.ts` nằm trong `test:unit` (279 đạt) |
| Thông báo n5 (ngăn Thông báo, cuộc họp) | Còn | `src/lib/MeetingSettings.svelte` (gắn ở `GeneralTab.svelte:7,103`, nút `openNotif` mở ngăn "notifications"); `api.ts:182` kiểu `SettingsPane` có `"notifications"`; Rust `settings_pane.rs:65` `whitelist_maps_the_four_panes`; tab con ngăn Cuộc họp trong `Record.svelte` |
| Nâng cao AI | Còn | `src/ai/AiSettingsTab.svelte:368` `<details class="card aiadv" data-testid="ai-adv">`; `hoan-thien-1-ai-tab.spec.ts` chạy đạt |
| Sayboth (đổi tên) | Còn | `index.html:3 <title>Sayboth`, `tauri.conf.json:17 "title": "Sayboth"`, `NOTICE:3 Sayboth is released...`, 15 khoá locale chứa Sayboth ở mỗi ngôn ngữ |
| Nhãn người nói (n3) | Còn | `SpeakerChip.svelte`, `SpeakerHints.svelte`, `SpeakerUndoBar.svelte`, `SpeakerLabelsCard.svelte`; `speaker-labels-n3.spec.ts` và `speakers-n3.test.ts` đạt |
| Khoá vị trí phụ đề (ux-2) | Còn | `SubtitleTab.svelte:89-90` công tắc `sub.lock` gọi `api.subtitleSetLocked`; `subtitle/model.ts:12 position_locked`; Rust `src-tauri/src/subtitle/settings.rs`, `subtitle_set_locked.toml`, `subtitle_set_click_through.toml` có mặt; `check:caps` 171 lệnh đều có quyền |
| Tách tab Giới thiệu / Quyền / Cập nhật (ux-2) | Còn | `Settings.svelte:30-32`, `PermissionsTab.svelte` (67 dòng), `UpdatesTab.svelte` (51 dòng), `AboutTab.svelte` (69 dòng) |

Đối chiếu bổ sung: mọi tệp mà tac-gia và ux-2 thêm mới (so merge-base) đều có mặt trong bản gộp (0 tệp thiếu). Mọi tệp `src`, `crates`, `test` mà `feat/n5-cuoc-hop` đổi so với `origin/main` đều có mặt trong bản gộp.

## 4. Tên tác giả "Hope" và pháp nhân ManhHope

Tên hiển thị tác giả là **Hope** (viết hoa chữ H); pháp nhân **ManhHope** giữ nguyên ở LICENSE và NOTICE.

```
$ cat src/lib/author.ts
export const APP_AUTHOR = "Hope";
$ grep -n "APP_AUTHOR\|about-author" src/screens/AboutTab.svelte src/lib/PermWelcome.svelte
AboutTab.svelte:39:  ... data-testid="about-author">{APP_AUTHOR}
PermWelcome.svelte:83: ... {$_("pw.author", { values: { name: APP_AUTHOR } })}
$ grep -n '"set.about.author"\|"pw.author"' src/locales/*.json
en.json:145:  "set.about.author": "Author",     en.json:840:  "pw.author": "Author: {name}",
pt-PT.json:145:  "set.about.author": "Autor",   pt-PT.json:840:  "pw.author": "Autor: {name}",
$ grep -n ManhHope LICENSE NOTICE
NOTICE:3:Sayboth is released under the MIT licence (see LICENSE). Copyright (c) 2026 ManhHope.
LICENSE:3:Copyright (c) 2026 ManhHope
$ git diff chore/license-manhhope release/prep-1 -- LICENSE
(rỗng: LICENSE trùng khít nhánh license)
```

- Tên "Hope" đi qua hằng số `APP_AUTHOR`, nên chuỗi locale chỉ có "Autor/Author" và chỗ giữ `{name}`; không có chữ "hope" viết thường nào trong `en.json`, `pt-PT.json` hay `src/screens`.
- `test/e2e/tac-gia.spec.ts` khẳng định `APP_AUTHOR === "Hope"`, `about-author` có chữ `Hope`, Welcome hiện `Author: Hope` / `Autor: Hope`; đạt ở cả hai ngôn ngữ.
- Các chỗ khác còn chữ ManhHope (đều là pháp nhân, không phải tên hiển thị): `Cargo.toml:9`, `package.json:5`, `README.md:194`, `README.vi.md:196`, `scripts/gen-notice.mjs:42`. Không chỗ nào trong giao diện hiện "ManhHope".
- Trong NOTICE, dòng 3 đổi "Recorder Live Translate" thành "Sayboth" (đổi tên sản phẩm); phần "Copyright (c) 2026 ManhHope" không đổi. So với nhánh license, khác biệt thật của NOTICE (bỏ qua khác biệt xuống dòng) chỉ là 12 dòng thêm, 4 dòng bỏ: đổi tên sản phẩm ở dòng 1 và 3, số gói Rust 412 thành 416 (thêm `mac-notification-sys`, `notify-rust` từ n5). Không đụng pháp nhân.

## 5. Chuỗi giao diện chỉ có en và pt-PT

```
$ ls src/locales            -> en.json  pt-PT.json   (chỉ 2 tệp)
$ git ls-files | grep -iE "(^|/)(locales?|i18n|lang|translations?)/"
src/i18n/{checks,format,i18n.test,index,keys}.ts   src/locales/en.json   src/locales/pt-PT.json
$ src/i18n/index.ts:9  export const SUPPORTED_LOCALES = ["en", "pt-PT"] as const;
$ python: en 2037 khoá, pt-PT 2037 khoá, chỉ-có-en: {}, chỉ-có-pt: {}
$ npm run test:i18n -> 14/14 đạt (gồm "0 ky tu hay chuoi tieng Viet trong en va pt-PT", "tap khoa en va pt-PT khop nhau (0 thieu, 0 thua)", locale mặc định pt-PT)
$ npm run scan:i18n -> 163 tệp, 0 chuỗi cứng
```

Không có tệp ngôn ngữ thứ ba (không `vi`, `fr`...). Năm trang HTML (`index`, `quick`, `capture`, `subtitle`, `ask-ai`) đều `lang="pt-PT"` và `data-title-key`.

## 6. Mã nguồn và nhánh không bị đụng

- `release/prep-1` vẫn ở `33f2cf7`; không merge, không commit, không tag, không push. `origin/main`, `work/tac-gia-hope` (`7f304f9`), `feat/ux-2` (`d0804069`) không đổi.
- `git status --short` ngay sau khi chạy xong và khôi phục ảnh chụp: sạch (artefact build `target/`, `.e2e-dist/`, `test-results/` nằm trong `.gitignore`). Sau khi ghi báo cáo này, chỉ thêm đúng một tệp chưa theo dõi là `docs/review-prep-ux2-tacgia.md`.

## 7. Các lệnh đã chạy (để lặp lại)

```
cd /Volumes/Node/rlt-release-prep
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
npm run test:unit; npm run test:i18n; npm run test:api; npm run test:release
npm run check:caps; npm run scan:i18n
RLT_E2E_PORT=4811 npx playwright test --project=chromium
RLT_E2E_PORT=4812 npx playwright test --project=chromium-win
RLT_E2E_PORT=4813 npx playwright test test/e2e/ux-2-a11y-axe-tab-motion.spec.ts
git checkout -- test/e2e/screenshots      # khôi phục ảnh Playwright ghi đè
python3 -I scripts/release-prep/test-inventory.py --merged release/prep-1
```

(`.e2e-dist` dùng chung giữa các lần chạy Playwright nên ba lần chạy Playwright phải tuần tự, không song song.)

## 8. Việc còn lại của chủ

- Đọc báo cáo này rồi quyết định merge `release/prep-1` (không phải việc của reviewer).
- Nếu muốn, chạy bản dựng thật trên máy Windows và xem bằng mắt các tab Giới thiệu, Quyền, Cập nhật, Tài khoản.

## 9. Ghi chú không chặn (🟡 và 💭)

- 🟡 `Cargo.toml:9` `authors = ["ManhHope"]` không crate nào dùng (`authors.workspace = true`), gây cảnh báo `unused field authors in workspace.package` ở mỗi lệnh cargo. Không làm clippy đỏ. Bỏ dòng hoặc cho crate kế thừa. Đã có từ lượt 1.
- 🟡 `NOTICE` nên sinh lại bằng `node scripts/gen-notice.mjs` khi chốt bản phát hành để khớp `Cargo.lock` và `package-lock.json` cuối (như báo cáo lượt 1 mục 2).
- 💭 Công tắc "Thông báo ghi âm" (`set.gen.notify*`) bị gỡ bởi ux-2 U-19 là quyết định sản phẩm của ux-2, không phải lỗi gộp. Chủ nên biết đây là thay đổi hành vi so với `origin/main`.
- 💭 Số "trước" ở mục 2 lấy từ báo cáo của developer cho lượt 1 (cùng lệnh, cùng cách chạy); tôi không dựng lại bản cũ để chạy. Phần kiểm kê tên test thì tôi tự tính lại độc lập trên cả hai bản.
- 💭 `clippy` ra kết quả đệm (0.18s) vì nguồn không đổi từ lần biên dịch trước trong cùng phiên; cargo kiểm dấu vân tay nguồn nên kết quả vẫn đúng với HEAD này.
