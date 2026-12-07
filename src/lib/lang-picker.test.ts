import { test } from "node:test";
import assert from "node:assert/strict";
import { UI_LANGS, uiLangOf, moveIndex } from "./lang-picker.ts";

test("dung 3 lua chon theo thu tu en, vi, pt-PT voi co gb, vn, pt (AC-CL-01)", () => {
  assert.deepEqual(UI_LANGS.map(l => l.code), ["en", "vi", "pt-PT"]);
  assert.deepEqual(UI_LANGS.map(l => l.flag), ["gb", "vn", "pt"]);
  assert.equal(new Set(UI_LANGS.map(l => l.nameKey)).size, 3);
});

test("uiLangOf: ma la hoac rong ve en", () => {
  assert.equal(uiLangOf("vi").code, "vi");
  assert.equal(uiLangOf("pt-PT").flag, "pt");
  assert.equal(uiLangOf("fr").code, "en");
  assert.equal(uiLangOf(null).code, "en");
  assert.equal(uiLangOf(undefined).code, "en");
});

test("moveIndex: mui ten, Home, End; dung o hai dau, khong quay vong; phim khac ve null", () => {
  assert.equal(moveIndex(0, "ArrowRight", 3), 1);
  assert.equal(moveIndex(1, "ArrowDown", 3), 2);
  assert.equal(moveIndex(2, "ArrowRight", 3), 2);
  assert.equal(moveIndex(2, "ArrowLeft", 3), 1);
  assert.equal(moveIndex(1, "ArrowUp", 3), 0);
  assert.equal(moveIndex(0, "ArrowLeft", 3), 0);
  assert.equal(moveIndex(1, "Home", 3), 0);
  assert.equal(moveIndex(0, "End", 3), 2);
  assert.equal(moveIndex(1, "a", 3), null);
  assert.equal(moveIndex(1, "Enter", 3), null);
});
