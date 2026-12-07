# Review N-3 Nhan nguoi noi

**KET LUAN: PASS (co dieu kien, xem muc 9)**

- Commit duoc review: `5df10b5` (nhanh `feat/n3-nhan-nguoi-noi`, xep chong sau `feat/n2-bien-ban` = `2e90316`). HEAD luc review va luc ket thuc deu la `5df10b5`, cay lam viec sach.
- Spec doi chieu: `projects/recorder-live-translate/docs/spec-n3-nhan-nguoi-noi.md` (v1.0, trong brain, khong nam trong repo). Bao cao developer: `docs/n3-bao-cao.md`.
- Ngay review: 2026-12-07. Reviewer khong sua ma tinh nang, khong merge, khong day len nhanh nao. Chi them file nay.
- Tinh nang **khong tu bat cho nguoi dung cu**: xem muc 3.
- **Khong co lenh nao goi Soniox that** (muc 7). Playwright chay o **cong 4199** (muc 4).

Ba diem can chu biet truoc khi merge:

1. `cargo test --workspace` lan chay lai toan bo co **1 test do** (`glossary_n7::ac_n7_9_6_3000_muc_tinh_nhanh`, test do thoi gian cua N-7, tinh 234 ms so voi tran 200 ms ban debug). May luc do dang qua tai (load average 43 vi nhieu tien trinh cargo va Playwright cua cac worktree khac cung chay). Chay rieng lai thi **30/30 pass**. N-3 khong dung vao glossary (0 tep glossary trong diff). Khong phai loi cua N-3.
2. Playwright toan bo: **34 fail, 646 pass, 204 skip**. Ca 34 fail **deu da fail o nhanh goc `2e90316`** (chay lai o nhanh goc: 82 fail, tap 34 la tap con cua 82; khong co ca nao moi do N-3). Nguyen nhan: lop Tauri gia (`test/e2e/tauri-mock.ts`) thieu lenh cua N-2/N-7. Tat ca **18 test nhan nguoi noi pass**.
3. Cac dieu spec yeu cau nhung chua lam hoac lam lech: muc 9.

---

## 1. Ket qua chay lai tren 5df10b5

Moi lenh chay lai trong worktree `/Volumes/Node/rlt-n3-nhan-nguoi-noi` o `5df10b5`. Output tho luu o `/tmp/rv-n3/` (khong dua vao repo).

| Kiem | Lenh | Ket qua |
|---|---|---|
| Rust test | `cargo test --workspace --no-fail-fast` | 64 suite, **1563 pass, 1 fail, 6 ignored**. Fail duy nhat: `glossary_n7::ac_n7_9_6_3000_muc_tinh_nhanh` (do thoi gian N-7 duoi tai nang, xem muc 1.1). Chay lai rieng: **30 passed, 0 failed** |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, 0 canh bao |
| Unit JS | `npm run test:unit` | tests 247, pass 247, fail 0 |
| i18n JS | `npm run test:i18n` | tests 12, pass 12, fail 0 |
| API JS | `npm run test:api` | tests 7, pass 7, fail 0 |
| Playwright | `npx playwright test` (cau hinh rieng, cong 4199) | 646 pass, 34 fail (deu co san o nhanh goc), 204 skip. 18/18 nhan nguoi noi pass |
| check:caps | `npm run check:caps` | OK: 151 lenh goi tu api.ts, 151 nam trong manifest va deu duoc cap quyen (kem 5 dong OK ve ranh gioi quyen cua so phu) |
| scan:i18n | `npm run scan:i18n` | Quet 148 tep trong src/; so chuoi cung tim thay: 0 |
| NOTICE | `node scripts/gen-notice.mjs` roi `git diff -- NOTICE` | "412 crates, 52 npm packages", diff NOTICE = rong (exit 0). Diff N-3 so voi `2e90316` **khong dong** `Cargo.toml`, `Cargo.lock`, `package-lock.json`; `package.json` chi them 1 tep test vao `test:unit` |

Trich cuoi output that:

