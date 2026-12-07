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

// Ca loi goc: o chon la Javis (da ket noi) thi the bien ban bi coi la offline. Javis phai duoc nhan nhu Hoi AI.
test("o chon la Javis va Javis san sang: chay duoc, gui provider=javis, khong can nha cung cap thuong nao", () => {
  assert.deepEqual(minutesGate({ useJavis: true, javisReady: true, provider: null }), { canRun: true, notice: null, runWith: "javis" });
  // Ke ca khi nha cung cap thuong "nho" truoc do chua co khoa hoac chua dong y: Javis khong phu thuoc vao no.
  assert.deepEqual(minutesGate({ useJavis: true, javisReady: true, provider: ps("gemini", { has_key: false, consented: false }) }), { canRun: true, notice: null, runWith: "javis" });
});

test("o chon la Javis nhung Javis chua san sang (chua cai dat hoac chua dong y): khong chay, noi rieng cho Javis, khong lach sang nha cung cap khac", () => {
  assert.deepEqual(minutesGate({ useJavis: true, javisReady: false, provider: null }), { canRun: false, notice: "javis_setup", runWith: "javis" });
  // Gemini da co khoa va da dong y cung KHONG duoc dung ngam khi nguoi dung chon Javis.
  assert.deepEqual(minutesGate({ useJavis: true, javisReady: false, provider: ps("gemini") }), { canRun: false, notice: "javis_setup", runWith: "javis" });
});

test("nha cung cap thuong dang chon (Gemini, OpenAI, Ollama, tuong thich, CLI): co khoa va da dong y thi chay, gui dung nha cung cap", () => {
  for (const p of ["gemini", "openai", "ollama", "compat", "claude_cli", "codex_cli", "antigravity_cli"] as const) {
    const g = minutesGate({ useJavis: false, javisReady: false, provider: ps(p, p === "compat" ? { model_name: "m" } : {}) });
    assert.deepEqual(g, { canRun: true, notice: null, runWith: p }, p);
  }
});

test("nha cung cap thuong: thieu khoa va chua dong y la hai thong bao rieng, khong con 'No connection'", () => {
  assert.deepEqual(minutesGate({ useJavis: false, javisReady: true, provider: ps("gemini", { consented: false }) }), { canRun: false, notice: "noconsent", runWith: "gemini" });
  assert.deepEqual(minutesGate({ useJavis: false, javisReady: true, provider: ps("openai", { has_key: false }) }), { canRun: false, notice: "nokey", runWith: "openai" });
  // Thieu ca khoa lan dong y: bao thieu khoa truoc (buoc dau tien nguoi dung phai lam).
  assert.deepEqual(minutesGate({ useJavis: false, javisReady: true, provider: ps("openai", { has_key: false, consented: false }) }), { canRun: false, notice: "nokey", runWith: "openai" });
  assert.deepEqual(minutesGate({ useJavis: false, javisReady: true, provider: null }), { canRun: false, notice: "nokey", runWith: null });
});

test("AskAiPopup dua the bien ban qua minutesGate: khong con `!useJv` gan cung va khong doc ready/needConsent cua o chon", () => {
  const src = fs.readFileSync(new URL("./AskAiPopup.svelte", import.meta.url), "utf8");
  const tag = src.split("\n").find((l: string) => l.includes("<MinutesCard")) ?? "";
  assert.ok(tag, "khong tim thay <MinutesCard");
  assert.ok(!/useJv|ready|needConsent/.test(tag), tag);
  assert.ok(tag.includes("minGate.canRun") && tag.includes("minGate.runWith"), tag);
});

test("chuoi moi cua the bien ban co du en, pt-PT, vi va cung tham so", () => {
  const load = (l: string) => JSON.parse(fs.readFileSync(new URL(`../locales/${l}.json`, import.meta.url), "utf8")) as Record<string, string>;
  const params = (s: string) => [...s.matchAll(/\{(\w+)\}/g)].map(m => m[1]).sort().join(",");
  const en = load("en");
  assert.equal(en["min.draft.javis_via"], undefined, "khoa cu min.draft.javis_via da bo");
  assert.equal(en["min.draft.offline"], undefined, "khoa cu min.draft.offline da bo vi khong con duong nao dung that");
  for (const k of ["min.draft.javis_none", "min.draft.nokey", "min.draft.noconsent"]) {
    for (const l of ["pt-PT", "vi"]) {
      const o = load(l);
      assert.ok(o[k], `${l}: ${k}`);
      assert.equal(params(o[k]), params(en[k]), `${l}: tham so ${k}`);
    }
  }
});
