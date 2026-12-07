// N-5 G1 (nhac ghi khi co cuoc hop), phan giao dien. Lop Tauri la gia: Rust quyet dinh khi nao phat hien; o day chi kiem
// NGUOI DUNG THAY GI va O DAU: muc trong Cai dat > Chung, loi moi mot lan sau lan ghi that bai thanh cong dau tien,
// hop thoai phap ly, the "Ghi cuoc hop nay?". Khong co test nao o day do tin hieu he dieu hanh that (xem docs/fix-n5-hien-thi-bao-cao.md).
import type { Page } from "@playwright/test";
import { test, expect, type Rlt } from "./fixtures.ts";

const view = (page: Page, patch: Record<string, unknown>) => page.evaluate(p => {
  const r = (window as any).__rlt;
  return r.emitEvent("meeting://changed", { enabled: true, legalAck: true, invite: "done", apps: [{ id: "zoom", name: "Zoom", muted: false }, { id: "teams", name: "Microsoft Teams", muted: false }], silent: false, snoozedUntilMs: null, pendingApp: null, permission: "granted", ...p });
}, patch);

const openGeneral = async (rlt: Rlt) => {
  await rlt.nav("nav.settings").click();
  await expect(rlt.page.getByTestId("meeting-settings")).toBeAttached();
};

/** Ghi mot phien co noi dung roi dung (lines > 0). */
async function recordAndStop(rlt: Rlt, lines = 2) {
  await rlt.startRecording();
  for (let i = 1; i <= lines; i++) await rlt.emit(rlt.line(i, i, `Hello ${i}`, `Ola ${i}`));
  await rlt.btn("tool.stop").click();
  await expect(rlt.btn("tool.start")).toBeEnabled();
}

