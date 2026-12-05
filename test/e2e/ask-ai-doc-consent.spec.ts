// Ket dong y tai lieu (loi that chu gap tren ban Windows integration-aa28284): cuoc chat da co, nha cung cap chua dong y gui tai lieu.
// Rust tu choi nhap/gan vao cuoc chat khi chua dong y, nen khay luon rong va hop dong y (chi hien khi khay co tai lieu) khong bao gio hien.
// Mock o day GIONG Rust: chua dong y thi `ai_doc_import` (co conversation_id) va `ai_doc_attach` bi tu choi. Hop dong y phai hien NGAY
// khi bam tai len / Add, bam Dong y thi tu lam lai viec do. Dong y theo tung nha cung cap (ADR-21), khong dong y ho.
import { resolve } from "node:path";
import { test, expect, type Rlt } from "./fixtures.ts";

const FIX = resolve(import.meta.dirname, "../../crates/rlt-docs/tests/fixtures");
const PDF = resolve(FIX, "en_text.pdf");
const askBtn = (rlt: Rlt) => rlt.page.getByTestId("ask-fab"); // chi con nut noi o goc duoi phai
const popup = (rlt: Rlt) => rlt.page.getByRole("region", { name: rlt.t("ask.input") });
const fileInput = (rlt: Rlt) => rlt.page.getByTestId("doc-file-input");
const imports = (rlt: Rlt) => rlt.page.evaluate(() => (window as any).__rlt.docImports ?? []);
const box = (rlt: Rlt) => rlt.page.getByTestId("doc-consent");

/** Mo popup, chon nha cung cap, dong y gui ban ghi (CLI: tick ro rui truoc), gui "Hello" de co cuoc chat that (conversation_id = 1). */
async function openChat(rlt: Rlt, provider: string, seed: Record<string, unknown> = {}) {
  await rlt.open({ aiKeys: { gemini: true, openai: true, compat: true }, ...seed });
  await askBtn(rlt).click();
  await expect(popup(rlt)).toBeVisible();
  if (provider !== "gemini") await rlt.page.getByLabel(rlt.t("ask.model.pick")).selectOption(provider);
  const record = rlt.page.getByRole("alertdialog").first();
  if (await record.isVisible().catch(() => false)) {
    const tick = record.getByLabel(rlt.t("ai.consent.cli.check"));
    if (await tick.count()) await tick.check();
    await rlt.btn("ask.consent.ok", record).click();
  }
  await expect(rlt.btn("ask.chip.summary")).toBeEnabled();
  await rlt.page.getByRole("textbox", { name: rlt.t("ask.input") }).fill("Hello");
  await rlt.btn("common.send").click();
  await expect(popup(rlt).locator(".msg.assistant")).toBeVisible();
}

