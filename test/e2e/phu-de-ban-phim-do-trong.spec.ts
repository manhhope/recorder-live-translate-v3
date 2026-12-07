// Truoc ban 1 (danh gia thuong mai 2, C3 va V3): do trong nen phu de khong duoi alpha 0,72, va loi ban phim cho thanh cong cu phu de noi.
// Thanh cong cu o cua so noi (subtitle.html) khong nhan focus ban phim (cua so focusable(false) de khong cuop focus cua cuoc hop),
// nen loi thay the chinh thuc la tab Cai dat > Phu de: co du moi dieu khien cua thanh, chay duoc bang ban phim.
import { test, expect } from "./fixtures.ts";
import type { Page } from "@playwright/test";

async function openSubtitleTab(page: Page, rlt: any) {
  await rlt.nav("nav.settings").click();
  await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t("set.tab.subtitle") }).click();
}
const last = async (rlt: any, cmd: string) => (await rlt.calls(cmd)).map((c: any) => c.args);

for (const loc of ["en", "pt-PT"] as const) {
  test(`thanh truot do trong (tab Cai dat): toi da 28 (alpha nen 0,72), buoc 2 ${loc}`, async ({ page, rlt }) => {
    await rlt.open({ locale: loc });
    await openSubtitleTab(page, rlt);
    const sl = page.getByRole("slider", { name: rlt.t("sub.opacity") });
    await expect(sl).toHaveAttribute("min", "0");
    await expect(sl).toHaveAttribute("max", "28");
    await expect(sl).toHaveAttribute("step", "2");
    await sl.focus();
    await page.keyboard.press("Home");
    await page.keyboard.press("End");
    expect(await last(rlt, "subtitle_set_opacity")).toEqual([{ percent: 0 }, { percent: 28 }]);
    await expect(page.getByText(rlt.t("set.sub.opacity", { n: 28 }))).toBeVisible();
    // Phim mui ten khong day vuot tran.
    await page.keyboard.press("ArrowRight");
    expect((await sl.inputValue())).toBe("28");
  });

  test(`tab Cai dat > Phu de: co ghi chu loi ban phim va moi dieu khien cua thanh cong cu chay bang ban phim ${loc}`, async ({ page, rlt }) => {
    await rlt.open({ locale: loc });
    await openSubtitleTab(page, rlt);
    await expect(page.getByTestId("sub-kbd-hint")).toHaveText(rlt.t("set.sub.keyboard"));

    // Tu cho tab xuat phat, chi dung phim: Tab toi tung dieu khien roi Enter/Space/Mui ten.
    const press = async (locator: ReturnType<Page["locator"]>, key: string) => { await locator.focus(); await expect(locator).toBeFocused(); await page.keyboard.press(key); };
    const modeSeg = page.getByRole("group", { name: rlt.t("sub.mode.label") });
    await press(modeSeg.getByRole("button", { name: rlt.t("sub.mode.translation") }), "Enter");
    expect(await last(rlt, "subtitle_set_mode")).toEqual([{ mode: "translation_only" }]);

    await press(page.getByRole("button", { name: rlt.t("sub.font.increase"), exact: true }), "Enter");
    await press(page.getByRole("button", { name: rlt.t("sub.font.decrease"), exact: true }), "Space");
    expect(await last(rlt, "subtitle_font_step")).toEqual([{ delta: 2 }, { delta: -2 }]);

    const sw = page.getByRole("switch", { name: rlt.t("sub.hideshare") });
    await press(sw, "Space");
    expect(await last(rlt, "subtitle_set_hidden")).toEqual([{ hidden: true }]);

    // Mau: o chon mau nhan focus bang ban phim (hop chon mau he dieu hanh mo bang Enter/Space; test dat gia tri qua su kien change).
    for (const k of ["sub.color.source", "sub.color.translation"]) {
      const c = page.getByLabel(rlt.t(k), { exact: true });
      await c.focus(); await expect(c).toBeFocused();
    }
    await press(page.getByRole("button", { name: rlt.t("set.sub.resetall") }), "Enter");
    expect(await last(rlt, "subtitle_reset_colors")).toHaveLength(1);
    await press(page.getByRole("button", { name: rlt.t("sub.resetposition") }), "Enter");
    expect(await last(rlt, "subtitle_reset_position")).toHaveLength(1);

    // Mo/dong cua so phu de cung bang ban phim.
    await press(page.getByRole("button", { name: rlt.t("set.sub.open") }), "Enter");
    expect(await last(rlt, "subtitle_open")).toHaveLength(1);
    await press(page.getByRole("button", { name: rlt.t("sub.close"), exact: true }), "Enter");
    expect(await last(rlt, "subtitle_close")).toHaveLength(1);
  });

  test(`tab Cai dat > Phu de: Tab di qua het cac dieu khien theo thu tu, khong bay focus ${loc}`, async ({ page, rlt }) => {
    await rlt.open({ locale: loc });
    await openSubtitleTab(page, rlt);
    const first = page.getByRole("button", { name: rlt.t("set.sub.open") });
    await first.focus();
    const seen: string[] = [];
    for (let i = 0; i < 14; i++) {
      await page.keyboard.press("Tab");
      seen.push(await page.evaluate(() => { const e = document.activeElement as HTMLElement; return e.getAttribute("aria-label") || e.textContent?.trim() || e.tagName; }));
    }
    for (const want of [rlt.t("sub.opacity"), rlt.t("sub.color.source"), rlt.t("sub.color.translation"), rlt.t("sub.hideshare"), rlt.t("set.sub.resetall"), rlt.t("sub.resetposition")]) {
      expect(seen, `Tab phai toi duoc "${want}"`).toContain(want);
    }
  });

  test(`cua so phu de noi: thanh truot do trong cung toi da 28 va khong the dat nen nhat hon alpha 0,72 ${loc}`, async ({ page, rlt }) => {
    await rlt.open({ locale: loc });
    await page.goto("/subtitle.html");
    const sl = page.getByRole("slider", { name: rlt.t("sub.opacity") });
    await expect(sl).toHaveAttribute("max", "28");
    // Gia tri cu da luu o muc thap hon (80) van ve nen toi thieu 0,72: Rust da keo ve 28, giao dien con chan them mot lop.
    await page.evaluate(() => (window as any).__rlt.emitEvent("subtitle://settings", { display_mode: "bilingual", font_size_pt: 18, source_color: "#D0D6DC", translation_color: "#FFFFFF", opacity_percent: 80, hidden_from_capture: true, position_locked: false, click_through: false }));
    const bg = await page.locator(".sub").evaluate(e => getComputedStyle(e).backgroundColor);
    const alpha = Number(bg.match(/rgba?\([^)]*?,\s*([\d.]+)\)$/)?.[1] ?? 1);
    expect(alpha).toBeGreaterThanOrEqual(0.72);
  });
}
