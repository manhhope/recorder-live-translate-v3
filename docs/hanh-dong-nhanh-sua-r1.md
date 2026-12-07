# Sửa review hành động nhanh: vòng 1/3 (R-01 đến R-04)

**KẾT QUẢ: cả 4 mục R-01..R-04 đã sửa; mọi lệnh kiểm đạt.** Chờ reviewer chạy lại (vòng 2/3), việc kết luận GO là của reviewer, không phải của developer.

- Nhánh: `feat/hanh-dong-nhanh` (worktree `/Volumes/Node/rlt-hanh-dong-nhanh`), review gốc `docs/review-hanh-dong-nhanh.md` (commit `95d7c74`).
- Spec đối chiếu: `projects/recorder-live-translate/docs/spec-hanh-dong-nhanh.md`.
- Chỉ sửa `src/ai/ChipsEditor.svelte`, `src/locales/en.json`, `src/locales/pt-PT.json`, `test/e2e/hanh-dong-nhanh.spec.ts`. Không đụng lõi Rust.

## 1. Từng mục

| Mục | Trạng thái | Commit sửa | Bằng chứng |
|---|---|---|---|
| R-01 Đặt lại từng chip không có hộp xác nhận (AC-165.3) | **Đã sửa** | `d0a3bbe` (tinh chỉnh a11y `0aad190`) | Bấm "Reset to default" mở `alertdialog` (`data-testid=chip-reset-confirm`), focus ở nút Hủy, Esc = hủy và trả focus về nút Reset. Hủy hoặc Esc: 0 lệnh `ai_chip_reset`, tên/prompt/khung giữ nguyên. Chỉ nút "Reset" mới gọi lệnh (đúng 1 lệnh). 5 test e2e x 2 ngôn ngữ (xem mục 3). |
| R-02 "Restore the 3 default actions" không có hộp xác nhận, ca vượt 8 chỉ vô hiệu nút (AC-161.2) | **Đã sửa** | `d0a3bbe`, `0aad190` | Bấm mở hộp xác nhận nêu số chip tự tạo được giữ và dồn xuống (`{n}`); Hủy/Esc = 0 lệnh `ai_chips_restore_defaults`, thứ tự không đổi. Ca tổng sau khôi phục = 8 vẫn cho (có hộp xác nhận). Ca tổng = 9 (6 chip tự tạo): nút **không còn bị vô hiệu**, bấm hiện hộp giải thích (`chip-restore-blocked`) nêu tổng 9, giới hạn 8, cần xóa 1; chỉ có nút Đóng, không có nút Khôi phục, 0 lệnh gửi, 0 thay đổi. Đã bỏ `title` kiểu cũ. |
| R-03 Thiếu `set.ai.chip.prompt.note` (AC-164.3) | **Đã sửa** | `34665ec` | Khóa có ở en và pt-PT (không tiếng Việt), hiện ngay dưới ô Prompt (`data-testid=chip-prompt-note`) cho cả chip mới lẫn chip đang sửa. Test kiểm nội dung đúng ngôn ngữ ("word for word" / "palavra por palavra"), không có chữ Việt, nằm dưới ô Prompt. |
| R-04 Thiếu `set.ai.chip.warn.secret` (spec mục 9) | **Đã sửa** | `34665ec` | Khóa có ở en và pt-PT, câu chữ đúng từng ký tự theo bảng spec mục 18.3, hiện trong ô sửa (`chip-warn-secret`). Test so câu chữ nguyên văn cả hai ngôn ngữ. |
| R-05, R-06 (💭, không phải lỗi) | Ghi nhận | | R-05: báo cáo này có mục "Lệch spec còn lại" (mục 5). R-06: giới hạn mock vẫn còn, xem mục 6. |

### Việc ngoài danh sách R-01..R-04 nhưng cùng một thao tác (đối chiếu từng AC)

- **AC-160.5** (hộp xóa): spec đòi focus ở nút Hủy và Esc = hủy. Mã cũ có `alertdialog` nhưng không focus Hủy, không bắt Esc. Đã sửa bằng cùng cơ chế với R-01/R-02, có test (`AC-160.5`, 0 lệnh `ai_chip_delete` khi Esc).
- Ba hộp xác nhận dùng chung một trạng thái `confirm` (xóa, đặt lại, khôi phục/chặn), nên mở hộp này thì hộp kia đóng.

## 2. Test: viết theo spec, không xóa, không bỏ qua

