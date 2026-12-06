// Hoi AI chi mo bang nut noi o goc duoi phai (chu yeu cau 2026-12-04): thanh tren man Ghi va man chi tiet Phien KHONG con nut "Hoi AI".
// ADR-22: nut noi chi GOI lenh `ask_ai_toggle` (cua so Hoi AI la cua so Tauri rieng, trang `ask-ai.html`), khong con popup trong cua so chinh.
// Muc Hoi AI o thanh ben cung da bo (chu chot 2026-12-04). Con phim tat toan cuc va deeplink ask_ai (khong phai nut giao dien) (xem docs/bo-nut-ask-ai-thua.md). Lop Tauri la gia (tauri-mock.ts).
import { test, expect, type Rlt } from "./fixtures.ts";

const withAi = { aiKeys: { gemini: true, openai: false } };
const fab = (rlt: Rlt) => rlt.page.getByTestId("ask-fab");
/** Moi nut ten "Hoi AI" nam trong vung noi dung chinh (khong tinh thanh ben): phai bang 0. */
const askInMain = (rlt: Rlt) => rlt.page.locator("main.main").getByRole("button", { name: rlt.t("set.sc.a.askai"), exact: true });

const askInNav = (rlt: Rlt) => rlt.page.getByRole("navigation", { name: rlt.t("nav.tools") }).getByRole("button", { name: rlt.t("set.sc.a.askai"), exact: true });

for (const loc of ["en", "pt-PT"] as const) {
  test.describe(`Chi con nut noi Hoi AI (${loc})`, () => {
    test("man Ghi: thanh tren khong co nut Hoi AI (nghi va dang ghi); nut noi van mo cua so noi", async ({ page, rlt }) => {
      await rlt.open({ ...withAi, locale: loc });
      await expect(rlt.btn("rec.subtitle.open")).toBeVisible(); // thanh tren da ve xong
      await expect(askInMain(rlt)).toHaveCount(0);
      await expect(askInNav(rlt)).toHaveCount(0); // thanh ben cung khong co muc Hoi AI
      await rlt.startRecording();
      await expect(rlt.btn("tool.stop")).toBeVisible();
      await expect(askInMain(rlt)).toHaveCount(0);
      await expect(page.locator(".tr2").getByRole("button", { name: rlt.t("set.sc.a.askai") })).toHaveCount(0);
      await expect(fab(rlt)).toBeVisible();
      await fab(rlt).click();
      await expect.poll(async () => (await rlt.calls("ask_ai_toggle")).length).toBe(1);
      await expect(page.getByTestId("ask-popup")).toHaveCount(0); // khong con popup trong cua so chinh
    });

    test("chi tiet Phien: thanh tren khong co nut Hoi AI (con Tom tat); nut noi mo cua so noi, phien dang xem la muc tieu", async ({ page, rlt }) => {
      await rlt.open({ ...withAi, locale: loc });
      await rlt.nav("nav.sessions").click();
      await expect(askInMain(rlt)).toHaveCount(0); // danh sach phien
      await page.locator(".sesrow button").first().click();
      await expect(rlt.btn("ses.summarize", page.locator(".tr2"))).toBeVisible(); // chi tiet da ve xong
      await expect(askInMain(rlt)).toHaveCount(0);
      await expect(fab(rlt)).toBeVisible();
      await fab(rlt).click();
      await expect.poll(async () => (await rlt.calls("ask_ai_toggle")).length).toBe(1);
      expect((await rlt.calls("ask_target_set")).at(-1)?.args.sessionId).toBe("s-weekly");
    });

    test("cua so noi: muc tieu s-weekly, bam tom tat thi hoi dung bien ban do", async ({ page, rlt }) => {
      await rlt.openAsk({ ...withAi, locale: loc }, "s-weekly");
      await expect(page.getByTestId("ask-popup")).toBeVisible();
      await rlt.btn("ask.consent.ok").click();
      await rlt.btn("ask.chip.summary").click();
      await expect.poll(async () => page.evaluate(() => (window as any).__rlt.aiAsks?.at(-1)?.session_id)).toBe("s-weekly");
    });
  });
}
