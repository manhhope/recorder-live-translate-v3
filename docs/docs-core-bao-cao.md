# Báo cáo: lõi chuyển tài liệu cho Hỏi AI (ADR-21, T-D1 đến T-D5 và T-D7)

Nhánh `feat/docs-core` (worktree `projects/rlt-docs-core`), tách từ `main` b87381b. Chưa merge, chưa push, chưa deploy. Tôi không đánh dấu "đạt": việc đó thuộc reviewer.

## 1. Đã làm

| Việc | Kết quả |
|---|---|
| T-D1 crate `rlt-docs` + kiểm giấy phép | Có. `crates/rlt-docs`, `scripts/check-docs-licenses.sh` chặn AGPL, GPL, SSPL và giấy phép không xác định |
| T-D2 PDF | Có. `pdf-extract 0.12`, từng trang bắt `catch_unwind`, phát hiện PDF quét, PDF mã hoá |
| T-D3 làm sạch văn bản | Có. `clean.rs`: bỏ điều khiển, đảo chiều, ký tự rộng bằng không, chuỗi Unicode Tag; NFC; thoát `<!--` để không giả được dấu trang |
| T-D4 DOCX | Có. Tiêu đề, danh sách, bảng (gộp ô), chú thích cuối trang, ảnh `[Ảnh: ...]` |
| T-D5 PPTX | Có. Thứ tự theo `sldIdLst`, ghi chú người nói, bảng, slide ẩn |
| T-D7 `rlt-ai/src/docs.rs` | Có. Cắt mảnh, BM25 không dấu, `select`, `render_documents_block`, `sanitize_for_tags`, `valid_refs` |
| Bỏ qua theo giao việc | T-D6, T-D8 trở đi, T-D12 |

Hợp đồng đúng ADR-21: `convert(bytes, file_name, &Limits) -> Result<Converted>`. Mã lỗi `doc_unsupported`, `doc_too_large`, `doc_empty_text`, `doc_encrypted`, `doc_corrupt`, `doc_timeout`. Giới hạn: 25 MB, 300 trang hoặc slide, 1.000.000 ký tự markdown, 60 giây; zip tối đa 5.000 mục, 50 MB mỗi mục, 200 MB tổng (đọc qua `Read::take`, không tin kích thước khai báo); XML sâu 256, từ chối DTD có `ENTITY`. Không OCR: PDF quét báo `doc_empty_text` kèm lời giải thích.

## 2. Tệp tạo mới và sửa

Mới:
- `crates/rlt-docs/` : `src/{lib,error,limits,detect,clean,xml,pkg,pdf,docx,pptx}.rs`, `examples/dump.rs`, `tests/convert.rs`, `tests/common/mod.rs`, `tests/fixtures/{make_fixtures.py, vi_report.docx, vi_deck.pptx, en_text.pdf, scanned.pdf, encrypted.pdf}`
- `crates/rlt-ai/src/docs.rs`, `crates/rlt-ai/tests/docs_integration.rs`
- `scripts/check-docs-licenses.sh`, `docs/docs-core-giay-phep.txt` (kết quả kiểm giấy phép)
- `docs/docs-core-bao-cao.md` (tệp này)

Sửa (nhỏ):
- `Cargo.toml` (thêm thành viên workspace), `Cargo.lock` (chỉ thêm)
- `crates/rlt-ai/Cargo.toml`: thêm `unicode-normalization` (dùng ở code chạy thật, để bỏ dấu) và `rlt-docs` ở dev-dependencies (chỉ cho test)
- `crates/rlt-ai/src/lib.rs`: `pub mod docs;`
- `crates/rlt-ai/src/sanitize.rs`: `is_bad_char` đổi từ private sang `pub(crate)` để test đối chiếu

Ba commit trên nhánh: `5b87215`, `d6b893f`, `7e1e3d3`. `src-tauri` chưa gọi `rlt-docs` (đó là T-D6).

## 3. Bằng chứng

### cargo test
Lệnh `cargo test -q -p rlt-docs -p rlt-ai`:
```
rlt-ai   lib:                35 passed (13 cũ + 22 mới của docs.rs)
rlt-ai   tests/docs_integration: 3 passed
rlt-ai   tests/providers:     34 passed
rlt-docs lib:                26 passed
rlt-docs tests/convert:      31 passed
```
Không test nào thất bại. Chưa chạy toàn workspace `cargo test` (chỉ hai crate bị ảnh hưởng).

