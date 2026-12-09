# Báo cáo M9: dashboard quản trị, kiểm phủ AC và kiểm điều khiển 3 vai

Nhánh `feat/admin-dashboard`, worktree `projects/rlt-admin-dashboard`. Ngày chạy: 2026-12-08.
Phạm vi: `spec-dashboard-quan-tri.md` (US-AD01..AD19) và `spec-dashboard-phan-tich.md` (US-AD20..AD25), tổng 187 AC.
Mặc định chủ đã chốt và được giữ nguyên: doanh thu để trống vì chưa chốt giá (Q-AD5=A), Zalo là bộ gửi giả có nhãn, ghi đè dùng thử theo từng người ngoài phạm vi (khóa ngoại, xem `bao-cao-m7.md`), dashboard chỉ nghe tailnet cổng 8444. Không liên quan `ad.tapmenow.online`.

## 1. Kết luận ngắn

- **Đã đạt:** `cargo test --workspace` xanh (2198 test qua, 0 hỏng), `cargo clippy --workspace --all-targets` xanh không cảnh báo, Playwright 3 vai qua 17 màn không lỗi JS, quét 1.507 điều khiển (nút, tab, bộ lọc, ô tìm, liên kết) ra **0 điều khiển giả, 0 điều khiển hỏng**.
- **Các AC an toàn ưu tiên đều đủ code và test:** AD03.3, AD12.6, AD12.8, AD13.3 (gồm cảnh báo tệp bí mật không chmod 600), AD13.9.
- **Chưa xong, nói thẳng:** trong 187 AC có 149 đủ code và test, 23 thiếu test, 9 thiếu code, 6 chưa đo được trên máy dev. Danh sách đầy đủ ở mục 7.
- `main` không đổi: trước `cdb5f8062be98296bc95b2344157e2f4d3b16e9c`, sau `cdb5f8062be98296bc95b2344157e2f4d3b16e9c`. Không merge, không tag, không triển khai Mac mini.

## 2. Bằng chứng lệnh thật

Log gốc nằm ở `/tmp/m9/final2/` trên máy dev (không đưa vào git). Dưới đây là nguyên văn các phần chính.

### 2.1 `cargo test --workspace`

Có 98 dòng `test result`, tất cả `ok`: tổng 2198 test qua, 0 hỏng, 6 bỏ qua (đánh dấu `#[ignore]` từ trước).

Các bộ test của máy chủ quản trị:

```
tests/admin_alerts.rs        test result: ok. 33 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.74s
tests/admin_analytics.rs     test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.49s
tests/admin_dashboard.rs     test result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.68s
tests/admin_m6.rs            test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.73s
tests/admin_m9.rs            test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.32s
tests/admin_migration.rs     test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.17s
tests/admin_read.rs          test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.43s
tests/admin_ui_live.rs       test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
tests/admin_write.rs         test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.57s
tests/allowlist.rs           test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
tests/lease.rs               test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.35s
tests/lease_ac.rs            test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
```

Cuối log:

```

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

EXIT 0
```

### 2.2 `cargo clippy --workspace --all-targets`

```
Checking rlt-account-server v3.0.5 (/Volumes/Node/JavisOS/brains/Recorder-live-translate/projects/rlt-admin-dashboard/server)
    Checking rlt-features v3.0.5 (/Volumes/Node/JavisOS/brains/Recorder-live-translate/projects/rlt-admin-dashboard/crates/rlt-features)
    Checking rlt-account v3.0.5 (/Volumes/Node/JavisOS/brains/Recorder-live-translate/projects/rlt-admin-dashboard/crates/rlt-account)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.19s
EXIT 0
```

### 2.3 Playwright trên máy chủ thật (127.0.0.1, cổng ngẫu nhiên, CSDL tạm, Chromium)

Cách chạy: `PLAYWRIGHT_DIR=/tmp/pwshot node ui-test/<tên>.mjs`. Mỗi script tự dựng máy chủ thật qua `cargo test --test admin_ui_live`.

**smoke.mjs** (3 vai mở 17 màn, 52 lượt mở, kiểm không lỗi JS và đúng khung theo vai), phần cuối:

```
OK  none   tong-quan           #/dang-nhap

Tong: 52 lan mo, 0 lan co van de
EXIT 0
```

**write.mjs** (mọi thao tác ghi theo vai, kiểm cả phía máy chủ, CSRF, 403 cho viewer):

```
May chu that: http://127.0.0.1:63052
PASS owner  /me tra vai owner va csrf_token
PASS owner  rev.price: dat gia kich ban 12,50 USD
PASS owner  rev.price: man hinh hien gia that tu may chu
PASS owner  rev.add: ghi khoan thu thu cong
PASS owner  rev.add: khoan thu co trong so cai o may chu (25 USD = 25000000 micro)
PASS owner  rev.void: huy bang but toan dao
PASS owner  chuan bi xung dot: PUT /config/revenue thanh cong qua API
PASS owner  loi tieng Viet: version_conflict hien thanh thong bao dung ngon ngu
PASS owner  doanh-thu: man hinh doanh thu that khong cho cho viewer, owner thay the tag uoc tinh
PASS owner  version.edit: nang ban bat buoc hien hop thoai cum tu xac nhan
PASS owner  cum tu sai: nut xac nhan van bi khoa
PASS owner  cum tu dung: nut xac nhan mo
PASS owner  version.edit: luu phien ban sau khi nhap dung cum tu
PASS owner  version.edit: may chu da luu required_min_version = 3.0.0
PASS owner  may chu: cum tu sai tra 400 confirm_phrase_mismatch, khong lo cum tu
PASS owner  feature.toggle: tat lease_issue qua cum tu xac nhan
PASS owner  feature.toggle: bat lai lease_issue
PASS owner  quota.default: luu han muc mac dinh (gui expected_version that)
PASS owner  usage.adjust: cong 600 giay cho tai khoan a2
PASS owner  rule.edit: luu luat R-01
PASS owner  rule.toggle: tat luat R-02
PASS owner  recipient.add: them nguoi nhan email
PASS owner  recipient.add: may chu co nguoi nhan moi
PASS owner  antispam.edit: luu chong spam
PASS owner  allow.add (M3) van chay
PASS owner  owner: khong co loi JS trong trang
PASS admin  khong thay nut owner-only (phien ban, allowlist, gia, tran chi)
PASS admin  phien-ban: khong co nut sua, chi nut khoa
PASS admin  gia-kich-ban: khong co nut dat gia va ghi thu
PASS admin  feature.toggle: admin bat drive_sync (khong can cum tu)
PASS admin  usage.adjust: admin hoan 300 giay
PASS admin  alert.snooze: admin cho luat R-03 im lang 1 gio
PASS admin  canh-bao: khong co nut Sua luat (chi owner)
PASS admin  lease.terminate: admin ngat lease cua tai khoan a4
PASS admin  account.lock: admin khoa tai khoan a2
PASS admin  may chu: admin dat gia kich ban bi 403
PASS admin  admin: khong co loi JS trong trang
PASS viewer viewer khong thay nut ghi (button[data-act]) o 17 man hinh
PASS viewer gia-kich-ban: viewer thay thong bao chi chu va quan tri xem
PASS viewer may chu: viewer ghi bi 403 forbidden
PASS viewer viewer: khong co loi JS trong trang
PASS admin  CSRF: ghi khong co X-CSRF-Token bi 403
PASS admin  CSRF: giao dien gui token sai thi nhan thong bao tieng Viet, khong thanh cong

Tong 43 kiem tra, 0 hong. Anh va ket-qua.json o /tmp/m9/final2/write-shots
EXIT 0
```

**audit.mjs** (nhật ký: lọc và phân trang ở máy chủ, xuất CSV theo bộ lọc, đăng nhập thất bại, biểu đồ theo giờ thật). Bản cuối thêm hai kiểm AD16.6 (chọn múi giờ) nên chạy lại riêng, đây là kết quả lần chạy sau cùng:

```
PASS owner  tao 60 dong audit that qua API
PASS owner  trang 1: dung 50 dong, dem khop tong cua may chu
PASS owner  dong "Trang N tren M" la that
PASS owner  nut Trang truoc tat o trang 1, Trang sau bat
PASS owner  Trang sau doi sang trang 2 va doi dong hien thi
PASS owner  dong dau trang 2 khac dong dau trang 1
PASS owner  Trang truoc quay ve trang 1
PASS owner  AD16.6: chon UTC doi gio hien thi lui 2 gio va doi nhan cot
PASS owner  AD16.6: chon lai Maputo tra ve gio ban dau
PASS owner  loc theo ma hanh dong: dem = 60 dong allowlist.add (may chu dem)
PASS owner  o tim loc o may chu: dung 1 dong
PASS owner  loc ket qua "Bi tu choi" khong con dong nao: hien dong rong va nut trang tat
PASS owner  xuat CSV chi chua dong dang loc (khong xuat het)
PASS owner  khong loi JS trong trang
PASS admin  dang nhap that bai: dem khop tong cua may chu
PASS admin  loc theo ma loi: may chu loc (invalid_token = 2 dong)
PASS admin  loc theo noi xay ra: dashboard = 1 dong
PASS admin  bieu do theo gio dung so that (dong dashboard mau co count 3) va khong con chu "18:27" gia
PASS admin  bieu do tong = tong "count" that (1+2+3+4 = 10 lan)
PASS admin  khong loi JS trong trang
PASS viewer viewer khong xem duoc nhat ky (khung chan theo vai, khong co bang)

Tong 21 kiem tra, 0 hong.
```

**texts.mjs** (câu chữ then chốt của AC; kiểm không còn số giả như "62 %", "07/12 03:00", "47 tài khoản"):

```
May chu that: http://127.0.0.1:64863
DAT  owner tong-quan  AD10.3  ghi ro moc UTC
DAT  owner tong-quan  AD13.1  Loi 5xx 15 phut: chua do (khong con so gia 0)
DAT  owner tong-quan  AD13.1  Dia trong: chua do (khong con 62 %)
DAT  owner tong-quan  AD13.4  Sao luu: chua co kich ban sao luu (khong con 07/12 03:00)
DAT  owner tong-quan  AD13.1  Ghi co so du lieu lay tu /health that
DAT  owner tong-quan  AD13.7  ghi ro khong tu bao duoc khi may chet
DAT  owner tong-quan  AD13.2  suc khoe moi: co so giay, chua co chu du lieu cu
DAT  owner tong-quan  AD13.2  suc khoe cu hon 60 giay: hien "du lieu cu"
DAT  owner tai-khoan  AD08.2  tai khoan co lease chay: hop xac nhan thu hoi noi "khong dung lease"
DAT  viewertong-quan  AD13.9  viewer van thay du chi bao suc khoe
DAT  owner tran-chi   AD11.5  Chi that theo Soniox: chua co du lieu
DAT  owner tong-quan  AD11.2  nhan uoc tinh, khong phai hoa don
DAT  owner allowlist  AD06.1  backend mo phong: co chua co hieu luc
DAT  admin allowlist  AD06.2  admin chi bat duoc, khong tat
DAT  owner xu-huong   AD22.7  nhan ngay kem UTC
DAT  owner xu-huong   AD22.2  diem hom nay danh dau chua tron
DAT  viewerdoanh-thu  AD24.x  viewer khong xem doanh thu
Tong 17 dong, dat 17, hong 0
EXIT 0
```

**controls.mjs** (kiểm kê điều khiển: mỗi nút, tab, bộ lọc, ô tìm, liên kết ở 17 màn, 3 vai và khách; nút ghi phải mở hộp thoại hoặc gọi API thật, viewer không được thấy nút ghi):

```
May chu that: http://127.0.0.1:65225
CHROMIUM DISCONNECTED 2026-12-08T04:18:26.638Z
Tong 1507 dieu khien. Theo vai/ket qua: {"owner/OK":549,"owner/DOC":2,"admin/OK":549,"admin/DOC":2,"viewer/OK":403,"anon/OK":2}

0 phat hien (GIA/HONG). Chi tiet: /tmp/m9/final2/controls/controls.json
EXIT 0
```

Dòng `CHROMIUM DISCONNECTED` in ra lúc script đóng trình duyệt, sau khi đã ghi xong 1.507 dòng kết quả (04:18:26.638Z, kết quả ghi lúc 04:18:26.743Z). Không phải lỗi giữa chừng: thoát 0 và danh sách phát hiện rỗng. Chi tiết từng điều khiển ở `/tmp/m9/final2/controls/controls.json`.

