# N-5 G1 Nhac ghi khi co cuoc hop: bao cao developer

Nhanh: `feat/n5-cuoc-hop`, xep chong tren `feat/n2-bien-ban`, khong squash, khong rebase. Chua merge, chua tag, chua push.
Spec: `projects/recorder-live-translate/docs/spec-n5-phat-hien-cuoc-hop.md`. Pham vi: G1 (Zoom va Teams ban cai, tin hieu = tien trinh trong danh sach cho phep + am thanh dang chay). Khong lam G2 (lich), khong lam AC-N5-06.8, khong co nut "Khong phai cuoc hop", khong co chuoi `meet.cal.*`.

Developer khong tu ket luan "dat". Phan nao can may that hoac chu quyet thi ghi o muc "Con lai cho chu" ben duoi.

## Commit

| Hash | Noi dung |
|---|---|
| `77eb2e4` | Logic thuan trong `rlt-features::meeting` (mac dinh tat, danh sach cho phep, T_hold/T_gap, tran, im lang, tam hoan), 34 test |
| `46ee538` | Nguon tin hieu he dieu hanh trong `rlt-platform::meeting_signal` (macOS CoreAudio + NSWorkspace, Windows phien am thanh theo tien trinh) |
| `2de9d40` | `note_recording` nhan thoi diem: ghi am khong lam im cuoc hop ke tiep |
| `2095bfb` | Quyen thong bao ba trang thai (`notify_permission`) va them `tauri-plugin-notification` |
| `ffd2aec` | Module Tauri `meeting` (bo tham do chi chay khi bat, the cho, khay, 9 lenh, thong bao he thong, ngan Thong bao), ACL, chuoi en/pt-PT |
| `5e39644` | Giao dien: hop thoai phap ly, loi moi mot lan, the "Ghi cuoc hop nay?", muc Cai dat, lenh `api.ts`, test thuan |
| `02e43a3` | NOTICE, du lieu giay phep, bang chung kiem tra |

## Da lam (theo AC)

