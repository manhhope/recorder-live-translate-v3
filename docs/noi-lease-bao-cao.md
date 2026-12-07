# Nối lease giữa app và server (nhánh feat/noi-lease)

Ngày: 2026-12-07. Nhánh `feat/noi-lease`, tách từ `main` tại `cdb5f80` (sau merge lần 3). Không merge `main`, không push, không tag.

Kết luận ngắn: phần code, test tự động, deploy lên Mac mini và một lần thử Soniox thật đều xong. **Chưa thử đăng nhập Google thật** (cần người bấm trên trình duyệt), việc đó và quyết định merge/tag là của chủ (mục 7).

## 1. Đã làm gì

| Hạng mục | Nơi code | Ghi chú |
|---|---|---|
| (1) Đăng nhập Google qua trình duyệt hệ thống, loopback, PKCE, server đổi code | `crates/rlt-account` (có sẵn từ trước, `tests/flow.rs`) | Không đổi. |
| (2) App xin lease `/v1/lease`, nhận khoá Soniox tạm | `crates/rlt-account/src/lease.rs` (`LeaseApi`, `AccountClient`) | Khoá tạm chỉ nằm trong bộ nhớ, Debug không in khoá. |
| (3) Heartbeat 60 s, gia hạn sớm khi còn 600 s, kết thúc khi dừng | `crates/rlt-account/src/runner.rs` (`LeaseSession`) | `reported_seconds` cộng dồn, trừ thời gian Tạm dừng. |
| (4) Luật §19 | `runner.rs` | Thử lại 2 đến 60 s có jitter, tối đa 10 lần rồi pha chậm; cảnh báo sau 3 nhịp lỗi; tự nối lại đến 30 phút rồi `AutoRetryExhausted`; mã dứt khoát không thử lại. |
| (5) Q-M2 gửi bù | `crates/rlt-soniox` (`Backlog`, `CATCHUP_CAP_BYTES`, `Event::CatchupStarted`), `rlt-core` | Đệm khoảng 10 phút âm thanh; test bằng Soniox giả. Thêm `Auth::refreshable` và `KeyHandle`: khoá tạm đổi giữa luồng thì tự nối lại bằng khoá mới. |
| (6) Lớp 2 và trần server | `Host::gate` gọi `guard::gate`; server giữ trần 3 h/ngày, 20 h/tháng, thử 60 phút | App không xin gia hạn khi im lặng quá 300 s (hỏi người dùng). |
| Nối vào phiên ghi | `src-tauri/src/lease_run.rs`, `session/mod.rs`, `session/service.rs` (`start_with`, `LeaseStart`), `guard/mod.rs` | Chế độ tài khoản = đã đăng nhập và không có khoá BYOK. Phiên chạy được mà không cần khoá Soniox. |
| Giao diện | `src/lib/lease*.ts`, `LeaseBanner.svelte`, `Record.svelte`, `locales/{en,vi,pt-PT}.json` (+35 khoá mỗi ngôn ngữ) | Thang cảnh báo Icon/Notice/Bar/Urgent, ghi chú mốc reset khi chạm trần. |
| Deploy | `server/deploy/macos/*.plist`, `docs/trien-khai-server-mac-mini.md` | Mục 5. |

Ghi chú về lịch sử nhánh: ngoài 6 commit lease mới, nhánh còn chứa 5 commit đã có từ trước (Q-M2 hai commit, và ba commit deploy/allowlist: `04ba394`, `95fe71e`, `385ddd4`) vì thư mục `server/deploy` và Q-M2 chưa có trên `main`. `git log main..feat/noi-lease` liệt kê 11 commit.

## 2. Kết quả test thật (chạy ngày 2026-12-07 trên cây làm việc sạch của nhánh)

File đầu ra gốc nằm ở `/tmp/rlt-out/` trên máy dev (mất khi khởi động lại), các dòng dưới đây là trích nguyên văn.

| Lệnh | Kết quả |
|---|---|
| `cargo test --workspace` | EXIT=0; cộng các dòng `test result`: **1993 passed, 0 failed, 6 ignored** (71 dòng kết quả) |
| `cargo clippy --workspace --all-targets -- -D warnings` | EXIT=0 |
| `npm run test:unit` | `tests 311, pass 311, fail 0` |
| `npm run test:i18n` | `tests 20, pass 20, fail 0` |
| `npm run test:api` | `tests 7, pass 7, fail 0` |
| `npm run test:release` | `tests 11, pass 11, fail 0` |
| `npm run scan:i18n` | `Quet 179 tep trong src/ ... So chuoi cung tim thay: 0` |
| `npm run check:caps` | OK (quyền Tauri không có lệnh `lease`, đúng thiết kế sự kiện-only) |
| `npm run build` (vite) | `built in 649ms` |
| Playwright toàn bộ (`chromium`, `chromium-win` ...) | `205 skipped`, **`929 passed (2.2m)`**, `EXIT=0` |

