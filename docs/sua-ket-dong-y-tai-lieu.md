# Sửa lỗi kẹt đồng ý gửi tài liệu trong Hỏi AI

Ngày: 2026-12-04. Nhánh: `feat/integration-r1` (chưa merge `main`, chưa tag, chưa phát hành). Lỗi do chủ thử bản Windows `integration-aa28284` lúc 12:54.

## Nguyên nhân thật

Triệu chứng: Hỏi AI dùng Codex CLI (chưa đồng ý gửi tài liệu), tải tài liệu hoặc bấm "Add" trong Saved documents thì báo đỏ "Agree to send the documents to this AI first." và không có hộp hay nút Agree nào.

Chẩn đoán của dev-lead đúng, đã xác nhận bằng test (xem bên dưới), kèm hai chi tiết:

1. `src/ai/AskAiPopup.svelte`: `needDocConsent = ready && cur && docs.length > 0 && !cur.doc_consented`. Hộp đồng ý (`data-testid="doc-consent"`) chỉ hiện khi khay `docs` đã có tài liệu.
2. Rust (`crates/rlt-ai/src/doc_service.rs`, `attach_locked` rồi `require_doc_consent`) từ chối nhập/gắn vào CUỘC CHAT khi nhà cung cấp chưa đồng ý (`doc_consent_required`). Khi popup mở lại một cuộc chat đã có (`convId != null`), `ai_doc_import` và `ai_doc_attach` đều bị từ chối, nên `docs` mãi rỗng và hộp không bao giờ hiện: vòng kẹt. Tài liệu đã được lưu vào thư viện nhưng gắn thất bại.
3. Với cuộc chat chưa có (`convId == null`) lỗi không xảy ra vì Rust không gắn. Vì vậy test cũ qua và lỗi chỉ lộ ở cuộc chat đã tồn tại.

Test Playwright cũ chỉ qua vì mock `ai_doc_import` và `ai_doc_attach` cho gắn mà không kiểm đồng ý (khác Rust thật).

## Cách sửa (chỉ giao diện, Rust không đổi)

`src/ai/AskAiPopup.svelte`:
- Hỏi đồng ý TRƯỚC khi gọi nhập/gắn: menu clip "Upload from this computer...", kéo thả, và nút "Add" trong Saved documents. Tệp (hoặc tài liệu thư viện) bị giữ lại ở trạng thái chờ, chưa gọi `ai_doc_import` / `ai_doc_attach`.
- Hộp đồng ý hiện khi có việc đang chờ (`waitFiles` / `waitLib`) hoặc khay có tài liệu, và nhà cung cấp đang chọn chưa đồng ý. CLI có ô tick rủi ro như cũ; nút Agree khoá đến khi tick.
- Bấm Agree: ghi đồng ý cho ĐÚNG nhà cung cấp đang chọn (ADR-21: theo từng nhà cung cấp, không đồng ý hộ), tải lại cài đặt, rồi tự làm lại việc đang chờ (nhập các tệp hoặc gắn tài liệu thư viện).
- Nút "Add" nằm trong lớp thư viện che kín popup, nên thư viện được đóng để hộp đồng ý lộ ra; sau Agree tài liệu tự vào khay.
- Nút Cancel (khoá `common.cancel` sẵn có) bỏ việc đang chờ, không ghi đồng ý, không gửi gì.
- Phòng thủ: nếu Rust vẫn trả `doc_consent_required` trong lúc giao diện tưởng chưa cần hỏi (cài đặt cũ), tệp đó và các tệp sau được đưa vào hàng chờ thay vì hiện dòng đỏ.
- Hộp được cuộn vào tầm nhìn và đưa tiêu điểm vào (ô tick hoặc nút Agree). Bố cục hộp: cột chữ co được, nút xếp dọc để cửa sổ nhỏ vẫn thấy nút.
- Không thêm chuỗi mới (dùng lại `ai.consent.doc.*`, `ask.consent.ok`, `common.cancel`), nên en và pt-PT không đổi.

