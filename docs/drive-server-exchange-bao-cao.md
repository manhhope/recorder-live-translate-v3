# Drive: đổi code và làm mới token ở server, app không giữ client secret (nhánh feat/drive-server-exchange)

Nhánh `feat/drive-server-exchange`, xếp chồng trên `feat/google-hardening` (commit `8c14c77`). Chưa merge, chưa tag, chưa push. Chưa tạo client Google nào, chưa đọc file bí mật thật nào của chủ. Mục "Chưa kiểm chứng" nói rõ điều gì chưa chạy được.

## Kết luận ngắn

- Server có hai đường mới: `POST /v1/drive/exchange` (đổi code lấy token) và `POST /v1/drive/refresh` (làm mới access token). Client secret của Drive chỉ nằm ở server, đọc từ biến môi trường hoặc file chmod 600, dùng đúng kiểu `Secret` che giá trị của đăng nhập Google.
- App không còn `option_env!("RLT_DRIVE_BUILTIN_CLIENT_SECRET")` (`src-tauri/src/session/mod.rs`), không còn dòng `rerun-if-env-changed` tương ứng trong `src-tauri/build.rs`, không còn `with_builtin_client_secret` trong `crates/rlt-features`.
- Hai đường này **không đòi đăng nhập**, vì người dùng BYOK không có tài khoản Sayboth vẫn dùng Drive. Đó là vấn đề thiết kế chính, xử lý ở mục 2.
- Cái còn lại trong client là đường **người dùng tự dán Client ID và secret của chính họ** (Cài đặt, Nâng cao). Đường đó đi thẳng tới Google, không qua server, secret của họ không rời máy họ. Khác hẳn secret của chủ nhúng lúc build (mục 1).
- Test: `cargo test --workspace` **1527 đạt, 0 lỗi, 6 bỏ qua** (72 bộ test). `cargo clippy --workspace --all-targets -- -D warnings`: exit 0, 0 cảnh báo. Playwright đầy đủ trên cổng riêng 4391: **629 đạt, 0 lỗi, 204 bỏ qua**.
- **Chưa thử với Google thật** (worker chạy không giao diện, không có người bấm đồng ý, và chưa có client Drive để thử). Toàn bộ kiểm chứng dùng Google giả trên loopback.

## 1. Hai loại secret: phân biệt rõ

| | Secret của chủ (đã bỏ) | Secret người dùng tự dán (còn) |
|---|---|---|
| Là của ai | Client OAuth Drive do chủ tạo, dùng chung cho mọi người | Client OAuth Drive do chính người dùng tạo trong Google Cloud của họ |
| Nằm ở đâu | Trước: nhúng vào binary lúc build. Nay: chỉ ở server | Kho bí mật của hệ điều hành trên máy người dùng (`SecretKind::DriveClientSecret`) hoặc biến `RLT_DRIVE_CLIENT_SECRET` |
| Ai gọi Google | Trước: app. Nay: server | App, thẳng tới `oauth2.googleapis.com` |
| Rủi ro | Ai tải bản cài về đều trích được secret của chủ | Không có: secret của ai thì nằm máy người đó |

Quy tắc chọn đường trong `GoogleDrive::token_post` (`crates/rlt-features/src/drive_google.rs`): chỉ khi có Client ID dựng sẵn **và** người dùng không dán Client ID lẫn secret nào thì mới qua server. Chỉ cần người dùng dán một trong hai, app đi thẳng Google và không bao giờ gửi secret của họ cho server (test `users_own_client_goes_straight_to_google_...`). Client dựng sẵn mà thiếu địa chỉ server thì báo `drive_exchange_server_missing`, **không** âm thầm quay về gọi Google không secret.

Địa chỉ server lấy từ `AccountApp::api_base()` (cùng nguồn với đăng nhập). Chỉ nhận `https`, hoặc `http` tới loopback để test; có tài khoản, query, fragment hay scheme khác thì bị bỏ (test `plain_http_to_a_remote_server_is_refused`).

## 2. Vấn đề thiết kế: người dùng BYOK không có tài khoản vẫn dùng Drive

Đăng nhập Google thì ràng được vào một nonce server cấp và có giới hạn từng nonce. Drive thì không: người dùng không cần tài khoản Sayboth, nên không có danh tính nào để đòi. Hệ quả: hai đường `/v1/drive/*` là **không xác thực**, và một đường không xác thực mang client secret của chủ có nguy cơ thành proxy mở (ai cũng gọi, dùng client của chủ để đổi code hay làm mới token tùy ý, hoặc dồn tải lên quota Google của chủ).