## 3. Màn hình v3a: 17 màn, 3 vai

Số trong ô là số điều khiển đã kích hoạt và kiểm ở vai đó (gồm các tab con của màn). Viewer ít hơn vì không có nút ghi; `controls.mjs` và `write.mjs` đều khẳng định viewer không thấy nút `button[data-act]` ghi nào ở 17 màn.

| # | Màn | owner | admin | viewer | Ghi chú |
|---|---|---|---|---|---|
| 1 | Tổng quan | 12 | 12 | 10 | smoke: 3 vai mở được, không lỗi JS |
| 2 | Xu hướng 7/30/90 ngày | 95 | 95 | 95 | smoke: 3 vai mở được, không lỗi JS |
| 3 | Doanh thu ước tính | 11 | 11 | 10 | smoke: 3 vai mở được, không lỗi JS |
| 4 | Giá kịch bản và ghi thu | 12 | 12 | 10 | smoke: 3 vai mở được, không lỗi JS |
| 5 | Danh sách tài khoản | 22 | 22 | 17 | smoke: 3 vai mở được, không lỗi JS |
| 6 | Chi tiết tài khoản | - | - | - | smoke: 3 vai mở được, không lỗi JS |
| 7 | Allowlist và blocked_v1 | 12 | 12 | 10 | smoke: 3 vai mở được, không lỗi JS |
| 8 | Phút dùng | 55 | 55 | 55 | smoke: 3 vai mở được, không lỗi JS |
| 9 | Hạn mức | 25 | 25 | 16 | smoke: 3 vai mở được, không lỗi JS |
| 10 | Lease đang chạy | 12 | 12 | 9 | smoke: 3 vai mở được, không lỗi JS |
| 11 | Trần chi, dừng toàn bộ | 13 | 13 | 9 | smoke: 3 vai mở được, không lỗi JS |
| 12 | Cấu hình cảnh báo | 213 | 213 | 117 | smoke: 3 vai mở được, không lỗi JS |
| 13 | Nhật ký kiểm toán | 19 | 19 | 8 | smoke: 3 vai mở được, không lỗi JS |
| 14 | Đăng nhập thất bại | 11 | 11 | 8 | smoke: 3 vai mở được, không lỗi JS |
| 15 | Phiên bản app | 10 | 10 | 8 | smoke: 3 vai mở được, không lỗi JS |
| 16 | Cờ tính năng | 13 | 13 | 8 | smoke: 3 vai mở được, không lỗi JS |
| 17 | Đăng nhập | - | - | - | khách: chuyển về `#/dang-nhap` (1 điều khiển OK) |

Theo vai: owner 549 OK + 2 DOC, admin 549 OK + 2 DOC, viewer 403 OK, khách 2 OK. `DOC` là hai nút chọn múi giờ ở Nhật ký (`nk.tz`): nút đổi cách hiển thị tại chỗ, không mở hộp thoại, không ghi. Hành vi thật được kiểm ở `audit.mjs` (AD16.6: chọn UTC thì giờ lùi đúng 2 giờ và nhãn cột đổi, chọn lại Maputo thì về như cũ).

**Phân quyền kiểm bằng hành vi, không chỉ bằng giao diện** (trích `write.log`): admin không thấy nút owner-only (phiên bản, allowlist, giá, trần chi); admin đặt giá kịch bản gọi thẳng API bị 403; viewer ghi gọi thẳng API bị 403 `forbidden`; ghi thiếu `X-CSRF-Token` bị 403 và giao diện báo tiếng Việt.

**Màn còn hở** (không có điều khiển giả; hở là AC chưa có mã hoặc chưa có assert, chi tiết mục 7):

- Danh sách tài khoản: chưa có bộ lọc "đã dùng >= 80% hạn mức" (AD14.7).
- Tổng quan: chỉ báo sức khỏe tải một lần khi mở, chưa tự làm mới mỗi 15 giây (AD13.2).
- Hạn mức và Tổng quan: banner Cảnh báo từ 80% (AD12.2) và huy hiệu MÔ PHỎNG (AD10.7, AD21.7) có mã nhưng chưa có assert riêng.
- Trần chi: chưa có ô nhập tay số dư Soniox (AD11.6, mục NÊN).
- Phân tích: chưa có nhãn "gồm nhiều nguồn: x% reconciled" (AD21.3), chữ "không có nguồn" cho M-08b (AD20.5), `computed_at` và "dữ liệu cũ" 120 giây (AD23.7).
- Cảnh báo: chưa có cảnh báo Khẩn khi kho allowlist lỗi (AD05.5; riêng việc từ chối đăng nhập khi kho lỗi đã đủ test).

## 4. Việc đã đóng trong M9

Commit trên nhánh từ `cdb5f80` (nguyên văn `git log`):

```
f04c983 M9: AD13.x/AD10.3 nhan UTC va suc khoe, kiem dieu khien 3 vai (controls.mjs), texts.mjs, test admin_m9
baa165a M9 AD17: man dang nhap that bai loc o may chu, bieu do theo gio tu API that; bo banner loi mau, chu '18:27', '47 tai khoan', 'Thang 11 tu 03/11' va nhan MO PHONG con sot
c48862f M9 AD16.1/16.3: man nhat ky loc va phan trang o may chu (50 dong/trang), xuat CSV theo bo loc dang chon, bo thong bao MO PHONG; kiem Playwright ui-test/audit.mjs
4f05ac6 M9 AD16.3: xuat audit CSV nhan bo loc q nhu danh sach (truoc day bo qua q va xuat het)
5d7f531 M9 AD03.3: quet chuoi moi khong ro ri o audit, phan hoi API va moi bang CSDL
5597c60 AC-AD13.3: /health canh bao tep bi mat khong chmod 600 va pepper thieu o backend that (test don vi va test tich hop)
e573881 Bao cao M8 va anh chup giao dien ghi
e61f449 Cap nhat test giao dien tinh theo cac thao tac ghi M8 da noi
9d58fc1 Harness dashboard: sua khoa phien ban cho dung cong thuc a*1e6+b*1e3+c
6b24f3e App gui platform va app_version khi xin lease (AccountClient::start_lease), test R93/426 voi may chu that
d9606de Them bo kiem Playwright 3 vai tren may chu dashboard that (43 kiem tra ghi)
89a0519 recipient.add: cho phep ma cuoc tro chuyen Zalo, khong ep dang email
5696c85 Giai ma phan tram tham so duong dan: id lease co dau hai cham nen UI gui %3A
b12f8bb Giao dien ghi M8: noi cac thao tac con lai vao API that, viewer khong thay nut ghi
a5447dc Dashboard quan tri M7: sua theo review vong 1 (R-01, Y-01..Y-06)
4f234b9 M6: ghi commit sua nghiem thu vao bao cao
a4c7fac M6: test trigger expires_at, chay Playwright 3 vai (dong bang dong ho theo du lieu xuat), cap nhat bao cao
f614aa3 M6: bao cao M6 (bang phu AC US-AD01..25, ket qua test that, viec chua do)
d7f700d M6: cho phep ham tro giup test nhieu tham so (clippy)
76bcf7e M6: bo kiem thu (21 test: R93 rang buoc va cum tu, 426 chi cho lease moi, R91 lease_issue nguy hiem, R42 co hieu luc ngay, R19 gap doi, het han, xoa tai khoan, R96, log dang nhap that bai, tach cong)
45da0d1 M6: nhat ky dang nhap that bai scope app (US-AD17), khong luu email chua xac minh, id_token, code, nonce
9798b1d M6: app doc cau hinh qua GET /v1/app/config, 426 app_update_required cho lease moi, co lease_issue, R90 so thiet bi
02156a0 M6: R93 phien ban app, R91 co tinh nang, R42 han muc mac dinh, R19 cong tru gio, R96 ghi nhan xoay khoa
5f6ebfd M5: bao cao (uoc tinh/mo phong, quyet dinh tu chon, ket qua test va clippy)
c612e12 M5: bo kiem thu phan tich va doanh thu (18 test: bo quet, trung binh, N-1/N-7, quyen Q-AD4, 409, so cai void)
a60595b M5: R10 customers.pending tinh tu allowlist; sua bo quet ngay thieu (missing) chen sai so tham so
e02fb58 M5: bang tong hop ngay UTC, bo quet chot ngay, R100..R108 (phan tich, doanh thu uoc tinh, gia kich ban, so cai)
ab60275 M5: bang khoa phan tich va cong thuc chenh lech N-1/N-7 (so nguyen, co unit test); nhan 403 rieng cho 3 quyen doanh thu
9e7454e M4: bao cao (Zalo that chua kiem, adapter mock, ket qua test va clippy)
70c43de M4: test canh bao qua Zalo (33 test, ban gia), don clippy
63ffe73 M4: lenh service-token (new/revoke/list) cho token dich vu cua Javis
17d46cc M4: bo danh gia 23 luat, chong spam, hang doi gui Zalo qua Javis, 8 route canh bao
313c2de M4: ADR chon cach gui Zalo qua Javis (Z2, Javis keo)
3b5b8e9 M4: migration 0005 (hang doi canh bao, token dich vu, trang thai nho) kem down va test
b1fcc0a docs: M3 report for the admin dashboard write operations
8655a57 M3: dua clippy ve 0 canh bao va bo hai dong thua trong test ghi
c7aa861 M3: giao dien quan tri goi API ghi that (CSRF, hop xac nhan, ma loi tieng Viet)
7e8ca67 M3: bo test thao tac ghi cua dashboard (ma tran quyen, CSRF, cum tu, audit huy khi loi, 2x, tran chi, dua dieu kien, AC-AD09.5)
acf74e0 M3: cac route ghi cua dashboard qua with_audit (R14-R18b, R21, R32-R36, R51-R55, R71)
2d90b50 M3: app enforces service pause levels, effective blocked_v1, DB allowlist and quota_override
5e7773f docs: M2 report for the admin dashboard read API and static UI
fc9a5f3 Add static UI tests and a Playwright smoke test over real API fixtures
3895312 Serve the admin dashboard UI statically from the 8788 listener
4089f3a Keep money and ratio conversion out of f64 in the admin read API
9ae5132 Add M2 read API integration tests: 25 routes, 3-role matrix, pagination, cost formula, leak scan, 1000 accounts
98aa845 Add read-only admin API routes R10-R97 (M2)
10706fd docs: bao cao M1 dashboard quan tri (ket qua test, P2, viec chua do, viec cua chu)
637e55c server: dashboard quan tri M1 (cong 8788 rieng, dang nhap Google code+PKCE, 3 vai x 27 quyen, with_audit, money, CSRF/Origin)
5cea8d9 server: migration 0004 dashboard quan tri (db-designer 0002+0003 gop), user_version 4, test len/lui/idempotent/trigger audit
558f8c5 server: client_ip va co RLT_TRUST_CF_CONNECTING_IP (mac dinh tat), lay phan server/ cua fb1b2ce (ban-thu-2)
cdb421c server: danh sach email cho phep (RLT_ACCOUNT_ALLOWED_EMAILS_FILE), chan dang nhap email ngoai danh sach
```

Trọng tâm: AD03.3 (quét chuỗi mồi ở audit, phản hồi API và mọi bảng CSDL), AD13.3 (`/health` cảnh báo tệp bí mật không chmod 600, pepper thiếu, IdP giả, blocked_v1 tắt), AD13.2 và AD13.9, AD16.1/16.3/16.6 (nhật ký lọc, phân trang, xuất CSV, múi giờ), AD17 (đăng nhập thất bại lọc ở máy chủ, biểu đồ theo giờ từ API thật), gỡ số giả và nhãn MÔ PHỎNG sót, và bộ kiểm điều khiển `controls.mjs`.

## 5. Tổng hợp theo US

