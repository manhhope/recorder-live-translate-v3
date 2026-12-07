import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import os from "node:os";
import { spawnSync } from "node:child_process";
import { get } from "svelte/store";
import { applyDocLocale, setupI18n, setLocale, _, locale, DEFAULT_LOCALE, SUPPORTED_LOCALES, missingKeys, resolveInitialLocale, localeFromOs, isValidKey } from "./index.ts";
import { formatDate, formatNumber, formatCurrency, formatTime } from "./format.ts";
import { diffKeys, findFakeStrings, hasVietnamese, placeholders, placeholderMismatches, identicalToRoot } from "./checks.ts";

const dir = path.join(import.meta.dirname, "..", "locales");
const en: Record<string, string> = JSON.parse(fs.readFileSync(path.join(dir, "en.json"), "utf8"));
const pt: Record<string, string> = JSON.parse(fs.readFileSync(path.join(dir, "pt-PT.json"), "utf8"));
const vi: Record<string, string> = JSON.parse(fs.readFileSync(path.join(dir, "vi.json"), "utf8"));

test("tap khoa en va pt-PT khop nhau (0 thieu, 0 thua)", () => {
  const d = diffKeys(en, pt);
  assert.deepEqual(d, { missingInB: [], extraInB: [] });
  assert.ok(Object.keys(en).length > 300);
});

test("diffKeys bao loi khi thieu khoa va khi co khoa thua", () => {
  const broken = { ...pt }; delete broken["nav.record"]; broken["x.extra"] = "x";
  assert.deepEqual(diffKeys(en, broken), { missingInB: ["nav.record"], extraInB: ["x.extra"] });
});

test("moi khoa deu hop le theo quy uoc dat khoa", () => {
  for (const k of Object.keys(en)) assert.ok(isValidKey(k), k);
  assert.equal(isValidKey("Bad Key"), false);
});

test("khong co chuoi gia, trong, placeholder trong en va pt-PT", () => {
  assert.deepEqual(findFakeStrings(en), []);
  assert.deepEqual(findFakeStrings(pt), []);
});

test("findFakeStrings bat duoc chuoi gia", () => {
  const bad = { "a.b": "", "a.c": "TODO", "a.d": "lorem ipsum dolor", "a.e": "a.e", "a.f": "[[a.f]]", "a.g": "TBD translate", "a.h": "   ", "a.i": "Ok" };
  assert.deepEqual(findFakeStrings(bad).map(f => f.key), ["a.b", "a.c", "a.d", "a.e", "a.f", "a.g", "a.h"]);
});

test("0 ky tu hay chuoi tieng Viet trong en va pt-PT (vi la ngon ngu rieng)", () => {
  // Ten goc cua ngon ngu (endonym) la ngoai le duy nhat: bo chon hien "Tiếng Việt" nguyen van o moi ngon ngu giao dien.
  const ENDONYM = new Set(["set.gen.lang.vi"]);
  for (const [k, v] of [...Object.entries(en), ...Object.entries(pt)]) if (!ENDONYM.has(k)) assert.equal(hasVietnamese(v), false, `${k}: ${v}`);
  for (const d of [en, vi, pt]) assert.deepEqual([d["set.gen.lang.en"], d["set.gen.lang.vi"], d["set.gen.lang.pt"]], ["English", "Tiếng Việt", "Português (Portugal)"]);
  assert.equal(hasVietnamese("Tiếng Việt"), true);
  assert.equal(hasVietnamese("Português, coração, não"), false);
});

test("bo chon co dung 3 ngon ngu theo thu tu en, vi, pt-PT", () => {
  assert.deepEqual([...SUPPORTED_LOCALES], ["en", "vi", "pt-PT"]);
});

test("lan dau chay theo ngon ngu he dieu hanh: en, vi, pt-PT; khong khop thi tieng Anh", () => {
  assert.equal(DEFAULT_LOCALE, "en");
  assert.equal(resolveInitialLocale(null, "en-US"), "en");
  assert.equal(resolveInitialLocale(null, "en"), "en");
  assert.equal(resolveInitialLocale(null, "vi"), "vi");
  assert.equal(resolveInitialLocale(null, "vi-VN"), "vi");
  assert.equal(resolveInitialLocale(null, "pt-PT"), "pt-PT");
  assert.equal(resolveInitialLocale(null, "pt-BR"), "pt-PT");
  assert.equal(resolveInitialLocale(null, "pt"), "pt-PT");
  assert.equal(resolveInitialLocale(undefined, "PT_pt"), "pt-PT");
  for (const other of ["fr-FR", "de", "ja-JP", "zh-CN", "es-ES", "", "xx"]) assert.equal(resolveInitialLocale(null, other), "en", other);
  assert.equal(resolveInitialLocale(null, null), "en");
  assert.equal(localeFromOs("fr"), null);
});

