// Thanh cong cu phu de noi khong nhan focus ban phim (cua so focusable(false)). Loi thay the la tab Cai dat > Phu de.
// Test nay giu hai ben khop: moi lenh Tauri ma thanh cong cu goi phai co mot dieu khien tuong ung o tab Cai dat
// (qua src/lib/api.ts), de them mot nut moi vao thanh ma quen tab Cai dat se do test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const rd = (rel: string) => readFileSync(new URL(rel, import.meta.url), "utf8");
const toolbar = rd("./SubtitleApp.svelte");
const tab = rd("../screens/SubtitleTab.svelte");
const api = rd("../lib/api.ts");

const camel = (cmd: string) => cmd.replace(/_([a-z])/g, (_m, c: string) => c.toUpperCase());

test("moi lenh subtitle_* cua thanh cong cu co dieu khien tuong ung trong tab Cai dat", () => {
  const cmds = [...new Set([...toolbar.matchAll(/invoke(?:<[^>]*>)?\(\s*"(subtitle_[a-z_]+)"/g)].map(m => m[1]))].filter(c => c !== "subtitle_lines");
  assert.ok(cmds.length >= 7, `thanh cong cu goi ${cmds.length} lenh: ${cmds.join(", ")}`);
  for (const c of cmds) {
    const fn = camel(c);
    assert.ok(api.includes(`export const ${fn} =`), `api.ts thieu ${fn} cho ${c}`);
    assert.ok(tab.includes(`api.${fn}`), `tab Cai dat > Phu de khong dung api.${fn} (thanh cong cu co ${c}, ban phim khong toi duoc)`);
  }
});

test("tab Cai dat > Phu de co ghi chu loi ban phim, khoa i18n co o ca en va pt-PT", () => {
  assert.match(tab, /sub-kbd-hint/);
  assert.match(tab, /set\.sub\.keyboard/);
  for (const l of ["en", "pt-PT"]) {
    const j = JSON.parse(rd(`../locales/${l}.json`)) as Record<string, string>;
    assert.ok(j["set.sub.keyboard"]?.length > 40, l);
    assert.ok(!j["set.sub.keyboard"].includes("—"), "khong em dash");
  }
});

test("khoa vi tri va click xuyen qua: co o thanh cong cu, tab Cai dat, api, ca hai ngon ngu; khoa chan keo cua so", () => {
  for (const [cmd, fn] of [["subtitle_set_locked", "subtitleSetLocked"], ["subtitle_set_click_through", "subtitleSetClickThrough"]]) {
    assert.ok(toolbar.includes(`"${cmd}"`), `thanh cong cu thieu ${cmd}`);
    assert.ok(tab.includes(`api.${fn}`), `tab Cai dat thieu api.${fn}`);
    assert.ok(api.includes(`export const ${fn} =`), fn);
  }
  // Khoa: kéo cua so (startDragging) phai bi chan khi position_locked.
  assert.match(toolbar, /e\.button === 0 && !s\.position_locked/);
  for (const l of ["en", "pt-PT"]) {
    const j = JSON.parse(rd(`../locales/${l}.json`)) as Record<string, string>;
    for (const k of ["sub.lock", "sub.lock.note", "sub.clickthrough", "sub.clickthrough.note"]) {
      assert.ok(j[k]?.length > 5, `${l}:${k}`);
      assert.ok(!j[k].includes("\u2014"), "khong em dash");
    }
  }
});
