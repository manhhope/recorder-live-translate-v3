# Đăng nhập Google: server đổi code, bí mật chỉ nằm ở server (nhánh feat/google-server-exchange)

Nhánh `feat/google-server-exchange`, xếp chồng trên `feat/google-id-token` (commit `bc0042d`). Chưa merge, chưa tag, chưa push. Cờ `blocked_v1` vẫn BẬT: mặc định `true` ở `server/src/config.rs`, dòng đó không đổi trong diff; có hai test khóa điều này (`defaults_keep_blocked_v1_on_and_use_the_single_client_id`, `defaults_keep_blocked_v1_on_and_no_secret`).

## Kết luận ngắn

- Code và test xong. `cargo test --workspace`: **1483 đạt, 0 lỗi, 6 bỏ qua** (các test `#[ignore]` có sẵn). `cargo clippy --workspace --all-targets`: **0 cảnh báo**.
- Client không còn đường nào đọc hay gửi `client_secret`, và `client_secret_required` không còn trong client (grep ở mục dưới).
- **Đăng nhập thật CHƯA thử đủ vòng.** Lý do: worker chạy không giao diện, không có người bấm đồng ý trên trình duyệt Google. Bù lại có một bước thật với Google đã chạy (xem "Đã thử với Google thật").

## Đã làm

1. **Endpoint mới `POST /v1/auth/google/exchange`** (`server/src/google_exchange.rs`, `server/src/http.rs`). App gửi `code`, `code_verifier`, `redirect_uri` loopback và `nonce`. Server gọi `https://oauth2.googleapis.com/token` với `client_id` và bí mật, rồi kiểm ID token (RS256, `iss`, `aud`, `exp`, `nonce`, `email_verified`) bằng bộ kiểm sẵn có. Trả về `{"id_token": ...}`. App sau đó gửi token này vào `/v1/auth/google` như cũ, nên điều khoản, giới hạn thiết bị và xóa tài khoản không đổi.
2. **Nguồn bí mật** (`server/src/config.rs`): biến `RLT_GOOGLE_CLIENT_SECRET`, hoặc đường dẫn file ở `RLT_GOOGLE_CLIENT_SECRET_FILE`. File phải `chmod 600` trên unix, quá rộng hoặc không đọc được là lỗi dừng khi khởi động. Không có bí mật thì `google_login_ready()` là sai: `/v1/auth/nonce` và `/v1/auth/google/exchange` trả 503 `idp_not_configured`, server không gọi Google.
3. **Không lộ bí mật**: kiểu `Secret` có `Debug` luôn in `Secret(***)`. Hàm `redact()` che bí mật dạng thường, dạng urlencoded và dạng JSON-escaped trước khi lỗi nào được ghi hay trả về. Nhật ký truy cập chỉ có "METHOD PATH STATUS". Thông báo lỗi trả cho app là cố định, không chứa nội dung Google.
4. **Chặn lạm dụng**: mỗi nonce chỉ đổi code tối đa 3 lần (lần thứ 4 trả 429). `redirect_uri` phải là loopback `127.0.0.1`. `code_verifier` phải đúng định dạng PKCE. URL token không cấu hình được qua biến môi trường (chỉ gán bằng code để test, và http chỉ cho `127.0.0.1` ở bản debug).
5. **Client** (`crates/rlt-account/src/client.rs`, `lib.rs`): bỏ lệnh gọi trực tiếp Google, bỏ `GOOGLE_TOKEN`, `classify_token_error`, `LoginFlow.client_id` / `token_endpoint`, bỏ biến thể `ClientSecretRequired`. Client chỉ POST sang server. Bản release bắt buộc `api_base` là https. Lỗi 502 từ server (bí mật sai) được dịch thành `AccountError::Config` cho app, không kèm chi tiết.
6. **Google giả để test** (`server/tests/common/mock_google.rs`): máy chủ TCP loopback giả `/token` và JWKS, ký ID token bằng khóa RSA thử, ghi lại bí mật server đã gửi (`secret_seen`) để test đối chiếu mà không đặt chữ `client_secret` trong crate client.

## Test mới

- `server/tests/google_exchange.rs`: 13 test (tính cả hàm trợ giúp là 17 hàm). Gồm: thành công (Google giả nhận đúng bí mật, server trả token đã kiểm), sai bí mật (lỗi cấu hình, không lặp lại bí mật), sai code (`invalid_grant`, không lặp lại bí mật), thiếu bí mật (từ chối, không gọi Google), ID token từ Google vẫn bị kiểm đầy đủ trước khi trả, đầu vào sai định dạng không tới được Google, một nonce chỉ đổi tối đa 3 lần, đường HTTP hoạt động và nhật ký lẫn thân phản hồi không chứa bí mật, đường HTTP không có bí mật trả 503, `Debug` của `Secret` và `Config` giấu giá trị, đọc file bí mật (cắt khoảng trắng, lỗi không chứa giá trị), `redact()` che mọi dạng mã hóa, mặc định giữ `blocked_v1` và không có bí mật.
- `crates/rlt-account/tests/server_exchange.rs`: 5 test đầu-cuối từ client thật qua server thật tới Google giả: thành công, sai code, sai bí mật server (app chỉ thấy lỗi cấu hình, không rò), thiếu bí mật (`start_login` từ chối), `aud` sai không đăng nhập.
- Test cũ sửa tối thiểu: `crates/rlt-account/tests/flow.rs` (khớp `POST /v1/auth/google ` có dấu cách để không bắt nhầm đường exchange), `server/tests/account.rs` và `idtoken_rs256.rs` (đặt `Secret` thử ở nơi đường Google thật gọi `new_nonce`).

