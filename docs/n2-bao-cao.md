# N-2 Bien ban hop thanh pham: bao cao developer

Nhanh: `feat/n2-bien-ban`, tao tu dau `feat/n7-thuat-ngu` (9884da2), xep chong, khong squash, khong rebase. Chua merge, chua tag, chua push.
Spec: `projects/recorder-live-translate/docs/spec-n2-bien-ban.md`. Cho spec bo ngo, dung mac dinh ghi o `docs/status.md` muc "CHU TRA LOI 2026-12-06 19:33":

- Q1 = A: AI chi dien nguoi phu trach va han khi co trong cac dong nguon; khong co thi xoa gia tri va danh dau "chua xac nhan".
- Q2 = A: bien ban khong dong bo len Drive hay Javis.
- Q3 = A: 4 mau co san, khong nhap mau .docx rieng.

## Commit

| Hash | Noi dung |
|---|---|
| `58d295b` | Migration V22 va kho `session_minutes` (US-120) |
| `831dde9` | Test khoi phuc migration hong kiem bang moi nhat |
| `74d3d09` | Mo hinh bien ban, kiem co hoc nguoi phu trach/han/moc nguon; tach phan docx dung chung |
| `a569072` | Xuat 4 mau T1-T4 ra Markdown va Word, ban ghi dinh kem tuy chon |
| `e2c42fe` | `rlt-ai`: soan bien ban co cau truc, parser nghiem, dich theo chi so (US-120, US-126) |
| `d86d499` | `AiService::draft_minutes` va `translate_minutes` |
| `3012968` | 11 lenh `minutes_*` + `ai_minutes_draft` + `ai_minutes_translate`, quyen, ACL |
| `c5600a3` | Giao dien bien ban (trinh sua, tu luu, hoan tac, nguon, xuat, dich) va chuoi en/pt-PT (US-121 den US-128) |
| `3650674` | Sua canh bao clippy trong code bien ban |

## Da lam

- **Du lieu (US-120)**: migration 22, bang `session_minutes` luu JSON (ban hien tai, ban AI goc, ban truoc de hoan tac). Gioi han: 10.000 ky tu cho tom tat va ghi chu, 200 muc moi phan, 2.000 ky tu moi muc, toi da 5 moc nguon `hh:mm:ss`.
- **Mo hinh va kiem co hoc**: `MinutesDoc` gom tom tat, y chinh, viec can lam (viec, nguoi phu trach, han), ghi chu. Moi muc co nguon goc ai/edited/user. Nguoi phu trach va han duoc doi chieu co hoc voi dong nguon; khong khop thi xoa gia tri, dem vao `removed_count` va hien "chua xac nhan" (Q1 = A).
- **Soan bang AI**: prompt co cau truc, parser nghiem (sai dinh dang tra ma loi `minutes_parse`, khong ghi gi), dich bien ban theo chi so dong de khong lech.
- **Xuat (US-123 den US-126)**: 4 mau, Markdown va Word dung chung bo dung docx cua ban ghi. Chon noi dung (day du, chi y chinh va viec...), co tuy chon dinh kem ban ghi (mac dinh tat), nguoi noi, chan trang. Ngon ngu nhan xuat chon rieng (`label_lang`), noi dung giu nguyen. Xem truoc dung chung code xuat nen khop tung chu.
- **Giao dien (US-121, US-122, US-124 den US-128)**: `MinutesCard.svelte` thay `SummaryCard` trong cua so Hoi AI. Tu luu sau 2 giay, hoan tac/lam lai den 100 buoc, khoi phuc ban AI goc, khoi phuc ban truoc, them/xoa/doi thu tu (nut va Alt+mui ten), loai muc khoi xuat, xem moc nguon (bao khi dong nguon da mat), dich bien ban, tab ngon ngu. Man Phien doi nhan nut thanh "Mo bien ban" khi da co. Chi dung van ban thuan, khong `{@html}`.
- **Chuoi**: 70 khoa `min.*` o en va pt-PT (pt-PT chau Au), test khop khoa va khop tham so `{param}`, khong co tu Brazil, khong ky tu tieng Viet.
- **Quyen**: `check:caps` quet them `src/ai/minutes.ts`; moi lenh moi co file quyen, co trong `main.json`, 2 lenh AI cung trong `ask-ai.json`.
- **Dong bo (Q2 = A)**: khong sua code dong bo, Drive va Javis giu nguyen (AC-127.3).

## Lech so voi spec / ghi chu

