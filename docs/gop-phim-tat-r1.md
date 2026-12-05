# Gộp sửa phím tắt vào feat/integration-r1

Nhánh `feat/integration-r1`. Chưa qua reviewer, chưa merge `main` (HEAD `main` giữ nguyên `b87381b`), không tag, không phát hành.

## Điều kiện trước khi merge

Các thẻ popup gọn (t_06559503f862, commit `da8555e`) và tên tác giả (t_8ccf53a949f9, t_e96288b5ed77, commit `77b96b6`, `a1d8bdb`) đã nằm sẵn trên nhánh trước khi merge. Merge chạy sau đó.

## Đã làm

1. **Merge commit (không squash):** `743b007` gộp `fix/shortcuts-r1` (tip `db14050`, chứa `eecf494` sửa tab Phím tắt trống và 2 commit tài liệu điều tra). Không xung đột, không còn dấu `<<<<<<<` (grep trong src, test, docs: 0).
2. **Bỏ nhãn phím không có trình xử lý** (commit `c730122`): `⌘1`, `⌘2`, `⌘,` ở thanh bên (`src/App.svelte`) và `⌘N` ở màn Sessions (`src/screens/Sessions.svelte`); bỏ import `platformize` không còn dùng ở hai tệp đó. Test `test/e2e/windows.spec.ts` trước đây khẳng định nhãn `Ctrl+1/Ctrl+2`; đổi thành khẳng định thanh bên không còn thẻ `kbd`. Ảnh đối chiếu e2e cập nhật ở `acd56ee` vì thanh bên đổi.
3. **Khoá i18n:** không có khoá nào chỉ dùng cho các nhãn này. Nhãn là chuỗi viết thẳng trong mã (`platformize("⌘1")`), không đi qua i18n, nên không xoá khoá nào (en và pt-PT giữ nguyên). `scan:i18n` và `test:i18n` đạt.
4. **Không thêm tính năng phím tắt mới:** không `record_toggle`, không toast `shell://notice`, không trình xử lý phím.

Ngoài phạm vi, để nguyên (đề xuất cho chủ): màn Ghi vẫn in `⌘N` (nút Phiên mới) và `⌘.` (Bắt đầu/Dừng) cũng không có trình xử lý (`src/screens/Record.svelte:155,157,163`). Việc giao chỉ nêu thanh bên và Sessions nên chưa đụng.

## Kiểm chứng (đầu ra thật, trên cây `c730122`; ảnh e2e commit `acd56ee` không đổi mã)

### npm run scan:i18n
```
> recorder-live-translate-v3@3.0.5 scan:i18n
> node scripts/scan-hardcoded.mjs src

Quet 102 tep trong src/ (bo qua locales, i18n)
So chuoi cung tim thay: 0
EXIT=0
```
Kết quả: ĐẠT

### npm run test:i18n
```
✔ dinh dang ngay khac nhau dung theo locale (2.983292ms)
✔ dinh dang so va tien khac nhau dung theo locale (0.392833ms)
✔ script quet chuoi cung bat duoc chuoi cung va cho qua ma dung i18n (165.104209ms)
ℹ tests 12
ℹ suites 0
ℹ pass 12
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 327.631459
EXIT=0
```
Kết quả: ĐẠT (12 pass, 0 fail)

### npx playwright test --project=chromium
```
  204 skipped
  436 passed (53.8s)
EXIT=0
```
Kết quả: ĐẠT (436 passed, 0 failed; 204 bỏ qua do `ux-shots.spec.ts` chỉ chạy khi đặt `UX_SHOTS=1`)

### npx playwright test --project=chromium-win
```
[1/4] [chromium-win] › test/e2e/windows.spec.ts:14:3 › Windows › khong chuoi nao tren man Ghi con ⌘ hay macOS
[2/4] [chromium-win] › test/e2e/windows.spec.ts:7:3 › Windows › thanh ben khong in nhan phim (khong co trinh xu ly), khong con ky hieu Mac
[3/4] [chromium-win] › test/e2e/windows.spec.ts:34:3 › Windows: cap nhat (US-33) › chu ky sai: khong cai
[4/4] [chromium-win] › test/e2e/windows.spec.ts:22:3 › Windows: cap nhat (US-33) › ban moi tai va cai duoc, khong co loi nhac TCC/Keychain cua macOS
  4 passed (2.7s)
EXIT=0
```
Kết quả: ĐẠT (4 passed, gồm test thanh bên mới)

