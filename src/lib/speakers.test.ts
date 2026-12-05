import { test } from "node:test";
import assert from "node:assert/strict";
import { chipLook, chipText, initials, nameProblem, normalizeName, otherNames, speakerName, MAX_NAME } from "./speakers.ts";

test("chipLook: nguoi 1-8 dac, 9-15 vien rong cung 8 sac, 16+ xam", () => {
  assert.deepEqual(chipLook(1), { slot: 0, outline: false, other: false });
  assert.deepEqual(chipLook(8), { slot: 7, outline: false, other: false });
  assert.deepEqual(chipLook(9), { slot: 0, outline: true, other: false });
  assert.deepEqual(chipLook(15), { slot: 6, outline: true, other: false });
  assert.deepEqual(chipLook(16), { slot: null, outline: false, other: true });
  assert.equal(chipLook(0).other, true);
  const seen = new Set<string>();
  for (let n = 1; n <= 15; n++) { const l = chipLook(n); seen.add(`${l.slot}/${l.outline}`); }
  assert.equal(seen.size, 15, "khong hai nguoi nao giong nhau");
});

test("normalizeName va initials", () => {
  assert.equal(normalizeName("  Ana   Silva \n"), "Ana Silva");
  assert.equal(initials("Ana Silva"), "AS");
  assert.equal(initials("joão pedro costa"), "JP");
  assert.equal(initials("Zoë"), "Z");
  assert.equal(initials("   "), "");
});

test("nameProblem: dai, trung (khong phan biet hoa thuong), ky tu dieu khien; rong hop le", () => {
  assert.equal(nameProblem("", ["Ana"]), null);
  assert.equal(nameProblem("x".repeat(MAX_NAME), []), null);
  assert.equal(nameProblem("x".repeat(MAX_NAME + 1), []), "too_long");
  assert.equal(nameProblem(" ana ", ["Ana", null]), "duplicate");
  assert.equal(nameProblem("Bo", ["Ana", null]), null);
  assert.equal(nameProblem("a\u0007b", []), "control");
});

test("speakerName va chipText", () => {
  const def = (n: number) => `Speaker ${n}`;
  const code = (n: number) => `S${n}`;
  assert.equal(speakerName({ ordinal: 3, displayName: null }, def), "Speaker 3");
  assert.equal(speakerName({ ordinal: 3, displayName: "Ana" }, def), "Ana");
  assert.equal(chipText({ ordinal: 3, displayName: null }, code), "S3");
  assert.equal(chipText({ ordinal: 3, displayName: "Ana Silva" }, code), "AS");
  assert.equal(chipText({ ordinal: 16, displayName: null }, code), "+");
});

test("otherNames bo nguoi dang doi ten", () => {
  const all = [
    { speakerKey: "a", streamTag: "mic", ordinal: 1, displayName: "Ana" },
    { speakerKey: "b", streamTag: "mic", ordinal: 2, displayName: null },
  ];
  assert.deepEqual(otherNames(all, "a"), [null]);
  assert.deepEqual(otherNames(all, "b"), ["Ana"]);
});
