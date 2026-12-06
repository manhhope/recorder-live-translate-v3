// Tac gia "hope": hien o Gioi thieu va quyen (Cai dat) va o Welcome cap quyen, en va pt-PT. Ten lay tu mot hang so chung (src/lib/author.ts).
import { test, expect } from "./fixtures.ts";
import { APP_AUTHOR } from "../../src/lib/author.ts";
import { mkdirSync } from "node:fs";

const SHOT = process.env.RLT_SHOT_DIR;
const NONE = { mic: "notDetermined", screen: "denied", ax: false } as const;

test("hang so tac gia la hope (khong doi chu hoa/thuong)", () => {
  expect(APP_AUTHOR).toBe("hope");
});

for (const loc of ["en", "pt-PT"] as const) {
  test(`Gioi thieu va quyen hien tac gia hope ${loc}`, async ({ page, rlt }) => {
    await rlt.open({ locale: loc, whatsNewSeen: "999.0.0" });
    await rlt.nav("nav.settings").click();
    await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t("set.tab.permissions") }).click();
    const row = page.locator(".rw", { has: page.getByTestId("about-author") });
    await expect(row).toContainText(rlt.t("set.about.author"));
    await expect(page.getByTestId("about-author")).toHaveText("hope");
    expect(rlt.t("set.about.author")).toBe(loc === "en" ? "Author" : "Autor");
    if (SHOT) { mkdirSync(SHOT, { recursive: true }); await page.screenshot({ path: `${SHOT}/tac-gia-about-${loc}.png` }); }
  });

  test(`Welcome cap quyen hien tac gia hope ${loc}`, async ({ page, rlt }) => {
    await rlt.open({ locale: loc, perms: NONE });
    await expect(page.getByTestId("perm-welcome")).toBeVisible();
    await expect(page.getByTestId("pw-author")).toHaveText(rlt.t("pw.author", { name: "hope" }));
    await expect(page.getByTestId("pw-author")).toContainText("hope");
    expect(rlt.t("pw.author", { name: "hope" })).toBe(loc === "en" ? "Author: hope" : "Autor: hope");
    if (SHOT) { mkdirSync(SHOT, { recursive: true }); await page.screenshot({ path: `${SHOT}/tac-gia-permwelcome-${loc}.png` }); }
  });
}