### Các phương án đã cân

| Phương án | Ưu | Nhược | Kết luận |
|---|---|---|---|
| A. Bắt đăng nhập Sayboth để dùng Drive | Chặn lạm dụng mạnh nhất | Phá luồng BYOK: người không có tài khoản mất Drive | Loại, trái yêu cầu |
| B. Không xác thực, nhưng khóa chặt bằng nhiều lớp (bên dưới) | Giữ BYOK, không cần tài khoản | Không chặn tuyệt đối được kẻ có nhiều IP | **Đã làm** |
| C. B cộng một bậc "đã đăng nhập thì hạn mức cao hơn" | Người dùng thật ít bị ảnh hưởng khi server nằm sau proxy | Cần thêm cơ chế phiên cho Drive, mở rộng phạm vi | Đề xuất làm sau, để chủ quyết |
| D. Dùng thiết bị (device id) làm danh tính | Có danh tính nhẹ | Tự khai, giả được, không thêm an ninh thật | Loại |

### Phương án B: các lớp chống lạm dụng đã làm

1. **Giới hạn tần suất theo IP và toàn cục**, riêng cho từng đường, cửa sổ trượt 60 giây (cùng `NonceLimiter` của `/v1/auth/nonce`, không dùng `clear()`). Mặc định: đổi code 10 mỗi IP và 60 toàn cục; làm mới 30 mỗi IP và 600 toàn cục. Vượt thì trả 429 `rate_limited` kèm `retry_after`, **và Google không bị gọi** (test đếm số lần Google nhận bằng đúng trần). Giới hạn được kiểm **trước** cả việc kiểm đầu vào. Khi chưa cấu hình, yêu cầu bị từ chối trước khi tính vào hạn mức nên không tốn lượt.
2. **`redirect_uri` chỉ nhận `http://127.0.0.1:<cổng>/callback`**: không https, không `localhost`, không host lạ, không đường dẫn khác.
3. **Chỉ nhận đúng `client_id` Drive đã cấu hình** (`RLT_DRIVE_OAUTH_CLIENT_ID`). Client đăng nhập hay id lạ bị từ chối `client_not_allowed` mà không gọi Google. Cấu hình bị từ chối nếu client Drive trùng client đăng nhập.
4. **PKCE bắt buộc**: `code_verifier` phải đúng dạng RFC 7636 (43 đến 128 ký tự), thiếu hay sai dạng thì 400 trước khi gọi Google. Giới hạn của việc này nằm ở mục 6.
5. **Chỉ trả token khi phạm vi cấp đúng bằng `drive.file`**. Đổi code: phạm vi thiếu hay rộng hơn thì 403 `scope_not_allowed` và **không trả token**. Làm mới: nếu Google có trả `scope` thì phải đúng `drive.file`; không trả thì chấp nhận (để không làm hỏng người dùng cũ). Nhờ vậy không dùng client của chủ để lấy token phạm vi rộng.
6. **Danh sách trắng trong phản hồi**: chỉ `access_token`, `refresh_token`, `expires_in`, `token_type`, `scope`. `id_token` và mọi trường lạ của Google bị bỏ.
7. **Không lưu token**: không bảng, không bộ nhớ đệm. Test `server_keeps_no_token_anywhere` đổ toàn bộ CSDL và kiểm không có refresh token, access token, code, secret.
8. **Không ghi nhật ký token hay secret**: nhật ký truy cập chỉ ghi "METHOD PATH STATUS"; lỗi từ Google đi qua `redact()` (cả dạng thường, urlencode, JSON-escape) và cả code lẫn refresh token cũng bị che. Google giả cố tình lặp lại secret, code và refresh token trong `error_description` để chứng minh việc che.
9. **Giới hạn kích thước**: code tối đa 2048 ký tự, refresh token tối đa 2048, không khoảng trắng hay ký tự điều khiển.

### Giới hạn thật của phương án B (nói thẳng)

- **Không chặn được kẻ có nhiều IP.** Hạn mức theo IP chỉ làm chậm kẻ một IP. Kẻ phân tán vẫn bị chặn ở trần toàn cục, nhưng khi đó người dùng thật cũng bị chặn chung (mục "Câu hỏi" số 1).
- **Sau reverse proxy mọi yêu cầu thành một IP**: server dùng `peer` của kết nối, chưa tin `X-Forwarded-For`. Khi đặt sau proxy, hạn mức theo IP biến thành hạn mức toàn cục, nên **trần toàn cục là lớp chặn chính**.
- Kẻ có một refresh token hợp lệ vẫn lấy được access token qua server, nhưng đó là việc họ làm được tự do với Google nếu có secret; ở đây họ cần có sẵn token do Google cấp cho đúng client Drive của chủ, nên server không mở rộng quyền của họ. Server cũng không hề cho phép tạo refresh token mới nếu không có code hợp lệ từ Google.
- Refresh token **đi xuyên qua server** (không lưu). Vì vậy chỉ nên chạy sau `https`; app từ chối `http` tới host không phải loopback.

