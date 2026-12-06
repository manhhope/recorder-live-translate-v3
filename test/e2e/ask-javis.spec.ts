// Hoi AI qua Javis (ADR-25, US-103..108): the "Ask Javis" card in Settings > Javis and the Javis provider inside Hoi AI.
// Lop Tauri la gia (tauri-mock.ts): KHONG Javis that, KHONG token that (chi chuoi gia), khong doc file .javis-*-token.
// Chay ca en va pt-PT; pt-PT co phan kiem tran nut. SHOT=1 chup anh vao docs/hoi-ai-javis-ui-img/.
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import type { Page } from "@playwright/test";
import { test, expect, type Rlt } from "./fixtures.ts";

const SHOT = process.env.SHOT ? resolve(import.meta.dirname, "../../docs/hoi-ai-javis-ui-img") : null;
if (SHOT) mkdirSync(SHOT, { recursive: true });
const shot = async (page: Page, name: string, loc: string) => { if (SHOT) await page.screenshot({ path: resolve(SHOT, `${name}-${loc}.png`) }); };

// Chuoi kho doan: neu xuat hien o noi khong phai o nhap token thi token da ro ri ra giao dien.
const CANARY = "FAKE-ASK-TOKEN-q7Zk39XaPmL2";
const P1 = "/srv/javis/brains/EMBA";
const P2 = "/srv/javis/brains/Sales";
const BRAINS = [{ label: "EMBA", path: P1, state: "verified" }, { label: "Sales", path: P2, state: "unverified" }];
const FOUR = ["javis_ask_status", "javis_ask_accept_consent", "javis_ask_verify_brain", "javis_ask_use_brain_anyway"];

async function openCard(rlt: Rlt, seed: Record<string, unknown> = {}) {
  await rlt.open(seed as any);
  await rlt.nav("nav.settings").click();
  await rlt.page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t("set.tab.javis") }).click();
  await expect(rlt.page.getByTestId("ask-javis-card")).toBeVisible();
  await expect(rlt.page.getByTestId("ajc-addr")).toBeVisible();
}
const card = (rlt: Rlt) => rlt.page.getByTestId("ask-javis-card");
const jvCalls = async (rlt: Rlt) => (await rlt.page.evaluate(() => (window as any).__rlt.calls.map((c: any) => c.cmd))) as string[];

/** Moi nut trong `root` phai nam gon trong khung cua no va khong bi cat chu (scrollWidth <= clientWidth). */
async function noButtonOverflow(page: Page, rootSel: string) {
  const bad = await page.evaluate(sel => {
    const root = document.querySelector(sel) as HTMLElement | null;
    if (!root) return ["no-root"];
    const rb = root.getBoundingClientRect();
    const out: string[] = [];
    for (const b of Array.from(root.querySelectorAll<HTMLElement>("button")) as HTMLElement[]) {
      const r = b.getBoundingClientRect();
      if (r.width === 0) continue;
      if (b.scrollWidth > b.clientWidth + 1) out.push("clip:" + (b.textContent ?? "").trim().slice(0, 40));
      if (r.right > rb.right + 1 || r.left < rb.left - 1) out.push("out:" + (b.textContent ?? "").trim().slice(0, 40));
    }
    return out;
  }, rootSel);
  expect(bad, "nut tran hoac bi cat").toEqual([]);
}

