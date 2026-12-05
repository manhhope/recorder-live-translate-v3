// Cac loi vao Hoi AI (M3-loi-vao, doi sang ADR-22): nut noi o man Ghi (dang ghi va sau khi ghi), chat trong chi tiet bien ban,
// thanh ben, deeplink, va truong hop chua co khoa AI. Cua so chinh chi goi ask_ai_toggle / bao muc tieu (ask_target_set);
// cuoc tro chuyen nam o cua so noi (trang ask-ai.html, Rlt.openAsk). Lop Tauri la gia (tauri-mock.ts).
import { test, expect, esc, type Rlt } from "./fixtures.ts";

const withAi = { aiKeys: { gemini: true, openai: false } };

/** Dong y gui du lieu cho nha cung cap (lan dau), roi cac chip moi bam duoc. */
async function agree(rlt: Rlt) {
  await rlt.btn("ask.consent.ok").click();
  await expect(rlt.btn("ask.chip.summary")).toBeEnabled();
}
const askBtn = (rlt: Rlt) => rlt.page.getByTestId("ask-fab"); // chi con nut noi o goc duoi phai (nut Hoi AI o thanh tren da bo)
const chatRegion = (rlt: Rlt) => rlt.page.getByRole("region", { name: rlt.t("ask.input") });
const lastTarget = async (rlt: Rlt) => (await rlt.calls("ask_target_set")).at(-1)?.args.sessionId;
const lastAsked = (rlt: Rlt) => rlt.page.evaluate(() => (window as any).__rlt.aiAsks?.at(-1)?.session_id);

