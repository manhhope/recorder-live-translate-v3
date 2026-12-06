# Báo cáo trước bản 1 (nhánh `fix/truoc-ban-1`)

Nhánh tách từ `origin/main` 555618f, worktree `/Volumes/Node/rlt-truoc-ban-1`. 8 commit. Chưa merge, chưa tag, chưa build phát hành.

## Kết quả theo mục

| Mục | Commit | Kiểm chứng |
|---|---|---|
| 3. "Có gì mới" không hiện ở lần mở đầu | 7f50b48 | `whats-new.test.ts` + `whats-new.spec.ts` (lần đầu: không hiện, ghi nhớ im lặng; nâng cấp và mở tay từ Giới thiệu giữ nguyên) |
| 1 và 2. Phụ đề: độ trong và lối bàn phím | 8a32141, 10b3c59 | Rust `subtitle/settings.rs` 12 test; `model.test.ts`; `toolbar-parity.test.ts`; `phu-de-ban-phim-do-trong.spec.ts` (8 test) |
| 🟡-1 trả chỗ đang chạy khi lỗi DB | d5d5920 | Test mới trong `crates/rlt-ai/tests/javis_ask.rs` |
| 6. Bỏ cảnh báo `unused_mut` | 2fceb1e | `cargo check -p rlt-app --release`: 0 cảnh báo `unused_mut` |
| 🟡-4 cảnh báo trùng nội dung khi đồng bộ Javis bật | d1fe636 | Rust `status_flags_overlap_only_when_sync_is_on_and_same_server`; `javis-ui.test.ts`; 2 test trong `ask-javis.spec.ts` |
| 4. NOTICE bên thứ ba | 0d8ab15 | Xem mục NOTICE |
| 5. 🟡-2, 🟡-3 | ngoài nhánh (sửa tài liệu trong brain) | Xem mục tài liệu |

### Mục 1: độ trong phụ đề
`opacity_percent` là độ TRONG SUỐT (alpha = 1 - p/100). Trần mới `OPACITY_MAX = 28` nên alpha nền không dưới 0,72 (OPEN-DS-05). Giá trị cũ đã lưu 29 đến 80 được kẹp xuống 28 (không reset), kẹp cả ở `sanitize` lúc đọc và ở `set_opacity`. Thanh trượt Cài đặt chạy 0 đến 28, bước 2. Nhãn đổi thành "Background transparency" / "Transparência do fundo" cho đúng nghĩa. CHECK của DB (0..80) để nguyên vì là tập cha, không cần migration.

### Mục 2: lối bàn phím cho thanh công cụ phụ đề
**Chọn:** giữ cửa sổ phụ đề `focusable(false)`, lối bàn phím chính thức là tab Cài đặt > Phụ đề. Tab này đã có đủ điều khiển và có thêm ghi chú nhìn thấy được (`data-testid="sub-kbd-hint"`, khoá `set.sub.keyboard` ở en và pt-PT).
**Vì sao:** cửa sổ phụ đề nổi lên trên cuộc họp; nếu nhận focus bàn phím nó cướp focus của Zoom/Meet/Teams, tệ hơn lỗi gốc. Có thêm `toolbar-parity.test.ts` bảo đảm mỗi lệnh `subtitle_*` của thanh nút đều có điều khiển tương ứng trong tab Cài đặt (thêm nút mà quên tab thì test đỏ).
**Lỗi tôi gây rồi sửa:** câu ghi chú tiếng Anh lúc đầu chứa chữ "hide from screen sharing", trùng nhãn công tắc nên làm hỏng `settings-loi-ipc.spec.ts:52` (3 lần chạy lặp đều đỏ). Đã đổi lời ở 10b3c59, chạy lại xanh.

### Mục 5: bốn mục vàng
- 🟡-1 `javis_ask.rs`: `ActiveGuard` (RAII) lấy ngay sau `javis_start` ở cả `ask` và `retry_javis`, bỏ `finish` thủ công. Test dùng trigger chặn INSERT để lỗi xảy ra SAU khi giữ chỗ (bản đầu dùng DROP TABLE vẫn xanh trên mã cũ nên bị bỏ). Đỏ trên mã cũ, xanh trên mã mới.
- 🟡-2 (tài liệu): lượt thứ hai bị từ chối ngay `javis_busy`, không xếp hàng, khớp `Limits::try_start`. Sửa: `spec-hoi-ai-javis.md` dòng 623, 691 (AC-104.9); `adr-hoi-ai-javis.md` dòng 126. Đều gắn nhãn "bản 6, review 🟡-2".
- 🟡-3 (tài liệu): khung dữ liệu là `<meeting-data>` như mã. Sửa `spec-hoi-ai-javis.md` dòng 725 (AC-107.2) và 762 (AC-110.6); `adr-hoi-ai-javis.md` dòng 243. Chọn sửa spec theo mã vì đổi thẻ trong mã là đổi hành vi.
- 🟡-4: `AskStatusDto.sync_overlap` tính bằng `sync_overlaps()` (đồng bộ bật và `normalized_base` trùng); hộp đồng ý và màn Javis hiện cảnh báo trùng nội dung.

