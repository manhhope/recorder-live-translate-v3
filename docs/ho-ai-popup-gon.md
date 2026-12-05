# Popup Hỏi AI: bản thiết kế cuối (v2, theo hình 2 của chủ)

> **HÌNH 2 CỦA CHỦ LÀ MẪU CHUẨN.** Hình 2 là `server/.staging/paste-1796388004.png`. Hình 1 (`paste-1796387635.png`) là app hiện tại, dùng làm "trước". Nếu mockup lệch hình 2 thì mockup sai.

- Mockup: `docs/mockups/ho-ai-popup-gon.html` (chuỗi chỉ có en và pt-PT, nút đổi ngôn ngữ, sáng/tối, đổi cỡ cửa sổ, 16 trạng thái bấm được).
- Nguồn đối chiếu (chỉ đọc): `projects/rlt-integration-r1/src/ai/AskAiPopup.svelte`, `DocTray.svelte`, nhánh `feat/integration-r1`. Không sửa mã app.
- Trạng thái: **mockup, chưa build trong app, chưa mở bằng trình duyệt ở phía người thiết kế** (không có công cụ chạy). Mọi số px là số học, xem mục "Chưa kiểm".
- Bản này **thay thế** bản v1 (hai hàng đầu, chip "Check terms"). Các chuỗi `ask.more`, `ask.cli.chip` của v1 chưa vào app, **không thêm**.

## 1. Thiết kế (khớp hình 2)

Từ trên xuống:

1. **Một hàng tiêu đề duy nhất (28 px):** sao (trang trí), chip nhà cung cấp có chấm trạng thái, nút **+** (chat mới), nút **đồng hồ** (danh sách chat / lịch sử), Thu nhỏ, Đóng. Chữ "Hỏi AI" không vẽ nữa, giữ làm `aria-label` của popup.
2. **Khung chat** chiếm gần hết chiều cao. Chữ AI **căn trái**. Tin của người dùng là bong bóng xám bên phải.
3. **Một dòng tài liệu (30 px)** dưới khung chat: nhãn loại file, tên, `27 pp · ~4.9k chars`, chip **+4**, rồi nút **(i)**. Không còn danh sách dài và không còn dải "Documents are sent to...".
4. **Hàng chip nhanh (24 px):** Summarise, Explain, Action items. Khi chưa có tài liệu, nút (i) nằm cuối hàng này.
5. **Ô nhập (40 px):** kẹp giấy bên trái, chữ, nút mũi tên gửi bên phải. Khi đang trả lời, nút gửi thành nút **Stop**.

Chấm màu trên chip nhà cung cấp: **hổ phách** = đăng nhập CLI, **xanh** = API sẵn sàng, **đỏ** = thiếu khoá. Không chỉ dùng màu: tên và `(CLI login)` có trong tooltip, aria-label và mục của danh sách chọn (giữ tiền tố cảnh báo theo AC-58.1).

## 2. Số đo (px, cửa sổ 360 x 480, CLI, en)

Tính bằng số học từ CSS (không đo trình duyệt). Bảng đo trực tiếp trong mockup (mục 1) cho số thật của hai bản sao khi mở bằng trình duyệt.

| Tình huống | Trước | Sau | Đổi |
|---|---|---|---|
| Phần đầu, en | 156 | 42 | **-114 (-73%)** |
| Phần đầu, pt-PT (câu cảnh báo xuống dòng) | 171 | 42 | **-129 (-75%)** |
| Chân popup, không tài liệu | 102 | 88 | -14 |
| Khung chat, không tài liệu | 220 | 348 | **+128 (+58%)** |
| Vùng tài liệu, 1 tài liệu | 104 | 36 | -68 (-65%) |
| Vùng tài liệu, 5 tài liệu | 172 (danh sách trần 112) | 36 | -136 (-79%) |
| Khung chat, 1 tài liệu | 116 | 312 | +196 (gấp 2,7) |
| Khung chat, 5 tài liệu | 48 | 312 | +264 (gấp 6,5) |
| Cảnh báo CLI + "sent to" luôn hiện | 16 (en) / 31 (pt-PT) + 24 | 0 (nằm trong (i)) | -40 đến -55 |
| Hộp đồng ý (CLI, en) | khoảng 187, đẩy bố cục, chat còn khoảng 33 | khoảng 190, tấm phủ, **0 đẩy bố cục** | không nhảy bố cục |

