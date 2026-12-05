# Spec: Phím tắt tuỳ chỉnh và cửa sổ Hỏi AI nổi (US-69 đến US-73)

- Trạng thái: **NHÁP, chờ chủ duyệt Cổng 1** (chưa code, chưa chạm nhánh nào).
- Ngày: 2026-12-05. Yêu cầu của chủ lúc 04:28. Tác giả: BA Analyst. Việc t_1e2c23d62f8d.
- Nguồn đã đọc: `spec-v3.md` (US-46 đến US-50, US-65), `status.md` (mục QUYẾT ĐỊNH CỦA CHỦ), `adr-popup-ask-ai-speaker-labels.md` (ADR-19), `spec-hoi-ai-nhieu-session.md` (US-68, KHÔNG sửa), mã tham khảo chỉ đọc ở `projects/rlt-integration-r1` (`shell/shortcuts.rs`, `shell/mod.rs`, `ShortcutsTab.svelte`, `subtitle/`, `quick/`, `capabilities/*.json`), bảng `hotkeys` trong `schema-v3.sql`.
- Nhãn: **[ĐỌC MÃ]** thấy trong mã; **[GIẢ ĐỊNH]** BA đề xuất, cần xác nhận; **[CHỐT]** chủ đã chốt ở nơi khác; **[CHƯA KIỂM]** chưa chạy thử trên máy thật.
- Số: US-68 đã dùng, nên đánh tiếp từ US-69. AC đánh theo US.
- Đối chiếu: `docs/phim-tat-dieu-tra.md` (developer khác điều tra vì sao phím tắt hiện không chạy) **chưa tồn tại** lúc viết. Khi file đó có, BA/architect đối chiếu: nguyên nhân gốc nào thuộc mã hiện có thì sửa ngoài spec này; chỉ phần khác với AC bên dưới mới đưa vào spec v2. Không chờ file đó để duyệt Cổng 1.

## 1. Hiện trạng [ĐỌC MÃ]

- `ShortcutRegistry` có 6 hành động và phím mặc định: Dịch nhanh `Ctrl/Cmd+Shift+T`, Dịch tại chỗ `Ctrl/Cmd+Shift+I`, Hỏi AI `Ctrl/Cmd+Shift+A`, Chụp vùng `Ctrl/Cmd+Shift+S`, Bật/tắt phụ đề `Ctrl/Cmd+Alt+L`, Ghi âm `Ctrl/Cmd+Alt+R`. Đổi phím theo kiểu đăng ký phím mới rồi mới bỏ phím cũ; phát hiện trùng trong app và trùng với app khác.
- Giao diện `ShortcutsTab.svelte` có: Đổi, Khôi phục (từng hành động), công tắc bật/tắt. **Thiếu**: Xoá phím, Khôi phục tất cả, tạm ngưng phím toàn cục khi đang ghi phím mới.
- Lỗ hổng: registry chấp nhận tổ hợp chỉ có Shift hoặc chỉ có Option/Alt (sẽ chặn gõ chữ toàn hệ thống); khi ghi phím mà bấm đúng phím đang đăng ký thì hành động chạy thay vì được ghi.
- Cửa sổ phụ đề (`label overlay`): luôn trên cùng, không lấy focus, nhớ vị trí theo màn hình (`PositionBook`), nằm ngoài ảnh chụp (`content_protected`).
- Hỏi AI hiện là popup trong cửa sổ chính (US-65, ADR-19 phương án B). Đã có sẵn cửa sổ `ask-ai` (`ask-ai.html`, `AskAiWindow.svelte`, `capabilities/ask-ai.json`) và panel nhận phím không kích hoạt app (`quick/panel.rs`, `RltQuickPanel`) làm tiền lệ.
- Bảng `hotkeys` trong `schema-v3.sql` **lệch** với `shortcuts.json` và mã thật. Nguồn đúng là `shortcuts.json`; bảng nên đánh dấu BỊ THAY THẾ (việc cho db-designer, không nằm trong spec này).

## 2. Phần A: Phím tắt toàn cục tuỳ chỉnh

### US-69 Danh mục hành động và phím mặc định

