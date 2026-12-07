import test from "node:test";
import assert from "node:assert/strict";
import { classifyKeyTest, FIRST_RUN_KEY, isFirstRunDone, markFirstRunDone, normalizeKey, shouldShowFirstRun } from "./first-run.ts";

const mem = () => { const m = new Map<string, string>(); return { getItem: (k: string) => m.get(k) ?? null, setItem: (k: string, v: string) => void m.set(k, v), m }; };

test("shouldShowFirstRun: chi khi chua xong va chua co khoa", () => {
  assert.equal(shouldShowFirstRun(false, false), true);
  assert.equal(shouldShowFirstRun(true, false), false);
  assert.equal(shouldShowFirstRun(false, true), false); // nguoi dung cu da co khoa
  assert.equal(shouldShowFirstRun(true, true), false);
});

test("danh dau da xong lam kho khoa luu tru dung", () => {
  const s = mem();
  assert.equal(isFirstRunDone(s), false);
  markFirstRunDone(s);
  assert.equal(s.m.get(FIRST_RUN_KEY), "1");
  assert.equal(isFirstRunDone(s), true);
});

test("normalizeKey bo khoang trang, rong thi null", () => {
  assert.equal(normalizeKey("  abc 123\n"), "abc123");
  assert.equal(normalizeKey("   "), null);
});

test("classifyKeyTest: auth=bad, mang=offline, quota van la khoa tot", () => {
  assert.equal(classifyKeyTest(null), "ok");
  assert.equal(classifyKeyTest("quota"), "ok");
  assert.equal(classifyKeyTest("auth"), "bad");
  assert.equal(classifyKeyTest("network"), "offline");
  assert.equal(classifyKeyTest("timeout"), "offline");
  assert.equal(classifyKeyTest("internal"), "other");
});
