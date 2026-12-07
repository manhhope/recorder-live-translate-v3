# Triển khai server tài khoản Sayboth trên Mac mini

> **Cập nhật 2026-12-07 (đổi địa chỉ):** bản thử 2 trỏ tới **`https://api.tapme.space`** (Cloudflare Tunnel, cloudflared -> `http://localhost:8787`). Địa chỉ tailnet bên dưới VẪN chạy song song, không tắt, và được giữ lại trong tài liệu này làm lịch sử. Chi tiết, điều kiện và kết quả đo: `docs/doi-dia-chi-tapme-bao-cao.md`.

Ngày: 2026-12-07. Người làm: Developer. Trạng thái: **đã chạy thật trên Mac mini, trong tailnet, chưa mở ra Internet**. Đây vẫn là server MÔ PHỎNG (khóa giả `.invalid`), `blocked_v1` BẬT. Không có khóa Soniox thật nào được cấp hay gọi.

## 1. Tóm tắt

| Mục | Giá trị |
|---|---|
| Mã chạy | `origin/main` @ `ba0ad90` cộng 1 commit trên nhánh **`deploy/server-mac-mini`** (`37e9069`): thêm danh sách email cho phép. Chưa merge main, chưa tag, chưa push |
| Worktree | `/Volumes/Node/rlt-server-macmini` (nhánh `deploy/server-mac-mini`) |
| Binary đang chạy | `/Users/Shared/rlt-server/bin/rlt-account-server` (build `--release` từ worktree trên) |
| Cổng nội bộ | `127.0.0.1:8787` |
| Địa chỉ cho client | **`https://nguyens-mac-mini.tailff11b4.ts.net:8443`** (tailnet only) |
| launchd | LaunchAgent `vn.sayboth.account-server`, `KeepAlive`, `RunAtLoad` |
| Log | `/Users/Shared/rlt-server/logs/server.out.log` (truy cập: `METHOD PATH STATUS`) và `server.err.log` |
| Funnel | **Không bật** |

### Hai điểm lệch so với yêu cầu, cần chủ biết

1. **Cổng 8443, không phải 443.** Cổng 443 của tên miền này đã được `tailscale serve` dùng để proxy về `127.0.0.1:7777` (Javis). Em không ghi đè. Server Sayboth dùng `https://nguyens-mac-mini.tailff11b4.ts.net:8443`. Cùng tên miền, thêm `:8443`.
2. **Thư mục chạy nằm ở `/Users/Shared/rlt-server`, không nằm trên ổ `/Volumes/Node`; bản sao secret nằm ở đó.** Lý do: tiến trình chạy dưới launchd mà đọc file trên ổ ngoài `/Volumes/Node` bị macOS (TCC, `kTCCServiceSystemPolicyRemovableVolumes`) chặn chờ hộp thoại "Allow" trên màn hình, headless không bấm được (đã thử, tiến trình treo ở lệnh `open`; Python của Javis cũng treo y hệt khi chạy qua launchd). Vì vậy `.account-pepper` và `.google-oauth-secret` được **sao chép** (`cp`, không đọc nội dung) sang `/Users/Shared/rlt-server/secrets/` (thư mục `700`, file `600`, đã `cmp` khớp bản gốc). Biến vẫn là `RLT_*_FILE` trỏ đường dẫn file. Bản gốc ở `/Volumes/Node/JavisOS/` giữ nguyên. `.soniox-key` KHÔNG được sao chép vì server hiện chưa có đường gọi Soniox thật (xem mục 8).

## 2. Mã đã sửa (nhánh riêng)

Server hiện chưa có danh sách email cho phép (`blocked_v1` chỉ chặn đường cấp lease THẬT, không chặn email). Để có "allowlist email nội bộ" như yêu cầu, em thêm đúng một tính năng nhỏ:

| File | Thay đổi |
|---|---|
| `server/src/config.rs` | Trường `Config.allowed_emails`; hàm `email_allowed`; đọc `RLT_ACCOUNT_ALLOWED_EMAILS_FILE` (mỗi dòng một email, bỏ dòng trống và `#`); file không đọc được hoặc không có email nào thì **server từ chối khởi động** (không rơi về "ai cũng được"); `Debug` chỉ in số lượng; test `allowed_emails_file_is_parsed_and_fails_closed` |
| `server/src/service.rs` (hàm `login`, ngay sau `idtoken::verify`) | Email ngoài danh sách: 403 `email_not_allowed`, không tạo tài khoản, không dùng nonce |
| `server/tests/allowlist.rs` (mới) | 3 test: chặn email ngoài và không tạo gì; so sánh sau chuẩn hóa Gmail; danh sách rỗng giữ hành vi cũ |
| `server/deploy/macos/*` (mới) | `vn.sayboth.account-server.plist`, bản `.daemon.plist` (cho LaunchDaemon, mục 7), `rltctl.sh` |
| `docs/trien-khai-server-mac-mini.md` (mới) | Tài liệu này |

Test: `cargo test -p rlt-account-server` toàn bộ qua (31 + 18 + 3 + 14 + 15 + 5 + 19 + 18 test, 0 fail).

Giới hạn: danh sách chỉ chặn ở bước ĐĂNG NHẬP. Phiên đã cấp cho một email sau đó bị gỡ khỏi danh sách vẫn sống tới khi hết hạn (hiện chưa có tài khoản nào). Đổi danh sách cần khởi động lại server.

**Client: không sửa file nào.** Địa chỉ API của app không nằm trong file cấu hình, mà đọc từ biến môi trường `RLT_ACCOUNT_API_BASE` **lúc biên dịch** (`src-tauri/src/account/mod.rs:53`; bản debug còn đọc được lúc chạy, dòng 54). `.github/workflows/release.yml` hiện không đặt biến này. Muốn app trỏ về server này:
- Build thử: `RLT_ACCOUNT_API_BASE=https://nguyens-mac-mini.tailff11b4.ts.net:8443 npm run tauri build` (hoặc `cargo tauri build`).
- Chạy debug không cần build lại: `RLT_ACCOUNT_API_BASE=... cargo tauri dev`.
- Muốn vào bản phát hành: thêm biến vào khối `env:` của bước build trong `release.yml` (việc của chủ duyệt, em không đụng).

## 3. Lệnh dựng và chạy

```sh
# build
cd /Volumes/Node/rlt-server-macmini
cargo test -p rlt-account-server
cargo build --release -p rlt-account-server
install -m 755 target/release/rlt-account-server /Users/Shared/rlt-server/bin/rlt-account-server

# thư mục chạy (ổ khởi động, tránh TCC)
mkdir -p /Users/Shared/rlt-server/{bin,data,logs,etc,secrets}
chmod 700 /Users/Shared/rlt-server /Users/Shared/rlt-server/{data,etc,secrets}
cp /Volumes/Node/JavisOS/.account-pepper      /Users/Shared/rlt-server/secrets/.account-pepper
cp /Volumes/Node/JavisOS/.google-oauth-secret /Users/Shared/rlt-server/secrets/.google-oauth-secret
chmod 600 /Users/Shared/rlt-server/secrets/.* /Users/Shared/rlt-server/etc/allowed-emails.txt

# nạp launchd (plist phải nằm trên ổ khởi động, xem mục 9)
launchctl bootstrap gui/$(id -u) /Users/nguyenmanh/Library/LaunchAgents/vn.sayboth.account-server.plist

# tailscale serve (không động tới cổng 443)
/Applications/Tailscale.app/Contents/MacOS/Tailscale serve --bg --https=8443 http://127.0.0.1:8787
```

Biến môi trường (chỉ đường dẫn, không có giá trị bí mật), nằm trong plist:

