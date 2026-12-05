// Tai lieu trong Hoi AI (ADR-21, T-D11): dinh kem PDF, PPTX, DOCX that (cac tep mau cua rlt-docs), hoi, thay chip trich dan,
// hop dong y rieng theo nha cung cap, xem truoc, thu vien, loi tung dong, va khay nam trong chieu cao 430 px cua popup.
// Lop Tauri la gia (tauri-mock.ts): lenh `ai_doc_import` nhan THAN NHI PHAN tho nen test kiem duoc byte dau cua tep that da duoc gui.
import { resolve } from "node:path";
import { test, expect, type Rlt } from "./fixtures.ts";

const FIX = resolve(import.meta.dirname, "../../crates/rlt-docs/tests/fixtures");
const PDF = resolve(FIX, "en_text.pdf");
const DOCX = resolve(FIX, "vi_report.docx");
const PPTX = resolve(FIX, "vi_deck.pptx");
const withAi = { aiKeys: { gemini: true, openai: true } };

const askBtn = (rlt: Rlt) => rlt.page.getByTestId("ask-fab"); // chi con nut noi o goc duoi phai (nut Hoi AI o thanh tren da bo)
const popup = (rlt: Rlt) => rlt.page.getByRole("region", { name: rlt.t("ask.input") });

/** Mo popup va dong y gui ban ghi (lan dau). `docConsent`: da dong y gui TAI LIEU tu truoc (mac dinh co; false = phai bam o hop dong y). */
async function openAsk(rlt: Rlt, docConsent = true) {
  await rlt.open({ ...withAi, aiDocConsent: docConsent ? { gemini: true, openai: true } : {} });
  await askBtn(rlt).click();
  await expect(popup(rlt)).toBeVisible();
  await rlt.btn("ask.consent.ok").click();
  await expect(rlt.btn("ask.chip.summary")).toBeEnabled();
}
/** Danh sach tai lieu day du mac dinh AN (dong +N); mo bang cach bam dong tai lieu. */
async function openTray(rlt: Rlt) {
  const tray = rlt.page.getByTestId("doc-tray");
  if (!(await tray.isVisible())) await rlt.page.getByTestId("doc-line").click();
  await expect(tray).toBeVisible();
}
const fileInput = (rlt: Rlt) => rlt.page.getByTestId("doc-file-input");
const imports = (rlt: Rlt) => rlt.page.evaluate(() => (window as any).__rlt.docImports ?? []);

