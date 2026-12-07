# Review chuỗi N-7, N-2, N-5, đổi tên Sayboth

Người review: Reviewer (headless, thẻ t_99a120b8e689). Ngày: 2026-12-07.
Chuỗi nhánh (tuyến tính): `feat/n7-thuat-ngu` (9884da2) -> `feat/n2-bien-ban` (2e90316) -> `feat/n5-cuoc-hop` (903ea41) -> `feat/doi-ten-sayboth` (78490b6). Gốc so sánh: `hoan-thien-1` (d9da88d).
Không merge, không sửa mã nguồn. Cây `/Volumes/Node/rlt-doi-ten-sayboth` chỉ khác ở file review này (bằng chứng ở mục 5.2).
Bản này sửa lỗi của lần trước: đối chiếu từng tiêu chí N-7 và N-2 (mục 7), chép output lệnh thật (mục 5.1), dán `git status` (mục 5.2).

## 1. Tóm tắt

- **Kết luận: NO-GO.** Có 1 lỗi chặn (🔴) do N-7 gây ra và hai nhánh sau thừa hưởng: lớp giả Tauri của test e2e (`test/e2e/tauri-mock.ts`) không có các lệnh mới, nên 463 test Playwright đỏ ở đầu chuỗi. Gốc d9da88d xanh hoàn toàn (675 qua, 0 đỏ).
- Con số "22 test đỏ" trong báo cáo developer là sai về quy mô: nó chỉ đếm 2 file spec (`hoan-thien-1-about.spec.ts`, `settings.spec.ts`). Chạy toàn bộ thì đỏ 452 (N-7), 463 (N-2, N-5, đổi tên).
- Phần còn lại tốt: `cargo test --workspace` xanh (1590 qua, 0 đỏ), clippy `-D warnings` sạch, `npm test` xanh, `check:caps` đạt, `scan:i18n` 0 chuỗi cứng, NOTICE khớp, N-5 đúng ràng buộc (mặc định tắt, chỉ nhắc, không tự ghi, không G2), giao diện chỉ en và pt-PT.

## 2. Bảng kết quả theo nhánh

| Nhánh | Playwright toàn bộ (chromium + chromium-win) | Kết luận |
|---|---|---|
| gốc `hoan-thien-1` d9da88d | 675 qua, 0 đỏ, 204 bỏ qua, EXIT=0 | tham chiếu xanh |
| `feat/n7-thuat-ngu` 9884da2 | 223 qua, **452 đỏ**, 204 bỏ qua | **FAIL** |
| `feat/n2-bien-ban` 2e90316 | 212 qua, **463 đỏ** | **FAIL** |
| `feat/n5-cuoc-hop` 903ea41 | 212 qua, **463 đỏ** | **FAIL** |
| `feat/doi-ten-sayboth` 78490b6 | 212 qua, **463 đỏ**, 204 bỏ qua | **FAIL** (do thừa hưởng; phần đổi tên tự nó không gây đỏ) |

Mỗi lần chạy dùng cổng riêng (4401 đến 4405), thư mục kết quả riêng. Bằng chứng: `/tmp/rev/pw-base.txt`, `pw-n7.txt`, `pw-n2.txt`, `pw-n5.txt`, `pw-final.txt`.
Sau mỗi lần chạy tôi đã `git checkout -- test/e2e/screenshots` và `git clean` vì Playwright ghi đè ảnh chụp đã theo dõi.

## 3. Nguyên nhân gốc của lỗi Playwright

Lỗi hiện ra là `lenh Tauri khong co trong lop gia` (`mock_unhandled:<lệnh>`). `fixtures.ts:113-114` (afterEach) khẳng định danh sách `__rlt.unhandled` rỗng, nên chỉ cần giao diện gọi MỘT lệnh không có trong mock lúc tải là test đó đỏ.

Đây là **hồi quy thật** của chuỗi nhánh, không phải môi trường, không phải do đổi tên: gốc d9da88d xanh với cùng cấu hình, cùng máy.

Bằng chứng theo nhánh:

- **N-7** thêm 3 lệnh mà giao diện gọi ngay khi tải: `glossary_projects`, `glossary_preview`, `session_get_project` (`src/lib/api.ts:335-358`). Mock (`test/e2e/tauri-mock.ts:467`) chỉ có `glossary_list: () => []`. Kết quả: 452 đỏ.
- **N-2** thêm `minutes_langs` (`src/ai/minutes.ts:43`, dùng ở `Sessions.svelte`): +11 đỏ, thành 463.
- **N-5** thêm `meeting_get`, `meeting_note_recording_success` (`src/lib/api.ts:360-375`): số đỏ vẫn 463 vì cùng các test đã đỏ từ trước (các test đó đã chết vì N-7), nhưng hai lệnh này cũng không có trong mock.
- `test/e2e/tauri-mock.ts` không được sửa ở nhánh nào trong chuỗi.

Thử nghiệm xác nhận (bản sao tạm `/tmp/rev/probe`, không đụng repo): chèn 6 stub vào mock (`glossary_projects` -> `[]`, `glossary_preview` -> đối tượng 0, `session_get_project` -> `null`, `minutes_langs` -> `[]`, `meeting_get` và `meeting_note_recording_success` -> MeetingView tắt) thì còn **22 đỏ / 653 qua** (`/tmp/rev/pw-probe.txt`). 22 đỏ còn lại là lỗi test thật, developer phải sửa, gồm:

