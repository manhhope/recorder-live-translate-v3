// Nut Hoi AI noi + popup o goc cua so chinh (ADR-19, T-P2..T-P5, T-P7). Lop Tauri la gia (tauri-mock.ts).
// Dieu kien xong: luc dang ghi, mo/dong popup khong lam mat dong ho va cac dong chu; bam ngoai dong, bam trong giu; Esc dong dung mot lop.
import { test, expect, type Rlt } from "./fixtures.ts";

const withAi = { aiKeys: { gemini: true, openai: false } };
const fab = (rlt: Rlt) => rlt.page.getByTestId("ask-fab");
const pop = (rlt: Rlt) => rlt.page.getByTestId("ask-popup");
const clock = (rlt: Rlt) => rlt.page.locator(".tm");
const secs = async (rlt: Rlt) => {
  const [h, m, s] = (await clock(rlt).innerText()).split(":").map(Number);
  return h * 3600 + m * 60 + s;
};
const askIsOpen = (rlt: Rlt) => expect(pop(rlt)).toBeVisible();
const askIsClosed = (rlt: Rlt) => expect(pop(rlt)).toBeHidden();

test.describe("Popup Hoi AI noi", () => {
  test("nut noi hien o man Ghi, bam mo popup, nut noi an di; aria va z-index dung mockup", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await expect(fab(rlt)).toBeVisible();
    await expect(fab(rlt)).toHaveAttribute("aria-expanded", "false");
    await expect(fab(rlt)).toHaveAccessibleName(rlt.t("ask.fab.open"));
    expect(await fab(rlt).evaluate(e => { const b = e.getBoundingClientRect(); return [Math.round(b.width), Math.round(b.height)]; })).toEqual([44, 44]);
    expect(await fab(rlt).evaluate(e => getComputedStyle(e.parentElement!).zIndex)).toBe("38");

    await fab(rlt).click();
    await askIsOpen(rlt);
    await expect(pop(rlt)).toHaveAttribute("role", "dialog");
    await expect(pop(rlt)).not.toHaveAttribute("aria-modal", /.*/);
    await expect(pop(rlt)).toHaveAccessibleName(rlt.t("ask.pop.title"));
    await expect(fab(rlt)).toHaveCount(0);
    const box = await pop(rlt).boundingBox();
    expect(Math.round(box!.width)).toBe(360);
    expect(box!.height).toBeLessThanOrEqual(430);
    expect(await pop(rlt).evaluate(e => getComputedStyle(e).zIndex)).toBe("46");
    await expect(rlt.nav("nav.record")).toHaveAttribute("aria-current", "page");
    // Lan dau chua dong y gui du lieu: o nhap bi khoa, con tro vao nut dau tien. Dong y roi mo lai thi vao o nhap.
    await rlt.btn("ask.consent.ok").click();
    await page.keyboard.press("Escape");
    await askIsClosed(rlt);
    await fab(rlt).click();
    await expect(page.getByRole("textbox", { name: rlt.t("ask.input") })).toBeFocused();
  });

  test("popup/nut noi khong de len thanh trang thai .foot o man Ghi", async ({ page, rlt }) => {
    await rlt.open(withAi);
    const foot = await page.locator(".main .foot").boundingBox();
    expect(foot).not.toBeNull();
    const f = (await fab(rlt).boundingBox())!;
    expect(f.y + f.height).toBeLessThanOrEqual(foot!.y);
    await fab(rlt).click();
    await askIsOpen(rlt);
    const p = (await pop(rlt).boundingBox())!;
    expect(p.y + p.height).toBeLessThanOrEqual(foot!.y);
    expect(p.y).toBeGreaterThanOrEqual(0);
  });

  test("cua so nho nhat 720x520: popup nam tron trong cua so, khong de len .foot", async ({ page, rlt }) => {
    await page.setViewportSize({ width: 720, height: 520 });
    await rlt.open(withAi);
    await fab(rlt).click();
    await askIsOpen(rlt);
    const foot = (await page.locator(".main .foot").boundingBox())!;
    const p = (await pop(rlt).boundingBox())!;
    expect(p.y).toBeGreaterThanOrEqual(0);
    expect(p.x).toBeGreaterThanOrEqual(0);
    expect(p.x + p.width).toBeLessThanOrEqual(720);
    expect(p.y + p.height).toBeLessThanOrEqual(foot.y);
  });

  test("bam trong popup thi giu, bam ngoai thi dong, ban nhap con nguyen", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await fab(rlt).click();
    await askIsOpen(rlt);
    await rlt.btn("ask.consent.ok").click();
    await pop(rlt).locator(".log").click({ position: { x: 20, y: 20 } });
    await askIsOpen(rlt);
    await page.getByRole("textbox", { name: rlt.t("ask.input") }).fill("ban nhap");
    await askIsOpen(rlt);
    await page.locator(".main .tool .tl").click({ position: { x: 5, y: 5 } });
    await askIsClosed(rlt);
    await expect(fab(rlt)).toBeVisible(); // bam ra ngoai: khong gianh tieu diem cua cho nguoi dung vua bam
    // Ban nhap con nguyen khi mo lai (popup giu song, chi an).
    await fab(rlt).click();
    await expect(page.getByRole("textbox", { name: rlt.t("ask.input") })).toHaveValue("ban nhap");
  });

  test("Esc dong dung mot lop: danh sach cuoc tro chuyen truoc, popup sau; khong lop thi Esc khong lam gi", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await page.keyboard.press("Escape");
    await expect(rlt.btn("tool.start")).toBeVisible();
    await fab(rlt).click();
    await askIsOpen(rlt);
    await pop(rlt).getByRole("button", { name: new RegExp("^" + rlt.t("ask.list.title")) }).click();
    await expect(pop(rlt).getByRole("group", { name: rlt.t("ask.list.title") })).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(pop(rlt).getByRole("group", { name: rlt.t("ask.list.title") })).toHaveCount(0);
    await askIsOpen(rlt);
    await page.keyboard.press("Escape");
    await askIsClosed(rlt);
    await expect(fab(rlt)).toBeFocused();
  });

  test("thu nho thanh vien thuoc roi khoi phuc; dong tu vien thuoc", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await fab(rlt).click();
    await rlt.btn("ask.pop.minimize", pop(rlt)).click();
    const pill = page.getByTestId("ask-pill");
    await expect(pill).toBeVisible();
    await askIsClosed(rlt);
    await rlt.btn("ask.pop.restore", pill).click();
    await askIsOpen(rlt);
    await rlt.btn("ask.pop.minimize", pop(rlt)).click();
    await rlt.btn("ask.pop.close", pill).click();
    await expect(pill).toHaveCount(0);
    await expect(fab(rlt)).toBeVisible();
  });

  test("dang ghi: mo/dong popup khong mat dong ho va cac dong chu", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await rlt.startRecording();
    await rlt.emit(rlt.line(1, 1, "First sentence here", "Primeira frase aqui"));
    await rlt.emit(rlt.line(2, 2, "Second sentence here", "Segunda frase aqui"));
    const rows = page.locator(".ln:not(.live)");
    await expect(rows).toHaveCount(2);
    await expect.poll(() => secs(rlt)).toBeGreaterThanOrEqual(1);

    const before = await secs(rlt);
    await fab(rlt).click();
    await askIsOpen(rlt);
    await expect(rows).toHaveCount(2);
    await expect.poll(() => secs(rlt)).toBeGreaterThan(before); // dong ho van chay khi popup mo
    await page.keyboard.press("Escape");
    await askIsClosed(rlt);
    await expect(rows).toHaveCount(2);
    await expect(page.getByText("Primeira frase aqui")).toBeVisible();
    await expect(rlt.btn("tool.stop")).toBeVisible();

    // Nut noi mo dung phien dang ghi.
    await fab(rlt).click();
    await agreeIfAsked(rlt);
    await rlt.btn("ask.chip.explain").click();
    await expect.poll(async () => page.evaluate(() => (window as any).__rlt.aiAsks?.at(-1)?.session_id)).toBe("sess-live");
  });

  test("dang ghi: roi man Ghi sang Phien roi quay lai van con dong chu va dong ho (T-P7)", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await rlt.startRecording();
    await rlt.emit(rlt.line(1, 1, "Kept sentence", "Frase mantida"));
    await expect(page.getByText("Frase mantida")).toBeVisible();
    const before = await secs(rlt);
    await rlt.nav("nav.sessions").click();
    await expect(page.getByRole("button", { name: new RegExp("^" + rlt.t("ses.back")) }).or(page.locator(".sesrow").first())).toBeVisible();
    // Dong chu moi den luc Ghi khong con tren man: van phai vao store.
    await rlt.emit(rlt.line(2, 2, "Arrived while away", "Chegou enquanto fora"));
    await page.waitForTimeout(2100);
    await rlt.nav("nav.record").click();
    await expect(page.getByText("Frase mantida")).toBeVisible();
    await expect(page.getByText("Chegou enquanto fora")).toBeVisible();
    await expect(rlt.btn("tool.stop")).toBeVisible();
    expect(await secs(rlt)).toBeGreaterThanOrEqual(before + 2);
  });

  test("o man Phien dang xem mot bien ban: popup hoi dung bien ban do", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await rlt.startRecording();
    await rlt.nav("nav.sessions").click();
    await page.locator(".sesrow button").first().click();
    await fab(rlt).click();
    await agreeIfAsked(rlt);
    await rlt.btn("ask.chip.summary", pop(rlt)).click();
    await expect.poll(async () => page.evaluate(() => (window as any).__rlt.aiAsks?.at(-1)?.session_id)).toBe("s-weekly");
  });

  test("tat nut noi o Cai dat: nut an di, muc thanh ben van mo popup; bat lai thi hien", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await rlt.nav("nav.settings").click();
    const sw = page.getByRole("switch", { name: rlt.t("set.gen.askfab") });
    await expect(sw).toBeChecked();
    await expect(fab(rlt)).toBeVisible();
    await sw.uncheck();
    await expect(fab(rlt)).toHaveCount(0);
    await page.evaluate(() => (window as any).__rlt.emitEvent("shell://deeplink", { action: "ask_ai" })); // nut noi da tat: con phim tat/deeplink
    await askIsOpen(rlt);
    await page.reload();
    await expect(page.getByRole("navigation", { name: rlt.t("nav.tools") })).toBeVisible();
    await expect(fab(rlt)).toHaveCount(0);
  });

  test("B-1: bam menu chuot phai thuat ngu va hop thoai them thuat ngu khong dong popup", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await rlt.startRecording();
    await rlt.emit(rlt.line(1, 1, "Kubernetes cluster", "Cluster Kubernetes"));
    const src = page.locator(".ln:not(.live)").first().getByText("Kubernetes cluster");
    await expect(src).toBeVisible();
    await src.evaluate(el => { const r = document.createRange(); r.selectNodeContents(el); const s = getSelection()!; s.removeAllRanges(); s.addRange(r); });
    await src.dispatchEvent("contextmenu", { bubbles: true, cancelable: true, clientX: 160, clientY: 160 });
    await expect(page.locator(".ctxmenu")).toBeVisible();
    // Popup duoc mo bang phim tat toan cuc (deeplink) trong luc menu dang mo.
    await page.evaluate(() => (window as any).__rlt.emitEvent("shell://deeplink", { action: "ask_ai" }));
    await askIsOpen(rlt);
    await page.locator(".ctxmenu").getByRole("menuitem").click();
    await expect(page.locator(".tdlg")).toBeVisible();
    await askIsOpen(rlt);
    await page.locator(".tdlg").getByRole("textbox").first().click();
    await askIsOpen(rlt);
    await page.locator(".tdlg").getByRole("switch").click();
    await askIsOpen(rlt);
  });

  test("B-2: doi muc tieu popup khong mat ban nhap, va cho cau tra loi dang chay xong roi moi doi phien", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await rlt.startRecording();
    await fab(rlt).click();
    await askIsOpen(rlt);
    await agreeIfAsked(rlt);
    const box = page.getByRole("textbox", { name: rlt.t("ask.input") });
    // Giu cau tra loi dang chay cua phien dang ghi.
    await page.evaluate(() => { (window as any).__rlt.aiHold = true; });
    await box.fill("first question");
    await rlt.btn("common.send", pop(rlt)).click();
    await expect(pop(rlt).getByText("first question")).toBeVisible();
    await expect(pop(rlt).getByLabel(rlt.t("ai.thinking"))).toBeVisible();
    await box.fill("draft kept");
    await page.keyboard.press("Escape");
    await askIsClosed(rlt);

    // Doi muc tieu: xem mot bien ban khac roi mo lai popup.
    await rlt.nav("nav.sessions").click();
    await page.locator(".sesrow button").first().click();
    await fab(rlt).click();
    await askIsOpen(rlt);
    await expect(box).toHaveValue("draft kept");
    await expect(pop(rlt).getByRole("status").filter({ hasText: rlt.t("ask.pop.switch.wait") })).toBeVisible();
    await expect(pop(rlt).getByText("first question")).toBeVisible(); // cau hoi/tra loi dang chay con nguyen

    await page.evaluate(() => (window as any).__rlt.aiRelease());
    await expect(pop(rlt).getByText("first question")).toHaveCount(0); // doi sang phien moi sau khi tra loi xong
    await expect(pop(rlt).getByRole("status").filter({ hasText: rlt.t("ask.pop.switch.wait") })).toHaveCount(0);
    await expect(box).toHaveValue("draft kept");
    await rlt.btn("common.send", pop(rlt)).click();
    await expect.poll(async () => page.evaluate(() => (window as any).__rlt.aiAsks?.at(-1)?.session_id)).toBe("s-weekly");
    // Cau tra loi cua phien dang ghi van luu o phien do (khong bi mat).
    expect(await page.evaluate(() => (window as any).__rlt.aiAsks[0].session_id)).toBe("sess-live");
  });

  test("B-2: doi muc tieu khi khong co cau tra loi dang chay thi doi phien ngay va giu ban nhap", async ({ page, rlt }) => {
    await rlt.open(withAi);
    await rlt.startRecording();
    await fab(rlt).click();
    await agreeIfAsked(rlt);
    const box = page.getByRole("textbox", { name: rlt.t("ask.input") });
    await box.fill("draft only");
    await page.keyboard.press("Escape");
    await rlt.nav("nav.sessions").click();
    await page.locator(".sesrow button").first().click();
    await fab(rlt).click();
    await expect(box).toHaveValue("draft only");
    await expect(pop(rlt).getByRole("status").filter({ hasText: rlt.t("ask.pop.switch.wait") })).toHaveCount(0);
    await rlt.btn("common.send", pop(rlt)).click();
    await expect.poll(async () => page.evaluate(() => (window as any).__rlt.aiAsks?.at(-1)?.session_id)).toBe("s-weekly");
  });

  test("pt-PT: nut noi, popup va nut thu nho dung chuoi tieng Bo Dao Nha", async ({ page, rlt }) => {
    await rlt.open({ ...withAi, locale: "pt-PT" });
    await expect(fab(rlt)).toHaveAccessibleName("Perguntar à IA");
    await fab(rlt).click();
    await expect(pop(rlt)).toHaveAccessibleName("Perguntar à IA");
    await expect(rlt.btn("ask.pop.minimize", pop(rlt))).toHaveAccessibleName("Minimizar");
    await expect(rlt.btn("ask.pop.close", pop(rlt))).toHaveAccessibleName("Fechar (Esc)");
  });
});

async function agreeIfAsked(rlt: Rlt) {
  const ok = rlt.btn("ask.consent.ok");
  if (await ok.isVisible().catch(() => false)) await ok.click();
}
