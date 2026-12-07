# Bản thử 2 (Windows): origin/main cộng nhánh nối lease, CHƯA qua reviewer

Ngày: 2026-12-07. Người làm: Developer. Nhánh thử `test/ban-thu-2`. **Không đưa vào main, không tag, không release công khai.** Bản này gồm **mã chưa qua reviewer** (`feat/noi-lease`), chỉ để chủ thử.

Kết luận ngắn: **dựng được** installer Windows NSIS (không ký) bằng GitHub Actions `workflow_dispatch`, đã tải về, sha256 khớp, URL server Mac mini nằm trong binary. Test tự động đều xanh. Chưa ai cài và chạy bản này trên Windows thật (máy dev là macOS), phần đó là việc của chủ (mục 6, 7).

## 1. Nhánh và commit

| Mục | Giá trị |
|---|---|
| Worktree | `/Volumes/Node/rlt-ban-thu-2` |
| Gốc | `origin/main` = `cdb5f8062be98296bc95b2344157e2f4d3b16e9c` (đã `git fetch`, vẫn đúng giá trị này lúc kết thúc) |
| Nhánh đem vào | `feat/noi-lease` @ `861588308fd39ba22117781c93e0e9a732e7756a` (HEAD thật là `8615883`, 11 commit trên main) |
| **Merge commit** (2 parent, `--no-ff`, không squash, không rebase) | `c0acd1720e21c8001ac6d5c439c38e9be8474b5d` |
| Commit thêm sau merge | `cc50755` + `684ddfe` (workflow CI), `4778144` (đổi tên 10 file có dấu `:`) |
| Đầu nhánh = commit đã dựng | `477814453ba6b174441eec447c0cc0be6b8fe163` (log Actions ghi `HEAD=...`) |

Kiểm lại: `git cat-file -p c0acd17` ra `parent cdb5f80...` và `parent 8615883...`; `git log --graph --oneline` thấy đường gộp hai nhánh.

### Ba commit thêm ngoài merge (và vì sao)

1. `cc50755`, `684ddfe`: `.github/workflows/win-test-build.yml` mới trên nhánh này: chỉ `workflow_dispatch`, build NSIS không ký, đặt `RLT_ACCOUNT_API_BASE`, kiểm URL trong binary, upload artifact 7 ngày. Lần đầu em đặt tên `win-ban-thu.yml` thì `gh workflow run` trả 404 ("not found on the default branch"). GitHub chỉ cho dispatch workflow đã đăng ký; `win-test-build` đã đăng ký từ các nhánh `test/win-build-*` trước đó, nên em dùng lại tên đó.
2. `4778144`: **main hiện không checkout được trên Windows.** `origin/main` chứa 10 file tên có dấu `:` (`docs/n2-kiem-chung/check:caps.txt`, `scan:i18n.txt`, `test:api.txt`, `test:i18n.txt`, `test:unit.txt` và 5 file tương tự trong `docs/n5-kiem-chung/`). Lần dispatch đầu (run `47858048694`) hỏng ngay ở `actions/checkout` với `error: invalid path 'docs/n2-kiem-chung/check:caps.txt'`. Em chỉ **đổi tên** (`:` thành `-`), nội dung giữ nguyên. Đây không phải mã sản phẩm. **Đề xuất cho chủ (ngoài phạm vi, em không tự sửa main):** đổi tên các file này trên main, nếu không mọi bản dựng Windows từ main và mọi người dùng Windows clone repo đều gặp lỗi này. Các nhánh `test/win-build-*` cũ build được vì chúng cắt từ main trước khi các file này được thêm.

Test tự động ở mục 3 chạy trên `c0acd17` (merge). Ba commit thêm chỉ đụng workflow và tên file docs, không đụng `src/`, `src-tauri/`, `crates/`.

## 2. Kết quả kiểm: không có tag, release, hay thay đổi main

| Kiểm | Kết quả |
|---|---|
| `git rev-parse origin/main` sau cùng | `cdb5f8062be98296bc95b2344157e2f4d3b16e9c`, không đổi |
| Tag trên remote | `v3.0.3`, `v3.0.4`, `v3.0.5` (đã có từ trước), em không tạo tag nào |
| Release | em không chạy `release.yml`, không `gh release create`. `win-test-build` không có quyền ghi (`permissions: contents: read`) |
| Đã push gì | chỉ nhánh `test/ban-thu-2` (push với refspec rõ ràng). Repo private. `ci.yml` chỉ chạy khi push main hoặc PR, `auto-tag.yml` chỉ khi push main: cả hai không chạy |
| Run Actions | 2 run, cả hai `workflow_dispatch` trên `test/ban-thu-2`: `47858048694` (hỏng vì tên file `:`, 19 giây) và `47858238155` (thành công, 22 phút 41 giây) |