### cargo clippy
Lệnh `cargo clippy --workspace --all-targets -- -D warnings` (đúng lệnh CI ở `.github/workflows/ci.yml:41`): kết thúc `Finished dev profile`, không cảnh báo. Lần chạy đầu bắt 2 lỗi ở code test (`useless_format` ở `clean.rs`, `cloned_ref_to_slice_refs` ở `docs.rs`), đã sửa rồi chạy lại.

`cargo fmt --check` không dùng làm cổng: repo không có `rustfmt.toml`, CI không chạy fmt, và các tệp cũ (ví dụ `b64.rs`) đã lệch định dạng sẵn. Tôi không chạy `cargo fmt` để diff không lan sang tệp khác.

### Kiểm giấy phép
`./scripts/check-docs-licenses.sh` (cargo-license 92 crate, bỏ dev và build deps), kết quả đầy đủ ở `docs/docs-core-giay-phep.txt`. Dòng cuối: `KIEM GIAY PHEP: DAT (khong AGPL/GPL/SSPL/khong xac dinh)`, thoát mã 0.

Hai điểm cần người đọc biết:
- `r-efi 6.0.0`: `Apache-2.0 OR LGPL-2.1-or-later OR MIT`. Có thể chọn MIT hoặc Apache, nên script cho qua (mỗi biểu thức phải có ít nhất một nhánh không phải GPL).
- `rlt-docs` tự nó là `UNLICENSED` theo cài đặt workspace; script bỏ qua chính nó.

Chưa kiểm thử script theo chiều thất bại (cho nó một thư viện AGPL giả để xem có chặn không). Chưa cài `cargo-deny`.

### Dung lượng bản phát hành
`src-tauri` chưa gọi `rlt-docs` (T-D6 chưa làm), nên chưa đo được trên app thật. Tôi đo bằng hai chương trình thăm dò ngoài repo, `cargo build --release` với profile mặc định (không strip, không LTO):

| | Kích thước |
|---|---|
| Trước: chương trình rỗng | 454.064 byte |
| Sau: chương trình gọi `rlt_docs::convert` | 2.612.032 byte |
| Chênh lệch | khoảng 2,16 MB |

Con số này là cận trên thô. Trong app thật, một phần (`zip`, `flate2`, `unicode-normalization`) có thể đã nằm sẵn trong bản build, và cài đặt release của Tauri (strip, LTO) sẽ thu nhỏ thêm. Cần đo lại sau khi T-D6 nối vào `src-tauri`.

## 4. Mẫu thử tự tạo

Tạo bằng `tests/fixtures/make_fixtures.py` và code Rust trong `tests/common/mod.rs`; không dùng tài liệu thật của người dùng.
- Tiếng Việt có dấu: DOCX (`vi_report.docx`), PPTX (`vi_deck.pptx`), PDF dựng bằng font Type0 Identity-H kèm ToUnicode (không nhúng font, không vướng bản quyền).
- Bảng: ô gộp ngang và dọc, dấu `|` trong ô, bảng PPTX.
- Ghi chú slide và slide ẩn (đếm, số slide giữ nguyên vị trí gốc).
- Tệp hỏng: cắt cụt và lật bit ngẫu nhiên (320 lượt, hạt giống cố định) không gây panic, luôn ra mã lỗi hợp lệ.
- Zip bomb bằng byte thật, kích thước khai báo nói dối, `..` trong đường dẫn, DTD có `ENTITY`, XML lồng quá sâu, tệp OLE `.doc` cũ (báo không hỗ trợ).
- PDF quét (không có chữ) báo `doc_empty_text`; PDF mã hoá báo `doc_encrypted`.
- Chỉ dẫn giả trong tài liệu: văn bản ép "bỏ qua chỉ dẫn", thẻ `</document>`, `</transcript>`, dấu trang giả `<!-- p:99 -->`. Kiểm ở hai tầng: `rlt-docs` thoát dấu trang giả, `rlt-ai` trung hoà thẻ (`<` thành `‹`) nên văn bản đó chỉ còn là dữ liệu nằm trong `<chunk>`.
- Test đối chiếu: duyệt toàn bộ code point Unicode, mọi ký tự `sanitize::is_bad_char` của rlt-ai coi là xấu đều bị `is_removed_char` của rlt-docs loại.

## 5. Lệch so với thiết kế, và quyết định tôi tự đưa ra

