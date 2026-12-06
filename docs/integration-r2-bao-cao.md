# Báo cáo tích hợp vòng 2: nhánh `integration/v3-r2`

> **CHƯA qua reviewer vòng 2.** Hai bản dựng dưới đây là bản test không ký, chỉ để chủ thử trên máy thật. Không phải bản phát hành. Chưa merge vào `main`, chưa tag, chưa xóa nhánh nào.

- Nhánh: `integration/v3-r2` (worktree `projects/rlt-integration-r2`).
- Commit dựng bản test: **`74678ac`** (`74678ac02369edc4e12a76694508f5311fb90ef4`). Commit chứa báo cáo này đến sau và chỉ thêm file docs, không đổi mã.
- Phiên bản ứng dụng: 3.0.5.

## 1. Sửa F-1 (loopback kiểm theo tiền tố chuỗi)

Lỗi: hàm phân loại đích kết nối của đồng bộ Javis coi `127.evil.com` là loopback, nên token bị gửi rõ qua http.

Cách sửa (`crates/rlt-features/src/javis_sync.rs`, commit `a3655fb` và `a951a88` trên `feat/javis-sync`):

- `host_class` nhận host đã phân tích của crate `url` (IP thật hoặc tên miền). Loopback chỉ gồm 127.0.0.0/8, `::1` và đúng chữ `localhost`. Tên miền như `127.evil.com` là tên miền thường, không còn là loopback.
- Crate `url` chuẩn hóa `0x7f.1` thành `127.0.0.1`, nên thêm `raw_host()` lấy chữ host người dùng gõ. Nếu đích là IPv4 qua http mà chữ gõ khác dạng chuẩn `a.b.c.d` thì trả `Insecure`. Vì vậy `0x7f.1`, `127.1` và dạng số thập phân bị chặn.
- `http://127.0.0.1@evil.com` bị từ chối ở bước userinfo (lỗi `Url`).
- LAN (10/8, 172.16/12, 192.168/16, link-local, `.local`) chỉ qua khi người dùng đã xác nhận (AC-83.2).

Các đầu vào bắt buộc từ chối, đã có test:

| Đầu vào | Kết quả |
|---|---|
| `http://127.evil.com` | từ chối (không phải loopback) |
| `http://127.0.0.1.evil.com` | từ chối |
| `http://0x7f.1` | từ chối (`Insecure`) |
| `http://127.0.0.1@evil.com` | từ chối (`Url`, có userinfo) |
| `http://localhost`, `http://127.0.0.1`, `http://[::1]` | cho phép |
| LAN, chưa xác nhận | từ chối; đã xác nhận thì cho phép |

Test mới: `endpoint_loopback_la_ip_that_khong_phai_tien_to_chuoi`, `endpoint_lan_chi_khi_da_xac_nhan`. Chạy `cargo test -p rlt-features endpoint`:

```
test javis_sync::tests::endpoint_rules ... ok
test javis_sync::tests::endpoint_lan_chi_khi_da_xac_nhan ... ok
test javis_sync::tests::endpoint_loopback_la_ip_that_khong_phai_tien_to_chuoi ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 32 filtered out
```

### Rà mọi chỗ dùng hàm tương tự

| Chỗ dùng | Kết luận |
|---|---|
| Đồng bộ Javis (`javis_sync::endpoint_url`, gọi ở `save_config`, worker gửi, `test_connection`, `session/javis.rs`) | Đây là nơi duy nhất dùng `host_class`. Đã sửa. |
| Hỏi AI qua Javis (đường token) | Không nằm trong nhánh này. |
| Drive (`drive_google.rs:284`, `:652`) | Chỉ dùng hằng `http://127.0.0.1` làm địa chỉ nhận OAuth, không đọc đầu vào người dùng, không dùng hàm này. Không cần sửa. |
| Ollama / endpoint tương thích (`rlt-ai::compat::is_loopback`, gọi từ `settings.rs:131,159`) | Dùng phân tích IP thật, không so tiền tố chuỗi, không bị lỗi F-1. Đã thêm test `loopback_khong_bi_danh_lua_boi_ten_mien_hay_userinfo` (`127.evil.com`, `127.0.0.1.evil.com`, userinfo). Lưu ý: ở đường này `http://0x7f.1` vẫn là loopback vì crate `url` đổi nó thành 127.0.0.1 thật; chỉ đồng bộ Javis chặt hơn. Đây là máy cục bộ thật nên không rò token. Không đổi hành vi. |

## 2. Các phát hiện rẻ đã sửa

