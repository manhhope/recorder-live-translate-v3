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

- `git push origin HEAD:main`: `cdb5f80..c2c13d7`, fast-forward, khong force. `git rev-parse origin/main` ngay sau do = **c2c13d7b5d8839fc7d2397a914e342b5d8c42b60** (commit c2c13d7 la commit bao cao; noi dung code da kiem la af1563b). Commit sau do chi cap nhat muc nay cua file bao cao.
- Khong co tag hay release nao do toi tao. Workflow `auto-tag` tu chay khi push len main (run 47969924062) va ket thuc "success"; `git tag --contains c2c13d7` rong, tag moi nhat van la v3.0.5 (cu hon).

### Trang thai CI cua c2c13d7: DO (failure)

Run `ci` 47969924090, da chay lai job loi (attempt 2), van do.

| Job | Ket qua | Ghi chu |
|---|---|---|
| web | success | |
| windows | failure | Loi o buoc checkout: `invalid path 'docs/n2-kiem-chung/check<dau hai cham>caps.txt'` (ten file co dau `:` khong hop le tren Windows). File nay (va `docs/n5-kiem-chung/check<dau hai cham>caps.txt`) da co san trong `cdb5f80`, khong thuoc dot gop nay. Job nay co `continue-on-error: true` va ghi chu "CHUA TUNG CHAY". |
| rust | failure | `cargo test --workspace`: 368 passed, **1 failed**, o ca 2 lan chay (khac test moi lan) |

Test hong cua job rust (cung nhom `session::source_toggle_tests`, panic o `src-tauri/src/session/source_toggle_tests.rs:322`):
- Lan 1: `session::source_toggle_tests::system_on_at_start_then_off_mid_session_stops_capture_and_sending`, thay `[3000, 1000, 1000, 1000, 1000, 1000, 1000]`.
- Lan 2: `session::source_toggle_tests::mic_on_at_start_then_off_mid_session_stops_capture_and_sending`, thay `[3000, 2000, 2000, 2000, 2000, 2000]`.

Phan tich ban dau (chua sua): `3000` la khung tron Micro (1000) + He thong (2000) (`BOTH`). Nghia la mot khung da tron truoc luc tat nguon van len Soniox sau khi `set_source(off, false)` tra ve, dung vao cho test khang dinh khong con khung tron nao. Test duoc dua vao tu nhanh `fix/cong-tac-nguon-am-thanh` (commit dbff81d), chua tung chay tren CI. Tren may toi, `cargo test --workspace` day du xanh va chay rieng `source_toggle_tests` 25 lan lien tiep deu xanh, nen day la loi tuy thoi diem (race) hien ra tren runner cham; chua phan biet duoc test qua chat hay mot khung dang bay that su o ma san pham. Toi khong sua trong dot nay vi ngoai pham vi da giao.

De xuat (chua lam): dev xem lai `on_at_start_then_off_stops_capture_and_frames` (lay `from` sau khi cho het khung dang bay, hoac chap nhan toi da mot khung tron cuoi), hoac xem co can khoa/xa hang doi cua mixer trong `set_source` khi tat nguon.


---

# Lượt 2: nhánh `integration/main-0812` (merge `feat/noi-lease` + cherry-pick `fb1b2ce`)

Việc t_70244fe7fefa, Developer, 2026-12-08. File này đã có phần "lượt 1" ở trên (merge 5 nhánh fix, từ `cdb5f80`) và đã nằm trên `origin/main`; phần này nối thêm bên dưới, không sửa phần cũ.

## 1. Hash

