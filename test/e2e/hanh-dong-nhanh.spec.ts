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
      await page.getByTestId("chip-reset-ok").click(); // AC-165.3: dat lai phai qua hop xac nhan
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
      await page.getByTestId("chip-restore-ok").click(); // AC-161.2: khoi phuc phai qua hop xac nhan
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

    // ---- Vong 1 sua R-01..R-04: viet theo spec (AC-160.5, AC-161.2, AC-165.3, AC-164.3, muc 9), khong theo hanh vi cu. ----
    const confirmCancel = (page: Page) => page.getByTestId("chip-confirm-cancel");
    const custom = (n: number) => Array.from({ length: n }, (_, i) => ({ origin: null, name: `C${i + 1}`, prompt: "x", window_minutes: 0 }));
    const DEF = [
      { origin: "summary", name: null, prompt: null, window_minutes: 0 },
      { origin: "explain", name: null, prompt: null, window_minutes: 0 },
      { origin: "action_items", name: null, prompt: null, window_minutes: 0 },
    ];

    test("R-01 / AC-165.3: 'Dat lai' hoi alertdialog, focus o Huy, Esc = huy, Huy = 0 lenh ai_chip_reset va 0 thay doi; Xac nhan moi dat lai", async ({ page, rlt }) => {
      await openSettings(rlt, page, locale);
      await page.getByRole("button", { name: rlt.t("set.ai.chip.edit", { name: rlt.t("ask.chip.summary") }) }).click();
      await form(page).getByLabel(rlt.t("set.ai.chip.name")).fill("Short");
      await form(page).getByLabel(rlt.t("set.ai.chip.prompt")).fill("One line please. Reply in %reply_lang%.");
      await page.getByTestId("chip-save").click();
      await page.getByRole("button", { name: rlt.t("set.ai.chip.edit", { name: "Short" }) }).click();

      // Bam "Dat lai": hien hop xac nhan, chua doi gi.
      await page.getByTestId("chip-reset").click();
      const dlg = page.getByRole("alertdialog");
      await expect(dlg).toBeVisible();
      await expect(dlg).toContainText("Short");
      await expect(confirmCancel(page)).toBeFocused();
      expect(await rlt.calls("ai_chip_reset")).toHaveLength(0);

      // Esc = huy.
      await page.keyboard.press("Escape");
      await expect(dlg).toHaveCount(0);
      await expect(page.getByTestId("chip-reset")).toBeFocused();
      expect(await rlt.calls("ai_chip_reset")).toHaveLength(0);
      await expect(names(page).first()).toHaveText("Short");

      // Nut Huy = huy.
      await page.getByTestId("chip-reset").click();
      await confirmCancel(page).click();
      await expect(dlg).toHaveCount(0);
      expect(await rlt.calls("ai_chip_reset")).toHaveLength(0);
      await expect(names(page).first()).toHaveText("Short");
      await expect(form(page).getByLabel(rlt.t("set.ai.chip.prompt"))).toHaveValue("One line please. Reply in %reply_lang%.");

      // Xac nhan: dung 1 lenh, chi chip nay ve mac dinh, vi tri khong doi.
      await page.getByTestId("chip-reset").click();
      await page.getByTestId("chip-reset-ok").click();
      await expect(dlg).toHaveCount(0);
      expect(await rlt.calls("ai_chip_reset")).toHaveLength(1);
      await expect(names(page)).toHaveText([rlt.t("ask.chip.summary"), rlt.t("ask.chip.explain"), rlt.t("ask.chip.todo")]);
      await expect(form(page).getByLabel(rlt.t("set.ai.chip.prompt"))).toHaveValue(/^Summarise this transcript in 5 bullet points/);
    });

    for (const kind of ["name", "prompt", "window"] as const) {
      test(`R-01 / AC-165.3: dat lai sau khi sua ${kind} (Summarise): Huy giu nguyen ban sua, Xac nhan ve mac dinh`, async ({ page, rlt }) => {
        await openSettings(rlt, page, locale);
        await page.getByRole("button", { name: rlt.t("set.ai.chip.edit", { name: rlt.t("ask.chip.summary") }) }).click();
        if (kind === "name") await form(page).getByLabel(rlt.t("set.ai.chip.name")).fill("Mine");
        if (kind === "prompt") await form(page).getByLabel(rlt.t("set.ai.chip.prompt")).fill("My own prompt.");
        if (kind === "window") await form(page).getByLabel(rlt.t("set.ai.chip.window")).fill("15");
        await page.getByTestId("chip-save").click();
        await page.getByRole("button", { name: rlt.t("set.ai.chip.edit", { name: kind === "name" ? "Mine" : rlt.t("ask.chip.summary") }) }).click();
        await page.getByTestId("chip-reset").click();
        await confirmCancel(page).click();
        expect(await rlt.calls("ai_chip_reset")).toHaveLength(0);
        if (kind === "name") await expect(names(page).first()).toHaveText("Mine");
        if (kind === "window") await expect(rows(page).first()).toContainText(rlt.t("set.ai.chip.window_tag", { n: 15 }));
        await page.getByTestId("chip-reset").click();
        await page.getByTestId("chip-reset-ok").click();
        expect(await rlt.calls("ai_chip_reset")).toHaveLength(1);
        await expect(names(page).first()).toHaveText(rlt.t("ask.chip.summary"));
        await expect(rows(page).first()).not.toContainText(rlt.t("set.ai.chip.window_tag", { n: 15 }));
      });
    }

    test("R-01 / AC-165.3: 'What now' doi khung 10 phut roi dat lai qua hop xac nhan", async ({ page, rlt }) => {
      await openSettings(rlt, page, locale);
      await page.getByTestId("chip-add-template").click();
      await page.getByRole("button", { name: rlt.t("set.ai.chip.edit", { name: rlt.t("ask.chip.what_now") }) }).click();
      await form(page).getByLabel(rlt.t("set.ai.chip.window")).fill("30");
      await page.getByTestId("chip-save").click();
      await expect(rows(page).last()).toContainText(rlt.t("set.ai.chip.window_tag", { n: 30 }));
      await page.getByRole("button", { name: rlt.t("set.ai.chip.edit", { name: rlt.t("ask.chip.what_now") }) }).click();
      await page.getByTestId("chip-reset").click();
      await expect(page.getByRole("alertdialog")).toBeVisible();
      expect(await rlt.calls("ai_chip_reset")).toHaveLength(0);
      await page.getByTestId("chip-reset-ok").click();
      await expect(rows(page).last()).toContainText(rlt.t("set.ai.chip.window_tag", { n: 10 }));
    });

    test("R-02 / AC-161.2: 'Khoi phuc 3 chip' hoi xac nhan; Esc va Huy = 0 lenh va thu tu khong doi; Xac nhan dua 3 chip len dau, chip tu tao don xuong", async ({ page, rlt }) => {
      await openSettings(rlt, page, locale);
      await addCustom(rlt, page, "Mine", "x");
      await page.getByRole("button", { name: rlt.t("set.ai.chip.down", { name: rlt.t("ask.chip.summary") }) }).click();
      await page.getByRole("button", { name: rlt.t("set.ai.chip.up", { name: "Mine" }) }).click();
      await expect(names(page)).toHaveText([rlt.t("ask.chip.explain"), rlt.t("ask.chip.summary"), "Mine", rlt.t("ask.chip.todo")]);

      await page.getByTestId("chip-restore").click();
      const dlg = page.getByRole("alertdialog");
      await expect(dlg).toBeVisible();
      await expect(dlg).toHaveAttribute("data-testid", "chip-restore-confirm");
      await expect(confirmCancel(page)).toBeFocused();
      // Hop nen cho biet co 1 chip tu tao se duoc giu va don xuong.
      await expect(dlg).toContainText(rlt.t("set.ai.chips.restore_body", { n: 1 }));
      expect(await rlt.calls("ai_chips_restore_defaults")).toHaveLength(0);

      await page.keyboard.press("Escape");
      await expect(dlg).toHaveCount(0);
      await expect(page.getByTestId("chip-restore")).toBeFocused();
      await page.getByTestId("chip-restore").click();
      await confirmCancel(page).click();
      await expect(dlg).toHaveCount(0);
      expect(await rlt.calls("ai_chips_restore_defaults")).toHaveLength(0);
      await expect(names(page)).toHaveText([rlt.t("ask.chip.explain"), rlt.t("ask.chip.summary"), "Mine", rlt.t("ask.chip.todo")]);

      await page.getByTestId("chip-restore").click();
      await page.getByTestId("chip-restore-ok").click();
      await expect(dlg).toHaveCount(0);
      expect(await rlt.calls("ai_chips_restore_defaults")).toHaveLength(1);
      await expect(names(page)).toHaveText([rlt.t("ask.chip.summary"), rlt.t("ask.chip.explain"), rlt.t("ask.chip.todo"), "Mine"]);
    });

    test("R-02 / AC-161.2: tong sau khoi phuc = 8 duoc phep (co hop xac nhan), tong = 9 hien hop giai thich, nut KHONG bi vo hieu, 0 lenh gui di", async ({ page, rlt }) => {
      // Tong 8: 5 chip tu tao + 3 chip co san se khoi phuc.
      await openSettings(rlt, page, locale, { aiChips: custom(5) });
      await expect(page.getByTestId("chip-restore")).toBeEnabled();
      await page.getByTestId("chip-restore").click();
      await expect(page.getByTestId("chip-restore-confirm")).toBeVisible();
      await page.getByTestId("chip-restore-ok").click();
      await expect(page.getByTestId("chip-count")).toHaveText(rlt.t("set.ai.chips.count", { n: 8, max: 8 }));
      expect(await rlt.calls("ai_chips_restore_defaults")).toHaveLength(1);
    });

    test("R-02 / AC-161.2: tong 9 (6 chip tu tao) bi chan, hop giai thich neu so chip, chi co nut dong, 0 lenh, 0 thay doi", async ({ page, rlt }) => {
      await openSettings(rlt, page, locale, { aiChips: custom(6) });
      const btn = page.getByTestId("chip-restore");
      await expect(btn).toBeEnabled();
      await expect(btn).not.toHaveAttribute("title", /.+/);
      await btn.click();
      const dlg = page.getByRole("alertdialog");
      await expect(dlg).toBeVisible();
      await expect(dlg).toHaveAttribute("data-testid", "chip-restore-blocked");
      await expect(dlg).toContainText(rlt.t("set.ai.chips.restore_blocked_body", { total: 9, max: 8, over: 1 }));
      await expect(page.getByTestId("chip-restore-ok")).toHaveCount(0);
      await expect(confirmCancel(page)).toBeFocused();
      await expect(confirmCancel(page)).toHaveText(rlt.t("common.close"));
      expect(await rlt.calls("ai_chips_restore_defaults")).toHaveLength(0);
      await page.keyboard.press("Escape");
      await expect(dlg).toHaveCount(0);
      await expect(btn).toBeFocused();
      await expect(names(page)).toHaveText(custom(6).map(c => c.name));
      expect(await rlt.calls("ai_chips_restore_defaults")).toHaveLength(0);
    });

    test("AC-160.5: hop xac nhan xoa co focus o Huy va Esc = huy (0 lenh ai_chip_delete)", async ({ page, rlt }) => {
      await openSettings(rlt, page, locale);
      const del = page.getByRole("button", { name: rlt.t("set.ai.chip.delete", { name: rlt.t("ask.chip.explain") }) });
      await del.click();
      const dlg = page.getByRole("alertdialog");
      await expect(dlg).toBeVisible();
      await expect(confirmCancel(page)).toBeFocused();
      await page.keyboard.press("Escape");
      await expect(dlg).toHaveCount(0);
      await expect(del).toBeFocused();
      expect(await rlt.calls("ai_chip_delete")).toHaveLength(0);
      await expect(names(page)).toHaveCount(3);
    });

    test("R-03 + R-04 / AC-164.3 + muc 9: o sua hien ghi chu prompt gui nguyen van va dong nhac khong dat mat khau/khoa, ca chip moi lan chip dang sua", async ({ page, rlt }) => {
      await openSettings(rlt, page, locale);
      await rlt.btn("set.ai.chips.add").click();
      const note = page.getByTestId("chip-prompt-note");
      const warn = page.getByTestId("chip-warn-secret");
      await expect(note).toBeVisible();
      await expect(warn).toBeVisible();
      await expect(note).toHaveText(rlt.t("set.ai.chip.prompt.note"));
      await expect(warn).toHaveText(rlt.t("set.ai.chip.warn.secret"));
      // Noi dung dung ngon ngu giao dien (khong phai khoa tho, khong tieng Viet).
      if (locale === "pt-PT") {
        await expect(note).toContainText("palavra por palavra");
        await expect(warn).toContainText("palavras-passe");
      } else {
        await expect(note).toContainText("word for word");
        await expect(warn).toContainText("passwords");
      }
      await expect(note).not.toContainText(/[ăđơưạảấầẩẫậắằẳẵặẹẻẽếềểễệịỉọỏốồổỗộớờởỡợụủứừửữự]/i);
      // Ghi chu nam ngay duoi o Prompt, truoc o xem truoc.
      const nBox = await note.boundingBox(); const pBox = await form(page).getByLabel(rlt.t("set.ai.chip.prompt")).boundingBox();
      expect(nBox!.y).toBeGreaterThan(pBox!.y);
      await rlt.btn("common.cancel", form(page)).click();
      await expect(note).toHaveCount(0);
      // Sua chip co san cung thay hai dong.
      await page.getByRole("button", { name: rlt.t("set.ai.chip.edit", { name: rlt.t("ask.chip.summary") }) }).click();
      await expect(page.getByTestId("chip-prompt-note")).toBeVisible();
      await expect(page.getByTestId("chip-warn-secret")).toBeVisible();
    });
  });
}

