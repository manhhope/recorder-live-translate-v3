-- rlt-account-server, migration 0004 (db-designer 0002+0003 da gop): dashboard quan tri, ADR-27 muc 25 (ACCEPTED), db-ad-v3.
-- 0002 (db-ad-v1) + 0003 (phan tich, doanh thu uoc tinh, so thu tay) duoc gop thanh MOT migration (ADR-27 25.5).
-- admin_audit_log duoc dung thang o dang cuoi: KHONG CHECK danh sach ma; ma hop le nam o bang audit_action_code (34 ma, ADR-27 25.6) + trigger audit_action_known.
-- Them cot version (khoa lac quan, ADR-27 25.7 A) cho spend_cap, quota_default, alert_rule, alert_recipient, alert_config, app_version_policy (revenue_config da co).
-- Cung quy uoc 0001: id TEXT, thoi gian INTEGER giay epoch UTC, tien la INTEGER micro-USD (1 USD = 1000000), khong dung kieu rieng SQLite.
-- Runner (db.rs) da boc BEGIN/COMMIT va dat PRAGMA user_version = 4: file nay KHONG chua BEGIN, COMMIT, PRAGMA. Can SQLite >= 3.35 (ALTER TABLE DROP COLUMN o file .down.sql).
-- KHONG co cot nao luu secret, khoa, pepper, token ro, id_token, google_sub, khoa Soniox. Chi luu BAM hoac TEN THAM CHIEU.
-- Dieu kien gop (ADR-27 25.5), da kiem bang sqlite3 -readonly tren DB that: user_version = 3 (khong phai 1 nhu ke hoach ghi) va khong co bang admin_user. Nen day la buoc thu 4 tren main.

-- ===== 1. Quan tri vien va vai (A-AD4: file tren may chu la nguon su that, bang nay la ban sao dong bo luc khoi dong/nap lai <= 60 giay) =====
CREATE TABLE admin_user (
  id         TEXT    NOT NULL PRIMARY KEY,
  email      TEXT    NOT NULL UNIQUE,                       -- da chuan hoa (thuong, quy tac Gmail nhu ma hien co)
  role       TEXT    NOT NULL CHECK (role IN ('owner','admin','viewer')),
  active     INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0,1)),   -- 0 = het trong file danh sach, giu dong de audit con tham chieu
  created_at INTEGER NOT NULL,
  synced_at  INTEGER NOT NULL
);
-- Dung mot owner dang hoat dong (chu la 1 nguoi, spec muc 2).
CREATE UNIQUE INDEX admin_user_one_owner ON admin_user (role) WHERE role = 'owner' AND active = 1;

-- ===== 2. Phien quan tri (SEC-07: 30 phut khong hoat dong, 8 gio tuyet doi) =====
CREATE TABLE admin_session (
  id                  TEXT    NOT NULL PRIMARY KEY,
  admin_id            TEXT    NOT NULL REFERENCES admin_user(id),
  token_hash          TEXT    NOT NULL UNIQUE,              -- HMAC-SHA256(pepper, token); khong luu token (nhu session cua app)
  csrf_hash           TEXT    NOT NULL,                     -- ban bam cua ma chong CSRF (SEC-09)
  created_at          INTEGER NOT NULL,
  last_seen_at        INTEGER NOT NULL,
  idle_expires_at     INTEGER NOT NULL,                     -- last_seen_at + 1800, cuon
  absolute_expires_at INTEGER NOT NULL,                     -- created_at + 28800
  revoked_at          INTEGER,
  revoke_reason       TEXT    CHECK (revoke_reason IS NULL OR revoke_reason IN ('logout','idle','absolute','role_changed','admin_removed','revoke_all')),
  CHECK (absolute_expires_at <= created_at + 28800),
  CHECK (idle_expires_at <= absolute_expires_at)
);
CREATE INDEX admin_session_admin ON admin_session (admin_id, revoked_at);
CREATE INDEX admin_session_expiry ON admin_session (absolute_expires_at);

-- Gioi han thu dang nhap quan tri (SEC-10): 5 lan that bai / email / 10 phut, khoa 10 phut. Khong dua vao IP (IP la 127.0.0.1).
-- Khac bang admin_login_failure: bang nay la bo gioi han BAT BUOC dung de chan; bang kia chi la log "tot nhat co the".
CREATE TABLE admin_login_throttle (
  email_key    TEXT    NOT NULL PRIMARY KEY,               -- email da chuan hoa, hoac '' khi chua biet
  window_start INTEGER NOT NULL,
  fail_count   INTEGER NOT NULL CHECK (fail_count >= 0),
  locked_until INTEGER
);

-- ===== 3. Nhat ky kiem toan: CHI THEM, ghi cung giao dich voi thao tac (SEC-06, AC-AD03.1) =====
-- Danh sach ma hanh dong (34) o bang tra audit_action_code (chi them). Them ma moi = INSERT mot dong, KHONG dung lai bang.
-- Muc bao ve o DB van nghiem nhu CHECK: trigger audit_action_known tu choi ma khong co trong bang tra; CHECK dinh dang GLOB.
CREATE TABLE audit_action_code (
  code        TEXT    NOT NULL PRIMARY KEY CHECK (code GLOB '[a-z]*.[a-z_]*' AND length(code) <= 40),
  introduced  TEXT    NOT NULL,                    -- migration dua ma vao ('0002' cho ca 34 ma sau khi gop)
  description TEXT
);
INSERT INTO audit_action_code (code, introduced) VALUES
 ('admin.login','0002'),('admin.logout','0002'),('account.view_detail','0002'),('account.lock','0002'),('account.unlock','0002'),
 ('session.revoke_device','0002'),('session.revoke_account','0002'),('session.revoke_all','0002'),('lease.terminate','0002'),
 ('service.pause','0002'),('service.resume','0002'),('budget.update','0002'),('pricing.update','0002'),('allowlist.add','0002'),('allowlist.remove','0002'),
 ('blocked_v1.enable','0002'),('blocked_v1.disable','0002'),('quota.default_update','0002'),('quota.override_set','0002'),('quota.override_clear','0002'),('quota.adjust','0002'),
 ('alert.rule_update','0002'),('alert.channel_update','0002'),('alert.recipient_update','0002'),('alert.snooze','0002'),('alert.test_send','0002'),
 ('app_version.update','0002'),('feature.set','0002'),('secret.rotation_noted','0002'),('balance.note','0002'),('audit.export','0002'),
 ('revenue.scenario_update','0002'),('revenue.entry_add','0002'),('revenue.entry_void','0002');
CREATE TRIGGER audit_action_code_no_update BEFORE UPDATE ON audit_action_code BEGIN SELECT RAISE(ABORT, 'audit_action_code: chi them'); END;
CREATE TRIGGER audit_action_code_no_delete BEFORE DELETE ON audit_action_code BEGIN SELECT RAISE(ABORT, 'audit_action_code: chi them'); END;

CREATE TABLE admin_audit_log (
  id           INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT, -- tang don dieu, khong tai su dung so
  ts           INTEGER NOT NULL,                           -- UTC giay
  actor_email  TEXT    NOT NULL,                           -- sao chep tai thoi diem ghi, khong FK: nguoi bi go khoi danh sach van doc duoc
  actor_role   TEXT    NOT NULL CHECK (actor_role IN ('owner','admin','viewer','system','cli')),   -- system = tu dong (cong tac tran chi); cli = duong khan cap tren may
  action       TEXT    NOT NULL CHECK (action GLOB '[a-z]*.[a-z_]*' AND length(action) <= 40),   -- danh sach ma o audit_action_code
  target_type  TEXT    CHECK (target_type IS NULL OR (target_type GLOB '[a-z]*' AND length(target_type) <= 30)),   -- app giu enum 11 gia tri (gom revenue_entry)
  target_id    TEXT,                                       -- ma mo tai khoan (opaque_ref), ma lease, ten khoa cau hinh, hoac chinh email allowlist (ngoai le SEC-12)
  before_json  TEXT    CHECK (before_json IS NULL OR length(before_json) <= 4096),
  after_json   TEXT    CHECK (after_json  IS NULL OR length(after_json)  <= 4096),
  reason       TEXT,                                       -- bat buoc o app theo ma tran; DB khong ep vi co hanh dong khong can ly do
  result       TEXT    NOT NULL CHECK (result IN ('ok','denied','error','noop')),
  request_id   TEXT,
  detail_json  TEXT    CHECK (detail_json IS NULL OR length(detail_json) <= 4096)   -- vd muc M1/M2/M3, nguon budget_day, 2 tuy chon khoa tai khoan, danh sach lease bi ngat
);
CREATE INDEX audit_ts      ON admin_audit_log (ts DESC);
CREATE INDEX audit_actor   ON admin_audit_log (actor_email, ts DESC);
CREATE INDEX audit_action  ON admin_audit_log (action, ts DESC);
CREATE INDEX audit_target  ON admin_audit_log (target_type, target_id, ts DESC);
CREATE INDEX audit_result  ON admin_audit_log (result, ts DESC);