| Biến | Giá trị |
|---|---|
| `RLT_ACCOUNT_BIND` | `127.0.0.1:8787` |
| `RLT_ACCOUNT_DB` | `/Users/Shared/rlt-server/data/account.sqlite3` |
| `RLT_ACCOUNT_BLOCKED_V1` | `true` |
| `RLT_ACCOUNT_LEASE_BACKEND` | `real` (từ nhánh feat/noi-lease; với `BLOCKED_V1=true` là chế độ nội bộ, chỉ email trong `RLT_INTERNAL_ALLOWLIST_FILE` được cấp lease) |
| `RLT_INTERNAL_ALLOWLIST_FILE` | `/Users/Shared/rlt-server/etc/internal-allowlist.txt` (chmod 600, sửa được, đọc lại mỗi request, thiếu file thì chặn tất cả) |
| `RLT_SONIOX_API_KEY_FILE` | `/Users/Shared/rlt-server/secrets/.soniox-key` (chmod 600; chỉ ở bộ nhớ server, app chỉ nhận khoá tạm) |
| `RLT_ACCOUNT_PEPPER_FILE` | `/Users/Shared/rlt-server/secrets/.account-pepper` |
| `RLT_GOOGLE_CLIENT_SECRET_FILE` | `/Users/Shared/rlt-server/secrets/.google-oauth-secret` |
| `RLT_ACCOUNT_ALLOWED_EMAILS_FILE` | `/Users/Shared/rlt-server/etc/allowed-emails.txt` (1 email của chủ, sửa được) |

Không đặt `RLT_ACCOUNT_FAKE_IDP` (bản release cũng bỏ qua), không đặt `RLT_DRIVE_OAUTH_*` (chưa có secret Drive, xem mục 8).

## 4. File launchd

`/Users/nguyenmanh/Library/LaunchAgents/vn.sayboth.account-server.plist` (bản sao trong repo: `server/deploy/macos/`):

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>vn.sayboth.account-server</string>
  <key>ProgramArguments</key>
  <array><string>/Users/Shared/rlt-server/bin/rlt-account-server</string></array>
  <key>EnvironmentVariables</key>
  <dict>
    <key>RLT_ACCOUNT_BIND</key><string>127.0.0.1:8787</string>
    <key>RLT_ACCOUNT_DB</key><string>/Users/Shared/rlt-server/data/account.sqlite3</string>
    <key>RLT_ACCOUNT_BLOCKED_V1</key><string>true</string>
    <key>RLT_ACCOUNT_LEASE_BACKEND</key><string>real</string>
    <key>RLT_INTERNAL_ALLOWLIST_FILE</key><string>/Users/Shared/rlt-server/etc/internal-allowlist.txt</string>
    <key>RLT_SONIOX_API_KEY_FILE</key><string>/Users/Shared/rlt-server/secrets/.soniox-key</string>
    <key>RLT_ACCOUNT_PEPPER_FILE</key><string>/Users/Shared/rlt-server/secrets/.account-pepper</string>
    <key>RLT_GOOGLE_CLIENT_SECRET_FILE</key><string>/Users/Shared/rlt-server/secrets/.google-oauth-secret</string>
    <key>RLT_ACCOUNT_ALLOWED_EMAILS_FILE</key><string>/Users/Shared/rlt-server/etc/allowed-emails.txt</string>
  </dict>
  <key>WorkingDirectory</key><string>/Users/Shared/rlt-server/data</string>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
  <key>ThrottleInterval</key><integer>10</integer>
  <key>StandardOutPath</key><string>/Users/Shared/rlt-server/logs/server.out.log</string>
  <key>StandardErrorPath</key><string>/Users/Shared/rlt-server/logs/server.err.log</string>
</dict>
</plist>
```

## 5. Output lệnh thật

Địa chỉ gốc: `B=https://nguyens-mac-mini.tailff11b4.ts.net:8443`.

### 5.1 `tailscale serve` và Funnel (2026-12-07 12:41)

```
$ tailscale serve status
https://nguyens-mac-mini.tailff11b4.ts.net (tailnet only)
|-- / proxy http://127.0.0.1:7777

https://nguyens-mac-mini.tailff11b4.ts.net:8443 (tailnet only)
|-- / proxy http://127.0.0.1:8787

$ tailscale funnel status
https://nguyens-mac-mini.tailff11b4.ts.net:8443 (tailnet only)
|-- / proxy http://127.0.0.1:8787

https://nguyens-mac-mini.tailff11b4.ts.net (tailnet only)
|-- / proxy http://127.0.0.1:7777
```

