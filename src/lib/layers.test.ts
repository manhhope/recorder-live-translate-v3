import { test } from "node:test";
import assert from "node:assert/strict";
import { handleEscape, layerIds, pushLayer, type EscEvent } from "./layers.svelte.ts";

const key = (k: string, isComposing = false) => {
  const log = { prevented: 0, stopped: 0 };
  const e: EscEvent = { key: k, isComposing, preventDefault: () => { log.prevented++; }, stopPropagation: () => { log.stopped++; } };
  return { e, log };
};

test("mot Esc dong dung lop tren cung, Esc tiep theo dong lop ke duoi", () => {
  const closed: string[] = [];
  const a = pushLayer("a", () => closed.push("a"));
  const b = pushLayer("b", () => closed.push("b"));
  assert.deepEqual(layerIds(), ["a", "b"]);
  const x = key("Escape");
  assert.equal(handleEscape(x.e), true);
  assert.deepEqual(closed, ["b"]);
  assert.deepEqual([x.log.prevented, x.log.stopped], [1, 1]);
  assert.equal(handleEscape(key("Escape").e), true);
  assert.deepEqual(closed, ["b", "a"]);
  assert.deepEqual(layerIds(), []);
  a(); b();
});

test("khong co lop thi Esc di tiep (khong preventDefault, khong stopPropagation)", () => {
  const x = key("Escape");
  assert.equal(handleEscape(x.e), false);
  assert.deepEqual([x.log.prevented, x.log.stopped], [0, 0]);
});

test("dang go IME (isComposing) thi Esc khong dong lop nao", () => {
  let closed = 0;
  const off = pushLayer("a", () => closed++);
  const x = key("Escape", true);
  assert.equal(handleEscape(x.e), false);
  assert.equal(closed, 0);
  assert.deepEqual([x.log.prevented, x.log.stopped], [0, 0]);
  assert.deepEqual(layerIds(), ["a"]);
  off();
});

test("phim khac Esc bi bo qua", () => {
  const off = pushLayer("a", () => assert.fail("khong duoc dong"));
  assert.equal(handleEscape(key("Enter").e), false);
  off();
});

test("go lop bang ham tra ve; goi hai lan khong xoa nham lop khac cung id", () => {
  const off1 = pushLayer("same", () => {});
  const off2 = pushLayer("same", () => {});
  off1(); off1();
  assert.deepEqual(layerIds(), ["same"]);
  off2();
  assert.deepEqual(layerIds(), []);
});

test("lop tu go minh khi dong khong bi go hai lan", () => {
  let off = () => {};
  off = pushLayer("self", () => off());
  assert.equal(handleEscape(key("Escape").e), true);
  assert.deepEqual(layerIds(), []);
});
