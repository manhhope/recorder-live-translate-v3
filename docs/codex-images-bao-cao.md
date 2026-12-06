# Spike S4: gửi ảnh qua Codex CLI thật và bật `CODEX_IMAGES`

**CHƯA qua reviewer.** Đây là bản THỬ KHÔNG KÝ. Không merge vào `main`, không tag, không GitHub Release, version trong app vẫn **3.0.5**.

## 0. Kết luận

- (1) Codex đọc được ảnh qua đúng lệnh app dùng: **ĐẠT** (macOS, codex-cli 0.166.0, đã đăng nhập).
- (2) Riêng tư: với `--ephemeral` (app luôn truyền), codex **không** lưu bản sao ảnh, không lưu đường dẫn, không lưu phiên trong `~/.codex`. Không có gì để xoá, nên không có điều cần chủ quyết ngoài hai ghi chú ở mục 2.3.
- (3) Tệp tạm của app bị xoá ở cả ba tình huống (xong, Dừng giữa chừng, lỗi), kiểm bằng codex THẬT.
- Vì (1) và (2) đạt: cờ `CODEX_IMAGES = true` được bật CHỈ trên nhánh `test/integration-123-codeximg` (con của `test/integration-123`, worktree riêng `projects/rlt-codeximg`). `main` và `test/integration-123` không đổi.
- Windows (tên người dùng có dấu, Defender quét tệp tạm): **CHƯA KIỂM** (không có máy Windows).

Môi trường thử: macOS (Darwin 27.2.0, arm64), `codex-cli 0.166.0`, model mặc định của tài khoản (`gpt-6-luna`, reasoning none), ảnh giả 64x64 màu đỏ (178 byte, không chứa dữ liệu thật, SHA-256 `89a6caabeb2594945e9c2c3bb96ebfa7bdc00a0932e0356aa89e4c3ddbc5dcac`).

## 1. Spike (1): codex đọc ảnh

Lệnh y hệt `codex_args_with_images` trong `crates/rlt-ai/src/cli.rs` (thư mục làm việc là thư mục rỗng, prompt qua stdin):

```
cd /tmp/rlt-spike/work
printf 'Day la mot anh thu nghiem. Anh nay mau gi? Tra loi mot cau ngan.' \
 | codex exec --skip-git-repo-check --sandbox read-only --ephemeral -i /tmp/rlt-spike/img/img-1.png -- -
```

Kết quả thật: mã thoát `0`, độ trễ **7,52 s**, stdout `Ảnh có màu đỏ.`, stderr (trích):

```
OpenAI Codex v0.166.0
workdir: /private/tmp/rlt-spike/work
model: gpt-6-luna  provider: openai  approval: never  sandbox: read-only
session id: 01a2463e-e088-72f0-a4ac-7426c454383c
user: Day la mot anh thu nghiem. Anh nay mau gi? Tra loi mot cau ngan.
codex: Ảnh có màu đỏ.
tokens used 2,455
```

Chạy lại bằng mã của app (`CliProvider::stream_chat`, test `real_codex`): độ trễ 7,27 s, trả lời `Ảnh có màu đỏ.`.

Ghi chú: một lần thử với tệp đặt tên `.png` nhưng nội dung là `not a png` KHÔNG làm codex báo lỗi; codex trả lời bịa `Ảnh có tông màu xanh dương nhạt.` (7,6 s). App luôn chuẩn hoá ảnh trước khi gửi (`crates/rlt-quick/src/image_prep.rs`, `images.rs` kiểm chữ ký PNG/JPEG), nên đường này chỉ xảy ra nếu lớp đó hỏng. Chỉ để chủ biết, không chặn.

## 2. Riêng tư (2): codex có giữ ảnh trong `~/.codex` không

### 2.1 Cách kiểm
Sau khi chạy lệnh ở mục 1 (và sau cả 4 lần chạy bằng mã app), quét toàn bộ cây `~/.codex` (kể cả `sessions/`, `state_5.sqlite*`, `logs_2.sqlite*`, `history`, `cache`, `tmp`) bằng script Python tìm trong nội dung nhị phân:

- 40 byte đầu của PNG, và 80 ký tự đầu của PNG dạng base64 (nếu codex chép ảnh vào rollout JSON hoặc SQLite),
- chuỗi `img-1.png`, tiền tố thư mục tạm `rlt-ai-img-`, đường dẫn `rlt-spike`,
- session id `01a2463e-e088` của lần chạy.

### 2.2 Kết quả
Tất cả các lần quét trả `{}`: không có tệp nào chứa ảnh, tên tệp, đường dẫn tạm hay session id. `find ~/.codex/sessions -newer <mốc> -type f` không trả tệp nào, tức `--ephemeral` không ghi rollout. Tệp mới trong `~/.codex` chỉ là cache hệ thống (`models_cache.json`, `plugins/cache/...`, các `*-shm/-wal` của sqlite).

