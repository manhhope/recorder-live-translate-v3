# N-3 Nhan nguoi noi: bao cao developer

Nhanh: `feat/n3-nhan-nguoi-noi`, xep chong sau `feat/n2-bien-ban`, khong squash, khong rebase. Chua merge, chua tag, chua push.
Spec: `projects/recorder-live-translate/docs/spec-n3-nhan-nguoi-noi.md`. Tinh nang **TAT mac dinh** (`SPEAKER_LABELS_DEFAULT_ON = false`), khong tu bat cho nguoi dung cu.

**Chua lam (co y bo qua theo yeu cau): phan thu Soniox that (khoang 5 USD) va do dac muc 8 cua spec.** Cho khoa Soniox va mau giong co dong y cua chu. Moi test dung du lieu gia (Soniox gia, lop Tauri gia). Khong doc, khong in, khong ghi khoa Soniox nao.

## Commit

| Hash | Noi dung |
|---|---|
| `7b16bdc` | migration V23 va tang luu tru nhan nguoi noi (sua tay, gop, cap tu choi, co thong bao, mac dinh TAT) |
| `2c92cb2` | co 'doan' o bo chot nhan, luong core va dong hien thi mang id dong da luu |
| `9bce138` | nhan hieu luc dung chung (xuat, dong bo Javis, Hoi AI) va lenh Tauri sua nhan, gop, thong bao |
| `9245378` | danh dau bien ban N-2 la cu khi nhan nguoi noi doi, test nhan hieu luc o xuat/dong bo |
| `06047bd` | test ngu canh Hoi AI dung nhan hieu luc va khong lo ten |
| `c27c0d6` | chu thich nhan do may doan o dau file xuat (TXT, MD, DOCX), mac dinh tat trong thu vien |
| `de6c37a` | kieu api.ts, chuoi en va pt-PT, ham thuan nhan hieu luc, dau doan, goi y, hoan tac (kem test) |
| `5389815` | dong dang ghi nap lai mang nhan hieu luc va dau da sua, test sua/gop/tach qua Soniox gia |
| `8743799` | giao dien sua nhan tung dong, hoan tac, gop va tach, goi y, ghi chu khi xuat, rieng tu va bien ban cu (kem test e2e voi lop Tauri gia) |
| `bdccf84` | test khoi phuc migration hong kiem bang moi nhat la speaker_merge_declined |
| `40bf629` | sua hai canh bao clippy (khang dinh hang so, so doi so export_bytes) |
| (commit cuoi) | Bao cao developer va ket qua kiem chung tho |

## Da lam

- **Du lieu**: migration V23 (nhan sua tay theo dong, co "doan", gop nguoi noi bang `merged_into_key`, bang `speaker_merge_declined`, co da xem thong bao, moc `speakers_changed_at` bang trigger SQL). Nhan hieu luc = nhan sua tay neu co, khong thi nhan goc, roi theo chuoi gop (chong vong). Moi noi dung dung (giao dien, xuat, dong bo Javis, Hoi AI) deu qua `SpeakerResolver`.
- **Lenh Tauri**: sua nhan (kem dong theo sau), hoan tac, tao nguoi noi, gop, tach, tu choi goi y gop, goi y gop, bo dem, thong bao nang cap. 11 lenh moi, `check:caps` khop 151 lenh.
- **Dong dang ghi**: dong hien thi gom nhieu cau mang id cau; `session_lines` phu lop nhan hieu luc va dau "da sua" khi nap lai giua phien. Sau khi Dung, man Ghi nap lai tu `session_get`.
- **Giao dien**: chip co dau "?" khi may doan va dau but chi khi da sua; hop chip co doi nguoi noi (phim mui ten), nguoi moi, "ca cac dong sau", khoi phuc nhan goc, gop (chon dich, xac nhan, bao loi vong), "Tach lai"; thanh hoan tac 8 giay; goi y gop, goi y "nhieu giong", goi y "khong dung duoc"; o ghi chu "nhan do may doan" khi xuat; doan rieng tu va thong bao nang cap o the cai dat; bien ban N-2 hien canh bao khi nhan doi sau khi soan va nut soan lai.
- **Xuat**: TXT, MD, DOCX co ghi chu dau file (tuy chon, mac dinh bat trong hop xuat).
- **Rieng tu**: khi cong tac tat, ten khong den Soniox, Drive, Javis hay AI.
- **Chuoi**: 33 khoa moi o `en.json` va `pt-PT.json` (pt-PT chau Au), test khop khoa va tham so.