test.describe("Loi vao Hoi AI", () => {
  test("man Ghi: nut noi hien luc nghi va luc dang ghi; luc dang ghi muc tieu la dung phien dang chay", async ({ rlt }) => {
    await rlt.open(withAi);
    await expect(askBtn(rlt)).toBeVisible();
    await expect(askBtn(rlt)).toBeEnabled();

    await rlt.startRecording();
    await expect(askBtn(rlt)).toBeVisible();
    await expect.poll(() => lastTarget(rlt)).toBe("sess-live");
    await askBtn(rlt).click();
    await expect.poll(async () => (await rlt.calls("ask_ai_toggle")).length).toBe(1);
    await expect(chatRegion(rlt)).toHaveCount(0); // cuoc tro chuyen o cua so noi, khong o cua so chinh
  });

  test("cua so noi: hoi phien dang ghi (sess-live) thi chip Explain gui dung phien do", async ({ page, rlt }) => {
    await rlt.openAsk(withAi, "sess-live");
    await agree(rlt);
    await rlt.btn("ask.chip.explain").click();
    await expect.poll(() => lastAsked(rlt)).toBe("sess-live");
  });

  test("man Ghi: sau khi ghi xong nut Hoi AI van con va muc tieu la phien vua ghi; cua so noi hoi dung phien do", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await rlt.startRecording();
    await rlt.btn("tool.stop").click();
    await expect(rlt.btn("tool.start")).toBeVisible();
    await expect(askBtn(rlt)).toBeVisible();
    await expect.poll(() => lastTarget(rlt)).toBe("sess-live");
    await askBtn(rlt).click();
    await expect.poll(async () => (await rlt.calls("ask_ai_toggle")).length).toBe(1);
  });

  test("cua so noi sau khi ghi: chip Summarise hoi dung phien vua ghi", async ({ page, rlt }) => {
    await rlt.openAsk(withAi, "sess-live");
    await agree(rlt);
    await rlt.btn("ask.chip.summary").click();
    await expect.poll(() => lastAsked(rlt)).toBe("sess-live");
  });

  test("man Ghi chua tung ghi: muc tieu la bien ban moi nhat, man Ghi van o do; cua so noi hoi dung bien ban do", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await expect.poll(() => lastTarget(rlt)).toBe("s-weekly");
    await askBtn(rlt).click();
    await expect(rlt.nav("nav.record")).toHaveAttribute("aria-current", "page");
    await expect.poll(async () => (await rlt.calls("ask_ai_toggle")).length).toBe(1);
  });

  test("cua so noi (bien ban moi nhat): chip Summarise hoi dung bien ban", async ({ page, rlt }) => {
    await rlt.openAsk(withAi, "s-weekly");
    await expect(chatRegion(rlt)).toBeVisible();
    await agree(rlt);
    await rlt.btn("ask.chip.summary").click();
    await expect.poll(() => lastAsked(rlt)).toBe("s-weekly");
  });

  test("chi tiet bien ban: xem bien ban thi cua so chinh khong co chat va muc tieu la bien ban do", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await rlt.nav("nav.sessions").click();
    await page.locator(".sesrow button").first().click();
    await expect(chatRegion(rlt)).toHaveCount(0);
    await expect.poll(() => lastTarget(rlt)).toBe("s-weekly");
  });

  test("cua so noi: chat nhieu luot gan bien ban, co chip Explain, Summarise, Action items", async ({ page, rlt }) => {
    await rlt.openAsk(withAi, "s-weekly");
    const chat = chatRegion(rlt);
    await expect(chat).toBeVisible();
    for (const k of ["ask.chip.explain", "ask.chip.summary", "ask.chip.todo"]) await expect(rlt.btn(k, chat)).toBeVisible();
    await agree(rlt);

    const box = chat.getByRole("textbox", { name: rlt.t("ask.input") });
    await box.fill("What ships on Friday?");
    await rlt.btn("common.send", chat).click();
    await expect(chat.locator(".msg.assistant").last()).toContainText("turn 1");
    await box.fill("And who owns it?");
    await rlt.btn("common.send", chat).click();
    await expect(chat.locator(".msg.assistant").last()).toContainText("turn 2");
    await rlt.btn("ask.chip.todo", chat).click();
    await expect(chat.locator(".msg.assistant")).toHaveCount(3);

    const asks = await page.evaluate(() => (window as any).__rlt.aiAsks);
    expect(asks.map((a: any) => a.session_id)).toEqual(["s-weekly", "s-weekly", "s-weekly"]);
    expect(asks[1].conversation_id).toBe(1); // luot 2 cung mot cuoc tro chuyen
    expect(asks[2].chip).toBe("action_items");
  });

  test("thanh ben khong con muc Hoi AI; chi nut noi goi ask_ai_toggle va khong doi man hinh", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await expect(rlt.page.getByRole("navigation", { name: rlt.t("nav.tools") }).getByRole("button", { name: rlt.t("set.sc.a.askai"), exact: true })).toHaveCount(0);
    await askBtn(rlt).click();
    await expect(rlt.nav("nav.record")).toHaveAttribute("aria-current", "page");
    await expect.poll(async () => (await rlt.calls("ask_ai_toggle")).length).toBe(1);
    await expect(askBtn(rlt)).toBeVisible(); // cua so noi la cua so rieng: nut khong an
  });

  test("deeplink: shell://deeplink {action: settings, tab} mo Cai dat dung muc; hanh dong khac (ask_ai) cua so chinh bo qua", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await expect.poll(async () => (await rlt.calls("plugin:event|listen")).map(c => c.args.event)).toContain("shell://deeplink");
    await page.evaluate(() => (window as any).__rlt.emitEvent("shell://deeplink", { action: "ask_ai" }));
    await expect(rlt.nav("nav.record")).toHaveAttribute("aria-current", "page"); // phim tat Hoi AI mo cua so o Rust, khong doi man chinh
    await expect(page.getByTestId("ask-popup")).toHaveCount(0);
    await page.evaluate(() => (window as any).__rlt.emitEvent("shell://deeplink", { action: "settings", tab: "general" }));
    await expect(rlt.nav("nav.settings")).toHaveAttribute("aria-current", "page");
    await expect(page.getByRole("button", { name: new RegExp("^" + esc(rlt.t("set.tab.general"))) })).toHaveAttribute("aria-current", "page");
    // Muc khong hop le: roi ve Dich va AI.
    await page.evaluate(() => (window as any).__rlt.emitEvent("shell://deeplink", { action: "settings", tab: "nope" }));
    await expect(page.getByRole("button", { name: new RegExp("^" + esc(rlt.t("set.tab.translate"))) })).toHaveAttribute("aria-current", "page");
  });

  test("chua co khoa AI: huong dan ro, o nhap bi khoa; nut nhay toi Cai dat goi ask_ai_open_settings (cua so chinh mo muc Dich va AI)", async ({ page, rlt }) => {
    await rlt.openAsk({ aiKeys: { gemini: false, openai: false } }, "s-weekly");
    const chat = chatRegion(rlt);
    await expect(chat.getByText(rlt.t("ask.nocfg.title"))).toBeVisible();
    await expect(chat.getByText(rlt.t("ask.nocfg.hint"))).toBeVisible();
    await expect(chat.getByRole("textbox", { name: rlt.t("ask.input") })).toBeDisabled();
    await expect(chat.getByRole("textbox", { name: rlt.t("ask.input") })).toHaveAttribute("placeholder", rlt.t("ask.pop.nokey.input"));
    await rlt.btn("ask.open.ai", chat).click();
    await expect.poll(async () => (await rlt.calls("ask_ai_open_settings")).length).toBe(1);
  });

  test("chua co khoa AI (cua so chinh): Rust phat deeplink settings/translate thi Cai dat mo muc Dich va AI", async ({ page, rlt }) => {
    await rlt.open();
    await page.evaluate(() => (window as any).__rlt.emitEvent("shell://deeplink", { action: "settings", tab: "translate" }));
    await expect(rlt.nav("nav.settings")).toHaveAttribute("aria-current", "page");
    await expect(page.getByRole("button", { name: new RegExp("^" + esc(rlt.t("set.tab.translate"))) })).toHaveAttribute("aria-current", "page");
    await expect(page.getByRole("heading", { name: rlt.t("set.tab.translate") })).toBeVisible();
  });

  test("chua co bien ban nao: cua so chinh bao muc tieu rong; cua so noi bao mo mot bien ban truoc, dong duoc", async ({ page, rlt }) => {
    await rlt.open({ sessions: [], details: {} });
    await expect.poll(async () => (await rlt.calls("ask_target_set")).length).toBeGreaterThan(0);
    expect(await lastTarget(rlt)).toBeNull();
  });

  test("cua so noi khi chua co bien ban nao: noi ro, co nut dong", async ({ page, rlt }) => {
    await rlt.openAsk({ sessions: [], details: {} }, null);
    await expect(page.getByTestId("ask-window")).toContainText(rlt.t("ai.no.session"));
    await page.getByTestId("ask-close").click();
    await expect.poll(async () => (await rlt.calls("ask_ai_hide")).length).toBe(1);
  });

  test("pt-PT: nut noi va cua so noi dung chuoi tieng Bo Dao Nha, khong co khoa i18n thieu", async ({ page, rlt }) => {
    await rlt.open({ ...withAi, locale: "pt-PT" });
    await expect(askBtn(rlt)).toHaveAccessibleName(rlt.t("ask.fab.open"));
  });

  test("pt-PT: cua so noi co chip dung chuoi tieng Bo Dao Nha", async ({ page, rlt }) => {
    await rlt.openAsk({ ...withAi, locale: "pt-PT" });
    await expect(page.getByRole("button", { name: rlt.t("ask.chip.todo") })).toBeVisible();
  });
});