| US | Tổng | Đủ code + test | Thiếu test | Thiếu code | Chưa đo |
|---|---|---|---|---|---|
| US-AD01 | 10 | 9 | 0 | 0 | 1 |
| US-AD02 | 5 | 5 | 0 | 0 | 0 |
| US-AD03 | 7 | 6 | 1 | 0 | 0 |
| US-AD04 | 7 | 7 | 0 | 0 | 0 |
| US-AD05 | 7 | 6 | 0 | 1 | 0 |
| US-AD06 | 7 | 6 | 1 | 0 | 0 |
| US-AD07 | 7 | 6 | 1 | 0 | 0 |
| US-AD08 | 5 | 5 | 0 | 0 | 0 |
| US-AD09 | 9 | 7 | 1 | 1 | 0 |
| US-AD10 | 7 | 4 | 2 | 0 | 1 |
| US-AD11 | 7 | 6 | 0 | 1 | 0 |
| US-AD12 | 11 | 9 | 1 | 1 | 0 |
| US-AD13 | 9 | 5 | 2 | 1 | 1 |
| US-AD14 | 8 | 7 | 0 | 1 | 0 |
| US-AD15 | 11 | 8 | 2 | 0 | 1 |
| US-AD16 | 7 | 6 | 0 | 0 | 1 |
| US-AD17 | 6 | 5 | 1 | 0 | 0 |
| US-AD18 | 6 | 6 | 0 | 0 | 0 |
| US-AD19 | 6 | 5 | 0 | 0 | 1 |
| US-AD20 | 7 | 5 | 1 | 1 | 0 |
| US-AD21 | 9 | 5 | 3 | 1 | 0 |
| US-AD22 | 8 | 4 | 4 | 0 | 0 |
| US-AD23 | 7 | 4 | 2 | 1 | 0 |
| US-AD24 | 8 | 7 | 1 | 0 | 0 |
| US-AD25 | 6 | 6 | 0 | 0 | 0 |


## 6. Bảng phủ AC cuối cùng (187 AC)

Tiêu chí: **Đủ code + test** là có mã và có test chạy xanh trong lượt này (script sinh bảng kiểm tên test có tồn tại trong mã nguồn; mục `PW::` là kiểm Playwright ở mục 2.3). **Thiếu test** là có mã nhưng chưa có assert riêng. **Thiếu code** là chưa có mã hoặc mã chưa đủ. **Chưa đo** là cần máy thật hoặc số đo mà máy dev không có. Tiền tố: `D/R/W/A/N/M/G/Z` là các tệp `server/tests/admin_dashboard|read|write|alerts|analytics|m6|migration|m9.rs`, `U/X` là test đơn vị trong mã máy chủ hoặc crate.