1. `test/e2e/ai-summary.spec.ts` (11 test): N-2 thay `SummaryCard` bằng `MinutesCard` (`src/ai/AskAiPopup.svelte:9,688`), `data-testid="sum-card"` giờ chỉ còn trong `SummaryCard.svelte` không dùng nữa. Spec lỗi thời, cần viết lại cho `MinutesCard` hoặc gỡ cùng `SummaryCard.svelte`.
2. `test/e2e/record.spec.ts:4` (1 test): tham số `session_start` giờ có thêm `projectId: null`, mong đợi cũ không khớp.
3. `test/e2e/responsive.spec.ts` (6 test) và `select-khong-cat-chu.spec.ts:63` (1 test): giao diện gọi `glossary_terms` (`api.ts:342`) mà mock không có, báo `missing key err.mockunhandled:glossaryterms`. Cần thêm `glossary_terms` vào mock.
4. `select-khong-cat-chu.spec.ts:38` (2 test): selector `.cfg .sel` giờ trúng thêm ô chọn dự án mới (không có `.v`, `.i`), cần thu hẹp selector.

## 4. Yêu cầu sửa cho developer (một lần, đủ)

🔴 Chặn:

- **R-1.** Bổ sung vào `test/e2e/tauri-mock.ts` (cạnh dòng 467) đủ các lệnh mới: `glossary_projects`, `glossary_preview`, `glossary_terms`, `session_get_project`, `minutes_langs`, `meeting_get`, `meeting_note_recording_success`; rà thêm toàn bộ lệnh mới đăng ký ở `src-tauri` của chuỗi (N-7: lệnh thuật ngữ theo phạm vi/dự án, N-2: lệnh biên bản, N-5: 9 lệnh nhắc họp) để mock có đủ. Cách rà: so danh sách `invoke_handler` ở gốc và ở đầu chuỗi, lệnh nào mới thì phải có mặt trong mock hoặc có test riêng kiểm chứng.
- **R-2.** Sửa 22 test còn đỏ theo mục 3 (ai-summary, record, responsive, select-khong-cat-chu).
- **R-3.** Báo cáo developer phải chạy TOÀN BỘ Playwright ở mỗi đầu nhánh và ghi số thật, không chỉ hai file.

Đề xuất tách commit: R-1 trả về nhánh N-7 (nơi lỗi bắt đầu) rồi cập nhật lên N-2, N-5, đổi tên, để mỗi nhánh xanh độc lập; hiện cả ba nhánh N-7, N-2, N-5 đều FAIL.

🟡 Nên sửa:

- **R-4.** Tên pháp nhân: quyết định của chủ lúc 20:00 là "Tên pháp nhân trong LICENSE/NOTICE: ManhHope". Nhánh đổi tên vẫn để `LICENSE` là `Copyright (c) 2026 manhhope` và `src/lib/support.ts:3` có `company: ""`. Cần đối chiếu: nếu chủ muốn viết đúng hoa thường "ManhHope" thì sửa LICENSE và điền `company`; nếu giữ như cũ thì ghi rõ trong ADR để khỏi bị hiểu là bỏ sót.
- **R-5.** `src/ai/SummaryCard.svelte` không còn được dùng sau N-2; gỡ đi cùng spec cũ cho gọn (không bắt buộc).

💭 Gợi ý nhỏ:

- `crates/rlt-docs/src/docx.rs:200` tạo chuỗi `"[Ảnh: {}]"` (tiếng Việt) chèn vào văn bản trích từ tài liệu. Chuỗi này đi vào nội dung gửi cho AI, không hiện trên giao diện, nên không chặn, nhưng nên đổi sang nhãn trung tính, ví dụ `[Image: ...]`, cho nhất quán với yêu cầu giao diện chỉ en và pt-PT.

## 5. Lệnh ở đầu chuỗi (78490b6)

| Lệnh | Kết quả |
|---|---|
| `cargo test --workspace` | EXIT=0, 62 bộ, **1590 qua, 0 đỏ, 6 bỏ qua** (`/tmp/rev/cargo-test.txt`) |
| `cargo clippy --workspace --all-targets -- -D warnings` | EXIT=0, không cảnh báo (`/tmp/rev/clippy.txt`) |
| `npm test` (unit, i18n, api, release) | 247 + 12 + 7 + 11 test qua, 0 đỏ (`/tmp/rev/npm-all.txt`) |
| `check:caps` | đạt: ask-ai chỉ có 7 quyền tài liệu, 3 quyền ảnh, 5 quyền session phụ; 13 lệnh `javis_ask_*` có trong manifest |
| `scan:i18n` (`scripts/scan-hardcoded.mjs src`) | quét 149 tệp, **0** chuỗi cứng |
| Playwright toàn bộ (cổng riêng, 2 project) | **463 đỏ**, 212 qua, 204 bỏ qua (xem mục 3) |
| NOTICE | khớp: phụ thuộc N-5 mới (`tauri-plugin-notification` và kéo theo) đã có trong NOTICE; 5 crate chưa liệt kê (zbus và đi kèm) chỉ dành cho Linux, kiểm bằng `cargo tree --target`, mà `scripts/gen-notice.mjs` chỉ sinh cho Windows + macOS nên không cần có |

Ghi chú về phạm vi: tôi chạy cargo, clippy, npm, caps, scan ở đầu chuỗi (đã chứa mã của cả ba nhánh), không chạy riêng từng bộ này ở từng đầu nhánh trung gian; chỉ Playwright mới chạy ở mọi đầu nhánh vì đó là nơi lỗi nằm.

### 5.1 Output lệnh thật (trích nguyên văn từ `/tmp/rev/*.txt`, đã chạy tại 78490b6)

`cargo test --workspace` (`/tmp/rev/cargo-test.txt`, tổng hợp bằng `grep '^test result'`):

```
62 suite, passed=1590 failed=0 ignored=6
...
   Doc-tests rlt_store
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
EXIT=0
```

`cargo clippy --workspace --all-targets -- -D warnings` (`/tmp/rev/clippy.txt`):

