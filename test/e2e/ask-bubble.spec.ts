// Nut Hoi AI noi (o goc cua so chinh) + cua so Hoi AI noi (ADR-22, thay popup ADR-19). Lop Tauri la gia (tauri-mock.ts).
// Cua so chinh: nut noi CHI goi `ask_ai_toggle`, bao muc tieu bang `ask_target_set`, khong con popup trong cua so chinh.
// Cua so noi: trang `ask-ai.html` (Rlt.openAsk), Esc/nut dong goi `ask_ai_hide`, khong con thu nho thanh vien thuoc.
// Dieu kien xong cu (giu): luc dang ghi, bam nut khong lam mat dong ho va cac dong chu; Esc dong dung mot lop.
import { test, expect, type Rlt } from "./fixtures.ts";

const withAi = { aiKeys: { gemini: true, openai: false } };
const fab = (rlt: Rlt) => rlt.page.getByTestId("ask-fab");
const pop = (rlt: Rlt) => rlt.page.getByTestId("ask-popup");
const clock = (rlt: Rlt) => rlt.page.locator(".tm");
const secs = async (rlt: Rlt) => {
  const [h, m, s] = (await clock(rlt).innerText()).split(":").map(Number);
  return h * 3600 + m * 60 + s;
};
const lastTarget = async (rlt: Rlt) => (await rlt.calls("ask_target_set")).at(-1)?.args.sessionId;
const hides = async (rlt: Rlt) => (await rlt.calls("ask_ai_hide")).length;
const box = (rlt: Rlt) => rlt.page.getByRole("textbox", { name: rlt.t("ask.input") });

