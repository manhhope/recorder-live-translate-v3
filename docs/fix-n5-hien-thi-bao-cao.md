# N-5 nhắc cuộc họp: vì sao chủ chạy bản thử mà không thấy gì, và bản sửa

Nhánh `fix/n5-hien-thi` (cắt từ `origin/main` cdb5f80, worktree `/Volumes/Node/rlt-fix-n5`). Chưa merge, chưa push. Việc Windows chưa đo; mọi mục Windows bên dưới ghi **CHƯA ĐO**.

## 1. N-5 nằm ở đâu trong main hiện tại

- Thẻ **"Nhắc họp"** nằm ở **Cài đặt > Chung** (tab Chung thuộc nhóm "Cơ bản" của thanh bên Cài đặt). Công tắc là dòng "Nhắc tôi ghi khi cuộc họp bắt đầu", mặc định **TẮT**, nhãn "Đang tắt".
- Trước bản sửa, thẻ này là **khối cuối cùng** của tab Chung, nằm sau thẻ 6 dòng cài đặt và sau `GuardCard`. Ở cửa sổ mặc định 1000x700, công tắc nằm sát mép dưới (y = 728 trong khung 760), tức dưới nếp gập: phải cuộn mới thấy (ảnh `docs/fix-n5-hien-thi-anh/truoc-sua-1-vua-mo-cai-dat.png`, `truoc-sua-2-keo-xuong-cuoi.png`).
- Sau bản sửa, thẻ nằm ngay dưới thẻ cài đặt đầu, công tắc ở y = 584 trong khung 760, thấy ngay khi mở Cài đặt (`sau-sua-1-vua-mo-cai-dat.png`).
- **Lời mời hiện một lần** ("Nhận lời nhắc khi cuộc họp bắt đầu?", `sau-sua-3-loi-moi-mot-lan.png`) chỉ hiện khi đủ ba điều kiện: (a) vừa dừng một phiên ghi **có nội dung (lines > 0)**, (b) nhắc họp đang TẮT, (c) cờ lời mời đang là `pending`. Cờ chuyển sang `pending` ở lần dừng thành công đầu tiên, và thành `done` vĩnh viễn khi bấm "Bật" hoặc "Để sau", lưu trong `meeting_prefs.json`. Chọn "Bật" sẽ qua hộp thoại pháp lý trước (`sau-sua-4-hop-thoai-phap-ly.png`); huỷ hộp thoại thì công tắc vẫn TẮT.
- Thẻ "Ghi cuộc họp Zoom này?" (`sau-sua-5-the-ghi-cuoc-hop.png`) chỉ hiện khi nhắc họp đã BẬT và Rust báo có cuộc họp; chỉ ghi khi bấm nút, bấm Esc thì đóng mà không ghi.

## 2. Đo thật trên macOS

Máy: Mac mini macOS (Darwin 27.2), `/Applications/zoom.us.app` có (`us.zoom.xos`), không có Teams. App dựng bằng `cargo tauri build --debug --bundles app` từ chính nhánh này, chạy với `HOME=/tmp/n5-home` để không động vào dữ liệu thật của chủ.

Đã đo thật:
- App khởi động với dữ liệu trống: **không tạo `meeting_prefs.json`**, không có luồng dò (đúng AC-N5-01.1, mặc định TẮT).
- Gieo `meeting_prefs.json` với `enabled: true, legal_ack: true, invite: done`, mở Zoom thật, chạy app khoảng 60 giây: luồng dò chạy, **không có `signal_error`, không có panic, app sống**, `recent` vẫn rỗng (không có cảnh báo).
- Đọc tín hiệu hệ điều hành bằng đoạn thử tạm (đã xoá, không commit): `Ok(RawSignal { running: [], audio: [], input_in_use: Some(false) })`, cả khi Zoom đang chạy lẫn khi đã tắt. Đây là thiết kế: trên macOS code chỉ liệt kê tiến trình khi micro mặc định **đang được dùng** (`crates/rlt-platform/src/meeting_signal.rs`, hàm `read`).
- Giao diện (công tắc, lời mời, hộp thoại pháp lý, thẻ, trạng thái quyền thông báo) đo bằng Playwright với lớp Tauri giả, 27 test (9 test x 3 ngôn ngữ en, pt-PT, vi).

**Không đo được, nói thẳng:**
- Mac mini này **không có thiết bị vào âm thanh** (`ffmpeg -list_devices` rỗng, `system_profiler` chỉ có loa), nên không thể làm micro "đang dùng". Hệ quả: chưa chạy được chuỗi thật "Zoom họp, micro bật, 20 giây, thẻ hiện, thông báo hệ thống".
- Phiên này không có màn hình đồ hoạ (`screencapture` ra ảnh đen), nên **chưa thấy** thông báo hệ thống, thẻ, tooltip khay, mục menu khay trên cửa sổ thật. Chưa gọi lệnh `meeting_*` trong app thật (không có cách lái webview).
- Teams trên macOS: không cài, chưa đo.
- Nhận diện Zoom bằng NSWorkspace trong app thật khi micro bật: chưa đo. Spec đã ghi X1, X2 chưa đo; kết quả này giữ nguyên.

