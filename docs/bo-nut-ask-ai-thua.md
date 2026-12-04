# Bỏ nút Hỏi AI thừa, chỉ giữ nút nổi

Ngày: 2026-12-04. Nhánh `feat/integration-r1` (worktree `projects/rlt-integration-r1`). Chưa merge vào `main`, chưa tag.

## Commit

- `35cd877` (việc này): bỏ nút, dọn mã chết, sửa và thêm test. Cả hai bản build thử dưới đây build đúng từ commit này.
- Sau `35cd877`, nhánh có thêm `4d49523` và `1ed055d` do một worker khác commit song song (hộp đồng ý gửi tài liệu, ADR-21). Hai commit đó KHÔNG nằm trong hai bản build này.

## Đã bỏ

- Màn Ghi, thanh trên, nút "Ask AI" cạnh "Open subtitles" (`src/screens/Record.svelte`, kèm hàm `askAi` và import `openAskPopup` không còn dùng).
- Màn chi tiết Phiên, thanh trên, nút "Ask AI" cạnh "Export", "Recording summary" (`src/screens/Sessions.svelte`).
- `src/screens/AskAi.svelte` (màn Hỏi AI đầy đủ): không file nào import nó từ khi Hỏi AI thành popup (ADR-19), nên là mã chết. Bỏ luôn trạng thái `app.askSession` chỉ nó dùng.
- Chuỗi mồ côi do đó: 5 khóa `ask.screen.*` ở `en.json` và `pt-PT.json`.

Không khóa nào khác thành mồ côi: `nav.askai` vẫn dùng ở thanh bên, `ses.summarize` vẫn dùng.

## Giữ lại (cần chủ duyệt)

| Đường mở Hỏi AI | Vì sao giữ |
|---|---|
| Nút nổi (icon) góc dưới phải | Đường duy nhất chủ muốn giữ |
| Mục "Ask AI" ở thanh bên trái (kèm phím tắt, bật/tắt popup) | Không chắc ý chủ, nên không xóa. Chủ chỉ nêu thanh trên và mục Session. Mục này còn là đường duy nhất khi chủ tắt nút nổi ở Cài đặt > Chung (`set.gen.askfab`). Nhiều test dùng nó. |
| Phím tắt toàn cục `Ctrl/Cmd+Shift+A` và deeplink `rlt://ask-ai` (sự kiện `shell://deeplink`) | Không phải nút trên giao diện, là lối vào bàn phím |
| Nút "Recording summary" ở chi tiết Phiên | Hành động khác: mở khung Hỏi AI nhúng sẵn ở chế độ tóm tắt cho phiên đang xem, không phải nút Ask AI trần |
| Menu chuột phải "Ask AI about this excerpt" (`sel.askthis`) | Hành động ngữ cảnh theo đoạn bôi chọn |

**Câu hỏi cho chủ:** có bỏ luôn mục Ask AI ở thanh bên không? Nếu bỏ thì nên bỏ cả cách tắt nút nổi ở Cài đặt, nếu không người dùng tắt nút nổi sẽ mất đường mở bằng chuột.

## Test

- Mới: `test/e2e/ask-ai-chi-nut-noi.spec.ts` (en và pt-PT): vùng nội dung chính không có nút tên "Ask AI" ở màn Ghi (nghỉ và đang ghi), danh sách Phiên và chi tiết Phiên; nút nổi vẫn mở popup, và ở chi tiết Phiên popup hỏi đúng phiên đang xem (`s-weekly`).
- Sửa: `ask-ai.spec.ts`, `ai-cli.spec.ts`, `ask-ai-documents.spec.ts`, `ask-ai-copy.spec.ts`, `ask-bubble.spec.ts` chuyển từ nút thanh trên sang nút nổi; `ai-summary.spec.ts` khẳng định thanh trên không còn nút Ask AI.
- Ảnh tham chiếu `test/e2e/screenshots/ghi-cho.png`, `ghi-dang-ghi.png`, `phien-chi-tiet.png` đổi theo giao diện mới (thanh trên mất một nút).

## Bằng chứng (chạy trên `35cd877`, riêng Playwright chạy lại ở tip `1ed055d`)

- `cargo test --workspace`: exit 0, mọi nhóm "ok" (109, 12, 3, 49, 222, 4, 12, 11 test đạt, 0 lỗi).
- `cargo clippy --workspace --all-targets -- -D warnings`: exit 0.
- `npm run test:i18n`, `scan:i18n`, `test:unit`, `test:api`, `check:caps`: đều exit 0 (`check:caps`: 83 lệnh khớp manifest).
- Playwright toàn bộ: ở `35cd877` 385 đạt, 204 skipped (bỏ qua theo cấu hình có sẵn), 0 lỗi; ở tip `1ed055d` 397 đạt, 204 skipped, 0 lỗi.

## Bản build thử (không ký thật, không phát hành, phiên bản hiển thị 3.0.5)