- **Mac dinh tat (AC-N5-01.1)**: `Prefs::default().enabled == false`; test `off_by_default_and_nothing_is_read_when_disabled` (Rust, khong doc tin hieu nao khi tat) va test logic thuan. Luong tham do chi ton tai khi bat (bo dem the he).
- **Loi moi mot lan (AC-N5-01.2)**: sau lan ghi that bai thanh cong dau tien (`stopped` co `lines > 0`) giao dien goi `meeting_note_recording_success`; Rust danh dau `invite = pending`, the hien mot lan, "Bay gio khong" ghi `done` va khong bao gio hien lai. Test `prefs_survive_three_restarts_and_the_invite_is_shown_once`. Khong nam trong luong chay lan dau.
- **Chi nhac, khong tu ghi (AC-N5-04.1)**: 3 lop. (1) Rust: test chay 100 lan phat hien chi ra 100 nhac va quet nguon `meeting/mod.rs` (phan san xuat) cam `session_start`, `start_session`, `svc.start`, `.start(`, `recStartReq`, `SessionService::start`. (2) Giao dien: `meeting.test.ts` quet nguon, `recStartReq++` chi xuat hien dung mot lan, ben trong `cardStart` (chay khi bam nut), khong nam trong cac trinh nghe su kien. (3) `on_tray_start` chi hien cua so va phat su kien, khong bat dau ghi.
- **Danh sach cho phep, T_hold 20 s, T_gap 120 s, tran 1/cuoc, 3/gio, 8/ngay, cach nhau 10 phut, Hoan 60 phut, Bo qua 5 phut khong tinh K_ignore, K_ignore 3 thi im lang, lui 5 phut khi loi, quet moi 2 s**: logic thuan + test (xem bang test).
- **Khong lay mau khi dang ghi hoac tam dung (AC-N5-02.5)**: `need_sample(now, busy)` tra khong doc khi phien khac `idle`; test `no_read_while_busy`.
- **Ban ghi giua cuoc hop khong nhac lai, cuoc hop sau van nhac**: test `recording_mid_meeting_is_not_reminded_again_but_a_later_meeting_is`; bat dau ghi moi xoa the cho.
- **Thong bao he thong (AC-N5-03)**: tieu de + mot dong than (`meet.notif.*`), khong ten tieu de cuoc hop, khong chuoi phap ly, cap thuong. Chi gui khi `alert.system` va `can_notify()`.
- **Kenh du phong (AC-N5-07.4)**: the cho trong app, tooltip khay (`meet.tray.tip`), muc menu khay chen o vi tri 0 (`meet.tray.start`), su kien `meeting://open-card`. Windows khong co callback bam toast, nen khi cua so lay tieu diem giao dien keo `meeting_get`.
- **Quyen (AC-N5-07)**: the "Thong bao" ba trang thai Chua hoi / Da tu choi / Da cho phep, them trang thai `elevated` (Windows chay quan tri). Chua hoi: nut "Cho phep thong bao" (xin quyen chi khi nguoi dung bat cong tac hoac bam nut, khong xin luc cai). Da tu choi: nut mo dung ngan Thong bao cua he thong (`open_system_settings` ngan `notifications`). Khong xin Ghi man hinh, Tro nang, Lich, Danh ba.
- **Quyen rieng tu (AC-N5-08)**: khong goi mang, khong telemetry, khong ghi ten tien trinh (chi dau vet `signal_error`/`notify_failed`). `meeting_prefs.json` chi gom: bat/tat, ghi nhan phap ly, loi moi, danh sach app tat, bo dem gan day (test `minimal_prefs_keys`, `view_has_no_titles_or_process_names`). Tat cong tac xoa trang thai bo nho nhung giu danh sach app bi tat. Nut "Xoa du lieu nhac" xoa het.
- **Phap ly (AC-N5-09)**: hop thoai chan khi bat lan dau (`meet.legal.*`); Rust tu choi bat neu thieu `legal_ack` (`legal_required`, test `first_enable_requires_legal_ack`); the luon co dong `meet.card.legal` ngay tren nut Bat dau ghi; thong bao he thong khong mang cau phap ly.
- **The (AC-N5-04)**: ba nut Bat dau ghi / De sau / Khong nhac cho {app}; dong "ghi tu bay gio" (`meet.card.late`); goi y nguon khi chi co micro; Esc hoac dong = bo qua 5 phut khong tinh K_ignore. "Bat dau ghi" dung luong ghi san co (`app.screen="rec"; recStartReq++`) voi ngon ngu va nguon dang chon.
- **Cai dat**: muc "Nhac cuoc hop" trong tab Chung: cong tac, ba dong giai thich + dong gioi han, trang thai Dang theo doi/Tat, gio tam hoan, bat/tat tung app, thong bao im lang + nut bat lai, the quyen thong bao, nut xoa du lieu.
- **Chuoi**: 43 khoa `meet.*` o en va pt-PT (gom ca 3 dong giai thich `meet.set.hint1-3`), khop khoa va tham so (`test:i18n`), 5 khoa dung tu Rust nam trong danh sach KEYS cua bang chuoi Rust.
- **Quyen Tauri (ACL)**: 9 lenh `meeting_*` trong `build.rs`, `capabilities/main.json` (`allow-meeting-*`), `check:caps` quet `api.ts` va xac nhan khop.

## Test da viet

| Lop | Tep | So test |
|---|---|---|
| Logic thuan | `crates/rlt-features/src/meeting.rs` | 35 |
| Tin hieu HDH | `crates/rlt-platform/src/meeting_signal.rs` | 1 (chay duoc tren macOS); phan Windows chi kiem kieu, xem muc "Gioi han" |
| Quyen thong bao | `crates/rlt-platform/src/notify_permission.rs` | 2 |
| Module Tauri | `src-tauri/src/meeting/tests.rs` | 17 |
| Giao dien | `src/lib/meeting.test.ts` | 10 |