`test/e2e/tauri-mock.ts`: `ai_doc_import` (có `conversation_id`) và `ai_doc_attach` từ chối `doc_consent_required` khi nhà cung cấp CỦA CUỘC CHAT chưa đồng ý (tài liệu vẫn được lưu vào thư viện như Rust); thêm seed `aiDocConsent` và hook `__rlt.addLibDoc`.

## Commit

Trên `feat/integration-r1` (sau commit `35cd877` của việc "bỏ nút Ask AI thừa", đã rebase, không đè):
- `4d49523` Hỏi AI: hộp đồng ý gửi tài liệu hiện ngay khi tải lên/Add lần đầu
- `1ed055d` test: ask-ai-doc-consent mở popup bằng nút nổi

Mã nguồn của hai bản build là đúng `1ed055d` (chứa cả hai thay đổi: bỏ nút Ask AI thừa và sửa kẹt đồng ý). Commit chứa báo cáo này chỉ thêm tài liệu.

## Bằng chứng

Tái hiện lỗi: spec mới `test/e2e/ask-ai-doc-consent.spec.ts` với mock đã siết, chạy trên mã CHƯA sửa: 10 thất bại, 2 qua (hai ca Ollama/compat và "đã đồng ý từ trước" vốn không dính lỗi). Ảnh chụp lúc thất bại đúng triệu chứng của chủ: dòng đỏ "Agree to send the documents to this AI first." trong khay, không có hộp Agree. Sau sửa: 12/12 qua.

Các ca của spec mới (en và pt-PT, cửa sổ 1100x760 và 640x480):
- Gemini chưa đồng ý, cuộc chat đã có, tải lên lần đầu: hộp Agree hiện, nằm trọn trong cửa sổ, chưa có lệnh import; bấm Agree thì tài liệu vào khay với `conversation_id = 1`.
- Codex CLI chưa đồng ý: hộp có ô tick, Agree khoá đến khi tick; chỉ `codex_cli` được ghi đồng ý.
- Nút Add trong Saved documents: hộp hiện, Agree thì `ai_doc_attach {conversationId:1, documentId:1}` và tài liệu vào khay.
- Cancel: không import, không ghi đồng ý. Chat mới (chưa có cuộc chat): cũng hỏi trước khi nhập.
- Compat loopback không bị hỏi (không gọi `ai_doc_accept_consent`). Đã đồng ý từ Cài đặt: không hỏi lại.

Ba test cũ trong `ask-ai-documents.spec.ts` đổi theo mock mới (đồng ý trước hoặc bấm hộp đồng ý trước khi tài liệu vào khay).

Lệnh đã chạy trên `1ed055d` (kết quả thật):
- `npx playwright test` (toàn bộ): 397 qua, 204 bỏ qua (số bỏ qua như trước khi sửa), 0 lỗi.
- `npm run test:unit`: 129 qua, 0 lỗi. `npm run test:i18n`: 12 qua. `npm run scan:i18n`: 0 chuỗi cứng. `npm run test:api`: 6 qua. `npm run check:caps`: OK (83 lệnh, đủ quyền).
- `cargo test --workspace --no-fail-fast`: 51 nhóm kết quả đều ok, tổng 1109 test qua, 0 lỗi (dòng "bad: ExitStatus(6) fatal runtime error" trong `panel_real_window` là child cố ý abort, bài test báo `panel_real_window: ok`).
- `cargo clippy --workspace --all-targets -- -D warnings`: sạch.

## Bản build thử (không ký thật, không phát hành, phiên bản hiển thị 3.0.5)