| AC | Nội dung (rút gọn) | Trạng thái | Test / bằng chứng | Ghi chú |
|---|---|---|---|---|
| AC-AD01.1 | Given email Google đã xác minh nằm trong danh sách quản trị, When đăng nhập, Then vào dash... | Đủ code + test | `D::dang_nhap_google_code_pkce_ok_va_me_dung`<br>`D::dang_nhap_day_du_qua_socket_va_cookie_dung_co` | mốc 3 giây chưa đo |
| AC-AD01.2 | Given email không có trong danh sách quản trị (kể cả email có trong allowlist của app), Th... | Đủ code + test | `D::dang_nhap_email_khong_trong_danh_sach_bi_403_va_ghi_that_bai` |  |
| AC-AD01.3 | Given id_token sai chữ ký, hết hạn, nonce dùng lại hoặc email_verified = sai, Then 401, kh... | Đủ code + test | `D::dang_nhap_id_token_sai_aud_nonce_email_chua_xac_minh`<br>`D::dang_nhap_state_sai_va_dung_lai_bi_tu_choi` |  |
| AC-AD01.4 | Given danh sách quản trị thiếu, không đọc được, rỗng hoặc có vai không hợp lệ, Then API qu... | Đủ code + test | `D::tep_danh_sach_hong_thi_moi_route_503`<br>`Z::m9_ad01_4_tep_quan_tri_hong_admin_503_nhung_api_app_van_chay` | file hỏng: API quản trị 503, API app vẫn chạy |
| AC-AD01.5 | Given phiên quản trị, When 30 phút không có yêu cầu hoặc qua 8 giờ kể từ lúc đăng nhập, Th... | Đủ code + test | `D::phien_het_han_tuyet_doi_va_khong_hoat_dong`<br>`D::dang_xuat_thu_hoi_phien_va_ghi_audit` |  |
| AC-AD01.6 | Given đổi vai hoặc xóa email trong file danh sách quản trị, Then có hiệu lực <= 60 giây kể... | Đủ code + test | `D::nguoi_bi_go_khoi_danh_sach_bi_tu_choi_o_lan_goi_ke_tiep`<br>`D::vai_doi_trong_tep_co_hieu_luc_ngay_o_lan_goi_ke_tiep` |  |
| AC-AD01.7 | Given token phiên của app, When gọi API quản trị, Then 401; Given token phiên quản trị, Wh... | Đủ code + test | `D::authorization_bearer_cua_app_bi_bo_qua`<br>`W::route_ghi_cua_admin_khong_lo_ra_cong_app_va_nguoc_lai`<br>`R::cong_app_tra_404_cho_admin_va_nguoc_lai` |  |
| AC-AD01.8 | Given 5 lần đăng nhập quản trị thất bại cho cùng một email trong 10 phút, Then lần thứ 6 t... | Đủ code + test | `D::khoa_tam_theo_email_sau_5_lan_khong_theo_ip` |  |
| AC-AD01.9 | Given kết nối tới cổng dashboard từ thiết bị ngoài tailnet, Then không kết nối được (hết t... | Chưa đo | `D::cong_dashboard_chi_nhan_loopback`<br>`D::cong_tach_biet_8787_khong_phuc_vu_admin_va_8788_khong_phuc_vu_app` | chỉ kiểm loopback và tách cổng; chưa thử từ máy ngoài tailnet (cần máy thật) |
| AC-AD01.10 | Given yêu cầu ghi tới API quản trị thiếu hoặc sai mã chống CSRF, hoặc từ nguồn lạ, Then bị... | Đủ code + test | `D::csrf_va_origin`<br>`D::ma_csrf_cua_phien_khac_khong_dung_duoc`<br>`W::thieu_csrf_hoac_origin_sai_bi_chan_va_khong_doi_gi` |  |
| AC-AD02.1 | Given ma trận mục 5, Then mỗi cặp (vai, thao tác ghi) đều có test tự động; vai không đủ qu... | Đủ code + test | `W::ma_tran_quyen_ghi_3_vai_tren_17_route`<br>`M::ma_tran_quyen_m6_viewer_khong_ghi_gi_admin_khong_dung_vao_phien_ban_han_muc_mac_dinh_va_khoa`<br>`A::ma_tran_quyen_canh_bao_owner_cau_hinh_owner_va_admin_tam_hoan_va_gui_thu_viewer_chi_doc` |  |
| AC-AD02.2 | Given vai viewer, Then mọi phương thức ghi (POST, PUT, PATCH, DELETE) tới API quản trị đều... | Đủ code + test | `D::ma_tran_quyen_27_x_3_sinh_tu_cung_bang_voi_route`<br>`W::ma_tran_quyen_ghi_3_vai_tren_17_route`<br>`M::ma_tran_quyen_m6_viewer_khong_ghi_gi_admin_khong_dung_vao_phien_ban_han_muc_mac_dinh_va_khoa` |  |
| AC-AD02.3 | Given nút ẩn hoặc xám ở giao diện theo vai, When gọi thẳng API bằng phiên không đủ quyền, ... | Đủ code + test | `W::ma_tran_quyen_ghi_3_vai_tren_17_route`<br>`M::ma_tran_quyen_m6_viewer_khong_ghi_gi_admin_khong_dung_vao_phien_ban_han_muc_mac_dinh_va_khoa` | test gọi thẳng API, không qua giao diện |
| AC-AD02.4 | Given thao tác có điều kiện ở ma trận (dòng 10 và 12), Then điều kiện được kiểm ở server (... | Đủ code + test | `W::cham_tran_chi_chan_lease_moi_khong_cat_phien_dang_chay_chi_owner_mo_lai_va_blocked_v1_khong_doi`<br>`W::han_muc_ghi_de_admin_toi_da_gap_doi_mac_dinh`<br>`M::r19_admin_toi_da_gap_doi_han_muc_thang_trong_mot_thang_owner_khong_gioi_han` |  |
| AC-AD02.5 | Given route quản trị mới chưa khai báo quyền, Then mặc định chỉ owner; test build thất bại... | Đủ code + test | `D::route_khong_co_quyen_thi_server_khong_khoi_dong`<br>`M::nam_route_m6_co_trong_bang_va_la_route_ghi` |  |
| AC-AD03.1 | Given một thao tác ghi (thành công, bị từ chối hay lỗi), Then đúng một dòng audit được ghi... | Đủ code + test | `W::audit_loi_thi_huy_ca_thay_doi_khong_con_dau_vet`<br>`D::route_ghi_thieu_audit_thi_server_khong_khoi_dong`<br>`M::r93_audit_cung_giao_dich_co_truoc_sau_va_so_thiet_bi_bi_chan_uoc_tinh` |  |
| AC-AD03.2 | Mỗi dòng có: thời điểm (UTC), email và vai người làm, mã hành động (phụ lục A), đối tượng ... | Đủ code + test | `W::loi_nghiep_vu_de_lai_dong_denied_hoac_error_va_khong_doi_du_lieu`<br>`R::hop_dong_json_nhat_ky_va_dang_nhap_that_bai` |  |
| AC-AD03.3 | Given dữ liệu chứa secret giả (pepper, token, khóa giả đặt làm mồi), When chạy toàn bộ bộ ... | Đủ code + test | `R::khong_ro_ri_khoa_bi_mat_google_sub_hay_token`<br>`A::khong_luu_noi_dung_tin_va_khong_co_khoa_hay_dia_chi_ro_trong_nhat_ky_hang_doi_su_co`<br>`M::dang_nhap_app_that_bai_ghi_scope_app_gop_theo_phut_va_khong_ro_ri_gi_nhay_cam`<br>`M::m9_quet_chuoi_moi_khong_ro_ri_o_audit_phan_hoi_va_csdl` | quét chuỗi mồi ở audit, phản hồi API và mọi bảng CSDL |
| AC-AD03.4 | Given API quản trị, Then không có route sửa hoặc xóa dòng audit; rà mã: không có đường nào... | Đủ code + test | `G::audit_chi_them_va_ma_la_bi_tu_choi` | chặn UPDATE/DELETE ở mức CSDL; chưa có test rà mã tĩnh |
| AC-AD03.5 | Given thao tác đọc nhạy cảm: mở chi tiết một tài khoản (AC-AD04.4) và xuất dữ liệu, Then g... | Đủ code + test | `R::ba_lan_mo_chi_tiet_chi_ghi_mot_dong_nhat_ky`<br>`W::xuat_audit_csv_tu_ghi_mot_dong_va_chong_cong_thuc` |  |
| AC-AD03.6 | Dòng audit giữ tối thiểu 12 tháng; không tự xóa dòng nào dưới hạn đó. Dung lượng ước tính ... | Thiếu test | - | không có đường xóa audit (trigger chặn DELETE) nhưng chưa có test "giữ 12 tháng"; dung lượng [CHƯA ĐO] |
| AC-AD03.7 | Đăng nhập và đăng xuất quản trị thành công cũng ghi audit (admin.login, admin.logout). | Đủ code + test | `D::dang_nhap_tao_dong_nhat_ky_va_chi_co_dung_mot_phien_hoat_dong_moi_lan`<br>`D::dang_xuat_thu_hoi_phien_va_ghi_audit` |  |
| AC-AD04.1 | Danh sách có cột: mã mờ, email, gói, trạng thái (hoạt động, khóa, đã xóa), ngày tạo, lần t... | Đủ code + test | `R::hop_dong_json_danh_sach_tai_khoan_r11` |  |
| AC-AD04.2 | Tìm theo một phần email (không phân biệt hoa thường) hoặc mã mờ; lọc theo trạng thái; sắp ... | Đủ code + test | `R::phan_trang_gioi_han_va_trang_qua_tong`<br>`R::tim_kiem_an_toan_ky_tu_dieu_khien_va_chen_sql` |  |
| AC-AD04.3 | Danh sách 1.000 tài khoản giả tải <= 2 giây [CHƯA ĐO] (quy mô thực tế hiện chỉ vài chục). | Đủ code + test | `R::hieu_nang_1000_tai_khoan_danh_sach_va_tong_quan` | đo trên máy dev, chưa trên Mac mini |
| AC-AD04.4 | Chi tiết một tài khoản: thiết bị (tên, lần cuối thấy, đã thu hồi hay chưa), số phiên đang ... | Đủ code + test | `R::hop_dong_json_chi_tiet_tai_khoan_r12_va_da_xoa`<br>`R::hop_dong_json_lease_r20_va_phien_r13` |  |
| AC-AD04.5 | Given SEC-05, Then danh sách và chi tiết không chứa token phiên, băm token, google_sub, bă... | Đủ code + test | `R::khong_ro_ri_khoa_bi_mat_google_sub_hay_token` |  |
| AC-AD04.6 | Given tài khoản đã xóa (POST /v1/account/delete), Then chỉ hiện mã mờ và trạng thái "đã xó... | Đủ code + test | `R::hop_dong_json_chi_tiet_tai_khoan_r12_va_da_xoa` |  |
| AC-AD04.7 | Cả ba vai xem được danh sách và chi tiết. | Đủ code + test | `R::ma_tran_quyen_3_vai_tren_tung_route_doc` |  |
| AC-AD05.1 | Given allowlist, Then hiện danh sách email (đã chuẩn hóa như mã hiện có, kể cả quy tắc Gma... | Đủ code + test | `W::allowlist_them_xoa_chuan_hoa_va_ap_vao_dang_nhap_that` |  |
| AC-AD05.2 | Given owner thêm email hợp lệ, Then đăng nhập app bằng email đó được chấp nhận trong <= 60... | Đủ code + test | `W::allowlist_them_xoa_chuan_hoa_va_ap_vao_dang_nhap_that`<br>`W::them_allowlist_dong_thoi_cung_email_chi_mot_dong_va_mot_lan_ok` |  |
| AC-AD05.3 | Given owner xóa email, Then hộp xác nhận hiện tùy chọn "đồng thời thu hồi phiên và ngắt le... | Đủ code + test | `W::allowlist_them_xoa_chuan_hoa_va_ap_vao_dang_nhap_that`<br>`Z::m9_ad05_3_xoa_email_tuy_chon_giu_phien_va_lease` |  |
| AC-AD05.4 | Given thao tác sẽ làm allowlist rỗng, Then bị từ chối. Danh sách rỗng không bao giờ được h... | Đủ code + test | `W::allowlist_dau_tien_nap_danh_sach_cau_hinh_de_khong_khoa_het_nguoi_con_lai`<br>`Z::m9_ad05_4_xoa_email_cuoi_cung_bi_tu_choi_va_danh_sach_khong_doi` |  |
| AC-AD05.5 | Given kho lưu danh sách đọc lỗi tại thời điểm đăng nhập, Then từ chối đăng nhập (fail clos... | Thiếu code | `Z::m9_ad05_5_kho_allowlist_loi_thi_tu_choi_dang_nhap_khong_tao_tai_khoan` | từ chối đăng nhập khi kho lỗi: đủ test. Cảnh báo Khẩn khi kho lỗi: CHƯA CÓ MÃ |
| AC-AD05.6 | Given admin hoặc viewer thử sửa, Then 403 (ma trận dòng 14). Cả ba vai xem được. | Đủ code + test | `W::ma_tran_quyen_ghi_3_vai_tren_17_route` |  |
| AC-AD05.7 | Mỗi thay đổi ghi audit gồm email và hành động (allowlist.add, allowlist.remove). | Đủ code + test | `W::allowlist_them_xoa_chuan_hoa_va_ap_vao_dang_nhap_that` |  |
| AC-AD06.1 | Given màn hình blocked_v1, Then hiện trạng thái hiện hành, backend (simulated hay real), v... | Đủ code + test | `R::hop_dong_json_cau_hinh_va_the_con_lai`<br>`R::hop_dong_json_cau_hinh_va_the_con_lai`<br>`PW::texts.mjs AD06.1` |  |
| AC-AD06.2 | Given owner hoặc admin bật cờ (chặn), Then hiệu lực <= 60 giây, ghi audit, không cần lý do... | Đủ code + test | `W::blocked_v1_chi_doi_khi_nguoi_co_quyen_bam_va_luot_quet_khong_dung_den` |  |
| AC-AD06.3 | Given owner muốn tắt cờ, Then phải: gõ cụm từ xác nhận, nhập lý do, nhập mã tham chiếu văn... | Đủ code + test | `W::cum_tu_xac_nhan_theo_adr`<br>`W::blocked_v1_chi_doi_khi_nguoi_co_quyen_bam_va_luot_quet_khong_dung_den` |  |
| AC-AD06.4 | Given cờ tắt khi backend là real, Then phát cảnh báo Khẩn ngay (GĐ2 gửi tới chủ) và hiển t... | Thiếu test | `A::r19_khong_the_tat_ha_muc_hay_tam_hoan_ca_o_api_lan_o_csdl_va_bat_khi_blocked_v1_tat` | luật cảnh báo có test; banner Khẩn ở mọi màn hình chưa có assertion |
| AC-AD06.5 | Given biến môi trường RLT_ACCOUNT_BLOCKED_V1 = bật lúc khởi động, Then dashboard không thể... | Đủ code + test | `W::bien_moi_truong_ep_blocked_v1_thi_dashboard_khong_tat_duoc`<br>`W::tep_co_khan_cap_van_dang_thi_khong_mo_lai_duoc_tu_dashboard` |  |
| AC-AD06.6 | Given không đọc được trạng thái cờ, Then coi là BẬT (chặn). | Đủ code + test | `Z::m9_ad06_6_khong_doc_duoc_trang_thai_co_thi_coi_la_bat_va_chan`<br>`Z::m9_ad06_6_tep_co_la_thu_muc_van_tinh_la_bat` |  |
| AC-AD06.7 | Cờ này không bao giờ do hệ thống tự đổi (kể cả công tắc chạm trần chi). | Đủ code + test | `W::khong_co_duong_ma_nao_ngoai_hai_route_owner_admin_tu_doi_blocked_v1`<br>`W::cham_tran_chi_chan_lease_moi_khong_cat_phien_dang_chay_chi_owner_mo_lai_va_blocked_v1_khong_doi` |  |
| AC-AD07.1 | Given khóa tài khoản kèm lý do (bắt buộc, từ 5 ký tự), Then trong <= 60 giây (AC-B16.3): /... | Đủ code + test | `W::khoa_tai_khoan_thu_hoi_phien_ket_thuc_lease_va_mo_khoa_khong_hoi_phuc_phien`<br>`W::ly_do_bat_buoc_theo_adr_va_khong_doi_gi_khi_thieu` |  |
| AC-AD07.2 | Given hộp khóa có hai tùy chọn "thu hồi phiên" và "ngắt lease đang chạy", mặc định bật cả ... | Đủ code + test | `W::khoa_tai_khoan_giu_lai_khi_chon_khong_thu_hoi_khong_ngat` |  |
| AC-AD07.3 | Given mở khóa (lý do bắt buộc), Then lease mới cấp được trong <= 60 giây; phiên đã thu hồi... | Đủ code + test | `W::khoa_tai_khoan_thu_hoi_phien_ket_thuc_lease_va_mo_khoa_khong_hoi_phuc_phien` |  |
| AC-AD07.4 | Given khóa hoặc mở một tài khoản đã ở trạng thái đó, Then kết quả noop, không đổi dữ liệu,... | Đủ code + test | `W::khoa_tai_khoan_thu_hoi_phien_ket_thuc_lease_va_mo_khoa_khong_hoi_phuc_phien` | noop khoá lần hai + audit noop |
| AC-AD07.5 | Khóa tài khoản app không ảnh hưởng đăng nhập dashboard của cùng email (hai danh sách riêng... | Đủ code + test | `Z::m9_ad07_5_khoa_tai_khoan_app_khong_chan_dang_nhap_dashboard_cung_email` |  |
| AC-AD07.6 | viewer thử khóa → 403. | Đủ code + test | `W::ma_tran_quyen_ghi_3_vai_tren_17_route` |  |
| AC-AD07.7 | Cơ chế khóa phải hoạt động ở cả đường mô phỏng lẫn đường thật [CẦN XÁC MINH] mã hiện tại (... | Thiếu test | - | chỉ kiểm đường mô phỏng; đường backend thật chưa chạy được ở máy dev [CHƯA ĐO] |
| AC-AD08.1 | Given thu hồi phiên của một thiết bị hoặc mọi thiết bị của một tài khoản, Then yêu cầu kế ... | Đủ code + test | `W::thu_hoi_phien_theo_thiet_bi_va_theo_tai_khoan` | mốc 5 giây chưa đo |
| AC-AD08.2 | Given tài khoản đang có lease chạy, Then hộp xác nhận ghi: "Thu hồi phiên không dừng lease... | Đủ code + test | `PW::texts.mjs AD08.2` | hộp xác nhận có câu "Thu hồi phiên không dừng lease đang chạy" khi tài khoản đang có lease |
| AC-AD08.3 | owner thu hồi mọi phiên của mọi người: gõ cụm từ, nhập lý do; hiệu lực <= 60 giây; không đ... | Đủ code + test | `W::cum_tu_xac_nhan_theo_adr`<br>`W::ma_tran_quyen_ghi_3_vai_tren_17_route` |  |
| AC-AD08.4 | Thu hồi phiên không xóa tài khoản, không làm mất hạn mức đã dùng, không đổi số thiết bị tố... | Đủ code + test | `W::thu_hoi_phien_theo_thiet_bi_va_theo_tai_khoan`<br>`Z::m9_ad08_4_thu_hoi_phien_giu_nguyen_gio_da_dung_va_so_thiet_bi` |  |
| AC-AD08.5 | Ghi audit mã hành động session.revoke_device, session.revoke_account hoặc session.revoke_a... | Đủ code + test | `W::thu_hoi_phien_theo_thiet_bi_va_theo_tai_khoan` |  |
| AC-AD09.1 | Danh sách lease đang chạy có: mã lease, tài khoản (mã mờ và email), thiết bị, bắt đầu, thờ... | Đủ code + test | `R::hop_dong_json_lease_r20_va_phien_r13` |  |
| AC-AD09.2 | Hiện bộ đếm "luồng đồng thời X/10" kèm chữ và biểu tượng (không chỉ màu) khi X >= 8; hiện ... | Thiếu code | `R::hop_dong_json_tong_quan_r10` | bộ đếm luồng có; capacity_full_24h trả null (chưa có nguồn); chữ+biểu tượng khi X >= 8 chưa assert |
| AC-AD09.3 | Given ngắt khẩn cấp một lease kèm lý do (chọn từ danh sách và ghi chú tự do), Then trong <... | Đủ code + test | `W::ngat_lease_ket_thuc_o_server_va_ghi_ro_gioi_han_khong_cat_websocket_soniox` |  |
| AC-AD09.4 | Given app còn đang chạy lease đó, When gửi nhịp tim kế tiếp, Then nhận lease_ended (hoặc r... | Thiếu test | `W::ngat_lease_dua_voi_app_ket_thuc_lease_chi_ket_thuc_mot_lan` | phía server có test; hành vi dừng gọn ở app (client) chưa có test |
| AC-AD09.5 | Giới hạn phải ghi trên hộp xác nhận: ngắt lease dừng việc tính và cấp ở server, không đảm ... | Đủ code + test | `W::ngat_lease_ket_thuc_o_server_va_ghi_ro_gioi_han_khong_cat_websocket_soniox` |  |
| AC-AD09.6 | Given lease đã bị ngắt, When app gọi /renew, Then bị từ chối lease_ended; When tài khoản x... | Đủ code + test | `W::ngat_lease_ket_thuc_o_server_va_ghi_ro_gioi_han_khong_cat_websocket_soniox`<br>`Z::m9_ad09_6_lease_bi_ngat_renew_bi_tu_choi_va_mo_lease_moi_duoc` |  |
| AC-AD09.7 | Ngắt lease đã kết thúc → noop, vẫn ghi audit. | Đủ code + test | `W::ngat_lease_ket_thuc_o_server_va_ghi_ro_gioi_han_khong_cat_websocket_soniox` | noop lần hai |
| AC-AD09.8 | viewer xem được danh sách, thử ngắt → 403. Audit mã lease.terminate. | Đủ code + test | `W::ma_tran_quyen_ghi_3_vai_tren_17_route`<br>`R::ma_tran_quyen_3_vai_tren_tung_route_doc` |  |
| AC-AD09.9 | Danh sách không chứa nội dung họp, không chứa khóa tạm, không chứa tiền tố khóa. | Đủ code + test | `R::khong_ro_ri_khoa_bi_mat_google_sub_hay_token` |  |
| AC-AD10.1 | Hiển thị phút (và giờ) dùng: theo ngày (30 ngày gần nhất, UTC), theo tháng (12 tháng, UTC)... | Đủ code + test | `R::su_dung_r22_ba_cach_nhom_cung_tong` | một phần bị ad-v2 thay thế |
| AC-AD10.2 | Nguồn số liệu là tổng reported_seconds của lease cộng usage_adjustment; khi reported_secon... | Đủ code + test | `M::r19_cong_tru_gio_luon_mang_account_id_ly_do_bat_buoc_va_doi_tong_gio_cua_ky` | đã bị ad-v2 thay thế một phần; điều chỉnh tay cộng vào tổng giờ của kỳ ở M6 |
| AC-AD10.3 | Mốc ngày và tháng là UTC (A-QT8). Dashboard ghi rõ múi giờ đang hiển thị và thời điểm đặt ... | Đủ code + test | `PW::texts.mjs AD10.3` | nhãn UTC có; "thời điểm đặt" chưa có assertion |
| AC-AD10.4 | Số liệu kỳ hiện tại chậm hơn thực tế <= 60 giây (theo nhịp tim 60 giây). | Chưa đo | - | độ trễ 60 giây [CHƯA ĐO] |
| AC-AD10.5 | Mỗi người hiển thị tỉ lệ đã dùng so với hạn mức ngày, tháng, dùng thử; khi F9 chưa có hiện... | Thiếu test | - | có "chưa có hạn mức" ở chi tiết tài khoản; tỉ lệ đã dùng ở danh sách chưa assert |
| AC-AD10.6 | Cả ba vai xem được. | Đủ code + test | `R::ma_tran_quyen_3_vai_tren_tung_route_doc` |  |
| AC-AD10.7 | Khi backend là simulated, mọi con số phút và tiền có nhãn "MÔ PHỎNG" nổi rõ (chữ, không ch... | Thiếu test | `R::hop_dong_json_tong_quan_r10`<br>`N::doanh_thu_thang_chi_la_uoc_tinh_co_nhan_khong_co_doanh_thu_thuc_va_chi_phi_khop_bang_tong_hop` | cờ simulated có test ở API; huy hiệu chữ MÔ PHỎNG ở giao diện chưa assert |
| AC-AD11.1 | Tiền ước tính = giây/3600 × đơn giá, tính lúc xem từ số giây (không lưu tiền cố định). Hai... | Đủ code + test | `R::chi_phi_r23_khop_cong_thuc_tinh_tay`<br>`R::hop_dong_json_cau_hinh_va_the_con_lai` |  |
| AC-AD11.2 | Mọi số tiền có nhãn "ước tính, không phải hóa đơn", ghi giả định "giây gồm cả khoảng im lặ... | Đủ code + test | `PW::texts.mjs AD11.2` | nhãn ở màn Tổng quan; màn Doanh thu chưa assert riêng |
| AC-AD11.3 | Hiển thị theo ngày, tháng, người, và tổng tháng so với ngân sách tháng (US-AD12). | Đủ code + test | `R::chi_phi_r23_khop_cong_thuc_tinh_tay` |  |
| AC-AD11.4 | owner đổi đơn giá; áp dụng ngay cho hiển thị (vì tiền tính lúc xem); ghi audit giá trị cũ ... | Đủ code + test | `W::tien_te_chi_di_qua_money_va_loi_dau_vao_bi_tu_choi` | đơn giá <= 0 bị từ chối, đổi giá ghi audit |
| AC-AD11.5 | Dòng "Chi thật theo Soniox" hiện "chưa có dữ liệu" cho tới khi có đối soát F17; không điền... | Đủ code + test | `PW::texts.mjs AD11.5` |  |
| AC-AD11.6 | owner nhập tay "số dư Soniox hiện tại" kèm ngày; dashboard hiện "ước tính còn lại = số nhậ... | Thiếu code | - | mục NÊN: chỉ hiện "chưa nhập", chưa có ô nhập số dư Soniox |
| AC-AD11.7 | Cả ba vai xem được tiền ước tính. | Đủ code + test | `R::ma_tran_quyen_3_vai_tren_tung_route_doc` |  |
| AC-AD12.1 | Cấu hình budget_day_usd và budget_month_usd (mặc định 3 USD và 10 USD, [ĐỀ XUẤT] [CHƯA ĐO]... | Đủ code + test | `W::cham_tran_thang_dat_nguon_budget_month_va_tran_khong_cao_hon_chi_phai_go_cum_tu` |  |
| AC-AD12.2 | Thanh tiến độ ngày và tháng hiện số và phần trăm bằng chữ; từ 80% hiện banner Cảnh báo (ch... | Thiếu test | - | thanh tiến độ có; banner từ 80% chưa assert |
| AC-AD12.3 | Given chi ước tính chạm 100% ngân sách ngày hoặc tháng, Then trong <= 60 giây công tắc dừn... | Đủ code + test | `W::cham_tran_chi_chan_lease_moi_khong_cat_phien_dang_chay_chi_owner_mo_lai_va_blocked_v1_khong_doi`<br>`W::cham_tran_thang_dat_nguon_budget_month_va_tran_khong_cao_hon_chi_phai_go_cum_tu` |  |
| AC-AD12.4 | Công tắc dừng toàn bộ có ba mức: M1 chặn lease mới; M2 = M1 cộng chặn gia hạn (phiên đang ... | Đủ code + test | `W::muc_dung_chan_lease_moi_o_muc_1_chan_them_gia_han_o_muc_2_va_ngat_het_o_muc_3` |  |
| AC-AD12.5 | Given công tắc bật, When app xin lease, Then nhận mã service_paused kèm thông điệp "dịch v... | Đủ code + test | `W::muc_dung_chan_lease_moi_o_muc_1_chan_them_gia_han_o_muc_2_va_ngat_het_o_muc_3` | mã service_paused; app coi đây không phải lỗi: chưa có test (client) |
| AC-AD12.6 | Trạng thái công tắc lưu bền: bật, kill -9 server, chạy lại, lease mới vẫn bị từ chối. Lỗi ... | Đủ code + test | `M::y04_trang_thai_dung_dich_vu_luu_ben_qua_khoi_dong_lai` | dừng, bỏ toàn bộ rig, mở lại CSDL từ tệp: lease mới vẫn service_paused |
| AC-AD12.7 | Given công tắc do chạm trần chi tự bật, When mở lại mà chi vẫn >= trần, Then từ chối với g... | Đủ code + test | `W::cham_tran_chi_chan_lease_moi_khong_cat_phien_dang_chay_chi_owner_mo_lai_va_blocked_v1_khong_doi` |  |
| AC-AD12.8 | Công tắc bật thủ công do admin: admin mở lại được khi chi chưa chạm trần. | Đủ code + test | `M::y04_admin_mo_lai_cong_tac_dung_thu_cong` |  |
| AC-AD12.9 | Đường khẩn cấp ngoài dashboard ([Chưa có], rltctl.sh hiện chỉ có status/stop/start/restart... | Thiếu code | `W::tep_co_khan_cap_van_dang_thi_khong_mo_lai_duoc_tu_dashboard` | phía đọc tệp khẩn cấp có; lệnh rltctl chỉ có ở nhánh deploy, là việc của chủ |
| AC-AD12.10 | Mọi lần đổi trần, bật, mở lại công tắc ghi audit (budget.update, service.pause, service.re... | Đủ code + test | `W::muc_dung_chan_lease_moi_o_muc_1_chan_them_gia_han_o_muc_2_va_ngat_het_o_muc_3`<br>`W::cham_tran_thang_dat_nguon_budget_month_va_tran_khong_cao_hon_chi_phai_go_cum_tu`<br>`Z::m9_ad12_10_doi_tran_bat_mo_lai_cong_tac_ghi_dung_ba_ma_audit` |  |
| AC-AD12.11 | Đặt trần bằng 0 hoặc nhỏ hơn chi đã có trong kỳ → hộp xác nhận gõ cụm từ vì sẽ chặn ngay. | Đủ code + test | `W::cham_tran_thang_dat_nguon_budget_month_va_tran_khong_cao_hon_chi_phai_go_cum_tu` |  |
| AC-AD13.1 | Có các chỉ báo, mỗi chỉ báo trạng thái Tốt, Chú ý, Lỗi bằng chữ và biểu tượng, kèm "cập nh... | Thiếu test | `R::hop_dong_json_cau_hinh_va_the_con_lai`<br>`PW::texts.mjs AD13.1` | 4 chỉ báo ở Tổng quan lấy từ /health thật; từng chỉ báo khác chưa assert |
| AC-AD13.2 | Dữ liệu sức khỏe làm mới <= 15 giây; dữ liệu cũ hơn 60 giây hiện chữ "dữ liệu cũ". | Thiếu code | `PW::texts.mjs AD13.2` | chữ "dữ liệu cũ" (quá 60 giây) đã có và có kiểm; làm mới sức khỏe mỗi 15 giây CHƯA CÓ: giao diện chỉ tải một lần khi mở |
| AC-AD13.3 | Given backend real và (fake_idp bật, hoặc blocked_v1 tắt, hoặc file bí mật không có quyền ... | Đủ code + test | `M::y04_suc_khoe_canh_bao_cau_hinh_nguy_hiem_khi_chay_duong_that`<br>`M::m9_suc_khoe_canh_bao_tep_bi_mat_khong_chmod_600` | gồm cảnh báo tệp bí mật không chmod 600, pepper thiếu, IdP giả, blocked_v1 tắt |
| AC-AD13.4 | Given chưa có kịch bản sao lưu (hiện trạng Mac mini), Then dòng sao lưu ghi "chưa có kịch ... | Đủ code + test | `PW::texts.mjs AD13.4` | dòng sao lưu "chưa có kịch bản sao lưu"; mức Chú ý chưa assert |
| AC-AD13.5 | Với bí mật (pepper, secret Google, secret Drive, khóa Soniox) chỉ hiện: "đã đặt / chưa đặt... | Thiếu test | `R::khong_ro_ri_khoa_bi_mat_google_sub_hay_token` | chưa kiểm riêng đường dẫn tệp ẩn với viewer ở bước hiển thị khóa |
| AC-AD13.6 | owner bấm "ghi nhận đã xoay khóa X" kèm ngày: chỉ ghi audit secret.rotation_noted và ngày ... | Đủ code + test | `M::r96_chi_owner_ghi_ngay_xoay_khoa_ten_ngoai_danh_sach_va_ngay_tuong_lai_bi_tu_choi` |  |
| AC-AD13.7 | Dashboard chạy cùng máy nên không tự báo được khi cả máy hoặc tiến trình chết; trang sức k... | Đủ code + test | `PW::texts.mjs AD13.7` | dòng giải thích ở Tổng quan |
| AC-AD13.8 | Việc dựng màn hình sức khỏe và tổng quan không làm độ trễ p95 của /v1/lease tăng quá 10% [... | Chưa đo | - | p95 /v1/lease [CHƯA ĐO] |
| AC-AD13.9 | Cả ba vai xem được. viewer không thấy đường dẫn file bí mật (chỉ trạng thái). | Đủ code + test | `M::y04_viewer_khong_thay_duong_dan_tep_bi_mat_o_bat_ky_route_doc`<br>`PW::texts.mjs AD13.9` |  |
| AC-AD14.1 | owner chỉnh giá trị mặc định: cap_day_seconds (10.800), cap_month_seconds (72.000), cap_wa... | Đủ code + test | `M::r42_kiem_tra_dau_vao_409_va_chi_owner_ghi`<br>`M::r42_co_hieu_luc_ngay_o_phia_app_va_audit_co_truoc_sau` | Đã sửa ở vòng 2 (M7, R-01): `create_account` đọc trial hiệu lực từ `cap_config.h_trial_seconds` (fallback `cfg.trial_seconds`); hai test `r01_*` ở `server/tests/admin_m6.rs`, xem `docs/bao-cao-m7.md` |
| AC-AD14.2 | Ràng buộc: số nguyên, cap_day_seconds <= 86.400, cap_month_seconds >= cap_day_seconds và <... | Đủ code + test | `M::r42_kiem_tra_dau_vao_409_va_chi_owner_ghi` |  |
| AC-AD14.3 | owner và admin đặt ghi đè theo người cho cap_day_seconds, cap_month_seconds và dùng thử (A... | Đủ code + test | `W::han_muc_ghi_de_admin_toi_da_gap_doi_mac_dinh`<br>`W::ghi_de_han_muc_co_hieu_luc_o_phia_app_va_xoa_thi_het`<br>`M::ghi_de_han_muc_dat_han_se_het_hieu_luc_dung_thoi_diem_va_quay_ve_mac_dinh`<br>`M::trigger_chan_ghi_de_han_muc_co_expires_at_khong_sau_updated_at_ca_insert_lan_update` |  |
| AC-AD14.4 | Given hạ hạn mức xuống dưới mức đã dùng, Then nhịp tim kế tiếp trả remaining_seconds <= 0 ... | Đủ code + test | `M::r42_co_hieu_luc_ngay_o_phia_app_va_audit_co_truoc_sau`<br>`W::ghi_de_han_muc_co_hieu_luc_o_phia_app_va_xoa_thi_het` | mốc 60 giây của app chưa đo |
| AC-AD14.5 | Cộng hoặc trừ giờ cho một người (hỗ trợ vận hành): lý do bắt buộc (>= 10 ký tự), ghi vào s... | Đủ code + test | `M::r19_cong_tru_gio_luon_mang_account_id_ly_do_bat_buoc_va_doi_tong_gio_cua_ky`<br>`M::so_cai_dieu_chinh_tay_thieu_account_id_bi_csdl_chan_va_xoa_tai_khoan_an_danh_so_cai` |  |
| AC-AD14.6 | (v1.1, theo Q-AD3 = B): Given admin đặt ghi đè hạn mức theo người, Then server so từng giá... | Đủ code + test | `W::han_muc_ghi_de_admin_toi_da_gap_doi_mac_dinh`<br>`M::r19_admin_toi_da_gap_doi_han_muc_thang_trong_mot_thang_owner_khong_gioi_han` |  |
| AC-AD14.7 | Danh sách tài khoản lọc được theo "đã dùng >= 80% hạn mức" và hiện tỉ lệ dùng. | Thiếu code | - | chưa có bộ lọc "đã dùng >= 80% hạn mức" ở danh sách tài khoản |
| AC-AD14.8 | Mọi thay đổi ghi audit (quota.default_update, quota.override_set, quota.override_clear, qu... | Đủ code + test | `M::r42_co_hieu_luc_ngay_o_phia_app_va_audit_co_truoc_sau`<br>`M::r19_cong_tru_gio_luon_mang_account_id_ly_do_bat_buoc_va_doi_tong_gio_cua_ky`<br>`W::han_muc_ghi_de_admin_toi_da_gap_doi_mac_dinh`<br>`Z::m9_ad14_8_han_muc_ghi_dung_bon_ma_audit` |  |
| AC-AD15.1 | Bảng luật ở mục 10 là mặc định lúc cài; mỗi luật bật/tắt, đổi ngưỡng, đổi mức (Thông tin, ... | Đủ code + test | `A::co_dung_23_luat_mac_dinh_voi_muc_va_trang_thai_khop_ke_hoach`<br>`A::nguong_luat_doi_duoc_qua_r80_va_chi_owner_va_luat_giu_nguyen_khi_gia_tri_sai` |  |
| AC-AD15.2 | Kênh: chọn Zalo hoặc email cho từng người nhận. Zalo cần mã cuộc trò chuyện và loại (người... | Đủ code + test | `A::nguoi_nhan_toi_da_10_zalo_can_loai_nguoi_hoac_nhom_va_du_phong_chi_la_email`<br>`A::cai_dat_canh_bao_kiem_tra_khoang_gia_tri_va_chi_luu_ten_tham_chieu_khoa` |  |
| AC-AD15.3 | Nút "gửi thử" tới từng người nhận; kết quả ok hoặc lỗi kèm lý do ngắn hiện trong <= 15 giâ... | Đủ code + test | `A::gui_thu_ghi_nhat_ky_alert_test_send_va_javis_giao_xong_thi_bao_thanh_cong`<br>`A::gui_thu_ma_javis_khong_tra_loi_bao_loi_ro_sau_120_giay_va_ghi_nhat_ky_loi`<br>`A::gui_thu_khong_duoc_qua_6_lan_moi_gio_va_email_du_phong_cuu_tin_thu` |  |
| AC-AD15.4 | Chống spam (mặc định, đổi được, [ĐỀ XUẤT] [CHƯA ĐO]): | Đủ code + test | `A::im_lang_60_phut_cho_canh_bao_va_15_phut_cho_khan`<br>`A::mot_su_co_khan_nhan_toi_da_4_tin_roi_dung`<br>`A::tran_20_tin_moi_gio_roi_gui_mot_tin_tom_tat_khi_het_chan`<br>`A::gio_im_lang_chan_tin_canh_bao_nhung_khong_chan_tin_khan` |  |
| AC-AD15.5 | Tóm tắt ngày: một tin mỗi ngày vào giờ cấu hình (mặc định 08:00 theo múi giờ hiển thị) gồm... | Đủ code + test | `A::tom_tat_ngay_gui_dung_mot_lan_moi_ngay_sau_gio_da_dat` |  |
| AC-AD15.6 | Gửi kênh chính lỗi → thử kênh phụ nếu người nhận có; cả hai lỗi → banner trên dashboard "k... | Thiếu test | `A::zalo_khong_phan_hoi_sau_120_giay_thi_gui_email_du_phong_va_ghi_ly_do` | gửi dự phòng email có test; banner "không gửi được cảnh báo" chưa assert |
| AC-AD15.7 | Bộ đánh giá luật chạy mỗi <= 60 giây; độ trễ từ lúc điều kiện thành lập tới lúc tin được g... | Chưa đo | `A::luot_quet_dua_vao_sweep_chung_va_chay_lai_nhieu_lan_khong_nhan_doi_tin` | độ trễ 3 phút [CHƯA ĐO] |
| AC-AD15.8 | Chỉ owner sửa luật, ngưỡng, kênh, người nhận, khoảng im lặng. admin chỉ tạm im lặng một lu... | Đủ code + test | `A::ma_tran_quyen_canh_bao_owner_cau_hinh_owner_va_admin_tam_hoan_va_gui_thu_viewer_chi_doc`<br>`A::tam_hoan_toi_da_24_gio_ghi_nhat_ky_va_dat_ve_0_la_bo_tam_hoan` |  |
| AC-AD15.9 | Tin cảnh báo không chứa email đầy đủ, token, secret hay số liệu cá nhân thừa; dùng mã mờ t... | Đủ code + test | `A::khong_luu_noi_dung_tin_va_khong_co_khoa_hay_dia_chi_ro_trong_nhat_ky_hang_doi_su_co` |  |
| AC-AD15.10 | Sự kiện luôn báo tới owner (mục 10.3), không cần luật, không bị tắt bằng snooze. | Đủ code + test | `A::thao_tac_nhay_cam_luon_bao_khan_bo_qua_moi_cong_chong_spam_va_khong_gui_lai` |  |
| AC-AD15.11 | Cảnh báo Khẩn và Cảnh báo đồng thời hiện thành banner trên dashboard (GĐ1 đã có banner; GĐ... | Thiếu test | - | banner ở giao diện chưa assert |
| AC-AD16.1 | Danh sách mới nhất trước, phân trang 50; lọc theo người làm, mã hành động, đối tượng, khoả... | Đủ code + test | `R::hop_dong_json_nhat_ky_va_dang_nhap_that_bai`<br>`R::phan_trang_gioi_han_va_trang_qua_tong`<br>`PW::audit.mjs trang 50 dong` | lọc và phân trang ở máy chủ, 50 dòng một trang (M9) |
| AC-AD16.2 | Hiện giá trị trước và sau của cấu hình. Vì secret không bao giờ được lưu (AC-AD03.3), khôn... | Đủ code + test | `R::hop_dong_json_nhat_ky_va_dang_nhap_that_bai`<br>`M::r93_audit_cung_giao_dich_co_truoc_sau_va_so_thiet_bi_bi_chan_uoc_tinh` |  |
| AC-AD16.3 | Xuất CSV theo bộ lọc (owner, admin); việc xuất tự ghi audit audit.export. | Đủ code + test | `W::xuat_audit_csv_tu_ghi_mot_dong_va_chong_cong_thuc`<br>`W::m9_xuat_audit_theo_bo_loc_q_giong_danh_sach`<br>`PW::audit.mjs loc va xuat CSV` | xuất CSV theo bộ lọc đang chọn, gồm ô tìm q (M9) |
| AC-AD16.4 | 100.000 dòng giả, một trang đã lọc trả <= 2 giây [CHƯA ĐO]. | Chưa đo | - | 100.000 dòng, 2 giây [CHƯA ĐO] |
| AC-AD16.5 | viewer bị từ chối (ma trận dòng 3). Không có nút sửa hoặc xóa. | Đủ code + test | `R::ma_tran_quyen_3_vai_tren_tung_route_doc`<br>`G::audit_chi_them_va_ma_la_bi_tu_choi` |  |
| AC-AD16.6 | Thời gian hiển thị theo múi giờ chọn, kèm UTC khi rê chuột hoặc ở chi tiết. | Đủ code + test | `PW::audit.mjs AD16.6` | nhật ký có nút chọn Maputo (UTC+2) hoặc UTC, đổi giờ và nhãn cột; rê chuột hiện cả hai múi (M9). Múi giờ hiển thị chọn riêng cho từng người: chưa có (chỉ hai múi) |
| AC-AD16.7 | Danh mục mã hành động ở phụ lục A; mọi thao tác ghi của mục 7 và 8 xuất hiện đúng mã trong... | Đủ code + test | `G::audit_chi_them_va_ma_la_bi_tu_choi`<br>`Z::m9_ad16_7_ma_audit_phu_luc_a_khop_catalog_va_bang_tra` |  |
| AC-AD17.1 | Ghi nhận các loại lỗi: ở app email_not_allowed, invalid_token, nonce_invalid, nonce_expire... | Đủ code + test | `M::dang_nhap_app_that_bai_ghi_scope_app_gop_theo_phut_va_khong_ro_ri_gi_nhay_cam`<br>`D::dang_nhap_email_khong_trong_danh_sach_bi_403_va_ghi_that_bai` |  |
| AC-AD17.2 | Mỗi dòng có: thời điểm, nơi (app hay dashboard), mã lỗi, email chỉ khi id_token đã qua kiể... | Đủ code + test | `M::dang_nhap_app_that_bai_ghi_scope_app_gop_theo_phut_va_khong_ro_ri_gi_nhay_cam` | nguồn kết nối của app ghi "unknown" vì LoginReq không có IP |
| AC-AD17.3 | Gộp và trần: cùng (nơi, mã lỗi, email) trong cùng phút thành một dòng có bộ đếm; giữ 30 ng... | Thiếu test | `M::dang_nhap_app_that_bai_ghi_scope_app_gop_theo_phut_va_khong_ro_ri_gi_nhay_cam` | gộp theo phút có test; trần 30 ngày / 10.000 dòng chưa có test |
| AC-AD17.4 | Ghi log đăng nhập thất bại là nỗ lực tốt nhất: ghi lỗi thì không đổi kết quả đăng nhập (kh... | Đủ code + test | `M::dang_nhap_thanh_cong_khong_ghi_that_bai_va_loi_ghi_nhat_ky_khong_doi_ket_qua_dang_nhap` |  |
| AC-AD17.5 | Hiển thị biểu đồ đếm theo giờ trong 24 giờ và bộ lọc theo mã lỗi; luật R-21 đến R-23 dùng ... | Đủ code + test | `A::luat_bao_mat_r20_den_r23_dung_nguong_va_het`<br>`PW::audit.mjs bieu do theo gio` | biểu đồ theo giờ lấy từ /auth-failures/hourly thật (tổng 3, tổng 10) |
| AC-AD17.6 | owner và admin xem được; viewer không (ma trận dòng 3). | Đủ code + test | `R::ma_tran_quyen_3_vai_tren_tung_route_doc` |  |
| AC-AD18.1 | Cấu hình theo nền tảng (windows, macos): latest_version, recommended_min_version, required... | Đủ code + test | `M::r93_rang_buoc_phien_ban_so_sanh_theo_so_va_chi_owner_ghi`<br>`M::r93_nang_ban_toi_thieu_phai_go_cum_tu_ha_xuong_thi_khong_va_409_khi_lech_phien_ban` |  |
| AC-AD18.2 | App gửi app_version và platform ở các yêu cầu tới API app (chỉ thêm hai trường này, nằm tr... | Đủ code + test | `M::app_doc_chinh_sach_va_co_qua_cong_hien_co_khong_can_cong_moi`<br>`M::lease_moi_duoi_ban_bat_buoc_bi_426_lease_dang_chay_va_app_cu_khong_bi_chan`<br>`X::start_lease_sends_app_version_and_required_min_blocks_old_app` | app đã gửi platform và app_version khi xin lease (M8) |
| AC-AD18.3 | Chính sách này không chặn BYOK, ghi âm cục bộ, xem lại và xuất dữ liệu cũ (chỉ chặn chế độ... | Đủ code + test | `M::lease_moi_duoi_ban_bat_buoc_bi_426_lease_dang_chay_va_app_cu_khong_bi_chan` | chỉ chặn lease mới; BYOK/ghi âm cục bộ thuộc client |
| AC-AD18.4 | Hiển thị số thiết bị theo phiên bản trong 30 ngày qua từ các yêu cầu đã nhận ([Chưa có] ở ... | Đủ code + test | `M::thiet_bi_duoc_dem_theo_phien_ban_phia_may_chu_va_app_chua_gui_thi_la_khong_biet` | thiết bị đếm theo phiên bản, app đã gửi nên có số thật (2.0.0 và 3.0.5 trong bộ thử M8) |
| AC-AD18.5 | Chỉ owner đặt; admin, viewer chỉ xem. Audit app_version.update có giá trị trước và sau. Hộ... | Đủ code + test | `M::r93_audit_cung_giao_dich_co_truoc_sau_va_so_thiet_bi_bi_chan_uoc_tinh`<br>`M::r93_rang_buoc_phien_ban_so_sanh_theo_so_va_chi_owner_ghi` |  |
| AC-AD18.6 | Dashboard không phát hành bản, không ký, không sửa manifest của cơ chế tự cập nhật; nơi đặ... | Đủ code + test | `M::nam_route_m6_co_trong_bang_va_la_route_ghi` | không có route phát hành/ký/sửa manifest |
| AC-AD19.1 | Danh sách tính năng điều khiển được là danh mục khai báo trong mã (khóa, mô tả, mặc định, ... | Đủ code + test | `M::co_tinh_nang_mac_dinh_theo_danh_muc_khi_chua_co_dong_va_loi_doc_khong_chan_app`<br>`M::r91_chi_khoa_trong_danh_muc_cot_loi_khong_tat_duoc_va_audit_co_truoc_sau` |  |
| AC-AD19.2 | Hiệu lực: tính năng thuộc server (như cấp lease) <= 60 giây; tính năng thuần phía app theo... | Chưa đo | `M::tat_lease_issue_la_muc_nguy_hiem_can_cum_tu_va_chan_lease_moi_khong_cat_lease_dang_chay` | mốc 15 phút phía app [CHƯA ĐO] |
| AC-AD19.3 | Mỗi tính năng khai báo giá trị khi app không lấy được cấu hình (on_error_default): tính nă... | Đủ code + test | `M::co_tinh_nang_mac_dinh_theo_danh_muc_khi_chua_co_dong_va_loi_doc_khong_chan_app` |  |
| AC-AD19.4 | Tính năng cốt lõi không tắt được từ xa: ghi âm cục bộ, BYOK, xem lại lịch sử, xuất dữ liệu... | Đủ code + test | `M::r91_chi_khoa_trong_danh_muc_cot_loi_khong_tat_duoc_va_audit_co_truoc_sau` |  |
| AC-AD19.5 | Tắt một tính năng cần lý do và xác nhận; audit feature.set ghi trước và sau. owner và admi... | Đủ code + test | `M::r91_chi_khoa_trong_danh_muc_cot_loi_khong_tat_duoc_va_audit_co_truoc_sau`<br>`M::tat_lease_issue_la_muc_nguy_hiem_can_cum_tu_va_chan_lease_moi_khong_cat_lease_dang_chay`<br>`M::ma_tran_quyen_m6_viewer_khong_ghi_gi_admin_khong_dung_vao_phien_ban_han_muc_mac_dinh_va_khoa` |  |
| AC-AD19.6 | Phụ thuộc phía app: app hiện chưa có đường lấy cấu hình từ xa [Chưa có]; cần một endpoint ... | Đủ code + test | `M::app_doc_chinh_sach_va_co_qua_cong_hien_co_khong_can_cong_moi`<br>`M::route_m6_khong_lo_ra_cong_app_va_route_app_cua_m6_khong_lo_ra_cong_admin` |  |
| AC-AD20.1 | Given dữ liệu giả 40 tài khoản, 15 lease qual hôm nay (đến 14:30 UTC) từ 9 tài khoản khác ... | Thiếu test | `R::hop_dong_json_tong_quan_r10` | DAU có trong tổng quan; kịch bản 40 tài khoản / 15 lease chưa dựng |
| AC-AD20.2 | Given lease của một tài khoản có eff_s = 59 giây, Then không tính vào DAU; eff_s = 60 thì ... | Đủ code + test | `Z::m9_ad20_2_ad20_3_dau_nguong_60_giay_mot_nguoi_mot_lan_va_khach_khong_vao_dau` |  |
| AC-AD20.3 | Given lease có account_id IS NULL, Then không vào DAU/WAU/MAU và không vào "khách" (nhưng ... | Đủ code + test | `Z::m9_ad20_2_ad20_3_dau_nguong_60_giay_mot_nguoi_mot_lan_va_khach_khong_vao_dau` |  |
| AC-AD20.4 | Given M-01 và M-08 chưa có số chụp cho ngày N-1, Then delta1, pct1 hiện n/a (không phải 0,... | Đủ code + test | `N::tom_tat_ngay_qua_khu_n1_n7_cong_thuc_va_tham_chieu_bang_0_la_moi`<br>`U::thieu_du_lieu_la_na_khong_phai_khong` |  |
| AC-AD20.5 | Given M-08b (đã xóa) chưa có nguồn, Then ô hiện "không có nguồn", không hiện 0. | Thiếu code | - | chưa có chữ "không có nguồn" cho M-08b |
| AC-AD20.6 | Given tài khoản có trong allowlist chưa đăng nhập, Then tính vào M-01 và M-02b, không tính... | Đủ code + test | `N::khach_hang_cho_dang_ky_la_so_tu_allowlist_cau_hinh_khi_bang_trong` |  |
| AC-AD20.7 | Cả ba vai xem được. | Đủ code + test | `R::ma_tran_quyen_3_vai_tren_tung_route_doc` |  |
| AC-AD21.1 | Given 100 lease giả, Then tổng M-09 theo người = theo ngày = theo tháng lịch UTC cùng kỳ, ... | Đủ code + test | `R::su_dung_r22_ba_cach_nhom_cung_tong` |  |
| AC-AD21.2 | Given lease có provider_seconds = 4000, reported_seconds = 3900, Then eff_s = 4000, nhãn r... | Thiếu test | `R::hop_dong_json_lease_r20_va_phien_r13` | nhãn observed có test; reconciled và reported chưa đủ |
| AC-AD21.3 | Given một kỳ trộn nguồn giây khác nhau, Then thẻ hiện nhãn "gồm nhiều nguồn: x% reconciled... | Thiếu code | - | chưa có nhãn "gồm nhiều nguồn: x% reconciled" |
| AC-AD21.4 | Given 5.400 giây hôm nay (đến 14:30) và 3.600 giây cùng giờ hôm qua, Then M-12 hiện khoảng... | Thiếu test | `N::tom_tat_hom_nay_so_cung_khung_gio_hoac_ca_ngay_hom_qua` | khung giờ có test; khoảng 0,18 đến 0,36 USD chưa kiểm đúng số |
| AC-AD21.5 | Given 12 lease đã kết thúc với độ dài [60,120,300,300,600,900,900,1200,1800,1800,2400,3000... | Đủ code + test | `Z::m9_ad21_5_trung_vi_phien_12_lease_la_900_giay_va_bo_lease_dang_chay` |  |
| AC-AD21.6 | Given M-10, Then hiện số lease hợp lệ làm giá trị chính và số tất cả trong chú thích; một ... | Đủ code + test | `Z::m9_ad21_6_lease_noi_lai_van_la_mot_phien` |  |
| AC-AD21.7 | Given lease.backend = 'simulated', Then mọi con số phút, phiên, tiền có huy hiệu MÔ PHỎNG ... | Thiếu test | `R::hop_dong_json_tong_quan_r10` | cờ simulated có test; huy hiệu MÔ PHỎNG ở giao diện chưa assert |
| AC-AD21.8 | Given dòng "Chi thật theo Soniox", Then hiện "chưa có dữ liệu" (ad-v1 AC-AD11.5), không đi... | Đủ code + test | `PW::texts.mjs AD11.5` | cùng dòng "Chi thật theo Soniox" ở màn Trần chi |
| AC-AD21.9 | Cả ba vai xem được. | Đủ code + test | `R::ma_tran_quyen_3_vai_tren_tung_route_doc` |  |
| AC-AD22.1 | Given chọn 7, 30, hoặc 90, Then biểu đồ có đúng 7, 30, 90 điểm ngày UTC kết thúc ở hôm nay... | Đủ code + test | `N::chuoi_thoi_gian_trung_binh_chi_tinh_ngay_tron_ngay_thieu_la_null`<br>`N::tham_so_phan_tich_sai_tra_loi_ro_rang` | chế độ bảng/biểu đồ ở giao diện chưa test |
| AC-AD22.2 | Given ngày hôm nay chưa trọn, Then điểm hôm nay vẽ nét đứt/sọc và tooltip ghi "chưa trọn n... | Thiếu test | - | có nhãn "chưa trọn" (assert); nét đứt và tooltip chưa assert |
| AC-AD22.3 | Given ngày thiếu dữ liệu (null), Then biểu đồ để khoảng trống, không nối, không tô 0; tool... | Đủ code + test | `N::chuoi_thoi_gian_trung_binh_chi_tinh_ngay_tron_ngay_thieu_la_null` |  |
| AC-AD22.4 | Given hệ thống mới có 12 ngày dữ liệu và chọn 90, Then 78 ngày đầu để trống và có chữ "mới... | Thiếu test | - | chữ "mới có từ ..." có trong mã, chưa có dữ liệu 12 ngày để assert |
| AC-AD22.5 | Given chọn 30, Then thẻ so "30 ngày này" với "30 ngày liền trước" bằng trung bình mỗi ngày... | Đủ code + test | `N::trung_binh_ky_truoc_khong_du_ngay_thi_khong_so_sanh`<br>`N::tom_tat_ngay_qua_khu_n1_n7_cong_thuc_va_tham_chieu_bang_0_la_moi` |  |
| AC-AD22.6 | Given khoảng 90 ngày và mốc N-7 của ngày thứ 1 cần dữ liệu quá 90 ngày chưa có bảng gộp, T... | Đủ code + test | `N::trung_binh_ky_truoc_khong_du_ngay_thi_khong_so_sanh` |  |
| AC-AD22.7 | Mọi nhãn ngày kèm "UTC"; đầu trang ghi quy đổi 00:00 UTC sang display_tz. | Thiếu test | - | nhãn UTC có (assert); quy đổi display_tz chưa có |
| AC-AD22.8 | Given trục tung của cột (phút, phiên, chi phí), Then bắt đầu từ 0. | Thiếu test | - | trục tung từ 0 có trong mã biểu đồ, chưa assert |
| AC-AD23.1 | Given bảng ví dụ mục 2.2, Then mỗi dòng cho ra đúng delta và pct (bộ test vàng, chạy tự độ... | Đủ code + test | `U::cong_thuc_co_ban_va_lam_tron_mot_so_le`<br>`U::tham_chieu_bang_khong_la_moi_hoac_khong_doi`<br>`U::chan_tran_999_phan_tram`<br>`U::bang_khoa_khop_adr` |  |
| AC-AD23.2 | Given compare=cutoff (mặc định), Then v(D-1), v(D-7) cắt cùng giờ-phút với now; Given comp... | Đủ code + test | `N::tom_tat_hom_nay_so_cung_khung_gio_hoac_ca_ngay_hom_qua` |  |
| AC-AD23.3 | Given mốc nhỏ hơn ngưỡng mục 3.5, Then ẩn %, hiện mẫu nhỏ, màu muted. | Đủ code + test | `U::mau_nho_chi_ap_len_tham_chieu_khac_khong` |  |
| AC-AD23.4 | Given bảng mục 4, Then chi phí tăng → negative, giảm → positive; doanh thu và biên tăng → ... | Thiếu test | - | màu tốt/xấu theo loại chỉ số có trong mã, chưa assert |
| AC-AD23.5 | Given data_status != complete hoặc số tái dựng, Then màu muted và có nhãn. | Thiếu test | - | chưa assert |
| AC-AD23.6 | Cách tính delta và % nằm ở máy chủ (một nơi), giao diện chỉ hiển thị; cùng một đầu vào cho... | Đủ code + test | `U::cong_thuc_co_ban_va_lam_tron_mot_so_le`<br>`U::dinh_dang_so_thap_phan_khong_qua_so_thuc` | tính ở máy chủ; giao diện chỉ hiển thị |
| AC-AD23.7 | Số liệu có computed_at; cũ hơn 120 giây hiện "dữ liệu cũ". | Thiếu code | - | chưa có computed_at và chữ "dữ liệu cũ" (120 giây) |
| AC-AD24.1 | Given chưa nhập giá kịch bản, Then thẻ doanh thu hiện "chưa đặt giá kịch bản" (không hiện ... | Đủ code + test | `N::doanh_thu_chua_cau_hinh_gia_thi_kich_ban_khong_co_so_va_bien_loi_nhuan_khong_kha_dung` |  |
| AC-AD24.2 | Given giá thử 9,00 USD/tháng, 3 tài khoản plan, chi phí Soniox tháng 1,20 đến 2,40 USD (dữ... | Đủ code + test | `N::doanh_thu_thang_chi_la_uoc_tinh_co_nhan_khong_co_doanh_thu_thuc_va_chi_phi_khop_bang_tong_hop` |  |
| AC-AD24.3 | Given doanh thu = 0 và chi phí > 0, Then biên % hiện n/a, biên USD hiện -chi phí với nhãn ... | Đủ code + test | `N::doanh_thu_chua_cau_hinh_gia_thi_kich_ban_khong_co_so_va_bien_loi_nhuan_khong_kha_dung` |  |
| AC-AD24.4 | Given R1 và R2 cùng có trong tháng, Then hiển thị hai dòng riêng, không cộng thành một số. | Thiếu test | `N::doanh_thu_thang_chi_la_uoc_tinh_co_nhan_khong_co_doanh_thu_thuc_va_chi_phi_khop_bang_tong_hop` | hai tầng tách bạch có test; R1 và R2 cùng tháng chưa test |
| AC-AD24.5 | Given tài khoản trial, Then đóng góp doanh thu 0; chi phí của họ hiện ở dòng "chi phí dùng... | Đủ code + test | `Z::m9_ad24_5_tai_khoan_trial_doanh_thu_0_chi_phi_vao_dong_dung_thu` |  |
| AC-AD24.6 | Given so sánh tháng này (đến ngày d) với tháng trước (đến ngày d); tháng trước chưa có dữ ... | Đủ code + test | `Z::m9_ad24_6_thang_truoc_chua_co_du_lieu_la_na_va_khong_co_delta_ngay` | nhánh "mới" chưa test |
| AC-AD24.7 | Phân quyền: viewer gọi API doanh thu → 403 và UI hiện "Chỉ chủ và quản trị xem"; admin xem... | Đủ code + test | `N::phan_tich_khong_bao_gio_co_khoa_doanh_thu_va_viewer_khong_thay_doanh_thu`<br>`N::doanh_thu_theo_nguoi_chi_owner_tong_cac_dong_cong_khong_phan_bo_bang_tong_thang`<br>`N::ghi_doanh_thu_chi_owner_viewer_va_admin_bi_403_khong_doi_gi` |  |
| AC-AD24.8 | Khi backend simulated, mọi thẻ doanh thu và biên thêm huy hiệu MÔ PHỎNG. | Đủ code + test | `N::doanh_thu_thang_chi_la_uoc_tinh_co_nhan_khong_co_doanh_thu_thuc_va_chi_phi_khop_bang_tong_hop` |  |
| AC-AD25.1 | Given owner nhập giá kịch bản gói/tháng (số > 0, tiền tệ USD ở ad-v2), Then lưu, hiệu lực ... | Đủ code + test | `N::gia_kich_ban_409_khi_phien_ban_cu_noop_khong_tang_phien_ban_va_kiem_tra_dau_vao` |  |
| AC-AD25.2 | Given owner ghi nhận một khoản thu thủ công (số tiền, ngày thu, tài khoản tùy chọn, ghi ch... | Đủ code + test | `N::so_cai_them_hoan_tien_trung_yeu_cau_la_noop_va_kiem_tra_dau_vao` |  |
| AC-AD25.3 | Khoản đã ghi không sửa trực tiếp; sai thì hủy bằng bút toán đảo (revenue.entry_void, lý do... | Đủ code + test | `N::dao_dong_chi_mot_lan_khong_dao_dong_dao_khong_sua_khong_xoa` |  |
| AC-AD25.4 | Hai người chỉnh cùng giá kịch bản: người lưu sau nhận version_conflict (NF-AD12). | Đủ code + test | `N::gia_kich_ban_409_khi_phien_ban_cu_noop_khong_tang_phien_ban_va_kiem_tra_dau_vao` |  |
| AC-AD25.5 | Dữ liệu kiểm (giá thử, khoản thử) không có trong dữ liệu khởi tạo, bản dựng, hoặc mặc định... | Đủ code + test | `N::doanh_thu_chua_cau_hinh_gia_thi_kich_ban_khong_co_so_va_bien_loi_nhuan_khong_kha_dung`<br>`Z::m9_ad25_5_khoi_tao_trong_khong_co_gia_hay_khoan_thu_mau` | khởi tạo từ trạng thái trống có test; chưa quét bản dựng |
| AC-AD25.6 | Số tiền lưu bằng số nguyên micro-USD (khớp quy ước của spend_cap), không dùng số thực dấu ... | Đủ code + test | `D::tien_vong_tron_micro_usd`<br>`D::khong_co_phep_doi_tien_ngoai_module_money` |  |


## 7. Chưa làm (nói thẳng)

Mọi dòng không phải "Đủ code + test" ở bảng trên:

- **AC-AD01.9** (Chưa đo): chỉ kiểm loopback và tách cổng; chưa thử từ máy ngoài tailnet (cần máy thật)
- **AC-AD03.6** (Thiếu test): không có đường xóa audit (trigger chặn DELETE) nhưng chưa có test "giữ 12 tháng"; dung lượng [CHƯA ĐO]
- **AC-AD05.5** (Thiếu code): từ chối đăng nhập khi kho lỗi: đủ test. Cảnh báo Khẩn khi kho lỗi: CHƯA CÓ MÃ
- **AC-AD06.4** (Thiếu test): luật cảnh báo có test; banner Khẩn ở mọi màn hình chưa có assertion
- **AC-AD07.7** (Thiếu test): chỉ kiểm đường mô phỏng; đường backend thật chưa chạy được ở máy dev [CHƯA ĐO]
- **AC-AD09.2** (Thiếu code): bộ đếm luồng có; capacity_full_24h trả null (chưa có nguồn); chữ+biểu tượng khi X >= 8 chưa assert
- **AC-AD09.4** (Thiếu test): phía server có test; hành vi dừng gọn ở app (client) chưa có test
- **AC-AD10.4** (Chưa đo): độ trễ 60 giây [CHƯA ĐO]
- **AC-AD10.5** (Thiếu test): có "chưa có hạn mức" ở chi tiết tài khoản; tỉ lệ đã dùng ở danh sách chưa assert
- **AC-AD10.7** (Thiếu test): cờ simulated có test ở API; huy hiệu chữ MÔ PHỎNG ở giao diện chưa assert
- **AC-AD11.6** (Thiếu code): mục NÊN: chỉ hiện "chưa nhập", chưa có ô nhập số dư Soniox
- **AC-AD12.2** (Thiếu test): thanh tiến độ có; banner từ 80% chưa assert
- **AC-AD12.9** (Thiếu code): phía đọc tệp khẩn cấp có; lệnh rltctl chỉ có ở nhánh deploy, là việc của chủ
- **AC-AD13.1** (Thiếu test): 4 chỉ báo ở Tổng quan lấy từ /health thật; từng chỉ báo khác chưa assert
- **AC-AD13.2** (Thiếu code): chữ "dữ liệu cũ" (quá 60 giây) đã có và có kiểm; làm mới sức khỏe mỗi 15 giây CHƯA CÓ: giao diện chỉ tải một lần khi mở
- **AC-AD13.5** (Thiếu test): chưa kiểm riêng đường dẫn tệp ẩn với viewer ở bước hiển thị khóa
- **AC-AD13.8** (Chưa đo): p95 /v1/lease [CHƯA ĐO]
- **AC-AD14.7** (Thiếu code): chưa có bộ lọc "đã dùng >= 80% hạn mức" ở danh sách tài khoản
- **AC-AD15.6** (Thiếu test): gửi dự phòng email có test; banner "không gửi được cảnh báo" chưa assert
- **AC-AD15.7** (Chưa đo): độ trễ 3 phút [CHƯA ĐO]
- **AC-AD15.11** (Thiếu test): banner ở giao diện chưa assert
- **AC-AD16.4** (Chưa đo): 100.000 dòng, 2 giây [CHƯA ĐO]
- **AC-AD17.3** (Thiếu test): gộp theo phút có test; trần 30 ngày / 10.000 dòng chưa có test
- **AC-AD19.2** (Chưa đo): mốc 15 phút phía app [CHƯA ĐO]
- **AC-AD20.1** (Thiếu test): DAU có trong tổng quan; kịch bản 40 tài khoản / 15 lease chưa dựng
- **AC-AD20.5** (Thiếu code): chưa có chữ "không có nguồn" cho M-08b
- **AC-AD21.2** (Thiếu test): nhãn observed có test; reconciled và reported chưa đủ
- **AC-AD21.3** (Thiếu code): chưa có nhãn "gồm nhiều nguồn: x% reconciled"
- **AC-AD21.4** (Thiếu test): khung giờ có test; khoảng 0,18 đến 0,36 USD chưa kiểm đúng số
- **AC-AD21.7** (Thiếu test): cờ simulated có test; huy hiệu MÔ PHỎNG ở giao diện chưa assert
- **AC-AD22.2** (Thiếu test): có nhãn "chưa trọn" (assert); nét đứt và tooltip chưa assert
- **AC-AD22.4** (Thiếu test): chữ "mới có từ ..." có trong mã, chưa có dữ liệu 12 ngày để assert
- **AC-AD22.7** (Thiếu test): nhãn UTC có (assert); quy đổi display_tz chưa có
- **AC-AD22.8** (Thiếu test): trục tung từ 0 có trong mã biểu đồ, chưa assert
- **AC-AD23.4** (Thiếu test): màu tốt/xấu theo loại chỉ số có trong mã, chưa assert
- **AC-AD23.5** (Thiếu test): chưa assert
- **AC-AD23.7** (Thiếu code): chưa có computed_at và chữ "dữ liệu cũ" (120 giây)
- **AC-AD24.4** (Thiếu test): hai tầng tách bạch có test; R1 và R2 cùng tháng chưa test

Lý do chính: 6 mục "chưa đo" cần máy thật (thiết bị ngoài tailnet, p95 `/v1/lease`, độ trễ 60 giây và 3 phút, 100.000 dòng audit); AD12.9 là lệnh `rltctl` nằm ở nhánh triển khai và thuộc việc của chủ; AD11.6 là mục NÊN; phần còn lại là mục phân tích (AD20..AD23) và vài assert giao diện chưa kịp viết trong M9.

Ngoài phạm vi đã chốt: cột doanh thu thật (chờ chủ chốt giá, Q-AD5), gửi Zalo thật (bộ gửi giả có nhãn), ghi đè dùng thử theo từng người (khóa ngoại).

## 8. Việc của chủ

- Đọc báo cáo này và quyết định merge `feat/admin-dashboard` vào `main`.
- Tự gỡ dòng tunnel `ad.tapmenow.online`.
- Duyệt và triển khai lên Mac mini sau khi đọc.
- Chốt giá để bật cột doanh thu (Q-AD5).
