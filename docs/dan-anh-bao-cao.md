# Báo cáo: dán ảnh vào Hỏi AI (ADR-22 phần 3, US-74..79)

Nhánh `feat/hoi-ai-dan-anh` (từ `feat/hoi-ai-noi`, đã gộp `db/v17-v18`). Chưa merge main, chưa gắn tag, chưa build bộ cài, chưa gọi nhà cung cấp AI thật.

Nguồn: `docs/adr-hoi-ai-noi-phim-tat-dan-anh.md` (QĐ-6..QĐ-10), `projects/recorder-live-translate/docs/spec-hoi-ai-dan-anh.md`, mockup `docs/mockups/hoi-ai-khay-anh.html`.

## 1. Đã làm

### Rust
- `rlt-quick/src/image_prep.rs`: `prepare_chat` (nén, thu nhỏ, trần điểm ảnh thấp hơn cho đường chat V-9, JPEG trên 4 MiB bị từ chối V-8, ảnh thu nhỏ dạng `data:` URL).
- `rlt-ai/src/images.rs` (mới): kho ảnh trong RAM, tối đa 4 ảnh và 10 MiB ở khay, gắn ảnh vào tin (`mark_sent`), giải phóng khi gửi thành công hoặc xoá lịch sử. Không ghi đĩa.
- `rlt-ai/src/service.rs`: cổng gửi theo đúng thứ tự: ảnh còn tồn tại (`image_expired`), nhà cung cấp đọc được ảnh (`provider_no_vision`), đã đồng ý gửi ảnh (`image_consent_required`), rồi mới tới mạng. Không bao giờ gửi chữ trơn khi có ảnh. Thử lại gắn lại đúng các ảnh cũ.
- `rlt-ai/src/history.rs` và `rlt-store`: chỉ lưu `image_count` (migration V18), không lưu byte ảnh.
- `rlt-ai/src/settings.rs`: `image_consent` riêng cho từng nhà cung cấp (Q2 A), và trường `accepts_images` trong DTO cài đặt để giao diện không phải chép danh sách nhà cung cấp.
- Nhà cung cấp: Gemini (`inline_data`), OpenAI (`image_url` data URL), Ollama (`images` + `check_vision`), compat; `claude` và `agy` báo "không đọc được ảnh" ngay, không gọi CLI. Codex `-i` với tệp tạm: đã viết và thử bằng CLI giả, nhưng cờ `CODEX_IMAGES=false` cho tới khi spike S4 qua (xem mục 5).
- `src-tauri/src/ai/images.rs`: 4 lệnh `ai_image_add` (thân nhị phân thô), `ai_image_remove`, `ai_image_accept_consent`, `ai_image_revoke_consent`. Đăng ký trong `build.rs`, `ai/mod.rs`, `main.rs`.
- Quyền (QĐ-10): `capabilities/ask-ai.json` chỉ có 3 quyền ảnh (thêm, gỡ, đồng ý gửi ảnh). `ai_image_revoke_consent` chỉ ở `main.json` (cửa sổ chính). `scripts/check-capabilities.mjs` kiểm cả hai điều này.

### Giao diện
- `src/ai/ImageTray.svelte` (mới): khay ảnh, đếm n/4, nút gỡ từng ảnh, xem trước phóng to.
- `src/ai/AskAiPopup.svelte`: bắt sự kiện `paste` trên ô chat (QĐ-6, không xin quyền clipboard), chỉ nhận PNG/JPEG (GIF, WebP, chữ thì giữ nguyên hành vi dán chữ mặc định), hộp đồng ý gửi ảnh khi bấm Gửi, cảnh báo nhà cung cấp không đọc được ảnh (khoá nút Gửi, giữ ảnh), thông báo ảnh bị thu nhỏ, dòng "không gửi lại ảnh" ở tin cũ, gợi ý "dán ảnh" trong menu kẹp giấy, nhãn "Đọc được ảnh: có/không" ở danh sách nhà cung cấp khi khay có ảnh.
- `src/ai/AiSettingsTab.svelte`: hàng đồng ý gửi ảnh theo nhà cung cấp, nút Thu hồi.
- i18n: 26 khoá `ask.img.*` và `set.img.consent*` ở `en.json` và `pt-PT.json`, không chữ cứng, không dấu gạch ngang dài.

