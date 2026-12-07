# Báo cáo: bộ chọn ngôn ngữ giao diện bằng cờ (en, vi, pt-PT)

Nhánh `feat/chon-ngon-ngu-co` (từ `main` 2cc5955). Spec: `projects/recorder-live-translate/docs/spec-chon-ngon-ngu-co.md` trong brain Javis. Chưa merge, chưa tag, không sửa VERSION.

## Kết quả

Giao diện có đúng 3 ngôn ngữ: English, Tiếng Việt, Português (Portugal). Chọn bằng cờ SVG (Anh, Việt Nam, Bồ Đào Nha), không chữ hiển thị, không emoji cờ. Tên gốc của ngôn ngữ nằm ở `aria-label` và tooltip. Quyết định cũ "giao diện không có tiếng Việt" đã bị thay thế.

Bộ chọn có ở ba chỗ: thanh công cụ bên trái (`App.svelte`), Cài đặt > Chung (`GeneralTab.svelte`) và hộp thoại chạy lần đầu (`FirstRun.svelte`).

### Ảnh chụp để chủ duyệt bằng mắt

Nền sáng, trong Cài đặt, bộ chọn đóng và mở:

![Nền sáng, đóng](chon-ngon-ngu-co-img/chon-ngon-ngu-cai-dat-dong-light.png)
![Nền sáng, mở](chon-ngon-ngu-co-img/chon-ngon-ngu-cai-dat-mo-light.png)

Nền tối:

![Nền tối, đóng](chon-ngon-ngu-co-img/chon-ngon-ngu-cai-dat-dong-dark.png)
![Nền tối, mở](chon-ngon-ngu-co-img/chon-ngon-ngu-cai-dat-mo-dark.png)

Thanh công cụ bên trái, danh sách mở lên trên (sáng, tối):

![Thanh trái sáng](chon-ngon-ngu-co-img/chon-ngon-ngu-thanh-trai-mo-light.png)
![Thanh trái tối](chon-ngon-ngu-co-img/chon-ngon-ngu-thanh-trai-mo-dark.png)

Ảnh sinh bằng `RLT_SHOT_DIR=<thư mục> npx playwright test test/e2e/chon-ngon-ngu-co.spec.ts -g "chup anh"` (chạy trên Chromium macOS, không phải WebView2 trên Windows).

## Hành vi

- **Lần đầu mở:** theo ngôn ngữ hệ điều hành nếu là en, vi hoặc pt (`pt-*` về pt-PT); ngôn ngữ khác về English. Người đã chọn trước đó (khoá `rlt.ui.locale`) giữ nguyên lựa chọn. Giá trị lưu hỏng (ngoài 3 ngôn ngữ) bị bỏ qua và quay lại theo hệ điều hành. E2E kiểm 9 tổ hợp ngôn ngữ hệ điều hành và 3 trường hợp giữ lựa chọn.
- **Rust:** `shell_set_locale` (menu, tray) nhận `vi`; migration 25 cho phép `settings.ui_language = 'vi'` (`user_version` lên 25, `docs/schema-v3.sql`).
- **Kích thước (theo spec):** nút 28 px cao, rộng từ 36 px, cờ 20x15; trong danh sách cờ 24x18, ô bấm từ 32x32, cách nhau từ 4 px. Viền cờ 1 px là phần tử riêng (đen 45% trên nền sáng, trắng 45% trên nền tối, `CanvasText` khi forced-colors). Mục đang chọn có vòng 2 px và huy hiệu dấu tích 12 px.
- **Truy cập:** `listbox` + `option` + `aria-selected`, cờ `aria-hidden`, mỗi option có `lang` và `aria-label` bằng tên gốc. Tab, Enter, Space, mũi tên, Home, End đều dùng được; Esc đóng danh sách và trả focus về nút (đi qua `pushLayer`, nên mở trong hộp thoại lần đầu thì Esc chỉ đóng danh sách).
- **Cờ:** ba tệp SVG nguyên văn từ `flag-icons` 7.6.0 (MIT), nạp như ảnh tệp (không nhúng vào trang nên không trùng `id` nội bộ khi hai bộ chọn cùng hiện), phù hợp CSP `img-src 'self' data:`. Giấy phép ở `third-party/flag-icons-LICENSE.txt` và đã ghi vào `NOTICE` (mục BUNDLED ASSETS), `scripts/gen-notice.mjs` sinh lại được.

## Điểm lệch so với spec và lưu ý

1. Huy hiệu dấu tích dùng `--rlt-fill` / `--rlt-onfill` thay vì màu nhấn (accent) để dấu tích trắng đủ tương phản trên nền tối.
2. **Người dùng cũ chưa từng lưu ngôn ngữ** (không có `rlt.ui.locale`) trước đây mặc định pt-PT; nay theo ngôn ngữ hệ điều hành hoặc English. Người đã lưu thì không đổi.
3. Tooltip của bộ chọn ở mép phải dùng `tipr` (căn phải): ban đầu tooltip căn trái làm tab Chung tràn ngang (`responsive.spec.ts`), đã sửa và thêm `vi` vào bộ kiểm tràn ngang.
4. Các khoá cũ `ui.lang.to.*`, `fr.lang*` đã bỏ; thêm `ui.lang.btn`, `ui.lang.list`, `set.gen.lang.vi`. Ba tệp `en.json`, `vi.json`, `pt-PT.json` đều 2091 khoá, giống hệt nhau.

