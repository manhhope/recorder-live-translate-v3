// DEV-F (unslop): focus ban phim va axe-core cho 3 man: Ghi, Bien ban (the min-card trong cua so Hoi AI), Gioi thieu.
// Vi pham axe CO SAN duoc GHI LAI trong KNOWN (rule id -> ly do), khong an; vi pham MOI lam test do.
// Moi lan chay in ket qua axe ra console va dinh kem file JSON.
import AxeBuilder from "@axe-core/playwright";
import type { Page, TestInfo } from "@playwright/test";
import { test, expect, type Rlt } from "./fixtures.ts";
import { SHOW_LEGAL_LINKS } from "../../src/lib/support.ts";

const LOCALES = ["en", "pt-PT"] as const;
const TAGS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "best-practice"];

/** Vi pham axe da biet va CHUA sua, theo man hinh. De trong = khong chap nhan vi pham nao. */
const KNOWN: Record<string, Record<string, string>> = {
  record: {
    "page-has-heading-one": "best-practice, muc vua: app khong co h1, moi man mo bang h3 (trung voi vi pham da ghi o ux-2-a11y-axe-tab-motion). Sua can doi thu bac tieu de cua moi man; chua lam, ghi cho chu quyet.",
  },
  minutes: {
    "page-has-heading-one": "best-practice, muc vua: app khong co h1, moi man mo bang h3 (trung voi vi pham da ghi o ux-2-a11y-axe-tab-motion). Sua can doi thu bac tieu de cua moi man; chua lam, ghi cho chu quyet.",
    "landmark-one-main": "best-practice, muc vua: cua so Hoi AI (ask-ai.html) khong co the <main>; noi dung nam trong div. Chua sua, can bo cuc lai khung cua so; ghi cho chu quyet.",
  },
  about: {
    "page-has-heading-one": "best-practice, muc vua: app khong co h1, moi man mo bang h3 (trung voi vi pham da ghi o ux-2-a11y-axe-tab-motion). Sua can doi thu bac tieu de cua moi man; chua lam, ghi cho chu quyet.",
  },
};

const openAbout = async (page: Page, rlt: Rlt) => {
  await rlt.nav("nav.settings").click();
  await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t("set.tab.about") }).click();
};

/** Mo cua so Hoi AI o the Bien ban, dong y, tao ban nhap roi dich de co thanh tab ngon ngu. */
const openMinutes = async (page: Page, rlt: Rlt, loc: (typeof LOCALES)[number]) => {
  await rlt.openAsk({ locale: loc, aiKeys: { gemini: true, openai: false }, minutes: [] }, "s-weekly", true);
  const card = page.getByTestId("min-card");
  await rlt.btn("ask.consent.ok").click();
  await expect(rlt.btn("min.draft.create", card)).toBeEnabled();
  await rlt.btn("min.draft.create", card).click();
  await expect(page.getByTestId("min-draft-label")).toBeVisible();
  await page.getByTestId("min-translate").click();
  await expect(card.getByRole("tab")).toHaveCount(2);
};

const screens: { name: keyof typeof KNOWN; go: (page: Page, rlt: Rlt, loc: (typeof LOCALES)[number]) => Promise<void> }[] = [
  { name: "record", go: async (page, rlt, loc) => { await page.addInitScript(() => localStorage.setItem("rlt.ui.permWelcomeOff", "1")); await rlt.open({ locale: loc }); } },
  { name: "minutes", go: openMinutes },
  { name: "about", go: async (page, rlt, loc) => { await page.addInitScript(() => localStorage.setItem("rlt.ui.permWelcomeOff", "1")); await rlt.open({ locale: loc, whatsNewSeen: "999.0.0" }); await openAbout(page, rlt); } },
];

test.describe("DEV-F axe-core: Ghi, Bien ban, Gioi thieu", () => {
  for (const loc of LOCALES) {
    for (const sc of screens) {
      test(`${sc.name} ${loc}: khong co vi pham axe ngoai danh sach da ghi`, async ({ page, rlt }, info: TestInfo) => {
        await sc.go(page, rlt, loc);
        await page.waitForTimeout(250);
        const res = await new AxeBuilder({ page }).withTags(TAGS).analyze();
        const summary = res.violations.map(v => ({ id: v.id, impact: v.impact, nodes: v.nodes.length, help: v.help, targets: v.nodes.slice(0, 5).map(n => n.target.join(" ")) }));
        await info.attach(`axe-${sc.name}-${loc}.json`, { body: JSON.stringify({ passes: res.passes.length, violations: summary }, null, 2), contentType: "application/json" });
        console.log(`AXE ${sc.name} ${loc}: passes=${res.passes.length} violations=${res.violations.length} ${JSON.stringify(summary)}`);
        const fresh = summary.filter(v => !(v.id in KNOWN[sc.name]));
        expect(fresh, `vi pham axe moi: ${JSON.stringify(fresh, null, 2)}`).toEqual([]);
      });
    }
  }
});

