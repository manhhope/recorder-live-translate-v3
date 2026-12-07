# Đổi địa chỉ server tài khoản sang https://api.tapme.space

Ngày: 2026-12-07 (đo lúc 20:31 đến 20:34 UTC). Nhánh: `test/ban-thu-2` (chưa qua reviewer, **không vào main**). Người làm: Developer.

## 0. Kết luận ngắn

- **Mã đã đổi xong và test pass**, nhưng **`https://api.tapme.space` hiện trả 502** nên chưa dùng được. Nguyên nhân đã xác định bằng log thật (mục 1): `cloudflared` chạy trong Docker, đích `http://localhost:8787` trỏ vào chính container, không phải Mac mini. Sửa là một dòng ở Cloudflare (chủ làm, em không đụng cấu hình Cloudflare theo yêu cầu).
- Google OAuth **không phụ thuộc host server**: chủ không phải thêm gì ở Google Cloud Console cho tên miền mới (mục 3).
- Giới hạn "5 phút luồng Soniox mỗi lượt" **không phải một giới hạn trong server**. Server hiện cho 1 lease tối đa 3600 giây (mục 5.3). Em không đổi gì ở đây, nhưng chủ đừng tin có chốt chặn 5 phút từ server.
- Installer Windows: **CHƯA ĐO** (không dựng được trên Mac, và em không được push). Lệnh dựng ở mục 6.

## 1. Kiểm DNS và healthz (output thật)

`dig @1.1.1.1` **không dùng được từ máy này** (mạng chặn 1.1.1.1, ping cũng mất gói 100%):

```
$ dig @1.1.1.1 api.tapme.space
;; connection timed out; no servers could be reached
$ ping -c1 -t3 1.1.1.1
1 packets transmitted, 0 packets received, 100.0% packet loss
```

Dùng 8.8.8.8 thay thế:

```
$ dig @8.8.8.8 api.tapme.space +short      -> 172.67.179.65 / 104.21.75.168
$ dig @8.8.8.8 api.tapme.space AAAA +short -> 2606:4700:3036::ac43:b341 / 2606:4700:3034::6815:4ba8
;; SERVER: 8.8.8.8#53  Query time: 26 msec
```

**Resolver hệ thống của máy này không phân giải được** (Tailscale MagicDNS 100.100.100.100 là resolver ưu tiên cho tên này):

```
$ curl -sS -m 15 https://api.tapme.space/healthz
curl: (6) Could not resolve host: api.tapme.space
```

(`dig` không chỉ định server, đi qua 100.100.100.100, thì ra được cùng 2 IP; còn `curl` dùng resolver hệ thống của macOS thì lỗi. Chủ kiểm DNS lại từ một máy ngoài Mac mini, đúng như đã dặn.)

Kết nối thẳng tới IP Cloudflare bằng `--resolve`:

```
$ curl -sS -i --resolve api.tapme.space:443:104.21.75.168 https://api.tapme.space/healthz
HTTP/2 502
server: cloudflare
cf-ray: a6664b032f8afe61-JNB
error code: 502
(lặp lại với 172.67.179.65: HTTP/2 502; POST /v1/auth/nonce: HTTP/2 502)
```

Tức DNS và TLS của Cloudflare chạy, tunnel đã đăng ký, nhưng **cloudflared không tới được server gốc**. Log của container `cloudflared` (chỉ đọc):

```
2026-12-07T20:12:12Z INF Updated to new configuration config="{\"ingress\":[{\"hostname\":\"api.tapme.space\",\"service\":\"http://localhost:8787\"},{\"service\":\"http_status:404\"}], ...}"
2026-12-07T20:31:17Z ERR Request failed error="Unable to reach the origin service ... dial tcp [::1]:8787: connect: connection refused" dest=https://api.tapme.space/healthz
$ docker inspect cloudflared -> NetworkMode=cloudflared_default (mạng bridge, không phải host)
```

Server gốc thì sống bình thường ở host:

```
$ curl -i http://127.0.0.1:8787/healthz        -> HTTP/1.1 200 OK  {"ok":true}
$ curl -i https://nguyens-mac-mini.tailff11b4.ts.net:8443/healthz -> HTTP/2 200 {"ok":true}   (tailnet cũ, còn chạy song song)
```

Chứng minh hướng sửa (chạy một container alpine tạm, cùng mạng `cloudflared_default`, xoá ngay sau đó, không đổi cấu hình nào):

