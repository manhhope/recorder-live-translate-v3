// Hoan-thien-1 muc 1 va 6: huong dan lan dau (quyen, khoa Soniox kem cach lay khoa, nguon am thanh), chon ngon ngu ngay o dau hop thoai.
// Lop Tauri la gia: khoa that va mang that khong duoc thu o day (xem docs/hoan-thien-1-bao-cao.md).
import { test, expect } from "./fixtures.ts";
import type { Page } from "@playwright/test";

const fr = (page: Page) => page.getByTestId("first-run");
const tid = (page: Page, id: string) => page.getByTestId(id);

for (const loc of ["en", "pt-PT"] as const) {
  test(`lan dau khong co khoa: di het 3 buoc, thu va luu khoa, chon nguon am thanh, ket thuc ${loc}`, async ({ page, rlt }) => {
    await rlt.open({ locale: loc, hasKey: false, firstRun: true, whatsNewSeen: "999.0.0" });
    await expect(fr(page)).toBeVisible();
    await expect(fr(page)).toContainText(rlt.t("h1.fr.title"));
    // Buoc 1: quyen micro da cap san trong du lieu gia, di tiep.
    await expect(tid(page, "fr-step-1")).toBeVisible();
    await tid(page, "fr-next").click();
    // Buoc 2: khoa Soniox, cach lay khoa gap san.
    await expect(tid(page, "fr-step-2")).toBeVisible();
    await tid(page, "fr-how").click();
    await tid(page, "fr-console").click();
    const ext = await rlt.calls("open_external");
    expect(ext.length).toBe(1);
    expect(String(ext[0].args.url)).toMatch(/^https:\/\/([a-z0-9-]+\.)*soniox\.com(\/|$)/);
    await tid(page, "fr-key").fill("  abc123-test-key  ");
    await tid(page, "fr-test").click();
    await expect(tid(page, "fr-key-msg")).toHaveAttribute("data-state", "ok");
    await expect(tid(page, "fr-key-msg")).toContainText(rlt.t("h1.fr.k.ok"));
    const saved = await rlt.calls("soniox_save_api_key");
    expect(saved.length).toBe(1);
    expect(JSON.stringify(saved[0].args)).toContain("abc123-test-key");
    expect(JSON.stringify(saved[0].args)).not.toContain("  abc123");
    await tid(page, "fr-next").click();
    // Buoc 3: nguon am thanh.
    await expect(tid(page, "fr-step-3")).toBeVisible();
    await tid(page, "fr-audio-mic").check();
    await tid(page, "fr-finish").click();
    await expect(fr(page)).toHaveCount(0);
    const prefs = await rlt.calls("record_prefs_set");
    expect(prefs.length).toBeGreaterThan(0);
    expect(JSON.stringify(prefs[prefs.length - 1].args)).toContain('"mic"');
    expect(await page.evaluate(() => localStorage.getItem("rlt.ui.firstRunDone"))).toBe("1");
  });
}

test("khoa bi tu choi: bao loi, xoa khoa vua luu, o lai buoc 2", async ({ page, rlt }) => {
  await rlt.open({ hasKey: false, firstRun: true, whatsNewSeen: "999.0.0" });
  await tid(page, "fr-next").click();
  await rlt.setFail("soniox_test_connection", "auth");
  await tid(page, "fr-key").fill("wrong-key");
  await tid(page, "fr-test").click();
  await expect(tid(page, "fr-key-msg")).toHaveAttribute("data-state", "bad");
  await expect(tid(page, "fr-key-msg")).toContainText(rlt.t("h1.fr.k.bad"));
  expect((await rlt.calls("soniox_clear_api_key")).length).toBe(1);
  await expect(tid(page, "fr-step-2")).toBeVisible();
});

test("mat mang luc thu: khoa da luu, cho luu khong can thu", async ({ page, rlt }) => {
  await rlt.open({ hasKey: false, firstRun: true, whatsNewSeen: "999.0.0" });
  await tid(page, "fr-next").click();
  await rlt.setFail("soniox_test_connection", "network");
  await tid(page, "fr-key").fill("some-key");
  await tid(page, "fr-test").click();
  await expect(tid(page, "fr-key-msg")).toHaveAttribute("data-state", "offline");
  await tid(page, "fr-offsave").click();
  await expect(tid(page, "fr-step-3")).toBeVisible();
});

