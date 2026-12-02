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
