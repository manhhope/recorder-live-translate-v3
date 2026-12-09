FAIL
# Review vòng 3: dashboard quản trị, nhánh `feat/admin-dashboard`, dải M11a + M11b

- Người review: Reviewer. Ngày: 09/12/2026. Thẻ: t_daf859cdbc92.
- Đối tượng: diff `bb29f82` (M10) đến HEAD `326d2a45f0d99e79989e4f01747c299bda41d174`, 8 commit, 23 file, +1843/-32.
- Đầu vào đã đọc: `docs/bao-cao-m11a.md`, `docs/bao-cao-m11b.md`, `docs/review-dashboard-quan-tri-vong-2.md`, spec `spec-dashboard-quan-tri.md`, ADR `adr-dashboard-quan-tri.md`.
- Phương pháp vòng này: đọc nguội mã phía máy chủ và giao diện, đối chiếu điều kiện "Given" của từng AC với điều kiện kích hoạt thật trong code (không chỉ đọc tên test), chạy lại toàn bộ test, clippy, Playwright 3 vai, migration lên/xuống, quét secret.
- Không sửa code. Chỉ ghi file này.

## 1. Kết luận

**FAIL**, vì có 1 mục 🔴 (AD06.4). Phần còn lại của M11 làm tốt: test Rust đo hiệu ứng thật, Playwright 3 vai xanh, migration 0006 lên/xuống sạch.

Tóm tắt:

- **Điểm làm tốt.** 29 trong 31 AC có test đo hiệu ứng, phần lớn có bằng chứng đột biến (gỡ tính năng thì test đỏ) ở `bao-cao-m11b.md` mục 3. Báo cáo thừa nhận thẳng 2 AC chưa làm được (AD07.7, AD09.4), không viết test giả. Migration 0006 chỉ lưu thời điểm, không dữ liệu cá nhân. `main` không đổi.
- **Mối lo chính.** AD06.4 (cờ `blocked_v1` tắt khi backend thật): giao diện báo ngược điều kiện, máy chủ không có luật cảnh báo nào cho trạng thái này, và test viết theo hướng ngược nên vẫn xanh. Đây là chính cổng an toàn chi phí của sản phẩm.
- **Nợ còn lại.** 5 mục 🟡 mới, 5 mục 🟡 cũ của vòng 2 (S-01..S-05) chưa được động tới.

## 2. Kết quả chạy lại (số thật, chạy tại HEAD `326d2a4`)

| Việc | Lệnh | Kết quả |
|---|---|---|
| Test | `cargo test --workspace --no-fail-fast` | EXIT 0. Cộng 51 dòng `test result`: **2252 passed, 0 failed, 6 ignored**. Khớp báo cáo M11b (2252/0/6). Vòng 2 là 2237, tăng 15. |
| Clippy | `cargo clippy --workspace --all-targets` | EXIT 0, **0 cảnh báo** (có dòng `Checking` cho cả 3 crate rồi `Finished`). |
| Playwright smoke | `ui-test/smoke.mjs` (fixture từ `admin_read xuat_du_lieu`) | 52 lần mở, **0 có vấn đề**, EXIT 0. |
| Playwright write | `ui-test/write.mjs` | 43 kiểm tra, **0 hỏng**. |
| Playwright controls | `ui-test/controls.mjs` | 1540 điều khiển, **0 phát hiện (giả/hỏng)**. |
| Playwright audit | `ui-test/audit.mjs` | 21 kiểm tra, **0 hỏng**. |
| Playwright m10 | `ui-test/m10.mjs` | 19 kiểm tra, **0 hỏng**. |
| Playwright m11a | `ui-test/m11a.mjs` (3 vai) | 56 dòng đạt, **0 hỏng**, "TẤT CẢ ĐẠT". |
| Playwright m11b | `ui-test/m11b.mjs` (3 vai) | 114 dòng đạt, **0 hỏng**, "TẤT CẢ ĐẠT". Khớp báo cáo (114). |
| Playwright texts | `ui-test/texts.mjs` | 17/17 đạt, 0 hỏng. |
| Migration 0006 | `sqlite3` trên bản sao DB dựng từ 0001..0005 | Lên: ok. Chèn 2 dòng, đếm 2, `integrity_check` = ok, `foreign_key_check` rỗng. Lùi: ok, `.schema` **giống hệt** schema sau 0005 (`diff` rỗng), `integrity_check` ok. Lên lại: ok. Không chạm DB thật. |
| Quét secret | `git diff bb29f82..HEAD` tìm GOCSPX, ya29., AIza, sk-, khoá riêng, client_secret | **Sạch.** Một dòng khớp chỉ là chữ "GOCSPX" nằm trong văn bản báo cáo. |
| `main` | `git rev-parse main` | `f1095aa08d42fe92bb51a8a4df90757b9876d8f4`, **không đổi**. Cây làm việc chỉ có 2 file docs chưa theo dõi (báo cáo vòng 2 và chạy thử). |

