// Loi "Meeting minutes luon bao No connection, nut Draft with AI bi mo" khi o chon nha cung cap cua Hoi AI dang la Javis
// (chu da ket noi Javis, cham xanh). Lop Tauri la gia (tauri-mock.ts): KHONG Javis that, KHONG nha cung cap that.
// Nguyen nhan goc: `canRun` cua the bien ban bi gan cung `!useJv` va doc `ready/needConsent` cua o chon (la cua Javis khi dang chon Javis),
// trong khi `ai_minutes_draft` luon chay bang nha cung cap thuong (Javis khong di qua trait LlmProvider).
import { test, expect, type Rlt } from "./fixtures.ts";

const JV = { baseUrl: "https://javis.example.com", token: true, consent: true, brains: [{ label: "EMBA", path: "/srv/javis/brains/EMBA", state: "verified" }] };

async function open(rlt: Rlt, locale: "en" | "pt-PT", aiKeys: Record<string, boolean>) {
  await rlt.openAsk({ locale, aiKeys: aiKeys as any, javisAsk: JV }, "s-weekly", true);
  await expect(rlt.page.getByTestId("min-card")).toBeVisible();
}
/** Cho phep gui ban ghi cho nha cung cap dang chon trong o chon (hop dong y cua Hoi AI). */
async function agree(rlt: Rlt) {
  await rlt.btn("ask.consent.ok").click();
  await expect(rlt.btn("min.draft.create", rlt.page.getByTestId("min-card"))).toBeEnabled();
}
const draftBtn = (rlt: Rlt) => rlt.btn("min.draft.create", rlt.page.getByTestId("min-card"));

for (const loc of ["en", "pt-PT"] as const) {
  test.describe(`Bien ban khi o chon la Javis (${loc})`, () => {
    test("Javis dang chon, Gemini da co khoa va da dong y: Draft bat, KHONG co 'No connection', ghi ro se dung Gemini va goi dung Gemini", async ({ page, rlt }) => {
      await open(rlt, loc, { gemini: true, openai: false });
      await agree(rlt);
      await page.getByTestId("ask-provider").selectOption("javis");
      await expect(page.getByTestId("ask-provider")).toHaveValue("javis");
      await expect(draftBtn(rlt)).toBeEnabled();
      await expect(page.getByTestId("min-offline")).toHaveCount(0);
      await expect(page.getByTestId("min-card")).not.toContainText(rlt.t("min.draft.offline"));
      await expect(page.getByTestId("min-via")).toContainText(rlt.t("ai.provider.gemini"));
      await draftBtn(rlt).click();
      await expect(page.getByTestId("min-draft-label")).toBeVisible();
      const runs = await rlt.calls("ai_minutes_draft");
      expect(runs).toHaveLength(1);
      expect(runs[0].args).toMatchObject({ sessionId: "s-weekly", provider: "gemini" });
    });

    test("Javis dang chon nhung khong co nha cung cap thuong san sang: Draft tat, noi ro Javis chua soan duoc bien ban (khong phai 'No connection')", async ({ page, rlt }) => {
      await open(rlt, loc, { gemini: false, openai: false });
      await page.getByTestId("ask-provider").selectOption("javis");
      await expect(draftBtn(rlt)).toBeDisabled();
      await expect(page.getByTestId("min-offline")).toHaveText(rlt.t("min.draft.javis_none"));
      await expect(page.getByTestId("min-card")).not.toContainText(rlt.t("min.draft.offline"));
      expect(await rlt.calls("ai_minutes_draft")).toHaveLength(0);
    });

    test("Javis dang chon, Gemini co khoa nhung CHUA dong y gui: khong chay ngam, khong hien hop dong y sai nha cung cap", async ({ page, rlt }) => {
      await open(rlt, loc, { gemini: true, openai: false });
      await page.getByTestId("ask-provider").selectOption("javis");
      await expect(draftBtn(rlt)).toBeDisabled();
      await expect(page.getByTestId("min-offline")).toHaveText(rlt.t("min.draft.javis_none"));
      await expect(page.getByRole("alertdialog")).toHaveCount(0);
      expect(await rlt.calls("ai_minutes_draft")).toHaveLength(0);
    });

    test("doi lai sang nha cung cap thuong: khong con ghi chu Javis, Draft van bat", async ({ page, rlt }) => {
      await open(rlt, loc, { gemini: true, openai: false });
      await agree(rlt);
      await page.getByTestId("ask-provider").selectOption("javis");
      await expect(page.getByTestId("min-via")).toBeVisible();
      await page.getByTestId("ask-provider").selectOption("gemini");
      await expect(page.getByTestId("min-via")).toHaveCount(0);
      await expect(draftBtn(rlt)).toBeEnabled();
    });
  });

  test.describe(`Bien ban voi nha cung cap thuong van dung nhu cu (${loc})`, () => {
    for (const p of ["gemini", "openai"] as const) {
      test(`${p}: co khoa va da dong y thi Draft bat, khong ghi chu Javis, goi dung nha cung cap`, async ({ page, rlt }) => {
        await open(rlt, loc, { gemini: p === "gemini", openai: p === "openai" });
        await page.getByTestId("ask-provider").selectOption(p);
        await agree(rlt);
        await expect(page.getByTestId("min-offline")).toHaveCount(0);
        await expect(page.getByTestId("min-via")).toHaveCount(0);
        await draftBtn(rlt).click();
        await expect(page.getByTestId("min-draft-label")).toBeVisible();
        expect((await rlt.calls("ai_minutes_draft")).at(-1)?.args).toMatchObject({ provider: p });
      });
    }

    test("khong co khoa o nha cung cap thuong: van bao 'No connection' nhu cu, Draft tat", async ({ page, rlt }) => {
      await open(rlt, loc, { gemini: false, openai: false });
      await expect(draftBtn(rlt)).toBeDisabled();
      await expect(page.getByTestId("min-offline")).toHaveText(rlt.t("min.draft.offline"));
    });
  });
}
