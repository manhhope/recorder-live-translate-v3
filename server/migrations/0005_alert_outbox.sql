-- 0005 (M4 canh bao qua Zalo): hang doi gui tin (Javis keo, ADR muc 10 D8 va 24.11b), token dich vu, trang thai nho cua bo danh gia.
-- Vi sao KHONG them cot vao alert_delivery: bang do co CHECK (status, attempt, suppress_reason) la so cai (nhat ky ket qua gui); hang doi
-- co vong doi rieng (pending -> delivered | failed) nen tach bang. alert_delivery van ghi KET QUA (sent/failed/suppressed) de dem tran tin va doc lich su.
-- KHONG co cot noi dung tin: dong outbox chi giu SO LIEU (payload_json: ma luat, muc, so, ma ngan cua doi tuong). Noi dung chu dung luc Javis keo (R87).

-- Token dich vu cho Javis (CHI dung R87, R88). Chi luu BAM SHA-256 cua token 256 bit ngau nhien; token ro in ra dung mot lan o CLI.
CREATE TABLE admin_service_token (
  id           TEXT    NOT NULL PRIMARY KEY,
  label        TEXT    NOT NULL CHECK (length(label) BETWEEN 1 AND 60),
  token_hash   TEXT    NOT NULL UNIQUE CHECK (length(token_hash) = 64),
  created_at   INTEGER NOT NULL,
  last_used_at INTEGER,
  revoked_at   INTEGER
);

CREATE TABLE alert_outbox (
  id           TEXT    NOT NULL PRIMARY KEY,
  event_id     TEXT    REFERENCES alert_event(id),               -- NULL cho tin thu, tom tat ngay, tin gop, su kien luon bao
  recipient_id TEXT    NOT NULL REFERENCES alert_recipient(id),
  kind         TEXT    NOT NULL CHECK (kind IN ('alert','resolved','daily_digest','burst_summary','test','always_on')),
  level        TEXT    NOT NULL CHECK (level IN ('T','C','K')),
  state        TEXT    NOT NULL CHECK (state IN ('pending','delivered','failed')),
  attempts     INTEGER NOT NULL DEFAULT 0 CHECK (attempts BETWEEN 0 AND 3),
  leased_until INTEGER,
  is_test      INTEGER NOT NULL DEFAULT 0 CHECK (is_test IN (0,1)),
  payload_json TEXT    NOT NULL CHECK (length(payload_json) <= 1024),   -- so lieu, KHONG phai noi dung tin; khong email, khong khoa
  detail       TEXT    CHECK (detail IS NULL OR detail IN ('javis_no_response','zalo_send_failed','recipient_not_found','email_fallback_sent','email_fallback_failed')),
  fallback_done INTEGER NOT NULL DEFAULT 0 CHECK (fallback_done IN (0,1)),
  created_at   INTEGER NOT NULL,
  delivered_at INTEGER,
  CHECK ((state = 'delivered') = (delivered_at IS NOT NULL))
);
CREATE INDEX alert_outbox_pending ON alert_outbox (state, leased_until, created_at);
CREATE INDEX alert_outbox_recent  ON alert_outbox (created_at DESC);
CREATE INDEX alert_outbox_event   ON alert_outbox (event_id, created_at);

-- Trang thai nho cua bo danh gia (con tro nhat ky luon-bao, ngay tom tat cuoi, lan danh gia cuoi). Chi so, khong noi dung.
CREATE TABLE alert_state (
  key   TEXT    NOT NULL PRIMARY KEY CHECK (length(key) <= 40),
  value INTEGER NOT NULL
);
