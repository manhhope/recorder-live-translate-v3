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

## Quy tắc pepper

- Đặt **cả** `RLT_ACCOUNT_PEPPER` và `RLT_ACCOUNT_PEPPER_FILE` là **lỗi cấu hình**, server thoát mã 2. Hãy bỏ một trong hai.
- Pepper phải từ **16 ký tự** trở lên. Bản release bắt buộc có pepper (từ biến hoặc file). Khi đã chỉ định `RLT_ACCOUNT_PEPPER_FILE`, file ngắn hơn 16 ký tự bị từ chối ở mọi bản build.
- File thiếu, rỗng (hoặc chỉ có khoảng trắng), không đọc được, hoặc quyền rộng hơn `600` (unix): server từ chối khởi động. Thông báo lỗi chỉ nêu tên biến, không bao giờ in giá trị pepper hay đường dẫn.
- Đổi pepper làm mất hiệu lực token phiên đã cấp và đổi ban băm số cài; giữ nguyên giữa các lần chạy.