```
cargo test (lan chay lai toan bo): 64 suites passed=1563 failed=1 ignored=6
  test ac_n7_9_6_3000_muc_tinh_nhanh ... FAILED
  panicked at crates/rlt-features/tests/glossary_n7.rs:317:5: tinh bo hieu luc mat 234 ms (ban debug)
  error: 1 target failed: `-p rlt-features --test glossary_n7`

cargo test -p rlt-features --test glossary_n7 (chay rieng, load da giam):
  test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.49s

crates/rlt-store/tests/speakers_n3.rs:        test result: ok. 15 passed; 0 failed
crates/rlt-features/tests/speaker_effective_n3.rs: test result: ok. 4 passed; 0 failed

cargo clippy --workspace --all-targets -- -D warnings
   Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.13s   (exit=0)

npm run test:unit  -> ℹ tests 247 / ℹ pass 247 / ℹ fail 0
npm run test:i18n  -> ℹ tests 12  / ℹ pass 12  / ℹ fail 0
npm run test:api   -> ℹ tests 7   / ℹ pass 7   / ℹ fail 0
npm run check:caps -> OK: 151 lenh goi tu api.ts, 151 nam trong manifest va deu duoc cap quyen
npm run scan:i18n  -> Quet 148 tep trong src/ (bo qua locales, i18n) / So chuoi cung tim thay: 0
gen-notice         -> NOTICE: 412 crates, 52 npm packages  (git diff NOTICE: khong doi)

playwright (cau hinh rieng, cong 4199):
  34 failed
  204 skipped
  646 passed (1.7m)
```

### 1.1 Test N-7 do thoi gian

`glossary_n7.rs:317` ket luan `ms <= 200` trong ban debug. Lan chay day du dien ra luc may co load average 43 (nhieu tien trinh cargo va Playwright cua cac worktree khac). Chay rieng sau do (load 17) pass ca 30 test. Day la test nhay voi tai may, khong lien quan N-3. Khuyen nghi (khong chan): chu hoac nguoi lam N-7 nen noi tran hoac danh dau test nay la nhay voi tai. Bao cao developer N-3 khong co dong nao ve viec nay vi lan chay cua ho pass.

### 1.2 Playwright: 34 fail deu co san o nhanh goc

Cach lam: chay lai cung cau hinh o ban export sach cua `2e90316` (`git archive` vao `/tmp/rv-n3/base`, cong **4198**, chi 5 tep spec hay fail) de khong dung vao repo. Ket qua o nhanh goc: **82 fail** (74 loi "lenh Tauri khong co trong lop gia", con lai la loi i18n va khong thay phan tu). So sanh danh sach ten test: `comm -23 (fail o 5df10b5) (fail o 2e90316)` = **rong**, tuc khong co test nao fail moi do N-3. N-3 con **sua** 48 test (bo sung lenh gia N-2/N-7 vao `tauri-mock.ts`, dung nhu bao cao developer noi).

Tap 34 fail con lai theo tep: `ai-summary` 11, `sessions` 12, `responsive` 6, `select-khong-cat-chu` 4, `record` 1. Mau loi: `warning: [i18n] missing key: err.mockunhandled:glossaryterms` (lop gia thieu lenh glossary_terms cua N-7), `sum-card` khong thay, tham so `projectId: null` them o `session_start` (N-7). Khong test nao trong 34 nhac toi `spk.*` hay nhan nguoi noi. Day la no chua tra cua N-2/N-7, khuyen nghi xu ly o nhanh khac.

### 1.3 Playwright sua tep da theo doi

Chay Playwright toan bo ghi de 10 tep anh o `test/e2e/screenshots/` (tep da theo doi). Reviewer da `git checkout -- test/e2e/screenshots` va xoa `playwright.review.config.ts`, `.e2e-dist-review`. `git status` sau cung: sach. `HEAD` van `5df10b5`. (Luu y cho nguoi chay Playwright tiep: bo test nay tu ghi de anh chup man hinh.)

---

## 2. Doi chieu tung yeu cau cua spec

Ky hieu: **Dat** = da doc ma/test va ket qua pass; **Dat (doc ma)** = doc ma thay dung, khong co test rieng cho dieu do; **Lech** = lam khac spec (nam trong muc 9); **Chua** = chua lam; **Chua kiem** = can Soniox that hoac may that.