-- Chan sua. Chan xoa, tru khi dong da qua 12 thang (AC-AD03.6: giu toi thieu 12 thang; 366 ngay de thua mot ngay).
CREATE TRIGGER audit_no_update BEFORE UPDATE ON admin_audit_log
BEGIN SELECT RAISE(ABORT, 'admin_audit_log: chi them, khong sua'); END;
CREATE TRIGGER audit_no_delete BEFORE DELETE ON admin_audit_log
WHEN OLD.ts > CAST(strftime('%s','now') AS INTEGER) - 366*86400
BEGIN SELECT RAISE(ABORT, 'admin_audit_log: khong xoa dong duoi 12 thang'); END;
CREATE TRIGGER audit_action_known BEFORE INSERT ON admin_audit_log
WHEN NOT EXISTS (SELECT 1 FROM audit_action_code WHERE code = NEW.action)
BEGIN SELECT RAISE(ABORT, 'admin_audit_log: ma hanh dong khong co trong audit_action_code'); END;

-- ===== 4. Luat canh bao, nguoi nhan, cau hinh chung (US-AD15) =====
CREATE TABLE alert_rule (
  rule_code        TEXT    NOT NULL PRIMARY KEY,           -- R-01 .. R-23 (muc 10.2)
  title            TEXT    NOT NULL,
  level            TEXT    NOT NULL CHECK (level IN ('T','C','K')),   -- Thong tin / Canh bao / Khan
  enabled          INTEGER NOT NULL CHECK (enabled IN (0,1)),
  params_json      TEXT    NOT NULL,                       -- nguong, cua so, mau toi thieu; app kiem schema, sai thi dung gia tri mac dinh o ma
  cooldown_seconds INTEGER CHECK (cooldown_seconds IS NULL OR cooldown_seconds >= 0),   -- NULL = lay tu alert_config theo muc
  snoozed_until    INTEGER,
  version  INTEGER NOT NULL DEFAULT 0 CHECK (version >= 0),   -- khoa lac quan: UPDATE ... WHERE version = :expected, 0 dong = version_conflict (ADR-27 25.7 A)
  snoozed_by       TEXT    REFERENCES admin_user(id),
  updated_at       INTEGER NOT NULL,
  updated_by       TEXT    REFERENCES admin_user(id),
  CHECK (rule_code <> 'R-19' OR enabled = 1),              -- R-19 khong tat han duoc (muc 10.2)
  CHECK (rule_code <> 'R-19' OR snoozed_until IS NULL)
);
-- Snooze toi da 24 gio (AC-AD15.8): kiem o app; DB chan gia tri xa hon 24h so voi updated_at.
CREATE TRIGGER alert_rule_snooze_max BEFORE UPDATE OF snoozed_until ON alert_rule
WHEN NEW.snoozed_until IS NOT NULL AND NEW.snoozed_until > CAST(strftime('%s','now') AS INTEGER) + 86400
BEGIN SELECT RAISE(ABORT, 'alert_rule: snooze toi da 24 gio'); END;

CREATE TABLE alert_recipient (
  id               TEXT    NOT NULL PRIMARY KEY,
  display_name     TEXT    NOT NULL,
  channel          TEXT    NOT NULL CHECK (channel IN ('zalo','email')),
  address          TEXT    NOT NULL,                       -- email, hoac ma cuoc tro chuyen Zalo (khong phai secret)
  zalo_thread_type INTEGER CHECK (zalo_thread_type IS NULL OR zalo_thread_type IN (0,1)),  -- 0 nguoi, 1 nhom
  min_level        TEXT    NOT NULL DEFAULT 'C' CHECK (min_level IN ('T','C','K')),
  fallback_channel TEXT    CHECK (fallback_channel IS NULL OR fallback_channel IN ('zalo','email')),
  fallback_address TEXT,
  active           INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0,1)),
  version  INTEGER NOT NULL DEFAULT 0 CHECK (version >= 0),   -- khoa lac quan: UPDATE ... WHERE version = :expected, 0 dong = version_conflict (ADR-27 25.7 A)
  created_at       INTEGER NOT NULL,
  updated_at       INTEGER NOT NULL,
  CHECK (channel <> 'zalo' OR zalo_thread_type IS NOT NULL),
  CHECK ((fallback_channel IS NULL) = (fallback_address IS NULL))
);
CREATE INDEX alert_recipient_active ON alert_recipient (active, min_level);

-- Mot dong duy nhat. Chi luu TEN tham chieu toi thong tin xac thuc kenh gui (file/bien moi truong tren may chu), khong luu gia tri.
CREATE TABLE alert_config (
  id                       INTEGER NOT NULL PRIMARY KEY CHECK (id = 1),
  cooldown_warn_seconds    INTEGER NOT NULL DEFAULT 3600 CHECK (cooldown_warn_seconds >= 0),
  cooldown_urgent_seconds  INTEGER NOT NULL DEFAULT 900  CHECK (cooldown_urgent_seconds >= 0),
  urgent_max_per_incident  INTEGER NOT NULL DEFAULT 4    CHECK (urgent_max_per_incident >= 1),
  channel_cap_per_hour     INTEGER NOT NULL DEFAULT 20   CHECK (channel_cap_per_hour >= 1),
  digest_hour_local        INTEGER NOT NULL DEFAULT 8    CHECK (digest_hour_local BETWEEN 0 AND 23),
  digest_tz                TEXT    NOT NULL DEFAULT 'UTC',
  quiet_enabled            INTEGER NOT NULL DEFAULT 0    CHECK (quiet_enabled IN (0,1)),
  quiet_start_hour         INTEGER CHECK (quiet_start_hour IS NULL OR quiet_start_hour BETWEEN 0 AND 23),
  quiet_end_hour           INTEGER CHECK (quiet_end_hour   IS NULL OR quiet_end_hour   BETWEEN 0 AND 23),
  zalo_credential_ref      TEXT,                           -- ten tham chieu (vd 'env:JAVIS_ZALO'), KHONG phai token
  version  INTEGER NOT NULL DEFAULT 0 CHECK (version >= 0),   -- khoa lac quan: UPDATE ... WHERE version = :expected, 0 dong = version_conflict (ADR-27 25.7 A)
  email_credential_ref     TEXT,                           -- ten tham chieu toi thong tin gui thu, KHONG phai mat khau
  updated_at               INTEGER NOT NULL,
  updated_by               TEXT    REFERENCES admin_user(id),
  CHECK (quiet_enabled = 0 OR (quiet_start_hour IS NOT NULL AND quiet_end_hour IS NOT NULL)),
  CHECK (zalo_credential_ref  IS NULL OR zalo_credential_ref  NOT LIKE '%:%:%'),   -- chan ke de dan nham "loai:gia tri:..." 
  CHECK (email_credential_ref IS NULL OR email_credential_ref NOT LIKE '%@%')      -- chan dan nham chuoi dang user:pass@host
);

-- ===== 5. Lich su canh bao va chong spam =====
-- Mot "su co" = mot dong open cho moi (luat, doi tuong); het dieu kien thi resolved. Index duy nhat tung phan chan mo trung.
CREATE TABLE alert_event (
  id               TEXT    NOT NULL PRIMARY KEY,
  rule_code        TEXT    NOT NULL REFERENCES alert_rule(rule_code),
  subject_key      TEXT    NOT NULL DEFAULT 'system',      -- opaque_ref tai khoan, ma lease hoac 'system'; khong email
  level            TEXT    NOT NULL CHECK (level IN ('T','C','K')),
  state            TEXT    NOT NULL CHECK (state IN ('open','resolved')),
  opened_at        INTEGER NOT NULL,
  resolved_at      INTEGER,
  last_sent_at     INTEGER,
  sent_count       INTEGER NOT NULL DEFAULT 0 CHECK (sent_count >= 0),
  suppressed_count INTEGER NOT NULL DEFAULT 0 CHECK (suppressed_count >= 0),
  context_json     TEXT    CHECK (context_json IS NULL OR length(context_json) <= 2048),  -- so lieu tom tat, khong secret, khong email day du
  CHECK ((state = 'resolved') = (resolved_at IS NOT NULL))
);
CREATE UNIQUE INDEX alert_event_one_open ON alert_event (rule_code, subject_key) WHERE state = 'open';
CREATE INDEX alert_event_time  ON alert_event (opened_at DESC);
CREATE INDEX alert_event_state ON alert_event (state, level);