### 2.3 Điều chủ cần biết (không phải việc codex giữ ảnh)
1. Chuỗi bảo vệ riêng tư là cờ **`--ephemeral`** trong `codex_args()`. Tôi KHÔNG chạy đối chứng bỏ `--ephemeral` (sẽ tạo phiên thật chứa ảnh trong `~/.codex` của máy dev), nên chưa biết codex sẽ lưu gì nếu cờ này bị bỏ. Test mới `codex_kem_anh_giu_ephemeral_chi_doc_va_chan_dau_tep` khoá `--ephemeral` và `--sandbox read-only` trong lệnh có ảnh.
2. Ảnh vẫn được **gửi lên OpenAI** (đó là bản chất của việc hỏi AI). Hộp đồng ý gửi ảnh theo nhà cung cấp vẫn bắt buộc (mục 4).

Kết luận: không có bản sao nào để xoá, không có điều cần chủ quyết cho việc bật cờ.

## 3. Tệp tạm của app (3), chạy với codex THẬT

Test `cli::tests::real_codex::*` (`#[ignore]`, chạy tay: `cargo test -p rlt-ai --lib real_codex -- --ignored --test-threads=1 --nocapture`). Mỗi test kiểm cả thư mục ảnh `rlt-ai-img-<pid>-*` và thư mục làm việc `rlt-ai-cli-<pid>-*` trong thư mục tạm đều biến mất.

Output thật:
```
running 4 tests
test ...bam_dung_giua_chung_codex_that_tep_bi_xoa ... S4-STOP ket qua=Err(Cancelled) sau_ms=1222
ok
test ...loi_anh_hong_codex_that_tep_bi_xoa ... S4-BADIMG ket qua=Ok(Usage {..}) do_tre_ms=7629 tra_loi="Ảnh có tông màu xanh dương nhạt.\n"
ok
test ...loi_het_han_im_lang_codex_that_tep_bi_xoa ... S4-TIMEOUT ket qua=Err(CliTimeout) sau_ms=1021
ok
test ...thanh_cong_codex_that_doc_duoc_anh_va_tep_bi_xoa ... S4-OK ket qua=Ok(Usage {..}) do_tre_ms=7272 tra_loi="Ảnh có màu đỏ.\n"
ok
test result: ok. 4 passed; 0 failed; 0 ignored; finished in 17.15s
```

| Tình huống | Kết quả thật | Tệp tạm sau đó |
|---|---|---|
| Trả lời xong | `Ok`, 7,27 s | Không còn thư mục ảnh, không còn thư mục làm việc |
| Bấm Dừng giữa chừng (huỷ sau 1,2 s) | `Err(Cancelled)` sau 1222 ms | Không còn |
| Lỗi: hết hạn im lặng 1 s (app kill cây tiến trình) | `Err(CliTimeout)` sau 1021 ms | Không còn |
| Lỗi: nội dung ảnh hỏng | codex vẫn trả lời (bịa), `Ok` | Không còn |

Sau các lần chạy: `ps aux | grep "codex exec"` rỗng (không tiến trình mồ côi), `ls /tmp | grep rlt-ai` rỗng. Các trường hợp CLI giả (thành công, thoát khác 0, hết hạn, huỷ, bị `kill -9`) đã có sẵn trong `cli::tests::fake::codex_i_*` và vẫn xanh.

## 4. Thay đổi trên nhánh `test/integration-123-codeximg`

Commit `ed1551a85a3ee42ec35d3e0423b8b24bacc6485b` (sha7 `ed1551a`), con trực tiếp của `251c768` (tip `test/integration-123`):

- `crates/rlt-ai/src/cli.rs`: `CODEX_IMAGES: bool = true` (kèm ghi chú lý do và phần Windows chưa kiểm); test `codex_kem_anh_giu_ephemeral_chi_doc_va_chan_dau_tep`; 4 test `real_codex` (`#[ignore]`).
- `crates/rlt-ai/src/service.rs`: chỉ sửa ghi chú.
- `crates/rlt-ai/tests/images_ask.rs`: test mới `codex_nhan_anh_nhung_chua_dong_y_gui_anh_thi_chan_truoc_khi_chay_cli` (Codex nhận ảnh, nhưng chưa đồng ý gửi ảnh thì chặn trước khi chạy CLI; đồng ý của OpenAI không mở được Codex; đồng ý tài liệu không mở được ảnh).
- `test/e2e/tauri-mock.ts`: mock cho `codex_cli` `accepts_images: true` (khớp backend thật).
- `test/e2e/ask-ai-dan-anh.spec.ts`: T-78 chuyển sang `claude_cli` (vẫn không đọc được ảnh); thêm **T-78c** (Codex: hộp đồng ý riêng cho Codex, phải tick ô xác nhận CLI, đồng ý của Gemini không mở Codex, rồi mới gửi kèm `image_id` với `provider = codex_cli`).