for (const locale of ["en", "pt-PT"] as const) {
  test.describe(`Hoi AI qua Javis: Cai dat (${locale})`, () => {
    test("trang thai trong: hop co dinh 'token mo moi brain', dong nhac luon hien, Test va Xac minh bi khoa", async ({ page, rlt }) => {
      await openCard(rlt, { locale });
      await expect(page.getByTestId("ajc-allbrains")).toContainText(rlt.t("set.javis.ask.all_brains"));
      await expect(page.getByTestId("ajc-reminder")).toContainText(rlt.t("ask.jv.leaves_trace"));
      await expect(page.getByTestId("ajc-brain-none")).toHaveText(rlt.t("set.javis.ask.brain_none"));
      await expect(page.getByTestId("ajc-test")).toBeDisabled();
      await expect(page.getByTestId("ajc-verify")).toBeDisabled();
      await expect(page.getByTestId("ajc-test-res")).toContainText(rlt.t("set.javis.ask.need_setup"));
      await expect(page.getByTestId("ajc-token-none")).toHaveText(rlt.t("set.javis.ask.token_none"));
      await shot(page, "settings-empty", locale);
    });

    test("token chi di mot chieu: hop xac nhan, o nhap xoa sach, chi hien 'Token saved', khong lenh nao tra token", async ({ page, rlt }) => {
      await openCard(rlt, { locale });
      await page.getByTestId("ajc-token").fill(CANARY);
      await page.getByTestId("ajc-token-save").click();
      // Hop "token mo moi brain" hien truoc khi luu, va chua gui gi.
      await expect(page.getByTestId("ajc-dlg-save")).toContainText(rlt.t("set.javis.ask.all_brains"));
      expect(await rlt.calls("javis_ask_set_token")).toHaveLength(0);
      await shot(page, "settings-token-confirm", locale);
      await page.getByTestId("ajc-dlg-save-ok").click();
      await expect(page.getByTestId("ajc-token-saved")).toContainText(rlt.t("set.javis.ask.token_saved"));
      const sent = await rlt.calls("javis_ask_set_token");
      expect(sent).toHaveLength(1);
      expect(sent[0].args).toEqual({ token: CANARY, acknowledgedAllBrains: true });
      // Giao dien khong con giu token: o nhap khong ton tai (da luu), DOM, thuoc tinh, localStorage, sessionStorage deu sach.
      await expect(page.getByTestId("ajc-token")).toHaveCount(0);
      expect(await page.content()).not.toContain(CANARY);
      expect(await page.evaluate(() => JSON.stringify([localStorage, sessionStorage]))).not.toContain(CANARY);
      // Moi lenh tra ve (ke ca lenh doc cau hinh, trang thai, thu ket noi) khong chua token.
      const returned = await page.evaluate(async () => {
        const inv = (window as any).__TAURI_INTERNALS__.invoke;
        const out: unknown[] = [];
        for (const c of ["javis_ask_get_config", "javis_ask_status", "javis_ask_test_connection"]) out.push(await inv(c, {}));
        return JSON.stringify(out);
      });
      expect(returned).not.toContain(CANARY);
      expect(returned).toContain('"token_saved":true');
      await shot(page, "settings-token-saved", locale);
      // Go token: ve lai o nhap, khong tra gi.
      await page.getByTestId("ajc-token-remove").click();
      await expect(page.getByTestId("ajc-token")).toBeVisible();
      await expect(page.getByTestId("ajc-token-none")).toBeVisible();
    });

    test("token sai dinh dang / trung token dong bo: bao loi, khong luu", async ({ page, rlt }) => {
      await openCard(rlt, { locale });
      await page.getByTestId("ajc-token").fill("short");
      await page.getByTestId("ajc-token-save").click();
      await page.getByTestId("ajc-dlg-save-ok").click();
      await expect(page.getByTestId("ajc-token-err")).toHaveText(rlt.t("set.javis.ask.token_bad"));
      await page.getByTestId("ajc-token").fill("FAKE-SYNC-TOKEN-0000");
      await page.getByTestId("ajc-token-save").click();
      await page.getByTestId("ajc-dlg-save-ok").click();
      await expect(page.getByTestId("ajc-token-err")).toHaveText(rlt.t("set.javis.ask.diff_token"));
      await expect(page.getByTestId("ajc-token-saved")).toHaveCount(0);
    });

    test("dia chi: https luu ngay; http ngoai bi tu choi; mang noi bo hoi xac nhan ngay trong luong luu (khong them buoc)", async ({ page, rlt }) => {
      await openCard(rlt, { locale });
      const addr = page.getByTestId("ajc-addr");
      await addr.fill("http://example.com");
      await page.getByTestId("ajc-addr-save").click();
      await expect(card(rlt).getByRole("alert").first()).toContainText(rlt.t("ai.err.javis_url_insecure"));
      await addr.fill("http://192.168.1.20:8080");
      await page.getByTestId("ajc-addr-save").click();
      await expect(page.getByTestId("ajc-dlg-lan")).toContainText(rlt.t("set.javis.ask.lan_confirm"));
      await shot(page, "settings-lan-confirm", locale);
      await page.getByTestId("ajc-dlg-lan-ok").click();
      await expect(page.getByTestId("ajc-dlg-lan")).toHaveCount(0);
      const saves = await rlt.calls("javis_ask_save_config");
      expect(saves.map(c => c.args.lanAck)).toEqual([false, false, true]);
      await expect(card(rlt)).toContainText(rlt.t("set.javis.ask.lan_tag"));
      await addr.fill("https://javis.example.com");
      await page.getByTestId("ajc-addr-save").click();
      await expect.poll(async () => (await rlt.calls("javis_ask_save_config")).length).toBe(4);
      await expect(card(rlt)).not.toContainText(rlt.t("set.javis.ask.lan_tag"));
    });

    test("brain: them, ten ngan bi tu choi, trung bi tu choi, dat mac dinh, sua, xoa; Agent va Project la tuy chon", async ({ page, rlt }) => {
      await openCard(rlt, { locale, javisAsk: { baseUrl: "https://javis.example.com", token: true } });
      await page.getByTestId("ajc-brain-add").click();
      await page.getByTestId("ajc-brain-label").fill("EMBA");
      await page.getByTestId("ajc-brain-path").fill("EMBA");
      await expect(page.getByTestId("ajc-brain-short")).toHaveText(rlt.t("set.javis.ask.brain_short"));
      await expect(page.getByTestId("ajc-brain-save")).toBeDisabled();
      await page.getByTestId("ajc-brain-path").fill(P1);
      await page.getByTestId("ajc-brain-save").click();
      // Brain dau tien tu thanh mac dinh va chua xac minh.
      const rows = page.getByTestId("ajc-brain");
      await expect(rows).toHaveCount(1);
      await expect(rows.first()).toContainText(rlt.t("set.javis.ask.brain_default"));
      await expect(rows.first().getByTestId("ajc-brain-state")).toHaveText(rlt.t("set.javis.ask.brain_st.unverified"));
      await page.getByTestId("ajc-brain-add").click();
      await page.getByTestId("ajc-brain-label").fill("Again");
      await page.getByTestId("ajc-brain-path").fill(P1);
      await page.getByTestId("ajc-brain-save").click();
      await expect(card(rlt)).toContainText(rlt.t("set.javis.ask.brain_dup"));
      await page.getByTestId("ajc-brain-path").fill(P2);
      await page.getByTestId("ajc-brain-save").click();
      await expect(rows).toHaveCount(2);
      await rows.nth(1).getByRole("button", { name: rlt.t("set.javis.ask.brain_make_default") }).click();
      await expect(rows.nth(1)).toContainText(rlt.t("set.javis.ask.brain_default"));
      // Sua duong dan: tro ve 'chua xac minh'.
      await rows.nth(0).getByRole("button", { name: new RegExp(rlt.t("set.javis.ask.brain_edit")) }).click();
      await page.getByTestId("ajc-brain-label").fill("EMBA 2");
      await page.getByTestId("ajc-brain-save").click();
      await expect(rows.nth(0)).toContainText("EMBA 2");
      // Agent / Project de trong van luu duoc: luu null, khong loi.
      await expect(page.getByTestId("ajc-agent")).toHaveValue("");
      await page.getByTestId("ajc-addr").fill("https://javis2.example.com");
      await page.getByTestId("ajc-addr-save").click();
      const saves = await rlt.calls("javis_ask_save_config");
      expect(saves[saves.length - 1].args).toMatchObject({ agent: null, project: null });
      await page.getByTestId("ajc-agent").fill("meeting-bot");
      await page.getByTestId("ajc-addr-save").click();
      await expect.poll(async () => (await rlt.calls("javis_ask_save_config")).at(-1)?.args.agent).toBe("meeting-bot");
      // Xoa can xac nhan.
      await rows.nth(0).getByRole("button", { name: new RegExp(rlt.t("set.javis.ask.brain_delete")) }).click();
      await page.getByTestId("ajc-brain-delete-ok").click();
      await expect(rows).toHaveCount(1);
      await shot(page, "settings-brains", locale);
    });

    test("thu ket noi: thanh cong, 401, 403, 429 khoa nut 60 giay co dem nguoc, 5xx, mat mang, 400 (agent)", async ({ page, rlt }) => {
      await openCard(rlt, { locale, javisAsk: { baseUrl: "https://javis.example.com", token: true, brains: BRAINS } });
      const btn = page.getByTestId("ajc-test");
      const res = page.getByTestId("ajc-test-res");
      await btn.click();
      await expect(res).toContainText(rlt.t("set.javis.ask.connected", { version: "0.686.7" }));
      await expect(res).toContainText(rlt.t("set.javis.ask.checked", { time: "" }).split("{")[0].trim());
      await shot(page, "settings-test-ok", locale);
      await page.evaluate(() => { (window as any).__rlt.jvTest = { ok: true, version: null }; });
      await btn.click();
      await expect(res).toContainText(rlt.t("set.javis.ask.connected_nov"));
      const cases: [string, string][] = [
        ["provider_unauthorized", "ask.jv.err.token"], ["javis_forbidden", "ai.err.javis_forbidden"], ["javis_server_error", "ai.err.javis_server_error"],
        ["provider_unreachable", "ask.jv.err.network"], ["javis_agent_not_found", "ai.err.javis_agent_not_found"],
      ];
      for (const [code, key] of cases) {
        await page.evaluate(c => { (window as any).__rlt.jvTest = { ok: false, code: c }; }, code);
        await btn.click();
        await expect(res).toContainText(rlt.t(key));
      }
      await page.evaluate(() => { (window as any).__rlt.jvTest = { ok: false, code: "provider_rate_limited" }; });
      await btn.click();
      await expect(res).toContainText(rlt.t("ask.jv.err.rate"));
      await expect(btn).toBeDisabled();
      await expect(res).toContainText(rlt.t("set.javis.ask.test_wait", { s: "6" }).replace(/6.*$/, ""));
      await shot(page, "settings-test-429", locale);
    });

    test("xac minh brain: hop dong y co duong dan, ket qua da xac minh / sai brain (Dung brain nay) / chua xac nhan", async ({ page, rlt }) => {
      await openCard(rlt, { locale, javisAsk: { baseUrl: "https://javis.example.com", token: true, consent: true, brains: BRAINS } });
      const v = page.getByTestId("ajc-verify");
      await v.click();
      const dlg = page.getByTestId("jv-verify-dlg");
      await expect(dlg).toContainText(P1);
      await expect(dlg).toContainText(rlt.t("ask.jv.consent.verify"));
      await shot(page, "settings-verify-dialog", locale);
      await dlg.getByRole("button", { name: rlt.t("ask.jv.verify_brain") }).click();
      await expect(page.getByTestId("ajc-verify-res")).toContainText(rlt.t("ask.jv.brain_ok", { name: "EMBA" }));
      expect((await rlt.calls("javis_ask_verify_brain"))[0].args).toMatchObject({ brainId: 1, verifyConsentAck: true });
      await page.evaluate(p => { (window as any).__rlt.jvVerify = { state: "mismatch", reported: p }; }, P2);
      await v.click();
      await page.getByTestId("jv-verify-dlg").getByRole("button", { name: rlt.t("ask.jv.verify_brain") }).click();
      await expect(page.getByTestId("ajc-verify-res")).toContainText(rlt.t("ask.jv.wrong_brain", { path: P2 }));
      await shot(page, "settings-verify-wrong", locale);
      await page.getByTestId("ajc-use-brain").click();
      expect((await rlt.calls("javis_ask_use_brain_anyway"))[0].args).toEqual({ brainId: 1, serverPath: P2 });
      await expect(page.getByTestId("ajc-brain").first().getByTestId("ajc-brain-state")).toHaveText(rlt.t("set.javis.ask.brain_st.verified"));
      await page.evaluate(() => { (window as any).__rlt.jvVerify = { state: "unconfirmed", reported: null }; });
      await v.click();
      await page.getByTestId("jv-verify-dlg").getByRole("button", { name: rlt.t("ask.jv.verify_brain") }).click();
      await expect(page.getByTestId("ajc-verify-res")).toContainText(rlt.t("ask.jv.brain_unconfirmed"));
    });
  });
}

