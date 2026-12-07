-- rlt-account-server, migration 0003: che do test noi bo (allowlist email, khoa Soniox tam that cua chu).
-- KHONG co cot nao cho khoa, email day du trong nhat ky hay noi dung hop.

-- Email da xac minh theo ID token Google gan nhat. Mac dinh 0: tai khoan tao truoc migration phai dang nhap lai
-- (dang nhap chi thanh cong khi email_verified = true) thi moi co the vao danh sach noi bo. An toan theo huong chan.
ALTER TABLE account ADD COLUMN email_verified INTEGER NOT NULL DEFAULT 0;

-- Nhan tach chi phi: lease noi bo ghi `internal_transcribe_websocket` (gui Soniox van la `transcribe_websocket`,
-- vi Soniox chi nhan hai gia tri co dinh), lease gia ghi `simulated`.
ALTER TABLE lease ADD COLUMN usage_type TEXT NOT NULL DEFAULT 'simulated';