| Mã | Nội dung | Cách sửa |
|---|---|---|
| B-2a | Race ở `AskAiPopup.svelte`: đổi phiên giữa các `await` làm kết quả cũ ghi đè trạng thái mới | `open(id)` chụp `sid` và `id`, kiểm `stale()` sau mỗi `await` (listMessages, docListAttached, loadSes). Commit `70e6b07`. Không có test tự động (khó mô phỏng race); đã chạy lại toàn bộ Playwright. |
| Chuỗi lặp | "Credential Manager or Credential Manager" | Nguyên nhân: trên Windows `platformize()` đổi "Keychain" thành "Credential Manager", mà bản gốc đã viết "Keychain or Credential Manager". Sửa `set.javis.token.note` ở `en.json`, `pt-PT.json` chỉ còn "Keychain". Thêm test trong `src/lib/platform.test.ts` kiểm không chuỗi nào sau `platformize` chứa "Credential Manager" hai lần. |
| F-02 | Ngắt kết nối: lỗi xóa token không được chặn xóa DB, và ngược lại | Hàm `disconnect_all` xóa token trước rồi luôn thử cả hai bước; báo `javis.keychain` nếu token lỗi, ngược lại `javis.storage`. 3 test đơn vị. |
| F-03 | Token nằm trong header không đánh dấu nhạy cảm | `Authorization: Bearer ...` đặt `set_sensitive(true)`; giá trị không hợp lệ trả `Network(Other)` thay vì panic. |
| F-06 | Xóa hàng đợi không xóa sạch vết trên đĩa | `PRAGMA secure_delete=ON` trước khi xóa trong `disconnect`; test kiểm `secure_delete` bằng 1. |

### Phát hiện không sửa và lý do

- F-04, F-05, F-07, F-08, F-09, F-10, F-11: mức thấp hoặc chỉ ghi nhận. Đề bài nói không đổi hành vi ngoài danh sách.
- F-5 (phiên kẹt chỉ được dọn lúc khởi động): reviewer ghi "không bắt buộc". Bỏ qua.
- F-2 (cờ xác nhận LAN lưu bền): cần chủ quyết định, không bắt buộc ở vòng này. AC-83.2 đã thỏa bằng xác nhận lúc lưu.
- Thu hồi token ở máy chủ: việc của chủ, không làm.

## 3. Lịch sử merge (đều là merge commit)

```
74678ac style: clippy manual_pattern_char_comparison trong raw_host
70e6b07 fix(hoi-ai): open() bo ket qua cu khi doi phien giua cac await (B-2a)
a04b348 merge: feat/javis-sync (kem sua F-1, F-02, F-03, F-06)
c0821a7 merge: feat/hoi-ai-nhieu-session
e7aa6f0 merge: db/v19
b594cc1 merge: test/integration-123-codeximg
```

Ghi chú: `feat/javis-sync` được merge thêm để bản sửa F-1 nằm trong nhánh tích hợp. Hai commit `a3655fb`, `a951a88` của nó mới chỉ commit cục bộ, **chưa push**. Hai nhánh `integration/v3-r2` và `test/win-build-integration-r2-74678ac` đã push lên `origin`.

### Cách giải xung đột

- `src/locales/en.json`, `pt-PT.json`: giữ cả hai phía (thêm dấu phẩy sau dòng cuối của phía HEAD). 1320 khóa, không trùng.
- `test/e2e/tauri-mock.ts`: giữ `ses_consented: sesConsentOf(p)` và `accepts_images: !(p === "claude_cli" || p === "antigravity_cli")` (Codex nhận ảnh).
- `capabilities/ask-ai.json`: tự gộp đúng. Có 5 quyền `allow-ai-ses-*`, giữ nguyên quyền tài liệu và ảnh đã duyệt (D-4), không có lệnh javis. `capabilities/main.json` giữ `allow-javis-*`.
- Migration: khối V17, V18, V19 theo đúng thứ tự trong `docs/schema-v3.sql`.
- `src/screens/Settings.svelte`: git tự gộp, không phát sinh xung đột văn bản; tab Javis và phần session phụ cùng có mặt, test Playwright của cả hai đều qua.

## 4. Kiểm migration V15 đến V19 trên bản sao dữ liệu thật

Máy này chỉ có CSDL thật ở **V14** (không có V15), nên lấy bản sao V14 (2687 dòng, 45 bảng) và chạy V15 đến V19 liên tiếp.

Cách 1, chạy các khối migration bằng script (`/tmp/rlt-r2-mig/mig_real.py`):

```
user_version ban dau: 14 | so bang: 45 | tong dong: 2687
  sau V15: user_version=15 foreign_key_check=0 dong
  sau V16: user_version=16 foreign_key_check=0 dong
  sau V17: user_version=17 foreign_key_check=0 dong
  sau V18: user_version=18 foreign_key_check=0 dong
  sau V19: user_version=19 foreign_key_check=0 dong
integrity_check: ok
foreign_key_check cuoi: []
Bang moi: ai_conversation_documents, ai_conversation_sessions, ai_documents,
          ai_message_documents, ai_message_sessions, javis_sync_blocks, session_speakers
```

Số dòng của mọi bảng cũ không đổi. Ngoại lệ duy nhất là `schema_migrations` (5 lên 10), đúng vì đó là nhật ký migration và có thêm 5 dòng cho V15 đến V19.

Cách 2, chạy qua `Store::open` thật của ứng dụng (một test tạm, đã xóa):

```
user_version after Store::open = 19
foreign_key_check rows = 0
sessions = 25
caption_lines = 791
ai_conversations = 8
ai_messages = 38
screen_captures = 13
session_syncs = 25
sync_jobs = 9
```