Các sửa tài liệu nằm trong brain (`projects/recorder-live-translate/docs`, `projects/recorder-live-translate-v3/docs`), KHÔNG nằm trong nhánh git.

## NOTICE (mục 4)
Tệp mới: `NOTICE` (712 KB), `about.toml`, `about.hbs`, `scripts/gen-notice.mjs`, thư mục `third-party/` với đầu ra thô:
- `cargo-license-windows-x86_64.tsv` (369 crate), `cargo-license-macos-aarch64.tsv` (392 crate), từ `cargo license --tsv` theo từng nền tảng
- `license-checker-npm-production.json` (`license-checker --production --json`)
- `cargo-about-licenses.txt` (cargo-about 0.9.3, cài bằng `--features cli`)

`src-tauri/tauri.conf.json` có `"../NOTICE": "NOTICE.txt"` trong `bundle.resources`, tức bộ cài sẽ chép NOTICE.txt vào thư mục tài nguyên. Chưa build bộ cài nên chưa xác nhận (xem "Chưa kiểm chứng").

Phân bố giấy phép cargo (Windows): Apache-2.0 OR MIT 220, MIT 81, Unicode-3.0 18, MIT OR Unlicense 11, MPL-2.0 5, và các loại cho phép khác (BSD, ISC, Zlib, Apache-2.0).

**Giấy phép cần chủ xem xét:**
1. **MPL-2.0 x5** (`cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext`, `selectors`): copyleft theo tệp. Dùng nguyên bản không sửa, liên kết tĩnh thì chỉ cần giữ NOTICE và chỉ ra nơi lấy mã nguồn. Nếu cần chắc chắn thì hỏi luật sư.
2. **CDLA-Permissive-2.0** (`webpki-roots` 0.26.11 và 1.0.12): dữ liệu gốc chứng chỉ Mozilla, cho phép nhưng cần giữ thông báo.
3. **Unicode-3.0** (18 crate, kèm 3 crate "(Apache-2.0 OR MIT) AND Unicode-3.0"): yêu cầu kèm thông báo bản quyền, NOTICE đã gộp.
4. **npm gốc `recorder-live-translate-v3@3.0.5` ghi `UNLICENSED`** trong `package.json` trong khi có tệp LICENSE ghi MIT: hai chỗ mâu thuẫn, chủ chốt một.
5. Văn bản gốc giấy phép ICU4X trong NOTICE có chứa ký tự em dash. Giữ nguyên vì là văn bản pháp lý nguyên văn của bên thứ ba, ngoại lệ so với quy tắc không dùng em dash. Nếu chủ muốn bỏ hẳn thì phải sửa ở bước sinh tệp.

## Kết quả các cổng (đầu ra thật)

```
cargo clippy -D warnings (cả workspace)
    Checking rlt-ai v3.0.5 (/Volumes/Node/rlt-truoc-ban-1/crates/rlt-ai)
    Checking rlt-quick v3.0.5 (/Volumes/Node/rlt-truoc-ban-1/crates/rlt-quick)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.13s
EXIT=0   (0 dòng warning)

cargo test --workspace
tổng cộng các dòng "test result": 1361 passed, 0 failed   EXIT=0

cargo check -p rlt-app --release
    Finished `release` profile [optimized] target(s) in 1m 23s   (0 unused_mut)

npm run test:unit
ℹ tests 194   ℹ pass 194   ℹ fail 0   ℹ skipped 0

npx playwright test   (chromium + chromium-win)
  204 skipped
  629 passed (1.2m)
EXIT=0
(lần chạy đầu có 1 test đỏ do chữ ghi chú trùng nhãn, đã sửa ở 10b3c59; known-bugs P-02, P-06 đỏ ở lần đầu nhưng xanh ở lần chạy cuối, không đổi mã liên quan)

npm run check:caps
OK: 99 lenh goi tu api.ts, 99 nam trong manifest va deu duoc cap quyen
... (các dòng OK khác, đều OK)

npm run scan:i18n
Quet 119 tep trong src/ (bo qua locales, i18n)
So chuoi cung tim thay: 0
```

## Chưa kiểm chứng
- Bàn phím thật và độ dễ đọc ở alpha 0,72 trên Windows/macOS thật. Test chạy trên Chromium với lớp Tauri giả, không phải WebView2/WebKit.
- Bộ cài có thật sự chép `NOTICE.txt` vào gói: chưa build bộ cài, chỉ mới cấu hình `bundle.resources`.
- Đường `retry_javis` có `ActiveGuard` nhưng chưa có test riêng, test chỉ phủ đường `ask`.
- Hai lần đỏ ban đầu ở `known-bugs` P-02, P-06 tôi coi là chập chờn vì lần chạy cuối xanh và không đụng mã liên quan; chưa chạy lại trên `origin/main` để so.
- Mục tiêu sau: chủ thử tay thanh công cụ phụ đề bằng bàn phím, xem NOTICE và quyết các giấy phép ở trên, duyệt merge.