- Mac arm64: `projects/recorder-live-translate/builds/mac/Recorder-Live-Translate-mac-3.0.5-test-integration-35cd877-arm64.zip`, 9.823.202 byte, SHA-256 `61d5d6852ba17fd4194e8dbfbadbcaff7667e1d7aa0c6de766ed789af088da06`. Build `cargo tauri build --target aarch64-apple-darwin --bundles app --config '{"bundle":{"createUpdaterArtifacts":false}}'`, rồi ký lại ad-hoc (`codesign --force --deep --sign - --identifier com.mmola.recorderlivetranslate` kèm Entitlements.plist) vì chữ ký linker mặc định không qua `--verify --strict`. `codesign --verify --deep --strict` đạt trên .app và trên bản giải nén từ zip; `lipo` = arm64; `shasum -c` khớp. Hướng dẫn mở: `HUONG-DAN-MAC-integration-35cd877.txt` cùng thư mục.
- Windows x64: `projects/recorder-live-translate/builds/windows/Recorder-Live-Translate-win-3.0.5-test-integration-35cd877-setup.exe`, 8.480.843 byte, SHA-256 `9d67dd7011986bd4a0a421605b7a8490caf45ee8ba05c19ff20a296c9a398235`. Build bằng GitHub Actions run 47320768616 (workflow `win-test-build`, thành công), checkout đúng `35cd877ab53c3a4cbfd6aef9333c7713c696338a`, NSIS, chưa ký số. `.sha256` nằm cạnh, `shasum -c` khớp với tệp đã tải về.

## Chưa kiểm

- Chưa mở bản Mac hay Windows bằng mắt: thanh trên, màn Phiên và nút nổi chỉ được kiểm bằng Playwright với lớp Tauri giả.
- Chưa chạy bản Windows trên Windows thật.
- Nhánh phụ build Windows `test/win-build-integration-35cd877` đã push lên origin (chỉ thêm workflow, không phát hành). Nhánh `feat/integration-r1` vẫn chưa push.

## Cập nhật lần 2 (2026-12-04): bỏ nốt mục "Ask AI" ở thanh bên

Chủ chốt: chỉ giữ nút nổi, nên mục này cũng bỏ.

- Commit `aa918b1` (nhánh `feat/integration-r1`, chưa merge, chưa tag). Tip nhánh lúc build đã gồm cả `4d49523` và `1ed055d` (hộp đồng ý gửi tài liệu, ADR-21) của worker khác, nên hai bản build lần 2 có luôn phần đó.
- Đã bỏ: mục "Ask AI" ở thanh bên trái (`src/App.svelte`: phần tử, nhãn phím tắt `askKbd`, import `displayAccel`), hàm `toggleAskPopup` (không còn ai gọi), selector `[data-ask-trigger]` trong `AskBubble.svelte`, khóa `nav.askai` ở en và pt-PT (mồ côi). Sửa gợi ý `set.gen.askfab.hint` ở en và pt-PT cho đúng thực tế (tắt nút nổi thì chỉ còn phím tắt).
- Test: `ask-ai-chi-nut-noi.spec.ts` thêm khẳng định thanh bên không có mục Ask AI (en và pt-PT); `ask-ai.spec.ts` đổi test thanh bên thành "chỉ nút nổi mở/đóng popup"; `windows.spec.ts` đổi sang kiểm Ctrl+1, Ctrl+2; các test khác bấm nút nổi thay vì mục thanh bên; test tắt nút nổi mở popup bằng deeplink `ask_ai`. 20 ảnh tham chiếu giao diện đổi theo (thanh bên mất một mục).
- Đường mở Hỏi AI còn lại: nút nổi góc dưới phải; phím tắt toàn cục `Ctrl/Cmd+Shift+A` và deeplink `rlt://ask-ai` (không phải nút giao diện); nút "Recording summary" ở chi tiết Phiên (mở Hỏi AI nhúng ở chế độ tóm tắt cho phiên đang xem); menu chuột phải "Ask AI about this excerpt" (theo đoạn bôi chọn).
- **Cần chủ quyết:** công tắc Cài đặt > Chung "nút nổi" (`set.gen.askfab`) vẫn còn. Tắt nó thì chỉ mở được bằng phím tắt. Tôi không xóa vì chủ không nêu; nếu muốn bỏ luôn công tắc thì nói, đó là một thay đổi nhỏ riêng.

### Bằng chứng lần 2 (trên `aa918b1`, mọi lệnh exit 0)

- `npm run test:i18n` 12 đạt, `scan:i18n` 0 chuỗi cứng, `test:unit` 129 đạt, `test:api` 6 đạt, `check:caps` 83 lệnh khớp manifest.
- `npx playwright test`: 397 đạt, 204 skipped, 0 lỗi.
- `cargo test --workspace`: exit 0; `cargo clippy --workspace --all-targets -- -D warnings`: exit 0 (Rust không đổi so với `35cd877`).

### Bản build thử lần 2 (từ `aa918b1`, không ký thật, phiên bản hiển thị 3.0.5)

- Mac arm64: `projects/recorder-live-translate/builds/mac/Recorder-Live-Translate-mac-3.0.5-test-integration-aa918b1-arm64.zip`, 9.823.280 byte, SHA-256 `fde04855943d3b520ea1d7d1d9c5c72b7298f6b2a60527dba6f258b93d7d7dc9`. Ký lại ad-hoc như lần 1; `codesign --verify --deep --strict` đạt trên .app và trên bản giải nén từ zip; `lipo` = arm64; `shasum -c` khớp. Hướng dẫn: `HUONG-DAN-MAC-integration-aa918b1.txt`.
- Windows x64: `projects/recorder-live-translate/builds/windows/Recorder-Live-Translate-win-3.0.5-test-integration-aa918b1-setup.exe`, 8.486.376 byte, SHA-256 `430ef35956381d0045aeab7aad38529b216b8b5e4be315d5a8349338a4cfc02c`. Build bằng GitHub Actions run 47324161644 (`win-test-build`, thành công), checkout đúng `aa918b1cd7510d51488511a0c68bbcd5efdd491c`, NSIS, chưa ký số; `.sha256` cạnh file, `shasum -c` khớp. Nhánh phụ `test/win-build-integration-aa918b1` đã push lên origin (chỉ thêm workflow, không phát hành).
- Chưa mở bằng mắt, chưa chạy trên Windows thật.