test.describe("Nut noi Hoi AI o cua so chinh", () => {
  test("nut noi hien o man Ghi, bam chi goi ask_ai_toggle (khong mo popup trong cua so); ten truy cap, kich thuoc, z-index dung mockup", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await expect(fab(rlt)).toBeVisible();
    await expect(fab(rlt)).toHaveAccessibleName(rlt.t("ask.fab.open"));
    expect(await fab(rlt).evaluate(e => { const b = e.getBoundingClientRect(); return [Math.round(b.width), Math.round(b.height)]; })).toEqual([44, 44]);
    expect(await fab(rlt).evaluate(e => getComputedStyle(e.parentElement!).zIndex)).toBe("38");
    expect(await rlt.calls("ask_ai_toggle")).toHaveLength(0);

    await fab(rlt).click();
    await expect.poll(async () => (await rlt.calls("ask_ai_toggle")).length).toBe(1);
    await expect(pop(rlt)).toHaveCount(0);
    await expect(fab(rlt)).toBeVisible(); // nut khong an di: cua so noi la cua so rieng
    await expect(rlt.nav("nav.record")).toHaveAttribute("aria-current", "page");
    await fab(rlt).click();
    await expect.poll(async () => (await rlt.calls("ask_ai_toggle")).length).toBe(2); // bam lai = tat (Rust quyet dinh bat/tat)
  });

  test("nut noi khong de len thanh trang thai .foot o man Ghi", async ({ page, rlt }) => {
    await rlt.open(withAi);
    const foot = await page.locator(".main .foot").boundingBox();
    expect(foot).not.toBeNull();
    const f = (await fab(rlt).boundingBox())!;
    expect(f.y + f.height).toBeLessThanOrEqual(foot!.y);
  });

  test("cua so nho nhat 720x520: nut noi nam tron trong cua so, khong de len .foot", async ({ page, rlt }) => {
    await page.setViewportSize({ width: 720, height: 520 });
    await rlt.open(withAi);
    const foot = (await page.locator(".main .foot").boundingBox())!;
    const f = (await fab(rlt).boundingBox())!;
    expect(f.x).toBeGreaterThanOrEqual(0);
    expect(f.x + f.width).toBeLessThanOrEqual(720);
    expect(f.y + f.height).toBeLessThanOrEqual(foot.y);
  });

  test("Esc o cua so chinh khi khong co lop nao: khong lam gi va khong goi ask_ai_hide", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await page.keyboard.press("Escape");
    await expect(rlt.btn("tool.start")).toBeVisible();
    expect(await hides(rlt)).toBe(0);
  });

  test("dang ghi: bam nut noi khong mat dong ho va cac dong chu; muc tieu la phien dang ghi", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await rlt.startRecording();
    await rlt.emit(rlt.line(1, 1, "First sentence here", "Primeira frase aqui"));
    await rlt.emit(rlt.line(2, 2, "Second sentence here", "Segunda frase aqui"));
    const rows = page.locator(".ln:not(.live)");
    await expect(rows).toHaveCount(2);
    await expect.poll(() => secs(rlt)).toBeGreaterThanOrEqual(1);

    const before = await secs(rlt);
    await fab(rlt).click();
    await expect.poll(async () => (await rlt.calls("ask_ai_toggle")).length).toBe(1);
    await expect(rows).toHaveCount(2);
    await expect.poll(() => secs(rlt)).toBeGreaterThan(before); // dong ho van chay
    await expect(page.getByText("Primeira frase aqui")).toBeVisible();
    await expect(rlt.btn("tool.stop")).toBeVisible();
    // Cua so noi se hoi dung phien dang ghi (nhap muc tieu cho Rust).
    await expect.poll(() => lastTarget(rlt)).toBe("sess-live");
  });

  test("dang ghi: roi man Ghi sang Phien roi quay lai van con dong chu va dong ho (T-P7)", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await rlt.startRecording();
    await rlt.emit(rlt.line(1, 1, "Kept sentence", "Frase mantida"));
    await expect(page.locator(".tr").getByText("Frase mantida")).toBeVisible();
    const before = await secs(rlt);
    await rlt.nav("nav.sessions").click();
    await expect(page.getByRole("button", { name: new RegExp("^" + rlt.t("ses.back")) }).or(page.locator(".sesrow").first())).toBeVisible();
    // Dong chu moi den luc Ghi khong con tren man: van phai vao store.
    await rlt.emit(rlt.line(2, 2, "Arrived while away", "Chegou enquanto fora"));
    await page.waitForTimeout(2100);
    await rlt.nav("nav.record").click();
    await expect(page.locator(".tr").getByText("Frase mantida")).toBeVisible();
    await expect(page.locator(".tr").getByText("Chegou enquanto fora")).toBeVisible();
    await expect(rlt.btn("tool.stop")).toBeVisible();
    expect(await secs(rlt)).toBeGreaterThanOrEqual(before + 2);
  });

  test("o man Phien dang xem mot bien ban: muc tieu cua cua so noi la bien ban do, roi ra khoi thi quay lai phien dang ghi", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await rlt.startRecording();
    await expect.poll(() => lastTarget(rlt)).toBe("sess-live");
    await rlt.nav("nav.sessions").click();
    await page.locator(".sesrow button").first().click();
    await expect.poll(() => lastTarget(rlt)).toBe("s-weekly");
    await rlt.nav("nav.record").click();
    await expect.poll(() => lastTarget(rlt)).toBe("sess-live");
  });

  test("tat nut noi o Cai dat: nut an di va nho qua lan tai lai; bat lai thi hien", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await rlt.nav("nav.settings").click();
    const sw = page.getByRole("switch", { name: rlt.t("set.gen.askfab") });
    await expect(sw).toBeChecked();
    await expect(fab(rlt)).toBeVisible();
    await sw.uncheck();
    await expect(fab(rlt)).toHaveCount(0);
    await page.reload();
    await expect(page.getByRole("navigation", { name: rlt.t("nav.tools") })).toBeVisible();
    await expect(fab(rlt)).toHaveCount(0);
    await rlt.nav("nav.settings").click();
    await page.getByRole("switch", { name: rlt.t("set.gen.askfab") }).check();
    await expect(fab(rlt)).toBeVisible();
  });

  test("B-1: bam menu chuot phai thuat ngu va hop thoai them thuat ngu hoat dong khi nut noi hien (khong con popup de dong)", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await rlt.startRecording();
    await rlt.emit(rlt.line(1, 1, "Kubernetes cluster", "Cluster Kubernetes"));
    const src = page.locator(".ln:not(.live)").first().getByText("Kubernetes cluster");
    await expect(src).toBeVisible();
    await src.evaluate(el => { const r = document.createRange(); r.selectNodeContents(el); const s = getSelection()!; s.removeAllRanges(); s.addRange(r); });
    await src.dispatchEvent("contextmenu", { bubbles: true, cancelable: true, clientX: 160, clientY: 160 });
    await expect(page.locator(".ctxmenu")).toBeVisible();
    await page.locator(".ctxmenu").getByRole("menuitem").click();
    await expect(page.locator(".tdlg")).toBeVisible();
    await page.locator(".tdlg").getByRole("textbox").first().click();
    await page.locator(".tdlg").getByRole("switch").click();
    await expect(page.locator(".tdlg")).toBeVisible();
    await expect(fab(rlt)).toBeVisible();
  });
});

