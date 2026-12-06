// Cai dat > Javis (ADR-23, US-83/85): dia chi, hook, token, thu ket noi, dong y lan dau, cong tac mac dinh TAT, trang thai, ngat ket noi.
// Lop Tauri la gia: dong bo that, Keychain that va Javis that xem docs/javis-sync-bao-cao.md muc "Chi thu duoc tren may that".
import { test, expect } from "./fixtures.ts";
import type { Page } from "@playwright/test";

// Chuoi kho doan duoc: neu no xuat hien o noi khong phai o nhap token thi token da ro ri.
const CANARY = "TOKEN-CANARY-q7Zk39XaPmL2";

async function openJavis(page: Page, rlt: any) {
  await rlt.nav("nav.settings").click();
  await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t("set.tab.javis") }).click();
  await expect(page.getByRole("heading", { name: rlt.t("set.javis.title") })).toBeVisible();
}
// Thread nen that cap nhat DB roi day su kien; lop gia lam cung hai viec (ghi trang thai roi phat) de lan doc lai khong ghi de.
const status = (page: Page, s: Record<string, unknown>) =>
  page.evaluate(p => {
    const r = (window as any).__rlt;
    r.state.javis.status = p;
    r.emitEvent("javis://status", p);
  }, {
    state: "idle", pending: 0, failed: 0, waitingNetwork: 0, delivered: 0, lastDeliveredAt: null, lastErrorCode: null, backfillDone: 0, backfillTotal: 0, ...s,
  });
async function fillAndSave(page: Page, rlt: any, addr = "https://javis.example.com") {
  await page.getByTestId("javis-address").fill(addr);
  await page.getByTestId("javis-hook").fill("recorder-live");
  await page.getByTestId("javis-token").fill(CANARY);
  await page.getByTestId("javis-save").click();
  await expect(page.getByTestId("javis-token-saved")).toBeVisible();
}

