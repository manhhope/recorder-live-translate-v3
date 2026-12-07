import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import {
  MAX_HISTORY, MAX_ITEMS, MAX_ITEM_CHARS, TEMPLATES, FORMATS, CONTENTS, originKey, templateKey, errCode, addItem, autosaver, loadMinPrefs, saveMinPrefs, MIN_PREFS_KEY, canRedo, canUndo, commit, minErrKey, moveItem, newHistory, redo, removeItem, removeRef,
  setActionField, setActionText, setBlock, setPointText, toggleExclude, undo, unreviewedCount, valueState,
  type Action, type MinutesDoc,
} from "./minutes.ts";

const block = (text: string, origin: "ai" | "edited" | "user" = "ai") => ({ text, origin, excluded: false });
const act = (id: number, o: Partial<Action> = {}): Action => ({
  id, task: `t${id}`, origin: "ai", owner: null, owner_origin: "ai", due: null, due_origin: "ai", removed_owner: null, removed_due: null, excluded: false, refs: ["00:00:05"], ...o,
});
const doc = (): MinutesDoc => ({
  version: 1, summary: block("S"), notes: block("", "user"), removed_count: 0, translated: false,
  points: [1, 2, 3].map(i => ({ id: i, text: `p${i}`, origin: "ai" as const, excluded: false, refs: ["00:00:01", "00:00:09"] })),
  actions: [act(1), act(2)],
});

test("sua chu doi nguon goc AI thanh edited, giu moc nguon (AC-121.1, AC-122.5)", () => {
  const d = doc();
  const a = setPointText(d, 2, "moi");
  assert.equal(a.points[1].text, "moi");
  assert.equal(a.points[1].origin, "edited");
  assert.deepEqual(a.points[1].refs, ["00:00:01", "00:00:09"]);
  assert.equal(d.points[1].text, "p2", "khong doi doi tuong cu");
  assert.equal(setBlock(d, "summary", "x").summary.origin, "edited");
  assert.equal(setBlock(d, "notes", "x").notes.origin, "user");
  assert.equal(setActionText(d, 1, "viec").actions[0].origin, "edited");
});

test("gia tri nguoi dung go la `user`, xoa goi y da bi bo; de trong tra ve ai (AC-123.6)", () => {
  const d = doc();
  d.actions[0].removed_owner = "Ana";
  const a = setActionField(d, 1, "owner", "Rui");
  assert.equal(a.actions[0].owner, "Rui");
  assert.equal(a.actions[0].owner_origin, "user");
  assert.equal(a.actions[0].removed_owner, null);
  assert.equal(valueState(a.actions[0], "owner"), "user");
  const b = setActionField(a, 1, "owner", "   ");
  assert.equal(b.actions[0].owner, null);
  assert.equal(valueState(doc().actions[0], "owner"), "empty");
  assert.equal(valueState(d.actions[0], "owner"), "removed");
  assert.equal(valueState({ ...act(9), owner: "Ana", owner_origin: "ai" }, "owner"), "ai");
});

test("them, xoa, di chuyen o ca hai phan (AC-121.2)", () => {
  for (const s of ["points", "actions"] as const) {
    let d = doc();
    const n = d[s].length;
    d = addItem(d, s);
    assert.equal(d[s].length, n + 1);
    const last = d[s][n];
    assert.equal(last.id, Math.max(...doc()[s].map(x => x.id)) + 1);
    assert.equal(last.origin, "user");
    const first = d[s][0].id;
    d = moveItem(d, s, first, 1);
    assert.equal(d[s][1].id, first);
    assert.equal(moveItem(d, s, d[s][0].id, -1), d, "o bien thi khong doi");
    assert.equal(moveItem(d, s, d[s][d[s].length - 1].id, 1), d);
    d = removeItem(d, s, first);
    assert.ok(!d[s].some(x => x.id === first));
    assert.equal(removeItem(d, s, 999), d);
  }
});

test("bo khoi xuat bat/tat cho tom tat, ghi chu va tung muc (AC-121.3)", () => {
  let d = doc();
  d = toggleExclude(d, { section: "points", id: 1 });
  assert.equal(d.points[0].excluded, true);
  d = toggleExclude(d, { block: "summary" });
  assert.equal(d.summary.excluded, true);
  d = toggleExclude(d, { section: "points", id: 1 });
  assert.equal(d.points[0].excluded, false);
  assert.equal(unreviewedCount(d), 3 + 2, "tom tat bi bo nen khong dem");
  assert.equal(unreviewedCount(toggleExclude(d, { section: "actions", id: 2 })), 4);
});