Là người họp liên tục, tôi muốn có phím tắt toàn cục cho các việc hay làm để khỏi quay lại cửa sổ chính.

| Hành động | Mã | Mặc định macOS | Mặc định Windows | Ưu tiên |
|---|---|---|---|---|
| Ẩn/hiện Hỏi AI | `ask_ai` | ⌘⇧A | Ctrl+Shift+A | P0 (đã có) |
| Chụp vùng | `region_capture` | ⌘⇧S | Ctrl+Shift+S | P0 (đã có) |
| Ẩn/hiện phụ đề | `subtitle_toggle` | ⌘⌥L | Ctrl+Alt+L | P0 (đã có) |
| Dịch nhanh | `quick_translate` | ⌘⇧T | Ctrl+Shift+T | P0 (đã có) |
| Dịch tại chỗ | `inline_translate` | ⌘⇧I | Ctrl+Shift+I | P0 (đã có) |
| Bắt đầu/dừng ghi | `record_toggle` | ⌘⌥R | Ctrl+Alt+R | P0 (đã có) |
| Ẩn/hiện cửa sổ chính | `main_toggle` | ⌘⌥O | Ctrl+Alt+O | P1 (mới) |
| Dịch ảnh chụp (chụp vùng rồi dịch chữ trong ảnh) | `screenshot_translate` | ⌘⌥T | Ctrl+Alt+T | P1 (mới) |
| Hỏi AI về dòng đang chọn | `ask_ai_selection` | chưa gán | chưa gán | P2 (mới, xem Q3) |

- **AC-69.1** Given app khởi động lần đầu, When mở tab Phím tắt, Then hiện đủ 8 hành động P0/P1 với phím mặc định ở bảng trên, hành động P2 hiện "Chưa gán". Phím mới mặc định bật.
- **AC-69.2** Given phím bật và đăng ký thành công, When app ở nền hoặc cửa sổ chính thu nhỏ và người dùng bấm phím, Then hành động chạy trong ≤300 ms kể từ lúc bấm [GIẢ ĐỊNH, ngưỡng đo được trên máy thật; CHƯA KIỂM].
- **AC-69.3** Given bấm cùng một phím nhiều lần liên tiếp, When khoảng cách giữa hai lần < 400 ms, Then chỉ lần đầu được xử lý (chống bật/tắt lặp do phím giữ).
- **AC-69.4** Given hành động `main_toggle`, When cửa sổ chính đang hiện và có focus, Then bấm phím thì ẩn; đang ẩn, thu nhỏ hoặc không focus thì hiện, đưa lên trước và focus.
- **AC-69.5** Given `ask_ai_selection` được gán phím (P2), When có chữ đang chọn ở dòng phụ đề/biên bản của app, Then mở Hỏi AI nổi với câu hỏi điền sẵn dòng đó và con trỏ ở ô nhập, chưa gửi; không có dòng chọn thì chỉ mở Hỏi AI như `ask_ai`.
- **AC-69.6** Given hành động `ask_ai` khi Hỏi AI chưa cấu hình (chưa có nhà cung cấp hoặc chưa đồng ý gửi, ADR-21), When bấm phím, Then cửa sổ nổi vẫn mở và hiện thẻ "Chưa cấu hình" với nút mở Cài đặt, không báo lỗi im lặng.

### US-70 Ghi phím, đổi, xoá, khôi phục, báo xung đột

Là người dùng, tôi muốn tự chọn phím để không trùng với phần mềm khác tôi đang dùng.

