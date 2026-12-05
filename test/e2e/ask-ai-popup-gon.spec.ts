// Popup Hoi AI gon (docs/ho-ai-popup-gon.md): mot hang tieu de, mot dong tai lieu +N (danh sach an san), (i) giu canh bao CLI,
// hop Agree ngay khi bam kep giay, Clear history can xac nhan, cua so nho nhat 360x480 khong tran. Lop Tauri la gia (tauri-mock.ts).
import { resolve } from "node:path";
import { test, expect, type Rlt } from "./fixtures.ts";

const FIX = resolve(import.meta.dirname, "../../crates/rlt-docs/tests/fixtures");
const PDF = resolve(FIX, "en_text.pdf");
const DOCX = resolve(FIX, "vi_report.docx");
const PPTX = resolve(FIX, "vi_deck.pptx");
const SHOT = process.env.SHOT; // truoc|sau: chup anh vao docs/popup-gon-img/

const popup = (rlt: Rlt) => rlt.page.getByTestId("ask-popup");
const fileInput = (rlt: Rlt) => rlt.page.getByTestId("doc-file-input");

async function openGemini(rlt: Rlt, locale: "en" | "pt-PT", seed: Record<string, unknown> = {}) {
  await rlt.open({ locale, aiKeys: { gemini: true, openai: true }, aiDocConsent: { gemini: true, openai: true }, ...seed });
  await rlt.page.getByTestId("ask-fab").click();
  await expect(popup(rlt)).toBeVisible();
  await rlt.btn("ask.consent.ok").click();
  await expect(rlt.btn("ask.chip.summary")).toBeEnabled();
}

