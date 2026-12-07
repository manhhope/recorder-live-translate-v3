import { test } from "node:test";
import assert from "node:assert/strict";
import { chipErrKey, chipNameDup, localIssues } from "./chip-ui.ts";

test("chipErrKey: chap nhan ma co tien to chip_ va ma la ve thong bao chung", () => {
  assert.equal(chipErrKey("chip_name_dup"), "set.ai.chip.err.name_dup");
  assert.equal(chipErrKey("limit_reached"), "set.ai.chip.err.limit_reached");
  assert.equal(chipErrKey("chip_limit_reached"), "set.ai.chip.err.limit_reached");
  assert.equal(chipErrKey("xyz"), "set.ai.chip.err.generic");
});

test("chipNameDup: khong phan biet hoa thuong, bo qua chinh no, gop khoang trang", () => {
  const o = [{ id: 1, name: "Summarise" }, { id: 2, name: "Explain" }];
  assert.equal(chipNameDup("  summarise ", null, o), true);
  assert.equal(chipNameDup("Summarise", 1, o), false);
  assert.equal(chipNameDup("", null, o), false);
  assert.equal(chipNameDup("Explain  it", null, [{ id: 3, name: "explain it" }]), true);
});

test("localIssues: ten 1/24/25, prompt 1000/1001/rong, khung 0/120/121/-1", () => {
  const codes = (n: string, p: string, w: number) => localIssues(n, p, w).map(i => i.code);
  assert.deepEqual(codes("a", "x", 0), []);
  assert.deepEqual(codes("a".repeat(24), "x".repeat(1000), 120), []);
  assert.deepEqual(codes("a".repeat(25), "x", 0), ["name_long"]);
  assert.deepEqual(codes("   ", "x", 0), ["name_empty"]);
  assert.deepEqual(codes("a", "x".repeat(1001), 0), ["prompt_long"]);
  assert.deepEqual(codes("a", "  ", 0), ["prompt_empty"]);
  assert.deepEqual(codes("a", "x", 121), ["window_range"]);
  assert.deepEqual(codes("a", "x", -1), ["window_range"]);
  assert.deepEqual(codes("a", "x", 1.5), ["window_range"]);
});