## 3. Tương thích với người dùng cũ

Refresh token của Google **gắn với client_id đã cấp nó**. Có ba nhóm:

1. **Người dùng đã kết nối bằng client của chính họ** (Client ID và secret tự dán): không đổi gì. Vẫn đi thẳng Google. Không bị ảnh hưởng.
2. **Người dùng đã kết nối bằng client dựng sẵn của chủ, bản cũ có nhúng secret**: refresh token cũ gắn với **client cũ**. Nếu chủ tạo một client Drive **mới** (cách làm khuyến nghị, xem mục 5) và client cũ vẫn còn trên Google Cloud, thì refresh token cũ chỉ làm mới được với client cũ. Server chỉ nhận `client_id` Drive đã cấu hình (client mới), nên làm mới token cũ qua server sẽ ra `invalid_grant`. App coi `invalid_grant` là "chưa kết nối" và xóa token (hành vi có sẵn), người dùng chỉ phải bấm Kết nối lại một lần.
3. **Người dùng mới**: đi qua server từ đầu.

Bí mật cũ thuộc về client cũ nên **không thể** tái dùng cho client mới. Hai hướng cho chủ chọn, mục "Câu hỏi" số 3:

- **Hướng A (làm sẵn, khuyến nghị)**: server chỉ cấu hình một client Drive. Người dùng cũ kết nối lại một lần. Sạch nhất, không giữ lại secret cũ nằm trong các bản cài đã phát tán.
- **Hướng B (không làm, chờ chủ)**: server giữ thêm client cũ để làm mới token cũ. Chưa viết vì cần thêm danh sách client trên server và chủ vẫn phải giữ secret cũ trên server; tệ hơn, secret cũ đã nằm trong các bản cài đã phát hành nên nên coi như đã lộ và nên **thu hồi** (xoay) client cũ trên Google Cloud sau một thời gian. Nếu thu hồi thì Hướng B tự mất ý nghĩa.

Tôi **không biết** bản phát hành thực tế có đặt `RLT_DRIVE_BUILTIN_CLIENT_SECRET` hay không (đã nêu ở báo cáo `google-hardening`). Nếu không từng đặt thì nhóm 2 gần như rỗng và khỏi lo.

## 4. Đã làm gì, ở file nào

Server (`server/`):

- `src/drive_exchange.rs` (mới): `Service::drive_exchange`, `Service::drive_refresh`. Thứ tự kiểm: đã cấu hình (503 `drive_not_configured`) → giới hạn tần suất (429) → khớp `client_id` (400 `client_not_allowed`) → hình dạng đầu vào (400 `invalid_request`) → gọi Google → có `access_token` (nếu không 502 `idp_error`) → kiểm phạm vi (403 `scope_not_allowed`) → danh sách trắng.
- `src/google_exchange.rs`: tách hàm dùng chung (`google_token_form`, `loopback_redirect_ok`, `verifier_ok`, `upstream_error`) để Drive và đăng nhập cùng đi qua một chỗ che bí mật. Hành vi đăng nhập không đổi.
- `src/config.rs`: `drive_client_id`, `drive_client_secret: Option<Secret>`, 4 hạn mức; biến `RLT_DRIVE_OAUTH_CLIENT_ID`, `RLT_DRIVE_OAUTH_CLIENT_SECRET`, `RLT_DRIVE_OAUTH_CLIENT_SECRET_FILE`; `Config::drive_ready()`; `Debug` che secret.
- `src/service.rs`, `src/http.rs`, `src/lib.rs`: hai bộ giới hạn, hai route, khai báo module.
- `README.md`: cách chạy và bảng biến.

Client:

