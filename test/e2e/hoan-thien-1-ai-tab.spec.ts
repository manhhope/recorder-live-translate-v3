// Hoan-thien-1 muc 3: tab Tro ly AI gon. Mac dinh chi thay chon mo hinh va khoa; CLI, prompt, gioi han ngu canh nam trong muc "Nang cao" dong san.
import { test, expect } from "./fixtures.ts";
import type { Page } from "@playwright/test";

const openAi = async (page: Page, rlt: any) => {
  await rlt.nav("nav.settings").click();
  await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t("set.tab.translate") }).click();
};

for (const loc of ["en", "pt-PT"] as const) {
  test(`mac dinh gon: chi chon mo hinh, phan nang cao dong ${loc}`, async ({ page, rlt }) => {
    await rlt.open({ locale: loc, whatsNewSeen: "999.0.0" });
    await openAi(page, rlt);
    await expect(page.getByTestId("ai-simple")).toBeVisible();
    for (const p of ["gemini", "openai", "ollama", "compat"]) await expect(page.getByTestId("ai-prov-" + p)).toBeVisible();
    await expect(page.getByTestId("ai-adv")).toBeVisible();
    expect(await page.getByTestId("ai-adv").evaluate(e => (e as HTMLDetailsElement).open)).toBe(false);
    await expect(page.getByTestId("cli-risk")).toBeHidden();
    await expect(page.getByTestId("ai-adv").locator(":scope > summary")).toContainText(rlt.t("h1.ai.adv"));
  });
}

test("chon mo hinh khac: the cua mo hinh do hien ra, cai kia an", async ({ page, rlt }) => {
  await rlt.open({ whatsNewSeen: "999.0.0" });
  await openAi(page, rlt);
  await page.getByTestId("ai-prov-openai").check();
  await expect(page.getByTestId("ai-card-openai")).toBeVisible();
  await expect(page.getByTestId("ai-card-gemini")).toHaveCount(0);
  await page.getByTestId("ai-prov-compat").check();
  await expect(page.getByTestId("compat-card")).toBeVisible();
});

test("mo Nang cao: thay canh bao rui ro CLI", async ({ page, rlt }) => {
  await rlt.open({ whatsNewSeen: "999.0.0" });
  await openAi(page, rlt);
  await page.getByTestId("ai-adv").locator(":scope > summary").click();
  await expect(page.getByTestId("cli-risk")).toBeVisible();
});
