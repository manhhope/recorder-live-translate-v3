# Báo cáo: làm cứng chuỗi Google (feat/google-hardening)

- Nhánh: `feat/google-hardening`, tạo từ `feat/pepper-file` (dd3fee7). Chưa merge, chưa tag.
- Nguồn việc: mục 🟡1, 🟡2 và hai gợi ý nhỏ trong `docs/review-google-chuoi.md`. Không đọc file bí mật thật nào.

## 🟡1. Config không được in pepper và fake_secret qua Debug

Đã sửa:
- `server/src/config.rs`: bỏ `derive(Debug)` của `Config`, viết `Debug` thủ công. `pepper` và `fake_secret` chỉ in dạng `***(N byte)`, `google_client_secret` vẫn là `Secret(***)`.
- `server/src/service.rs`: `Service` trước đây không có Debug; thêm `Debug` thủ công chỉ in `cfg` (đã che) và `..`, không in CSDL, bộ đếm hay khóa.

Test (in `{:?}` và `{:#?}` thật, rồi khẳng định chuỗi không chứa giá trị, cả dạng chuỗi lẫn dạng mảng byte `[80, 69, ...]`):
- `config::tests::debug_cua_config_khong_lo_pepper_va_fake_secret`
- `tests/google_exchange.rs::debug_of_service_and_config_never_contains_pepper_or_secrets` (Config, Service, `Arc<Service>`)

Lưu ý bảo trì: thêm trường mới vào `Config` thì phải thêm vào `impl Debug` thủ công (đã ghi chú trong code).

## 🟡2. Giới hạn tần suất `/v1/auth/nonce` và bộ đếm exchange

Đã sửa:
- `server/src/limits.rs` (mới): 
  - `NonceLimiter`: cửa sổ trượt 60 giây, theo IP và toàn cục. Lần bị từ chối không tính vào bộ đếm. Bảng IP giới hạn 4096 mục, đầy thì loại mục hết hạn rồi loại mục cũ nhất (LRU), không xóa hết.
  - `ExchangeTracker`: thay `HashMap<String, u8>` + `m.clear()`. Mỗi mục lưu thêm thời điểm nonce hết hạn. Khi đầy 4096 thì chỉ loại mục của nonce đã hết hạn. Nếu vẫn đầy toàn mục còn sống thì từ chối nonce mới bằng 503 `busy` (đóng cửa, fail closed), không bao giờ quên bộ đếm của nonce đã dùng hết 3 lượt.
- `server/src/service.rs`: thêm `new_nonce_for(ip)` (có giới hạn, trả 429 `rate_limited` kèm `retry_after`). `new_nonce()` giữ nguyên, không giới hạn, dành cho kiểm thử và mã nội bộ.
- `server/src/http.rs`: `Request` có thêm `peer` (IP kết nối thật), route `/v1/auth/nonce` gọi `new_nonce_for`.
- `server/src/config.rs`: thêm `nonce_per_ip_per_min` (mặc định 30) và `nonce_global_per_min` (mặc định 300).
- `server/src/google_exchange.rs`: dùng `ExchangeTracker`, bỏ `m.clear()`.

Tính toán an toàn: tối đa 300 nonce/phút toàn cục, nonce sống 300 giây, nên tối đa khoảng 1500 nonce còn sống, thấp hơn 4096; bộ đếm không thể bị lấp đầy bằng đường HTTP. Tối đa 30 nonce/phút/IP.