for (const loc of ["en", "pt-PT"] as const) {
  test.describe(`Ket dong y tai lieu (${loc})`, () => {
    for (const size of [{ width: 1100, height: 760 }, { width: 640, height: 480 }]) {
      test(`Gemini chua dong y, cuoc chat da co, tai len lan dau (${size.width}x${size.height}): hop Agree hien, bam thi tai lieu tu dinh kem`, async ({ page, rlt }) => {
        await page.setViewportSize(size);
        await openChat(rlt, "gemini", { locale: loc });
        await fileInput(rlt).setInputFiles([PDF]);
        // Hop dong y hien NGAY, nam tron trong cua so, chua co tep nao duoc gui di.
        await expect(box(rlt)).toBeVisible();
        await expect(box(rlt)).toContainText(rlt.t("ai.consent.doc.title", { provider: rlt.t("ai.provider.gemini") }));
        await expect(rlt.btn("ask.consent.ok", box(rlt))).toBeInViewport({ ratio: 1 });
        expect(await imports(rlt)).toEqual([]);
        await expect(page.getByTestId("doc-line")).toContainText(rlt.t("ask.doc.waiting")); // dong tai lieu o trang thai cho dong y
        await expect(page.getByTestId("doc-row-err")).toHaveCount(0);
        await rlt.btn("ask.consent.ok", box(rlt)).click();
        await expect(box(rlt)).toHaveCount(0);
        await expect(page.getByTestId("doc-line")).toBeVisible();
        await expect.poll(async () => (await imports(rlt)).length).toBe(1);
        const imp = await imports(rlt);
        expect(imp.length).toBe(1);
        expect(imp[0].name).toBe("en_text.pdf");
        expect(imp[0].conversation_id).toBe(1);
        expect((await rlt.calls("ai_doc_accept_consent")).map(c => c.args.provider)).toEqual(["gemini"]);
        expect(await rlt.unhandled()).toEqual([]);
      });
    }

    test("Codex CLI chua dong y: hop dong y co o tick rui ro CLI, khong tick thi Agree bi khoa, tick roi Agree thi tai lieu dinh kem", async ({ page, rlt }) => {
      await page.setViewportSize({ width: 640, height: 480 });
      await openChat(rlt, "codex_cli", { locale: loc });
      await fileInput(rlt).setInputFiles([PDF]);
      await expect(box(rlt)).toBeVisible();
      await expect(box(rlt)).toContainText(rlt.t("ai.consent.doc.title", { provider: rlt.t("ai.provider.codexcli") }));
      const agree = rlt.btn("ask.consent.ok", box(rlt));
      await expect(agree).toBeDisabled();
      await box(rlt).getByLabel(rlt.t("ai.consent.cli.check")).check();
      await expect(agree).toBeEnabled();
      await expect(agree).toBeInViewport({ ratio: 1 });
      expect(await imports(rlt)).toEqual([]);
      await agree.click();
      await expect(page.getByTestId("doc-line")).toBeVisible();
      await expect.poll(async () => (await imports(rlt)).length).toBe(1);
      expect((await imports(rlt))[0].conversation_id).toBe(1);
      // Dong y rieng tung nha cung cap: chi Codex CLI, khong dong y ho nha khac.
      expect((await rlt.calls("ai_doc_accept_consent")).map(c => c.args.provider)).toEqual(["codex_cli"]);
    });

    test("nut Add trong Saved documents (cuoc chat da co, chua dong y): hop dong y hien, bam Agree thi tai lieu duoc gan", async ({ page, rlt }) => {
      await page.setViewportSize({ width: 640, height: 480 });
      await openChat(rlt, "gemini", { locale: loc });
      await page.evaluate(() => (window as any).__rlt.addLibDoc("saved.pdf"));
      // Lan dau bam kep giay: hop Agree hien ngay (chua mo menu); bam Agree thi menu moi mo.
      await rlt.btn("ask.doc.attach").click();
      await expect(box(rlt)).toBeVisible();
      await rlt.btn("ask.consent.ok", box(rlt)).click();
      await expect(box(rlt)).toHaveCount(0);
      await page.getByRole("menuitem", { name: new RegExp("^" + rlt.t("ask.doc.menu.saved", { n: 1 }).replace(/[()]/g, "\\$&")) }).click();
      const lib = page.getByTestId("doc-library");
      await lib.getByTestId("lib-row").first().getByRole("button", { name: rlt.t("ask.doc.lib.add") }).click();
      await expect(box(rlt)).toHaveCount(0);
      await rlt.btn("ask.doc.lib.back", lib).click();
      await expect(page.getByTestId("doc-line")).toBeVisible();
      await page.getByTestId("doc-line").click();
      await expect(page.getByTestId("doc-tray")).toContainText("saved.pdf");
      expect((await rlt.calls("ai_doc_attach")).map(c => c.args)).toContainEqual({ conversationId: 1, documentId: 1 });
    });
  });
}

test("Cancel o hop dong y: bo viec dinh kem dang cho, khong gui gi, khong dong y", async ({ page, rlt }) => {
  await openChat(rlt, "gemini");
  await fileInput(rlt).setInputFiles([PDF]);
  await expect(box(rlt)).toBeVisible();
  await rlt.btn("common.cancel", box(rlt)).click();
  await expect(box(rlt)).toHaveCount(0);
  expect(await imports(rlt)).toEqual([]);
  expect(await rlt.calls("ai_doc_accept_consent")).toEqual([]);
  await expect(rlt.btn("ask.chip.summary")).toBeEnabled();
});

test("cuoc chat chua co (chat moi): cung hoi dong y truoc khi nhap tai lieu", async ({ page, rlt }) => {
  await rlt.open({ aiKeys: { gemini: true, openai: true } });
  await askBtn(rlt).click();
  await rlt.btn("ask.consent.ok").click();
  await fileInput(rlt).setInputFiles([PDF]);
  await expect(box(rlt)).toBeVisible();
  expect(await imports(rlt)).toEqual([]);
  await rlt.btn("ask.consent.ok", box(rlt)).click();
  await expect(page.getByTestId("doc-line")).toBeVisible();
  await expect.poll(async () => (await imports(rlt)).length).toBe(1);
  expect((await imports(rlt))[0].conversation_id).toBeNull();
});

test("endpoint tuong thich tren may nay (loopback) khong bi hoi dong y tai lieu", async ({ page, rlt }) => {
  await openChat(rlt, "compat");
  await fileInput(rlt).setInputFiles([PDF]);
  await expect(page.getByTestId("doc-line")).toBeVisible();
  await expect(box(rlt)).toHaveCount(0);
  await expect.poll(async () => (await imports(rlt)).length).toBe(1);
  expect((await imports(rlt))[0].conversation_id).toBe(1);
  expect(await rlt.calls("ai_doc_accept_consent")).toEqual([]);
});

test("da dong y tu truoc (Cai dat): tai len khong hoi lai", async ({ page, rlt }) => {
  await openChat(rlt, "gemini", { aiDocConsent: { gemini: true } });
  await fileInput(rlt).setInputFiles([PDF]);
  await expect(page.getByTestId("doc-line")).toBeVisible();
  await expect(box(rlt)).toHaveCount(0);
});
