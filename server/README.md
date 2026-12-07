# rlt-account-server: chạy server

Server tài khoản (giả lập lease, `blocked_v1` bật mặc định). Bí mật không đặt thẳng trong biến môi trường mà nên đưa qua **file**, để không lọt vào lịch sử shell hay danh sách tiến trình.

## Chạy với hai file bí mật

```sh
# Mỗi file chỉ chứa đúng một giá trị (xuống dòng cuối được cắt bỏ). Bắt buộc chmod 600 trên unix.
chmod 600 /đường/dẫn/.google-oauth-secret /đường/dẫn/.account-pepper

RLT_GOOGLE_CLIENT_SECRET_FILE=/đường/dẫn/.google-oauth-secret \
RLT_ACCOUNT_PEPPER_FILE=/đường/dẫn/.account-pepper \
RLT_ACCOUNT_DB=/đường/dẫn/account.sqlite3 \
cargo run --release -p rlt-account-server
```

| Biến | Ý nghĩa |
|---|---|
| `RLT_GOOGLE_CLIENT_SECRET_FILE` | File chứa client secret OAuth Google (hoặc đặt trực tiếp `RLT_GOOGLE_CLIENT_SECRET`, biến được ưu tiên hơn file). Thiếu cả hai: server vẫn chạy nhưng đăng nhập Google trả 503 `idp_not_configured`. |
| `RLT_ACCOUNT_PEPPER_FILE` | File chứa pepper (muối HMAC token phiên và băm số cài). Hoặc đặt trực tiếp `RLT_ACCOUNT_PEPPER`. |
| `RLT_ACCOUNT_DB` | Đường dẫn CSDL SQLite (bỏ trống: trong bộ nhớ). |

## Google Drive (đổi code và làm mới token ở server)

App không giữ client secret của Drive. Hai đường `POST /v1/drive/exchange` và `POST /v1/drive/refresh` nhận code (hoặc refresh token) từ app rồi gọi Google kèm secret nằm ở server. Hai đường này **không** đòi đăng nhập (người dùng BYOK không có tài khoản Sayboth vẫn dùng Drive), nên được chặn bằng giới hạn tần suất, `redirect_uri` chỉ là loopback, PKCE bắt buộc, chỉ nhận đúng `client_id` Drive đã cấu hình và chỉ trả token khi phạm vi đúng `drive.file`. Server không lưu token. Chi tiết: `docs/drive-server-exchange-bao-cao.md`.

```sh
chmod 600 /đường/dẫn/.google-drive-oauth-secret   # ngoài repo
RLT_DRIVE_OAUTH_CLIENT_ID=<client id Drive, loại Desktop app, KHÁC client đăng nhập> \
RLT_DRIVE_OAUTH_CLIENT_SECRET_FILE=/đường/dẫn/.google-drive-oauth-secret \
cargo run --release -p rlt-account-server
```

| Biến | Ý nghĩa |
|---|---|
| `RLT_DRIVE_OAUTH_CLIENT_ID` | Client ID Drive (công khai). Thiếu: hai đường trả 503 `drive_not_configured`. Trùng client đăng nhập: cũng bị từ chối. |
| `RLT_DRIVE_OAUTH_CLIENT_SECRET_FILE` | File chứa client secret Drive (hoặc đặt trực tiếp `RLT_DRIVE_OAUTH_CLIENT_SECRET`, biến được ưu tiên hơn file). Cùng quy tắc với Google đăng nhập: chmod 600, rỗng hay quyền rộng thì server từ chối khởi động, lỗi chỉ nêu tên biến. |

Giới hạn tần suất (cửa sổ 60 giây) nằm trong `Config`: đổi code 10 mỗi IP và 60 toàn cục; làm mới 30 mỗi IP và 600 toàn cục. Sau reverse proxy mọi yêu cầu có thể cùng một IP, khi đó giới hạn toàn cục là lớp chặn chính.

## Quy tắc pepper

- Đặt **cả** `RLT_ACCOUNT_PEPPER` và `RLT_ACCOUNT_PEPPER_FILE` là **lỗi cấu hình**, server thoát mã 2. Hãy bỏ một trong hai.
- Pepper phải từ **16 ký tự** trở lên. Bản release bắt buộc có pepper (từ biến hoặc file). Khi đã chỉ định `RLT_ACCOUNT_PEPPER_FILE`, file ngắn hơn 16 ký tự bị từ chối ở mọi bản build.
- File thiếu, rỗng (hoặc chỉ có khoảng trắng), không đọc được, hoặc quyền rộng hơn `600` (unix): server từ chối khởi động. Thông báo lỗi chỉ nêu tên biến, không bao giờ in giá trị pepper hay đường dẫn.
- Đổi pepper làm mất hiệu lực token phiên đã cấp và đổi ban băm số cài; giữ nguyên giữa các lần chạy.
