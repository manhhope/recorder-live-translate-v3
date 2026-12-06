// UX-2 ha tang: axe-core cho 6 man chinh (en va pt-PT), thu tu Tab, va prefers-reduced-motion.
// Danh sach vi pham da biet nam o KNOWN, moi dong co ly do; vi pham MOI (khong co trong KNOWN) lam test do.
// Moi lan chay in toan bo ket qua axe (rule, so nut, muc do) vao console va dinh kem file JSON de bao cao.
import AxeBuilder from "@axe-core/playwright";
import type { Page, TestInfo } from "@playwright/test";
import { test, expect } from "./fixtures.ts";

type Rlt = any;
const LOCALES = ["en", "pt-PT"] as const;

const goSettingsTab = async (page: Page, rlt: Rlt, key: string) => {
  await rlt.nav("nav.settings").click();
  await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t(key) }).click();
};

interface Screen { name: string; go: (page: Page, rlt: Rlt) => Promise<void> }
const SCREENS: Screen[] = [
  { name: "record", go: async () => {} },
  { name: "sessions", go: async (_p, rlt) => { await rlt.nav("nav.sessions").click(); } },
  { name: "settings-general", go: (p, r) => goSettingsTab(p, r, "set.tab.general") },
  { name: "settings-translate", go: (p, r) => goSettingsTab(p, r, "set.tab.translate") },
  { name: "settings-subtitle", go: (p, r) => goSettingsTab(p, r, "set.tab.subtitle") },
  { name: "settings-permissions", go: (p, r) => goSettingsTab(p, r, "set.tab.permissions") },
];

/** Vi pham axe da biet va CHUA sua (rule id -> ly do). De trong = khong co vi pham nao duoc chap nhan. */
const KNOWN: Record<string, string> = {
  "page-has-heading-one": "best-practice, muc vua: app khong co h1, moi tab mo bang h3. Sua can doi toan bo thu bac tieu de cua moi man (h3 thanh h2) va mockup chua co; ghi cho chu quyet.",
};

const prep = async (page: Page, rlt: Rlt, locale: (typeof LOCALES)[number]) => {
  // Hop "chao mung quyen" chan man hinh khi thieu quyen bat buoc; tat de do dung man nguoi dung dang xem.
  await page.addInitScript(() => localStorage.setItem("rlt.ui.permWelcomeOff", "1"));
  await rlt.open({ locale });
};

test.describe("UX-2 axe-core: 6 man chinh", () => {
  for (const locale of LOCALES) {
    for (const sc of SCREENS) {
      test(`${sc.name} ${locale}: khong co vi pham axe ngoai danh sach da biet`, async ({ page, rlt }, info: TestInfo) => {
        await prep(page, rlt, locale);
        await sc.go(page, rlt);
        await page.waitForTimeout(250);
        const res = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "best-practice"]).analyze();
        const summary = res.violations.map(v => ({ id: v.id, impact: v.impact, nodes: v.nodes.length, help: v.help, targets: v.nodes.slice(0, 5).map(n => n.target.join(" ")) }));
        await info.attach(`axe-${sc.name}-${locale}.json`, { body: JSON.stringify({ passes: res.passes.length, violations: summary }, null, 2), contentType: "application/json" });
        console.log(`AXE ${sc.name} ${locale}: passes=${res.passes.length} violations=${res.violations.length} ${JSON.stringify(summary)}`);
        const fresh = summary.filter(v => !(v.id in KNOWN));
        expect(fresh, `vi pham axe moi: ${JSON.stringify(fresh, null, 2)}`).toEqual([]);
      });
    }
  }
});

test.describe("UX-2 axe-core: che do toi", () => {
  test("man Ghi o che do toi: khong co vi pham axe ngoai danh sach da biet", async ({ page, rlt }, info: TestInfo) => {
    await page.emulateMedia({ colorScheme: "dark" });
    await prep(page, rlt, "en");
    await page.waitForTimeout(250);
    const res = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "best-practice"]).analyze();
    const summary = res.violations.map(v => ({ id: v.id, impact: v.impact, nodes: v.nodes.length, targets: v.nodes.slice(0, 5).map(n => n.target.join(" ")) }));
    await info.attach("axe-record-dark.json", { body: JSON.stringify({ passes: res.passes.length, violations: summary }, null, 2), contentType: "application/json" });
    console.log(`AXE record-dark en: passes=${res.passes.length} violations=${res.violations.length} ${JSON.stringify(summary)}`);
    expect(summary.filter(v => !(v.id in KNOWN))).toEqual([]);
  });
});