**Quy tắc phím hợp lệ [GIẢ ĐỊNH]**
- Chữ, số, dấu: cần ≥2 phím bổ trợ (Ctrl/Cmd/Alt/Option/Shift; Windows còn phím Win bị cấm, xem bên dưới).
- Phím F1 đến F24 và phím điều khiển đa phương tiện: cho phép 0 hoặc nhiều phím bổ trợ.
- Cấm tổ hợp chỉ có Shift hoặc chỉ có Alt/Option cộng một phím chữ (chặn gõ chữ).
- Danh sách **cấm cứng** (không cho gán, báo lý do): macOS ⌘Q, ⌘W, ⌘H, ⌘M, ⌘Space, ⌘Tab, ⌘⇧3, ⌘⇧4, ⌘⇧5; Windows mọi tổ hợp có phím Win, Alt+Tab, Alt+F4, Ctrl+Shift+Esc, Ctrl+Alt+Del.
- **Cảnh báo mềm** (cho gán nhưng báo, người dùng xác nhận): tổ hợp phổ biến trong trình duyệt/IDE (Ctrl/Cmd+Shift+T mở lại tab, +I công cụ dev, +S lưu thành); trên bàn phím pt-PT, Ctrl+Alt+chữ trùng AltGr nên có thể ra ký tự đặc biệt.

**AC**
- **AC-70.1** Given tab Phím tắt, When bấm "Đổi" ở một hành động, Then vào chế độ ghi: hiện "Bấm phím mới, Esc để huỷ, Backspace để xoá"; ngay lúc đó **tạm ngưng mọi phím toàn cục của app** để bấm trúng phím đang đăng ký vẫn được ghi, không chạy hành động.
- **AC-70.2** Given đang ghi phím, When người dùng bấm tổ hợp hợp lệ, Then hiện tổ hợp theo ký hiệu của hệ điều hành (⌘⇧A trên macOS, Ctrl+Shift+A trên Windows) và nút "Lưu"/"Thử phím"; bấm Esc thì thoát, giữ phím cũ, mọi phím toàn cục đăng ký lại.
- **AC-70.3** Given tổ hợp vi phạm quy tắc hợp lệ hoặc nằm trong danh sách cấm cứng, When ghi, Then không lưu, hiện lý do cụ thể (thiếu phím bổ trợ / hệ điều hành giữ phím này) trong ≤200 ms, phím cũ giữ nguyên.
- **AC-70.4** Given tổ hợp trùng với hành động khác của app, When ghi, Then hiện "Đang dùng cho <tên hành động>" với hai nút: "Chuyển phím sang hành động này" (hành động kia thành "Chưa gán") hoặc "Chọn phím khác". Không tự ghi đè.
- **AC-70.5** Given tổ hợp đang bị app khác hoặc hệ điều hành giữ và đăng ký thất bại, When lưu, Then báo "Phím này đang bị phần mềm khác dùng", **không lưu**, phím cũ vẫn chạy (đã có trong mã: đăng ký mới thành công mới bỏ cũ).
- **AC-70.6** Given bấm "Xoá phím" hoặc Backspace khi ghi, When xác nhận, Then hành động ở trạng thái "Chưa gán", phím được huỷ đăng ký ngay, hành động vẫn dùng được bằng nút/tray.
- **AC-70.7** Given bấm "Khôi phục mặc định" ở một hành động, Then đặt lại phím mặc định của hệ điều hành hiện tại; nếu phím mặc định đang bị chiếm thì báo như AC-70.4/70.5 và giữ trạng thái cũ.
- **AC-70.8** Given bấm "Khôi phục tất cả" và xác nhận, Then toàn bộ hành động về mặc định trong một bước; hành động nào lỗi hiện riêng, các hành động còn lại vẫn áp dụng.
- **AC-70.9** Given lưu thành công, Then phím mới có hiệu lực **ngay, không cần khởi động lại**; phím cũ ngừng chạy ngay; cài đặt ghi vào `shortcuts.json` (giữ định dạng hiện có, thêm trường phiên bản) và phát sự kiện `shell://shortcuts-changed` để tray và các cửa sổ cập nhật gợi ý phím.
- **AC-70.10** Given lúc khởi động có phím không đăng ký được (đổi máy, app khác chiếm), Then app vẫn mở, hành động đó hiện trạng thái "Lỗi: <lý do>" kèm nút Đổi; không tự đổi phím của người dùng.
- **AC-70.11** Given công tắc bật/tắt từng hành động, When tắt, Then phím huỷ đăng ký và giải phóng cho phần mềm khác; bật lại thì đăng ký lại và báo nếu bị chiếm.
- **AC-70.12** Given app đang ghi âm phiên, When đổi hoặc tạm ngưng phím, Then phiên ghi không bị gián đoạn.