Ghi chú trung thực về cách chạy:

- Playwright 1.64.1 trong cache npx đòi bản trình duyệt 1248 không có trên máy. Tôi dùng Playwright 1.65.1 từ thư mục `node_modules` có sẵn của việc review khác (`/Volumes/Node/rlt-review/r2`) làm `PLAYWRIGHT_DIR`. Chỉ đọc, không sửa. Lần chạy đầu thất bại vì lý do này, không phải vì mã.
- Kiểm migration dùng CLI `sqlite3` áp từng file `.sql`, trên DB dựng mới chứ không phải DB có dữ liệu thật. Phần `user_version` và đường `DOWN_0006` trong `db.rs` được phủ bởi `admin_migration.rs`, nằm trong 2252 test xanh. Vòng 2 đã kiểm dữ liệu 11=11 cho 0004/0005; 0006 chỉ thêm bảng mới nên không có dữ liệu cũ để mất.

## 3. Phát hiện

### 🔴 R3-01. AD06.4: banner và cảnh báo Khẩn hoạt động ngược điều kiện, test viết theo hướng ngược nên xanh giả

AC (`spec-dashboard-quan-tri.md:233`): "Given cờ **tắt** khi backend là `real`, Then phát cảnh báo `Khẩn` ngay (GĐ2 gửi tới chủ) và hiển thị banner trong mọi màn hình cho tới khi bật lại."

Điều kiện nguy hiểm là: `blocked_v1` TẮT và backend THẬT (bản app cũ V1 được phép gọi lease thật, tốn tiền Soniox).

Code thật:

- `server/admin-ui/live.js:708`: `if (X.blocked_v1) h += '<div class="banner err" ...><b>blocked_v1 đang bật.</b> ...'`. Banner hiện khi cờ **BẬT**, tức trạng thái an toàn, và **không** hiện khi cờ tắt.
- `server/src/admin/alerts.rs:550-563` (R-19): chỉ có hai nhánh, `fake_idp_active() && (!blocked || real)` và `admin_store_failed()`. **Không có nhánh nào cho `backend == real && !blocked_v1`.** Tôi tìm toàn bộ `alerts.rs`: `blocked_v1` chỉ xuất hiện ở dòng 552, 555 (cả hai thuộc R-19, chỉ khi IdP giả bật) và dòng 623 (nhãn).
- Việc "phát tin" duy nhất liên quan là `always_on` (`alerts.rs:1025`): gửi một tin Khẩn **một lần** khi có dòng audit `blocked_v1.disable`. Đó là tin "đã có người tắt", không phải trạng thái bền vững "đang tắt cho đến khi bật lại", và không có banner.

Test che mất lỗi:

- `server/ui-test/m11b.mjs:117` khẳng định: "blocked_v1 đang bật thật: banner hiện". Test đúng với code nhưng khẳng định điều **ngược** với AC. Không có test nào cho "backend real + cờ tắt".
- `bao-cao-m11b.md` ghi AD06.4 là "Đủ", và dẫn cả banner "blocked_v1 đang bật" làm bằng chứng.

Hậu quả: chủ tắt `blocked_v1` trên backend thật (hoặc cờ rơi về tắt sau sự cố) thì chỉ nhận một tin lúc tắt. Sau đó mọi màn hình **không có** banner nào, trong khi lúc cờ BẬT (an toàn) lại hiện banner đỏ `role="alert"`. Người dùng bị cảnh báo sai chiều. Chi phí Soniox có thể tăng mà dashboard im lặng.

Cách sửa đề xuất:

1. Thêm luật (hoặc nhánh R-19) phát mức `K` khi `cfg.lease_backend == Real && !blocked_v1.effective()`, tự đóng khi cờ bật lại hoặc backend không còn thật.
2. Banner Khẩn toàn cục ở `live.js:708` hiện khi `X.backend === 'real' && !X.blocked_v1`, nội dung nêu rõ "bản app cũ đang được phép gọi máy chủ thật". Banner "đang bật" nếu muốn giữ thì hạ xuống mức thông tin, không `role="alert"`.
3. Thêm test máy chủ cho đúng điều kiện (real + tắt thì có sự cố K, bật lại thì đóng) và Playwright cho đúng điều kiện (banner hiện khi tắt, biến mất khi bật). Làm đột biến: đảo điều kiện `!blocked` phải làm test đỏ.

### 🟡 R3-02. AD13.1: 5 trong 11 chỉ báo sức khoẻ "chưa đo được", báo cáo ghi "Đủ"

`server/admin-ui/render.js:131-150`: chỉ báo c (bộ quét), e (đĩa trống), g (kích thước nhật ký), h (lỗi 5xx 15 phút), j (sao lưu) hiện "chưa đo được" và trạng thái Chú ý khi máy chủ không có số đo. Cách hiện trung thực (không bịa số) là đúng, và test `m11b.mjs:148` kiểm đúng điều đó. Nhưng AC đòi 11 chỉ báo có trạng thái, nên "đủ" chỉ đúng về hình thức. Nên ghi trong báo cáo là "đủ khung, 5/11 chưa có nguồn đo", và mở việc đo thật (đọc đĩa, đếm 5xx, đọc tuổi bản sao lưu) cho M12. Mức: để chủ biết, không chặn.

### 🟡 R3-03. AD23.4: thiếu quy tắc ngưỡng 5% cho mũi tên trung tính

`server/src/admin/analytics.rs:564` trả `pct_state_1d` nhưng giao diện không dùng; không có đoạn nào trong `render.js` `anDelta()` (dòng 101) đưa thay đổi dưới 5% về "▬ không đổi". Test `m11b.mjs:196-203` chỉ phủ ▲ tăng 25% và ▼ giảm 25%. Cần thêm ca 3% và 5% (biên) ở cả máy chủ và giao diện, kèm đột biến.

### 🟡 R3-04. AD21.4: đầu thấp của khoảng delta chưa lộ ra giao diện và chưa có test

`analytics.rs:570` đặt `delta_basis` luôn là `"high"`; test `admin_m11b.rs:435` (AD21.4) chỉ kiểm khoảng 180000..360000, tham chiếu 120000..240000, delta 120000, 50,0%. Đầu thấp của delta (so sánh cùng đầu thấp, ví dụ +0,06 theo ví dụ trong spec) không được trả và không được khẳng định. Báo cáo ghi "hành vi sẵn có" nhưng chưa có test cho đầu thấp, nên chưa đủ để đóng AC.

### 🟡 R3-05. AD15.6: chưa có bằng chứng dòng nhật ký vận hành

Máy chủ có cờ `delivery_failed` (`admin/read.rs`, test `admin_m11b.rs:534`) và giao diện có banner (`live.js:703-710`). AC còn đòi ghi một dòng nhật ký vận hành khi gửi thất bại hết lượt. Không thấy test hay mã nào cho dòng nhật ký đó. Cần xác nhận hoặc bổ sung.

### 🟡 R3-06. Thay đổi hợp đồng API của M11b chưa vào ADR

ADR mục 27 (`recorder-live-translate-v3/docs/adr-dashboard-quan-tri.md:1530-1540`) ghi đủ cho M11a: `capacity_full_24h`, `used_ge_pct`, `balance_note` mới, `source_mix`, cảnh báo `admin_store` và migration 0006. Nhưng M11b thêm các trường sau mà ADR chưa có (tìm `delivery_failed|file_mode_ok|file_modified_on` trong ADR: không có): `delivery_failed` trong `/alerts/events` (`read.rs`), `file_mode_ok` và `file_modified_on` trong trạng thái bí mật (`read.rs`, `mod.rs:199`), quy tắc quét `admin_login_failure` 30 ngày (`mod.rs:~730`). Cần thêm mục 28 "Phụ lục M11b" tương tự mục 27.

### 🟡 R3-07. Chú thích thời gian cứng trên trang tổng quan

`render.js:64` (chú thích "N hôm nay (07/12, đến 18:27)") và `render.js:290` ("Cập nhật 07/12 18:27 (UTC+2)") là chuỗi gõ cứng. Khi chạy thật sẽ hiển thị ngày giờ sai. Báo cáo M11b đã sửa chỗ tương tự cho AD22.2 (16:27) nhưng bỏ sót hai chỗ này.

