# Refactor: bo `ready` / `accountMode` trong Record.svelte, dua vao `guard.canStart`

Nhanh: `feat/noi-lease` (worktree `/Volumes/Node/rlt-noi-lease`). Khong merge vao main. Dieu kien tien quyet: the reviewer t_cdba20526f2f da xong (kiem bang `javis_task list`).

## Thay doi

- `src/lib/guard.ts`: them ham thuan `canStartRecording(hasKey, view)` = `hasKey || view.mode === "account"` (test duoc bang `node --test`).
- `src/lib/guard.svelte.ts`: store `guard` them truong `hasKey` (mac dinh `true`, giong mac dinh cu cua Record) va getter `canStart` = `canStartRecording(this.hasKey, this.view)`.
- `src/screens/Record.svelte`:
  - Bo bien `ready` va `accountMode`, bo `let hasKey` cuc bo (chuyen sang `guard.hasKey`, mot nguon su that duy nhat; neu giu ban sao cuc bo roi dong bo bang `$effect` thi `start()` doc `canStart` ngay sau `saveKey()` se thay gia tri cu).
  - `onMount` dat `guard.hasKey = true` truoc khi doc khoa that: moi lan mo man Ghi van bat dau tu mac dinh cu, khong giu gia tri cua lan truoc.
  - Kiem tra mo hop nhap khoa trong `start()`: `if (!guard.canStart) { askKey = true; return; }` (truoc: `!hasKey && !accountMode`).
  - Nut `cl-go`: `disabled={!(guard.canStart && permsOk && mode) || busy}`; hint `cl.wait`: `{#if !(guard.canStart && permsOk && mode)}`. `permsOk` va `mode` van la dieu kien rieng cua man Ghi (quyen va nguon am thanh), khong nam trong `canStart` theo dung pham vi yeu cau.
- `src/lib/guard.test.ts`: them 1 test cho `canStartRecording` (4 to hop khoa/che do).

## Hanh vi giu nguyen

Bieu thuc cu: `ready = (hasKey || accountMode) && permsOk && !!mode`. Bieu thuc moi: `guard.canStart && permsOk && mode` voi `guard.canStart = hasKey || mode === "account"`. Cung dieu kien bat/tat nut, cung thong bao `cl.wait`, cung dieu kien mo hop nhap khoa. Khong doi chuoi i18n, khong doi Rust.

Grep xac nhan Record.svelte khong con khai bao hay cho dung `ready` / `accountMode`:

```
$ grep -nE "\b(ready|accountMode)\b" src/screens/Record.svelte
(khong co dong nao; chi con khoa i18n "status.ready" nam trong chuoi, khong phai bien)
```

## Output that cua cac lenh kiem

### npm run test:unit
```
✔ tab Cai dat > Phu de co ghi chu loi ban phim, khoa i18n co o ca en va pt-PT (1.4715ms)
✔ khoa vi tri va click xuyen qua: co o thanh cong cu, tab Cai dat, api, ca hai ngon ngu; khoa chan keo cua so (0.9535ms)
ℹ tests 312
ℹ suites 0
ℹ pass 312
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 1840.593708
exit 0
```

### npm run test:i18n
```
✔ applyDocLocale: lang theo ngon ngu dang dung, tieu de theo khoa data-title-key; ngon ngu la hoac khong co khoa thi giu nguyen (0.097541ms)
✔ moi tieu de trang html co khoa doc.title.* trong ca ba ngon ngu (0.204583ms)
ℹ tests 20
ℹ suites 0
ℹ pass 20
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 376.728584
exit 0
```

### cargo clippy --workspace --all-targets -- -D warnings
Lan chay dau (log day du), sau do chay lai de xac nhan (workspace 15 goi gom `src-tauri` va `server`; ket qua da cache vi Rust khong doi):
```
    Checking rlt-account v3.0.5 (/Volumes/Node/rlt-noi-lease/crates/rlt-account)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.22s
exit 0
--- chay lai ---
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.52s
```

