-- rlt-account-server, migration 0002: chong quen tat phien, lop 3 (spec-chong-quen-tat-phien QT07 den QT10) va ADR-26 muc 19.
-- KHONG co cot nao cho khoa lease, am thanh, ban dich hay noi dung hop.

-- So giay da duoc ghi vao so ngay/thang cua lease nay (de moi nhip tim chi cong PHAN CHENH, AC-QT07.1),
-- so giay vuot han muc (AC-QT07.6), han muc da quyet dinh phan giu cho (de dat ly do ket thuc), phien duoc noi lai.
ALTER TABLE lease ADD COLUMN accounted_seconds   INTEGER NOT NULL DEFAULT 0;
ALTER TABLE lease ADD COLUMN over_quota_seconds  INTEGER NOT NULL DEFAULT 0;
ALTER TABLE lease ADD COLUMN limit_kind          TEXT    NOT NULL DEFAULT 'lmax';  -- lmax | trial | plan | day | month
ALTER TABLE lease ADD COLUMN resume_of           TEXT;                              -- lease cu duoc noi lai (muc 19.4)

-- Cap so UTC theo ngay: thang tinh bang tong cac ngay cua thang. Khong luu gio, khong luu noi dung.
-- Xoa cung tai khoan (AC-B15.3).
CREATE TABLE usage_day (
  account_id   TEXT    NOT NULL,
  day          INTEGER NOT NULL,                -- so ngay ke tu 1970-01-01 UTC
  seconds      INTEGER NOT NULL,
  over_seconds INTEGER NOT NULL DEFAULT 0,      -- giay dung khi da vuot han muc (cho bao cao hang ngay)
  PRIMARY KEY (account_id, day)
);

-- Tai khoan nao cham tran ngay/thang vao ngay nao (de dem trong bao cao hang ngay, AC-QT07.6).
CREATE TABLE cap_hit (
  account_id TEXT    NOT NULL,
  day        INTEGER NOT NULL,
  kind       TEXT    NOT NULL,                  -- day | month
  at         INTEGER NOT NULL,
  PRIMARY KEY (account_id, day, kind)
);

-- Cau hinh nong (AC-QT10.1): doc moi yeu cau, nen doi co hieu luc ngay (<= 60 giay).
-- `value` giu nguyen chuoi de gia tri hong (am, khong phai so) roi ve MAC DINH, khong bao gio "khong gioi han" (AC-QT07.5).
CREATE TABLE cap_config (
  key        TEXT    NOT NULL PRIMARY KEY,      -- cap_day_seconds | cap_month_seconds | cap_warn_ratio
  value      TEXT    NOT NULL,
  updated_at INTEGER NOT NULL
);

-- Ngoai le theo tai khoan (AC-QT10.3). NULL = khong ghi de gia tri do.
CREATE TABLE cap_override (
  account_id        TEXT    NOT NULL PRIMARY KEY,
  cap_day_seconds   INTEGER,
  cap_month_seconds INTEGER,
  updated_at        INTEGER NOT NULL
);

-- Nhat ky doi han muc (AC-QT10.4): ai, luc nao, gia tri cu va moi. `scope` la 'global' hoac ma mo cua tai khoan.
CREATE TABLE cap_audit (
  id        TEXT    NOT NULL PRIMARY KEY,
  at        INTEGER NOT NULL,
  actor     TEXT    NOT NULL,
  scope     TEXT    NOT NULL,
  key       TEXT    NOT NULL,
  old_value TEXT,
  new_value TEXT
);

-- request_id bat bien cho /lease va /renew (ADR muc 19.1). KHONG luu khoa: gui lai thi khoa duoc giu o bo nho
-- (neu con) hoac cap khoa gia moi, nhung phan giu cho khong bao gio bi cong hai lan.
CREATE TABLE lease_request (
  account_id     TEXT    NOT NULL,
  request_id     TEXT    NOT NULL,
  kind           TEXT    NOT NULL,              -- start | renew | resume
  lease_id       TEXT    NOT NULL,
  reserved_added INTEGER NOT NULL,
  expires_in     INTEGER NOT NULL,
  created_at     INTEGER NOT NULL,
  PRIMARY KEY (account_id, request_id)
);
CREATE INDEX lease_request_created ON lease_request (account_id, created_at);