test.describe("UX-2 thu tu Tab", () => {
  /** Nhan Tab lien tuc, ghi lai phan tu dang focus cho den khi quay vong hoac chay het gioi han. */
  const tabWalk = async (page: Page, limit = 120) => {
    const stops: { tag: string; name: string; top: number; left: number; visible: boolean; pos: number }[] = [];
    let prev: Node | null = null;
    for (let i = 0; i < limit; i++) {
      await page.keyboard.press("Tab");
      const s = await page.evaluate(() => {
        const e = document.activeElement as HTMLElement | null;
        if (!e || e === document.body) return null;
        const r = e.getBoundingClientRect();
        const cs = getComputedStyle(e);
        const all = Array.from(document.querySelectorAll("*"));
        return {
          tag: e.tagName.toLowerCase() + (e.getAttribute("role") ? `[${e.getAttribute("role")}]` : ""),
          name: (e.getAttribute("aria-label") || e.textContent || e.getAttribute("title") || "").trim().replace(/\s+/g, " ").slice(0, 40),
          top: Math.round(r.top), left: Math.round(r.left),
          visible: r.width > 0 && r.height > 0 && cs.visibility !== "hidden" && cs.display !== "none",
          pos: all.indexOf(e),
        };
      });
      if (!s) break;
      if (stops.length && stops[0].pos === s.pos && stops[0].name === s.name) break; // quay vong
      stops.push(s);
      prev = null;
    }
    void prev;
    return stops;
  };

  for (const sc of SCREENS) {
    test(`${sc.name}: khong co tabindex duong, moi diem dung thay duoc, thu tu Tab theo thu tu DOM`, async ({ page, rlt }, info: TestInfo) => {
      await prep(page, rlt, "en");
      await sc.go(page, rlt);
      await page.waitForTimeout(150);
      const positive = await page.evaluate(() => Array.from(document.querySelectorAll("[tabindex]")).filter(e => Number(e.getAttribute("tabindex")) > 0).length);
      expect(positive, "khong duoc co tabindex > 0").toBe(0);
      await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
      const stops = await tabWalk(page);
      await info.attach(`tab-${sc.name}.json`, { body: JSON.stringify(stops, null, 2), contentType: "application/json" });
      console.log(`TAB ${sc.name}: ${stops.length} diem dung: ${stops.slice(0, 12).map(s => `${s.tag}:${s.name}`).join(" > ")}`);
      expect(stops.length).toBeGreaterThanOrEqual(3);
      const hidden = stops.filter(s => !s.visible);
      expect(hidden, `diem dung Tab khong thay duoc: ${JSON.stringify(hidden)}`).toEqual([]);
      for (let i = 1; i < stops.length; i++) expect(stops[i].pos, `Tab nhay nguoc DOM o buoc ${i}: ${stops[i - 1].name} -> ${stops[i].name}`).toBeGreaterThan(stops[i - 1].pos);
    });
  }

  test("man Ghi: Tab di tu thanh dieu huong sang nut Bat dau roi ra ngoai, khong ket", async ({ page, rlt }) => {
    await prep(page, rlt, "en");
    await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
    const stops = await tabWalk(page);
    const names = stops.map(s => s.name);
    const start = names.findIndex(n => n.startsWith(rlt.t("tool.start")));
    expect(start, `khong thay nut Bat dau trong ${names.join(" | ")}`).toBeGreaterThan(-1);
    const navIdx = names.findIndex(n => n.startsWith(rlt.t("nav.record")));
    expect(navIdx).toBeGreaterThan(-1);
    expect(navIdx).toBeLessThan(start);
  });
});

test.describe("UX-2 prefers-reduced-motion", () => {
  /** Chen dung cac lop dong (xoay, khung xuong, thanh tien do) vao trang roi do kieu tinh toan that. */
  const probe = (page: Page) => page.evaluate(() => {
    const host = document.createElement("div");
    host.id = "motion-probe";
    host.innerHTML = `<span class="spin"><i class="i"></i></span><div class="skel"><i></i></div><div class="qbar"><i></i></div>`;
    document.body.appendChild(host);
    const of = (sel: string) => { const cs = getComputedStyle(host.querySelector(sel)!); return { anim: cs.animationName, dur: cs.transitionDuration }; };
    const out = { spin: of(".spin .i"), skel: of(".skel i"), qbar: of(".qbar > i") };
    host.remove();
    return out;
  });
  const animating = (page: Page) => page.evaluate(() => Array.from(document.querySelectorAll("body *")).filter(e => {
    const cs = getComputedStyle(e);
    return cs.animationName !== "none" && cs.animationDuration !== "0s";
  }).map(e => e.tagName.toLowerCase() + "." + e.className).slice(0, 10));

  test("khong chon giam chuyen dong: spinner va khung xuong chay (dau chung de bai test nay co nghia)", async ({ page, rlt }) => {
    await page.emulateMedia({ reducedMotion: "no-preference" });
    await prep(page, rlt, "en");
    const p = await probe(page);
    expect(p.spin.anim).not.toBe("none");
    expect(p.skel.anim).not.toBe("none");
  });

  test("giam chuyen dong: spinner, khung xuong, thanh tien do dung han; khong man nao con hoat anh chay", async ({ page, rlt }) => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await prep(page, rlt, "en");
    const p = await probe(page);
    expect(p.spin.anim).toBe("none");
    expect(p.skel.anim).toBe("none");
    expect(p.qbar.dur).toMatch(/^0s(, 0s)*$/);
    for (const sc of SCREENS) {
      await sc.go(page, rlt);
      await page.waitForTimeout(100);
      expect(await animating(page), sc.name).toEqual([]);
    }
  });

  test("cua so phu de: thanh nut het hieu ung mo dan khi giam chuyen dong", async ({ page, rlt }) => {
    await page.emulateMedia({ reducedMotion: "no-preference" });
    await prep(page, rlt, "en");
    await page.goto("/subtitle.html");
    await expect(page.locator(".tools")).toHaveCount(1);
    expect(await page.locator(".tools").evaluate(e => getComputedStyle(e).transitionDuration)).toBe("0.15s");
    await page.emulateMedia({ reducedMotion: "reduce" });
    expect(await page.locator(".tools").evaluate(e => getComputedStyle(e).transitionDuration)).toBe("0s");
  });
});
