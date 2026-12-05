import { test } from "node:test";
import assert from "node:assert/strict";
import {
  parseUiDate, formatUiDate, quickRange, addDaysIso, checkRange, rowState, selectAllInResults, diffSelection, estTokens, contextIsBig,
  BIG_CONTEXT_TOKENS, sesSentList, pendingLabel, parseSesLabel, sesOfLabel, anyPartial, shortDuration, langPair, isLocalProvider,
} from "./ses-ui.ts";
import type { SessionBrief } from "./api.ts";

const brief = (id: string, over: Partial<SessionBrief> = {}): SessionBrief =>
  ({ session_id: id, title: id, started_at: "2026-12-01T10:00:00Z", duration_ms: 60000, target_lang: "pt", listen_langs: "en", has_text: true, live: false, ...over });

test("parseUiDate: en = thang/ngay/nam, pt-PT = ngay/thang/nam, ISO chap nhan o ca hai", () => {
  assert.deepEqual(parseUiDate("12/05/2026", "en"), { iso: "2026-12-05" });
  assert.deepEqual(parseUiDate("05/12/2026", "pt-PT"), { iso: "2026-12-05" });
  assert.deepEqual(parseUiDate("2026-12-05", "en"), { iso: "2026-12-05" });
  assert.equal(parseUiDate("  ", "en"), "empty");
});

test("parseUiDate: ngay khong ton tai, ngoai 2000..2100 la invalid (AC-68.30)", () => {
  assert.equal(parseUiDate("02/30/2026", "en"), "invalid");
  assert.equal(parseUiDate("29/02/2025", "pt-PT"), "invalid");
  assert.deepEqual(parseUiDate("29/02/2024", "pt-PT"), { iso: "2024-02-29" });
  assert.equal(parseUiDate("12/31/1999", "en"), "invalid");
  assert.equal(parseUiDate("01/01/2101", "en"), "invalid");
  assert.equal(parseUiDate("abc", "en"), "invalid");
  assert.equal(parseUiDate("13/01/2026", "en"), "invalid");
});

test("formatUiDate theo ngon ngu giao dien", () => {
  assert.equal(formatUiDate("2026-12-05", "en"), "12/05/2026");
  assert.equal(formatUiDate("2026-12-05", "pt-PT"), "05/12/2026");
});

test("quickRange: hom nay, 7 ngay (tru 6), 30 ngay (tru 29), tat ca xoa (AC-68.29)", () => {
  const now = new Date(2026, 11, 5, 15, 0, 0);
  assert.deepEqual(quickRange("today", now), { from: "2026-12-05", to: "2026-12-05" });
  assert.deepEqual(quickRange("d7", now), { from: "2026-11-29", to: "2026-12-05" });
  assert.deepEqual(quickRange("d30", now), { from: "2026-11-06", to: "2026-12-05" });
  assert.deepEqual(quickRange("all", now), { from: "", to: "" });
  assert.equal(addDaysIso("2026-03-01", -1), "2026-02-28");
});

test("checkRange: loi tung o va loi thu tu", () => {
  assert.equal(checkRange("", "", "en").ok, true);
  const a = checkRange("13/45/2026", "", "en");
  assert.equal(a.errFrom, true); assert.equal(a.ok, false);
  const b = checkRange("12/10/2026", "12/01/2026", "en");
  assert.equal(b.errOrder, true); assert.equal(b.ok, false);
  const c = checkRange("12/01/2026", "12/01/2026", "en");
  assert.deepEqual([c.ok, c.from, c.to], [true, "2026-12-01", "2026-12-01"]);
});

test("rowState: phien dang mo va phien rong khong chon duoc (AC-68.3)", () => {
  assert.equal(rowState(brief("a"), "cur"), "ok");
  assert.equal(rowState(brief("cur"), "cur"), "current");
  assert.equal(rowState(brief("e", { has_text: false }), "cur"), "empty");
});

