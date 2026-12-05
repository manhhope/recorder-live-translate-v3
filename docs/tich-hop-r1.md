# Tích hợp r1: speaker-core + docs-core-r2

Ngày: 2026-12-04. Nhánh: `feat/integration-r1` (worktree `projects/rlt-integration-r1`). Chưa merge vào `main`, chưa tag, chưa phát hành, nhánh chưa push (chỉ nhánh build Windows được push).

## Nhánh và commit

- Gốc: `feat/speaker-core` tại `beda090` (đã chứa `feat/ask-bubble` B-1/B-2 qua `32a2178`, S-1 ở `073cc5a`).
- Merge `feat/docs-core-r2` (`e5df112`) bằng **merge commit, không squash**: `aa28284`.
- Migration giữ nguyên: speaker = `user_version` 15, docs = 16 (`docs/schema-v3.sql` có các khối 12 đến 16 liên tiếp, bài kiểm số migration trong `rlt-store` đạt).
- Commit sau `aa28284` chỉ là tài liệu (báo cáo này). Mã nguồn của hai bản build là đúng `aa28284`.
- Nhánh phụ build Windows (đã push, chỉ thêm `.github/workflows/win-test-build.yml`): `origin/test/win-build-integration-aa28284`.

## Ba xung đột và cách giải

1. `package.json` (script `test:unit`): hai bên cùng thêm tệp vào cùng một dòng. Giữ dòng của speaker-core (có `src/lib/drive-prefs.test.ts`) và thêm `src/ai/citations.test.ts` của docs-core. Cả hai bộ test chạy (129 test đạt).
2. `src/ai/AskAiPopup.svelte` (hàm `startAsk`): speaker-core/B-2 đổi `session_id` sang biến `active` (phiên đang hiện trong popup, giữ bản nháp khi đổi phiên, dòng `ask.pop.switch.wait`); docs-core thêm `attach_document_ids`. Kết quả: `session_id: active` và `attach_document_ids: docs.map(d => d.document_id)`. Đã rà các chỗ khác trong tệp: phần tài liệu không còn dùng `sessionId` trực tiếp; `SummaryCard` vẫn dùng `active`. Popup có cả `switching` (B-2) lẫn khay tài liệu, chip, hộp đồng ý riêng `doc-consent` (ADR-21).
3. `test/e2e/tauri-mock.ts` (mock `ai_ask`): giữ cơ chế `aiHold`/`aiRelease` (B-2: câu trả lời đang chạy không mất khi đổi mục tiêu) và giữ phần trả lời có trích dẫn `docs_used`, `doc_refs`, `context_doc_truncated` (ADR-21). Kết quả trả về mang thêm `doc_refs` và `context_doc_truncated`.

D-4: `src-tauri/capabilities/ask-ai.json` chỉ có 7 lệnh tài liệu (import, list, list-attached, attach, detach, preview, accept-consent); `delete`, `revoke-consent`, `stats` chỉ ở `main.json`. Lưu ý: ADR-21 vẫn chưa ghi quyết định D-4 (mục R2-1 của review vòng 2); tôi không sửa ADR, chủ cần duyệt D-4.
S-1: còn nguyên. Công tắc "Send speaker names to Drive" (`set.drive.names`, `DriveTab.svelte`) mặc định tắt, test liên quan đạt. Chuỗi mới chỉ có `en` và `pt-PT` (scan:i18n 0 chuỗi cứng, test:i18n đạt).

## Bằng chứng (chạy trên `aa28284`, worktree sạch)

| Lệnh | Kết quả |
|---|---|
| `cargo test --workspace` | exit 0, 1109 passed, 0 failed |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0, không cảnh báo |
| `npm run test:unit` | 129 pass, 0 fail |
| `npm run test:i18n` | 12 pass, 0 fail |
| `npm run scan:i18n` | quét 98 tệp, 0 chuỗi cứng |
| `npm run test:api` | 6 pass, 0 fail |
| `npm run check:caps` | OK: 83 lệnh khớp manifest; ask-ai chỉ 7 quyền tài liệu; cập nhật chỉ ở main |
| `npx playwright test` (chromium + chromium-win) | 381 passed, 0 failed, 204 skipped |

