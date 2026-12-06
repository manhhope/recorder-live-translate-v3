// Them session khac vao Hoi AI (ADR-24, US-68, AC-68.*): bo chon theo ngay/ten/nhieu dong, toi da 3 (S2..S4), dong y rieng theo nha cung cap,
// dai gui, chip trich dan S2 hh:mm:ss, "Used n/m lines", cai dat (ngan sach, ten nguoi noi, thu hoi). Lop Tauri la gia (tauri-mock.ts).
// Tim kiem BM25 va ghep prompt kiem o phia Rust (crates/rlt-ai/tests/ses_ask.rs); o day chi kiem giao dien va tham so gui xuong.
import { test, expect, type Rlt } from "./fixtures.ts";

const withAi = { aiKeys: { gemini: true, openai: true } };
const iso = (daysAgo: number) => new Date(Date.now() - daysAgo * 86_400_000).toISOString();
const row = (id: string, title: string, startedAt: string, lines: number, status = "completed") =>
  ({ sessionId: id, title, startedAt, durationMs: 600_000, status, audioSourceMode: "mixed", targetLang: "pt-PT", lines, attachedImages: 0, syncStatus: "not_connected" });
// Phien dang hoi la `s-main`. Con lai: 4 session co chu, 1 session rong, 1 session cu (ngoai 30 ngay).
const SES = [
  row("s-main", "Main call", iso(0), 5),
  row("s-today", "Standup today", iso(0), 3),
  row("s-d3", "Budget review", iso(3), 4),
  row("s-d20", "Roadmap sync", iso(20), 2),
  row("s-d90", "Old kickoff", iso(90), 6),
  row("s-empty", "Empty draft", iso(1), 0),
];
const seed = { ...withAi, sessions: SES, details: {}, aiDocConsent: { gemini: true, openai: true } };

async function openChat(rlt: Rlt, locale: "en" | "pt-PT", over: Record<string, unknown> = {}) {
  await rlt.openAsk({ locale, ...seed, ...over }, "s-main");
  await expect(rlt.page.getByTestId("ask-popup")).toBeVisible();
  const ok = rlt.btn("ask.consent.ok");
  if (await ok.isVisible().catch(() => false)) await ok.click();
  await expect(rlt.btn("ask.chip.summary")).toBeEnabled();
}
async function openPicker(rlt: Rlt) {
  await rlt.page.getByRole("button", { name: rlt.t("ask.doc.attach") }).click();
  await rlt.page.getByTestId("ses-menu").click();
  await expect(rlt.page.getByTestId("ses-picker")).toBeVisible();
  await expect(rlt.page.getByTestId("ses-row").first()).toBeVisible();
}
const pick = (rlt: Rlt, id: string) => rlt.page.locator(`[data-testid="ses-row"][data-session="${id}"] input`);
const asks = (rlt: Rlt) => rlt.page.evaluate(() => (window as any).__rlt.aiAsks ?? []);
const send = (rlt: Rlt) => rlt.page.getByRole("button", { name: rlt.t("common.send"), exact: true });
async function ask(rlt: Rlt, text: string) {
  await rlt.page.locator("textarea.ta").fill(text);
  await send(rlt).click();
}

