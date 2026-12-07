// Chong quen tat phien (spec qt-v1), phan giao dien. Lop Tauri la gia: Rust quyet dinh khi nao hoi/dung; o day chi kiem
// cach hien thi, ban phim, dem nguoc tu han chot tuyet doi va tab Cai dat. Moi test ten co ma AC.
import type { Page } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";
import { test, expect, type Rlt } from "./fixtures.ts";

const setGuard = (page: Page, patch: Record<string, unknown>) => page.evaluate(p => (window as any).__rlt.setGuard(p), patch);
const prompt = (over: Record<string, unknown> = {}, secs = 60) => ({ kind: "idle", body: "silent", silentMin: 10, deadlineMs: Date.now() + secs * 1000, totalSec: 60, ...over });
const openSettings = async (page: Page, rlt: Rlt) => { await rlt.nav("nav.settings").click(); await expect(page.getByTestId("guard-settings")).toBeVisible(); };

for (const loc of ["en", "pt-PT"] as const) {
  test.describe(`Chong quen tat phien ${loc}`, () => {
    test(`AC-QT02.1: lop 1 mo hop thoai dung chuoi, co hai nut va con so giay ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc });
      await rlt.startRecording();
      await setGuard(page, { prompt: prompt() });
      const d = page.getByTestId("guard-dialog");
      await expect(d).toBeVisible();
      await expect(d).toHaveAttribute("data-kind", "idle");
      await expect(d.getByRole("heading")).toContainText(rlt.t("guard.prompt.title"));
      await expect(page.getByTestId("guard-body")).toHaveText(rlt.t("guard.prompt.body.silent", { minutes: 10 }));
      await expect(page.getByTestId("guard-countdown")).toHaveText(/^.*\b(60|59)\b/);
      await expect(page.getByTestId("guard-keep")).toHaveText(rlt.t("guard.prompt.keep"));
      await expect(page.getByTestId("guard-stop")).toHaveText(rlt.t("guard.prompt.stop"));
    });

    test(`AC-QT02.1: tieng on nhung khong co loi noi dung chuoi body.noise ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc });
      await rlt.startRecording();
      await setGuard(page, { prompt: prompt({ body: "noise", silentMin: 15 }) });
      await expect(page.getByTestId("guard-body")).toHaveText(rlt.t("guard.prompt.body.noise", { minutes: 15 }));
    });

    test(`AC-QT06.x: lop 2 gia han dung chuoi guard.renew.* ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc });
      await rlt.startRecording();
      await setGuard(page, { prompt: prompt({ kind: "renew", silentMin: 20 }) });
      const d = page.getByTestId("guard-dialog");
      await expect(d).toHaveAttribute("data-kind", "renew");
      await expect(d.getByRole("heading")).toContainText(rlt.t("guard.renew.title"));
      await expect(page.getByTestId("guard-body")).toHaveText(rlt.t("guard.renew.body", { minutes: 20 }));
      await expect(page.getByTestId("guard-keep")).toHaveText(rlt.t("guard.renew.keep"));
      await expect(page.getByTestId("guard-stop")).toHaveText(rlt.t("guard.renew.stop"));
    });

    test(`AC-QT06.4: tu choi gia han dung phien va hien the ly do ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc });
      await rlt.startRecording();
      await setGuard(page, { prompt: prompt({ kind: "renew", silentMin: 30 }) });
      await page.getByTestId("guard-stop").click();
      await expect(page.getByTestId("guard-dialog")).toHaveCount(0);
      await expect(page.getByTestId("guard-end")).toContainText(rlt.t("guard.end.renewDeclined"));
    });

    test(`AC-QT01.8: sau khi tu dung hien the ly do va nut Ghi lai bat dau phien moi ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc });
      await rlt.startRecording();
      await setGuard(page, { prompt: prompt() });
      await page.getByTestId("guard-stop").click();
      const end = page.getByTestId("guard-end");
      await expect(end).toContainText(rlt.t("guard.end.idle", { minutes: 10 }));
      await page.getByTestId("guard-resume").click();
      await expect(rlt.btn("tool.stop")).toBeVisible();
      await expect(page.getByTestId("guard-end")).toHaveCount(0);
      expect((await rlt.calls("guard_dismiss_end")).length).toBe(1);
      expect((await rlt.calls("session_start")).length).toBe(2);
    });

    test(`AC-QT05.2: nut Tam dung co ghi chu khong tinh tien Soniox, hien ro khi dang tam dung ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc });
      await rlt.startRecording();
      await expect(page.getByTestId("pause-btn")).toHaveAttribute("title", rlt.t("guard.pause.nobill"));
      await expect(page.getByTestId("pause-nobill")).toHaveCount(0);
      await rlt.btn("tool.pause").click();
      await expect(page.getByTestId("pause-nobill")).toHaveText(rlt.t("guard.pause.nobill"));
      await rlt.btn("tool.resume").click();
      await expect(page.getByTestId("pause-nobill")).toHaveCount(0);
    });

    test(`AC-QT04.1: tab Chung co muc tu dung, mac dinh 10 phut, BYOK co Tat ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc });
      await openSettings(page, rlt);
      const sel = page.getByTestId("guard-after");
      await expect(sel).toHaveValue("10");
      const labels = await sel.locator("option").allTextContents();
      expect(labels).toContain(rlt.t("guard.settings.off"));
      expect(labels).toContain(rlt.t("guard.settings.minutes", { n: 30 }));
      await sel.selectOption("15");
      const [c] = await rlt.calls("guard_set_after");
      expect(c.args).toEqual({ minutes: 15, confirmOff: false });
    });

    test(`AC-QT04.2: che do tai khoan chi 5 den 30 va khong co Tat ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc, guard: { mode: "account", options: [5, 10, 15, 20, 30], canTurnOff: false } });
      await openSettings(page, rlt);
      const values = await page.getByTestId("guard-after").locator("option").evaluateAll(o => o.map(x => (x as HTMLOptionElement).value));
      expect(values).toEqual(["5", "10", "15", "20", "30"]);
    });

    test(`AC-QT04.3: chon Tat can xac nhan, Huy giu gia tri cu ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc });
      await openSettings(page, rlt);
      const sel = page.getByTestId("guard-after");
      await sel.selectOption("off");
      const dlg = page.getByTestId("guard-off-confirm");
      await expect(dlg).toContainText(rlt.t("guard.off.confirm.title"));
      expect((await rlt.calls("guard_set_after")).length).toBe(0);
      await page.getByTestId("guard-off-cancel").click();
      await expect(dlg).toHaveCount(0);
      await expect(sel).toHaveValue("10");
      expect((await rlt.calls("guard_set_after")).length).toBe(0);
    });

    test(`AC-QT04.3: xac nhan Tat thi gui confirmOff va hien nhan Tu dung: tat khi dang ghi ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc });
      await openSettings(page, rlt);
      await page.getByTestId("guard-after").selectOption("off");
      await page.getByTestId("guard-off-ok").click();
      await expect(page.getByTestId("guard-after")).toHaveValue("off");
      const [c] = await rlt.calls("guard_set_after");
      expect(c.args).toEqual({ minutes: null, confirmOff: true });
      await rlt.nav("nav.record").click();
      await rlt.startRecording();
      await expect(page.getByTestId("guard-off-chip")).toHaveText(rlt.t("guard.off.chip"));
    });

    test(`AC-QT04.4: khong ghi hoac tu dung bat thi khong co nhan Tu dung: tat ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc });
      await rlt.startRecording();
      await expect(page.getByTestId("guard-off-chip")).toHaveCount(0);
    });

    test(`AC-QT04.7: dong kenh canh bao noi ro bat hay tat ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc });
      await openSettings(page, rlt);
      await expect(page.getByTestId("guard-channel")).toHaveText(rlt.t("guard.settings.channel.off"));
      await setGuard(page, { channelOn: true });
      await expect(page.getByTestId("guard-channel")).toHaveText(rlt.t("guard.settings.channel.on"));
    });

    test(`AC-QT04.6: gia tri luu vuot gioi han hien ghi chu clamped ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc, guard: { mode: "account", options: [5, 10, 15, 20, 30], canTurnOff: false, afterMin: 30, clamped: true } });
      await openSettings(page, rlt);
      await expect(page.getByTestId("guard-clamped")).toContainText(rlt.t("guard.settings.clamped"));
    });
  });
}

test.describe("Chong quen tat phien: ban phim, tieu diem, doc man hinh", () => {
  test("AC-QT02.7: Esc la Tiep tuc ghi, khong dung phien", async ({ page, rlt }) => {
    await rlt.open();
    await rlt.startRecording();
    await setGuard(page, { prompt: prompt() });
    await expect(page.getByTestId("guard-dialog")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByTestId("guard-dialog")).toHaveCount(0);
    expect((await rlt.calls("guard_answer")).map(c => c.args)).toEqual([{ keep: true }]);
    await expect(rlt.btn("tool.stop")).toBeVisible();
  });

  test("AC-QT02.7: Enter bam nut mac dinh Tiep tuc ghi; nut Dung ngay co the bam bang Tab roi Enter", async ({ page, rlt }) => {
    await rlt.open();
    await rlt.startRecording();
    await setGuard(page, { prompt: prompt() });
    await expect(page.getByTestId("guard-keep")).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(page.getByTestId("guard-dialog")).toHaveCount(0);
    expect((await rlt.calls("guard_answer")).map(c => c.args)).toEqual([{ keep: true }]);

    await setGuard(page, { prompt: prompt() });
    await expect(page.getByTestId("guard-keep")).toBeFocused();
    await page.keyboard.press("Shift+Tab");
    await expect(page.getByTestId("guard-stop")).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(page.getByTestId("guard-dialog")).toHaveCount(0);
    expect((await rlt.calls("guard_answer")).map(c => c.args)).toEqual([{ keep: true }, { keep: false }]);
  });

  test("AC-QT02.7: Tab xoay vong trong hop thoai", async ({ page, rlt }) => {
    await rlt.open();
    await rlt.startRecording();
    await setGuard(page, { prompt: prompt() });
    await expect(page.getByTestId("guard-keep")).toBeFocused();
    for (let i = 0; i < 4; i++) {
      await page.keyboard.press("Tab");
      expect(await page.evaluate(() => !!document.activeElement?.closest("[data-testid=guard-dialog]"))).toBe(true);
    }
  });

  test("AC-QT02.7: vung doc man hinh la aria-live polite va chi doi o moc 60, 30, 10", async ({ page, rlt }) => {
    await rlt.open();
    await rlt.startRecording();
    await setGuard(page, { prompt: prompt({}, 60) });
    const sr = page.getByTestId("guard-sr");
    await expect(sr).toHaveAttribute("aria-live", "polite");
    await expect(sr).toContainText(/\b(60|59)\b/);
    const first = await sr.textContent();
    // 20 giay sau (con 40): chua toi moc 30, noi dung vung doc khong doi.
    await setGuard(page, { prompt: prompt({}, 40) });
    await page.waitForTimeout(600);
    expect(await sr.textContent()).toBe(first);
    // Con khoang 29 giay: qua moc 30, doi mot lan (so doc la 30, 29 hoac 28 tuy nhip 250 ms).
    await setGuard(page, { prompt: prompt({}, 29) });
    await expect(sr).toContainText(/\b(30|29|28)\b/);
    expect(await sr.textContent()).not.toBe(first);
  });

  test("AC-QT02.6: so giay tinh tu han chot tuyet doi, khong tu so lan tick", async ({ page, rlt }) => {
    await rlt.open();
    await rlt.startRecording();
    await setGuard(page, { prompt: prompt({}, 25) });
    await expect(page.getByTestId("guard-countdown")).toContainText(/\b(25|24)\b/);
    // Han chot moi con 8 giay (nhu cua so vua tinh day sau khi may ngu): hien dung ngay, khong tru dan tu 25.
    await setGuard(page, { prompt: prompt({}, 8) });
    await expect(page.getByTestId("guard-countdown")).toContainText(/\b(8|7)\b/);
    // Dem nguoc giam theo dong ho that.
    const t0 = Number((await page.getByTestId("guard-countdown").textContent())!.match(/\d+/)![0]);
    await page.waitForTimeout(2300);
    const t1 = Number((await page.getByTestId("guard-countdown").textContent())!.match(/\d+/)![0]);
    expect(t0 - t1).toBeGreaterThanOrEqual(2);
    expect(t0 - t1).toBeLessThanOrEqual(3);
  });

  test("AC-QT03.6: hop thoai khong cuop tieu diem cua cua so khac va khong phat am thanh", async ({ page, rlt }) => {
    await rlt.open();
    await rlt.startRecording();
    const audio = await page.evaluate(() => { (window as any).__plays = 0; const o = HTMLMediaElement.prototype.play; HTMLMediaElement.prototype.play = function () { (window as any).__plays++; return o.call(this); }; return true; });
    expect(audio).toBe(true);
    await setGuard(page, { prompt: prompt() });
    await expect(page.getByTestId("guard-dialog")).toBeVisible();
    expect(await page.evaluate(() => (window as any).__plays)).toBe(0);
    expect(await page.locator("audio, video").count()).toBe(0);
  });

  test("AC-QT02.3: co giong noi lai thi hop thoai tu dong dong va hien dong bao 3 giay", async ({ page, rlt }) => {
    await rlt.open();
    await rlt.startRecording();
    await setGuard(page, { prompt: prompt() });
    await expect(page.getByTestId("guard-dialog")).toBeVisible();
    await setGuard(page, { prompt: null, notice: "autoclosed" });
    await expect(page.getByTestId("guard-dialog")).toHaveCount(0);
    const note = page.getByTestId("guard-autoclosed");
    await expect(note).toHaveText(rlt.t("guard.prompt.autoclosed"));
    await expect(note).toHaveCount(0, { timeout: 5000 });
    await expect(rlt.btn("tool.stop")).toBeVisible();
  });

  test("AC-QT02.4: dung phien tu bang ben ngoai (Rust) dong hop thoai va khong de lai the cu", async ({ page, rlt }) => {
    await rlt.open();
    await rlt.startRecording();
    await setGuard(page, { prompt: prompt() });
    await expect(page.getByTestId("guard-dialog")).toBeVisible();
    await setGuard(page, { prompt: null, lastEnd: { reason: "idle", minutes: 10, atMs: Date.now() } });
    await rlt.emit({ kind: "state", state: "idle" });
    await expect(page.getByTestId("guard-dialog")).toHaveCount(0);
    await expect(page.getByTestId("guard-end")).toContainText(rlt.t("guard.end.idle", { minutes: 10 }));
  });

  test("AC-QT02.7: hop thoai khong co vi pham axe", async ({ page, rlt }) => {
    await rlt.open();
    await rlt.startRecording();
    await setGuard(page, { prompt: prompt() });
    await expect(page.getByTestId("guard-dialog")).toBeVisible();
    const r = await new AxeBuilder({ page }).include("[data-testid=guard-dialog]").analyze();
    expect(r.violations.map(v => v.id)).toEqual([]);
  });

  test("AC-QT03.1(d): cua so phu de S01 hien banner dem nguoc khi co hop thoai va tat khi het", async ({ page, rlt }) => {
    await page.setViewportSize({ width: 640, height: 200 });
    await rlt.open();
    await page.goto("/subtitle.html");
    await expect(page.locator(".tools")).toBeAttached();
    await expect(page.getByTestId("guard-s01-banner")).toHaveCount(0);
    await setGuard(page, { prompt: prompt({}, 30) });
    const b = page.getByTestId("guard-s01-banner");
    await expect(b).toContainText(/\b(30|29)\b/);
    await setGuard(page, { prompt: null });
    await expect(b).toHaveCount(0);
  });

  test("AC-QT03.1(d): popup mo giua luc dang dem nguoc thi hien banner ngay (guard_get)", async ({ page, rlt }) => {
    await page.setViewportSize({ width: 640, height: 200 });
    await rlt.open({ guard: { prompt: prompt({}, 40) } });
    await page.goto("/subtitle.html");
    await expect(page.getByTestId("guard-s01-banner")).toBeVisible();
    expect((await rlt.calls("guard_get")).length).toBeGreaterThan(0);
  });
});