```
    Checking rlt-quick v3.0.5 (/Volumes/Node/rlt-doi-ten-sayboth/crates/rlt-quick)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.71s
EXIT=0
```

`npm test` (`/tmp/rev/npm-all.txt`, bốn bộ liên tiếp):

```
ℹ tests 247   ℹ pass 247   ℹ fail 0      (unit)
ℹ tests 12    ℹ pass 12    ℹ fail 0      (i18n)
ℹ tests 7     ℹ pass 7     ℹ fail 0      (api)
ℹ tests 11    ℹ pass 11    ℹ fail 0      (release)
```

`npm run check:caps`:

```
OK: ask-ai chi co 7 quyen tai lieu can cho upload/xem/gan, khong co quyen thong ke/xoa/thu hoi
OK: ask-ai chi co 3 quyen anh (them, go, dong y gui anh), khong clipboard/fs/shell/dialog/http; thu hoi dong y gui anh chi o main
OK: ask-ai chi co 5 quyen session phu; thu hoi dong y gui session chi o main
OK: 13 lenh javis_ask_* co trong manifest, du quyen o main.json; ask-ai co dung 4 (status, accept_consent, verify_brain, use_brain_anyway); khong quyen thua o cua so phu (giao dien goi 13 lenh)
```

`npm run scan:i18n`:

```
> node scripts/scan-hardcoded.mjs src
Quet 149 tep trong src/ (bo qua locales, i18n)
So chuoi cung tim thay: 0
```

Playwright toàn bộ, đầu mỗi nhánh (dòng tổng hợp cuối mỗi file, `grep -E '^\s+[0-9]+ (failed|passed|skipped)'`):

```
pw-base  (d9da88d gốc)   :  204 skipped; 675 passed (1.3m)            EXIT=0
pw-n7    (9884da2)       :  452 failed; 204 skipped; 223 passed (4.7m) EXIT=1
pw-n2    (2e90316)       :  463 failed; 204 skipped; 212 passed (4.9m) EXIT=1
pw-n5    (903ea41)       :  463 failed; 204 skipped; 212 passed (4.2m) EXIT=1
pw-final (78490b6)       :  463 failed; 204 skipped; 212 passed (4.2m) EXIT=1
pw-probe (bản sao + 6 stub): 22 failed; 204 skipped; 653 passed (1.6m) EXIT=1
```

Mẫu dòng lỗi (nguyên văn trong `/tmp/rev/pw-final.txt`): `[chromium-win] › test/e2e/windows.spec.ts:14:3 › Windows › khong chuoi nao tren man Ghi con ⌘ hay macOS`.

### 5.2 Bằng chứng `git status` (điều kiện 7)

Chạy sau khi ghi xong báo cáo, trong `/Volumes/Node/rlt-doi-ten-sayboth` (đã `git checkout -- test/e2e/screenshots` để bỏ ảnh chụp Playwright ghi đè):

```
$ git status --short
?? docs/review-n7-n2-n5-doi-ten.md
$ git log -1 --oneline
78490b6 Doi ten hien thi sang Sayboth (phuong an A1): chuoi en, pt-PT, quyen macOS, NOTICE, README, test
$ git branch --show-current
feat/doi-ten-sayboth
$ git diff --stat
(rong: không có file đã theo dõi nào bị sửa)
$ git status --short --ignored
?? docs/review-n7-n2-n5-doi-ten.md
!! .e2e-dist/
!! node_modules/
!! src-tauri/gen/
!! target/
!! test-results/
```

Cây chỉ khác đúng một file là báo cáo này; các mục `!!` là thư mục build và kết quả test bị `.gitignore` bỏ qua. Tôi không sửa mã nguồn, không commit, không merge, không tag.

## 6. Kiểm giao diện (en, pt-PT, tên Sayboth)

- `src/i18n/locales`: chỉ có `en.json` và `pt-PT.json`, cùng 1901 khóa, 0 ký tự tiếng Việt, không có "Recorder Live" trong chuỗi giao diện. ĐẠT.
- Quét ký tự tiếng Việt trong `src`, `src-tauri`, `crates` (loại test, chú thích, dữ liệu mẫu): chỉ còn `docx.rs:200` (mục 4, 💭) và vài chuỗi trong test/dữ liệu thử nghiệm bản địa hóa thuật toán (hợp lệ). ĐẠT, trừ ghi chú trên.
- `git grep "Recorder Live Translate"` ngoài `docs/`: chỉ còn trong chú thích mã, dữ liệu mẫu .NET, mô tả `Cargo.toml`, bảng bên thứ ba, một chuỗi test và `productName`. Đúng ADR A1: giữ `productName`, identifier `com.mmola.recorderlivetranslate`, khóa Keychain, scheme `rlt://`, endpoint và pubkey cập nhật, tài nguyên `RLT-*`, kho releases; chỉ đổi chuỗi hiển thị (README, README.vi, `about.hbs`, `gen-notice.mjs`, NOTICE, `Info.plist` + `CFBundleDisplayName`, lproj, `drive_google.rs`, `index.html`, `shell/mod.rs:208`, `support.rs`, `ReportDialog.svelte`, tiêu đề cửa sổ trong `tauri.conf.json`, `release.yml`, 11 khóa en và 11 khóa pt-PT, 2 file e2e). ĐẠT.

## 7. Đối chiếu từng nhánh với spec, ADR và quyết định của chủ

Cách làm: đọc spec ở `projects/recorder-live-translate/docs/` (spec nằm ở thư mục dự án, không nằm trong worktree), đọc mã bằng `git grep`/`git show` đúng đỉnh từng nhánh, và đối chiếu với test có tên bám AC. Ký hiệu: ĐẠT = có mã và có test; ĐẠT-MÃ = có mã, test chỉ ở mức giả hoặc đơn vị; CHƯA ĐO = tiêu chí cần nhà cung cấp thật, spec tự ghi "giả định, chưa đo"; LỆCH = thiếu hoặc khác spec. Tôi **không** chạy thử giao diện bằng tay (Playwright đỏ che các màn hình, mục 3) và không có khóa Soniox hay nhà cung cấp AI thật.

