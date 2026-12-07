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

// ---------------------------------------------------------------------------------------------------------------------
// UX-2 V10: About / Permissions / Updates la ba tab rieng. V11: "Chua hoi" khac "Da tu choi", nho qua lan khoi dong.
import type { Page } from "@playwright/test";

const goTab = async (page: Page, rlt: any, key: string) => {
  await rlt.nav("nav.settings").click();
  await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t(key) }).click();
};

test.describe("UX-2 V10: tach tab Gioi thieu / Quyen / Cap nhat", () => {
  for (const loc of ["en", "pt-PT"] as const) {
    test(`moi tab giu dung noi dung cua no ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc, whatsNewSeen: "999.0.0" });
      await goTab(page, rlt, "set.tab.about");
      await expect(page.getByRole("heading", { level: 3, name: rlt.t("set.tab.about") })).toBeVisible();
      await expect(page.getByTestId("about-author")).toBeVisible();
      await expect(page.getByTestId("lic-open")).toBeVisible();
      await expect(page.getByTestId("update-check")).toHaveCount(0);
      await expect(page.getByTestId("perm-card")).toHaveCount(0);
      await expect(page.getByTestId("data-card")).toHaveCount(0);

      await goTab(page, rlt, "set.tab.permissions");
      await expect(page.getByTestId("perm-card")).toBeVisible();
      await expect(page.getByTestId("about-author")).toHaveCount(0);
      await expect(page.getByTestId("update-check")).toHaveCount(0);

      await goTab(page, rlt, "set.tab.updates");
      await expect(page.getByTestId("update-check")).toBeVisible();
      await expect(page.getByTestId("data-card")).toBeVisible();
      await expect(page.getByTestId("perm-card")).toHaveCount(0);
      await expect(page.getByTestId("lic-open")).toHaveCount(0);
    });

    test(`nhan tab Cai dat khong xuong dong, ke ca pt-PT ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc, whatsNewSeen: "999.0.0" });
      await rlt.nav("nav.settings").click();
      const tabs = page.getByRole("navigation", { name: rlt.t("nav.settings") }).locator("button.sn");
      // 11 tab cua ux-2 + tab Tai khoan cua feat/tai-khoan-khung (release/prep-1) = 12.
      expect(await tabs.count()).toBe(12);
      for (const b of await tabs.all()) {
        const box = (await b.boundingBox())!;
        expect(box.height, await b.innerText()).toBeLessThanOrEqual(34);
        // chu khong tran ra khoi nut
        expect(await b.evaluate(el => el.scrollWidth <= el.clientWidth + 1), await b.innerText()).toBe(true);
      }
    });
  }
});

test.describe("UX-2 V11: Chua hoi khac Da tu choi, nho qua lan khoi dong", () => {
  test("Ghi man hinh chua hoi: huong dan 'chua hoi'; mo Cai dat He thong xong van thieu thi la 'Da tu choi', va nho sau khi tai lai", async ({ page, rlt }) => {
    await page.addInitScript(() => localStorage.setItem("rlt.ui.permWelcomeOff", "1")); // khong hien hop Welcome luc mo app
    await rlt.open({ perms: { mic: "authorized", screen: "denied", ax: false }, whatsNewSeen: "999.0.0" });
    await goTab(page, rlt, "set.tab.permissions");
    const scr = page.getByTestId("perm-screen");
    await expect(scr).toHaveAttribute("data-state", "notasked");
    await expect(scr).toContainText(rlt.t("pw.s.notasked"));
    await expect(scr).toContainText(rlt.t("set.perm.hint.screen.notasked"));
    await expect(scr).not.toContainText(rlt.t("pw.s.denied"));
    await rlt.btn("set.perm.opensys", scr).click();
    expect(await page.evaluate(() => (window as any).__rlt.calls.filter((c: any) => c.cmd === "open_system_settings").map((c: any) => c.args.pane))).toEqual(["screen_recording"]);
    await rlt.btn("set.perm.recheck").click();
    await expect(scr).toHaveAttribute("data-state", "denied");
    await expect(scr).toContainText(rlt.t("set.perm.hint.screen.denied"));
    // Khoi dong lai (tai trang): app nho da hoi, nen khong quay ve "Chua hoi".
    await page.reload();
    await expect(rlt.btn("tool.start")).toBeEnabled();
    await goTab(page, rlt, "set.tab.permissions");
    await expect(page.getByTestId("perm-screen")).toHaveAttribute("data-state", "denied");
    await expect(page.getByTestId("perm-ax")).toHaveAttribute("data-state", "notasked"); // Accessibility chua mo lan nao
    await expect(page.getByTestId("perm-ax")).toContainText(rlt.t("set.perm.hint.ax.notasked"));
  });

  test("micro chua hoi co nut Hoi quyen; da cap thi khong con huong dan", async ({ page, rlt }) => {
    await page.addInitScript(() => localStorage.setItem("rlt.ui.permWelcomeOff", "1"));
    await rlt.open({ perms: { mic: "notDetermined", screen: "granted", ax: true }, whatsNewSeen: "999.0.0" });
    await goTab(page, rlt, "set.tab.permissions");
    const mic = page.getByTestId("perm-mic");
    await expect(mic).toHaveAttribute("data-state", "notasked");
    await expect(mic).toContainText(rlt.t("set.perm.hint.mic.notasked"));
    await expect(rlt.btn("set.perm.request", mic)).toBeVisible();
    const scr = page.getByTestId("perm-screen");
    await expect(scr).toHaveAttribute("data-state", "allowed");
    await expect(scr.locator("small")).toHaveCount(0);
    await expect(rlt.btn("set.perm.opensys", scr)).toHaveCount(0);
  });
});

