-- Rollback 0006: xuong user_version 5, ve DUNG schema sau 0005. Khong co BEGIN/COMMIT/PRAGMA.
-- XUAT TRUOC KHI CHAY neu can giu so lan capacity_full (cac dong se mat).
DROP INDEX IF EXISTS capacity_event_at;
DROP TABLE IF EXISTS capacity_event;
