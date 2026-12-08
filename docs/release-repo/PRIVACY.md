> **BẢN NHÁP / DRAFT.** Văn bản này do nhóm phát triển soạn để mô tả đúng hành vi hiện tại của ứng dụng. Nó **chưa được chủ sản phẩm duyệt và chưa được luật sư rà soát**. Không công bố cho người dùng cho đến khi có người rà. / This text describes what the app does today. It has **not** been approved by the product owner or reviewed by a lawyer. Do not publish it as final until someone has.

# Chính sách quyền riêng tư của Sayboth / Sayboth Privacy Policy

Cập nhật lần cuối / Last updated: 2026-12-07 (bản nháp / draft)
Đơn vị phát hành / Publisher: Nome
Liên hệ / Contact: nguyenmanh.ktpm@gmail.com

---

## Tiếng Việt

### 1. Sayboth làm gì
Sayboth ghi âm thanh micro và âm thanh hệ thống trên máy của bạn để chép lời và dịch gần thời gian thực. Ứng dụng chạy trên máy bạn; không có máy chủ của chúng tôi nằm giữa âm thanh của bạn và nhà cung cấp chép lời.

### 2. Dữ liệu nào đi đâu

| Dữ liệu | Đi đâu | Khi nào |
| --- | --- | --- |
| Âm thanh micro và âm thanh hệ thống | Gửi tới **Soniox** (`stt-rt.soniox.com`) để chép lời và dịch | Chỉ khi bạn bấm Bắt đầu, sau khi bạn đã đọc và đồng ý thông báo xác nhận. Soniox là bên thứ ba, có điều khoản và chính sách riêng. Bạn cần khóa API Soniox của chính bạn |
| Bản ghi lời, bản dịch, phiên, thuật ngữ, lịch sử dịch nhanh, cài đặt | Lưu trong thư mục dữ liệu của ứng dụng **trên máy bạn** | Luôn luôn |
| Khóa API (Soniox, Gemini, OpenAI, DeepL...) | Lưu trong **Keychain của macOS** hoặc **Credential Manager của Windows**. Không ghi vào cơ sở dữ liệu hay nhật ký. Mỗi khóa chỉ được gửi tới nhà cung cấp mà nó thuộc về | Khi bạn lưu khóa |
| Nội dung bản ghi (và ảnh đính kèm nếu có) khi dùng **Hỏi AI** | Gửi tới nhà cung cấp AI **do bạn chọn**: Google Gemini, OpenAI, một máy chủ tương thích OpenAI (ví dụ LM Studio), Ollama chạy trên máy bạn (không rời khỏi máy), một công cụ dòng lệnh của gói thuê bao bạn đã đăng nhập, hoặc Javis nếu bạn kết nối | Chỉ sau khi bạn đồng ý lần đầu với từng nhà cung cấp. Chưa đồng ý thì không gửi gì |
| Văn bản dịch nhanh, văn bản bôi chọn, kết quả OCR | Gửi tới nhà cung cấp dịch đang bật (Soniox, hoặc DeepL nếu bạn thêm khóa DeepL) | Khi bạn dùng tính năng đó |
| Bản ghi lời xuất lên **Google Drive** | Google Drive của bạn. Ứng dụng chỉ truy cập được các tệp do chính nó tạo | Chỉ khi bạn kết nối Drive |
| Tài khoản Google (đăng nhập tùy chọn) | Đăng nhập Google để dùng gói dịch vụ của Sayboth; ứng dụng và máy chủ tài khoản nhận thông tin danh tính cơ bản (như địa chỉ email), trạng thái gói và danh sách máy. Mã phiên lưu trong Keychain hoặc Credential Manager. Dùng khóa API của chính bạn thì không cần đăng nhập | Chỉ khi bạn đăng nhập |
| Kiểm tra cập nhật | GitHub Releases của repo phát hành công khai | Khi bật tự động cập nhật hoặc bấm Kiểm tra ngay |