Nhung test nen tang dac biet theo yeu cau: mac dinh tat; loi moi mot lan sau lan ghi thanh cong dau tien; 100 lan phat hien khong bat dau mot lan ghi nao; tran 3 thong bao he thong qua 10 cuoc hop; tien trinh ngoai danh sach cho phep bi bo qua; tan sach khi tat; prefs hong thi ve tat.

## Kiem chung (lenh that, trong worktree, tai HEAD 02e43a3 + bao cao)

Ket qua tho nam o `docs/n5-kiem-chung/` (moi tep co dong `exit=`):

```
cargo test --workspace                     tong 1590 passed, 0 failed (cargo-test.txt)
cargo clippy --workspace --all-targets     0 canh bao, exit=0 (clippy.txt)
npm run test:unit                          tests 247, pass 247, fail 0 (test:unit.txt; meeting.test.ts 10 test)
npm run test:i18n                          tests 7, pass 7, fail 0
npm run test:api                           tests 12, pass 12, fail 0
npm run check:caps                         exit=0
npm run scan:i18n                          149 tep, 0 chuoi cung, exit=0
npm run build                              vite build exit=0
```

Luu y: worktree moi khong co `node_modules`, da chay `npm ci` truoc khi kiem (lan chay dau that bai vi thieu goi, khong phai loi code; tep ket qua hien tai la lan chay sau `npm ci`).

## NOTICE

Co can cap nhat: da them `tauri-plugin-notification` 2.8.1 va cac phu thuoc moi: `notify-rust` 4.19.0, `tauri-winrt-notification` 0.8.1 (Windows), `mac-notification-sys` 0.6.15 (macOS). Tat ca Apache-2.0 OR MIT. Da sinh lai `third-party/cargo-license-*.tsv`, `third-party/cargo-about-licenses.txt` va `NOTICE` (412 -> 416 crate, npm khong doi). Chi co 4 dong them theo diff, khong troi nao khac (`notice.txt`). `windows` 0.62.2 (them dong khai bao o `rlt-platform`) da co san trong Cargo.lock do `wasapi`, khong them thanh phan moi. `Cargo.lock` con them `zbus` 6.6.0, `zbus_macros`, `zbus_utils`, `zruntime` (phu thuoc Linux cua `notify-rust`): khong nam trong danh sach giay phep Windows hay macOS nen khong vao NOTICE; ban Linux khong phat hanh.

## Lech so voi spec / ghi chu

- **US-N5-10 (cong tac "Thong bao ghi am") CHUA lam.** Day la phan tach duoc khoi N-5 theo spec va khong nam trong yeu cau cua lan giao. Hang vo hieu hoa van con o Cai dat Chung (`set.gen.notify*`); chuoi `meet.rec.started`/`meet.rec.stopped` da co san nhung chua duoc dung. AC-N5-10.3 vi vay chua dat.
- **Bam vao thong bao he thong tren desktop**: plugin khong co callback bam tren Windows. Thiet ke thay bang the cho, tooltip, muc menu khay va keo trang thai khi lay tieu diem. Neu chu muon bam thong bao la mo the ngay (AC-N5-03.2), can cach khac (xem cau hoi mo).
- **Bieu tuong khay khong doi mau**, chi doi tooltip va them muc menu.
- `Cargo.lock`: `zcheapstr` tu 1.2.0 len 1.4.0 do cap nhat phu thuoc thong bao keo theo.
- Chua kiem duoc ban Windows cua toan crate tren macOS: build sqlite C khong chay duoc o day. Cac module Windows (`meeting_signal`, `notify_permission`) da kiem kieu rieng le trong thu muc tam, khong phai lan bien dich toan crate.

## Cau hoi mo / chua xac minh

