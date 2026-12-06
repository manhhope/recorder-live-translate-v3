# Pepper từ file: `RLT_ACCOUNT_PEPPER_FILE`

Nhánh `feat/pepper-file`, xếp chồng sau `feat/google-server-exchange` (94e120c). Chưa merge, chưa tag.

## Thay đổi

- `server/src/config.rs`: hàm `resolve_pepper` mới, `Config::from_env` gọi hàm này. `read_secret_file` dùng chung cho secret Google và pepper (chỉ khác tên biến trong thông báo lỗi).
- `server/README.md` (mới): cách chạy server với cả hai file, `RLT_GOOGLE_CLIENT_SECRET_FILE` và `RLT_ACCOUNT_PEPPER_FILE`.

## Quy tắc đã chọn

1. **Đặt cả `RLT_ACCOUNT_PEPPER` và `RLT_ACCOUNT_PEPPER_FILE` (không rỗng): báo lỗi**, server thoát mã 2. Lý do: hai nguồn khác nhau mà đoán ngầm nguồn nào thắng thì dễ chạy nhầm pepper, làm mất hiệu lực toàn bộ token phiên. (Khác bí mật Google, nơi biến thắng file; ở đây chọn lỗi vì pepper đổi là không đảo ngược.)
2. Nội dung file bị cắt khoảng trắng và xuống dòng hai đầu (`\n`, `\r\n`, dấu cách).
3. Pepper phải từ **16 byte** trở lên. Bản release: bắt buộc có pepper từ biến hoặc file. Khi đã chỉ định `_FILE`, file ngắn hơn 16 bị từ chối **ở cả debug**, để cấu hình tường minh không bao giờ lặng lẽ rơi về pepper mặc định. Đường chỉ-biến giữ hành vi cũ (debug bỏ qua nếu ngắn).
4. File thiếu, không đọc được, rỗng/chỉ khoảng trắng, hoặc (unix) quyền rộng hơn 600: lỗi, server không khởi động.
5. Thông báo lỗi chỉ chứa tên biến, không chứa giá trị pepper, cũng không chứa đường dẫn file.

## Test (trong `config::tests`, chỉ dùng file tạm do test tự tạo trong thư mục tạm của hệ điều hành; không đụng `/Volumes/Node/JavisOS/.account-pepper`)

| Trường hợp | Test |
|---|---|
| File hợp lệ | `file_hop_le` |
| File ngắn hơn 16 | `file_ngan_hon_16_bi_tu_choi_va_loi_khong_lo_gia_tri` (kiểm cả debug và release, lỗi không chứa giá trị) |
| File thiếu | `file_thieu_bi_tu_choi_va_loi_khong_lo_duong_dan` |
| File rỗng / chỉ khoảng trắng | `file_rong_hoac_chi_khoang_trang_bi_tu_choi` |
| Xuống dòng cuối | `file_co_xuong_dong_cuoi_duoc_cat` (`\n`, `\r\n`, ` \n\n`) |
| Cả hai biến cùng đặt | `dat_ca_hai_bien_la_loi_va_khong_lo_gia_tri` |
| Thêm | `chi_dat_bien_giu_hanh_vi_cu`, `file_quyen_rong_bi_tu_choi` (unix), `from_env_doc_pepper_tu_file` (đi qua `Config::from_env`) |

## Kết quả

- `cargo test -p rlt-account-server`: tất cả xanh (19 + 18 + 13 + 5 + 19 + 18 test ở các bộ, 0 lỗi), trong đó 9 test mới của `config`.
- `cargo test -p rlt-account-server --release --lib config`: 9/9 qua (hành vi bản release).
- `cargo clippy -p rlt-account-server --all-targets -- -D warnings`: sạch, không cảnh báo.
- Chạy thử bản release với file tạm: file rỗng → `cau hinh sai: RLT_ACCOUNT_PEPPER_FILE: file rong`, exit 2; file thiếu → `khong doc duoc file`, exit 2; đặt cả hai → `khong duoc dat cung luc`, exit 2.

## Đề xuất ngoài phạm vi (không tự sửa)

- `Config` derive `Debug` và có trường `pepper: Vec<u8>`: nếu ai đó `println!("{cfg:?}")` thì pepper sẽ lộ. Hiện `main.rs` không in `Config`; nên bọc pepper bằng `Secret` ở lượt sau.
- `cargo fmt --check` vốn đã lệch ở code cũ của repo (ví dụ dòng `GOOGLE_DESKTOP_CLIENT_ID`), nên không chạy fmt để diff gọn.

## Việc của chủ

- Xem diff nhánh `feat/pepper-file`, merge sau khi `feat/google-server-exchange` được duyệt.
- Khi chạy server thật: trỏ `RLT_ACCOUNT_PEPPER_FILE` tới file pepper thật và kiểm `chmod 600`.
