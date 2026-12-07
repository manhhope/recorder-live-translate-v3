// US-63, US-64 (ban dau) va N-2 / US-120 den US-128: bien ban hop thay the the Tom tat. Lop Tauri la gia (tauri-mock.ts),
// nen day KHONG goi nha cung cap that. Cac test cu cua the Tom tat duoc viet lai theo hanh vi moi cua MinutesCard
// (nha cung cap, dong y, uoc tinh, cat dau vao, huy, loi, dich), khong bo ca nao.
import { test, expect, type Rlt } from "./fixtures.ts";
import type { Page } from "@playwright/test";

const cfg = (page: Page, v: Record<string, unknown>) => page.evaluate(x => { (window as any).__rlt.sum = Object.assign((window as any).__rlt.sum ?? {}, x); }, v);

// ADR-22: nut Tom tat cua cua so chinh chi goi `ask_ai_open(sessionId, summary=true)`; the (nay la bien ban) nam trong cua so
// Hoi AI noi (ask-ai.html). `openDetail` mo cua so do o dung the bien ban cua phien moi nhat.
async function openDetail(rlt: Rlt, loc: "en" | "pt-PT", aiKeys: Record<string, boolean> = { gemini: true, openai: false }, minutes: any[] = []) {
  await rlt.openAsk({ locale: loc, aiKeys, minutes }, "s-weekly", true);
}
// Lan dau dung mot nha cung cap: hop thoai dong y cua Hoi AI chan chay cho toi khi bam Dong y (AC-63.6).
async function agree(rlt: Rlt) {
  const card = rlt.page.getByTestId("min-card");
  await expect(rlt.btn("min.draft.create", card)).toBeDisabled();
  await rlt.btn("ask.consent.ok").click();
  await expect(rlt.btn("min.draft.create", card)).toBeEnabled();
}