### 🟡 R3-08. Banner toàn cục không tự cập nhật giữa các lần chuyển màn

Banner `#gbanner` (`live.js:700-711`) dựng từ `live.events`, tải một lần ở `loadAll()`. Vòng lặp 15 giây (`live.js:757`) chỉ làm mới `/health` và analytics. Một sự cố K mở ra sau khi trang đã tải sẽ không hiện cho đến khi chuyển màn hoặc tải lại. Với AC "banner trong mọi màn hình cho tới khi bật lại" (AD06.4) thì đây là một lỗ nữa. Cách sửa: làm mới `/alerts/events` cùng nhịp 15 giây rồi dựng lại banner.

### 🟡 R3-09. AD20.5 và AD10.5: bằng chứng hẹp

- AD20.5: chỉ kiểm qua phản hồi API bị chặn thành `null` bằng `page.route` (`m11a.mjs:93-99`), chưa có trường hợp máy chủ thật trả "không có nguồn". Báo cáo M11a đã ghi "xong, kiểm giới hạn"; tôi chấp nhận, nhưng nên có test Rust cho nhánh này.
- AD10.5: chỉ thử một tỷ lệ (85%) và dòng 0%. Nên thêm biên 100% và vượt trần.

### 🟡 R3-10. Nợ vòng 2 (S-01..S-05) chưa được xử lý

Diff M11 không chạm `write.rs`, `config_api.rs`, `http.rs`, nên 5 mục 🟡 của vòng 2 còn nguyên:

- S-01: `trial_seconds` theo từng người ở R18 là mã chết (`write.rs:334-400`, `read.rs:421/486`).
- S-02: chế độ public chỉ cảnh báo khi thiếu CF Access hoặc IP CF không tin cậy, không chặn.
- S-03: giới hạn IP chỉ ở bộ nhớ, mất khi khởi động lại.
- S-04: đoạn WAF trong ADR bỏ sót PUT/DELETE.
- S-05: R87/R88 được miễn Access.

Không chặn vòng này, nhưng S-02 và S-05 nên xử lý trước khi mở cổng public.

### 💭 R3-11. Gợi ý nhỏ

- Mục 3 của `bao-cao-m11b.md` (đột biến) rất có ích; nên giữ dạng bảng "hành vi gỡ, test nào đỏ" cho cả M11a, nơi hiện chỉ có tên test.
- `m11a.mjs` gói nhiều AC vào cùng một vòng 3 vai; khi một kiểm tra đỏ, dòng lỗi phải nêu AC rõ hơn (đã khá tốt: mỗi `check` có tiền tố AC).

## 4. Đối chiếu từng AC (31 AC: 8 nhóm A từ M11a, 23 nhóm B từ M11b)

Cột "Bằng chứng" là file:dòng đã đối chiếu. "Đủ" nghĩa là test đo hiệu ứng và khớp điều kiện của AC. "Báo xong, thiếu bằng chứng" là mục tôi không chấp nhận như báo cáo đã ghi.

### Nhóm A (M11a)

| AC | Báo cáo | Kết luận review | Bằng chứng |
|---|---|---|---|
| AD05.5 | xong | Đủ | `alerts.rs:560-562` (`admin_store_failed()`), `mod.rs:~400`; test M11a đóng/mở sự cố K |
| AD09.2 | xong | Đủ | `lease.rs:429-436` (ghi `capacity_event`), `read.rs:254,541`, `render.js:82`; `m11a.mjs:73-76` kiểm 9 lần có chữ "nhiều" và biểu tượng |
| AD11.6 | xong | Đủ | `read.rs:192` (`balance_note_json`), `live.js` `balance.edit`; `m11a.mjs:138-149` kiểm lưu, nhãn "không phải số dư thật", dòng audit `balance.note`, vai admin/viewer bị 403 |
| AD13.2 | xong | Đủ | `live.js:734,757` (nhịp 15 giây), `render.js:115`; `m11a.mjs:93-96` kiểm `healthAt` tăng và `healthMs=15000` |
| AD14.7 | xong | Đủ | `read.rs:352` (`used_ge_pct`), `live.js:200`; `m11a.mjs:104-115` kiểm máy chủ nhận `used_ge_pct=80`, còn 1 dòng ≥ 80%, bỏ lọc trả đủ |
| AD20.5 | xong, kiểm giới hạn | Đủ có điều kiện | `render.js:88`; test chỉ qua phản hồi bị chặn thành null (R3-09) |
| AD21.3 | xong | Đủ | `analytics.rs:575` (`source_mix`), `render.js:94`; `m11a.mjs:77-79` kiểm nhãn "gồm nhiều nguồn: x% reconciled, y% reported, z% observed" |
| AD23.7 | xong | Đủ | `live.js:256`, `render.js:100,125`; `m11a.mjs:80-90` kiểm "Tính lúc hh:mm:ss UTC", 121 giây là "dữ liệu cũ", 119 giây không |
| AD12.9 | để chủ | Chấp nhận (việc của chủ) | Không làm, đúng phạm vi |