### npm run check:caps
```
> recorder-live-translate-v3@3.0.5 check:caps
> node scripts/check-capabilities.mjs

OK: 85 lenh goi tu api.ts, 85 nam trong manifest va deu duoc cap quyen
OK: quyen cap nhat chi o capabilities/main.json (cua so main), khong cap updater:* / process:*
OK: ask-ai chi co 7 quyen tai lieu can cho upload/xem/gan, khong co quyen thong ke/xoa/thu hoi
EXIT=0
```
Kết quả: ĐẠT

### cargo test -p rlt-app shell::
```
test shell::i18n::tests::locales_differ_and_fallback_works ... ok
test shell::i18n::tests::every_rust_key_exists_in_both_locales ... ok
test result: ok. 55 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 0.01s
     Running tests/docs_helper.rs (target/debug/build/rlt-app/2185a063c29657b9/out/docs_helper-2185a063c29657b9)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.00s
EXIT=0
```
Kết quả: ĐẠT (55 passed, 0 failed trong nhóm `shell::`; Rust không đổi trong lượt này)

## Bản build thử (CHƯA qua reviewer, không ký thật, không phát hành, hiển thị 3.0.5)

Build từ `acd56ee` (merge `743b007` + `c730122` + ảnh e2e). Tên tệp mang sha7 `acd56ee`.

| Nền tảng | Tệp | Byte | SHA-256 |
|---|---|---|---|
| Mac arm64 | `projects/recorder-live-translate/builds/mac/Recorder-Live-Translate-mac-3.0.5-test-integration-acd56ee-arm64.zip` | 9.842.721 | `d3da2634abc9da5c54e2f585154f1e04087252df1ed0dc34b92c633b87eaeccf` |
| Windows x64 | `projects/recorder-live-translate/builds/windows/Recorder-Live-Translate-win-3.0.5-test-integration-acd56ee-setup.exe` | 8.489.363 | `3f92e477fa080d77a47a2e8b659fac59e5e195db7a2c10b4a72130bed516f894` |

- Mac: `shasum -a 256 -c` OK; ký ad-hoc, `codesign --verify --deep --strict` đạt trước và sau khi giải nén; `lipo` = arm64. Lệnh: `APPLE_SIGNING_IDENTITY=- cargo tauri build --target aarch64-apple-darwin --bundles app --config '{"bundle":{"createUpdaterArtifacts":false}}'` rồi `ditto -c -k --keepParent`.
- Windows: `shasum -a 256 -c` OK; PE32 Nullsoft installer, không ký. Build bằng GitHub Actions `win-test-build` (run 47473379056, thành công) trên nhánh thử `test/win-build-integration-acd56ee`, ghim `ref` về `acd56ee717355bd30c19b63f1a05e8e7bba96409`. Nhánh thử đã đẩy lên origin, không tag, không Release.
- Mỗi tệp có `.sha256` cạnh nó.
- Bản này CÓ: tab Phím tắt hiện đủ 6 hàng (sửa `eecf494`), popup Hỏi AI gọn (`da8555e`), tên tác giả ở Giới thiệu và Cấp quyền, gộp dòng theo người nói, mọi thay đổi khác trên nhánh tích hợp; thanh bên và màn Sessions không còn nhãn phím.
- Bản này KHÔNG CÓ: phím `record_toggle` làm việc thật (phím vẫn đăng ký nhưng bấm không làm gì), thông báo toast khi phím lỗi, phím trong cửa sổ như `⌘1`/`⌘2`/`⌘,`/`⌘N` (không có trình xử lý, chỉ bỏ nhãn).

## Chưa kiểm chứng / còn lại cho chủ

- Chưa qua reviewer; chưa chạy bản Mac và Windows trên máy thật.
- Chủ tự thử: tab Phím tắt có 6 hàng, nhãn thanh bên và Sessions đã mất (Mac arm64 và Windows x64).
- Phát hành, gắn tag, merge `main`: chủ quyết sau.
