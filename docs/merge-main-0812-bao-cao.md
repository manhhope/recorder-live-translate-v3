# Bao cao gop main 2026-12-08 (merge-main-0812)

Worktree sach: `projects/rlt-merge-0812`, nhanh `merge/main-0812`, tu `origin/main` = `cdb5f80` (sau `git fetch`).
Ban gop duoc day vao `origin/main` bang fast-forward. Khong tag, khong release, khong force push; khong dung repo `manhhope/recorder-live-translate-releases`; `test/ban-thu-2` va `deploy/server-mac-mini` khong duoc gop.

## 1. Hash tung merge (theo thu tu)

Moi nhanh deu tach ra tu `cdb5f80`. `git merge-tree --write-tree` bao khong xung dot truoc moi lan gop, va 5 lan gop `--no-ff` deu sach: **khong co xung dot nao o 5 merge**.

| # | Nhanh | Dau nhanh | Merge commit |
|---|---|---|---|
| 1 | fix/dang-nhap-loi-dich-vu | 6661802 | 5bd62c0 |
| 2 | fix/cong-tac-nguon-am-thanh | 6723e2a | a5b52c3 |
| 3 | fix/bien-ban-draft-no-connection | 6c68686 | 5d6e7b1 |
| 4 | feat/gioi-thieu-thong-tin | 8d1b2b6 | 3c66e00 |
| 5 | fix/n5-hien-thi | 09b65ad | e343717 |

## 2. Cherry-pick phan unslop

Nguon: `git log test/ban-thu-2..fix/unslop-giao-dien` (8 commit). `fix/unslop-giao-dien` dua tren `test/ban-thu-2`, nen khong gop nguyen nhanh.

Da chon (theo thu tu cu sang moi):

| Commit goc | Commit tren main | Noi dung |
|---|---|---|
| 1fb2cc3 | 14b6e00 | unslop #3: bien ban tach thong bao thieu khoa/chua dong y khoi "No connection" |
| 3db1703 | 563e9e6 | unslop #4: QuotaPill dung bieu tuong info cho trang thai nodata |
| 6d3b378 | 2f31956 | unslop #5 #6 #7: nut X the nhac hop, focus, role=status |
| fe0a146 | 59fc94e | unslop #8: tablist ngon ngu bien ban theo WAI-ARIA |
| c0c67b6 | 33a588f | unslop #10 #11: mot nut Bat dau, cl.perm.no, khoa nut nguon khi dang doi Rust (CO XUNG DOT, xem muc 3) |
| 4a5b14b | 9278666 | DEV-F: axe va focus ban phim cho 3 man |
| 9068515 | a743f09 | bao cao sua loi giao dien unslop kem log chay that |

Bo qua / loai:

| Commit | Ly do |
|---|---|
| 64543c9 (alias OpenedSources, clippy type_complexity) | Trung hoan toan voi 6723e2a da vao main o merge #2; cherry-pick ra rong, bo qua |
| fb1b2ce (api.tapme.space, RLT_ACCOUNT_API_BASE, CF-Connecting-IP) | Doi dia chi server tai khoan; nam ngoai pham vi, de lam viec rieng |
| 9a5cfbf (bao cao doi dia chi server tai khoan sang api.tapme.space) | Tai lieu cua ban thu 2 gan voi fb1b2ce |
| Cac merge 0119c0a, 458c228, 72eb7f2, 3698741, eaf02de | Merge noi bo vao test/ban-thu-2; 5 nhanh da duoc gop truc tiep o muc 1 |

Kiem tra: `git diff origin/main..HEAD` (dong them) khong chua `RLT_ACCOUNT_API_BASE`, `api.tapme.space`, `win-test-build`, `CF-Connecting`; `git log origin/main..HEAD -S"api.tapme.space"` va `-S"CF-Connecting-IP"` rong; `fb1b2ce`, `9a5cfbf` khong co trong lich su moi. (Mot so tai lieu cu da co san tren `origin/main` nhac `win-test-build`; khong phai thay doi cua dot nay.)