Cộng dồn sau (có tài liệu): 8 đệm + 28 hàng đầu + 6 + 312 chat + 8 + 30 dòng tài liệu + 6 + 24 chip + 6 + 40 ô nhập + 10 đệm = 478. Không tài liệu thì khung chat 348.
Cửa sổ 360 x 430 còn khung chat 262 (có tài liệu), 420 x 600 còn 432. Số 187 và 190 là ước lượng, sai số khoảng 15 px.

## 3. Quy tắc tương tác

**Dòng tài liệu và +N**
- Mặc định chỉ hiện mục đầu. **+N** = số mục còn lại (tài liệu và, sau này, phiên cộng chung).
- Bấm bất kỳ chỗ nào trên dòng (kể cả +N) mở/đóng danh sách đầy đủ. Một mục không có +N vẫn bấm mở được để xoá.
- Danh sách là popover phủ lên khung chat, không đẩy bố cục. Hàng 40 px, hiện 4 hàng rồi cuộn. Mỗi hàng: nhãn, tên (mở xem trước cũ), meta đầy đủ (`27 pages · ~4,944 characters`), nút xoá.
- **Esc**, bấm lần hai vào dòng, hoặc bấm ra ngoài thì đóng. Xoá mục cuối thì tự đóng. Sau khi xoá, focus sang nút xoá của hàng kế (không có thì hàng trước, không có nữa thì kẹp giấy).
- Đang chuyển đổi: dòng hiện vòng quay và "Converting to Markdown...". File bị từ chối (sai loại, quá lớn, quá 5): thay dòng bằng thông báo đỏ có nút bỏ qua (có thể cao 2 dòng chữ).
- Chưa đồng ý: meta thành "Waiting for your agreement" màu hổ phách, không gửi gì.

**Nút (i)**
- Nằm cuối dòng tài liệu. **Khi không có tài liệu, chuyển sang cuối hàng chip.**
- Bấm mở popover: tên nhà cung cấp, câu điều khoản CLI đầy đủ (`ask.cli.risk.*`, chỉ với CLI), câu riêng tư đầy đủ (`ask.doc.privacy`). Esc, bấm lần hai hoặc bấm ngoài thì đóng, trả focus về (i). Không cần hover.
- **Chấm nhắc lần đầu:** với nhà cung cấp CLI mà điều khoản lần đầu **chưa đồng ý**, (i) có chấm hổ phách và tên truy cập kết thúc bằng "needs your attention". Đồng ý xong thì chấm biến mất. Chấm trên chip nhà cung cấp vẫn luôn có với mọi CLI.

**Hộp đồng ý (không còn kẹt)**
- Tài liệu: bấm kẹp giấy lần đầu (hoặc thả file) thì **tấm đồng ý hiện ngay**, nằm sát đáy khung chat, ngay trên ô nhập, trước cả menu hay hộp chọn file. Chữ và ô tích giữ nguyên. Focus vào ô tích (CLI) hoặc "Agree and send".
- **Cancel và Esc luôn đóng được** (trả focus về kẹp giấy). Sau "Agree and send", menu kẹp giấy tự mở (hoặc chuyển đổi file đang chờ).
- Lần đầu gửi lời thoại: cùng tấm, cùng chữ như hiện nay, không có Cancel (app chặn hỏi tới khi đồng ý), nhưng chip nhà cung cấp vẫn bật nên đổi nhà cung cấp được ngay. Ô nhập bị khoá khi tấm đang hiện.
- Tấm không đẩy bố cục, tự cuộn bên trong nếu cửa sổ quá nhỏ.

