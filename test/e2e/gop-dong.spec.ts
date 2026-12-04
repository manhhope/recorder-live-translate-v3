// Gop dong hien thi (Cai dat > Dich va AI): bat/tat, nghi, so tu, thoi luong; doi duoc ca luc dang ghi; dong da hien khong doi.
// Lop Tauri la gia (tauri-mock.ts): viec gop that nam o Rust (display_merge.rs), da co test don vi va tich hop o do.
import { test, expect, type Rlt } from "./fixtures.ts";
import type { Page } from "@playwright/test";

async function toTranslateTab(page: Page, rlt: Rlt) {
  await rlt.nav("nav.settings").click();
  await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t("set.tab.translate") }).click();
}
const setRange = (page: Page, id: string, v: number) =>
  page.getByTestId(id).evaluate((el: HTMLInputElement, n) => { el.value = String(n); el.dispatchEvent(new Event("change", { bubbles: true })); }, v);

test.describe("Cai dat gop dong", () => {
  test("mac dinh theo spec: bat, 10 giay, 70 tu, 60 giay, va nho lua chon sau khi mo lai", async ({ page, rlt }) => {
    await rlt.open();
    await toTranslateTab(page, rlt);
    await expect(page.getByTestId("seg-card")).toBeVisible();
    await expect(page.getByTestId("seg-toggle")).toBeChecked();
    await expect(page.getByTestId("seg-pause")).toHaveValue("10");
    await expect(page.getByTestId("seg-words")).toHaveValue("70");
    await expect(page.getByTestId("seg-duration")).toHaveValue("60");
    await expect(page.getByTestId("seg-words-val")).toHaveText(rlt.t("seg.set.wordsn", { n: 70 }));

    await setRange(page, "seg-pause", 4);
    await setRange(page, "seg-words", 45);
    await setRange(page, "seg-duration", 30);
    const sets = await rlt.calls("segment_prefs_set");
    expect(sets.at(-1).args.prefs).toEqual({ mergeEnabled: true, pauseSeconds: 4, maxWords: 45, maxDurationSeconds: 30 });
    await expect(page.getByTestId("seg-pause-val")).toHaveText(rlt.t("seg.set.seconds", { n: 4 }));

    // Doi man roi quay lai: gia tri doc lai tu Rust.
    await rlt.nav("nav.record").click();
    await toTranslateTab(page, rlt);
    await expect(page.getByTestId("seg-pause")).toHaveValue("4");
    await expect(page.getByTestId("seg-words")).toHaveValue("45");
  });

  test("tat gop dong giu cac thong so, bat lai thi hien lai", async ({ page, rlt }) => {
    await rlt.open();
    await toTranslateTab(page, rlt);
    await setRange(page, "seg-words", 50);
    await page.getByTestId("seg-toggle").uncheck();
    await expect(page.getByTestId("seg-words")).toHaveCount(0);
    expect((await rlt.calls("segment_prefs_set")).at(-1).args.prefs.mergeEnabled).toBe(false);
    await page.getByTestId("seg-toggle").check();
    await expect(page.getByTestId("seg-words")).toHaveValue("50");
  });

  test("doi duoc luc dang ghi (khong bi khoa nhu nhan nguoi noi) va dong dang hien khong doi", async ({ page, rlt }) => {
    await rlt.open();
    await rlt.startRecording();
    await rlt.emit(rlt.line(1, 1, "Good morning.", "Bom dia."));
    await expect(page.locator(".ln:not(.live)")).toHaveCount(1);
    await toTranslateTab(page, rlt);
    await expect(page.getByTestId("seg-toggle")).toBeEnabled();
    await expect(page.getByTestId("seg-words")).toBeEnabled();
    await setRange(page, "seg-pause", 2);
    expect((await rlt.calls("segment_prefs_set")).at(-1).args.prefs.pauseSeconds).toBe(2);
    await rlt.nav("nav.record").click();
    await expect(page.locator(".ln:not(.live)")).toHaveCount(1);
    await expect(rlt.btn("tool.stop")).toBeVisible();
  });

  test("Rust tu choi gia tri ngoai khoang: giao dien tra ve gia tri cu va bao loi", async ({ page, rlt }) => {
    await rlt.open();
    await toTranslateTab(page, rlt);
    await rlt.setFail("segment_prefs_set", "prefs_invalid");
    await setRange(page, "seg-words", 100);
    await expect(page.getByTestId("seg-words")).toHaveValue("70");
    await expect(page.getByTestId("seg-card").getByRole("alert")).toBeVisible();
  });
});