test("selectAllInResults: toi da 3, bo dong khong chon duoc, bao so bi bo (AC-68.33)", () => {
  const rows = [brief("cur"), brief("e", { has_text: false }), brief("a"), brief("b"), brief("c"), brief("d")];
  const r = selectAllInResults(rows, [], "cur");
  assert.deepEqual(r.sel, ["a", "b", "c"]);
  assert.deepEqual([r.added, r.skipped], [3, 1]);
  const r2 = selectAllInResults(rows, ["a"], "cur");
  assert.deepEqual(r2.sel, ["a", "b", "c"]);
  assert.deepEqual([r2.added, r2.skipped], [2, 1]);
  const r3 = selectAllInResults(rows.slice(0, 4), ["a", "b", "x"], "cur");
  assert.deepEqual([r3.added, r3.skipped, r3.sel.length], [0, 0, 3]);
});

test("diffSelection: them moi va bo tick (AC-68.35)", () => {
  assert.deepEqual(diffSelection(["a", "b"], ["b", "c"]), { add: ["c"], remove: ["a"] });
  assert.deepEqual(diffSelection(["a"], ["a"]), { add: [], remove: [] });
});

test("contextIsBig: 60.000 token khong canh bao, 60.001 canh bao (AC-68.9)", () => {
  assert.equal(estTokens(180_000), BIG_CONTEXT_TOKENS);
  assert.equal(contextIsBig(180_000), false);
  assert.equal(contextIsBig(180_001), true);
});

test("sesSentList / pendingLabel / parseSesLabel / sesOfLabel", () => {
  assert.equal(sesSentList([{ label: "S2", title: "Standup" }, { label: "S3", title: "Review" }]), "S2 Standup, S3 Review");
  assert.deepEqual([0, 1, 2].map(pendingLabel), ["S2", "S3", "S4"]);
  assert.deepEqual(parseSesLabel("S2 00:01:05"), { ses: 2, time: "00:01:05" });
  assert.equal(parseSesLabel("S1 00:01:05"), null);
  assert.equal(parseSesLabel("S5 00:01:05"), null);
  assert.equal(parseSesLabel("S2 1:05"), null);
  const used = [{ label: "S2", session_id: "a", session_name: "A", chars_sent: 1, lines_used: 3, lines_total: 5, chunks_used: 1, chunks_total: 2 }];
  assert.equal(sesOfLabel({ sessions_used: used }, 2)?.session_id, "a");
  assert.equal(sesOfLabel({ sessions_used: used }, 3), null);
  assert.equal(sesOfLabel({}, 2), null);
  assert.equal(anyPartial(used), true);
  assert.equal(anyPartial([{ ...used[0], lines_used: 5 }]), false);
  assert.equal(anyPartial(undefined), false);
});

test("shortDuration, langPair", () => {
  assert.equal(shortDuration(null), "");
  assert.equal(shortDuration(45_000), "0:45");
  assert.equal(shortDuration(3_905_000), "1:05:05");
  assert.equal(langPair(brief("a", { listen_langs: "en, es", target_lang: "pt" })), "en+es > pt");
  assert.equal(langPair(brief("a", { listen_langs: "", target_lang: "" })), "? > ?");
});

test("isLocalProvider: chi Ollama/compat o loopback khong can dong y", () => {
  assert.equal(isLocalProvider({ provider: "ollama", base_url: "" } as never), true);
  assert.equal(isLocalProvider({ provider: "ollama", base_url: "http://127.0.0.1:11434" } as never), true);
  assert.equal(isLocalProvider({ provider: "ollama", base_url: "https://ollama.example.com" } as never), false);
  assert.equal(isLocalProvider({ provider: "compat", base_url: "http://192.168.1.5:8080" } as never), false);
  assert.equal(isLocalProvider({ provider: "openai", base_url: "http://localhost" } as never), false);
  assert.equal(isLocalProvider(null), false);
});