## Lech so voi spec / ghi chu

- SRT khong co dong dau file nen khong co ghi chu nhan do may doan.
- Rieng tu: doan giai thich nam ngay trong the cai dat, khong co hop thoai hien mot lan.
- Ngu canh Hoi AI khi cong tac tat khong gui nhan nao (chat hon so voi "Speaker N" trung tinh trong spec).
- Thong bao nang cap khong bao gio hien khi mac dinh la tat (dung theo quyet dinh).
- Chuoi `spk.minutes.unknown` va `spk.rec.hint.noisy` da co o en va pt-PT nhung chua noi vao giao dien: bien ban khong co truong nguoi noi, va chua co tin hieu "nhieu tieng on".
- Goi y gop dua vao lenh `speaker_merge_suggestions`; do chinh xac goi y chua do voi giong that.
- Lop Tauri gia (`test/e2e/tauri-mock.ts`) duoc bo sung lenh N-3 va cac lenh N-7 (`glossary_projects`, `glossary_preview`, `session_get_project`) va N-2 (`minutes_langs`, `minutes_get`, `minutes_sessions`) con thieu o nhanh nay: truoc do `speaker-labels.spec.ts` da fail o cac lenh do (loi co san, khong phai do N-3).
- Test `broken_migration_restores_exact_previous_bytes_and_content` kiem bang cua khoi moi nhat; doi sang `speaker_merge_declined` (V23) vi `session_minutes` da thuoc ban cu v22.

## NOTICE

Khong them thanh phan ben thu ba nao (khong doi `Cargo.toml` hay `package.json` ngoai danh sach file test). Khong can cap nhat NOTICE.

## Kiem chung (lenh that, trong worktree; thu thap tho o `docs/n3-kiem-chung/`)

```
cargo test --workspace --no-fail-fast   64 suite, 1564 passed, 0 failed, 6 ignored   (cargo-test.txt)
cargo clippy --workspace --all-targets  0 canh bao                                    (cargo-clippy.txt)
npm run test:unit                       tests 247, pass 247, fail 0                    (test-unit.txt)
npm run test:i18n                       tests 12, pass 12, fail 0
npm run test:api                        tests 7, pass 7, fail 0
npm run check:caps                      OK: 151 lenh goi tu api.ts, 151 nam trong manifest va deu duoc cap quyen
npm run scan:i18n                       Quet 148 tep trong src/; So chuoi cung tim thay: 0
npm run build                           vite build: built (exit 0)
npx playwright test speaker-labels*.spec.ts   18 passed                                (e2e.txt)
```

Ghi chu: `cargo-test.txt` chay truoc commit cuoi (chi sua hai canh bao clippy: khang dinh hang so va `#[allow]` cho `export_bytes`); sau do chay lai rieng `rlt-store --test speakers_n3` (15 passed) va clippy (0 canh bao).

Kiem tra mac dinh TAT: `speakers_n3.rs` (hang so la false, thong bao nang cap khong bao gio cho), `integration_tests.rs::speaker_labels_default_off_sends_the_old_first_message_and_stores_no_speakers`.

## Con lai cho chu

- Khoa Soniox va mau giong co dong y, de chay thu that va do muc 8 (chua lam).
- Quyet dinh review va merge.
- Xem giao dien tren may that (hop chip, thanh hoan tac, goi y, xuat file). Test e2e chi chay voi lop Tauri gia.

## Vong sua sau review NO-GO (vong 1/3): R-1, R-2, R-3, N-3

Nguon: `docs/review-n3.md` muc 9 (muc 9.9: 34 test Playwright do vi lop Tauri gia thieu lenh cua N-2 va N-7) va `docs/review-n7-n2-n5-doi-ten.md` (R-1 den R-3). Nhanh nay nhan bang merge `feat/n2-bien-ban` (commit `cb4f726`, da co mock N-7 va N-2 co trang thai). N-3 dung tren N-2, khong dung tren N-5, nen khong co mock `meeting_*`.

### Merge va xung dot duy nhat