test.describe("Cai dat: Javis", () => {
  test("mac dinh: cong tac TAT va khoa, nhan 'dong bo tat', khong goi lenh ghi nao", async ({ page, rlt }) => {
    await rlt.open();
    await openJavis(page, rlt);
    await expect(page.getByTestId("javis-live-toggle")).not.toBeChecked();
    await expect(page.getByTestId("javis-live-toggle")).toBeDisabled();
    await expect(page.getByText(rlt.t("set.javis.live.locked"))).toBeVisible();
    await expect(page.getByTestId("javis-status")).toContainText(rlt.t("set.javis.status.off"));
    // Luc khoi dong ung dung chi day lua chon ten nguoi noi, KHONG bat gi.
    const saves = await rlt.calls("javis_save_config");
    for (const c of saves) expect(c.args.input.enabled).toBeUndefined();
    // Nut Dong y/Ngat ket noi chua hien, khong co o nhap duong dan hay ten brain.
    await expect(page.getByTestId("javis-consent")).toHaveCount(0);
    await expect(page.getByTestId("javis-disconnect")).toHaveCount(0);
    await expect(page.getByLabel("path", { exact: false })).toHaveCount(0);
  });

  test("tab Javis nam sau Google Drive trong nhom Nang cao", async ({ page, rlt }) => {
    await rlt.open();
    await rlt.nav("nav.settings").click();
    const labels = await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button").allTextContents();
    const names = labels.map(s => s.trim());
    expect(names.indexOf(rlt.t("set.tab.javis"))).toBe(names.indexOf(rlt.t("set.tab.drive")) + 1);
  });

  test("luu cau hinh: token chi di mot chieu, giao dien chi thay 'da luu', DOM va localStorage khong chua token", async ({ page, rlt }) => {
    await rlt.open();
    await openJavis(page, rlt);
    const tok = page.getByTestId("javis-token");
    await expect(tok).toHaveAttribute("type", "password");
    await tok.fill(CANARY);
    await page.getByRole("button", { name: rlt.t("set.key.show") }).click();
    await expect(tok).toHaveAttribute("type", "text");
    await page.getByTestId("javis-address").fill("  https://javis.example.com ");
    await page.getByTestId("javis-hook").fill("recorder-live");
    await page.getByTestId("javis-save").click();
    await expect(page.getByTestId("javis-token-saved")).toBeVisible();
    await expect(page.getByTestId("javis-token")).toHaveCount(0);
    const [call] = (await rlt.calls("javis_save_config")).filter((c: any) => c.args.input.token);
    expect(call.args.input).toMatchObject({ baseUrl: "https://javis.example.com", hookId: "recorder-live", token: CANARY, sendTitle: true });
    // Moi phan hoi get_config tu Rust cung khong duoc chua token.
    const cfg = await page.evaluate(() => (window as any).__TAURI_INTERNALS__.invoke("javis_get_config"));
    expect(JSON.stringify(cfg)).not.toContain(CANARY);
    expect(await page.content()).not.toContain(CANARY);
    expect(await page.evaluate(() => JSON.stringify({ ...localStorage }))).not.toContain(CANARY);
    // Cong tac het khoa nhung van TAT.
    await expect(page.getByTestId("javis-live-toggle")).toBeEnabled();
    await expect(page.getByTestId("javis-live-toggle")).not.toBeChecked();
  });

  test("thu ket noi: ok, token bi tu choi, khong toi duoc may chu, ket qua khac", async ({ page, rlt }) => {
    for (const [res, key] of [
      [{ ok: true, code: "javis.ok" }, "set.javis.test.ok"],
      [{ ok: false, code: "javis.unauthorized" }, "set.javis.test.fail.auth"],
      [{ ok: false, code: "javis.network" }, "set.javis.test.fail.net"],
      [{ ok: false, code: "javis.hook_not_found" }, "set.javis.test.fail.other"],
    ] as const) {
      await rlt.open({ javisTest: res });
      await openJavis(page, rlt);
      await expect(page.getByTestId("javis-test")).toBeDisabled();
      await fillAndSave(page, rlt);
      await page.getByTestId("javis-test").click();
      await expect(page.getByTestId("javis-test-result")).toContainText(rlt.t(key));
      expect((await rlt.calls("javis_action")).some((c: any) => c.args.op === "test_connection")).toBe(true);
      await page.reload();
    }
  });

  test("bat dong bo lan dau: hop thoai dong y; 'Agree' bat va ghi dong y, 'Not now' giu TAT", async ({ page, rlt }) => {
    await rlt.open();
    await openJavis(page, rlt);
    await fillAndSave(page, rlt);
    const live = page.getByTestId("javis-live-toggle");
    await live.click();
    const dlg = page.getByTestId("javis-consent");
    await expect(dlg).toBeVisible();
    for (const k of ["javis.consent.title", "javis.consent.data", "javis.consent.where", "javis.consent.not", "javis.consent.stt", "javis.consent.speakers", "javis.consent.legal"])
      await expect(dlg).toContainText(rlt.t(k));
    await page.getByTestId("javis-consent-decline").click();
    await expect(dlg).toHaveCount(0);
    await expect(live).not.toBeChecked();
    expect((await rlt.calls("javis_save_config")).some((c: any) => c.args.input.enabled === true)).toBe(false);

    await live.click();
    await page.getByTestId("javis-consent-agree").click();
    await expect(live).toBeChecked();
    const on = (await rlt.calls("javis_save_config")).filter((c: any) => c.args.input.enabled === true);
    expect(on).toHaveLength(1);
    expect(on[0].args.input.acceptConsent).toBe(true);
    await expect(page.getByTestId("javis-status")).toContainText(rlt.t("set.javis.status.idle"));
    // Tat lai khong hoi dong y nua.
    await live.click();
    await expect(live).not.toBeChecked();
    await live.click();
    await expect(page.getByTestId("javis-consent")).toHaveCount(0);
    await expect(live).toBeChecked();
  });

  test("dia chi http: canh bao khong ma hoa", async ({ page, rlt }) => {
    await rlt.open();
    await openJavis(page, rlt);
    await expect(page.getByTestId("javis-insecure")).toHaveCount(0);
    await page.getByTestId("javis-address").fill("http://192.168.1.20:8080");
    await expect(page.getByTestId("javis-insecure")).toContainText(rlt.t("set.javis.insecure"));
    await page.getByTestId("javis-address").fill("https://javis.example.com");
    await expect(page.getByTestId("javis-insecure")).toHaveCount(0);
  });

  test("trang thai: dang gui bu k/n, cho mang, loi token; nut Thu lai goi retry_now; chi noi 'Last push', khong noi 'da luu trong brain'", async ({ page, rlt }) => {
    await rlt.open({ javis: { enabled: true, baseUrl: "https://javis.example.com", hookId: "recorder-live", hasToken: true, consentValid: true } });
    await openJavis(page, rlt);
    const st = page.getByTestId("javis-status");
    await status(page, { state: "backfill", backfillDone: 2, backfillTotal: 5, pending: 3 });
    await expect(st).toContainText(rlt.t("set.javis.status.backfill", { k: 2, n: 5 }));
    await expect(page.getByRole("progressbar")).toHaveAttribute("aria-valuenow", "2");
    await status(page, { state: "ok", lastDeliveredAt: "2099-01-01T14:32:08Z" });
    await expect(page.getByTestId("javis-last")).toHaveText(/^\d{2}:\d{2}:\d{2}$/);
    await expect(st).toContainText(rlt.t("set.javis.status.last"));
    await status(page, { state: "waiting_network", waitingNetwork: 3, pending: 3 });
    await expect(st).toContainText(rlt.t("set.javis.status.waitingnetwork"));
    await status(page, { state: "error", lastErrorCode: "javis.unauthorized", pending: 2, failed: 2 });
    await expect(st).toContainText(rlt.t("set.javis.err.unauthorized"));
    await expect(st).toContainText(rlt.t("set.javis.status.pending", { n: 2 }));
    await rlt.btn("set.javis.retry", st).click();
    expect((await rlt.calls("javis_action")).some((c: any) => c.args.op === "retry_now")).toBe(true);
    // Khong duoc hua "da luu vao brain" o bat ky dau trong tab.
    const body = (await page.locator(".sbody").innerText()).toLowerCase();
    expect(body).not.toMatch(/saved in the brain|saved to the brain|guardado no brain/);
  });

  test("hang doi hien cac khoi gan nhat kem trang thai va ma loi", async ({ page, rlt }) => {
    const blocks = [
      { blockStart: "2099-01-01T10:00:00Z", part: "", state: "delivered", lines: 40, final: false, attempts: 1, lastErrorCode: null, lastHttpStatus: 202, deliveredAt: "2099-01-01T10:01:00Z" },
      { blockStart: "2099-01-01T10:30:00Z", part: "", state: "failed", lines: 12, final: false, attempts: 6, lastErrorCode: "javis.server_error", lastHttpStatus: 503, deliveredAt: null },
    ];
    await rlt.open({ javis: { enabled: true, baseUrl: "https://javis.example.com", hookId: "recorder-live", hasToken: true, consentValid: true, blocks } });
    await openJavis(page, rlt);
    const list = page.getByTestId("javis-blocks");
    await expect(list.locator("li")).toHaveCount(2);
    await expect(list).toContainText(rlt.t("set.javis.blk.delivered"));
    await expect(list).toContainText(rlt.t("set.javis.blk.failed"));
    await expect(list).toContainText(rlt.t("set.javis.err.unavailable"));
  });

  test("ngat ket noi: hoi xac nhan, roi xoa cau hinh, token va tat dong bo", async ({ page, rlt }) => {
    await rlt.open({ javis: { enabled: true, baseUrl: "https://javis.example.com", hookId: "recorder-live", hasToken: true, consentValid: true } });
    await openJavis(page, rlt);
    await page.getByTestId("javis-disconnect").click();
    await expect(page.getByTestId("javis-disc-confirm")).toContainText(rlt.t("set.javis.disconnect.confirm"));
    expect((await rlt.calls("javis_action")).some((c: any) => c.args.op === "disconnect")).toBe(false);
    await page.getByTestId("javis-disc-yes").click();
    await expect(page.getByTestId("javis-token")).toBeVisible();
    await expect(page.getByTestId("javis-address")).toHaveValue("");
    await expect(page.getByTestId("javis-live-toggle")).not.toBeChecked();
    await expect(page.getByTestId("javis-disconnect")).toHaveCount(0);
    expect((await rlt.calls("javis_action")).filter((c: any) => c.args.op === "disconnect")).toHaveLength(1);
  });

  test("gia tri ngoai khoang bi tu choi voi thong bao ro", async ({ page, rlt }) => {
    await rlt.open();
    await openJavis(page, rlt);
    await page.getByTestId("javis-address").fill("https://javis.example.com");
    await page.getByTestId("javis-hook").fill("recorder-live");
    await page.getByTestId("javis-interval").fill("2");
    await page.getByTestId("javis-save").click();
    await expect(page.getByTestId("javis-error")).toContainText(rlt.t("set.javis.err.intervalinvalid"));
    await page.getByTestId("javis-interval").fill("15");
    await page.getByTestId("javis-block").fill("5");
    await page.getByTestId("javis-save").click();
    await expect(page.getByTestId("javis-error")).toContainText(rlt.t("set.javis.err.blockinvalid"));
  });

  test("lua chon ten nguoi noi duoc day sang thread dong bo va dung chung voi Drive", async ({ page, rlt }) => {
    await rlt.open();
    await openJavis(page, rlt);
    const names = page.getByTestId("javis-names-toggle");
    await expect(names).not.toBeChecked();
    await names.check();
    expect((await rlt.calls("javis_save_config")).some((c: any) => c.args.input.sendSpeakerNames === true)).toBe(true);
    expect(await page.evaluate(() => localStorage.getItem("rlt.drive.prefs"))).toContain("true");
  });

  test("pt-PT: chuoi hien dung ngon ngu, khong thieu khoa i18n", async ({ page, rlt }) => {
    await rlt.open({ locale: "pt-PT" });
    await openJavis(page, rlt);
    await expect(page.getByText(rlt.t("set.javis.intro"))).toBeVisible();
    await expect(page.getByTestId("javis-status")).toContainText(rlt.t("set.javis.status.off"));
  });
});