**Giữ nguyên**: cổng `check_image_gate` (đồng ý gửi ảnh theo từng nhà cung cấp) không đổi; cảnh báo "không đọc được ảnh" cho Claude và Antigravity CLI không đổi.

## 5. Kết quả kiểm tra (máy macOS arm64 của dev, mã `ed1551a`)

- `cargo clippy --workspace --all-targets -- -D warnings`: `Finished ... EXIT=0` (lần đầu fail vì `assert!(CONST)` do tôi viết, `clippy::assertions_on_constants`; đã sửa).
- `cargo test --workspace`: 53 nhóm kết quả, **1214 passed, 0 failed, 6 ignored**, EXIT=0. 6 ignored = 2 test `#[ignore]` có sẵn của dự án + 4 test `real_codex` (đã chạy tay ở mục 3, 4/4 xanh).
- `npx playwright test` (toàn bộ, hai project `chromium` và `chromium-win`): **531 passed, 204 skipped, 0 failed** (1,0 phút), EXIT=0. 204 skipped là test theo nền tảng của bộ test có sẵn (project này bỏ qua spec không thuộc nó). Riêng `T-78`, `T-78b`, `T-78c` xanh ở en và pt-PT, cả hai project.
- `npm run check:caps`: OK; `npm run scan:i18n`: 0 chuỗi cứng.

Lưu ý: chạy Playwright ghi đè các ảnh chụp tracked trong `test/e2e/screenshots/`; tôi đã `git checkout` lại, không đưa vào commit.

## 6. Build Windows (bản thử, không ký)

| Mục | Giá trị |
|---|---|
| Commit đã build | `ed1551a85a3ee42ec35d3e0423b8b24bacc6485b` (sha7 `ed1551a`) |
| Nhánh build phụ | `test/win-build-integration-123-codeximg-ed1551a` (đã push lên origin; chỉ chứa `.github/workflows/win-test-build.yml` ghim `ref` về `ed1551a...`) |
| Run GitHub Actions | 47522612676, workflow `win-test-build`, sự kiện `push`, kết quả `success`; log xác nhận checkout đúng `ed1551a85a3ee42ec35d3e0423b8b24bacc6485b`; mọi bước (rust, npm ci, tauri-cli, build NSIS, upload) `success` |
| Tệp | `projects/recorder-live-translate/builds/windows/Recorder-Live-Translate-win-3.0.5-test-integration-123-codeximg-ed1551a-setup.exe`, 8.694.523 byte |
| SHA-256 | `0edf2dd8adbe3fdf99f0de5c5657d6b9e3c91fa9f2574fd1408dd716386a20aa` (`shasum -a 256 -c` trên tệp đã chép: OK; tệp `.sha256` nằm cạnh) |
| Loại | `file`: PE32 Nullsoft Installer, **không ký số**, không tag, không Release, version 3.0.5 |

Commit docs chứa báo cáo này nằm SAU `ed1551a` và KHÔNG đổi mã, nên exe khớp `ed1551a`. **Chưa qua reviewer.** Chưa ai chạy exe này trên Windows.

## 7. CHƯA KIỂM

- **Windows**: tên người dùng có dấu (đường dẫn `%TEMP%` chứa ký tự không ASCII truyền vào `-i`), Defender quét/khoá tệp tạm (có cơ chế thử lại xoá 6 lần trong `ImageTempDir::purge` nhưng chưa thử trên máy thật), codex trên Windows (`codex.cmd`, npm) đọc ảnh. Chưa có máy Windows nên **không kiểm**.
- Không chạy đối chứng không có `--ephemeral` (xem 2.3).
- Chưa thử ảnh lớn thật (ảnh chụp màn hình vài MB sau khi app thu nhỏ), chỉ ảnh giả 178 byte; độ trễ ~7 s là của ảnh nhỏ với model mặc định, ảnh lớn có thể chậm hơn.
- Reviewer chưa duyệt nhánh.

## 8. Việc còn lại cho chủ

- Chạy thử bản `setup.exe` trên Windows thật (tên người dùng có dấu, Defender), dán ảnh và hỏi qua Codex; kiểm thư mục `%TEMP%\rlt-ai-img-*` biến mất sau khi trả lời và sau khi bấm Dừng.
- Reviewer duyệt nhánh `test/integration-123-codeximg` trước khi gộp vào `test/integration-123` hoặc phát hành.