| Mốc | Hash |
|---|---|
| `origin/main` (điểm xuất phát) | `69e0370e4802e1bd238644cd1a05526d41e64362` |
| `main` cục bộ TRƯỚC khi chạy | `cdb5f8062be98296bc95b2344157e2f4d3b16e9c` (tổ tiên của `origin/main`, chậm 30 commit) |
| `feat/noi-lease` (đầu nhánh, không đổi) | `93f36f0c1fa181e6507e0276a55e0ac59eb9ffeb` |
| Merge `feat/noi-lease` | `5439a71` |
| Cherry-pick `fb1b2ce` thành | `b228737` (= đầu `integration/main-0812`, đầy đủ `b228737ee960fab390e5be125fe500ae919e332a`) |
| Cây chính `fix-subtitle-autohide` (không đụng) | `a2ee00ce90b255472b76bf3f7dd68791df697510`, các thay đổi dở vẫn nguyên |
| `feat/macos-native` | Không có nhánh tên này trong repo (cục bộ lẫn `origin`), nên không có gì để đụng. Mọi ref khác không đổi (xem mục 5) |

Worktree sạch: `/Volumes/Node/rlt-integration-main-0812`, nhánh `integration/main-0812`, tạo bằng `git worktree add -b integration/main-0812 ... 69e0370`. `CARGO_TARGET_DIR=/tmp/rlt-target-0812` riêng.

`git log --oneline` (đầu nhánh):

```
b228737 feat(ban-thu-2): server tai khoan doi sang https://api.tapme.space (mac dinh ban phat hanh, RLT_ACCOUNT_API_BASE luc build), ...
5439a71 Merge branch 'feat/noi-lease' into integration/main-0812
93f36f0 fix(lease): RV-L1 reported_base sau noi lai, RV-L2 ws_url allowlist bang parser URL, RV-L3 thong diep lease_active
0aca14b refactor(record): bo ready/accountMode, dua dieu kien khoa vao guard.canStart
...
```

Ghi chú về `feat/noi-lease`: nhánh có 14 commit hơn `origin/main`, trong đó có các commit allowlist/deploy Mac mini (`04ba394`, `95fe71e`...) đi theo nhánh này. Chúng vào đúng như thiết kế (chủ đã duyệt `feat/noi-lease` PASS ở `docs/review-noi-lease-vong2.md`); không có nội dung từ `feat/docs-core`, `feat/javis-sync`, `db/speaker-labels-ai-docs`, `release/prep-1-*`, `test/ban-thu-2` (ngoài đúng 1 commit `fb1b2ce` được chọn), `spike/pause-billing`.

## 2. Xung đột và cách giải

Merge `feat/noi-lease` (đúng 2 file, như `docs/phan-loai-nhanh.md` dự đoán):