Cả hai mục đều ghi `(tailnet only)`, không có dòng `(Funnel on)`: Funnel TẮT.

### 5.2 `/healthz` (server đặt tên endpoint là `/healthz`, không phải `/health`)

```
$ curl -s -i $B/healthz
HTTP/2 200
cache-control: no-store
content-type: application/json
content-length: 11

{"ok":true}
```

### 5.3 `/v1/auth/nonce`

```
$ curl -s -i -X POST $B/v1/auth/nonce | head -1
HTTP/2 200
$ curl -s -X POST $B/v1/auth/nonce
{"client_id":"982827538530-8lisee646evfr7bee1j6m5jnt21avsn8.apps.googleusercontent.com","expires_in":300,"nonce":"57dda0fef0676421576d558fed1c3b9f","terms_version":"2026-12"}
```

### 5.4 Giới hạn tốc độ (nonce: 30 yêu cầu mỗi 60 giây mỗi IP)

Sau 62 giây nghỉ, gửi 34 yêu cầu liên tiếp, in mã trạng thái:

```
200 200 200 200 200 200 200 200 200 200 200 200 200 200 200 200 200 200 200 200 200 200 200 200 200 200 200 200 200 200 429 429 429 429
$ curl -s -i -X POST $B/v1/auth/nonce | sed -n '1p;$p'
HTTP/2 429
{"error":"rate_limited","message":"qua nhieu yeu cau nonce tu dia chi nay","retry_after":60}
# nghỉ 62 giây
$ curl -s -o /dev/null -w '%{http_code}\n' -X POST $B/v1/auth/nonce
200
```

### 5.5 Các đường khác trên bản release (thật)

```
# id_token giả ký HS256 (nhà cung cấp giả bị tắt ở bản release)
POST /v1/auth/google  -> HTTP/2 401 {"error":"invalid_token","message":"thuat toan khong duoc chap nhan"}
# Drive chưa cấu hình (chưa có secret Drive)
POST /v1/drive/refresh -> HTTP/2 503 {"error":"drive_not_configured","message":"Google Drive chua duoc cau hinh o may chu"}
# không phiên
GET /v1/account -> HTTP/2 401 {"error":"session_invalid","message":"thieu phien"}
```

### 5.6 `blocked_v1` và allowlist email: kiểm bằng curl thật nhưng trên bản **debug** riêng

Bản release không có nhà cung cấp Google giả, và đăng nhập Google thật cần người bấm trên trình duyệt, nên **email ngoài danh sách chưa được thử bằng đăng nhập Google thật trên server đang chạy** (xem mục 8, việc cho chủ). Thay vào đó em chạy tạm một bản debug cùng mã (cổng `127.0.0.1:8799`, `RLT_ACCOUNT_FAKE_IDP=1`, allowlist chứa một email thử, `RLT_ACCOUNT_LEASE_BACKEND=real`, `BLOCKED_V1=true`, DB trong bộ nhớ), curl HTTP thật, rồi tắt nó:

```
### email NGOAI allowlist
{"error":"email_not_allowed","message":"email nay chua duoc phep dung dich vu"}
HTTP 403
### email TRONG allowlist
{"account":{"active_lease":false,"backend":"real","blocked_v1":true,... "email":"noi.bo@example.test","plan":"trial",...}
HTTP 200
### POST /v1/lease (backend=real, blocked_v1=true)
{"error":"blocked_v1","message":"cap lease that dang bi chan (blocked_v1) cho den khi co van ban dong y cua nha cung cap (V-1)"}
HTTP 403
```

Nhật ký của bản debug (chỉ `METHOD PATH STATUS`, không có token):

```
POST /v1/auth/nonce 200
POST /v1/auth/google 403
POST /v1/auth/nonce 200
POST /v1/auth/google 200
POST /v1/lease 403
POST /v1/lease/heartbeat 403
```

### 5.7 Tự chạy lại sau khi bị kill, và dừng/khởi động

