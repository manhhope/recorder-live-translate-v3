# Bản dịch tiếng Việt: bảng đối chiếu en và vi để chủ đọc lại

Tệp này sinh tự động từ `src/locales/en.json` và `src/locales/vi.json` (khoá giống hệt nhau, 2091 khoá). Bản vi do AI dịch, **chưa ai người đọc lại**. Sửa trực tiếp ở `src/locales/vi.json`, không sửa ở đây. Biến `{...}` phải giữ nguyên (test `i18n.test.ts` kiểm).

| Khoá | English | Tiếng Việt |
|---|---|---|
| `ask.answered` | Answered by Gemini · estimated 1 turn | Gemini trả lời · ước tính 1 lượt |
| `ask.chat.max` | At most 20 chats per transcript | Tối đa 20 cuộc trò chuyện cho mỗi bản ghi lời |
| `ask.chat.new` | New conversation | Cuộc trò chuyện mới |
| `ask.chip.explain` | Explain | Giải thích |
| `ask.chip.summary` | Summarise | Tóm tắt |
| `ask.chip.todo` | Action items | Việc cần làm |
| `ask.copy` | Copy message | Sao chép tin nhắn |
| `ask.copied` | Copied | Đã sao chép |
| `ask.clear` | Clear chat history | Xóa lịch sử trò chuyện |
| `ask.consent.body` | The first time you use Gemini, the transcript content (and images, if attached) is sent to Gemini. Until you agree, not a single byte is sent. | Lần đầu dùng Gemini, nội dung bản ghi lời (và hình ảnh, nếu có đính kèm) sẽ được gửi tới Gemini. Khi chưa đồng ý, không có dữ liệu nào được gửi đi. |
| `ask.consent.local` | With Ollama running on this computer: "processed on your computer". | Khi Ollama chạy trên máy này: "xử lý ngay trên máy của bạn". |
| `ask.consent.ok` | Agree and send | Đồng ý và gửi |
| `ask.consent.title` | Gemini will receive the transcript content | Gemini sẽ nhận nội dung bản ghi lời |
| `ask.ctx.trim` | Only the most recent part of the transcript is used (the transcript exceeds the context limit). | Chỉ dùng phần mới nhất của bản ghi lời (bản ghi lời vượt quá giới hạn ngữ cảnh). |
| `ask.err.badkey` | Invalid key | Khóa không hợp lệ |
| `ask.err.keep` | Your question has been kept. | Câu hỏi của bạn đã được giữ lại. |
| `ask.err.unreach` | Cannot reach Gemini | Không kết nối được với Gemini |
| `ask.greet` | Hello! Ask me anything about this transcript. | Xin chào! Hãy hỏi bất kỳ điều gì về bản ghi lời này. |
| `ask.input` | Ask AI... | Hỏi AI... |
| `ask.list.title` | Chat list | Danh sách trò chuyện |
| `ask.model.nokey` | No key | Chưa có khóa |
| `ask.model.nomodel` | No model | Chưa có mô hình |
| `ask.model.nokey.hint` | “No key” item: click to go to the AI Assistant tab. | Mục “Chưa có khóa”: bấm để chuyển tới thẻ Trợ lý AI. |
| `ask.model.none` | Not chosen | Chưa chọn |
| `ask.model.ollama` | Ollama (your computer) | Ollama (máy của bạn) |
| `ask.model.pick` | Choose AI model | Chọn mô hình AI |
| `ask.model.title` | AI model (your key) | Mô hình AI (khóa của bạn) |
| `ask.nocfg.hint` | No AI model has a key and Javis is not connected. Nothing has been sent. | Chưa có mô hình AI nào có khóa và Javis chưa được kết nối. Chưa có gì được gửi đi. |
| `ask.nocfg.title` | Not configured | Chưa cấu hình |
| `ask.open.ai` | Open Settings: Translation and AI | Mở Cài đặt: Dịch và AI |
| `banner.mic.perm` | Microphone permission missing. The microphone has no signal (x mark), System audio still works. | Thiếu quyền micrô. Micrô không có tín hiệu (dấu x), âm thanh hệ thống vẫn hoạt động. |
| `cfg.arrow.aria` | translate to | dịch sang |
| `cfg.arrow.tip` | Translate to | Dịch sang |
| `cfg.audio.group` | Audio source | Nguồn âm thanh |
| `cfg.change.tip` |  Click to change. |  Bấm để thay đổi. |
| `cfg.dst.aria` | Target language: Portuguese (Portugal) | Ngôn ngữ đích: Tiếng Bồ Đào Nha (Bồ Đào Nha) |
| `cfg.dst.tip` | Target language: Portuguese (Portugal). | Ngôn ngữ đích: Tiếng Bồ Đào Nha (Bồ Đào Nha). |
| `cfg.group.aria` | Translation setup | Thiết lập dịch |
| `cfg.lang.group` | Languages | Ngôn ngữ |
| `cfg.lock.tip` |  Recording: stop the session to change. |  Đang ghi: hãy dừng phiên để thay đổi. |
| `cfg.mode.group` | Translation mode | Chế độ dịch |
| `cfg.mode.one` | One-way | Một chiều |
| `cfg.mode.one.aria` | One-way: translate into the target language | Một chiều: dịch sang ngôn ngữ đích |
| `cfg.mode.one.tip` | One-way: translates all speech into the target language. | Một chiều: dịch toàn bộ lời nói sang ngôn ngữ đích. |
| `cfg.mode.two` | Two-way | Hai chiều |
| `cfg.mode.two.aria` | Two-way, not enabled, waiting for owner approval CQ-v3-5 | Hai chiều, chưa bật, đang chờ chủ sở hữu duyệt CQ-v3-5 |
| `cfg.mode.two.tip` | Two-way: not enabled. Waiting for owner approval (CQ-v3-5, AC-44.6); the spec currently allows One-way only. | Hai chiều: chưa bật. Đang chờ chủ sở hữu duyệt (CQ-v3-5, AC-44.6); hiện đặc tả chỉ cho phép Một chiều. |
| `cfg.src.aria` | Source language: English | Ngôn ngữ nguồn: Tiếng Anh |
| `cfg.src.tip` | Source language: English. | Ngôn ngữ nguồn: Tiếng Anh. |
| `common.cancel` | Cancel | Hủy |
| `common.change` | Change | Đổi |
| `common.close` | Close | Đóng |
| `common.copy` | Copy | Sao chép |
| `common.default` | Default | Mặc định |
| `common.delete` | Delete | Xóa |
| `common.estimate` | (estimate) | (ước tính) |
| `common.export` | Export | Xuất |
| `common.later` | Later | Để sau |
| `common.optional` | Optional | Tùy chọn |
| `common.paste` | Paste | Dán |
| `common.refresh` | Refresh | Làm mới |
| `common.restore` | Restore defaults | Khôi phục mặc định |
| `common.elapsed` | ({n} ms) | ({n} ms) |
| `common.retry` | Try again | Thử lại |
| `common.send` | Send | Gửi |
| `common.translate` | Translate | Dịch |
| `day.fri` | Fri | T6 |
| `day.mon` | Mon | T2 |
| `day.sat` | Sat | T7 |
| `day.sun` | Sun | CN |
| `day.thu` | Thu | T5 |
| `day.tue` | Tue | T3 |
| `day.wed` | Wed | T4 |
| `dlg.rec.body` | You are recording “Weekly product team meeting”. Creating a new session will not discard this one. | Đang ghi “Họp nhóm sản phẩm hằng tuần”. Tạo phiên mới sẽ không bỏ phiên này. |
| `dlg.rec.keep` | Continue this session | Tiếp tục phiên này |
| `dlg.rec.stopnew` | Stop, save and create a new session | Dừng, lưu và tạo phiên mới |
| `dlg.rec.title` | Session in progress | Phiên đang diễn ra |
| `dlg.unsaved.body` | 4 lines are not yet written to the transcript. Choose what to do before creating a new session. | Có 4 dòng chưa được ghi vào bản ghi lời. Hãy chọn cách xử lý trước khi tạo phiên mới. |
| `dlg.unsaved.discard` | Discard this session and create a new one | Bỏ phiên này và tạo phiên mới |
| `dlg.unsaved.save` | Save and create a new session | Lưu và tạo phiên mới |
| `dlg.unsaved.title` | Session not fully saved | Phiên chưa được lưu đầy đủ |
| `inl.err.long` | Too long, use Quick Translate or select less | Quá dài, hãy dùng Dịch nhanh hoặc chọn ít hơn |
| `inl.err.none` | No text selected | Chưa chọn văn bản |
| `inl.err.paste` | Could not paste into this app, the translation was copied. | Không dán được vào ứng dụng này, bản dịch đã được sao chép. |
| `lang.all` | All languages (60) | Tất cả ngôn ngữ (60) |
| `lang.ar` | Arabic | Tiếng Ả Rập |
| `lang.auto` | Auto-detect | Tự nhận diện |
| `lang.de` | German | Tiếng Đức |
| `lang.en` | English | Tiếng Anh |
| `lang.es` | Spanish | Tiếng Tây Ban Nha |
| `lang.fr` | French | Tiếng Pháp |
| `lang.hi` | Hindi | Tiếng Hindi |
| `lang.id` | Indonesian | Tiếng Indonesia |
| `lang.ja` | Japanese | Tiếng Nhật |
| `lang.ko` | Korean | Tiếng Hàn |
| `lang.more` | ... scroll for more | ... cuộn để xem thêm |
| `lang.multi` | Multiple languages (3) | Nhiều ngôn ngữ (3) |
| `lang.popular` | Popular | Phổ biến |
| `lang.pt` | Portuguese (Portugal) | Tiếng Bồ Đào Nha (Bồ Đào Nha) |
| `lang.pt.short` | Portuguese | Tiếng Bồ Đào Nha |
| `lang.result` | 1 result for "japa" · filtered in 200 ms | 1 kết quả cho "nhat" · lọc trong 200 ms |
| `lang.search` | Search languages (type without accents: japa, kor) | Tìm ngôn ngữ (gõ không dấu: nhat, han) |
| `lang.search.q` | japa | nhat |
| `lang.th` | Thai | Tiếng Thái |
| `lang.vi` | Vietnamese | Tiếng Việt |
| `lang.zh` | Chinese | Tiếng Trung |
| `ln.listening` | Listening... | Đang nghe... |
| `ln.provisional` | Not yet translated | Chưa dịch |
| `nav.caption` | Floating subtitles | Phụ đề nổi |
| `nav.glossary` | Glossary | Thuật ngữ |
| `nav.record` | Record | Ghi |
| `nav.sessions` | Sessions | Phiên |
| `nav.settings` | Settings | Cài đặt |
| `nav.tools` | Tools | Công cụ |
| `page.name.A` | Option A - Quiet Native | Phương án A - Quiet Native |
| `page.title.suffix` |  · Sayboth version 3 |  · Sayboth phiên bản 3 |
| `qt.ago.now` | just now | vừa xong |
| `qt.ago.yesterday` | yesterday | hôm qua |
| `qt.count.long` | 5,001 / 5,000 | 5,001 / 5,000 |
| `qt.count.ok` | 61 / 5,000 | 61 / 5,000 |
| `qt.engine.time` | DeepL · 1.6 s | DeepL · 1,6 giây |
| `qt.err.deepl` | Invalid DeepL key | Khóa DeepL không hợp lệ |
| `qt.err.enter` | Enter key | Nhập khóa |
| `qt.err.keep` | The text you typed has been kept. | Văn bản đã nhập vẫn được giữ lại. |
| `qt.err.long` | Too long, 5,000 characters at most. Nothing has been sent. | Quá dài, tối đa 5.000 ký tự. Chưa có gì được gửi đi. |
| `qt.err.quota` | Gemini quota exhausted | Đã hết hạn mức Gemini |
| `qt.history` | Recent history (50 items, 30 days) | Lịch sử gần đây (50 mục, 30 ngày) |
| `qt.history.clear` | Clear history | Xóa lịch sử |
| `qt.retranslate` | Translate again | Dịch lại |
| `qt.time` | 1.2 s | 1,2 giây |
| `rec.empty.hint` | Choose the languages and the audio source in the bar above, then click Start. | Chọn ngôn ngữ và nguồn âm thanh ở thanh phía trên, rồi bấm Bắt đầu. |
| `rec.empty.title` | Click Start to translate | Bấm Bắt đầu để dịch |
| `rec.jump.latest` | Jump to latest | Về mới nhất |
| `rec.view.both` | Source + Translation | Nguồn + Bản dịch |
| `rec.view.dst` | Translation only | Chỉ bản dịch |
| `rec.view.group` | Transcript view | Cách xem bản ghi lời |
| `rec.view.src` | Source only | Chỉ bản gốc |
| `sel.addterm` | Add to glossary | Thêm vào thuật ngữ |
| `sel.askthis` | Ask AI about this passage | Hỏi AI về đoạn này |
| `ses.saved` | Saved | Đã lưu |
| `ses.saveerr` | Save failed, retry | Lưu thất bại, thử lại |
| `ses.saving` | Saving 4 lines | Đang lưu 4 dòng |
| `ses.search` | Search sessions... | Tìm phiên... |
| `set.about.author` | Author | Tác giả |
| `set.about.version` | Version | Phiên bản |
| `set.about.whatsnew` | What is new | Có gì mới |
| `set.account` | Account | Tài khoản |
| `set.ai.chars` | Maximum transcript characters per turn | Số ký tự bản ghi lời tối đa mỗi lượt |
| `set.ai.chars.range` | 2,000 to 200,000 | 2.000 đến 200.000 |
| `set.ai.ctx` | Context limits | Giới hạn ngữ cảnh |
| `set.ai.default` | Default model | Mô hình mặc định |
| `set.ai.default.hint` | Default model for new chats | Mô hình mặc định cho cuộc trò chuyện mới |
| `set.ai.default.note` | Changing the default does not change existing chats | Đổi mặc định không ảnh hưởng các cuộc trò chuyện hiện có |
| `set.ai.shared` | Shared with the Translation tab | Dùng chung với thẻ Dịch |
| `set.ai.turns` | Previous turns sent along | Số lượt trước đó gửi kèm |
| `set.ai.turns.range` | 0 to 20 | 0 đến 20 |
| `set.compat.key` | API key (optional) | Khóa API (tùy chọn) |
| `set.compat.key.none` | Leave empty for a local server | Để trống nếu dùng máy chủ cục bộ |
| `set.compat.models.count` | {count} models found | Tìm thấy {count} mô hình |
| `set.compat.models.load` | Load models | Tải mô hình |
| `set.compat.models.manual` | The model list is not available. Type the model name yourself. | Không có danh sách mô hình. Hãy tự nhập tên mô hình. |
| `set.compat.need` | The server (for example LM Studio) must be running and reachable. Used only for Ask AI, never for speech recognition or translation. | Máy chủ (ví dụ LM Studio) phải đang chạy và truy cập được. Chỉ dùng cho Hỏi AI, không dùng cho nhận dạng giọng nói hay dịch. |
| `set.compat.model.required` | Enter a model name. | Nhập tên mô hình. |
| `set.compat.model.hint` | Pick a model from the list or type its name | Chọn mô hình trong danh sách hoặc nhập tên |
| `set.compat.privacy` | An address outside this computer receives the transcript. You are asked to agree first. | Một địa chỉ bên ngoài máy này sẽ nhận bản ghi lời. Sẽ có bước xin đồng ý trước. |
| `set.compat.title` | OpenAI-compatible endpoint (for example LM Studio) | Điểm cuối tương thích OpenAI (ví dụ LM Studio) |
| `set.compat.url` | Base URL | URL gốc |
| `set.compat.url.bad` | Enter a valid http:// or https:// address, without a user name, password or query. | Nhập địa chỉ http:// hoặc https:// hợp lệ, không kèm tên người dùng, mật khẩu hay chuỗi truy vấn. |
| `set.compat.url.hint` | Include /v1, for example http://localhost:1234/v1 | Kèm /v1, ví dụ http://localhost:1234/v1 |
| `set.apikey` | API key | Khóa API |
| `set.cap.day` | Daily ceiling | Trần theo ngày |
| `set.cap.hour` | Ceiling per meeting hour | Trần theo giờ họp |
| `set.cap.same` | Same value as in Settings | Giống giá trị trong Cài đặt |
| `set.cap.title` | Cost ceiling (warning only, never blocks) | Trần chi phí (chỉ cảnh báo, không chặn) |
| `set.connected` | Connected | Đã kết nối |
| `set.csv` | Export CSV | Xuất CSV |
| `set.display` | Display | Hiển thị |
| `set.display.both` | Bilingual | Song ngữ |
| `set.display.dst` | Translation only | Chỉ bản dịch |
| `set.display.mode` | Display mode | Chế độ hiển thị |
| `set.display.src` | Original only | Chỉ bản gốc |
| `set.engine.live` | Live meetings are still translated by Soniox, not changed here. | Cuộc họp trực tiếp vẫn do Soniox dịch, không thay đổi ở đây. |
| `set.engine.ocr` | Image translation (OCR) | Dịch hình ảnh (OCR) |
| `set.engine.ocr.hint` | Translate text in a screen-area capture | Dịch văn bản trong vùng chụp màn hình |
| `set.engine.sel` | Text selected in another app | Văn bản đã chọn trong ứng dụng khác |
| `set.engine.text` | Typed or pasted text | Văn bản gõ hoặc dán |
| `set.engine.title` | Translation engine per feature | Công cụ dịch theo từng tính năng |
| `set.est` | Estimate | Ước tính |
| `set.gem` | Gemini (translate + Ask AI) | Gemini (dịch + Hỏi AI) |
| `set.google.signin` | Sign in with Google | Đăng nhập bằng Google |
| `set.javis.test` | Test connection | Kiểm tra kết nối |
| `set.javis.title` | Live sync to Javis | Đồng bộ trực tiếp với Javis |
| `set.key.gemini.missing` | Gemini key missing | Thiếu khóa Gemini |
| `set.key.none` | No key entered | Chưa nhập khóa |
| `set.limit.2000` | 2,000 | 2.000 |
| `set.limit.60000` | 60,000 | 60.000 |
| `set.model.name` | Model name | Tên mô hình |
| `set.ollama.local` | Ollama (local) | Ollama (cục bộ) |
| `set.ollama.need` | Ollama must be running on this computer | Ollama phải đang chạy trên máy này |
| `set.ollama0` | Ollama $0 (no column drawn) | Ollama $0 (không vẽ cột) |
| `set.price.date` | estimate · prices updated 2026-11-01 | ước tính · giá cập nhật 01-11-2026 |
| `set.provider` | Provider | Nhà cung cấp |
| `set.rec.meeting` | Record the meeting | Ghi cuộc họp |
| `set.recvocab` | Recording and vocabulary | Ghi âm và từ vựng |
| `set.reset.nokey` | Does not delete keys. | Không xóa khóa. |
| `set.reset.tab` | Reset this tab to defaults | Đặt lại thẻ này về mặc định |
| `set.sc.conflict` | The key ⌘⇧T is already used by another app. Choose a different combination. | Phím ⌘⇧T đã được ứng dụng khác dùng. Hãy chọn tổ hợp khác. |
| `set.sc.title` | Global shortcuts | Phím tắt toàn cục |
| `set.seltoolbar` | Toolbar when text is selected | Thanh công cụ khi chọn văn bản |
| `set.seltoolbar.addapp` | Add app | Thêm ứng dụng |
| `set.seltoolbar.excl` | Do not watch these apps | Không theo dõi các ứng dụng này |
| `set.seltoolbar.hint` | Off by default; needs the Accessibility permission | Mặc định tắt; cần quyền Trợ năng |
| `set.seltoolbar.noperm` | Accessibility permission missing, cannot be turned on. | Thiếu quyền Trợ năng, chưa thể bật. |
| `set.seltoolbar.off` | Off by default (uses battery, needs the Accessibility permission) | Mặc định tắt (tốn pin, cần quyền Trợ năng) |
| `set.signedout` | Not signed in | Chưa đăng nhập |
| `set.soniox.key` | Soniox key | Khóa Soniox |
| `set.soniox.ok` | Connected | Đã kết nối |
| `set.soniox.store` | Stored in the operating system key store | Lưu trong kho khóa của hệ điều hành |
| `set.soniox.title` | Soniox connection | Kết nối Soniox |
| `set.split` | Paragraph breaks | Ngắt đoạn |
| `set.split.10s` | 10 seconds | 10 giây |
| `set.split.pause` | Pause that ends a paragraph | Khoảng ngừng để kết thúc đoạn |
| `set.split.words` | Maximum words per paragraph | Số từ tối đa mỗi đoạn |
| `set.subsize` | Subtitle font size | Cỡ chữ phụ đề |
| `set.sync` | Sync transcripts | Đồng bộ bản ghi lời |
| `set.sync.need` | Sign in with Google first | Hãy đăng nhập Google trước |
| `set.tab.about` | About | Giới thiệu |
| `set.tab.advanced` | Advanced | Nâng cao |
| `set.tab.basic` | Basics | Cơ bản |
| `set.tab.display` | Display and recording | Hiển thị và ghi |
| `set.tab.javis` | Javis | Javis |
| `set.tab.more` | More | Thêm |
| `set.tab.shortcuts` | Shortcuts | Phím tắt |
| `set.tab.usage` | Usage | Mức dùng |
| `set.test` | Test connection | Kiểm tra kết nối |
| `set.total` | Estimated total this week | Tổng ước tính tuần này |
| `set.usage.audio` | {h} h {m} min | {h} giờ {m} phút |
| `set.usage.clear` | Delete usage data | Xóa dữ liệu mức dùng |
| `set.usage.cost` | · Estimated cost this week: | · Chi phí ước tính tuần này: |
| `set.usage.has` | Data for this week | Dữ liệu tuần này |
| `set.usage.none` | No data this week | Tuần này chưa có dữ liệu |
| `set.usage.week` | This week, Monday to Sunday | Tuần này, từ thứ Hai đến Chủ nhật |
| `set.used` | Used | Đã dùng |
| `set.vocab` | Custom vocabulary | Từ vựng tùy chỉnh |
| `set.vocab.open` | Open list | Mở danh sách |
| `set.week.0` | This week | Tuần này |
| `set.week.1` | Last week | Tuần trước |
| `set.week.2` | 2 weeks ago | 2 tuần trước |
| `set.week.3` | 3 weeks ago | 3 tuần trước |
| `snip.ask.ph` | Ask about this image... | Hỏi về hình ảnh này... |
| `snip.attach` | Attach | Đính kèm |
| `snip.attached` | Attached | Đã đính kèm |
| `snip.btn.title` | Capture area | Chụp vùng màn hình |
| `snip.chip.hint` | This image will be sent to Javis when you click Send (you are asked for consent the first time). | Hình ảnh này sẽ được gửi tới Javis khi bấm Gửi (lần đầu sẽ có bước xin đồng ý). |
| `snip.chip.remove` | Remove image | Gỡ hình ảnh |
| `snip.del.body` | The image will be removed from the transcript, the minutes and the disk. This cannot be undone. | Hình ảnh sẽ bị xóa khỏi bản ghi lời, biên bản và ổ đĩa. Không thể hoàn tác. |
| `snip.del.keep` | Keep | Giữ lại |
| `snip.del.ok` | Delete image | Xóa hình ảnh |
| `snip.del.title` | Delete this image? | Xóa hình ảnh này? |
| `snip.err.blocked` | This content is blocked from capture. No image was saved. | Nội dung này bị chặn chụp. Chưa có hình ảnh nào được lưu. |
| `snip.err.notext` | No text found in this area | Không tìm thấy văn bản trong vùng này |
| `snip.err.perm` | Screen Recording permission missing. | Thiếu quyền Ghi màn hình. |
| `snip.err.small` | The captured area is too small. Select an area of at least 50 × 50 px. Nothing was saved. | Vùng chụp quá nhỏ. Hãy chọn vùng tối thiểu 50 × 50 px. Chưa có gì được lưu. |
| `snip.hint` | Drag to select an area · Esc to cancel | Kéo để chọn vùng · Esc để hủy |
| `snip.max.body` | Delete some images to capture more. Images not yet attached are counted too. | Hãy xóa bớt hình ảnh để chụp thêm. Hình ảnh chưa đính kèm cũng được tính. |
| `snip.max.title` | This session already has 200 images | Phiên này đã có 200 hình ảnh |
| `snip.max.view` | View the session images | Xem hình ảnh của phiên |
| `snip.noaction` | No action chosen. Stopping the session will attach it automatically. | Chưa chọn thao tác. Khi dừng phiên, hình ảnh sẽ được đính kèm tự động. |
| `snip.nojavis` | Javis not connected. Open Settings, Javis tab. | Javis chưa được kết nối. Mở Cài đặt, thẻ Javis. |
| `snip.ocr.dst` | Translation | Bản dịch |
| `snip.ocr.text` | Recognised text (editable) | Văn bản nhận dạng (có thể sửa) |
| `snip.perm.body` | Capture area uses the same Screen Recording and system audio permission. The app only saves an image when you capture on purpose. | Chụp vùng màn hình dùng chung quyền Ghi màn hình và âm thanh hệ thống. Ứng dụng chỉ lưu hình ảnh khi bạn chủ động chụp. |
| `snip.perm.open` | Open System Settings | Mở Cài đặt hệ thống |
| `snip.perm.title` | Screen Recording permission needed | Cần quyền Ghi màn hình |
| `snip.s03.title` | Transcript: Weekly product team meeting | Bản ghi lời: Họp nhóm sản phẩm hằng tuần |
| `snip.save` | Save image | Lưu hình ảnh |
| `snip.sendai` | Send to AI | Gửi cho AI |
| `snip.sent` | Sent to AI | Đã gửi cho AI |
| `snip.takenat` | Captured at | Chụp lúc |
| `snip.takenat.t` | Captured at 00:12:31 | Chụp lúc 00:12:31 |
| `src.bars.0` | 0/4 bars | 0/4 vạch |
| `src.bars.2` | 2/4 bars | 2/4 vạch |
| `src.bars.4` | 4/4 bars and a ! mark | 4/4 vạch và dấu ! |
| `src.bars.none` | dashed bars and an x mark | vạch nét đứt và dấu x |
| `src.name.mic` | Microphone | Micrô |
| `src.name.sys` | System | Hệ thống |
| `src.short.clip` | Too loud | Quá to |
| `src.short.none` | No signal | Không tín hiệu |
| `src.short.talk` | Sound detected | Có âm thanh |
| `src.state.clip` | Too loud, the sound is distorted, lower the source volume | Quá to, âm thanh bị méo, hãy giảm âm lượng nguồn |
| `src.state.idle` | Not recording | Không ghi |
| `src.state.none` | No signal (missing permission or device unplugged) | Không có tín hiệu (thiếu quyền hoặc thiết bị bị rút ra) |
| `src.state.quiet` | Silent | Im lặng |
| `src.state.talk` | Sound detected, normal level | Có âm thanh, mức bình thường |
| `src.tip.on` | , on. | , đang bật. |
| `src.tip.toggle` | . Click to turn this source on or off. | . Bấm để bật hoặc tắt nguồn này. |
| `status.act.guide` | Open guide | Mở hướng dẫn |
| `status.badkey` | Invalid key | Khóa không hợp lệ |
| `status.rejected` | Soniox rejected the request | Soniox đã từ chối yêu cầu |
| `status.audiodevice` | Audio device error | Lỗi thiết bị âm thanh |
| `status.connecting` | Connecting | Đang kết nối |
| `status.listening` | Listening | Đang nghe |
| `status.offline` | Offline | Ngoại tuyến |
| `status.paused` | Paused | Tạm dừng |
| `status.perm` | Missing permission | Thiếu quyền |
| `status.quota` | Quota exhausted | Hết hạn mức |
| `status.ready` | Ready | Sẵn sàng |
| `status.silent` | Listening, no sound | Đang nghe, không có âm thanh |
| `status.stopped` | Stopped | Đã dừng |
| `status.x.checksrc` | check the audio source | kiểm tra nguồn âm thanh |
| `status.x.provisional` | the sentence being spoken keeps the label “Not yet translated” | câu đang được nói giữ nhãn “Chưa dịch” |
| `term.add` | Add term | Thêm thuật ngữ |
| `term.search` | Search terms... | Tìm thuật ngữ... |
| `theme.dark` | Dark mode | Giao diện tối |
| `theme.dark.hint` | Dark (click to switch to Light) | Tối (bấm để chuyển sang Sáng) |
| `theme.label` | Mode: | Giao diện: |
| `theme.light` | Light mode | Giao diện sáng |
| `theme.light.hint` | Light (click to switch to Dark) | Sáng (bấm để chuyển sang Tối) |
| `tool.badge.rec` | Recording | Đang ghi |
| `tool.new` | New session | Phiên mới |
| `tool.start` | Start | Bắt đầu |
| `tool.stop` | Stop | Dừng |
| `ui.lang.btn` | Interface language: {name} | Ngôn ngữ giao diện: {name} |
| `ui.lang.list` | Interface language | Ngôn ngữ giao diện |
| `viewer.close` | Close (Esc) | Đóng (Esc) |
| `viewer.esc` | Esc to close | Esc để đóng |
| `viewer.note` | Note (optional) | Ghi chú (tùy chọn) |
| `viewer.note.ph` | Type a note, never sent to AI automatically | Nhập ghi chú, không bao giờ tự động gửi cho AI |
| `viewer.zoomin` | Zoom in | Phóng to |
| `viewer.zoomout` | Zoom out | Thu nhỏ |
| `set.tab.ai` | AI Assistant | Trợ lý AI |
| `set.tab.usagelogs` | Usage Logs (Soniox) | Nhật ký mức dùng (Soniox) |
| `set.usage.none.hint` | Does not show $0 as if it had been measured. | Không hiển thị $0 như thể đã đo được. |
| `set.key.show` | Show or hide the key | Hiện hoặc ẩn khóa |
| `set.week.pick` | Week | Tuần |
| `ses.empty` | No sessions yet. Click New session to start. | Chưa có phiên nào. Bấm Phiên mới để bắt đầu. |
| `shell.deeplink.unsupported` | Link not supported | Liên kết không được hỗ trợ |
| `shell.power.err` | Could not keep the Mac awake while recording. | Không thể giữ máy Mac luôn thức khi đang ghi. |
| `shell.quit.body` | A recording is in progress. If you quit now, the recording stops and the transcript so far is saved. | Đang có phiên ghi. Nếu thoát bây giờ, phiên ghi sẽ dừng và bản ghi lời đến lúc này được lưu lại. |
| `shell.quit.cancel` | Keep recording | Tiếp tục ghi |
| `shell.quit.confirm` | Stop and quit | Dừng và thoát |
| `shell.quit.title` | Quit while recording? | Thoát khi đang ghi? |
| `shell.shortcut.err.conflict.app` | That shortcut is already used by another action in this app. | Phím tắt này đã được dùng cho thao tác khác trong ứng dụng. |
| `shell.shortcut.err.invalid` | That shortcut is not valid. Use at least one modifier key and one other key. | Phím tắt không hợp lệ. Cần ít nhất một phím bổ trợ và một phím khác. |
| `shell.shortcut.err.unavailable` | That shortcut is taken by the system or another app, so it was not saved. | Phím tắt này đang được hệ thống hoặc ứng dụng khác chiếm, nên chưa được lưu. |
| `shell.shortcut.err.unknown` | Unknown shortcut action. | Thao tác phím tắt không xác định. |
| `shell.shortcut.err.modifiers` | Letters and digits need at least two modifier keys (for example Ctrl+Alt+K). | Chữ cái và chữ số cần ít nhất hai phím bổ trợ (ví dụ Ctrl+Alt+K). |
| `shell.tray.askai` | Ask AI | Hỏi AI |
| `shell.tray.idle` | Not recording | Không ghi |
| `shell.tray.open` | Open Sayboth | Mở Sayboth |
| `shell.tray.quit` | Quit | Thoát |
| `shell.tray.recording` | Recording in progress | Đang ghi âm |
| `shell.tray.stop` | Stop recording | Dừng ghi |
| `cap.cancel` | Cancel | Hủy |
| `cap.err.allblack` | The screenshot is completely black, so it was not saved. Check the screen recording permission. | Ảnh chụp màn hình hoàn toàn đen nên chưa được lưu. Hãy kiểm tra quyền ghi màn hình. |
| `cap.err.empty` | No area was selected. | Chưa chọn vùng nào. |
| `cap.err.limitreached` | This session already has 200 screenshots. | Phiên này đã có 200 ảnh chụp màn hình. |
| `cap.err.nomonitor` | No display was found. | Không tìm thấy màn hình. |
| `cap.err.nopermission` | Screen recording permission is missing. Allow it in System Settings, then try again. | Thiếu quyền ghi màn hình. Hãy cho phép trong Cài đặt hệ thống rồi thử lại. |
| `cap.err.toosmall` | The area is too small. It must be at least 50 x 50 pixels. | Vùng chọn quá nhỏ. Cần tối thiểu 50 x 50 pixel. |
| `cap.err.unknown` | The screenshot could not be saved. | Không thể lưu ảnh chụp màn hình. |
| `cap.hint` | Drag to select an area. Press Esc to cancel. | Kéo để chọn vùng. Nhấn Esc để hủy. |
| `cap.saved` | Screenshot saved to the transcript. | Đã lưu ảnh chụp màn hình vào bản ghi lời. |
| `sub.close` | Close subtitles | Đóng phụ đề |
| `sub.color.err.contrast` | Contrast {ratio}:1 is too low. The minimum is 4.5:1 on the dark background. | Độ tương phản {ratio}:1 quá thấp. Tối thiểu là 4.5:1 trên nền tối. |
| `sub.color.err.invalid` | Use the format #RRGGBB, for example #FFD54F. | Dùng định dạng #RRGGBB, ví dụ #FFD54F. |
| `sub.color.reset` | Reset colours | Đặt lại màu |
| `sub.color.source` | Original text colour | Màu chữ nguyên bản |
| `sub.color.translation` | Translation text colour | Màu chữ bản dịch |
| `sub.font.decrease` | Smaller text | Chữ nhỏ hơn |
| `sub.font.increase` | Larger text | Chữ lớn hơn |
| `sub.hideshare` | Hide from screen sharing | Ẩn khi chia sẻ màn hình |
| `sub.hideshare.note` | Best effort. Some sharing apps can still capture the window. | Chỉ ở mức cố gắng. Một số ứng dụng chia sẻ vẫn có thể ghi lại cửa sổ này. |
| `sub.more` | More options | Tùy chọn khác |
| `sub.mode.bilingual` | Both languages | Cả hai ngôn ngữ |
| `sub.mode.label` | Display mode | Chế độ hiển thị |
| `sub.mode.source` | Original only | Chỉ nguyên bản |
| `sub.mode.translation` | Translation only | Chỉ bản dịch |
| `sub.opacity` | Background transparency | Độ trong suốt của nền |
| `sub.resetposition` | Reset position | Đặt lại vị trí |
| `sub.settings` | Subtitle settings | Cài đặt phụ đề |
| `sub.title` | Subtitles | Phụ đề |
| `sub.waiting` | Waiting for speech... | Đang chờ giọng nói... |
| `ai.chips` | Quick questions | Câu hỏi nhanh |
| `ai.consent.body` | The first time you use {provider}, the transcript content is sent to {provider}. Until you agree, not a single byte is sent. | Lần đầu dùng {provider}, nội dung bản ghi lời sẽ được gửi đến {provider}. Khi chưa đồng ý, sẽ không có dữ liệu nào được gửi đi. |
| `ai.consent.title` | {provider} will receive the transcript content | {provider} sẽ nhận nội dung bản ghi lời |
| `ai.err.badresp` | The AI service returned an unreadable answer. | Dịch vụ AI trả về câu trả lời không đọc được. |
| `ai.err.cancelled` | Stopped. | Đã dừng. |
| `ai.err.consent` | Agree to send the transcript first. | Hãy đồng ý gửi bản ghi lời trước. |
| `ai.err.generic` | Something went wrong. Please try again. | Đã xảy ra lỗi. Vui lòng thử lại. |
| `ai.err.input` | This message cannot be sent (empty, too long, or the chat limit was reached). | Không thể gửi tin nhắn này (trống, quá dài hoặc đã đạt giới hạn cuộc trò chuyện). |
| `ai.err.nokey` | No API key for this model. | Chưa có khóa API cho mô hình này. |
| `ai.err.notconfigured` | No AI model is chosen. | Chưa chọn mô hình AI. |
| `ai.err.rate` | Too many requests. Wait a moment and try again. | Quá nhiều yêu cầu. Hãy đợi một lát rồi thử lại. |
| `ai.err.store` | The chat could not be saved on this computer. | Không thể lưu cuộc trò chuyện trên máy này. |
| `ai.err.unauthorized` | The key was rejected. Check the API key. | Khóa bị từ chối. Hãy kiểm tra khóa API. |
| `ai.err.unreachable` | Cannot reach the AI service. | Không kết nối được dịch vụ AI. |
| `ai.err.unreachable.compat` | Cannot reach this endpoint. Check the address and that the server (for example LM Studio) is running. | Không kết nối được điểm cuối này. Hãy kiểm tra địa chỉ và xem máy chủ (ví dụ LM Studio) có đang chạy không. |
| `ai.key.remove` | Remove key | Xóa khóa |
| `ai.key.save` | Save key | Lưu khóa |
| `ai.key.saved` | Key saved | Đã lưu khóa |
| `ai.no.session` | Open a transcript first, then ask AI. | Hãy mở một bản ghi lời trước, rồi mới hỏi AI. |
| `ai.provider.gemini` | Google Gemini | Google Gemini |
| `ai.provider.compat` | OpenAI-compatible endpoint | Điểm cuối tương thích OpenAI |
| `ai.provider.ollama` | Ollama (your computer) | Ollama (máy của bạn) |
| `ai.provider.openai` | OpenAI | OpenAI |
| `ai.settings.save` | Save | Lưu |
| `ai.settings.saved` | Saved | Đã lưu |
| `ai.stop` | Stop | Dừng |
| `ai.test.ok` | Connection works | Kết nối hoạt động |
| `ai.test.running` | Testing... | Đang kiểm tra... |
| `ai.thinking` | Thinking | Đang suy nghĩ |
| `sub.font.decrease.short` | A- | A- |
| `sub.font.increase.short` | A+ | A+ |
| `sub.close.short` | × | × |
| `sub.font.unit` |  px |  px |
| `quick.copied` | Copied | Đã sao chép |
| `quick.counter` | {n} / {max} | {n} / {max} |
| `quick.err.cancelled` | Stopped. | Đã dừng. |
| `quick.err.empty` | Type some text first. | Hãy nhập văn bản trước. |
| `quick.err.network` | No connection. Your text is kept. | Không có kết nối. Văn bản của bạn vẫn được giữ lại. |
| `quick.err.notverified` | Translation is not available yet in this version. Your text is kept. | Phiên bản này chưa hỗ trợ dịch. Văn bản của bạn vẫn được giữ lại. |
| `quick.err.provider` | The translation service returned an error. Your text is kept. | Dịch vụ dịch trả về lỗi. Văn bản của bạn vẫn được giữ lại. |
| `quick.err.quota` | The translation quota is used up. | Đã dùng hết hạn mức dịch. |
| `quick.err.timeout` | The translation took too long. Try again. | Bản dịch mất quá nhiều thời gian. Hãy thử lại. |
| `quick.err.toolong` | Too long: the limit is 5,000 characters. | Quá dài: giới hạn là 5.000 ký tự. |
| `quick.err.unauthorized` | No translation key is set yet. | Chưa thiết lập khóa dịch. |
| `quick.esc.hint` | Cmd+Enter translates · Esc closes | Cmd+Enter để dịch · Esc để đóng |
| `quick.history` | History | Lịch sử |
| `quick.history.clear` | Clear history | Xóa lịch sử |
| `quick.history.empty` | No translations yet. | Chưa có bản dịch nào. |
| `quick.inline.copied` | Could not paste. The translation was copied to the clipboard. | Không dán được. Bản dịch đã được sao chép vào bộ nhớ tạm. |
| `quick.inline.done` | Translated. | Đã dịch. |
| `quick.inline.err.accessibility` | Allow Javis in System Settings > Privacy & Security > Accessibility to translate selected text. | Hãy cho phép Javis trong Cài đặt hệ thống > Quyền riêng tư & Bảo mật > Trợ năng để dịch văn bản đã chọn. |
| `quick.inline.err.clipboard` | Could not use the clipboard. | Không dùng được bộ nhớ tạm. |
| `quick.inline.err.clipboardlarge` | The clipboard is too large to use safely. Use Quick Translate instead. | Bộ nhớ tạm quá lớn để dùng an toàn. Hãy dùng Dịch nhanh. |
| `quick.inline.err.noselection` | No text is selected. | Chưa chọn văn bản nào. |
| `quick.inline.err.secure` | Password fields are never read. | Ô mật khẩu không bao giờ được đọc. |
| `quick.inline.err.toolong` | The selection is longer than 5,000 characters. | Văn bản đã chọn dài hơn 5.000 ký tự. |
| `quick.inline.working` | Translating the selection... | Đang dịch phần đã chọn... |
| `quick.input.ph` | Type or paste text to translate | Nhập hoặc dán văn bản cần dịch |
| `quick.ocr.edit` | Edit the text, then translate again | Sửa văn bản rồi dịch lại |
| `quick.ocr.notext` | No text found in this area. | Không tìm thấy văn bản trong vùng này. |
| `quick.ocr.retranslate` | Translate again | Dịch lại |
| `quick.ocr.title` | Text found in the image | Văn bản tìm thấy trong ảnh |
| `quick.options` | Options | Tùy chọn |
| `quick.source` | From | Từ |
| `quick.target` | To | Sang |
| `quick.title` | Quick Translate | Dịch nhanh |
| `quick.toolbar.aria` | Selection toolbar | Thanh công cụ chọn văn bản |
| `quick.toolbar.excluded` | Apps to ignore (one bundle id per line) | Ứng dụng bỏ qua (mỗi dòng một bundle id) |
| `quick.toolbar.needs.ax` | Allow Javis in System Settings > Privacy & Security > Accessibility, then turn this on again. | Hãy cho phép Javis trong Cài đặt hệ thống > Quyền riêng tư & Bảo mật > Trợ năng, rồi bật lại tùy chọn này. |
| `quick.toolbar.setting` | Show a Translate button when I select text in other apps | Hiện nút Dịch khi chọn văn bản trong ứng dụng khác |
| `quick.toolbar.translate` | Translate | Dịch |
| `quick.working` | Translating... | Đang dịch... |
| `common.loading` | Loading... | Đang tải... |
| `err.generic` | Something went wrong. Try again. | Đã xảy ra lỗi. Hãy thử lại. |
| `err.keymissing` | Enter your Soniox key first. | Hãy nhập khóa Soniox trước. |
| `err.consentrequired` | Accept the recording notice first. | Hãy chấp nhận thông báo ghi âm trước. |
| `err.alreadyrecording` | A session is already recording. | Đang có một phiên ghi. |
| `err.notrecording` | No session is recording. | Không có phiên nào đang ghi. |
| `err.invalidstate` | Wait a moment and try again. | Hãy đợi một lát rồi thử lại. |
| `err.auth` | Soniox rejected the key. Check it in Settings. | Soniox từ chối khóa. Hãy kiểm tra trong Cài đặt. |
| `err.logsopenfailed` | The log folder could not be opened. Open it manually from the path in the README. | Không mở được thư mục nhật ký. Hãy mở thủ công theo đường dẫn trong README. |
| `err.logsunavailable` | The log folder is not ready yet. Restart the app. | Thư mục nhật ký chưa sẵn sàng. Hãy khởi động lại ứng dụng. |
| `set.diag.title` | Diagnostic log | Nhật ký chẩn đoán |
| `set.diag.label` | Diagnostic log folder | Thư mục nhật ký chẩn đoán |
| `set.diag.hint` | Startup marks, slow commands, UI freeze dumps and microphone or system audio errors. No transcripts or keys. Send diag.log if the app hangs. | Gồm mốc khởi động, lệnh chạy chậm, bản ghi khi giao diện bị treo và lỗi micrô hoặc âm thanh hệ thống. Không chứa bản ghi lời hay khóa. Hãy gửi diag.log nếu ứng dụng bị treo. |
| `set.diag.open` | Open log folder | Mở thư mục nhật ký |
| `set.diag.rt.label` | Test realtime connection | Kiểm tra kết nối thời gian thực |
| `set.diag.rt.hint` | Opens only the Soniox WebSocket, with no recording. Shows the technical reason when it fails (DNS, TLS certificate, handshake). The key is never shown. | Chỉ mở WebSocket của Soniox, không ghi âm. Hiển thị lý do kỹ thuật khi thất bại (DNS, chứng chỉ TLS, bắt tay). Khóa không bao giờ được hiển thị. |
| `set.diag.rt.ms` | ({ms} ms) | ({ms} ms) |
| `set.diag.rt.run` | Test realtime | Kiểm tra thời gian thực |
| `err.rejected` | Soniox rejected the request (not a key problem). See 'Diagnostic log' in Settings for details. | Soniox từ chối yêu cầu (không phải lỗi khóa). Xem “Nhật ký chẩn đoán” trong Cài đặt để biết chi tiết. |
| `err.audiodevice` | Could not open the audio device. Close other apps using it and try again. | Không mở được thiết bị âm thanh. Hãy đóng các ứng dụng khác đang dùng nó rồi thử lại. |
| `err.quota` | The Soniox quota is exhausted. | Đã hết hạn mức Soniox. |
| `err.network` | No connection to Soniox. | Không kết nối được với Soniox. |
| `err.sessionstuck` | An earlier session was left open after the app closed unexpectedly. Restart the app to close it automatically, then start again. Your earlier transcript is kept. | Một phiên trước đó vẫn còn mở do ứng dụng đóng đột ngột. Hãy khởi động lại ứng dụng để tự động đóng phiên này, rồi bắt đầu lại. Bản ghi lời trước đó vẫn được giữ. |
| `err.storage` | Could not save the new session to the local database. | Không thể lưu phiên mới vào cơ sở dữ liệu trên máy. |
| `err.internal` | Internal error while starting the session. | Lỗi nội bộ khi bắt đầu phiên. |
| `err.tech` | Technical detail | Chi tiết kỹ thuật |
| `status.storage` | Storage error | Lỗi lưu trữ |
| `status.internal` | Internal error | Lỗi nội bộ |
| `err.timeout` | Soniox took too long to answer. | Soniox phản hồi quá lâu. |
| `err.permission` | Permission to capture audio is missing. | Thiếu quyền thu âm thanh. |
| `err.permissionscreen` | Screen Recording permission is missing. Allow it in System Settings > Privacy & Security, then restart the app. | Thiếu quyền ghi màn hình. Hãy cho phép trong Cài đặt hệ thống > Quyền riêng tư & Bảo mật, rồi khởi động lại ứng dụng. |
| `err.permissionmic` | Microphone permission is missing. Allow it in System Settings > Privacy & Security > Microphone. | Thiếu quyền micrô. Hãy cho phép trong Cài đặt hệ thống > Quyền riêng tư & Bảo mật > Micrô. |
| `err.nomic` | No microphone was found. Connect one or choose another input. | Không tìm thấy micrô. Hãy kết nối một micrô hoặc chọn đầu vào khác. |
| `err.audiounsupported` | This audio source is not supported on this device. | Nguồn âm thanh này không được hỗ trợ trên thiết bị này. |
| `set.usage.none.failed` | This week has {n} session(s), {f} of them ended right at the start because the audio source failed, so no audio was measured. Check the permissions in Record. | Tuần này có {n} phiên, trong đó {f} phiên kết thúc ngay từ đầu do nguồn âm thanh lỗi nên chưa đo được âm thanh nào. Hãy kiểm tra các quyền trong mục Ghi. |
| `set.usage.none.noaudio` | This week has {n} session(s) but none recorded measurable audio yet. | Tuần này có {n} phiên nhưng chưa phiên nào ghi được âm thanh đo được. |
| `err.storeerror` | Could not read or write the local data. | Không đọc hoặc ghi được dữ liệu trên máy. |
| `err.sessionactive` | This session is recording. Stop it first. | Phiên này đang ghi. Hãy dừng phiên trước. |
| `err.notfound` | Session not found. | Không tìm thấy phiên. |
| `err.duplicate` | Already exists. | Đã tồn tại. |
| `err.importfailed` | The import failed. Nothing was changed. | Nhập thất bại. Không có gì bị thay đổi. |
| `err.modeinvalid` | Choose at least one audio source. | Hãy chọn ít nhất một nguồn âm thanh. |
| `err.prefsinvalid` | These settings are not valid. | Các cài đặt này không hợp lệ. |
| `rec.consent.title` | Before you record | Trước khi ghi |
| `rec.consent.body` | Recording captures the audio of this device and sends it to Soniox for transcription and translation. Tell the other people in the meeting that it is being recorded. | Ghi âm sẽ thu âm thanh của thiết bị này và gửi đến Soniox để chuyển thành văn bản và dịch. Hãy báo cho những người khác trong cuộc họp biết là đang ghi âm. |
| `rec.consent.accept` | I understand, start recording | Tôi hiểu, bắt đầu ghi |
| `rec.key.title` | Soniox key needed | Cần có khóa Soniox |
| `rec.key.body` | Paste your Soniox API key. It is stored in the operating system key store and never shown again. | Dán khóa API Soniox của bạn. Khóa được lưu trong kho khóa của hệ điều hành và sẽ không hiển thị lại. |
| `rec.key.placeholder` | Soniox API key | Khóa API Soniox |
| `rec.key.save` | Save key | Lưu khóa |
| `rec.key.missing` | No Soniox key | Chưa có khóa Soniox |
| `rec.empty.nosrc` | Turn on at least one audio source in the bar above. | Hãy bật ít nhất một nguồn âm thanh trên thanh phía trên. |
| `rec.stopped` | Saved {n} lines. | Đã lưu {n} dòng. |
| `rec.stopped.partial` | Some of the last words may be missing. | Một số từ cuối có thể bị thiếu. |
| `status.timeout` | Timed out | Hết thời gian chờ |
| `status.stopping` | Saving | Đang lưu |
| `tool.pause` | Pause | Tạm dừng |
| `tool.resume` | Resume | Tiếp tục |
| `ses.recording` | Recording | Đang ghi |
| `ses.back` | Back | Quay lại |
| `ses.lines` | {n} lines | {n} dòng |
| `ses.images.one` | {n} image | {n} ảnh |
| `ses.images.other` | {n} images | {n} ảnh |
| `ses.rename` | Rename | Đổi tên |
| `ses.delete.confirm` | Delete for good | Xóa vĩnh viễn |
| `ses.noresults` | Nothing matches your search. | Không có kết quả khớp với tìm kiếm. |
| `ses.nolines` | This session has no lines. | Phiên này chưa có dòng nào. |
| `ses.gap` | Connection lost | Mất kết nối |
| `ses.captures` | Screenshots | Ảnh chụp màn hình |
| `ses.highlight` | Highlight line | Đánh dấu nổi bật dòng này |
| `ses.exported` | File saved. | Đã lưu tệp. |
| `ses.import` | Import from the old app | Nhập từ ứng dụng cũ |
| `ses.import.done` | Imported {n} rows. | Đã nhập {n} dòng. |
| `ses.drive.sync` | Sync to Drive | Đồng bộ lên Drive |
| `ses.drive.nooauth` | Google Drive is not connected yet, nothing is uploaded | Google Drive chưa được kết nối, chưa có gì được tải lên |
| `ses.drive.notconnected` | Drive: not connected | Drive: chưa kết nối |
| `ses.drive.synced` | Drive: synced | Drive: đã đồng bộ |
| `ses.drive.pending` | Drive: waiting | Drive: đang chờ |
| `ses.drive.syncing` | Drive: syncing | Drive: đang đồng bộ |
| `ses.drive.waitingnetwork` | Drive: waiting for network | Drive: chờ mạng |
| `ses.drive.error` | Drive: error | Drive: lỗi |
| `ses.drive.unknown` | Drive: unknown | Drive: không rõ |
| `set.usage.export` | Export CSV | Xuất CSV |
| `set.usage.clear.confirm` | Delete for good | Xóa vĩnh viễn |
| `set.soniox.saved` | Key saved | Đã lưu khóa |
| `set.soniox.remove` | Remove key | Xóa khóa |
| `set.tab.drive` | Google Drive | Google Drive |
| `set.drive.title` | Google Drive sync | Đồng bộ Google Drive |
| `set.drive.desc` | Uploads the transcript of each session as one text file. Only files created by this app are reachable (drive.file); nothing else in your Drive is read. | Tải bản ghi lời của mỗi phiên lên dưới dạng một tệp văn bản. Chỉ truy cập được các tệp do ứng dụng này tạo (drive.file), không đọc bất kỳ nội dung nào khác trong Drive của bạn. |
| `set.drive.state` | Status | Trạng thái |
| `set.drive.state.notconfigured` | Not configured: no Client ID | Chưa cấu hình: thiếu Client ID |
| `set.drive.state.disconnected` | Not connected | Chưa kết nối |
| `set.drive.state.connected` | Connected | Đã kết nối |
| `set.drive.notconfigured.hint` | This build has no Google Client ID, so Connect is off. Open Advanced and enter your own Client ID to turn it on. | Bản dựng này không có Google Client ID nên nút Kết nối bị tắt. Hãy mở Nâng cao và nhập Client ID của riêng bạn để bật. |
| `set.drive.clientid` | OAuth Client ID | OAuth Client ID |
| `set.drive.clientid.ph` | 1234-abcd.apps.googleusercontent.com | 1234-abcd.apps.googleusercontent.com |
| `set.drive.clientsecret` | Client secret (only if Google asks for it) | Client secret (chỉ khi Google yêu cầu) |
| `set.drive.clientsecret.hint` | Stored in the Keychain on this Mac, never in the app files. | Được lưu trong Keychain trên máy Mac này, không lưu trong tệp của ứng dụng. |
| `set.drive.saveconfig` | Save | Lưu |
| `set.drive.connect` | Connect Google Drive | Kết nối Google Drive |
| `set.drive.connecting` | Waiting for confirmation in your browser... | Đang chờ xác nhận trong trình duyệt... |
| `set.drive.disconnect` | Disconnect | Ngắt kết nối |
| `set.drive.token.note` | The sign-in token is kept in the Keychain on this Mac. | Mã đăng nhập được lưu trong Keychain trên máy Mac này. |
| `set.drive.disconnected.ok` | Disconnected and the access was revoked at Google. | Đã ngắt kết nối và thu hồi quyền truy cập tại Google. |
| `set.drive.disconnected.local` | Disconnected on this Mac, but the access could not be revoked at Google (offline?). Remove it at myaccount.google.com/permissions. | Đã ngắt kết nối trên máy Mac này, nhưng chưa thu hồi được quyền truy cập tại Google (có thể đang ngoại tuyến?). Hãy gỡ tại myaccount.google.com/permissions. |
| `set.drive.connect.hint` | Confirm in the browser, then come back to the app. | Hãy xác nhận trong trình duyệt, rồi quay lại ứng dụng. |
| `set.drive.cancel` | Cancel | Hủy |
| `set.drive.cancelled` | Connection cancelled. Nothing was saved. | Đã hủy kết nối. Chưa có gì được lưu. |
| `set.drive.account` | Connected as {email} | Đã kết nối với {email} |
| `set.drive.account.unknown` | Google account connected | Đã kết nối tài khoản Google |
| `set.drive.syncnow` | Sync now | Đồng bộ ngay |
| `set.drive.syncing` | Syncing... | Đang đồng bộ... |
| `set.drive.names` | Send speaker names to Drive | Gửi tên người nói lên Drive |
| `set.drive.names.hint` | Off by default: Drive gets neutral labels such as "Speaker 1". Turn on to include the names you gave speakers (they may be real people's names). | Mặc định tắt: Drive nhận nhãn trung tính như "Người nói 1". Bật để kèm theo tên bạn đã đặt cho người nói (có thể là tên thật của người khác). |
| `set.drive.sync.nothing` | Everything is already synced. | Mọi thứ đã được đồng bộ. |
| `set.drive.sync.done` | Sessions synced: {ok}. | Số phiên đã đồng bộ: {ok}. |
| `set.drive.sync.partial` | Synced {ok}, failed {failed}, waiting for network {waiting}. | Đã đồng bộ {ok}, thất bại {failed}, chờ mạng {waiting}. |
| `set.drive.sync.notconnected` | Connect Google Drive first. | Hãy kết nối Google Drive trước. |
| `set.drive.advanced` | Advanced | Nâng cao |
| `set.drive.advanced.desc` | Use your own Google OAuth Client ID instead of the one built into the app. | Dùng OAuth Client ID Google của riêng bạn thay cho mã tích hợp sẵn trong ứng dụng. |
| `set.drive.openadvanced` | Open Advanced | Mở Nâng cao |
| `err.driveauthcancelled` | Connection cancelled. | Đã hủy kết nối. |
| `err.driveconnectbusy` | A connection is already in progress. | Đang có một kết nối đang diễn ra. |
| `err.driveclientconfigmissing` | Google Drive is not configured: enter the OAuth Client ID first. | Google Drive chưa được cấu hình: hãy nhập OAuth Client ID trước. |
| `err.driveauthtimeout` | Google sign-in timed out. Try again. | Đăng nhập Google đã hết thời gian chờ. Hãy thử lại. |
| `err.driveauthdenied` | Google sign-in was cancelled or refused. | Đăng nhập Google đã bị hủy hoặc bị từ chối. |
| `err.driveauthstatemismatch` | The sign-in answer did not match this request. Try again. | Phản hồi đăng nhập không khớp với yêu cầu này. Hãy thử lại. |
| `err.drivebrowserfailed` | Could not open the browser. | Không mở được trình duyệt. |
| `err.drivenetwork` | No connection to Google. | Không kết nối được với Google. |
| `err.drivenorefreshtoken` | Google did not allow lasting access. Try again and accept the permission. | Google không cấp quyền truy cập lâu dài. Hãy thử lại và chấp nhận quyền được yêu cầu. |
| `err.driveconfiginvalid` | The Client ID or secret is not valid. | Client ID hoặc secret không hợp lệ. |
| `err.keychainerror` | Could not read or write the Keychain. | Không đọc hoặc ghi được Keychain. |
| `set.tab.general` | General | Chung |
| `set.tab.translate` | Translation and AI | Dịch và AI |
| `set.tab.sonioxusage` | Soniox usage | Mức dùng Soniox |
| `set.tab.glossary` | Glossary | Thuật ngữ |
| `set.tab.subtitle` | Subtitles | Phụ đề |
| `set.tab.permissions` | Permissions | Quyền |
| `set.locked.backend` | Locked: the backend command {cmd} does not exist yet. | Đã khóa: lệnh backend {cmd} chưa tồn tại. |
| `set.gen.lang` | Interface language | Ngôn ngữ giao diện |
| `set.gen.lang.hint` | Changes the whole app immediately, including the menu bar icon. | Thay đổi toàn bộ ứng dụng ngay lập tức, kể cả biểu tượng trên thanh menu. |
| `set.gen.lang.en` | English | English |
| `set.gen.lang.vi` | Tiếng Việt | Tiếng Việt |
| `set.gen.lang.pt` | Português (Portugal) | Português (Portugal) |
| `set.gen.autostart` | Launch at login | Khởi chạy khi đăng nhập |
| `set.gen.autostart.hint` | Opens Sayboth when you sign in. | Mở Sayboth khi bạn đăng nhập. |
| `set.gen.keepawake` | Keep the Mac awake while recording | Giữ máy Mac thức khi đang ghi |
| `set.gen.keepawake.hint` | Prevents sleep only while a session is recording. | Chỉ ngăn máy ngủ khi có phiên đang ghi. |
| `set.load.err` | Could not load these settings. | Không tải được các cài đặt này. |
| `set.load.timeout` | This is taking too long. The app did not answer. | Mất quá nhiều thời gian. Ứng dụng không phản hồi. |
| `set.gen.err` | Could not change this setting. | Không thể thay đổi cài đặt này. |
| `set.deepl.title` | DeepL (text translation) | DeepL (dịch văn bản) |
| `set.deepl.desc` | Used by Quick Translate, selected text and OCR. The key goes to the system Keychain and is never shown again. | Dùng cho Dịch nhanh, văn bản đã chọn và OCR. Khóa được lưu vào Keychain của hệ thống và sẽ không hiển thị lại. |
| `set.deepl.key` | DeepL API key | Khóa API DeepL |
| `set.deepl.saved` | Key saved | Đã lưu khóa |
| `set.deepl.save` | Save key | Lưu khóa |
| `set.deepl.remove` | Remove key | Xóa khóa |
| `set.deepl.testing` | Testing the connection... | Đang kiểm tra kết nối... |
| `set.deepl.usage` | Connected. {used} of {limit} characters used this period. | Đã kết nối. Đã dùng {used} trên {limit} ký tự trong kỳ này. |
| `set.sc.hint` | Click Change, then press the new combination. It needs at least one of ⌘, ⌃ or ⌥. Press Backspace to clear the key. | Nhấn Đổi, rồi bấm tổ hợp phím mới. Cần có ít nhất một trong ⌘, ⌃ hoặc ⌥. Nhấn Backspace để xóa phím. |
| `set.sc.a.quicktranslate` | Quick Translate | Dịch nhanh |
| `set.sc.a.inlinetranslate` | Translate selected text in place | Dịch văn bản đã chọn tại chỗ |
| `set.sc.a.askai` | Ask AI | Hỏi AI |
| `set.sc.a.regioncapture` | Capture a region | Chụp một vùng |
| `set.sc.a.subtitletoggle` | Show or hide the subtitle window | Hiện hoặc ẩn cửa sổ phụ đề |
| `set.sc.a.recordtoggle` | Start or stop recording | Bắt đầu hoặc dừng ghi |
| `set.sc.change` | Change | Đổi |
| `set.sc.reset` | Reset | Đặt lại |
| `set.sc.press` | Press the new combination... | Bấm tổ hợp phím mới... |
| `set.sc.enabled` | Enabled | Đã bật |
| `set.sc.registered` | Registered with the system | Đã đăng ký với hệ thống |
| `set.sc.notregistered` | Not registered | Chưa đăng ký |
| `set.sc.dup` | {other} already uses that combination. | {other} đã dùng tổ hợp phím này. |
| `set.sc.needmod` | Add at least one of ⌘, ⌃ or ⌥. | Thêm ít nhất một trong ⌘, ⌃ hoặc ⌥. |
| `set.gl.add` | Add a term | Thêm thuật ngữ |
| `set.gl.source` | Term in the original language | Thuật ngữ ở ngôn ngữ nguồn |
| `set.gl.target` | Translation | Bản dịch |
| `set.gl.keep` | Keep the original (do not translate) | Giữ nguyên bản (không dịch) |
| `set.gl.srclang` | Original language | Ngôn ngữ nguồn |
| `set.gl.dstlang` | Translation language | Ngôn ngữ dịch |
| `set.gl.empty` | No terms yet. | Chưa có thuật ngữ nào. |
| `set.gl.empty.hint` | Terms are sent to Soniox so names and jargon are recognised. | Thuật ngữ được gửi đến Soniox để nhận diện đúng tên riêng và từ chuyên ngành. |
| `set.gl.edit` | Edit | Sửa |
| `set.gl.import` | Import CSV | Nhập CSV |
| `set.gl.import.done` | Imported {n}, duplicates {d}, invalid lines {i}. | Đã nhập {n}, trùng {d}, dòng không hợp lệ {i}. |
| `set.gl.delete.confirm` | Delete this term | Xóa thuật ngữ này |
| `set.gl.keeporig` | Kept as is | Giữ nguyên |
| `set.gl.save` | Add to glossary | Thêm vào bảng thuật ngữ |
| `set.gl.added` | Term added. | Đã thêm thuật ngữ. |
| `set.gl.needtext` | Type the term first. | Hãy nhập thuật ngữ trước. |
| `set.gl.need.tr` | Type a translation or tick Keep the original. | Nhập bản dịch hoặc đánh dấu Giữ nguyên bản. |
| `set.sub.open` | Open the subtitle window | Mở cửa sổ phụ đề |
| `set.sub.close` | Close the subtitle window | Đóng cửa sổ phụ đề |
| `set.sub.size` | Font size: {n} px | Cỡ chữ: {n} px |
| `set.sub.opacity` | Background transparency: {n}% | Độ trong suốt của nền: {n}% |
| `set.sub.colorhex` | Hex colour | Màu dạng hex |
| `set.sub.apply` | Apply | Áp dụng |
| `set.sub.resetall` | Reset colours | Đặt lại màu |
| `set.sub.mode` | Subtitle mode | Chế độ phụ đề |
| `set.sub.contrast` | Contrast {r}:1 is too low (4.5:1 needed). | Độ tương phản {r}:1 quá thấp (cần 4.5:1). |
| `set.sub.invalidhex` | Use the form #RRGGBB. | Dùng dạng #RRGGBB. |
| `set.sub.keyboard` | The floating subtitle bar appears only when the pointer is over it and never takes keyboard focus, so Tab cannot reach it. Every control it has (size, mode, colours, transparency, keeping it out of screen sharing, reset, close) is on this page and works with the keyboard. The subtitle window also has its own shortcut in the Shortcuts tab. | Thanh phụ đề nổi chỉ hiện khi con trỏ nằm trên đó và không bao giờ nhận tiêu điểm bàn phím, nên không thể dùng Tab để tới. Mọi điều khiển của thanh (cỡ chữ, chế độ, màu, độ trong suốt, ẩn khỏi chia sẻ màn hình, đặt lại, đóng) đều có trên trang này và dùng được bằng bàn phím. Cửa sổ phụ đề cũng có phím tắt riêng trong tab Phím tắt. |
| `set.perm.title` | Permissions | Quyền |
| `set.perm.desc` | The state is read from macOS each time you open this tab. | Trạng thái được đọc từ macOS mỗi lần bạn mở tab này. |
| `set.perm.mic` | Microphone | Micrô |
| `set.perm.screen` | Screen recording (system audio) | Ghi màn hình (âm thanh hệ thống) |
| `set.perm.ax` | Accessibility (selected-text toolbar) | Trợ năng (thanh công cụ văn bản đã chọn) |
| `set.perm.request` | Ask for permission | Yêu cầu cấp quyền |
| `set.perm.recheck` | Check again | Kiểm tra lại |
| `set.perm.opensys` | Open System Settings | Mở Cài đặt hệ thống |
| `set.perm.err` | Could not read the permission state. | Không đọc được trạng thái quyền. |
| `set.perm.axhelp` | Accessibility is not offered as a pop-up the way the microphone is. If Sayboth is not in the list, add it with the + button, switch it on, then quit and reopen the app. | Trợ năng không hiện dưới dạng hộp thoại như micrô. Nếu Sayboth chưa có trong danh sách, hãy thêm bằng nút +, bật lên, rồi thoát và mở lại ứng dụng. |
| `set.perm.openedhint` | Opened System Settings. After you allow access, quit and reopen the app, then press Check again. | Đã mở Cài đặt hệ thống. Sau khi cho phép truy cập, hãy thoát và mở lại ứng dụng, rồi nhấn Kiểm tra lại. |
| `set.perm.restart` | Restart app | Khởi động lại ứng dụng |
| `set.perm.screenhelp` | Screen recording still reads as not allowed. If you already switched it on, restart the app. If it still fails after restarting, remove Sayboth from the list with the - button, add it again with +, then restart the app. A new build can look like a different app to macOS. | Quyền ghi màn hình vẫn đang hiển thị là chưa được cho phép. Nếu đã bật, hãy khởi động lại ứng dụng. Nếu vẫn lỗi sau khi khởi động lại, hãy xóa Sayboth khỏi danh sách bằng nút -, thêm lại bằng +, rồi khởi động lại ứng dụng. Bản dựng mới có thể bị macOS xem là một ứng dụng khác. |
| `err.panenotallowed` | That settings page cannot be opened. | Không thể mở trang cài đặt đó. |
| `err.openfailed` | Could not open System Settings. | Không mở được Cài đặt hệ thống. |
| `err.micusagedescriptionmissing` | This build is missing the microphone usage description, so macOS cannot ask. Use the packaged .app. | Bản dựng này thiếu mô tả mục đích dùng micrô nên macOS không thể hỏi quyền. Hãy dùng bản .app đã đóng gói. |
| `set.about.app` | Sayboth | Sayboth |
| `set.upd.title` | Updates | Cập nhật |
| `set.upd.auto` | Check for updates automatically | Tự động kiểm tra cập nhật |
| `set.upd.autohint` | Checks shortly after launch and every few hours. Off: the app never contacts the update server unless you press Check. | Kiểm tra ngay sau khi khởi chạy và cứ vài giờ một lần. Khi tắt: ứng dụng không bao giờ kết nối máy chủ cập nhật trừ khi bạn nhấn Kiểm tra. |
| `set.upd.check` | Check for updates | Kiểm tra cập nhật |
| `set.upd.checking` | Checking… | Đang kiểm tra… |
| `set.upd.current` | Current version | Phiên bản hiện tại |
| `set.upd.new` | New version | Phiên bản mới |
| `set.upd.uptodate` | You are on the latest version. | Bạn đang dùng phiên bản mới nhất. |
| `set.upd.lastcheck` | Last checked: {time} | Kiểm tra lần cuối: {time} |
| `set.upd.notes` | What's new | Có gì mới |
| `set.upd.nonotes` | No release notes. | Không có ghi chú phát hành. |
| `set.upd.download` | Download update | Tải bản cập nhật |
| `set.upd.downloading` | Downloading… {pct} | Đang tải… {pct} |
| `set.upd.downloadingnototal` | Downloading… {size} | Đang tải… {size} |
| `set.upd.ready` | Version {version} is downloaded and verified. | Phiên bản {version} đã được tải và xác minh. |
| `set.upd.install` | Install and restart | Cài đặt và khởi động lại |
| `set.upd.installing` | Installing, the app will restart… | Đang cài đặt, ứng dụng sẽ khởi động lại… |
| `set.upd.retry` | Try again | Thử lại |
| `set.upd.deferred` | A recording is in progress. Install is paused until you stop it, so nothing is lost. | Đang có phiên ghi. Việc cài đặt được tạm hoãn đến khi bạn dừng ghi, để không mất dữ liệu. |
| `set.upd.maccaveat` | After an update macOS may ask again for microphone, screen recording or Keychain access, because the app is signed with a local certificate. This is expected: allow them again. | Sau khi cập nhật, macOS có thể hỏi lại quyền micrô, ghi màn hình hoặc truy cập Keychain, vì ứng dụng được ký bằng chứng chỉ cục bộ. Đây là điều bình thường: hãy cho phép lại. |
| `set.upd.banner` | Update {version} is ready. | Bản cập nhật {version} đã sẵn sàng. |
| `set.upd.bannerlater` | Later | Để sau |
| `set.upd.bannergo` | Open Settings | Mở Cài đặt |
| `err.updatenetwork` | Could not reach the update server. Check your connection and try again. | Không kết nối được máy chủ cập nhật. Hãy kiểm tra kết nối và thử lại. |
| `err.updatesignature` | The update failed its signature check and was NOT installed. | Bản cập nhật không qua được bước kiểm tra chữ ký và CHƯA được cài đặt. |
| `err.updatemanifest` | The update information is invalid. Try again later. | Thông tin cập nhật không hợp lệ. Hãy thử lại sau. |
| `err.updatenotconfigured` | This build has no update key configured, so updates are disabled. | Bản dựng này chưa cấu hình khóa cập nhật nên tính năng cập nhật bị tắt. |
| `err.updateinstall` | The update could not be installed. The current version is unchanged. | Không cài đặt được bản cập nhật. Phiên bản hiện tại không thay đổi. |
| `err.updatebusy` | An update step is already running. | Một bước cập nhật đang chạy. |
| `err.updaterecording` | A recording is in progress. Stop it before installing the update. | Đang ghi âm. Hãy dừng ghi trước khi cài bản cập nhật. |
| `err.updatenone` | There is no pending update. Check again. | Không có bản cập nhật nào đang chờ. Hãy kiểm tra lại. |
| `err.updatenodownload` | Download the update before installing it. | Hãy tải bản cập nhật về trước khi cài. |
| `rec.subtitle.open` | Open subtitles | Mở phụ đề |
| `rec.subtitle.close` | Close subtitles | Đóng phụ đề |
| `rec.capture` | Capture region | Chụp vùng màn hình |
| `rec.capture.needsession` | Start recording first: a capture is saved into the current session. | Hãy bắt đầu ghi trước: ảnh chụp được lưu vào phiên hiện tại. |
| `term.menu.add` | Add to glossary | Thêm vào bảng thuật ngữ |
| `term.dlg.title` | Add a glossary term | Thêm thuật ngữ |
| `term.dlg.hint` | The selected text is filled in for you. | Văn bản đã chọn được điền sẵn. |
| `shell.tray.subtitle` | Open subtitles | Mở phụ đề |
| `shell.tray.capture` | Capture region | Chụp vùng màn hình |
| `set.usage.src.soniox` | Source: Soniox | Nguồn: Soniox |
| `set.usage.src.local` | Source: local estimate | Nguồn: ước tính cục bộ |
| `set.usage.fallback` | Showing the local estimate instead. Reason: {reason} | Đang hiển thị ước tính cục bộ. Lý do: {reason} |
| `set.usage.reason.nokey` | No Soniox API key is saved. Add it above to see the real figures. | Chưa lưu khóa API Soniox. Hãy thêm ở trên để xem số liệu thật. |
| `set.usage.reason.unauthorized` | Soniox rejected the API key (401). Check or replace the key above. | Soniox từ chối khóa API (401). Hãy kiểm tra hoặc thay khóa ở trên. |
| `set.usage.reason.forbidden` | Soniox denied access to usage data for this key (403). Use a key from the same project. | Soniox không cho phép khóa này xem dữ liệu mức dùng (403). Hãy dùng khóa cùng dự án. |
| `set.usage.reason.ratelimited` | Soniox is limiting requests (429). Wait a minute, then refresh. | Soniox đang giới hạn số yêu cầu (429). Hãy chờ một phút rồi làm mới. |
| `set.usage.reason.network` | No connection to Soniox. Check your internet connection. | Không kết nối được với Soniox. Hãy kiểm tra kết nối internet. |
| `set.usage.reason.server` | Soniox had a server problem. Try again in a moment. | Máy chủ Soniox gặp sự cố. Hãy thử lại sau ít phút. |
| `set.usage.reason.badresponse` | Soniox sent a response this app could not read. Try again later. | Soniox gửi phản hồi mà ứng dụng không đọc được. Hãy thử lại sau. |
| `set.usage.reason.keychain` | The key could not be read from the system keychain. | Không đọc được khóa từ Keychain của hệ thống. |
| `set.usage.real` | From Soniox | Từ Soniox |
| `set.usage.byday` | By day | Theo ngày |
| `set.usage.byscope` | By source of the request | Theo nguồn của yêu cầu |
| `set.usage.scope.api` | API | API |
| `set.usage.scope.playground` | Console playground | Console playground |
| `set.usage.bymodel` | By model | Theo mô hình |
| `set.usage.requests` | {n} request(s) | {n} yêu cầu |
| `set.usage.cached` | Shown from a short cache (up to 1 minute) so repeated refreshes do not hit Soniox. | Hiển thị từ bộ nhớ đệm ngắn hạn (tối đa 1 phút) để làm mới nhiều lần không gọi lại Soniox. |
| `set.usage.none.soniox` | Soniox reports no usage for this week. | Soniox không ghi nhận mức dùng nào trong tuần này. |
| `set.usage.none.localreason` | No local estimate either: nothing was recorded on this computer this week. | Cũng không có ước tính cục bộ: tuần này chưa ghi nhận gì trên máy tính này. |
| `set.usage.clear.note` | Deletes only the local estimate stored on this computer. It does not delete anything at Soniox, and the figures from Soniox stay the same. | Chỉ xóa ước tính cục bộ lưu trên máy tính này. Không xóa gì ở Soniox, số liệu từ Soniox vẫn giữ nguyên. |
| `set.usage.clear.done` | Local usage data deleted. | Đã xóa dữ liệu mức dùng cục bộ. |
| `ai.err.blocked` | The AI service blocked this request (safety filter). Try different wording. | Dịch vụ AI đã chặn yêu cầu này (bộ lọc an toàn). Hãy thử diễn đạt khác. |
| `ai.err.model` | This model was not found. Check the model name in the AI settings. | Không tìm thấy mô hình này. Hãy kiểm tra tên mô hình trong cài đặt AI. |
| `ai.err.quota` | The quota or billing limit of this key is used up. Check your plan, or try later. | Hạn mức hoặc giới hạn thanh toán của khóa này đã hết. Hãy kiểm tra gói của bạn hoặc thử lại sau. |
| `ai.err.region` | The AI service is not available for this account or region, or billing is not set up. | Dịch vụ AI không khả dụng cho tài khoản hoặc khu vực này, hoặc chưa thiết lập thanh toán. |
| `ai.err.rejected` | The AI service refused the request. Check the model name and the key permissions. | Dịch vụ AI từ chối yêu cầu. Hãy kiểm tra tên mô hình và quyền của khóa. |
| `exp.open` | Export | Xuất |
| `exp.title` | Export session | Xuất phiên |
| `exp.format` | Format | Định dạng |
| `exp.content` | Content | Nội dung |
| `exp.content.both` | Source and translation | Bản gốc và bản dịch |
| `exp.content.translation` | Translation only | Chỉ bản dịch |
| `exp.content.source` | Source only | Chỉ bản gốc |
| `exp.go` | Export | Xuất |
| `exp.cancel` | Cancel | Hủy |
| `exp.saved` | Saved to {path} | Đã lưu vào {path} |
| `exp.docx.hint` | Word file with the full transcript and the attached screenshots in time order. | Tệp Word có toàn bộ bản ghi lời và các ảnh chụp màn hình đính kèm, sắp xếp theo thời gian. |
| `exp.srt.hint` | Subtitle file: one cue per spoken line. | Tệp phụ đề: mỗi dòng nói là một đoạn phụ đề. |
| `ses.attach` | Attach to export | Đính kèm vào bản xuất |
| `ses.detach` | Detach from export | Bỏ khỏi bản xuất |
| `ses.attach.none` | No screenshot is attached yet. Only attached screenshots go into the Word file. | Chưa có ảnh chụp màn hình nào được đính kèm. Chỉ ảnh đã đính kèm mới được đưa vào tệp Word. |
| `err.exportdirmissing` | The export folder does not exist. Choose another folder. | Thư mục xuất không tồn tại. Hãy chọn thư mục khác. |
| `err.exportfailed` | Could not write the file. Check the folder and try again. | Không ghi được tệp. Hãy kiểm tra thư mục rồi thử lại. |
| `err.exportimagemissing` | Saved, but {n} attached screenshot(s) could not be read and are missing from the Word file. | Đã lưu, nhưng {n} ảnh chụp màn hình đính kèm không đọc được nên bị thiếu trong tệp Word. |
| `err.contentinvalid` | That content choice is not supported. | Lựa chọn nội dung này không được hỗ trợ. |
| `err.formatinvalid` | That format is not supported. | Định dạng này không được hỗ trợ. |
| `err.attachfailed` | Could not change the attachment. | Không thay đổi được tệp đính kèm. |
| `exp.lbl.system` | System | Hệ thống |
| `exp.lbl.mic` | Me | Tôi |
| `exp.lbl.gap` | Connection lost | Mất kết nối |
| `exp.lbl.capture` | Screenshot at | Ảnh chụp lúc |
| `exp.lbl.started` | Started | Bắt đầu |
| `exp.lbl.duration` | Duration | Thời lượng |
| `exp.lbl.targetlang` | Target language | Ngôn ngữ đích |
| `exp.lbl.nottranslated` | Not translated | Chưa dịch |
| `exp.lbl.lines` | Lines | Số dòng |
| `exp.lbl.screenshots` | Screenshots | Ảnh chụp màn hình |
| `exp.lbl.screenshotsmissing` | Missing screenshots | Ảnh chụp màn hình bị thiếu |
| `exp.lbl.nocontent` | No content | Không có nội dung |
| `rec.notice.mixednomic` | No microphone found. Recording system audio only. | Không tìm thấy micrô. Chỉ ghi âm thanh hệ thống. |
| `rec.notice.translationquota` | Soniox quota is used up. Translation has stopped, but your audio is still being recorded on this computer. | Hạn mức Soniox đã hết. Bản dịch đã dừng nhưng âm thanh vẫn đang được ghi trên máy tính này. |
| `tp.group` | Transcript display | Hiển thị bản ghi lời |
| `tp.open` | Transcript display options | Tùy chọn hiển thị bản ghi lời |
| `tp.size` | Text size | Cỡ chữ |
| `tp.size.decrease` | Smaller text | Giảm cỡ chữ |
| `tp.size.increase` | Larger text | Tăng cỡ chữ |
| `tp.size.value` | {n} px | {n} px |
| `tp.size.level` | Level {n} of {max} | Mức {n}/{max} |
| `tp.color.src` | Source colour | Màu bản gốc |
| `tp.color.dst` | Translation colour | Màu bản dịch |
| `tp.color.default` | Default | Mặc định |
| `tp.color.blue` | Blue | Xanh dương |
| `tp.color.green` | Green | Xanh lá |
| `tp.color.amber` | Amber | Hổ phách |
| `tp.color.red` | Red | Đỏ |
| `tp.color.purple` | Purple | Tím |
| `tp.showsrc` | Show original text | Hiện văn bản gốc |
| `tp.reset` | Reset display | Đặt lại hiển thị |
| `tp.scope` | Applies to this screen only. The subtitle window has its own settings in Settings > Subtitles. | Chỉ áp dụng cho màn hình này. Cửa sổ phụ đề có thiết lập riêng tại Cài đặt > Phụ đề. |
| `tp.short.src` | Source | Gốc |
| `tp.short.dst` | Translation | Bản dịch |
| `set.usage.updatedat` | Updated at {time} | Cập nhật lúc {time} |
| `set.usage.refreshing` | Updating | Đang cập nhật |
| `set.usage.stale.warn` | Could not update. Showing the last saved figures. {reason} | Không cập nhật được. Đang hiển thị số liệu đã lưu gần nhất. {reason} |
| `set.usage.reason.nocache` | No saved Soniox figures for this week yet. Showing the local estimate while loading. | Chưa có số liệu Soniox đã lưu cho tuần này. Đang hiển thị ước tính cục bộ trong khi tải. |
| `set.usage.reason.unknown` | Unknown reason. Try again. | Không rõ lý do. Hãy thử lại. |
| `wn.title` | What's new | Có gì mới |
| `wn.group.new` | New | Mới |
| `wn.group.improved` | Improved | Cải tiến |
| `wn.group.fixed` | Fixed | Đã sửa |
| `wn.gotit` | Got it | Đã hiểu |
| `wn.close` | Close | Đóng |
| `wn.empty` | No release notes for this version yet. | Phiên bản này chưa có ghi chú phát hành. |
| `wn.open` | Open | Mở |
| `set.usage.sub.audio` | audio | âm thanh |
| `set.usage.sub.cost` | cost | chi phí |
| `set.usage.range` | {from} - {to} | {from} - {to} |
| `pw.title` | Allow access to get started | Cho phép truy cập để bắt đầu |
| `pw.intro` | Sayboth needs a few macOS permissions. You can change them any time in Settings > Permissions. | Sayboth cần một vài quyền trên macOS. Có thể thay đổi bất cứ lúc nào tại Cài đặt > Quyền. |
| `pw.optional` | Optional | Tùy chọn |
| `pw.mic.name` | Microphone | Micrô |
| `pw.mic.why` | Hears your voice so it can be translated live. | Thu giọng nói của bạn để dịch trực tiếp. |
| `pw.mic.allow` | Allow | Cho phép |
| `pw.mic.denied.win` | Switch it on in Settings > Privacy & security > Microphone, and turn on "Let desktop apps access your microphone". | Hãy bật tại Cài đặt > Quyền riêng tư và bảo mật > Micrô, đồng thời bật "Cho phép ứng dụng trên máy tính truy cập micrô của bạn". |
| `pw.mic.denied` | Switch it on in System Settings > Privacy & Security > Microphone. | Hãy bật tại Cài đặt hệ thống > Quyền riêng tư và bảo mật > Micrô. |
| `pw.screen.name` | Screen & System Audio Recording | Ghi màn hình và âm thanh hệ thống |
| `pw.screen.why` | Captures the sound of meetings and videos on this Mac. No screen image is recorded. | Thu âm thanh của cuộc họp và video trên máy Mac này. Không ghi hình màn hình. |
| `pw.screen.restart` | Switched on in System Settings? Restart the app so macOS applies it. | Đã bật trong Cài đặt hệ thống? Hãy khởi động lại ứng dụng để macOS áp dụng. |
| `pw.screen.settings` | Opens the Screen & System Audio Recording list. Switch Sayboth on. | Mở danh sách Ghi màn hình và âm thanh hệ thống. Hãy bật Sayboth. |
| `pw.ax.name` | Accessibility | Trợ năng |
| `pw.ax.why` | Only for the selected-text toolbar. Everything else works without it. | Chỉ dùng cho thanh công cụ văn bản đã chọn. Mọi tính năng khác vẫn hoạt động bình thường nếu không có quyền này. |
| `pw.s.allowed` | Allowed | Đã cho phép |
| `pw.s.notasked` | Not asked | Chưa yêu cầu |
| `pw.s.denied` | Denied | Đã từ chối |
| `pw.s.needsrestart` | Restart needed | Cần khởi động lại |
| `pw.missing` | Recording could not start because this permission is missing. | Không bắt đầu ghi được vì thiếu quyền này. |
| `pw.continue` | Continue | Tiếp tục |
| `pw.skip` | Skip for now | Bỏ qua lúc này |
| `pw.dontshow` | Don't show again | Không hiện lại |
| `pw.author` | Author: {name} | Tác giả: {name} |
| `pw.review` | Review permissions | Xem lại quyền |
| `pw.err` | Could not read the permission state. | Không đọc được trạng thái quyền. |
| `pw.close` | Close | Đóng |
| `ai.provider.claudecli` | Claude (CLI login) | Claude (đăng nhập CLI) |
| `set.cli.title` | Claude through your own login (fallback) | Claude qua tài khoản đăng nhập của bạn (dự phòng) |
| `set.cli.path` | Path to the claude program | Đường dẫn đến chương trình claude |
| `set.cli.path.hint` | Leave empty to find it automatically. A full path, for example /opt/homebrew/bin/claude. | Để trống để tự tìm. Là đường dẫn đầy đủ, ví dụ /opt/homebrew/bin/claude. |
| `set.cli.path.bad` | Enter a full path, without line breaks. | Hãy nhập đường dẫn đầy đủ, không có ngắt dòng. |
| `set.cli.need` | Needs the Claude CLI installed and signed in on this computer. This app never reads your sign-in token. It starts the program with all its tools switched off, in an empty temporary folder. | Cần cài Claude CLI và đăng nhập trên máy tính này. Ứng dụng không bao giờ đọc token đăng nhập của bạn. Chương trình được chạy với mọi công cụ bị tắt, trong một thư mục tạm trống. |
| `set.cli.risk` | Risk: the provider's terms may not allow driving its CLI from another app. Your account could be limited. Prefer an API key when you can. | Rủi ro: điều khoản của nhà cung cấp có thể không cho phép điều khiển CLI từ ứng dụng khác. Tài khoản của bạn có thể bị hạn chế. Nên dùng khóa API nếu có thể. |
| `ask.cli.risk` | Uses your own Claude CLI login. Check the provider's terms. | Dùng tài khoản Claude CLI của bạn. Hãy xem điều khoản của nhà cung cấp. |
| `ai.consent.cli.title` | Claude (CLI login) will receive the transcript content | Claude (đăng nhập CLI) sẽ nhận nội dung bản ghi lời |
| `ai.consent.cli.body` | The transcript content is sent to Claude through the CLI signed in on this computer. The app never reads your sign-in token. The provider's terms may not allow using the CLI from another app, so your account could be limited. Until you agree, nothing is sent. | Nội dung bản ghi lời được gửi đến Claude qua CLI đã đăng nhập trên máy tính này. Ứng dụng không bao giờ đọc token đăng nhập của bạn. Điều khoản của nhà cung cấp có thể không cho phép dùng CLI từ ứng dụng khác nên tài khoản của bạn có thể bị hạn chế. Chưa đồng ý thì sẽ không gửi gì cả. |
| `ai.consent.cli.check` | I understand the risk to my account and want to continue | Tôi hiểu rủi ro đối với tài khoản và muốn tiếp tục |
| `ai.err.cli.notinstalled` | The Claude CLI was not found. Install it, or enter its full path in Settings. | Không tìm thấy Claude CLI. Hãy cài đặt, hoặc nhập đường dẫn đầy đủ trong Cài đặt. |
| `ai.err.cli.notloggedin` | The Claude CLI is not signed in. Sign in once in a terminal, then try again. | Claude CLI chưa đăng nhập. Hãy đăng nhập một lần trong terminal rồi thử lại. |
| `ai.err.cli.expired` | The Claude CLI sign-in has expired. Sign in again in a terminal, then try again. | Phiên đăng nhập Claude CLI đã hết hạn. Hãy đăng nhập lại trong terminal rồi thử lại. |
| `ai.err.cli.quota` | Your Claude plan limit is used up. Try again later. | Đã hết hạn mức của gói Claude. Hãy thử lại sau. |
| `ai.err.cli.timeout` | The Claude CLI took too long and was stopped. Please try again. | Claude CLI phản hồi quá lâu nên đã bị dừng. Hãy thử lại. |
| `ai.err.cli.unknown` | The Claude CLI stopped with an error. Check that it works in a terminal, then try again. | Claude CLI dừng do lỗi. Hãy kiểm tra xem nó có chạy được trong terminal không rồi thử lại. |
| `ai.provider.codexcli` | ChatGPT / Codex (CLI login) | ChatGPT / Codex (đăng nhập CLI) |
| `set.cli.title.codex` | ChatGPT through your own Codex login (fallback) | ChatGPT qua tài khoản Codex của bạn (dự phòng) |
| `set.cli.path.codex` | Path to the codex program | Đường dẫn đến chương trình codex |
| `set.cli.path.hint.codex` | Leave empty to find it automatically. A full path, for example /opt/homebrew/bin/codex. | Để trống để tự tìm. Là đường dẫn đầy đủ, ví dụ /opt/homebrew/bin/codex. |
| `set.cli.need.codex` | Needs the Codex CLI installed and signed in on this computer. This app never reads your sign-in token. It starts the program read-only, in an empty temporary folder. | Cần cài Codex CLI và đăng nhập trên máy tính này. Ứng dụng không bao giờ đọc token đăng nhập của bạn. Chương trình được chạy ở chế độ chỉ đọc, trong một thư mục tạm trống. |
| `ask.cli.risk.codex` | Uses your own Codex CLI login. Check the provider's terms. | Dùng tài khoản Codex CLI của bạn. Hãy xem điều khoản của nhà cung cấp. |
| `ai.consent.cli.title.codex` | ChatGPT / Codex (CLI login) will receive the transcript content | ChatGPT / Codex (đăng nhập CLI) sẽ nhận nội dung bản ghi lời |
| `ai.consent.cli.body.codex` | The transcript content is sent to ChatGPT through the Codex CLI signed in on this computer. The app never reads your sign-in token. The provider's terms may not allow using the CLI from another app, so your account could be limited. Until you agree, nothing is sent. | Nội dung bản ghi lời được gửi đến ChatGPT qua Codex CLI đã đăng nhập trên máy tính này. Ứng dụng không bao giờ đọc token đăng nhập của bạn. Điều khoản của nhà cung cấp có thể không cho phép dùng CLI từ ứng dụng khác nên tài khoản của bạn có thể bị hạn chế. Chưa đồng ý thì sẽ không gửi gì cả. |
| `ai.err.cli.notinstalled.codex` | The Codex CLI was not found. Install it, or enter its full path in Settings. | Không tìm thấy Codex CLI. Hãy cài đặt, hoặc nhập đường dẫn đầy đủ trong Cài đặt. |
| `ai.err.cli.notloggedin.codex` | The Codex CLI is not signed in. Run codex login once in a terminal, then try again. | Codex CLI chưa đăng nhập. Hãy chạy codex login một lần trong terminal rồi thử lại. |
| `ai.err.cli.expired.codex` | The Codex CLI sign-in has expired. Sign in again in a terminal, then try again. | Phiên đăng nhập Codex CLI đã hết hạn. Hãy đăng nhập lại trong terminal rồi thử lại. |
| `ai.err.cli.quota.codex` | Your ChatGPT plan limit is used up. Try again later. | Đã hết hạn mức của gói ChatGPT. Hãy thử lại sau. |
| `ai.err.cli.timeout.codex` | The Codex CLI took too long and was stopped. Please try again. | Codex CLI phản hồi quá lâu nên đã bị dừng. Hãy thử lại. |
| `ai.err.cli.unknown.codex` | The Codex CLI stopped with an error. Check that it works in a terminal, then try again. | Codex CLI dừng do lỗi. Hãy kiểm tra xem nó có chạy được trong terminal không rồi thử lại. |
| `ses.summarize` | Recording summary | Tóm tắt bản ghi |
| `sum.title` | Summarise this recording | Tóm tắt bản ghi này |
| `sum.estimate` | About {chars} characters will be sent to the AI. AI calls: {calls} (transcript parts: {chunks}). Nothing is sent until you press Run. | Khoảng {chars} ký tự sẽ được gửi đến AI. Số lần gọi AI: {calls} (số phần bản ghi lời: {chunks}). Chưa gửi gì cho đến khi nhấn Chạy. |
| `sum.cut.input` | This transcript has {total} characters. Only the most recent {cap} are used; the beginning is left out. | Bản ghi lời này có {total} ký tự. Chỉ dùng {cap} ký tự gần nhất; phần đầu bị bỏ qua. |
| `sum.cut.chunks` | The transcript is too long even for {n} parts. The beginning has been left out. | Bản ghi lời quá dài, kể cả khi chia thành {n} phần. Phần đầu đã bị bỏ qua. |
| `sum.translate.pt` | Also translate the summary to Portuguese (pt-PT) | Dịch thêm bản tóm tắt sang tiếng Bồ Đào Nha (pt-PT) |
| `sum.translate.en` | Also translate the summary to English | Dịch thêm bản tóm tắt sang tiếng Anh |
| `sum.run` | Run summary | Chạy tóm tắt |
| `sum.back` | Back to chat | Quay lại cuộc trò chuyện |
| `sum.progress.map` | Part {i} of {n} | Phần {i}/{n} |
| `sum.progress.reduce` | Combining the parts | Đang gộp các phần |
| `sum.progress.translate` | Translating the summary | Đang dịch bản tóm tắt |
| `sum.h.summary` | Summary | Tóm tắt |
| `sum.h.points` | Key points | Ý chính |
| `sum.h.actions` | Action items | Việc cần làm |
| `sum.none` | None | Không có |
| `sum.cancelled` | Summary cancelled. Nothing was kept. | Đã hủy tóm tắt. Không có gì được giữ lại. |
| `sum.partial` | The summary is not complete. Part {i} failed or was stopped; no partial result is shown. | Bản tóm tắt chưa hoàn chỉnh. Phần {i} bị lỗi hoặc bị dừng; không hiển thị kết quả một phần. |
| `sum.translated.label` | Translated by AI, not a Soniox translation | Do AI dịch, không phải bản dịch của Soniox |
| `sum.translated.title.pt` | Summary in Portuguese (pt-PT) | Bản tóm tắt bằng tiếng Bồ Đào Nha (pt-PT) |
| `sum.translated.title.en` | Summary in English | Bản tóm tắt bằng tiếng Anh |
| `sum.empty` | This recording has no spoken lines to summarise. | Bản ghi này không có dòng nói nào để tóm tắt. |
| `sum.planerr` | Could not prepare the summary. | Không chuẩn bị được bản tóm tắt. |
| `min.title` | Meeting minutes | Biên bản cuộc họp |
| `min.open` | Meeting minutes | Biên bản cuộc họp |
| `min.draft.label` | AI draft. Check every item before you share it. | Bản nháp của AI. Hãy kiểm tra từng mục trước khi chia sẻ. |
| `min.draft.create` | Draft with AI | Soạn nháp bằng AI |
| `min.draft.regen` | Draft again with AI | Soạn nháp lại bằng AI |
| `min.draft.blank` | Start with a blank page | Bắt đầu từ trang trống |
| `min.draft.offline` | No connection. You can still open, edit and export saved minutes. | Không có kết nối. Vẫn có thể mở, chỉnh sửa và xuất biên bản đã lưu. |
| `min.section.info` | Meeting details | Thông tin cuộc họp |
| `min.section.summary` | Summary | Tóm tắt |
| `min.section.points` | Key points | Ý chính |
| `min.section.actions` | Action items | Việc cần làm |
| `min.section.notes` | My notes | Ghi chú của tôi |
| `min.col.task` | Task | Công việc |
| `min.col.owner` | Owner | Người phụ trách |
| `min.col.due` | Due | Hạn |
| `min.col.source` | Source | Nguồn |
| `min.empty.owner` | Not stated in the recording | Không nêu trong bản ghi |
| `min.empty.due` | Not stated in the recording | Không nêu trong bản ghi |
| `min.empty.none` | None | Không có |
| `min.origin.ai` | AI | AI |
| `min.origin.edited` | Edited | Đã sửa |
| `min.origin.user` | Added by you | Do bạn thêm |
| `min.check.ok` | Found in the recording | Có trong bản ghi |
| `min.check.removed` | Removed: the AI suggested {value} but it is not in the recording | Đã gỡ: AI gợi ý {value} nhưng không có trong bản ghi |
| `min.check.count` | {n} AI suggestions were removed because they are not in the recording | {n} gợi ý của AI đã bị gỡ vì không có trong bản ghi |
| `min.item.add` | Add item | Thêm mục |
| `min.item.remove` | Remove | Gỡ |
| `min.item.exclude` | Leave out of export | Không đưa vào bản xuất |
| `min.item.include` | Include in export | Đưa vào bản xuất |
| `min.item.up` | Move up | Chuyển lên |
| `min.item.down` | Move down | Chuyển xuống |
| `min.undo` | Undo | Hoàn tác |
| `min.redo` | Redo | Làm lại |
| `min.saving` | Saving... | Đang lưu... |
| `min.saved` | Saved | Đã lưu |
| `min.source.show` | Show source | Xem nguồn |
| `min.source.title` | Source lines | Dòng nguồn |
| `min.source.at` | at {time} | lúc {time} |
| `min.source.none` | No source line | Không có dòng nguồn |
| `min.source.gone` | The source line no longer exists | Dòng nguồn không còn tồn tại |
| `min.ref.remove` | Remove the source mark {time} | Gỡ dấu nguồn {time} |
| `min.restore.ai` | Restore AI version | Khôi phục bản AI |
| `min.restore.confirm` | Replace your edits with the original AI draft? Your current version is kept as the previous version. | Thay các chỉnh sửa của bạn bằng bản nháp gốc của AI? Bản hiện tại sẽ được giữ làm phiên bản trước. |
| `min.restore.prevconfirm` | Swap your current version with the previous version? Press it again to swap back. | Hoán đổi phiên bản hiện tại với phiên bản trước? Nhấn lần nữa để đổi lại. |
| `min.regen.confirm` | You have edited these minutes. Drafting again replaces them; your current version is kept as the previous version. | Bạn đã chỉnh sửa biên bản này. Soạn nháp lại sẽ thay thế nội dung; bản hiện tại sẽ được giữ làm phiên bản trước. |
| `min.restore.prev` | Restore previous version | Khôi phục phiên bản trước |
| `min.export.title` | Export minutes | Xuất biên bản |
| `min.export.template` | Template | Mẫu |
| `min.template.full` | Full minutes | Biên bản đầy đủ |
| `min.template.brief` | Short notes | Ghi chú ngắn |
| `min.template.actions` | Action list | Danh sách việc cần làm |
| `min.template.cited` | Minutes with sources | Biên bản có nguồn |
| `min.export.format` | Format | Định dạng |
| `min.export.fmt.docx` | Word (.docx) | Word (.docx) |
| `min.export.fmt.md` | Markdown (.md) | Markdown (.md) |
| `min.export.lang` | Minutes language | Ngôn ngữ biên bản |
| `min.export.appendix` | Attach the full transcript | Đính kèm toàn bộ bản ghi lời |
| `min.export.footer` | Add a line saying how the minutes were made | Thêm một dòng cho biết biên bản được tạo như thế nào |
| `min.export.preview` | Preview | Xem trước |
| `min.export.unreviewed` | {n} items from the AI have not been changed by you. | {n} mục từ AI chưa được bạn thay đổi. |
| `min.export.go` | Export | Xuất |
| `min.export.done` | Minutes saved to {path} | Đã lưu biên bản vào {path} |
| `min.translate.go` | Translate the minutes | Dịch biên bản |
| `min.translate.label` | Translated by AI, not a Soniox translation | Do AI dịch, không phải bản dịch của Soniox |
| `min.err.parse` | The AI reply was not in the expected format. Nothing was saved. | Phản hồi của AI không đúng định dạng mong đợi. Chưa lưu gì cả. |
| `min.err.save` | Could not save the minutes. Your edits are still on screen. | Không lưu được biên bản. Các chỉnh sửa của bạn vẫn còn trên màn hình. |
| `min.err.export` | Could not write the file. Check the folder and try again. | Không ghi được tệp. Hãy kiểm tra thư mục rồi thử lại. |
| `min.err.toolong` | This text is too long. The limit is {max} characters. | Văn bản này quá dài. Giới hạn là {max} ký tự. |
| `min.err.nosession` | This recording has no spoken lines to draft from. | Bản ghi này không có dòng nói nào để soạn nháp. |
| `ai.provider.antigravitycli` | Google Antigravity (CLI login) | Google Antigravity (đăng nhập CLI) |
| `set.cli.title.agy` | Google Antigravity through your own login (fallback) | Google Antigravity qua tài khoản đăng nhập của bạn (dự phòng) |
| `set.cli.path.agy` | Path to the agy program | Đường dẫn đến chương trình agy |
| `set.cli.path.hint.agy` | Leave empty to find it automatically. A full path, for example /usr/local/bin/agy. | Để trống để tự tìm. Là đường dẫn đầy đủ, ví dụ /usr/local/bin/agy. |
| `set.cli.need.agy` | Needs the Antigravity CLI (agy) installed and signed in on this computer. This app never reads your sign-in token. The program runs in plan mode and sandboxed, in an empty temporary folder, but it has no switch that turns all its tools off, so this is a weaker lock than for Claude. Not verified with a real agy. | Cần cài Antigravity CLI (agy) và đăng nhập trên máy tính này. Ứng dụng không bao giờ đọc token đăng nhập của bạn. Chương trình chạy ở chế độ lập kế hoạch và trong hộp cát, trong một thư mục tạm trống, nhưng không có công tắc nào tắt hết các công cụ của nó, nên mức khóa này yếu hơn so với Claude. Chưa được kiểm chứng với agy thật. |
| `set.cli.signin.agy` | agy can only sign in inside a terminal, so this app has no sign-in button for it. Run agy once in a terminal, sign in, then press Re-check. The session stays in your system keyring. | agy chỉ đăng nhập được trong terminal nên ứng dụng không có nút đăng nhập cho nó. Hãy chạy agy một lần trong terminal, đăng nhập, rồi nhấn Kiểm tra lại. Phiên đăng nhập được giữ trong keyring của hệ thống. |
| `ask.cli.risk.agy` | Uses your own Antigravity CLI login. Check the provider's terms. | Dùng tài khoản Antigravity CLI của bạn. Hãy xem điều khoản của nhà cung cấp. |
| `ai.consent.cli.title.agy` | Google Antigravity (CLI login) will receive the transcript content | Google Antigravity (đăng nhập CLI) sẽ nhận nội dung bản ghi lời |
| `ai.consent.cli.body.agy` | The transcript content is sent to Google through the Antigravity CLI signed in on this computer. The app never reads your sign-in token. This CLI cannot switch all its tools off, so it is started in plan mode and sandboxed only. The provider's terms may not allow using the CLI from another app, so your account could be limited. Until you agree, nothing is sent. | Nội dung bản ghi lời được gửi đến Google qua Antigravity CLI đã đăng nhập trên máy tính này. Ứng dụng không bao giờ đọc token đăng nhập của bạn. CLI này không thể tắt hết các công cụ nên chỉ được khởi chạy ở chế độ lập kế hoạch và trong hộp cát. Điều khoản của nhà cung cấp có thể không cho phép dùng CLI từ ứng dụng khác nên tài khoản của bạn có thể bị hạn chế. Chưa đồng ý thì sẽ không gửi gì cả. |
| `ai.err.cli.notinstalled.agy` | The Antigravity CLI (agy) was not found. Install it, or enter its full path in Settings. | Không tìm thấy Antigravity CLI (agy). Hãy cài đặt, hoặc nhập đường dẫn đầy đủ trong Cài đặt. |
| `ai.err.cli.notloggedin.agy` | The Antigravity CLI is not signed in. Run agy once in a terminal and sign in, then try again. | Antigravity CLI chưa đăng nhập. Hãy chạy agy một lần trong terminal và đăng nhập, rồi thử lại. |
| `ai.err.cli.expired.agy` | The Antigravity CLI sign-in has expired. Run agy in a terminal and sign in again, then try again. | Phiên đăng nhập Antigravity CLI đã hết hạn. Hãy chạy agy trong terminal và đăng nhập lại, rồi thử lại. |
| `ai.err.cli.quota.agy` | Your Antigravity plan limit is used up. Try again later. | Đã hết hạn mức của gói Antigravity. Hãy thử lại sau. |
| `ai.err.cli.timeout.agy` | The Antigravity CLI took too long and was stopped. Please try again. | Antigravity CLI phản hồi quá lâu nên đã bị dừng. Hãy thử lại. |
| `ai.err.cli.unknown.agy` | The Antigravity CLI stopped with an error. Check that it works in a terminal, then try again. | Antigravity CLI dừng do lỗi. Hãy kiểm tra xem nó có chạy được trong terminal không rồi thử lại. |
| `set.login.btn` | Sign in | Đăng nhập |
| `set.login.cancel` | Cancel | Hủy |
| `set.login.starting` | Starting the sign-in… | Đang bắt đầu đăng nhập… |
| `set.login.verifying` | Checking that the sign-in was saved… | Đang kiểm tra phiên đăng nhập đã được lưu chưa… |
| `set.login.done` | Signed in. You can use it now. | Đã đăng nhập. Có thể dùng ngay. |
| `set.login.cancelled` | Sign-in cancelled. | Đã hủy đăng nhập. |
| `set.login.link` | Open this link in your browser and sign in: | Mở liên kết này trong trình duyệt và đăng nhập: |
| `set.login.open` | Open in browser | Mở trong trình duyệt |
| `set.login.copy` | Copy link | Sao chép liên kết |
| `set.login.copied` | Copied | Đã sao chép |
| `set.login.devicecode` | Enter this code on the page: | Nhập mã này vào trang: |
| `set.login.code` | Code from the page | Mã từ trang |
| `set.login.send` | Send code | Gửi mã |
| `set.login.remaining` | The link expires in {time}. | Liên kết hết hạn sau {time}. |
| `set.login.err.nolink` | The program did not show a sign-in link. Sign in once in a terminal instead. | Chương trình không hiện liên kết đăng nhập. Hãy đăng nhập một lần trong terminal. |
| `set.login.err.expired` | The sign-in expired. Try again. | Phiên đăng nhập đã hết hạn. Hãy thử lại. |
| `set.login.err.timeout` | The sign-in took too long and was stopped. Try again. | Đăng nhập mất quá lâu nên đã bị dừng. Hãy thử lại. |
| `set.login.err.notsaved` | The program said it signed in, but the session was not saved. Sign in once in a terminal instead. | Chương trình báo đã đăng nhập nhưng phiên chưa được lưu. Hãy đăng nhập một lần trong terminal. |
| `set.login.err.busy` | Another sign-in is already running. Cancel it first. | Một lượt đăng nhập khác đang chạy. Hãy hủy lượt đó trước. |
| `set.login.err.code` | That code is not valid. Paste it exactly as shown. | Mã không hợp lệ. Hãy dán đúng như được hiển thị. |
| `set.login.err.unsupported` | Signing in from this app is not available for this program. | Chương trình này chưa hỗ trợ đăng nhập từ ứng dụng. |
| `set.login.err.spawn` | The program could not be started. Check its path. | Không khởi chạy được chương trình. Hãy kiểm tra đường dẫn. |
| `set.login.err.unknown` | The sign-in stopped with an error. Sign in once in a terminal instead. | Đăng nhập dừng do lỗi. Hãy đăng nhập một lần trong terminal. |
| `set.cli.st.checking` | Checking… | Đang kiểm tra… |
| `set.cli.st.ready` | Ready, signed in | Sẵn sàng, đã đăng nhập |
| `set.cli.st.notinstalled` | Not installed | Chưa cài đặt |
| `set.cli.st.notloggedin` | Not signed in | Chưa đăng nhập |
| `set.cli.st.unknown` | Status unknown | Không rõ trạng thái |
| `set.cli.found` | Found: {path} {version} | Đã tìm thấy: {path} {version} |
| `set.cli.recheck` | Re-check | Kiểm tra lại |
| `set.cli.adv` | Advanced / custom path | Nâng cao / đường dẫn tùy chỉnh |
| `set.cli.install` | The claude program was not found. Install Claude Code (see claude.com/claude-code), then press Re-check. If it is installed somewhere unusual, set its path under Advanced. | Không tìm thấy chương trình claude. Hãy cài Claude Code (xem claude.com/claude-code), rồi nhấn Kiểm tra lại. Nếu đã cài ở vị trí khác thường, hãy đặt đường dẫn trong mục Nâng cao. |
| `set.cli.install.codex` | The codex program was not found. Install it with: npm install -g @openai/codex, then press Re-check. If it is installed somewhere unusual, set its path under Advanced. | Không tìm thấy chương trình codex. Hãy cài bằng lệnh: npm install -g @openai/codex, rồi nhấn Kiểm tra lại. Nếu đã cài ở vị trí khác thường, hãy đặt đường dẫn trong mục Nâng cao. |
| `set.cli.install.agy` | The agy program was not found. Install it with: curl -fsSL https://antigravity.google/cli/install.sh \| bash (Windows: irm https://antigravity.google/cli/install.ps1 \| iex), then press Re-check. | Không tìm thấy chương trình agy. Hãy cài bằng lệnh: curl -fsSL https://antigravity.google/cli/install.sh \| bash (Windows: irm https://antigravity.google/cli/install.ps1 \| iex), rồi nhấn Kiểm tra lại. |
| `set.cli.notloggedin.help` | Press Sign in. The app shows a link; sign in in your browser, paste the code back here and press Verify. | Nhấn Đăng nhập. Ứng dụng hiện một liên kết; hãy đăng nhập trong trình duyệt, dán mã vào đây và nhấn Xác minh. |
| `set.cli.notloggedin.help.codex` | Press Sign in. The app shows a one-time code and a link; open the link, enter the code and wait here until it says Signed in. | Nhấn Đăng nhập. Ứng dụng hiện một mã dùng một lần và một liên kết; hãy mở liên kết, nhập mã và chờ tại đây cho đến khi hiện Đã đăng nhập. |
| `set.cli.notloggedin.help.agy` | Open a terminal, run agy and follow its sign-in steps. Then come back and press Re-check. | Mở terminal, chạy agy và làm theo các bước đăng nhập. Sau đó quay lại và nhấn Kiểm tra lại. |
| `set.login.copycode` | Copy code | Sao chép mã |
| `set.login.opendevice` | Open sign-in page | Mở trang đăng nhập |
| `set.login.verify` | Verify | Xác minh |
| `set.login.again` | Sign in again | Đăng nhập lại |
| `set.install.run` | Install for me | Cài giúp tôi |
| `set.install.copyopen` | Copy command and open install page | Sao chép lệnh và mở trang cài đặt |
| `set.install.confirm.title` | Install this program? | Cài đặt chương trình này? |
| `set.install.confirm.body` | This will download a program from the internet and run it on this computer. It will run exactly this command, nothing else: | Thao tác này sẽ tải một chương trình từ internet và chạy trên máy tính này. Chỉ chạy đúng lệnh sau, không chạy gì khác: |
| `set.install.confirm.ok` | Agree and install | Đồng ý và cài đặt |
| `set.install.confirm.no` | Not now | Để sau |
| `set.install.running` | Installing. This can take a few minutes. | Đang cài đặt. Việc này có thể mất vài phút. |
| `set.install.cancel` | Cancel install | Hủy cài đặt |
| `set.install.done` | Installed. Checking again. | Đã cài đặt. Đang kiểm tra lại. |
| `set.install.cancelled` | Installation cancelled. | Đã hủy cài đặt. |
| `set.install.err.failed` | The installation failed. The last lines of its output are below. You can also copy the command and run it in a terminal. | Cài đặt không thành công. Các dòng cuối của kết quả hiển thị bên dưới. Cũng có thể sao chép lệnh và chạy trong terminal. |
| `set.install.err.timeout` | The installation took too long and was stopped. | Cài đặt mất quá lâu nên đã bị dừng. |
| `set.install.err.spawn` | The installer could not be started. Copy the command and run it in a terminal instead. | Không khởi chạy được trình cài đặt. Hãy sao chép lệnh và chạy trong terminal. |
| `set.install.err.busy` | Another installation is already running. | Một lượt cài đặt khác đang chạy. |
| `set.install.err.unknown` | The installation could not be done from the app. Copy the command and run it in a terminal instead. | Không thể cài đặt từ ứng dụng. Hãy sao chép lệnh và chạy trong terminal. |
| `set.install.nonpm` | npm was not found, so the app cannot install this for you. Install Node.js (nodejs.org) first, or copy the command and run it yourself. | Không tìm thấy npm nên ứng dụng không thể cài giúp. Hãy cài Node.js (nodejs.org) trước, hoặc sao chép lệnh và tự chạy. |
| `set.install.notfound` | The installer finished, but the program was not found yet. Restart the app, or set its path under Advanced, then press Re-check. | Trình cài đặt đã chạy xong nhưng chưa tìm thấy chương trình. Hãy khởi động lại ứng dụng, hoặc đặt đường dẫn trong mục Nâng cao, rồi nhấn Kiểm tra lại. |
| `set.install.copied` | Command copied and the install page opened in your browser: | Đã sao chép lệnh và mở trang cài đặt trong trình duyệt: |
| `set.install.copyfail` | Could not copy automatically. Select this command and copy it by hand: | Không sao chép tự động được. Hãy chọn lệnh này và tự sao chép: |
| `set.install.openfail` | Could not open the browser. Open this page yourself: {url} | Không mở được trình duyệt. Hãy tự mở trang này: {url} |
| `src.label.sys` | System audio | Âm thanh hệ thống |
| `src.label.mic` | Microphone | Micrô |
| `theme.to.light` | Switch to light mode | Chuyển sang giao diện sáng |
| `theme.to.dark` | Switch to dark mode | Chuyển sang giao diện tối |
| `rec.perm.todo` | Open System Settings, switch Sayboth on, then click Start again. | Mở Cài đặt hệ thống, bật Sayboth, rồi nhấn Bắt đầu lại. |
| `rec.perm.todo.win` | Open Settings, switch on microphone access for desktop apps, then click Start again. | Mở Cài đặt, bật quyền truy cập micrô cho ứng dụng trên máy tính, rồi nhấn Bắt đầu lại. |
| `ses.lines.one` | {n} line | {n} dòng |
| `ses.meta.label` | Date, duration, target language, lines | Ngày, thời lượng, ngôn ngữ đích, số dòng |
| `ses.empty.cta` | Start your first session | Bắt đầu phiên đầu tiên |
| `cl.title` | Get ready in 3 steps | Chuẩn bị xong trong 3 bước |
| `cl.key` | Soniox key | Khóa Soniox |
| `cl.key.ok` | Saved | Đã lưu |
| `cl.key.add` | Add key | Thêm khóa |
| `cl.perm` | Permissions | Quyền |
| `cl.perm.ok` | Granted | Đã cấp |
| `cl.src` | Audio source | Nguồn âm thanh |
| `cl.src.ok` | On | Bật |
| `cl.go` | Ready, let us go | Sẵn sàng, bắt đầu thôi |
| `cl.wait` | Finish the steps above to continue. | Hoàn tất các bước ở trên để tiếp tục. |
| `cl.src.off` | Off | Tắt |
| `ask.fab.open` | Ask AI | Hỏi AI |
| `ask.fab.busy` | Ask AI (answering...) | Hỏi AI (đang trả lời...) |
| `ask.fab.ready` | Ask AI (new answer) | Hỏi AI (có câu trả lời mới) |
| `ask.pop.title` | Ask AI | Hỏi AI |
| `ask.pop.minimize` | Minimise | Thu nhỏ |
| `ask.pop.restore` | Restore | Khôi phục |
| `ask.pop.close` | Close (Esc) | Đóng (Esc) |
| `ask.pop.answering` | Answering... | Đang trả lời... |
| `ask.pop.ready` | New answer | Câu trả lời mới |
| `ask.pop.nokey.input` | Add an API key to ask | Thêm khóa API để hỏi |
| `ask.pop.switch.wait` | Answering now. Switching to the other recording when the answer is done. | Đang trả lời. Sẽ chuyển sang bản ghi kia khi trả lời xong. |
| `ask.pop.bg` | Still answering in the background | Vẫn đang trả lời ở chế độ nền |
| `set.gen.askfab` | Show the Ask AI button | Hiện nút Hỏi AI |
| `set.gen.askfab.hint` | The round button in the corner of the window. Turn it off and Ask AI only opens from the keyboard shortcut. | Nút tròn ở góc cửa sổ. Khi tắt, Hỏi AI chỉ mở bằng phím tắt. |
| `spk.default` | Speaker {n} | Người nói {n} |
| `spk.code` | S{n} | S{n} |
| `spk.other` | Other speaker | Người nói khác |
| `spk.menu.title` | Speaker | Người nói |
| `spk.rename.label` | Name | Tên |
| `spk.rename.ph` | Speaker name | Tên người nói |
| `spk.rename.save` | Save name | Lưu tên |
| `spk.rename.reset` | Use default name | Dùng tên mặc định |
| `spk.rename.dup` | Another speaker already has this name. | Đã có người nói khác dùng tên này. |
| `spk.rename.long` | Use at most 24 characters, with no control characters. | Tối đa 24 ký tự, không chứa ký tự điều khiển. |
| `spk.rename.scope` | Applies to the whole transcript and its exports. | Áp dụng cho toàn bộ bản ghi lời và các tệp xuất. |
| `spk.rename.count` | {n} / 24 | {n} / 24 |
| `spk.set.title` | Label speakers | Gắn nhãn người nói |
| `spk.set.badge` | Experimental | Thử nghiệm |
| `spk.set.hint` | Tells voices apart and adds a label to each line. Works best with 2 to 4 people and can be wrong when people talk at the same time. | Phân biệt giọng nói và gắn nhãn cho từng dòng. Hiệu quả nhất với 2 đến 4 người, có thể sai khi nhiều người nói cùng lúc. |
| `spk.set.cost` | Accuracy, cost and delay have not been measured yet. Off by default. | Chưa đo độ chính xác, chi phí và độ trễ. Mặc định tắt. |
| `spk.set.locked` | Locked while recording. Stop the session to change it. | Bị khóa khi đang ghi. Dừng phiên để thay đổi. |
| `spk.guess` | {name}? | {name}? |
| `spk.guess.tip` | Short or unclear line: the speaker may be wrong. | Dòng ngắn hoặc không rõ: có thể gắn sai người nói. |
| `spk.fix.menu` | Change speaker for this line | Đổi người nói cho dòng này |
| `spk.fix.following` | Also change the next lines from the same speaker | Đổi luôn các dòng sau của cùng người nói |
| `spk.fix.new` | New speaker | Người nói mới |
| `spk.fix.undo` | Undo | Hoàn tác |
| `spk.fix.restore` | Restore original | Khôi phục bản gốc |
| `spk.fix.done` | Line moved to {name}. | Đã chuyển dòng sang {name}. |
| `spk.fix.edited` | Edited by you | Do bạn chỉnh sửa |
| `spk.merge.action` | Merge with another speaker | Gộp với người nói khác |
| `spk.merge.pick` | Merge {a} into: | Gộp {a} vào: |
| `spk.merge.confirm` | {a} and {b} will show as {b}. You can undo this. | {a} và {b} sẽ hiển thị là {b}. Có thể hoàn tác. |
| `spk.merge.undo` | Split again | Tách lại |
| `spk.merge.hint` | {a} and {b} may be the same person (the connection restarted). Merge them? | {a} và {b} có thể là cùng một người (kết nối bị khởi động lại). Gộp lại? |
| `spk.merge.cycle` | These speakers are already merged the other way round. | Hai người nói này đã được gộp theo chiều ngược lại. |
| `spk.merge.yes` | Merge | Gộp |
| `spk.merge.no` | No | Không |
| `spk.rec.hint.many` | More than 4 voices: labels may be less accurate. | Hơn 4 giọng nói: nhãn có thể kém chính xác. |
| `spk.rec.hint.noisy` | Background noise is high: labels may be less accurate. | Tiếng ồn nền lớn: nhãn có thể kém chính xác. |
| `spk.unavailable` | Speaker labels are unavailable for this part. | Không có nhãn người nói cho đoạn này. |
| `spk.notice.title` | Speaker labels are now available | Đã có nhãn người nói |
| `spk.notice.body` | Each line can show who is speaking. It tells voices apart inside one session; it does not recognise people, and names you give stay on this computer. | Mỗi dòng có thể hiện ai đang nói. Tính năng chỉ phân biệt giọng trong một phiên, không nhận diện người, và tên bạn đặt chỉ lưu trên máy tính này. |
| `spk.notice.on` | Turn on | Bật |
| `spk.notice.off` | Keep off | Giữ tắt |
| `spk.privacy.names` | Speaker names are not sent to Drive, Javis or AI providers unless you turn that on. | Tên người nói không được gửi tới Drive, Javis hay nhà cung cấp AI nếu bạn không bật tùy chọn đó. |
| `spk.privacy.voice` | Voices are compared only inside one session. No voice profile is saved. | Giọng nói chỉ được so sánh trong một phiên. Không lưu hồ sơ giọng nói. |
| `spk.privacy.consent` | Recording a meeting may require everyone's consent where you are. | Ghi âm cuộc họp có thể cần sự đồng ý của mọi người tại nơi bạn ở. |
| `spk.export.note` | Speaker labels were detected automatically and may contain errors. | Nhãn người nói được phát hiện tự động và có thể có sai sót. |
| `spk.minutes.warn` | Speakers were detected automatically and may be wrong. Check the names before sharing. | Người nói được phát hiện tự động và có thể sai. Kiểm tra tên trước khi chia sẻ. |
| `spk.minutes.unknown` | Speaker unknown | Không rõ người nói |
| `spk.minutes.stale` | Speaker names changed after this summary was made. | Tên người nói đã thay đổi sau khi tạo bản tóm tắt này. |
| `spk.minutes.regen` | Create again | Tạo lại |
| `exp.speakernote` | Add a note that speaker labels may contain errors | Thêm ghi chú rằng nhãn người nói có thể có sai sót |
| `seg.set.title` | Group sentences into longer lines | Gộp các câu thành dòng dài hơn |
| `seg.set.hint` | Joins sentences that follow each other into one line on the recording screen and in the subtitle windows. Transcripts and exports still keep one row per sentence. | Nối các câu liền nhau thành một dòng trên màn hình ghi và trong cửa sổ phụ đề. Bản ghi lời và tệp xuất vẫn giữ mỗi câu một hàng. |
| `seg.set.speaker` | A different speaker always starts a new line (when Label speakers is on). | Người nói khác luôn bắt đầu một dòng mới (khi bật Gắn nhãn người nói). |
| `seg.set.pause` | Pause before a new line | Ngắt nghỉ trước dòng mới |
| `seg.set.pause.hint` | A silence longer than this starts a new line. | Khoảng lặng dài hơn mức này sẽ bắt đầu một dòng mới. |
| `seg.set.words` | Most words per line | Số từ tối đa mỗi dòng |
| `seg.set.words.hint` | A line that would pass this limit starts a new one. | Dòng sắp vượt giới hạn này sẽ chuyển sang dòng mới. |
| `seg.set.duration` | Longest time per line | Thời lượng tối đa mỗi dòng |
| `seg.set.duration.hint` | A line that would last longer than this starts a new one. | Dòng sắp dài hơn mức này sẽ chuyển sang dòng mới. |
| `seg.set.seconds` | {n} s | {n} giây |
| `seg.set.wordsn` | {n} words | {n} từ |
| `seg.set.apply` | Changes apply from the next sentence, also while recording. Lines already shown stay as they are. | Thay đổi áp dụng từ câu tiếp theo, kể cả khi đang ghi. Các dòng đã hiển thị giữ nguyên. |
| `exp.speakers` | Include speaker names | Kèm tên người nói |
| `exp.lbl.speakers` | Speakers | Người nói |
| `exp.lbl.speaker` | Speaker | Người nói |
| `err.speakernameinvalid` | That name is not valid. Use at most 24 characters. | Tên không hợp lệ. Dùng tối đa 24 ký tự. |
| `err.speakernameduplicate` | Another speaker already has this name. | Đã có người nói khác dùng tên này. |
| `err.recordinglocked` | This setting is locked while recording. | Cài đặt này bị khóa khi đang ghi. |
| `ask.doc.attach` | Attach a document | Đính kèm tài liệu |
| `ask.doc.menu.upload` | Upload from this computer... | Tải lên từ máy tính này... |
| `ask.doc.menu.saved` | Saved documents ({n}) | Tài liệu đã lưu ({n}) |
| `ask.doc.formats` | PDF, PPTX or DOCX, up to {max} | PDF, PPTX hoặc DOCX, tối đa {max} |
| `ask.doc.privacy` | Documents are converted on this computer. Their text is sent to {provider} with your question while they are attached. | Tài liệu được chuyển đổi trên máy tính này. Nội dung văn bản được gửi tới {provider} cùng câu hỏi khi còn đính kèm. |
| `ask.doc.drop.title` | Drop to attach | Thả để đính kèm |
| `ask.doc.drop.hint` | The answer will use the document together with the transcript. | Câu trả lời sẽ dựa trên tài liệu cùng với bản ghi lời. |
| `ask.doc.greet.hint` | Attach a PDF, PPTX or DOCX and I will answer from it together with the transcript. | Đính kèm PDF, PPTX hoặc DOCX, mình sẽ trả lời dựa trên đó cùng với bản ghi lời. |
| `ask.doc.tray.title` | Documents | Tài liệu |
| `ask.doc.tray.count` | {n} of {max} | {n}/{max} |
| `ask.doc.converting` | Converting to Markdown... | Đang chuyển sang Markdown... |
| `ask.doc.reused` | Already saved, not converted again | Đã lưu từ trước, không chuyển đổi lại |
| `ask.doc.meta.pages.one` | {n} page | {n} trang |
| `ask.doc.meta.pages.other` | {n} pages | {n} trang |
| `ask.doc.meta.slides.one` | {n} slide | {n} slide |
| `ask.doc.meta.slides.other` | {n} slides | {n} slide |
| `ask.doc.meta.chars` | ~{n} characters | ~{n} ký tự |
| `ask.doc.remove` | Remove {name} from this conversation | Gỡ {name} khỏi cuộc trò chuyện này |
| `ask.doc.dismiss` | Dismiss | Bỏ qua |
| `ask.doc.err.type` | This format is not supported. Use PDF, PPTX or DOCX. | Định dạng này chưa được hỗ trợ. Hãy dùng PDF, PPTX hoặc DOCX. |
| `ask.doc.err.size` | This file is too large. The limit is {max}. | Tệp quá lớn. Giới hạn là {max}. |
| `ask.doc.err.max` | At most {n} documents per conversation. | Tối đa {n} tài liệu cho mỗi cuộc trò chuyện. |
| `ask.img.tray_label` | Attached images ({n}/{max}) | Ảnh đính kèm ({n}/{max}) |
| `ask.img.paste_hint` | Press Ctrl+V to paste an image | Nhấn Ctrl+V để dán ảnh |
| `ask.img.preview_alt` | Pasted image {n} | Ảnh đã dán {n} |
| `ask.img.remove` | Remove image {n} | Gỡ ảnh {n} |
| `ask.img.processing` | Preparing image... | Đang chuẩn bị ảnh... |
| `ask.img.too_many` | You can attach up to {max} images per message. | Mỗi tin nhắn đính kèm được tối đa {max} ảnh. |
| `ask.img.too_big` | This image is too large ({size}). The limit is {max}. | Ảnh này quá lớn ({size}). Giới hạn là {max}. |
| `ask.img.total_too_big` | The images together are too large. Remove one or more. | Tổng dung lượng các ảnh quá lớn. Hãy gỡ bớt một hoặc nhiều ảnh. |
| `ask.img.bad_format` | Only PNG and JPEG images can be pasted. | Chỉ dán được ảnh PNG và JPEG. |
| `ask.img.shrunk` | Image reduced to fit ({w}x{h}). | Ảnh đã được thu nhỏ cho vừa ({w}x{h}). |
| `ask.img.read_failed` | Could not read the pasted image. | Không đọc được ảnh đã dán. |
| `ask.img.need_text` | Type a question about the image first. | Hãy nhập câu hỏi về ảnh trước. |
| `ask.img.no_vision` | {provider} cannot read images. Choose another provider or remove the images. | {provider} không đọc được ảnh. Hãy chọn nhà cung cấp khác hoặc gỡ ảnh. |
| `ask.img.no_vision_cli` | Image attachments are not supported with {provider} yet. | {provider} chưa hỗ trợ đính kèm ảnh. |
| `ask.img.expired` | The image is no longer available. Paste it again. | Ảnh không còn khả dụng. Hãy dán lại. |
| `ask.img.consent_title` | Send images to {provider}? | Gửi ảnh tới {provider}? |
| `ask.img.consent_body` | The images you paste are sent to {provider} to answer your question. They may contain private information. They are not saved in the history. | Ảnh bạn dán sẽ được gửi tới {provider} để trả lời câu hỏi. Ảnh có thể chứa thông tin riêng tư. Ảnh không được lưu trong lịch sử. |
| `ask.img.consent_accept` | Agree and send | Đồng ý và gửi |
| `ask.img.consent_revoke` | Revoke image consent | Thu hồi đồng ý gửi ảnh |
| `ask.img.sent_one` | 1 image sent | Đã gửi 1 ảnh |
| `ask.img.sent_many` | {n} images sent | Đã gửi {n} ảnh |
| `ask.img.sent_old` | Not sent again in later messages | Không gửi lại ở các tin nhắn sau |
| `ask.img.capability_yes` | Reads images: yes | Đọc được ảnh: có |
| `ask.img.capability_no` | Reads images: no | Đọc được ảnh: không |
| `ask.img.capability_unknown` | Reads images: depends on the model | Đọc được ảnh: tùy mô hình |
| `ask.img.err.generic` | The image could not be sent. Remove it and try again. | Không gửi được ảnh. Hãy gỡ ảnh và thử lại. |
| `ask.doc.used.one` | Used: transcript and {n} document | Đã dùng: bản ghi lời và {n} tài liệu |
| `ask.doc.used.other` | Used: transcript and {n} documents | Đã dùng: bản ghi lời và {n} tài liệu |
| `ask.doc.chunks` | Used {used} of {total} passages from {name} | Đã dùng {used}/{total} đoạn từ {name} |
| `ask.doc.trunc` | Some document text was left out so the answer fits. Ask about a specific part to bring it in. | Một phần văn bản tài liệu đã bị lược bớt để câu trả lời vừa giới hạn. Hãy hỏi về một phần cụ thể để đưa phần đó vào. |
| `ask.doc.cite` | Open {label} in the document | Mở {label} trong tài liệu |
| `ask.doc.prev.title` | Document preview | Xem trước tài liệu |
| `ask.doc.prev.more` | Show more | Xem thêm |
| `ask.doc.prev.close` | Close preview | Đóng xem trước |
| `ask.doc.prev.loading` | Loading... | Đang tải... |
| `ask.doc.prev.warn` | This is the text the AI received, not the original file. | Đây là văn bản AI nhận được, không phải tệp gốc. |
| `ask.doc.lib.title` | Saved documents | Tài liệu đã lưu |
| `ask.doc.lib.back` | Back to the conversation | Quay lại cuộc trò chuyện |
| `ask.doc.lib.count` | {n} saved | Đã lưu {n} |
| `ask.doc.lib.saved` | Saved on {date} | Lưu ngày {date} |
| `ask.doc.lib.add` | Add | Thêm |
| `ask.doc.lib.added` | Added | Đã thêm |
| `ask.doc.lib.delete` | Delete saved document | Xóa tài liệu đã lưu |
| `ask.doc.lib.confirm.title` | Delete this document? | Xóa tài liệu này? |
| `ask.doc.lib.confirm.body` | It is removed from every conversation and cannot be restored. | Tài liệu sẽ bị gỡ khỏi mọi cuộc trò chuyện và không thể khôi phục. |
| `ask.doc.lib.confirm.yes` | Delete | Xóa |
| `ask.doc.lib.empty` | No saved documents yet. Documents you attach are saved here so you can use them again. | Chưa có tài liệu nào được lưu. Tài liệu bạn đính kèm sẽ được lưu ở đây để dùng lại. |
| `ai.consent.doc.title` | {provider} will receive the text of your documents | {provider} sẽ nhận nội dung văn bản của tài liệu |
| `ai.consent.doc.body` | The text of the attached documents is sent to {provider} with each question. Files are converted on this computer and the original file is not kept. Until you agree, nothing is sent. | Văn bản của các tài liệu đính kèm được gửi tới {provider} cùng mỗi câu hỏi. Tệp được chuyển đổi trên máy tính này và không giữ lại tệp gốc. Khi chưa đồng ý, sẽ không có gì được gửi đi. |
| `ai.consent.doc.cli.body` | The text of the attached documents is sent through the CLI signed in on this computer. Files are converted on this computer and the original file is not kept. Until you agree, nothing is sent. | Văn bản của các tài liệu đính kèm được gửi qua CLI đã đăng nhập trên máy tính này. Tệp được chuyển đổi trên máy tính này và không giữ lại tệp gốc. Khi chưa đồng ý, sẽ không có gì được gửi đi. |
| `ai.err.doc.unsupported` | This format is not supported. Use PDF, PPTX or DOCX. | Định dạng này chưa được hỗ trợ. Hãy dùng PDF, PPTX hoặc DOCX. |
| `ai.err.doc.toolarge` | This file is too large to convert. | Tệp này quá lớn để chuyển đổi. |
| `ai.err.doc.empty` | No text found. This looks like a scanned PDF (only images), so there is nothing to read. | Không tìm thấy văn bản. Có vẻ đây là PDF dạng quét (chỉ có hình ảnh) nên không có gì để đọc. |
| `ai.err.doc.encrypted` | This file is protected by a password. Remove the password and try again. | Tệp này được bảo vệ bằng mật khẩu. Hãy gỡ mật khẩu rồi thử lại. |
| `ai.err.doc.corrupt` | Could not read this file. It may be damaged. | Không đọc được tệp này. Tệp có thể bị hỏng. |
| `ai.err.doc.timeout` | Converting this file took too long and was stopped. | Việc chuyển đổi tệp này mất quá nhiều thời gian nên đã bị dừng. |
| `ai.err.doc.limit` | At most 5 documents per conversation. | Tối đa 5 tài liệu cho mỗi cuộc trò chuyện. |
| `ai.err.doc.missing` | A document is no longer available. Remove it and attach it again. | Có tài liệu không còn khả dụng. Hãy gỡ rồi đính kèm lại. |
| `ai.err.doc.consent` | Agree to send the documents to this AI first. | Hãy đồng ý gửi tài liệu cho AI này trước. |
| `set.doc.title` | AI documents | Tài liệu cho AI |
| `set.doc.hint` | PDF, PPTX and DOCX files are converted to text on this computer. The original file is not kept. | Tệp PDF, PPTX và DOCX được chuyển thành văn bản trên máy tính này. Không giữ lại tệp gốc. |
| `set.doc.chars` | Document text sent per question (characters) | Văn bản tài liệu gửi cho mỗi câu hỏi (ký tự) |
| `set.doc.chars.hint` | Between 5,000 and 200,000. Ollama always uses at most 8,000. | Từ 5.000 đến 200.000. Ollama luôn dùng tối đa 8.000. |
| `set.doc.stats` | {n} saved documents, about {chars} characters | {n} tài liệu đã lưu, khoảng {chars} ký tự |
| `set.doc.consent` | Sending documents to {provider} | Gửi tài liệu tới {provider} |
| `set.doc.consent.on` | Allowed | Đã cho phép |
| `set.doc.consent.off` | Not allowed yet | Chưa cho phép |
| `set.doc.revoke` | Withdraw | Thu hồi |
| `set.img.consent` | Image consent: {provider} | Đồng ý gửi ảnh: {provider} |
| `set.img.consent.on` | Granted | Đã đồng ý |
| `set.img.consent.off` | Not granted | Chưa đồng ý |
| `ask.doc.prev.start` | Show from the beginning | Xem từ đầu |
| `ask.info` | Privacy and provider terms | Quyền riêng tư và điều khoản của nhà cung cấp |
| `ask.info.todo` | needs your attention | cần bạn chú ý |
| `ask.model.short.codex` | ChatGPT / Codex | ChatGPT / Codex |
| `ask.model.short.claude` | Claude | Claude |
| `ask.doc.line.show` | Show all documents | Hiện tất cả tài liệu |
| `ask.doc.short.pages` | {n} pp | {n} tr |
| `ask.doc.short.slides` | {n} sl | {n} sl |
| `ask.doc.short.chars` | ~{n} chars | ~{n} ký tự |
| `ask.doc.waiting` | Waiting for your agreement | Đang chờ bạn đồng ý |
| `ask.clear.confirm.title` | Clear this chat history? | Xóa lịch sử trò chuyện này? |
| `ask.clear.confirm.body` | All messages in this conversation will be deleted. This cannot be undone. | Mọi tin nhắn trong cuộc trò chuyện này sẽ bị xóa. Không thể hoàn tác. |
| `ask.clear.confirm.ok` | Clear | Xóa |
| `ask.clear.done` | Chat history cleared | Đã xóa lịch sử trò chuyện |
| `set.sc.a.maintoggle` | Show or hide this window | Hiện hoặc ẩn cửa sổ này |
| `set.sc.a.screenshottranslate` | Translate a screenshot | Dịch ảnh chụp màn hình |
| `set.sc.needmod2` | Letters and digits need at least two modifier keys (for example ⌘⌥K). | Chữ cái và chữ số cần ít nhất hai phím bổ trợ (ví dụ ⌘⌥K). |
| `set.sc.reserved` | The system reserves that combination. Choose a different one. | Hệ thống đã dành riêng tổ hợp này. Hãy chọn tổ hợp khác. |
| `set.sc.clear` | Clear | Xóa |
| `set.sc.unassigned` | Not set | Chưa đặt |
| `set.sc.unassigned.hint` | Not set. Press Change to choose a key. | Chưa đặt. Nhấn Thay đổi để chọn phím. |
| `set.sc.takeover` | Use it here and clear it there | Dùng ở đây và xóa ở chỗ kia |
| `set.sc.resetall` | Restore all defaults | Khôi phục tất cả mặc định |
| `set.sc.resetall.hint` | Put every shortcut back to its original key. | Đặt mọi phím tắt về phím ban đầu. |
| `set.sc.resetall.confirm` | Restore every shortcut to its default? | Khôi phục mọi phím tắt về mặc định? |
| `set.sc.resetall.yes` | Restore | Khôi phục |
| `set.gen.askshare` | Show Ask AI when sharing the screen | Hiện Hỏi AI khi chia sẻ màn hình |
| `set.gen.askshare.hint` | Off by default: the Ask AI window is hidden from screenshots and screen sharing. | Mặc định tắt: cửa sổ Hỏi AI bị ẩn khỏi ảnh chụp màn hình và khi chia sẻ màn hình. |
| `set.gen.askpos` | Ask AI window position | Vị trí cửa sổ Hỏi AI |
| `set.gen.askpos.hint` | Bring the window back to the bottom-right corner if it ended up off screen. | Đưa cửa sổ về góc dưới bên phải nếu nó bị lạc ra ngoài màn hình. |
| `set.gen.askpos.btn` | Reset position | Đặt lại vị trí |
| `set.gen.askpos.done` | Position reset | Đã đặt lại vị trí |
| `notice.generic` | Something needs your attention. | Có việc cần bạn chú ý. |
| `notice.close` | Close notice | Đóng thông báo |
| `set.javis.intro` | Send the live transcript and translation to your Javis so you can ask about the last minutes from Zalo. | Gửi bản ghi lời và bản dịch trực tiếp tới Javis của bạn để có thể hỏi về những phút vừa rồi từ Zalo. |
| `set.javis.address` | Javis address | Địa chỉ Javis |
| `set.javis.address.hint` | For example https://javis.example.com | Ví dụ https://javis.example.com |
| `set.javis.hook` | Hook ID | Hook ID |
| `set.javis.token` | Token | Token |
| `set.javis.token.saved` | Token saved in the system keychain | Token đã lưu trong Keychain của hệ thống |
| `set.javis.token.note` | The token is stored only in the Keychain and is never shown again. | Token chỉ được lưu trong Keychain và sẽ không hiển thị lại. |
| `set.javis.brain` | Target brain | Brain đích |
| `set.javis.brain.note` | The brain is set by the hook on the Javis side. | Brain được thiết lập bởi hook phía Javis. |
| `set.javis.live` | Live sync | Đồng bộ trực tiếp |
| `set.javis.live.locked` | Fill in the address, hook ID and token first. | Hãy điền địa chỉ, hook ID và token trước. |
| `set.javis.interval` | Send every (seconds) | Gửi mỗi (giây) |
| `set.javis.interval.range` | Between 5 and 60 seconds. | Từ 5 đến 60 giây. |
| `set.javis.test.ok` | Connected. Token accepted. | Đã kết nối. Token được chấp nhận. |
| `set.javis.test.fail.auth` | The token was rejected. | Token bị từ chối. |
| `set.javis.test.fail.net` | Could not reach the server. | Không kết nối được tới máy chủ. |
| `set.javis.status.last` | Last push | Lần gửi gần nhất |
| `set.javis.status.pending` | Waiting: {n} blocks | Đang chờ: {n} khối |
| `set.javis.status.off` | Live sync is off | Đồng bộ trực tiếp đang tắt |
| `set.javis.status.idle` | Ready | Sẵn sàng |
| `set.javis.status.pushing` | Sending... | Đang gửi... |
| `set.javis.status.backfill` | Sending the part already recorded: {k} of {n} blocks | Đang gửi phần đã ghi: {k}/{n} khối |
| `set.javis.status.waitingnetwork` | Waiting for network | Đang chờ mạng |
| `set.javis.retry` | Retry now | Thử lại ngay |
| `set.javis.disconnect` | Disconnect | Ngắt kết nối |
| `set.javis.disconnect.confirm` | Remove the token and stop sending? Files already saved in the brain are kept. | Xóa token và ngừng gửi? Các tệp đã lưu trong brain vẫn được giữ. |
| `set.javis.sendtitle` | Do not send the session title | Không gửi tiêu đề phiên |
| `set.javis.insecure` | Not encrypted: data travels in clear text. | Không mã hóa: dữ liệu truyền ở dạng văn bản thường. |
| `set.javis.insecure.confirm` | This address does not use HTTPS. Continue only on a network you trust. | Địa chỉ này không dùng HTTPS. Chỉ tiếp tục trên mạng bạn tin cậy. |
| `set.javis.err.unauthorized` | Token rejected | Token bị từ chối |
| `set.javis.err.unreachable` | Server unreachable | Không kết nối được máy chủ |
| `set.javis.err.timeout` | The server took too long | Máy chủ phản hồi quá lâu |
| `set.javis.err.ratelimited` | Too many requests, waiting | Quá nhiều yêu cầu, đang chờ |
| `set.javis.err.toolarge` | Block too large, splitting | Khối quá lớn, đang chia nhỏ |
| `set.javis.err.unavailable` | Server unavailable | Máy chủ không khả dụng |
| `set.javis.err.queueoverflow` | The queue was full, oldest blocks dropped | Hàng đợi đã đầy, các khối cũ nhất đã bị bỏ |
| `javis.consent.title` | Send live content to Javis? | Gửi nội dung trực tiếp tới Javis? |
| `javis.consent.data` | What is sent: the original sentences, their translation, times, the session title and speaker labels. | Nội dung được gửi: các câu gốc, bản dịch, mốc thời gian, tiêu đề phiên và nhãn người nói. |
| `javis.consent.where` | Where it goes: only to the address you entered, saved as files in the selected brain. | Nơi nhận: chỉ địa chỉ bạn đã nhập, lưu thành tệp trong brain đã chọn. |
| `javis.consent.not` | Not sent: audio, screenshots or attached documents. | Không gửi: âm thanh, ảnh chụp màn hình hay tài liệu đính kèm. |
| `javis.consent.stt` | Speech recognition and translation still go only through Soniox. | Nhận dạng giọng nói và dịch vẫn chỉ đi qua Soniox. |
| `javis.consent.speakers` | Speaker names are sent only if you turned on "send speaker names". | Tên người nói chỉ được gửi nếu bạn bật "Gửi tên người nói". |
| `javis.consent.legal` | You are responsible for having permission from the people being recorded. | Bạn chịu trách nhiệm về việc có sự cho phép của những người được ghi âm. |
| `javis.consent.agree` | Agree and turn on | Đồng ý và bật |
| `javis.consent.decline` | Not now | Để sau |
| `set.javis.save` | Save | Lưu |
| `set.javis.token.ph` | Paste the token | Dán token |
| `set.javis.token.replace` | Replace token | Thay token |
| `set.javis.hook.hint` | The hook ID from your Javis, for example recorder-live. | Hook ID lấy từ Javis của bạn, ví dụ recorder-live. |
| `set.javis.block` | Block length (minutes) | Độ dài khối (phút) |
| `set.javis.block.range` | Between 10 and 60 minutes. Each block becomes one file in the brain. | Từ 10 đến 60 phút. Mỗi khối trở thành một tệp trong brain. |
| `set.javis.names` | Send speaker names | Gửi tên người nói |
| `set.javis.names.hint` | Same choice as on the Google Drive tab. Off by default: only Speaker 1, 2 and so on are sent. | Cùng lựa chọn với tab Google Drive. Mặc định tắt: chỉ gửi Người nói 1, 2 và tương tự. |
| `set.javis.test.fail.other` | The connection test failed. | Kiểm tra kết nối không thành công. |
| `set.javis.queue` | Blocks | Khối |
| `set.javis.queue.empty` | Nothing waiting. | Không có gì đang chờ. |
| `set.javis.queue.lines` | {n} lines | {n} dòng |
| `set.javis.blk.dirty` | Waiting | Đang chờ |
| `set.javis.blk.inflight` | Sending | Đang gửi |
| `set.javis.blk.waitingnetwork` | Waiting for network | Đang chờ mạng |
| `set.javis.blk.failed` | Failed | Thất bại |
| `set.javis.blk.delivered` | Received by Javis | Javis đã nhận |
| `set.javis.err.hooknotfound` | Hook not found at this address | Không tìm thấy hook tại địa chỉ này |
| `set.javis.err.rejected` | Javis rejected the data | Javis đã từ chối dữ liệu |
| `set.javis.err.urlinvalid` | The address is not valid | Địa chỉ không hợp lệ |
| `set.javis.err.hookinvalid` | The hook ID is not valid | Hook ID không hợp lệ |
| `set.javis.err.insecureurl` | Use https, or confirm a trusted local network first | Hãy dùng https, hoặc xác nhận mạng nội bộ tin cậy trước |
| `set.javis.err.intervalinvalid` | The interval must be between 5 and 60 seconds | Chu kỳ gửi phải từ 5 đến 60 giây |
| `set.javis.err.blockinvalid` | The block length must be between 10 and 60 minutes | Độ dài khối phải từ 10 đến 60 phút |
| `set.javis.err.consentrequired` | Agree to the consent notice first | Hãy đồng ý với thông báo trước |
| `set.javis.err.notoken` | Add the token first | Hãy thêm token trước |
| `set.javis.err.notconfigured` | Fill in the address and hook ID first | Hãy điền địa chỉ và hook ID trước |
| `set.javis.err.storage` | Could not read or write local settings | Không đọc hoặc ghi được cài đặt cục bộ |
| `set.javis.err.keychain` | The system keychain refused the token | Keychain của hệ thống từ chối token |
| `set.javis.err.generic` | Something went wrong with the Javis sync | Đồng bộ với Javis gặp sự cố |
| `ask.ses.menu` | Add sessions | Thêm phiên |
| `ask.ses.picker.title` | Add sessions to this chat | Thêm phiên vào cuộc trò chuyện này |
| `ask.ses.search` | Search by title | Tìm theo tiêu đề |
| `ask.ses.range.today` | Today | Hôm nay |
| `ask.ses.range.d7` | Last 7 days | 7 ngày qua |
| `ask.ses.range.d30` | Last 30 days | 30 ngày qua |
| `ask.ses.range.all` | All time | Mọi lúc |
| `ask.ses.date.from` | From | Từ |
| `ask.ses.date.to` | To | Đến |
| `ask.ses.date.pick_from` | Choose start date | Chọn ngày bắt đầu |
| `ask.ses.date.pick_to` | Choose end date | Chọn ngày kết thúc |
| `ask.ses.date.custom` | Custom range | Khoảng tùy chọn |
| `ask.ses.date.clear` | Clear dates | Xóa ngày |
| `ask.ses.date.err_invalid` | Enter a valid date | Hãy nhập ngày hợp lệ |
| `ask.ses.date.err_order` | The start date is after the end date | Ngày bắt đầu sau ngày kết thúc |
| `ask.ses.none` | No sessions found | Không tìm thấy phiên nào |
| `ask.ses.found` | {n} sessions found | Tìm thấy {n} phiên |
| `ask.ses.sel.all` | Select all in results | Chọn tất cả kết quả |
| `ask.ses.sel.clear` | Clear selection | Bỏ chọn |
| `ask.ses.sel.count` | {n} of {max} selected | Đã chọn {n}/{max} |
| `ask.ses.sel.capped` | Selected {n} of {max}. {m} more results were not added because the limit is {max}. | Đã chọn {n}/{max}. {m} kết quả nữa chưa được thêm vì giới hạn là {max}. |
| `ask.ses.update` | Update | Cập nhật |
| `ask.ses.current` | Current session | Phiên hiện tại |
| `ask.ses.empty` | No text yet | Chưa có văn bản |
| `ask.ses.live` | Recording | Đang ghi |
| `ask.ses.max` | Up to {n} other sessions per chat. | Tối đa {n} phiên khác cho mỗi cuộc trò chuyện. |
| `ask.ses.confirm` | Add ({n}) | Thêm ({n}) |
| `ask.ses.remove` | Remove {name} | Gỡ {name} |
| `ask.ses.strip` | Sessions sent to {provider}: {list} | Các phiên gửi tới {provider}: {list} |
| `ask.ses.strip.local` | Sessions are processed on this device. | Các phiên được xử lý trên thiết bị này. |
| `ask.ses.used.one` | Used {n} session | Đã dùng {n} phiên |
| `ask.ses.used.other` | Used {n} sessions | Đã dùng {n} phiên |
| `ask.ses.lines` | Used {used}/{total} lines from {name} | Đã dùng {used}/{total} dòng từ {name} |
| `ask.ses.trunc` | Only part of the sessions was used | Chỉ dùng một phần của các phiên |
| `ask.ses.deleted` | {name} (deleted) | {name} (đã xóa) |
| `ask.ses.cite` | Open {label} | Mở {label} |
| `ask.ses.big` | Context is large; remove a session or document if answers get slow or fail. | Ngữ cảnh quá lớn: hãy gỡ bớt phiên hoặc tài liệu nếu câu trả lời chậm hoặc lỗi. |
| `ai.consent.ses.title` | Send other sessions to {provider}? | Gửi các phiên khác tới {provider}? |
| `ai.consent.ses.body` | The selected sessions (titles, text and translations) will be sent in parts to {provider} each time you ask. Speaker names are not sent unless you turn that on in Settings. | Các phiên đã chọn (tiêu đề, văn bản và bản dịch) sẽ được gửi theo từng phần tới {provider} mỗi lần bạn hỏi. Tên người nói không được gửi trừ khi bạn bật trong Cài đặt. |
| `ai.consent.ses.cli.body` | The selected sessions will be passed to your signed-in {provider} tool, which sends them to its service. | Các phiên đã chọn sẽ được chuyển cho công cụ {provider} đã đăng nhập của bạn, và công cụ này gửi tới dịch vụ của nó. |
| `settings.ses.budget` | Text budget for other sessions (characters) | Giới hạn văn bản cho các phiên khác (ký tự) |
| `settings.ses.revoke` | Revoke consent for other sessions | Thu hồi đồng ý cho các phiên khác |
| `settings.ses.names` | Send speaker names to AI providers | Gửi tên người nói cho nhà cung cấp AI |
| `settings.ses.names.warn` | Speaker names will be sent to the provider you choose. | Tên người nói sẽ được gửi tới nhà cung cấp bạn chọn. |
| `settings.ses.names.confirm` | Turn on | Bật |
| `ai.err.ses_consent_required` | Allow sending other sessions to this provider first. | Hãy cho phép gửi các phiên khác tới nhà cung cấp này trước. |
| `ai.err.ses_limit_reached` | Up to 3 other sessions per chat. | Tối đa 3 phiên khác cho mỗi cuộc trò chuyện. |
| `ai.err.ses_missing` | This session no longer exists. | Phiên này không còn tồn tại. |
| `ai.err.chip_no_content` | There is nothing in this chip's time window yet, so nothing was sent. | Khoảng thời gian của nút gợi ý này chưa có nội dung nên chưa gửi gì. |
| `ai.err.ses_empty` | This session has no text yet; it was not sent. | Phiên này chưa có văn bản nên chưa được gửi. |
| `ai.err.ses_self` | This is the session already open. | Đây là phiên đang mở. |
| `ai.err.context_too_long` | The context is too long for this provider. Remove a session or document and try again. | Ngữ cảnh quá dài đối với nhà cung cấp này. Hãy gỡ bớt phiên hoặc tài liệu rồi thử lại. |
| `ai.err.javis_forbidden` | Javis refused this token for this action. Check the token in Settings. | Javis từ chối token này cho thao tác này. Hãy kiểm tra token trong Cài đặt. |
| `ai.err.javis_agent_not_found` | Javis does not know the agent set in Settings. Clear the agent field or fix its name. | Javis không nhận ra agent đã đặt trong Cài đặt. Hãy xóa trường agent hoặc sửa lại tên. |
| `ai.err.javis_wrong_brain` | Javis answered from a different brain than the one you chose. Nothing was shown or saved. | Javis đã trả lời từ một brain khác với brain đã chọn. Không có gì được hiển thị hay lưu lại. |
| `ai.err.javis_timeout` | Javis took too long to answer. Try again. | Javis trả lời quá lâu. Hãy thử lại. |
| `ai.err.javis_connection_lost` | The connection to Javis dropped before the answer arrived. | Kết nối tới Javis bị ngắt trước khi có câu trả lời. |
| `ai.err.javis_server_error` | Javis reported an error while answering. | Javis báo lỗi khi đang trả lời. |
| `ai.err.javis_busy` | This chat is still waiting for an answer from Javis. | Cuộc trò chuyện này vẫn đang chờ Javis trả lời. |
| `ai.err.javis_turn_limit` | Too many questions to Javis in the last minute. Wait a moment. | Đã gửi quá nhiều câu hỏi tới Javis trong phút vừa qua. Hãy chờ một lát. |
| `ai.err.javis_no_images` | Javis only receives text. Remove the images and try again. | Javis chỉ nhận văn bản. Hãy bỏ hình ảnh rồi thử lại. |
| `ai.err.javis_no_other_sessions` | Other sessions cannot be sent to Javis. Remove them and try again. | Không thể gửi các phiên khác tới Javis. Hãy bỏ chúng ra rồi thử lại. |
| `ai.err.javis_no_brain` | Choose a brain for Javis in Settings first. | Hãy chọn brain cho Javis trong Cài đặt trước. |
| `ai.err.javis_not_configured` | Set the Javis address and token in Settings first. | Hãy nhập địa chỉ và token của Javis trong Cài đặt trước. |
| `ai.err.javis_url_insecure` | Use https for a Javis address outside this computer or your local network. | Hãy dùng https cho địa chỉ Javis nằm ngoài máy này hoặc mạng nội bộ của bạn. |
| `ai.err.javis_url_invalid` | This Javis address is not valid. | Địa chỉ Javis này không hợp lệ. |
| `ai.err.javis_lan_confirm_required` | Confirm that this local network address is your own Javis. | Hãy xác nhận địa chỉ mạng nội bộ này là Javis của chính bạn. |
| `ai.err.javis_ack_required` | Confirm that this token can reach every brain of that Javis. | Hãy xác nhận token này có thể truy cập mọi brain của Javis đó. |
| `ai.err.javis_token_format` | This does not look like a Javis chat token. | Đây không giống token trò chuyện của Javis. |
| `ai.err.javis_token_same_as_sync` | This is the sync token. Use a separate chat token. | Đây là token đồng bộ. Hãy dùng một token trò chuyện riêng. |
| `ai.err.javis_brain_duplicate` | This brain path is already in the list. | Đường dẫn brain này đã có trong danh sách. |
| `ai.err.javis_brain_path_invalid` | Enter the full path of the brain folder on the Javis computer. | Hãy nhập đường dẫn đầy đủ của thư mục brain trên máy chạy Javis. |
| `ai.err.javis_brain_limit_reached` | You can keep up to 10 brains. | Bạn có thể giữ tối đa 10 brain. |
| `ai.err.javis_message_too_long` | The question and its data are too long for Javis. Shorten them and try again. | Câu hỏi và dữ liệu đi kèm quá dài đối với Javis. Hãy rút gọn rồi thử lại. |
| `set.javis.ask.title` | Ask Javis | Hỏi Javis |
| `set.javis.ask.intro` | Let the AI chat call your Javis with a chat-access token. Use a token different from the live sync. | Cho phép trò chuyện AI gọi Javis của bạn bằng token truy cập trò chuyện. Hãy dùng token khác với token đồng bộ trực tiếp. |
| `set.javis.ask.addr` | Javis server address | Địa chỉ máy chủ Javis |
| `set.javis.ask.addr_http` | Use https://, or a local address you confirm. | Dùng https://, hoặc một địa chỉ nội bộ mà bạn xác nhận. |
| `set.javis.ask.lan_confirm` | This address is on your local network and the traffic is not encrypted. Use it anyway? | Địa chỉ này nằm trong mạng nội bộ và dữ liệu không được mã hóa. Vẫn dùng? |
| `set.javis.ask.lan_use` | Use anyway | Vẫn dùng |
| `set.javis.ask.lan_tag` | Local, not encrypted | Nội bộ, không mã hóa |
| `set.javis.ask.token` | Ask token | Token Hỏi AI |
| `set.javis.ask.token_ph` | Paste the token here | Dán token vào đây |
| `set.javis.ask.token_none` | No token saved | Chưa lưu token |
| `set.javis.ask.token_saved` | Token saved | Đã lưu token |
| `set.javis.ask.token_save` | Save token | Lưu token |
| `set.javis.ask.token_remove` | Remove token | Xóa token |
| `set.javis.ask.token_bad` | Not a Javis API token. | Không phải token API của Javis. |
| `set.javis.ask.diff_token` | Use a different token for Ask. | Dùng token khác cho Hỏi AI. |
| `set.javis.ask.token_guide` | Create a chat-access token in Javis. Do not use a full-access or sync token. Anyone with this token can ask any brain. | Tạo token truy cập trò chuyện trong Javis. Không dùng token toàn quyền hoặc token đồng bộ. Ai có token này đều có thể hỏi mọi brain. |
| `set.javis.ask.rotate` | If this token was ever shared in a chat or a document, create a new one in Javis and replace it here. | Nếu token này từng được chia sẻ trong cuộc trò chuyện hoặc tài liệu, hãy tạo token mới trong Javis và thay vào đây. |
| `set.javis.ask.all_brains` | This token can open every brain on this Javis server, not only the one you choose here. | Token này có thể mở mọi brain trên máy chủ Javis này, không chỉ brain bạn chọn ở đây. |
| `set.javis.ask.all_brains_ok` | I understand | Tôi đã hiểu |
| `set.javis.ask.save_title` | Save this token? | Lưu token này? |
| `set.javis.ask.cancel` | Cancel | Hủy |
| `set.javis.ask.brain` | Brain | Brain |
| `set.javis.ask.brain_add` | Add a brain | Thêm brain |
| `set.javis.ask.brain_label` | Name | Tên |
| `set.javis.ask.brain_path` | Full folder path of the brain | Đường dẫn thư mục đầy đủ của brain |
| `set.javis.ask.brain_short` | Enter the full folder path of the Javis brain. A short name such as EMBA is not accepted. | Hãy nhập đường dẫn thư mục đầy đủ của brain Javis. Tên ngắn như EMBA không được chấp nhận. |
| `set.javis.ask.brain_none` | No brain added yet. Add one to use Ask Javis. | Chưa thêm brain nào. Hãy thêm một brain để dùng Hỏi Javis. |
| `set.javis.ask.brain_default` | Default | Mặc định |
| `set.javis.ask.brain_make_default` | Make default | Đặt làm mặc định |
| `set.javis.ask.brain_edit` | Edit | Sửa |
| `set.javis.ask.brain_delete` | Delete | Xóa |
| `set.javis.ask.brain_save` | Save | Lưu |
| `set.javis.ask.brain_dup` | This brain is already in the list. | Brain này đã có trong danh sách. |
| `set.javis.ask.brain_limit` | You can add up to 10 brains. | Bạn có thể thêm tối đa 10 brain. |
| `set.javis.ask.brain_st.unverified` | Not verified | Chưa xác minh |
| `set.javis.ask.brain_st.verified` | Verified | Đã xác minh |
| `set.javis.ask.agent` | Agent (optional) | Agent (tùy chọn) |
| `set.javis.ask.project` | Project (optional) | Dự án (tùy chọn) |
| `set.javis.ask.empty_ph` | Leave empty | Để trống |
| `set.javis.ask.agent_guide` | Optional. Leave empty to use the default agent. For safer use, create a separate agent in Javis with limited access and enter its name here. | Tùy chọn. Để trống để dùng agent mặc định. Để an toàn hơn, hãy tạo một agent riêng trong Javis với quyền truy cập hạn chế và nhập tên agent đó vào đây. |
| `set.javis.ask.test` | Test connection | Kiểm tra kết nối |
| `set.javis.ask.testing` | Testing | Đang kiểm tra |
| `set.javis.ask.test_wait` | Try again in {s} s | Thử lại sau {s} giây |
| `set.javis.ask.connected` | Connected (Javis {version}) | Đã kết nối (Javis {version}) |
| `set.javis.ask.connected_nov` | Connected, version unknown | Đã kết nối, không rõ phiên bản |
| `set.javis.ask.checked` | Checked {time} | Đã kiểm tra {time} |
| `set.javis.ask.need_setup` | Enter the address, save a token and add a brain to enable these buttons. | Nhập địa chỉ, lưu token và thêm một brain để bật các nút này. |
| `set.javis.ask.verify_title` | Verify this brain? | Xác minh brain này? |
| `ask.jv.consent.verify` | Verify brain sends one fixed message with no meeting data. Javis will log it in its own history. | Xác minh brain sẽ gửi một tin nhắn cố định, không chứa dữ liệu cuộc họp. Javis sẽ ghi tin nhắn đó vào lịch sử riêng của nó. |
| `ask.jv.verifying` | Verifying brain | Đang xác minh brain |
| `ask.jv.brand` | Javis | Javis |
| `set.javis.ask.addr_ph` | https://javis.example.com | https://javis.example.com |
| `ask.jv.name` | Javis (your assistant) | Javis (trợ lý của bạn) |
| `ask.jv.runs_on` | Runs on your Javis, not on this device | Chạy trên Javis của bạn, không chạy trên thiết bị này |
| `ask.jv.slow` | Answers may take longer | Câu trả lời có thể lâu hơn |
| `ask.jv.text_only` | Javis answers text only here. Images and files are not sent. | Ở đây Javis chỉ trả lời bằng văn bản. Hình ảnh và tệp không được gửi. |
| `ask.jv.no_streaming` | Javis sends the full answer at once, so you will see “working” until it is ready. | Javis gửi toàn bộ câu trả lời một lần, nên bạn sẽ thấy “đang xử lý” cho đến khi có kết quả. |
| `ask.jv.brain_chip` | Brain: {name} | Brain: {name} |
| `ask.jv.agent_tag` | Agent: {slug} | Agent: {slug} |
| `ask.jv.sent` | Sent to Javis | Đã gửi tới Javis |
| `ask.jv.working` | Javis is working | Javis đang xử lý |
| `ask.jv.status_line` | Javis is working: {content} | Javis đang xử lý: {content} |
| `ask.jv.still_working` | Still working | Vẫn đang xử lý |
| `ask.jv.cancel_wait` | Cancel waiting | Ngừng chờ |
| `ask.jv.cancel_note` | Javis may still be working on it. | Javis có thể vẫn đang xử lý yêu cầu này. |
| `ask.jv.cancelled` | Cancelled | Đã hủy |
| `ask.jv.timeout` | Javis did not answer in time | Javis không trả lời kịp thời |
| `ask.jv.retry` | Try again | Thử lại |
| `ask.jv.lost` | The connection to Javis was lost. Javis may have handled the previous request. | Mất kết nối tới Javis. Javis có thể đã xử lý yêu cầu trước đó. |
| `ask.jv.from_brain` | From the Javis brain, not from the transcript | Từ brain của Javis, không phải từ bản ghi lời |
| `ask.jv.brain_ok` | Brain confirmed: {name} | Đã xác nhận brain: {name} |
| `ask.jv.wrong_brain` | Javis answered from a different brain: {path} | Javis đã trả lời từ một brain khác: {path} |
| `ask.jv.wrong_brain_tag` | Wrong brain | Sai brain |
| `ask.jv.brain_unconfirmed` | Could not confirm which brain answered. | Không xác nhận được brain nào đã trả lời. |
| `ask.jv.brain_unconfirmed_tag` | Brain not confirmed | Brain chưa xác nhận |
| `ask.jv.use_brain` | Use this brain | Dùng brain này |
| `ask.jv.verify_brain` | Verify brain | Xác minh brain |
| `ask.jv.verify_first` | Verify first | Xác minh trước |
| `ask.jv.send_anyway` | Send anyway | Vẫn gửi |
| `ask.jv.unverified_msg` | This brain has not been verified. Verify it first, or send anyway. | Brain này chưa được xác minh. Hãy xác minh trước, hoặc vẫn gửi. |
| `ask.jv.no_images` | Javis does not support images here yet. | Javis chưa hỗ trợ hình ảnh ở đây. |
| `ask.jv.no_files` | Javis does not accept files here yet. Only typed text is sent. | Javis chưa nhận tệp ở đây. Chỉ văn bản đã nhập được gửi đi. |
| `ask.img.attach` | Attach image | Đính kèm hình ảnh |
| `ask.jv.setup_needed` | Set up Javis in Settings before you ask. | Hãy thiết lập Javis trong Cài đặt trước khi hỏi. |
| `ask.jv.open_settings` | Open Settings | Mở Cài đặt |
| `ask.jv.one_at_a_time` | Wait for the current answer before asking again. | Hãy chờ câu trả lời hiện tại trước khi hỏi tiếp. |
| `ask.jv.ph` | Ask about this meeting | Hỏi về cuộc họp này |
| `ask.jv.err.network` | Cannot reach Javis. Check the address and your connection. | Không kết nối được tới Javis. Hãy kiểm tra địa chỉ và kết nối mạng. |
| `ask.jv.err.token` | Token rejected (401). Check the token in Settings. | Token bị từ chối (401). Hãy kiểm tra token trong Cài đặt. |
| `ask.jv.err.forbidden` | This token has no chat access. | Token này không có quyền truy cập trò chuyện. |
| `ask.jv.err.rate` | Too many requests. Wait a minute. | Quá nhiều yêu cầu. Hãy chờ một phút. |
| `ask.jv.err.unavailable` | Javis is busy or unavailable. | Javis đang bận hoặc không khả dụng. |
| `ask.jv.err.agent` | Agent or project not found on Javis. | Không tìm thấy agent hoặc dự án trên Javis. |
| `ask.jv.err.stream` | The connection to Javis was lost. | Kết nối tới Javis đã bị ngắt. |
| `ask.jv.consent.title` | Send this to Javis? | Gửi nội dung này tới Javis? |
| `ask.jv.consent.hop1` | Your question and meeting content leave this device and go to the Javis at the address you entered. | Câu hỏi và nội dung cuộc họp của bạn sẽ rời khỏi thiết bị này và đến Javis tại địa chỉ bạn đã nhập. |
| `ask.jv.consent.hop2` | Javis may pass it on to an AI service you chose for Javis. This app cannot see which one. | Javis có thể chuyển tiếp cho một dịch vụ AI mà bạn đã chọn cho Javis. Ứng dụng này không thấy được đó là dịch vụ nào. |
| `ask.jv.consent.session` | Javis may keep this chat in a session and in its memory. | Javis có thể giữ cuộc trò chuyện này trong một phiên và trong bộ nhớ của nó. |
| `ask.jv.consent.brain_path` | Brain used: {path} | Brain sử dụng: {path} |
| `ask.jv.consent.allbrains` | The token you entered can open every brain on this server. | Token bạn đã nhập có thể mở mọi brain trên máy chủ này. |
| `ask.jv.consent.brain` | Javis may add knowledge from your Javis brain to the answer. | Javis có thể thêm kiến thức từ brain Javis của bạn vào câu trả lời. |
| `ask.jv.consent.full_access` | Javis runs each question with the full permissions of the agent it uses and may act on text inside your meeting. | Javis chạy mỗi câu hỏi với toàn bộ quyền của agent mà nó dùng và có thể hành động theo văn bản nằm trong cuộc họp của bạn. |
| `ask.jv.leaves_trace` | Javis keeps its own record of each question in the brain it uses (memory and routing files). Deleting this chat here does not delete it there. | Javis lưu bản ghi riêng cho mỗi câu hỏi trong brain mà nó dùng (tệp bộ nhớ và tệp định tuyến). Xóa cuộc trò chuyện này ở đây không xóa nó ở đó. |
| `ask.jv.session_title` | Chats from this app show in Javis with a title starting [rlt-xxxxxxxx]. | Các cuộc trò chuyện từ ứng dụng này hiện trong Javis với tiêu đề bắt đầu bằng [rlt-xxxxxxxx]. |
| `ask.jv.consent.overlap` | This may duplicate content you already sync to the same Javis. | Nội dung này có thể trùng với nội dung bạn đã đồng bộ tới cùng Javis. |
| `ask.jv.consent.ok` | Send to Javis | Gửi tới Javis |
| `ask.jv.consent.cancel` | Cancel | Hủy |
| `ask.jv.consent.extra` | Also note | Lưu ý thêm |
| `help.model.btn` | How to set up {provider} | Cách thiết lập {provider} |
| `help.model.title` | Set up {provider} | Thiết lập {provider} |
| `help.model.close` | Close | Đóng |
| `help.model.os` | Operating system | Hệ điều hành |
| `help.model.copy` | Copy command: {n} | Sao chép lệnh: {n} |
| `help.model.copied` | Copied | Đã sao chép |
| `help.model.open` | Open in browser | Mở trong trình duyệt |
| `help.model.openfail` | Could not open the browser. Copy the address above. | Không mở được trình duyệt. Hãy sao chép địa chỉ ở trên. |
| `help.model.checked` | Checked against the provider's documentation on 6 December 2026. Pages can change. | Đã đối chiếu với tài liệu của nhà cung cấp vào ngày 6 tháng 12 năm 2026. Các trang có thể thay đổi. |
| `help.model.keymac` | Never share your key with anyone. This app saves it in the macOS Keychain and never shows it again. | Không bao giờ chia sẻ khóa với bất kỳ ai. Ứng dụng này lưu khóa trong Keychain của macOS và không hiển thị lại. |
| `help.model.keywin` | Never share your key with anyone. This app saves it in Windows Credential Manager and never shows it again. | Không bao giờ chia sẻ khóa với bất kỳ ai. Ứng dụng này lưu khóa trong Windows Credential Manager và không hiển thị lại. |
| `help.model.gofield` | Go to the API key field | Đến ô khóa API |
| `help.model.kind.key` | API key | Khóa API |
| `help.model.kind.local` | Local | Cục bộ |
| `help.model.kind.cli` | CLI | CLI |
| `help.model.gemini.s1` | Open Google AI Studio and sign in with a Google account: `aistudio.google.com/apikey` | Mở Google AI Studio và đăng nhập bằng tài khoản Google: `aistudio.google.com/apikey` |
| `help.model.gemini.s2` | If asked, accept the Terms of Service. For a new user, Google creates a default project and key for you. | Nếu được hỏi, hãy chấp nhận Điều khoản dịch vụ. Với người dùng mới, Google tự tạo một dự án và khóa mặc định. |
| `help.model.gemini.s3` | On the API Keys page, click Create API key and pick a project. If you already use Google Cloud, first import your project: Dashboard, Projects, Import projects. | Trên trang API Keys, bấm Create API key và chọn một dự án. Nếu đã dùng Google Cloud, hãy nhập dự án của bạn trước: Dashboard, Projects, Import projects. |
| `help.model.gemini.s4` | Copy the key. If it is marked Unrestricted, Google asks you to restrict it: Add restrictions, Restrict to Gemini API only, Restrict key. | Sao chép khóa. Nếu khóa được đánh dấu Unrestricted, Google sẽ yêu cầu giới hạn: Add restrictions, Restrict to Gemini API only, Restrict key. |
| `help.model.gemini.s5` | In this app open Settings, Translation and AI, find the Google Gemini card, paste the key into API key and click Save key. Then click Test connection. | Trong ứng dụng này, mở Cài đặt, Dịch và AI, tìm thẻ Google Gemini, dán khóa vào ô Khóa API rồi bấm Lưu khóa. Sau đó bấm Kiểm tra kết nối. |
| `help.model.gemini.s6` | New accounts start on the free tier with rate limits; paid use needs billing set up in AI Studio. | Tài khoản mới bắt đầu ở gói miễn phí có giới hạn tốc độ; muốn dùng trả phí cần thiết lập thanh toán trong AI Studio. |
| `help.model.openai.s1` | Open the OpenAI API platform keys page and sign in: `platform.openai.com/api-keys` | Mở trang khóa của nền tảng OpenAI API và đăng nhập: `platform.openai.com/api-keys` |
| `help.model.openai.s2` | Create a new secret key (a project key is fine for personal use). | Tạo một khóa bí mật mới (khóa theo dự án là đủ cho mục đích cá nhân). |
| `help.model.openai.s3` | Copy the key now. OpenAI shows the full key only once. If you lose it, create a new one. | Hãy sao chép khóa ngay. OpenAI chỉ hiển thị khóa đầy đủ một lần. Nếu làm mất, hãy tạo khóa mới. |
| `help.model.openai.s4` | API calls use credits on your OpenAI API account. If requests are refused, add credits on the Billing page. | Các lệnh gọi API sẽ trừ tín dụng trong tài khoản OpenAI API của bạn. Nếu yêu cầu bị từ chối, hãy nạp thêm tín dụng ở trang Billing. |
| `help.model.openai.s5` | In this app open Settings, Translation and AI, find the OpenAI card, paste the key into API key and click Save key. Then click Test connection. | Trong ứng dụng này, mở Cài đặt, Dịch và AI, tìm thẻ OpenAI, dán khóa vào ô Khóa API rồi bấm Lưu khóa. Sau đó bấm Kiểm tra kết nối. |
| `help.model.ollama.s1m` | Download Ollama for macOS from `ollama.com/download` (macOS 14 Sonoma or newer). Open the .dmg, drag Ollama to Applications, then open it. | Tải Ollama cho macOS từ `ollama.com/download` (macOS 14 Sonoma trở lên). Mở tệp .dmg, kéo Ollama vào Applications rồi mở ứng dụng. |
| `help.model.ollama.s2w` | Download OllamaSetup.exe from `ollama.com/download` and run it (Windows 10 22H2 or newer). It installs for your account and needs no administrator rights. | Tải OllamaSetup.exe từ `ollama.com/download` và chạy tệp này (Windows 10 22H2 trở lên). Ollama cài cho tài khoản của bạn và không cần quyền quản trị. |
| `help.model.ollama.s3m` | Open Terminal and run the command below to download the model the app uses by default (about 1 GB). | Mở Terminal và chạy lệnh bên dưới để tải mô hình mà ứng dụng dùng mặc định (khoảng 1 GB). |
| `help.model.ollama.s4w` | Open PowerShell and run the command below to download the model the app uses by default (about 1 GB). | Mở PowerShell và chạy lệnh bên dưới để tải mô hình mà ứng dụng dùng mặc định (khoảng 1 GB). |
| `help.model.ollama.s5` | Keep Ollama running in the background. In this app open Settings, Translation and AI, find Ollama (local), keep the URL and the model name qwen2.5:1.5b, then click Test connection. No key is needed. | Để Ollama chạy nền. Trong ứng dụng này, mở Cài đặt, Dịch và AI, tìm Ollama (local), giữ nguyên URL và tên mô hình qwen2.5:1.5b, rồi bấm Kiểm tra kết nối. Không cần khóa. |
| `help.model.ollama.s6` | Everything runs on this computer. To use another model, download it the same way and type its name in Model name. | Mọi thứ chạy trên máy này. Để dùng mô hình khác, hãy tải theo cách tương tự và nhập tên mô hình đó vào ô Tên mô hình. |
| `help.model.compat.s1` | Install LM Studio from `lmstudio.ai` and download a model inside it. Any server that speaks the OpenAI API works, for example LM Studio. | Cài LM Studio từ `lmstudio.ai` và tải một mô hình trong đó. Mọi máy chủ hỗ trợ OpenAI API đều dùng được, ví dụ LM Studio. |
| `help.model.compat.s2` | In LM Studio open the Developer tab and switch on Start server. Or run the command below in a terminal. | Trong LM Studio, mở tab Developer và bật Start server. Hoặc chạy lệnh bên dưới trong terminal. |
| `help.model.compat.s3` | By default the server listens at `http://localhost:1234` and needs no key. | Mặc định, máy chủ lắng nghe tại `http://localhost:1234` và không cần khóa. |
| `help.model.compat.s4` | In this app open Settings, Translation and AI, find OpenAI-compatible endpoint. Keep Base URL `http://localhost:1234/v1`, click Load models, pick your model (or type its name), then click Test connection. | Trong ứng dụng này, mở Cài đặt, Dịch và AI, tìm OpenAI-compatible endpoint. Giữ Base URL là `http://localhost:1234/v1`, bấm Tải mô hình, chọn mô hình của bạn (hoặc nhập tên), rồi bấm Kiểm tra kết nối. |
| `help.model.compat.s5` | Leave API key empty unless you turned on authentication in LM Studio. If you do use a key, never share it (see the note above). | Để trống khóa API trừ khi bạn đã bật xác thực trong LM Studio. Nếu có dùng khóa, đừng bao giờ chia sẻ (xem lưu ý ở trên). |
| `help.model.compat.s6` | Another server (llama.cpp, vLLM, and so on) uses its own address and port. Read its documentation and put its address in Base URL. | Máy chủ khác (llama.cpp, vLLM, v.v.) dùng địa chỉ và cổng riêng. Hãy đọc tài liệu của nó và điền địa chỉ vào Base URL. |
| `help.model.claude.s1m` | Open Terminal and run the command below to install Claude Code. | Mở Terminal và chạy lệnh bên dưới để cài Claude Code. |
| `help.model.claude.s2w` | Open PowerShell (not Command Prompt) and run the command below to install Claude Code. Windows 10 version 1809 or newer is needed. Git for Windows is optional. | Mở PowerShell (không phải Command Prompt) và chạy lệnh bên dưới để cài Claude Code. Cần Windows 10 phiên bản 1809 trở lên. Git for Windows là tùy chọn. |
| `help.model.claude.s2wb1` | In Command Prompt use this command instead. | Trong Command Prompt, hãy dùng lệnh này thay thế. |
| `help.model.claude.s3` | Close and reopen the terminal, then run the command below. It should print a version number such as 2.1.211 (Claude Code). | Đóng và mở lại terminal, rồi chạy lệnh bên dưới. Lệnh sẽ in ra số phiên bản như 2.1.211 (Claude Code). |
| `help.model.claude.s4` | In this app open Settings, Translation and AI, find the Claude card and click Re-check. The status should show Not signed in. | Trong ứng dụng này, mở Cài đặt, Dịch và AI, tìm thẻ Claude và bấm Kiểm tra lại. Trạng thái sẽ hiện Chưa đăng nhập. |
| `help.model.claude.s5` | Click Sign in. Open the link in your browser and sign in with your Claude account (Pro, Max, Ultra, Team, Enterprise or Console). The free Claude plan does not include Claude Code. | Bấm Đăng nhập. Mở liên kết trong trình duyệt và đăng nhập bằng tài khoản Claude của bạn (Pro, Max, Ultra, Team, Enterprise hoặc Console). Gói Claude miễn phí không bao gồm Claude Code. |
| `help.model.claude.s6` | Copy the code the page shows, paste it into Code from the page in the app and click Verify. | Sao chép mã mà trang hiển thị, dán vào ô Mã từ trang trong ứng dụng rồi bấm Xác minh. |
| `help.model.claude.s7` | The status must change to Ready, signed in. You can also check in a terminal with the command below (exit code 0 means signed in). | Trạng thái phải chuyển thành Sẵn sàng, đã đăng nhập. Bạn cũng có thể kiểm tra trong terminal bằng lệnh bên dưới (mã thoát 0 nghĩa là đã đăng nhập). |
| `help.model.codex.s1` | Easiest: in this app open Settings, Translation and AI, find the ChatGPT / Codex card and click Install for me. This needs Node.js and npm on your computer. | Dễ nhất: trong ứng dụng này, mở Cài đặt, Dịch và AI, tìm thẻ ChatGPT / Codex và bấm Cài giúp tôi. Cách này cần Node.js và npm trên máy. |
| `help.model.codex.s1b1` | Without Node.js, open Terminal and run the command below (official installer). | Nếu không có Node.js, mở Terminal và chạy lệnh bên dưới (trình cài đặt chính thức). |
| `help.model.codex.s1b2` | Without Node.js, open PowerShell and run the command below (official installer). | Nếu không có Node.js, mở PowerShell và chạy lệnh bên dưới (trình cài đặt chính thức). |
| `help.model.codex.s2` | Close and reopen the terminal, then click Re-check in the app. The status should show Not signed in. | Đóng và mở lại terminal, rồi bấm Kiểm tra lại trong ứng dụng. Trạng thái sẽ hiện Chưa đăng nhập. |
| `help.model.codex.s3` | Click Sign in. The app shows a one-time code and a link. Click Open sign-in page, sign in to ChatGPT, enter the code and wait here. | Bấm Đăng nhập. Ứng dụng hiển thị một mã dùng một lần và một liên kết. Bấm Mở trang đăng nhập, đăng nhập ChatGPT, nhập mã và chờ tại đây. |
| `help.model.codex.s4` | Codex is included in ChatGPT Plus, Pro, Business, Edu and Enterprise plans. If the sign-in page refuses the code, device sign-in may need to be allowed in your ChatGPT security settings or workspace permissions. | Codex có trong các gói ChatGPT Plus, Pro, Business, Edu và Enterprise. Nếu trang đăng nhập từ chối mã, có thể cần cho phép đăng nhập bằng thiết bị trong cài đặt bảo mật ChatGPT hoặc quyền của workspace. |
| `help.model.codex.s5` | The status must change to Ready, signed in. You can also check in a terminal with the command below. | Trạng thái phải chuyển thành Sẵn sàng, đã đăng nhập. Bạn cũng có thể kiểm tra trong terminal bằng lệnh bên dưới. |
| `help.model.agy.s1m` | Easiest: in this app find the Google Antigravity card and click Install for me. Or open Terminal and run the command below. | Dễ nhất: trong ứng dụng này, tìm thẻ Google Antigravity và bấm Cài giúp tôi. Hoặc mở Terminal và chạy lệnh bên dưới. |
| `help.model.agy.s2w` | Easiest: in this app find the Google Antigravity card and click Install for me. Or open PowerShell and run the command below. | Dễ nhất: trong ứng dụng này, tìm thẻ Google Antigravity và bấm Cài giúp tôi. Hoặc mở PowerShell và chạy lệnh bên dưới. |
| `help.model.agy.s2wb1` | In Command Prompt use this command instead. | Trong Command Prompt, hãy dùng lệnh này thay thế. |
| `help.model.agy.s3m` | Close and reopen the terminal and run the command below. If it says command not found, add the install folder to your PATH (`~/.local/bin`). | Đóng và mở lại terminal rồi chạy lệnh bên dưới. Nếu báo không tìm thấy lệnh, hãy thêm thư mục cài đặt vào PATH (`~/.local/bin`). |
| `help.model.agy.s4w` | Close and reopen the terminal and run the command below. If it says command not found, add the install folder to your PATH (`C:\Users\'<'your name>\AppData\Local\agy\bin`). | Đóng và mở lại terminal rồi chạy lệnh bên dưới. Nếu báo không tìm thấy lệnh, hãy thêm thư mục cài đặt vào PATH (`C:\Users\'<'your name>\AppData\Local\agy\bin`). |
| `help.model.agy.s5` | This app has no Sign in button for agy. In a terminal run agy with no arguments and choose Google OAuth for a personal Google account. Your browser opens; sign in there. | Ứng dụng này không có nút Đăng nhập cho agy. Trong terminal, chạy agy không kèm tham số và chọn Google OAuth cho tài khoản Google cá nhân. Trình duyệt sẽ mở ra; hãy đăng nhập tại đó. |
| `help.model.agy.s6` | Google Workspace accounts do not include Antigravity plans. If you sign in over SSH, agy prints a link and asks you to paste the code the page shows. | Tài khoản Google Workspace không bao gồm các gói Antigravity. Nếu đăng nhập qua SSH, agy sẽ in ra một liên kết và yêu cầu dán mã mà trang hiển thị. |
| `help.model.agy.s7` | Come back to this app and click Re-check. The status must change to Ready, signed in. | Quay lại ứng dụng này và bấm Kiểm tra lại. Trạng thái phải chuyển thành Sẵn sàng, đã đăng nhập. |
| `h1.g.back` | Back | Quay lại |
| `h1.g.next` | Next | Tiếp |
| `h1.g.skip` | Skip for now | Bỏ qua lúc này |
| `h1.g.close` | Close | Đóng |
| `h1.g.cancel` | Cancel | Hủy |
| `h1.g.done` | Done | Xong |
| `h1.g.refresh` | Refresh | Làm mới |
| `h1.g.checknow` | Check now | Kiểm tra ngay |
| `h1.g.show` | Show in folder | Hiện trong thư mục |
| `h1.g.open` | Open | Mở |
| `h1.g.view` | View | Xem |
| `h1.g.copy` | Copy | Sao chép |
| `h1.g.copied` | Copied | Đã sao chép |
| `h1.g.retry` | Try again | Thử lại |
| `h1.g.settings` | Settings | Cài đặt |
| `h1.g.start` | Start | Bắt đầu |
| `h1.g.edit` | Edit | Sửa |
| `h1.g.setup` | Set up | Thiết lập |
| `h1.g.help` | How to set up {p} | Cách thiết lập {p} |
| `h1.tab.general` | General | Chung |
| `h1.tab.ai` | Translation and AI | Dịch và AI |
| `h1.tab.keys` | Shortcuts | Phím tắt |
| `h1.tab.gloss` | Glossary | Thuật ngữ |
| `h1.tab.subs` | Subtitles | Phụ đề |
| `h1.tab.soniox` | Soniox and usage | Soniox và mức dùng |
| `h1.tab.drive` | Google Drive | Google Drive |
| `h1.tab.javis` | Javis | Javis |
| `h1.fr.title` | Welcome to Sayboth | Chào mừng đến với Sayboth |
| `h1.fr.sub` | Three quick steps and you can start. It takes about two minutes. | Ba bước nhanh là có thể bắt đầu. Mất khoảng hai phút. |
| `h1.fr.step` | Step {n} of {m} | Bước {n}/{m} |
| `h1.fr.s1` | Permissions | Quyền |
| `h1.fr.s2` | Soniox key | Khóa Soniox |
| `h1.fr.s3` | Audio source | Nguồn âm thanh |
| `h1.fr.p.title` | Allow microphone access | Cho phép truy cập micrô |
| `h1.fr.p.body` | The app needs your microphone to hear speech. Your system will ask you to confirm. | Ứng dụng cần micrô để nghe giọng nói. Hệ thống sẽ yêu cầu bạn xác nhận. |
| `h1.fr.p.btn` | Allow microphone | Cho phép micrô |
| `h1.fr.p.ok` | Microphone allowed | Đã cho phép micrô |
| `h1.fr.p.later` | System audio (meetings, videos) is optional. You can set it up later in Settings. | Âm thanh hệ thống (cuộc họp, video) là tùy chọn. Có thể thiết lập sau trong Cài đặt. |
| `h1.fr.k.title` | Add your Soniox key | Thêm khóa Soniox |
| `h1.fr.k.body` | Soniox turns speech into text and translation. You use your own Soniox account, so you pay Soniox directly for what you use. | Soniox chuyển giọng nói thành văn bản và bản dịch. Bạn dùng tài khoản Soniox của chính mình, nên trả phí trực tiếp cho Soniox theo mức dùng. |
| `h1.fr.k.own` | My own key | Khóa của tôi |
| `h1.fr.k.plan` | Plan | Gói |
| `h1.fr.k.soon` | Coming later | Sắp có |
| `h1.fr.k.how` | How to get a key | Cách lấy khóa |
| `h1.fr.k.h1` | Create a Soniox account, or sign in. | Tạo tài khoản Soniox, hoặc đăng nhập. |
| `h1.fr.k.console` | Open Soniox console | Mở console Soniox |
| `h1.fr.k.h2` | In the console, open the API keys page and create a new key. | Trong console, mở trang API keys và tạo một khóa mới. |
| `h1.fr.k.h3` | Copy the key and paste it below. | Sao chép khóa và dán vào ô bên dưới. |
| `h1.fr.k.cost` | Cost: Soniox bills you directly for the audio time you use. This app only shows an estimate and a warning. See the current prices on the Soniox site. | Chi phí: Soniox tính phí trực tiếp theo thời lượng âm thanh bạn dùng. Ứng dụng này chỉ hiển thị ước tính và cảnh báo. Xem giá hiện tại trên trang Soniox. |
| `h1.fr.k.prices` | See Soniox prices | Xem giá Soniox |
| `h1.fr.k.field` | Soniox API key | Khóa API Soniox |
| `h1.fr.k.ph` | Paste your key here | Dán khóa vào đây |
| `h1.fr.k.test` | Test and save | Kiểm tra và lưu |
| `h1.fr.k.testing` | Checking the key... | Đang kiểm tra khóa... |
| `h1.fr.k.ok` | The key works and is saved. | Khóa hoạt động và đã được lưu. |
| `h1.fr.k.bad` | Soniox did not accept this key. Check that you copied all of it, with no spaces. | Soniox không chấp nhận khóa này. Hãy kiểm tra đã sao chép đủ và không có khoảng trắng. |
| `h1.fr.k.off` | Could not reach Soniox. Check your connection and try again. | Không kết nối được tới Soniox. Hãy kiểm tra kết nối mạng và thử lại. |
| `h1.fr.k.offsave` | Save without testing | Lưu không cần kiểm tra |
| `h1.fr.k.empty` | Paste a key first. | Hãy dán khóa trước. |
| `h1.fr.k.store` | Saved in your system key store. It is never shown again. | Được lưu trong kho khóa của hệ thống. Khóa sẽ không hiển thị lại. |
| `h1.fr.k.skipnote` | Without a key you can look around, but you cannot record. | Không có khóa, bạn vẫn xem thử được nhưng không thể ghi âm. |
| `h1.fr.a.title` | Choose what to capture | Chọn nguồn cần thu |
| `h1.fr.a.mic` | Microphone | Micrô |
| `h1.fr.a.mic.d` | Your voice and the room | Giọng của bạn và âm thanh trong phòng |
| `h1.fr.a.sys` | System audio | Âm thanh hệ thống |
| `h1.fr.a.sys.d` | Meetings and videos on this computer | Cuộc họp và video trên máy này |
| `h1.fr.a.both` | Both | Cả hai |
| `h1.fr.a.both.d` | Microphone and system audio together | Micrô và âm thanh hệ thống cùng lúc |
| `h1.fr.a.into` | Translate into | Dịch sang |
| `h1.fr.a.go` | Start using the app | Bắt đầu dùng ứng dụng |
| `h1.fr.a.note` | You can change all of this later in Settings. | Bạn có thể thay đổi tất cả sau trong Cài đặt. |
| `h1.q.label` | Soniox credit left | Tín dụng Soniox còn lại |
| `h1.q.val` | {left} left of {total} | Còn {left} trên {total} |
| `h1.q.src` | Estimate from usage read at {time}. | Ước tính từ mức dùng đọc lúc {time}. |
| `h1.q.nodata.t` | Balance not available yet | Chưa có số dư |
| `h1.q.nodata.b` | Recording and translation still work. Check again, or set a monthly budget to get a warning before you run out. | Ghi âm và dịch vẫn hoạt động. Hãy kiểm tra lại, hoặc đặt ngân sách hằng tháng để được cảnh báo trước khi hết. |
| `h1.q.budget` | Set a budget | Đặt ngân sách |
| `h1.q.load.t` | Checking your balance... | Đang kiểm tra số dư... |
| `h1.q.low.t` | Running low: {left} left | Sắp hết: còn {left} |
| `h1.q.low.b` | Add credit on Soniox before your next long session. | Hãy nạp thêm tín dụng trên Soniox trước phiên dài tiếp theo. |
| `h1.q.crit.t` | Almost out: {left} left | Gần hết: còn {left} |
| `h1.q.crit.b` | When it runs out, translation stops. Audio is still saved on this computer, so nothing is lost. | Khi hết, bản dịch sẽ dừng. Âm thanh vẫn được lưu trên máy này nên không mất gì. |
| `h1.q.out.t` | Credit used up | Đã hết tín dụng |
| `h1.q.out.b` | Translation has stopped. Audio is still being saved on this computer. Add credit on Soniox, then continue. | Bản dịch đã dừng. Âm thanh vẫn đang được lưu trên máy này. Hãy nạp thêm tín dụng trên Soniox rồi tiếp tục. |
| `h1.q.err.t` | Could not update the balance | Không cập nhật được số dư |
| `h1.q.err.b` | Showing the last value, read at {time}. Check your connection. | Đang hiển thị giá trị gần nhất, đọc lúc {time}. Hãy kiểm tra kết nối mạng. |
| `h1.q.add` | Add credit on Soniox | Nạp tín dụng trên Soniox |
| `h1.q.plan` | Plan balance: not used on this account | Số dư gói: không dùng cho tài khoản này |
| `h1.q.pill.nodata` | Balance: not available | Số dư: không có |
| `h1.q.pill.load` | Checking... | Đang kiểm tra... |
| `h1.q.pill.ok` | {left} left | Còn {left} |
| `h1.q.pill.err` | Last known: {left} | Gần nhất: {left} |
| `h1.q.pill.out` | Credit used up | Hết tín dụng |
| `h1.q.pill.title` | Open Soniox settings | Mở cài đặt Soniox |
| `h1.q.state.nodata` | No data | Không có dữ liệu |
| `h1.q.state.load` | Loading | Đang tải |
| `h1.q.state.ok` | Normal | Bình thường |
| `h1.q.state.low` | Low | Thấp |
| `h1.q.state.crit` | Almost out | Gần hết |
| `h1.q.state.out` | Used up | Đã hết |
| `h1.q.state.err` | Error | Lỗi |
| `h1.q.rec.empty` | Ready when you are | Sẵn sàng khi bạn cần |
| `h1.q.card.t` | Soniox connection | Kết nối Soniox |
| `h1.q.key` | Soniox key | Khóa Soniox |
| `h1.q.key.ok` | Connected. Stored in the system key store. | Đã kết nối. Lưu trong kho khóa của hệ thống. |
| `h1.ai.title` | AI model | Mô hình AI |
| `h1.ai.default` | Default model | Mô hình mặc định |
| `h1.ai.default.hint` | Used for new chats. Changing it does not change existing chats. | Dùng cho các cuộc trò chuyện mới. Thay đổi không ảnh hưởng đến cuộc trò chuyện hiện có. |
| `h1.ai.p.gemini` | Google Gemini | Google Gemini |
| `h1.ai.p.openai` | OpenAI | OpenAI |
| `h1.ai.p.ollama` | Ollama (your computer) | Ollama (trên máy này) |
| `h1.ai.p.compat` | OpenAI-compatible endpoint | Điểm cuối tương thích OpenAI |
| `h1.ai.st.saved` | Key saved | Đã lưu khóa |
| `h1.ai.st.none` | No key yet | Chưa có khóa |
| `h1.ai.st.local` | On this computer | Trên máy này |
| `h1.ai.st.signed` | Signed in | Đã đăng nhập |
| `h1.ai.st.notsigned` | Not signed in | Chưa đăng nhập |
| `h1.ai.key` | API key | Khóa API |
| `h1.ai.keyopt` | API key (optional) | Khóa API (tùy chọn) |
| `h1.ai.key.save` | Save key | Lưu khóa |
| `h1.ai.test` | Test connection | Kiểm tra kết nối |
| `h1.ai.addr` | Server address | Địa chỉ máy chủ |
| `h1.ai.model` | Model name | Tên mô hình |
| `h1.ai.adv` | Advanced | Nâng cao |
| `h1.ai.adv.hint` | Command-line sign-ins, prompts and context limits. Most people never need these. | Đăng nhập bằng dòng lệnh, câu lệnh gợi ý và giới hạn ngữ cảnh. Hầu hết mọi người không cần đến. |
| `h1.ai.cli.t` | Use a subscription through a command-line tool | Dùng gói đăng ký qua công cụ dòng lệnh |
| `h1.ai.cli.risk` | Risk: the provider's terms may not allow driving its tool from another app. Your account could be limited. Prefer an API key when you can. | Rủi ro: điều khoản của nhà cung cấp có thể không cho phép điều khiển công cụ của họ từ ứng dụng khác. Tài khoản của bạn có thể bị hạn chế. Nên ưu tiên khóa API khi có thể. |
| `h1.ai.cli.claude` | Claude | Claude |
| `h1.ai.cli.codex` | ChatGPT / Codex | ChatGPT / Codex |
| `h1.ai.cli.agy` | Google Antigravity | Google Antigravity |
| `h1.ai.prompts.n` | Summary, Action items, Questions | Tóm tắt, Việc cần làm, Câu hỏi |
| `h1.ai.ctx` | Context limits | Giới hạn ngữ cảnh |
| `h1.ai.turns` | Previous turns sent along (0 to 20) | Số lượt trước đó gửi kèm (0 đến 20) |
| `h1.ai.chars` | Maximum transcript characters per turn (2,000 to 200,000) | Số ký tự bản ghi lời tối đa mỗi lượt (2.000 đến 200.000) |
| `h1.ai.reset` | Reset to defaults | Đặt lại mặc định |
| `h1.ab.title` | About | Giới thiệu |
| `h1.ab.name` | Sayboth | Sayboth |
| `h1.ab.ver` | Version {v} | Phiên bản {v} |
| `h1.ab.copy` | © 2026 {company}. All rights reserved. | © 2026 {company}. Bảo lưu mọi quyền. |
| `h1.ab.ph.link` | [link not set yet] | [chưa đặt liên kết] |
| `h1.ab.company` | [Company name] | [Tên công ty] |
| `h1.ab.upd.ok` | You are up to date. | Bạn đang dùng bản mới nhất. |
| `h1.ab.auto` | Update automatically | Tự động cập nhật |
| `h1.ab.legal` | Legal | Pháp lý |
| `h1.ab.eula` | Licence agreement | Thỏa thuận cấp phép |
| `h1.ab.priv` | Privacy policy | Chính sách quyền riêng tư |
| `h1.ab.lic` | Third-party licences | Giấy phép của bên thứ ba |
| `h1.ab.lic.d` | Open-source software this app is built with | Phần mềm mã nguồn mở được dùng để xây dựng ứng dụng này |
| `h1.ab.help` | Help and support | Trợ giúp và hỗ trợ |
| `h1.ab.sup` | Contact support | Liên hệ hỗ trợ |
| `h1.ab.sup.d` | {email} or {web} | {email} hoặc {web} |
| `h1.ab.email` | [support email] | [email hỗ trợ] |
| `h1.ab.web` | [website] | [trang web] |
| `h1.ab.report` | Report a problem | Báo cáo sự cố |
| `h1.ab.report.d` | Opens an email draft. You choose what to include. | Mở một thư nháp. Bạn chọn nội dung đính kèm. |
| `h1.ab.export` | Export logs | Xuất nhật ký |
| `h1.ab.export.d` | Saves a file you can send to support. Never contains audio, transcripts or keys. | Lưu một tệp để gửi cho bộ phận hỗ trợ. Không bao giờ chứa âm thanh, bản ghi lời hay khóa. |
| `h1.ab.export.ok` | Saved {name} in Downloads. | Đã lưu {name} vào thư mục Tải xuống. |
| `h1.ab.export.err` | Could not save the file. Choose another folder. | Không thể lưu tệp. Hãy chọn thư mục khác. |
| `h1.ab.diag` | Copy diagnostics | Sao chép thông tin chẩn đoán |
| `h1.ab.diag.d` | Version, system and settings, as text | Phiên bản, hệ thống và cài đặt, dạng văn bản |
| `h1.ab.more` | More | Thêm |
| `h1.ab.new` | What is new | Có gì mới |
| `h1.ab.perm` | Permissions | Quyền |
| `h1.ab.data` | Data and backups | Dữ liệu và bản sao lưu |
| `h1.ab.data.folder` | Data folder | Thư mục dữ liệu |
| `h1.ab.data.bk` | Backup before the last update | Bản sao lưu trước lần cập nhật gần nhất |
| `h1.ab.data.bk.d` | Backups kept: {count} ({size}), until {date}. | Bản sao lưu đang giữ: {count} ({size}), đến {date}. |
| `h1.ab.data.del` | Delete backup | Xóa bản sao lưu |
| `h1.lic.title` | Third-party licences | Giấy phép của bên thứ ba |
| `h1.lic.sub` | Generated from the NOTICE file shipped with this app. | Được tạo từ tệp NOTICE đi kèm ứng dụng này. |
| `h1.lic.search` | Search components | Tìm thành phần |
| `h1.lic.c1` | Component | Thành phần |
| `h1.lic.c2` | Licence | Giấy phép |
| `h1.lic.none` | No component matches. | Không có thành phần nào khớp. |
| `h1.lic.copy` | Copy full list | Sao chép toàn bộ danh sách |
| `h1.lic.file` | Open NOTICE file | Mở tệp NOTICE |
| `h1.rp.title` | Report a problem | Báo cáo sự cố |
| `h1.rp.sub` | This opens an email draft to support. Nothing is sent until you press Send in your email app. | Thao tác này mở bản nháp email gửi bộ phận hỗ trợ. Sẽ không có gì được gửi cho đến khi bạn nhấn Gửi trong ứng dụng email. |
| `h1.rp.what` | What happened? | Đã xảy ra chuyện gì? |
| `h1.rp.what.ph` | Describe the problem and what you expected. | Mô tả sự cố và điều bạn mong đợi. |
| `h1.rp.mail` | Your email (optional, so we can reply) | Email của bạn (không bắt buộc, để chúng tôi phản hồi) |
| `h1.rp.inc` | Included in the draft | Có trong bản nháp |
| `h1.rp.inc1` | App version and system info | Phiên bản ứng dụng và thông tin hệ thống |
| `h1.rp.inc2` | Recent logs, with keys removed | Nhật ký gần đây, đã loại bỏ khóa |
| `h1.rp.inc2.d` | Saved as a file. You attach it yourself. | Được lưu thành tệp. Bạn tự đính kèm. |
| `h1.rp.never` | Never included: audio, transcripts, API keys. | Không bao giờ đính kèm: âm thanh, bản ghi lời, khóa API. |
| `h1.rp.open` | Open email draft | Mở bản nháp email |
| `h1.rp.copy` | Copy report text | Sao chép nội dung báo cáo |
| `h1.dk.low.t` | Low disk space | Sắp hết dung lượng ổ đĩa |
| `h1.dk.low.b` | Only {free} free where your sessions are stored. Long sessions may fail to save. | Nơi lưu các phiên chỉ còn trống {free}. Các phiên dài có thể không lưu được. |
| `h1.dk.folder` | Show folder | Hiện thư mục |
| `h1.dk.change` | Choose another folder | Chọn thư mục khác |
| `h1.dk.full.t` | Disk full: recording paused | Ổ đĩa đã đầy: tạm dừng ghi |
| `h1.dk.full.b` | Everything up to {time} is saved. Free some space, then continue. Nothing was lost. | Mọi nội dung đến {time} đã được lưu. Hãy giải phóng dung lượng rồi tiếp tục. Không có gì bị mất. |
| `h1.dk.wait` | Waiting for {need} of free space... | Đang chờ có {need} dung lượng trống... |
| `h1.dk.cont` | Continue recording | Tiếp tục ghi |
| `h1.dk.stop` | Stop and save | Dừng và lưu |
| `h1.mg.title` | Updating your data | Đang cập nhật dữ liệu |
| `h1.mg.sub` | Your sessions are being prepared for the new version. Please keep the app open. | Các phiên của bạn đang được chuẩn bị cho phiên bản mới. Vui lòng giữ ứng dụng mở. |
| `h1.mg.s1` | Check free space | Kiểm tra dung lượng trống |
| `h1.mg.s2` | Back up your data | Sao lưu dữ liệu |
| `h1.mg.s3` | Update your data | Cập nhật dữ liệu |
| `h1.mg.s4` | Check the result | Kiểm tra kết quả |
| `h1.mg.nospace.t` | Not enough space for a backup | Không đủ dung lượng để sao lưu |
| `h1.mg.nospace.b` | The backup needs {need}, but only {free} is free. Free some space and try again. | Bản sao lưu cần {need}, nhưng chỉ còn trống {free}. Hãy giải phóng dung lượng rồi thử lại. |
| `h1.mg.nobk` | Continue without a backup | Tiếp tục mà không sao lưu |
| `h1.mg.nobk.w` | If the update fails, your sessions could be lost. | Nếu cập nhật thất bại, các phiên của bạn có thể bị mất. |
| `h1.mg.quit` | Quit for now | Thoát lúc này |
| `h1.mg.ok.t` | Your data is up to date | Dữ liệu của bạn đã được cập nhật |
| `h1.mg.ok.b` | A backup of your old data is kept for 30 days. You can delete it in About. | Bản sao lưu dữ liệu cũ được giữ trong 30 ngày. Bạn có thể xóa trong mục Giới thiệu. |
| `h1.mg.fail.t` | The update could not finish | Không thể hoàn tất cập nhật |
| `h1.mg.fail.b` | Your data was restored from the backup and nothing was changed. You can use the previous version of your sessions as before. | Dữ liệu đã được khôi phục từ bản sao lưu và không có gì thay đổi. Bạn vẫn dùng các phiên như phiên bản trước. |
| `h1.mg.contact` | Contact support | Liên hệ hỗ trợ |
| `h1.ab.data.none` | No backup yet. One is made automatically before a data update. | Chưa có bản sao lưu. Ứng dụng tự tạo một bản trước khi cập nhật dữ liệu. |
| `h1.ab.diag.ok` | Copied to the clipboard. | Đã sao chép vào bộ nhớ tạm. |
| `h1.ab.sup.none` | Support contact is not set yet. | Chưa đặt thông tin liên hệ hỗ trợ. |
| `h1.ab.report.nomail` | Open email draft is available once a support address is set. You can copy the text now. | Chỉ mở được bản nháp email khi đã đặt địa chỉ hỗ trợ. Bạn có thể sao chép nội dung ngay bây giờ. |
| `h1.q.budget.label` | Monthly Soniox budget (USD) | Ngân sách Soniox hằng tháng (USD) |
| `h1.q.budget.save` | Save budget | Lưu ngân sách |
| `h1.q.budget.clear` | Remove budget | Xóa ngân sách |
| `h1.q.budget.hint` | Your own limit. Soniox does not tell this app your balance, so the amount left is an estimate: budget minus usage this month. | Giới hạn do bạn tự đặt. Soniox không cho ứng dụng biết số dư của bạn, nên số còn lại chỉ là ước tính: ngân sách trừ mức dùng trong tháng này. |
| `h1.q.budget.bad` | Enter an amount of 0 or more. | Nhập số từ 0 trở lên. |
| `h1.q.est` | Estimate | Ước tính |
| `h1.q.month` | Used this month: {used} | Đã dùng trong tháng: {used} |
| `h1.q.refresh` | Check again | Kiểm tra lại |
| `h1.fr.k.later` | I will add it later | Tôi sẽ thêm sau |
| `h1.fr.p.denied` | Microphone access is blocked. Open system settings to allow it. | Quyền truy cập micrô đang bị chặn. Mở cài đặt hệ thống để cho phép. |
| `h1.fr.p.open` | Open system settings | Mở cài đặt hệ thống |
| `h1.fr.nokey.note` | No key yet: you can look around, but you cannot record until you add one in Settings. | Chưa có khóa: bạn có thể xem qua, nhưng chưa thể ghi cho đến khi thêm khóa trong Cài đặt. |
| `h1.dk.cont.low` | Free {need} to continue. | Giải phóng {need} để tiếp tục. |
| `h1.dk.free` | {free} free | Trống {free} |
| `h1.mg.done.btn` | Got it | Đã hiểu |
| `h1.mg.from` | Updated from version {from} to {to}. | Đã cập nhật từ phiên bản {from} lên {to}. |
| `h1.mg.keep` | Backup {name} ({size}) is kept until {date}. | Bản sao lưu {name} ({size}) được giữ đến {date}. |
| `h1.mg.nobk.done` | No backup was made for this update. | Không có bản sao lưu nào được tạo cho lần cập nhật này. |
| `h1.ab.data.del.ok` | Backups deleted. | Đã xóa các bản sao lưu. |
| `h1.ab.data.del.q` | Delete all backups? This cannot be undone. | Xóa tất cả bản sao lưu? Không thể hoàn tác. |
| `h1.ab.data.err` | Could not read the data folder. | Không thể đọc thư mục dữ liệu. |
| `h1.lic.loading` | Loading... | Đang tải... |
| `h1.lic.err` | Could not read the licence list. | Không thể đọc danh sách giấy phép. |
| `h1.rp.err` | Could not open the email app. Copy the report text instead. | Không thể mở ứng dụng email. Hãy sao chép nội dung báo cáo. |
| `h1.fr.skip.confirm` | Skip the key for now | Bỏ qua khóa lúc này |
| `err.disklow` | Not enough free disk space to continue. Free some space and try again. | Không đủ dung lượng ổ đĩa để tiếp tục. Hãy giải phóng dung lượng rồi thử lại. |
| `set.tab.account` | Account | Tài khoản |
| `acct.title` | Your account | Tài khoản của bạn |
| `acct.desc` | Sign in to use the Recorder Live Translate service. Your own Soniox key keeps working without an account. | Đăng nhập để dùng dịch vụ Recorder Live Translate. Khóa Soniox riêng của bạn vẫn dùng được khi không có tài khoản. |
| `acct.notconfigured` | Account sign-in is not set up in this build. | Bản dựng này chưa thiết lập đăng nhập tài khoản. |
| `acct.state` | Status | Trạng thái |
| `acct.state.signedout` | Signed out | Đã đăng xuất |
| `acct.state.signedin` | Signed in | Đã đăng nhập |
| `acct.state.unverified` | Signed in, not confirmed online yet | Đã đăng nhập, chưa xác nhận trực tuyến |
| `acct.state.reauth` | Sign-in expired | Phiên đăng nhập đã hết hạn |
| `acct.as` | Signed in as {email} | Đăng nhập với {email} |
| `acct.plan` | Plan | Gói |
| `acct.plan.trial` | Free trial | Dùng thử miễn phí |
| `acct.plan.none` | No paid plan | Chưa có gói trả phí |
| `acct.remaining` | Time left | Thời gian còn lại |
| `acct.remaining.value` | {h} h {m} min | {h} giờ {m} phút |
| `acct.pending` | Paid plans are not available yet. Nothing is charged. | Các gói trả phí chưa khả dụng. Không tính phí. |
| `acct.simulated` | Test mode: the service returns practice keys, not real ones. | Chế độ thử nghiệm: dịch vụ trả về khóa tập thử, không phải khóa thật. |
| `acct.byok` | Your own Soniox key is not affected by your account. | Khóa Soniox riêng của bạn không bị ảnh hưởng bởi tài khoản. |
| `acct.devices` | Devices | Thiết bị |
| `acct.devices.this` | This computer | Máy tính này |
| `acct.devices.limit` | This account already uses the maximum number of devices. Choose one to sign out so this computer can join. | Tài khoản này đã dùng hết số thiết bị tối đa. Chọn một thiết bị để đăng xuất, nhờ đó máy tính này có thể tham gia. |
| `acct.devices.replace` | Replace this device | Thay thế thiết bị này |
| `acct.terms.title` | Terms of service | Điều khoản dịch vụ |
| `acct.terms.body` | To create your account, accept the terms of service (version {version}). | Để tạo tài khoản, hãy chấp nhận điều khoản dịch vụ (phiên bản {version}). |
| `acct.terms.accept` | Accept and continue | Chấp nhận và tiếp tục |
| `acct.terms.decline` | Not now | Để sau |
| `acct.signout.all` | Sign out of all devices | Đăng xuất khỏi mọi thiết bị |
| `acct.delete` | Delete account | Xóa tài khoản |
| `acct.delete.desc` | Deleting removes your account and its data on our side. Your recordings stay on this computer. | Xóa sẽ gỡ tài khoản và dữ liệu của bạn phía chúng tôi. Các bản ghi vẫn nằm trên máy tính này. |
| `acct.delete.confirm` | Delete my account | Xóa tài khoản của tôi |
| `auth.google.button` | Sign in with Google | Đăng nhập bằng Google |
| `auth.google.note` | We only receive your email address from Google. | Chúng tôi chỉ nhận địa chỉ email của bạn từ Google. |
| `auth.google.waiting` | Waiting for Google in your browser... | Đang chờ Google trong trình duyệt... |
| `auth.google.cancel` | Cancel | Hủy |
| `auth.google.reopen` | Open the sign-in page again | Mở lại trang đăng nhập |
| `auth.google.return` | You are signed in. You can close this tab and return to Recorder Live Translate. | Bạn đã đăng nhập. Có thể đóng tab này và quay lại Recorder Live Translate. |
| `auth.google.denied` | Sign-in was cancelled. No account was created. | Đã hủy đăng nhập. Không có tài khoản nào được tạo. |
| `auth.google.emailUnverified` | Google says this email address is not verified. Use another Google account. | Google cho biết địa chỉ email này chưa được xác minh. Hãy dùng tài khoản Google khác. |
| `auth.google.offline` | No internet connection. Signing in needs the internet. Your recordings and history still work. | Không có kết nối internet. Đăng nhập cần có internet. Bản ghi và lịch sử vẫn dùng được. |
| `auth.google.timeout` | Sign-in did not finish in 5 minutes. Check your firewall or try again. | Đăng nhập chưa hoàn tất sau 5 phút. Hãy kiểm tra tường lửa hoặc thử lại. |
| `auth.google.serviceDown` | Google accepted the sign-in, but our service did not answer. Try again. | Google đã chấp nhận đăng nhập, nhưng dịch vụ của chúng tôi không phản hồi. Hãy thử lại. |
| `auth.reauth.required` | Please sign in with Google again to continue. | Vui lòng đăng nhập lại bằng Google để tiếp tục. |
| `auth.signOut` | Sign out | Đăng xuất |
| `auth.signOut.confirmRunning` | A service session is running. Signing out will stop it. | Một phiên dịch vụ đang chạy. Đăng xuất sẽ dừng phiên này. |
| `auth.signOut.note` | Your recordings stay on this computer. Signing out does not remove this app's access in your Google Account. | Các bản ghi vẫn nằm trên máy tính này. Đăng xuất không thu hồi quyền truy cập của ứng dụng trong Tài khoản Google của bạn. |
| `auth.revoke.help` | Manage this app's access in your Google Account | Quản lý quyền truy cập của ứng dụng trong Tài khoản Google |
| `auth.delete.reauth` | Confirm with Google to delete your account | Xác nhận bằng Google để xóa tài khoản |
| `auth.delete.notice` | We delete your data on our side. The access you gave this app stays in your Google Account until you remove it. | Chúng tôi xóa dữ liệu của bạn phía chúng tôi. Quyền truy cập bạn đã cấp cho ứng dụng vẫn còn trong Tài khoản Google cho đến khi bạn gỡ. |
| `auth.delete.wrongAccount` | This is a different Google account. Use the account you are deleting. | Đây là tài khoản Google khác. Hãy dùng tài khoản bạn đang xóa. |
| `err.account.locked` | This account is locked. Contact support. | Tài khoản này đã bị khóa. Hãy liên hệ bộ phận hỗ trợ. |
| `err.account.browser` | Could not open your browser. Open the sign-in page again. | Không thể mở trình duyệt. Hãy mở lại trang đăng nhập. |
| `err.account.notconfigured` | Account sign-in is not set up in this build. | Bản dựng này chưa thiết lập đăng nhập tài khoản. |
| `err.account.busy` | Another account action is still running. Wait a moment. | Một thao tác tài khoản khác vẫn đang chạy. Hãy chờ giây lát. |
| `err.account.generic` | The account service could not finish that. Try again. | Dịch vụ tài khoản chưa thể hoàn tất thao tác này. Hãy thử lại. |
| `n7.scope.global` | Everyone (global) | Tất cả (chung) |
| `n7.scope.project` | This project | Dự án này |
| `n7.scope.meeting` | This meeting | Cuộc họp này |
| `n7.project.new` | New project | Dự án mới |
| `n7.project.name` | Project name | Tên dự án |
| `n7.project.note` | Note (optional) | Ghi chú (không bắt buộc) |
| `n7.project.none` | No project | Không có dự án |
| `n7.project.pick` | Project | Dự án |
| `n7.project.exists` | A project with this name already exists. | Đã có dự án trùng tên này. |
| `n7.project.delete.confirm` | Delete this project? {terms} terms will be deleted. {meetings} meetings will no longer belong to a project. | Xóa dự án này? {terms} thuật ngữ sẽ bị xóa. {meetings} cuộc họp sẽ không còn thuộc dự án nào. |
| `n7.project.useglobal` | Also use general terms | Dùng cả thuật ngữ chung |
| `n7.term.kind` | Type | Loại |
| `n7.term.kind.term` | Term | Thuật ngữ |
| `n7.term.kind.person` | Person name | Tên người |
| `n7.term.kind.org` | Organisation name | Tên tổ chức |
| `n7.term.kind.product` | Product name | Tên sản phẩm |
| `n7.term.saveto` | Save to | Lưu vào |
| `n7.term.promote.project` | Move up to project | Chuyển lên dự án |
| `n7.term.promote.global` | Move up to general | Chuyển lên chung |
| `n7.term.replace.old` | Keep the old term | Giữ thuật ngữ cũ |
| `n7.term.replace.new` | Replace with this one | Thay bằng thuật ngữ này |
| `n7.term.replaced` | Replaced by the project term | Đã được thay bằng thuật ngữ của dự án |
| `n7.term.conflict.lang` | Conflict between original languages | Xung đột giữa các ngôn ngữ gốc |
| `n7.term.exists` | This term already exists. | Thuật ngữ này đã tồn tại. |
| `n7.term.pin` | Pin this translation | Ghim bản dịch này |
| `n7.term.pin.hint` | Sent first and kept when space runs out. The translation is a request to the engine, not a guarantee. | Được gửi trước và được giữ lại khi hết chỗ. Bản dịch chỉ là yêu cầu gửi đến công cụ, không đảm bảo kết quả. |
| `n7.preview.open` | Preview terms | Xem trước thuật ngữ |
| `n7.preview.counts` | {sent} terms will be sent, {skipped} cannot be sent | Sẽ gửi {sent} thuật ngữ, {skipped} thuật ngữ không thể gửi |
| `n7.sent.notice` | Sent {sent} terms. {skipped} terms could not be sent because of Soniox limits. | Đã gửi {sent} thuật ngữ. {skipped} thuật ngữ không gửi được do giới hạn của Soniox. |
| `n7.sent.reduced` | Fewer terms were sent than planned because of Soniox limits. | Số thuật ngữ được gửi ít hơn dự kiến do giới hạn của Soniox. |
| `n7.next.note` | Applies to recognition from the next session | Áp dụng cho nhận diện từ phiên kế tiếp |
| `n7.meeting.terms` | Meeting terms | Thuật ngữ cuộc họp |
| `n7.csv.import` | Import CSV | Nhập CSV |
| `n7.csv.export` | Export CSV | Xuất CSV |
| `n7.csv.badformat` | Unrecognised format. Nothing was imported. | Không nhận ra định dạng. Chưa nhập gì cả. |
| `n7.csv.toolarge` | This file is too large to import. | Tệp này quá lớn để nhập. |
| `n7.csv.full` | The limit of 1,000 terms was reached. Nothing was imported. | Đã đạt giới hạn 1.000 thuật ngữ. Chưa nhập gì cả. |
| `n7.csv.warn` | The file contains your terms as plain text. Keep it safe if it holds client names. | Tệp chứa các thuật ngữ của bạn dưới dạng văn bản thuần. Hãy giữ an toàn nếu có tên khách hàng. |
| `n7.check.open` | Check terms | Kiểm tra thuật ngữ |
| `n7.check.col.term` | Term | Thuật ngữ |
| `n7.check.col.lines` | Lines with the term | Dòng có thuật ngữ |
| `n7.check.col.match` | Lines with the set translation | Dòng có bản dịch đã đặt |
| `n7.check.note` | Estimate only: plurals and verb forms may count as not matching, and merged lines can shift. | Chỉ là ước tính: số nhiều và dạng động từ có thể bị tính là không khớp, và các dòng đã gộp có thể lệch. |
| `n7.check.showlines` | Show lines | Hiện các dòng |
| `n7.check.copy` | Copy list of lines | Sao chép danh sách dòng |
| `n7.privacy.soniox` | Project terms are sent to Soniox when recording starts, to improve recognition and translation. Person names are other people's personal data: add them only when needed. | Thuật ngữ của dự án được gửi đến Soniox khi bắt đầu ghi, để cải thiện nhận diện và bản dịch. Tên người là dữ liệu cá nhân của người khác: chỉ thêm khi cần thiết. |
| `n7.privacy.soniox.toggle` | Send this project's terms to Soniox | Gửi thuật ngữ của dự án này đến Soniox |
| `n7.privacy.ai.toggle` | Allow sending this project's terms to AI | Cho phép gửi thuật ngữ của dự án này đến AI |
| `n7.privacy.ai.notice` | {n} terms will be sent to {provider}. | {n} thuật ngữ sẽ được gửi đến {provider}. |
| `n7.cost.note` | Terms are sent each time recording starts or reconnects and may add a small cost. | Thuật ngữ được gửi mỗi lần bắt đầu ghi hoặc kết nối lại và có thể phát sinh một khoản chi phí nhỏ. |
| `n7.context.domain` | Field | Lĩnh vực |
| `n7.context.topic` | Topic | Chủ đề |
| `n7.project.edit` | Rename project | Đổi tên dự án |
| `n7.project.delete` | Delete project | Xóa dự án |
| `n7.project.created` | Project created. | Đã tạo dự án. |
| `n7.project.sendsoniox.off` | Terms of this project are not sent to Soniox. | Thuật ngữ của dự án này không được gửi đến Soniox. |
| `n7.term.edit.save` | Save changes | Lưu thay đổi |
| `n7.term.pinned.count` | {n} of {max} pinned | Đã ghim {n}/{max} |
| `n7.term.promoted` | Copied. The original stays where it was. | Đã sao chép. Bản gốc vẫn ở nguyên chỗ cũ. |
| `n7.term.promote.ask` | A term with this source already exists there. | Ở đó đã có thuật ngữ cùng nguồn. |
| `n7.csv.done` | Imported {n}, duplicates {d}, invalid lines {i}. | Đã nhập {n}, trùng {d}, dòng không hợp lệ {i}. |
| `n7.csv.invalid.lines` | Invalid lines: {list} | Dòng không hợp lệ: {list} |
| `n7.csv.duplicate.lines` | Duplicate lines: {list} | Dòng trùng: {list} |
| `n7.preview.conflicts` | {n} terms are covered by a narrower scope or have a different original language. | {n} thuật ngữ bị phạm vi hẹp hơn che phủ hoặc có ngôn ngữ gốc khác. |
| `n7.preview.close` | Close preview | Đóng xem trước |
| `n7.preview.scopes` | General {g}, project {p}, meeting {m} | Chung {g}, dự án {p}, cuộc họp {m} |
| `n7.check.empty` | No terms with a translation applied to this session. | Không có thuật ngữ nào có bản dịch được áp dụng cho phiên này. |
| `n7.check.percent` | {p}% | {p}% |
| `n7.check.noline` | No line contains this term. | Không có dòng nào chứa thuật ngữ này. |
| `n7.check.copied` | Copied. | Đã sao chép. |
| `n7.meeting.hint` | Terms for the next recording only. They join the session when you press Start. | Thuật ngữ chỉ dùng cho lần ghi kế tiếp. Chúng được thêm vào phiên khi bạn nhấn Bắt đầu. |
| `n7.meeting.none` | No meeting terms yet. | Chưa có thuật ngữ cuộc họp. |
| `n7.project.of.session` | Project of this meeting | Dự án của cuộc họp này |
| `err.glossaryfull` | The limit of 1,000 terms for this scope was reached. | Đã đạt giới hạn 1.000 thuật ngữ cho phạm vi này. |
| `err.glossarypinnedfull` | You can pin at most 50 terms in this scope. | Chỉ có thể ghim tối đa 50 thuật ngữ trong phạm vi này. |
| `err.glossaryconstraint` | This term could not be saved. | Không thể lưu thuật ngữ này. |
| `err.glossarytermlength` | A term must have 1 to 200 characters. | Thuật ngữ phải dài từ 1 đến 200 ký tự. |
| `err.glossarytargetrequired` | Type a translation or tick Keep the original. | Hãy nhập bản dịch hoặc chọn Giữ nguyên bản. |
| `err.glossarysamelanguage` | The original and translation languages must differ. | Ngôn ngữ gốc và ngôn ngữ dịch phải khác nhau. |
| `err.projectnamelength` | The project name must have 1 to 80 characters. | Tên dự án phải dài từ 1 đến 80 ký tự. |
| `err.projectnotelength` | The note can have at most 500 characters. | Ghi chú tối đa 500 ký tự. |
| `err.projectfull` | The limit of 100 projects was reached. | Đã đạt giới hạn 100 dự án. |
| `err.projectexists` | A project with this name already exists. | Đã có dự án trùng tên này. |
| `err.csvformat` | Unrecognised format. Nothing was imported. | Không nhận ra định dạng. Chưa nhập gì cả. |
| `err.csvtoolarge` | This file is too large to import. | Tệp này quá lớn để nhập. |
| `err.csvnottext` | This file is not a text file. | Tệp này không phải tệp văn bản. |
| `err.scopeinvalid` | That scope is not valid. | Phạm vi đó không hợp lệ. |
| `err.projectrequired` | Choose a project first. | Hãy chọn dự án trước. |
| `rec.notice.contextreduced` | Fewer terms were sent than planned because of Soniox limits. | Số thuật ngữ được gửi ít hơn dự kiến do giới hạn của Soniox. |
| `meet.set.title` | Meeting reminders | Nhắc họp |
| `meet.set.toggle` | Remind me to record when a meeting starts | Nhắc tôi ghi khi cuộc họp bắt đầu |
| `meet.set.limit` | Meetings in a web browser, such as Google Meet, are not detected yet. The app must be running, also when minimized to the tray. | Chưa nhận diện được các cuộc họp trong trình duyệt web, như Google Meet. Ứng dụng phải đang chạy, kể cả khi thu nhỏ vào khay hệ thống. |
| `meet.set.watching` | Watching for meetings | Đang theo dõi cuộc họp |
| `meet.set.off` | Off | Tắt |
| `meet.set.apps` | Watched apps | Ứng dụng theo dõi |
| `meet.set.snoozed` | Reminders paused until {time} | Tạm dừng nhắc đến {time} |
| `meet.set.silent` | You ignored 3 reminders in a row, so reminders are now silent (tray icon only). | Bạn đã bỏ qua 3 lời nhắc liên tiếp, nên các lời nhắc giờ ở chế độ im lặng (chỉ hiện biểu tượng ở khay hệ thống). |
| `meet.set.silent.reset` | Turn notifications back on | Bật lại thông báo |
| `meet.set.clear` | Clear reminder data | Xóa dữ liệu nhắc họp |
| `meet.perm.title` | Notifications | Thông báo |
| `meet.perm.unknown` | Not asked yet | Chưa hỏi |
| `meet.perm.denied` | Denied | Đã từ chối |
| `meet.perm.granted` | Allowed | Đã cho phép |
| `meet.perm.ask` | Allow notifications | Cho phép thông báo |
| `meet.perm.open` | Open System Settings | Mở Cài đặt hệ thống |
| `meet.perm.denied.hint` | Notifications are turned off for this app. Reminders will show in the tray icon and menu instead. | Thông báo đang tắt cho ứng dụng này. Lời nhắc sẽ hiện ở biểu tượng và menu trong khay hệ thống. |
| `meet.perm.admin` | The app is running as administrator, and Windows does not allow notifications in that mode. | Ứng dụng đang chạy với quyền quản trị viên, và Windows không cho phép thông báo ở chế độ đó. |
| `meet.invite.title` | Get a reminder when a meeting starts? | Nhận lời nhắc khi cuộc họp bắt đầu? |
| `meet.invite.body` | We can notify you when Zoom or Teams starts a call, so you do not forget to record. | Chúng tôi có thể báo cho bạn khi Zoom hoặc Teams bắt đầu cuộc gọi, để bạn không quên ghi. |
| `meet.invite.on` | Turn on | Bật |
| `meet.invite.later` | Not now | Để sau |
| `meet.legal.title` | Before you turn this on | Trước khi bật |
| `meet.legal.body` | Recording a meeting can require the consent of the other people, and the rules depend on where you and they are. You are responsible for telling participants and getting any consent required. This app only reminds you; it never starts recording by itself. | Ghi âm cuộc họp có thể cần sự đồng ý của những người khác, và quy định tùy thuộc vào nơi bạn và họ đang ở. Bạn có trách nhiệm thông báo cho người tham gia và xin mọi sự đồng ý cần thiết. Ứng dụng này chỉ nhắc bạn, không bao giờ tự bắt đầu ghi. |
| `meet.legal.ok` | I understand, turn on | Tôi hiểu, bật lên |
| `meet.legal.cancel` | Cancel | Hủy |
| `meet.notif.title` | Meeting in progress? | Đang có cuộc họp? |
| `meet.notif.body` | {app} looks active. Click to start recording. | {app} có vẻ đang hoạt động. Nhấp để bắt đầu ghi. |
| `meet.card.title` | Record this {app} meeting? | Ghi cuộc họp {app} này? |
| `meet.card.late` | Recording starts now. What was said before is not recorded. | Việc ghi bắt đầu ngay bây giờ. Phần đã nói trước đó sẽ không được ghi. |
| `meet.card.legal` | Tell the participants you are recording. You are responsible for any consent required. | Hãy báo cho người tham gia biết bạn đang ghi. Bạn có trách nhiệm xin mọi sự đồng ý cần thiết. |
| `meet.card.srchint` | Choose Both to also record the other people's voices. | Chọn Cả hai để ghi cả giọng của những người khác. |
| `meet.card.start` | Start recording | Bắt đầu ghi |
| `meet.card.snooze` | Later | Để sau |
| `meet.card.mute` | Do not remind me for {app} | Không nhắc cho {app} |
| `meet.tray.tip` | Looks like a {app} meeting | Có vẻ là cuộc họp {app} |
| `meet.tray.start` | Start recording {app} meeting | Bắt đầu ghi cuộc họp {app} |
| `meet.tray.toggle` | Meeting reminders | Nhắc họp |
| `meet.rec.started` | Recording started | Đã bắt đầu ghi |
| `meet.rec.stopped` | Recording stopped | Đã dừng ghi |
| `meet.set.hint1` | Only checks whether Zoom or Teams is running and playing or hearing sound. | Chỉ kiểm tra xem Zoom hoặc Teams có đang chạy và đang phát hoặc nghe âm thanh hay không. |
| `meet.set.hint2` | It does not read your meetings, window titles or calendar. | Không đọc cuộc họp, tiêu đề cửa sổ hay lịch của bạn. |
| `meet.set.hint3` | Nothing leaves this computer. | Không có gì rời khỏi máy tính này. |
| `set.tab.updates` | Updates | Cập nhật |
| `set.perm.hint.mic.notasked` | Not asked yet. Press Ask for permission and the system shows its prompt. | Chưa hỏi. Nhấn Xin quyền và hệ thống sẽ hiện hộp thoại yêu cầu. |
| `set.perm.hint.screen.notasked` | Not asked yet. The system asks the first time you press Start, or open System Settings and switch Sayboth on. | Chưa hỏi. Hệ thống sẽ hỏi lần đầu bạn nhấn Bắt đầu, hoặc mở Cài đặt hệ thống và bật Sayboth. |
| `set.perm.hint.screen.denied` | Still off. Open System Settings, switch Sayboth on under Screen & System Audio Recording, then restart the app. | Vẫn đang tắt. Mở Cài đặt hệ thống, bật Sayboth trong mục Ghi màn hình và âm thanh hệ thống, rồi khởi động lại ứng dụng. |
| `set.perm.hint.ax.notasked` | Not asked yet. Optional: only the selected-text toolbar needs it. To use it, open System Settings and add Sayboth to Accessibility. | Chưa hỏi. Không bắt buộc: chỉ thanh công cụ văn bản đã chọn cần quyền này. Để dùng, mở Cài đặt hệ thống và thêm Sayboth vào Trợ năng. |
| `doc.title.main` | Sayboth | Sayboth |
| `doc.title.quick` | Quick Translate | Dịch nhanh |
| `doc.title.ask` | Ask AI | Hỏi AI |
| `doc.title.capture` | Capture | Chụp màn hình |
| `doc.title.subtitle` | Subtitles | Phụ đề |
| `sub.lock` | Lock position | Khóa vị trí |
| `sub.lock.note` | Stops the subtitle window from being dragged or resized. | Không cho kéo hoặc đổi kích thước cửa sổ phụ đề. |
| `sub.clickthrough` | Click-through mode | Chế độ xuyên chuột |
| `sub.clickthrough.note` | Mouse clicks go through the subtitles to the window below. The subtitle toolbar cannot be clicked while this is on, so turn it off here. | Nhấp chuột sẽ xuyên qua phụ đề đến cửa sổ bên dưới. Khi bật chế độ này không thể nhấp vào thanh công cụ phụ đề, nên hãy tắt tại đây. |
| `ask.chip.what_now` | What now | Giờ làm gì |
| `ask.chip.more` | More | Thêm |
| `set.ai.chips.title` | Quick actions | Thao tác nhanh |
| `set.ai.chips.hint` | The buttons under the Ask AI box. Each one sends its prompt with the language variables filled in. Changes are saved straight away. | Các nút bên dưới ô Hỏi AI. Mỗi nút gửi câu lệnh của nó với các biến ngôn ngữ đã được điền. Thay đổi được lưu ngay. |
| `set.ai.chips.load_err` | Could not load the quick actions. | Không thể tải các thao tác nhanh. |
| `set.ai.chips.count` | {n} of {max} actions | {n}/{max} thao tác |
| `set.ai.chips.add` | Add action | Thêm thao tác |
| `set.ai.chips.add_template` | Add "What now" | Thêm "Giờ làm gì" |
| `set.ai.chips.restore` | Restore the 3 default actions | Khôi phục 3 thao tác mặc định |
| `set.ai.chips.restore_blocked` | Delete or rename an action first: restoring the 3 defaults would go over the limit. | Hãy xóa hoặc đổi tên một thao tác trước: khôi phục 3 thao tác mặc định sẽ vượt quá giới hạn. |
| `set.ai.chips.full` | The limit of {max} actions is reached. Delete one to add another. | Đã đạt giới hạn {max} thao tác. Hãy xóa một thao tác để thêm thao tác khác. |
| `set.ai.chips.empty` | No quick actions. The row under the Ask AI box is hidden. Add one or restore the defaults. | Chưa có thao tác nhanh. Hàng bên dưới ô Hỏi AI sẽ được ẩn. Hãy thêm một thao tác hoặc khôi phục mặc định. |
| `set.ai.chip.window_tag` | last {n} min | {n} phút gần nhất |
| `set.ai.chip.up` | Move {name} up | Chuyển {name} lên |
| `set.ai.chip.down` | Move {name} down | Chuyển {name} xuống |
| `set.ai.chip.edit` | Edit {name} | Sửa {name} |
| `set.ai.chip.edit_btn` | Edit | Sửa |
| `set.ai.chip.delete` | Delete {name} | Xóa {name} |
| `set.ai.chip.delete_title` | Delete {name}? | Xóa {name}? |
| `set.ai.chip.delete_body` | Delete the action "{name}"? Past chats keep their messages. | Xóa thao tác "{name}"? Các cuộc trò chuyện trước đây vẫn giữ tin nhắn. |
| `set.ai.chip.new` | New action | Thao tác mới |
| `set.ai.chip.editing` | Edit action | Sửa thao tác |
| `set.ai.chip.name` | Name | Tên |
| `set.ai.chip.prompt` | Prompt | Câu lệnh |
| `set.ai.chip.insert_var` | Insert variable | Chèn biến |
| `set.ai.chip.pick_var` | Choose... | Chọn... |
| `set.ai.chip.window` | Recent minutes | Số phút gần nhất |
| `set.ai.chip.window_hint` | 0 = the whole transcript. Otherwise only the last minutes (0 to 120). | 0 = toàn bộ bản ghi lời. Nếu không, chỉ lấy số phút gần nhất (0 đến 120). |
| `set.ai.chip.preview` | Preview | Xem trước |
| `set.ai.chip.pv_sample` | Sample data | Dữ liệu mẫu |
| `set.ai.chip.pv_latest` | My latest session | Phiên gần nhất của tôi |
| `set.ai.chip.pv_len` | {n} of {max} characters after filling in | {n}/{max} ký tự sau khi điền |
| `set.ai.chip.reset` | Reset to default | Đặt lại mặc định |
| `set.ai.chip.saved` | Saved. | Đã lưu. |
| `set.ai.chip.added` | Action added. | Đã thêm thao tác. |
| `set.ai.chip.deleted` | Action deleted. | Đã xóa thao tác. |
| `set.ai.chip.reset_done` | Action reset to its default. | Đã đặt lại thao tác về mặc định. |
| `set.ai.chip.restored` | The 3 default actions are back. | Đã khôi phục 3 thao tác mặc định. |
| `set.ai.chip.err.name_empty` | Enter a name. | Hãy nhập tên. |
| `set.ai.chip.err.name_long` | The name is longer than 24 characters. | Tên dài hơn 24 ký tự. |
| `set.ai.chip.err.name_dup` | Another action already has this name. | Đã có thao tác khác dùng tên này. |
| `set.ai.chip.err.prompt_empty` | Enter a prompt. | Hãy nhập câu lệnh. |
| `set.ai.chip.err.prompt_long` | The prompt is longer than 1000 characters. | Câu lệnh dài hơn 1000 ký tự. |
| `set.ai.chip.err.window_range` | Recent minutes must be a whole number from 0 to 120. | Số phút gần nhất phải là số nguyên từ 0 đến 120. |
| `set.ai.chip.err.var_unknown` | Unknown variable: {names}. Did you mean {hint}? Write %% for a literal percent sign. | Biến không xác định: {names}. Có phải ý bạn là {hint}? Viết %% để hiện một dấu phần trăm. |
| `set.ai.chip.err.expanded` | With the longest values, the prompt could reach {n} characters. The limit is {max}. Shorten it. | Với các giá trị dài nhất, câu lệnh có thể lên tới {n} ký tự. Giới hạn là {max}. Hãy rút ngắn lại. |
| `set.ai.chip.err.limit_reached` | The limit of 8 actions is reached. | Đã đạt giới hạn 8 thao tác. |
| `set.ai.chip.err.not_found` | This action no longer exists. The list was reloaded. | Thao tác này không còn tồn tại. Danh sách đã được tải lại. |
| `set.ai.chip.err.no_default` | This action has no default to go back to. | Thao tác này không có mặc định để quay về. |
| `set.ai.chip.err.invalid` | The action is not valid. | Thao tác không hợp lệ. |
| `set.ai.chip.err.my_name_length` | The name is longer than 40 characters. | Tên dài hơn 40 ký tự. |
| `set.ai.chip.err.reply_lang_invalid` | The reply language is not valid (16 characters at most). | Ngôn ngữ trả lời không hợp lệ (tối đa 16 ký tự). |
| `set.ai.chip.err.generic` | Something went wrong. Try again. | Đã xảy ra lỗi. Hãy thử lại. |
| `set.ai.chip.who` | You and the reply language | Bạn và ngôn ngữ trả lời |
| `set.ai.chip.my_name` | My name | Tên của tôi |
| `set.ai.chip.my_name_hint` | Used by %my_name%. Up to 40 characters. Empty = not set. | Được dùng bởi %my_name%. Tối đa 40 ký tự. Để trống = chưa đặt. |
| `set.ai.chip.reply_lang` | AI reply language | Ngôn ngữ trả lời của AI |
| `set.ai.chip.reply.target` | The session's translation language | Ngôn ngữ dịch của phiên |
| `set.ai.chip.reply.ui` | The app language | Ngôn ngữ của ứng dụng |
| `set.ai.chip.reply.fixed` | A fixed language | Một ngôn ngữ cố định |
| `set.ai.chip.reply_fixed` | Fixed reply language | Ngôn ngữ trả lời cố định |