## 3. Phần B: Hỏi AI nổi như phụ đề

### Mô hình chế độ [GIẢ ĐỊNH]

Một cửa sổ nổi, nhỏ gọn, **nhận phím khi bấm vào**, không cướp focus lúc tự mở ra. Chế độ xuyên chuột khi không dùng (click-through) **không có ở v1**: cửa sổ nhận phím mà click-through dễ gây hiểu nhầm và khó thao tác; thay bằng giảm độ mờ khi không dùng. Chế độ thu gọn (chỉ thanh nhập một dòng) để P2.

### US-71 Hiện/ẩn, vị trí, kích thước

Là người họp, tôi muốn Hỏi AI nằm ở góc màn hình như phụ đề để vừa nghe vừa hỏi.

- **AC-71.1** Given cửa sổ Hỏi AI nổi ẩn, When bấm phím `ask_ai` hoặc nút tròn Hỏi AI trong cửa sổ chính hoặc mục "Hỏi AI" ở tray, Then cửa sổ hiện, luôn trên cùng, và ô nhập có con trỏ trong ≤300 ms [CHƯA KIỂM].
- **AC-71.2** Given cửa sổ đang hiện và có focus, When bấm phím `ask_ai`, Then ẩn (không huỷ cuộc trò chuyện, không huỷ câu trả lời đang chạy). Đang hiện nhưng không có focus thì phím đưa focus vào ô nhập, không ẩn. Nút "Đóng" trong cửa sổ cũng ẩn.
- **AC-71.3** Given lần mở đầu tiên, Then cửa sổ cỡ 390x520, đặt góc dưới phải màn hình chính, cách mép 16 px, tránh thanh tác vụ/Dock [GIẢ ĐỊNH]. Kích thước kéo được trong 320x360 đến 560x720.
- **AC-71.4** Given người dùng kéo hoặc đổi cỡ cửa sổ, Then vị trí và kích thước nhớ **theo từng màn hình** (tái dùng `PositionBook` của phụ đề), lần mở sau về đúng chỗ.
- **AC-71.5** Given cửa sổ chính thu nhỏ, đóng vào tray hoặc app ở nền, Then Hỏi AI nổi vẫn mở được và dùng được bằng phím.
- **AC-71.6** Given màn hình đã nhớ không còn (rút màn hình ngoài, đổi độ phân giải), When mở, Then đặt về góc dưới phải của màn hình hiện có gần nhất và nằm trọn trong vùng nhìn thấy; không mở ngoài màn hình.
- **AC-71.7** Given nhiều màn hình, When mở bằng phím, Then mở ở màn hình có con trỏ nếu chưa có vị trí nhớ cho màn hình đó; có thì dùng vị trí nhớ [GIẢ ĐỊNH].
- **AC-71.8** Given tab Cài đặt Hỏi AI, Then có nút "Đặt lại vị trí" đưa cửa sổ về mặc định (AC-71.3).
- **AC-71.9** Given người dùng thoát app, Then cửa sổ đóng; mở lại app không tự bật Hỏi AI nổi (trừ khi đang hiện lúc thoát: nhớ trạng thái [GIẢ ĐỊNH]).

### US-72 Nhập phím, tiêu điểm, quan hệ với popup và phụ đề