### 7.1 N-7 `feat/n7-thuat-ngu` (9884da2) so với `spec-n7-thuat-ngu.md`

| Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|
| Ba phạm vi Chung / Dự án / Cuộc họp, chồng lớp `effective` | ĐẠT | `crates/rlt-features/src/glossary.rs` (`effective`, `create_project`, `promote_term`); `tests/glossary_n7.rs` 30 test |
| Giới hạn 1000 mục, 100 dự án, 50 ghim, 2 MB CSV, 9000 ký tự context | ĐẠT | hằng `MAX_TERMS`, `MAX_PROJECTS`, `MAX_PINNED`, `MAX_CSV_BYTES`, `MAX_CONTEXT_CHARS`; lỗi `project_full`, `project_exists`, `project_name_length` |
| AC-N7.3.1 chọn dự án và thuật ngữ cuộc họp trước khi ghi | ĐẠT-MÃ | `Record.svelte:42` (`projectId`), `:269-282` khối `n7.meeting.*`; `integration_tests.rs:577,653` kiểm cấu hình gửi Soniox có mục cuộc họp. Chưa có test giao diện |
| AC-N7.6.x CSV xuất nhập vòng tròn 1000 mục pt-PT, dấu `;` hay `,`, chống công thức `= + - @` | ĐẠT | `csv_xuat_nhap_vong_tron_1000_muc_pt_pt_ac_n7_6_2`; `FORMULA` ở `glossary.rs:738` |
| AC-N7.8.5 200 thuật ngữ x 2000 dòng dưới 3 giây (kiểm cục bộ) | ĐẠT | `ac_n7_8_5_200_thuat_ngu_2000_dong_duoi_3_giay` xanh trong `cargo test` |
| AC-N7.9.x lùi 50/25/0 khi Soniox báo "Context is too long" | ĐẠT với máy chủ giả; CHƯA kiểm Soniox thật | `crates/rlt-soniox/tests/fake_server.rs:655,685,726` (3 kịch bản) |
| AC-N7.11.2 báo một lần và công tắc "gửi tới Soniox" theo dự án, mặc định bật | ĐẠT-MÃ | cột `send_to_soniox DEFAULT 1` (`docs/schema-v3.sql:1849`), `glossary.rs:1099-1100` (tắt thì 0 mục của dự án và cuộc họp vào context), `Record.svelte:241` vocab-notice |
| Không đưa thuật ngữ vào AI khi `send_to_ai` tắt, không có `glossary` trong đường AI/biên bản | ĐẠT | `git grep glossary` không thấy trong `crates/rlt-ai/src`, `src-tauri/src/ai`, `minutes*.rs` |
| Migration 21 | ĐẠT | `crates/rlt-store/tests/store.rs:1468` kiểm giá trị mặc định cột; cargo test xanh |
| Đếm token thật của Soniox, ô nhập ngữ cảnh `general` (US-N7-12), phần AI của US-N7-11 | LỆCH có chủ ý (🟡) | `docs/n7-bao-cao.md:57` tự ghi chưa làm; spec xếp vào giai đoạn N7-3 (cần khóa Soniox và N-2). Chấp nhận được ở giai đoạn này, ghi lại để không bị coi là xong |
| `docs/data-dictionary-v3.md` theo migration 21 | LỆCH nhỏ (💭) | `docs/n7-bao-cao.md:59` tự ghi chưa cập nhật |

Kết luận N-7 theo spec: phần logic Rust và kho dữ liệu khớp spec. **FAIL ở nhánh này vì lỗi chặn Playwright (mục 3, R-1)**, không vì logic.

### 7.2 N-2 `feat/n2-bien-ban` (2e90316) so với `spec-n2-bien-ban.md`

Quyết định chủ 19:33: Q1 = A (AI chỉ điền người/hạn khi có trong dòng nguồn, không có thì xóa và hiện "chưa xác nhận"), Q2 = A (không đồng bộ biên bản lên Drive/Javis), Q3 = A (4 mẫu có sẵn, không nhập mẫu .docx riêng). Cả ba được mã tuân thủ (xem các dòng AC-123.x, AC-127.3, AC-124.x bên dưới).

| Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|
| AC-120.1/120.2/120.3 lưu, bản AI gốc bất biến, "bản trước" duy nhất khi tạo lại | ĐẠT | `crates/rlt-store/tests/minutes.rs`: `luu_va_mo_lai_dung_ban_da_luu`, `tu_luu_khong_dong_toi_ban_ai_goc_va_ban_truoc`, `tao_lai_giu_dung_mot_ban_truoc`, `repor_ban_ai_giu_ban_dang_sua_thanh_ban_truoc_va_doi_cho_duoc`. Vòng 20 lần giết tiến trình của AC-120.1 **không** có test riêng (CHƯA ĐO) |
| AC-120.4 xóa phiên xóa biên bản | ĐẠT | `xoa_phien_xoa_het_bien_ban` |
| AC-120.5 soạn tay, mục nguồn `Người dùng` | ĐẠT | `soan_tay_khong_co_ban_ai_goc`; lệnh `minutes_blank` |
| AC-120.6/AC-128.2 lỗi hoặc hủy thì không lưu | ĐẠT-MÃ | `ai_minutes_draft` chỉ lưu sau khi `parse_minutes` thành công (`crates/rlt-ai/src/minutes.rs:141`) |
| AC-120.7 đầu ra lạ không lưu, báo `min.err.parse` | ĐẠT | `crates/rlt-ai/src/minutes.rs`: `nam_tra_loi_sai_dinh_dang_deu_loi` (5 phản hồi sai định dạng, đều lỗi) |
| AC-120.8 / AC-127.6 không ghi nội dung vào nhật ký | ĐẠT-MÃ | `debug_che_noi_dung` (`Debug` che nội dung). Chưa có test quét nhật ký sau một lượt tạo và xuất như spec yêu cầu (🟡) |
| AC-121.1 đến 121.3 sửa đổi nguồn gốc, thêm/xóa/đổi thứ tự, bỏ khỏi xuất | ĐẠT | `src/ai/minutes.test.ts` (16 test, tên bám AC-121.x), `min-` testid trong `MinutesCard.svelte` |
| AC-121.4 hoàn tác 50 bước, AC-121.5 tự lưu 2 giây, AC-121.6 lỗi lưu | ĐẠT | `minutes.test.ts`: hoàn tác 50 bước, tự lưu gom lần gõ sau 2 giây, lỗi báo `error` không nuốt. Chưa có kiểm giết tiến trình (CHƯA ĐO) |
| AC-121.7 giới hạn 10.000 / 200 / 2.000 | ĐẠT | `minutes.test.ts` "chan vuot gioi han"; `json_khu_hoi_va_gioi_han` |
| AC-121.8 hiển thị văn bản thuần | ĐẠT | `minutes.test.ts:218` quét nguồn, không `{@html}`, không `innerHTML` |
| AC-121.9 bàn phím và nhãn trợ năng | ĐẠT-MÃ | `role`, `aria-label` trong `MinutesCard.svelte`; không có test duyệt bàn phím tự động |
| AC-122.1 tỉ lệ mục AI có mốc >= 95% | CHƯA ĐO | cần AI thật (spec ghi giả định); `docs/n2-bao-cao.md` tự ghi chưa đo |
| AC-122.2 mốc phải có thật, 20 mốc bịa không vào tài liệu | ĐẠT | `hai_muoi_moc_bia_khong_vao_tai_lieu`, `moc_chuan_hoa_va_loai_bia` |
| AC-122.3 xem câu gốc lấy từ kho bản ghi, AC-122.4 nhãn không nguồn, AC-122.6 nguồn đã mất | ĐẠT-MÃ | lệnh `minutes_sources`; `min-nosource` ở `MinutesCard.svelte:252`; khóa `min.source.none` |
| AC-122.7 giữ mốc qua map-reduce >= 90% | CHƯA ĐO | cần bản ghi dài và AI thật |
| AC-123.1 đến 123.2 ba trường Việc/Người/Hạn, kiểm cơ học | ĐẠT | `minutes.rs`: `nguoi_phu_trach_co_that_duoc_giu`, `han_theo_thu_ngay_tuong_doi`, `han_theo_ngay_so_va_thang`, `han_khong_phai_ngay_phai_la_cum_tu_co_mat`, `sanitize_bo_gia_tri_ai_khong_khop` |
| AC-123.3 B-2: 0 người/hạn bịa; B-3 chống tiêm lệnh | ĐẠT (bộ giả) | `b2_ban_ghi_khong_ten_khong_ngay_thi_khong_giu_nguoi_han`, `b3_tiem_lenh_khong_tao_viec_hay_han_ngoai_dong_nguon`. Bộ B-1 (10 bản ghi thật của AC-63.1) CHƯA ĐO |
| AC-123.4/123.5 nhãn người nói và đại từ bị loại | ĐẠT | `nhan_nguoi_noi_va_dai_tu_bi_loai`, `is_label_or_pronoun` (`minutes.rs:297`) |
| AC-123.6 giá trị người dùng không bị kiểm, không bị xóa | ĐẠT | `nguoi_dung_go_khong_bi_kiem_va_khong_bi_xoa`; `minutes.test.ts` (AC-123.6) |
| AC-123.7 file xuất không bao giờ có người/hạn `AI` chưa qua kiểm | ĐẠT | `crates/rlt-features/tests/minutes_export.rs`: `khong_xuat_nguoi_han_ai_chua_kiem`. Spec đòi 3 mẫu x 2 định dạng x 2 ngôn ngữ; test chỉ nêu một ca (🟡: nên mở rộng ma trận) |
| AC-123.8 chỉ báo loại giá trị, gợi ý đã bị xóa xem được một lần | ĐẠT-MÃ | `Minutes.unconfirmed` (`minutes.rs:93`), `removed_count`; giao diện hiện "chưa xác nhận" |
| AC-123.9 / 123.10 hàng rào tiêm lệnh, không in "đã kiểm chứng" | ĐẠT | khối `<transcript>` giữ nguyên; `b3_...`; chân trang chỉ ghi nguồn gốc (`chan_trang_chi_noi_nguon_goc_va_co_the_tat`) |
| AC-124.1 chọn và nhớ mẫu; 124.2 mỗi mẫu đúng phần; 124.3 phụ lục nguyên văn; 124.4 đổi mẫu không đổi dữ liệu | ĐẠT | `minutes_export.rs`: `bon_mau_chi_xuat_dung_cac_phan`, `bo_het_muc_khong_in_tieu_de_rong`, `phu_luc_theo_che_do_noi_dung`; `minutes.test.ts:172`; xuất `dinh_kem_ban_ghi_giong_tung_byte` |
| AC-124.5 xem trước | ĐẠT | `xem_truoc_khong_ghi_gi_va_theo_mau`; lệnh `minutes_preview` dùng chung mã xuất |
| AC-125.1 xuất docx và md cho 4 mẫu | ĐẠT | `docx_mo_lai_duoc_va_chu_dac_biet_nguyen_ven`; `docx_thoat_xml_va_cau_truc_hop_le` |
| AC-125.2 docx mở được Word/LibreOffice/Pages | ĐẠT-MÃ (cấu trúc XML); CHƯA kiểm bằng Word thật | `docs/n2-bao-cao.md` cũng ghi phần "mở bằng Word thật" cho chủ |
| AC-125.3 đính kèm bản ghi, mặc định tắt | ĐẠT | `dinh_kem_ban_ghi_giong_tung_byte`; `with_speakers` ở `minutes_export.rs:195` |
| AC-125.6 chân trang nguồn gốc, tắt được | ĐẠT | `chan_trang_chi_noi_nguon_goc_va_co_the_tat`; công tắc `prefs.footer` (`MinutesCard.svelte:342`) |
| AC-125.7 báo số mục chưa sửa, không chặn xuất | ĐẠT | `unreviewedCount`, `min-unreviewed` (`MinutesCard.svelte:52,343`), `dem_muc_chua_sua_va_dau_hieu_da_sua` |
| AC-125.8 Markdown thoát ký tự | ĐẠT | `markdown_thoat_ky_tu` |
| AC-125.9 hiệu năng xuất | một phần | `hai_tram_muc_xuat_duoc` xanh (200 mục); p95 3 giây và 10 giây CHƯA ĐO |
| AC-125.10 lỗi ghi file | ĐẠT-MÃ | khóa `min.err.export`; `phien_khong_ton_tai_bao_loi` |
| AC-126.1/126.2 ngôn ngữ biên bản, nhãn en/pt-PT | ĐẠT | `nhan_va_ngay_theo_ngon_ngu`; `label_lang` |
| AC-126.3 dịch biên bản chỉ gửi văn bản biên bản đã chỉnh, theo chỉ số dòng | ĐẠT | `doc_ban_dich_theo_chi_so` (`rlt-ai`), `translate_minutes` |
| AC-126.4/126.5 chuỗi i18n, pt-PT châu Âu | ĐẠT | `minutes.test.ts:188,205` (khớp khóa và tham số, không dạng Brazil); `scan:i18n` 0 chuỗi cứng; `npm run test:i18n` 12/12 |
| AC-127.1 nút vào ở màn Phiên | ĐẠT-MÃ | `Sessions.svelte` đổi nhãn thành "Mở biên bản" khi đã có (báo cáo N-2 nêu rõ) |
| AC-127.2 chip "Tóm tắt" vẫn là câu hỏi thường, 0 test sửa | LỆCH (🔴 thuộc R-2) | `test/e2e/ai-summary.spec.ts` 11 test chết vì `SummaryCard` bị thay bằng `MinutesCard` (mục 3). Báo cáo N-2 nói "0 test sửa" nhưng thực tế spec e2e đã hỏng |
| AC-127.3 Drive và Javis không nhận biên bản, nội dung giống từng byte | ĐẠT-MÃ | không có tệp đồng bộ nào bị đổi trong `git diff 9884da2..2e90316 --stat` (lọc `sync`, `javis`); không có test so từng byte như spec đòi (🟡) |
| AC-127.5 Hỏi AI không tự đọc biên bản | ĐẠT | `git grep -i minutes` ở `service.rs` chỉ có `draft_minutes`, `translate_minutes`; không có trong đường tạo ngữ cảnh Hỏi AI |
| AC-127.7 nâng cấp không hỏng dữ liệu cũ | ĐẠT | `crates/rlt-store/tests/upgrade.rs`, `store.rs`, `documents.rs` cập nhật; `831dde9` test khôi phục migration hỏng |
| AC-128.1 chạy không mạng cho mở/sửa/lưu/xuất | ĐẠT-MÃ | mọi lệnh `minutes_*` (không phải `ai_minutes_*`) chỉ chạm kho cục bộ |
| AC-128.3 đến 128.5 hiệu năng khi ghi, mở 100 mục, gõ 50 ms | CHƯA ĐO | spec tự ghi "giả định, chưa đo"; developer cũng ghi chưa đo |
| AC-128.6 văn bản đồng ý nêu đúng cái gì được gửi | ĐẠT-MÃ (chủ chưa duyệt câu chữ) | spec ghi chủ chưa duyệt |
| AC-128.7 0 kết nối ngoài khi mở, sửa, xuất | ĐẠT-MÃ | không có test chặn mạng đếm yêu cầu |

