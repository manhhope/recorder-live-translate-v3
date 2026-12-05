# Báo cáo: tài liệu AI trong Hỏi AI (ADR-21, T-D6, T-D8 đến T-D11)

Nhánh `feat/docs-core`. Chưa merge vào `main`, chưa push. Bỏ qua T-D12 theo yêu cầu.

## 1. Đã làm

- **T-D6**: migration 15, lớp lưu trữ tài liệu, các lệnh `ai_doc_*`.
  - Bảng `ai_documents`, `ai_conversation_documents` (tối đa 5 tài liệu mỗi cuộc chat), `ai_message_documents`.
  - Cột `ai_messages.context_doc_truncated`, các cột đồng ý tài liệu trên `ai_provider_settings`, khoá `settings.ai_doc_context_max_chars` (mặc định 40000, khoảng 5000 đến 200000).
  - File `.md` nằm ở `{app_data_dir}/documents/{id:08}.md`, ghi nguyên tử (ghi file tạm rồi đổi tên). Tệp gốc không được giữ. Tệp mồ côi được quét khi khởi động. Tên đường dẫn luôn lấy từ `app_data_dir()`.
  - `content_sha256` là UNIQUE: nhập lại cùng nội dung thì dùng lại (`reused: true`), không tạo thêm tệp.
  - `ai_doc_import` nhận THÂN NHỊ PHÂN thô (không JSON, không base64), tên tệp qua header `x-file-name` (percent-encoded), cuộc chat qua `x-conversation-id`.
- **T-D8**: `build_doc_context`, `system_prompt`, `AskParams.attach_document_ids`, `AskOutcome.doc_refs` và `context_doc_truncated`, `Message.context_doc_truncated`, `ai_message_documents`, các mã lỗi `doc_*`, Ollama `num_ctx` kèm ngân sách 8000 ký tự, `retry` cũng dựng lại tài liệu.
- **T-D9**: đồng ý theo từng nhà cung cấp, tách riêng khỏi đồng ý gửi bản ghi. Có lệnh chấp nhận, thu hồi, thống kê. Capabilities và permission cho cả `main` và `ask-ai`. Test `no_command_returns_the_key` được mở rộng cho các lệnh mới và vẫn qua.
- **T-D10**: `src/ai/api.ts` có kiểu, hàm bọc và `ERR_KEY` cho 9 mã `doc_*`. Chuỗi giao diện chỉ ở `en` và `pt-PT` (66 khoá mới).
- **T-D11**: giao diện theo mockup `popup-ask-ai-documents.html`.
  - Nút kẹp giấy kèm menu (tải lên, đã lưu).
  - Khay tài liệu (`DocTray`), thư viện đã lưu (`DocLibrary`, xoá có xác nhận), xem trước (`DocPreview`).
  - Hộp đồng ý riêng theo nhà cung cấp: hiện đúng tên nhà cung cấp, CLI bắt tick ô rủi ro.
  - Dòng thông báo "tài liệu gửi cho {nhà cung cấp}".
  - Chip trích dẫn `[D1 p.3]`, `[D2 slide 5]`, `[D3 §Tiêu đề]` chỉ sinh từ `doc_refs` do backend trả. Nhãn không có thật (ví dụ `[D9 p.1]`) vẫn là chữ thường.
  - Khối "đã dùng" (số tài liệu, đoạn bị cắt, ghi chú cắt bớt).
  - Thẻ cài đặt Tài liệu AI: giới hạn ký tự, thống kê dung lượng, trạng thái đồng ý từng nhà cung cấp, nút Thu hồi.
  - Kéo thả tệp vào popup. Cửa sổ chính đặt `dragDropEnabled: false` vì mặc định Tauri nuốt sự kiện kéo thả HTML5.

## 2. Tệp chính

43 tệp, +2390 / -69 dòng (so với `ba707a2^`, xem `git diff --stat 0df18f0~1 HEAD`).

