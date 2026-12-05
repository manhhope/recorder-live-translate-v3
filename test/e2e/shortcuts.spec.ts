// Tab Phim tat (Cai dat): dung dang tra ve THAT cua Rust (8 hanh dong, ADR-22 QD-3: them main_toggle va screenshot_translate).
import { test, expect } from "./fixtures.ts";
import type { Page } from "@playwright/test";

async function openTab(page: Page, rlt: any) {
  await rlt.nav("nav.settings").click();
  await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t("set.tab.shortcuts") }).click();
}
const rows = (page: Page) => page.locator(".rw").filter({ has: page.locator("kbd.acc-kbd") });

test.describe("Cai dat: Phim tat", () => {
  test("hien du 8 hanh dong cua Rust, khong loi trang, khong lo khoa i18n tho", async ({ page, rlt }) => {
    await rlt.open();
    await openTab(page, rlt);
    await expect(page.getByText(rlt.t("set.sc.a.quicktranslate"))).toBeVisible();
    await expect(rows(page)).toHaveCount(8);
    for (const k of ["quicktranslate", "inlinetranslate", "askai", "regioncapture", "subtitletoggle", "recordtoggle", "maintoggle", "screenshottranslate"]) {
      await expect(page.getByText(rlt.t("set.sc.a." + k), { exact: true })).toBeVisible();
    }
    await expect(page.getByText("set.sc.a.", { exact: false })).toHaveCount(0);
  });

  test("doi phim: bam Doi, bam to hop moi -> goi shortcut_rebind voi chuoi Tauri", async ({ page, rlt }) => {
    await rlt.open();
    await openTab(page, rlt);
    const row = rows(page).filter({ hasText: rlt.t("set.sc.a.askai") });
    await row.getByRole("button", { name: rlt.t("set.sc.change") }).click();
    await expect(row.locator("kbd")).toHaveText(rlt.t("set.sc.press"));
    await page.keyboard.press("Meta+Alt+K");
    await expect.poll(async () => (await rlt.calls("shortcut_rebind")).length).toBe(1);
    expect((await rlt.calls("shortcut_rebind"))[0].args).toEqual({ action: "ask_ai", accelerator: "Command+Alt+K" });
    await expect(row.locator("kbd")).toHaveAttribute("aria-label", "Command+Alt+K");
  });

  test("tat tung phim: goi shortcut_set_enabled", async ({ page, rlt }) => {
    await rlt.open();
    await openTab(page, rlt);
    const row = rows(page).filter({ hasText: rlt.t("set.sc.a.subtitletoggle") });
    await row.getByRole("switch").uncheck();
    await expect.poll(async () => (await rlt.calls("shortcut_set_enabled")).length).toBe(1);
    expect((await rlt.calls("shortcut_set_enabled"))[0].args).toEqual({ action: "subtitle_toggle", enabled: false });
  });

  test("hanh dong la tu Rust (chua co mac dinh trong giao dien) khong lam trong ca tab", async ({ page, rlt }) => {
    await rlt.open();
    await page.evaluate(() => { (window as any).__rlt.state.shortcuts.push({ action: "future_action", accelerator: "CommandOrControl+Alt+F", enabled: true, registered: true, error_key: null, error_detail: null }); });
    await openTab(page, rlt);
    await expect(rows(page)).toHaveCount(9);
    rlt.allowConsole.push("[i18n]");
  });

  test("phim mac dinh moi: Hien/an cua so chinh va Dich anh chup man hinh co dung to hop mac dinh", async ({ page, rlt }) => {
    await rlt.open();
    await openTab(page, rlt);
    await expect(page.getByTestId("sc-row-main_toggle").locator("kbd")).toHaveAttribute("aria-label", "CommandOrControl+Alt+O");
    await expect(page.getByTestId("sc-row-screenshot_translate").locator("kbd")).toHaveAttribute("aria-label", "CommandOrControl+Alt+T");
  });

  test("xoa phim bang nut Xoa: goi shortcut_clear, hang thanh Chua gan, nut Xoa va cong tac bi khoa", async ({ page, rlt }) => {
    await rlt.open();
    await openTab(page, rlt);
    const row = page.getByTestId("sc-row-region_capture");
    await page.getByTestId("sc-clear-region_capture").click();
    await expect.poll(async () => (await rlt.calls("shortcut_clear")).length).toBe(1);
    expect((await rlt.calls("shortcut_clear"))[0].args).toEqual({ action: "region_capture" });
    await expect(row.locator("kbd")).toHaveText(rlt.t("set.sc.unassigned"));
    await expect(row).toContainText(rlt.t("set.sc.unassigned.hint"));
    await expect(page.getByTestId("sc-clear-region_capture")).toBeDisabled();
    await expect(row.getByRole("switch")).toBeDisabled();
    // Chua gan thi gan lai duoc bang Doi.
    await row.getByRole("button", { name: rlt.t("set.sc.change") }).click();
    await page.keyboard.press("Meta+Alt+J");
    await expect.poll(async () => (await rlt.calls("shortcut_rebind")).length).toBe(1);
    await expect(row.locator("kbd")).toHaveAttribute("aria-label", "Command+Alt+J");
  });

  test("dang gan phim: Backspace tran xoa phim; Esc huy khong xoa", async ({ page, rlt }) => {
    await rlt.open();
    await openTab(page, rlt);
    const row = page.getByTestId("sc-row-inline_translate");
    await row.getByRole("button", { name: rlt.t("set.sc.change") }).click();
    await page.keyboard.press("Escape");
    expect(await rlt.calls("shortcut_clear")).toHaveLength(0);
    await expect(row.locator("kbd")).not.toHaveText(rlt.t("set.sc.unassigned"));
    await row.getByRole("button", { name: rlt.t("set.sc.change") }).click();
    await page.keyboard.press("Backspace");
    await expect.poll(async () => (await rlt.calls("shortcut_clear")).length).toBe(1);
    expect((await rlt.calls("shortcut_clear"))[0].args).toEqual({ action: "inline_translate" });
    await expect(row.locator("kbd")).toHaveText(rlt.t("set.sc.unassigned"));
  });

  test("tam ngung phim toan cuc khi bat dau gan phim va dang ky lai khi xong (AC-70.1)", async ({ page, rlt }) => {
    await rlt.open();
    await openTab(page, rlt);
    const row = page.getByTestId("sc-row-ask_ai");
    await row.getByRole("button", { name: rlt.t("set.sc.change") }).click();
    await expect.poll(async () => (await rlt.calls("shortcut_suspend")).length).toBe(1);
    expect(await rlt.calls("shortcut_resume")).toHaveLength(0);
    await page.keyboard.press("Escape");
    await expect.poll(async () => (await rlt.calls("shortcut_resume")).length).toBe(1);
    // Gan xong bang to hop moi cung dang ky lai.
    await row.getByRole("button", { name: rlt.t("set.sc.change") }).click();
    await expect.poll(async () => (await rlt.calls("shortcut_suspend")).length).toBe(2);
    await page.keyboard.press("Meta+Alt+K");
    await expect.poll(async () => (await rlt.calls("shortcut_resume")).length).toBe(2);
  });

  test("luat 2 phim bo tro: chu/so chi co mot phim bo tro bi chan, khong goi shortcut_rebind", async ({ page, rlt }) => {
    await rlt.open();
    await openTab(page, rlt);
    const row = page.getByTestId("sc-row-ask_ai");
    await row.getByRole("button", { name: rlt.t("set.sc.change") }).click();
    await page.keyboard.press("Meta+K");
    await expect(row.getByRole("alert")).toContainText(rlt.t("set.sc.needmod2"));
    expect(await rlt.calls("shortcut_rebind")).toHaveLength(0);
    await row.getByRole("button", { name: rlt.t("set.sc.change") }).click();
    await page.keyboard.press("K"); // khong phim bo tro: luat cu
    await expect(row.getByRole("alert")).toContainText(rlt.t("set.sc.needmod"));
    expect(await rlt.calls("shortcut_rebind")).toHaveLength(0);
  });

  test("to hop he dieu hanh giu rieng bi chan ngay o giao dien (AC-70.4)", async ({ page, rlt }) => {
    await rlt.open();
    await openTab(page, rlt);
    const row = page.getByTestId("sc-row-ask_ai");
    await row.getByRole("button", { name: rlt.t("set.sc.change") }).click();
    await page.keyboard.press("Meta+Q");
    await expect(row.getByRole("alert")).toContainText(rlt.t("set.sc.reserved"));
    expect(await rlt.calls("shortcut_rebind")).toHaveLength(0);
  });

  test("trung phim voi hanh dong khac: bao ten hanh dong kia; Dung o day goi xoa roi gan lai", async ({ page, rlt }) => {
    await rlt.open();
    await openTab(page, rlt);
    const row = page.getByTestId("sc-row-ask_ai");
    await row.getByRole("button", { name: rlt.t("set.sc.change") }).click();
    await page.keyboard.press("Meta+Alt+L"); // = CommandOrControl+Alt+L cua subtitle_toggle
    await expect(row.getByRole("alert")).toContainText(rlt.t("set.sc.dup", { other: rlt.t("set.sc.a.subtitletoggle") }));
    expect(await rlt.calls("shortcut_rebind")).toHaveLength(0);
    await page.getByTestId("sc-takeover").click();
    await expect.poll(async () => (await rlt.calls("shortcut_rebind")).length).toBe(1);
    expect((await rlt.calls("shortcut_clear"))[0].args).toEqual({ action: "subtitle_toggle" });
    expect((await rlt.calls("shortcut_rebind"))[0].args).toEqual({ action: "ask_ai", accelerator: "Command+Alt+L" });
    await expect(page.getByTestId("sc-row-subtitle_toggle").locator("kbd")).toHaveText(rlt.t("set.sc.unassigned"));
    await expect(row.locator("kbd")).toHaveAttribute("aria-label", "Command+Alt+L");
  });

  test("khoi phuc tat ca mac dinh: can xac nhan; khong xac nhan thi khong goi", async ({ page, rlt }) => {
    await rlt.open();
    await openTab(page, rlt);
    await page.getByTestId("sc-clear-ask_ai").click();
    await expect(page.getByTestId("sc-row-ask_ai").locator("kbd")).toHaveText(rlt.t("set.sc.unassigned"));
    await page.getByTestId("sc-resetall").click();
    await expect(page.getByText(rlt.t("set.sc.resetall.confirm"))).toBeVisible();
    expect(await rlt.calls("shortcut_reset_all")).toHaveLength(0);
    await page.getByTestId("sc-resetall-yes").click();
    await expect.poll(async () => (await rlt.calls("shortcut_reset_all")).length).toBe(1);
    await expect(page.getByTestId("sc-row-ask_ai").locator("kbd")).toHaveAttribute("aria-label", "CommandOrControl+Shift+A");
  });

  test("doi tu noi khac (shell://shortcuts-changed): bang doc lai tu Rust", async ({ page, rlt }) => {
    await rlt.open();
    await openTab(page, rlt);
    await page.evaluate(() => { const s = (window as any).__rlt.state.shortcuts.find((x: any) => x.action === "region_capture"); s.accelerator = "CommandOrControl+Alt+9"; });
    await page.evaluate(() => (window as any).__rlt.emitEvent("shell://shortcuts-changed", null));
    await expect(page.getByTestId("sc-row-region_capture").locator("kbd")).toHaveAttribute("aria-label", "CommandOrControl+Alt+9");
  });
});
