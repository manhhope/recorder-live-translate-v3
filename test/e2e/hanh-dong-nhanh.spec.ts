// Hanh dong nhanh tu cau hinh (US-160..US-165): them, doi ten, sua prompt, xoa, sap xep, dat lai, bien ngon ngu, xem truoc,
// va hang chip o popup Hoi AI (menu "Them", 0 chip). Lop Tauri la gia (tauri-mock.ts), nen KHONG goi mo hinh that.
import { test, expect, type Rlt } from "./fixtures.ts";
import type { Page } from "@playwright/test";

const rows = (page: Page) => page.getByTestId("chip-row");
const names = (page: Page) => page.getByTestId("chip-name");
const form = (page: Page) => page.getByTestId("chip-form");

async function openSettings(rlt: Rlt, page: Page, locale: "en" | "pt-PT", seed: Record<string, unknown> = {}) {
  await rlt.open({ locale, ...seed });
  await rlt.nav("nav.settings").click();
  await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t("set.tab.translate") }).click();
  await rlt.aiAdv();
  await expect(page.getByTestId("chips-editor")).toBeVisible();
  await expect(rows(page).first()).toBeVisible();
}
async function addCustom(rlt: Rlt, page: Page, name: string, prompt: string) {
  await rlt.btn("set.ai.chips.add").click();
  await form(page).getByLabel(rlt.t("set.ai.chip.name")).fill(name);
  await form(page).getByLabel(rlt.t("set.ai.chip.prompt")).fill(prompt);
  await page.getByTestId("chip-save").click();
}

