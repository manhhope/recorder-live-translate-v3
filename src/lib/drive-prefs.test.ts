import test from "node:test";
import assert from "node:assert/strict";
import { DRIVE_PREFS_KEY, loadShareSpeakerNames, saveShareSpeakerNames } from "./drive-prefs.ts";

const mem = () => { const m = new Map<string, string>(); return { getItem: (k: string) => m.get(k) ?? null, setItem: (k: string, v: string) => void m.set(k, v), m }; };

test("default is OFF: nothing stored means speaker names stay off Drive", () => {
  assert.equal(loadShareSpeakerNames(mem()), false);
  assert.equal(loadShareSpeakerNames(null), false);
});

test("save then load round-trips both values", () => {
  const s = mem();
  assert.equal(saveShareSpeakerNames(true, s), true);
  assert.equal(loadShareSpeakerNames(s), true);
  saveShareSpeakerNames(false, s);
  assert.equal(loadShareSpeakerNames(s), false);
  assert.ok(s.m.has(DRIVE_PREFS_KEY));
});

test("corrupt or non-boolean-true values fall back to OFF", () => {
  for (const v of ["{not json", "null", "[]", '{"shareSpeakerNames":"true"}', '{"shareSpeakerNames":1}', "{}"]) {
    const s = mem();
    s.setItem(DRIVE_PREFS_KEY, v);
    assert.equal(loadShareSpeakerNames(s), false, v);
  }
});

test("a store that throws never turns the switch ON", () => {
  const bad = { getItem: () => { throw new Error("x"); }, setItem: () => { throw new Error("x"); } };
  assert.equal(loadShareSpeakerNames(bad), false);
  assert.equal(saveShareSpeakerNames(true, bad), false);
});