Playwright `test/e2e/lease.spec.ts` (mới, 28 test: 14 ca nhân đôi cho en và pt-PT, đã chạy trong lượt 929): đăng nhập rồi ghi không cần khoá Soniox; thang cảnh báo kết nối; mất kết nối thì ngoại tuyến, hết 30 phút tự thử lại mà bản ghi vẫn tiếp tục; cảnh báo hạn mức (còn ít, dưới 5 phút, đã chạm); các mã dứt khoát `cap_day`, `cap_month`, `quota_exhausted`, `blocked_v1`, `session_revoked`, `account_locked`; không xin được lease đầu thì báo lỗi và không bắt đầu ghi; lỗi mạng khi xin lease; **BYOK có khoá riêng thì không có banner lease và không cần đăng nhập**; BYOK thiếu khoá thì vẫn hỏi khoá Soniox, không âm thầm dùng dịch vụ.

Test đăng nhập cộng lease bằng mô phỏng: `crates/rlt-account/tests/lease_flow.rs` (9 test) chạy đăng nhập Google qua nhà cung cấp giả (loopback, PKCE, server đổi code) rồi start, heartbeat, end, replay theo `request_id`, lease thứ hai bị 409, trên server thật trong tiến trình qua HTTP. `runner.rs` có 16 test đơn vị (heartbeat, jitter, ngoại tuyến, lớp 2, trần).

### Xác minh BYOK, blocked_v1, allowlist

`cargo test -p rlt-account-server --test internal_test --test allowlist --test lease --test chong_quen_tat_phien`, nguyên văn các dòng tổng:

```
test result: ok. 3 passed; 0 failed; 0 ignored ...
test result: ok. 37 passed; 0 failed; 0 ignored ...
test result: ok. 19 passed; 0 failed; 0 ignored ...
test result: ok. 18 passed; 0 failed; 0 ignored ...
```

Trong đó có: `blocked_v1_still_blocks_every_new_lease_path_and_calls_nothing_real`, `blocked_v1_blocks_every_real_lease_path_with_clear_error`, `unlisted_account_is_blocked_with_clear_code_and_gets_no_lease_or_key`, `unverified_email_is_blocked_even_when_listed`, `missing_empty_unreadable_or_oversized_file_blocks_everyone`, `editing_the_file_takes_effect_on_the_next_call_without_restart`, `flag_off_real_backend_stays_not_implemented_even_for_listed_accounts`, `audit_log_never_contains_full_emails_or_keys`, `ac_qt07_*`, `ac_qt08_*`, `ac_qt09_*`, `adr19_*`.

Trên server đang chạy (không in bí mật):

```
GET  http://127.0.0.1:8787/healthz  -> 200 {"ok":true}
POST http://127.0.0.1:8787/v1/lease (không xác thực) -> 401
log khởi động: blocked_v1=true backend=Real internal_mode=true fake_idp=false google_login=san_sang
```

BYOK không đổi: khoá Soniox của người dùng vẫn đi đường cũ; `lease_run::begin` chỉ chạy khi `detect_mode` trả chế độ tài khoản (đã đăng nhập và không có khoá BYOK).

## 3. Thử Soniox thật

- Số lần chạy: **1 lần**, **1 luồng**, thời gian luồng **11 giây** (tổng 13,04 s kể cả đăng nhập giả và cấp lease), rất xa mức 5 phút.
- Bài kiểm: `crates/rlt-account/tests/real_soniox.rs` (`#[ignore]`, mặc định không chạy). Server trong tiến trình với backend Real, blocked_v1 bật, tài khoản nằm trong allowlist tạm, đăng nhập bằng nhà cung cấp giả; server xin khoá tạm thật từ Soniox bằng khoá của chủ (đọc trong tiến trình từ `.soniox-key`); app dùng khoá tạm mở một luồng thật với 8 giây giọng đọc tiếng Anh tổng hợp (`say`).
- Kết quả nguyên văn:

```
[internal] internal allow acct=r***@example.test#41b465ff
POST /v1/lease 200
lease ok: max_session_seconds=3600 expires_in=60
POST /v1/lease/end 200
luong that: connected=true segments=1 failed=None thoi_gian=11s charged=13
test result: ok. 1 passed; 0 failed; 0 ignored ... finished in 13.04s
```

- Khoá gốc không xuất hiện trong đầu ra bài kiểm hay log server (đã kiểm bằng `grep -c -F -f` trên file khoá, kết quả 0 ở cả ba file; nội dung khoá không được đọc hay in).
- Chưa thử gia hạn khoá tạm ở Soniox thật (hết hạn sau 60 s, nên một luồng dài hơn 1 phút mới chạm). Lý do: tiết kiệm tiền. Việc gia hạn đã được test bằng Soniox giả và server giả.

