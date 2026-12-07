-- Rollback 0005: xuong user_version 4, ve DUNG schema sau 0004 (test so sanh sqlite_master). Khong co BEGIN/COMMIT/PRAGMA.
-- XUAT TRUOC KHI CHAY neu can giu lich su: alert_outbox (cac dong pending se mat), admin_service_token (token se phai tao lai).
DROP TABLE IF EXISTS alert_state;
DROP INDEX IF EXISTS alert_outbox_event;
DROP INDEX IF EXISTS alert_outbox_recent;
DROP INDEX IF EXISTS alert_outbox_pending;
DROP TABLE IF EXISTS alert_outbox;
DROP TABLE IF EXISTS admin_service_token;