## 2. Sửa lỗi phát hiện khi kiểm tra
- **Lỗi do mình gây ra, đã sửa**: `Service::retry` giữ khoá DB đầu tiên khi tin gốc không có ảnh rồi khoá lần hai, làm test `loi_401_luu_tin_that_bai_va_thu_lai_thay_tai_cho` treo. Đã tách thành ba khối (đọc tin, lấy ảnh và cổng đồng ý, đặt lại tin) để khoá được thả trước mỗi bước. Test đó nay qua trong 49/49 của `providers`.
- Test Playwright đua nhau (T-78b, T-79): lệnh IPC thêm ảnh là bất đồng bộ, test phải chờ ảnh thu nhỏ hiện ra rồi mới gỡ ảnh hoặc đọc danh sách chọn. Đã thêm bước chờ, chạy 5 lần liên tiếp đều qua.
- Test cũ `src/ai/api.test.ts` cấm `<img>` ở mọi file svelte của `src/ai` (vì văn bản mô hình không tin cậy). Khay ảnh cần `<img>` cho ảnh thu nhỏ do Rust tạo. Đã nới đúng một ngoại lệ: chỉ `ImageTray.svelte`, và test kiểm mọi thẻ `<img>` ở đó chỉ dùng `src={im.thumb}`.

## 3. Kết quả kiểm tra thật (máy dev macOS, chưa phải Windows)

### cargo test (cả workspace)
```
52 dòng "test result", tổng 1177 passed, 0 failed
rlt-ai lib           121 passed
rlt-ai images_ask     11 passed
rlt-ai providers      49 passed
rlt-quick             99 passed (+1 ignored: spike S9)
```
`images_ask` (ảnh qua dịch vụ): `chua_dong_y_gui_anh_thi_chan_truoc_mang_va_khong_ghi_gi`, `id_anh_khong_ton_tai_hoac_trung_hoac_qua_4_thi_loi_khong_goi_mang`, `gui_anh_thanh_cong_chi_luu_so_anh_va_giai_phong_anh_va_luot_sau_khong_co_anh`, `that_bai_giu_anh_va_thu_lai_gan_lai_dung_anh_roi_giai_phong`, `thu_lai_khi_anh_da_mat_bao_image_expired_va_khong_gui_chu_rieng`, `xoa_lich_su_va_xoa_cuoc_chat_giai_phong_anh_giu_lai_de_thu_lai`, `khay_toi_da_4_anh_va_10mib`, `ollama_co_vision_gui_anh_trong_truong_images`, `ollama_cuc_bo_khong_can_dong_y_anh_va_model_khong_vision_thi_khong_goi_chat`, `cli_khong_nhan_anh_bao_ngay_khong_ghi_gi`, `dong_y_anh_khong_thay_dong_y_ban_ghi_va_nguoc_lai`.

`providers` (định dạng từng nhà cung cấp): `tin_co_anh_dung_dinh_dang_rieng_cua_tung_nha_cung_cap` (Gemini, OpenAI, Ollama), `tin_khong_anh_van_nhu_cu_khong_co_truong_anh`, `debug_cua_anh_chi_in_kich_thuoc`, `ollama_khong_vision_va_khong_co_khoa_cho_nha_cung_cap_can_khoa`.

Codex `-i` (CLI giả) và dọn tệp tạm, kể cả khi lỗi: `codex_i_thanh_cong_tep_co_luc_chay_va_bi_xoa_sau`, `codex_i_loi_thoat_khac_0_van_xoa_tep`, `codex_i_het_han_im_lang_van_xoa_tep`, `codex_i_huy_giua_chung_van_xoa_tep`, `codex_i_bi_kill_giua_chung_van_xoa_tep`, `don_thu_muc_anh_cu_cua_pid_khac_sau_60_giay`, `codex_tat_co_anh_thi_tu_choi_ngay_khong_goi_cli`, `claude_va_agy_tu_choi_anh_khong_goi_cli`.