for (const loc of ["en", "pt-PT", "vi"] as const) {
  test.describe(`N-5 nhac cuoc hop ${loc}`, () => {
    test(`AC-N5-01.1: mac dinh TAT, muc nam trong Cai dat > Chung, khong co hop thoai nao tu hien ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc });
      await expect(page.getByTestId("meeting-invite")).toHaveCount(0);
      await expect(page.getByTestId("meeting-card")).toHaveCount(0);
      await openGeneral(rlt);
      const card = page.getByTestId("meeting-settings");
      await expect(card.getByRole("heading", { name: rlt.t("meet.set.title") })).toBeVisible();
      await expect(page.getByTestId("meeting-status")).toHaveText(rlt.t("meet.set.off"));
      await expect(card.getByRole("switch", { name: rlt.t("meet.set.toggle") })).not.toBeChecked();
      expect((await rlt.calls("meeting_set_enabled")).length).toBe(0);
    });

    test(`US-N5-01: muc nhac hop thay duoc ngay khi mo Cai dat, khong phai cuon xuong ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc });
      await openGeneral(rlt);
      const sw = page.getByTestId("meeting-settings").getByRole("switch", { name: rlt.t("meet.set.toggle") });
      await expect(sw).toBeInViewport();
    });

    // Review 7.1: o khung 1100x760 ban cu van dat o en va vi, nen test tren chi bao ve pt-PT. Khung thap hon (cao 600) moi phan biet duoc ba ngon ngu.
    test(`US-N5-01: o cua so thap (cao 600) muc nhac hop van thay duoc ngay khi mo Cai dat ${loc}`, async ({ page, rlt }) => {
      await page.setViewportSize({ width: 1100, height: 600 });
      await rlt.open({ locale: loc });
      await openGeneral(rlt);
      const sw = page.getByTestId("meeting-settings").getByRole("switch", { name: rlt.t("meet.set.toggle") });
      await expect(sw).toBeInViewport();
    });

    test(`AC-N5-01.2: loi moi hien MOT lan sau lan ghi that bai thanh cong dau tien, "De sau" thi khong hien lai ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc });
      await recordAndStop(rlt);
      const inv = page.getByTestId("meeting-invite");
      await expect(inv).toBeVisible();
      await expect(inv.getByRole("heading")).toHaveText(rlt.t("meet.invite.title"));
      await inv.getByRole("button", { name: rlt.t("meet.invite.later") }).click();
      await expect(inv).toHaveCount(0);
      await recordAndStop(rlt);
      await expect(inv).toHaveCount(0);
      await openGeneral(rlt);
      await expect(page.getByTestId("meeting-status")).toHaveText(rlt.t("meet.set.off"));
    });

    test(`AC-N5-01.2: ghi khong co noi dung (0 dong) khong tao loi moi ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc });
      await recordAndStop(rlt, 0);
      await expect(page.getByTestId("meeting-invite")).toHaveCount(0);
      expect((await rlt.calls("meeting_note_recording_success")).length).toBe(0);
    });

    test(`AC-N5-09.1: bat tu loi moi phai qua hop thoai phap ly roi moi "Dang theo doi" ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc });
      await recordAndStop(rlt);
      await page.getByTestId("meeting-invite").getByRole("button", { name: rlt.t("meet.invite.on") }).click();
      const legal = page.getByTestId("meeting-legal");
      await expect(legal).toBeVisible();
      await legal.getByRole("button", { name: rlt.t("meet.legal.ok") }).click();
      await expect(legal).toHaveCount(0);
      await openGeneral(rlt);
      await expect(page.getByTestId("meeting-status")).toHaveText(rlt.t("meet.set.watching"));
    });

    test(`AC-N5-09.1: huy hop thoai phap ly thi cong tac van TAT ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc });
      await openGeneral(rlt);
      const sw = page.getByTestId("meeting-settings").getByRole("switch", { name: rlt.t("meet.set.toggle") });
      await sw.click();
      const legal = page.getByTestId("meeting-legal");
      await expect(legal).toBeVisible();
      await legal.getByRole("button", { name: rlt.t("meet.legal.cancel") }).click();
      await expect(legal).toHaveCount(0);
      await expect(sw).not.toBeChecked();
      await expect(page.getByTestId("meeting-status")).toHaveText(rlt.t("meet.set.off"));
    });

    test(`AC-N5-04: the "Ghi cuoc hop nay?" hien khi Rust bao co app cho, chi ghi khi bam nut ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc, meeting: { enabled: true, legalAck: true, invite: "done", permission: "granted" } });
      await expect(page.getByTestId("meeting-card")).toHaveCount(0);
      await view(page, { pendingApp: "zoom" });
      const card = page.getByTestId("meeting-card");
      await expect(card).toBeVisible();
      await expect(card.getByRole("heading")).toHaveText(rlt.t("meet.card.title", { app: "Zoom" }));
      await expect(card.getByText(rlt.t("meet.card.legal"))).toBeVisible();
      // Chi nhac: chua co lenh bat dau ghi nao duoc goi.
      expect((await rlt.calls("session_start")).length).toBe(0);
      await card.getByRole("button", { name: rlt.t("meet.card.start") }).click();
      await expect(rlt.btn("tool.stop")).toBeVisible();
      expect((await rlt.calls("session_start")).length).toBe(1);
    });

    test(`AC-N5-04.5: dong the (Esc) khong ghi va khong mo phien ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc, meeting: { enabled: true, legalAck: true, invite: "done", permission: "granted" } });
      await view(page, { pendingApp: "teams" });
      await expect(page.getByTestId("meeting-card")).toBeVisible();
      await page.keyboard.press("Escape");
      await expect(page.getByTestId("meeting-card")).toHaveCount(0);
      expect((await rlt.calls("session_start")).length).toBe(0);
    });

    // Unslop #5: nut ✕ goi `dismiss` (bo qua 5 phut, nhu Esc) nen nhan la "Dong", khong phai "De sau". "De sau" la nut rieng goi `snooze`.
    test(`unslop #5: nut X cua the nhan "Dong" va goi dismiss; nut "De sau" rieng goi snooze ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc, meeting: { enabled: true, legalAck: true, invite: "done", permission: "granted" } });
      await view(page, { pendingApp: "zoom" });
      const card = page.getByTestId("meeting-card");
      const x = card.getByTestId("meeting-card-close");
      await expect(x).toHaveAccessibleName(rlt.t("common.close"));
      await expect(card.getByRole("button", { name: rlt.t("meet.card.snooze") })).toHaveCount(1);
      await x.click();
      await expect(card).toHaveCount(0);
      expect((await rlt.calls("meeting_respond")).at(-1)?.args).toMatchObject({ kind: "dismiss" });
      await view(page, { pendingApp: "zoom" });
      await card.getByRole("button", { name: rlt.t("meet.card.snooze") }).click();
      expect((await rlt.calls("meeting_respond")).at(-1)?.args).toMatchObject({ kind: "snooze" });
    });

    // Unslop #6: the chi lay focus khi focus dang o body; dang go o o khac thi giu nguyen.
    test(`unslop #6: the nhac hop khong cuop focus cua o dang go, nhung lay focus khi khong co gi giu focus ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc, meeting: { enabled: true, legalAck: true, invite: "done", permission: "granted" } });
      await page.evaluate(() => {
        const i = document.createElement("input"); i.id = "typing-probe"; i.type = "text"; i.setAttribute("aria-label", "probe");
        document.body.appendChild(i); i.focus();
      });
      await expect(page.locator("#typing-probe")).toBeFocused();
      await view(page, { pendingApp: "zoom" });
      const card = page.getByTestId("meeting-card");
      await expect(card).toBeVisible();
      await expect(page.locator("#typing-probe")).toBeFocused();
      await page.keyboard.press("Escape");
      await expect(card).toHaveCount(0);
      await page.evaluate(() => { (document.activeElement as HTMLElement | null)?.blur(); document.getElementById("typing-probe")?.remove(); });
      await view(page, { pendingApp: "teams" });
      await expect(card).toBeVisible();
      await expect(card.getByRole("button", { name: rlt.t("meet.card.start") })).toBeFocused();
    });

    test(`AC-N5-07: the quyen thong bao hien dung ba trang thai va nut ${loc}`, async ({ page, rlt }) => {
      await rlt.open({ locale: loc, meeting: { enabled: true, legalAck: true, invite: "done", permission: "denied" } });
      await openGeneral(rlt);
      const perm = page.getByTestId("meeting-perm");
      await expect(perm).toHaveAttribute("data-state", "denied");
      await expect(perm.getByRole("button", { name: rlt.t("meet.perm.open") })).toBeVisible();
    });
  });
}