for (const loc of ["en", "pt-PT"] as const) {
  test.describe(`Bien ban cuoc ghi (${loc})`, () => {
    test("man Phien: nut Tom tat o thanh tren goi ask_ai_open(phien, summary), KHONG con nut Hoi AI o do; nut noi van co", async ({ page, rlt }) => {
      await rlt.open({ locale: loc, aiKeys: { gemini: true, openai: false } });
      await rlt.nav("nav.sessions").click();
      await page.locator(".sesrow button").first().click();
      await expect(page.locator(".tr2").getByRole("button", { name: rlt.t("set.sc.a.askai") })).toHaveCount(0);
      await expect(page.getByTestId("ask-fab")).toBeVisible();
      await rlt.btn("ses.summarize", page.locator(".tr2")).click();
      await expect.poll(async () => (await rlt.calls("ask_ai_open")).at(-1)?.args).toEqual({ sessionId: "s-weekly", summary: true });
      await expect(page.getByTestId("min-card")).toHaveCount(0); // the nam trong cua so noi, khong o cua so chinh
    });

    test("the hien uoc tinh truoc khi chay (chua goi nha cung cap), chay ra ban nhap AI co nhan, noi dung la van ban thuan", async ({ page, rlt }) => {
      await openDetail(rlt, loc);
      const card = page.getByTestId("min-card");
      await expect(card).toBeVisible();
      await expect(page.getByTestId("min-estimate")).toContainText(loc === "en" ? "12,000" : "12");
      await expect(page.getByTestId("min-estimate")).toContainText("1");
      expect(await rlt.calls("ai_minutes_draft")).toHaveLength(0); // chua bam chay thi chua goi nha cung cap
      await agree(rlt);
      await rlt.btn("min.draft.create", card).click();
      await expect(page.getByTestId("min-draft-label")).toHaveText(rlt.t("min.draft.label"));
      await expect(page.getByTestId("min-summary")).toHaveValue("The team agreed to ship on Friday. <b>not bold</b>");
      await expect(page.getByTestId("min-point")).toHaveCount(2);
      await expect(page.getByTestId("min-action")).toHaveCount(1);
      await expect(page.getByTestId("min-owner")).toHaveValue("Ana");
      // Van ban do mo hinh tra ve hien nhu chu, khong thanh the HTML.
      await expect(card.locator("b", { hasText: "not bold" })).toHaveCount(0);
      await expect(page.getByTestId("min-translated")).toHaveCount(0);
      expect((await rlt.calls("ai_minutes_draft")).at(-1)?.args).toMatchObject({ sessionId: "s-weekly", lang: loc, provider: "gemini" });
    });

    test("tran 200.000 ky tu va cat cac doan dau: co thong bao ro truoc khi chay", async ({ page, rlt }) => {
      // Ke hoach duoc doc khi the mo: mo cua so o cuoc chat, dat ke hoach, roi yeu cau the (su kien ask-ai://target).
      await rlt.openAsk({ locale: loc, aiKeys: { gemini: true, openai: false } }, "s-weekly", false);
      await cfg(page, { plan: { total_chars: 450_000, sent_chars: 200_000, input_cut: true, chunks: 9, calls: 10, dropped_head: true } });
      await page.evaluate(() => (window as any).__rlt.emitEvent("ask-ai://target", { sessionId: "s-weekly", summary: true, seq: 99 }));
      await expect(page.getByTestId("min-card")).toBeVisible();
      await expect(page.getByText(rlt.t("sum.cut.input", { total: loc === "en" ? "450,000" : "450 000", cap: loc === "en" ? "200,000" : "200 000" })).first()).toBeVisible();
      await expect(page.getByTestId("min-estimate")).toBeVisible();
      await expect(page.getByRole("status").filter({ hasText: /9/ }).first()).toBeVisible();
    });

    test("huy giua chung: nut Huy dung lenh, khong hien ban gia, ghi ro da huy, van chay lai duoc", async ({ page, rlt }) => {
      await openDetail(rlt, loc);
      await cfg(page, { hold: true });
      const card = page.getByTestId("min-card");
      await expect(card).toBeVisible();
      await agree(rlt);
      await rlt.btn("min.draft.create", card).click();
      await expect(page.getByRole("status").filter({ hasText: /1/ }).first()).toBeVisible();
      await page.getByRole("button", { name: rlt.t("common.cancel"), exact: true }).click();
      await expect(card.getByRole("status").filter({ hasText: rlt.t("sum.cancelled") })).toBeVisible();
      await expect(page.getByTestId("min-draft-label")).toHaveCount(0);
      await expect(page.getByTestId("min-point")).toHaveCount(0);
      expect((await rlt.calls("ai_cancel")).length).toBeGreaterThan(0);
      await expect(rlt.btn("min.draft.create", card)).toBeEnabled();
    });

    test("loi giua chung: bao ma loi, khong co ban nhap gia, khong ghi gi", async ({ page, rlt }) => {
      await openDetail(rlt, loc);
      await cfg(page, { fail: "provider_unavailable", failAt: 3 });
      const card = page.getByTestId("min-card");
      await expect(card).toBeVisible();
      await agree(rlt);
      await rlt.btn("min.draft.create", card).click();
      await expect(page.getByTestId("min-err")).toBeVisible();
      await expect(page.getByTestId("min-point")).toHaveCount(0);
      await expect(page.getByTestId("min-draft-label")).toHaveCount(0);
      expect(await rlt.calls("minutes_save")).toHaveLength(0);
    });

    test("dich bien ban: nut dich tao ban o ngon ngu con lai co nhan do AI dich, khong dung ban dich cua Soniox", async ({ page, rlt }) => {
      await openDetail(rlt, loc);
      const card = page.getByTestId("min-card");
      await expect(card).toBeVisible();
      await agree(rlt);
      await rlt.btn("min.draft.create", card).click();
      await expect(page.getByTestId("min-draft-label")).toBeVisible();
      await page.getByTestId("min-translate").click();
      await expect(page.getByTestId("min-translated")).toHaveText(rlt.t("min.translate.label"));
      await expect(page.getByTestId("min-summary")).toHaveValue(/^TRANSLATED /);
      const calls = await rlt.calls("ai_minutes_translate");
      expect(calls.at(-1)?.args).toMatchObject({ sessionId: "s-weekly", fromLang: loc });
      // Hai ban cung ton tai: co thanh chuyen ngon ngu.
      await expect(card.getByRole("tab")).toHaveCount(2);
    });

    // Unslop #8: tablist chuyen ngon ngu theo mau WAI-ARIA: mui ten, Home/End, roving tabindex, aria-controls tro toi tabpanel.
    test("thanh tab ngon ngu cua bien ban: mui ten chuyen tab, aria-controls va tabpanel, chi tab dang chon nam trong thu tu Tab", async ({ page, rlt }) => {
      await openDetail(rlt, loc);
      const card = page.getByTestId("min-card");
      await agree(rlt);
      await rlt.btn("min.draft.create", card).click();
      await expect(page.getByTestId("min-draft-label")).toBeVisible();
      await expect(card.getByRole("tab")).toHaveCount(0);
      await page.getByTestId("min-translate").click();
      await expect(card.getByRole("tab")).toHaveCount(2);
      const tabs = card.getByRole("tab");
      const panel = page.getByTestId("min-panel");
      await expect(panel).toHaveAttribute("role", "tabpanel");
      // Sau khi dich, tab ngon ngu dich dang chon.
      const sel = card.getByRole("tab", { selected: true });
      await expect(sel).toHaveCount(1);
      const selId = await sel.getAttribute("id");
      await expect(panel).toHaveAttribute("aria-labelledby", selId!);
      for (const i of [0, 1]) {
        await expect(tabs.nth(i)).toHaveAttribute("aria-controls", "min-panel");
        await expect(tabs.nth(i)).toHaveAttribute("tabindex", (await tabs.nth(i).getAttribute("aria-selected")) === "true" ? "0" : "-1");
      }
      const first = tabs.nth(0), second = tabs.nth(1);
      const secondSelected = (await second.getAttribute("aria-selected")) === "true";
      const [from, to] = secondSelected ? [second, first] : [first, second];
      await from.focus();
      await page.keyboard.press(secondSelected ? "ArrowLeft" : "ArrowRight");
      await expect(to).toHaveAttribute("aria-selected", "true");
      await expect(to).toBeFocused();
      await expect(from).toHaveAttribute("aria-selected", "false");
      await expect(from).toHaveAttribute("tabindex", "-1");
      await expect(panel).toHaveAttribute("aria-labelledby", (await to.getAttribute("id"))!);
      // Vong lai: mui ten tiep theo o tab cuoi quay ve tab dau; Home/End nhay dau/cuoi.
      await page.keyboard.press("Home");
      await expect(first).toBeFocused();
      await expect(first).toHaveAttribute("aria-selected", "true");
      await page.keyboard.press("End");
      await expect(second).toBeFocused();
      await expect(second).toHaveAttribute("aria-selected", "true");
      await page.keyboard.press("ArrowRight");
      await expect(first).toBeFocused();
    });

    test("sua tay doi nguon goc sang 'Da sua', tu luu sau 2 giay va khong goi nha cung cap", async ({ page, rlt }) => {
      await openDetail(rlt, loc, undefined, [{ sessionId: "s-weekly", lang: loc }]);
      const card = page.getByTestId("min-card");
      await expect(page.getByTestId("min-point")).toHaveCount(2);
      await page.getByTestId("min-point").first().locator("textarea").fill("Ship on Monday instead");
      await expect(page.getByTestId("min-point").first().locator(".tag")).toHaveText(rlt.t("min.origin.edited"));
      await expect(card.getByTestId("min-save-state")).toContainText(rlt.t("min.saved"), { timeout: 6_000 });
      const saves = await rlt.calls("minutes_save");
      expect(saves.length).toBeGreaterThan(0);
      expect(saves.at(-1)?.args.doc.points[0].text).toBe("Ship on Monday instead");
      expect(await rlt.calls("ai_minutes_draft")).toHaveLength(0);
    });

    test("Soan lai khi da sua phai hoi xac nhan, giu ban hien tai lam ban truoc va cho khoi phuc", async ({ page, rlt }) => {
      await openDetail(rlt, loc, undefined, [{ sessionId: "s-weekly", lang: loc }]);
      const card = page.getByTestId("min-card");
      await expect(page.getByTestId("min-point")).toHaveCount(2);
      await agree2(rlt);
      await page.getByTestId("min-point").first().locator("textarea").fill("Edited point");
      await rlt.btn("min.draft.regen", card).click();
      await expect(page.getByTestId("min-confirm")).toContainText(rlt.t("min.regen.confirm"));
      expect(await rlt.calls("ai_minutes_draft")).toHaveLength(0);
      await page.getByTestId("min-confirm").getByRole("button", { name: rlt.t("min.draft.regen"), exact: true }).click();
      await expect(page.getByTestId("min-point").first().locator("textarea")).toHaveValue("Ship Friday");
      await rlt.btn("min.restore.prev", card).click();
      await page.getByTestId("min-confirm").getByRole("button", { name: rlt.t("min.restore.prev"), exact: true }).click();
      await expect(page.getByTestId("min-point").first().locator("textarea")).toHaveValue("Edited point");
    });

    test("xuat: xem truoc va luu file ghi ten mac dinh, bao ro duong dan da luu", async ({ page, rlt }) => {
      await openDetail(rlt, loc, undefined, [{ sessionId: "s-weekly", lang: loc }]);
      await expect(page.getByTestId("min-point")).toHaveCount(2);
      await page.getByTestId("min-export-open").click();
      await expect(page.getByTestId("min-export")).toBeVisible();
      await expect(page.getByTestId("min-unreviewed")).toBeVisible(); // ban AI chua duyet: bao truoc khi xuat (AC-125.7)
      await page.getByTestId("min-export").getByRole("button", { name: rlt.t("min.export.preview"), exact: true }).click();
      await expect(page.getByTestId("min-preview")).toContainText("PREVIEW full/docx/" + loc);
      await page.getByTestId("min-export-go").click();
      await expect(page.getByTestId("min-export-done")).toContainText("s-weekly-minutes.docx");
      expect((await rlt.calls("minutes_export")).at(-1)?.args).toMatchObject({ sessionId: "s-weekly", lang: loc });
    });
  });
}