CREATE TABLE alert_delivery (
  id              INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
  event_id        TEXT    REFERENCES alert_event(id),      -- NULL cho tin thu, tom tat ngay, tin "bi gop"
  recipient_id    TEXT    REFERENCES alert_recipient(id),
  kind            TEXT    NOT NULL CHECK (kind IN ('alert','resolved','daily_digest','burst_summary','test','always_on')),
  channel         TEXT    NOT NULL CHECK (channel IN ('zalo','email','banner')),
  status          TEXT    NOT NULL CHECK (status IN ('sent','failed','suppressed')),
  suppress_reason TEXT    CHECK (suppress_reason IS NULL OR suppress_reason IN ('cooldown','channel_cap','quiet_hours','snooze','urgent_max','below_min_level','no_recipient')),
  attempt         INTEGER NOT NULL DEFAULT 1 CHECK (attempt BETWEEN 1 AND 3),      -- toi da 3 lan (AC-AD15.6)
  error_code      TEXT,                                    -- ma ngan, khong chua noi dung loi tho tu kenh
  created_at      INTEGER NOT NULL,
  CHECK ((status = 'suppressed') = (suppress_reason IS NOT NULL))
);
CREATE INDEX alert_delivery_cap    ON alert_delivery (channel, created_at) WHERE status = 'sent';   -- dem tran 20 tin / gio
CREATE INDEX alert_delivery_event  ON alert_delivery (event_id, created_at);
CREATE INDEX alert_delivery_recent ON alert_delivery (created_at DESC);

-- ===== 6. Han muc theo nguoi (Q-AD2: mac dinh 3 gio/ngay, 20 gio/thang; Q-AD3 = B: admin nang toi da gap doi mac dinh) =====
CREATE TABLE quota_default (
  id                INTEGER NOT NULL PRIMARY KEY CHECK (id = 1),
  cap_day_seconds   INTEGER NOT NULL DEFAULT 10800 CHECK (cap_day_seconds BETWEEN 1 AND 86400),
  cap_month_seconds INTEGER NOT NULL DEFAULT 72000 CHECK (cap_month_seconds BETWEEN 1 AND 2678400),
  cap_warn_ratio    REAL    NOT NULL DEFAULT 0.8   CHECK (cap_warn_ratio > 0 AND cap_warn_ratio < 1),
  h_trial_seconds   INTEGER NOT NULL DEFAULT 3600  CHECK (h_trial_seconds >= 0),          -- khong hoi to: chi tai khoan tao sau (AC-B04.5)
  version  INTEGER NOT NULL DEFAULT 0 CHECK (version >= 0),   -- khoa lac quan: UPDATE ... WHERE version = :expected, 0 dong = version_conflict (ADR-27 25.7 A)
  updated_at        INTEGER NOT NULL,
  updated_by        TEXT    REFERENCES admin_user(id),
  CHECK (cap_month_seconds >= cap_day_seconds)
);

-- Ghi de theo nguoi. NULL = dung mac dinh; 0 = chan dung (AC-AD14.3).
-- raised = 1 khi co gia tri VUOT mac dinh tai luc dat. Quy tac Q-AD3 = B ep o trigger: admin chi duoc toi da 2x mac dinh; owner khong bi gioi han them ngoai tran ky thuat.
CREATE TABLE quota_override (
  account_id        TEXT    NOT NULL PRIMARY KEY REFERENCES account(id),
  cap_day_seconds   INTEGER CHECK (cap_day_seconds   IS NULL OR cap_day_seconds   BETWEEN 0 AND 86400),
  cap_month_seconds INTEGER CHECK (cap_month_seconds IS NULL OR cap_month_seconds BETWEEN 0 AND 2678400),
  trial_seconds     INTEGER CHECK (trial_seconds IS NULL OR trial_seconds >= 0),
  expires_at        INTEGER,                               -- ghi de het han thi quay ve mac dinh
  raised            INTEGER NOT NULL DEFAULT 0 CHECK (raised IN (0,1)),     -- danh dau nguoi duoc nang vuot mac dinh
  raised_by         TEXT    REFERENCES admin_user(id),
  raised_by_role    TEXT    CHECK (raised_by_role IS NULL OR raised_by_role IN ('owner','admin')),
  raised_at         INTEGER,
  set_by            TEXT    NOT NULL REFERENCES admin_user(id),
  set_by_role       TEXT    NOT NULL CHECK (set_by_role IN ('owner','admin')),
  reason            TEXT    NOT NULL CHECK (length(reason) >= 5),
  created_at        INTEGER NOT NULL,
  updated_at        INTEGER NOT NULL,
  CHECK (cap_day_seconds IS NULL OR cap_month_seconds IS NULL OR cap_month_seconds >= cap_day_seconds),
  CHECK (raised = 0 OR (raised_by IS NOT NULL AND raised_by_role IS NOT NULL AND raised_at IS NOT NULL))
);
CREATE INDEX quota_override_raised  ON quota_override (raised) WHERE raised = 1;
CREATE INDEX quota_override_expires ON quota_override (expires_at) WHERE expires_at IS NOT NULL;

-- Gioi han gap doi cho admin (Q-AD3 = B): ngay <= 2 x mac dinh (6 gio), thang <= 2 x mac dinh (40 gio), dung thu <= 2 x H_trial.
CREATE TRIGGER quota_override_admin_cap_ins BEFORE INSERT ON quota_override
WHEN NEW.set_by_role = 'admin' AND (
     NEW.cap_day_seconds   > 2 * (SELECT cap_day_seconds   FROM quota_default WHERE id = 1)
  OR NEW.cap_month_seconds > 2 * (SELECT cap_month_seconds FROM quota_default WHERE id = 1)
  OR NEW.trial_seconds     > 2 * (SELECT h_trial_seconds   FROM quota_default WHERE id = 1))
BEGIN SELECT RAISE(ABORT, 'quota_override: admin chi duoc nang toi da gap doi mac dinh (Q-AD3=B)'); END;
CREATE TRIGGER quota_override_admin_cap_upd BEFORE UPDATE ON quota_override
WHEN NEW.set_by_role = 'admin' AND (
     NEW.cap_day_seconds   > 2 * (SELECT cap_day_seconds   FROM quota_default WHERE id = 1)
  OR NEW.cap_month_seconds > 2 * (SELECT cap_month_seconds FROM quota_default WHERE id = 1)
  OR NEW.trial_seconds     > 2 * (SELECT h_trial_seconds   FROM quota_default WHERE id = 1))
BEGIN SELECT RAISE(ABORT, 'quota_override: admin chi duoc nang toi da gap doi mac dinh (Q-AD3=B)'); END;

-- Ly do va nguoi lam cua cong/tru gio (AC-AD14.5). Dung lai so cai usage_adjustment (source = 'manual'), khong ALTER bang cu.
CREATE TABLE quota_adjustment_note (
  adjustment_id TEXT    NOT NULL PRIMARY KEY REFERENCES usage_adjustment(id),
  actor_id      TEXT    NOT NULL REFERENCES admin_user(id),
  reason        TEXT    NOT NULL CHECK (length(reason) >= 10)
);

-- ===== 7. Tran chi toan he thong, cong tac dung toan bo, blocked_v1 =====
-- Tien luu micro-USD (3 USD = 3000000) de khong sai so thuc. Don gia thap/cao theo gio (A-AD8).
CREATE TABLE spend_cap (
  id                    INTEGER NOT NULL PRIMARY KEY CHECK (id = 1),
  budget_day_micro_usd  INTEGER NOT NULL DEFAULT 3000000  CHECK (budget_day_micro_usd  >= 0),
  budget_month_micro_usd INTEGER NOT NULL DEFAULT 10000000 CHECK (budget_month_micro_usd >= 0),
  price_low_micro_usd_per_hour  INTEGER NOT NULL DEFAULT 120000 CHECK (price_low_micro_usd_per_hour  > 0),   -- 0,12 USD/gio theo bang gia, chua kiem lai
  price_high_micro_usd_per_hour INTEGER NOT NULL DEFAULT 240000 CHECK (price_high_micro_usd_per_hour > 0),   -- 0,24 USD/gio uoc tinh noi bo, chua do that; ngan sach tinh theo gia nay
  balance_note_micro_usd INTEGER CHECK (balance_note_micro_usd IS NULL OR balance_note_micro_usd >= 0),      -- so du Soniox nhap tay (AC-AD11.6)
  balance_noted_at      INTEGER,
  version  INTEGER NOT NULL DEFAULT 0 CHECK (version >= 0),   -- khoa lac quan: UPDATE ... WHERE version = :expected, 0 dong = version_conflict (ADR-27 25.7 A)
  updated_at            INTEGER NOT NULL,
  updated_by            TEXT    REFERENCES admin_user(id),
  CHECK (price_high_micro_usd_per_hour >= price_low_micro_usd_per_hour),
  CHECK ((balance_note_micro_usd IS NULL) = (balance_noted_at IS NULL))
);