- `crates/rlt-features/src/drive_google.rs`: bỏ `builtin_client_secret`, `with_builtin_client_secret`; thêm `with_exchange_server`, `is_builtin_client`, `token_post`.
- `src-tauri/src/session/mod.rs`: bỏ `BUILTIN_DRIVE_CLIENT_SECRET`, nối `with_exchange_server(AccountApp::api_base())`.
- `src-tauri/src/account/mod.rs`: `api_base` thành `pub(crate)`.
- `src-tauri/build.rs`: bỏ `rerun-if-env-changed=RLT_DRIVE_BUILTIN_CLIENT_SECRET`.
- `crates/rlt-features/Cargo.toml`: thêm `rlt-account-server` vào `[dev-dependencies]` cho test đầu-cuối (không vào bản phát hành).
- `playwright.config.ts`: `PORT` đọc `RLT_E2E_PORT` (mặc định vẫn 4173) để chạy trên cổng riêng. Thay đổi nhỏ ngoài phạm vi chính, ghi để chủ biết.

## 5. Việc chủ phải làm trên Google Console (tôi không làm)

1. Vào Google Cloud Console, tạo **một OAuth client Drive riêng** (loại **Desktop app**), **khác** client đăng nhập. Bật API Google Drive cho dự án. Thêm phạm vi `.../auth/drive.file` ở màn hình đồng ý.
2. Lưu client secret của nó vào file **ngoài repo**, tên gợi ý `.google-drive-oauth-secret`, chỉ chứa đúng giá trị, rồi `chmod 600`.
3. Chạy server với:
   ```sh
   RLT_DRIVE_OAUTH_CLIENT_ID=<client id Drive> \
   RLT_DRIVE_OAUTH_CLIENT_SECRET_FILE=/đường/dẫn/.google-drive-oauth-secret \
   cargo run --release -p rlt-account-server
   ```
4. Build bản app với `RLT_DRIVE_BUILTIN_CLIENT_ID=<client id Drive>` (công khai, không phải bí mật) và `RLT_ACCOUNT_API_BASE=<địa chỉ https của server>`. **Đừng** đặt `RLT_DRIVE_BUILTIN_CLIENT_SECRET`: biến này không còn tác dụng.
5. Sau một thời gian, thu hồi hay xoay client Drive cũ (nếu từng nhúng secret vào bản phát hành) vì secret cũ nằm trong các bản đã phát tán.
6. Đặt server sau `https`. Cân nhắc đặt IP thật của người dùng (chủ quyết, mục "Câu hỏi" số 1).

## 6. Chưa kiểm chứng (nói thẳng)

- **Chưa thử với Google thật.** Không có client Drive, không có người bấm đồng ý trên trình duyệt. Mọi kiểm chứng dùng Google giả. Chủ nên thử một vòng thật sau bước 1 đến 4 ở mục 5.
- **Máy chủ không xác nhận được app có gửi `code_challenge` hay không.** Máy chủ chỉ kiểm hình dạng `code_verifier`; việc buộc verifier khớp challenge do Google thực thi. Nếu app gửi challenge thì Google bảo vệ; nếu kẻ lạ gọi server mà không có challenge ban đầu, Google sẽ từ chối code vì không có challenge để đối chiếu (hành vi theo tài liệu OAuth Desktop với PKCE, chưa thử thật).
- Playwright chạy **trước** hai commit cuối (test cấu hình và README). Hai commit đó không đụng giao diện.

## 7. Bằng chứng

### Test mới (đã chạy)

- `server/tests/drive_exchange.rs`: 14 test, đều `ok`. Bốn ca bắt buộc: đổi code thành công (`exchange_ok_sends_secret_to_google_and_returns_only_whitelisted_fields`), làm mới thành công (`refresh_ok_returns_a_new_access_token`), sai secret (`wrong_server_secret_is_a_config_error_and_never_echoed`, 502 `idp_client_rejected`, không lặp lại secret), refresh bị thu hồi (`revoked_refresh_token_is_invalid_grant_and_nothing_is_echoed`, 400 `invalid_grant`). Thêm: chưa cấu hình (503, Google 0 lần), chỉ nhận đúng client_id, đầu vào sai không tới Google, phạm vi rộng hơn bị chặn, hai bài giới hạn tần suất (theo IP rồi toàn cục, và Google chỉ bị gọi đúng bằng trần), không lưu token, đường HTTP (log và body không chứa secret hay token, 429 thật).
- `server/src/config.rs`: `from_env_doc_client_drive_tu_file_va_loi_khong_lo_gia_tri` (file hợp lệ, biến ưu tiên hơn file, file rỗng, quyền rộng, `Debug` không lộ).
- `crates/rlt-features/tests/drive_server_exchange.rs`: 8 test đầu-cuối từ client thật qua server thật tới Google giả, đều `ok`. Chứng minh: client dựng sẵn kết nối và làm mới qua server, **điểm token của Google mà app biết nhận 0 yêu cầu**; secret chỉ thấy ở phía Google giả do server gửi; thiếu server thì không quay về gọi Google; `http` tới host xa bị từ chối; client riêng của người dùng đi thẳng Google với secret của họ và **server nhận 0 yêu cầu**.