test("nguoi dung da chon ngon ngu thi giu nguyen, bat ke ngon ngu he dieu hanh", () => {
  assert.equal(resolveInitialLocale("pt-PT", "en-US"), "pt-PT");
  assert.equal(resolveInitialLocale("pt-PT", "vi-VN"), "pt-PT");
  assert.equal(resolveInitialLocale("pt-PT", "fr-FR"), "pt-PT");
  assert.equal(resolveInitialLocale("en", "pt-PT"), "en");
  assert.equal(resolveInitialLocale("en", "vi"), "en");
  assert.equal(resolveInitialLocale("vi", "pt-PT"), "vi");
  assert.equal(resolveInitialLocale("vi", "fr"), "vi");
  // gia tri luu hong (vd "fr", "") khong phai la mot lua chon hop le: coi nhu chua chon, theo he dieu hanh
  assert.equal(resolveInitialLocale("fr", "vi"), "vi");
  assert.equal(resolveInitialLocale("", "pt-PT"), "pt-PT");
});

test("setupI18n doc lua chon da luu truoc ngon ngu he dieu hanh (nguoi dung cu khong bi doi)", async () => {
  await setupI18n("pt-PT");
  assert.equal(get(locale), "pt-PT");
  await setupI18n("vi");
  assert.equal(get(locale), "vi");
  assert.equal(get(_)("nav.record"), vi["nav.record"]);
  await setupI18n("en");
  assert.equal(get(locale), "en");
});

test("giao dien chay du 3 ngon ngu, doi qua lai ngay, khong con chuoi en o pt-PT va vi", async () => {
  await setupI18n("pt-PT");
  assert.equal(get(_)("nav.record"), "Gravar");
  await setLocale("en");
  assert.equal(get(_)("nav.record"), "Record");
  await setLocale("vi");
  assert.equal(get(_)("nav.record"), vi["nav.record"]);
  assert.notEqual(vi["nav.record"], "Record");
  await setLocale("pt-PT");
  assert.equal(get(_)("nav.record"), "Gravar");
  await setupI18n("en");
});

test("tieng Viet: cung tap khoa va cung bien voi en, khong chuoi gia, khong TODO, khong em dash", () => {
  assert.deepEqual(diffKeys(en, vi), { missingInB: [], extraInB: [] });
  assert.deepEqual(findFakeStrings(vi), []);
  assert.deepEqual(placeholderMismatches(en, vi), []);
  assert.deepEqual(placeholderMismatches(en, pt), []);
  assert.deepEqual(placeholders("Xin chao {name}, con {n} muc"), ["n", "name"]);
  for (const [k, v] of Object.entries(vi)) {
    assert.equal(/todo|tbd|fixme|\u2014/iu.test(v), false, `${k}: ${v}`);
    assert.equal(/<[^>]*>/u.test(v), /<[^>]*>/u.test(en[k]), `${k}: the HTML khac en`);
  }
});

test("tieng Viet that su da dich: it chuoi giong het en (chi ten rieng/thuat ngu), co dau tieng Viet", () => {
  const same = identicalToRoot(en, vi);
  assert.ok(same.length <= 45, `qua nhieu khoa giong en: ${same.length} (${same.join(", ")})`);
  const withDiacritics = Object.values(vi).filter(v => hasVietnamese(v)).length;
  assert.ok(withDiacritics > Object.keys(en).length * 0.85, `chi ${withDiacritics} chuoi co dau tieng Viet`);
});

test("thieu khoa o pt-PT roi ve chu tieng Anh va ghi canh bao (AC-49.3)", async () => {
  const gone = ["nav.record", "nav.tools", "tool.start", "tool.stop", "common.cancel"];
  const broken = { ...pt }; for (const k of gone) delete broken[k];
  const warn = console.warn; const logs: string[] = []; console.warn = (m: string) => { logs.push(m); };
  try {
    await setupI18n("pt-PT", { en, vi, "pt-PT": broken });
    for (const k of gone) assert.equal(get(_)(k), en[k]);
  } finally { console.warn = warn; }
  assert.deepEqual([...missingKeys].sort(), [...gone].sort());
  assert.equal(logs.length, 5);
  await setupI18n("en");
});