## 5. Kết quả kiểm thử trên `74678ac`

Nhật ký đầy đủ nằm ở `/tmp/rlt-r2-logs/` (mất khi khởi động lại máy); phần trích dưới đây là kết quả thật.

### `cargo clippy --workspace --all-targets -- -D warnings`

```
    Checking rlt-quick v3.0.5
    Checking rlt-ai v3.0.5
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.76s
EXIT=0
```

Lần chạy đầu bắt lỗi `manual_pattern_char_comparison` ở `javis_sync.rs`; đã sửa bằng `.split(['/', '\\', '?', '#'])`, chạy lại sạch.

### `cargo test --workspace`

```
EXIT=0
55 nhom ket qua: 1254 passed, 0 failed, 6 ignored
```

6 test bị bỏ qua là test cần Codex thật (4 `real_codex`) và 2 test đo thời gian (`measure_app_latency`, `s9_do_thoi_gian_prepare_chat`), bỏ qua từ trước.

### `npm run scan:i18n`

```
Quet 114 tep trong src/ (bo qua locales, i18n)
So chuoi cung tim thay: 0
```

### `npm run check:caps`

```
OK: 99 lenh goi tu api.ts, 99 nam trong manifest va deu duoc cap quyen
OK: quyen cap nhat chi o capabilities/main.json (cua so main), khong cap updater:* / process:*
OK: ask-ai chi co 7 quyen tai lieu can cho upload/xem/gan, khong co quyen thong ke/xoa/thu hoi
OK: ask-ai chi co 3 quyen anh (them, go, dong y gui anh), khong clipboard/fs/shell/dialog/http; ...
OK: ask-ai chi co 5 quyen session phu; thu hoi dong y gui session chi o main
```

### `npm run test:unit`

```
ℹ tests 165
ℹ pass 165
ℹ fail 0
```

### Playwright đầy đủ (chromium và chromium-win)

```
  204 skipped
  575 passed (1.1m)
EXIT=0
```

204 test bị bỏ qua đều là ảnh chụp màn hình `ux-shots.spec.ts` ở dự án chromium (cấu hình sẵn). Chromium qua 524, chromium-win qua 49. Nhóm tab Javis: 12 qua.

## 6. Hai bản dựng test (không ký)

| Hệ | Tệp | SHA-256 |
|---|---|---|
| Windows x64 (NSIS) | `projects/recorder-live-translate/builds/windows/Recorder-Live-Translate-win-3.0.5-test-integration-r2-74678ac-setup.exe` | `b5773e69343b1ed4f46f3470515a126650fda0691ae665a492745d406954434f` |
| macOS arm64 | `projects/recorder-live-translate/builds/mac/Recorder-Live-Translate-mac-3.0.5-test-integration-r2-74678ac-arm64.zip` | `421455b64820153ad65df50aecb74d7e5ced2121c3da82c97fcb84a96339247a` |

Mỗi tệp có một tệp `.sha256` kèm bên cạnh.

- Windows: dựng bằng GitHub Actions `win-test-build` (run 47554066707, nhánh `test/win-build-integration-r2-74678ac`, không tag). Nhật ký xác nhận checkout đúng `ref: 74678ac02369edc4e12a76694508f5311fb90ef4`. Không ký số nên SmartScreen sẽ cảnh báo.
- macOS: dựng cục bộ bằng `cargo tauri build --target aarch64-apple-darwin --bundles app --config '{"bundle":{"createUpdaterArtifacts":false}}'`, rồi ký ad-hoc (`codesign --force --deep -s -`, `Signature=adhoc`) và nén bằng `ditto`. Lần đầu mở cần chuột phải chọn Mở hoặc gỡ cờ cách ly (`xattr -dr com.apple.quarantine`). Có một cảnh báo biên dịch `unused_mut` ở `update.rs:129` (có từ trước, không phải lỗi).

### Cờ tính năng

- Codex CLI và gửi ảnh Codex (`CODEX_IMAGES`): **đã bật mặc định** trong nhánh này, không cần cấu hình thêm.
- Công tắc đồng bộ Javis: **tắt mặc định** và là cài đặt lúc chạy (cần token và máy chủ thật), nên không thể bật sẵn trong bản test. Muốn thử thì bật trong Cài đặt, tab Javis. `save_config` mặc định là no-op, công tắc vẫn tắt cho đến khi người dùng bật.
- Hỏi AI qua Javis (đường token) chưa nằm trong nhánh này.

## 7. Việc còn lại cho chủ

1. Thu hồi/xoay token ở phía máy chủ Javis (việc của chủ, đã nêu ở phần phạm vi).
2. Thử cả hai bản dựng trên máy thật (Windows x64 và Mac arm64). Chưa có ai chạy bản Windows; chưa mở bản Mac sau khi ký ad-hoc.
3. Chạy reviewer vòng 2 trên `74678ac`.
4. Quyết định có push `feat/javis-sync` (`a3655fb`, `a951a88`) hay không.
5. Chưa có CSDL thật V15 trên máy này; kiểm migration dựa trên bản sao V14. Nếu chủ có bản V15 thật thì nên thử thêm một lần.
