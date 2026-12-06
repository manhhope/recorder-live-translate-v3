# Hoan thien 1: bao cao

Nhanh `feat/hoan-thien-1`, xep chong len `fix/truoc-ban-1` (sha goc 8e03050, da kiem bang `git log`). Worktree rieng `/Volumes/Node/rlt-hoan-thien-1`. Nguon yeu cau: mockup `docs/mockups/hoan-thien-1-mockup.html`, quyet dinh D1..D9. Ghi chu chi tiet phan Rust: `docs/hoan-thien-1-backend-bao-cao.md`.

Bao cao nay chi ghi "da lam" va bang chung. Ket luan dat/khong dat la cua reviewer.

## Bang 6 muc

| # | Muc | Tinh trang cua dev | Commit chinh | Test |
|---|---|---|---|---|
| 1 | Huong dan lan chay dau, co buoc khoa Soniox kem cach lay | Da lam: hop thoai 3 buoc (cap quyen, khoa Soniox co "Cach lay khoa" va nut mo console, chon nguon am thanh); thu va luu khoa; bo qua duoc kem ghi chu "chua ghi am duoc"; Esc dong va danh dau da xong | c37091c, d67c70a, 53d16dc (`open_external` chi mo https soniox.com) | `hoan-thien-1-first-run.spec.ts` (8 spec, ca dau chay ca en va pt-PT), `first-run.test.ts`, `external` 3 test Rust |
| 2 | Han muc Soniox con lai, nguong 20% va 5% | Da lam theo phuong an "ngan sach chu dat tru muc dung", nhan "uoc tinh". Spike: xem muc rieng ben duoi | 0417391, c37091c | `hoan-thien-1-quota.spec.ts` (8 spec, trong do 1 spec chay lap theo bang nguong), `quota.test.ts`, `quota` 15 test Rust (gom chuyen thang 12 sang 1, thang nhuan) |
| 3 | Cai dat AI rut gon | Da lam: mac dinh 4 mo hinh (Gemini, OpenAI, Ollama, tuong thich OpenAI) va 1 the cua mo hinh dang chon; CLI, prompt, gioi han ngu canh, dong y anh nam trong "Nang cao" (dong san). O chon mo hinh mac dinh day du (gom CLI va "Khong chon") van co trong "Nang cao" de khong mat kha nang dat CLI lam mac dinh | 59fd7ac, cf4cc7b | `hoan-thien-1-ai-tab.spec.ts` (4 ca) va cac spec cu da cap nhat (xem muc test cu) |
| 4 | Man Gioi thieu | Da lam: phien ban, giay phep ben thu ba (hien NOTICE, tim, sao chep), ho tro, xuat nhat ky (che khoa, khong gom am thanh/transcript/CSDL), bao loi (nhat ky KHONG dinh kem mac dinh), thong tin chan doan. O gach dut cho ten phap nhan, email, website, dieu khoan: de trong, khong bia noi dung | 20978ad, c37091c, cd812ed | `hoan-thien-1-about.spec.ts` (7 spec, nhan doi theo ngon ngu o ca dau), `notice-parse.test.ts`, `support` 15 test Rust |
| 5 | Phat hien dia day va sao luu truoc khi nang cap du lieu | Da lam: canh bao duoi 500 MB, tiep tuc khi con tu 200 MB, tu tam dung phien o muc 50 MB (nguong 50 MB la de xuat cua dev, can chu xac nhan). Sao luu `VACUUM INTO`, kiem sau, khoi phuc khi hong, thieu cho thi dung hoi 3 lua chon, giu 30 ngay | 0eaab2b, 2e6ff39, f55e240, 21c7dc5, c37091c | `crates/rlt-store/tests/upgrade.rs` (12 test tren file SQLite that dung schema that), `data_upgrade` 12, `diskwatch` 7, `rlt-platform::disk` 11, `hoan-thien-1-disk-upgrade.spec.ts` (10 spec), `disk.test.ts` |
| 6 | Ba phan them | Da lam: (a) chon ngon ngu (en, pt-PT) o dau hop thoai chao; (b) o "Goi" cho mo hinh B: chi la khung, KHONG goi may chu, an theo co `PLAN_SLOT_VISIBLE = false` (dung ghi chu mockup: an trong app cho den khi mo khoa mo hinh tra phi); (c) the "Du lieu va ban sao luu" trong Gioi thieu (thu muc, so ban sao luu, xoa can xac nhan hai buoc) | c37091c | `first-run.spec` ca doi ngon ngu, `about.spec` 2 ca the du lieu |

## Muc 2: spike API so du Soniox

Ngay kiem: 2026-12-06. Chi doc tai lieu chinh thuc (agent doc trang, `soniox.com/docs` chuyen huong 308 sang `docs.soniox.com`). CHUA goi API that vi khong co khoa that.