```
pid cu: 82087   (ghi lai luc kiem thu, truoc cac lan stop/start sau do)
$ kill -9 82087
pid moi: 82446
$ curl -s $B/healthz
{"ok":true}
$ launchctl print gui/501/vn.sayboth.account-server | grep -E "runs =|last exit"
	runs = 2

$ rltctl.sh stop   ; curl $B/healthz  -> 502
$ rltctl.sh start  ; curl $B/healthz  -> {"ok":true}
$ rltctl.sh restart; curl $B/healthz  -> {"ok":true}
```

### 5.8 Quét log tìm bí mật

```
OK: log khong chua .account-pepper          (grep -q -F -f <file secret> <log>, chỉ lấy mã thoát)
OK: log khong chua .google-oauth-secret
grep -c -i -E "bearer|session_token|eyJ|id_token|client_secret" server.err.log  -> 0
grep -c -i -E "bearer|session_token|eyJ|id_token|client_secret" server.out.log  -> 0
```

Nội dung `server.out.log` chỉ gồm các dòng `GET /healthz 200`, `POST /v1/auth/nonce 200`, `POST /v1/auth/google 401`, `POST /v1/drive/refresh 503`, `GET /v1/account 401`. `server.err.log` chỉ có hai dòng khởi động (`blocked_v1=true backend=Simulated fake_idp=false google_login=san_sang bind=127.0.0.1:8787`).

## 6. Vận hành

Công cụ: `/Users/Shared/rlt-server/bin/rltctl.sh` (bản trong repo: `server/deploy/macos/rltctl.sh`).

| Việc | Lệnh |
|---|---|
| Trạng thái | `rltctl.sh status` |
| Dừng (kèm không tự chạy lại tới khi `start`) | `rltctl.sh stop` (= `launchctl bootout gui/$(id -u)/vn.sayboth.account-server`) |
| Khởi động | `rltctl.sh start` (= `launchctl bootstrap gui/$(id -u) /Users/nguyenmanh/Library/LaunchAgents/vn.sayboth.account-server.plist`) |
| Khởi động lại (sau đổi allowlist, đổi binary) | `rltctl.sh restart` (= `launchctl kickstart -k ...`) |
| Xem log | `rltctl.sh logs` |
| Gỡ proxy tailscale | `tailscale serve --https=8443 off` |
| Cập nhật bản mới | build lại, `install -m 755 ... /Users/Shared/rlt-server/bin/rlt-account-server`, `rltctl.sh restart` |
| Sửa allowlist | sửa `/Users/Shared/rlt-server/etc/allowed-emails.txt`, `rltctl.sh restart` |

Log không tự xoay vòng. Mức ghi rất nhỏ (một dòng mỗi yêu cầu); chủ nên cắt tay định kỳ hoặc nhờ thiết lập `newsyslog` (cần quyền quản trị).

Sao lưu: `/Users/Shared/rlt-server/data/account.sqlite3` (dùng `sqlite3 ... ".backup ..."`, không chép file thô khi đang chạy). Pepper: xem mục 8.

## 7. Tự chạy lại khi máy khởi động lại: **chưa kiểm được, cần chủ**

- `KeepAlive` đã kiểm (mục 5.7): server chết thì launchd chạy lại sau tối đa 10 giây.
- Sau khi **khởi động lại máy** thì chưa chắc tự chạy: tài khoản `nguyenmanh` có thư mục home ở `/Volumes/Node/nguyenmanh`, và launchd từ chối nạp mọi plist nằm trên ổ đó (`launchctl bootstrap` báo `5: Input/output error`, chỉ nạp được plist nằm trên ổ khởi động). Vì vậy LaunchAgent trong `~/Library/LaunchAgents` (thư mục launchd quét khi đăng nhập) không dùng được; plist đang nạp nằm ở `/Users/nguyenmanh/Library/LaunchAgents`, thư mục launchd KHÔNG quét tự động khi đăng nhập. Em không reboot máy để thử.
- Cách chắc chắn, cần `sudo` (em không có): cài LaunchDaemon chạy từ lúc khởi động, không cần ai đăng nhập:

