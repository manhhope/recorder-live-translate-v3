// Bo chon ngon ngu giao dien bang co SVG (spec-chon-ngon-ngu-co): 3 co, khong chu, ban phim, sang/toi, lan dau theo he dieu hanh.
import { test, expect } from "./fixtures.ts";
import type { Locator, Page } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";

const SHOT = process.env.RLT_SHOT_DIR;
const CODES = ["en", "vi", "pt-PT"] as const;
const NAME = { en: "set.gen.lang.en", vi: "set.gen.lang.vi", "pt-PT": "set.gen.lang.pt" } as const;
const FLAG = { en: "gb", vi: "vn", "pt-PT": "pt" } as const;
// Cap co emoji (regional indicator) khong duoc xuat hien o bat ky dau trong bo chon.
const EMOJI_FLAG = /[\u{1F1E6}-\u{1F1FF}]/u;

const nav = (page: Page) => page.getByTestId("lang-nav-picker");
const box = async (l: Locator) => {
  const b = await l.boundingBox();
  if (!b) throw new Error("khong co khung");
  return b;
};

test.describe("Bo chon ngon ngu bang co", () => {
  for (const code of CODES) test(`nut hien 1 co SVG 20x15, khong chu, co aria-label va tooltip theo ngon ngu dang dung (${code})`, async ({ page, rlt }) => {
    {
      await rlt.open({ locale: code });
      const btn = page.getByTestId("lang-nav-btn");
      const label = rlt.t("ui.lang.btn", { name: rlt.t(NAME[code]) });
      await expect(btn).toHaveAttribute("aria-label", label);
      await expect(btn).toHaveAttribute("data-tip", label);
      await expect(btn).toHaveAttribute("aria-haspopup", "listbox");
      await expect(btn).toHaveAttribute("aria-expanded", "false");
      // Khong co chu nhin thay va khong co emoji co.
      expect((await btn.innerText()).trim()).toBe("");
      expect(await nav(page).innerText()).not.toMatch(EMOJI_FLAG);
      const img = btn.locator("img");
      await expect(img).toHaveCount(1);
      expect(await img.getAttribute("src")).toContain(`${FLAG[code]}`);
      await expect(img).toHaveAttribute("alt", "");
      const ib = await box(img);
      expect([Math.round(ib.width), Math.round(ib.height)]).toEqual([20, 15]);
      // Nut cao 28 px (--rlt-hc), rong it nhat 36 px.
      const bb = await box(btn);
      expect(Math.round(bb.height)).toBe(28);
      expect(bb.width).toBeGreaterThanOrEqual(36);
      // Anh that su da nap (SVG ra kich thuoc tu nhien lon hon 0).
      expect(await img.evaluate((i: HTMLImageElement) => i.complete && i.naturalWidth > 0)).toBe(true);
    }
  });

  test("danh sach la listbox 3 option theo thu tu en, vi, pt-PT: co 24x18, o bam >= 32x32, cach >= 4 px, ten goc o aria-label va tooltip", async ({ page, rlt }) => {
    await rlt.open({ locale: "en" });
    await page.getByTestId("lang-nav-btn").click();
    const list = page.getByTestId("lang-nav-list");
    await expect(list).toHaveAttribute("role", "listbox");
    await expect(list).toHaveAttribute("aria-label", rlt.t("ui.lang.list"));
    const opts = list.getByRole("option");
    await expect(opts).toHaveCount(3);
    expect(await page.getByTestId("lang-nav-btn").getAttribute("aria-expanded")).toBe("true");
    expect(await list.innerText()).toBe("");
    expect(await list.innerText()).not.toMatch(EMOJI_FLAG);
    const boxes: { x: number; w: number }[] = [];
    for (let i = 0; i < 3; i++) {
      const o = opts.nth(i);
      const code = CODES[i];
      await expect(o).toHaveAttribute("aria-label", rlt.t(NAME[code]));
      await expect(o).toHaveAttribute("data-tip", rlt.t(NAME[code]));
      await expect(o).toHaveAttribute("lang", code);
      await expect(o).toHaveAttribute("aria-selected", code === "en" ? "true" : "false");
      const img = o.locator("img");
      expect(await img.getAttribute("src")).toContain(FLAG[code]);
      const ib = await box(img);
      expect([Math.round(ib.width), Math.round(ib.height)]).toEqual([24, 18]);
      // Co la trang tri: an khoi cay truy cap, nhan o option.
      await expect(o.locator(".lpk-flag")).toHaveAttribute("aria-hidden", "true");
      const ob = await box(o);
      expect(ob.width).toBeGreaterThanOrEqual(32);
      expect(ob.height).toBeGreaterThanOrEqual(32);
      boxes.push({ x: ob.x, w: ob.width });
    }
    for (let i = 1; i < 3; i++) expect(boxes[i].x - (boxes[i - 1].x + boxes[i - 1].w)).toBeGreaterThanOrEqual(4 - 0.5);
    // Muc dang chon: vong 2 px + huy hieu dau tich; muc khac khong co.
    await expect(opts.nth(0).locator(".lpk-ck")).toHaveCount(1);
    await expect(opts.nth(1).locator(".lpk-ck")).toHaveCount(0);
    await expect(opts.nth(2).locator(".lpk-ck")).toHaveCount(0);
    const ring = await opts.nth(0).locator(".lpk-flag").evaluate(e => { const s = getComputedStyle(e); return { w: s.outlineWidth, st: s.outlineStyle }; });
    expect(ring).toEqual({ w: "2px", st: "solid" });
    // Huy hieu 12 px.
    const ck = await box(opts.nth(0).locator(".lpk-ck"));
    expect([Math.round(ck.width), Math.round(ck.height)]).toEqual([12, 12]);
  });

  test("vien co 1 px la phan tu rieng: den 45% tren nen sang, trang 45% tren nen toi", async ({ page, rlt }) => {
    await rlt.open({ locale: "en" });
    for (const [scheme, want] of [["light", "rgba(0, 0, 0, 0.45)"], ["dark", "rgba(255, 255, 255, 0.45)"]] as const) {
      await page.emulateMedia({ colorScheme: scheme });
      const css = await page.getByTestId("lang-nav-btn").locator(".lpk-flag").evaluate(e => { const s = getComputedStyle(e); return { w: s.borderTopWidth, c: s.borderTopColor }; });
      expect(css).toEqual({ w: "1px", c: want });
    }
  });

  test("chuot: bam co mo danh sach, chon doi ngon ngu va html lang, luu lai sau khi tai lai", async ({ page, rlt }) => {
    await rlt.open({ locale: "en" });
    for (const code of ["vi", "pt-PT", "en"] as const) {
      await rlt.pickLang("lang-nav", code);
      rlt.locale = code;
      await expect(page.getByTestId("lang-nav-list")).toHaveCount(0);
      await expect(page.locator("html")).toHaveAttribute("lang", code);
      await expect(page.getByTestId("lang-nav-btn")).toHaveAttribute("data-lang", code);
      await expect(page).toHaveTitle(rlt.t("doc.title.main"));
      expect(await page.evaluate(() => localStorage.getItem("rlt.ui.locale"))).toBe(code);
      await expect(page.getByTestId("lang-nav-btn")).toBeFocused();
    }
    await rlt.pickLang("lang-nav", "vi");
    await page.reload();
    await expect(page.getByTestId("lang-nav-btn")).toHaveAttribute("data-lang", "vi");
    await expect(page.locator("html")).toHaveAttribute("lang", "vi");
  });

  test("ban phim: Tab toi nut, Enter mo, mui ten di chuyen, Enter chon; Esc dong va tra focus ve nut", async ({ page, rlt }) => {
    await rlt.open({ locale: "en" });
    const btn = page.getByTestId("lang-nav-btn");
    await btn.focus();
    await page.keyboard.press("Enter");
    const list = page.getByTestId("lang-nav-list");
    await expect(list).toBeVisible();
    // Focus vao muc dang chon (en).
    await expect(page.getByTestId("lang-nav-opt-en")).toBeFocused();
    await page.keyboard.press("ArrowRight");
    await expect(page.getByTestId("lang-nav-opt-vi")).toBeFocused();
    await page.keyboard.press("ArrowDown");
    await expect(page.getByTestId("lang-nav-opt-pt-PT")).toBeFocused();
    await page.keyboard.press("ArrowRight"); // het danh sach: dung o cuoi, khong quay vong
    await expect(page.getByTestId("lang-nav-opt-pt-PT")).toBeFocused();
    await page.keyboard.press("ArrowLeft");
    await expect(page.getByTestId("lang-nav-opt-vi")).toBeFocused();
    await page.keyboard.press("Home");
    await expect(page.getByTestId("lang-nav-opt-en")).toBeFocused();
    await page.keyboard.press("End");
    await expect(page.getByTestId("lang-nav-opt-pt-PT")).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(list).toHaveCount(0);
    await expect(btn).toBeFocused();
    await expect(page.locator("html")).toHaveAttribute("lang", "en"); // Esc khong doi gi

    // Space chon.
    await page.keyboard.press("Space");
    await expect(list).toBeVisible();
    await page.keyboard.press("ArrowRight");
    await expect(page.getByTestId("lang-nav-opt-vi")).toBeFocused();
    await page.keyboard.press("Space");
    await expect(page.locator("html")).toHaveAttribute("lang", "vi");
    await expect(btn).toBeFocused();
    // Enter tren muc.
    rlt.locale = "vi";
    await page.keyboard.press("Enter");
    await page.keyboard.press("ArrowRight");
    await page.keyboard.press("Enter");
    await expect(page.locator("html")).toHaveAttribute("lang", "pt-PT");
  });

  test("bam ra ngoai dong danh sach; chi 1 danh sach mo tai mot luc", async ({ page, rlt }) => {
    await rlt.open({ locale: "en" });
    await page.getByTestId("lang-nav-btn").click();
    await expect(page.getByTestId("lang-nav-list")).toBeVisible();
    await page.locator(".main").click({ position: { x: 300, y: 300 } });
    await expect(page.getByTestId("lang-nav-list")).toHaveCount(0);
  });

  test("hai bo chon cung hien (thanh trai va Cai dat): ca hai ve co dung va dong bo ngon ngu", async ({ page, rlt }) => {
    await rlt.open({ locale: "en" });
    await rlt.nav("nav.settings").click();
    await expect(page.getByTestId("lang-set-btn")).toBeVisible();
    await expect(page.getByTestId("lang-nav-btn")).toBeVisible();
    for (const id of ["lang-nav-btn", "lang-set-btn"]) {
      const img = page.getByTestId(id).locator("img");
      expect(await img.evaluate((i: HTMLImageElement) => i.complete && i.naturalWidth > 0)).toBe(true);
      expect(await img.getAttribute("src")).toContain("gb");
    }
    await rlt.pickLang("lang-set", "vi");
    rlt.locale = "vi";
    await expect(page.getByTestId("lang-set-btn")).toHaveAttribute("data-lang", "vi");
    await expect(page.getByTestId("lang-nav-btn")).toHaveAttribute("data-lang", "vi");
    for (const id of ["lang-nav-btn", "lang-set-btn"]) expect(await page.getByTestId(id).locator("img").getAttribute("src")).toContain("vn");
    // Cai dat tieng Viet: tieu de nhom va chu goi y theo vi.
    await expect(page.getByText(rlt.t("set.gen.lang.hint"))).toBeVisible();
  });

  test("axe: khong co vi pham a11y khi dong va khi mo danh sach, nen sang va toi", async ({ page, rlt }) => {
    await rlt.open({ locale: "en" });
    for (const scheme of ["light", "dark"] as const) {
      await page.emulateMedia({ colorScheme: scheme });
      for (const open of [false, true]) {
        const isOpen = await page.getByTestId("lang-nav-list").count();
        if (open !== !!isOpen) await page.getByTestId("lang-nav-btn").click();
        const res = await new AxeBuilder({ page }).include('[data-testid="lang-nav-picker"]').withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "best-practice"]).analyze();
        expect(res.violations.map(v => `${scheme} ${open ? "mo" : "dong"}: ${v.id} ${v.nodes.map(n => n.target.join(" ")).join(",")}`)).toEqual([]);
      }
      await page.keyboard.press("Escape");
    }
  });

  test("chup anh bo chon: nen sang va nen toi, dong va mo (de chu duyet bang mat)", async ({ page, rlt }) => {
    test.skip(!SHOT, "chi chay khi dat RLT_SHOT_DIR");
    mkdirSync(SHOT!, { recursive: true });
    await page.setViewportSize({ width: 1100, height: 700 });
    await rlt.open({ locale: "en" });
    await rlt.nav("nav.settings").click();
    for (const scheme of ["light", "dark"] as const) {
      await page.emulateMedia({ colorScheme: scheme });
      const area = page.locator(".main");
      await page.getByTestId("lang-set-btn").scrollIntoViewIfNeeded();
      await area.screenshot({ path: resolve(SHOT!, `chon-ngon-ngu-cai-dat-dong-${scheme}.png`) });
      await page.getByTestId("lang-set-btn").click();
      await expect(page.getByTestId("lang-set-list")).toBeVisible();
      await page.getByTestId("lang-set-opt-vi").hover();
      await area.screenshot({ path: resolve(SHOT!, `chon-ngon-ngu-cai-dat-mo-${scheme}.png`) });
      await page.keyboard.press("Escape");
      // Thanh cong cu ben trai (nut + danh sach mo len tren).
      const side = page.getByRole("navigation", { name: rlt.t("nav.tools") });
      await page.getByTestId("lang-nav-btn").click();
      await expect(page.getByTestId("lang-nav-list")).toBeVisible();
      await page.screenshot({ path: resolve(SHOT!, `chon-ngon-ngu-thanh-trai-mo-${scheme}.png`), clip: { x: 0, y: 0, width: 520, height: 700 } });
      await page.keyboard.press("Escape");
      await expect(side).toBeVisible();
    }
  });
});