-- Mot dong duy nhat: cong tac dung toan bo (M1/M2/M3, ben, AC-AD12.6) va blocked_v1 (AC-AD06).
-- Mac dinh an toan: blocked_v1 = 1. Loi doc bang nay -> ma coi la M1 bat va blocked_v1 bat (fail closed).
CREATE TABLE service_state (
  id                INTEGER NOT NULL PRIMARY KEY CHECK (id = 1),
  pause_level       INTEGER NOT NULL DEFAULT 0 CHECK (pause_level BETWEEN 0 AND 3),   -- 0 tat, 1 chan lease moi, 2 + chan gia han, 3 + ngat moi lease
  pause_reason      TEXT    CHECK (pause_reason IS NULL OR pause_reason IN ('manual','budget_day','budget_month','emergency_cli')),
  pause_auto        INTEGER NOT NULL DEFAULT 0 CHECK (pause_auto IN (0,1)),           -- 1 = tu bat do cham tran: chi owner mo lai (ma tran dong 10)
  pause_set_at      INTEGER,
  pause_set_by      TEXT    REFERENCES admin_user(id),                                -- NULL khi tu dong hoac tu CLI
  pause_note        TEXT,
  blocked_v1        INTEGER NOT NULL DEFAULT 1 CHECK (blocked_v1 IN (0,1)),
  blocked_set_at    INTEGER,
  blocked_set_by    TEXT    REFERENCES admin_user(id),
  soniox_consent_ref TEXT,                                                            -- ma tham chieu van ban dong y V-1, chuoi tu do, KHONG phai secret
  updated_at        INTEGER NOT NULL,
  CHECK ((pause_level = 0) = (pause_reason IS NULL)),
  CHECK (pause_level > 0 OR pause_auto = 0),
  CHECK (blocked_v1 = 1 OR (blocked_set_by IS NOT NULL AND soniox_consent_ref IS NOT NULL AND length(soniox_consent_ref) >= 3))   -- tat blocked_v1 phai co nguoi va ma tham chieu
);

-- Ghi nhan "da xoay khoa": chi TEN khoa va NGAY, khong gia tri (AC-AD13.6).
CREATE TABLE secret_rotation_note (
  id         TEXT    NOT NULL PRIMARY KEY,
  secret_name TEXT   NOT NULL CHECK (secret_name IN ('pepper','google_client_secret','drive_client_secret','soniox_key')),
  rotated_on INTEGER NOT NULL,
  noted_by   TEXT    NOT NULL REFERENCES admin_user(id),
  noted_at   INTEGER NOT NULL
);
CREATE INDEX secret_rotation_latest ON secret_rotation_note (secret_name, rotated_on DESC);

-- ===== 8. Log dang nhap that bai (US-AD17, tot nhat co the, khong anh huong ket qua dang nhap) =====
-- Gop theo (noi, ma loi, email) trong cung phut. Khong luu id_token, ma, nonce. Email chi khi id_token da qua kiem chu ky.
CREATE TABLE admin_login_failure (
  id          INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
  scope       TEXT    NOT NULL CHECK (scope IN ('app','dashboard')),
  code        TEXT    NOT NULL CHECK (code IN ('email_not_allowed','admin_not_allowed','invalid_token','nonce_invalid','nonce_expired','nonce_reused','rate_limited','account_locked','device_limit')),
  email       TEXT,
  email_key   TEXT    NOT NULL DEFAULT '',                 -- = COALESCE(email,''), de dung lam khoa gop
  source      TEXT    NOT NULL DEFAULT 'unknown',          -- IP that neu co F20; 'unknown' khi sau proxy; danh tinh tailnet neu lay duoc
  minute_bucket INTEGER NOT NULL,                          -- ts - ts % 60
  count       INTEGER NOT NULL DEFAULT 1 CHECK (count >= 1),
  first_at    INTEGER NOT NULL,
  last_at     INTEGER NOT NULL,
  CHECK (scope = 'dashboard' OR code <> 'admin_not_allowed'),
  CHECK (scope = 'app' OR code NOT IN ('email_not_allowed','account_locked','device_limit'))
);
CREATE UNIQUE INDEX login_failure_merge ON admin_login_failure (scope, code, email_key, minute_bucket);
CREATE INDEX login_failure_time ON admin_login_failure (last_at DESC);
CREATE INDEX login_failure_code ON admin_login_failure (code, last_at DESC);
-- Tran 10.000 dong: moi lan them dong moi, xoa dong cu hon 10.000 so id. Qua 30 ngay do bo don nen xoa (AC-AD17.3).
CREATE TRIGGER login_failure_cap AFTER INSERT ON admin_login_failure
BEGIN DELETE FROM admin_login_failure WHERE id <= NEW.id - 10000; END;

-- ===== 9. Phien ban app va co tinh nang =====
-- Phien ban luu them dang so de so sanh: major*1000000 + minor*1000 + patch (moi phan < 1000).
CREATE TABLE app_version_policy (
  platform              TEXT    NOT NULL PRIMARY KEY CHECK (platform IN ('windows','macos')),
  latest_version        TEXT    NOT NULL,
  recommended_min_version TEXT  NOT NULL,
  required_min_version  TEXT    NOT NULL,
  latest_key            INTEGER NOT NULL,
  recommended_min_key   INTEGER NOT NULL,
  required_min_key      INTEGER NOT NULL,
  download_url          TEXT,
  version  INTEGER NOT NULL DEFAULT 0 CHECK (version >= 0),   -- khoa lac quan: UPDATE ... WHERE version = :expected, 0 dong = version_conflict (ADR-27 25.7 A)
  note                  TEXT    CHECK (note IS NULL OR length(note) <= 500),
  updated_at            INTEGER NOT NULL,
  updated_by            TEXT    REFERENCES admin_user(id),
  CHECK (required_min_key <= recommended_min_key AND recommended_min_key <= latest_key),
  CHECK (download_url IS NULL OR download_url LIKE 'https://%')
);

-- Thiet bi va phien ban dang dung, de dem "so thiet bi theo phien ban 30 ngay" (AC-AD18.4). Mot dong moi thiet bi.
CREATE TABLE device_app_version (
  device_row_id TEXT    NOT NULL PRIMARY KEY REFERENCES device(id),
  platform      TEXT    NOT NULL CHECK (platform IN ('windows','macos')),
  app_version   TEXT    NOT NULL,
  version_key   INTEGER NOT NULL,
  last_seen_at  INTEGER NOT NULL
);
CREATE INDEX device_app_version_ver ON device_app_version (platform, version_key, last_seen_at);

-- Danh muc tinh nang khai bao trong ma; bang chi luu GIA TRI hien tai. Tinh nang cot loi khong the tat tu xa (AC-AD19.4).
CREATE TABLE feature_flag (
  feature_key TEXT    NOT NULL PRIMARY KEY
    CHECK (feature_key NOT IN ('local_recording','byok','history_view','data_export')),
  enabled     INTEGER NOT NULL CHECK (enabled IN (0,1)),
  reason      TEXT,
  updated_at  INTEGER NOT NULL,
  updated_by  TEXT    REFERENCES admin_user(id)
);

-- ===== 10. Phu tro (gia dinh, kien truc su chot): allowlist trong CSDL de sua khong can khoi dong lai (AC-AD05.2) =====
CREATE TABLE app_allowlist (
  email      TEXT    NOT NULL PRIMARY KEY,                 -- da chuan hoa nhu ma hien co
  added_by   TEXT    REFERENCES admin_user(id),            -- NULL khi nhap tu file luc dau
  added_at   INTEGER NOT NULL
);
-- Khong cho xoa dong cuoi cung: danh sach rong khong bao gio nghia la "ai cung vao" (AC-AD05.4).
CREATE TRIGGER app_allowlist_not_empty BEFORE DELETE ON app_allowlist
WHEN (SELECT count(*) FROM app_allowlist) <= 1
BEGIN SELECT RAISE(ABORT, 'app_allowlist: khong lam rong danh sach'); END;

-- ===== Hat giong (gia tri mac dinh, an toan truoc) =====
INSERT INTO quota_default (id, updated_at) VALUES (1, CAST(strftime('%s','now') AS INTEGER));
INSERT INTO spend_cap     (id, updated_at) VALUES (1, CAST(strftime('%s','now') AS INTEGER));
INSERT INTO service_state (id, updated_at) VALUES (1, CAST(strftime('%s','now') AS INTEGER));   -- blocked_v1 = 1, pause_level = 0
INSERT INTO alert_config  (id, updated_at) VALUES (1, CAST(strftime('%s','now') AS INTEGER));

