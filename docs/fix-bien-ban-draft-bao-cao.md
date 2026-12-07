# Sửa lỗi Biên bản: luôn báo "No connection", nút "Draft with AI" bị tắt

Nhánh: `fix/bien-ban-draft-no-connection` (tách từ origin/main = `cdb5f80`, chưa merge vào `main`).
Commit: `264b08a` (một commit; `main` vẫn ở `cdb5f80`).

## 1. Triệu chứng

Mở Biên bản từ màn Xuất. Ô chọn nhà cung cấp hiện "Javis (trợ lý của bạn)" chấm xanh, Hỏi AI chạy được. Nhưng Biên bản luôn hiện "No connection. You can still open, edit and export saved minutes." và nút "Draft with AI" bị tắt.

## 2. Nguyên nhân gốc

Điều kiện chạy của Biên bản lệch với ô chọn nhà cung cấp. Có hai chỗ.

1. Truyền điều kiện: `src/ai/AskAiPopup.svelte` dòng 714 (bản gốc):
   `canRun={ready && !needConsent && !useJv}`.
   - `!useJv` làm `canRun` luôn `false` mỗi khi ô chọn đang là Javis. Đó chính là ca của chủ. Dòng này đến từ commit `a30ecf2` (giao diện Hỏi AI qua Javis).
   - Cũng ở dòng 163-164, khi `useJv` thì `ready` và `needConsent` trả trạng thái của Javis chứ không phải của nhà cung cấp thường. Dù bỏ `!useJv`, điều kiện vẫn đọc nhầm nguồn.
2. Hiển thị: `src/ai/MinutesCard.svelte` dòng 188 (bản gốc) in `min.draft.offline` ("No connection...") cho mọi nguyên nhân `!canRun`. Dòng 198/201: `disabled={!canRun || ...}`. Vì vậy thông báo sai, nó không nói đúng lý do.

Phía backend khớp với cách hiểu này:
- `src-tauri/src/ai/minutes.rs:45` gọi `svc.draft_minutes(...)`.
- `crates/rlt-ai/src/service.rs`: `draft_minutes` (dòng 647) và `resolve_provider` (dòng 720) chỉ nhận nhà cung cấp thường (`ProviderKind` có dòng cài đặt, có khoá và đã đồng ý gửi). `provider_for` (dòng 437) cũng vậy.
- Javis (`crates/rlt-ai/src/javis_ask.rs`) đi qua luồng chat riêng (kiểm brain, hộp đồng ý riêng), không đi qua `LlmProvider`. Rust không có đường nào để Javis soạn biên bản.

Nghĩa là điều kiện "chạy được Biên bản" phải đọc nhà cung cấp thường sẽ được gọi thật, độc lập với ô chọn.

## 3. Cách sửa (không bỏ, không vòng qua kiểm tra kết nối)

- `src/ai/minutes-gate.ts` (mới): hàm thuần `minutesGate({ useJavis, provider })` và `providerReady`. `canRun` = nhà cung cấp thường sẵn sàng (có khoá, hoặc `compat` có tên model) VÀ đã đồng ý gửi. Không có đường nào bỏ qua đồng ý.
- `AskAiPopup.svelte`:
  - dùng `providerReady` cho `ready`;
  - `minGate` tính từ nhà cung cấp thường;
  - hộp đồng ý của nhà cung cấp thường chỉ hiện khi ô chọn không phải Javis (tránh hiện nhầm hộp đồng ý sai nhà cung cấp);
  - `canRun={minGate.canRun}`, truyền thêm `notice` và `providerName`.
- `MinutesCard.svelte`:
  - khi Javis đang chọn và có nhà cung cấp thường sẵn sàng: Draft bật và hiện ghi chú `min-via` nói rõ sẽ dùng nhà cung cấp nào;
  - khi Javis đang chọn mà không có nhà cung cấp thường sẵn sàng: Draft vẫn tắt nhưng báo đúng nguyên nhân (`min.draft.javis_none`), không còn "No connection".
- i18n en, pt-PT, vi: khoá `min.draft.javis_none`, `min.draft.javis_via`.
- Nhà cung cấp thường (Gemini, OpenAI, Ollama/compat...) giữ nguyên hành vi cũ: có khoá và đã đồng ý thì Draft bật, thiếu thì vẫn báo "No connection" như trước.

### Quyết định thiết kế cần chủ biết

Javis chưa phải một "engine soạn biên bản" ở Rust. Làm nó thành engine là việc thiết kế riêng (đồng ý, brain, kết quả dài, huỷ), không kiểm chứng được nếu không có Javis thật, nên em không làm trong bản sửa này. Hệ quả:

- Javis đang chọn + có một nhà cung cấp thường sẵn sàng và đã đồng ý: Draft bật, chạy bằng nhà cung cấp thường đó, có ghi chú nêu tên.
- Javis đang chọn + KHÔNG có nhà cung cấp thường nào sẵn sàng: Draft vẫn tắt, nhưng thông báo đúng sự thật. Ca này vẫn chưa "chạy được" bằng Javis thuần. Muốn Javis soạn biên bản thuần thì cần thêm công việc phía Rust.

## 4. File đã đổi

- `src/ai/minutes-gate.ts` (mới)
- `src/ai/minutes-gate.test.ts` (mới)
- `src/ai/AskAiPopup.svelte`
- `src/ai/MinutesCard.svelte`
- `src/locales/en.json`, `src/locales/pt-PT.json`, `src/locales/vi.json`
- `package.json` (thêm `minutes-gate.test.ts` vào `test:unit`)
- `test/e2e/bien-ban-javis.spec.ts` (mới)
- `docs/fix-bien-ban-draft-bao-cao.md` (file này)

