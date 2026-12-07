import test from "node:test";
import assert from "node:assert/strict";
import { bytesShort, canContinue, diskBanner, formatBytes } from "./disk.ts";

test("formatBytes: he thap phan, dau thap phan theo ngon ngu", () => {
  assert.equal(formatBytes(0), "0 B");
  assert.equal(formatBytes(38_000_000), "38 MB");
  assert.equal(formatBytes(1_200_000_000), "1.2 GB");
  assert.equal(formatBytes(1_200_000_000, ","), "1,2 GB");
  assert.equal(formatBytes(500_000_000), "500 MB");
  assert.equal(formatBytes(null), "?");
  assert.equal(formatBytes(-1), "?");
});

test("diskBanner: dang tam dung thang canh bao thap", () => {
  assert.equal(diskBanner(null, false), "none");
  assert.equal(diskBanner({ low: false }, false), "none");
  assert.equal(diskBanner({ low: true }, false), "low");
  assert.equal(diskBanner({ low: true }, true), "full");
  assert.equal(diskBanner(null, true), "full");
});

test("canContinue: chi khi free >= nguong tiep tuc (200 MB), khong biet thi khong", () => {
  const th = { resumeAtBytes: 200_000_000 };
  assert.equal(canContinue({ ...th, freeBytes: 199_999_999 }), false);
  assert.equal(canContinue({ ...th, freeBytes: 200_000_000 }), true);
  assert.equal(canContinue({ ...th, freeBytes: null }), false);
  assert.equal(canContinue(null), false);
  assert.equal(bytesShort({ ...th, freeBytes: 120_000_000 }), 80_000_000);
  assert.equal(bytesShort({ ...th, freeBytes: 300_000_000 }), 0);
  assert.equal(bytesShort({ ...th, freeBytes: null }), 0);
});