## 3. Xung dot da giai

Chi 1 cho: `src/screens/Record.svelte` khi cherry-pick c0c67b6.

- Nhanh unslop dua tren `test/ban-thu-2` co `accountMode` (che do tai khoan) va `ready = (hasKey || accountMode) && ...`. `origin/main` chua co `accountMode` (tinh nang do nam o ban thu 2), chi co `ready = hasKey && permsOk && !!mode`.
- Y cua commit unslop: bo nut `cl-go` o checklist va bien `ready` (trang thai trong chi con mot nut Bat dau). Y cua main: khong co `accountMode`.
- Cach giai: bo dong `ready` (dung theo y unslop) va **khong** them `accountMode` vao main (neu them se la ma chet va keo theo phan tai khoan chua duoc duyet). Phan con lai cua commit (srcBusy `$state`, `data-testid="rec-start"`, `cl.perm.no`, `disabled={srcBusy}`) ap dung nguyen.

## 4. An hai hang EULA va PRIVACY o Gioi thieu (commit af1563b)

- `src/lib/support.ts`: them `export const SHOW_LEGAL_LINKS = false;`.
- `src/screens/AboutTab.svelte`: hai hang `about-eula`, `about-privacy` boc trong `{#if SHOW_LEGAL_LINKS}`. Dat `true` la hien lai.
- Giu nguyen: ma hai nut, `RELEASE_DOCS`, `SUPPORT.eulaUrl/privacyUrl`, allowlist trong `src-tauri/src/external.rs`, ban nhap `docs/release-repo/EULA.md` va `PRIVACY.md`, dong "© 2026 Nome", email ho tro, hang Giay phep ben thu ba.
- Khong doi chuoi dich nao (khong dung toi `src/locales/*` trong commit nay).
- `test/e2e/hoan-thien-1-about.spec.ts`: ca 3 ngon ngu (vi, en, pt-PT) kiem ban quyen Nome, hang Giay phep ben thu ba hien, email mailto; khi co tat thi kiem hai hang vang mat va khong co lan goi `open_external`, khi co bat thi kiem lai hai lien ket nhu cu. Test "mo lien ket phap ly loi" duoc `test.skip` khi co tat (1 test skip).
- Ngoai yeu cau: `test/e2e/dev-f-a11y-ba-man.spec.ts` (tu cherry-pick 4a5b14b) tab toi `about-eula`, nen cung duoc cho theo co: khi co tat thi tab toi `lic-open` va Enter mo hop thoai Giay phep. Khong sua test nay thi Playwright do.

## 5. Ket qua chay tren ban gop (truoc khi day), HEAD = af1563b

Log day du trong `docs/merge-main-0812-log/`.

| Buoc | Lenh | Ket qua |
|---|---|---|
| Rust test | `cargo test --workspace` | exit 0; tong 1979 passed, 0 failed, 6 ignored (cargo-test.txt) |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, "Finished `dev` profile" (clippy.txt) |
| Unit | `npm run test:unit` | tests 310, pass 310, fail 0 |
| i18n | `npm run test:i18n` | tests 20, pass 20, fail 0 |
| Quet chuoi cung | `npm run scan:i18n` | "Quet 177 tep trong src/ ... So chuoi cung tim thay: 0" |
| Quyen | `npm run check:caps` | exit 0, cac dong OK |
| Playwright | `npx playwright test` (project chromium va chromium-win) | exit 0; 981 passed, 206 skipped (gom ux-shots chup anh co san va 1 test moi skip), 0 failed |

Playwright chay voi `RLT_E2E_PORT=4391`. Ket thuc, `git status` sach (khong anh nao bi doi).

## 6. Day len origin/main va CI

Xem muc 7 (ghi sau khi day).
