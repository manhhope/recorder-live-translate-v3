import test from "node:test";
import assert from "node:assert/strict";
import { INTRO_MS, OPACITY_MAX, OPACITY_STEP, backgroundCss, colorError, MAX_LINES, mergeSnapshot, MODES, rowsFor, rowsForLines, toolbarVisible, upsertLine } from "./model.ts";

const line = { source: "Hello", translation: "Ola" };

test("bilingual shows source then translation", () => {
  assert.deepEqual(rowsFor("bilingual", line).map(r => r.kind), ["source", "translation"]);
});

test("single modes show exactly one row", () => {
  assert.deepEqual(rowsFor("translation_only", line), [{ kind: "translation", text: "Ola" }]);
  assert.deepEqual(rowsFor("source_only", line), [{ kind: "source", text: "Hello" }]);
});

test("empty parts and missing line produce no rows", () => {
  assert.deepEqual(rowsFor("bilingual", null), []);
  assert.deepEqual(rowsFor("bilingual", { source: "Hi", translation: "  " }).map(r => r.kind), ["source"]);
});

test("color error codes map to i18n keys", () => {
  assert.deepEqual(colorError("invalid"), { key: "sub.color.err.invalid" });
  assert.deepEqual(colorError("low_contrast:2.3"), { key: "sub.color.err.contrast", values: { ratio: "2.3" } });
});

test("background alpha follows opacity and clamps to 0..28 so alpha never drops below 0.72", () => {
  assert.equal(OPACITY_MAX, 28);
  assert.equal(backgroundCss(0), "rgba(16, 20, 24, 1.00)");
  assert.equal(backgroundCss(20), "rgba(16, 20, 24, 0.80)");
  assert.equal(backgroundCss(28), "rgba(16, 20, 24, 0.72)");
  // Gia tri cu da luu (toi 80) hoac rac: van khong nhat hon 0,72.
  for (const v of [29, 40, 80, 150]) assert.equal(backgroundCss(v), "rgba(16, 20, 24, 0.72)", String(v));
  assert.equal(backgroundCss(-5), "rgba(16, 20, 24, 1.00)");
  for (let v = -10; v <= 200; v++) {
    const a = Number(backgroundCss(v).match(/, ([\d.]+)\)$/)![1]);
    assert.ok(a >= 0.72 && a <= 1, `alpha ${a} @ ${v}`);
  }
});

test("the slider range (0..OPACITY_MAX step OPACITY_STEP) reaches the ceiling exactly", () => {
  assert.equal(OPACITY_MAX % OPACITY_STEP, 0);
});

test("design token ghi 0,72 la nguong: OPACITY_MAX khop tokens-v3.css", async () => {
  const { readFileSync } = await import("node:fs");
  const css = readFileSync(new URL("../styles/tokens-v3.css", import.meta.url), "utf8");
  assert.match(css, /Khong ha alpha nen duoi 0,72/);
  assert.match(css, /--rlt-capbg: rgba\(16, 16, 18, 0\.72\)/);
  assert.equal(1 - OPACITY_MAX / 100, 0.72);
});

test("modes list matches the three backend values", () => {
  assert.deepEqual(MODES.map(m => m.mode), ["bilingual", "translation_only", "source_only"]);
});

const fl = (id: number, s: string, t: string | null = null) => ({ captionLineId: id, sourceText: s, translatedText: t });

test("upsertLine replaces the same id in place and appends new ids", () => {
  const a = [fl(1, "he"), fl(2, "x")];
  const b = upsertLine(a, fl(1, "hello", "ola"));
  assert.deepEqual(b.map(l => l.sourceText), ["hello", "x"]);
  assert.equal(a[0].sourceText, "he", "input untouched");
  assert.deepEqual(upsertLine(b, fl(3, "y")).map(l => l.captionLineId), [1, 2, 3]);
});

test("upsertLine keeps only the latest MAX_LINES", () => {
  let l: ReturnType<typeof fl>[] = [];
  for (let i = 0; i < MAX_LINES + 5; i++) l = upsertLine(l, fl(i, "t"));
  assert.equal(l.length, MAX_LINES);
  assert.equal(l[0].captionLineId, 5);
});

test("mergeSnapshot: snapshot replays old lines, live event wins for the same id, newer ids stay at the end", () => {
  const live = [fl(2, "two-final", "dois"), fl(4, "four")];
  const snap = [fl(1, "one"), fl(2, "two-interim"), fl(3, "three")];
  const m = mergeSnapshot(live, snap);
  assert.deepEqual(m.map(l => l.captionLineId), [1, 2, 3, 4]);
  assert.equal(m[1].sourceText, "two-final");
});

test("mergeSnapshot with empty sides", () => {
  assert.deepEqual(mergeSnapshot([], [fl(1, "a")]).length, 1);
  assert.deepEqual(mergeSnapshot([fl(1, "a")], []).length, 1);
  assert.deepEqual(mergeSnapshot([], []), []);
});

test("rowsForLines flattens every line by mode and drops empty parts", () => {
  const ls = [fl(1, "Hello", "Ola"), fl(2, "Bye", null)];
  assert.deepEqual(rowsForLines("bilingual", ls).map(r => r.text), ["Hello", "Ola", "Bye"]);
  assert.deepEqual(rowsForLines("translation_only", ls).map(r => r.text), ["Ola"]);
  assert.deepEqual(rowsForLines("source_only", []), []);
});

test("toolbarVisible is true when any of hover, rust hover, focus or open menu holds", () => {
  assert.equal(toolbarVisible(false, false, false, false), false);
  for (const i of [0, 1, 2, 3]) { const a = [false, false, false, false]; a[i] = true; assert.equal(toolbarVisible(a[0], a[1], a[2], a[3]), true); }
});

test("liveRows: interim text is flagged live, dim by flag, provisional translation ends with ...", async () => {
  const { liveRows } = await import("./model.ts");
  assert.deepEqual(liveRows("bilingual", { source: "Hello wor", translation: "Ola" }), [
    { kind: "source", text: "Hello wor", live: true },
    { kind: "translation", text: "Ola...", live: true },
  ]);
  assert.deepEqual(liveRows("translation_only", { source: "Hello", translation: "" }), []);
  assert.deepEqual(liveRows("source_only", null), []);
});

test("toolbar intro: visible for the first INTRO_MS even with no hover, and the other four inputs still work", () => {
  assert.equal(INTRO_MS, 3000);
  assert.equal(toolbarVisible(false, false, false, false, true), true);
  assert.equal(toolbarVisible(false, false, false, false, false), false);
  assert.equal(toolbarVisible(false, false, false, false), false, "intro mac dinh tat");
});