204 skipped là toàn bộ `ux-shots.spec.ts`, công cụ chụp ảnh chỉ chạy khi đặt `UX_SHOTS=1` (thiết kế sẵn). Hai test `known-bugs` hiện dấu ✘ nhưng là `test.fail()` có chủ đích (lỗi đã biết P-02, P-06) và tính là đạt. Playwright ghi đè hai ảnh đối chiếu trong `test/e2e/screenshots`; đã `git checkout` lại, không commit.

## Bản build thử (không ký thật, không phát hành, phiên bản hiển thị 3.0.5)

- Mac arm64: `projects/recorder-live-translate/builds/mac/Recorder-Live-Translate-mac-3.0.5-test-integration-aa28284-arm64.zip`, 9.823.065 byte, SHA-256 `5fa7f0e65fa85a61d673409c905a9c4bb5226dfdea7ab26707e89ee7c84b3aab`. Build: `cargo tauri build --target aarch64-apple-darwin --bundles app --config '{"bundle":{"createUpdaterArtifacts":false}}'`, ký ad-hoc, nén `ditto`. `codesign --verify --deep --strict` đạt cả trên .app và sau khi giải nén zip; `lipo` = arm64.
- Windows x64: `projects/recorder-live-translate/builds/windows/Recorder-Live-Translate-win-3.0.5-test-integration-aa28284-setup.exe`, 8.485.268 byte, SHA-256 `0a9bbdc552b367b3465ba319bc3d9be91b17fb64855837871ed85f5a2d20d5b5`. Build bằng GitHub Actions run 47273694420 (workflow `win-test-build`, giống bản `main-8bc2a77`), checkout đúng `aa282847957c182a8e25d8652fdc2c08b8faa2b8`, NSIS, chưa ký số. Tệp `.sha256` nằm cạnh mỗi bản; SHA đã đối chiếu với tệp thật.

## Cờ tính năng

- `codex-cli`: bật mặc định (Cargo default), không phải đổi gì.
- Hỏi AI (nút nổi, popup) và đính kèm tài liệu: không có cờ, luôn bật. Cần có nhà cung cấp AI đã đăng nhập; lần đính kèm tài liệu đầu tiên hiện hộp đồng ý riêng.
- Nhãn người nói: **tắt mặc định**, tôi KHÔNG đổi mặc định (ADR-20). Muốn thử: Cài đặt > tab Dịch > "Label speakers (Experimental)", bật trước khi bấm ghi (khoá khi đang ghi). Xuất tệp có tuỳ chọn "Include speaker names".
- Tên người nói lên Drive: tắt mặc định (S-1); bật ở Cài đặt > Drive.

## Điều chưa kiểm

- Chưa chạy bản Mac trên máy Mac thật (chỉ đóng gói và kiểm chữ ký); chưa chạy bản Windows trên Windows thật (chưa kiểm cài đặt, mở app, popup WebView2, tài liệu).
- Chưa gửi tài liệu thật tới nhà cung cấp AI thật (Claude, Codex, agy, Gemini...); chưa chạy bộ tài liệu thật T-D12.
- Chưa kiểm nhãn người nói với Soniox thật (không có khoá trên máy dev).
- Playwright chạy với lớp IPC giả (`tauri-mock.ts`), nên chưa chứng minh được chuỗi popup + tài liệu + Rust thật trong cùng một app chạy.
- D-4 (7 lệnh tài liệu cho cửa sổ ask-ai) chưa được chủ duyệt bằng văn bản trong ADR-21; R2-3 (trần heap 1 GiB) và R2-5 (agy chỉ có `--mode plan --sandbox`) của review vòng 2 vẫn còn.
- Bản Mac ký ad-hoc, chưa notarize: lần mở đầu cần `xattr -dr com.apple.quarantine`. Bản Windows chưa ký số: SmartScreen có thể cảnh báo.
- Chưa có reviewer duyệt nhánh tích hợp này; việc quyết định merge vào `main` và phát hành là của chủ.