```
wget http://localhost:8787/healthz              -> can't connect to remote host: Connection refused
wget http://host.docker.internal:8787/healthz   -> {"ok":true}
```

**Việc của chủ (Cloudflare Zero Trust, mục Public Hostname của tunnel):** đổi dịch vụ của `api.tapme.space` từ `http://localhost:8787` thành **`http://host.docker.internal:8787`**. Không cần đổi gì ở server (nó bind `127.0.0.1:8787`, Docker Desktop vẫn tới được như đã đo). Sửa xong chạy lại `curl https://api.tapme.space/healthz` phải ra `{"ok":true}`.

## 2. Mọi chỗ trỏ host cũ và hành động

Lệnh: `git grep -n -e 'nguyens-mac-mini' -e 'tailff11b4' -e '8443' -- . ':!Cargo.lock' ':!package-lock.json'` trên nhánh `test/ban-thu-2`.

**Trước khi sửa** (trên `eaf02de`), nơi trỏ vào server là: `.github/workflows/win-test-build.yml` (biến `RLT_ACCOUNT_API_BASE` và bước kiểm URL trong binary), và các tài liệu. Mã Rust của client không chứa host nào (địa chỉ chỉ đến từ `option_env!`).

| Vị trí | Hành động |
|---|---|
| `.github/workflows/win-test-build.yml:17` | **Đã đổi.** `RLT_ACCOUNT_API_BASE: https://api.tapme.space`; bước kiểm URL trong binary đếm `api.tapme.space`. Dòng 17 còn lại chỉ là chú thích "tailnet cũ chạy song song" |
| `src-tauri/src/account/mod.rs` | **Đã đổi.** Thêm `DEFAULT_RELEASE_API_BASE = "https://api.tapme.space"` (mục 4) |
| `docs/trien-khai-server-mac-mini.md` dòng 15, 22, 42, 66, 121, 127 đến 137, 254, 300 đến 303, 316 | **Giữ** (mô tả tailnet cũ vẫn chạy song song, lệnh gỡ tailscale). Em thêm 1 ghi chú đầu file trỏ về báo cáo này |
| `docs/ban-thu-2-windows-bao-cao.md:74, 92, 94, 95` | **Giữ** (báo cáo lịch sử của bản thử 2 lần dựng trước, ghi đúng sự thật lúc đó) |
| `docs/noi-lease-bao-cao.md:98` | **Giữ** (nhắc Tailscale serve 8443 là lịch sử) |
| `crates/rlt-javis-ask/src/url_class.rs:224`, `src-tauri/src/external.rs:111` | **Giữ**, không liên quan: `https://127.0.0.1:8443` và `soniox.com:8443` là chuỗi trong test/danh sách chặn URL |
| `server/deploy`, `README`, cấu hình bản thử khác | Không có chỗ nào chứa host cũ (grep cho 0 kết quả ngoài bảng) |

Grep **sau khi sửa** (trên commit `fb1b2ce`) cho đúng các dòng trong bảng trên và không có dòng nào ngoài bảng. Tailnet cũ không bị tắt, không dùng Funnel.

## 3. Google OAuth (đọc mã)

Loại client: **Desktop** (`GOOGLE_DESKTOP_CLIENT_ID`, `server/src/config.rs:182`), đăng nhập qua trình duyệt hệ thống, PKCE S256, redirect **loopback**.

- Client tạo redirect: `crates/rlt-account/src/client.rs:256-258` bind `127.0.0.1:<cổng ngẫu nhiên>`, `redirect_uri = http://127.0.0.1:{port}/callback`. Mở `GOOGLE_AUTH` ở dòng 11 (`accounts.google.com`).
- Client gửi mã lên server: `client.rs:288-291`, `POST {api_base}/v1/auth/google/exchange` với `code`, `code_verifier`, `redirect_uri`, `nonce`. `api_base` chỉ phải bắt đầu bằng `https://` ở bản phát hành (`client.rs:101-103`).
- Server kiểm `redirect_uri`: `server/src/google_exchange.rs:53-63` (`loopback_redirect_ok`) chỉ nhận `http://127.0.0.1:<cổng>=1024>/callback`, dòng 191-192 từ chối còn lại. Server đổi mã với Google ở dòng 137-199 từ máy chủ, dùng `redirect_uri` do client gửi, không ghép từ host của server. Drive có cùng kiểm tra (`server/src/drive_exchange.rs:16, 104`).
- ID token được kiểm theo `aud = client_id` và `nonce`, không dùng host.