Test:
- `google_exchange::tests::flood_of_nonces_never_resets_the_three_attempt_limit`: dùng hết 3 lượt của một nonce, rồi cấp 7096 nonce mới, mỗi nonce thử đổi code; sau mỗi lần nonce đầu vẫn bị `too_many_attempts`, bộ đếm không vượt 4096 và có lúc báo `busy`.
- `google_exchange::tests::expired_nonces_are_evicted_by_deadline`
- `google_exchange::tests::nonce_endpoint_is_rate_limited_per_ip_and_globally` (429 theo IP, rồi trần toàn cục dùng nhiều IP, rồi cấp lại sau 61 giây)
- `google_exchange::tests::one_ip_cannot_collect_enough_nonces_to_fill_the_tracker_within_a_ttl`
- `limits::tests` (4 test: cửa sổ trượt, toàn cục, bảng IP có chặn mà không xóa hết, loại theo hạn và fail closed)
- `tests/google_exchange.rs::http_nonce_route_returns_429_after_per_ip_limit` (qua HTTP thật)

Hạn chế đã biết: IP lấy từ kết nối trực tiếp. Sau reverse proxy thì mọi yêu cầu có cùng IP proxy, khi đó chỉ còn tác dụng của giới hạn toàn cục; cần giới hạn theo IP ở proxy hoặc thêm cấu hình tin tưởng `X-Forwarded-For` (không làm ở đây vì ngoài phạm vi).

## Gợi ý nhỏ

(a) Pepper ở đường chỉ-biến: `resolve_pepper` cắt khoảng trắng hai đầu rồi mới đo `>= 16` (và lưu bản đã cắt). Biến chỉ có khoảng trắng coi như không đặt. Test: `config::tests::chi_dat_bien_duoc_cat_khoang_trang_va_do_sau_khi_cat` (16 dấu cách bị từ chối, 10 ký tự bọc khoảng trắng bị từ chối, pepper hợp lệ được cắt, biến toàn khoảng trắng không xung đột với `_FILE`). Tác dụng phụ cần biết: nếu ai đang chạy với `RLT_ACCOUNT_PEPPER` có khoảng trắng thừa ở đầu hoặc cuối, giá trị pepper đổi nên token phiên cũ mất hiệu lực. Giai đoạn này server còn là bản giả lập nên chưa có token thật bị ảnh hưởng.

(b) `crates/rlt-account/tests/server_exchange.rs`: `GOCSPX-sai-bi-mat-9999` đổi thành `bi-mat-sai-gia-9999`. `grep -rn GOCSPX crates src-tauri src --exclude-dir=target` giờ trả 0 kết quả.

## 🟡3 (không sửa) và câu hỏi cho chủ

Mã Drive nhúng `client_secret` lúc build (`src-tauri/src/session/mod.rs:618` với `option_env!("RLT_DRIVE_BUILTIN_CLIENT_SECRET")`, `src-tauri/build.rs:202`) là mã có trước, không đụng tới.

**Câu hỏi cho chủ:** quy trình phát hành (CI hoặc máy build) có đặt biến `RLT_DRIVE_BUILTIN_CLIENT_SECRET` khi build bản phát hành không? Nếu có, bí mật nằm trong file cài đặt. Hai hướng: (1) đảm bảo biến này không được đặt và giữ Drive theo kiểu người dùng tự nhập client OAuth, hoặc (2) chuyển bước đổi code của Drive sang server giống đăng nhập Google.

## Kết quả kiểm tra

`cargo test --workspace` (debug): 70 bộ test, tất cả `ok`; tổng 1504 đạt, 0 lỗi, 6 bỏ qua (nền trước đó 1492; thêm 12 test mới: 2 Debug, 1 trim pepper, 4 trong `limits`, 4 trong `google_exchange` unit, 1 HTTP).

`cargo clippy --workspace --all-targets -- -D warnings`: exit 0, 0 cảnh báo.

Ghi chú: `cargo test --release -p rlt-account-server` có nhiều test lỗi (`nonce_is_single_use_but_same_sub_may_replay_within_60s`, `alg_none_and_garbage_tokens_are_rejected`...). Đây là hành vi sẵn có: các test đó dùng nhà cung cấp giả vốn chỉ bật ở bản debug. Không liên quan thay đổi này; bộ test chính thức chạy ở bản debug. Chưa chạy lại trên `feat/pepper-file` để so sánh ở bản release.