Nhánh `test/ban-thu-2` đã gỡ upstream cục bộ để lỡ `git push` trần không chạy vào main.

## 3. Test tự động (trên `c0acd17`, output thật ở `logs/`)

Ghi chú: lệnh chạy trên macOS (máy dev), không chạy trên Windows. Bộ test Windows thật duy nhất là Playwright `chromium-win` (giả User-Agent Windows, trên Chromium macOS, mock Tauri).

| Lệnh | Kết quả | Log |
|---|---|---|
| `npm ci` | exit 0 | `npm-ci.log` |
| `npm run check:caps` | exit 0 | `npm-check-caps.log` |
| `npm run test:i18n` | 20/20 pass | `npm-test-i18n.log` |
| `npm run scan:i18n` | exit 0, "Quet 179 tep ... So chuoi cung tim thay: 0" | `npm-scan-i18n.log` |
| `npm run test:unit` | **311/311 pass** | `npm-test-unit.log` |
| `npm run test:api` | 7/7 pass | `npm-test-api.log` |
| `npm run test:release` | 11/11 pass | `npm-test-release.log` |
| `npm run build` | exit 0 ("built in 668ms") | `npm-build.log` |
| `cargo test --workspace --no-fail-fast` | exit 0: 91 nhóm kết quả, **1993 passed, 0 failed, 7 ignored** | `cargo-test.log` |
| Playwright `chromium` (cổng 4321) | exit 0: **856 passed**, 205 skipped, 0 failed (1,8 phút) | `playwright-chromium.log` |
| Playwright `chromium-win` (cổng 4322) | exit 0: **73 passed**, 0 failed (12,7 giây) | `playwright-chromium-win.log` |

Không có test nào hỏng. 7 test `ignored` là các bài kiểm Soniox thật (mặc định không chạy), nên **không có luồng audio Soniox nào** chạy trong lượt này (nên cũng không có luồng nào quá 5 phút). Báo cáo `noi-lease-bao-cao.md` ghi 6 ignored; em đếm 7 (1 + 4 + 1 + 1) khi cộng các dòng `test result`, em không tìm hiểu thêm chênh lệch 1 này.

Playwright ghi đè `test/e2e/screenshots/ghi-dang-ghi.png`; đã hoàn nguyên bằng `git checkout`, không commit. **Chưa chạy** `cargo clippy` (báo cáo `noi-lease-bao-cao.md` ghi sạch trên nhánh gốc).

## 4. Bản dựng Windows

| Mục | Giá trị |
|---|---|
| Cách dựng | GitHub Actions, workflow `win-test-build`, `workflow_dispatch` trên `test/ban-thu-2`, runner `windows-latest`, `cargo tauri build --target x86_64-pc-windows-msvc --bundles nsis --config '{"bundle":{"createUpdaterArtifacts":false}}'` (không ký gói cập nhật, không Authenticode) |
| Run | https://github.com/manhhope/recorder-live-translate-v3/actions/runs/47858238155 (`success`) |
| Commit đã dựng | `477814453ba6b174441eec447c0cc0be6b8fe163` |
| File | `Recorder Live Translate_3.0.5_x64-setup.exe`, 9.831.483 byte (9,38 MiB), NSIS, `installMode: currentUser` (không cần quyền admin), x64 |
| sha256 | `57ca517c912324333e6357bffd43321d1a0bd5b27484ffdb7bfc726138888b6b` (tính lại trên file đã tải bằng `shasum -a 256`, khớp `SHA256.txt`; `shasum -a 256 -c` ra `OK`) |
| Nơi để | `projects/recorder-live-translate/ban-thu/ban-thu-2-windows/` |

### Bằng chứng URL server đã nhúng

- Log Actions in `RLT_ACCOUNT_API_BASE=https://nguyens-mac-mini.tailff11b4.ts.net:8443` ngay trước lệnh build (`logs/github-actions-47858238155.log`, dòng 1495). Biến này được đặt trong khối `env:` của job, nên `option_env!("RLT_ACCOUNT_API_BASE")` (`src-tauri/src/account/mod.rs:63`) lấy được lúc biên dịch.
- Bước kiểm sau build đếm chuỗi trong binary: `so lan thay URL trong target/x86_64-pc-windows-msvc/release/rlt-app.exe: 1` (`logs/url-embedded.txt`); bước này sẽ làm run hỏng nếu bằng 0.
- Bản release không đọc biến này lúc chạy (chỉ bản debug đọc), nên URL cố định theo bản dựng.

### Không ký