| Yeu cau | Danh gia | Bang chung |
|---|---|---|
| AC-N3-01.1 mac dinh tat, mot hang duy nhat, test ca hai nhanh | **Dat** | `crates/rlt-store/src/speakers.rs:16` (`SPEAKER_LABELS_DEFAULT_ON = false`); `crates/rlt-store/tests/speakers_n3.rs:39` va `:46` (hai nhanh tat/bat cua cai moi) |
| AC-N3-01.2 nguoi dung cu khong bi doi, thong bao dung mot lan | **Dat** | muc 3 |
| AC-N3-01.3 cong tat khoa khi ghi | **Dat** | test cu `speaker-labels.spec.ts:136`, `:151` pass |
| AC-N3-01.4 tin nhan Soniox khong co `enable_speaker_diarization` khi tat | **Dat** | `src-tauri/src/session/integration_tests.rs:1831` `speaker_labels_default_off_sends_the_old_first_message_and_stores_no_speakers` (Soniox gia cuc bo 127.0.0.1) pass |
| AC-N3-01.5 phien dang chay khong doi khi bat/tat | **Dat** | `speakers_n3.rs:46-53` (`NewSession::new(...).speaker_labels` la false; gia tri chup luc mo phien) |
| AC-N3-02.x chip, 8 mau, "Other speaker", goi y nhieu giong | **Dat (doc ma)** | cac phan co san tu truoc N-3 (`spk.other`, ma S1/S2) khong bi doi; `spk.rec.hint.many` noi o `SpeakerHints.svelte`. 02.6 `spk.unavailable` co noi giao dien |
| AC-N3-03.x dat ten | **Dat** | test cu `speaker-labels.spec.ts` pass (ten trung, qua 24 ky tu, ten rong) |
| AC-N3-04.1 sua nhan tung dong, danh sach nguoi noi + "New speaker" | **Dat** | `speakers_n3.rs:132` (nguoi moi khong trung nhan Soniox), e2e `speaker-labels-n3.spec.ts:18` |
| AC-N3-04.2 nhan goc giu nguyen, nhan tay luon thang | **Dat** | `speakers_n3.rs:99` `sua_tay_giu_nhan_goc_va_nhan_tay_thang`; migration chi them cot `speaker_key_manual` (`docs/schema-v3.sql`, khoi 23) |
| AC-N3-04.3 Undo >= 8 giay, "Restore original" | **Dat** | `SpeakerUndoBar.svelte`; e2e `speaker-labels-n3.spec.ts:18` (hoan tac tra lai nhan cu) |
| AC-N3-04.4 "doi cac dong sau cung khoa goc", dung o khoa goc khac | **Dat** | `speakers_n3.rs:149` `doi_cac_dong_sau_cung_khoa_goc_dung_o_khoa_goc_khac` |
| AC-N3-04.5 dau "da sua" khong di cung dau "doan" | **Dat** | `speakers_n3.rs:247` `dau_doan_va_dau_da_sua_khong_di_cung_nhau`; `speakers.rs` `line_is_guess` |
| AC-N3-04.6 khong goi mang, danh dau bien ban N-2 cu | **Dat** | `speakers_n3.rs:310` `bien_ban_thanh_cu_khi_doi_ten_sua_nhan_hoac_gop_va_khong_cu_khi_chua_doi` |
| AC-N3-04.7 sua duoc khi dang ghi, nguoi noi 0 dong van o danh sach | **Dat** | `speakers_n3.rs:132`; dong dang ghi nap lai mang nhan hieu luc (`rec.svelte.ts`) |
| AC-N3-04.8 bo dem cuc bo, chi so, khong ten | **Dat mot phan** | `speakers_n3.rs:260` `bo_dem_cuc_bo_chi_la_so` va lenh `speaker_counters_get`; **chua kiem** viec dua vao goi chan doan khi nguoi dung xuat (khong thay trong diff) |
| AC-N3-05.1/05.2 gop, tach lai, ten sau gop la ten dich | **Dat** | e2e `speaker-labels-n3.spec.ts:34`, `:52` |
| AC-N3-05.3 goi y gop sau noi lai, khong tu gop, nho cap bam "No" | **Dat** | `speakers_n3.rs:221` `goi_y_gop_chi_cho_nhan_moi_sau_noi_lai_va_nho_cap_da_bam_no` |
| AC-N3-05.4 gop theo chuoi, chan vong | **Dat** | `speakers_n3.rs:170` `gop_theo_chuoi_va_tu_choi_vong`, `:203` `bo_giai_khong_treo_khi_du_lieu_co_vong` |
| AC-N3-05.5 mot noi tinh nhan hieu luc, 0 lech giua noi hien thi/xuat/dong bo/Hoi AI | **Dat** | `speaker_effective_n3.rs:89` `export_and_javis_sync_agree_on_effective_labels`; `crates/rlt-ai/src/service.rs` (`n3_tests::named_context_uses_effective_labels`) dung `list_*_effective` |
| AC-N3-06.1 dau "doan" (a),(b),(c) | **Dat** | `rlt-segment/src/speaker.rs` cac test `guess_a_short_line_pulled_back_to_previous_label`, `guess_b_inherited_label`, `guess_c_minority_at_least_thirty_percent`, `guess_bits_can_combine`, `guess_flag_never_changes_the_chosen_label` |
| AC-N3-06.2 khong tu hoc tu sua tay | **Dat (doc ma)** | khong co ma nao doi dong khac ngoai `speaker_fix_following_lines` do nguoi dung chon |
| AC-N3-06.3 chu thich dau file TXT, MD, SRT, DOCX | **Lech mot phan** | TXT, MD, DOCX co (`crates/rlt-features/src/export.rs`, `speaker_note`); **SRT khong co** (developer da ghi o bao cao); test `speaker_effective_n3.rs:115` `export_note_only_when_asked_labelled_and_some_line_is_not_edited` pass |
| AC-N3-06.4/06.5/06.6 nhieu nguoi, Mixed, Soniox loi | **Dat (doc ma)** | khong doi hanh vi cu; `integration_tests.rs:1831` giu. Test "Soniox gia khong gui speaker thi van ban va ban dich giong het phien tat" **khong thay** test rieng (chua kiem) |
| AC-N3-07.1 xoa phien thi xoa ten | **Dat** | `speakers_n3.rs:275` `xoa_phien_xoa_ten_nhan_tay_gop_va_cap_tu_choi` |
| AC-N3-07.2 ba duong ra ngoai dung nhan trung tinh, 0 lan "Ana" | **Dat** | `speaker_effective_n3.rs:102` `neutral_paths_never_carry_the_real_name`; `rlt-ai` `switch_off_context_has_no_name_at_all` pass |
| AC-N3-07.3 bat mac dinh khong doi ba cong tac rieng tu | **Dat (doc ma)** | N-3 khong dung vao ba cong tac; hang `false` |
| AC-N3-07.4 Soniox khong nhan ten | **Dat (doc ma)** | khong them tin nhan nao toi Soniox; test `integration_tests.rs:1831` pass |
| AC-N3-07.5 khong luu mau giong | **Dat** | `speakers_n3.rs:291` `schema_khong_co_cot_mau_giong` |
| AC-N3-07.6 nhat ky khong chua ten | **Dat (doc ma)** | `git diff` phan `crates` va `src-tauri/src` khong them dong `tracing::`/`log::`/`info!`/`warn!` nao; `speakers.rs` khong in ten |
| AC-N3-07.7 doan giai thich rieng tu lan dau bat | **Lech** | doan rieng tu nam trong the cai dat (`spk.privacy.*`), khong co hop thoai hien mot lan; developer da ghi o bao cao |
| AC-N3-07.8 may chu khong nhan ten | **Dat (doc ma)** | N-3 khong them lenh mang nao |
| AC-N3-08.1 dau vao AI dung nhan hieu luc | **Dat** | `rlt-ai` `named_context_uses_effective_labels` |
| AC-N3-08.2/08.3/08.7 khong suy danh tinh, "Chua ro nguoi noi", nguoi tham du | **Chua** | `spk.minutes.unknown` da them vao en/pt-PT nhung **khong duoc noi** vao giao dien (0 cho dung trong `src/`); developer da ghi |
| AC-N3-08.4 danh sach nguoi noi + `spk.minutes.warn` truoc khi tao bien ban | **Dat (doc ma)** | `MinutesCard.svelte` them 11 dong; `spk.minutes.warn` co noi giao dien |
| AC-N3-08.5 bien ban thanh "cu", khong tu tao lai | **Dat** | `speakers_n3.rs:310`; `MinutesCard.svelte` nut `spk.minutes.regen` |
| AC-N3-08.6 phien khong nhan khong co phan "ai noi" | **Dat (doc ma)** | khong doi hanh vi cu |
| Muc 8 do voi Soniox that / cong G-N3 | **Chua kiem (co y)** | khong co khoa Soniox, chu chua nap tien lai. Do do la viec cua chu, xem muc 8 |
| Muc 9 chuoi en va pt-PT | **Dat** | muc 5 |