### 3. Những gì chúng tôi không làm
- Không có phân tích sử dụng, không có dịch vụ báo lỗi từ xa. Chi tiết sự cố chỉ ghi vào tệp `crash.log` trên máy bạn.
- Không bán dữ liệu của bạn.
- Nhật ký xuất cho bộ phận hỗ trợ không chứa âm thanh, bản ghi lời hay khóa API, và chỉ được tạo khi bạn bấm xuất.

### 4. Quyền của bạn và cách xóa dữ liệu
- Xóa một phiên trong ứng dụng sẽ xóa bản ghi lời của phiên đó khỏi máy.
- Gỡ ứng dụng và xóa thư mục dữ liệu sẽ xóa mọi thứ trên máy. Khóa API xóa trong Keychain hoặc Credential Manager.
- Dữ liệu đã gửi cho Soniox, nhà cung cấp AI, DeepL hay Google do các bên đó giữ theo chính sách của họ. Hãy xem chính sách của từng bên.
- Cần hỏi hay yêu cầu về dữ liệu: nguyenmanh.ktpm@gmail.com.

### 5. Người ghi âm chịu trách nhiệm thông báo
Khi bạn ghi một cuộc họp hay video có người khác, bạn cần tuân thủ luật về ghi âm và thông báo cho họ. Ứng dụng nhắc điều này trước khi ghi.

### 6. Thay đổi
Chúng tôi có thể cập nhật chính sách này. Bản mới sẽ đăng tại cùng địa chỉ.

---

## English

### 1. What Sayboth does
Sayboth captures your microphone and system audio on your own computer to transcribe and translate in near real time. The app runs on your machine; there is no server of ours between your audio and the transcription provider.

### 2. What data goes where

| Data | Where it goes | When |
| --- | --- | --- |
| Microphone and system audio | Streamed to **Soniox** (`stt-rt.soniox.com`) for transcription and translation | Only after you press Start and accept the consent message. Soniox is a third party with its own terms and policy. You need your own Soniox API key |
| Transcripts, translations, sessions, glossary, quick-translate history, settings | Stored in the app's data folder **on your computer** | Always |
| API keys (Soniox, Gemini, OpenAI, DeepL...) | Stored in the **macOS Keychain** or **Windows Credential Manager**. Not written to the database or logs. Each key is sent only to the provider it belongs to | When you save a key |
| Transcript content (and an attached image, if any) when you use **Ask AI** | Sent to the AI provider **you choose**: Google Gemini, OpenAI, an OpenAI-compatible server (for example LM Studio), Ollama running on your computer (it does not leave the machine), a command-line tool for a subscription you signed in to, or Javis if you connect it | Only after you agree, once per provider. Until then nothing is sent |
| Quick-translate text, selected text, OCR results | Sent to the translation provider that is turned on (Soniox, or DeepL if you add a DeepL key) | When you use that feature |
| Transcripts exported to **Google Drive** | Your own Google Drive. The app can only reach files it created | Only if you connect Drive |
| Google account (optional sign-in) | Sign in with Google to use Sayboth's service plan; the app and the account server receive basic identity information (such as your email address), plan status and device list. The session token is kept in the Keychain or Credential Manager. Using your own API keys needs no sign-in | Only if you sign in |
| Update checks | GitHub Releases of the public release repository | When automatic updates are on or you press Check now |

### 3. What we do not do
- No usage analytics and no remote crash reporting. Crash details are written only to a local `crash.log`.
- We do not sell your data.
- The log file you can export for support never contains audio, transcripts or API keys, and is only created when you choose to export it.

### 4. Your choices and deleting data
- Deleting a session in the app removes its transcript from your computer.
- Uninstalling the app and deleting its data folder removes everything locally. Delete API keys in the Keychain or Credential Manager.
- Data already sent to Soniox, an AI provider, DeepL or Google is held by them under their own policies. Please read each one.
- Questions or requests about data: nguyenmanh.ktpm@gmail.com.

### 5. Recording other people
When you record a meeting or video with other people, you are responsible for following recording laws and informing them. The app reminds you before recording.

### 6. Changes
We may update this policy. The new version will be published at the same address.