1. `package.json`, script `test:unit`: một dòng dài, hai phía cùng sửa. `origin/main` thêm `src/ai/minutes-gate.test.ts`, `feat/noi-lease` thêm `src/lib/lease.test.ts`. Giải: giữ cả hai (lấy dòng của main, thêm `src/lib/lease.test.ts` ở cuối như phía lease). Kiểm: tập file test sau gộp = hợp của hai phía (45 file, không trùng), JSON hợp lệ. Không còn khác biệt nào khác ở `package.json`.
2. `src/screens/Record.svelte`, hai chỗ trong danh sách kiểm (`ol.cl`):
   - Hàng khoá/quyền: main đổi nhãn quyền thành `$_(permsOk ? "cl.perm.ok" : "cl.perm.no")` (unslop #10/#11); lease đổi `hasKey` thành `guard.hasKey` (refactor `0aca14b`, `hasKey` cục bộ đã bị bỏ). Giải: giữ `guard.hasKey` cho hàng khoá VÀ nhãn `cl.perm.no` của main.
   - Nút `cl-go` + gợi ý `cl.wait`: main đã bỏ cả hai khỏi danh sách (chỉ còn một nút Bắt đầu, unslop #10/#11); lease chỉ sửa điều kiện của nút đó sang `guard.canStart`. Giải: giữ phía main (không có nút trong danh sách). Điều kiện khoá của nút Bắt đầu thật đã ở `guard.canStart` (dòng 154 của `Record.svelte`), nên ý của lease vẫn nguyên. Trong `src/` không còn tham chiếu `ready` hay `cl-go`; trong `test/` chỉ còn hai ca `ux-u02-lista-primeiro-uso.spec.ts` khẳng định `cl-go` KHÔNG tồn tại (khớp với phía main).

Cherry-pick `fb1b2ce` (1 xung đột):

3. `.github/workflows/win-test-build.yml`: xóa ở `integration` (file chỉ có ở `test/ban-thu-2`, là workflow build bản thử Windows), sửa ở `fb1b2ce` (đổi `RLT_ACCOUNT_API_BASE` cố định sang `api.tapme.space`). Giải: giữ xóa (`git rm`): workflow thuộc nhánh thử, không phải của main. Ý chính của commit vẫn đủ ở mã: `src-tauri/src/account/mod.rs` (`DEFAULT_RELEASE_API_BASE = "https://api.tapme.space"`, ưu tiên: biến lúc chạy chỉ bản debug > biến lúc build `RLT_ACCOUNT_API_BASE` > mặc định bản phát hành), `server/src/config.rs`, `server/src/http.rs` (`RLT_TRUST_CF_CONNECTING_IP`, chỉ tin `CF-Connecting-IP` từ loopback), `docs/trien-khai-server-mac-mini.md`. Hệ quả cần chủ biết: bản build Windows thử sẽ không còn có workflow tự đặt biến này trên main; build phát hành dùng mặc định `api.tapme.space`.

Kiểm dấu xung đột: `git grep -n -E '^(<<<<<<< |=======$|>>>>>>> )'` trên cây ra rỗng.

## 3. Output các bước kiểm (chạy thật trong worktree, KHÔNG gọi Soniox hay Google thật)

Log đầy đủ: `docs/merge-main-0812-bao-cao-logs/` (`0-npm-ci.log` đến `5-playwright.log`, `run.sh` là script đã chạy). Playwright chạy với mock Tauri của repo (`test/e2e/tauri-mock.ts`) trên server vite cục bộ. Cargo: các test cần Soniox thật được đánh `#[ignore]` và KHÔNG được chạy. `npm ci` cần mạng đến registry npm, không liên quan Soniox/Google.

Bảng tổng:

| # | Lệnh | Exit | Kết quả |
|---|---|---|---|
| 1 | `cargo test --workspace` | 0 | 2021 passed, 0 failed, 7 ignored (cộng từ 91 dòng `test result`) |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` | 0 | 0 dòng `warning` |
| 3 | `npm run test:unit` | 0 | tests 320, pass 320, fail 0 |
| 4 | `npm run test:i18n` | 0 | tests 20, pass 20, fail 0 |
| 5 | `RLT_E2E_PORT=4392 npx playwright test` (chromium + chromium-win) | 0 | 1011 passed, 206 skipped, 0 failed |

Không bước nào bị bỏ qua. Ghi chú: 7 test cargo `ignored` là test đo tay và test gọi Soniox thật (ví dụ `real_lease_gives_a_working_temp_key_for_one_short_stream ... ignored, goi Soniox that, ton tien: chay tay`); đăng nhập Google thật và Soniox thật VẪN chưa được kiểm bằng chạy thật. Hai dòng `✘` trong Playwright (`known-bugs.spec.ts` P-02, P-06) là test `test.fail()` có chủ đích, tính vào số passed.

Đuôi từng log, nguyên văn:

### 1. cargo test --workspace
```
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
...(91 dòng "test result", tổng đã cộng ở trên)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

EXIT=0
```

### 2. cargo clippy -D warnings
```
    Checking tauri-runtime v2.12.2
    Checking tray-icon v0.25.1
    Checking tauri-runtime-wry v2.12.3
    Checking tauri-plugin-single-instance v2.5.5
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 37.73s
EXIT=0
```

### 3. npm run test:unit
```
✔ moi lenh subtitle_* cua thanh cong cu co dieu khien tuong ung trong tab Cai dat (0.575625ms)
✔ tab Cai dat > Phu de co ghi chu loi ban phim, khoa i18n co o ca en va pt-PT (2.368166ms)
✔ khoa vi tri va click xuyen qua: co o thanh cong cu, tab Cai dat, api, ca hai ngon ngu; khoa chan keo cua so (1.094334ms)
ℹ tests 320
ℹ suites 0
ℹ pass 320
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 2470.444916
EXIT=0
```

### 4. npm run test:i18n
```
✔ script quet chuoi cung bat duoc chuoi cung va cho qua ma dung i18n (187.804209ms)
✔ applyDocLocale: lang theo ngon ngu dang dung, tieu de theo khoa data-title-key; ngon ngu la hoac khong co khoa thi giu nguyen (0.10375ms)
✔ moi tieu de trang html co khoa doc.title.* trong ca ba ngon ngu (0.219625ms)
ℹ tests 20
ℹ suites 0
ℹ pass 20
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 393.929625
EXIT=0
```

### 5. Playwright
```
  ✘   520 [chromium] › test/e2e/known-bugs.spec.ts:24:3 › Loi da biet › P-02 ma loi la khong sinh canh bao i18n 'missing key' (263ms)
  ✘   524 [chromium] › test/e2e/known-bugs.spec.ts:67:3 › Loi da biet › P-06 o 820 px khi dang ghi, o ngon ngu dich khong bi nut nguon am thanh de len (276ms)
  ✓  1215 [chromium-win] › test/e2e/windows.spec.ts:14:3 › Windows › khong chuoi nao tren man Ghi con ⌘ hay macOS (235ms)
  ✓  1212 [chromium-win] › test/e2e/huong-dan-model.spec.ts:218:5 › Huong dan model (pt-PT) › AC-HM-18: ngoai tuyen van mo va hien du noi dung (688ms)
  ✓  1216 [chromium-win] › test/e2e/windows.spec.ts:22:3 › Windows: cap nhat (US-33) › ban moi tai va cai duoc, khong co loi nhac TCC/Keychain cua macOS (397ms)
  ✓  1217 [chromium-win] › test/e2e/windows.spec.ts:34:3 › Windows: cap nhat (US-33) › chu ky sai: khong cai (336ms)

  206 skipped
  1011 passed (2.2m)
EXIT=0
```

## 4. Trạng thái `main`

- Cả 5 bước xanh (exit 0, 0 failed), nên `main` cục bộ được fast-forward từ `cdb5f80` lên đầu `integration/main-0812` bằng `git merge --ff-only` chạy trong worktree đang giữ `main` (`/Volumes/Node/rlt-merge-final-main`). Mã đã kiểm là `b228737`; đầu nhánh sau đó chỉ thêm một commit tài liệu (báo cáo này và `docs/merge-main-0812-bao-cao-logs/`), nên `main` sau = đầu `integration/main-0812` (xem `git rev-parse main integration/main-0812`, hai hash bằng nhau).
- Chưa push, chưa tag, chưa deploy. `origin/main` vẫn ở `69e0370`. Chủ tự push khi đồng ý.

## 5. Bằng chứng không đụng thứ khác

- `git for-each-ref` trước và sau: mọi ref khác `integration/main-0812` và `main` giữ nguyên hash (so sánh diff ra rỗng). Không có ref `feat/macos-native` (cục bộ hay remote).
- Cây chính `projects/recorder-live-translate-v3` (nhánh `fix-subtitle-autohide`): `git status --short` trước và sau giống hệt.
- Không chạy `git push`, không deploy, không gọi API Soniox hay Google thật.

## 6. Việc để chủ

- Đọc báo cáo, duyệt kết quả merge; tự push `main` khi đồng ý.
- Thử Soniox thật với khoá và đăng nhập Google thật (chưa kiểm).
- Xóa worktree `/Volumes/Node/rlt-integration-main-0812` khi không cần nữa (`git worktree remove`).