---

## 3. Xac nhan nguoi dung cu KHONG bi tu bat nhan nguoi noi

Dieu kien chung minh bang bon bang chung doc lap, khop nhau:

1. **Hang duy nhat tat**: `crates/rlt-store/src/speakers.rs:16`: `pub const SPEAKER_LABELS_DEFAULT_ON: bool = false;` Test `crates/rlt-store/tests/speakers_n3.rs:39-43` (`mac_dinh_tat_cho_cai_moi_va_hang_duy_nhat_la_false`) khang dinh hang la `false` va cai moi tra `false`.
2. **Chi cai moi moi duoc gan gia tri khoi tao**: `crates/rlt-store/src/store.rs` ham `init`: doc `PRAGMA user_version` **truoc** khi migrate (`let fresh = ...`), roi `seed_speaker_defaults(fresh == 0, ...)` (`speakers.rs:~105-113`) chi `UPDATE settings SET speaker_labels_default` khi `fresh_install` la dung. May cu (`user_version > 0`) khong bi dung toi. `Store::open` va `open_in_memory` deu truyen hang tren (`store.rs:122`, `:126`).
3. **Migration V23 khong dong vao co nao**: `docs/schema-v3.sql:1928` ("khoi nay khong doi gia tri co nao") va toan khoi 23 chi `ALTER TABLE ... ADD COLUMN` va `CREATE TABLE`; cot `speaker_labels_default` cua may cu (tao o khoi truoc, `docs/schema-v3.sql:1316`, `DEFAULT 0`) khong bi `UPDATE`.
4. **Test nang cap that**: `crates/rlt-store/tests/speakers_n3.rs:74-96` `nang_cap_tu_22_len_23_giu_cong_tat_tat_va_hien_thong_bao_dung_mot_lan`: dung DB o `user_version = 22` bang chinh schema (cac khoi <= 22), mo bang `Store::open`, nang len 23, roi khang dinh `speaker_labels_default() == false` ("KHONG duoc tu bat cho nguoi dung cu"), thong bao nang cap khong hien khi hang la `false`, o nhanh gia dinh "bat mac dinh" thi hien dung mot lan roi mo lai lan 2 khong hien lai. Test **pass** trong lan chay lai (`cargo-test.txt` dong 1849).

