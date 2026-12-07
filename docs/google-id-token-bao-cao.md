# Đăng nhập Google: xác minh ID token RS256 phía server (nhánh feat/google-id-token)

Nhánh `feat/google-id-token`, tách từ `feat/tai-khoan-khung`. Chưa merge, chưa tag. Cờ `blocked_v1` vẫn BẬT (mặc định `true` trong `server/src/config.rs`, không nằm trong phần diff; có test `defaults_keep_blocked_v1_on_and_use_the_single_client_id`).

## Kết luận ngắn

- Phần code và test đã xong và đạt. `cargo test --workspace`: 1460 test đạt, 0 lỗi. `cargo clippy --workspace --all-targets`: 0 cảnh báo.
- **Điểm dừng cần chủ quyết:** Google đòi `client_secret` khi đổi code ở client ID Desktop này. Gọi thử endpoint `https://oauth2.googleapis.com/token` không kèm secret, Google trả 400 `invalid_request`, "client_secret is missing." Không có secret nào được thêm hay đoán. Code dừng đúng chỗ này và trả mã lỗi `client_secret_required`.
- **Đăng nhập thật CHƯA thử.** Lý do: worker chạy không giao diện nên không mở trình duyệt đăng nhập tay được, và luồng đổi code cũng sẽ dừng ở `client_secret_required` vì chưa có secret.

## Đã làm

1. **Luồng trình duyệt**: dùng trình duyệt hệ thống, máy chủ loopback `127.0.0.1` cổng ngẫu nhiên, PKCE S256, `state`, `nonce`, scope chỉ `openid email` (`crates/rlt-account/src/client.rs`, `oauth.rs`). Khung này đã có từ nhánh trước; lượt này bỏ đường đọc secret từ biến môi trường `RLT_GOOGLE_CLIENT_SECRET` và thêm phân loại lỗi `client_secret_required`.
2. **Client ID một chỗ**: hằng `GOOGLE_DESKTOP_CLIENT_ID` trong `server/src/config.rs`. Server trả nó cho app qua `/v1/auth/nonce`. `grep -rln 982827538530` (bỏ `target`, `.git`, `node_modules`) chỉ ra đúng `server/src/config.rs`. Biến `RLT_GOOGLE_CLIENT_ID` vẫn ghi đè được khi chạy.
3. **Xác minh ID token đầy đủ ở server** (`server/src/jwks.rs` mới, `server/src/idtoken.rs`, `service.rs`):
   - Chữ ký RS256 kiểm bằng `ring` theo JWKS Google (`https://www.googleapis.com/oauth2/v3/certs`). Chỉ nhận `alg` đúng bằng `RS256`.
   - Cache theo `Cache-Control: max-age` (kẹp 60 giây đến 24 giờ, mặc định 1 giờ).
   - Xoay khóa: gặp `kid` lạ thì tải lại đúng một lần, tối đa một lần mỗi 60 giây; sau khi tải, khóa cũ không còn trong bộ thì bị bỏ.
   - Không tải được JWKS thì không bao giờ chấp nhận token (trả `Unavailable` 503).
   - Kiểm `iss` (cả hai dạng của Google), `aud` = client ID, `exp`, `email_verified`, `nonce`.
4. **Test đơn vị** (`server/tests/idtoken_rs256.rs`, 19 test, token giả ký bằng khóa RSA thử): hợp lệ, hai dạng iss, hết hạn, sai aud, client ID cấu hình rỗng, sai iss, sai chữ ký, `alg none`, HS256 ký bằng modulus công khai (tấn công nhầm thuật toán), nhà cung cấp giả tắt trên đường thật, email chưa xác minh và nonce lệch, `kid` thiếu hoặc lạ, token sai định dạng, cache giữa các lần kiểm, hết hạn cache thì tải lại, xoay khóa, JWKS không với tới được, đăng nhập đầy đủ qua service, mặc định giữ `blocked_v1`. Thêm 2 test trong `client.rs` cho phân loại lỗi secret.
5. **Một test cũ phải sửa** (`server/tests/account.rs`, `without_fake_idp_nothing_is_accepted`): trước kỳ vọng mã `idp_unavailable` (vì chữ ký Google chưa nối). Nay token HS256 giả bị từ chối bằng `invalid_token`. Token vẫn bị từ chối, không có gì nới lỏng.

## File đã đổi

- Mới: `server/src/jwks.rs`, `server/tests/idtoken_rs256.rs`, `docs/google-id-token-bao-cao.md`
- Sửa: `Cargo.lock`, `server/Cargo.toml` (thêm phụ thuộc cho `ring`), `server/src/config.rs`, `server/src/idtoken.rs`, `server/src/lib.rs`, `server/src/service.rs`, `server/tests/account.rs`, `crates/rlt-account/src/client.rs`, `crates/rlt-account/src/lib.rs`

## Việc chủ cần quyết

1. Google đòi `client_secret` cho client Desktop này. Chọn một: (a) đưa secret (với client Desktop Google coi nó không thật sự bí mật, nhưng vẫn phải chủ quyết đặt ở đâu, ví dụ phía server đổi code); (b) chọn cách khác (ví dụ client ID loại khác, hoặc để server đổi code). Worker không tự đoán.
2. Đăng nhập thật một lần bằng tài khoản test của chủ, sau khi có quyết định ở mục 1.
3. Duyệt diff, rồi tự quyết merge hoặc tag; gỡ `blocked_v1` khi mở tính năng.

## Output `cargo test --workspace` (chạy thật, exit 0)

Tổng hợp: `grep "^test result"` cộng lại cho 1460 đạt, 0 lỗi. Các nhóm liên quan:

```
     Running unittests src/lib.rs (target/debug/build/rlt-account/8eb445e9b276f9bb/out/rlt_account-8eb445e9b276f9bb)
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/flow.rs (target/debug/build/rlt-account/dcfe405ca4753791/out/flow-dcfe405ca4753791)
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.52s
     Running unittests src/lib.rs (target/debug/build/rlt-account-server/bc89ab0dc5c9aa74/out/rlt_account_server-bc89ab0dc5c9aa74)
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests src/main.rs (target/debug/build/rlt-account-server/fcd5bb20199fa1f7/out/rlt_account_server-fcd5bb20199fa1f7)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running tests/account.rs (target/debug/build/rlt-account-server/aab7c282f19f54f6/out/account-aab7c282f19f54f6)
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
     Running tests/http.rs (target/debug/build/rlt-account-server/ae63f659e9e547c4/out/http-ae63f659e9e547c4)
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
     Running tests/idtoken_rs256.rs (target/debug/build/rlt-account-server/4f7fd95f7915e78b/out/idtoken_rs256-4f7fd95f7915e78b)
test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
     Running tests/lease.rs (target/debug/build/rlt-account-server/1c6f78c306fe36fa/out/lease-1c6f78c306fe36fa)
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
```

Dòng `bad: ExitStatus(...) Rust cannot catch foreign exceptions` trong output là do test `panel_real_window` cố ý chạy tiến trình con lỗi; test đó in `panel_real_window: ok`.

## Output `cargo clippy --workspace --all-targets` (chạy thật, exit 0, 0 cảnh báo)

```
    Checking osakit v0.3.1
    Checking tray-icon v0.25.1
    Checking tauri-runtime v2.12.2
    Checking tauri-runtime-wry v2.12.3
    Checking tauri-plugin-single-instance v2.5.5
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 49.36s
```