test.describe("Hoi AI qua Javis: the pt-PT khong tran nut", () => {
  for (const w of [640, 460]) {
    test(`Cai dat o ${w}px: moi nut nam gon trong the va khong bi cat chu`, async ({ page, rlt }) => {
      await page.setViewportSize({ width: w, height: 900 });
      await openCard(rlt, { locale: "pt-PT", javisAsk: { baseUrl: "https://javis.example.com", token: true, consent: true, brains: BRAINS } });
      await page.getByTestId("ajc-brain-add").click();
      await noButtonOverflow(page, '[data-testid="ask-javis-card"]');
      await page.getByTestId("ajc-test").click();
      await page.getByTestId("ajc-verify").click();
      await noButtonOverflow(page, '[data-testid="jv-verify-dlg"]');
      await shot(page, `settings-overflow-${w}`, "pt-PT");
    });
  }
});

// ----------------------------------------------------------------------------------------------------------------
async function openJavisAsk(rlt: Rlt, locale: "en" | "pt-PT", over: Record<string, unknown> = {}) {
  await rlt.openAsk({
    locale, aiKeys: { gemini: true, openai: false },
    javisAsk: { baseUrl: "https://javis.example.com", token: true, consent: true, brains: BRAINS, ...(over.javisAsk as object) },
    ...Object.fromEntries(Object.entries(over).filter(([k]) => k !== "javisAsk")),
  } as any);
  await rlt.page.getByTestId("ask-provider").selectOption("javis");
}
const ta = (rlt: Rlt) => rlt.page.getByRole("textbox", { name: rlt.t("ask.input") });
const sendBtn = (rlt: Rlt) => rlt.page.getByRole("button", { name: rlt.t("common.send") });