Một lỗi của chính test mới đã được sửa: `client_sends_code_...` treo vì khóa `hits` hai lần (khóa giữ rồi gọi `secret_seen` khóa lại). Đã bỏ khóa dư, không đụng mã sản phẩm.

## Kết quả `cargo test --workspace` (chạy thật)

Tổng cộng các dòng `test result`: 1483 đạt, 0 lỗi, 6 bỏ qua. Nhóm liên quan:

```
rlt-account  unittests          5 passed
rlt-account  tests/flow.rs      25 passed
rlt-account  tests/server_exchange.rs   5 passed
rlt-account-server unittests    10 passed
rlt-account-server tests/account.rs     18 passed
rlt-account-server tests/google_exchange.rs   13 passed
rlt-account-server tests/http.rs        5 passed
rlt-account-server tests/idtoken_rs256.rs     19 passed
rlt-account-server tests/lease.rs       18 passed
```

## Kết quả clippy

`cargo clippy --workspace --all-targets`: 0 cảnh báo, 0 lỗi (đã sửa cảnh báo `type_complexity` trong test mới bằng `type Hits`).

## Bằng chứng grep: không còn `client_secret` ở phía client

```
$ grep -rniE "client_secret|ClientSecret|oauth2\.googleapis|secret_required" crates/rlt-account src-tauri/src/account
(không có kết quả)
```

Ở `src` chỉ còn các dòng của **tính năng Google Drive BYOK** (người dùng tự nhập client của họ), không liên quan đăng nhập:

```
src/locales/en.json:570-571, src/locales/pt-PT.json:570-571  (chữ "set.drive.clientsecret")
src/screens/DriveTab.svelte:11,54,55,169,171                 (ô nhập client secret của Drive)
src/lib/api.ts:153-154                                       (driveSaveClientConfig)
```

Ngoài ba chỗ trên, `crates/rlt-features/src/drive_google.rs`, test của nó và `src-tauri/src/session/{records.rs,mod.rs}` (`BUILTIN_DRIVE_CLIENT_SECRET`) cũng chứa `client_secret`. Đó là tính năng Drive có từ trước, dùng một client OAuth khác, nằm ngoài phạm vi nhiệm vụ này, nên tôi không đụng. Nếu chủ muốn đưa cả Drive về server thì là một việc riêng.

## Đã thử với Google thật

File `/Volumes/Node/JavisOS/.google-oauth-secret` đã có (35 byte, quyền `-rw-------`). Tôi không đọc giá trị ra màn hình hay ghi vào đâu.

- Chạy server thật cục bộ với `RLT_GOOGLE_CLIENT_SECRET_FILE` trỏ vào file đó: khởi động báo `google_login=san_sang`.
- Gọi `/v1/auth/nonce` rồi `/v1/auth/google/exchange` với một mã giả. Server gọi Google thật; Google trả `invalid_grant`, server trả 400 `invalid_grant`. Nếu client_id hoặc bí mật sai, Google sẽ trả `invalid_client`, nên kết quả này cho thấy **bí mật trong file khớp với client ID Desktop**. Nhật ký server không chứa bí mật (đếm `GOCSPX` trong nhật ký = 0).
- **Chưa làm:** đăng nhập thật đủ vòng (mở trình duyệt, chọn tài khoản, đồng ý, nhận mã thật, đổi ra ID token, tạo tài khoản). Cần một người có trình duyệt bấm đồng ý; worker không làm được.

## Việc của chủ

1. Chạy server với bí mật: `RLT_GOOGLE_CLIENT_SECRET_FILE=/Volumes/Node/JavisOS/.google-oauth-secret` (giữ `chmod 600`; server dừng khi quyền rộng hơn). Bản release cần thêm `RLT_ACCOUNT_PEPPER`.
2. Trên máy có trình duyệt, đăng nhập thật một lần bằng tài khoản test. Khi chạy ở môi trường thật, `api_base` của app phải là https.
3. Duyệt diff, tự quyết merge và tag; gỡ `blocked_v1` khi mở tính năng.
4. Quyết định có đưa Drive BYOK về server hay giữ nguyên (đề xuất, không tự làm).

## File

- Mới: `server/src/google_exchange.rs`, `server/tests/google_exchange.rs`, `server/tests/common/mock_google.rs`, `crates/rlt-account/tests/server_exchange.rs`, `docs/google-server-exchange-bao-cao.md`
- Sửa: `Cargo.lock`, `crates/rlt-account/Cargo.toml`, `crates/rlt-account/src/client.rs`, `crates/rlt-account/src/lib.rs`, `crates/rlt-account/tests/flow.rs`, `server/src/config.rs`, `server/src/http.rs`, `server/src/lib.rs`, `server/src/main.rs`, `server/src/service.rs`, `server/tests/account.rs`, `server/tests/idtoken_rs256.rs`