INSERT INTO alert_rule (rule_code, title, level, enabled, params_json, updated_at) VALUES
 ('R-01','Cham 80% han muc ngay','T',1,'{"threshold_seconds":8640}',strftime('%s','now')),
 ('R-02','Cham 80% han muc thang','T',1,'{"threshold_seconds":57600}',strftime('%s','now')),
 ('R-03','Cham 80% dung thu','T',1,'{"threshold_seconds":2880}',strftime('%s','now')),
 ('R-04','Cham 100% han muc','T',1,'{"remaining_le":0}',strftime('%s','now')),
 ('R-05','Cham tran ngay lien tiep','C',1,'{"consecutive_days":3}',strftime('%s','now')),
 ('R-06','Chi ngay cham 80% ngan sach','C',1,'{"ratio":0.8}',strftime('%s','now')),
 ('R-07','Chi ngay cham 100% ngan sach','K',1,'{"ratio":1.0}',strftime('%s','now')),
 ('R-08','Chi thang cham 80% ngan sach','C',1,'{"ratio":0.8}',strftime('%s','now')),
 ('R-09','Chi thang cham 100% ngan sach','K',1,'{"ratio":1.0}',strftime('%s','now')),
 ('R-10','So du Soniox uoc tinh thap','C',0,'{"warn_below_micro_usd":3000000,"urgent_below_micro_usd":1000000}',strftime('%s','now')),
 ('R-11','Luong dong thoi gan tran','C',1,'{"streams_ge":8,"for_seconds":300}',strftime('%s','now')),
 ('R-12','Bi tu choi vi day','C',1,'{"capacity_full_ge":3,"window_seconds":600}',strftime('%s','now')),
 ('R-13','Ty le loi cap lease cao','C',1,'{"error_ratio_gt":0.05,"window_seconds":300,"min_requests":20}',strftime('%s','now')),
 ('R-14','/healthz khong tra loi','K',1,'{"consecutive_failures":2,"interval_seconds":60}',strftime('%s','now')),
 ('R-15','Bo quet nen hong hoac lease treo','K',1,'{"stale_after_seconds":60,"sweeper_silent_seconds":45}',strftime('%s','now')),
 ('R-16','Loi 5xx tang','C',1,'{"count_ge":5,"window_seconds":300}',strftime('%s','now')),
 ('R-17','Dia sap day','C',1,'{"free_lt_pct_warn":15,"free_lt_pct_urgent":5}',strftime('%s','now')),
 ('R-18','Sao luu qua cu','C',0,'{"max_age_seconds":93600}',strftime('%s','now')),
 ('R-19','Cau hinh nguy hiem khi chay that','K',1,'{}',strftime('%s','now')),
 ('R-20','Dang nhap app that bai nhieu','C',1,'{"count_ge":10,"window_seconds":600}',strftime('%s','now')),
 ('R-21','Nhieu email la thu vao app','C',1,'{"distinct_emails_ge":3,"window_seconds":3600}',strftime('%s','now')),
 ('R-22','Dang nhap quan tri that bai','C',1,'{"count_ge":3,"window_seconds":600,"any_non_admin_email":true}',strftime('%s','now')),
 ('R-23','Tai khoan moi bat thuong','T',1,'{"new_accounts_ge":5,"window_seconds":86400}',strftime('%s','now'));

-- ################ Phan gop tu 0003 (phan tich, doanh thu uoc tinh, so thu tay, bia mo) ################
-- (muc 8 cua 0003 "dung lai admin_audit_log" BI BO: bang da duoc tao thang o dang cuoi o muc 3 phia tren)
-- ===== 1. View giay hieu luc cua lease (spec ad-v2 muc 1: provider > reported > observed) =====
-- eff_s NULL khi lease dang chay va chua co nhip tim/ket thuc (khong co gi de do), KHONG ep 0.
CREATE VIEW v_lease_eff AS
SELECT l.id AS lease_id, l.account_id, l.backend, l.state, l.started_at,
       l.started_at - (l.started_at % 86400) AS day_start,
       CASE WHEN l.provider_seconds > 0 THEN l.provider_seconds
            WHEN l.reported_seconds > 0 THEN l.reported_seconds
            WHEN COALESCE(l.ended_at, l.last_heartbeat_at) IS NOT NULL
                 THEN MAX(0, MIN(l.reserved_seconds, COALESCE(l.ended_at, l.last_heartbeat_at) - l.started_at))
            ELSE NULL END AS eff_s,
       CASE WHEN l.provider_seconds > 0 THEN 'reconciled'
            WHEN l.reported_seconds > 0 THEN 'reported'
            WHEN COALESCE(l.ended_at, l.last_heartbeat_at) IS NOT NULL THEN 'observed'
            ELSE NULL END AS eff_src
FROM lease l;

-- ===== 2. Chi muc cho truy van theo cua so ngay (S-3) =====
CREATE INDEX lease_started ON lease (started_at);
CREATE INDEX lease_account_started ON lease (account_id, started_at);
CREATE INDEX account_created ON account (created_at);

-- ===== 3. Bang tong hop theo ngay UTC: metric_daily (S-1) =====
-- Quy tac NULL: NULL = KHONG CO DU LIEU (khac 0 = co du lieu, bang 0). data_status='missing' thi moi cot so lieu bat buoc NULL.
-- data_status: complete (bo quet da chot ca ngay) | partial (dung lai tu lease, hoac ngay chua tron) | missing (khong co bang chung may chu chay).
-- origin: snapshot (bo quet chup that) | rebuilt (backfill tu lease/account, thieu nhung thu khong dung lai duoc) | none.
-- Cot "chup tuc thoi" (accounts_total/registered/active/locked/deleted/paying, allowlist_total) CHI co khi origin='snapshot': khong dung lai nguoc duoc.
CREATE TABLE metric_daily (
  day_start    INTEGER NOT NULL CHECK (day_start % 86400 = 0),      -- 00:00:00 UTC
  backend      TEXT    NOT NULL,
  data_status  TEXT    NOT NULL CHECK (data_status IN ('complete','partial','missing')),
  origin       TEXT    NOT NULL CHECK (origin IN ('snapshot','rebuilt','none')),
  -- phut dung (luu giay; phut = giay / 60 o lop hien thi)
  seconds_eff         INTEGER CHECK (seconds_eff >= 0),              -- tong eff_s cua lease bat dau trong ngay (khong gom dieu chinh thu cong)
  seconds_reconciled  INTEGER CHECK (seconds_reconciled >= 0),
  seconds_reported    INTEGER CHECK (seconds_reported >= 0),
  seconds_observed    INTEGER CHECK (seconds_observed >= 0),
  adj_manual_seconds  INTEGER,                                       -- tong usage_adjustment source='manual', co the am; KHONG cong vao seconds_eff
  -- phien (= mot dong lease)
  leases_started      INTEGER CHECK (leases_started >= 0),
  leases_qual         INTEGER CHECK (leases_qual >= 0),              -- "phien hop le": eff_s >= 60
  median_session_seconds INTEGER CHECK (median_session_seconds >= 0),-- trung vi eff_s lease da ket thuc (ended|expired) co eff_s >= 60; NULL khi median_n = 0
  median_n            INTEGER CHECK (median_n >= 0),
  peak_concurrent     INTEGER CHECK (peak_concurrent >= 0),
  -- nguoi
  dau                 INTEGER CHECK (dau >= 0),                      -- tai khoan khac nhau co >= 1 lease qual bat dau trong ngay
  wau                 INTEGER CHECK (wau >= 0),                      -- cua so truot 7 ngay ket thuc ngay nay; NULL neu cua so truoc moc co du lieu
  mau                 INTEGER CHECK (mau >= 0),                      -- cua so truot 30 ngay
  accounts_new        INTEGER CHECK (accounts_new >= 0),             -- "khach moi": tai khoan tao trong ngay (rebuilt thi thieu tai khoan da xoa truoc khi co bia mo)
  -- so khach theo trang thai (CHUP tuc thoi luc chot ngay)
  accounts_total      INTEGER CHECK (accounts_total >= 0),           -- allowlist hop tai khoan, gop theo email
  accounts_registered INTEGER CHECK (accounts_registered >= 0),      -- = accounts_active + accounts_locked
  accounts_active     INTEGER CHECK (accounts_active >= 0),
  accounts_locked     INTEGER CHECK (accounts_locked >= 0),
  accounts_deleted    INTEGER CHECK (accounts_deleted >= 0),         -- so dong account_tombstone luy ke den luc chot
  accounts_plan       INTEGER CHECK (accounts_plan >= 0),            -- ADR-27 9a: tach theo goi (chup)
  accounts_pack       INTEGER CHECK (accounts_pack >= 0),
  accounts_trial      INTEGER CHECK (accounts_trial >= 0),
  accounts_paying     INTEGER CHECK (accounts_paying >= 0),          -- account.plan='plan' va status='active' luc chot (de tinh doanh thu uoc tinh lich su)
  allowlist_total     INTEGER CHECK (allowlist_total >= 0),
  -- chi uoc tinh (micro-USD) kem don gia da dung luc chot, de so cu khong doi khi chu doi don gia
  price_low_micro_usd_per_hour  INTEGER CHECK (price_low_micro_usd_per_hour  > 0),
  price_high_micro_usd_per_hour INTEGER CHECK (price_high_micro_usd_per_hour > 0),
  est_cost_low_micro_usd        INTEGER CHECK (est_cost_low_micro_usd  >= 0),
  est_cost_high_micro_usd       INTEGER CHECK (est_cost_high_micro_usd >= 0),
  simulated           INTEGER CHECK (simulated IN (0,1)),            -- 1 = backend mo phong (huy hieu MO PHONG)
  computed_at         INTEGER NOT NULL,
  PRIMARY KEY (day_start, backend),
  CHECK (data_status <> 'missing' OR (origin = 'none' AND seconds_eff IS NULL AND seconds_reconciled IS NULL AND seconds_reported IS NULL
         AND seconds_observed IS NULL AND adj_manual_seconds IS NULL AND leases_started IS NULL AND leases_qual IS NULL
         AND median_session_seconds IS NULL AND median_n IS NULL AND peak_concurrent IS NULL AND dau IS NULL AND wau IS NULL AND mau IS NULL
         AND accounts_new IS NULL AND accounts_total IS NULL AND accounts_registered IS NULL AND accounts_active IS NULL AND accounts_locked IS NULL
         AND accounts_deleted IS NULL AND accounts_paying IS NULL AND accounts_plan IS NULL AND accounts_pack IS NULL AND accounts_trial IS NULL AND allowlist_total IS NULL AND est_cost_low_micro_usd IS NULL
         AND est_cost_high_micro_usd IS NULL AND simulated IS NULL)),
  CHECK (data_status = 'missing' OR origin <> 'none'),
  CHECK (origin = 'snapshot' OR (accounts_total IS NULL AND accounts_registered IS NULL AND accounts_active IS NULL AND accounts_locked IS NULL
         AND accounts_deleted IS NULL AND accounts_paying IS NULL AND accounts_plan IS NULL AND accounts_pack IS NULL AND accounts_trial IS NULL AND allowlist_total IS NULL)),   -- thu khong dung lai duoc thi khong duoc dien
  CHECK (leases_qual IS NULL OR leases_started IS NULL OR leases_qual <= leases_started),
  CHECK (est_cost_low_micro_usd IS NULL OR est_cost_high_micro_usd IS NULL OR est_cost_low_micro_usd <= est_cost_high_micro_usd),
  CHECK (median_session_seconds IS NULL OR median_n >= 1),
  CHECK (accounts_registered IS NULL OR accounts_active IS NULL OR accounts_locked IS NULL OR accounts_registered = accounts_active + accounts_locked)
);
CREATE INDEX metric_daily_status ON metric_daily (data_status, day_start) WHERE data_status <> 'complete';   -- tim ngay can ra soat/chot lai