test("chan vuot gioi han, khong cat im lang (AC-121.7)", () => {
  const d = doc();
  assert.equal(setPointText(d, 1, "a".repeat(MAX_ITEM_CHARS + 1)), d);
  assert.notEqual(setPointText(d, 1, "a".repeat(MAX_ITEM_CHARS)), d);
  assert.equal(setBlock(d, "summary", "a".repeat(10_001)), d);
  assert.equal(setActionField(d, 1, "owner", "a".repeat(MAX_ITEM_CHARS + 1)), d);
  let big = d;
  while (big.points.length < MAX_ITEMS) big = addItem(big, "points");
  assert.equal(big.points.length, MAX_ITEMS);
  assert.equal(addItem(big, "points"), big);
});

test("xoa moc la thao tac rieng (AC-122.5)", () => {
  const d = removeRef(doc(), "points", 1, "00:00:01");
  assert.deepEqual(d.points[0].refs, ["00:00:09"]);
  const same = doc();
  assert.equal(removeRef(same, "points", 1, "99:99:99"), same);
});

test("hoan tac va lam lai it nhat 50 buoc (AC-121.4)", () => {
  let h = newHistory(doc());
  for (let i = 0; i < 60; i++) h = commit(h, setBlock(h.present, "summary", `s${i}`));
  assert.ok(h.past.length >= 50 && h.past.length <= MAX_HISTORY);
  let back = h;
  for (let i = 0; i < 50; i++) back = undo(back);
  assert.equal(back.present.summary.text, "s9");
  assert.ok(canRedo(back));
  for (let i = 0; i < 50; i++) back = redo(back);
  assert.equal(back.present.summary.text, "s59");
  assert.ok(!canRedo(back));
  const fresh = commit(undo(h), setBlock(h.present, "summary", "khac"));
  assert.ok(!canRedo(fresh), "ghi buoc moi xoa nhanh lam lai");
  assert.equal(commit(h, h.present), h, "khong doi thi khong ghi buoc");
  assert.ok(!canUndo(newHistory(doc())));
  assert.equal(undo(newHistory(doc())).present.summary.text, "S");
});

test("lich su gioi han MAX_HISTORY buoc", () => {
  let h = newHistory(doc());
  for (let i = 0; i < MAX_HISTORY + 20; i++) h = commit(h, setBlock(h.present, "summary", `s${i}`));
  assert.equal(h.past.length, MAX_HISTORY);
});

function fakeTimers() {
  const q: { fn: () => void; ms: number; id: number }[] = [];
  let n = 0;
  return {
    t: { set: (fn: () => void, ms: number) => { q.push({ fn, ms, id: ++n }); return n; }, clear: (id: unknown) => { const i = q.findIndex(x => x.id === id); if (i >= 0) q.splice(i, 1); } },
    q, fire: () => { const x = q.shift(); x?.fn(); },
  };
}

test("tu luu: gom nhieu lan go thanh mot lan luu sau 2 giay, chi bao saved khi xong (AC-121.5)", async () => {
  const saved: string[] = [], states: string[] = [];
  const f = fakeTimers();
  const a = autosaver(async d => { saved.push(d.summary.text); }, s => states.push(s), 2000, f.t);
  a.schedule(setBlock(doc(), "summary", "a"));
  a.schedule(setBlock(doc(), "summary", "ab"));
  assert.equal(f.q.length, 1);
  assert.equal(f.q[0].ms, 2000);
  f.fire();
  await a.flush();
  assert.deepEqual(saved, ["ab"]);
  assert.deepEqual(states, ["saving", "saved"]);
});

test("tu luu: flush luu ngay va huy hen gio; loi bao error, khong nuot (AC-121.6)", async () => {
  const states: string[] = [];
  const f = fakeTimers();
  let fail = true; const saved: string[] = [];
  const a = autosaver(async d => { if (fail) throw new Error("x"); saved.push(d.summary.text); }, s => states.push(s), 2000, f.t);
  a.schedule(setBlock(doc(), "summary", "a"));
  await a.flush();
  assert.equal(f.q.length, 0);
  assert.deepEqual(states, ["saving", "error"]);
  fail = false;
  a.schedule(setBlock(doc(), "summary", "b"));
  await a.flush();
  assert.deepEqual(saved, ["b"]);
  assert.equal(states.at(-1), "saved");
  a.schedule(setBlock(doc(), "summary", "c"));
  a.cancel();
  await a.flush();
  assert.deepEqual(saved, ["b"]);
});