### cargo clippy
```
cargo clippy --workspace --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.38s
(0 cảnh báo, 0 lỗi)
```

### Playwright dán ảnh (sự kiện ClipboardEvent giả với DataTransfer thật)
```
npx playwright test ask-ai-dan-anh --project=chromium --project=chromium-win
  42 passed (6.3s)      (21 test x 2 project; en và pt-PT)
npx playwright test --project=chromium --project=chromium-win   (toàn bộ, hồi quy)
  515 passed, 204 skipped (skip theo cấu hình project), 0 failed
```
Các ca: T-74 dán PNG (khay, đếm 1/4, byte đi dạng nhị phân thô, dán mặc định bị chặn, gỡ ảnh), T-74b chỉ PNG/JPEG (GIF, chữ, chữ kèm ảnh), T-75 giới hạn (5 ảnh, byte sai, quá 32 MB), T-75b ảnh lớn bị thu nhỏ báo thông tin, T-76 chưa đồng ý (Gửi mở hộp đồng ý, không gọi `ai_ask`, Huỷ giữ ảnh, Đồng ý thì gửi), T-77 ảnh không vào lịch sử (tin chỉ có `image_count`, nạp lại không có byte hay data URL), T-78 nhà cung cấp CLI không đọc ảnh (cảnh báo rõ, khoá Gửi, giữ ảnh, không gọi `ai_ask`), T-78b ảnh hết hạn (báo "không còn", dọn khay, không gửi chữ trơn), T-79 gợi ý dán ảnh và nhãn "Đọc được ảnh", thu hồi đồng ý ở Cài đặt, i18n `ask.img.*`.

Cấu hình `playwright.config.ts`: `chromium-win` trước đây chỉ khớp `windows.spec.ts`; đã mở rộng sang `ask-ai-dan-anh.spec.ts` để chạy được ca dán ảnh với giao diện kiểu Windows.

### check:caps, scan:i18n, test:unit
```
OK: 96 lenh goi tu api.ts, 96 nam trong manifest va deu duoc cap quyen
OK: quyen cap nhat chi o capabilities/main.json (cua so main), khong cap updater:* / process:*
OK: ask-ai chi co 7 quyen tai lieu can cho upload/xem/gan, khong co quyen thong ke/xoa/thu hoi
OK: ask-ai chi co 3 quyen anh (them, go, dong y gui anh), khong clipboard/fs/shell/dialog/http; thu hoi dong y gui anh chi o main

scan:i18n   Quet 108 tep trong src/ (bo qua locales, i18n)  So chuoi cung tim thay: 0
test:unit   tests 150, pass 150, fail 0
```
`vite build` thành công.

### Spike S9 (cục bộ, bản release, macOS Apple Silicon)
`prepare_chat` trên ảnh giống màn hình: PNG 1920x1080 (899 KiB) mất 8 ms, ra 1920x1080 (899 KiB); PNG 3840x2160 (2647 KiB) mất 33 ms, ra 2048x1152 (1377 KiB). Đỉnh RAM cả tiến trình test (gồm dựng hai ảnh thử): 91 MB. Bản debug chậm hơn nhiều (191 ms và 1112 ms) nhưng bản phát hành không bị ảnh hưởng. Chạy lại: `cargo test -p rlt-quick --release s9_ -- --ignored --nocapture --test-threads=1`.