-- ===== 4. Bang gop theo nguoi theo ngay: usage_daily_account (S-2) =====
-- Cho phep WAU/MAU/trung vi khi lease chi tiet da het han 90 ngay. KHONG co email, google_sub.
-- Xoa tai khoan: trigger o muc 8 xoa het dong cua tai khoan nay (quyen rieng tu AC-B15.3); metric_daily da chot thi GIU NGUYEN.
CREATE TABLE usage_daily_account (
  day_start    INTEGER NOT NULL CHECK (day_start % 86400 = 0),
  account_id   TEXT    NOT NULL,                                     -- khong FK: xoa bang trigger, giong lease
  backend      TEXT    NOT NULL,
  plan_kind    TEXT    NOT NULL CHECK (plan_kind IN ('trial','plan','pack','none')),   -- chot LUC GOP, khong gan lai lich su theo goi hien tai
  sessions     INTEGER NOT NULL CHECK (sessions >= 1),
  sessions_qual INTEGER NOT NULL CHECK (sessions_qual >= 0 AND sessions_qual <= sessions),
  seconds_eff  INTEGER NOT NULL CHECK (seconds_eff >= 0),
  PRIMARY KEY (day_start, account_id, backend)
) WITHOUT ROWID;   -- khoa chinh la khoa cum: bo chi muc phu thu hai, giam ~1/3 dung luong
CREATE INDEX usage_daily_account_acct ON usage_daily_account (account_id, day_start);   -- xoa theo tai khoan, xem theo nguoi

-- ===== 5. Cau hinh gia kich ban mot dong: revenue_config (S-6) =====
-- plan_price_micro_usd_per_month NULL = CHUA DAT GIA (hien "chua dat gia kich ban"). KHONG seed gia nao.
-- Cap nhat lac quan: UPDATE ... SET ..., version = version + 1 WHERE id = 1 AND version = :expected; 0 dong anh huong = version_conflict.
CREATE TABLE revenue_config (
  id                              INTEGER NOT NULL PRIMARY KEY CHECK (id = 1),
  plan_price_micro_usd_per_month  INTEGER CHECK (plan_price_micro_usd_per_month IS NULL
                                    OR (typeof(plan_price_micro_usd_per_month) = 'integer' AND plan_price_micro_usd_per_month > 0
                                        AND plan_price_micro_usd_per_month <= 1000000000000)),
  currency                        TEXT    NOT NULL DEFAULT 'USD' CHECK (currency = 'USD'),
  version                         INTEGER NOT NULL DEFAULT 0 CHECK (version >= 0),   -- khop ADR-27 muc 24.2: dong seed co version = 0
  updated_at                      INTEGER NOT NULL,
  updated_by                      TEXT    REFERENCES admin_user(id)   -- NULL chi o dong khoi tao; moi lan sua bat buoc co (trigger)
);
INSERT INTO revenue_config (id, plan_price_micro_usd_per_month, version, updated_at) VALUES (1, NULL, 0, CAST(strftime('%s','now') AS INTEGER));
CREATE TRIGGER revenue_config_version BEFORE UPDATE ON revenue_config
WHEN NEW.version <> OLD.version + 1 OR NEW.updated_by IS NULL
BEGIN SELECT RAISE(ABORT, 'revenue_config: moi lan sua phai tang version dung 1 va co updated_by'); END;
CREATE TRIGGER revenue_config_no_delete BEFORE DELETE ON revenue_config
BEGIN SELECT RAISE(ABORT, 'revenue_config: khong xoa'); END;

-- ===== 6. So thu tay chi them: revenue_entry (S-7) =====
-- Sai thi them dong 'void' dao dau (cung so tien, nguoc dau, cung recorded_for/account_ref). Khong sua, khong xoa, khong ngoai le.
-- Tien la so nguyen micro-USD (AC-AD25.6). 'receipt' > 0, 'refund' < 0, 'void' = -(so tien dong bi huy).
-- account_ref = account.opaque_ref (khong FK: so thu van doc duoc sau khi tai khoan bi xoa; coi account_tombstone).
-- actor = email quan tri SAO CHEP luc ghi (khong FK, nhu admin_audit_log.actor_email).
CREATE TABLE revenue_entry (
  id               TEXT    NOT NULL PRIMARY KEY,
  client_request_id TEXT   UNIQUE,                                                          -- chong bam dup (ADR-27 24.2); NULL duoc phep nhieu dong
  kind             TEXT    NOT NULL CHECK (kind IN ('receipt','refund','void')),
  amount_micro_usd INTEGER NOT NULL CHECK (typeof(amount_micro_usd) = 'integer' AND amount_micro_usd <> 0
                                           AND abs(amount_micro_usd) <= 1000000000000),   -- <= 1.000.000 USD (AC-AD25.2)
  currency         TEXT    NOT NULL DEFAULT 'USD' CHECK (currency = 'USD'),
  recorded_for     INTEGER NOT NULL CHECK (recorded_for % 86400 = 0),                       -- ngay thu, 00:00 UTC
  account_ref      TEXT,                                                                    -- opaque_ref, tuy chon
  note             TEXT    CHECK (note IS NULL OR length(note) <= 200),                     -- KHONG dua email, so the vao day
  reason           TEXT    NOT NULL CHECK (length(reason) >= 5),
  voids_entry_id   TEXT    REFERENCES revenue_entry(id),
  source           TEXT    NOT NULL DEFAULT 'manual' CHECK (source IN ('manual')),          -- giai doan 3 se them 'provider' bang migration
  actor            TEXT    NOT NULL,
  recorded_at      INTEGER NOT NULL,
  CHECK ((kind = 'void') = (voids_entry_id IS NOT NULL)),
  CHECK (kind <> 'receipt' OR amount_micro_usd > 0),
  CHECK (kind <> 'refund'  OR amount_micro_usd < 0)
);
CREATE UNIQUE INDEX revenue_entry_one_void ON revenue_entry (voids_entry_id) WHERE voids_entry_id IS NOT NULL;   -- mot dong chi bi huy mot lan
CREATE INDEX revenue_entry_day     ON revenue_entry (recorded_for, kind);
CREATE INDEX revenue_entry_account ON revenue_entry (account_ref, recorded_for) WHERE account_ref IS NOT NULL;
CREATE TRIGGER revenue_entry_void_check BEFORE INSERT ON revenue_entry
WHEN NEW.kind = 'void' AND NOT EXISTS (
  SELECT 1 FROM revenue_entry t
  WHERE t.id = NEW.voids_entry_id AND t.kind <> 'void' AND t.amount_micro_usd = -NEW.amount_micro_usd
    AND t.currency = NEW.currency AND t.recorded_for = NEW.recorded_for AND IFNULL(t.account_ref,'') = IFNULL(NEW.account_ref,''))
