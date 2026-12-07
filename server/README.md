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

## Hạn mức ghi âm theo ngày và tháng (chống quên tắt phiên, lớp 3)

Mọi mốc ngày và tháng tính theo **UTC** (nửa đêm UTC là lúc đặt lại). Số giây đã dùng lấy từ máy chủ (`usage_day`), không tin riêng số app báo.

| Biến | Mặc định | Ý nghĩa |
|---|---|---|
| `RLT_CAP_DAY_SECONDS` | `10800` (3 giờ) | Trần mỗi tài khoản mỗi ngày UTC. |
| `RLT_CAP_MONTH_SECONDS` | `72000` (20 giờ) | Trần mỗi tài khoản mỗi tháng UTC. |
| `RLT_CAP_WARN_RATIO` | `0.8` | Ngưỡng cảnh báo `cap_warn` (cảnh báo thứ hai `cap_warn5` luôn là còn 5 phút). |

Giá trị sai (không phải số nguyên không âm, hoặc tỉ lệ ngoài (0, 1]) bị bỏ qua và dùng mặc định, **không bao giờ** hiểu thành "không giới hạn". Ba tầng, tầng trên thắng: ghi đè theo tài khoản (`cap_override`), cấu hình nóng (`cap_config`, đọc lại mỗi yêu cầu, đổi có hiệu lực ngay), rồi mặc định ở trên. Mọi thay đổi ghi vào `cap_audit` (người đổi, giá trị cũ và mới; không có email hay `sub`).

- Khoá lease sống `min(3600, còn lại + 60)` giây, `còn lại = min(còn của gói, còn của ngày, còn của tháng)`.
- `POST /v1/lease/heartbeat` (mỗi 60 giây) nhận `reported_seconds` (cộng dồn, không được giảm; tên cũ `elapsed_seconds` vẫn nhận) và trả `should_renew`, `lease_remaining_seconds`, `remaining_seconds`, `cap_type`, `cap_total_seconds`, `cap_warn`, `cap_warn5`, `cap_reached`, `resets_at`.
- Vượt trần quá 60 giây: máy chủ đóng lease (`end_reason` là `cap_day` hoặc `cap_month`), phần vượt ghi ở `over_quota_seconds`.
- Hết hạn mức khi xin hoặc gia hạn: `402` với `cap_day`, `cap_month` hoặc `quota_exhausted`, kèm `resets_at`.
- `POST /v1/lease` và `/v1/lease/renew` nhận `request_id` (idempotent); `renew` còn nhận `resume_of_lease_id` để nối lại sau khi máy chủ chết. Gia hạn sớm (còn ≤ 630 giây) cấp khoá sống 660 giây và giữ chỗ cho luồng kế tiếp.
- Giới hạn tần suất mặc định trong `Config`: gia hạn 30 lần mỗi giờ mỗi tài khoản, API lease 30 yêu cầu mỗi phút mỗi tài khoản và 600 toàn cục (`429 rate_limited`).
- Cờ `blocked_v1` vẫn bật mặc định: backend thật bị chặn (`403 blocked_v1`), chỉ chạy backend mô phỏng (khoá `sim_...`, `ws_url` miền `.invalid`).

## Chế độ test nội bộ (backend thật chỉ cho người trong danh sách)

`blocked_v1` **vẫn bật mặc định cho mọi người**. Chế độ này chỉ có hiệu lực khi `RLT_ACCOUNT_LEASE_BACKEND=real` và `blocked_v1` còn bật. Khi đó chỉ tài khoản **đã xác minh email** (`email_verified`) **và** có email trong file danh sách mới nhận lease và khoá Soniox tạm thật (cấp từ khoá Soniox của chủ). Mọi người khác nhận `403`. Đặt `blocked_v1=false` cùng backend thật vẫn trả `501 real_backend_not_implemented`.

| Biến | Ý nghĩa |
|---|---|
| `RLT_INTERNAL_ALLOWLIST_FILE` | Đường dẫn file danh sách, **để ngoài repo**. Mỗi dòng một email, chữ thường. Dòng trống và dòng bắt đầu bằng `#` bị bỏ qua; dòng không giống email bị bỏ qua. Khớp **chính xác** (không gộp dấu chấm hay `+` của Gmail). Tối đa 256 KiB. |
| `RLT_SONIOX_API_KEY_FILE` (hoặc `RLT_SONIOX_API_KEY`) | Khoá Soniox gốc của chủ. Chỉ nằm trong bộ nhớ máy chủ; không vào CSDL, nhật ký hay `Debug`. Cùng quy tắc chmod 600 như các file bí mật khác. |
| `RLT_INTERNAL_CAP_DAY_SECONDS`, `RLT_INTERNAL_CAP_MONTH_SECONDS` | (Tuỳ chọn) trần riêng cho nhóm nội bộ. Bỏ trống hoặc sai: dùng đúng trần thường (`RLT_CAP_DAY_SECONDS`, `RLT_CAP_MONTH_SECONDS`). Thứ tự ưu tiên: `cap_override` theo tài khoản, rồi trần nội bộ, rồi `cap_config`, rồi mặc định. Hạn mức gói và lớp 3 vẫn áp dụng. |

- **File được đọc lại ở MỖI lần gọi** (không đệm theo mtime) nên sửa file có hiệu lực ngay, không cần khởi động lại; gỡ một email thì nhịp tim và gia hạn kế tiếp của người đó bị chặn. Cách này tránh sai sót do độ phân giải mtime. Cái giá là một lần đọc file nhỏ mỗi yêu cầu lease, chấp nhận được với nhóm người dùng nhỏ.
- **Thất bại là chặn** (fail closed): biến không đặt, file thiếu, rỗng, chỉ có ghi chú, không đọc được, quá lớn hay không phải UTF-8 đều chặn tất cả.
- Mã lỗi: `403 blocked_v1` (không có trong danh sách), `403 email_unverified` (có trong danh sách nhưng chưa xác minh email), `503 internal_key_not_configured` (chưa nạp khoá Soniox), `502 soniox_unavailable` / `502 soniox_rejected` (Soniox lỗi hoặc từ chối khoá gốc; không lưu lease, không giữ chỗ).
- **Tách chi phí**: id lease và `client_reference_id` gửi Soniox có tiền tố `internal:`; cột sổ cái `lease.usage_type` ghi `internal_transcribe_websocket` và `backend` ghi `internal`. Lưu ý: tham số `usage_type` gửi cho Soniox là enum cố định nên giữ nguyên `transcribe_websocket` (không thêm được tiền tố), chi phí tách bằng `client_reference_id`.
- **Nhật ký**: chỉ ghi email dạng che `n***@miền#băm8` (HMAC theo pepper), không bao giờ email đầy đủ hay khoá.
- Giới hạn đã biết: lời gọi HTTP chặn tới Soniox (timeout kết nối 3 giây, tổng 8 giây, không theo chuyển hướng) chạy khi đang giữ khoá CSDL, nên chỉ phù hợp nhóm test nhỏ.
- Tài khoản có sẵn trước migration `0003` có `email_verified = 0` cho đến lần đăng nhập Google kế tiếp (đăng nhập luôn yêu cầu email đã xác minh nên tự đặt lên 1).

```sh
RLT_ACCOUNT_LEASE_BACKEND=real \
RLT_INTERNAL_ALLOWLIST_FILE=/đường/dẫn/ngoài/repo/internal-allowlist.txt \
RLT_SONIOX_API_KEY_FILE=/đường/dẫn/.soniox-owner-key \
cargo run -p rlt-account-server
```