for (const locale of ["en", "pt-PT"] as const) {
  test.describe(`Hoi AI qua Javis: cua so Hoi AI (${locale})`, () => {
    test("chon Javis: nhan 'Chay tren Javis cua ban', hop dong y 5 y + quyen day du + dau vet; dong y roi moi nhap duoc", async ({ page, rlt }) => {
      await openJavisAsk(rlt, locale, { javisAsk: { consent: false } });
      const opt = page.getByTestId("ask-provider").locator("option[value=javis]");
      await expect(opt).toHaveText(new RegExp(rlt.t("ask.jv.name").replace(/[()]/g, "\\$&")));
      await expect(opt).toContainText(rlt.t("ask.jv.runs_on"));
      const sheet = page.getByTestId("jv-consent");
      await expect(sheet).toBeVisible();
      for (const k of ["ask.jv.consent.hop1", "ask.jv.consent.hop2", "ask.jv.consent.session", "ask.jv.consent.allbrains", "ask.jv.consent.brain", "ask.jv.consent.full_access", "ask.jv.leaves_trace"]) {
        await expect(sheet).toContainText(rlt.t(k));
      }
      await expect(sheet).toContainText(P1);
      await expect(ta(rlt)).toBeDisabled();
      await shot(page, "popup-consent", locale);
      await sheet.getByRole("button", { name: rlt.t("ask.jv.consent.ok") }).click();
      await expect(sheet).toHaveCount(0);
      await expect(ta(rlt)).toBeEnabled();
      expect((await rlt.calls("javis_ask_accept_consent"))[0].args).toMatchObject({ kind: "text" });
      await expect(page.getByTestId("jv-strip")).toContainText(rlt.t("ask.jv.runs_on"));
      await expect(page.getByTestId("jv-brain-chip")).toContainText(rlt.t("ask.jv.brain_chip", { name: "EMBA" }));
    });

    test("hop dong y: dong bo Javis bat va cung may chu thi hien canh bao trung noi dung (AC-110.1); khong trung thi khong hien", async ({ page, rlt }) => {
      await openJavisAsk(rlt, locale, { javisAsk: { consent: false, syncOverlap: true } });
      const sheet = page.getByTestId("jv-consent");
      await expect(sheet.getByTestId("jv-overlap")).toContainText(rlt.t("ask.jv.consent.overlap"));
      await expect(sheet.getByTestId("jv-overlap")).toBeVisible();
    });

    test("hop dong y: khong co canh bao trung dong bo khi dong bo tat hoac khac may chu", async ({ page, rlt }) => {
      await openJavisAsk(rlt, locale, { javisAsk: { consent: false, syncOverlap: false } });
      const sheet = page.getByTestId("jv-consent");
      await expect(sheet).toBeVisible();
      await expect(sheet.getByTestId("jv-overlap")).toHaveCount(0);
      await expect(sheet).not.toContainText(rlt.t("ask.jv.consent.overlap"));
    });

    test("tu choi dong y: quay lai nha cung cap thuong, khong gui gi", async ({ page, rlt }) => {
      await openJavisAsk(rlt, locale, { javisAsk: { consent: false } });
      await page.getByTestId("jv-consent").getByRole("button", { name: rlt.t("ask.jv.consent.cancel") }).click();
      await expect(page.getByTestId("ask-provider")).toHaveValue("gemini");
      expect(await rlt.page.evaluate(() => (window as any).__rlt.jvAsks.length)).toBe(0);
    });

    test("chua cau hinh: tin nhan 'Cai dat Javis truoc' va nut mo Cai dat; khong gui duoc", async ({ page, rlt }) => {
      await rlt.openAsk({ locale, aiKeys: { gemini: true, openai: false } });
      await page.getByTestId("ask-provider").selectOption("javis");
      await expect(page.getByTestId("jv-greet")).toContainText(rlt.t("ask.jv.setup_needed"));
      await expect(ta(rlt)).toBeDisabled();
      await page.getByTestId("jv-open-settings").click();
      expect((await rlt.calls("ask_ai_open_settings")).length).toBe(1);
      await shot(page, "popup-setup-needed", locale);
    });

    test("brain chua xac minh: hop 'Xac minh truoc / Van gui'; Van gui moi gui; dong cho THAY the, khong xep chong; chu den nguyen ven, khong hieu ung go", async ({ page, rlt }) => {
      await openJavisAsk(rlt, locale, { javisAsk: { brains: [{ label: "EMBA", path: P1, state: "unverified" }, { label: "Sales", path: P2 }] } });
      // Ghi moi gia tri chu cua bong bong tra loi de bat hieu ung go chu (chu dang do).
      await page.evaluate(() => {
        const seen: string[] = []; (window as any).__bubbleTexts = seen;
        new MutationObserver(() => { for (const b of Array.from(document.querySelectorAll(".msg.assistant .bub"))) { const t = (b.textContent ?? "").trim(); if (t && !seen.includes(t)) seen.push(t); } })
          .observe(document.body, { subtree: true, childList: true, characterData: true });
      });
      await page.evaluate(() => { (window as any).__rlt.jvScenario = "hold"; });
      await ta(rlt).fill("What was decided?");
      await sendBtn(rlt).click();
      const vf = page.getByTestId("jv-verify-first");
      await expect(vf).toContainText(rlt.t("ask.jv.unverified_msg"));
      await expect(vf.getByRole("button", { name: rlt.t("ask.jv.verify_first") })).toBeVisible();
      expect(await page.evaluate(() => (window as any).__rlt.jvAsks.length)).toBe(0);
      await shot(page, "popup-verify-first", locale);
      await page.getByTestId("jv-send-anyway").click();
      const work = page.getByTestId("jv-working");
      await expect(work).toContainText(rlt.t("ask.jv.status_line", { content: "Reading the brain" }));
      await expect(work).toContainText(rlt.t("ask.jv.no_streaming"));
      await shot(page, "popup-working", locale);
      // 60 giay (gia lap bang su kien): doi sang 'Van dang xu ly' va hien nut Huy cho; van chi MOT dong.
      await page.evaluate(() => (window as any).__rlt.jvStill());
      await expect(work).toContainText(rlt.t("ask.jv.still_working"));
      await expect(page.getByTestId("jv-working")).toHaveCount(1);
      await expect(page.getByTestId("jv-cancel-wait")).toBeVisible();
      await shot(page, "popup-still-working", locale);
      await page.evaluate(() => { (window as any).__rlt.jvScenario = "ok"; (window as any).__rlt.jvRelease("go"); });
      const answer = "Javis answer to: What was decided?";
      const bub = page.locator(".msg.assistant .bub").last();
      await expect(bub).toHaveText(answer);
      const seen: string[] = await page.evaluate(() => (window as any).__bubbleTexts);
      expect(seen.filter(t => t !== answer && answer.startsWith(t)), "khong co hieu ung go chu").toEqual([]);
      await expect(page.getByTestId("jv-working")).toHaveCount(0);
      await expect(page.getByTestId("jv-tag-ok")).toContainText(rlt.t("ask.jv.brain_ok", { name: "EMBA" }));
      await expect(page.getByText(rlt.t("ask.jv.from_brain"))).toBeVisible();
      await shot(page, "popup-answer", locale);
      const asks = await page.evaluate(() => (window as any).__rlt.jvAsks);
      expect(asks[0]).toMatchObject({ provider: "javis", attach_image_ids: [], attach_document_ids: [], attach_session_ids: [] });
    });

    test("dong 'Dang lam viec' THAY the qua nhieu cap nhat; 'Huy cho' dung han va noi Javis co the van dang chay", async ({ page, rlt }) => {
      await openJavisAsk(rlt, locale);
      await page.evaluate(() => { (window as any).__rlt.jvScenario = "hold"; });
      await ta(rlt).fill("Question");
      await sendBtn(rlt).click();
      const work = page.getByTestId("jv-working");
      await expect(work).toContainText("Reading the brain");
      await page.evaluate(() => (window as any).__rlt.jvStill());
      await page.getByTestId("jv-cancel-wait").click();
      const err = page.getByTestId("jv-cancelled");
      await expect(err).toContainText(rlt.t("ask.jv.cancelled"));
      await expect(err).toContainText(rlt.t("ask.jv.cancel_note"));
      await expect(page.getByTestId("jv-working")).toHaveCount(0);
      await shot(page, "popup-cancelled", locale);
      await expect(err.getByRole("button", { name: rlt.t("ask.jv.retry") })).toBeVisible();
    });

    test("Javis tra loi tu brain khac: khung do + duong may chu bao + 'Dung brain nay'; cau tra loi KHONG duoc luu", async ({ page, rlt }) => {
      await openJavisAsk(rlt, locale);
      await page.evaluate(() => { (window as any).__rlt.jvScenario = "mismatch"; });
      await ta(rlt).fill("Question");
      await sendBtn(rlt).click();
      const wb = page.getByTestId("jv-wrong-brain");
      await expect(wb).toContainText(rlt.t("ask.jv.wrong_brain", { path: "/srv/javis/brains/Other" }));
      await expect(page.locator(".msg.assistant .bub").filter({ hasText: "Javis answer" })).toHaveCount(0);
      await shot(page, "popup-wrong-brain", locale);
      await page.getByTestId("jv-use-brain").click();
      expect((await rlt.calls("javis_ask_use_brain_anyway"))[0].args).toEqual({ brainId: 1, serverPath: "/srv/javis/brains/Other" });
      await expect(page.getByTestId("jv-use-brain")).toHaveCount(0);
    });

    test("khong xac nhan duoc brain: the vang va nut Xac minh brain", async ({ page, rlt }) => {
      await openJavisAsk(rlt, locale);
      await page.evaluate(() => { (window as any).__rlt.jvScenario = "unconfirmed"; });
      await ta(rlt).fill("Question");
      await sendBtn(rlt).click();
      await expect(page.getByTestId("jv-tag-unconf")).toContainText(rlt.t("ask.jv.brain_unconfirmed_tag"));
      await expect(page.getByTestId("jv-unconfirmed")).toContainText(rlt.t("ask.jv.brain_unconfirmed"));
      await shot(page, "popup-unconfirmed", locale);
      await page.getByTestId("jv-unconfirmed").getByRole("button", { name: rlt.t("ask.jv.verify_brain") }).click();
      await expect(page.getByTestId("jv-verify-dlg")).toBeVisible();
    });

    test("nhan Agent hien khi co dat; khong dat Agent thi khong co nhan (tuy chon)", async ({ page, rlt }) => {
      await openJavisAsk(rlt, locale, { javisAsk: { agent: "meeting-bot" } });
      await ta(rlt).fill("Q");
      await sendBtn(rlt).click();
      await expect(page.getByTestId("jv-agent")).toHaveText(rlt.t("ask.jv.agent_tag", { slug: "meeting-bot" }));
      const p2 = await page.context().newPage();
      await p2.close();
    });

    test("khong co Agent: khong co nhan Agent va van gui binh thuong", async ({ page, rlt }) => {
      await openJavisAsk(rlt, locale);
      await ta(rlt).fill("Q");
      await sendBtn(rlt).click();
      await expect(page.getByTestId("jv-tag-ok")).toBeVisible();
      await expect(page.getByTestId("jv-agent")).toHaveCount(0);
    });

    test("Javis chi nhan chu: menu dinh kem tat het, dan anh bi chan, khong gui anh/tai lieu/session", async ({ page, rlt }) => {
      await openJavisAsk(rlt, locale);
      await page.getByRole("button", { name: rlt.t("ask.doc.attach") }).click();
      const menu = page.getByTestId("jv-attach-menu");
      await expect(menu).toContainText(rlt.t("ask.jv.no_files"));
      for (const it of await menu.getByRole("menuitem").all()) await expect(it).toHaveAttribute("aria-disabled", "true");
      await shot(page, "popup-attach-disabled", locale);
      await page.keyboard.press("Escape");
      await expect(page.getByTestId("jv-text-only")).toContainText(rlt.t("ask.jv.text_only"));
      // Dan anh (clipboard chi co anh) -> bao ro, khay anh van rong.
      await ta(rlt).focus();
      await page.evaluate(() => {
        const dt = new DataTransfer();
        dt.items.add(new File([new Uint8Array([137, 80, 78, 71])], "x.png", { type: "image/png" }));
        document.querySelector("textarea")!.dispatchEvent(new ClipboardEvent("paste", { clipboardData: dt, bubbles: true, cancelable: true }));
      });
      await expect(page.getByText(rlt.t("ask.jv.no_images"))).toBeVisible();
      await expect(page.getByTestId("img-chip")).toHaveCount(0);
      expect(await rlt.calls("ai_image_add")).toHaveLength(0);
    });

    test("loi cua Javis hien bang chu cua khoa i18n, khong co chu tho tu may chu; mot so loi khong cho Thu lai", async ({ page, rlt }) => {
      await openJavisAsk(rlt, locale);
      const cases: [string, string, boolean][] = [
        ["provider_unauthorized", "ask.jv.err.token", true], ["javis_forbidden", "ask.jv.err.forbidden", true], ["javis_agent_not_found", "ask.jv.err.agent", false],
        ["javis_timeout", "ask.jv.timeout", true], ["javis_connection_lost", "ask.jv.lost", true],
      ];
      for (const [code, key, retry] of cases) {
        await page.evaluate(c => { (window as any).__rlt.jvScenario = "fail:" + c; }, code);
        await ta(rlt).fill("Q " + code);
        await sendBtn(rlt).click();
        const alert = page.getByRole("alert").filter({ hasText: rlt.t(key) }).last();
        await expect(alert).toBeVisible();
        expect(await alert.getByRole("button", { name: rlt.t("ask.jv.retry") }).count()).toBe(retry ? 1 : 0);
      }
    });

    test("D-4: cua so Hoi AI chi goi dung 4 lenh javis_ask_*, lenh nao cung khong tra token hay cau hinh", async ({ page, rlt }) => {
      await openJavisAsk(rlt, locale, { javisAsk: { consent: false } });
      await page.getByTestId("jv-consent").getByRole("button", { name: rlt.t("ask.jv.consent.ok") }).click();
      await ta(rlt).fill("Q");
      await sendBtn(rlt).click();
      await expect(page.locator(".msg.assistant .bub").last()).toContainText("Javis answer");
      const used = new Set((await jvCalls(rlt)).filter(c => c.startsWith("javis_ask_")));
      for (const c of used) expect(FOUR, `cua so ask-ai goi ${c}`).toContain(c);
      expect(used.has("javis_ask_status")).toBe(true);
      expect(await page.content()).not.toContain("token_saved_at");
    });
  });
}

