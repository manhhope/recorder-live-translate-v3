// Hop dong du lieu cua hop thoai huong dan model (spec-huong-dan-model.md): du 7 chu de, du chuoi en + pt-PT, khong gui URL, khong tieng Viet.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { IntlMessageFormat } from "intl-messageformat";
import { HELP, HELP_TOPICS, TOPIC_PROVIDER, providerTopic, stepsFor, stepKey, richParts, copyLabelN } from "./model-help.ts";

const load = (f: string): Record<string, string> => JSON.parse(readFileSync(new URL(`../locales/${f}.json`, import.meta.url), "utf8"));
const LOC = { en: load("en"), "pt-PT": load("pt-PT") };
// Chu cai rieng cua tieng Viet, viet bang ma Unicode de chinh test khong tu vi pham quet i18n.
const VI = /[\u0103\u00e2\u0111\u00ea\u00f4\u01a1\u01b0\u0102\u00c2\u0110\u00ca\u00d4\u01a0\u01af\u1ea0-\u1ef9]/;

test("bay chu de, moi chu de anh xa mot nha cung cap", () => {
  assert.equal(HELP_TOPICS.length, 7);
  assert.equal(new Set(HELP_TOPICS.map(t => TOPIC_PROVIDER[t])).size, 7);
  for (const t of HELP_TOPICS) assert.equal(providerTopic(TOPIC_PROVIDER[t]), t);
  assert.equal(providerTopic("claude_cli"), "claude");
});

test("moi chu de co buoc cho CA hai he dieu hanh, co noi dung", () => {
  for (const t of HELP_TOPICS) for (const os of ["mac", "win"] as const) {
    const s = stepsFor(t, os);
    assert.ok(s.length >= 4, `${t}/${os} co it buoc`);
    assert.ok(s.every(x => x.os === "all" || x.os === os));
  }
});

test("moi buoc co chu o CA en va pt-PT; khong co chuoi mo coi", () => {
  const used = new Set<string>();
  for (const t of HELP_TOPICS) for (const s of HELP[t].steps) {
    for (const [id, has] of [[s.id, s.text] as const, ...(s.alts ?? []).map(a => [a.id, true] as const)]) {
      if (!has) continue;
      const k = stepKey(t, id); used.add(k);
      for (const l of ["en", "pt-PT"] as const) assert.ok(LOC[l][k]?.trim(), `thieu ${k} (${l})`);
    }
  }
  const shared = ["btn", "title", "close", "os", "copy", "copied", "open", "openfail", "checked", "keymac", "keywin", "gofield", "kind.key", "kind.local", "kind.cli"].map(k => "help.model." + k);
  for (const k of shared) for (const l of ["en", "pt-PT"] as const) assert.ok(LOC[l][k]?.trim(), `thieu ${k} (${l})`);
  for (const l of ["en", "pt-PT"] as const) for (const k of Object.keys(LOC[l]).filter(x => x.startsWith("help.model."))) assert.ok(used.has(k) || shared.includes(k), `chuoi mo coi ${k}`);
});

test("chuoi huong dan: ICU hop le, khong gach dai, khong tieng Viet, khong de trong", () => {
  for (const l of ["en", "pt-PT"] as const) for (const [k, v] of Object.entries(LOC[l])) {
    if (!k.startsWith("help.model.")) continue;
    assert.doesNotThrow(() => new IntlMessageFormat(v, l), k);
    assert.ok(!v.includes("\u2014"), `gach dai o ${k}`);
    assert.ok(!VI.test(v), `chu Viet o ${k}`);
  }
  assert.equal(new IntlMessageFormat(LOC.en["help.model.title"], "en").format({ provider: "OpenAI" }), "Set up OpenAI");
  assert.equal(new IntlMessageFormat(LOC["pt-PT"]["help.model.copy"], "pt-PT").format({ n: "2b" }), "Copiar comando: 2b");
  // `<o seu nome>` phai ra chu thuong, khong bi coi la the
  assert.match(String(new IntlMessageFormat(LOC["pt-PT"]["help.model.agy.s4w"], "pt-PT").format()), /<o seu nome>/);
  assert.match(String(new IntlMessageFormat(LOC.en["help.model.agy.s4w"], "en").format()), /<your name>/);
});

test("lenh va dia chi la hang so khong rong, khong co ky tu dieu khien hay gach dai", () => {
  for (const t of HELP_TOPICS) {
    const h = HELP[t];
    assert.ok(/^[a-z0-9.\-]+\.[a-z]+(\/[\w\-./?=]*)?$/i.test(h.url), `url ${t}`);
    for (const s of h.steps) for (const c of [s.cmd, s.urlBlock, ...(s.alts ?? []).map(a => a.cmd)]) {
      if (c === undefined) continue;
      assert.ok(c.trim() && !/[\u0000-\u001f\u2014]/.test(c), `lenh ${t}/${s.id}`);
    }
  }
  assert.deepEqual(HELP.ollama.steps.flatMap(s => s.cmd ?? []), ["ollama pull qwen2.5:1.5b", "ollama pull qwen2.5:1.5b"]);
});

test("ghi chu khoa: Gemini, OpenAI (trong buoc), endpoint tuong thich (dau than); CLI co canh bao rui ro", () => {
  assert.ok(HELP.gemini.steps.some(s => s.keyNote));
  assert.ok(HELP.openai.steps.some(s => s.keyNote));
  assert.deepEqual(HELP.compat.top, ["key"]);
  for (const t of ["claude", "codex", "agy"] as const) assert.ok(HELP[t].top.includes("risk"), t);
  assert.deepEqual(HELP.agy.top, ["risk", "needagy"]);
  for (const t of ["gemini", "openai", "compat"] as const) assert.equal(HELP[t].goField, true);
  for (const t of ["ollama", "claude", "codex", "agy"] as const) assert.equal(HELP[t].goField, false);
});

test("richParts tach doan trong dau huyen, khong dung HTML", () => {
  assert.deepEqual(richParts("Open `a.b/c` now"), [{ text: "Open ", code: false }, { text: "a.b/c", code: true }, { text: " now", code: false }]);
  assert.deepEqual(richParts("<b>x</b>"), [{ text: "<b>x</b>", code: false }]);
  assert.equal(copyLabelN(2, true), "2b");
  assert.equal(copyLabelN(3, false), "3");
});