- Rust: `crates/rlt-store/src/documents.rs`, `crates/rlt-ai/src/{doc_service,docs,service,settings,history,error}.rs`, `src-tauri/src/ai/{docs,mod}.rs`, `src-tauri/src/main.rs`, `src-tauri/build.rs`, `capabilities/{main,ask-ai}.json`, 10 tệp permission tự sinh.
- Frontend: `src/ai/{api.ts,citations.ts,doc-ui.ts,DocTray,DocLibrary,DocPreview,AskAiPopup,AiSettingsTab}`, `src/lib/icons.ts`, `src/locales/{en,pt-PT}.json`, `src-tauri/tauri.conf.json`.
- Test: `crates/rlt-ai/tests/docs_ask.rs`, `crates/rlt-store/tests/documents.rs`, `src/ai/{api,citations}.test.ts`, `test/e2e/ask-ai-documents.spec.ts`, `test/e2e/tauri-mock.ts`.

Commit: `0df18f0`, `914bf77`, `fb3ec95`, `be93644`.

## 3. Bằng chứng (kết quả thật)

| Lệnh | Kết quả |
|---|---|
| `cargo test --workspace --no-fail-fast` | exit 0; 47 nhóm kết quả, tổng 1028 passed, 0 failed |
| `cargo clippy --workspace --all-targets -- -D warnings` | `Finished dev profile` không cảnh báo |
| `npm run test:unit` | `tests 120, pass 120, fail 0` |
| `npm run test:i18n` | `tests 12, pass 12, fail 0` |
| `npm run check:caps` | `OK: 81 lenh goi tu api.ts, 81 nam trong manifest va deu duoc cap quyen` |
| `npx playwright test` (cả bộ) | 363 passed, 204 skipped (các dự án khác), 1 failed (xem mục 5) |
| `npx playwright test test/e2e/ask-ai-documents.spec.ts` | 6 passed |

Ghi chú:
- Test `ai::tests::no_command_returns_the_key` qua. Trong `docs_ask.rs` có thêm kiểm tra JSON trả về không chứa `md_path`, `documents/` hay đường dẫn thư mục dữ liệu.
- Dòng `bad: ExitStatus(... 6) ... aborting` trong đầu ra cargo là của test `panel_real_window` cố tình chạy tiến trình con lỗi để kiểm; test đó báo `panel_real_window: ok`.
- Playwright cho 3 định dạng dùng ba tệp mẫu thật `en_text.pdf`, `vi_deck.pptx`, `vi_report.docx` (đặt trong `crates/rlt-docs/tests/fixtures`). Test kiểm: 3 dòng trong khay; byte đầu của tệp gửi qua IPC là `%PDF` và `PK`; hộp đồng ý hiện tên Google Gemini, đổi sang OpenAI thì hiện tên OpenAI và không còn tên Gemini; khi chưa đồng ý thì các chip bị khoá; hỏi xong thấy đúng 3 chip trích dẫn (`D1 p.1`, `D2 slide 2`, `D3 §Intro`); bong bóng không có thẻ `<a>` hay `<img>`; bấm chip mở xem trước đúng tài liệu và đúng neo `s:2`.
- Kiểm tra `.md` nằm trong thư mục dữ liệu, không giữ tệp gốc: test Rust `nhap_pdf_docx_pptx_that_luu_md_trong_thu_muc_du_lieu_va_khong_giu_tep_goc` (`docs_ask.rs`) nhập 3 tệp thật, duyệt toàn bộ thư mục dữ liệu và khẳng định chỉ có `["00000001.md","00000002.md","00000003.md"]`, không có `.pdf`, `.docx`, `.pptx` hay `.tmp`. Nhập lại cùng tệp trả `reused: true` và không thêm tệp. Test `nhap_tep_xau_tra_ma_loi_va_khong_de_lai_gi` kiểm tệp mã hoá, tệp quét, tệp lạ, tệp 26 MB đều trả đúng mã lỗi và không để lại gì.
- Đã đổi cách hiển thị: văn bản của mô hình luôn là chữ thuần (không `{@html}`), nên không có bộ render markdown để gia cố. Test `giao dien Hoi AI khong ve markdown/HTML ...` (trong `api.test.ts`) khoá điều này: quét `src/ai/*.svelte` (bỏ chú thích) không có `{@html`, `<a`, `<img`, không nhập thư viện markdown, và `package.json` không có thư viện markdown hay dompurify.