/** Phan tu dang focus co dau hieu focus nhin thay duoc (outline hoac bong do) khi focus bang ban phim. */
const focusRing = (page: Page) => page.evaluate(() => {
  const e = document.activeElement as HTMLElement | null;
  if (!e || e === document.body) return null;
  const cs = getComputedStyle(e);
  const outline = cs.outlineStyle !== "none" && parseFloat(cs.outlineWidth) > 0;
  const shadow = cs.boxShadow !== "none";
  return { name: (e.getAttribute("aria-label") || e.textContent || "").trim().replace(/\s+/g, " ").slice(0, 40), outline, shadow };
});

test.describe("DEV-F focus ban phim", () => {
  test("man Ghi: Tab toi moi diem dung co vong focus nhin thay, nut Bat dau bam duoc bang Enter", async ({ page, rlt }) => {
    await page.addInitScript(() => localStorage.setItem("rlt.ui.permWelcomeOff", "1"));
    await rlt.open({ locale: "en" });
    await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
    const noRing: unknown[] = [];
    let reachedStart = false;
    for (let i = 0; i < 40 && !reachedStart; i++) {
      await page.keyboard.press("Tab");
      const r = await focusRing(page);
      if (!r) break;
      if (!r.outline && !r.shadow) noRing.push(r.name);
      if (r.name.startsWith(rlt.t("tool.start"))) reachedStart = true;
    }
    expect(reachedStart, "Tab khong toi duoc nut Bat dau").toBe(true);
    expect(noRing, `diem dung khong co vong focus: ${JSON.stringify(noRing)}`).toEqual([]);
    await page.keyboard.press("Enter");
    await expect(rlt.btn("tool.stop")).toBeVisible();
  });

  test("man Bien ban: tab ngon ngu la mot diem dung Tab (roving), mui ten doi tab va giu focus nhin thay", async ({ page, rlt }) => {
    await openMinutes(page, rlt, "en");
    const card = page.getByTestId("min-card");
    const tabs = card.getByRole("tab");
    const cur = card.getByRole("tab", { selected: true });
    await cur.focus(); // roving tabindex: chi tab dang chon vao duoc bang Tab
    const curIdx = (await tabs.evaluateAll(els => els.map(e => e.getAttribute("aria-selected")))).indexOf("true");
    // Chi mot tab nam trong thu tu Tab (tabindex 0), tab con lai -1.
    const idx = await tabs.evaluateAll(els => els.map(e => e.getAttribute("tabindex")));
    expect(idx.filter(v => v === "0")).toHaveLength(1);
    await page.keyboard.press("ArrowRight"); // phim da dung: :focus-visible bat
    await expect(tabs.nth((curIdx + 1) % 2)).toBeFocused();
    const ring2 = await focusRing(page);
    expect(ring2 && (ring2.outline || ring2.shadow), `tab dang focus khong co vong focus: ${JSON.stringify(ring2)}`).toBeTruthy();
  });

  test("man Gioi thieu: Tab toi nut dau tien cua the phap ly, vong focus nhin thay (EULA goi open_external khi bat co; con an thi la Giay phep ben thu ba mo hop thoai)", async ({ page, rlt }) => {
    await page.addInitScript(() => localStorage.setItem("rlt.ui.permWelcomeOff", "1"));
    await rlt.open({ locale: "en", whatsNewSeen: "999.0.0" });
    await openAbout(page, rlt);
    await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
    const FIRST = SHOW_LEGAL_LINKS ? "about-eula" : "lic-open"; // hai hang EULA/PRIVACY dang an: nut dau tien cua the la Giay phep ben thu ba
    let ring: Awaited<ReturnType<typeof focusRing>> = null;
    for (let i = 0; i < 80; i++) {
      await page.keyboard.press("Tab");
      if ((await page.evaluate(() => document.activeElement?.getAttribute("data-testid"))) === FIRST) { ring = await focusRing(page); break; }
    }
    expect(ring, `Tab khong toi duoc ${FIRST}`).not.toBeNull();
    expect(ring!.outline || ring!.shadow, `lien ket khong co vong focus: ${JSON.stringify(ring)}`).toBeTruthy();
    await page.keyboard.press("Enter");
    if (SHOW_LEGAL_LINKS) {
      const ext = await rlt.calls("open_external");
      expect(ext.length).toBeGreaterThanOrEqual(1);
      await page.keyboard.press("Tab");
      const next = await page.evaluate(() => (document.activeElement as HTMLElement | null)?.getAttribute("data-testid"));
      expect(next).toBe("about-privacy");
    } else {
      await expect(page.getByTestId("licences-dialog")).toBeVisible();
      expect((await rlt.calls("open_external")).length).toBe(0);
    }
  });
});