test.describe("UX-2 thap: lang va tieu de trang theo ngon ngu", () => {
  for (const loc of ["en", "pt-PT"] as const) {
    test(`lang cua tai lieu va tieu de theo ngon ngu giao dien ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc });
      await expect(page.locator("html")).toHaveAttribute("lang", loc);
      await expect(page).toHaveTitle(rlt.t("doc.title.main"));
    });
  }
  test("doi ngon ngu trong luc dung: lang doi theo ngay", async ({ page, rlt }) => {
    await rlt.open({ locale: "en" });
    await expect(page.locator("html")).toHaveAttribute("lang", "en");
    await page.getByTestId("lang-nav-btn").click();
    await page.getByTestId("lang-nav-opt-pt-PT").click();
    await expect(page.locator("html")).toHaveAttribute("lang", "pt-PT");
  });
  test("trang phu de, Hoi AI, Tra nhanh, Chup: tieu de dich theo ngon ngu", async ({ page, rlt }) => {
    await rlt.open({ locale: "en" });
    for (const [file, key] of [["subtitle.html", "doc.title.subtitle"], ["quick.html", "doc.title.quick"], ["capture.html", "doc.title.capture"], ["ask-ai.html", "doc.title.ask"]] as const) {
      await page.goto("/" + file); // lop Tauri gia (init script) van con sau khi doi trang
      await expect(page).toHaveTitle(rlt.t(key, {}, "en"));
      await expect(page.locator("html")).toHaveAttribute("lang", "en");
    }
  });
});

// ---------------------------------------------------------------------------------------------------------------------
// UX-2 phu de: khoa vi tri va che do click xuyen qua trong Cai dat > Phu de (cua so phu de van focusable(false), Rust test kiem).
test.describe("UX-2 phu de: khoa vi tri va click xuyen qua", () => {
  for (const loc of ["en", "pt-PT"] as const) {
    test(`hai cong tac o tab Phu de goi dung lenh va luu trang thai ${loc}`, async ({ page, rlt }) => {
      await page.addInitScript(() => localStorage.setItem("rlt.ui.permWelcomeOff", "1"));
      await rlt.open({ locale: loc });
      await goTab(page, rlt, "set.tab.subtitle");
      const lock = page.getByRole("switch", { name: rlt.t("sub.lock") });
      const thru = page.getByRole("switch", { name: rlt.t("sub.clickthrough") });
      await expect(lock).not.toBeChecked();
      await expect(thru).not.toBeChecked();
      await expect(page.getByText(rlt.t("sub.clickthrough.note"))).toBeVisible();
      await lock.check();
      await thru.check();
      await expect(lock).toBeChecked();
      await expect(thru).toBeChecked();
      const args = async (c: string) => (await rlt.calls(c)).map((x: any) => x.args);
      expect(await args("subtitle_set_locked")).toEqual([{ locked: true }]);
      expect(await args("subtitle_set_click_through")).toEqual([{ enabled: true }]);
      await thru.uncheck();
      expect(await args("subtitle_set_click_through")).toEqual([{ enabled: true }, { enabled: false }]);
    });
  }
});