### Lệnh và kết quả nguyên văn

```
cargo test --workspace
passed=1527 failed=0 ignored=6 suites=72      (exit=0)

cargo clippy --workspace --all-targets -- -D warnings
exit=0, 0 dòng "warning"

RLT_E2E_PORT=4391 npx playwright test
  204 skipped
  629 passed (1.2m)                            (exit=0)
```

Playwright: hai dấu ✘ trong log là hai test `known-bugs.spec.ts` dùng `test.fail()` (kết quả mong đợi là hỏng), tính là đạt theo thiết kế của file đó, không phải lỗi mới. 204 `skipped` do cấu hình project (không do tôi).

### grep chứng minh client không còn secret của chủ

```
grep -rniE "client_secret|GOCSPX" crates/rlt-features/src crates/rlt-secrets/src crates/rlt-account/src crates/rlt-ai/src src-tauri/src src-tauri/build.rs src
```

Kết quả còn lại, **toàn bộ** là đường người dùng tự dán:

- `crates/rlt-features/src/drive_google.rs`: chú thích tài liệu; hằng `ENV_CLIENT_SECRET` (`RLT_DRIVE_CLIENT_SECRET`, tên biến, không phải giá trị); `fn client_secret()` đọc từ kho bí mật hay biến của người dùng; `is_builtin_client()` kiểm người dùng chưa dán; dòng `all.push(("client_secret", s))` chỉ chạy trong nhánh đi thẳng Google với secret **do người dùng dán**; tham số `save_client_config`.
- `src-tauri/src/session/records.rs` và `session/mod.rs`: lệnh `drive_save_config` nhận secret người dùng nhập ở Nâng cao.
- `src/screens/DriveTab.svelte`, `src/lib/api.ts`: 0 kết quả (giao diện dùng khóa dịch, không có chuỗi `client_secret`); chuỗi giao diện nằm ở `src/locales/{en,pt-PT}.json` (đã loại khỏi lệnh trên, là nhãn chữ).
- `GOCSPX`: **0 kết quả** trong `crates`, `src-tauri`, `src`. Còn xuất hiện ở `server/src/google_exchange.rs` và hai file test của `server/` (đoạn che bí mật và chuỗi giả), tức phía server.

```
grep -rIn "BUILTIN_CLIENT_SECRET\|with_builtin_client_secret" . (ngoài docs, target, node_modules)
→ 0 kết quả
```

Chỉ còn nhắc trong `docs/google-hardening-bao-cao.md` và `docs/hop-nhat-drive-bao-cao.md` (báo cáo lịch sử, không sửa).

## 8. Câu hỏi cho chủ

1. **Giá trị hạn mức và IP sau proxy.** Mặc định (đổi code 10/IP và 60 toàn cục mỗi phút; làm mới 30/IP và 600 toàn cục) là ước lượng của tôi, chưa dựa số liệu thật. Nếu server đặt sau proxy, có nên tin `X-Forwarded-For` (chỉ khi yêu cầu đến từ proxy tin cậy) để hạn mức theo IP có nghĩa? Tôi chưa làm vì tin sai header thì kẻ tấn công tự giả IP.
2. **Có làm bậc "đã đăng nhập thì hạn mức cao hơn" (phương án C) không?** Giúp người dùng thật khi trần toàn cục bị kẻ lạ chiếm. Mở rộng phạm vi nên để chủ quyết.
3. **Người dùng cũ dùng client cũ**: chọn Hướng A (kết nối lại một lần, đã làm) hay Hướng B (server giữ thêm client cũ)? Bản phát hành thực tế có từng đặt `RLT_DRIVE_BUILTIN_CLIENT_SECRET` không?
4. **Có thu hồi client Drive cũ** trên Google Cloud sau một thời gian để vô hiệu hóa các secret đã nằm trong bản cài cũ không?
5. **Thử một vòng thật với Google** sau khi chủ tạo client (mục 5), vì phần này tôi không làm được.

## 9. Đề xuất ngoài phạm vi (không tự sửa)

- `README` hay hướng dẫn phát hành nên nhắc rõ: bản build phát hành **không** đặt `RLT_DRIVE_BUILTIN_CLIENT_SECRET`.
- Nếu về sau có một bậc đã đăng nhập (phương án C), nên chia hạn mức theo danh tính đó thay vì theo IP.