**Kết luận: không có đường nào phụ thuộc host cũ hay host mới.** Redirect URI đăng ký ở Google là loopback của máy người dùng; origin trình duyệt không tham gia (Desktop, không dùng JavaScript origin).

**Chủ phải thêm ở Google Cloud Console: không có mục nào cho tên miền `api.tapme.space`.** Không thêm "Authorized redirect URI" hay "Authorized JavaScript origin" (client Desktop không có hai ô này). Chỉ cần kiểm hai thứ em không xem được từ mã: (a) màn hình đồng ý OAuth nếu đang ở chế độ **Testing** thì mọi email thử (trong `allowed-emails.txt`) phải có trong danh sách Test users; (b) chỉ khi sau này phát hành công khai, "Authorized domains" của màn hình đồng ý sẽ cần `tapme.space` (chưa cần cho bản thử).

## 4. Địa chỉ cấu hình được lúc build, mặc định bản phát hành

Biến build: **`RLT_ACCOUNT_API_BASE`** (đọc bằng `option_env!` ở `src-tauri/src/account/mod.rs:77`). Mặc định bản phát hành: `https://api.tapme.space`. Bản debug không có mặc định (không gọi mạng nếu chưa cấu hình, như cũ) và vẫn đọc được biến lúc chạy. Diff:

```rust
pub const DEFAULT_RELEASE_API_BASE: &str = "https://api.tapme.space";

/// runtime (chỉ debug) > build (RLT_ACCOUNT_API_BASE) > mặc định bản phát hành
fn resolve_api_base(runtime: Option<String>, compiled: Option<String>, release: bool) -> Option<String> {
    let clean = |s: String| Some(s.trim().to_string()).filter(|s| !s.is_empty());
    runtime.and_then(clean).or_else(|| compiled.and_then(clean))
        .or_else(|| release.then(|| DEFAULT_RELEASE_API_BASE.to_string()))
}
// api_base(): resolve_api_base(runtime, compiled, !cfg!(debug_assertions))
```

Test mới `api_base_precedence_runtime_then_build_then_release_default` pass (mục 7). CI `win-test-build.yml` vẫn đặt biến tường minh và kiểm chuỗi `api.tapme.space` có trong exe.

## 5. Tin header Cloudflare, CORS/Host, đăng nhập/lease/heartbeat

### 5.1 CF-Connecting-IP / X-Forwarded-For

Trước khi sửa, server dùng thẳng `stream.peer_addr()` (`http.rs`): sau tunnel mọi yêu cầu có IP `127.0.0.1`, nên **giới hạn tốc độ theo IP (`limits.rs`, `/v1/auth/nonce`, `/v1/auth/google/exchange`, Drive) gộp thành một xô chung cho cả Internet**: một người gửi dồn là khoá luôn người dùng thật. `X-Forwarded-For` chưa được đọc ở đâu cả.

Đã sửa (`server/src/http.rs`, hàm `client_ip`): dùng `CF-Connecting-IP` **chỉ khi** (1) bật `RLT_TRUST_CF_CONNECTING_IP=1` (**mặc định TẮT**), (2) kết nối tới từ **loopback** (cloudflared cùng máy; Cloudflare đè header này ở edge nên khách bên ngoài không giả được), (3) giá trị phân tích được thành đúng **một IP** (từ chối `1.2.3.4, 5.6.7.8`, `1.2.3.4:80`, chuỗi rác). **`X-Forwarded-For` không bao giờ được đọc.** Kết nối từ địa chỉ không phải loopback gửi header giả thì bị bỏ qua. Log truy cập (`METHOD PATH STATUS`) vốn không ghi IP, nên chỉ có IP cho rate limit và bộ đếm chạm trần.

Giới hạn còn lại cần chủ biết: khi bật cờ này, nguồn **loopback khác** cũng được tin, tức là yêu cầu qua `tailscale serve` (tailnet cũ, cũng đi từ 127.0.0.1) có thể tự gửi `CF-Connecting-IP` giả. Chỉ thành viên tailnet làm được và hậu quả chỉ là chọn xô giới hạn tốc độ cho chính họ, không bypass allowlist email.

