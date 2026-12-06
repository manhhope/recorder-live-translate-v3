// Dan anh vao Hoi AI (ADR-22 phan 3, US-74..79): anh chi vao tu su kien `paste` cua o chat (khong quyen clipboard), di sang Rust dang
// nhi phan tho, o lai trong RAM, KHONG vao lich su. Lop Tauri la gia (tauri-mock.ts). Chay tren chromium va chromium-win.
// Dan that bang Windows+Shift+S roi Ctrl+V (WebView2) KHONG kiem duoc o day: xem docs/dan-anh-bao-cao.md (CHUA KIEM).
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { test, expect, type Rlt } from "./fixtures.ts";

const withAi = { aiKeys: { gemini: true, openai: true } };

type Item = { kind: "png" | "jpeg" | "gif" | "badpng" | "text"; size?: number; text?: string };

/** Gia su kien dan: DataTransfer that + ClipboardEvent(paste) gui vao o chat. Tra ve `defaultPrevented` (co chan dan mac dinh khong). */
async function paste(rlt: Rlt, items: Item[]): Promise<boolean> {
  return rlt.page.evaluate(async (its) => {
    const dt = new DataTransfer();
    for (const it of its) {
      if (it.kind === "text") { dt.setData("text/plain", it.text ?? ""); continue; }
      const n = it.size ?? 64;
      const bytes = new Uint8Array(n);
      const head = it.kind === "png" ? [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a] : it.kind === "jpeg" ? [0xff, 0xd8, 0xff, 0xe0] : it.kind === "gif" ? [0x47, 0x49, 0x46, 0x38] : [1, 2, 3, 4];
      bytes.set(head);
      const type = it.kind === "png" || it.kind === "badpng" ? "image/png" : it.kind === "jpeg" ? "image/jpeg" : "image/gif";
      dt.items.add(new File([bytes], `clip.${type.split("/")[1]}`, { type }));
    }
    const ta = document.querySelector<HTMLTextAreaElement>("textarea.ta")!;
    ta.focus();
    const ev = new ClipboardEvent("paste", { clipboardData: dt, bubbles: true, cancelable: true });
    ta.dispatchEvent(ev);
    return ev.defaultPrevented;
  }, items);
}

async function openChat(rlt: Rlt, locale: "en" | "pt-PT", seed: Record<string, unknown> = {}) {
  await rlt.openAsk({ locale, ...withAi, aiDocConsent: { gemini: true, openai: true }, ...seed });
  await expect(rlt.page.getByTestId("ask-popup")).toBeVisible();
  const ok = rlt.btn("ask.consent.ok");
  if (await ok.isVisible().catch(() => false)) await ok.click();
  await expect(rlt.btn("ask.chip.summary")).toBeEnabled();
}
const tray = (rlt: Rlt) => rlt.page.getByTestId("img-tray");
const send = (rlt: Rlt) => rlt.page.getByRole("button", { name: rlt.t("common.send") });
const asks = (rlt: Rlt) => rlt.page.evaluate(() => (window as any).__rlt.aiAsks ?? []);