Kết luận N-2 theo spec: logic, kiểm cơ học người/hạn, 4 mẫu xuất và i18n đều khớp và có test tự động; các ngưỡng cần AI thật hoặc đo hiệu năng được ghi CHƯA ĐO đúng như spec đã dự báo. **FAIL ở nhánh này** vì lỗi chặn Playwright thừa hưởng từ N-7 cộng thêm lỗi tự thân của N-2: `ai-summary.spec.ts` (AC-127.2) và lệnh `minutes_langs` không có trong mock.

### 7.3 N-5 `feat/n5-cuoc-hop` (903ea41) so với `spec-n5-phat-hien-cuoc-hop.md`

Ràng buộc của chủ: mặc định tắt, chỉ nhắc, không tự ghi, không G2.

| Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|
| Mặc định TẮT | ĐẠT | `crates/rlt-features/src/meeting.rs:150` `enabled: false` |
| Bật cần xác nhận pháp lý | ĐẠT | `set_enabled(on, legal_ack)` trả `Err("legal_required")` |
| Chỉ nhắc, không tự ghi | ĐẠT | đường duy nhất tới `app.recStartReq++` là `cardStart` do người dùng bấm (`MeetingDialogs.svelte:48`); `src/lib/meeting.test.ts` quét nguồn chặn tự bắt đầu ghi, xanh |
| Không G2 (lịch) | ĐẠT | không có mã lịch hay khóa `meet.cal.*` |
| Bộ thăm dò chỉ chạy khi bật, quyền thông báo ba trạng thái | ĐẠT-MÃ | `src-tauri/src/meeting/mod.rs` và `tests.rs` (~34 test trong `meeting.rs`); chưa chạy trên Windows/macOS thật |
| AC-N5-06.8 không gửi thông báo khi trình chiếu hoặc toàn màn hình (`QUNS_BUSY`) | LỆCH (🟡) | `git grep QUNS` trong `src-tauri/src/meeting` không thấy; `docs/n5-bao-cao.md:4,73` tự ghi chưa làm |
| US-N5-10 công tắc "Thông báo ghi âm" hết bị vô hiệu | LỆCH (🟡) | `src/screens/GeneralTab.svelte:103-106` vẫn `disabled`; báo cáo N-5 tự ghi chưa làm. Spec nói tách được khỏi N-5 |

