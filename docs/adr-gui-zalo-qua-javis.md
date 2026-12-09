# ADR: gửi cảnh báo Zalo qua Javis (M4, phương án Z2 "Javis kéo")

Ngày: 2026-12-08. Nhánh: `feat/admin-dashboard`. Người quyết: Developer (theo ADR-27 mục 10 D8, 24.11b, 25.7 B). Chủ xem lại ở Cổng 2.

## Đã kiểm gì ở Javis (đọc mã, chưa chạy gì trên Mac mini)

| Kiểm | Kết quả |
|---|---|
| Có endpoint HTTP công khai để bên ngoài nhờ Javis gửi Zalo không? | **Không.** Gửi Zalo chỉ là công cụ MCP `zalo_send_message(threadId, threadType, text)` của gói `javis.zalo`, gọi qua hub `POST /hub/mcp`. |
| Hub nhận ai? | Chỉ yêu cầu từ chính máy đó (`_direct_local_request`, 403 nếu qua tunnel hay LAN) và cần Bearer `hub_token` riêng của Javis. Server tài khoản không có và không nên có token này. |
| Có đường nhận từ ngoài vào Javis không? | Có `/zalo/push` nhưng đó là chiều **nhận** tin Zalo vào Javis, không phải gửi ra. Webhook `/hooks/{id}` (Z1) có tồn tại, nhưng cần hook loại `tool` và xác minh trên Mac mini. |
| Khóa Zalo nằm ở đâu? | Trong `javis-zalo` CLI trên máy chủ Javis (phiên đăng nhập Zalo). Không có lý do chuyển sang server tài khoản. |

## Quyết định

**Z2: server tài khoản giữ hộp thư đi (outbox) trong SQLite, Javis chủ động kéo rồi tự gọi `zalo_send_message`, sau đó báo lại kết quả.**

- `GET /admin/api/v1/alerts/outbox?limit=&wait_seconds=` (R87): Javis kéo tối đa `limit` tin đang chờ. Mỗi tin được **thuê** 120 giây (`leased_until`); kéo lại trong thời gian thuê không thấy tin đó, nên hai lần kéo trùng không sinh hai tin.
- `POST /admin/api/v1/alerts/outbox/ack` (R88): Javis báo `{results:[{id, ok, error?}]}`. Idempotent: báo lần hai, mã lạ, hay tin đã xong đều không đổi gì và không tính vào `acked`.
- Hai route này dùng **token dịch vụ** (`Authorization: Bearer rlts_...`), không dùng cookie phiên. Server chỉ lưu băm SHA-256 của token (`admin_service_token.token_hash`); token rõ chỉ in ra một lần khi tạo bằng `rlt-account-server service-token new <nhãn>`. Token này **chỉ** hợp lệ cho R87, R88; gọi route khác là 401; cookie phiên gọi R87, R88 cũng 401. Token sai không ghi gì.
- Không có khóa Zalo nào trong mã hay cấu hình mặc định của server. Server chỉ biết `threadId` và `threadType` của người nhận (không phải bí mật) do chủ nhập ở màn cấu hình.
- Giữ yêu cầu (`wait_seconds` 0 đến 25, tối đa một yêu cầu giữ cùng lúc) để gửi thử xong trong khoảng 1 đến 3 giây nếu Javis chạy vòng kéo liên tục. Nếu Javis chỉ kéo mỗi 60 giây thì AC-AD15.3 (15 giây) **không đạt**, chỉ đạt "trong 60 giây".
- Quá 120 giây không ai kéo, hoặc đã kéo đủ 3 lần mà không ack: tin chuyển `failed` với `detail = javis_no_response`, và nếu người nhận có email dự phòng thì gọi đường email (qua adapter; bản này chỉ có adapter giả lập, xem dưới).

## Không lưu nội dung tin

Hàng đợi **không có cột chữ của tin**. Dòng outbox chỉ giữ số liệu (`payload_json`: mã luật, mức, các con số, mã ngắn của đối tượng `account_ref_short`). Chữ của tin được dựng lúc Javis kéo (R87) từ số liệu đó, nên không chứa email người dùng, token hay khóa. Tin thử được gắn "[GỬI THỬ]". Test kiểm cả hai điều: không có cột nào tên `text/message/body/content/msg` ở `alert_outbox`, `alert_delivery`, `alert_event`; và chữ dựng ra không chứa email hay chuỗi giống khóa.

Điểm lệch so với ADR-27 24.11b: bản ADR đó vẽ cột `text` trong outbox. Yêu cầu của chủ ở M4 ("không lưu nội dung tin nhắn") thắng, nên dựng chữ lúc kéo.

## Adapter

- `ZaloAdapter` (trait): `send(thread_id, thread_type, text) -> Result<(), code>`. Mã thật của adapter này nằm **phía Javis** (Javis gọi `zalo_send_message`). Trong repo chỉ có `MockZalo` (ghi lại cuộc gọi, có thể ép lỗi), dùng cho test và để mô phỏng vòng kéo của Javis. **Zalo thật chưa được nối và chưa kiểm.**
- `EmailAdapter` (trait) cho đường dự phòng: chỉ có `MockEmail` và `NoEmail` (mặc định, trả lỗi `email_not_configured`, không gửi gì).

## Phương án dự phòng

Nếu Javis không có cách chạy vòng kéo rẻ: chuyển sang Z1 (server đẩy webhook tới hook loại `tool` của Javis). Giao diện, R86, R86b, bảng outbox và luật cảnh báo không đổi, chỉ đổi cách một dòng outbox được giao. **[CẦN XÁC MINH]** trên Mac mini.

## Điều chủ cần làm (không ở trong mã)

1. Cho biết `threadId` và `threadType` (0 người, 1 nhóm) của người hoặc nhóm nhận cảnh báo.
2. Tạo một token dịch vụ trên máy chủ và đưa cho vòng kéo phía Javis.
3. Thử một lần gửi Zalo thật qua Javis trên Mac mini (R86 gửi thử), ghi kết quả.