## Kiểm thử (kết quả thật)

Chạy trên macOS, worktree `/Volumes/Node/rlt-chon-ngon-ngu-co`. Log gốc: `/tmp/rlt-logs/*.log` (không nằm trong repo).

| Lệnh | Kết quả |
|---|---|
| `cargo test --workspace` | exit 0; tổng cộng 1841 test đạt, 0 lỗi, 6 bị bỏ qua (`#[ignore]` sẵn có), trong đó bộ lớn nhất 356 đạt, 1 ignored |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, không cảnh báo |
| `npm run test:i18n` | 20 đạt, 0 lỗi |
| `npm run test:api` | 7 đạt, 0 lỗi |
| `npm run test:unit` | 285 đạt, 0 lỗi (gồm `lang-picker.test.ts` mới) |
| `npm run test:release` | 11 đạt, 0 lỗi |
| `npm run check:caps` | `OK: 171 lenh goi tu api.ts, 171 nam trong manifest va deu duoc cap quyen` (không thêm lệnh Tauri mới nên `tauri-mock.ts` chỉ đổi kiểu seed) |
| `npm run scan:i18n` | `Quet 170 tep trong src/ ... So chuoi cung tim thay: 0` |
| `npx playwright test` (cả hai project `chromium` và `chromium-win`) | exit 0; **843 đạt, 0 lỗi, 205 bỏ qua** |

205 test bỏ qua gồm 204 test công cụ chụp ảnh `ux-shots.spec.ts` (chỉ chạy khi đặt `UX_SHOTS=1`) và 1 test chụp ảnh của bộ chọn (chỉ chạy khi đặt `RLT_SHOT_DIR`; đã chạy riêng để sinh ảnh ở trên và đạt).

Lần chạy Playwright đầu tiên có 6 lỗi tràn ngang ở tab Chung (mục 3 phía trên). Đã sửa, chạy lại toàn bộ như bảng.

Test mới và sửa:
- `test/e2e/chon-ngon-ngu-co.spec.ts` (mới): 3 cờ là ảnh gb/vn/pt, không chữ và không emoji cờ, kích thước, `aria-*`, tooltip, bàn phím đầy đủ, chuột, nền sáng/tối, viền cờ, hai bộ chọn cùng hiện, axe (đóng/mở, sáng/tối), lần đầu theo hệ điều hành, giữ lựa chọn cũ.
- `i18n.spec.ts`, `hoan-thien-1-first-run.spec.ts`, `ux-u04-...`, `ux-2-...` viết lại cho bộ chọn mới; thêm test Esc trong hộp thoại lần đầu.
- `src/i18n/i18n.test.ts`: thêm bộ kiểm khoá giả cho vi (thiếu khoá vi rơi về English kèm cảnh báo riêng), kiểm placeholder giống nhau ở cả ba bản, và chuỗi không được trùng nguyên văn bản gốc trừ danh sách miễn trừ (tên gốc các ngôn ngữ, thuật ngữ riêng).
- `test/e2e/tauri-mock.ts` / `fixtures.ts`: seed `locale` nhận `vi`, thêm `noLocaleSeed` và `osLang`, helper `rlt.pickLang`.

## Phần để chủ làm (không tự làm được)

1. **Duyệt bản dịch tiếng Việt.** `src/locales/vi.json` do AI dịch, **chưa có người đọc lại**. Tệp `docs/chon-ngon-ngu-co-vi-doc-lai.md` là bảng đối chiếu en | vi cho cả 2091 khoá để đọc nhanh. Danh sách khoá dịch viên báo "chưa chắc" không được lưu thành tệp trong phiên này, nên chưa có danh sách ưu tiên; nên đọc trước các màn Ghi, Cài đặt, hộp thoại lần đầu và các câu lỗi.
2. **Xem ảnh cờ** ở trên (cờ nền sáng/tối, vòng chọn, dấu tích) và quyết định có chấp nhận.
3. **Quyết định merge** vào `main` (chưa merge; VERSION và changelog để bước phát hành).
4. **Chạy bản exe thật trên Windows (WebView2).** Test ở đây chỉ chạy Chromium trên macOS, kể cả project `chromium-win` (giả User-Agent Windows). Cần xem cờ hiển thị đúng, cỡ chữ tiếng Việt có dấu và tooltip trên máy Windows thật.

## Ngoài phạm vi (việc tiếp theo, chưa làm)

- Biên bản, tóm tắt và xuất tệp bằng AI vẫn chỉ có en và pt-PT (`contentLocale`): giao diện vi rơi về en cho nội dung đó; tên mặc định của chip hành động với vi là tiếng Anh.
- Các trang hướng dẫn (HTML).
- "Có gì mới" ở vi rơi về en (bộ kiểm của nó cấm tiếng Việt).
- Trình cài NSIS bằng tiếng Việt.
- Cờ trong danh sách ngôn ngữ nguồn/đích (`lib/langs.ts` còn dùng emoji).
- Ràng buộc `minutes.lang` vẫn là `('en','pt-PT')`.
- Dấu "BỊ THAY THẾ" ở các tài liệu cũ (AC-CL-23).