## 4. Những điểm CHƯA kiểm bằng Google thật

- Bấm "Đăng nhập với Google" trong app bản build thật, qua trình duyệt hệ thống, bằng tài khoản có trong allowlist (cần người thật). Các test dùng nhà cung cấp Google giả.
- Chặn email ngoài danh sách bằng đăng nhập Google thật trên server đang chạy (test dùng HTTP và nhà cung cấp giả).
- Một phiên ghi dài hơn 1 phút trên khoá tạm thật (gia hạn thật), một lần mất mạng thật rồi nối lại.
- Cảnh báo hạn mức và trần ngày/tháng chỉ kiểm bằng đồng hồ giả, chưa chạm trần thật.

## 5. Deploy trên Mac mini

- Đã build lại `rlt-account-server` rồi chép vào `/Users/Shared/rlt-server/bin/rlt-account-server`; bản cũ giữ ở `bin/rlt-account-server.prev` (hoàn tác: chép đè lại rồi `launchctl kickstart -k`).
- Plist (`~/Library/LaunchAgents/vn.sayboth.account-server.plist` và bản trong repo `server/deploy/macos/`): `RLT_ACCOUNT_LEASE_BACKEND=real`, `RLT_ACCOUNT_BLOCKED_V1=true` (vẫn bật), thêm `RLT_INTERNAL_ALLOWLIST_FILE` và `RLT_SONIOX_API_KEY_FILE`. Đã nạp lại launchd, log khởi động ghi `backend=Real internal_mode=true`.
- Khoá Soniox: chỉ **sao chép file** `/Volumes/Node/JavisOS/.soniox-key` sang `/Users/Shared/rlt-server/secrets/.soniox-key`, quyền `-rw-------` (600), không đọc nội dung, không ghi ra log hay báo cáo. Giống cách đã làm với pepper.
- `etc/internal-allowlist.txt` (quyền 600) là bản sao của `allowed-emails.txt` (đang 2 dòng); sửa file này là có hiệu lực ngay ở request kế tiếp, không cần khởi động lại.
- Server nghe `127.0.0.1:8787` (qua Tailscale serve 8443 như tài liệu triển khai).

## 6. Đơn giản hoá và giới hạn đã biết

- Lời gọi lease chặn (blocking), client timeout 20 s, trong khi §19 nói 10 s.
- Đồng hồ phía app dùng mili giây hệ thống, chưa chống chỉnh giờ máy (server vẫn kẹp, có test `clock_skew_*`).
- Chưa có hàng đợi bền cho `/end`: nếu app chết giữa chừng, server tự đóng lease sau TTL 180 s và tính theo quan sát của server.
- Giao diện nhận trạng thái lease qua sự kiện `lease://changed` (phát lại mỗi 5 s) thay vì lệnh Tauri `lease_get`, vì lệnh mới cần file quyền và `check:caps` cấm đưa "lease" vào danh sách lệnh tài khoản.
- `internal-allowlist.txt` hiện là bản sao của danh sách đăng nhập, không phải danh sách riêng.
- Chưa có test Rust ở tầng `src-tauri` cho `lease_run` (cần cửa sổ Tauri); phần này được phủ bằng `lease.spec.ts` (giả lập lệnh Tauri) và test của `rlt-account`.

## 7. Việc của chủ (checklist thủ công)

1. Mở app bản build từ nhánh này, đăng nhập Google bằng tài khoản **có trong** `/Users/Shared/rlt-server/etc/internal-allowlist.txt`, bấm Ghi: cần thấy chữ chạy mà không phải nhập khoá Soniox. Ghi khoảng 2 đến 3 phút để thử lần gia hạn khoá tạm (khoá tạm sống 60 s).
2. Đăng nhập bằng email **không** có trong danh sách: phải bị từ chối, không có lease.
3. Tắt Wi-Fi vài giây khi đang ghi: banner ngoại tuyến hiện, bản ghi tiếp tục, bật lại thì chữ nối tiếp (Q-M2).
4. Dùng khoá BYOK trong Cài đặt: không có banner lease, không cần đăng nhập.
5. Xác nhận Mac mini đang chạy server mới: `launchctl list | grep sayboth`, `curl http://127.0.0.1:8787/healthz`, và dòng `backend=Real internal_mode=true` trong `/Users/Shared/rlt-server/logs/server.err.log`. Em đã kiểm các điểm này từ máy dev (cùng máy) và khớp, nhưng chủ nên xem qua đường Tailscale bên ngoài.
6. Thêm email nội bộ vào `internal-allowlist.txt` khi cần; nhớ rằng mỗi giờ họp tốn tiền Soniox thật (tài khoản Soniox sắp hết tiền).
7. Duyệt báo cáo, quyết định merge và tag. Em không merge, không push, không tag.
