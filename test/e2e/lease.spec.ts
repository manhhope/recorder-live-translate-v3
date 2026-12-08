// Noi lease (ADR-26 muc 19): dang nhap Google -> xin lease -> ghi -> canh bao mat ket noi -> han muc. Lop Tauri la gia:
// KHONG co Google that, KHONG co may chu that, KHONG co Soniox that. Rust quyet dinh nhip tim/gia han/thu lai (test cargo);
// o day chi kiem cach hien thi, cac ma loi khi xin lease, va BYOK khong dinh toi lease.
import type { Page } from "@playwright/test";
import { test, expect, type Rlt } from "./fixtures.ts";

const setLease = (page: Page, patch: Record<string, unknown>) => page.evaluate(p => (window as any).__rlt.setLease(p), patch);
const finish = (page: Page, r: string) => page.evaluate(x => (window as any).__rlt.accountFinish(x), r);
const banner = (page: Page) => page.getByTestId("lease-banner");

async function signInViaSettings(page: Page, rlt: Rlt) {
  await rlt.nav("nav.settings").click();
  await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t("set.tab.account") }).click();
  await page.getByTestId("acct-signin").click();
  await finish(page, "ok");
  await expect(page.getByTestId("acct-email")).toContainText("chu@example.com");
  await rlt.nav("nav.record").click();
}

for (const loc of ["en", "pt-PT"] as const) {
  test.describe(`Lease dich vu ${loc}`, () => {
    test(`dang nhap roi ghi khong can khoa Soniox, banner im khi moi thu binh thuong ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc, hasKey: false });
      await signInViaSettings(page, rlt);
      await expect(rlt.btn("tool.start")).toBeEnabled();
      await rlt.startRecording();
      expect(await rlt.calls("session_start")).toHaveLength(1);
      await setLease(page, {});
      await expect(banner(page)).toHaveCount(0);
    });

    test(`thang canh bao ket noi: icon, thong bao, thanh, khan, roi het khi nhip tot tro lai ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc, hasKey: false, account: { state: "signed_in", email: "chu@example.com" }, guard: { mode: "account" } });
      await rlt.startRecording();
      for (const [warn, key, level] of [["icon", "lease.warn.icon", "info"], ["notice", "lease.warn.notice", "warn"], ["bar", "lease.warn.bar", "warn"], ["urgent", "lease.warn.urgent", "crit"]] as const) {
        await setLease(page, { warn });
        await expect(banner(page)).toHaveText(new RegExp(rlt.t(key).replace(/[.*+?^${}()|[\]\\]/g, "\\$&")));
        await expect(banner(page)).toHaveAttribute("data-level", level);
      }
      await setLease(page, { warn: null });
      await expect(banner(page)).toHaveCount(0);
    });

    test(`mat ket noi: ngoai tuyen, het 30 phut tu thu lai, ban ghi van tiep tuc ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc, hasKey: false, account: { state: "signed_in" }, guard: { mode: "account" } });
      await rlt.startRecording();
      await setLease(page, { offline: true });
      await expect(banner(page)).toHaveAttribute("data-kind", "offline");
      await expect(banner(page)).toContainText(rlt.t("lease.offline"));
      await setLease(page, { autoRetryExhausted: true });
      await expect(banner(page)).toHaveAttribute("data-kind", "exhausted");
      await expect(banner(page)).toContainText(rlt.t("lease.exhausted"));
      // Van dang ghi: nut Dung con do.
      await expect(rlt.btn("tool.stop")).toBeVisible();
    });

    test(`canh bao han muc: con it, con duoi 5 phut, da cham ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc, hasKey: false, account: { state: "signed_in" }, guard: { mode: "account" } });
      await rlt.startRecording();
      await setLease(page, { capWarn: true, remainingSeconds: 3900 });
      await expect(banner(page)).toHaveAttribute("data-kind", "capWarn");
      await expect(page.getByTestId("lease-remaining")).toHaveText(rlt.t("lease.remaining", { h: 1, m: 5 }));
      await setLease(page, { capWarn: false, capWarn5: true, remainingSeconds: 240 });
      await expect(banner(page)).toHaveAttribute("data-kind", "capWarn5");
      await setLease(page, { capWarn5: false, capReached: true, resetsAt: 1_800_000_000 });
      await expect(banner(page)).toHaveAttribute("data-kind", "capReached");
      await expect(page.getByTestId("lease-resets")).toBeVisible();
    });

    for (const code of ["cap_day", "cap_month", "quota_exhausted", "blocked_v1", "session_revoked", "account_locked"]) {
      test(`ma dut khoat ${code}: banner do dung chuoi va ghi chu moc reset ${loc}`, async ({ page, rlt }) => {
        await rlt.open({ locale: loc, hasKey: false, account: { state: "signed_in" }, guard: { mode: "account" } });
        await rlt.startRecording();
        await setLease(page, { fatal: code, resetsAt: code.startsWith("cap_") ? 1_800_000_000 : null });
        await expect(banner(page)).toHaveAttribute("data-kind", "fatal");
        await expect(banner(page)).toHaveAttribute("data-level", "crit");
        await expect(banner(page)).toContainText(rlt.t("lease.fatal." + code.replace(/_/g, "")));
        if (code.startsWith("cap_")) await expect(page.getByTestId("lease-resets")).toBeVisible();
        else await expect(page.getByTestId("lease-resets")).toHaveCount(0);
      });
    }

    test(`khong xin duoc lease dau: hien loi ro, khong bat dau ghi ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc, hasKey: false, account: { state: "signed_in" }, guard: { mode: "account" }, lease: { startError: "lease_cap_day" } });
      await rlt.btn("tool.start").click();
      await expect(page.getByRole("alert").filter({ hasText: rlt.t("err.leasecapday") })).toBeVisible();
      await expect(rlt.btn("tool.stop")).toHaveCount(0);
    });

    test(`lease_active (409): thong diep rieng, khong roi ve loi chung ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc, hasKey: false, account: { state: "signed_in" }, guard: { mode: "account" }, lease: { startError: "lease_active" } });
      await rlt.btn("tool.start").click();
      await expect(page.getByRole("alert").filter({ hasText: rlt.t("err.leaseactive") })).toBeVisible();
      await expect(page.getByRole("alert").filter({ hasText: rlt.t("err.generic") })).toHaveCount(0);
      await expect(rlt.btn("tool.stop")).toHaveCount(0);
    });

    test(`mang loi khi xin lease: thong bao mang, co the thu lai ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc, hasKey: false, account: { state: "signed_in" }, guard: { mode: "account" }, lease: { startError: "lease_network" } });
      await rlt.btn("tool.start").click();
      await expect(page.getByRole("alert").filter({ hasText: rlt.t("err.leasenetwork") })).toBeVisible();
      await page.evaluate(() => { (window as any).__rlt.state.lease.startError = null; });
      await rlt.startRecording();
    });

    test(`BYOK: co khoa rieng thi khong co banner lease va khong can dang nhap ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc, hasKey: true });
      await rlt.startRecording();
      await expect(banner(page)).toHaveCount(0);
      expect(await rlt.calls("account_sign_in")).toHaveLength(0);
    });

    test(`BYOK thieu khoa: van hoi khoa Soniox, khong am tham dung dich vu ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc, hasKey: false });
      await rlt.btn("tool.start").click();
      await expect(page.getByRole("dialog")).toBeVisible();
      expect(await rlt.calls("session_start")).toHaveLength(0);
    });
  });
}