for (const locale of ["en", "pt-PT"] as const) {
  test.describe(`Hanh dong nhanh: cai dat (${locale})`, () => {
    test("mac dinh co 3 chip dung ten theo ngon ngu giao dien, dem 3 / 8, khong co 'What now'", async ({ page, rlt }) => {
      await openSettings(rlt, page, locale);
      await expect(names(page)).toHaveText([rlt.t("ask.chip.summary"), rlt.t("ask.chip.explain"), rlt.t("ask.chip.todo")]);
      await expect(page.getByTestId("chip-count")).toHaveText(rlt.t("set.ai.chips.count", { n: 3, max: 8 }));
      await expect(page.getByTestId("chip-add-template")).toBeEnabled();
    });

    test("them chip tu tao: luu NGAY, hien o cuoi danh sach; ten trung (khong phan biet hoa thuong) bi chan", async ({ page, rlt }) => {
      await openSettings(rlt, page, locale);
      await addCustom(rlt, page, "Risks", "List the risks. Reply in %reply_lang%.");
      await expect(names(page)).toHaveCount(4);
      await expect(names(page).last()).toHaveText("Risks");
      await expect(page.getByTestId("chip-status")).toHaveText(rlt.t("set.ai.chip.saved"));
      const saves = await rlt.calls("ai_chip_save");
      expect(saves.at(-1)!.args.input).toMatchObject({ id: null, name: "Risks", window_minutes: 0 });
      await rlt.btn("set.ai.chips.add").click();
      await form(page).getByLabel(rlt.t("set.ai.chip.name")).fill("  rISKS ");
      await form(page).getByLabel(rlt.t("set.ai.chip.prompt")).fill("x");
      await expect(page.getByTestId("chip-issues")).toContainText(rlt.t("set.ai.chip.err.name_dup"));
      await expect(page.getByTestId("chip-save")).toBeDisabled();
    });

    test("gioi han: ten 24/25 ky tu, prompt 1000/1001, khung 0..120; bien la goi y bien gan nhat; %% la dau phan tram", async ({ page, rlt }) => {
      await openSettings(rlt, page, locale);
      await rlt.btn("set.ai.chips.add").click();
      const f = form(page);
      await f.getByLabel(rlt.t("set.ai.chip.name")).fill("a".repeat(24));
      await f.getByLabel(rlt.t("set.ai.chip.prompt")).fill("x".repeat(1000));
      await expect(page.getByTestId("chip-issues")).toHaveCount(0);
      await expect(page.getByTestId("chip-save")).toBeEnabled();
      await f.getByLabel(rlt.t("set.ai.chip.name")).fill("a".repeat(25));
      await expect(page.getByTestId("chip-issues")).toContainText(rlt.t("set.ai.chip.err.name_long"));
      await f.getByLabel(rlt.t("set.ai.chip.name")).fill("ok");
      await f.getByLabel(rlt.t("set.ai.chip.prompt")).fill("x".repeat(1001));
      await expect(page.getByTestId("chip-issues")).toContainText(rlt.t("set.ai.chip.err.prompt_long"));
      await f.getByLabel(rlt.t("set.ai.chip.prompt")).fill("Reply in %reply_lng%.");
      await expect(page.getByTestId("chip-issues")).toContainText("%reply_lng%");
      await expect(page.getByTestId("chip-save")).toBeDisabled();
      await f.getByLabel(rlt.t("set.ai.chip.prompt")).fill("Keep 50%% of it. Reply in %reply_lang%.");
      await expect(page.getByTestId("chip-issues")).toHaveCount(0);
      await f.getByLabel(rlt.t("set.ai.chip.window")).fill("121");
      await expect(page.getByTestId("chip-issues")).toContainText(rlt.t("set.ai.chip.err.window_range"));
      await f.getByLabel(rlt.t("set.ai.chip.window")).fill("120");
      await expect(page.getByTestId("chip-issues")).toHaveCount(0);
    });

    test("xem truoc: mau / phien gan nhat, doi theo prompt, chip bien duoc danh dau", async ({ page, rlt }) => {
      await openSettings(rlt, page, locale);
      await rlt.btn("set.ai.chips.add").click();
      await form(page).getByLabel(rlt.t("set.ai.chip.prompt")).fill("Hi %my_name%, talk to %session_lang_pair%.");
      const pv = page.getByTestId("chip-preview");
      await expect(pv).toContainText("Hi Ana, talk to English to Portuguese (Portugal).");
      await expect(page.getByTestId("chip-pv-len")).toBeVisible();
      await form(page).getByLabel(rlt.t("set.ai.chip.pv_latest")).check();
      expect((await rlt.calls("ai_chip_preview")).at(-1)!.args.useLatest).toBe(true);
    });

    test("chen bien tu danh sach vao dung con tro", async ({ page, rlt }) => {
      await openSettings(rlt, page, locale);
      await rlt.btn("set.ai.chips.add").click();
      const ta = form(page).getByLabel(rlt.t("set.ai.chip.prompt"));
      await ta.fill("AB");
      await ta.evaluate(e => (e as HTMLTextAreaElement).setSelectionRange(1, 1));
      await page.getByTestId("chip-var").selectOption("reply_lang");
      await expect(ta).toHaveValue("A%reply_lang%B");
    });

    test("sua chip mac dinh: doi ten va prompt; 'Dat lai' chi hien khi da khac mac dinh va tra ve mac dinh", async ({ page, rlt }) => {
      await openSettings(rlt, page, locale);
      await page.getByRole("button", { name: rlt.t("set.ai.chip.edit", { name: rlt.t("ask.chip.summary") }) }).click();
      await expect(page.getByTestId("chip-reset")).toHaveCount(0);
      await form(page).getByLabel(rlt.t("set.ai.chip.name")).fill("Short");
      await form(page).getByLabel(rlt.t("set.ai.chip.prompt")).fill("One line please. Reply in %reply_lang%.");
      await page.getByTestId("chip-save").click();
      await expect(names(page).first()).toHaveText("Short");
      await page.getByRole("button", { name: rlt.t("set.ai.chip.edit", { name: "Short" }) }).click();
      await page.getByTestId("chip-reset").click();
      await expect(names(page).first()).toHaveText(rlt.t("ask.chip.summary"));
      await expect(form(page).getByLabel(rlt.t("set.ai.chip.prompt"))).toHaveValue(/^Summarise this transcript in 5 bullet points/);
    });

    test("sap xep: len/xuong doi vi tri, hang dau khong len duoc, hang cuoi khong xuong duoc, tieu diem o lai nut", async ({ page, rlt }) => {
      await openSettings(rlt, page, locale);
      const up = (n: string) => page.getByRole("button", { name: rlt.t("set.ai.chip.up", { name: n }) });
      const down = (n: string) => page.getByRole("button", { name: rlt.t("set.ai.chip.down", { name: n }) });
      await expect(up(rlt.t("ask.chip.summary"))).toBeDisabled();
      await expect(down(rlt.t("ask.chip.todo"))).toBeDisabled();
      await down(rlt.t("ask.chip.summary")).click();
      await expect(names(page)).toHaveText([rlt.t("ask.chip.explain"), rlt.t("ask.chip.summary"), rlt.t("ask.chip.todo")]);
      await expect(down(rlt.t("ask.chip.summary"))).toBeFocused();
      await up(rlt.t("ask.chip.todo")).click();
      await expect(names(page)).toHaveText([rlt.t("ask.chip.explain"), rlt.t("ask.chip.todo"), rlt.t("ask.chip.summary")]);
    });

    test("xoa: hoi xac nhan (alertdialog), Huy khong xoa, Xoa moi xoa; xoa het thi hien trang thai trong va khoi phuc 3 chip", async ({ page, rlt }) => {
      await openSettings(rlt, page, locale);
      const del = (n: string) => page.getByRole("button", { name: rlt.t("set.ai.chip.delete", { name: n }) });
      await del(rlt.t("ask.chip.summary")).click();
      const dlg = page.getByRole("alertdialog");
      await expect(dlg).toBeVisible();
      await rlt.btn("common.cancel", dlg).click();
      await expect(names(page)).toHaveCount(3);
      for (const k of ["ask.chip.summary", "ask.chip.explain", "ask.chip.todo"]) {
        await del(rlt.t(k)).click();
        await page.getByTestId("chip-delete-ok").click();
      }
      await expect(page.getByTestId("chip-empty")).toBeVisible();
      await expect(page.getByTestId("chip-count")).toHaveText(rlt.t("set.ai.chips.count", { n: 0, max: 8 }));
      await page.getByTestId("chip-restore").click();
      await expect(names(page)).toHaveText([rlt.t("ask.chip.summary"), rlt.t("ask.chip.explain"), rlt.t("ask.chip.todo")]);
    });

    test("mau 'What now': them tu menu (khong co san), cua so 10 phut, chi them mot lan; chip thu 9 bi chan", async ({ page, rlt }) => {
      await openSettings(rlt, page, locale);
      await page.getByTestId("chip-add-template").click();
      await expect(names(page).last()).toHaveText(rlt.t("ask.chip.what_now"));
      await expect(rows(page).last()).toContainText(rlt.t("set.ai.chip.window_tag", { n: 10 }));
      await expect(page.getByTestId("chip-add-template")).toBeDisabled();
      for (const n of ["C1", "C2", "C3", "C4"]) await addCustom(rlt, page, n, "x");
      await expect(page.getByTestId("chip-count")).toHaveText(rlt.t("set.ai.chips.count", { n: 8, max: 8 }));
      await expect(page.getByTestId("chip-add")).toBeDisabled();
      await expect(page.getByTestId("chip-full")).toBeVisible();
    });

    test("ten toi va ngon ngu AI tra loi: luu qua ai_save_settings, chon co dinh hien o nhap ngon ngu", async ({ page, rlt }) => {
      await openSettings(rlt, page, locale);
      await expect(page.getByTestId("reply-fixed")).toHaveCount(0);
      await page.getByTestId("my-name").fill("  Ana   Silva ");
      await page.getByLabel(rlt.t("set.ai.chip.reply.fixed")).check();
      await page.getByTestId("reply-fixed").fill("Vietnamese");
      await page.getByRole("button", { name: rlt.t("ai.settings.save"), exact: true }).click();
      const input = (await rlt.calls("ai_save_settings")).at(-1)!.args.input;
      expect(input).toMatchObject({ my_name: "Ana   Silva", reply_lang_mode: "fixed", reply_lang_fixed: "Vietnamese" });
      expect(input).not.toHaveProperty("chip_prompts");
    });
  });
}