```sh
sudo cp /Volumes/Node/rlt-server-macmini/server/deploy/macos/vn.sayboth.account-server.daemon.plist /Library/LaunchDaemons/vn.sayboth.account-server.plist
sudo chown root:wheel /Library/LaunchDaemons/vn.sayboth.account-server.plist && sudo chmod 644 /Library/LaunchDaemons/vn.sayboth.account-server.plist
# tránh chạy hai bản: gỡ bản LaunchAgent đang chạy rồi nạp daemon
launchctl bootout gui/$(id -u)/vn.sayboth.account-server
sudo launchctl bootstrap system /Library/LaunchDaemons/vn.sayboth.account-server.plist
```

Bản daemon giống hệt plist ở mục 4, chỉ thêm `<key>UserName</key><string>nguyenmanh</string>` để chạy bằng tài khoản thường. `tailscale serve` được Tailscale tự nhớ qua lần khởi động lại.

## 8. Việc chủ phải làm

1. **Sao lưu `.account-pepper` ngoài máy này** (trình quản lý mật khẩu). Mất pepper: mọi người đăng nhập lại và sổ dùng thử hết tác dụng chống lạm dụng. Hiện có 2 bản trên máy (gốc ở `/Volumes/Node/JavisOS/` và bản chạy ở `/Users/Shared/rlt-server/secrets/`). Đổi pepper ở một nơi thì phải đổi cả hai.
2. **Cài LaunchDaemon bằng `sudo`** (mục 7) nếu muốn server tự chạy sau khi khởi động lại máy. Hoặc, nếu muốn server đọc thẳng secret ở `/Volumes/Node/JavisOS/`, cấp quyền cho `rlt-account-server` ở System Settings > Privacy & Security > Full Disk Access (hoặc "Allow" ở hộp thoại ổ ngoài) rồi đổi đường dẫn trong plist, xóa bản sao secret.
3. **Google Cloud Console**: đăng nhập dùng client Desktop (loopback `redirect_uri` do app tự tạo), nên đổi địa chỉ server không buộc thêm redirect URI cho đăng nhập. Cần làm: (a) thêm email của chủ (và nhân viên thử) vào **Test users** của màn hình đồng ý OAuth nếu app đang ở Testing; (b) **Drive**: chưa có client Drive riêng và chưa có secret Drive (`/Volumes/Node/JavisOS/` không có file này), nên `/v1/drive/*` đang trả 503 `drive_not_configured`. Muốn dùng Drive: tạo client Drive (Desktop) riêng, lưu secret vào file `600`, thêm `RLT_DRIVE_OAUTH_CLIENT_ID` và `RLT_DRIVE_OAUTH_CLIENT_SECRET_FILE` vào plist, `restart`.
4. **Đặt hạn mức chi tiêu Soniox** trên dashboard Soniox (phanh cuối). Hiện server chưa gọi Soniox: đường `LeaseBackend::Real` trả 501 (chưa cài), nên **không có thử Soniox nào** trong lần triển khai này, và `.soniox-key` chưa được dùng.
5. **Thử đăng nhập Google thật bằng email NGOÀI danh sách** (một lần, bằng app build với `RLT_ACCOUNT_API_BASE` như mục 2): kỳ vọng 403 `email_not_allowed`, và `GET`/`log` không có token. Em không làm được vì cần người bấm trên trình duyệt. Sửa `/Users/Shared/rlt-server/etc/allowed-emails.txt` cho đúng email Google sẽ dùng thử (hiện là một email của chủ).
6. **Quyết định cách cho nhân viên truy cập từ ngoài tailnet** (mục 10), và tự bật nếu chọn Funnel.
7. **Duyệt merge nhánh `deploy/server-mac-mini` vào main và tag** nếu muốn giữ tính năng allowlist. Em không merge, không tag, không push.
8. Nếu muốn app (bản phát hành) trỏ về server này: thêm `RLT_ACCOUNT_API_BASE` vào bước build trong `release.yml`. Lưu ý đổi địa chỉ API sau này phải phát hành lại app.

## 9. Hạn chế đã biết (không phải lỗi mới của đợt này)

