-- Rollback 0004: xuong user_version 3, ve DUNG schema sau 0003_internal_test.sql (test so sanh sqlite_master). Khong co BEGIN/COMMIT/PRAGMA: runner xuong boc giao dich va dat user_version = 3.
-- XUAT TRUOC KHI CHAY (DROP TABLE bo qua trigger chong sua/xoa, cac du lieu nay se MAT): admin_audit_log (.mode csv), revenue_entry (so thu tay),
-- revenue_config, account_tombstone, metric_daily, usage_daily_account. Cot usage_adjustment.account_id bi bo (can SQLite >= 3.35).
-- Thu tu: muc gop tu 0003 truoc, roi den muc 0002; trigger/view truoc bang.
DROP TRIGGER IF EXISTS usage_adjustment_manual_needs_account;
DROP TRIGGER IF EXISTS quota_override_expiry_upd;
DROP TRIGGER IF EXISTS quota_override_expiry_ins;
DROP TRIGGER IF EXISTS account_leave_tombstone;
DROP TRIGGER IF EXISTS account_erase_children;
DROP VIEW IF EXISTS v_account_directory;
DROP VIEW IF EXISTS v_revenue_manual_day;
DROP VIEW IF EXISTS v_revenue_entry;
DROP TABLE IF EXISTS account_tombstone;
DROP TABLE IF EXISTS revenue_entry;
DROP TABLE IF EXISTS revenue_config;
DROP TABLE IF EXISTS usage_daily_account;
DROP TABLE IF EXISTS metric_daily;
DROP VIEW IF EXISTS v_lease_eff;
DROP INDEX IF EXISTS lease_started;
DROP INDEX IF EXISTS lease_account_started;
DROP INDEX IF EXISTS account_created;
DROP INDEX IF EXISTS usage_adjustment_account;
DROP INDEX IF EXISTS usage_adjustment_day;
ALTER TABLE usage_adjustment DROP COLUMN account_id;
-- ---- phan 0002 ----
DROP TRIGGER IF EXISTS audit_action_known;
DROP TABLE IF EXISTS audit_action_code;
DROP TRIGGER IF EXISTS app_allowlist_not_empty;
DROP TABLE IF EXISTS app_allowlist;
DROP TABLE IF EXISTS feature_flag;
DROP TABLE IF EXISTS device_app_version;
DROP TABLE IF EXISTS app_version_policy;
DROP TRIGGER IF EXISTS login_failure_cap;
DROP TABLE IF EXISTS admin_login_failure;
DROP TABLE IF EXISTS secret_rotation_note;
DROP TABLE IF EXISTS service_state;
DROP TABLE IF EXISTS spend_cap;
DROP TABLE IF EXISTS quota_adjustment_note;
DROP TRIGGER IF EXISTS quota_override_admin_cap_upd;
DROP TRIGGER IF EXISTS quota_override_admin_cap_ins;
DROP TABLE IF EXISTS quota_override;
DROP TABLE IF EXISTS quota_default;
DROP TABLE IF EXISTS alert_delivery;
DROP TABLE IF EXISTS alert_event;
DROP TABLE IF EXISTS alert_config;
DROP TABLE IF EXISTS alert_recipient;
DROP TRIGGER IF EXISTS alert_rule_snooze_max;
DROP TABLE IF EXISTS alert_rule;
DROP TRIGGER IF EXISTS audit_no_delete;
DROP TRIGGER IF EXISTS audit_no_update;
DROP TABLE IF EXISTS admin_audit_log;
DROP TABLE IF EXISTS admin_login_throttle;
DROP TABLE IF EXISTS admin_session;
DROP TABLE IF EXISTS admin_user;