## 4. Lệch so với thiết kế

- Mockup có công tắc bật/tắt từng tài liệu và thanh ngân sách token cắt bớt từng tài liệu. KHÔNG làm, vì backend chỉ có đính kèm và gỡ. Nút "x" gỡ tài liệu khỏi cuộc chat. Hàm `docBudgetTokens` có sẵn nhưng chưa dùng.
- Dùng lại theo `content_sha256` bỏ qua `converter_version`: nếu sau này đổi bộ chuyển đổi, tệp cũ vẫn được dùng lại.
- `doc_refs` của tin nhắn đã lưu (khi mở lại cuộc chat) là xấp xỉ, không kiểm khoảng trang. Kết quả trực tiếp ngay sau khi hỏi là chính xác.
- `unique_names` thêm " (2)" khi trùng khoá chính.
- Xem trước hiển thị "văn bản AI đã nhận", không phải bản gốc (vì không giữ bản gốc).
- Đã sửa lỗi bố cục phát hiện qua test: với 5 tài liệu và hộp đồng ý đang hiện, ô nhập tràn ra ngoài popup 430 px. Sửa bằng `min-height: 0` cho vùng chat, khay tài liệu co được (tối thiểu 44 px), chữ hộp đồng ý nhỏ hơn. Test e2e có kiểm popup không cao quá 430 px và khay nằm trong popup.

## 5. Chưa kiểm hoặc chưa làm được

- **IPC 25 MB chưa đo.** Đã kiểm ở mức dịch vụ (tệp 26 MB trả `doc_too_large`) nhưng chưa đo đường IPC thật của Tauri với thân thô 25 MB (cần `tauri::test` và dựng `AiState`; chưa làm). Lớp Tauri giả trong Playwright không đại diện cho IPC thật.
- Hành vi `num_ctx` của Ollama chưa thử với Ollama thật.
- Kéo thả với `dragDropEnabled: false` chưa thử trên máy Windows và macOS thật.
- Chưa chạy thử với khoá API và nhà cung cấp thật (mọi test e2e dùng lớp giả).
- Một test có sẵn bị hỏng: `test/e2e/ask-ai.spec.ts:29` ("sau khi ghi xong nút Hỏi AI vẫn còn và mở đúng phiên vừa ghi": nhận `s-weekly` thay vì `sess-live`). Đã kiểm lại ở commit `fb3ec95`, trước khi tôi sửa frontend: vẫn hỏng y hệt, nên KHÔNG do thay đổi này. Chưa sửa vì ngoài phạm vi.
- Cảnh báo build Svelte (Sessions figcaption, `askp`) là có sẵn từ trước.

## 6. Lưu ý đánh số migration

Migration 15 ở đây là khối chỉ có tài liệu. Nhánh speaker-core cũng dùng số 14 và 15. Khi hợp nhất hai nhánh phải đánh số lại (ví dụ speaker-core giữ 14, tài liệu thành 15 hoặc 16) và cập nhật `user_version` cùng các assert đếm migration trong `crates/rlt-store/tests/store.rs`. Tài liệu `docs/schema-v3-migration-14-15.md` và SQL kiểm toàn vẹn ở nhánh `db/speaker-labels-ai-docs` chưa được đưa vào đây.

## 7. Việc còn lại cho chủ

- T-D12.
- Review và merge (kèm đánh số lại migration, mục 6).
- Thử tay trên máy thật: Windows và macOS (kéo thả, tệp lớn gần 25 MB, PDF/DOCX/PPTX thật của người dùng, tiếng Việt), từng nhà cung cấp (Gemini, OpenAI, Ollama, CLI), và đo IPC 25 MB.
- Quyết định có làm công tắc từng tài liệu và thanh ngân sách token như mockup hay không.