1. **X1** Ten tien trinh Zoom va Teams that tren Windows va macOS (Teams moi co the phat am thanh o tien trinh con webview). Danh sach hien tai la gia dinh, can doi chieu may that.
2. **X2** Am thanh theo tien trinh tren macOS (CoreAudio) co hoat dong nhu mong doi voi Zoom/Teams that, va chi phi CPU AC-N5-02.3.
3. **X6** Che do Focus/Khong lam phien: app khong doc hay vuot (AC-N5-06.7), chua thu tren may that.
4. Thong bao macOS: chua xac minh trang thai `UNUserNotificationCenter` co khop voi viec plugin that su hien thong bao hay khong (hai co che co the lech).
5. URL ngan Thong bao cua macOS `x-apple.systempreferences:com.apple.Notifications-Settings.extension` chua kiem tren may that.
6. Bam thong bao tren desktop (xem muc tren).
7. **X10** Cau chu phap ly `meet.legal.*` va `meet.card.legal` can nguoi co chuyen mon duyet.
8. pt-PT (chau Au) can nguoi ban ngu doc lai, nhat la 43 khoa `meet.*`.

## Con lai cho chu (developer khong lam duoc)

- Duyet diff (7 commit tren `feat/n2-bien-ban`).
- Chay that tren Windows va macOS voi Zoom va Teams that: bang kich ban AC-N5-05.1 (moi dong 5 lan/HDH), do do tre AC-N5-02.2 (>= 9/10 trong 30 s), CPU/bo nho AC-N5-02.3, thu trang thai quyen thong bao ba trang thai, thu app chay quan tri tren Windows, thu bam thong bao khi app an trong khay (AC-N5-03.4), 7 ngay dung that cho ty le bao sai AC-N5-05.3.
- Chup man hinh en va pt-PT cua the, hop thoai phap ly, muc Cai dat (khong lam duoc trong moi truong khong co giao dien).
- Quyet dinh merge, tag va push: khong lam o day.

## Vong sua sau review NO-GO (vong 1/3): R-1, R-2, R-3

Nguon: `docs/review-n7-n2-n5-doi-ten.md` muc 3 va 4. Nhanh nay nhan bang merge `feat/n2-bien-ban` (commit `cb4f726`, da co mock N-7 va N-2), roi them phan cua N-5.

### R-1 Lop gia `test/e2e/tauri-mock.ts`

Them mock co trang thai (`state.meeting`, ban chup `MeetingView`) cho 9 lenh N-5: `meeting_get`, `meeting_set_enabled`, `meeting_dismiss_invite`, `meeting_note_recording_success`, `meeting_set_app_muted`, `meeting_respond`, `meeting_clear_data`, `meeting_reset_silent`, `meeting_request_permission`. Mac dinh bo tham do TAT, chua xac nhan phap ly, khong app nao dang cho (khop `EMPTY_VIEW`). `meeting_set_enabled(true, false)` tra loi `legal_required` giong Rust cho den khi da xac nhan; khong lenh nao tu bat dau ghi. Them seed `meeting` de test dat san trang thai.

Doi chieu danh sach lenh `generate_handler![...]` o dau nhanh voi mock: ngoai 23 lenh cu da liet ke o `docs/n7-bao-cao.md` (khong thuoc chuoi nhanh nay), khong con lenh nao chua mock.

### R-2 Test do

Khong con test do nao o nhanh nay. Cac test cua man chinh khong doi vi giao dien nhac cuoc hop chi hien khi bat tham do. Khong co test e2e rieng cho the nhac cuoc hop trong vong nay (khong thuoc yeu cau sua; de xuat rieng: them e2e cho the "Ghi cuoc hop nay?" va hop thoai phap ly).

### R-3 Ket qua that tai dau nhanh sau sua

| Lenh | Ket qua |
|---|---|
| `RLT_E2E_PORT=4413 npx playwright test` (chromium + chromium-win, toan bo) | **686 qua, 0 do, 204 bo qua** (2 dong danh dau ✘ cua `known-bugs.spec.ts` la test.fail() chu y, tinh la qua) |
| `npm run test:unit` | 247 qua, 0 do |
| `npm run test:i18n` | 12 qua, 0 do |
| `npm run scan:i18n` | 0 chuoi cung |

Vong nay khong doi ma Rust cua N-5, nen chua chay lai bo test Rust cua N-5 o dau nhanh nay.