Không sửa Rust.

## 5. Test đã thêm

- Unit `src/ai/minutes-gate.test.ts`: ma trận (Javis hoặc thường) x (có khoá, chưa khoá, đã đồng ý, chưa đồng ý, `compat` có/không model), kiểm dòng `<MinutesCard` trong `AskAiPopup.svelte` dùng `minGate.canRun` và không còn đọc `useJv|ready|needConsent`, kiểm khoá i18n mới có ở pt-PT và vi.
- Playwright `test/e2e/bien-ban-javis.spec.ts` (chạy cả en và pt-PT):
  1. Javis đang chọn, Gemini có khoá và đã đồng ý: Draft bật, không có "No connection", có ghi chú nêu Gemini, bấm Draft thì gọi đúng lệnh của Gemini.
  2. Javis đang chọn, không có nhà cung cấp thường sẵn sàng: Draft tắt, báo đúng nguyên nhân Javis (không phải "No connection").
  3. Javis đang chọn, Gemini có khoá nhưng chưa đồng ý: không chạy ngầm, không hiện hộp đồng ý sai nhà cung cấp.
  4. Đổi lại nhà cung cấp thường: không còn ghi chú Javis, Draft vẫn bật.
  5. Gemini và OpenAI (có khoá, đã đồng ý): Draft bật, không ghi chú Javis, gọi đúng nhà cung cấp.
  6. Nhà cung cấp thường không có khoá: vẫn báo "No connection" như cũ, Draft tắt.

## 6. Kết quả test thật

### Trước khi sửa (cùng spec chạy trên code cũ): test kịch bản chủ báo bị FAIL

File lưu: `/tmp/rlt-fix/truoc-sua.txt`. Test 1 (Javis đang chọn, Gemini đã khoá và đồng ý) trong `bien-ban-javis.spec.ts:22` fail ở cả en và pt-PT:

```
Running 2 tests using 2 workers
  ✘  2 [chromium] › test/e2e/bien-ban-javis.spec.ts:22:5 › Bien ban khi o chon la Javis (pt-PT) › Javis dang chon, Gemini da co khoa va da dong y: Draft bat, KHONG co 'No connection', ...
  ✘  1 [chromium] › test/e2e/bien-ban-javis.spec.ts:22:5 › Bien ban khi o chon la Javis (en) › ...
    Error: expect(locator).toBeEnabled() failed
    Locator:  getByTestId('min-card').getByRole('button', { name: /^Draft with AI/ })
    Expected: enabled
    Received: disabled
    Timeout:  7000ms
       18 × locator resolved to <button disabled type="button" class="btn sm primary" data-testid="min-draft">Draft with AI</button>
         - unexpected value "disabled"
      27 |       await expect(draftBtn(rlt)).toBeEnabled();
```

(Lần chạy đầu trên code cũ với đủ kịch bản cho 8 fail và 6 pass; các fail thêm là do thiếu khoá i18n/ghi chú mới. Test 1 ở trên là tái hiện hành vi thuần.)

### Sau khi sửa

Playwright, ba spec Biên bản và Javis (`bien-ban-javis`, `ai-summary`, `ask-javis`), chromium, en và pt-PT:

```
  ✓  65 [chromium] › test/e2e/bien-ban-javis.spec.ts:22:5 › ... (en) › Javis dang chon, Gemini da co khoa va da dong y: Draft bat, KHONG co 'No connection', ... (425ms)
  ✓  72 [chromium] › test/e2e/bien-ban-javis.spec.ts:22:5 › ... (pt-PT) › ... (465ms)
  ...
  78 passed (18.0s)
```

Hồi quy Playwright (`ai-cli`, `ask-ai*`, `ask-bubble`, `hoan-thien-1-ai-tab`, `ux-2-hop-thoai-va-vung-doc`, `ux-u03-u25-ai-gon`):

```
Running 194 tests using 4 workers
  194 passed (40.1s)
```

Unit và i18n:

```
npm run test:unit  -> ℹ tests 309 / ℹ pass 309 / ℹ fail 0
npm run test:i18n  -> 20 pass
npm run scan:i18n  -> 0 chuỗi cứng
```

Log đầy đủ: `/tmp/rlt-fix/sau-sua-1.txt`, `/tmp/rlt-fix/sau-sua-2.txt`.

## 7. Chưa kiểm chứng

- Chưa chạy với Javis thật, hay với nhà cung cấp thật (Gemini, OpenAI, Ollama). Test dùng lớp Tauri giả (`test/e2e/tauri-mock.ts`), nên chỉ chứng minh điều kiện bật/tắt và lệnh được gọi, không chứng minh nội dung biên bản.
- Chưa chạy app Tauri thật, chưa build Windows. Không đổi Rust, nên không chạy `cargo test`.
- Ca Javis là nhà cung cấp duy nhất (không có nhà cung cấp thường nào) vẫn chưa soạn được biên bản, xem mục "Quyết định thiết kế".
- Chạy Playwright chỉ ở chromium, chưa chạy trong WebView của Tauri.

## 8. Việc còn lại cho chủ

- Xem và merge nhánh `fix/bien-ban-draft-no-connection` (em không merge vào `main`).
- Thử lại trong app thật với Javis đã kết nối, và với một nhà cung cấp thường đã đồng ý gửi, để xác nhận nút Draft bật và biên bản ra.
- Quyết định có làm Javis thành engine soạn biên bản thuần hay không (việc riêng, cần thiết kế ở Rust).

## 9. Nhánh và commit

Nhánh `fix/bien-ban-draft-no-connection`, commit `264b08a`, worktree `projects/rlt-fix-bien-ban`. `git rev-parse main` = `cdb5f80`, không bị đụng.
