// Cai dat > Tai khoan: dang nhap Google (lop Tauri la gia: KHONG co Google that, KHONG co may chu that).
// Phan thuc te (trinh duyet that, Client ID Desktop that, man hinh tren may that) xem docs/tai-khoan-khung-bao-cao.md.
import { test, expect } from "./fixtures.ts";
import type { Page } from "@playwright/test";

async function openAccount(page: Page, rlt: any) {
  await rlt.nav("nav.settings").click();
  await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t("set.tab.account") }).click();
  await expect(page.getByRole("heading", { name: rlt.t("acct.title") })).toBeVisible();
}
const finish = (page: Page, r: string) => page.evaluate(x => (window as any).__rlt.accountFinish(x), r);
const byId = (page: Page, id: string) => page.getByTestId(id);

test.describe("Cai dat: Tai khoan (dang nhap Google)", () => {
  test("chua cau hinh may chu: nut dang nhap khong hien, co giai thich, khong goi lenh dang nhap", async ({ page, rlt }) => {
    await rlt.open({ account: { configured: false } });
    await openAccount(page, rlt);
    await expect(byId(page, "acct-notconfigured")).toBeVisible();
    await expect(byId(page, "acct-signin")).toHaveCount(0);
    expect(await rlt.calls("account_sign_in")).toHaveLength(0);
  });

  test("chua dang nhap: nut chu chinh thuc, ghi chu chi nhan email, bam -> cho -> huy khong tao tai khoan", async ({ page, rlt }) => {
    await rlt.open();
    await openAccount(page, rlt);
    await expect(byId(page, "acct-signin")).toContainText(rlt.t("auth.google.button"));
    await expect(page.getByText(rlt.t("auth.google.note"))).toBeVisible();
    await byId(page, "acct-signin").click();
    await expect(byId(page, "acct-waiting")).toContainText(rlt.t("auth.google.waiting"));
    await expect(rlt.btn("auth.google.reopen")).toBeVisible();
    await rlt.btn("auth.google.cancel").click();
    await expect(byId(page, "acct-signin")).toBeVisible();
    // Huy la y cua nguoi dung: khong hien loi.
    await expect(byId(page, "acct-err")).toHaveCount(0);
    expect(await rlt.calls("account_sign_in_cancel")).toHaveLength(1);
  });

  test("dang nhap lan dau: dieu khoan -> chap nhan -> da dang nhap, goi 3600 giay, goi tra phi chua mo", async ({ page, rlt }) => {
    await rlt.open({ account: { signInResult: "needs_terms" } });
    await openAccount(page, rlt);
    await byId(page, "acct-signin").click();
    await finish(page, "ok");
    await expect(byId(page, "acct-terms")).toContainText("2026-12");
    await byId(page, "acct-terms-accept").click();
    await expect(byId(page, "acct-email")).toContainText("chu@example.com");
    await expect(byId(page, "acct-state")).toContainText(rlt.t("acct.state.signedin"));
    await expect(byId(page, "acct-plan")).toContainText(rlt.t("acct.plan.trial"));
    await expect(byId(page, "acct-remaining")).toContainText("1 h 0 min");
    await expect(byId(page, "acct-pending")).toContainText(rlt.t("acct.pending"));
    await expect(byId(page, "acct-simulated")).toBeVisible();
    await expect(byId(page, "acct-welcome")).toBeVisible();
    const [c] = await rlt.calls("account_resume_login");
    expect(c.args).toEqual({ acceptTerms: true, replaceDeviceId: null });
  });

  test("tu choi dieu khoan: khong goi may chu them, quay ve nut dang nhap", async ({ page, rlt }) => {
    await rlt.open({ account: { signInResult: "needs_terms" } });
    await openAccount(page, rlt);
    await byId(page, "acct-signin").click();
    await finish(page, "ok");
    await rlt.btn("acct.terms.decline").click();
    await expect(byId(page, "acct-signin")).toBeVisible();
    expect(await rlt.calls("account_resume_login")).toHaveLength(0);
  });

  test("het ma loi dang nhap hien dung chu: tu choi, email chua xac minh, het gio, offline, dich vu khong tra loi", async ({ page, rlt }) => {
    const cases: [string, string][] = [
      ["account_denied", "auth.google.denied"],
      ["account_email_unverified", "auth.google.emailUnverified"],
      ["account_timeout", "auth.google.timeout"],
      ["account_offline", "auth.google.offline"],
      ["account_service_down", "auth.google.serviceDown"],
      ["account_server_nonce_used", "err.account.generic"],
      ["account_server_email_not_allowed", "err.account.notAllowed"],
    ];
    await rlt.open();
    await openAccount(page, rlt);
    for (const [code, key] of cases) {
      await byId(page, "acct-signin").click();
      await finish(page, code);
      await expect(byId(page, "acct-err")).toContainText(rlt.t(key));
    }
  });

  test("da dang nhap san: hien email, thiet bi, ghi chu dang xuat khong rut quyen o Google, mo trang quan ly quyen", async ({ page, rlt }) => {
    await rlt.open({ account: { state: "signed_in", email: "a@b.co", plan: "trial", remainingSeconds: 5400, devices: [{ deviceId: "me", name: "This PC", current: true }, { deviceId: "x", name: "Laptop", current: false }] } });
    await openAccount(page, rlt);
    await expect(byId(page, "acct-email")).toContainText("a@b.co");
    await expect(byId(page, "acct-remaining")).toContainText("1 h 30 min");
    await expect(byId(page, "acct-device")).toHaveCount(2);
    await expect(page.getByText(rlt.t("auth.signOut.note"))).toBeVisible();
    await expect(page.getByText(rlt.t("acct.byok"))).toBeVisible();
    await byId(page, "acct-revoke-help").click();
    expect(await rlt.calls("account_open_google_permissions")).toHaveLength(1);
  });

  test("dang xuat: khong hoi khi khong co phien; co phien dang chay thi hoi truoc roi moi dang xuat", async ({ page, rlt }) => {
    await rlt.open({ account: { state: "signed_in", email: "a@b.co", plan: "trial", remainingSeconds: 60, activeLease: true } });
    await openAccount(page, rlt);
    await byId(page, "acct-signout").click();
    await expect(byId(page, "acct-signout-confirm")).toContainText(rlt.t("auth.signOut.confirmRunning"));
    expect(await rlt.calls("account_sign_out")).toHaveLength(0);
    await byId(page, "acct-signout-confirm").getByRole("button", { name: rlt.t("auth.signOut") }).click();
    await expect(byId(page, "acct-signin")).toBeVisible();
    const [c] = await rlt.calls("account_sign_out");
    expect(c.args.allDevices).toBe(false);
  });

  test("dang xuat khong co phien: lam ngay, khong hoi; dang xuat moi thiet bi gui allDevices", async ({ page, rlt }) => {
    await rlt.open({ account: { state: "signed_in", email: "a@b.co", plan: "trial", remainingSeconds: 60 } });
    await openAccount(page, rlt);
    await byId(page, "acct-signout-all").click();
    await expect(byId(page, "acct-signin")).toBeVisible();
    await expect(byId(page, "acct-signout-confirm")).toHaveCount(0);
    const [c] = await rlt.calls("account_sign_out");
    expect(c.args.allDevices).toBe(true);
  });

  test("het phien: hien yeu cau dang nhap lai bang chu cua spec va van co nut dang nhap", async ({ page, rlt }) => {
    await rlt.open({ account: { state: "reauth_required" } });
    await openAccount(page, rlt);
    await expect(byId(page, "acct-reauth")).toContainText(rlt.t("auth.reauth.required"));
    await expect(byId(page, "acct-signin")).toBeVisible();
  });

  test("may thu 6: hien danh sach de thay mot may, goi lai voi replaceDeviceId", async ({ page, rlt }) => {
    await rlt.open({ account: { signInResult: "device_limit" } });
    await openAccount(page, rlt);
    await byId(page, "acct-signin").click();
    await finish(page, "ok");
    await expect(byId(page, "acct-devlimit")).toContainText(rlt.t("acct.devices.limit"));
    await page.getByText("Laptop").locator("xpath=ancestor::div[contains(@class,'rw')][1]").getByRole("button", { name: rlt.t("acct.devices.replace") }).click();
    await expect(byId(page, "acct-email")).toBeVisible();
    const [c] = await rlt.calls("account_resume_login");
    expect(c.args.replaceDeviceId).toBe("d2");
  });

  test("xoa tai khoan: ghi chu khong rut quyen o Google, xac nhan bang Google, xong ve man chua dang nhap", async ({ page, rlt }) => {
    await rlt.open({ account: { state: "signed_in", email: "a@b.co", plan: "trial", remainingSeconds: 60 } });
    await openAccount(page, rlt);
    await byId(page, "acct-delete").click();
    await expect(byId(page, "acct-delete-panel")).toContainText(rlt.t("auth.delete.notice"));
    expect(await rlt.calls("account_delete")).toHaveLength(0);
    await byId(page, "acct-delete-confirm").click();
    await expect(byId(page, "acct-signin")).toBeVisible();
    expect(await rlt.calls("account_delete")).toHaveLength(1);
  });

  test("xoa nham tai khoan Google: bao dung chu, van con dang nhap", async ({ page, rlt }) => {
    await rlt.open({ account: { state: "signed_in", email: "a@b.co", plan: "trial", remainingSeconds: 60, deleteError: "account_wrong_account" } });
    await openAccount(page, rlt);
    await byId(page, "acct-delete").click();
    await byId(page, "acct-delete-confirm").click();
    await expect(byId(page, "acct-err")).toContainText(rlt.t("auth.delete.wrongAccount"));
    await expect(byId(page, "acct-email")).toBeVisible();
  });

  test("BYOK khong doi: dang nhap va dang xuat khong ghi hay xoa khoa Soniox cua nguoi dung", async ({ page, rlt }) => {
    await rlt.open({ account: { state: "signed_in", email: "a@b.co", plan: "trial", remainingSeconds: 60 } });
    await openAccount(page, rlt);
    await byId(page, "acct-signout").click();
    await expect(byId(page, "acct-signin")).toBeVisible();
    const cmds: string[] = await page.evaluate(() => (window as any).__rlt.calls.map((x: any) => x.cmd));
    // Lenh doc `soniox_has_api_key` la cua vo ung dung luc khoi dong; chi cam lenh ghi/xoa.
    expect(cmds.filter(c => ["soniox_save_api_key", "soniox_clear_api_key"].includes(c))).toEqual([]);
  });
});