for (const locale of ["en", "pt-PT"] as const) {
  test.describe(`Dan anh vao Hoi AI (${locale})`, () => {
    test("T-74 dan PNG: khay hien anh thu nho, dem 1/4, byte di sang Rust dang nhi phan, dan mac dinh bi chan; go anh thi khay mat", async ({ rlt }) => {
      await openChat(rlt, locale);
      expect(await paste(rlt, [{ kind: "png", size: 300 }])).toBe(true);
      await expect(rlt.page.getByTestId("img-thumb-1")).toBeVisible();
      await expect(tray(rlt)).toContainText("1/4");
      await expect(tray(rlt)).toHaveAttribute("aria-label", rlt.t("ask.img.tray_label").replace("{n}", "1").replace("{max}", "4"));
      const adds = await rlt.calls("ai_image_add");
      expect(adds.length).toBe(1);
      expect(adds[0].args.bytes).toBe(300); // than nhi phan tho: do dai that, khong phai chuoi base64
      await expect(rlt.page.locator("textarea.ta")).toHaveValue("");
      await rlt.page.getByTestId("img-remove-1").click();
      await expect(tray(rlt)).toHaveCount(0);
      expect((await rlt.calls("ai_image_remove")).length).toBe(1);
    });

    test("T-74b chi PNG/JPEG: GIF, chu, hoac chu kem anh thi KHONG lam gi (giu dan chu mac dinh)", async ({ rlt }) => {
      await openChat(rlt, locale);
      expect(await paste(rlt, [{ kind: "gif" }])).toBe(false);
      expect(await paste(rlt, [{ kind: "text", text: "xin chao" }])).toBe(false);
      expect(await paste(rlt, [{ kind: "text", text: "xin chao" }, { kind: "png" }])).toBe(false);
      expect(await rlt.calls("ai_image_add")).toEqual([]);
      await expect(tray(rlt)).toHaveCount(0);
      expect(await paste(rlt, [{ kind: "jpeg", size: 120 }])).toBe(true);
      await expect(rlt.page.getByTestId("img-thumb-1")).toBeVisible();
      expect((await rlt.calls("ai_image_add")).length).toBe(1);
    });

    test("T-75 gioi han: toi da 4 anh (anh thu 5 bao loi, khay giu 4); byte sai thi bao dinh dang; qua 32 MB thi bao qua lon", async ({ rlt }) => {
      await openChat(rlt, locale);
      for (let i = 0; i < 4; i++) await paste(rlt, [{ kind: "png", size: 100 + i }]);
      await expect(rlt.page.getByTestId("img-thumb-4")).toBeVisible();
      await paste(rlt, [{ kind: "png" }]);
      await expect(rlt.page.getByTestId("img-error")).toContainText(rlt.t("ask.img.too_many").replace("{max}", "4"));
      await expect(rlt.page.getByTestId("img-thumb-5")).toHaveCount(0);
      expect((await rlt.calls("ai_image_add")).length).toBe(4); // anh thu 5 bi chan truoc khi gui sang Rust
      await rlt.page.getByTestId("img-remove-1").click();
      await rlt.page.getByTestId("img-remove-1").click();
      await paste(rlt, [{ kind: "badpng" }]);
      await expect(rlt.page.getByTestId("img-error")).toContainText(rlt.t("ask.img.bad_format"));
      await expect(rlt.page.getByTestId("img-thumb-3")).toHaveCount(0);
      await paste(rlt, [{ kind: "png", size: 33 * 1024 * 1024 }]);
      await expect(rlt.page.getByTestId("img-error")).toContainText("33 MB");
      expect((await rlt.calls("ai_image_add")).length).toBe(5); // 4 + 1 sai dinh dang; anh 33 MB khong duoc gui di
    });

    test("T-75b anh lon bi thu nho: bao thong tin (khong phai loi), kem kich thuoc moi", async ({ rlt }) => {
      await openChat(rlt, locale);
      await paste(rlt, [{ kind: "png", size: 1_500_000 }]);
      await expect(rlt.page.getByTestId("img-info")).toContainText("2048x1152");
      await expect(rlt.page.getByTestId("img-thumb-1")).toBeVisible();
    });

    test("T-76 chua dong y gui anh: Gui mo hop dong y, KHONG goi ai_ask; Huy giu anh; Dong y thi gui kem image_id, khay trong, tin co chu thich", async ({ rlt }) => {
      await openChat(rlt, locale);
      await paste(rlt, [{ kind: "png", size: 200 }]);
      await expect(send(rlt)).toBeDisabled(); // chua co chu: bao can chu
      await expect(rlt.page.getByTestId("img-error")).toContainText(rlt.t("ask.img.need_text"));
      await rlt.page.locator("textarea.ta").fill("what is in this picture?");
      await send(rlt).click();
      const box = rlt.page.getByTestId("img-consent");
      await expect(box).toBeVisible();
      await expect(box).toContainText(rlt.t("ask.img.consent_title").replace("{provider}", rlt.t("ai.provider.gemini")));
      expect(await asks(rlt)).toEqual([]); // chua gui gi
      await rlt.btn("common.cancel", box).click();
      await expect(box).toHaveCount(0);
      await expect(rlt.page.getByTestId("img-thumb-1")).toBeVisible(); // Huy giu anh
      await send(rlt).click();
      await rlt.btn("ask.img.consent_accept", rlt.page.getByTestId("img-consent")).click();
      await expect(rlt.page.getByTestId("img-chip")).toContainText(rlt.t("ask.img.sent_one"));
      const a = await asks(rlt);
      expect(a.length).toBe(1);
      expect(a[0].attach_image_ids).toEqual([1]);
      expect((await rlt.calls("ai_image_accept_consent"))[0].args).toEqual({ provider: "gemini" });
      await expect(tray(rlt)).toHaveCount(0);
      await expect(rlt.page.locator("textarea.ta")).toHaveValue("");
    });

    test("T-77 anh KHONG vao lich su: tin chi co image_count; nap lai tin nhan khong co byte hay data URL; tin cu co dong 'khong gui lai'", async ({ rlt }) => {
      await openChat(rlt, locale, { aiImageConsent: { gemini: true } });
      await paste(rlt, [{ kind: "png", size: 200 }, { kind: "png", size: 210 }]);
      await rlt.page.locator("textarea.ta").fill("compare these");
      await send(rlt).click();
      await expect(rlt.page.getByTestId("img-chip")).toContainText(rlt.t("ask.img.sent_many").replace("{n}", "2"));
      await expect(rlt.page.getByTestId("img-consent")).toHaveCount(0); // da dong y tu truoc
      await rlt.page.locator("textarea.ta").fill("and now only text");
      await send(rlt).click();
      await expect(rlt.page.getByText("and now only text").first()).toBeVisible();
      await expect(rlt.page.getByTestId("img-chip")).toContainText(rlt.t("ask.img.sent_old"));
      const a = await asks(rlt);
      expect(a[1].attach_image_ids).toEqual([]); // anh khong tu di kem tin sau
      const body = await rlt.page.evaluate(async () => JSON.stringify(await (window as any).__TAURI_INTERNALS__.invoke("ai_list_messages", { conversationId: 1 })));
      const list = JSON.parse(body) as { role: string; image_count: number }[];
      expect(list.filter(m => m.role === "user").map(m => m.image_count)).toEqual([2, 0]); // chi con SO anh
      expect(body).not.toContain("data:image");
    });

    test("T-78 nha cung cap khong doc duoc anh (CLI): canh bao ro, khoa Gui, giu anh, KHONG goi ai_ask (khong gui chu khong)", async ({ rlt }) => {
      await openChat(rlt, locale, { aiImageConsent: { gemini: true } });
      await paste(rlt, [{ kind: "png", size: 200 }]);
      await rlt.page.locator("textarea.ta").fill("read this");
      await expect(send(rlt)).toBeEnabled();
      await rlt.page.getByLabel(rlt.t("ask.model.pick")).selectOption("claude_cli");
      const sheet = rlt.page.getByRole("alertdialog").first();
      await sheet.getByLabel(rlt.t("ai.consent.cli.check")).check();
      await rlt.btn("ask.consent.ok", sheet).click();
      const err = rlt.page.getByTestId("img-error");
      await expect(err).toContainText(rlt.t("ask.img.no_vision_cli").replace("{provider}", rlt.t("ai.provider.claudecli")));
      await expect(send(rlt)).toBeDisabled();
      await expect(rlt.page.getByTestId("img-thumb-1")).toBeVisible(); // anh van o trong khay
      expect(await asks(rlt)).toEqual([]);
      // Doi sang nha cung cap doc duoc anh thi gui duoc, anh con nguyen.
      await rlt.page.getByLabel(rlt.t("ask.model.pick")).selectOption("gemini");
      await expect(send(rlt)).toBeEnabled();
      await expect(rlt.page.getByTestId("img-thumb-1")).toBeVisible();
    });

test("T-78c Codex CLI doc duoc anh (spike S4): van phai dong y gui anh rieng cho Codex, roi moi gui kem image_id; dong y cua Gemini khong mo Codex", async ({ rlt }) => {
      await openChat(rlt, locale, { aiImageConsent: { gemini: true } });
      await paste(rlt, [{ kind: "png", size: 200 }]);
      await rlt.page.locator("textarea.ta").fill("what colour is this?");
      await rlt.page.getByLabel(rlt.t("ask.model.pick")).selectOption("codex_cli");
      const sheet = rlt.page.getByRole("alertdialog").first();
      await sheet.getByLabel(rlt.t("ai.consent.cli.check")).check();
      await rlt.btn("ask.consent.ok", sheet).click();
      await expect(rlt.page.getByTestId("img-error")).toHaveCount(0); // khong con bao "khong doc duoc anh"
      await expect(send(rlt)).toBeEnabled();
      await send(rlt).click();
      const box = rlt.page.getByTestId("img-consent");
      await expect(box).toBeVisible(); // dong y gui anh cua Gemini KHONG mo Codex
      await expect(box).toContainText(rlt.t("ask.img.consent_title").replace("{provider}", rlt.t("ai.provider.codexcli")));
      expect(await asks(rlt)).toEqual([]);
      await expect(rlt.btn("ask.img.consent_accept", box)).toBeDisabled(); // CLI: can tick o xac nhan truoc
      await box.getByLabel(rlt.t("ai.consent.cli.check")).check();
      await rlt.btn("ask.img.consent_accept", box).click();
      await expect(rlt.page.getByTestId("img-chip")).toContainText(rlt.t("ask.img.sent_one"));
      const a = await asks(rlt);
      expect(a.length).toBe(1);
      expect((await rlt.calls("ai_ask"))[0].args.params.provider).toBe("codex_cli");
      expect(a[0].attach_image_ids).toEqual([1]);
      expect((await rlt.calls("ai_image_accept_consent"))[0].args).toEqual({ provider: "codex_cli" });
    });

        test("T-78b anh het han (da bi go o Rust): Gui bao 'khong con' va don khay, khong gui chu khong", async ({ rlt }) => {
      await openChat(rlt, locale, { aiImageConsent: { gemini: true } });
      await paste(rlt, [{ kind: "png", size: 200 }]);
      await expect(rlt.page.getByTestId("img-thumb-1")).toBeVisible(); // doi anh vao xong (lenh IPC bat dong bo) roi moi go
      const rm = await rlt.page.evaluate(() => (window as any).__TAURI_INTERNALS__.invoke("ai_image_remove", { imageId: 1 }));
      expect(rm).toBe(true);
      await rlt.page.locator("textarea.ta").fill("hello");
      await send(rlt).click();
      await expect(rlt.page.getByRole("alert").filter({ hasText: rlt.t("ask.img.expired") })).toBeVisible();
      await expect(tray(rlt)).toHaveCount(0);
      expect((await rlt.calls("ai_ask")).length).toBe(1); // lenh co goi, Rust tu choi (khong co tin nao duoc tao)
      expect(await asks(rlt)).toEqual([]);
      await expect(rlt.page.locator(".msg.user")).toHaveCount(0);
    });

    test("T-79 menu kep giay co goi y dan anh; chon nha cung cap khi co anh thi hien 'Doc duoc anh'", async ({ rlt }) => {
      await openChat(rlt, locale);
      await rlt.page.getByRole("button", { name: rlt.t("ask.doc.attach") }).click();
      await expect(rlt.page.getByTestId("img-paste-hint")).toHaveText(rlt.t("ask.img.paste_hint"));
      await rlt.page.keyboard.press("Escape");
      await paste(rlt, [{ kind: "png", size: 100 }]);
      await expect(rlt.page.getByTestId("img-thumb-1")).toBeVisible(); // anh vao khay (IPC bat dong bo) roi nhan cac dong chon
      const opts = await rlt.page.getByLabel(rlt.t("ask.model.pick")).locator("option").allTextContents();
      expect(opts.some(o => o.includes(rlt.t("ask.img.capability_yes")))).toBe(true);
      expect(opts.some(o => o.includes(rlt.t("ask.img.capability_no")))).toBe(true);
    });

    test("cai dat: thu hoi dong y gui anh (chi o cua so main)", async ({ page, rlt }) => {
      await rlt.open({ locale, ...withAi });
      await rlt.nav("nav.settings").click();
      await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t("set.tab.translate") }).click();
      await rlt.aiAdv();
      const row = page.getByTestId("img-consent-row").filter({ hasText: rlt.t("ai.provider.gemini") });
      await expect(row).toContainText(rlt.t("set.img.consent.off"));
      await rlt.setFail("ai_image_revoke_consent", null);
      await page.evaluate(() => (window as any).__TAURI_INTERNALS__.invoke("ai_image_accept_consent", { provider: "gemini" }));
      await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t("set.tab.general") }).click().catch(() => {});
      await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t("set.tab.translate") }).click();
      await rlt.aiAdv();
      await expect(row).toContainText(rlt.t("set.img.consent.on"));
      await page.getByTestId("img-revoke-gemini").click();
      await expect(row).toContainText(rlt.t("set.img.consent.off"));
      expect((await rlt.calls("ai_image_revoke_consent"))[0].args).toEqual({ provider: "gemini" });
    });
  });
}

test("i18n: moi khoa ask.img.* co o en va pt-PT, cung bien, khong dau gach ngang dai, khong tieng Viet", () => {
  const load = (l: string) => JSON.parse(readFileSync(resolve(import.meta.dirname, `../../src/locales/${l}.json`), "utf8")) as Record<string, string>;
  const en = load("en"), pt = load("pt-PT");
  const keys = Object.keys(en).filter(k => k.startsWith("ask.img.") || k.startsWith("set.img."));
  expect(keys.length).toBeGreaterThanOrEqual(25);
  const vars = (s: string) => (s.match(/\{[a-z]+\}/g) ?? []).sort().join();
  for (const k of keys) {
    expect(pt[k], `thieu ${k} o pt-PT`).toBeTruthy();
    expect(vars(pt[k]), `bien khac nhau o ${k}`).toBe(vars(en[k]));
    expect(en[k] + pt[k]).not.toContain("—");
    expect(en[k]).not.toMatch(/[ăâđêôơưĂÂĐÊÔƠƯạảãầấậẩẫằắặẳẵẹẻẽềếệểễịỉĩọỏõồốộổỗờớợởỡụủũừứựửữỳỵỷỹ]/);
  }
});