Windows (**CHƯA ĐO**, không có máy): X1 Zoom có tiếng, X2 Teams, X3 thông báo hệ thống Windows, X4 nhấp thông báo, X5 khay, X6 quyền thông báo. Checklist để chủ chạy lại ở mục 5.

## 3. Vì sao chủ không thấy gì (trả lời từng câu)

1. **Bản thử Windows (`test/ban-thu-2`, commit da4197e) có N-5 không?** Có. `42e229e` (merge N-5) là tổ tiên của nhánh, và `src/screens/GeneralTab.svelte` của nhánh có `MeetingSettings` (kiểm bằng `git merge-base --is-ancestor` và `git show`). `test/ban-thu-1` (macOS) cũng có. Vậy không phải thiếu code.
2. **Cờ lời mời "đã hiện" chưa?** Không kiểm chứng được từ đây (dữ liệu nằm trên máy chủ). Cách nó có thể đã mất: lời mời chỉ đặt `pending` sau một lần dừng ghi **có nội dung**; ghi trống không tính (có test). Một khi đã bấm "Bật" hoặc "Để sau" ở bản thử trước thì là `done` vĩnh viễn, và `meeting_prefs.json` được giữ qua các bản dựng dùng cùng thư mục dữ liệu. Cần chủ xem file `meeting_prefs.json` (mục 5).
3. **Quyền thông báo bị chặn?** Không làm mất N-5: thẻ trong app, tooltip khay và mục menu khay vẫn chạy khi thông báo hệ thống bị từ chối (AC-N5-07.4). Chỉ thông báo hệ thống mất. Trạng thái quyền hiện ngay trong thẻ Nhắc họp (`meeting-perm`, ba trạng thái, có nút xin quyền; có test).
4. **Công tắc có bị ẩn không?** Không có điều kiện nào ẩn nó, luôn render. Nhưng nó **bị chôn dưới nếp gập** ở cuối tab Chung, lại mặc định TẮT, nên ai mở Cài đặt mà không cuộn thì không thấy. Đây là nguyên nhân khả dĩ nhất về mặt giao diện. Đã sửa (mục 4).
5. Các lý do khác, đều **theo thiết kế G1** nhưng dễ khiến "không thấy gì":
   - **Google Meet trong trình duyệt không được nhận diện** (chỉ Zoom và Teams bản desktop; Meet để G2 lịch, G3 tiêu đề cửa sổ). Dòng cảnh báo có trong thẻ nhưng nằm trong đoạn chữ nhỏ.
   - Mặc định TẮT, không bao giờ tự bật, kể cả sau cập nhật.
   - Chỉ nhắc khi **không có phiên ghi** đang chạy hoặc tạm dừng, và phải giữ tín hiệu 20 giây.
   - Cảnh báo bị giới hạn: 1 lần mỗi 10 phút, 3 lần mỗi giờ, 8 lần mỗi ngày; bỏ qua 3 lần liên tiếp thì chuyển sang chỉ khay (im lặng).
   - Windows chưa chạy thật bao giờ; nếu đường dò phiên âm thanh theo tiến trình lỗi thì app chỉ lùi 5 phút rồi thử lại, không báo gì cho người dùng.

Kết luận: không tìm thấy lỗi logic khiến N-5 hỏng. Lý do khả dĩ nhất là công tắc TẮT và nằm dưới nếp gập, cộng với việc lời mời một lần chỉ hiện sau một phiên ghi có nội dung, cộng với Meet trong trình duyệt không được hỗ trợ. Điều này chưa thể xác nhận trên máy Windows của chủ.

## 4. Bản sửa đã làm (trên nhánh)

- `src/screens/GeneralTab.svelte`: chuyển `<MeetingSettings />` lên trên `<GuardCard />` (đổi chỗ hai dòng), để công tắc thấy ngay khi mở Cài đặt > Chung. Không đổi hành vi mặc định.
- `test/e2e/n5-nhac-cuoc-hop.spec.ts` (mới, 27 test): mặc định TẮT và không hộp thoại tự hiện; công tắc nằm trong khung nhìn khi mở Cài đặt (test này **đỏ trước sửa ở pt-PT**, xanh sau sửa); lời mời hiện một lần và không hiện lại sau "Để sau"; ghi 0 dòng không tạo lời mời; Bật qua hộp thoại pháp lý rồi mới "Đang theo dõi"; huỷ hộp thoại pháp lý giữ TẮT; thẻ hiện khi nhận `meeting://changed` có `pendingApp`, chỉ gọi `session_start` khi bấm nút; Esc đóng không ghi; ba trạng thái quyền thông báo.
- Ảnh trước và sau sửa: `docs/fix-n5-hien-thi-anh/`.