- **AC-72.1** Given Hỏi AI nổi mở bằng phím tắt khi người dùng đang gõ ở app khác, Then focus chuyển vào ô nhập của Hỏi AI (người dùng bấm phím tắt là chủ động hỏi); khi ẩn bằng phím, **trả focus về cửa sổ trước đó** (macOS: panel không kích hoạt app; Windows: khôi phục cửa sổ foreground trước đó).
- **AC-72.2** Given đang có câu trả lời chảy về, When câu trả lời mới xuất hiện hoặc kết thúc, Then cửa sổ **không** tự lấy focus và không tự mở nếu đang ẩn; chỉ cập nhật huy hiệu trên tray/nút.
- **AC-72.3** Given cửa sổ nổi thay popup trong cửa sổ chính (xem Q1), Then nút tròn Hỏi AI ở cửa sổ chính chỉ **bật/tắt** cửa sổ nổi, không mở popup nữa. Cuộc trò chuyện, tài liệu đính kèm và đồng ý gửi tài liệu dùng chung một kho (`ai_*`), nên không cần đồng bộ thêm.
- **AC-72.4** Given nhiều session (US-68), Then cửa sổ nổi dùng đúng cuộc trò chuyện của session đang chọn theo luật US-68 [ĐỌC MÃ cần architect xác nhận khi US-68 được code]; không thêm quy tắc riêng ở spec này.
- **AC-72.5** Given thứ tự chồng cửa sổ, Then từ trên xuống: khung chụp vùng (mức 101) > Hỏi AI nổi (mức 26) > phụ đề (mức 25) > cửa sổ khác. Phụ đề không bị Hỏi AI che hoàn toàn: Hỏi AI mặc định ở góc dưới phải, phụ đề mặc định ở giữa dưới [GIẢ ĐỊNH].
- **AC-72.6** Given đang chụp vùng, Then Hỏi AI nổi **không** nằm trong ảnh chụp (loại khỏi ảnh như khung chụp); `content_protected` mặc định BẬT cho cửa sổ này (không lọt vào ảnh chia sẻ màn hình), có công tắc "Cho phép Hỏi AI xuất hiện khi chia sẻ màn hình" [GIẢ ĐỊNH].
- **AC-72.7** Given chụp xong, When ảnh đính kèm vào Hỏi AI, Then cửa sổ nổi hiện ảnh ở khung đính kèm và vẫn nằm yên vị trí.
- **AC-72.8** Given người dùng đang dùng Hỏi AI nổi, When bấm `region_capture`, Then cửa sổ nổi tạm ẩn để chụp, rồi hiện lại sau khi chụp/huỷ.
- **AC-72.9** Given ô nhập, Then Enter gửi, Shift+Enter xuống dòng, Esc ẩn cửa sổ (nếu đang gõ dở thì giữ bản nháp), ⌘/Ctrl+K xoá ô nhập [GIẢ ĐỊNH].
- **AC-72.10** Given đang ghi âm phiên, Then việc mở/đóng Hỏi AI nổi không làm gián đoạn ghi và không gửi thêm gì ra ngoài ngoài những gì người dùng đã đồng ý (ADR-21).

### US-73 Lỗi và trường hợp biên

- **AC-73.1** Given phím `ask_ai` bị chiếm hoặc chưa đăng ký được, Then nút tròn và tray vẫn mở được Hỏi AI nổi, tab Phím tắt hiện trạng thái lỗi.
- **AC-73.2** Given cửa sổ không tạo được (hết tài nguyên, lỗi hệ điều hành), Then hiện thông báo trong cửa sổ chính, ghi nhật ký, mở lại bằng popup trong cửa sổ chính như phương án dự phòng [GIẢ ĐỊNH].
- **AC-73.3** Given đổi cấu hình màn hình khi cửa sổ đang mở (cắm/rút màn hình, đổi tỉ lệ), Then cửa sổ được kéo vào vùng nhìn thấy trong ≤1 giây, giữ kích thước.
- **AC-73.4** Given Hỏi AI chưa cấu hình, Then xem AC-69.6.
- **AC-73.5** Given quyền hạn: cửa sổ `ask-ai` chỉ giữ quyền hiện có (`capabilities/ask-ai.json`: lắng nghe sự kiện và 7 lệnh tài liệu, chat), **không thêm** quyền hệ thống tệp, shell, hay đọc khoá API; lệnh mới duy nhất là một lệnh chỉ đọc cho phép cửa sổ biết "đích" của cuộc trò chuyện hiện tại. Thêm test cho `capabilities` như các cửa sổ khác (ADR-10).
- **AC-73.6** Given an toàn dữ liệu, Then việc mở cửa sổ nổi **không** gửi dữ liệu mới ra ngoài; chỉ khi người dùng bấm Gửi mới dùng đường đi đã duyệt ở ADR-19/ADR-21.

