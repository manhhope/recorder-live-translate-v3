// Loi "Meeting minutes luon bao No connection, nut Draft with AI bi mo" khi o chon nha cung cap cua Hoi AI dang la Javis
// (chu da ket noi Javis, cham xanh). Lop Tauri la gia (tauri-mock.ts): KHONG Javis that, KHONG nha cung cap that.
// Nguyen nhan goc: `canRun` cua the bien ban bi gan cung `!useJv` va doc `ready/needConsent` cua o chon, trong khi backend
// khong co duong nao cho Javis soan bien ban. Ban sua: Javis la mot nguon soan bien ban that (`provider: "javis"`), dieu kien
// chay doc tinh trang cua nguon DANG CHON.
import { test, expect, type Rlt } from "./fixtures.ts";

const JV = { baseUrl: "https://javis.example.com", token: true, consent: true, brains: [{ label: "EMBA", path: "/srv/javis/brains/EMBA", state: "verified" }] };

async function open(rlt: Rlt, locale: "en" | "pt-PT", aiKeys: Record<string, boolean>, javisAsk: object | undefined = JV) {
  await rlt.openAsk({ locale, aiKeys: aiKeys as any, ...(javisAsk ? { javisAsk } : {}) } as any, "s-weekly", true);
  await expect(rlt.page.getByTestId("min-card")).toBeVisible();
}
/** Cho phep gui ban ghi cho nha cung cap dang chon trong o chon (hop dong y cua Hoi AI). */
async function agree(rlt: Rlt) {
  await rlt.btn("ask.consent.ok").click();
  await expect(draftBtn(rlt)).toBeEnabled();
}
const draftBtn = (rlt: Rlt) => rlt.btn("min.draft.create", rlt.page.getByTestId("min-card"));