- `git diff 95d7c74..HEAD -- test` chỉ có dòng thêm (+219 dòng ở `test/e2e/hanh-dong-nhanh.spec.ts`), 0 dòng bị xóa, 0 `test.skip`, 0 `.fixme`, 0 `.only`.
- Hai test **cũ** đã được bổ sung một bước bấm xác nhận (không bỏ assertion nào): `sua chip mac dinh ... 'Dat lai'` (thêm bấm `chip-reset-ok`) và `xoa: ... khoi phuc 3 chip` (thêm bấm `chip-restore-ok`). Lý do: test cũ khẳng định hành vi trái spec (đặt lại và khôi phục chạy ngay không hỏi). Đây là điểm chủ/reviewer nên nhìn kỹ.
- Kiểm "đỏ": chạy bộ e2e mới trên **mã cũ** của `ChipsEditor.svelte` (`95d7c74`): 16+ test fail (cả hai test cũ đã sửa lẫn các test mới của R-01, R-02, AC-160.5, R-03/R-04), tức test thật sự bắt được lỗi; trên mã mới tất cả đạt.

## 3. Test e2e mới (mỗi cái chạy ở en và pt-PT, trừ test chuỗi dùng chung)

1. `R-01 / AC-165.3: 'Dat lai' hoi alertdialog, focus o Huy, Esc = huy, Huy = 0 lenh ... Xac nhan moi dat lai`
2. `R-01 ... dat lai sau khi sua name / prompt / window (Summarise)`: 3 test, Hủy giữ bản sửa, Xác nhận về mặc định
3. `R-01 ... 'What now' doi khung 10 phut roi dat lai qua hop xac nhan`
4. `R-02 / AC-161.2: 'Khoi phuc 3 chip' hoi xac nhan; Esc va Huy = 0 lenh ...; Xac nhan dua 3 chip len dau, chip tu tao don xuong`
5. `R-02 ... tong = 8 duoc phep (co hop xac nhan)`
6. `R-02 ... tong 9 bi chan, hop giai thich neu so chip, chi co nut dong, 0 lenh, 0 thay doi`
7. `AC-160.5: hop xac nhan xoa co focus o Huy va Esc = huy`
8. `R-03 + R-04: ghi chu prompt va dong nhac khong dat mat khau/khoa` (chip mới và chip đang sửa)
9. `Khoa chuoi moi ... co du trong en va pt-PT, khong chua tieng Viet, khong trung nhau` (đọc thẳng hai file locale, 10 khóa mới, kiểm câu chữ gốc của `warn.secret`)

Tổng: `hanh-dong-nhanh.spec.ts` từ 25 lên 46 test chạy được ở chromium (21 test mới).

## 4. Khóa giao diện mới

Có ở `en.json` và `pt-PT.json`, cùng bộ 10 khóa (đã bỏ khóa `set.ai.chips.restore_blocked` không còn dùng): `set.ai.chip.prompt.note`, `set.ai.chip.warn.secret`, `set.ai.chip.reset_title`, `set.ai.chip.reset_body`, `set.ai.chip.reset_ok`, `set.ai.chips.restore_title`, `set.ai.chips.restore_body`, `set.ai.chips.restore_ok`, `set.ai.chips.restore_blocked_title`, `set.ai.chips.restore_blocked_body`. `npm run test:i18n` và `scan:i18n` đạt (xem mục 7).

## 5. Lệch spec còn lại (phát hiện khi đối chiếu, KHÔNG nằm trong R-01..R-04, chưa sửa)

- **AC-165.3**: spec ghi nút "Reset to default" "chỉ bật khi khác mặc định" và với chip trống tự tạo thì "nút bị vô hiệu kèm giải thích". Mã hiện **ẩn hẳn** nút (không vô hiệu kèm giải thích) khi chip chưa khác mặc định hoặc là chip tự tạo. Reviewer không nêu mục này và test cũ khẳng định `toHaveCount(0)`. Em không đổi để khỏi mở rộng phạm vi; nếu reviewer muốn bám sát chữ của spec thì cần giao thêm.
- Phần lõi Rust, biến prompt, "What now" song ngữ: không đối chiếu lại, theo kết luận ĐẠT của review.

## 6. Giới hạn

- e2e chạy trên lớp Tauri giả (`tauri-mock.ts`), chứng minh giao diện chứ không chứng minh lõi Rust. Hộp xác nhận chỉ gọi lệnh lõi sau khi bấm xác nhận, điều này kiểm được ở mức số lệnh gửi sang mock.
- Chưa kiểm tay trên Windows thật, chưa chạy mô hình AI thật (AC-163.5).

## 7. Output thật của các lệnh (chạy ở HEAD `0aad190`, worktree `/Volumes/Node/rlt-hanh-dong-nhanh`)