Them: `crates/rlt-store/tests/store.rs:847` va `:869-871` (test cu) khang dinh mac dinh TAT va bat tay duoc; `integration_tests.rs:1831` khang dinh khi tat thi tin nhan Soniox dau tien giong ban cu va khong luu nguoi noi.

Ket luan: nguoi dung cu **khong** bi tu bat. Neu sau nay chu doi hang thanh `true` sau khi do, nguoi dung cu van giu 0 va chi hien thong bao hoi mot lan (logic da co va co test).

Mot ghi chu nho: thong bao nang cap (`speaker_notice_pending`, `records.rs:~299`) hien tai khong bao gio hien (vi hang `false`); nhanh `true` chi duoc test o tang store, khong co e2e cho hop thoai (e2e `speaker-labels-n3.spec.ts:79` chi kiem "khong hien khi backend tra false").

---

## 4. Playwright o cong rieng

- Cau hinh rieng `playwright.review.config.ts` (chep tam vao worktree roi xoa; ban goc luu o `/tmp/rv-n3/`): `PORT = 4199`, build ra `.e2e-dist-review`, `reuseExistingServer: false`, `workers: 4`, hai project (`chromium` UA Mac, `chromium-win`). Cong mac dinh 4173 va 4401/4402 dang co nguoi dung nen khong dung.
- Chay o nhanh goc de doi chieu: cong **4198**.
- Dem test: 646 pass, 34 fail, 204 skip. Ly do 204 skip khong duoc dieu tra (chua doi chieu o nhanh goc, vi lan chay nhanh goc chi gom 5 tep spec).
- Test nhan nguoi noi: `speaker-labels.spec.ts` 13 test va `speaker-labels-n3.spec.ts` 5 test, **18/18 pass**, khop con so 18 cua bao cao developer.

## 5. Kiem chuoi giao dien en va pt-PT