`git merge --no-ff feat/n2-bien-ban` (khong rebase, khong force-push). Xung dot o `test/e2e/tauri-mock.ts`: nhanh n3 co san mock RONG cho `glossary_projects`, `glossary_preview`, `session_get_project`, `minutes_langs`, `minutes_get`, `minutes_sessions`. Giu ban mock co trang thai cua n2 va bo cac mock rong cua n3 (khong de trung khoa; da kiem khong con khoa nao lap). Commit merge `35a0ad7`.

### R-1 Lop gia Tauri

Doi chieu `generate_handler![...]` o dau nhanh voi mock: ngoai 23 lenh cu da liet ke o `docs/n7-bao-cao.md` (khong thuoc chuoi nay), khong con lenh nao chua mock; 11 lenh `speaker_*` va `speakers_list` da co san mock tu truoc.

### R-2 Test do con lai

Sau merge con 12 test do cua `sessions.spec.ts` (xuat MD, TXT, SRT, DOCX x noi dung): lenh `session_export` o N-3 gui them `speakerNote` (o "nhan do may doan", mac dinh bat), test cu ky vong khong co truong nay. Day la thay doi dung cua san pham, nen cap nhat ky vong (`speakerNote: true`), khong xoa hay bo qua. Truoc do 12 test nay nam lan trong 34 test do ma review da thay.

### N-3 e2e cho thong bao nang cap "Bat" / "De tat" (review muc 9.6)

Lam duoc ngay, nen da lam. Rust that chi tra `speaker_notice_get = true` khi hang so mac dinh doi sang BAT (nay la TAT) nen o ban phat hanh ban dau thong bao khong bao gio hien; test kiem phan GIAO DIEN bang cach seed `speakerNotice` o lop gia (them seed va `speaker_notice_get/seen` co trang thai trong `tauri-mock.ts`). Hai test moi trong `speaker-labels-n3.spec.ts`: (1) "Bat" bat cong tac, ghi `record_prefs_set(speakerLabels=true)`, danh dau da xem, an thong bao; (2) "De tat" giu cong tac tat, khong ghi tuy chon, danh dau da xem, khong hien lai khi mo lai tab. Chua kiem: hanh vi Rust thuc (chi co test store `speakers_n3.rs`); can e2e that khi chu doi hang thanh `true`.

### Ghi chu theo goi y cua review: commit `40bf629`

Commit `40bf629` ("sua hai canh bao clippy") khong chi sua mot tep test: no doi `crates/rlt-store/tests/speakers_n3.rs` (mot dong, khang dinh hang so) VA mot dong ma san pham `src-tauri/src/session/records.rs` (them `#[allow(...)]` cho canh bao `export_bytes` nhieu doi so). Khong doi hanh vi.

### R-3 Ket qua that tai dau nhanh sau sua

| Lenh | Ket qua |
|---|---|
| `RLT_E2E_PORT=4415 npx playwright test` (chromium + chromium-win, toan bo) | **693 qua, 0 do, 204 bo qua** (204 = so test bo qua cua goc, ly do chua dieu tra) |
| `npm run test:unit` | 247 qua, 0 do |
| `npm run test:i18n` | 12 qua, 0 do |
| `npm run scan:i18n` | 0 chuoi cung |

Vong nay khong doi ma Rust cua N-3 ngoai nhung gi da merge tu n2, nen chua chay lai bo test Rust o dau nhanh nay.

### CAU HOI CHO CHU (khong lam, cho quyet dinh)

1. **SRT thieu chu thich "nhan do may doan"** (AC-N3-06.3 yeu cau TXT, MD, SRT, DOCX; code moi chi lam TXT, MD, DOCX). Chu chap nhan lech (SRT khong co dong dau file, vi SRT khong co cho cho dong ghi chu ma khong lam hong phu de) hay muon bat them? Neu them: de xuat gan chu thich vao khoi phu de dau tien hoac mot muc phu de rieng o 00:00:00.
2. **`spk.minutes.unknown` va quy tac "Chua ro nguoi noi"** (AC-N3-08.2, 08.3, 08.7) chua noi vao giao dien hay prompt bien ban; chuoi dang chet. Chu muon lam trong N-3 hay hoan sang dot sau (hien chi co ghi chu canh bao `spk.minutes.warn` va dau "cu")?
3. **`spk.rec.hint.noisy`**: spec coi la tin hieu "nhieu tieng on" nhung chua co tin hieu nao de phat. Chu chap nhan hoan lai den khi co tin hieu, hay muon dinh nghia tin hieu ngay bay gio?