// Dong y da co san trong the (hop thoai dong y chi hien o lan dau); khi mo bang ban co san, khong can bam lai.
async function agree2(rlt: Rlt) {
  const ok = rlt.btn("ask.consent.ok");
  if (await ok.isVisible().catch(() => false)) await ok.click();
  await expect(rlt.btn("min.draft.regen", rlt.page.getByTestId("min-card"))).toBeEnabled();
}

test("dung nha cung cap CLI: phai co dong y (hop thoai dong y co san) truoc khi chay duoc", async ({ page, rlt }) => {
  await rlt.openAsk({ locale: "en", aiKeys: { gemini: false, openai: false } }, "s-weekly", true);
  await expect(page.getByTestId("min-card")).toBeVisible();
  await page.getByLabel(rlt.t("ask.model.pick")).selectOption("claude_cli");
  const dialog = page.getByRole("alertdialog", { name: rlt.t("ai.consent.cli.title") });
  await expect(dialog).toBeVisible();
  await expect(rlt.btn("min.draft.create", page.getByTestId("min-card"))).toBeDisabled();
  await dialog.getByLabel(rlt.t("ai.consent.cli.check")).check();
  await rlt.btn("ask.consent.ok").click();
  await expect(rlt.btn("min.draft.create", page.getByTestId("min-card"))).toBeEnabled();
});