- Co API so du: `GET https://api.soniox.com/v1/organization/balance`, tra `available_balance_usd`, `free_balance_usd`, `used_balance_usd`, `balance_exhausted`... Tai lieu: https://docs.soniox.com/api-reference/organization/get_organization_balance.mdx
- Nhung can KHOA TO CHUC (`snx_org_...`, chi admin to chuc tao, gui bang Bearer). Tai lieu xac nhan khoa du an khong goi duoc API to chuc va nguoc lai, loi `permission_denied` (https://docs.soniox.com/console/organization-api.mdx). App nay dung khoa du an cua nguoi dung (BYOK), nen khong doc duoc so du that.
- Khoa du an doc duoc muc DA DUNG: `GET /v1/usage/summary?start_time=&end_time=` (quyen "Usage and limits"). Tai lieu: https://docs.soniox.com/api-reference/other/get_usage_summary.mdx . `end_time` la nua mo `[start_time, end_time)`, gop theo ngay UTC, toi da 366 ngay. Dieu nay giai quyet cau hoi mo trong bao cao backend (nua mo, do rong cua so): cach dev dung (thang UTC `[ngay 1 00:00Z, ngay 1 thang sau 00:00Z)`) khop tai lieu.
- Phuong an da chon: ngan sach chu dat (`quota_budget_set`) tru muc dung thang UTC lay tu `usage/summary`; khi thieu khoa hoac mang loi thi dung `usage_logs` cuc bo; luon gan nhan "uoc tinh". Ly do: khoa to chuc khong nam trong luong BYOK va khong nen bat nguoi dung dan them mot khoa quyen cao hon.
- De xuat cho chu (ngoai pham vi, khong lam): neu muon so du that, them o tuy chon dan khoa to chuc (luu keychain, chi doc), roi dung `/v1/organization/balance`. Can khoa to chuc that de thu.

## Ket qua chay that (macOS, cay `/Volumes/Node/rlt-hoan-thien-1`, HEAD cf4cc7b)

`cargo clippy --workspace --all-targets -- -D warnings`:

```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.98s
exit=0
```
(da chay day du truoc do, hien dong Finished vi cache; khong co thay doi Rust trong commit cf4cc7b.)

`cargo test --workspace`: `exit=0`, 59 dong `test result`, cong 1438 passed, 0 failed, 6 ignored.

`npm run test:unit`:
```
ℹ tests 214
ℹ pass 214
ℹ fail 0
```
`npm run test:i18n`: 12 pass, 0 fail. `npm run test:api`: 7 pass, 0 fail.

`npm run scan:i18n`:
```
Quet 139 tep trong src/ (bo qua locales, i18n)
So chuoi cung tim thay: 0
```

`npm run check:caps` (co 11 lenh moi, gom `quota_get`, `disk_status`, `diag_export_logs`...):
```
OK: 110 lenh goi tu api.ts, 110 nam trong manifest va deu duoc cap quyen
OK: quyen cap nhat chi o capabilities/main.json (cua so main), khong cap updater:* / process:*
... (6 dong OK, exit=0)
```

Playwright, toan bo, `--project=chromium --workers=4`:
```
  204 skipped
  626 passed (1.2m)
exit=0
```
(204 skipped la cac ca danh cho project Windows, khong chay tren chromium; so nay giong lan chay truoc khi sua.)

Chuoi giao dien: `en.json` va `pt-PT.json` cung 1700 khoa, khong lech; 248 khoa moi `h1.*` du ca hai ngon ngu; khong co ky tu em dash trong cac tep da doi (kiem bang grep); khong co chuoi tieng Viet trong UI (scan:i18n 0). Alpha nen chua chu: CSS moi khong them nen trong suot nao (chi `opacity:.55` tren thanh tien do khong co chu).

## Test cu bi vo va cach sua

Lan chay Playwright day du dau tien cho 59 test hong (cu, khong phai test moi). Nguyen nhan, khong phai loi logic:

- 47 test o `ai-cli`, `ask-ai-dan-anh`, `ask-ai-documents`, `ask-ai-nhieu-session`, `ux-u03-u25-ai-gon`, `settings-compat`, `settings-loi-ipc`, `settings`: tab AI gon dua the CLI, prompt, gioi han ngu canh, dong y anh vao muc "Nang cao" dong san, va chi hien the cua mo hinh dang chon. Sua bang hai ham moi trong `test/e2e/fixtures.ts`: `rlt.aiAdv()` (mo Nang cao) va `rlt.aiPick(p)` (chon mo hinh). Khong nho hay xoa khang dinh nao.
- 1 test o `settings-compat` ("Dat lai tab"): sau Dat lai khong con mo hinh mac dinh nen the compat an; test chon lai compat roi kiem gia tri.
- 6 test o `transcript-tuy-chinh`: vien thuoc han muc o thanh duoi lam thanh cao hon va day nhom tuy chinh transcript ra ngoai. Sua o ma nguon (khong sua test): chuyen `QuotaPill` len thanh cong cu phia tren cua man Ghi (`.tr2`, canh nhan "Recording"), thanh duoi tro lai nhu cu.
- Mot loi chuc nang tim ra luc sua: tab AI gon mat o chon mac dinh co CLI va "Khong chon". Da dua o chon day du vao "Nang cao" (cf4cc7b).

## Chua kiem chung

- Hop thoai he dieu hanh `rfd` (3 nut khi thieu cho nang cap) va nhanh Windows `GetDiskFreeSpaceExW` chua build hay chay o day (may macOS); hop thoai macOS chua nhin bang mat.
- API so du to chuc chua thu voi khoa that.
- Nguong dia 500/200/50 MB, dac biet 50 MB, can chu san pham xac nhan.
- Vi tri vien han muc tren thanh cong cu o cua so rat hep (duoi 720 px) chua xem bang mat; test thanh duoi o 720 va 860 xanh.
- Cac muc "Chua lam / chua kiem chung" khac cua phan Rust: xem `hoan-thien-1-backend-bao-cao.md`.

## Viec cua chu

- Dien ten phap nhan, email ho tro, website, dieu khoan vao cac o gach dut (`src/lib/support.ts`).
- Dat gia tri ngan sach han muc Soniox trong Cai dat, tab Su dung (the han muc).
- Cung cap khoa Soniox that neu muon thu dau cuoi; khoa to chuc neu chon them API so du that.
- Reviewer duyet nhanh; chu quyet dinh merge va tag. Nhanh da push, chua merge, chua tag.