test("bo qua khoa: hien ghi chu khong ghi am duoc, ket thuc van duoc", async ({ page, rlt }) => {
  await rlt.open({ hasKey: false, firstRun: true, whatsNewSeen: "999.0.0" });
  await tid(page, "fr-next").click();
  await tid(page, "fr-skip").click();
  await expect(tid(page, "fr-step-3")).toBeVisible();
  await expect(tid(page, "fr-nokey")).toContainText(rlt.t("h1.fr.nokey.note"));
  await tid(page, "fr-finish").click();
  await expect(fr(page)).toHaveCount(0);
  expect((await rlt.calls("soniox_save_api_key")).length).toBe(0);
});

test("khong nhap khoa ma bam Thu: nhac dan khoa truoc, khong goi luu", async ({ page, rlt }) => {
  await rlt.open({ hasKey: false, firstRun: true, whatsNewSeen: "999.0.0" });
  await tid(page, "fr-next").click();
  await tid(page, "fr-test").click();
  await expect(tid(page, "fr-key-msg")).toContainText(rlt.t("h1.fr.k.empty"));
  expect((await rlt.calls("soniox_save_api_key")).length).toBe(0);
});

test("chon ngon ngu o dau hop thoai: doi sang pt-PT roi vi ngay, khong mat buoc dang o", async ({ page, rlt }) => {
  await rlt.open({ hasKey: false, firstRun: true, whatsNewSeen: "999.0.0" });
  await expect(fr(page)).toContainText(rlt.t("h1.fr.title", {}, "en"));
  await expect(tid(page, "fr-lang-btn")).toBeVisible();
  await rlt.pickLang("fr-lang", "pt-PT");
  await expect(fr(page)).toContainText(rlt.t("h1.fr.title", {}, "pt-PT"));
  await rlt.pickLang("fr-lang", "vi");
  await expect(fr(page)).toContainText(rlt.t("h1.fr.title", {}, "vi"));
  await expect(tid(page, "fr-lang-btn")).toHaveAttribute("data-lang", "vi");
  await rlt.pickLang("fr-lang", "en");
  await expect(fr(page)).toContainText(rlt.t("h1.fr.title", {}, "en"));
  // Van o buoc 1 (chua mo khoa): hop thoai khong dong khi doi ngon ngu.
  await expect(fr(page)).toBeVisible();
});

test("Esc khi danh sach co dang mo chi dong danh sach, hop thoai lan dau van con", async ({ page, rlt }) => {
  await rlt.open({ hasKey: false, firstRun: true, whatsNewSeen: "999.0.0" });
  await tid(page, "fr-lang-btn").click();
  await expect(tid(page, "fr-lang-list")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(tid(page, "fr-lang-list")).toHaveCount(0);
  await expect(fr(page)).toBeVisible();
  await expect(tid(page, "fr-lang-btn")).toBeFocused();
});

test("Esc dong huong dan va danh dau da xong: mo lai app khong hien nua", async ({ page, rlt }) => {
  await rlt.open({ hasKey: false, firstRun: true, whatsNewSeen: "999.0.0" });
  await expect(fr(page)).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(fr(page)).toHaveCount(0);
  expect(await page.evaluate(() => localStorage.getItem("rlt.ui.firstRunDone"))).toBe("1");
  await page.reload();
  await expect(rlt.btn("tool.start")).toBeVisible();
  await expect(fr(page)).toHaveCount(0);
});

test("da co khoa san: khong hien huong dan lan dau va danh dau da xong", async ({ page, rlt }) => {
  await rlt.open({ hasKey: true, firstRun: true, whatsNewSeen: "999.0.0" });
  await expect(fr(page)).toHaveCount(0);
  await expect.poll(() => page.evaluate(() => localStorage.getItem("rlt.ui.firstRunDone"))).toBe("1");
});
