# F20 - IP that cho server tai khoan (cong 8787) - bao cao

Nhanh: `feat/ip-that-8787`, tach tu `feat/soniox-chan-chi-tieu` (eefea78, nen main f1095aa). Chua merge, chua push, chua deploy (Cong 2 do chu duyet).

## Hien trang tim thay
Nen da co san: co `RLT_TRUST_CF_CONNECTING_IP` (mac dinh tat), `http::client_ip` chi tin `CF-Connecting-IP` khi ket noi toi tu loopback, IP sai dinh dang roi ve dia chi ket noi, `X-Forwarded-For` khong bao gio doc (commit b228737). Ten co giu nguyen `RLT_TRUST_CF_CONNECTING_IP` (khong doi sang ten admin de khong lam vo cau hinh dang chay).

## Thay doi trong nhanh nay (chi `server/src/http.rs` va test moi)
1. Tieu de `CF-Connecting-IP` lap (2 dong tro len) bi bo, roi ve dia chi ket noi.
2. Khoa gioi han tan suat: IPv6 gop theo /64 (`rate_key_ip`), IPv4-mapped IPv6 ve IPv4. Ap dung cho moi bo gioi han dung `Request.peer` (nonce, drive exchange, drive refresh).
3. Test qua socket that `127.0.0.1:0`: `server/tests/ip_that.rs` (7 test) + 1 test don vi cho `rate_key_ip`.

Hop dong API khong doi: khong them route, field, ma loi. Chi doi khoa xo gioi han ben trong server.

## Bat / tat co
Chi bat khi server nghe sau cloudflared cung may (Tunnel -> 127.0.0.1:8787). Khong bat khi mo thang ra mang ngoai khong qua proxy tin cay (khi do chi loopback duoc tin nen header tu ngoai van bi bo, nhung khong co loi ich).

- Bat: them vao moi truong chay that (plist LaunchAgent cua server, nhom `EnvironmentVariables`):
  `<key>RLT_TRUST_CF_CONNECTING_IP</key><string>1</string>` roi chu tu nap lai LaunchAgent (restart do chu thuc hien).
- Tat: bo khoa do (hoac dat `0`) roi nap lai. Mac dinh la tat.
- Kiem sau khi bat (chu chay): `curl -s -X POST -H 'CF-Connecting-IP: 203.0.113.1' https://api.tapme.space/v1/auth/nonce` hai may/IP khac nhau khong con chung xo 429.

## Hoan tac
- Muc co: tat co nhu tren (hanh vi tro lai y nhu truoc F20: mot xo chung theo 127.0.0.1).
- Muc ma: `git revert <hash commit nhanh nay>` hoac khong merge nhanh; binary dang chay khong bi doi cho den khi chu build va thay.

## Xac minh
- `cargo test -p rlt-account-server --test ip_that`: 7/7 pass (co tat: header gia bi bo, mot xo chung; co bat: dung header, hai IP hai xo; header sai roi ve ket noi; header lap bi bo; XFF vo hieu; IPv6 cung /64 chung xo, /64 khac thi khong; ket noi khong phai loopback khong tin header du co bat, bind vao IP LAN cua may).
- `cargo test --workspace --no-fail-fast`: exit 0, 92 ket qua "test result: ok", 0 hong (dong "bad: ExitStatus... foreign exceptions" la dau ra co chu y cua mot test tien trinh con, khong phai loi).
- `cargo clippy --workspace --all-targets`: exit 0, 0 canh bao.
- Cac test cu (account, lease, allowlist, google_exchange, http, drive_exchange) van qua.

## Gioi han con lai
- Header `CF-Connecting-IP` chi dang tin duoc neu moi ket noi loopback deu den tu cloudflared; neu tren may con tien trinh cuc bo khac, no co the gia IP. Chap nhan duoc tren Mac mini rieng.
- Gioi han toan cuc (`nonce_global_per_min`) van la lop chan cuoi cung.
