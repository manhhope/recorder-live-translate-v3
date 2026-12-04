import test from "node:test";
import assert from "node:assert/strict";
import { clampSegment, SEGMENT_DEFAULTS } from "./segment-prefs.ts";

test("defaults follow the spec: 70 words, 10 seconds pause, 60 seconds cap", () => {
  assert.deepEqual(SEGMENT_DEFAULTS, { mergeEnabled: true, pauseSeconds: 10, maxWords: 70, maxDurationSeconds: 60 });
});

test("pause is 1-30 whole seconds", () => {
  assert.equal(clampSegment("pauseSeconds", 0), 1);
  assert.equal(clampSegment("pauseSeconds", 31), 30);
  assert.equal(clampSegment("pauseSeconds", 4.4), 4);
});

test("max words is 30-120 in steps of 5, duration 20-120 in steps of 5", () => {
  assert.equal(clampSegment("maxWords", 25), 30);
  assert.equal(clampSegment("maxWords", 72), 70);
  assert.equal(clampSegment("maxWords", 500), 120);
  assert.equal(clampSegment("maxDurationSeconds", 10), 20);
  assert.equal(clampSegment("maxDurationSeconds", 63), 65);
});

test("a value that is not a number falls back to the default", () => {
  assert.equal(clampSegment("maxWords", Number.NaN), 70);
  assert.equal(clampSegment("pauseSeconds", Number.POSITIVE_INFINITY), 10);
});