## 4. Các AC cũ bị thay thế nếu chủ chọn "thay popup" (Q1)

Không sửa `spec-v3.md`; ghi tại đây để architect cập nhật khi duyệt.

- AC-65.1 (popup nằm trong cửa sổ chính): BỊ THAY THẾ bởi AC-71.1.
- AC-65.3: BỊ THAY THẾ bởi AC-71.2.
- AC-65.5 (vị trí/cỡ popup): BỊ THAY THẾ bởi AC-71.3 và AC-71.4.
- AC-65.7: BỊ THAY THẾ bởi AC-72.3.
- AC-65.9 (giới hạn Q-P1): thay đổi theo kích thước mới của AC-71.3; giữ các giới hạn khác về độ dài.
- AC-65.11: BỊ THAY THẾ bởi AC-72.1 và AC-72.2.
- Điều kiện 1.8 của ADR-19 (khi nào chuyển sang cửa sổ riêng) coi là **đã thoả**; cần ADR-22 đánh dấu ADR-19 phương án B BỊ THAY THẾ bởi phương án A.

## 5. Chuỗi giao diện đề xuất (chỉ en và pt-PT)

| Khoá | en | pt-PT |
|---|---|---|
| `set.sc.title` | Keyboard shortcuts | Atalhos de teclado |
| `set.sc.record.hint` | Press the new keys. Esc to cancel, Backspace to clear. | Prima as novas teclas. Esc para cancelar, Retrocesso para limpar. |
| `set.sc.clear` | Clear shortcut | Limpar atalho |
| `set.sc.reset` | Restore default | Repor predefinição |
| `set.sc.reset_all` | Restore all | Repor tudo |
| `set.sc.test` | Test shortcut | Testar atalho |
| `set.sc.unassigned` | Not assigned | Sem atalho |
| `set.sc.err.needs_modifier` | Add at least two modifier keys (for example Ctrl+Shift). | Adicione pelo menos duas teclas modificadoras (por exemplo Ctrl+Shift). |
| `set.sc.err.reserved` | The system keeps this shortcut. Choose another. | O sistema reserva este atalho. Escolha outro. |
| `set.sc.err.in_use_app` | Already used for "{action}". | Já utilizado em "{action}". |
| `set.sc.err.in_use_other` | Another program is using this shortcut. | Outro programa está a usar este atalho. |
| `set.sc.warn.altgr` | On some keyboards Ctrl+Alt types special characters. | Em alguns teclados, Ctrl+Alt escreve carateres especiais. |
| `set.sc.move` | Move shortcut here | Mover atalho para aqui |
| `ask.float.title` | Ask AI | Perguntar à IA |
| `ask.float.close` | Hide | Ocultar |
| `ask.float.reset_pos` | Reset position | Repor posição |
| `ask.float.share_visible` | Show Ask AI when sharing the screen | Mostrar Perguntar à IA ao partilhar o ecrã |
| `ask.float.not_configured` | Ask AI is not set up yet. | A Pergunta à IA ainda não está configurada. |
| `ask.float.open_settings` | Open settings | Abrir definições |
| `tray.ask_ai` | Ask AI | Perguntar à IA |
| `shortcut.main_toggle` | Show or hide main window | Mostrar ou ocultar janela principal |
| `shortcut.screenshot_translate` | Translate screenshot | Traduzir captura de ecrã |
| `shortcut.ask_ai_selection` | Ask AI about selected line | Perguntar à IA sobre a linha selecionada |

## 6. Chi phí và tái dùng

**Phần A (phím tắt): nhỏ đến vừa.**
- Tái dùng: `ShortcutRegistry`, `TauriBackend`, `run_action`, `shortcuts.json`, `ShortcutsTab.svelte`, test của registry.
- Phải làm mới: quy tắc phím hợp lệ và danh sách cấm, tạm ngưng khi ghi, Xoá và Khôi phục tất cả, 2 hành động mới (`main_toggle`, `screenshot_translate`), sự kiện `shortcuts-changed`, giải quyết trùng "chuyển phím".
- Rủi ro: hành vi đăng ký phím khác nhau giữa macOS và Windows; AltGr trên bàn phím pt-PT. [CHƯA KIỂM] trên máy thật.

