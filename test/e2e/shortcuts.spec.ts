// Tab Phim tat (Cai dat): dung dang tra ve THAT cua Rust (6 hanh dong, gom subtitle_toggle va record_toggle).
import { test, expect } from "./fixtures.ts";
import type { Page } from "@playwright/test";

async function openTab(page: Page, rlt: any) {
  await rlt.nav("nav.settings").click();
  await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t("set.tab.shortcuts") }).click();
}
const rows = (page: Page) => page.locator(".rw").filter({ has: page.locator("kbd.acc-kbd") });

test.describe("Cai dat: Phim tat", () => {
  test("hien du 6 hanh dong cua Rust, khong loi trang, khong lo khoa i18n tho", async ({ page, rlt }) => {
    await rlt.open();
    await openTab(page, rlt);
    await expect(page.getByText(rlt.t("set.sc.a.quicktranslate"))).toBeVisible();
    await expect(rows(page)).toHaveCount(6);
    for (const k of ["quicktranslate", "inlinetranslate", "askai", "regioncapture", "subtitletoggle", "recordtoggle"]) {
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
    await expect(rows(page)).toHaveCount(7);
    rlt.allowConsole.push("[i18n]");
  });
});