| Lệnh | Kết quả | Thoát |
|---|---|---|
| `cargo test --workspace` | 80 nhóm kết quả, **1838 passed, 0 failed, 6 ignored** | 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | `Finished dev profile ... target(s) in 0.58s`, không cảnh báo | 0 |
| `npm run test:unit` | tests 282, **pass 282, fail 0**, skipped 0 | 0 |
| `npm run test:i18n` | tests 14, **pass 14, fail 0** | 0 |
| `npm run test:api` | tests 7, **pass 7, fail 0** | 0 |
| `npm run test:release` | tests 11, **pass 11, fail 0** | 0 |
| `RLT_E2E_PORT=4191 npx playwright test --project=chromium` | **765 passed**, 204 skipped (file `ux-shots.spec.ts` tự bỏ qua trừ khi `UX_SHOTS=1`), 0 failed (1,8 phút) | 0 |
| `RLT_E2E_PORT=4192 npx playwright test --project=chromium-win` (chạy sau, không song song) | **73 passed**, 0 failed (20,4 s) | 0 |
| `npm run check:caps` | `OK: 171 lenh goi tu api.ts, 171 nam trong manifest va deu duoc cap quyen` và 6 dòng OK còn lại | 0 |
| `npm run scan:i18n` | `Quet 166 tep trong src/ ... So chuoi cung tim thay: 0` | 0 |

So với review gốc: chromium từ 744 lên 765 passed (+21 test mới), mọi bộ khác không đổi, không có lệnh nào không đạt.

Ghi chú: Playwright ghi đè các ảnh `test/e2e/screenshots/*.png` đã theo dõi bởi git; đã hoàn lại bằng `git checkout -- test/e2e/screenshots` sau mỗi lần chạy.
`svelte-check` không dùng làm cổng (đã có sẵn ~500 lỗi cấu hình `allowImportingTsExtensions`/kiểu node ở cả mã gốc). Cảnh báo a11y của Svelte do mã mới sinh ra (alertdialog thiếu `tabindex`) đã xử lý ở `0aad190`; còn một cảnh báo cũ có từ `95d7c74` (`<li role="alertdialog">`), không thuộc phạm vi.

## 8. Merge sang `feat/chon-ngon-ngu-co`

Merge bằng merge commit (`--no-ff`), không rebase, trong worktree `/Volumes/Node/rlt-chon-ngon-ngu-co`. `feat/chon-ngon-ngu-co` (trước đó ở `c8b2b3a`, đã chứa chip `95d7c74` nhờ dựng trên `main` cục bộ) nhận:

- `f6cbd0a` Merge feat/hanh-dong-nhanh (lấy `34665ec`, `d0a3bbe`), không xung đột.
- `048b9aa` commit riêng thêm 10 khóa mới vào `src/locales/vi.json` (nhánh này có thêm ngôn ngữ vi nên `test:i18n` báo thiếu 10 khóa sau merge; đã dịch sang tiếng Việt và bỏ khóa `restore_blocked` không còn dùng). Commit này chỉ nằm ở `feat/chon-ngon-ngu-co`, vì `feat/hanh-dong-nhanh` không có `vi.json`.
- `1467792` Merge lần 2 (lấy `0aad190` tabindex và báo cáo này). Báo cáo này được hoàn tất sau lần merge 2, nên bản trên `feat/chon-ngon-ngu-co` có thể kém một commit docs so với bản trên `feat/hanh-dong-nhanh` (không ảnh hưởng mã).

`git log --merges` trên `feat/chon-ngon-ngu-co` cho `1467792`, `f6cbd0a`, rồi `2cc5955` (merge cũ có sẵn).

Kiểm trên nhánh đã merge (HEAD `1467792`):

| Lệnh | Kết quả |
|---|---|
| `npm run test:i18n` | tests 20, pass 20, fail 0 (có `vi`) |
| `npm run scan:i18n` | chuỗi cứng: 0 |
| `npm run test:unit` | pass 285, fail 0 |
| `npm run check:caps` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | Finished, không cảnh báo |
| Playwright chromium (cổng 4195) | **791 passed**, 205 skipped, 0 failed |
| Playwright chromium-win (cổng 4196) | **73 passed**, 0 failed |

(`cargo test --workspace`, `test:api`, `test:release` không chạy lại trên nhánh merged vì lần merge không đụng Rust hay `src/lib`; đã chạy đầy đủ trên `feat/hanh-dong-nhanh` ở mục 7.)

Trạng thái ref: không có tag mới (chỉ còn `v3.0.3`, `v3.0.4`, `v3.0.5` có từ trước), `main` vẫn `2cc5955`, `origin/main` vẫn `ba0ad90`, không push.

## 9. Việc của chủ và reviewer (không làm trong job này)

- Reviewer chạy lại vòng 2/3 trên `feat/hanh-dong-nhanh` từ commit `0aad190` (hoặc commit báo cáo ngay sau).
- Chủ quyết định lúc nào đưa hành động nhanh vào `main` và xử lý chênh lệch `main` cục bộ (`2cc5955`, đã chứa bản merge cũ chưa sửa R-01..R-04) với `origin/main` (`ba0ad90`). Job này **không** đụng `main`, không push, không tag: `main` vẫn `2cc5955`, `origin/main` vẫn `ba0ad90`.
- Chủ tự xem hộp xác nhận trên giao diện thật để đánh giá chữ và trải nghiệm.
