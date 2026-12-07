// Hoan-thien-1 muc 2: han muc Soniox con lai (uoc tinh = ngan sach tru muc dung thang). Nguong 20% (sap het) va 5% (gan het), het, chua co du lieu, loi doc.
// Lop Tauri la gia: so du that cua Soniox khong doc duoc bang khoa thuong (can khoa to chuc), nen day la uoc tinh; xem docs/hoan-thien-1-bao-cao.md.
import { test, expect } from "./fixtures.ts";
import type { Page } from "@playwright/test";

const M = 1_000_000;
const pill = (page: Page) => page.getByTestId("quota-pill");
const card = (page: Page) => page.getByTestId("quota-card");
const openUsage = async (page: Page, rlt: any) => {
  await rlt.nav("nav.settings").click();
  await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t("set.tab.sonioxusage") }).click();
};

const CASES: { name: string; budget: number | null; used: number; state: string; pct?: number }[] = [
  { name: "du (50% con lai)", budget: 10 * M, used: 5 * M, state: "ok" },
  { name: "dung 20% con lai: chua canh bao", budget: 10 * M, used: 8 * M, state: "ok" },
  { name: "19% con lai: sap het", budget: 100 * M, used: 81 * M, state: "low" },
  { name: "5% con lai: chua gan het", budget: 100 * M, used: 95 * M, state: "low" },
  { name: "4% con lai: gan het", budget: 100 * M, used: 96 * M, state: "crit" },
  { name: "het sach", budget: 10 * M, used: 10 * M, state: "out" },
  { name: "dung vuot ngan sach", budget: 10 * M, used: 12 * M, state: "out" },
  { name: "chua dat ngan sach", budget: null, used: 3 * M, state: "nodata" },
];

for (const c of CASES) {
  test(`nguong han muc: ${c.name} -> ${c.state}`, async ({ page, rlt }) => {
    await rlt.open({ quota: { budgetMicros: c.budget, usedMicros: c.used }, whatsNewSeen: "999.0.0" });
    await expect(pill(page)).toHaveAttribute("data-state", c.state);
    await openUsage(page, rlt);
    await expect(card(page)).toHaveAttribute("data-state", c.state);
    await expect(card(page)).toContainText(rlt.t("h1.q.est"));
  });
}

// Unslop #4: "Saldo: indisponivel" khong duoc mang dau tick (tick = on). Chi `ok` moi co tick.
test("chua dat ngan sach: vien thuoc dung bieu tuong trung tinh, khong phai dau tick; trang thai ok van la dau tick", async ({ page, rlt }) => {
  await rlt.open({ quota: { budgetMicros: null, usedMicros: 3 * M }, whatsNewSeen: "999.0.0" });
  await expect(pill(page)).toHaveAttribute("data-state", "nodata");
  await expect(pill(page)).toHaveAttribute("data-icon", "info");
});

test("co ngan sach va con nhieu: vien thuoc la dau tick", async ({ page, rlt }) => {
  await rlt.open({ quota: { budgetMicros: 10 * M, usedMicros: 1 * M }, whatsNewSeen: "999.0.0" });
  await expect(pill(page)).toHaveAttribute("data-state", "ok");
  await expect(pill(page)).toHaveAttribute("data-icon", "check");
});

test("trang thai ok: the hien con lai va tong, vien thuoc o man Ghi bam vao mo tab Soniox", async ({ page, rlt }) => {
  await rlt.open({ quota: { budgetMicros: 10 * M, usedMicros: 4 * M }, whatsNewSeen: "999.0.0" });
  await expect(pill(page)).toContainText(/6[.,]00/);
  await pill(page).click();
  await expect(card(page)).toBeVisible();
  await expect(card(page)).toContainText(/6[.,]00/);
  await expect(card(page)).toContainText(/10[.,]00/);
  await expect(page.getByTestId("quota-src")).toContainText(/4[.,]00/);
});

test("sap het va gan het: loi nhac khac nhau, co noi 'am thanh van duoc luu' khi gan het", async ({ page, rlt }) => {
  await rlt.open({ quota: { budgetMicros: 100 * M, usedMicros: 85 * M }, whatsNewSeen: "999.0.0" });
  await openUsage(page, rlt);
  await expect(card(page)).toContainText(rlt.t("h1.q.low.b"));
  await rlt.nav("nav.record").click();
  await rlt.page.evaluate(() => (window as any).__rlt.setQuota({ usedMicros: 97_000_000 }));
  await openUsage(page, rlt);
  await page.getByTestId("quota-refresh").click();
  await expect(card(page)).toHaveAttribute("data-state", "crit");
  await expect(card(page)).toContainText(rlt.t("h1.q.crit.b"));
});

test("dat ngan sach: luu bang micro-USD, so am hoac chu bi tu choi, doi dau phay", async ({ page, rlt }) => {
  await rlt.open({ quota: { budgetMicros: null, usedMicros: 2 * M }, whatsNewSeen: "999.0.0" });
  await openUsage(page, rlt);
  await page.getByTestId("quota-budget").fill("abc");
  await page.getByTestId("quota-budget-save").click();
  await expect(page.getByTestId("quota-budget-err")).toBeVisible();
  expect((await rlt.calls("quota_budget_set")).length).toBe(0);
  await page.getByTestId("quota-budget").fill("12,5");
  await page.getByTestId("quota-budget-save").click();
  await expect.poll(async () => (await rlt.calls("quota_budget_set")).length).toBe(1);
  expect((await rlt.calls("quota_budget_set"))[0].args.micros).toBe(12_500_000);
  await expect(card(page)).toHaveAttribute("data-state", "ok");
  await expect(page.getByTestId("quota-budget-err")).toHaveCount(0);
});

test("doc loi: van giu so cu, bao khong cap nhat duoc", async ({ page, rlt }) => {
  await rlt.open({ quota: { budgetMicros: 10 * M, usedMicros: 9 * M, stale: true }, whatsNewSeen: "999.0.0" });
  await openUsage(page, rlt);
  await expect(card(page)).toHaveAttribute("data-state", "err");
  await expect(card(page)).toContainText(rlt.t("h1.q.err.t"));
});

test("khong co khoa Soniox: khong hien vien han muc o man Ghi", async ({ page, rlt }) => {
  await rlt.open({ hasKey: false, quota: { budgetMicros: 10 * M, usedMicros: 1 * M }, whatsNewSeen: "999.0.0" });
  await expect(pill(page)).toHaveCount(0);
});

test("pt-PT: chuoi va tien te theo ngon ngu", async ({ page, rlt }) => {
  await rlt.open({ locale: "pt-PT", quota: { budgetMicros: 10 * M, usedMicros: 4 * M }, whatsNewSeen: "999.0.0" });
  await expect(pill(page)).toContainText(/6,00/);
  await openUsage(page, rlt);
  await expect(card(page)).toContainText(rlt.t("h1.q.label"));
});

test("o chua co du lieu: khong co so gia, co huong dan dat ngan sach", async ({ page, rlt }) => {
  await rlt.open({ quota: { budgetMicros: null, usedMicros: 0 }, whatsNewSeen: "999.0.0" });
  await openUsage(page, rlt);
  await expect(card(page)).toContainText(rlt.t("h1.q.nodata.t"));
  await expect(card(page).getByRole("progressbar")).toHaveCount(0);
});