Không có chứng chỉ Authenticode và không có khóa ký gói cập nhật trong bản này. Windows SmartScreen sẽ cảnh báo (mục 5). Bản này **không tự cập nhật** (đã tắt `createUpdaterArtifacts`).

## 5. Cách cài bản không ký trên Windows

1. Kiểm file không hỏng: PowerShell `Get-FileHash -Algorithm SHA256 ".\Recorder Live Translate_3.0.5_x64-setup.exe"` phải ra `57ca517c...88b6b` (so với `SHA256.txt`).
2. Chạy file. SmartScreen hiện "Windows protected your PC": bấm **More info**, rồi **Run anyway**.
3. Cài theo người dùng hiện tại (không hỏi quyền admin). NSIS có tiếng Anh và Bồ Đào Nha, không chọn ngôn ngữ ở bước cài.
4. Máy chưa có WebView2 thì bộ cài tự nhúng bootstrapper (cài im lặng).
5. Lần đầu mở app có thể xin quyền micro; cấp quyền rồi mở lại app nếu cần.

## 6. Yêu cầu bắt buộc: Tailscale cùng tailnet

Server tài khoản/lease chạy trên Mac mini, **chỉ vào được qua Tailscale** (`tailscale serve` cổng 8443, mục `tailnet only`, **Funnel tắt**; xem `docs/trien-khai-server-mac-mini.md` mục 5.1). Vì vậy:

1. Cài Tailscale trên máy Windows và đăng nhập **cùng tailnet** với Mac mini (`tailff11b4.ts.net`).
2. Kiểm trước khi mở app: trình duyệt trên Windows mở `https://nguyens-mac-mini.tailff11b4.ts.net:8443/healthz` phải ra `{"ok":true}`. Không ra thì app sẽ báo lỗi mạng khi đăng nhập hoặc xin lease.
3. Đăng nhập Google trong app dùng **email có trong danh sách cho phép** trên Mac mini (`/Users/Shared/rlt-server/etc/allowed-emails.txt` và `internal-allowlist.txt`, hiện 1 đến 2 email). Email ngoài danh sách sẽ bị từ chối (đó là hành vi đúng). Server đang `blocked_v1=true backend=Real internal_mode=true`: chạy khoá Soniox thật cho tài khoản nội bộ trong danh sách. **Mỗi giờ họp tốn tiền Soniox thật**, tài khoản Soniox của chủ được ghi là sắp hết tiền.
4. Muốn thử không cần server: dùng khoá Soniox riêng (BYOK) trong Cài đặt; chế độ này không cần Tailscale hay đăng nhập.

## 7. Checklist test tay cho chủ

Chuẩn bị: Tailscale đã vào tailnet, `healthz` ra `{"ok":true}`, đã cài app. Mỗi lần ghi nên dưới 5 phút để tiết kiệm tiền (trừ mục 3 phải chờ lâu hơn).

Cách ghi kết quả: với mỗi mục, đánh dấu đạt hoặc không đạt, và ghi lại ảnh chụp hoặc dòng log nếu không đạt.