test.describe("Cua so Hoi AI noi (ask-ai.html)", () => {
  test("lan dau chua dong y: o nhap bi khoa; dong y roi su kien ask-ai://focus dua con tro vao o nhap; cua so la vung keo duoc", async ({ page, rlt }) => {
    await rlt.openAsk(withAi);
    await expect(pop(rlt)).toHaveAccessibleName(rlt.t("ask.input"));
    await expect(page.getByTestId("ask-window")).toBeVisible();
    // Tieu de la vung keo cua so khong vien (data-tauri-drag-region), nut dong thi khong.
    expect(await pop(rlt).locator("[data-tauri-drag-region]").count()).toBeGreaterThan(0);
    await rlt.btn("ask.consent.ok").click();
    await page.evaluate(() => (window as any).__rlt.emitEvent("ask-ai://focus", null));
    await expect(box(rlt)).toBeFocused();
    expect(await hides(rlt)).toBe(0);
  });

  test("bam trong cua so thi giu, bam ra ngoai khung chat cung KHONG an cua so; ban nhap con nguyen; chi Esc/nut dong goi ask_ai_hide", async ({ page, rlt }) => {
    await rlt.openAsk(withAi);
    await rlt.btn("ask.consent.ok").click();
    await pop(rlt).locator(".log").click({ position: { x: 20, y: 20 } });
    await box(rlt).fill("ban nhap");
    await page.mouse.click(2, 2); // ra ngoai moi thu: cua so noi la cua so rieng, khong tu dong dong
    await expect(pop(rlt)).toBeVisible();
    await expect(box(rlt)).toHaveValue("ban nhap");
    expect(await hides(rlt)).toBe(0);
    await page.keyboard.press("Escape");
    await expect.poll(() => hides(rlt)).toBe(1);
    await rlt.btn("ask.pop.close", pop(rlt)).click();
    await expect.poll(() => hides(rlt)).toBe(2);
    await expect(box(rlt)).toHaveValue("ban nhap"); // Rust chi an cua so, noi dung giu nguyen
  });

  test("Esc dong dung mot lop: danh sach cuoc tro chuyen truoc, cua so sau", async ({ page, rlt }) => {
    await rlt.openAsk(withAi);
    await pop(rlt).getByRole("button", { name: new RegExp("^" + rlt.t("ask.list.title")) }).click();
    await expect(pop(rlt).getByRole("group", { name: rlt.t("ask.list.title") })).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(pop(rlt).getByRole("group", { name: rlt.t("ask.list.title") })).toHaveCount(0);
    expect(await hides(rlt)).toBe(0); // lop popover dong truoc, cua so van mo
    await page.keyboard.press("Escape");
    await expect.poll(() => hides(rlt)).toBe(1);
  });

  test("khong con thu nho thanh vien thuoc: chi co nut dong; khong co vien thuoc", async ({ page, rlt }) => {
    await rlt.openAsk(withAi);
    await expect(pop(rlt).getByRole("button", { name: rlt.t("ask.pop.minimize") })).toHaveCount(0);
    await expect(page.getByTestId("ask-pill")).toHaveCount(0);
    await rlt.btn("ask.pop.close", pop(rlt)).click();
    await expect.poll(() => hides(rlt)).toBe(1);
  });

  test("chua co bien ban nao: cua so noi bao mo mot bien ban truoc, co nut dong", async ({ page, rlt }) => {
    await rlt.openAsk({ sessions: [], details: {} }, null);
    await expect(page.getByTestId("ask-window")).toContainText(rlt.t("ai.no.session"));
    await page.getByTestId("ask-close").click();
    await expect.poll(() => hides(rlt)).toBe(1);
  });

  test("B-2: doi muc tieu khong mat ban nhap, va cho cau tra loi dang chay xong roi moi doi phien", async ({ page, rlt }) => {
    await rlt.openAsk(withAi, "sess-live");
    await rlt.btn("ask.consent.ok").click();
    // Giu cau tra loi dang chay cua phien dang ghi.
    await page.evaluate(() => { (window as any).__rlt.aiHold = true; });
    await box(rlt).fill("first question");
    await rlt.btn("common.send", pop(rlt)).click();
    await expect(pop(rlt).getByText("first question")).toBeVisible();
    await expect(pop(rlt).getByLabel(rlt.t("ai.thinking"))).toBeVisible();
    await box(rlt).fill("draft kept");

    // Doi muc tieu: Rust phat ask-ai://target voi bien ban khac.
    await page.evaluate(() => (window as any).__rlt.emitEvent("ask-ai://target", { sessionId: "s-weekly", summary: false, seq: 50 }));
    await expect(pop(rlt).getByRole("status").filter({ hasText: rlt.t("ask.pop.switch.wait") })).toBeVisible();
    await expect(box(rlt)).toHaveValue("draft kept");
    await expect(pop(rlt).getByText("first question")).toBeVisible(); // cau hoi/tra loi dang chay con nguyen

    await page.evaluate(() => (window as any).__rlt.aiRelease());
    await expect(pop(rlt).getByText("first question")).toHaveCount(0); // doi sang phien moi sau khi tra loi xong
    await expect(pop(rlt).getByRole("status").filter({ hasText: rlt.t("ask.pop.switch.wait") })).toHaveCount(0);
    await expect(box(rlt)).toHaveValue("draft kept");
    await rlt.btn("common.send", pop(rlt)).click();
    await expect.poll(async () => page.evaluate(() => (window as any).__rlt.aiAsks?.at(-1)?.session_id)).toBe("s-weekly");
    // Cau tra loi cua phien dang ghi van luu o phien do (khong bi mat).
    expect(await page.evaluate(() => (window as any).__rlt.aiAsks[0].session_id)).toBe("sess-live");
  });

  test("B-2: doi muc tieu khi khong co cau tra loi dang chay thi doi phien ngay va giu ban nhap", async ({ page, rlt }) => {
    await rlt.openAsk(withAi, "sess-live");
    await rlt.btn("ask.consent.ok").click();
    await box(rlt).fill("draft only");
    await page.evaluate(() => (window as any).__rlt.emitEvent("ask-ai://target", { sessionId: "s-weekly", summary: false, seq: 50 }));
    await expect(box(rlt)).toHaveValue("draft only");
    await expect(pop(rlt).getByRole("status").filter({ hasText: rlt.t("ask.pop.switch.wait") })).toHaveCount(0);
    await rlt.btn("common.send", pop(rlt)).click();
    await expect.poll(async () => page.evaluate(() => (window as any).__rlt.aiAsks?.at(-1)?.session_id)).toBe("s-weekly");
  });

});

test.describe("Hoi AI noi (pt-PT)", () => {
  test("nut noi o cua so chinh dung chuoi tieng Bo Dao Nha", async ({ rlt }) => {
    await rlt.open({ ...withAi, locale: "pt-PT" });
    await expect(fab(rlt)).toHaveAccessibleName("Perguntar à IA");
  });

  test("cua so noi: ten vung va nut dong dung chuoi tieng Bo Dao Nha", async ({ page, rlt }) => {
    await rlt.openAsk({ ...withAi, locale: "pt-PT" });
    await expect(pop(rlt)).toHaveAccessibleName("Perguntar à IA...");
    await expect(rlt.btn("ask.pop.close", pop(rlt))).toHaveAccessibleName("Fechar (Esc)");
  });
});