test.describe("Hanh dong nhanh: popup Hoi AI", () => {
  const popup = (rlt: Rlt) => rlt.page.getByTestId("ask-popup");
  async function openGemini(rlt: Rlt, seed: Record<string, unknown> = {}) {
    await rlt.openAsk({ locale: "en", aiKeys: { gemini: true, openai: false }, ...seed });
    await expect(popup(rlt)).toBeVisible();
    await rlt.btn("ask.consent.ok").click();
  }

  test("hang chip theo dung thu tu da cau hinh; chip tu tao gui chip_id va bong bong hien ten chip", async ({ page, rlt }) => {
    await openGemini(rlt, { aiChips: [{ origin: null, name: "Risks", prompt: "List the risks.", window_minutes: 0 }, { origin: "summary", name: null, prompt: null, window_minutes: 0 }] });
    const chips = page.getByTestId("ask-chip");
    await expect(chips).toHaveText(["Risks", "Summarise"]);
    await expect(chips.first()).toBeEnabled();
    await chips.first().click();
    const user = popup(rlt).locator(".msg.user").last();
    await expect(user).toContainText("Risks");
    await expect(user).not.toContainText("List the risks.");
    const asks = await page.evaluate(() => (window as any).__rlt.aiAsks);
    expect(asks.at(-1)).toMatchObject({ chip: "custom", chip_id: 1, chip_text: "List the risks." });
  });

  test("0 chip: hang chip khong co nut nao, o nhap van dung duoc", async ({ page, rlt }) => {
    await openGemini(rlt, { aiChips: [] });
    await expect(page.getByTestId("ask-chip")).toHaveCount(0);
    await expect(page.getByTestId("ask-chip-more")).toHaveCount(0);
    await expect(popup(rlt).getByRole("textbox", { name: rlt.t("ask.input") })).toBeEnabled();
  });

  test("8 chip tren popup hep: mot hang, phan thua vao menu 'Them' (role=menu, phim mui ten, Esc), bam muc gui dung chip", async ({ page, rlt }) => {
    await page.setViewportSize({ width: 420, height: 640 });
    const many = Array.from({ length: 8 }, (_v, i) => ({ origin: null, name: `Action number ${i + 1}`, prompt: `Do ${i + 1}.`, window_minutes: 0 }));
    await openGemini(rlt, { aiChips: many });
    const more = page.getByTestId("ask-chip-more");
    await expect(more).toBeVisible();
    const shown = await page.getByTestId("ask-chip").count();
    expect(shown).toBeGreaterThan(0);
    expect(shown).toBeLessThan(8);
    // Mot hang: moi nut o cung toa do y.
    const ys = await page.getByTestId("ask-chip").evaluateAll(els => els.map(e => Math.round(e.getBoundingClientRect().top)));
    expect(new Set(ys).size).toBe(1);
    await more.click();
    const menu = page.getByRole("menu", { name: rlt.t("ask.chip.more") });
    await expect(menu).toBeVisible();
    await expect(menu.getByRole("menuitem")).toHaveCount(8 - shown);
    await expect(menu.getByRole("menuitem").first()).toBeFocused();
    await page.keyboard.press("ArrowDown");
    await expect(menu.getByRole("menuitem").nth(1)).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(menu).toHaveCount(0);
    await more.click();
    await menu.getByRole("menuitem").last().click();
    const asks = await page.evaluate(() => (window as any).__rlt.aiAsks);
    expect(asks.at(-1)).toMatchObject({ chip: "custom", chip_id: 8, chip_text: "Do 8." });
  });

  test("khoa nhu cu: chip bi khoa khi dang hoi hoac co anh dinh kem (cung quy tac voi hang chip cu)", async ({ page, rlt }) => {
    await openGemini(rlt);
    await expect(page.getByTestId("ask-chip")).toHaveCount(3);
    await page.getByTestId("ask-chip").first().click();
    await expect(popup(rlt).locator(".msg.assistant").last()).toContainText("Reply to:");
    await expect(page.getByTestId("ask-chip").first()).toBeEnabled();
  });

  test("AC-162.3: khung thoi gian trong thi chip bi chan voi thong bao, 0 yeu cau gui di; chip khung 0 van gui", async ({ page, rlt }) => {
    await openGemini(rlt, { aiEmptyTranscript: true, aiChips: [
      { origin: null, name: "Now", prompt: "Recent.", window_minutes: 10 },
      { origin: null, name: "All", prompt: "Everything.", window_minutes: 0 },
    ] });
    await page.getByTestId("ask-chip").first().click();
    await expect(popup(rlt)).toContainText(rlt.t("ai.err.chip_no_content"));
    expect(await page.evaluate(() => (window as any).__rlt.aiAsks?.length ?? 0)).toBe(0);
    await page.getByTestId("ask-chip").last().click();
    await expect.poll(() => page.evaluate(() => (window as any).__rlt.aiAsks?.length ?? 0)).toBe(1);
  });
});
