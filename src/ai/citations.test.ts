import { test } from "node:test";
import assert from "node:assert/strict";
import { parseCiteLabel, splitCitations } from "./citations.ts";

test("parseCiteLabel: trang, slide, tieu de, chi tai lieu", () => {
  assert.deepEqual(parseCiteLabel("D2 p.3"), { doc: 2, anchor: "p:3" });
  assert.deepEqual(parseCiteLabel("D1 slide 5"), { doc: 1, anchor: "s:5" });
  assert.deepEqual(parseCiteLabel("D3 §Ke hoach"), { doc: 3, anchor: "h:Ke hoach" });
  assert.deepEqual(parseCiteLabel("D1"), { doc: 1, anchor: null });
  assert.equal(parseCiteLabel("D0 p.1"), null);
  assert.equal(parseCiteLabel("X1 p.1"), null);
});

test("splitCitations: chi nhan trong doc_refs thanh chip", () => {
  const parts = splitCitations("Doanh thu tang [D1 p.3] va [D2 slide 5], con [D9 p.1] thi khong.", ["D1 p.3", "D2 slide 5"]);
  assert.equal(parts.filter(p => p.kind === "chip").length, 2);
  assert.deepEqual(parts[1], { kind: "chip", label: "D1 p.3", doc: 1, anchor: "p:3" });
  const text = parts.map(p => (p.kind === "text" ? p.text : `[${p.label}]`)).join("");
  assert.equal(text, "Doanh thu tang [D1 p.3] va [D2 slide 5], con [D9 p.1] thi khong.");
});

test("splitCitations: khong co doc_refs thi la mot doan chu", () => {
  assert.deepEqual(splitCitations("a [D1 p.3] b", []), [{ kind: "text", text: "a [D1 p.3] b" }]);
  assert.deepEqual(splitCitations("a [D1 p.3] b", null), [{ kind: "text", text: "a [D1 p.3] b" }]);
});

test("splitCitations: nhan tieu de co dau va chip o dau/cuoi", () => {
  const parts = splitCitations("[D1 §Muc tieu] ket thuc [D1 p.2]", ["D1 §Muc tieu", "D1 p.2"]);
  assert.equal(parts.length, 3);
  assert.equal(parts[0].kind, "chip");
  assert.equal(parts[2].kind, "chip");
});

test("splitCitations: lien ket va anh markdown khong bao gio thanh chip", () => {
  const t = "![x](http://evil/x.png) [D1 p.3](http://evil)";
  const parts = splitCitations(t, ["D1 p.3"]);
  assert.equal(parts.length, 3);
  assert.equal(parts[1].kind, "chip");
});

test("splitCitations: nhan session phu S2..S4 chi thanh chip khi co trong sesRefs (AC-68.20)", () => {
  const parts = splitCitations("Ho noi [S2 00:01:05] va [S3 00:00:10], nhung [S4 00:00:01] thi khong.", null, ["S2 00:01:05", "S3 00:00:10"]);
  assert.deepEqual(parts.filter(p => p.kind === "ses"), [
    { kind: "ses", label: "S2 00:01:05", ses: 2, time: "00:01:05" },
    { kind: "ses", label: "S3 00:00:10", ses: 3, time: "00:00:10" },
  ]);
  const text = parts.map(p => (p.kind === "text" ? p.text : `[${p.label}]`)).join("");
  assert.equal(text, "Ho noi [S2 00:01:05] va [S3 00:00:10], nhung [S4 00:00:01] thi khong.");
});

test("splitCitations: tai lieu va session cung mot cau tra loi, hai tap nhan doc lap", () => {
  const parts = splitCitations("[D1 p.2] va [S2 00:00:09]", ["D1 p.2"], ["S2 00:00:09"]);
  assert.deepEqual(parts.map(p => p.kind), ["chip", "text", "ses"]);
  // Nhan S khong nam trong sesRefs du doc_refs co chu giong: van la chu thuong.
  assert.deepEqual(splitCitations("[S2 00:00:09]", ["S2 00:00:09"], null), [{ kind: "text", text: "[S2 00:00:09]" }]);
});