**Xoá lịch sử** nằm cuối bảng của nút đồng hồ, sau đường kẻ, màu nguy hiểm. Bấm thì mở `alertdialog` xác nhận (focus ở Huỷ, Tab xoay vòng Huỷ và Xoá, Esc = Huỷ rồi trả focus về đồng hồ). Chỉ xoá chat hiện tại (chữ xác nhận nói rõ). Khoá khi chat trống hoặc đang trả lời. Xong thông báo "Chat history cleared" qua `role="status"`.

**Khe "Add sessions" (tính năng nhiều phiên chưa build)**
- Menu kẹp giấy có mục cuối sau đường kẻ: "Add sessions..." gắn nhãn `future`. **Developer không phát hành mục này bật/hiện** cho tới khi có tính năng phiên; chỉ cần chừa chỗ trong bố cục.
- Chip phiên dùng **cùng kiểu dòng và hàng danh sách** như tài liệu (biểu tượng chat thay nhãn loại file, tên, thời lượng). Tài liệu và phiên **gộp chung trong +N**. Xem trạng thái "Many chips" trong mockup.

## 4. Các trạng thái có trong mockup (mục 2)

1 Bình thường, 2 Đang trả lời, 3 Đồng ý tài liệu (bấm kẹp giấy lần đầu), 4 Đồng ý tài liệu (có file chờ), 5 Đồng ý lời thoại (CLI lần đầu), 6 Danh sách tài liệu mở (+N), 7 Nhiều chip (2 tài liệu + 3 phiên, tên rất dài), 8 Lỗi (có Try again, giữ câu hỏi), 9 Đang chuyển đổi, 10 File bị từ chối, 11 Bảng đồng hồ, 12 Xác nhận xoá, 13 Popover (i), 14 Menu kẹp giấy kèm khe future, 15 Không tài liệu và chat trống, 16 Nhà cung cấp API (Gemini). Tất cả 360 x 480, đổi en / pt-PT, sáng / tối. Sân chơi ở mục 1 đổi được cỡ 360 x 430 và 420 x 600.

## 5. Thứ tự Tab, aria

**Tab (khớp thứ tự nhìn):** 1 chip nhà cung cấp (select gốc) → 2 + → 3 đồng hồ (`aria-expanded`, `aria-controls`) → 4 Thu nhỏ → 5 Đóng → 6 vùng tin nhắn (`role="log"`, `tabindex="0"`, `aria-live="polite"`) → 7 dòng tài liệu (một điểm dừng, `aria-expanded`, `aria-controls`; +N nằm trong nút, không phải điểm dừng thứ hai) rồi các hàng danh sách nếu mở → 8 (i) → 9 chip nhanh → 10 kẹp giấy → 11 ô nhập → 12 Gửi (hoặc Stop). Khi không có tài liệu, (i) đứng sau chip nhanh. Mở popup thì focus vẫn vào ô nhập (hành vi cũ).