Cach kiem: so sanh `src/locales/en.json` va `src/locales/pt-PT.json` o `5df10b5` voi `2e90316` bang script, va doi chieu tung dong voi bang 9.1 cua spec.

- Them dung **33 khoa moi** o moi ngon ngu, **cung bo khoa**, khong xoa va khong doi khoa cu (`removed 0, changed 0`). Tong moi tep: 1891 khoa.
- Tham so `{name}`, `{a}`, `{b}`: **khop** giua en va pt-PT cho ca 33 khoa (0 lech).
- **Khong co tieng Viet**: quet ky tu rieng cua tieng Viet (a mu-ngang, d gach, o/u rau, cac ky tu dau thanh U+1EA0..U+1EF9, i/u dau nga) tren **toan bo** hai tep: 0 ket qua. Quet tu tieng Viet thong dung (nguoi, nhan, va, cua, khong, duoc) tren 33 khoa moi: 0 ket qua. Quet dong them vao o `src/lib`, `src/screens`, `src/ai` (Svelte, TS): khong chuoi nao co ky tu tieng Viet.
- Cac dau nhu "a tilde", "c cedilla" trong pt-PT la tieng Bo Dao Nha, dung (vi du "Não", "ligação", "Ativar").
- pt-PT la tieng Bo Dao Nha chau Au: dung "participante", "Anular", "Editado por si", "a falar", "ativar/desativado". Khong thay bien the Brazil ("voce", "tela", "arquivo") trong 33 khoa.
- Khoa **giong nhau giua en va pt-PT**: chi `spk.guess` = `{name}?`, dung nhu spec 9.1.
- Doi chieu voi spec 9.1: 30 hang cua spec, moi hang trung chinh xac chu en va pt-PT trong tep (hang `spk.guess` khac ve hinh thuc vi dau backtick trong spec). 3 khoa them ngoai bang spec 9.1: `spk.merge.yes`, `spk.merge.no`, `exp.speakernote`; chuoi hop ly, khong co tieng Viet.
- Chuoi chu thich dau file xuat (`spk.export.note`) nam trong `crates/rlt-features/src/export.rs` (nhan `Labels` en va pt-PT), khong qua `src/locales`; noi dung **khop tung chu** voi khoa trong locale (`"Speaker labels were detected automatically and may contain errors."` va ban pt-PT).
- Chuoi chet: `spk.export.note`, `spk.minutes.unknown`, `spk.rec.hint.noisy` khong duoc `src/` goi (3 khoa); developer da ghi 2 trong 3 (`spk.export.note` thi dung o Rust).
- `scan:i18n`: 0 chuoi cung. `test:i18n`: 12/12 pass (kiem khoa khop).

## 6. Xac minh `docs/n3-bao-cao.md` ve `cargo-test.txt`

Bao cao noi: "`cargo-test.txt` chay truoc commit cuoi (chi sua hai canh bao clippy ...); sau do chay lai rieng `rlt-store --test speakers_n3` (15 passed) va clippy (0 canh bao)."

Doi chieu thoi gian that (tem thoi gian tep va `git log`):

| Moc | Gio (2026-12-06) |
|---|---|
| `bdccf84` (sua `crates/rlt-store/tests/upgrade.rs`) | 21:19:58 |
| `cargo-test.txt` ghi xong | 21:22:51 |
| `cargo-clippy.txt` | 21:23:10 |
| `40bf629` (sua `crates/rlt-store/tests/speakers_n3.rs` va `src-tauri/src/session/records.rs`) | 21:23:20 |
| `5bb8d93` (bao cao + ket qua tho) | 21:23:44 |
| `5df10b5` (dien bang commit) | 21:23:50 |

Ket luan xac minh:

- **Dung:** `cargo-test.txt` chay **truoc** commit cuoi sua ma (`40bf629`), ban than no ghi xong luc 21:22:51, `40bf629` luc 21:23:20.
- **Lech nho, nen ghi lai:** bao cao mo ta `40bf629` la "chi sua hai canh bao clippy". Thuc te `40bf629` sua **mot tep test** (`speakers_n3.rs`, 1 dong) va **mot dong code san pham** (`records.rs`, them `#[allow]`), tuc `cargo-test.txt` cua developer **khong ung chinh xac voi ma o HEAD**. Dieu kien "chi chay lai `speakers_n3` va clippy" khong duoc ghi ro la test co bi doi.
- Cac tep ket qua cua developer o `docs/n3-kiem-chung/` deu co tem thoi gian truoc 21:23:20 (`e2e.txt` 21:20:16, `check-caps.txt`/`scan-i18n.txt` 21:16:31, `test-unit.txt` 21:16:29). Cac lan chay do khong hu hong boi `40bf629` (khong dong giao dien hay i18n), nhung cung khong ung HEAD tuyet doi. Reviewer da **chay lai tat ca tren `5df10b5`** (muc 1) de thay the.
- So lieu cua developer: "64 suite, 1564 passed, 0 failed, 6 ignored" (tinh lai tu `docs/n3-kiem-chung/cargo-test.txt`: dung 64/1564/0/6). Lan chay lai cua reviewer: 64 suite, 1563 pass + 1 fail tai test do thoi gian N-7 (muc 1.1); chay rieng test do pass 30/30, cong lai 1564 khop. `speakers_n3` 15/15 pass, `speaker_effective_n3` 4/4 pass tren HEAD.
- Khuyen nghi cho developer: lan sau chay lai toan bo `cargo test` sau commit cuoi hoac ghi ro mot dong "commit cuoi sua tep X, Y, da chay lai Z". Khong chan.

## 7. An toan: khong goi Soniox that

- Khong co lenh nao dung khoa Soniox: bien moi truong cua phien review **khong co** khoa nao ten `*soniox*` (`env | grep -ci soniox` = 0). Khong doc, khong in, khong ghi khoa nao.
- Cac test Rust dung **Soniox gia** chay tren `127.0.0.1` cong ngau nhien (`src-tauri/src/session/integration_tests.rs:69-70`: `fake_soniox(...)` dung `TcpListener::bind("127.0.0.1:0")`). Khong co dia chi `stt-rt.soniox.com` / `api.soniox.com` trong cac test N-3 (`grep` tren `crates` va `src-tauri/src` khong thay lan goi that ngoai chuoi cau hinh san pham co san).
- Playwright dung lop Tauri gia (`test/e2e/tauri-mock.ts`; `soniox_has_api_key` tra co dinh), khong co mang that.
- Khong co Drive, Javis hay nha cung cap AI that nao duoc goi (nha cung cap gia).
- Cac lenh da chay: `cargo test`, `cargo clippy`, `npm run test:*`, `check:caps`, `scan:i18n`, `node scripts/gen-notice.mjs`, `npx playwright test`, `git`. Khong lenh nao la `curl`/tai mang toi Soniox.

## 8. Con lai cho chu (khong lam duoc o day)

- **Thu nhan nguoi noi voi Soniox that** khi chu nap tien lai (muc 8 cua spec, ngan sach khoang 5 USD): do LineAcc, DurAcc, chi so tre, chi phi, so nguoi dem duoc; N-3 chua co kiem chung nay nen **khong duoc phep bat mac dinh** (hang `SPEAKER_LABELS_DEFAULT_ON` phai giu `false`).
- Xem giao dien tren may that (hop chip, thanh hoan tac, goi y, xuat file); e2e chi chay voi lop Tauri gia.
- **Chu quyet dinh merge** sau khi doc file nay.

## 9. Phat hien va dieu kien kem theo PASS

Khong co muc chan (khong co loi do N-3 gay ra, khong co loi bao mat, khong co du lieu ro ra, khong tu bat cho nguoi dung cu). Cac muc nen xu ly:

🟡 **Nen sua**