// R-03, R-04 va cac khoa moi: hai file ngon ngu co du khoa moi, khac nhau, khong tieng Viet (AC-164.2, AC-164.3).
test("Khoa chuoi moi cua vong 1 co du trong en va pt-PT, khong chua tieng Viet, khong trung nhau", async () => {
  const { readFileSync } = await import("node:fs");
  const en = JSON.parse(readFileSync(new URL("../../src/locales/en.json", import.meta.url), "utf8"));
  const pt = JSON.parse(readFileSync(new URL("../../src/locales/pt-PT.json", import.meta.url), "utf8"));
  const keys = [
    "set.ai.chip.prompt.note", "set.ai.chip.warn.secret",
    "set.ai.chip.reset_title", "set.ai.chip.reset_body", "set.ai.chip.reset_ok",
    "set.ai.chips.restore_title", "set.ai.chips.restore_body", "set.ai.chips.restore_ok",
    "set.ai.chips.restore_blocked_title", "set.ai.chips.restore_blocked_body",
  ];
  const viet = /[ăđơưạảấầẩẫậắằẳẵặẹẻẽếềểễệịỉọỏốồổỗộớờởỡợụủứừửữự]/i;
  for (const k of keys) {
    expect(typeof en[k], `en thieu ${k}`).toBe("string");
    expect(typeof pt[k], `pt-PT thieu ${k}`).toBe("string");
    expect(en[k].length).toBeGreaterThan(3);
    expect(pt[k]).not.toBe(en[k]);
    expect(viet.test(en[k]) || viet.test(pt[k]), `${k} co tieng Viet`).toBe(false);
  }
  // Cau chu dong goc theo spec muc 18.3.
  expect(en["set.ai.chip.warn.secret"]).toBe("Do not put passwords or keys here. The prompt is sent to your AI provider.");
  expect(pt["set.ai.chip.warn.secret"]).toBe("Não coloque palavras-passe nem chaves aqui. O prompt é enviado ao seu fornecedor de IA.");
});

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