| Phần | Phím | Vai trò và tên |
|---|---|---|
| Popup | Esc đóng **lớp trên cùng trước**: xác nhận xoá, tấm đồng ý tài liệu, popover/menu, rồi popup | `section` `aria-label` = "Ask AI"; sao `aria-hidden` |
| Chip nhà cung cấp | phím select gốc; khoá khi đang trả lời | `aria-label` "Choose AI model", `title` tên đầy đủ kèm "(CLI login)"; chấm `aria-hidden` |
| + và đồng hồ | Enter/Space; Esc đóng bảng, trả focus về đồng hồ | "New conversation", "Chat list (3/20)" (chứa chữ nhìn thấy, WCAG 2.5.3); chat hiện tại `aria-current` |
| Xác nhận xoá | focus ở Huỷ; Tab xoay vòng; Esc = Huỷ | `role="alertdialog"`, `aria-labelledby`, `aria-describedby` |
| Dòng tài liệu | Enter/Space mở/đóng; Esc đóng, trả focus về dòng | nút; tên = chữ nhìn thấy + "Show all documents", ví dụ "3. Saturday EMBA326.pdf, 27 pp · ~4.9k chars, +4. Show all documents" |
| Nút xoá | Enter/Space | "Remove {name} from this conversation" (`ask.doc.remove` cũ) |
| (i) | Enter/Space; Esc đóng, trả focus về (i); không chuyển focus vào popover (chỉ là chữ) | "Privacy and provider terms" + ": needs your attention" khi có chấm; popover `role="region"` |
| Menu kẹp giấy | Enter/Space/Xuống mở và focus mục đầu; Lên/Xuống/Home/End; Esc đóng trả focus; Tab đóng | nút `aria-haspopup="menu"`, `aria-expanded`; panel `role="menu"`, mục `role="menuitem"`; Upload `aria-disabled` khi đủ 5 |
| Tấm đồng ý | focus vào ô tích (CLI) hoặc Agree; Agree khoá tới khi tích (CLI); Cancel/Esc (tài liệu) | `role="alertdialog"`, có tiêu đề và mô tả, không modal |
| Đang trả lời | Stop tới được bằng Tab từ ô nhập; chip, +, nhà cung cấp, Gửi bị khoá | vùng `role="status"` đọc "Answering..."; khối lỗi `role="alert"` |

Mục tiêu bấm: nút đầu 28 x 28, chip nhà cung cấp cao 28, chip nhanh cao 24, nút xoá 28 x 28 (đạt tối thiểu 24 x 24 của WCAG 2.2). Ở 360 rộng, hàng đầu cần khoảng 298 trong 334 px: tên chip cắt bằng "..." trước khi có gì xuống dòng; meta dòng tài liệu không xuống dòng, tên nhận hết chỗ trống.

## 6. Chuỗi (chỉ en và pt-PT)

**Chuỗi mới** (thêm vào cả hai file ngôn ngữ):

| Khoá đề xuất | en | pt-PT |
|---|---|---|
| `ask.info` | Privacy and provider terms | Privacidade e termos do fornecedor |
| `ask.info.todo` | needs your attention | requer a sua atenção |
| `ask.model.short.codex` | ChatGPT / Codex | ChatGPT / Codex |
| `ask.model.short.claude` | Claude | Claude |
| `ask.doc.line.show` | Show all documents | Mostrar todos os documentos |
| `ask.doc.short.pages` | {n} pp | {n} pág. |
| `ask.doc.short.slides` | {n} sl | {n} diap. |
| `ask.doc.short.chars` | ~{n} chars | ~{n} car. |
| `ask.doc.waiting` | Waiting for your agreement | À espera da sua aceitação |
| `ask.clear.confirm.title` | Clear this chat history? | Limpar o histórico desta conversa? |
| `ask.clear.confirm.body` | All messages in this conversation will be deleted. This cannot be undone. | Todas as mensagens desta conversa serão eliminadas. Não é possível anular. |
| `ask.clear.confirm.ok` | Clear | Limpar |
| `ask.clear.done` | Chat history cleared | Histórico da conversa limpo |

Số dùng định dạng theo locale (`4,944` en, `4944` pt-PT; dạng ngắn `4.9k` en, `4,9k` pt-PT).

**Chuỗi thêm khi làm tính năng phiên (future):** `ask.sessions.add` = "Add sessions..." / "Adicionar sessões...".

**Chuỗi dùng lại, đổi chỗ hiện (không đổi chữ):**
- `ask.cli.risk.*` (câu điều khoản CLI) và `ask.doc.privacy` chuyển từ "luôn hiện / trong menu kẹp giấy" vào popover (i).
- `ask.pop.title` ("Ask AI") không vẽ nữa, thành `aria-label` của popup.
- `ask.list.title` + số đếm, `ask.chat.new`, `ask.clear` không còn là chữ trên nút: thành tooltip / aria-label (đồng hồ, +) và mục trong bảng đồng hồ (Clear).