- Mac arm64: `projects/recorder-live-translate/builds/mac/Recorder-Live-Translate-mac-3.0.5-test-integration-1ed055d-arm64.zip`, 9.822.748 byte, SHA-256 `13ef20223fbab8c1a35cfe4e96d26a2edf7489999347b3c316dcc9441850d8a7`. Build: `cargo tauri build --target aarch64-apple-darwin --bundles app --config '{"bundle":{"createUpdaterArtifacts":false}}'`, ký ad-hoc, nén `ditto`. `codesign --verify --deep --strict` đạt trên .app và sau khi giải nén zip; `lipo` = arm64; bundle JS chứa đúng mã sửa. `.sha256` và `HUONG-DAN-MAC-integration-1ed055d.txt` nằm cạnh.
- Windows x64: `projects/recorder-live-translate/builds/windows/Recorder-Live-Translate-win-3.0.5-test-integration-1ed055d-setup.exe`, 8.487.205 byte, SHA-256 `f6ca1875ed94762388e2e050ae1c4cee80cbf08a028529233f25e22a26b513f4` (`shasum -a 256 -c` trên file đã chép: OK; `.sha256` nằm cạnh). Build bằng GitHub Actions `win-test-build` (run 47322209798, thành công) trên nhánh thử `test/win-build-integration-1ed055d`, chỉ thêm commit workflow ghim `ref` về `1ed055d`; đây là bộ cài NSIS không ký, `file` nhận là PE32 Nullsoft installer.
- Hai bản build cũ `integration-35cd877` (chỉ có việc bỏ nút Ask AI thừa) và `integration-aa28284` đã bị thay thế, không dùng nữa. Chỉ thử bản `1ed055d`.

## Bản build nên thử (chứa CẢ HAI thay đổi)

Sau khi tôi build ở `1ed055d`, việc kia (t_f73d02de9268) thêm commit `aa918b1` (bỏ mục Hỏi AI ở thanh bên) lên cùng nhánh. `aa918b1` đã chứa sửa của tôi (`4d49523` là tổ tiên, đã kiểm bằng `git merge-base --is-ancestor`). Bản nên thử vì thế là bản `integration-aa918b1`, không phải `1ed055d`:
- Mac arm64: `builds/mac/Recorder-Live-Translate-mac-3.0.5-test-integration-aa918b1-arm64.zip`, SHA-256 `fde04855943d3b520ea1d7d1d9c5c72b7298f6b2a60527dba6f258b93d7d7dc9` (`shasum -c` trên file: OK). Do việc kia build; tôi không tự build lại và chưa mở bản này.
- Windows x64: do việc kia dựng bằng GitHub Actions, nhánh `test/win-build-integration-aa918b1`, run 47324161644; lúc tôi chốt báo cáo run này còn `in_progress`, nên chưa có file .exe và chưa có SHA-256 để ghi ở đây. Lấy file và SHA-256 trong báo cáo của việc kia hoặc trong `builds/windows` khi run xong.
- Hai bản `1ed055d` ở trên vẫn hợp lệ nhưng thiếu việc bỏ mục thanh bên; giữ làm đối chứng, đừng dùng để thử.

## Điều chưa kiểm

- Chưa chạy bản Mac và Windows trên máy thật; chủ cần thử đúng kịch bản: chọn Codex CLI chưa đồng ý, mở cuộc chat đã có, tải tài liệu lần đầu, thấy hộp Agree, tick, Agree, tài liệu vào khay; làm tiếp với nút Add trong Saved documents.
- Chưa thử với Codex CLI thật (mock thay lớp Tauri). Rust không đổi nên hành vi từ chối `doc_consent_required` dựa vào bài kiểm Rust sẵn có (`crates/rlt-ai/tests/docs_ask.rs`, đã chạy qua).
- Hộp đồng ý ở cửa sổ nhỏ chỉ kiểm trên Chromium giả lập 640x480 (ảnh chụp xem bằng mắt), chưa kiểm WebView2 thật.
- Còn một tình huống biên chưa xử lý (đề xuất, ngoài phạm vi): Rust kiểm đồng ý theo nhà cung cấp CỦA CUỘC CHAT (cố định lúc tạo), còn giao diện kiểm theo nhà cung cấp ĐANG CHỌN ở ô chọn model. Nếu chủ tạo chat bằng nhà cung cấp A (chưa đồng ý), rồi đổi ô chọn sang B (đã đồng ý), việc tải tài liệu vẫn bị Rust từ chối vì A, và giao diện chỉ hiện dòng đỏ (không có hộp để đồng ý A). Cách tránh: bấm "New conversation" sau khi đổi nhà cung cấp. Cách sửa gọn: cho `ai_doc_import`/`ai_doc_attach` nhận nhà cung cấp đang chọn, hoặc tự mở chat mới khi đổi nhà cung cấp; cần quyết định thiết kế nên chưa làm.