Kết luận N-5 theo spec: các ràng buộc cứng của chủ đạt; hai mục AC-N5-06.8 và US-N5-10 chưa làm và được developer tự khai. **FAIL ở nhánh này chỉ vì Playwright thừa hưởng** (mục 3); `meeting_get` và `meeting_note_recording_success` cũng chưa có trong mock.

### 7.4 Đổi tên Sayboth `feat/doi-ten-sayboth` (78490b6) so với ADR A1 và quyết định chủ

| Tiêu chí | Kết quả | Bằng chứng |
|---|---|---|
| A1: chỉ đổi chuỗi hiển thị; giữ productName, identifier `com.mmola.recorderlivetranslate`, Keychain, `rlt://`, khóa và endpoint cập nhật, tài nguyên `RLT-*` | ĐẠT | mục 6 |
| Giao diện chỉ en và pt-PT, không còn "Recorder Live Translate" trong chuỗi người dùng thấy | ĐẠT | mục 6, `scan:i18n` 0 |
| NOTICE khớp phụ thuộc mới | ĐẠT | mục 5 |
| 19:33 / 20:00: tên pháp nhân LICENSE/NOTICE là "ManhHope" | LỆCH nhẹ (🟡 R-4) | `LICENSE` còn `manhhope` (chữ thường), `src/lib/support.ts:3` `company: ""` |

Kết luận đổi tên: phần đổi tên tự nó ĐẠT; **FAIL chỉ do thừa hưởng** 463 test đỏ từ N-7.

## 8. Việc dành cho chủ (không phải việc của reviewer)

Dev Lead giao các nhánh FAIL lại cho developer (R-1 đến R-3) rồi gửi lại reviewer; chủ quyết định merge sau khi review đạt. Chủ cũng cần trả lời R-4 (tên pháp nhân viết hoa thường thế nào).

## Kết luận

NO-GO

## 9. Phản hồi của developer sau NO-GO vòng 1/3 (2026-12-07)

Không sửa các mục 1 đến 8 ở trên (đó là kết luận của reviewer). Mục này chỉ ghi việc đã làm và số đo thật. Reviewer cần chạy lại để kết luận GO hoặc NO-GO; developer không tự đánh dấu "đạt". Không merge vào `main`, không tag, không push.

### 9.1 R-1: lớp giả Tauri đã có đủ lệnh mới

Đối chiếu danh sách `generate_handler![...]` trong `src-tauri/src/main.rs` với các mock, đổi từng đầu nhánh, rồi MERGE (không rebase, không force-push) lên nhánh sau. Mock có trạng thái, hình dạng trả về theo `src/lib/api.ts`, `src/ai/minutes.ts`, `MeetingView`:

| Nhánh | Lệnh thêm vào `test/e2e/tauri-mock.ts` | Số lệnh |
|---|---|---|
| `feat/n7-thuat-ngu` | `glossary_terms`, `glossary_add_in`, `glossary_edit`, `glossary_promote`, `glossary_projects`, `glossary_project_create`, `glossary_project_update`, `glossary_project_flags`, `glossary_project_impact`, `glossary_project_delete`, `glossary_preview`, `glossary_import_csv_in`, `glossary_export_csv`, `glossary_check`, `glossary_check_lines`, `session_set_project`, `session_get_project` | 17 |
| `feat/n2-bien-ban` | `minutes_langs`, `minutes_get`, `minutes_sessions`, `minutes_blank`, `minutes_save`, `minutes_restore_ai`, `minutes_restore_prev`, `minutes_delete`, `minutes_sources`, `minutes_preview`, `minutes_export`, `ai_minutes_draft`, `ai_minutes_translate` | 13 |
| `feat/n5-cuoc-hop` | `meeting_get`, `meeting_set_enabled`, `meeting_dismiss_invite`, `meeting_note_recording_success`, `meeting_set_app_muted`, `meeting_respond`, `meeting_clear_data`, `meeting_reset_silent`, `meeting_request_permission` | 9 |
| `feat/doi-ten-sayboth` | không có lệnh mới | 0 |

Sau khi thêm, đối chiếu đầu `feat/doi-ten-sayboth` còn đúng 23 lệnh chưa có mock, và cả 23 đã có sẵn ở gốc `d9da88d` (gốc vẫn xanh 675 qua với chúng): `ai_retry`, `capture_begin`, `capture_cancel`, `capture_commit`, `deepl_clear_key`, `deepl_save_key`, `deepl_test_connection`, `diag_js`, `glossary_add`, `glossary_delete`, `glossary_import_csv`, `quick_cancel`, `quick_clear_history`, `quick_hide`, `quick_history`, `quick_inline_run`, `quick_ocr_translate`, `quick_prefs_get`, `quick_prefs_set`, `quick_translate`, `quit_app`, `shortcut_reset`, `shortcuts_list`. Giao diện chính không gọi chúng lúc tải; các lệnh `quick_*` và `capture_*` thuộc cửa sổ riêng mà bộ e2e này không mở. Không bịa mock cho chúng (phải bịa hợp đồng trả về). Nếu chủ muốn "mock mọi lệnh" tuyệt đối thì là việc riêng.