**Chuỗi bỏ khỏi popup:**
- `ask.doc.strip` ("Documents are sent to {provider}"): **xoá**, việc của nó do `ask.doc.privacy` trong (i) làm.
- `ask.more`, `ask.cli.chip` của v1: không thêm.

Bảng đầy đủ khoá và chuỗi nằm ở mục 6 của mockup. Chuỗi pt-PT mới do người thiết kế soạn, cần người biết tiếng Bồ Đào Nha (châu Âu) rà.

## 7. Chưa kiểm

- Chưa build trong app, chưa chạy popup thật. Số đo trong bảng là số học từ CSS, kèm vài ước lượng (hộp đồng ý, sai số khoảng 15 px).
- File HTML được viết mà **chưa mở bằng trình duyệt** (không có công cụ chạy). Lần mở đầu cần xem bảng đo trực tiếp ở mục 1; lệch bảng trên quá vài px thì báo lại. Cũng cần bấm thử các trạng thái (JS chưa chạy thử).
- Hai ảnh của chủ rộng khoảng 432 đến 452 px ở tỷ lệ màn hình chưa biết; thiết kế theo bố cục, không theo kích thước điểm ảnh.
- Chip nhà cung cấp là lớp vẽ bọc select gốc (hỗ trợ bàn phím và trình đọc màn hình tốt). Danh sách tuỳ biến có chấm màu trong từng mục sẽ giống hơn nhưng tốn công truy cập, không đề xuất.
- Chưa vẽ: popup nhúng trong tab (không hàng tiêu đề), Antigravity (cùng khuôn, câu `ask.cli.risk.agy` riêng), banner "chưa cấu hình" (vẫn nội tuyến), cửa sổ xem trước và tài liệu đã lưu (không đổi).
- Chưa thử trình đọc màn hình (NVDA, VoiceOver) và chế độ tương phản cao.

## 8. Việc của chủ

1. **So mockup với hình 2 bằng mắt** (mở ở 360 x 480, cả sáng và tối). Chỗ nào lệch hình 2 thì báo, hình 2 thắng.
2. **Duyệt chữ pt-PT** mới ở mục 6.
3. **Q1 (pháp lý):** luật cũ AC-59.4 nói nhắc điều khoản CLI luôn hiện, không chỉ khi hover. Theo hình 2, câu đầy đủ chuyển vào (i). Luôn hiện còn lại: chấm hổ phách trên chip nhà cung cấp (mọi CLI) và chấm hổ phách trên (i) tới khi đồng ý lần đầu; câu chữ cần một cú bấm. Khuyến nghị giữ như hình 2. Nếu muốn thấy chữ, phương án dự phòng là chữ "Check terms" ngắn cạnh chip (tốn khoảng 90 px chiều ngang). Cần chủ đồng ý vì đổi một tiêu chí nghiệm thu đã chốt (AC-59.4, và nới AC-58.1).
4. Q2: **Stop** chuyển từ hàng chip sang chỗ nút gửi khi đang trả lời, có ổn không.
5. Q3: **Xoá lịch sử** nằm cuối bảng đồng hồ, chỉ xoá chat hiện tại, có ổn không.

## 9. Bàn giao developer

Sau khi chủ duyệt: dev-lead giao developer sửa `AskAiPopup.svelte` (hàng đầu, dòng tài liệu, (i), tấm đồng ý, menu kẹp giấy, bảng đồng hồ) và `DocTray.svelte` (từ khay mở sẵn thành dòng một hàng + popover). Làm theo mục 3 (quy tắc), 5 (aria, Tab), 6 (chuỗi). Chừa khe "Add sessions" nhưng không bật. Sau build, đo lại số thật, đối chiếu bảng mục 2 và báo lệch.
