import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { minutesGate, providerReady } from "./minutes-gate.ts";
import type { Provider, ProviderSettings } from "./api.ts";

const ps = (provider: Provider, over: Partial<ProviderSettings> = {}): ProviderSettings => ({
  provider, model_name: "", base_url: null, has_key: true, consented: true,
  doc_consented: false, image_consented: false, accepts_images: true, ses_consented: false, ...over,
});

test("providerReady: co khoa la san sang; tuong thich can ten model; khong co gi thi chua", () => {
  assert.equal(providerReady(null), false);
  assert.equal(providerReady(ps("gemini")), true);
  assert.equal(providerReady(ps("openai", { has_key: false })), false);
  assert.equal(providerReady(ps("compat", { has_key: false, model_name: "" })), false);
  assert.equal(providerReady(ps("compat", { has_key: false, model_name: "  " })), false);
  assert.equal(providerReady(ps("compat", { has_key: false, model_name: "qwen" })), true);
  assert.equal(providerReady(ps("ollama")), true);
});

// Ca loi goc: o chon la Javis (da ket noi) thi the bien ban bi coi la offline du nha cung cap thuong da san sang.
test("o chon la Javis, nha cung cap thuong san sang va da dong y: chay duoc, ghi chu dung nha cung cap thuong (khong phai 'No connection')", () => {
  for (const p of ["gemini", "openai", "ollama", "compat", "claude_cli", "codex_cli", "antigravity_cli"] as const) {
    const g = minutesGate({ useJavis: true, provider: ps(p, p === "compat" ? { model_name: "m" } : {}) });
    assert.deepEqual(g, { canRun: true, notice: "via_provider" }, p);
  }
});

test("o chon la Javis nhung khong co nha cung cap thuong san sang: khong chay, noi ro la Javis chua soan duoc bien ban", () => {
  assert.deepEqual(minutesGate({ useJavis: true, provider: null }), { canRun: false, notice: "javis_unsupported" });
  assert.deepEqual(minutesGate({ useJavis: true, provider: ps("gemini", { has_key: false }) }), { canRun: false, notice: "javis_unsupported" });
});

test("o chon la Javis, nha cung cap thuong co khoa nhung CHUA dong y gui: khong chay ngam (khong lach dong y)", () => {
  assert.deepEqual(minutesGate({ useJavis: true, provider: ps("gemini", { consented: false }) }), { canRun: false, notice: "javis_unsupported" });
});

test("nha cung cap thuong dang chon: hanh vi cu giu nguyen", () => {
  assert.deepEqual(minutesGate({ useJavis: false, provider: ps("gemini") }), { canRun: true, notice: null });
  assert.deepEqual(minutesGate({ useJavis: false, provider: ps("gemini", { consented: false }) }), { canRun: false, notice: "offline" });
  assert.deepEqual(minutesGate({ useJavis: false, provider: ps("openai", { has_key: false }) }), { canRun: false, notice: "offline" });
  assert.deepEqual(minutesGate({ useJavis: false, provider: null }), { canRun: false, notice: "offline" });
});

test("AskAiPopup dua the bien ban qua minutesGate: khong con `!useJv` gan cung va khong doc ready/needConsent cua o chon", () => {
  const src = fs.readFileSync(new URL("./AskAiPopup.svelte", import.meta.url), "utf8");
  const tag = src.split("\n").find(l => l.includes("<MinutesCard")) ?? "";
  assert.ok(tag, "khong tim thay <MinutesCard");
  assert.ok(!/useJv|ready|needConsent/.test(tag), tag);
  assert.ok(tag.includes("minGate.canRun"), tag);
});

test("chuoi moi cua the bien ban co du en, pt-PT, vi va cung tham so", () => {
  const load = (l: string) => JSON.parse(fs.readFileSync(new URL(`../locales/${l}.json`, import.meta.url), "utf8")) as Record<string, string>;
  const params = (s: string) => [...s.matchAll(/\{(\w+)\}/g)].map(m => m[1]).sort().join(",");
  const en = load("en");
  for (const k of ["min.draft.javis_none", "min.draft.javis_via"]) {
    for (const l of ["pt-PT", "vi"]) {
      const o = load(l);
      assert.ok(o[k], `${l}: ${k}`);
      assert.equal(params(o[k]), params(en[k]), `${l}: tham so ${k}`);
    }
  }
  assert.ok(params(en["min.draft.javis_via"]).includes("provider"));
});
