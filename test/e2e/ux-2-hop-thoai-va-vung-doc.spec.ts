// UX-2 (V1, V2): hop khoa Soniox va hop dong y dung chung bay focus + lop Esc; chi dong moi nhat nam trong vung aria-live.
import { test, expect } from "./fixtures.ts";

test.describe("UX-2 V1: bay focus va Esc cho hop thoai man Ghi", () => {
  test("hop khoa Soniox: focus vao o nhap, Tab xoay vong, Esc dong va tra focus ve nut Bat dau", async ({ page, rlt }) => {
    await rlt.open({ hasKey: false });
    const start = rlt.btn("tool.start");
    await start.focus();
    await start.press("Enter");
    const dlg = page.getByRole("dialog", { name: rlt.t("rec.key.title") });
    await expect(dlg).toBeVisible();
    // Dieu khien dau tien trong hop thoai co focus ngay khi mo.
    await expect(dlg.getByLabel(rlt.t("set.soniox.key"))).toBeFocused();
    await dlg.getByLabel(rlt.t("set.soniox.key")).fill("sk-test");
    // Tab xoay vong: o nhap -> Luu -> Huy -> (quay lai) o nhap, khong tron ra ngoai hop thoai.
    await page.keyboard.press("Tab");
    await expect(dlg.getByRole("button", { name: rlt.t("rec.key.save") })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(dlg.getByRole("button", { name: rlt.t("common.cancel") })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(dlg.getByLabel(rlt.t("set.soniox.key"))).toBeFocused();
    await page.keyboard.press("Shift+Tab");
    await expect(dlg.getByRole("button", { name: rlt.t("common.cancel") })).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(dlg).toHaveCount(0);
    expect(await rlt.calls("soniox_save_api_key")).toHaveLength(0);
  });

  test("hop dong y: Esc dong, khong ghi, focus tro lai nut Bat dau", async ({ page, rlt }) => {
    await rlt.open({ consent: false });
    const start = rlt.btn("tool.start");
    await start.focus();
    await start.press("Enter");
    const dlg = page.getByRole("dialog", { name: rlt.t("rec.consent.title") });
    await expect(dlg).toBeVisible();
    await expect(dlg.getByRole("button", { name: rlt.t("rec.consent.accept") })).toBeFocused();
    await page.keyboard.press("Shift+Tab");
    await expect(dlg.getByRole("button", { name: rlt.t("common.cancel") })).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(dlg).toHaveCount(0);
    expect(await rlt.calls("session_start")).toHaveLength(0);
    await expect(start).toBeFocused();
  });
});

test.describe("UX-2 V2: vung aria-live chi chua dong moi nhat", () => {
  test("danh sach khong con aria-live; vung rieng chi doc dong cuoi", async ({ page, rlt }) => {
    await rlt.open();
    await rlt.startRecording();
    await expect(page.locator(".tr")).toHaveCount(1);
    await expect(page.locator(".tr[aria-live], .tr [aria-live]")).toHaveCount(0);
    const region = page.getByTestId("rec-latest");
    await expect(region).toHaveAttribute("aria-live", "polite");
    await expect(region).toHaveAttribute("aria-relevant", "additions");
    await rlt.emit(rlt.line(1, 1, "Hello everyone", "Olá a todos"));
    await expect(region).toHaveText("Olá a todos");
    await rlt.emit(rlt.line(2, 2, "Let us begin", "Vamos começar"));
    await expect(region).toHaveText("Vamos começar");
    // Dong cu khong con nam trong vung doc; danh sach van du hai dong.
    await expect(region.getByText("Olá a todos")).toHaveCount(0);
    await expect(page.locator(".ln:not(.live)")).toHaveCount(2);
  });
});