for (const locale of ["en", "pt-PT"] as const) {
  test.describe(`Session phu trong Hoi AI (${locale})`, () => {
    test("AC-68.1/3 menu mo bo chon; phien dang hoi va phien rong khong chon duoc; tim theo ten", async ({ rlt, page }) => {
      await openChat(rlt, locale);
      await openPicker(rlt);
      await expect(page.getByTestId("ses-row")).toHaveCount(6); // gom ca phien dang hoi, hien mo va khong chon duoc
      await expect(pick(rlt, "s-main")).toBeDisabled();
      await expect(page.locator('[data-testid="ses-row"][data-session="s-main"]')).toContainText(rlt.t("ask.ses.current"));
      await expect(pick(rlt, "s-empty")).toBeDisabled();
      await expect(pick(rlt, "s-today")).toBeEnabled();
      const list = (await rlt.calls("ai_ses_list")).at(-1)!;
      expect(list.args.excludeSessionId ?? null).toBeNull();
      await page.getByTestId("ses-search").fill("budget");
      await expect(page.getByTestId("ses-row")).toHaveCount(1);
      await expect(page.getByTestId("ses-found")).toContainText("1");
      await page.getByTestId("ses-search").fill("zzz");
      await expect(page.getByTestId("ses-none")).toHaveText(rlt.t("ask.ses.none"));
    });

    test("AC-68.29 loc nhanh theo ngay: Hom nay, 7 ngay, 30 ngay, Tat ca", async ({ rlt, page }) => {
      await openChat(rlt, locale);
      await openPicker(rlt);
      await page.getByTestId("ses-q-today").click();
      await expect(page.getByTestId("ses-row")).toHaveCount(2); // phien dang hoi + Standup today
      await page.getByTestId("ses-q-d7").click();
      await expect(page.getByTestId("ses-row")).toHaveCount(4); // main, today, d3, empty
      await page.getByTestId("ses-q-d30").click();
      await expect(page.getByTestId("ses-row")).toHaveCount(5);
      await page.getByTestId("ses-q-all").click();
      await expect(page.getByTestId("ses-row")).toHaveCount(6);
      await expect(page.getByTestId("ses-from")).toHaveValue("");
      const last = (await rlt.calls("ai_ses_list")).at(-1)!;
      expect([last.args.from, last.args.to]).toEqual([null, null]);
    });

    test("AC-68.30 ngay sai: loi tren o, giu danh sach; sai thu tu: loi rieng; ngay dung loc lai", async ({ rlt, page }) => {
      await openChat(rlt, locale);
      await openPicker(rlt);
      const before = (await rlt.calls("ai_ses_list")).length;
      await page.getByTestId("ses-from").fill("99/99/2026");
      await expect(page.getByRole("alert").filter({ hasText: rlt.t("ask.ses.date.err_invalid") })).toBeVisible();
      await expect(page.getByTestId("ses-row")).toHaveCount(6);
      await expect(page.getByTestId("ses-confirm")).toBeDisabled();
      await page.waitForTimeout(300);
      expect((await rlt.calls("ai_ses_list")).length).toBe(before); // khong goi loi voi ngay sai
      await page.getByTestId("ses-from").fill(locale === "en" ? "12/31/2026" : "31/12/2026");
      await page.getByTestId("ses-to").fill(locale === "en" ? "01/01/2026" : "01/01/2026");
      await expect(page.getByRole("alert").filter({ hasText: rlt.t("ask.ses.date.err_order") })).toBeVisible();
      await page.getByTestId("ses-clear-dates").click();
      await expect(page.getByRole("alert")).toHaveCount(0);
      await expect(page.getByTestId("ses-row")).toHaveCount(6);
    });

    test("AC-68.33 chon het trong ket qua: toi da 3, bao so bi bo; dem 3/3; dong thu 4 bi khoa", async ({ rlt, page }) => {
      await openChat(rlt, locale);
      await openPicker(rlt);
      await page.getByTestId("ses-all").click();
      await expect(page.getByTestId("ses-count")).toHaveText(rlt.t("ask.ses.sel.count", { n: 3, max: 3 }));
      await expect(page.getByTestId("ses-capped")).toContainText(rlt.t("ask.ses.sel.capped", { n: 3, max: 3, m: 1 }));
      await expect(page.getByTestId("ses-all")).toBeDisabled();
      await expect(pick(rlt, "s-d90")).toBeDisabled();
      await expect(pick(rlt, "s-today")).toBeChecked();
      await page.getByTestId("ses-clear").click();
      await expect(page.getByTestId("ses-count")).toHaveText(rlt.t("ask.ses.sel.count", { n: 0, max: 3 }));
    });

    test("AC-68.4/5/6 chua dong y: hop dong y liet ke ten; Huy khong gan gi; Dong y gan khay, dai gui, nhan S2/S3", async ({ rlt, page }) => {
      await openChat(rlt, locale);
      await openPicker(rlt);
      await pick(rlt, "s-today").check();
      await pick(rlt, "s-d3").check();
      await page.getByTestId("ses-confirm").click();
      const sheet = page.getByTestId("ses-consent");
      await expect(sheet).toBeVisible();
      await expect(sheet).toContainText(rlt.t("ai.consent.ses.title", { provider: "Google Gemini" }));
      await expect(page.getByTestId("ses-consent-names")).toContainText("Standup today");
      await expect(page.getByTestId("ses-consent-names")).toContainText("Budget review");
      await expect(send(rlt)).toBeDisabled();
      await page.keyboard.press("Escape"); // Esc = Huy: khong gan gi, khong goi gi
      await expect(sheet).toHaveCount(0);
      await expect(page.getByTestId("ses-line")).toHaveCount(0);
      expect((await rlt.calls("ai_ses_accept_consent")).length).toBe(0);
      await openPicker(rlt);
      await pick(rlt, "s-today").check();
      await pick(rlt, "s-d3").check();
      await page.getByTestId("ses-confirm").click();
      await rlt.btn("ask.consent.ok", page.getByTestId("ses-consent")).click();
      expect((await rlt.calls("ai_ses_accept_consent")).at(-1)!.args.provider).toBe("gemini");
      await expect(page.getByTestId("ses-line")).toBeVisible();
      await expect(page.getByTestId("ses-more")).toHaveText("+1");
      await expect(page.getByTestId("ses-strip")).toHaveText(rlt.t("ask.ses.strip", { provider: "Google Gemini", list: "S2 Standup today, S3 Budget review" }));
      await page.getByTestId("ses-line").click();
      await expect(page.getByTestId("ses-row-tray")).toHaveCount(2);
    });

    test("AC-68.7/12/16/20 hoi: gui attach_session_ids; tra loi co chip S2/S3 (nhan la khong thanh chip), Used n/m lines, xem truoc", async ({ rlt, page }) => {
      await openChat(rlt, locale, { aiSesConsent: { gemini: true } });
      await openPicker(rlt);
      await pick(rlt, "s-today").check();
      await pick(rlt, "s-d3").check();
      await page.getByTestId("ses-confirm").click();
      await expect(page.getByTestId("ses-consent")).toHaveCount(0); // da dong y tu truoc
      await expect(page.getByTestId("ses-line")).toBeVisible();
      await ask(rlt, "What was decided?");
      await expect(page.getByTestId("ses-cite")).toHaveCount(2);
      await expect(page.getByTestId("ses-cite").first()).toHaveText("S2 00:01:05");
      await expect(page.locator(".bub").last()).toContainText("[S4 00:00:01]"); // nhan khong co that: chu thuong
      const a = (await asks(rlt)).at(-1);
      expect(a.attach_session_ids).toEqual(["s-today", "s-d3"]);
      const used = page.getByTestId("ses-used");
      await expect(used).toContainText(rlt.t("ask.ses.used.other", { n: 2 }));
      await expect(used).toContainText(rlt.t("ask.ses.lines", { used: 1, total: 3, name: "Standup today" }));
      await expect(used).toContainText(rlt.t("ask.ses.trunc"));
      await page.getByTestId("ses-cite").first().click();
      await expect(page.getByTestId("ses-preview")).toBeVisible();
      await expect(page.getByTestId("ses-preview-text")).toContainText("PREVIEW LINE ONE of Standup today");
      await page.keyboard.press("Escape");
      await expect(page.getByTestId("ses-preview")).toHaveCount(0);
    });

    test("AC-68.8 gan them: nut Update khi chi bo tick; go mot session thi khay cap nhat, nhan doi lai", async ({ rlt, page }) => {
      await openChat(rlt, locale, { aiSesConsent: { gemini: true } });
      await openPicker(rlt);
      await pick(rlt, "s-today").check();
      await pick(rlt, "s-d3").check();
      await page.getByTestId("ses-confirm").click();
      await ask(rlt, "First question");
      await expect(page.getByTestId("ses-cite")).toHaveCount(2);
      await openPicker(rlt);
      await expect(pick(rlt, "s-today")).toBeChecked();
      await pick(rlt, "s-today").uncheck();
      await expect(page.getByTestId("ses-confirm")).toHaveText(rlt.t("ask.ses.update"));
      await page.getByTestId("ses-confirm").click();
      await expect(page.getByTestId("ses-strip")).toHaveText(rlt.t("ask.ses.strip", { provider: "Google Gemini", list: "S2 Budget review" }));
      const ap = (await rlt.calls("ai_ses_apply")).at(-1)!;
      expect(ap.args).toEqual({ conversationId: 1, add: [], remove: ["s-today"] });
    });

    test("AC-68.14 endpoint tuong thich o may nay (loopback) khong can dong y: khong co hop dong y, dai noi xu ly tren may", async ({ rlt, page }) => {
      await openChat(rlt, locale, { aiKeys: { gemini: true, openai: false, compat: true } });
      await page.getByLabel(rlt.t("ask.model.pick")).selectOption("compat");
      await openPicker(rlt);
      await pick(rlt, "s-today").check();
      await page.getByTestId("ses-confirm").click();
      await expect(page.getByTestId("ses-line")).toBeVisible();
      await expect(page.getByTestId("ses-consent")).toHaveCount(0);
      await expect(page.getByTestId("ses-strip")).toHaveText(rlt.t("ask.ses.strip.local"));
      expect((await rlt.calls("ai_ses_accept_consent")).length).toBe(0);
    });

    test("AC-68.22 session bi xoa sau khi hoi: tin cu giu ten, chip thanh chu dang (khong bam duoc)", async ({ rlt, page }) => {
      await openChat(rlt, locale, { aiSesConsent: { gemini: true } });
      await openPicker(rlt);
      await pick(rlt, "s-today").check();
      await page.getByTestId("ses-confirm").click();
      await ask(rlt, "Question one");
      await expect(page.getByTestId("ses-cite")).toHaveCount(1);
      await page.evaluate(() => { (window as any).__rlt.sesGone = ["s-today"]; });
      await page.getByRole("button", { name: rlt.t("ask.chat.new") }).click();
      await page.getByRole("button", { name: new RegExp("^" + rlt.t("ask.list.title")) }).click();
      await page.locator("#ask-hist .it").first().click();
      await expect(page.getByTestId("ses-cite-dead")).toHaveCount(1);
      await expect(page.getByTestId("ses-cite")).toHaveCount(0);
      await expect(page.getByTestId("ses-used")).toContainText(rlt.t("ask.ses.deleted", { name: "Standup today" }));
    });

    test("AC-68.24/25 cai dat: ngan sach rieng, cong tac ten nguoi noi can xac nhan, thu hoi dong y", async ({ rlt, page }) => {
      await rlt.open({ locale, ...seed, aiSesConsent: { gemini: true } });
      await rlt.nav("nav.settings").click();
      await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t("set.tab.translate") }).click();
      await rlt.aiAdv();
      const budget = page.getByTestId("ses-budget");
      await expect(budget).toHaveValue("40000");
      await budget.fill("50000");
      const names = page.getByTestId("ses-names");
      await expect(names).not.toBeChecked();
      await names.click();
      await expect(page.getByTestId("ses-names-confirm")).toContainText(rlt.t("settings.ses.names.warn"));
      await page.getByTestId("ses-names-ok").click();
      await expect(page.getByTestId("ses-names-warn")).toBeVisible();
      await page.getByRole("button", { name: rlt.t("ai.settings.save"), exact: true }).click();
      await expect.poll(async () => (await rlt.calls("ai_save_settings")).at(-1)?.args.input.ses_context_max_chars).toBe(50000);
      expect((await rlt.calls("ai_save_settings")).at(-1)!.args.input.send_speaker_names).toBe(true);
      await page.getByTestId("ses-revoke-gemini").click();
      expect((await rlt.calls("ai_ses_revoke_consent")).at(-1)!.args.provider).toBe("gemini");
      await expect(page.getByTestId("ses-revoke-gemini")).toHaveCount(0);
    });

    test("loi tu lop loi: ses_missing hien thong bao dung ngon ngu, khay duoc nap lai", async ({ rlt, page }) => {
      await openChat(rlt, locale, { aiSesConsent: { gemini: true } });
      await openPicker(rlt);
      await pick(rlt, "s-today").check();
      await page.getByTestId("ses-confirm").click();
      await expect(page.getByTestId("ses-line")).toBeVisible();
      await page.evaluate(() => { (window as any).__rlt.sesGone = ["s-today"]; });
      await ask(rlt, "Will fail");
      await expect(page.getByText(rlt.t("ai.err.ses_missing"))).toBeVisible();
    });
  });
}