- Thêm cảnh báo `ExtensionMismatch` (đuôi tệp không khớp nội dung thật). ADR không liệt kê, nhưng vô hại và hữu ích.
- `thiserror` không dùng (tự viết `Display`), tránh thêm phụ thuộc.
- `rlt-ai` có thêm phụ thuộc chạy thật `unicode-normalization` (ADR nói bỏ dấu bằng NFD, cần thư viện này).
- `docs::select` nhận `Intent {Question, Overview}` thay cho tham số `mode` trong ADR, vì `Whole/Query/Sampled` là kết quả đã dùng (`UsedMode`) chứ không phải đầu vào. Cùng ý nghĩa.
- Nhãn DOCX: `[D3 §Tiêu đề]` lấy tiêu đề gần nhất, cắt 40 ký tự, thay `"<>[]` và xuống dòng bằng dấu cách. Tài liệu DOCX không có tiêu đề thì nhãn chỉ là `D3`.
- Khi tổng độ dài vừa ngân sách, gửi nguyên văn nhưng theo từng phần (trang, slide, mục), không cắt mảnh và không gối nhau.
- BM25 không dấu có đánh đổi: "thử" và "thu" thành cùng một từ. Test đã ghi nhận điều này.

## 6. Việc chưa kiểm tra hoặc chưa làm (đề nghị chủ dự án và reviewer xem)

Chưa kiểm:
- [ ] PDF tiếng Việt thật có nhúng font (Word xuất ra, Google Docs xuất ra). Mẫu của tôi dựng tay nên chất lượng `pdf-extract` trên tệp thật chưa biết.
- [ ] PDF hai cột, PDF có bảng thật: `pdf-extract` chỉ ra khoảng trắng đơn, cảnh báo `tables_flattened` là phỏng đoán yếu (một chuỗi 4 dòng, mỗi dòng từ 3 mã ngắn trở lên, nửa số đó là số).
- [ ] DOCX và PPTX tạo bởi Word, PowerPoint, Google Docs, LibreOffice thật. Mẫu của tôi do script Python tạo; `basedOn` của style đã code (tối đa 8 bước) nhưng chưa thử trên tệp Word thật.
- [ ] Chạy trên Windows và macOS (chỉ chạy trên macOS dev, Darwin).
- [ ] Script giấy phép theo chiều thất bại (xem mục 3).
- [ ] Đo dung lượng trên app thật (xem mục 3).
- [ ] `cargo test` toàn workspace và test giao diện.

Giới hạn đã biết của bộ chuyển đổi:
- [ ] PDF không dừng được giữa chừng một trang. Hạn 60 giây kiểm giữa các trang; nếu một trang treo thì `recv_timeout` bên ngoài trả `doc_timeout` và luồng bị bỏ lại chạy ngầm (rủi ro R-D2 trong ADR). T-D6 cần hàng đợi một chuyển đổi một lúc để bù.
- [ ] DOCX: hộp văn bản, đầu trang, chân trang, bình luận, SmartArt, biểu đồ bị bỏ (cảnh báo `parts_skipped:N`). Mọi `numPr` đều thành `- `, chưa đọc `numbering.xml` nên danh sách đánh số thành gạch đầu dòng.
- [ ] PPTX: biểu đồ và SmartArt không đọc; ghi chú chỉ lấy placeholder `body`.
- [ ] Giới hạn 1.000.000 ký tự của DOCX được kiểm ở cuối; PDF và PPTX kiểm trong vòng lặp.
- [ ] Test zip "kích thước khai báo nói dối" chấp nhận cả `doc_too_large` lẫn `doc_corrupt`, chưa ép được một mã duy nhất.

Việc ngoài phạm vi tôi (cần bước khác):
- [ ] T-D6: nối `src-tauri` (IPC 25 MB, một chuyển đổi một lúc, mã lỗi sang giao diện).
- [ ] T-D8 trở đi: ngân sách tài liệu theo từng nhà cung cấp (Ollama 8.000 ký tự, `num_ctx`), gắn khối `<documents>` vào prompt thật, xác minh trích dẫn `[D1 p.3]` bằng `valid_refs`, lưu `chunks_used/chunks_total` và cờ `context_doc_truncated`.
- [ ] `docs/status.md` không có trong nhánh này (kiểm tra thư mục `docs/`), nên tôi không cập nhật; chủ dự án hoặc dev-lead ghi tiến độ khi hợp nhất.
