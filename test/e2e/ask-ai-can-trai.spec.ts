// Chu AI tra loi trong popup Hoi AI phai can TRAI. Goc loi: lop `.fl` toan cuc (co co ngon ngu, `text-align:center`)
// trung ten voi bien the noi `.ask.fl` cua popup, nen ca popup noi bi can giua. Test kiem computed style, khong kiem anh.
import { resolve } from "node:path";
import { test, expect, type Rlt } from "./fixtures.ts";
import type { Locator } from "@playwright/test";

const PDF = resolve(import.meta.dirname, "../../crates/rlt-docs/tests/fixtures/en_text.pdf");
const popup = (rlt: Rlt) => rlt.page.getByRole("region", { name: rlt.t("ask.input") });
const align = (l: Locator) => l.evaluate(el => getComputedStyle(el).textAlign);
const isLeft = (v: string) => v === "left" || v === "start";

async function open(rlt: Rlt, locale: "en" | "pt-PT") {
  await rlt.open({ locale, aiKeys: { gemini: true, openai: false }, aiDocConsent: { gemini: true } });
  await rlt.page.getByTestId("ask-fab").click();
  await expect(popup(rlt)).toBeVisible();
  await rlt.btn("ask.consent.ok").click();
  await expect(rlt.btn("ask.chip.summary")).toBeEnabled();
}
async function ask(rlt: Rlt, text: string) {
  await rlt.page.getByRole("textbox", { name: rlt.t("ask.input") }).fill(text);
  await rlt.btn("common.send").click();
}

for (const locale of ["en", "pt-PT"] as const) {
  for (const size of [{ width: 1100, height: 760 }, { width: 640, height: 480 }]) {
    test.describe(`Hoi AI can trai chu tra loi (${locale}, ${size.width}x${size.height})`, () => {
      test.beforeEach(async ({ page }) => { await page.setViewportSize(size); });

      test("tra loi xong + cau hoi nguoi dung: bong bong AI can trai, cau hoi van o ben phai", async ({ page, rlt }) => {
        await open(rlt, locale);
        await ask(rlt, "Hello there");
        const ai = popup(rlt).locator(".msg.assistant .bub");
        const user = popup(rlt).locator(".msg.user");
        await expect(ai).toHaveCount(1);
        expect(isLeft(await align(ai))).toBe(true);
        expect(isLeft(await align(popup(rlt).locator(".log")))).toBe(true);
        expect(isLeft(await align(popup(rlt)))).toBe(true);
        // Vi tri khong doi: cau hoi nam sat mep phai khung chat, tra loi nam sat mep trai.
        const log = (await popup(rlt).locator(".log").boundingBox())!;
        const ub = (await user.boundingBox())!;
        const ab = (await popup(rlt).locator(".msg.assistant").boundingBox())!;
        expect(ub.x + ub.width).toBeGreaterThan(log.x + log.width - 16);
        expect(ab.x).toBeLessThan(log.x + 16);
        await expect(popup(rlt).locator(".msg.assistant .cp")).toHaveCount(1);
      });

      test("dang stream (doan do): can trai", async ({ page, rlt }) => {
        await open(rlt, locale);
        await page.evaluate(() => { (window as any).__rlt.aiHold = true; });
        await ask(rlt, "Stream it");
        const ai = popup(rlt).locator(".msg.assistant.streaming .bub");
        await expect(ai).toBeVisible();
        expect(isLeft(await align(ai))).toBe(true);
        await page.evaluate(() => (window as any).__rlt.aiRelease());
        await expect(popup(rlt).locator(".msg.assistant.completed")).toHaveCount(1);
        expect(isLeft(await align(popup(rlt).locator(".msg.assistant .bub")))).toBe(true);
      });

      test("tra loi loi: khung loi can trai", async ({ page, rlt }) => {
        await open(rlt, locale);
        await rlt.setFail("ai_ask", "provider_unavailable");
        await ask(rlt, "This fails");
        const err = popup(rlt).locator(".err").first();
        await expect(err).toBeVisible();
        expect(isLeft(await align(err))).toBe(true);
        const failed = popup(rlt).locator(".msg.assistant.failed");
        if (await failed.count()) expect(isLeft(await align(failed.locator(".bub")))).toBe(true);
      });

      test("co chip trich dan tai lieu: bong bong (chua chip) va dong tai lieu da dung can trai", async ({ page, rlt }) => {
        await open(rlt, locale);
        await page.getByTestId("doc-file-input").setInputFiles([PDF]);
        await expect(page.getByTestId("doc-line")).toBeVisible();
        await ask(rlt, "What do the documents say?");
        const chip = popup(rlt).locator(".msg.assistant .cite");
        await expect(chip).toHaveCount(1);
        expect(isLeft(await align(popup(rlt).locator(".msg.assistant .bub")))).toBe(true);
        expect(isLeft(await align(popup(rlt).getByTestId("doc-used")))).toBe(true);
      });
    });
  }
}