for (const loc of ["en", "pt-PT"] as const) {
  test.describe(`Bien ban khi o chon la Javis (${loc})`, () => {
    // CA CUA CHU: chi co Javis ket noi, khong co nha cung cap thuong nao (khong khoa Gemini, OpenAI...).
    test("CHI co Javis ket noi: Draft bat, khong co 'No connection', bam Draft goi ai_minutes_draft voi provider=javis", async ({ page, rlt }) => {
      await open(rlt, loc, { gemini: false, openai: false });
      await page.getByTestId("ask-provider").selectOption("javis");
      await expect(page.getByTestId("ask-provider")).toHaveValue("javis");
      await expect(draftBtn(rlt)).toBeEnabled();
      await expect(page.getByTestId("min-offline")).toHaveCount(0);
      await expect(page.getByTestId("min-card")).not.toContainText(rlt.t("min.draft.nokey"));
      await draftBtn(rlt).click();
      await expect(page.getByTestId("min-draft-label")).toBeVisible();
      const runs = await rlt.calls("ai_minutes_draft");
      expect(runs).toHaveLength(1);
      expect(runs[0].args).toMatchObject({ sessionId: "s-weekly", provider: "javis" });
    });

    test("Javis dang chon va Gemini cung san sang: van dung Javis (dung nguon nguoi dung chon, khong tu chuyen sang Gemini)", async ({ page, rlt }) => {
      await open(rlt, loc, { gemini: true, openai: false });
      await page.getByTestId("ask-provider").selectOption("javis");
      await expect(draftBtn(rlt)).toBeEnabled();
      await draftBtn(rlt).click();
      await expect(page.getByTestId("min-draft-label")).toBeVisible();
      expect((await rlt.calls("ai_minutes_draft"))[0].args).toMatchObject({ provider: "javis" });
    });

    test("dich bien ban cung di qua Javis khi o chon la Javis", async ({ page, rlt }) => {
      await open(rlt, loc, { gemini: false, openai: false });
      await page.getByTestId("ask-provider").selectOption("javis");
      await draftBtn(rlt).click();
      await expect(page.getByTestId("min-draft-label")).toBeVisible();
      await page.getByTestId("min-translate").click();
      await expect(page.getByTestId("min-translated")).toBeVisible();
      expect((await rlt.calls("ai_minutes_translate")).at(-1)?.args).toMatchObject({ provider: "javis" });
    });

    test("Javis chua dong y gui: Draft tat, noi dung rieng cho Javis (khong phai 'No connection'), khong goi gi", async ({ page, rlt }) => {
      await open(rlt, loc, { gemini: true, openai: false }, { ...JV, consent: false });
      await page.getByTestId("ask-provider").selectOption("javis");
      await expect(draftBtn(rlt)).toBeDisabled();
      await expect(page.getByTestId("min-offline")).toHaveText(rlt.t("min.draft.javis_none"));
      await expect(page.getByTestId("min-card")).not.toContainText(rlt.t("min.draft.nokey"));
      expect(await rlt.calls("ai_minutes_draft")).toHaveLength(0);
    });

    test("Javis chua cai dat (chua co token): Draft tat voi noi dung rieng cho Javis", async ({ page, rlt }) => {
      await open(rlt, loc, { gemini: false, openai: false }, { baseUrl: "https://javis.example.com", token: false });
      await page.getByTestId("ask-provider").selectOption("javis");
      await expect(draftBtn(rlt)).toBeDisabled();
      await expect(page.getByTestId("min-offline")).toHaveText(rlt.t("min.draft.javis_none"));
    });

    test("doi lai sang nha cung cap thuong: Draft goi dung nha cung cap do", async ({ page, rlt }) => {
      await open(rlt, loc, { gemini: true, openai: false });
      await agree(rlt);
      await page.getByTestId("ask-provider").selectOption("javis");
      await expect(draftBtn(rlt)).toBeEnabled();
      await page.getByTestId("ask-provider").selectOption("gemini");
      await expect(draftBtn(rlt)).toBeEnabled();
      await draftBtn(rlt).click();
      await expect(page.getByTestId("min-draft-label")).toBeVisible();
      expect((await rlt.calls("ai_minutes_draft")).at(-1)?.args).toMatchObject({ provider: "gemini" });
    });

    test("loi cua Javis (sai brain) hien dung cau rieng cua Javis, khong luu ban nhap", async ({ page, rlt }) => {
      await open(rlt, loc, { gemini: false, openai: false });
      await page.evaluate(() => { (window as any).__rlt.sum = Object.assign((window as any).__rlt.sum ?? {}, { fail: "javis_wrong_brain" }); });
      await page.getByTestId("ask-provider").selectOption("javis");
      await draftBtn(rlt).click();
      await expect(page.getByTestId("min-err")).toHaveText(rlt.t("ai.err.javis_wrong_brain"));
      await expect(page.getByTestId("min-draft-label")).toHaveCount(0);
    });
  });

  test.describe(`Bien ban voi nha cung cap thuong van dung nhu cu (${loc})`, () => {
    for (const p of ["gemini", "openai"] as const) {
      test(`${p}: co khoa va da dong y thi Draft bat, goi dung nha cung cap`, async ({ page, rlt }) => {
        await open(rlt, loc, { gemini: p === "gemini", openai: p === "openai" });
        await page.getByTestId("ask-provider").selectOption(p);
        await agree(rlt);
        await expect(page.getByTestId("min-offline")).toHaveCount(0);
        await draftBtn(rlt).click();
        await expect(page.getByTestId("min-draft-label")).toBeVisible();
        expect((await rlt.calls("ai_minutes_draft")).at(-1)?.args).toMatchObject({ provider: p });
      });
    }

    test("khong co khoa o nha cung cap thuong: bao thieu khoa (khong phai 'No connection'), Draft tat", async ({ page, rlt }) => {
      await open(rlt, loc, { gemini: false, openai: false });
      await expect(draftBtn(rlt)).toBeDisabled();
      await expect(page.getByTestId("min-offline")).toHaveText(rlt.t("min.draft.nokey"));
    });

    test("co khoa nhung chua dong y: bao chua dong y, khong phai thieu khoa hay mat mang, Draft tat cho toi khi dong y", async ({ page, rlt }) => {
      await open(rlt, loc, { gemini: true, openai: false });
      await page.getByTestId("ask-provider").selectOption("gemini");
      await expect(draftBtn(rlt)).toBeDisabled();
      await expect(page.getByTestId("min-offline")).toHaveText(rlt.t("min.draft.noconsent"));
      await agree(rlt);
      await expect(page.getByTestId("min-offline")).toHaveCount(0);
    });
  });
}