BEGIN SELECT RAISE(ABORT, 'revenue_entry: dong dao phai dao dung mot dong receipt/refund (cung tien, ngay, tai khoan)'); END;
CREATE TRIGGER revenue_entry_no_update BEFORE UPDATE ON revenue_entry
BEGIN SELECT RAISE(ABORT, 'revenue_entry: chi them, khong sua; sai thi them dong void'); END;
CREATE TRIGGER revenue_entry_no_delete BEFORE DELETE ON revenue_entry
BEGIN SELECT RAISE(ABORT, 'revenue_entry: chi them, khong xoa'); END;

-- Doc: dong nao da bi huy; tong rong theo ngay (dong void triet tieu dong goc nen SUM la dung).
CREATE VIEW v_revenue_entry AS
SELECT e.*, EXISTS (SELECT 1 FROM revenue_entry v WHERE v.voids_entry_id = e.id) AS voided
FROM revenue_entry e;
CREATE VIEW v_revenue_manual_day AS
SELECT recorded_for AS day_start, SUM(amount_micro_usd) AS net_micro_usd, COUNT(*) AS entries
FROM revenue_entry GROUP BY recorded_for;

-- ===== 7. Tai khoan da xoa: account_tombstone (bia mo) =====
-- 0001: account khong co deleted_at; xoa tai khoan la XOA HANG (AC-B15.3). Khong the them deleted_at vao account vi hang phai mat
-- het google_sub, email. Bia mo chi giu opaque_ref (ma mo 128 bit, khong suy ra duoc nguoi), created_at, deleted_at, goi luc xoa.
-- opaque_ref DA co o account (0001), khong them cot. Khong cot nao la du lieu ca nhan.
CREATE TABLE account_tombstone (
  opaque_ref     TEXT    NOT NULL PRIMARY KEY,
  created_at     INTEGER,                                            -- ngay tao tai khoan, de dung lai "khach moi" chinh xac
  deleted_at     INTEGER NOT NULL,
  plan_at_delete TEXT    CHECK (plan_at_delete IS NULL OR plan_at_delete IN ('trial','plan','pack','none'))
);
CREATE INDEX account_tombstone_deleted ON account_tombstone (deleted_at);
CREATE INDEX account_tombstone_created ON account_tombstone (created_at);

-- Danh ba hop nhat cho man danh sach (S03/S04): hang 'deleted' chi co ma mo va thoi diem xoa. Email lay rieng tu account o lop ung dung.
CREATE VIEW v_account_directory AS
SELECT opaque_ref, plan, status, created_at, NULL AS deleted_at FROM account
UNION ALL
SELECT opaque_ref, COALESCE(plan_at_delete,'none'), 'deleted', created_at, deleted_at FROM account_tombstone;

-- Khi xoa tai khoan (bat ky duong nao, ke ca CLI/test): don dep du lieu theo nguoi, dat bia mo. So tong hop metric_daily GIU NGUYEN.
CREATE TRIGGER account_erase_children BEFORE DELETE ON account
BEGIN
  DELETE FROM quota_override       WHERE account_id = OLD.id;     -- FK toi account(id) tu 0002
  DELETE FROM usage_daily_account  WHERE account_id = OLD.id;
  UPDATE usage_adjustment SET account_id = NULL WHERE account_id = OLD.id;   -- cot moi o muc 9; so cai con lai an danh
END;
CREATE TRIGGER account_leave_tombstone AFTER DELETE ON account
BEGIN
  INSERT OR IGNORE INTO account_tombstone (opaque_ref, created_at, deleted_at, plan_at_delete)
  VALUES (OLD.opaque_ref, OLD.created_at, CAST(strftime('%s','now') AS INTEGER),
          CASE WHEN OLD.plan IN ('trial','plan','pack','none') THEN OLD.plan ELSE 'none' END);
END;

-- ===== 9. usage_adjustment.account_id (S-4) =====
-- Them cot NULL duoc, KHONG khoa ngoai (xoa tai khoan thi dat NULL, an danh nhu lease). lease_id van NOT NULL (khong ALTER duoc):
-- dieu chinh thu cong khong gan lease dung lease_id = 'manual:' || id (developer; [CAN XAC MINH] voi code 0001 hien co).
ALTER TABLE usage_adjustment ADD COLUMN account_id TEXT;
UPDATE usage_adjustment SET account_id = (SELECT l.account_id FROM lease l WHERE l.id = usage_adjustment.lease_id) WHERE account_id IS NULL;
CREATE INDEX usage_adjustment_account ON usage_adjustment (account_id, created_at) WHERE account_id IS NOT NULL;
CREATE INDEX usage_adjustment_day ON usage_adjustment (created_at, source);

-- ===== 9b. quota_override.expires_at: cot DA CO o 0002 (+ chi muc). Them kiem hop le (ADR-27 9b) =====
CREATE TRIGGER quota_override_expiry_ins BEFORE INSERT ON quota_override
WHEN NEW.expires_at IS NOT NULL AND NEW.expires_at <= NEW.updated_at
BEGIN SELECT RAISE(ABORT, 'quota_override: expires_at phai sau updated_at'); END;
CREATE TRIGGER quota_override_expiry_upd BEFORE UPDATE ON quota_override
WHEN NEW.expires_at IS NOT NULL AND NEW.expires_at <= NEW.updated_at
BEGIN SELECT RAISE(ABORT, 'quota_override: expires_at phai sau updated_at'); END;
-- Dieu chinh tay bat buoc co account_id (ADR-27 9b). Hang cu va dong tu dong (hourly/nightly/ttl) khong bi rang buoc.
CREATE TRIGGER usage_adjustment_manual_needs_account BEFORE INSERT ON usage_adjustment
WHEN NEW.source = 'manual' AND NEW.account_id IS NULL
BEGIN SELECT RAISE(ABORT, 'usage_adjustment: dieu chinh tay phai co account_id'); END;

-- ===== 10. Backfill tu so cai hien co (chay mot lan trong migration, chay lai an toan nho ON CONFLICT DO NOTHING) =====
-- Pham vi: tu ngay som nhat co lease hoac tai khoan (khong som hon 90 ngay, vi lease chi giu 90 ngay) den HOM QUA UTC. Hom nay de bo quet chot.
-- Ngay co bang chung may chu chay (co lease bat dau, hoac co tai khoan tao): data_status='partial', origin='rebuilt', so khong dung lai duoc de NULL.
--   Ngay co bang chung nhung KHONG co lease thi seconds_eff = 0 (CO du lieu, bang 0), vi may chu chay ma khong ai dung.
-- Ngay KHONG co bang chung nao: dong data_status='missing' voi moi so lieu NULL (khong phai 0).
-- Cac so chi co o bo quet that (accounts_total/registered/active/locked/deleted/paying, allowlist_total): NULL.
-- Cot cap tai khoan (accounts_new) chi dien cho backend hien tai (backend cua lease moi nhat).
-- Don gia: lay spend_cap hien tai (nhan don gia da dung o price_*; tien su dung gia hien tai).
INSERT INTO usage_daily_account (day_start, account_id, backend, plan_kind, sessions, sessions_qual, seconds_eff)
SELECT v.day_start, v.account_id, v.backend,
       CASE WHEN a.plan IN ('trial','plan','pack','none') THEN a.plan ELSE 'none' END,    -- goi HIEN TAI luc backfill, khong biet goi luc dung
       COUNT(*), SUM(CASE WHEN v.eff_s >= 60 THEN 1 ELSE 0 END), SUM(COALESCE(v.eff_s, 0))