test("thieu khoa o vi cung roi ve tieng Anh va ghi canh bao rieng cho vi", async () => {
  const gone = ["nav.record", "tool.start"];
  const broken = { ...vi }; for (const k of gone) delete broken[k];
  const warn = console.warn; const logs: string[] = []; console.warn = (m: string) => { logs.push(m); };
  try {
    await setupI18n("vi", { en, vi: broken, "pt-PT": pt });
    for (const k of gone) assert.equal(get(_)(k), en[k]);
  } finally { console.warn = warn; }
  assert.deepEqual([...missingKeys].sort(), [...gone].sort());
  assert.deepEqual(logs, gone.map(k => `[i18n] missing key in vi: ${k}`));
  await setupI18n("en");
});

test("dinh dang ngay khac nhau dung theo locale", () => {
  const d = new Date(Date.UTC(2026, 10, 14, 15, 30));
  assert.equal(formatDate(d, "pt-PT"), "14/11/2026");
  assert.equal(formatDate(d, "en"), "11/14/2026");
  assert.equal(formatTime(d, "pt-PT"), "15:30");
  assert.equal(formatTime(d, "en"), "15:30");
  assert.equal(formatDate(d, "vi"), "14/11/2026");
  assert.equal(formatTime(d, "vi"), "15:30");
  assert.notEqual(formatDate(d, "pt-PT"), formatDate(d, "en"));
});

test("dinh dang so va tien khac nhau dung theo locale", () => {
  assert.equal(formatNumber(1234.5, "en"), "1,234.5");
  // CLDR pt-PT: so 4 chu so khong nhom hang nghin ("1234,5"); tu 5 chu so tro len dung dau cach.
  assert.equal(formatNumber(1234.5, "pt-PT"), "1234,5");
  assert.equal(formatNumber(1.2, "pt-PT"), "1,2");
  assert.equal(formatNumber(41200, "pt-PT").replace(/\s/gu, " "), "41 200");
  assert.equal(formatNumber(1234.5, "vi"), "1.234,5");
  assert.equal(formatCurrency(12.5, "en"), "$12.50");
  assert.match(formatCurrency(12.5, "pt-PT"), /^12,50\s(US\$|USD)$/u);
});

test("script quet chuoi cung bat duoc chuoi cung va cho qua ma dung i18n", () => {
  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "scan-"));
  const run = (content: string) => {
    fs.writeFileSync(path.join(tmp, "A.svelte"), content);
    return spawnSync(process.execPath, [path.join(import.meta.dirname, "..", "..", "scripts", "scan-hardcoded.mjs"), tmp], { encoding: "utf8" });
  };
  const bad = run(`<script>let n=1;</script>\n<button title="Save">Guardar</button>\n<p>{$_('a.b')}</p>`);
  assert.equal(bad.status, 1);
  assert.match(bad.stdout, /So chuoi cung tim thay: 2/);
  const good = run(`<script>let n=1;</script>\n<button title={$_('a.t')}>{$_('a.b')}</button>\n<span>{n}</span>`);
  assert.equal(good.status, 0, good.stdout);
  assert.match(good.stdout, /So chuoi cung tim thay: 0/);
  fs.rmSync(tmp, { recursive: true });
});

test("applyDocLocale: lang theo ngon ngu dang dung, tieu de theo khoa data-title-key; ngon ngu la hoac khong co khoa thi giu nguyen", () => {
  const mk = (key: string | null) => ({ documentElement: { lang: "pt-PT", getAttribute: (n: string) => (n === "data-title-key" ? key : null) }, title: "goc" });
  const tr = (id: string) => `T:${id}`;
  const a = mk("doc.title.quick");
  applyDocLocale(a, "en", tr);
  assert.equal(a.documentElement.lang, "en");
  assert.equal(a.title, "T:doc.title.quick");
  const b = mk(null);
  applyDocLocale(b, "pt-PT", tr);
  assert.equal(b.documentElement.lang, "pt-PT");
  assert.equal(b.title, "goc");
  const c = mk("doc.title.main");
  applyDocLocale(c, "fr", tr); applyDocLocale(c, null, tr);
  assert.equal(c.documentElement.lang, "pt-PT");
  assert.equal(c.title, "goc");
});

test("moi tieu de trang html co khoa doc.title.* trong ca ba ngon ngu", () => {
  const root = path.join(import.meta.dirname, "..", "..");
  for (const f of ["index", "quick", "ask-ai", "capture", "subtitle"]) {
    const m = /data-title-key="([^"]+)"/.exec(fs.readFileSync(path.join(root, f + ".html"), "utf8"));
    assert.ok(m, f);
    assert.ok(en[m![1]] && pt[m![1]] && vi[m![1]], `${f}: ${m![1]}`);
  }
});
