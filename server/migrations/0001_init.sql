-- rlt-account-server, migration 0001 (ADR-26 muc 11).
-- SQL di dong: id kieu TEXT, thoi gian la so nguyen (giay epoch), khong dung kieu rieng cua SQLite.
-- Chuyen sang Postgres: INTEGER -> BIGINT, TEXT giu nguyen, PRAGMA va "WITHOUT ROWID" khong dung o day.
-- KHONG co cot nao cho am thanh, ban dich, noi dung hop, token Google (AC-B18.7, muc 8.2 cua spec).

CREATE TABLE account (
  id                  TEXT    NOT NULL PRIMARY KEY,
  google_sub          TEXT    NOT NULL UNIQUE,      -- khoa tai khoan (G-9); khong dung email lam khoa
  email               TEXT    NOT NULL,             -- khong UNIQUE: hai sub cung email la hai tai khoan (AC-B19.3)
  opaque_ref          TEXT    NOT NULL UNIQUE,      -- ma mo 128 bit, tien to cua client_reference_id
  plan                TEXT    NOT NULL,             -- trial | plan | pack | none
  status              TEXT    NOT NULL,             -- active | locked
  terms_version       TEXT    NOT NULL,
  terms_accepted_at   INTEGER NOT NULL,
  delete_reauth_until INTEGER,                      -- thoi diem het han buoc dang nhap lai de xoa (AC-B23.1)
  created_at          INTEGER NOT NULL
);

CREATE TABLE device (
  id           TEXT    NOT NULL PRIMARY KEY,
  account_id   TEXT    NOT NULL REFERENCES account(id),
  device_id    TEXT    NOT NULL,                    -- ma cai dat ngau nhien do app tao
  name         TEXT    NOT NULL,
  last_seen_at INTEGER NOT NULL,
  revoked_at   INTEGER,
  UNIQUE (account_id, device_id)
);

CREATE TABLE session (
  id                   TEXT    NOT NULL PRIMARY KEY,
  account_id           TEXT    NOT NULL REFERENCES account(id),
  device_row_id        TEXT    NOT NULL REFERENCES device(id),
  token_hash           TEXT    NOT NULL UNIQUE,     -- HMAC-SHA256(pepper, token); khong luu token
  created_at           INTEGER NOT NULL,
  expires_at           INTEGER NOT NULL,            -- cuon chieu 30 ngay
  absolute_expires_at  INTEGER NOT NULL,            -- tran tuyet doi 90 ngay
  revoked_at           INTEGER,
  revoke_reason        TEXT
);

CREATE TABLE quota_cycle (
  account_id       TEXT    NOT NULL REFERENCES account(id),
  cycle_start      INTEGER NOT NULL,
  cycle_end        INTEGER NOT NULL,
  total_seconds    INTEGER NOT NULL,
  used_seconds     INTEGER NOT NULL,
  reserved_seconds INTEGER NOT NULL,
  PRIMARY KEY (account_id, cycle_start)
);

-- id cung la client_reference_id: "<ma mo tai khoan>:<ma mo phien>" (khong email, khong sub).
-- account_id khong co khoa ngoai: xoa tai khoan thi so cai con lai an danh (AC-B15.3).
CREATE TABLE lease (
  id                  TEXT    NOT NULL PRIMARY KEY,
  account_id          TEXT,
  device_id           TEXT,
  reserved_seconds    INTEGER NOT NULL,
  charged_seconds     INTEGER NOT NULL,
  provider_seconds    INTEGER NOT NULL,
  provisional_seconds INTEGER NOT NULL,
  reported_seconds    INTEGER NOT NULL,
  reconnect_count     INTEGER NOT NULL,
  state               TEXT    NOT NULL,             -- active | ended | expired
  end_reason          TEXT,
  backend             TEXT    NOT NULL,             -- simulated (khong co gia tri nao khac duoc cai dat)
  key_prefix          TEXT    NOT NULL,
  started_at          INTEGER NOT NULL,
  last_heartbeat_at   INTEGER,
  ended_at            INTEGER
);
CREATE INDEX lease_account_state ON lease (account_id, state);
CREATE INDEX lease_state ON lease (state);

CREATE TABLE usage_adjustment (
  id            TEXT    NOT NULL PRIMARY KEY,
  lease_id      TEXT    NOT NULL,
  delta_seconds INTEGER NOT NULL,
  source        TEXT    NOT NULL,                   -- hourly | nightly | manual | ttl
  created_at    INTEGER NOT NULL
);

-- Nonce do may chu phat o buoc start, dung mot lan, TTL 5 phut (ADR 15.2b).
CREATE TABLE auth_nonce (
  nonce      TEXT    NOT NULL PRIMARY KEY,
  expires_at INTEGER NOT NULL,
  used_at    INTEGER,
  account_id TEXT,                                  -- chi de nhan ra lan gui lai trong 60 giay (AC-B22.3); xoa cung tai khoan
  session_id TEXT
);

-- Ban bam co muoi cua sub va email, giu sau khi xoa de chan nhan dung thu lan 2 (AC-B04.2, AC-B23.3).
CREATE TABLE trial_ledger (
  hash       TEXT    NOT NULL PRIMARY KEY,
  kind       TEXT    NOT NULL,                      -- sub | email
  created_at INTEGER NOT NULL
);