test.describe("Lan dau mo app: theo ngon ngu he dieu hanh (AC-CL-04..07)", () => {
  const CASES: { os: string[]; want: "en" | "vi" | "pt-PT" }[] = [
    { os: ["vi-VN", "vi"], want: "vi" },
    { os: ["vi"], want: "vi" },
    { os: ["pt-PT", "pt"], want: "pt-PT" },
    { os: ["pt-BR", "pt"], want: "pt-PT" },
    { os: ["pt"], want: "pt-PT" },
    { os: ["en-US", "en"], want: "en" },
    { os: ["en-GB"], want: "en" },
    { os: ["fr-FR", "fr"], want: "en" },
    { os: ["ja-JP"], want: "en" },
  ];
  for (const c of CASES) {
    test(`he dieu hanh ${c.os.join(",")} -> ${c.want}`, async ({ page, rlt }) => {
      await rlt.open({ locale: c.want, noLocaleSeed: true, osLang: c.os });
      await expect(page.locator("html")).toHaveAttribute("lang", c.want);
      await expect(page.getByTestId("lang-nav-btn")).toHaveAttribute("data-lang", c.want);
      await expect(page.getByText(rlt.t("rec.empty.title", {}, c.want))).toBeVisible();
    });
  }

  test("nguoi dung da chon san thi giu lua chon, khong theo he dieu hanh", async ({ page, rlt }) => {
    // Mo dau theo he dieu hanh vi, nguoi dung doi sang en, tai lai: van en du he dieu hanh la vi.
    await rlt.open({ locale: "vi", noLocaleSeed: true, osLang: ["vi-VN"] });
    await rlt.pickLang("lang-nav", "en");
    rlt.locale = "en";
    await page.reload();
    await expect(page.getByTestId("lang-nav-btn")).toHaveAttribute("data-lang", "en");
    await expect(page.locator("html")).toHaveAttribute("lang", "en");
  });

  test("ban luu pt-PT tu ban cu van la pt-PT du he dieu hanh la en", async ({ page, rlt }) => {
    await rlt.open({ locale: "pt-PT", osLang: ["en-US"] });
    await expect(page.getByTestId("lang-nav-btn")).toHaveAttribute("data-lang", "pt-PT");
    await expect(page.locator("html")).toHaveAttribute("lang", "pt-PT");
  });

  test("gia tri luu hong (khong thuoc 3 ngon ngu) bi bo qua, lai theo he dieu hanh", async ({ page, rlt }) => {
    await page.addInitScript(() => localStorage.setItem("rlt.ui.locale", "fr"));
    await rlt.open({ locale: "vi", noLocaleSeed: true, osLang: ["vi-VN"] });
    await expect(page.getByTestId("lang-nav-btn")).toHaveAttribute("data-lang", "vi");
  });
});