**Chưa bật trên server đang chạy**: binary đang chạy là bản cũ (không có mã này), và plist LaunchAgent không đặt `RLT_TRUST_CF_CONNECTING_IP`. Chủ cần, khi triển khai bản mới: dựng lại `rlt-account-server` từ nhánh này, thêm `RLT_TRUST_CF_CONNECTING_IP=1` vào plist rồi `rltctl.sh restart`. Em **không** làm bước này (đụng server đang chạy). Kiểm trực tiếp qua tunnel: **CHƯA ĐO** (tunnel đang 502); chỉ có test đơn vị.

### 5.2 CORS / Host

Server không đọc `Origin` hay `Host`, không phát header `Access-Control-*` (grep trong `server/src` không có kết quả). Client là app native, không phải trình duyệt, nên **không cần CORS** và việc không có CORS là đúng (trang web lạ không gọi API từ trình duyệt được). Server không phân nhánh theo `Host`, nên đổi tên miền không ảnh hưởng. Cloudflare tự chuyển `Host: api.tapme.space` mà server bỏ qua.

### 5.3 blocked_v1, allowlist, 5 phút

Đọc từ plist (chỉ in biến không bí mật) và mã, **không thay đổi gì**:

```
RLT_ACCOUNT_BIND=127.0.0.1:8787
RLT_ACCOUNT_BLOCKED_V1=true            (mặc định mã cũng true: config.rs:195, 351)
RLT_ACCOUNT_LEASE_BACKEND=real
RLT_ACCOUNT_ALLOWED_EMAILS_FILE=/Users/Shared/rlt-server/etc/allowed-emails.txt   (2 email)
RLT_INTERNAL_ALLOWLIST_FILE=/Users/Shared/rlt-server/etc/internal-allowlist.txt
```

- `blocked_v1` **vẫn bật**; backend thật chỉ cấp lease cho email trong `internal-allowlist.txt` (`lease.rs:191-214`). Em không sửa file nào trong `/Users/Shared/rlt-server/etc` hay plist.
- **Giới hạn 5 phút/lượt không tồn tại ở server:** `lease_max_seconds: 3600` (`config.rs:216`), không có biến môi trường đổi giá trị này, và `RLT_INTERNAL_CAP_DAY_SECONDS` / `_MONTH_SECONDS` không được đặt trong plist. "Dưới 5 phút" trong `docs/ban-thu-2-windows-bao-cao.md:101` chỉ là **lời dặn người thử**, không phải chốt chặn. Khoá Soniox thật có thể sống tới 3600 giây một lease. Nếu chủ muốn chốt thật, cần một thay đổi server riêng (em không làm vì ngoài phạm vi và đổi hành vi lease).

### 5.4 Đăng nhập, lấy lease, heartbeat qua api.tapme.space

**CHƯA ĐO.** Lý do: (1) tunnel đang 502 (mục 1); (2) đăng nhập cần Google thật và trình duyệt của chủ; (3) lấy lease/heartbeat cần token phiên sau đăng nhập, và lease thật sẽ gọi Soniox thật, em không chạy. Đã đo thay thế: server gốc trả 200 ở `127.0.0.1:8787` và tailnet; luồng nonce, đổi mã Google, lease, heartbeat chạy trên IdP giả trong test (mục 7).

## 6. Nhánh test/ban-thu-2 và installer Windows

`main` không đổi: `main = origin/main = cdb5f8062be98296bc95b2344157e2f4d3b16e9c` trước và sau (kiểm ở worktree `/Volumes/Node/rlt-merge-final-main` và `git rev-parse main origin/main`).

`test/ban-thu-2` đã tồn tại sẵn từ trước (dựng từ origin/main + `feat/noi-lease`), và đã gộp đủ 5 nhánh yêu cầu. Cả 5 nhánh đều tồn tại và `git merge-base --is-ancestor <nhánh> HEAD` đúng cho cả 5 và `origin/main`. Em chỉ **thêm 1 commit** (mã đổi địa chỉ) và 1 commit báo cáo này. Không push.

| Thành phần | Hash |
|---|---|
| `origin/main` | `cdb5f8062be98296bc95b2344157e2f4d3b16e9c` |
| `fix/dang-nhap-loi-dich-vu` | `6661802b44f28f2e5408354c71fc23166ce6a9a2` |
| `fix/cong-tac-nguon-am-thanh` | `fa4df0d053824d484b3e6c64009b1324e56c8d97` |
| `fix/bien-ban-draft-no-connection` | `6c6868653947f5c600db2faea026165cd22a9bd4` |
| `feat/gioi-thieu-thong-tin` | `8d1b2b610254b00eb8721341f66b46f73ba737c7` |
| `fix/n5-hien-thi` | `ef44cc906d0670f9e012759d96f235c8f8869149` |
| `test/ban-thu-2` trước khi em sửa (merge xong 5 nhánh) | `eaf02de02fb297eb8a0ab4443910ac477c07f227` |
| `test/ban-thu-2` sau commit mã đổi địa chỉ | `fb1b2ce77b3f58959ee79386d83ac286106eb9df` |
| `origin/test/ban-thu-2` (xa, cũ hơn, chưa có 5 nhánh) | `da4197ebc20e792722880f9f899d575f89ee461d` |