for (const locale of ["en", "pt-PT"] as const) {
  test.describe(`Popup Hoi AI gon (${locale})`, () => {
    test("tieu de MOT hang: sao, chip nha cung cap co cham trang thai, +, danh sach chat, thu nho, dong; do chieu cao dau", async ({ page, rlt }) => {
      await page.setViewportSize({ width: 720, height: 560 });
      await rlt.open({ locale, aiKeys: { gemini: true, openai: false } });
      await page.getByTestId("ask-fab").click();
      await page.getByLabel(rlt.t("ask.model.pick")).selectOption("codex_cli");
      const record = page.getByRole("alertdialog").first();
      await record.getByLabel(rlt.t("ai.consent.cli.check")).check();
      await rlt.btn("ask.consent.ok", record).click();
      await expect(rlt.btn("ask.chip.summary")).toBeEnabled();
      const pop = popup(rlt);
      // Cac nut dau: cung MOT hang (cung toa do y), khong xuong dong.
      const names = [rlt.t("ask.chat.new"), new RegExp("^" + rlt.t("ask.list.title")), rlt.t("ask.pop.minimize"), rlt.t("ask.pop.close")];
      const ys: number[] = [];
      for (const n of names) {
        const b = await pop.getByRole("button", { name: n }).first().boundingBox();
        expect(b).toBeTruthy();
        ys.push(Math.round(b!.y));
      }
      const chip = await pop.locator(".pchip").boundingBox();
      ys.push(Math.round(chip!.y + chip!.height / 2 - 14));
      expect(Math.max(...ys) - Math.min(...ys)).toBeLessThanOrEqual(2);
      // Chip nha cung cap co chu ngan va tooltip day du (CLI: ho phach vi can canh bao).
      await expect(pop.locator(".pchip .pn")).toHaveText(rlt.t("ask.model.short.codex"));
      await expect(pop.locator(".pchip .dot")).toHaveClass(/warn/);
      // Khong con nhan "Hoi AI" va khong co dong canh bao CLI luc nao cung hien o phan dau.
      await expect(pop.getByTestId("cli-risk")).toHaveCount(0);
      const m = await pop.evaluate(p => {
        const r = p.getBoundingClientRect(), l = p.querySelector(".log")!.getBoundingClientRect();
        return { popW: Math.round(r.width), popH: Math.round(r.height), head: Math.round(l.top - r.top), log: Math.round(l.height), foot: Math.round(r.bottom - l.bottom) };
      });
      console.log(`MEASURE sau ${locale} ${JSON.stringify(m)}`);
      expect(m.head).toBeLessThanOrEqual(48); // truoc: 174 px
      expect(m.log).toBeGreaterThanOrEqual(240); // truoc: 151 px
      if (SHOT) await page.screenshot({ path: `docs/popup-gon-img/${SHOT}-${locale}-dau.png`, clip: (await pop.boundingBox())! });
    });

    test("tai lieu: mac dinh chi MOT dong + chip +N, danh sach an; bam dong hoac +N mo, Esc dong; moi muc go duoc", async ({ page, rlt }) => {
      await openGemini(rlt, locale);
      await fileInput(rlt).setInputFiles([PDF, PPTX, DOCX]);
      const line = page.getByTestId("doc-line");
      await expect(line).toBeVisible();
      await expect(page.getByTestId("doc-more")).toHaveText("+2");
      await expect(page.getByTestId("doc-tray")).toHaveCount(0);
      await expect(page.getByTestId("doc-row")).toHaveCount(0);
      await expect(line).toHaveAttribute("aria-expanded", "false");
      // Bam dong: mo day du 3 muc; Esc: dong, tieu diem tro ve dong.
      await line.click();
      await expect(page.getByTestId("doc-tray")).toBeVisible();
      await expect(page.getByTestId("doc-row")).toHaveCount(3);
      await expect(line).toHaveAttribute("aria-expanded", "true");
      if (SHOT) await page.screenshot({ path: `docs/popup-gon-img/${SHOT}-${locale}-tai-lieu.png`, clip: (await popup(rlt).boundingBox())! });
      await page.keyboard.press("Escape");
      await expect(page.getByTestId("doc-tray")).toHaveCount(0);
      await expect(line).toBeFocused();
      await expect(popup(rlt)).toBeVisible(); // Esc chi dong MOT lop: popup van mo
      // Bam chip +N cung mo danh sach.
      await page.getByTestId("doc-more").click();
      await expect(page.getByTestId("doc-tray")).toBeVisible();
      // Go mot tai lieu: con 2, chip thanh +1; go het thi dong bien mat.
      await page.getByTestId("doc-tray").locator("[data-rm]").first().click();
      await expect(page.getByTestId("doc-row")).toHaveCount(2);
      await page.getByTestId("doc-tray").locator("[data-rm]").first().click();
      await expect(page.getByTestId("doc-row")).toHaveCount(1);
      await expect(page.getByTestId("doc-more")).toHaveCount(0);
      await page.getByTestId("doc-tray").locator("[data-rm]").first().click();
      await expect(page.getByTestId("doc-line")).toHaveCount(0);
      await expect(page.getByTestId("doc-tray")).toHaveCount(0);
    });

    test("nut (i): giu canh bao CLI va cau 'tai lieu duoc gui toi ...'; mo bang nut, Esc dong va tra tieu diem", async ({ page, rlt }) => {
      await rlt.open({ locale, aiKeys: { gemini: true, openai: false } });
      await page.getByTestId("ask-fab").click();
      await page.getByLabel(rlt.t("ask.model.pick")).selectOption("claude_cli");
      const record = page.getByRole("alertdialog").first();
      await record.getByLabel(rlt.t("ai.consent.cli.check")).check();
      await rlt.btn("ask.consent.ok", record).click();
      const info = page.getByTestId("ask-info");
      await expect(page.getByTestId("ask-info-pop")).toHaveCount(0); // mac dinh an
      await info.click();
      const box = page.getByTestId("ask-info-pop");
      await expect(box).toBeVisible();
      await expect(box.getByTestId("info-cli-risk")).toContainText(rlt.t("ask.cli.risk").slice(0, 20));
      await expect(box).toContainText(rlt.t("ask.doc.privacy", { provider: rlt.t("ai.provider.claudecli") }));
      if (SHOT) await page.screenshot({ path: `docs/popup-gon-img/${SHOT}-${locale}-info.png`, clip: (await popup(rlt).boundingBox())! });
      await page.keyboard.press("Escape");
      await expect(box).toHaveCount(0);
      await expect(info).toBeFocused();
      await expect(popup(rlt)).toBeVisible();
    });

    test("Clear chat history nam trong menu danh sach, can xac nhan; Huy/Esc khong xoa, Xoa moi xoa", async ({ page, rlt }) => {
      await openGemini(rlt, locale);
      await page.getByRole("textbox", { name: rlt.t("ask.input") }).fill("Hello");
      await rlt.btn("common.send").click();
      await expect(popup(rlt).locator(".msg.assistant.completed")).toBeVisible();
      // Khong co nut Clear lo ra ngoai: phai mo menu danh sach moi thay.
      await expect(page.getByTestId("ask-clear")).toHaveCount(0);
      const open = () => popup(rlt).getByRole("button", { name: new RegExp("^" + rlt.t("ask.list.title")) }).click();
      await open();
      await page.getByTestId("ask-clear").click();
      const dlg = page.getByTestId("clear-confirm");
      await expect(dlg).toBeVisible();
      await expect(dlg).toContainText(rlt.t("ask.clear.confirm.title"));
      await expect(rlt.btn("common.cancel", dlg)).toBeFocused(); // nut an toan duoc focus san
      if (SHOT) await page.screenshot({ path: `docs/popup-gon-img/${SHOT}-${locale}-xoa.png`, clip: (await popup(rlt).boundingBox())! });
      expect((await rlt.calls("ai_clear_history")).length).toBe(0);
      // Esc: dong hop, KHONG xoa, popup van mo.
      await page.keyboard.press("Escape");
      await expect(dlg).toHaveCount(0);
      expect((await rlt.calls("ai_clear_history")).length).toBe(0);
      await expect(popup(rlt).locator(".msg.user")).toHaveCount(1);
      await expect(popup(rlt)).toBeVisible();
      // Huy: cung khong xoa.
      await open();
      await page.getByTestId("ask-clear").click();
      await rlt.btn("common.cancel", dlg).click();
      await expect(dlg).toHaveCount(0);
      expect((await rlt.calls("ai_clear_history")).length).toBe(0);
      // Xoa: goi dung lenh, tin nhan het, co thong bao.
      await open();
      await page.getByTestId("ask-clear").click();
      await rlt.btn("ask.clear.confirm.ok", dlg).click();
      await expect(dlg).toHaveCount(0);
      expect((await rlt.calls("ai_clear_history")).length).toBe(1);
      await expect(popup(rlt).locator(".msg")).toHaveCount(0);
      await expect(popup(rlt).getByRole("status").filter({ hasText: rlt.t("ask.clear.done") })).toBeAttached();
    });

    test("bam kep giay lan dau: hop Agree hien ngay phia tren o nhap, bam Agree moi mo menu dinh kem", async ({ page, rlt }) => {
      await openGemini(rlt, locale, { aiDocConsent: {} });
      await rlt.btn("ask.doc.attach").click();
      const box = page.getByTestId("doc-consent");
      await expect(box).toBeVisible();
      await expect(page.getByRole("menu")).toHaveCount(0);
      const b = await box.boundingBox(), ta = await page.getByRole("textbox", { name: rlt.t("ask.input") }).boundingBox();
      expect(b!.y + b!.height).toBeLessThanOrEqual(ta!.y + 1); // nam TREN o nhap
      if (SHOT) await page.screenshot({ path: `docs/popup-gon-img/${SHOT}-${locale}-agree.png`, clip: (await popup(rlt).boundingBox())! });
      await rlt.btn("ask.consent.ok", box).click();
      await expect(box).toHaveCount(0);
      await expect(page.getByRole("menu")).toBeVisible();
      await expect(page.getByRole("menuitem")).toHaveCount(2); // cho trong cho muc "Add sessions" sau nay: CHUA co
      await page.keyboard.press("Escape");
      await expect(page.getByRole("menu")).toHaveCount(0);
      await expect(rlt.btn("ask.doc.attach")).toBeFocused();
    });

    test("cua so nho nhat 360x480: khong tran ngang/doc, o nhap va nut gui nam trong popup, ke ca khi co tai lieu va hop Agree", async ({ page, rlt }) => {
      await page.setViewportSize({ width: 360, height: 480 });
      await openGemini(rlt, locale, { aiDocConsent: {} });
      const inside = async () => {
        const r = await popup(rlt).evaluate(p => {
          const pr = p.getBoundingClientRect();
          const bad: string[] = [];
          for (const el of Array.from(p.querySelectorAll<HTMLElement>("button, textarea, select, .pchip, [data-testid=doc-line]"))) {
            const b = el.getBoundingClientRect();
            if (b.width === 0 || b.height === 0) continue;
            if (b.left < pr.left - 1 || b.right > pr.right + 1 || b.top < pr.top - 1 || b.bottom > pr.bottom + 1) bad.push((el.getAttribute("aria-label") || el.className || el.tagName) + ":" + Math.round(b.left) + "," + Math.round(b.right) + "," + Math.round(b.top) + "," + Math.round(b.bottom));
          }
          return { bad, sw: p.scrollWidth, cw: p.clientWidth, pl: Math.round(pr.left), pr: Math.round(pr.right), iw: window.innerWidth, pb: Math.round(pr.bottom), ih: window.innerHeight };
        });
        expect(r.bad).toEqual([]);
        expect(r.sw).toBeLessThanOrEqual(r.cw + 1);
        expect(r.pl).toBeGreaterThanOrEqual(0);
        expect(r.pr).toBeLessThanOrEqual(r.iw);
        expect(r.pb).toBeLessThanOrEqual(r.ih);
      };
      await inside();
      await fileInput(rlt).setInputFiles([PDF, PPTX, DOCX]);
      await expect(page.getByTestId("doc-consent")).toBeVisible();
      await expect(page.getByTestId("doc-line")).toContainText(rlt.t("ask.doc.waiting"));
      await inside(); // dang cho dong y: hop Agree + dong tai lieu o trang thai cho
      await rlt.btn("ask.consent.ok", page.getByTestId("doc-consent")).click();
      await expect(page.getByTestId("doc-consent")).toHaveCount(0);
      await expect(page.getByTestId("doc-line")).not.toContainText(rlt.t("ask.doc.waiting"));
      await inside();
      await page.getByTestId("doc-line").click();
      await expect(page.getByTestId("doc-tray")).toBeVisible();
      await inside();
      await page.keyboard.press("Escape");
      await page.getByTestId("ask-info").click();
      await inside();
      if (SHOT) await page.screenshot({ path: `docs/popup-gon-img/${SHOT}-${locale}-360x480.png` });
    });

    test("ban tab: dau -> khung chat -> hang chip -> o nhap theo thu tu, kep giay dung truoc o nhap", async ({ page, rlt }) => {
      await openGemini(rlt, locale);
      const order = await popup(rlt).evaluate(p => {
        const sel = "button:not([disabled]), textarea:not([disabled]), select:not([disabled]), [tabindex='0']";
        return Array.from(p.querySelectorAll<HTMLElement>(sel)).filter(e => e.tabIndex >= 0 && e.getBoundingClientRect().width > 0)
          .map(e => ({ y: Math.round(e.getBoundingClientRect().top), x: Math.round(e.getBoundingClientRect().left), n: e.getAttribute("aria-label") ?? e.className }));
      });
      // Thu tu DOM phai di tu tren xuong (moi nut khong nhay nguoc len hang tren): kiem y tang dan theo tung nhom hang.
      // Cho phep lech toi da 4 px trong cung mot hang (chip chon model cao hon nut 1 px).
      const back = order.filter((o, i) => i > 0 && o.y < Math.max(...order.slice(0, i).map(x => x.y)) - 4);
      expect(back.map(o => o.n)).toEqual([]);
    });
  });
}