test.describe("Hoi AI kem tai lieu", () => {
  test("dinh kem PDF, PPTX, DOCX that: khay 3 dong, hop dong y dung nha cung cap, hoi, chip trich dan, xem truoc", async ({ page, rlt }) => {
    await openAsk(rlt, false);
    await fileInput(rlt).setInputFiles([PDF, PPTX, DOCX]);
    // Chua dong y gui tai lieu: hop dong y hien NGAY, chua tep nao duoc nhap; bam Dong y thi ca 3 tep tu vao khay.
    await expect(page.getByTestId("doc-consent")).toBeVisible();
    await expect(page.getByTestId("doc-consent")).toContainText(rlt.t("ai.consent.doc.title", { provider: rlt.t("ai.provider.gemini") }));
    await expect(rlt.btn("ask.chip.summary")).toBeDisabled();
    expect(await imports(rlt)).toEqual([]);
    await rlt.btn("ask.consent.ok", page.getByTestId("doc-consent")).click();
    // Mac dinh chi hien MOT dong tom tat + chip +2; danh sach day du an cho den khi bam dong.
    await expect(page.getByTestId("doc-line")).toBeVisible();
    await expect(page.getByTestId("doc-more")).toHaveText("+2");
    await expect(page.getByTestId("doc-tray")).toHaveCount(0);
    await openTray(rlt);
    await expect(page.getByTestId("doc-row")).toHaveCount(3);
    await expect(page.getByTestId("doc-tray")).toContainText("en_text.pdf");
    await expect(page.getByTestId("doc-tray")).toContainText("vi_deck.pptx");
    await expect(page.getByTestId("doc-tray")).toContainText("vi_report.docx");

    // Byte dau that cua ba tep di qua IPC dang nhi phan: PDF "%PDF", PPTX/DOCX la zip "PK".
    const imp = await imports(rlt);
    expect(imp.map((i: any) => i.name)).toEqual(["en_text.pdf", "vi_deck.pptx", "vi_report.docx"]);
    expect(imp[0].magic).toBe("%PDF");
    expect(imp[1].magic.startsWith("PK")).toBe(true);
    expect(imp[2].magic.startsWith("PK")).toBe(true);
    expect(imp.every((i: any) => i.bytes > 100 && i.conversation_id === null)).toBe(true);

    // Da dong y: hop dong y het; cau "tai lieu duoc gui toi Gemini" nam trong nut (i).
    await expect(page.getByTestId("doc-consent")).toHaveCount(0);
    await page.keyboard.press("Escape");
    await expect(page.getByTestId("doc-tray")).toHaveCount(0);
    await page.getByTestId("ask-info").click();
    await expect(page.getByTestId("ask-info-pop")).toContainText(rlt.t("ask.doc.privacy", { provider: rlt.t("ai.provider.gemini") }));
    await page.keyboard.press("Escape");
    await expect(page.getByTestId("ask-info-pop")).toHaveCount(0);
    await expect(rlt.btn("ask.chip.summary")).toBeEnabled();

    await page.getByRole("textbox", { name: rlt.t("ask.input") }).fill("What do the documents say?");
    await rlt.btn("common.send").click();
    await expect.poll(async () => page.evaluate(() => (window as any).__rlt.aiAsks?.at(-1)?.attach_document_ids)).toEqual([1, 2, 3]);

    // Ba chip trich dan (trang, slide, tieu de). Nhan khong co that, lien ket va anh markdown KHONG thanh chip/lien ket/anh.
    const chips = popup(rlt).locator(".cite");
    await expect(chips).toHaveCount(3);
    await expect(chips.nth(0)).toHaveText("D1 p.1");
    await expect(chips.nth(1)).toHaveText("D2 slide 2");
    await expect(chips.nth(2)).toHaveText("D3 §Intro");
    const bubble = popup(rlt).locator(".msg.assistant .bub");
    await expect(bubble).toContainText("[D9 p.1]");
    await expect(bubble).toContainText("http://evil.example");
    await expect(popup(rlt).locator("img, a")).toHaveCount(0);
    await expect(page.getByTestId("doc-used")).toContainText(rlt.t("ask.doc.used.other", { n: 3 }));
    await expect(page.getByTestId("doc-used")).toContainText(rlt.t("ask.doc.trunc"));

    // Chip mo xem truoc dung tai lieu, dang van ban thuan.
    await chips.nth(1).click();
    const dlg = page.getByRole("dialog", { name: rlt.t("ask.doc.prev.title") });
    await expect(dlg).toBeVisible();
    await expect(dlg).toContainText("vi_deck.pptx");
    await expect(page.getByTestId("doc-preview-text")).toContainText("PREVIEW vi_deck.pptx part 2");
    expect(await page.evaluate(() => (window as any).__rlt.calls.filter((c: any) => c.cmd === "ai_doc_preview").at(0)?.args.anchor)).toBe("s:2");
    await page.keyboard.press("Escape");
    await expect(dlg).toHaveCount(0);
    expect(await rlt.unhandled()).toEqual([]);
  });

  test("hop dong y tai lieu theo nha cung cap: doi sang OpenAI thi hoi lai dung ten OpenAI", async ({ page, rlt }) => {
    await openAsk(rlt, false);
    await fileInput(rlt).setInputFiles([PDF]);
    await expect(page.getByTestId("doc-consent")).toContainText(rlt.t("ai.provider.gemini"));
    await rlt.btn("ask.consent.ok", page.getByTestId("doc-consent")).click();
    await expect(page.getByTestId("doc-consent")).toHaveCount(0);
    await page.getByLabel(rlt.t("ask.model.pick")).selectOption("openai");
    // OpenAI chua dong y gui ban ghi: hop dong y ban ghi hien truoc, roi moi toi hop tai lieu.
    await rlt.btn("ask.consent.ok").click();
    const box = page.getByTestId("doc-consent");
    await expect(box).toContainText(rlt.t("ai.provider.openai"));
    await expect(box).not.toContainText(rlt.t("ai.provider.gemini"));
  });

  test("loi tung dong: dinh dang la, tep quet (khong co chu), tep khoa mat khau; bo qua dong loi", async ({ page, rlt }) => {
    await openAsk(rlt);
    const buf = Buffer.from("%PDF-1.4 x");
    await fileInput(rlt).setInputFiles([
      { name: "notes.txt", mimeType: "text/plain", buffer: Buffer.from("hello") },
      { name: "scan.pdf", mimeType: "application/pdf", buffer: buf },
      { name: "locked.pdf", mimeType: "application/pdf", buffer: buf },
      { name: "broken.docx", mimeType: "application/zip", buffer: Buffer.from("PK\u0003\u0004") },
    ]);
    const errs = page.getByTestId("doc-row-err");
    await expect(errs).toHaveCount(4);
    await expect(errs.nth(0)).toContainText(rlt.t("ask.doc.err.type"));
    await expect(errs.nth(1)).toContainText(rlt.t("ai.err.doc.empty"));
    await expect(errs.nth(2)).toContainText(rlt.t("ai.err.doc.encrypted"));
    await expect(errs.nth(3)).toContainText(rlt.t("ai.err.doc.corrupt"));
    // Chi 3 dong gui len backend (tep .txt bi chan o giao dien, khong goi lenh).
    expect((await imports(rlt)).length).toBe(0);
    await rlt.btn("ask.doc.dismiss", errs.first()).click();
    await expect(errs).toHaveCount(3);
    // Khong co tai lieu nao vao khay, nen khong co dong tai lieu va khong hoi dong y tai lieu.
    await expect(page.getByTestId("doc-line")).toHaveCount(0);
    await expect(page.getByTestId("doc-consent")).toHaveCount(0);
  });

  test("toi da 5 tai lieu, go mot tai lieu khoi cuoc chat, thu vien da luu them lai va xoa co xac nhan", async ({ page, rlt }) => {
    await openAsk(rlt);
    const mk = (n: number) => ({ name: `doc${n}.pdf`, mimeType: "application/pdf", buffer: Buffer.from(`%PDF-1.4 ${n} ${"x".repeat(n)}`) });
    await fileInput(rlt).setInputFiles([1, 2, 3, 4, 5].map(mk));
    await expect(page.getByTestId("doc-more")).toHaveText("+4");
    await fileInput(rlt).setInputFiles([mk(6)]);
    await expect(page.getByTestId("doc-row-err")).toContainText(rlt.t("ask.doc.err.max", { n: 5 }));
    await openTray(rlt);
    await expect(page.getByTestId("doc-row")).toHaveCount(5);

    // Danh sach 5 dong la popover phu len khung chat: nam trong popup, khong day o nhap ra ngoai.
    const pop = await page.getByTestId("ask-popup").boundingBox();
    const tray = await page.getByTestId("doc-tray").boundingBox();
    const ta = await page.getByRole("textbox", { name: rlt.t("ask.input") }).boundingBox();
    expect(pop && tray && ta).toBeTruthy();
    expect(pop!.height).toBeLessThanOrEqual(430 + 1);
    expect(tray!.y).toBeGreaterThanOrEqual(pop!.y);
    expect(tray!.y + tray!.height).toBeLessThanOrEqual(ta!.y + 1);
    expect(ta!.y + ta!.height).toBeLessThanOrEqual(pop!.y + pop!.height + 1);

    // Go doc1: chua co cuoc chat nen chi bo khoi khay (khong goi ai_doc_detach).
    await page.getByTestId("doc-tray").getByRole("button", { name: /^Remove / }).first().click();
    await expect(page.getByTestId("doc-row")).toHaveCount(4);
    expect((await rlt.calls("ai_doc_detach")).length).toBe(0);
    await page.keyboard.press("Escape");

    // Thu vien: doc1 con luu, them lai duoc; xoa can xac nhan.
    await rlt.btn("ask.doc.attach").click();
    await page.getByRole("menuitem", { name: new RegExp("^" + rlt.t("ask.doc.menu.saved", { n: 5 }).replace(/[()]/g, "\\$&")) }).click();
    const lib = page.getByTestId("doc-library");
    await expect(lib.getByTestId("lib-row")).toHaveCount(5);
    await lib.getByTestId("lib-row").first().getByRole("button", { name: rlt.t("ask.doc.lib.add") }).click();
    await rlt.btn("ask.doc.lib.back", lib).click();
    await expect(page.getByTestId("doc-more")).toHaveText("+4");
    await openTray(rlt);
    await expect(page.getByTestId("doc-row")).toHaveCount(5);
    await page.keyboard.press("Escape");
    await rlt.btn("ask.doc.attach").click();
    await page.getByRole("menuitem").nth(1).click();
    await lib.getByTestId("lib-row").nth(1).getByRole("button", { name: rlt.t("ask.doc.lib.delete") }).click();
    await expect(lib.getByRole("alertdialog")).toContainText(rlt.t("ask.doc.lib.confirm.title"));
    await lib.getByRole("alertdialog").getByRole("button", { name: rlt.t("ask.doc.lib.confirm.yes"), exact: true }).click();
    await expect(lib.getByTestId("lib-row")).toHaveCount(4);
    expect((await rlt.calls("ai_doc_delete")).length).toBe(1);
  });

  test("cuoc chat da co: nhap kem conversation_id va go thi goi ai_doc_detach", async ({ page, rlt }) => {
    await openAsk(rlt);
    await page.getByRole("textbox", { name: rlt.t("ask.input") }).fill("Hello");
    await rlt.btn("common.send").click();
    await expect(popup(rlt).locator(".msg.assistant")).toBeVisible();
    await fileInput(rlt).setInputFiles([DOCX]);
    await expect(page.getByTestId("doc-line")).toBeVisible();
    expect((await imports(rlt))[0].conversation_id).toBe(1);
    await openTray(rlt);
    await expect(page.getByTestId("doc-row")).toHaveCount(1);
    await page.getByTestId("doc-tray").getByRole("button", { name: /^Remove / }).first().click();
    await expect(page.getByTestId("doc-line")).toHaveCount(0);
    const d = await rlt.calls("ai_doc_detach");
    expect(d.length).toBe(1);
    expect(d[0].args).toEqual({ conversationId: 1, documentId: 1 });
  });

  test("cai dat Tai lieu AI: dung luong, thu hoi dong y, luu gioi han ky tu", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await rlt.nav("nav.settings").click();
    await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t("set.tab.translate") }).click();
    const card = page.getByTestId("doc-settings");
    await expect(card).toBeVisible();
    await expect(card).toContainText(rlt.t("set.doc.title"));
    const input = card.getByRole("spinbutton", { name: rlt.t("set.doc.chars") });
    await expect(input).toHaveValue("40000");
    await input.fill("60000");
    await page.getByRole("button", { name: rlt.t("ai.settings.save"), exact: true }).click();
    await expect.poll(async () => (await rlt.calls("ai_save_settings")).at(-1)?.args.input.doc_context_max_chars).toBe(60000);
    await expect(card).toContainText(rlt.t("set.doc.consent.off"));
  });
});