- **IP thật chưa được xử lý (F20 trong `ke-hoach-dung-server.md`)**: server dùng IP của socket. Sau `tailscale serve`, mọi yêu cầu đến từ `127.0.0.1`, nên giới hạn "theo IP" thành MỘT xô chung cho tất cả người dùng (đã thấy ở mục 5.4: 30 yêu cầu nonce mỗi phút cho cả hệ thống). Một người gửi dồn có thể làm người khác bị 429. Chấp nhận được cho thử nội bộ vài người; cần làm F20 trước khi mở rộng.
- Vẫn là mô phỏng: lease trả khóa giả. Chưa có `reported_seconds`, trần ngày/tháng, `request_id`, v.v. (F9 đến F17).
- `tailscale serve` chỉ phục vụ máy trong tailnet; máy khác muốn dùng phải vào tailnet (mục 10).
- Plist bị launchd từ chối nếu nằm trên `/Volumes/Node` (mục 7), nên mọi tệp chạy nằm ở `/Users/Shared/rlt-server`.

## 10. Truy cập từ ngoài tailnet cho nhân viên: hai phương án và rủi ro

| | A. Cài Tailscale cho từng nhân viên (khuyến nghị) | B. Bật Tailscale Funnel |
|---|---|---|
| Cách làm | Mời từng người vào tailnet (hoặc chia sẻ riêng máy này qua "Share node") và cài ứng dụng Tailscale | `tailscale funnel --bg --https=8443 http://127.0.0.1:8787` (lệnh cho chủ tự chạy; 8443 là một trong các cổng Funnel cho phép) |
| Ai truy cập được | Chỉ thiết bị đã được duyệt | Bất kỳ ai trên Internet biết địa chỉ |
| Rủi ro chính | Nhân viên phải cài và đăng nhập Tailscale; thêm người vào tailnet là cấp thêm quyền thấy các máy khác nếu ACL lỏng (nên dùng Share node hoặc ACL giới hạn cổng 8443) | Các endpoint công khai như `/healthz` và `/v1/auth/nonce` bị mở ra Internet; giới hạn IP đang gộp thành một xô chung (mục 9) nên **bị gửi dồn là khóa luôn người dùng thật**; đăng nhập vẫn bị allowlist chặn nhưng quét/dò đường dẫn thì không; máy nhà mất mạng hay điện là mất dịch vụ |
| Đảo ngược | Gỡ thiết bị khỏi tailnet | `tailscale funnel --https=8443 off` |

Khuyến nghị: dùng phương án A cho giai đoạn G0/G1 (kế hoạch `ke-hoach-dung-server.md`). Chưa bật Funnel cho tới khi có F20 (IP thật) và có người cần truy cập mà không cài được Tailscale.

## 11. Đổi sang VPS sau

Server là một file chạy cộng một file SQLite, nên dời đơn giản:

1. Trên VPS: `cargo build --release -p rlt-account-server` (hoặc chép binary cùng kiến trúc), đặt vào `/opt/rlt/bin/`.
2. Sao lưu DB trên Mac mini: `sqlite3 /Users/Shared/rlt-server/data/account.sqlite3 ".backup /tmp/account.sqlite3"`, chép sang VPS (`scp`), `chmod 600`. Chép **đúng pepper cũ** (không đổi, nếu không mọi phiên mất hiệu lực), cùng secret Google, file allowlist.
3. Chạy bằng systemd dưới một người dùng riêng, cùng các biến `RLT_*` ở mục 3 (đường dẫn Linux), `RLT_ACCOUNT_BIND=127.0.0.1:8787`, `blocked_v1` giữ BẬT.
4. HTTPS: Caddy làm reverse proxy trước (tự xin chứng chỉ), như `ke-hoach-dung-server.md` mục 3. **Làm F20 (IP thật qua `X-Forwarded-For` từ proxy tin cậy) trước khi mở công khai.**
5. Đổi `RLT_ACCOUNT_API_BASE` về tên miền mới, **build lại và phát hành lại app** (địa chỉ nằm trong app lúc biên dịch). Trong thời gian chuyển, giữ Mac mini chạy song song tới khi mọi bản app cũ được cập nhật.
6. Gỡ Mac mini: `rltctl.sh stop`, `tailscale serve --https=8443 off`, xóa `/Users/Shared/rlt-server/secrets/` (bản sao secret) và xóa LaunchDaemon nếu đã cài.