1. **Pause ngắt luồng.** Ghi âm, nói vài câu, bấm **Tạm dừng**: có dòng "Tạm dừng không bị Soniox tính tiền"; câu dở được giữ, không mất. Để tạm dừng 2 đến 3 phút rồi **Tiếp tục**: chữ chạy lại, mốc thời gian liền, người nói không bị trộn nhãn. Với khoá Soniox thật, thời gian tạm dừng không được tính trên trang Usage Soniox. Thử thêm: tạm dừng rồi bấm Dừng (kết thúc gọn, không treo); tạm dừng khi tắt mạng (không có "đang kết nối lại" ngầm).
2. **Đếm ngược 60 giây.** Cài đặt, Cơ bản, Chung, "Tự dừng khi im lặng": đặt **5 phút**. Ghi âm và im lặng. Sau 5 phút hiện hộp thoại "Vẫn đang ghi âm?" với đếm ngược 60 giây, kèm thông báo Windows và tooltip khay. Bấm **Tiếp tục ghi** (hoặc Enter/Esc) thì hết hỏi, đồng hồ đếm lại; nói trong lúc đếm thì hộp thoại tự đóng. Mở cửa sổ phụ đề để thấy dải "Vẫn đang ghi âm? N giây".
3. **Tự dừng im lặng.** Đặt mặc định 10 phút, ghi âm và im lặng. Sau 10 phút hiện hộp thoại; không bấm gì thêm 60 giây thì **tự dừng**, hiện thẻ "Đã tự dừng sau 10 phút im lặng" kèm nút **Ghi lại**. Tổng khoảng 11 phút, luồng Soniox mở suốt (vượt 5 phút, chủ tự cân nhắc chi phí; có thể thử ở chế độ BYOK với mức 5 phút để rẻ hơn). Kiểm thêm: máy ngủ qua hạn thì dừng ngay khi thức; đặt "Tắt" phải qua hộp xác nhận.
4. **Chip hành động nhanh.** Mở Hỏi AI: dưới ô nhập có các chip, nút **Thêm** mở menu. Bấm chip thì gửi câu lệnh có điền ngôn ngữ. Cài đặt, "Dịch và AI", "Thao tác nhanh": thêm, đổi tên, xóa mẫu; đổi "Ngôn ngữ trả lời của AI" giữa "Ngôn ngữ ứng dụng" và "Một ngôn ngữ cố định". Hỏi AI cần Codex/Javis hoặc khoá đã cấu hình; chưa cấu hình thì chip bị khóa (đúng thiết kế).
5. **3 cờ.** Cài đặt, Chung, "Ngôn ngữ giao diện": 3 lựa chọn có cờ (Anh, Việt Nam, Bồ Đào Nha). Chọn từng cờ thì đổi ngay không cần mở lại app; biểu tượng khay đổi theo; màn chào lần đầu cũng có bộ chọn cờ. Không được còn chữ Anh lẫn trong bản `vi`, và `pt-PT` cũng vậy (35 khoá `guard.*` và 35 khoá lease mỗi ngôn ngữ là bản dịch nháp, cần chủ đọc câu chữ). Nếu cờ hiện thành hai chữ cái thay vì hình cờ trên Windows, ghi lại (em chưa kiểm cách vẽ cờ trên Windows).
6. **Đăng nhập Google với server Mac mini.** Vào màn Tài khoản, bấm "Đăng nhập với Google": trình duyệt hệ thống mở, đăng nhập bằng email **có trong** danh sách; quay lại app thấy email và gói. Rồi thử email **không có trong danh sách**: phải bị từ chối, không có lease (kỳ vọng `email_not_allowed`). Nếu Windows hiện hộp thoại tường lửa khi mở cổng loopback, ghi lại và chọn cho phép.
7. **Lease với server Mac mini.** Đã đăng nhập, **không nhập khoá Soniox**, bấm Ghi: phải ghi được mà không bị hỏi khoá Soniox; có banner lease. Ghi 2 đến 3 phút để thấy gia hạn khoá tạm (khoá tạm sống 60 giây theo `noi-lease-bao-cao.md`, app gia hạn giữa chừng). Bấm Dừng thì lease đóng. Thử tắt mạng vài giây khi đang ghi: banner ngoại tuyến hiện, bản ghi tiếp tục, bật lại thì chữ nối tiếp (Q-M2). Thử đồng thời có khoá BYOK trong Cài đặt: không còn banner lease và không cần đăng nhập.

## 8. Chưa kiểm chứng / giới hạn

- **Chưa cài và chạy bản này trên Windows nào.** Mọi kiểm UI trên Windows hiện chỉ là Playwright giả UA và mock Tauri. Những thứ chỉ Windows thật mới kiểm được: WebView2, thông báo Windows, khay, loopback đăng nhập Google, âm thanh hệ thống, DPI 125 phần trăm (lần thử trước từng gặp Hỏi AI "Loading..." mãi trên Windows, xem `status.md`).
- **Chưa thử đăng nhập Google thật** và lease thật từ app, kể cả `noi-lease-bao-cao.md` mục 4 (chỉ thử bằng nhà cung cấp Google giả và một luồng Soniox thật 11 giây ở phía test).
- Mã `feat/noi-lease` **chưa qua reviewer**. Chủ duyệt hoặc nhờ reviewer duyệt trước khi đưa vào main.
- Lease phía app gọi blocking, timeout 20 giây (§19 nói 10), chưa chống chỉnh giờ máy, chưa có hàng đợi bền cho `/end` (xem `noi-lease-bao-cao.md` mục 6).
- Bản dịch nháp `vi` và `pt-PT` chưa có người bản ngữ rà.
- Bản không ký: SmartScreen cảnh báo, không tự cập nhật.
- Server chạy trên Mac mini: nếu máy đó ngủ hoặc tắt, app báo lỗi mạng. Em không kiểm trạng thái server từ Windows.

## 9. Việc còn lại của chủ

- Cài Tailscale và vào cùng tailnet với Mac mini.
- Cài installer không ký (SmartScreen: More info, Run anyway) và chạy checklist mục 7.
- Duyệt hoặc nhờ reviewer duyệt `feat/noi-lease` trước khi vào main.
- Cân nhắc đổi tên 10 file có dấu `:` trên main (mục 1).