- `SummaryCard.svelte` con nam trong repo nhung khong con duoc dung. Chip "Tom tat" trong Hoi AI van la cau hoi thuong (AC-127.2). De xuat xoa file o buoc don dep rieng.
- Nhan xuat `min.lbl.*` chi nam trong Rust (de preview va file khop), khong nam trong JSON giao dien.
- Dich bien ban luu co `translated=true` trong doc.
- "Soan lai" luon hoi xac nhan khi da co bien ban.
- Chuoi xac nhan khoi phuc ban truoc (`min.restore.prevconfirm`) la chuoi moi, spec chi co chuoi cho khoi phuc ban AI.
- Repo khong co Playwright hay vitest, nen khong co test component Svelte; thay bang test nguon tinh (khong HTML, khop chuoi) va test logic thuan trong `minutes.test.ts`.
- Cac con so chua do duoc: AC-125.9 va nhom AC-128.x (can nha cung cap that, xem phan chua lam).

## NOTICE

Khong them thanh phan ben thu ba nao. `serde` va `unicode-normalization` da co san trong `Cargo.lock` (chi them dong khai bao phu thuoc o `rlt-features`). Khong can cap nhat NOTICE.

## Kiem chung (lenh that, trong worktree, tai HEAD 3650674)

```
cargo test --workspace         62 suite, 1535 passed, 0 failed
cargo clippy --workspace --all-targets   0 canh bao (Finished)
node --test src/ai/minutes.test.ts       tests 16, pass 16, fail 0
npm run test:unit              tests 237, pass 237, fail 0   (n7 la 221, them 16)
npm run test:i18n              tests 12, pass 12, fail 0
npm run test:api               tests 7, pass 7, fail 0
npm run check:caps             OK: 140 lenh goi tu api.ts, 140 nam trong manifest va deu duoc cap quyen
npm run scan:i18n              Quet 144 tep trong src/; So chuoi cung tim thay: 0
npm run build                  vite build: built in 551ms
```

Dau ra tho (nguyen van, ca dong `exit=` cuoi file) da chay lai tai HEAD `e493bf4` va commit trong repo, khong con o /tmp: thu muc `docs/n2-kiem-chung/` gom `cargo-test.txt`, `clippy.txt`, `test-unit.txt`, `test-i18n.txt`, `test-api.txt`, `check-caps.txt`, `scan-i18n.txt`, `build.txt`. Ca 8 lenh deu `exit=0`. So lieu tong hop o bang tren khop voi cac file nay (cargo: 62 suite, 1535 pass, 0 fail).

## Danh sach file da doi

Tinh bang `git diff --name-status 9884da2..HEAD` (A = them, M = sua), khong tinh thu muc `docs/n2-kiem-chung/`. 49 files changed, 4696 insertions(+), 40 deletions(-).

```
M  Cargo.lock
M  crates/rlt-ai/src/lib.rs
A  crates/rlt-ai/src/minutes.rs
M  crates/rlt-ai/src/service.rs
M  crates/rlt-ai/src/summary.rs
M  crates/rlt-features/Cargo.toml
M  crates/rlt-features/src/docx.rs
M  crates/rlt-features/src/lib.rs
A  crates/rlt-features/src/minutes.rs
A  crates/rlt-features/src/minutes_export.rs
A  crates/rlt-features/tests/minutes_export.rs
M  crates/rlt-store/src/lib.rs
A  crates/rlt-store/src/minutes.rs
M  crates/rlt-store/tests/documents.rs
A  crates/rlt-store/tests/minutes.rs
M  crates/rlt-store/tests/store.rs
M  crates/rlt-store/tests/upgrade.rs
A  docs/n2-bao-cao.md
M  docs/schema-v3.sql
M  package.json
M  scripts/check-capabilities.mjs
M  src-tauri/build.rs
M  src-tauri/capabilities/ask-ai.json
M  src-tauri/capabilities/main.json
A  src-tauri/permissions/autogenerated/ai_minutes_draft.toml
A  src-tauri/permissions/autogenerated/ai_minutes_translate.toml
A  src-tauri/permissions/autogenerated/minutes_blank.toml
A  src-tauri/permissions/autogenerated/minutes_delete.toml
A  src-tauri/permissions/autogenerated/minutes_export.toml
A  src-tauri/permissions/autogenerated/minutes_get.toml
A  src-tauri/permissions/autogenerated/minutes_langs.toml
A  src-tauri/permissions/autogenerated/minutes_preview.toml
A  src-tauri/permissions/autogenerated/minutes_restore_ai.toml
A  src-tauri/permissions/autogenerated/minutes_restore_prev.toml
A  src-tauri/permissions/autogenerated/minutes_save.toml
A  src-tauri/permissions/autogenerated/minutes_sessions.toml
A  src-tauri/permissions/autogenerated/minutes_sources.toml
A  src-tauri/src/ai/minutes.rs
M  src-tauri/src/ai/mod.rs
M  src-tauri/src/main.rs
A  src-tauri/src/session/minutes_api.rs
M  src-tauri/src/session/mod.rs
M  src/ai/AskAiPopup.svelte
A  src/ai/MinutesCard.svelte
A  src/ai/minutes.test.ts
A  src/ai/minutes.ts
M  src/locales/en.json
M  src/locales/pt-PT.json
M  src/screens/Sessions.svelte
```

