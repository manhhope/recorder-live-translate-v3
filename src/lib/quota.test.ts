import test from "node:test";
import assert from "node:assert/strict";
import { leftPct, parseBudgetUsd, quotaState, type QuotaDto } from "./quota.ts";

const mk = (budget: number | null, left: number | null, over: Partial<QuotaDto> = {}): QuotaDto => ({
  budgetMicros: budget, usedMicros: budget !== null && left !== null ? budget - left : 0, leftMicros: left,
  source: "soniox", basis: "estimate", readAt: "2026-12-06T10:00:00Z", stale: false, reason: null, ...over,
});
const B = 10_000_000; // 10 USD

test("chua dat ngan sach: nodata (hoac load khi dang doc lan dau)", () => {
  assert.equal(quotaState(mk(null, null), false, false), "nodata");
  assert.equal(quotaState(null, true, false), "load");
  assert.equal(quotaState(null, false, true), "err");
});

test("nguong 20% va 5%: bien chinh xac", () => {
  assert.equal(quotaState(mk(B, 2_000_000), false, false), "ok"); // dung 20% van binh thuong
  assert.equal(quotaState(mk(B, 1_999_999), false, false), "low"); // duoi 20%
  assert.equal(quotaState(mk(B, 500_000), false, false), "low"); // dung 5% van la low
  assert.equal(quotaState(mk(B, 499_999), false, false), "crit"); // duoi 5%
  assert.equal(quotaState(mk(B, 1), false, false), "crit");
  assert.equal(quotaState(mk(B, 0), false, false), "out");
  assert.equal(quotaState(mk(B, -300), false, false), "out"); // dung vuot ngan sach
});

test("loi lan doc moi: giu so cu o trang thai err, nhung het tien van la out", () => {
  assert.equal(quotaState(mk(B, 6_000_000), false, true), "err");
  assert.equal(quotaState(mk(B, 6_000_000, { stale: true }), false, false), "err");
  assert.equal(quotaState(mk(B, 0), false, true), "out");
});

test("leftPct: kep 0..100, null khi khong co ngan sach", () => {
  assert.equal(leftPct(mk(B, 6_300_000)), 63);
  assert.equal(leftPct(mk(B, -5)), 0);
  assert.equal(leftPct(mk(B, B * 2)), 100);
  assert.equal(leftPct(mk(null, null)), null);
  assert.equal(leftPct(null), null);
});

test("parseBudgetUsd: chap dau phay, tu choi am/chu/qua lon", () => {
  assert.equal(parseBudgetUsd("12"), 12_000_000);
  assert.equal(parseBudgetUsd(" 12,5 "), 12_500_000);
  assert.equal(parseBudgetUsd("0"), 0);
  assert.equal(parseBudgetUsd("-1"), null);
  assert.equal(parseBudgetUsd("abc"), null);
  assert.equal(parseBudgetUsd("1.234"), null);
  assert.equal(parseBudgetUsd("1000000"), null);
  assert.equal(parseBudgetUsd(""), null);
});