test.describe("Hoi AI qua Javis: pt-PT khong tran nut trong cua so Hoi AI", () => {
  test("cua so nho 360x480: hop dong y, hop xac minh truoc, hop sai brain khong tran", async ({ page, rlt }) => {
    await page.setViewportSize({ width: 360, height: 480 });
    await openJavisAsk(rlt, "pt-PT", { javisAsk: { consent: false, brains: [{ label: "EMBA com um nome muito comprido para testar", path: P1, state: "unverified" }] } });
    await noButtonOverflow(page, '[data-testid="jv-consent"]');
    await page.getByTestId("jv-consent").getByRole("button", { name: rlt.t("ask.jv.consent.ok") }).click();
    await ta(rlt).fill("Pergunta");
    await sendBtn(rlt).click();
    await noButtonOverflow(page, '[data-testid="ask-popup"]');
    await page.getByTestId("jv-send-anyway").click();
    await page.evaluate(() => { (window as any).__rlt.jvScenario = "mismatch"; });
    await expect(page.getByTestId("jv-verify-first")).toHaveCount(0);
    await ta(rlt).fill("Outra");
    await sendBtn(rlt).click();
    await expect(page.getByTestId("jv-wrong-brain")).toBeVisible();
    await noButtonOverflow(page, '[data-testid="ask-popup"]');
    await shot(page, "popup-360x480", "pt-PT");
  });
});