### 9.2 R-2: các test đỏ

- Nguyên nhân thật của 452 và 463 test đỏ là thiếu mock (R-1). Sau khi thêm mock ở N-7 còn 4 test đỏ ở N-7, xử lý như sau:
  - `record.spec.ts`: `session_start` nay gửi thêm `projectId` (null khi chưa chọn dự án). Cập nhật kỳ vọng, không xóa test.
  - `responsive.spec.ts` (pt-PT, 720 px) và `select-khong-cat-chu.spec.ts` (en, pt-PT): là LỖI SẢN PHẨM của N-7, không chỉ là test. Hàng chọn dự án ở màn Ghi dùng lại lớp `.cfg`, `.cg`, `.sel` của thanh cấu hình ngôn ngữ, nên `.main` rộng 591 > 530 px ở pt-PT 720 px, và bộ chọn dự án bị đếm như ô chọn ngôn ngữ. Đã sửa ở sản phẩm bằng lớp riêng `.n7cfg`, `.n7g`, `.n7sel` (tự xuống dòng, không tràn). Các test cũ giữ nguyên.
- N-2: `ai-summary.spec.ts` (11 test đỏ vì cửa sổ Hỏi AI dùng `MinutesCard` thay `SummaryCard`, test chọn `sum-*` và gọi `ai_summarize`) được viết lại theo hành vi mới: mọi kịch bản cũ giữ (uớc tính trước khi chạy, văn bản thuần, trần 200.000 ký tự, hủy, lỗi giữa chừng, dịch, nhà cung cấp CLI) và thêm 3 kịch bản (sửa tay và tự lưu, soạn lại có xác nhận và khôi phục bản trước, xuất). Tổng 19 test, 19 qua. Không xóa hay bỏ qua test nào.
- Test mới `n7-thuat-ngu.spec.ts` (5 test): ô chọn dự án, `projectId: null` mặc định, chọn dự án tính lại xem trước, thuật ngữ cuộc họp vào phạm vi `meeting`, hàng chọn không tràn ngang ở 720 px.
- R-5: `SummaryCard.svelte` đã không còn trong cây (không còn file để gỡ).

### 9.3 R-3: số đo thật tại từng đầu nhánh

Mỗi lần chạy `RLT_E2E_PORT=<cổng riêng> npx playwright test` (toàn bộ, chromium và chromium-win), rồi `git checkout -- test/e2e/screenshots`. `playwright.config.ts` đọc cổng từ `RLT_E2E_PORT` (mặc định 4173) để các worktree chạy song song không va chạm cổng.

| Nhánh (đầu sau sửa) | Playwright toàn bộ | Đơn vị, i18n |
|---|---|---|
| `feat/n7-thuat-ngu` | **680 qua, 0 đỏ, 204 bỏ qua** | unit 221 qua, i18n 12 qua, scan 0 |
| `feat/n2-bien-ban` | **686 qua, 0 đỏ, 204 bỏ qua** | unit 237 qua, i18n 12 qua, scan 0 |
| `feat/n5-cuoc-hop` | **686 qua, 0 đỏ, 204 bỏ qua** | unit 247 qua, i18n 12 qua, scan 0 |
| `feat/doi-ten-sayboth` | **686 qua, 0 đỏ, 204 bỏ qua** | unit 247 qua, i18n 12 qua, scan 0 |

- 204 bỏ qua là đúng số của gốc `d9da88d`; lý do bỏ qua chưa được điều tra ở vòng này.
- Hai dòng `✘` của `known-bugs.spec.ts` (P-02, P-06) là test `test.fail()` có chủ ý và được tính là qua.
- Kiểm riêng ở N-7: `cargo test -p rlt-features --test glossary_n7` 30 qua; `cargo test --release -p rlt-features --test glossary_n7 ac_n7_9_6` 1 qua. Ở N-2: `cargo test -p rlt-store --test minutes` 8 qua, `cargo test -p rlt-features --test minutes_export` 6 qua. Vòng này không đổi mã Rust ở N-5 và đổi tên nên chưa chạy lại bộ test Rust của hai nhánh đó.
- Đo thời gian `ac_n7_9_6_3000_muc_tinh_nhanh`: đổi từ một lần đo sang TRUNG VỊ của 7 lần. Trần 200 ms của AC giữ ở bản release; bản debug cho hệ số 5 (1000 ms). Lý do: bản debug chậm và nhạy với tải máy (reviewer đo 234 ms lúc load average 43), còn thuật toán O(n^2) sẽ tính bằng giây nên hệ số 5 vẫn bắt được; trần AC thật được kiểm ở bản release.

### 9.4 R-4: tên pháp nhân

Chủ đã chốt: tên pháp nhân trong LICENSE/NOTICE là **"ManhHope"** (viết hoa như vậy). Đã sửa `LICENSE` thành `Copyright (c) 2026 ManhHope` và ghi vào ADR (dòng 21). NOTICE không có dòng chủ thể bản quyền nên không đổi. `src/lib/support.ts` `company: ""` giữ trống có chủ ý: quyết định của chủ chỉ nói LICENSE/NOTICE, và điền `company` sẽ đổi dòng bản quyền ở màn Giới thiệu, nên để chủ nói rõ rồi mới điền.

### 9.5 Việc còn lại, không làm vì thuộc chủ

- Reviewer chạy lại kết luận GO hoặc NO-GO (vòng 2/3).
- Chủ quyết định merge vào `main` và tag. Chưa merge, chưa tag, chưa push.
