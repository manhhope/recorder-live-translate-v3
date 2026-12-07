import { test } from "node:test";
import assert from "node:assert/strict";
import {
  candidates, distinctLabels, hasChip, lineMark, mergeTargets, resolveMerged, showManyVoicesHint, undoOpen, unavailableHint, visibleSuggestions,
  wouldCycle, UNDO_WINDOW_MS, type MergeInfo,
} from "./speakers.ts";

const sp = (key: string, ordinal: number, into: string | null = null) => ({ speakerKey: key, streamTag: "mix", ordinal, displayName: null, mergedIntoKey: into });

test("resolveMerged: theo chuoi A->B->C, khong gop thi giu nguyen, vong thi khong treo", () => {
  const a: MergeInfo[] = [{ speakerKey: "A", mergedIntoKey: "B" }, { speakerKey: "B", mergedIntoKey: "C" }, { speakerKey: "C" }, { speakerKey: "D" }];
  assert.equal(resolveMerged("A", a), "C");
  assert.equal(resolveMerged("B", a), "C");
  assert.equal(resolveMerged("D", a), "D");
  assert.equal(resolveMerged("Z", a), "Z", "khoa la khong co trong danh sach");
  const loop: MergeInfo[] = [{ speakerKey: "A", mergedIntoKey: "B" }, { speakerKey: "B", mergedIntoKey: "A" }];
  assert.equal(resolveMerged("A", loop), "A");
});

test("wouldCycle: gop vao chinh no hay gop nguoc chieu deu bi chan", () => {
  const all = [sp("A", 1, "B"), sp("B", 2), sp("C", 3)];
  assert.equal(wouldCycle("A", "A", all), true);
  assert.equal(wouldCycle("B", "A", all), true, "A da vao B, gop B vao A tao vong");
  assert.equal(wouldCycle("C", "A", all), false);
  assert.equal(wouldCycle("B", "C", all), false);
  assert.equal(wouldCycle("C", "B", all), false);
});

test("lineMark: dong da sua khong bao gio hien dau doan; bit doan nao cung hien", () => {
  assert.equal(lineMark({ speakerKey: "A", speakerGuess: 0 }), "none");
  assert.equal(lineMark({ speakerKey: "A" }), "none");
  for (const g of [1, 2, 4, 5, 7]) assert.equal(lineMark({ speakerKey: "A", speakerGuess: g }), "guess");
  assert.equal(lineMark({ speakerKey: "A", speakerGuess: 7, speakerEdited: true }), "edited");
  assert.equal(lineMark({ speakerKey: "A", speakerEdited: true }), "edited");
});

test("hasChip: dong khong co nhan thi khong co chip", () => {
  assert.equal(hasChip({ speakerKey: null }), false);
  assert.equal(hasChip({}), false);
  assert.equal(hasChip({ speakerKey: "mix:0:1" }), true);
});

test("goi y nhieu giong: dem nhan sau khi gop, tu 5 tro len", () => {
  const all = ["A", "B", "C", "D", "E"].map((k, i) => sp(k, i + 1));
  const lines = all.map(s => ({ speakerKey: s.speakerKey }));
  assert.equal(distinctLabels(lines, all), 5);
  assert.equal(showManyVoicesHint(lines, all), true);
  assert.equal(showManyVoicesHint(lines.slice(0, 4), all), false);
  const merged = [...all.slice(0, 4), sp("E", 5, "A")];
  assert.equal(showManyVoicesHint(lines, merged), false, "gop E vao A con 4 giong");
  assert.equal(showManyVoicesHint([{ speakerKey: null }, {}], all), false);
});

test("goi y khong co nhan: can du 30 giay va khong dong nao co nhan", () => {
  const l = (offsetMs: number, speakerKey: string | null = null) => ({ offsetMs, speakerKey });
  assert.equal(unavailableHint([], 99_000), false);
  assert.equal(unavailableHint([l(0), l(10_000)], 29_999), false);
  assert.equal(unavailableHint([l(0), l(10_000)], 30_000), true);
  assert.equal(unavailableHint([l(0), l(10_000, "A")], 90_000), false, "co mot nhan la khong hien");
});

test("ung vien: bo nguoi hien tai va nguoi da bi gop; muc tieu gop bo cac nguoi tao vong", () => {
  const all = [sp("A", 1), sp("B", 2), sp("C", 3, "B"), sp("D", 4)];
  assert.deepEqual(candidates(all, "A").map(s => s.speakerKey), ["B", "D"]);
  assert.deepEqual(candidates(all, null).map(s => s.speakerKey), ["A", "B", "D"]);
  assert.deepEqual(mergeTargets(all, "B").map(s => s.speakerKey), ["A", "D"], "khong gop B vao C vi C da vao B");
  assert.deepEqual(mergeTargets(all, "A").map(s => s.speakerKey), ["B", "D"]);
});

test("cua so hoan tac: it nhat 8 giay", () => {
  assert.equal(UNDO_WINDOW_MS >= 8000, true);
  assert.equal(undoOpen(1000, 8999), true);
  assert.equal(undoOpen(1000, 1000 + UNDO_WINDOW_MS), false);
});

test("goi y gop: bo cap co nhan da gop hoac khong con", () => {
  const all = [sp("A", 1), sp("B", 2), sp("C", 3, "A")];
  const sug = [{ fromKey: "A", intoKey: "B" }, { fromKey: "C", intoKey: "B" }, { fromKey: "X", intoKey: "B" }];
  assert.deepEqual(visibleSuggestions(sug, all), [{ fromKey: "A", intoKey: "B" }]);
});

import { speakerErrKey } from "./speakers.ts";
test("speakerErrKey: ma loi backend sang khoa chuoi", () => {
  assert.equal(speakerErrKey("speaker_merge_cycle"), "spk.merge.cycle");
  assert.equal(speakerErrKey("speaker_merge_self"), "spk.merge.cycle");
  assert.equal(speakerErrKey("speaker_name_duplicate"), "spk.rename.dup");
  assert.equal(speakerErrKey({ message: "speaker_name_invalid" }), "spk.rename.long");
  assert.equal(speakerErrKey("store_error"), "err.generic");
  assert.equal(speakerErrKey(undefined), "err.generic");
});