FROM v_lease_eff v JOIN account a ON a.id = v.account_id
WHERE v.account_id IS NOT NULL AND v.day_start >= (CAST(strftime('%s','now') AS INTEGER) / 86400 * 86400) - 90*86400
  AND v.day_start <  (CAST(strftime('%s','now') AS INTEGER) / 86400 * 86400)
GROUP BY v.day_start, v.account_id, v.backend
ON CONFLICT (day_start, account_id, backend) DO NOTHING;

WITH RECURSIVE
 t(today) AS (SELECT CAST(strftime('%s','now') AS INTEGER) / 86400 * 86400),
 src(d) AS (SELECT MIN(d) FROM (SELECT MIN(started_at) / 86400 * 86400 AS d FROM lease UNION ALL SELECT MIN(created_at) / 86400 * 86400 FROM account)),
 bnd(d0, today) AS (SELECT MAX(src.d, t.today - 90*86400), t.today FROM src, t WHERE src.d IS NOT NULL),
 days(day_start) AS (SELECT d0 FROM bnd WHERE d0 < today UNION ALL SELECT day_start + 86400 FROM days, bnd WHERE day_start + 86400 < bnd.today),
 cur(backend) AS (SELECT COALESCE((SELECT backend FROM lease ORDER BY started_at DESC LIMIT 1), 'simulated')),
 bk(backend) AS (SELECT backend FROM lease GROUP BY backend UNION SELECT backend FROM cur),
 agg AS (
   SELECT day_start, backend, COUNT(*) AS n_all,
          SUM(CASE WHEN eff_s >= 60 THEN 1 ELSE 0 END) AS n_qual,
          SUM(COALESCE(eff_s,0)) AS s_eff,
          SUM(CASE WHEN eff_src = 'reconciled' THEN eff_s ELSE 0 END) AS s_rec,
          SUM(CASE WHEN eff_src = 'reported'   THEN eff_s ELSE 0 END) AS s_rep,
          SUM(CASE WHEN eff_src = 'observed'   THEN eff_s ELSE 0 END) AS s_obs,
          COUNT(DISTINCT CASE WHEN eff_s >= 60 THEN account_id END) AS dau
   FROM v_lease_eff GROUP BY day_start, backend),
 q AS (SELECT day_start, backend, eff_s, ROW_NUMBER() OVER (PARTITION BY day_start, backend ORDER BY eff_s) AS rn,
              COUNT(*) OVER (PARTITION BY day_start, backend) AS n
       FROM v_lease_eff WHERE state IN ('ended','expired') AND eff_s >= 60),
 med AS (SELECT day_start, backend, CAST(ROUND(AVG(eff_s)) AS INTEGER) AS m, MAX(n) AS n FROM q WHERE rn IN ((n + 1) / 2, (n + 2) / 2) GROUP BY day_start, backend),
 ev2 AS (
   SELECT day_start, backend, started_at AS ts, 1 AS d FROM v_lease_eff
   UNION ALL
   SELECT v.day_start, v.backend, MAX(l.started_at, COALESCE(l.ended_at, l.last_heartbeat_at, l.started_at)), -1
   FROM v_lease_eff v JOIN lease l ON l.id = v.lease_id),
 run AS (SELECT day_start, backend, SUM(d) OVER (PARTITION BY day_start, backend ORDER BY ts, d) AS r FROM ev2),
 peak AS (SELECT day_start, backend, MAX(r) AS p FROM run GROUP BY day_start, backend),
 adj AS (SELECT created_at / 86400 * 86400 AS day_start, SUM(delta_seconds) AS s FROM usage_adjustment WHERE source = 'manual' GROUP BY 1),
 grid AS (SELECT days.day_start, bk.backend, (bk.backend = cur.backend) AS is_cur FROM days, bk, cur),
 pr(lo, hi) AS (SELECT COALESCE((SELECT price_low_micro_usd_per_hour FROM spend_cap WHERE id = 1), 120000), COALESCE((SELECT price_high_micro_usd_per_hour FROM spend_cap WHERE id = 1), 240000)),
 calc AS (
   SELECT g.day_start, g.backend, g.is_cur, agg.n_all, agg.n_qual, agg.s_eff, agg.s_rec, agg.s_rep, agg.s_obs, agg.dau,
          med.m, med.n AS med_n, peak.p, adj.s AS adj_s,
          (SELECT COUNT(*) FROM account a WHERE a.created_at / 86400 * 86400 = g.day_start)
            + (SELECT COUNT(*) FROM account_tombstone x WHERE x.created_at / 86400 * 86400 = g.day_start) AS new_acc,
          ((agg.n_all IS NOT NULL) OR (g.is_cur AND EXISTS (SELECT 1 FROM account a WHERE a.created_at / 86400 * 86400 = g.day_start))) AS evid,
          (SELECT COUNT(DISTINCT w.account_id) FROM v_lease_eff w WHERE w.account_id IS NOT NULL AND w.eff_s >= 60 AND w.backend = g.backend
             AND w.day_start BETWEEN g.day_start - 6*86400 AND g.day_start) AS wau_raw,
          (SELECT COUNT(DISTINCT w.account_id) FROM v_lease_eff w WHERE w.account_id IS NOT NULL AND w.eff_s >= 60 AND w.backend = g.backend
             AND w.day_start BETWEEN g.day_start - 29*86400 AND g.day_start) AS mau_raw
   FROM grid g LEFT JOIN agg ON agg.day_start = g.day_start AND agg.backend = g.backend
               LEFT JOIN med ON med.day_start = g.day_start AND med.backend = g.backend
               LEFT JOIN peak ON peak.day_start = g.day_start AND peak.backend = g.backend
               LEFT JOIN adj ON adj.day_start = g.day_start AND g.is_cur),
 d0(first_day) AS (SELECT d0 FROM bnd)
INSERT INTO metric_daily (day_start, backend, data_status, origin, seconds_eff, seconds_reconciled, seconds_reported, seconds_observed, adj_manual_seconds,
                          leases_started, leases_qual, median_session_seconds, median_n, peak_concurrent, dau, wau, mau, accounts_new,
                          price_low_micro_usd_per_hour, price_high_micro_usd_per_hour, est_cost_low_micro_usd, est_cost_high_micro_usd, simulated, computed_at)
SELECT c.day_start, c.backend,
       CASE WHEN c.evid THEN 'partial' ELSE 'missing' END,
       CASE WHEN c.evid THEN 'rebuilt' ELSE 'none' END,
       CASE WHEN c.evid THEN COALESCE(c.s_eff, 0) END,
       CASE WHEN c.evid THEN COALESCE(c.s_rec, 0) END,
       CASE WHEN c.evid THEN COALESCE(c.s_rep, 0) END,
       CASE WHEN c.evid THEN COALESCE(c.s_obs, 0) END,
       CASE WHEN c.evid AND c.is_cur THEN COALESCE(c.adj_s, 0) END,
       CASE WHEN c.evid THEN COALESCE(c.n_all, 0) END,
       CASE WHEN c.evid THEN COALESCE(c.n_qual, 0) END,
       CASE WHEN c.evid THEN c.m END,                                   -- NULL khi khong co lease da ket thuc hop le (khong ep 0)
       CASE WHEN c.evid THEN COALESCE(c.med_n, 0) END,
       CASE WHEN c.evid THEN COALESCE(c.p, 0) END,
       CASE WHEN c.evid THEN COALESCE(c.dau, 0) END,
       CASE WHEN c.evid AND c.day_start - 6*86400  >= (SELECT first_day FROM d0) THEN c.wau_raw END,    -- cua so chua du ngay co du lieu thi NULL
       CASE WHEN c.evid AND c.day_start - 29*86400 >= (SELECT first_day FROM d0) THEN c.mau_raw END,
       CASE WHEN c.evid AND c.is_cur THEN c.new_acc END,
       CASE WHEN c.evid THEN (SELECT lo FROM pr) END, CASE WHEN c.evid THEN (SELECT hi FROM pr) END,
       CASE WHEN c.evid THEN (COALESCE(c.s_eff, 0) * (SELECT lo FROM pr) + 1800) / 3600 END,
       CASE WHEN c.evid THEN (COALESCE(c.s_eff, 0) * (SELECT hi FROM pr) + 1800) / 3600 END,
       CASE WHEN c.evid THEN (c.backend = 'simulated') END,
       CAST(strftime('%s','now') AS INTEGER)
FROM calc c
WHERE c.is_cur OR c.n_all IS NOT NULL                                    -- backend khac chi co dong o ngay no co lease
ON CONFLICT (day_start, backend) DO NOTHING;