### Playwright (ca 2 project: chromium va chromium-win), RLT_E2E_PORT=4391 npx playwright test
Cac test lien quan truc tiep (nut cl-go, hop nhap khoa, che do tai khoan):
```
✓   481 [chromium] › test/e2e/lease.spec.ts:22:5 › Lease dich vu en › dang nhap roi ghi khong can khoa Soniox, banner im khi moi thu binh thuong en (388ms)
✓   484 [chromium] › test/e2e/lease.spec.ts:57:5 › Lease dich vu en › canh bao han muc: con it, con duoi 5 phut, da cham en (279ms)
✓   482 [chromium] › test/e2e/lease.spec.ts:32:5 › Lease dich vu en › thang canh bao ket noi: icon, thong bao, thanh, khan, roi het khi nhip tot tro lai en (319ms)
✓   483 [chromium] › test/e2e/lease.spec.ts:44:5 › Lease dich vu en › mat ket noi: ngoai tuyen, het 30 phut tu thu lai, ban ghi van tiep tuc en (323ms)
✓   485 [chromium] › test/e2e/lease.spec.ts:71:7 › Lease dich vu en › ma dut khoat cap_day: banner do dung chuoi va ghi chu moc reset en (310ms)
✓   486 [chromium] › test/e2e/lease.spec.ts:71:7 › Lease dich vu en › ma dut khoat cap_month: banner do dung chuoi va ghi chu moc reset en (308ms)
✓   488 [chromium] › test/e2e/lease.spec.ts:71:7 › Lease dich vu en › ma dut khoat blocked_v1: banner do dung chuoi va ghi chu moc reset en (278ms)
✓   487 [chromium] › test/e2e/lease.spec.ts:71:7 › Lease dich vu en › ma dut khoat quota_exhausted: banner do dung chuoi va ghi chu moc reset en (337ms)
✓   489 [chromium] › test/e2e/lease.spec.ts:71:7 › Lease dich vu en › ma dut khoat session_revoked: banner do dung chuoi va ghi chu moc reset en (267ms)
✓   491 [chromium] › test/e2e/lease.spec.ts:83:5 › Lease dich vu en › khong xin duoc lease dau: hien loi ro, khong bat dau ghi en (247ms)
✓   490 [chromium] › test/e2e/lease.spec.ts:71:7 › Lease dich vu en › ma dut khoat account_locked: banner do dung chuoi va ghi chu moc reset en (281ms)
✓   492 [chromium] › test/e2e/lease.spec.ts:90:5 › Lease dich vu en › mang loi khi xin lease: thong bao mang, co the thu lai en (298ms)
✓   493 [chromium] › test/e2e/lease.spec.ts:98:5 › Lease dich vu en › BYOK: co khoa rieng thi khong co banner lease va khong can dang nhap en (275ms)
✓   494 [chromium] › test/e2e/lease.spec.ts:105:5 › Lease dich vu en › BYOK thieu khoa: van hoi khoa Soniox, khong am tham dung dich vu en (271ms)
✓   496 [chromium] › test/e2e/lease.spec.ts:32:5 › Lease dich vu pt-PT › thang canh bao ket noi: icon, thong bao, thanh, khan, roi het khi nhip tot tro lai pt-PT (353ms)
✓   495 [chromium] › test/e2e/lease.spec.ts:22:5 › Lease dich vu pt-PT › dang nhap roi ghi khong can khoa Soniox, banner im khi moi thu binh thuong pt-PT (443ms)
✓   497 [chromium] › test/e2e/lease.spec.ts:44:5 › Lease dich vu pt-PT › mat ket noi: ngoai tuyen, het 30 phut tu thu lai, ban ghi van tiep tuc pt-PT (277ms)
✓   498 [chromium] › test/e2e/lease.spec.ts:57:5 › Lease dich vu pt-PT › canh bao han muc: con it, con duoi 5 phut, da cham pt-PT (324ms)
✓   499 [chromium] › test/e2e/lease.spec.ts:71:7 › Lease dich vu pt-PT › ma dut khoat cap_day: banner do dung chuoi va ghi chu moc reset pt-PT (325ms)
✓   500 [chromium] › test/e2e/lease.spec.ts:71:7 › Lease dich vu pt-PT › ma dut khoat cap_month: banner do dung chuoi va ghi chu moc reset pt-PT (318ms)
✓   501 [chromium] › test/e2e/lease.spec.ts:71:7 › Lease dich vu pt-PT › ma dut khoat quota_exhausted: banner do dung chuoi va ghi chu moc reset pt-PT (314ms)
✓   502 [chromium] › test/e2e/lease.spec.ts:71:7 › Lease dich vu pt-PT › ma dut khoat blocked_v1: banner do dung chuoi va ghi chu moc reset pt-PT (323ms)
✓   503 [chromium] › test/e2e/lease.spec.ts:71:7 › Lease dich vu pt-PT › ma dut khoat session_revoked: banner do dung chuoi va ghi chu moc reset pt-PT (348ms)
✓   505 [chromium] › test/e2e/lease.spec.ts:83:5 › Lease dich vu pt-PT › khong xin duoc lease dau: hien loi ro, khong bat dau ghi pt-PT (354ms)
✓   504 [chromium] › test/e2e/lease.spec.ts:71:7 › Lease dich vu pt-PT › ma dut khoat account_locked: banner do dung chuoi va ghi chu moc reset pt-PT (400ms)
✓   506 [chromium] › test/e2e/lease.spec.ts:90:5 › Lease dich vu pt-PT › mang loi khi xin lease: thong bao mang, co the thu lai pt-PT (267ms)
✓   507 [chromium] › test/e2e/lease.spec.ts:98:5 › Lease dich vu pt-PT › BYOK: co khoa rieng thi khong co banner lease va khong can dang nhap pt-PT (293ms)
✓   508 [chromium] › test/e2e/lease.spec.ts:105:5 › Lease dich vu pt-PT › BYOK thieu khoa: van hoi khoa Soniox, khong am tham dung dich vu pt-PT (333ms)
✓  1018 [chromium] › test/e2e/ux-u02-lista-primeiro-uso.spec.ts:5:3 › U-02 sem chave: lista mostra passo da chave pendente e botao primario desativado en (293ms)
✓  1019 [chromium] › test/e2e/ux-u02-lista-primeiro-uso.spec.ts:21:3 › U-02 tudo pronto: botao primario ativo e inicia a gravacao como antes en (265ms)
✓  1021 [chromium] › test/e2e/ux-u02-lista-primeiro-uso.spec.ts:28:3 › U-02 permissao em falta: passo pendente com botao para rever en (269ms)
✓  1020 [chromium] › test/e2e/ux-u02-lista-primeiro-uso.spec.ts:5:3 › U-02 sem chave: lista mostra passo da chave pendente e botao primario desativado pt-PT (281ms)
✓  1022 [chromium] › test/e2e/ux-u02-lista-primeiro-uso.spec.ts:21:3 › U-02 tudo pronto: botao primario ativo e inicia a gravacao como antes pt-PT (288ms)
✓  1023 [chromium] › test/e2e/ux-u02-lista-primeiro-uso.spec.ts:28:3 › U-02 permissao em falta: passo pendente com botao para rever pt-PT (287ms)
```
Tong ket:
```

  205 skipped
  929 passed (2.1m)
exit 0
```
205 skipped la cac test chup anh co chu y tat theo mac dinh (`ux-shots.spec.ts` can `UX_SHOTS=1`, `chon-ngon-ngu-co.spec.ts:202` can `RLT_SHOT_DIR`), khong lien quan thay doi nay.

## Con lai cho chu

- Xem lai diff va tu merge `feat/noi-lease` khi dong y (job nay khong merge main).
