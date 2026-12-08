-- 0006 (M11a, AC-AD09.2): moi lan /v1/lease bi tu choi vi he thong day (capacity_full) ghi mot dong.
-- Chi luu thoi diem: khong tai khoan, khong email, khong thiet bi (khong du lieu ca nhan). Dashboard dem 24 gio gan nhat.
CREATE TABLE capacity_event (
  id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
  at INTEGER NOT NULL
);
CREATE INDEX capacity_event_at ON capacity_event (at);
