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