### Nhóm B (M11b)

| AC | Báo cáo | Kết luận review | Bằng chứng / ghi chú |
|---|---|---|---|
| AD03.6 | Đủ | Đủ | `admin_m11b.rs:279`, trigger chặn sửa/xoá dưới 12 tháng, có đột biến |
| **AD06.4** | Đủ | **KHÔNG ĐẠT (🔴 R3-01)** | `live.js:708`, `alerts.rs:550-563`, `m11b.mjs:117` |
| AD07.7 | Chưa làm được | Chấp nhận là chưa làm | Cần đường backend thật; đúng và trung thực |
| AD09.4 | Chưa làm được | Chấp nhận là chưa làm | Phía app không nằm trong repo máy chủ |
| AD10.5 | Đủ | Đủ, bằng chứng hẹp | `m11b.mjs:160-162` (R3-09) |
| AD10.7 | Đủ, đã sửa mã | Đủ | `m11b.mjs:122` nhãn MÔ PHỎNG và "DỮ LIỆU THẬT" theo backend |
| AD12.2 | Đủ | Đủ | `m11b.mjs:137` 80,0% có banner, 79,0% không |
| AD13.1 | Đủ, đã sửa mã | Đủ về khung, 5/11 chưa đo | `render.js:131-150`, `m11b.mjs:145-152` (R3-02) |
| AD13.5 | Đủ, đã sửa mã | Đủ | `admin_m11b.rs:358` (600 thì ok, 644 thì không, không lộ giá trị); ADR chưa ghi trường mới (R3-06) |
| AD15.6 | Đủ, đã sửa mã | **Báo xong, thiếu bằng chứng** (dòng nhật ký vận hành) | `admin_m11b.rs:534`, `m11b.mjs:110`; (R3-05) |
| AD15.11 | Đủ, đã sửa mã | Đủ | `m11b.mjs:105`, sự cố C hiện banner Cảnh báo, không hiện Khẩn |
| AD17.3 | Đủ, đã sửa mã | Đủ | `admin_m11b.rs:318`, dòng 31 ngày bị quét, 29 ngày còn, trần 10.000 dòng |
| AD20.1 | Đủ (sẵn có) | Đủ | `admin_m11b.rs:462`, DAU = 9, thêm tài khoản thì 10 |
| AD21.2 | Đủ (sẵn có) | Đủ | `admin_m11b.rs:404`, thứ tự ưu tiên nguồn và nhãn |
| AD21.4 | Đủ (sẵn có) | **Báo xong, thiếu bằng chứng** (đầu thấp của delta) | `admin_m11b.rs:435`, `analytics.rs:570` (R3-04) |
| AD21.7 | Đủ, đã sửa mã | Đủ | `m11b.mjs:123`, mô phỏng và thật; ghi chú "Máy chủ thật đang chặn" chỉ cần đúng khi AD06.4 được sửa |
| AD22.2 | Đủ, đã sửa mã | Đủ trong biểu đồ, còn chuỗi cứng chỗ khác | `m11b.mjs:174` (R3-07) |
| AD22.4 | Đủ, đã sửa mã | Đủ | `m11b.mjs:180`, khung 90 ngày để trống, không điền 0 |
| AD22.7 | Đủ | Đủ | `m11b.mjs:170`, "00:00 UTC = hh:mm giờ của bạn" |
| AD22.8 | Đủ | Đủ | `m11b.mjs:176`, trục tung thấp nhất là 0, không âm |
| AD23.4 | Đủ, đã sửa mã | **Báo xong, thiếu bằng chứng** (quy tắc 5%) | `m11b.mjs:196-203` (R3-03) |
| AD23.5 | Đủ, đã sửa mã | Đủ | `m11b.mjs:208`, ngày chưa trọn thì mờ, không tô màu |
| AD24.4 | Đủ (sẵn có) | Đủ | `admin_m11b.rs:495`, hai dòng riêng, không con số tổng gộp |