## 5. Đề xuất cho Dev Lead (CHƯA làm: đổi hành vi hoặc ngoài phạm vi)

1. **Câu chữ thông báo sai sự thật trên Windows**: `meet.notif.body` ghi "Nhấp để bắt đầu ghi", nhưng plugin thông báo không có callback nhấp trên Windows (theo báo cáo của developer). Đề xuất đổi thành "Mở Sayboth để ghi" hoặc tương đương ở cả 3 ngôn ngữ, hoặc làm callback thật.
2. **Làm rõ giới hạn Google Meet**: đưa dòng "chưa nhận diện Meet trong trình duyệt" lên đầu thẻ, hoặc ưu tiên G2/G3 nếu Meet là cuộc họp chủ dùng nhiều.
3. **Cho lời mời đường lui**: hiện chỉ hiện đúng một lần, bỏ lỡ là không bao giờ thấy lại. Đề xuất một lối vào ngoài Cài đặt (mục menu khay hoặc nút "Bật nhắc họp" trong màn Ghi), hoặc cho "Để sau" hiện lại sau N phiên. Đây là đổi mặc định nên chỉ đề xuất.
4. **Trạng thái dò**: thẻ chỉ có "Đang theo dõi cuộc họp". Đề xuất thêm "tạm im lặng đến hh:mm" khi chạm trần hoặc snooze, để người dùng không thấy một app im lặng khó hiểu.
5. **Máy dev macOS không có micro**: để đo X1 và thông báo thật trên Mac cần thiết bị vào ảo (ví dụ BlackHole) hoặc máy có micro, và một phiên có màn hình.

### Checklist cho chủ chạy lại trên Windows (CHƯA ĐO)

1. Mở Cài đặt > Chung: thấy thẻ "Nhắc họp" ngay không cần cuộn (bản dựng từ nhánh này).
2. Mở `%APPDATA%\com.mmola.recorderlivetranslate`, xem `meeting_prefs.json` có `"invite":"done"` hay không. Nếu đã `done`, bấm "Xoá dữ liệu nhắc họp" trong thẻ (hoặc xoá file) rồi ghi một phiên có nội dung và dừng lại: lời mời phải hiện một lần.
3. Bật nhắc họp, xác nhận hộp thoại pháp lý, nhãn thành "Đang theo dõi cuộc họp", xem trạng thái quyền thông báo.
4. X1: vào một cuộc Zoom thật có tiếng (app desktop, không phải trình duyệt), giữ hơn 20 giây: thẻ "Ghi cuộc họp Zoom này?" phải hiện, tooltip khay đổi, mục menu khay "Bắt đầu ghi cuộc họp Zoom" xuất hiện.
5. X2: lặp lại với Teams. X3: thông báo hệ thống có hiện không (kể cả khi cửa sổ thu nhỏ vào khay). X4: nhấp thông báo có làm gì không (dự kiến là không, xem đề xuất 1). X5: menu khay. X6: từ chối quyền thông báo thì thẻ và khay vẫn hoạt động.
6. Google Meet trong trình duyệt: dự kiến **không** nhắc (G1).

## 6. Kết quả test thật

Nhánh `fix/n5-hien-thi`, sau bản sửa. Log rút gọn trong `docs/fix-n5-hien-thi-log/` (`cargo-test.txt`, `playwright.txt`).

- `cargo test --workspace`: **1958 passed, 0 failed, 6 ignored**, exit 0 (cộng từ các dòng `test result`). Mã Rust không đổi so với main.
- `npx playwright test` (cả hai project chromium và chromium-win): **928 passed, 205 skipped, 0 failed**, exit 0, 2.3 phút. Hai dòng ✘ là `known-bugs` P-02 và P-06 dùng `test.fail()` nên tính là passed (đỏ như dự kiến). Riêng `n5-nhac-cuoc-hop.spec.ts`: 27 passed.
- `npm run test:unit`: 302 pass, 0 fail. `test:i18n`: 20 pass, 0 fail. `test:api`: 7 pass, 0 fail. `check:caps`: OK. `scan:i18n`: 0 chuỗi cứng.
- Build app macOS debug (`cargo tauri build --debug --bundles app`): ra `Recorder Live Translate.app`; bước ký bản cập nhật báo thiếu khoá riêng (`TAURI_SIGNING_PRIVATE_KEY`), không liên quan sửa đổi này.

## 7. Việc còn lại cho người khác

- Chủ chạy lại bản thử Windows cho X1 đến X6 (mục 5).
- Dev Lead duyệt hoặc bác các đề xuất ở mục 5.
- Dev Lead merge nhánh `fix/n5-hien-thi` vào main (em không merge).
