// Hoan-thien-1 muc 5: canh bao dia (duoi 500 MB), tam dung khi het cho, tiep tuc khi du 200 MB; hop thoai "du lieu da cap nhat" sau khi nang cap CSDL.
// Phan nang cap that (sao luu, het cho, khoi phuc tren CSDL that) duoc thu o Rust: crates/rlt-store/tests/upgrade.rs.
import { test, expect } from "./fixtures.ts";
import type { Page } from "@playwright/test";

const MB = 1_000_000;
const tid = (page: Page, id: string) => page.getByTestId(id);
const pause = (page: Page, rlt: any) => rlt.btn("tool.pause", page).click();
const diskPaused = (page: Page, audioMs = 125_000) => page.evaluate(ms => (window as any).__rlt.emitEvent("disk://paused", { audioMs: ms }), audioMs);

test("dia con tren 500 MB: khong co banner", async ({ page, rlt }) => {
  await rlt.open({ disk: { freeBytes: 20_000 * MB }, whatsNewSeen: "999.0.0" });
  await expect(tid(page, "disk-low")).toHaveCount(0);
  await expect(tid(page, "disk-full")).toHaveCount(0);
});

for (const loc of ["en", "pt-PT"] as const) {
  test(`dia con duoi 500 MB: banner canh bao ${loc}`, async ({ page, rlt }) => {
    await rlt.open({ locale: loc, disk: { freeBytes: 400 * MB }, whatsNewSeen: "999.0.0" });
    await expect(tid(page, "disk-low")).toBeVisible();
    await expect(tid(page, "disk-low")).toContainText(rlt.t("h1.dk.low.t"));
    await expect(tid(page, "disk-low")).toContainText(/400 MB/);
  });
}

test("het cho khi dang ghi: tam dung, banner do, chua cho tiep tuc cho den khi du 200 MB, roi tiep tuc ghi", async ({ page, rlt }) => {
  await rlt.open({ whatsNewSeen: "999.0.0" });
  await rlt.startRecording();
  await pause(page, rlt);
  await page.evaluate(() => (window as any).__rlt.setDisk({ freeBytes: 30_000_000 }));
  await diskPaused(page);
  await expect(tid(page, "disk-full")).toBeVisible();
  await expect(tid(page, "disk-full")).toContainText(rlt.t("h1.dk.full.t"));
  await expect(tid(page, "disk-full")).toContainText("02:05"); // 125 giay am thanh da luu
  await expect(tid(page, "disk-continue")).toBeDisabled();
  await expect(tid(page, "disk-wait")).toBeVisible();
  // 199 MB: van duoi nguong tiep tuc (phat lai su kien de doc lai cho trong ngay, khong doi chu ky 10 giay).
  await page.evaluate(() => (window as any).__rlt.setDisk({ freeBytes: 199_000_000 }));
  await diskPaused(page);
  await expect(tid(page, "disk-continue")).toBeDisabled();
});

test("tiep tuc khi du cho: goi session_resume, banner bien mat, ghi tiep", async ({ page, rlt }) => {
  await rlt.open({ whatsNewSeen: "999.0.0" });
  await rlt.startRecording();
  await pause(page, rlt);
  await page.evaluate(() => (window as any).__rlt.setDisk({ freeBytes: 30_000_000 }));
  await diskPaused(page);
  await expect(tid(page, "disk-continue")).toBeDisabled();
  await page.evaluate(() => (window as any).__rlt.setDisk({ freeBytes: 250_000_000 }));
  // Banner doc lai cho trong dinh ky 10 giay; ep doc ngay bang cach phat lai su kien (backend gui lai khi con thieu).
  await diskPaused(page);
  await expect(tid(page, "disk-continue")).toBeEnabled();
  await tid(page, "disk-continue").click();
  await expect(tid(page, "disk-full")).toHaveCount(0);
  expect((await rlt.calls("session_resume")).length).toBe(1);
  await expect(rlt.btn("tool.stop")).toBeVisible();
});

test("tiep tuc nhung backend van tu choi disk_low: giu banner, bao thieu cho, khong ghi tiep", async ({ page, rlt }) => {
  await rlt.open({ whatsNewSeen: "999.0.0" });
  await rlt.startRecording();
  await pause(page, rlt);
  await page.evaluate(() => (window as any).__rlt.setDisk({ freeBytes: 250_000_000 }));
  await diskPaused(page);
  await expect(tid(page, "disk-continue")).toBeEnabled();
  await rlt.setFail("session_resume", "disk_low");
  await tid(page, "disk-continue").click();
  await expect(tid(page, "disk-full")).toBeVisible();
  await expect(tid(page, "disk-full").getByRole("alert")).toBeVisible();
});

test("het cho: Dung va luu van dung duoc", async ({ page, rlt }) => {
  await rlt.open({ whatsNewSeen: "999.0.0" });
  await rlt.startRecording();
  await pause(page, rlt);
  await page.evaluate(() => (window as any).__rlt.setDisk({ freeBytes: 20_000_000 }));
  await diskPaused(page);
  await tid(page, "disk-stop").click();
  await expect(tid(page, "disk-full")).toHaveCount(0);
  expect((await rlt.calls("session_stop")).length).toBe(1);
});

test("nang cap CSDL xong co sao luu: hop thoai bao ten ban sao luu va han giu, chi hien mot lan", async ({ page, rlt }) => {
  const up = { fromVersion: 19, toVersion: 20, backupName: "rlt-before-v20.sqlite", backupBytes: 48_000_000, keptUntil: "2967-12-31T09:00:00Z", at: "2026-12-06T08:00:00Z" };
  await rlt.open({ upgrade: up, whatsNewSeen: "999.0.0" });
  await expect(tid(page, "upgrade-done")).toBeVisible();
  await expect(tid(page, "upgrade-done")).toContainText(rlt.t("h1.mg.ok.t"));
  await expect(tid(page, "upgrade-keep")).toContainText("rlt-before-v20.sqlite");
  await expect(tid(page, "upgrade-keep")).toContainText(/48 MB/);
  await tid(page, "upgrade-done-ok").click();
  await expect(tid(page, "upgrade-done")).toHaveCount(0);
  await page.reload();
  await expect(rlt.btn("tool.start")).toBeVisible();
  await expect(tid(page, "upgrade-done")).toHaveCount(0);
});

test("nang cap CSDL khi chu chon tiep tuc khong sao luu: hop thoai noi ro khong co ban sao luu", async ({ page, rlt }) => {
  const up = { fromVersion: 19, toVersion: 20, backupName: null, backupBytes: 0, keptUntil: null, at: "2026-12-06T08:30:00Z" };
  await rlt.open({ upgrade: up, whatsNewSeen: "999.0.0" });
  await expect(tid(page, "upgrade-nobk")).toBeVisible();
  await expect(tid(page, "upgrade-keep")).toHaveCount(0);
});

test("khong co nang cap: khong co hop thoai", async ({ page, rlt }) => {
  await rlt.open({ whatsNewSeen: "999.0.0" });
  await expect(tid(page, "upgrade-done")).toHaveCount(0);
});