1. **SRT thieu chu thich nhan do may doan** (spec AC-N3-06.3 yeu cau TXT, MD, SRT, DOCX; code chi TXT, MD, DOCX). `crates/rlt-features/src/export.rs`. Developer da neu. Can chu xac nhan chap nhan lech (SRT khong co dong dau file) hay bat lam them.
2. **`spk.minutes.unknown` va quy tac "Chua ro nguoi noi"** (AC-N3-08.2, 08.3, 08.7) chua noi vao giao dien hay prompt bien ban; chuoi chet. Ban moi chi ghi chu canh bao `spk.minutes.warn` va dau "cu".
3. **`spk.rec.hint.noisy`** chua noi (spec cho la tin hieu "nhieu tieng on"; chua co tin hieu nen co the chap nhan hoan lai).
4. **Doan rieng tu khong phai hop thoai hien mot lan** (AC-N3-07.7): doi thanh doan trong the cai dat. Chap nhan duoc neu chu dong y, vi tinh nang dang TAT mac dinh.
5. **Khong thay test** cho AC-N3-06.6 ("Soniox gia khong gui speaker thi van ban va ban dich giong het phien tat") va cho viec dua bo dem cuc bo vao goi chan doan (AC-N3-04.8). Co the do khong co ma o do.
6. **Thong bao nang cap chi test o tang store**; chua co e2e cho nhanh "bat mac dinh" (hop thoai "Bat" / "De tat"). Can lam truoc ngay chu doi hang thanh `true`.
7. **Bao cao developer lech nhe o `cargo-test.txt`** (muc 6): ghi lai, khong chan.
8. **`glossary_n7::ac_n7_9_6_3000_muc_tinh_nhanh`** nhay voi tai may (N-7, khong phai N-3).
9. **Ngoai pham vi N-3:** 34 test Playwright fail do lop Tauri gia thieu lenh cua N-2/N-7 (co san o `2e90316`); nen sua o nhanh khac. Bo test con ghi de anh chup man hinh da theo doi.

💭 **Goi y nho**

- Them mot dong vao bao cao developer noi ro commit `40bf629` doi ca mot tep test va mot dong code san pham.
- Khi chu doi hang sang `true`, can: file `do-nhan-nguoi-noi-ket-qua.md` co chu ky Reviewer, ghi quyet dinh vao status.md (theo AC-N3-01.1), va e2e cho thong bao nang cap.

## 10. Ket luan

**PASS (co dieu kien).** Tinh nang N-3 dung spec o cac diem cot loi: tat mac dinh, khong tu bat cho nguoi dung cu (4 bang chung o muc 3), nhan hieu luc dung mot noi cho hien thi, xuat, dong bo Javis va Hoi AI, khong lo ten ra ngoai khi cong tac tat, khong luu mau giong, chuoi en va pt-PT day du, khong tieng Viet, lop schema chi them. Toan bo kiem chung chay lai tren `5df10b5`: clippy sach, unit JS 247/247, i18n 12/12, api 7/7, check:caps 151/151, scan:i18n 0, NOTICE khong doi, Rust 1563 pass va 1 test do thoi gian N-7 do may qua tai (pass 30/30 khi chay rieng), Playwright 646 pass, 34 fail deu co san o nhanh goc va khong co ca nao moi.

Dieu kien: **chua duoc bat mac dinh** cho den khi chu thu Soniox that va ghi ket qua do. Merge duoc xem la an toan vi tinh nang van TAT.

## 11. Phan hoi cua developer sau vong sua 1/3 (2026-12-07)

Khong sua cac muc 1 den 10 (ket luan cua reviewer). Chi ghi viec da lam; reviewer quyet dinh GO hoac NO-GO sau khi chay lai. Chi tiet va so do nam o `docs/n3-bao-cao.md`, muc "Vong sua sau review NO-GO".

- 9.9 (34 test Playwright do vi mock thieu lenh N-2 va N-7): da xu ly bang cach MERGE `feat/n2-bien-ban` (khong rebase), giu mock co trang thai cua n2 khi xung dot. Con 12 test `sessions.spec.ts` do vi `session_export` nay gui them `speakerNote`; da cap nhat ky vong, khong xoa test.
- 9.6 (e2e cho thong bao nang cap "Bat" / "De tat"): da them 2 test (seed `speakerNotice` o lop gia). Chua kiem Rust that cho nhanh "bat mac dinh" vi hang so van la TAT.
- Goi y nho ve `40bf629`: da ghi vao `docs/n3-bao-cao.md` (doi mot dong test va mot dong `#[allow]` o `records.rs`).
- Playwright toan bo tai dau nhanh `feat/n3-nhan-nguoi-noi`: **693 qua, 0 do, 204 bo qua**. Unit 247 qua, i18n 12 qua, scan 0.
- Cac muc 9.1 (SRT), 9.2 (`spk.minutes.unknown`), 9.3 (`spk.rec.hint.noisy`) khong lam; da ghi thanh cau hoi cho chu trong `docs/n3-bao-cao.md`.
- Khong merge vao `main`, khong tag, khong push.
