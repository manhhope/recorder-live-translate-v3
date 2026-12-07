import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { csvFileName, csvSummary, GLOSSARY_ERROR_CODES, linesToText, lineNumbers, matchPercent, pinsLeft, scopeArg } from "./glossary-ui.ts";

const loc = (n: string): Record<string, string> => JSON.parse(fs.readFileSync(path.join(import.meta.dirname, "..", "locales", n), "utf8"));
const en = loc("en.json");
const pt = loc("pt-PT.json");
// Chi gom ky tu chi co o tieng Viet (khong trung chu co dau cua tieng Bo Dao Nha nhu a~, e', o^).
const VI = /[\u0103\u0111\u01a1\u01b0\u1ea3\u1ea1\u1eb1\u1eaf\u1eb3\u1eb5\u1eb7\u1ea7\u1ea5\u1ea9\u1eab\u1ead\u1eb9\u1ebb\u1ebd\u1ec1\u1ebf\u1ec3\u1ec5\u1ec7\u1ec9\u1ecb\u1ecd\u1ecf\u1ed3\u1ed1\u1ed5\u1ed7\u1ed9\u1edd\u1edb\u1edf\u1ee1\u1ee3\u1ee5\u1ee7\u1eeb\u1ee9\u1eed\u1eef\u1ef1\u1ef3\u1ef7\u1ef9\u1ef5\u0102\u0110\u01a0\u01af]/;

test("scopeArg dung dang Tauri cho tung pham vi", () => {
  assert.deepEqual(scopeArg("global"), { kind: "global" });
  assert.deepEqual(scopeArg(7), { kind: "project", projectId: 7 });
  assert.deepEqual(scopeArg("meeting"), { kind: "meeting", sessionId: null });
  assert.deepEqual(scopeArg("meeting", "abc"), { kind: "meeting", sessionId: "abc" });
});

test("ten tep xuat khong chua ky tu la va khong rong", () => {
  assert.equal(csvFileName("Porto 2026!"), "glossary-porto-2026.csv");
  assert.equal(csvFileName("../../etc/passwd"), "glossary-etc-passwd.csv");
  assert.equal(csvFileName("???"), "glossary-export.csv");
  assert.ok(csvFileName("x".repeat(500)).length < 60);
});

test("bao cao CSV: dem va cat danh sach dong", () => {
  const s = csvSummary({ imported: 3, duplicateLines: [2], invalidLines: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12] });
  assert.deepEqual([s.imported, s.duplicates, s.invalid], [3, 1, 12]);
  assert.equal(s.invalidList, "1, 2, 3, 4, 5, 6, 7, 8, 9, 10, ...");
  assert.equal(lineNumbers([4, 5]), "4, 5");
});

test("phan tram khop va danh sach dong de sao chep", () => {
  assert.equal(matchPercent(0, 0), null);
  assert.equal(matchPercent(4, 3), 75);
  assert.equal(pinsLeft(50), 0);
  assert.equal(pinsLeft(12), 38);
  const t = linesToText([{ captionLineId: 1, seq: 3, offsetMs: 65_000, sourceText: "the port", translatedText: "o cais" }]);
  assert.equal(t, "#3 [01:05] the port | o cais");
});

test("moi ma loi thuat ngu co chuoi err.* o en va pt-PT", () => {
  for (const c of GLOSSARY_ERROR_CODES) {
    const k = "err." + c.replace(/_/g, "");
    assert.ok(en[k], `en thieu ${k}`);
    assert.ok(pt[k], `pt-PT thieu ${k}`);
  }
});

test("moi khoa n7.* co du en va pt-PT, khong ky tu tieng Viet, khong hua 'luon/always/garantido'", () => {
  const keys = Object.keys(en).filter(k => k.startsWith("n7."));
  assert.ok(keys.length >= 45, `chi co ${keys.length} khoa n7`);
  for (const k of keys) {
    assert.ok(pt[k], `pt-PT thieu ${k}`);
    assert.ok(!VI.test(en[k]) && !VI.test(pt[k]), `${k} co ky tu tieng Viet`);
    assert.ok(!/\balways\b|\bgarantido\b|\bluon\b/i.test(en[k] + " " + pt[k]), `${k} hua qua muc`);
  }
  for (const k of Object.keys(pt).filter(k => k.startsWith("n7."))) assert.ok(en[k], `en thieu ${k}`);
});

test("chuoi co tham so giu dung ten tham so o ca hai ngon ngu", () => {
  const ph = (s: string) => [...s.matchAll(/\{(\w+)\}/g)].map(m => m[1]).sort().join(",");
  for (const k of Object.keys(en).filter(k => k.startsWith("n7."))) assert.equal(ph(en[k]), ph(pt[k]), k);
});