test("ma loi bien ban co khoa rieng, ma la thi null", () => {
  assert.equal(minErrKey("minutes_parse"), "min.err.parse");
  assert.equal(minErrKey("minutes_storage"), "min.err.save");
  assert.equal(minErrKey("min_export_failed"), "min.err.export");
  assert.equal(minErrKey("provider_rate_limited"), null);
});

test("nho lua chon xuat, du lieu hong thi ve mac dinh (AC-124.1)", () => {
  const mem = new Map<string, string>();
  const store = { getItem: (k: string) => mem.get(k) ?? null, setItem: (k: string, v: string) => void mem.set(k, v) };
  assert.deepEqual(loadMinPrefs(store), { template: "full", format: "docx", content: "both", footer: true, withSpeakers: false, dir: null });
  assert.ok(saveMinPrefs(store, { template: "cited", format: "md", content: "source", footer: false, withSpeakers: true, dir: "/tmp/x" }));
  assert.equal(loadMinPrefs(store).template, "cited");
  assert.equal(loadMinPrefs(store).footer, false);
  mem.set(MIN_PREFS_KEY, JSON.stringify({ template: "zzz", format: 5, dir: "" }));
  assert.deepEqual(loadMinPrefs(store), { template: "full", format: "docx", content: "both", footer: true, withSpeakers: false, dir: null });
  mem.set(MIN_PREFS_KEY, "{khong phai json");
  assert.equal(loadMinPrefs(store).template, "full");
  assert.equal(saveMinPrefs({ getItem: () => null, setItem: () => { throw new Error("full"); } }, loadMinPrefs(store)), false);
});

const load = (l: string) => JSON.parse(readFileSync(new URL(`../locales/${l}.json`, import.meta.url), "utf8")) as Record<string, string>;

test("moi chuoi bien ban dung trong giao dien co trong en va pt-PT, cung tham so", () => {
  const src = readFileSync(new URL("./MinutesCard.svelte", import.meta.url), "utf8");
  const used = new Set<string>([...src.matchAll(/"((?:min|sum|exp|lang|common)\.[a-z.]+)"/g)].map(m => m[1]));
  for (const o of ["ai", "edited", "user"] as const) used.add(originKey(o));
  for (const t of TEMPLATES) used.add(templateKey(t));
  for (const f of FORMATS) used.add(`min.export.fmt.${f}`);
  for (const c of CONTENTS) used.add(`exp.content.${c}`);
  for (const c of ["minutes_parse", "minutes_storage", "min_export_failed", "minutes_too_long", "minutes_empty"]) used.add(minErrKey(c)!);
  const en = load("en"), pt = load("pt-PT");
  assert.ok(used.size > 40);
  const params = (s: string) => [...s.matchAll(/\{(\w+)\}/g)].map(m => m[1]).sort().join(",");
  for (const k of used) {
    assert.ok(en[k], `en: ${k}`); assert.ok(pt[k], `pt-PT: ${k}`);
    assert.equal(params(en[k]), params(pt[k]), `tham so ${k}`);
  }
});

test("chuoi pt-PT cua bien ban la tieng Bo Dao Nha chau Au, khong dung dang Brazil", () => {
  const pt = load("pt-PT");
  const text = Object.entries(pt).filter(([k]) => k.startsWith("min.")).map(([, v]) => v).join(" \n").toLowerCase();
  for (const bad of ["tela", "arquivo", "salvar", "compartilhar", "usuário"]) assert.ok(!new RegExp(`\\b${bad}\\b`).test(text), bad);
});

test("ma loi lay phan truoc dau |, chuoi hay doi tuong Error deu duoc", () => {
  assert.equal(errCode("minutes_parse"), "minutes_parse");
  assert.equal(errCode("storage|chi tiet"), "storage");
  assert.equal(errCode(new Error("not_found")), "not_found");
  assert.equal(errCode(null), "unknown");
});

test("the bien ban chi hien van ban thuan: khong {@html}, khong innerHTML (AC-121.8)", () => {
  const src = readFileSync(new URL("./MinutesCard.svelte", import.meta.url), "utf8");
  assert.ok(!/\{@html/.test(src));
  assert.ok(!/innerHTML|outerHTML|insertAdjacentHTML/.test(src));
});