Tổng kết đối chiếu: 31 AC = 8 (A) + 23 (B).

- Đạt đủ: 21 (7 ở nhóm A, 14 ở nhóm B).
- Đạt có điều kiện hoặc bằng chứng hẹp: 4 (AD20.5, AD10.5, AD13.1, AD22.2).
- Báo xong nhưng thiếu bằng chứng: 3 (AD15.6, AD21.4, AD23.4).
- Không đạt: 1 (AD06.4).
- Chưa làm, báo cáo đã nói rõ: 2 (AD07.7, AD09.4).
- Cộng 21 + 4 + 3 + 1 + 2 = 31. AD12.9 nằm ngoài 31 AC, là việc của chủ.

## 5. Kiểm "test có đo hiệu ứng không"

- **Tốt.** `admin_m11a.rs` và `admin_m11b.rs` dùng máy chủ thật trong bộ nhớ, đồng hồ đóng băng, đếm số lần/giá trị thật (ví dụ chèn 10.050 dòng còn 10.000, chạy quét 30 ngày). Bảng đột biến mục 3 của M11b chứng minh gỡ tính năng thì test đỏ.
- **Yếu.** Phần Playwright dùng `page.route` để ép điều kiện ở nhiều chỗ (sự cố K, C, `delivery_failed`, `overview.backend=real`, `/health` lỗi, delta). Báo cáo đã nói rõ đó chỉ kiểm phần hiển thị. Điều này chấp nhận được, nhưng chính nhờ vậy `m11b.mjs:117` kiểm đúng một điều kiện sai mà không ai thấy: test và mã cùng sai chiều so với AC.
- **Bài học cho vòng sau.** Mỗi test cho AC có điều kiện "Given" phải được đọc lại đối chiếu Given của spec, không chỉ đối chiếu với tên hàm hay mã.

## 6. Việc để chủ quyết

1. Quyết định: **giao lại developer sửa** (khuyến nghị) rồi review vòng 4, hoặc chưa merge. Không nên merge M11 khi R3-01 còn, vì dashboard sẽ báo ngược chiều ở trạng thái rủi ro chi phí.
2. Gói việc giao developer, theo thứ tự:
   - Bắt buộc: R3-01 (luật K cho real + cờ tắt, banner đúng chiều, test máy chủ và Playwright, đột biến).
   - Nên làm cùng lượt: R3-08 (làm mới banner theo nhịp 15 giây), R3-07 (hai chuỗi cứng), R3-06 (ADR mục 28), R3-05 (dòng nhật ký vận hành), R3-03 và R3-04 (quy tắc 5% và đầu thấp của delta, kèm test).
   - Có thể để M12: R3-02 (đo thật 5 chỉ báo), R3-09, nợ vòng 2 S-01..S-05 (riêng S-02 và S-05 nên xong trước khi mở cổng public).
3. Điều kiện vào vòng 4: toàn bộ test xanh với số đếm không giảm (từ 2252), clippy 0 cảnh báo, Playwright 3 vai xanh gồm bộ mới cho AD06.4, báo cáo ghi lại bảng đột biến cho R3-01.
4. Việc ngoài tầm tay review: AD07.7 (cần backend thật, cần Soniox thật; chủ phải cho phép gọi) và AD09.4 (phía app Tauri). AD12.9 là việc của chủ.

## 7. Điều kiện hoàn tất đã kiểm

- [x] `cargo test --workspace --no-fail-fast`: 2252 passed, 0 failed, 6 ignored (EXIT 0).
- [x] `cargo clippy --workspace --all-targets`: EXIT 0, 0 cảnh báo.
- [x] Playwright 3 vai: smoke 52/0, write 43/0, controls 1540/0, audit 21/0, m10 19/0, m11a 56 đạt/0 hỏng, m11b 114 đạt/0 hỏng, texts 17/17.
- [x] Migration 0006 lên/xuống/lên lại trên bản sao DB: schema sau lùi giống hệt sau 0005, integrity ok.
- [x] Quét secret: sạch.
- [x] `main` không đổi (`f1095aa0`).
- [x] Liệt kê AC báo xong mà thiếu bằng chứng: AD15.6, AD21.4, AD23.4 (và AD06.4 báo xong nhưng sai chiều).

**Kết luận cuối: NO-GO (FAIL)**
