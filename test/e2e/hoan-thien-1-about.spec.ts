// Hoan-thien-1 muc 4 va 6: Gioi thieu (phien ban, giay phep ben thu ba, ho tro, xuat nhat ky, bao loi) va the Du lieu va sao luu.
// Cac o gach dut (ten phap nhan, email, website, dieu khoan) la cho de trong cho chu du an dien: khong co noi dung tu bia.
import { test, expect } from "./fixtures.ts";
import type { Page } from "@playwright/test";

const openTab = async (page: Page, rlt: any, key: string) => {
  await rlt.nav("nav.settings").click();
  await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t(key) }).click();
};
const openAbout = (page: Page, rlt: any) => openTab(page, rlt, "set.tab.about");
const openUpdates = (page: Page, rlt: any) => openTab(page, rlt, "set.tab.updates"); // the Du lieu va sao luu card lives with Updates (UX-2, V10)
const tid = (page: Page, id: string) => page.getByTestId(id);

for (const loc of ["en", "pt-PT"] as const) {
  test(`cac o gach dut ten phap nhan, email, website, dieu khoan chua co noi dung that ${loc}`, async ({ page, rlt }) => {
    await rlt.open({ locale: loc, whatsNewSeen: "999.0.0" });
    await openAbout(page, rlt);
    for (const id of ["about-copy", "about-eula", "about-privacy", "about-support"]) {
      await expect(tid(page, id)).toHaveClass(/ab-ph/);
      await expect(tid(page, id)).not.toContainText(/@|https?:\/\//);
    }
    await expect(tid(page, "about-support")).toContainText(rlt.t("h1.ab.email"));
  });
}

test("giay phep ben thu ba: mo, tim theo ten, khong khop, sao chep ca danh sach", async ({ page, rlt }) => {
  await rlt.open({ whatsNewSeen: "999.0.0" });
  await openAbout(page, rlt);
  await tid(page, "lic-open").click();
  await expect(tid(page, "licences-dialog")).toBeVisible();
  await expect(tid(page, "lic-row").first()).toBeVisible();
  const all = await tid(page, "lic-row").count();
  expect(all).toBeGreaterThanOrEqual(3);
  await tid(page, "lic-search").fill("tokio");
  await expect(tid(page, "lic-row")).toHaveCount(1);
  await expect(tid(page, "lic-row")).toContainText("tokio");
  await tid(page, "lic-search").fill("zzzz-khong-co");
  await expect(tid(page, "lic-none")).toBeVisible();
  await tid(page, "lic-search").fill("");
  await expect(tid(page, "lic-row")).toHaveCount(all);
  await page.keyboard.press("Escape");
  await expect(tid(page, "licences-dialog")).toHaveCount(0);
});

test("bao loi: nhat ky KHONG duoc dinh kem mac dinh, chua co email ho tro thi khong mo thu duoc, van sao chep duoc", async ({ page, rlt, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await rlt.open({ whatsNewSeen: "999.0.0" });
  await openAbout(page, rlt);
  await tid(page, "report-open").click();
  await expect(tid(page, "report-dialog")).toBeVisible();
  await expect(tid(page, "rp-logs")).not.toBeChecked();
  await expect(tid(page, "rp-nomail")).toBeVisible();
  await expect(tid(page, "rp-mail-open")).toBeDisabled();
  await tid(page, "rp-what").fill("It crashed when I pressed stop.");
  await tid(page, "rp-copy").click();
  await expect(tid(page, "rp-copy")).toContainText(rlt.t("h1.g.copied"));
  const text = await page.evaluate(() => navigator.clipboard.readText());
  expect(text).toContain("It crashed when I pressed stop.");
  expect(text).toContain("Recorder Live Translate 0.1.0"); // thong tin he thong tu diag_text
  // Khong co nhat ky nao duoc xuat khi chua bat o chon.
  expect((await rlt.calls("diag_export_logs")).length).toBe(0);
  await page.keyboard.press("Escape");
  await expect(tid(page, "report-dialog")).toHaveCount(0);
});

test("xuat nhat ky: thanh cong hien ten tep; loi hien bao loi", async ({ page, rlt }) => {
  await rlt.open({ whatsNewSeen: "999.0.0" });
  await openAbout(page, rlt);
  await tid(page, "logs-export").click();
  await expect(tid(page, "logs-ok")).toContainText("rlt-logs-20261206.zip");
  expect((await rlt.calls("diag_export_logs")).length).toBe(1);
  await rlt.setFail("diag_export_logs", "io");
  await tid(page, "logs-export").click();
  await expect(tid(page, "logs-err")).toBeVisible();
});

test("thong tin chan doan: sao chep bang mot lan bam", async ({ page, rlt, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await rlt.open({ whatsNewSeen: "999.0.0" });
  await openAbout(page, rlt);
  await tid(page, "diag-copy").click();
  await expect(tid(page, "diag-copy")).toContainText(rlt.t("h1.ab.diag.ok"));
  expect((await rlt.calls("diag_text")).length).toBe(1);
  expect(await page.evaluate(() => navigator.clipboard.readText())).toContain("Recorder Live Translate 0.1.0");
});

test("the Du lieu va sao luu: hien thu muc, so ban sao luu, xoa can xac nhan hai buoc", async ({ page, rlt }) => {
  await rlt.open({
    whatsNewSeen: "999.0.0",
    dataInfo: { dataDir: "/Users/a/Library/Application Support/rlt", backups: [{ name: "rlt-before-v20.sqlite", bytes: 48_000_000, createdAt: "2026-12-01T09:00:00Z", keepUntil: "2967-12-31T09:00:00Z" }] },
  });
  await openUpdates(page, rlt);
  await expect(tid(page, "data-dir")).toContainText("/Users/a/Library/Application Support/rlt");
  await expect(tid(page, "data-bk")).not.toContainText(rlt.t("h1.ab.data.none"));
  await tid(page, "data-open").click();
  expect((await rlt.calls("data_open_folder")).length).toBe(1);
  await tid(page, "data-del").click();
  await expect(tid(page, "data-del")).toContainText(rlt.t("h1.g.done"));
  expect((await rlt.calls("data_delete_backups")).length).toBe(0); // moi bam mot lan: chua xoa
  await tid(page, "data-del").click();
  await expect.poll(async () => (await rlt.calls("data_delete_backups")).length).toBe(1);
  await expect(tid(page, "data-bk")).toContainText(rlt.t("h1.ab.data.none"));
});

test("khong co ban sao luu: the noi ro, khong co nut xoa", async ({ page, rlt }) => {
  await rlt.open({ whatsNewSeen: "999.0.0" });
  await openUpdates(page, rlt);
  await expect(tid(page, "data-bk")).toContainText(rlt.t("h1.ab.data.none"));
  await expect(tid(page, "data-del")).toHaveCount(0);
});