## Con lai cho chu

- Doc bao cao va diff `git diff 9884da2..feat/n2-bien-ban`, quyet dinh merge va tag.
- Tu chay ban build that va xem bang mat (chua ai mo giao dien that).
- Phase 0 voi nha cung cap AI that (chua do chat luong soan bien ban, chi phi, AC-125.9, AC-128.x).
- Nguoi ban ngu pt-PT doc lai cac chuoi `min.*`.
- Mo file .docx xuat ra bang Word that tren Windows.

## Vong sua sau review NO-GO (vong 1/3): R-1, R-2, R-3

Nguon: `docs/review-n7-n2-n5-doi-ten.md` muc 3 va 4. Nhanh nay nhan bang merge `feat/n7-thuat-ngu` (commit `1faf22c`, co mock N-7 va bo chon du an dung lop CSS rieng), roi sua them phan cua N-2.

### R-1 Lop gia `test/e2e/tauri-mock.ts`

Them mock co trang thai (`state.minutes`, khoa `phien|ngon ngu`, moi muc giu ban hien tai, ban AI goc va ban truoc) cho 13 lenh N-2: `minutes_langs`, `minutes_get`, `minutes_sessions`, `minutes_blank`, `minutes_save`, `minutes_restore_ai`, `minutes_restore_prev`, `minutes_delete`, `minutes_sources`, `minutes_preview`, `minutes_export`, `ai_minutes_draft`, `ai_minutes_translate`. Hinh dang tra ve theo `src/ai/minutes.ts`. `ai_minutes_draft` dung chung cau hinh `rlt.sum` (ke hoach, giu, loi, huy) cua mock tom tat cu nen cac test huy, loi, cat dau vao dung lai duoc. Them seed `minutes` de mo san mot ban bien ban. Luat bat bien cua kho (ban AI goc bat bien, chi giu mot ban truoc) kiem o `crates/rlt-store/tests/minutes.rs`, khong lap lai o mock.

Doi chieu danh sach lenh `generate_handler![...]` o dau nhanh (218 lenh) voi mock: con 23 lenh chua mock, DUNG la 23 lenh cu da liet ke o `docs/n7-bao-cao.md` (khong thuoc N-2); khong lenh `minutes_*` hay `ai_minutes_*` nao bi sot.

### R-2 Viet lai `test/e2e/ai-summary.spec.ts` theo MinutesCard

Cua so Hoi AI da dung `MinutesCard` thay `SummaryCard` (khong con file `SummaryCard.svelte`), nen 11 test do vi chon `sum-*` va lenh `ai_summarize`. Khong xoa, khong bo qua: moi test cu duoc viet lai theo hanh vi moi va them 3 test cho phan moi cua N-2.

- Giu va doi theo MinutesCard (7 kich ban x 2 ngon ngu): nut Tom tat goi `ask_ai_open(phien, summary)`; uoc tinh truoc khi chay, chua goi nha cung cap; chay ra ban nhap AI co nhan, noi dung la van ban thuan (khong thanh the HTML); tran 200.000 ky tu va cat doan dau; huy giua chung (khong hien ban gia, chay lai duoc); loi giua chung (co ma loi, khong ghi gi); dich bien ban (nhan "AI dich, khong phai Soniox", hai ngon ngu cung ton tai).
- Moi (3 kich ban x 2 ngon ngu): sua tay doi nguon goc sang "Da sua" va tu luu; soan lai khi da sua phai hoi xac nhan va giu ban hien tai lam ban truoc, khoi phuc duoc; xuat co xem truoc, bao chua duyet, ten tep va duong dan.
- Test chon nha cung cap CLI (1) giu nguyen y nghia, doi nut sang `min-draft`.
- Tong: 19 test, 19 qua.
- Khong thay doi san pham o vong nay; chi `tauri-mock.ts` va `ai-summary.spec.ts`.

### R-3 Ket qua that tai dau nhanh sau sua

| Lenh | Ket qua |
|---|---|
| `RLT_E2E_PORT=4412 npx playwright test` (chromium + chromium-win, toan bo) | **686 qua, 0 do, 204 bo qua** (204 = so test bo qua cua goc, ly do chua dieu tra) |
| `npm run test:unit` | 237 qua, 0 do |
| `npm run test:i18n` | 12 qua, 0 do |
| `npm run scan:i18n` | 0 chuoi cung |
| `cargo test -p rlt-store --test minutes` | 8 qua |
| `cargo test -p rlt-features --test minutes_export` | 6 qua |