**Phần B (Hỏi AI nổi): vừa đến lớn.**
- Tái dùng: cửa sổ `ask-ai` (`ask-ai.html`, `AskAiWindow.svelte`, `AskAiPopup.svelte`), `ask-ai.json`, tiền lệ panel nhận phím (`quick/panel.rs`, `PanelKind`), `PositionBook` (cần tổng quát hoá cho nhiều cửa sổ), cách loại khỏi ảnh chụp ở `capture/mod.rs`.
- Phải làm mới: `PanelKind::AskAi` (mức 26), tạo lười rồi ẩn, nhớ vị trí và cỡ theo màn hình, trả focus khi ẩn (đặc biệt Windows), lệnh `ask_target()`, mục tray, bỏ popup trong cửa sổ chính, ADR-22.
- Rủi ro lớn nhất: focus và kích hoạt cửa sổ trên Windows; hành vi panel macOS khi app ở nền; nhiều màn hình. [CHƯA KIỂM].

## 7. Phương án khuyến nghị

**Chọn MỘT: cửa sổ Hỏi AI riêng (ADR-19 phương án A), thay popup trong cửa sổ chính.**
- Lý do: yêu cầu của chủ (luôn trên cùng, dùng được khi app chính thu nhỏ, nhận bàn phím) chỉ thoả bằng cửa sổ riêng; popup trong cửa sổ chính không làm được. Mã tái dùng nhiều, quyền cửa sổ giữ nguyên.
- Phương án đã loại: giữ cả popup lẫn cửa sổ nổi (hai giao diện cùng làm một việc, phải đồng bộ trạng thái, gấp đôi bảo trì).

## 8. Danh sách [GIẢ ĐỊNH] cần xác nhận

1. Quy tắc phím hợp lệ và danh sách cấm cứng/cảnh báo mềm ở US-70.
2. Mặc định mới `main_toggle` ⌘⌥O/Ctrl+Alt+O và `screenshot_translate` ⌘⌥T/Ctrl+Alt+T; `ask_ai_selection` chưa gán.
3. Hỏi AI nổi: 390x520, góc dưới phải, 16 px, kích thước 320x360 đến 560x720, mức cửa sổ 26.
4. Không xuyên chuột ở v1; thu gọn một dòng để P2.
5. `content_protected` mặc định BẬT cho Hỏi AI nổi, có công tắc tắt.
6. Mở lúc đang ở app khác thì lấy focus; câu trả lời mới không lấy focus.
7. Nhớ trạng thái hiện/ẩn khi thoát app.
8. Ngưỡng ≤300 ms và chống lặp 400 ms.

## 9. Câu hỏi cho chủ (tối đa 3)

- **Q1.** Cửa sổ Hỏi AI nổi **thay hẳn** popup trong cửa sổ chính, hay **giữ cả hai**? Khuyến nghị: thay hẳn (mục 7).
- **Q2.** Phím mặc định của 6 hành động hiện có (⌘/Ctrl+Shift+T, I, A, S trùng nhiều phím trình duyệt như mở lại tab, công cụ dev, lưu thành): **giữ nguyên bốn phím này** hay đổi cả bộ sang họ ít xung đột (Ctrl/Cmd+Alt+chữ, nhưng Ctrl+Alt dễ trùng AltGr trên bàn phím pt-PT)? Khuyến nghị: giữ bốn phím, hành động mới dùng họ ít xung đột, người dùng đổi được.
- **Q3.** Hành động "Hỏi AI về dòng đang chọn" (AC-69.5) làm ngay hay **hoãn**? Khuyến nghị: hoãn sang P2.

## 10. Tóm tắt nghiệm thu của spec

- US-69 đến US-73, AC-69.x đến AC-73.x, mỗi AC có trạng thái hoặc số đo kiểm được bằng test hoặc thử máy thật.
- Chưa có số liệu thị trường hay người dùng; không đưa số liệu nào ngoài ngưỡng [GIẢ ĐỊNH] đã nêu.