## 4. Điểm lệch so với thiết kế
- Ảnh thu nhỏ trong khay là 36 px (theo mockup), spec ghi 64 px. Cần chủ chốt một trong hai.
- JPEG: chưa có bộ giải mã JPEG nên không tạo ảnh thu nhỏ mới. JPEG gốc không quá 512 KiB được dùng luôn làm ảnh thu nhỏ, JPEG lớn hơn thì `thumb` rỗng và khay hiện khung giữ chỗ.
- Nút Thu hồi đồng ý gửi ảnh chỉ có ở Cài đặt (cửa sổ chính), không có ở bong bóng (i) của Hỏi AI nổi, vì cửa sổ `ask-ai` không có quyền thu hồi (QĐ-10).
- Khi khay có ảnh, các nút chip (Tóm tắt, Giải thích...) bị khoá, vì chip không mang ảnh.
- **AC-79.6 chưa làm** (ảnh chụp vùng màn hình đi vào cùng khay qua một sự kiện Rust tới cửa sổ `ask-ai`), nên ca T-79-b của spec chưa viết. Đường nhập ảnh phía Rust đã dùng chung `prepare_chat` và kho ảnh nên chỉ còn thiếu bước phát sự kiện và nghe sự kiện ở khay; cần nối với phần chụp vùng của AC-72.7.
- Chuỗi pt-PT chép từ spec, chưa có người bản ngữ rà.
- Quy ước dev: `changelog.d/<slug>.md` thuộc repo JavisOS. Dự án này dùng `src/changelog.json` gắn với phiên bản (có test khớp phiên bản), nên mình không sửa VERSION hay changelog; việc ghi mục "Có gì mới" để lúc chủ chốt phiên bản.

## 5. CHƯA KIỂM (cần máy thật)

| Mã | Nội dung | Kịch bản cho chủ |
|---|---|---|
| S1 | Windows+Shift+S rồi Ctrl+V vào ô chat trên WebView2 | Windows 11, mở Hỏi AI nổi, chụp vùng bằng Windows+Shift+S, bấm Ctrl+V trong ô chat. Kỳ vọng: khay hiện 1 ảnh, không có hộp xin quyền clipboard. Thử thêm Snipping Tool, ảnh từ trình duyệt (chuột phải, Copy image), tệp ảnh từ Explorer (Ctrl+C rồi Ctrl+V). |
| S2 | macOS: Cmd+Ctrl+Shift+4 rồi Cmd+V; cửa sổ Hỏi AI nổi kiểu panel nhận sự kiện `paste` | Chụp vùng vào clipboard, bấm Cmd+V trong Hỏi AI nổi khi app khác đang ở phía trước. Kỳ vọng: khay hiện ảnh, panel không cướp focus sai. |
| S4 | Codex `-i` thật (đang `CODEX_IMAGES=false`) | Đăng nhập codex thật, bật cờ trong bản thử, dán 1 ảnh, hỏi "ảnh này là gì". Kỳ vọng: codex đọc được ảnh, thư mục tạm biến mất sau khi trả lời, cả khi bấm Dừng giữa chừng. Qua S4 mới đổi cờ. |
| PS-2 | Đồng ý gửi ảnh theo từng nhà cung cấp trên máy thật | Gemini: Gửi ảnh lần đầu thì có hộp đồng ý, lần hai không hỏi. Đổi sang OpenAI: hỏi lại. Thu hồi ở Cài đặt rồi gửi: hỏi lại. |
| PS-4 | Nhà cung cấp thật đọc ảnh đúng định dạng (Gemini, OpenAI, Ollama có vision) | Dán ảnh có chữ rõ, hỏi "ảnh có chữ gì". Định dạng thân gói đã được test bằng máy chủ giả, chưa gọi dịch vụ thật theo yêu cầu của việc này. |
| PS-11 (phần Windows) | Tệp tạm của codex bị quét/khoá bởi Defender hoặc đường dẫn có dấu | Trên Windows thử tên người dùng có dấu tiếng Việt, kiểm thư mục tạm bị xoá sau khi gửi. Phần macOS: đã thử bằng CLI giả (thành công, lỗi, hết giờ, huỷ, bị kill). |
| PS-12 | Trải nghiệm khay, hộp đồng ý, cảnh báo ở DPI 125/150%, chế độ tối, đọc màn hình | Rà bằng mắt theo mockup `hoi-ai-khay-anh.html`, đối chiếu thumb 36 px so với 64 px. |

## 6. Việc còn lại cho chủ
- Thử trên máy Windows và macOS thật theo bảng trên.
- Rà giao diện khay ảnh và hộp đồng ý, chốt cỡ ảnh thu nhỏ (36 hay 64 px), và quyết định làm AC-79.6 ở lượt nào.
- Duyệt và gộp nhánh `feat/hoi-ai-dan-anh`.