(Hash commit báo cáo: xem `git log -1 -- docs/doi-dia-chi-tapme-bao-cao.md` trên nhánh; không ghi vào chính file để khỏi vòng lặp.)

**Installer: CHƯA ĐO.** Máy này là macOS, không có toolchain Windows/NSIS; dựng chéo Tauri sang Windows không được hỗ trợ ổn định. File thử cũ trên GitHub Actions (log `github-actions-47858238155`) dựng từ commit **trước** khi đổi địa chỉ, URL nhúng là tailnet cũ, nên **không dùng lại** được. Em không được push (quy tắc vai Developer: push là việc sau cổng của chủ). Lệnh dựng, chủ tự chạy khi đồng ý:

```
git -C /Volumes/Node/rlt-ban-thu-2 push origin test/ban-thu-2      # đẩy fb1b2ce và commit báo cáo; xa hiện ở da4197e
gh workflow run win-test-build.yml --ref test/ban-thu-2 -R manhhope/recorder-live-translate-v3
gh run watch -R manhhope/recorder-live-translate-v3                # artifact win-ban-thu-2: *-setup.exe + url-embedded.txt
# sau đó: sha256 file *-setup.exe; xem url-embedded.txt (số lần thấy api.tapme.space >= 1, nếu 0 thì job tự fail)
```

Workflow này không tag, không Release, không ký, giữ artifact 7 ngày.

## 7. Test đã chạy (output thật)

```
$ cargo test -p rlt-account-server
lib: 37 passed; tests/account.rs: 18; allowlist: 3; chong_quen_tat_phien: 37; drive_exchange: 14;
google_exchange: 15; http: 5; idtoken_rs256: 19; internal_test: 19; lease: 18   -> 0 failed
$ cargo test -p rlt-account          -> 22 passed, 25 passed, 9 passed, 5 passed (1 ignored), 0 failed
$ cargo test -p rlt-app account      -> 7 passed; 0 failed
   (gồm account::tests::api_base_precedence_runtime_then_build_then_release_default)
$ cargo test -p rlt-account-server client_ip
test http::client_ip_tests::header_is_ignored_when_trust_is_off ... ok
test http::client_ip_tests::header_is_used_only_from_loopback_when_trusted ... ok
test http::client_ip_tests::bad_or_missing_header_falls_back_to_peer ... ok
```

Không sửa hay làm yếu test cũ nào; chỉ thêm 4 test mới. Không chạy test Soniox thật (đang `ignored`).

## 8. An toàn

- Không đụng khoá bí mật: không có token, khoá Soniox hay secret trong diff hay trong báo cáo (đã grep mẫu `AIza`, `sk-`, `GOCSPX`, `ghp_`: chỉ xuất hiện ở các báo cáo cũ, dạng mô tả lệnh grep). Plist chỉ in biến không bí mật.
- Không dùng Funnel, không đổi cấu hình Cloudflare, không đổi plist/allowlist/server đang chạy, không tắt tailnet.
- Container alpine tạm ở mục 1 đã tự xoá (`--rm`).

## 9. Việc còn lại của chủ

1. Cloudflare: đổi dịch vụ của `api.tapme.space` thành `http://host.docker.internal:8787`, rồi `curl https://api.tapme.space/healthz` phải ra `{"ok":true}`.
2. Kiểm DNS từ máy ngoài Mac mini (resolver hệ thống máy này không phân giải được).
3. Duyệt, rồi dựng lại server từ nhánh này, đặt `RLT_TRUST_CF_CONNECTING_IP=1`, restart.
4. Chạy workflow dựng installer (mục 6), cài trên Windows, thử đăng nhập bằng email trong allowlist. Lưu ý không có chốt 5 phút ở server (mục 5.3).
5. Google Cloud Console: không thêm gì cho tên miền; chỉ kiểm danh sách Test users nếu màn hình đồng ý đang ở chế độ Testing.
