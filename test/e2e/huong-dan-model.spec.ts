// Nut "?" va hop thoai huong dan cai dat model (spec-huong-dan-model.md, AC-HM-01..19). Lop Tauri la gia: lenh mo link chi duoc ghi lai.
// Chay o ca hai project: chromium (UA Mac, mo dau o tab macOS) va chromium-win (UA Windows, mo dau o tab Windows).
import { test, expect, type Rlt } from "./fixtures.ts";
import type { Page } from "@playwright/test";

const TOPICS = ["gemini", "openai", "ollama", "compat", "claude", "codex", "agy"] as const;
const PROV: Record<string, string> = { gemini: "gemini", openai: "openai", ollama: "ollama", compat: "compat", claude: "claude_cli", codex: "codex_cli", agy: "antigravity_cli" };
const LABEL: Record<string, string> = { gemini: "ai.provider.gemini", openai: "ai.provider.openai", ollama: "ai.provider.ollama", compat: "ai.provider.compat", claude: "ai.provider.claudecli", codex: "ai.provider.codexcli", agy: "ai.provider.antigravitycli" };
const plain = (s: string) => s.replace(/`/g, "").replace(/'</g, "<").replace(/<'/g, "<");

async function openTab(page: Page, rlt: Rlt) {
  await rlt.nav("nav.settings").click();
  await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t("set.tab.translate") }).click();
  await rlt.aiAdv(); // hoan-thien-1: danh sach day du nam trong muc "Nang cao"
  await expect(page.getByTestId("model-radiogroup")).toBeVisible();
}
const qbtn = (page: Page, t: string) => page.getByTestId(`model-help-${t}`);
const dlg = (page: Page, t: string) => page.getByTestId(`help-dialog-${t}`);

for (const loc of ["en", "pt-PT"] as const) {
  test.describe(`Huong dan model (${loc})`, () => {
    test.beforeEach(async ({ page, rlt }) => { await rlt.open({ locale: loc }); await openTab(page, rlt); });

    test("AC-HM-01/02: 7 nut ? (dong Khong chon khong co), ten truy cap, aria-haspopup, vung bam >= 24 px", async ({ page, rlt }) => {
      await expect(page.locator('[data-testid^="model-help-"]')).toHaveCount(7);
      const group = page.getByRole("radiogroup", { name: rlt.t("ask.model.pick") });
      await expect(group.locator('input[type="radio"]')).toHaveCount(8); // 7 nha cung cap + Khong chon
      await expect(group.locator("label", { hasText: rlt.t("ask.model.none") }).locator("xpath=..").locator("button")).toHaveCount(0);
      for (const t of TOPICS) {
        const b = qbtn(page, t);
        await expect(b).toHaveAttribute("type", "button");
        await expect(b).toHaveAttribute("aria-haspopup", "dialog");
        await expect(b).toHaveAccessibleName(rlt.t("help.model.btn", { provider: rlt.t(LABEL[t]) }));
        const box = (await b.boundingBox())!;
        expect(box.width).toBeGreaterThanOrEqual(24); expect(box.height).toBeGreaterThanOrEqual(24);
        await expect(b.locator("svg")).toHaveAttribute("aria-hidden", "true");
      }
    });

    test("AC-HM-03/04: bam ? mo dung hop thoai co tieu de, khong goi luu, khong doi radio, khong goi mang", async ({ page, rlt }) => {
      const reqs: string[] = [];
      page.on("request", r => { if (!r.url().startsWith("data:")) reqs.push(r.url()); });
      await page.getByTestId("model-radiogroup").locator('input[value="openai"]').check();
      const before = (await rlt.calls("ai_save_settings")).length;
      for (const t of TOPICS) {
        reqs.length = 0;
        await qbtn(page, t).click();
        const d = dlg(page, t);
        await expect(d).toBeVisible();
        await expect(d).toHaveAttribute("role", "dialog");
        await expect(d).toHaveAttribute("aria-modal", "true");
        await expect(d).toHaveAccessibleName(rlt.t("help.model.title", { provider: rlt.t(LABEL[t]) }));
        expect(reqs, `${t}: mo hop thoai khong duoc goi mang`).toEqual([]);
        await d.getByTestId("help-close").click();
        await expect(d).toHaveCount(0);
      }
      expect((await rlt.calls("ai_save_settings")).length).toBe(before);
      expect((await rlt.calls("ai_help_open_link")).length).toBe(0);
      await expect(page.getByTestId("model-radiogroup").locator('input[value="openai"]')).toBeChecked();
    });

    test("AC-HM-05/06: Esc chi dong hop thoai va tra tieu diem ve dung nut ?; nut Dong va nen mo cung dong", async ({ page, rlt }) => {
      for (const t of ["ollama", "agy"] as const) {
        await qbtn(page, t).click();
        await expect(dlg(page, t)).toBeVisible();
        await page.keyboard.press("Escape");
        await expect(dlg(page, t)).toHaveCount(0);
        await expect(qbtn(page, t)).toBeFocused();
        await expect(page.getByTestId("model-radiogroup")).toBeVisible(); // Cai dat KHONG bi dong
      }
      await qbtn(page, "gemini").click();
      await page.getByTestId("help-close").click();
      await expect(dlg(page, "gemini")).toHaveCount(0);
      await expect(qbtn(page, "gemini")).toBeFocused();
      await qbtn(page, "claude").click();
      await page.getByTestId("model-help-layer").click({ position: { x: 4, y: 4 } });
      await expect(dlg(page, "claude")).toHaveCount(0);
      await expect(qbtn(page, "claude")).toBeFocused();
    });

    test("AC-HM-07: Tab toi duoc nut ?, Enter va Space deu mo; tieu diem vao tieu de; Tab/Shift+Tab xoay vong trong hop; nen bi khoa", async ({ page, rlt }) => {
      await qbtn(page, "gemini").focus();
      await page.keyboard.press("Enter");
      await expect(dlg(page, "gemini")).toBeVisible();
      await expect(dlg(page, "gemini").getByRole("heading")).toBeFocused();
      await page.keyboard.press("Escape");
      await qbtn(page, "gemini").focus();
      await page.keyboard.press("Space");
      await expect(dlg(page, "gemini")).toBeVisible();
      const inside = () => page.evaluate(() => !!document.activeElement?.closest('[role="dialog"]'));
      for (let i = 0; i < 25; i++) { await page.keyboard.press("Tab"); expect(await inside()).toBe(true); }
      for (let i = 0; i < 25; i++) { await page.keyboard.press("Shift+Tab"); expect(await inside()).toBe(true); }
      // Tab dau tien sau tieu de la nut Dong, roi den chon he dieu hanh
      await dlg(page, "gemini").getByRole("heading").focus();
      await page.keyboard.press("Tab");
      await expect(page.getByTestId("help-close")).toBeFocused();
      await page.keyboard.press("Tab");
      await expect(dlg(page, "gemini").getByRole("tab", { selected: true })).toBeFocused();
      // Nen la inert: khong bam duoc nut ? ben duoi
      await expect(page.locator(".app")).toHaveAttribute("inert", "");
      await page.keyboard.press("Escape");
      await expect(page.locator(".app")).not.toHaveAttribute("inert", "");
    });

    test("AC-HM-08/09: ol that, lenh trong code, nut chep co ten theo buoc, status, tablist co nhan, ghi chu role=note", async ({ page, rlt }) => {
      await page.context().grantPermissions(["clipboard-read", "clipboard-write"]).catch(() => {});
      await qbtn(page, "claude").click();
      const d = dlg(page, "claude");
      await expect(d.getByRole("tablist", { name: rlt.t("help.model.os") })).toBeVisible();
      const ol = d.getByTestId("help-steps");
      expect(await ol.evaluate(el => el.tagName)).toBe("OL");
      const first = d.locator('.cmd button[aria-label]').first();
      await expect(first).toHaveAccessibleName(rlt.t("help.model.copy", { n: "1" }));
      await expect(d.locator(".cmd code").first()).toBeVisible();
      await expect(d.getByTestId("help-risk")).toHaveAttribute("role", "note");
      await expect(d.getByTestId("help-status")).toHaveAttribute("role", "status");
      await expect(d.getByTestId("help-status")).toHaveText("");
      const cmd = await d.locator(".cmd code").first().innerText();
      await first.click();
      await expect(d.getByTestId("help-status")).toHaveText(rlt.t("help.model.copied"));
      expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(cmd);
      // Khong tu bien mat (khong phai toast)
      await page.waitForTimeout(1500);
      await expect(d.getByTestId("help-status")).toHaveText(rlt.t("help.model.copied"));
      await expect(d.locator("svg:not([aria-hidden])")).toHaveCount(0);
    });

    test("AC-HM-10/11/12: buoc dung thu tu, dung ngon ngu, he dieu hanh mo dau theo may, tab kia doi ngay, URL la chu chon duoc", async ({ page, rlt }, info) => {
      const win = info.project.name === "chromium-win";
      await qbtn(page, "ollama").click();
      const d = dlg(page, "ollama");
      await expect(d.getByRole("tab", { selected: true })).toHaveText(win ? "Windows" : "macOS");
      const items = d.getByTestId("help-steps").locator("> li");
      await expect(items).toHaveCount(4);
      await expect(items.first()).toContainText(plain(rlt.t(win ? "help.model.ollama.s2w" : "help.model.ollama.s1m")).slice(0, 40));
      await expect(d.getByText("OllamaSetup.exe")).toHaveCount(win ? 1 : 0);
      await d.getByRole("tab", { name: win ? "macOS" : "Windows" }).click();
      await expect(d.getByText("OllamaSetup.exe")).toHaveCount(win ? 0 : 1);
      await expect(d.getByText(plain(rlt.t("help.model.ollama.s3m")).slice(0, 30))).toHaveCount(win ? 1 : 0);
      // URL: chu that, chon duoc (user-select), khong chi la lien ket an
      const url = d.getByTestId("help-url");
      await expect(url).toHaveText("ollama.com/download");
      expect(await url.evaluate(el => getComputedStyle(el).userSelect)).toBe("all");
      // Cac cap mui ten doi tab
      const sel = d.getByRole("tab", { selected: true });
      await sel.focus(); await page.keyboard.press("ArrowLeft"); await expect(d.getByRole("tab", { name: "macOS", selected: true })).toBeFocused();
      await page.keyboard.press("ArrowRight"); await expect(d.getByRole("tab", { name: "Windows", selected: true })).toBeFocused();
    });

    test("AC-HM-10: du buoc cho ca 7 chu de va hai he dieu hanh, ngon ngu giao dien", async ({ page, rlt }) => {
      for (const t of TOPICS) {
        await qbtn(page, t).click();
        const d = dlg(page, t);
        for (const os of ["macOS", "Windows"]) {
          await d.getByRole("tab", { name: os }).click();
          expect(await d.getByTestId("help-steps").locator("> li").count(), `${t}/${os}`).toBeGreaterThanOrEqual(4);
        }
        await expect(d.getByRole("heading")).toHaveText(rlt.t("help.model.title", { provider: rlt.t(LABEL[t]) }));
        await page.keyboard.press("Escape");
      }
    });

    test("AC-HM-13/14/15: ghi chu khoa theo he dieu hanh, khong co o nhap, ngay kiem; nut Den o khoa dong hop va dua tieu diem vao dung o", async ({ page, rlt }, info) => {
      const win = info.project.name === "chromium-win";
      for (const t of ["gemini", "openai", "compat"] as const) {
        await qbtn(page, t).click();
        const d = dlg(page, t);
        await expect(d.getByTestId("help-keynote")).toHaveText(rlt.t(win ? "help.model.keywin" : "help.model.keymac"));
        await expect(d.getByTestId("help-keynote")).toContainText(win ? /Credential Manager|Gestor de Credenciais/ : /Keychain/);
        await d.getByRole("tab", { name: win ? "macOS" : "Windows" }).click();
        await expect(d.getByTestId("help-keynote")).toHaveText(rlt.t(win ? "help.model.keymac" : "help.model.keywin"));
        await expect(d.locator('input, textarea, select')).toHaveCount(0);
        await expect(d.locator("footer")).toContainText(rlt.t("help.model.checked"));
        await d.getByTestId("help-gofield").click();
        await expect(d).toHaveCount(0);
        await expect(page.locator(`[data-keyfield="${PROV[t]}"]`)).toBeFocused();
      }
      for (const t of ["ollama", "claude", "codex", "agy"] as const) {
        await qbtn(page, t).click();
        await expect(dlg(page, t).getByTestId("help-gofield")).toHaveCount(0);
        await expect(dlg(page, t).locator("footer")).toContainText(rlt.t("help.model.checked"));
        await page.keyboard.press("Escape");
      }
    });

    test("AC-HM-16: the CLI hien lai canh bao rui ro o dau hop; agy co them ghi chu khoa yeu", async ({ page, rlt }) => {
      for (const t of ["claude", "codex", "agy"] as const) {
        await qbtn(page, t).click();
        await expect(dlg(page, t).getByTestId("help-risk")).toHaveText(rlt.t("set.cli.risk"));
        await page.keyboard.press("Escape");
      }
      await qbtn(page, "agy").click();
      await expect(dlg(page, "agy").getByRole("note").nth(1)).toHaveText(rlt.t("set.cli.need.agy"));
      await page.keyboard.press("Escape");
      for (const t of ["gemini", "openai", "ollama", "compat"] as const) {
        await qbtn(page, t).click();
        await expect(dlg(page, t).getByTestId("help-risk")).toHaveCount(0);
        await page.keyboard.press("Escape");
      }
    });

    test("AC-HM-17: Open in browser chi gui TEN chu de; loi thi hien cau bao loi, dia chi van doc duoc", async ({ page, rlt }) => {
      await qbtn(page, "codex").click();
      const d = dlg(page, "codex");
      await d.getByTestId("help-open").click();
      await expect.poll(async () => (await rlt.calls("ai_help_open_link")).length).toBe(1);
      const c = (await rlt.calls("ai_help_open_link"))[0];
      expect(c.args).toEqual({ topic: "codex" });
      await expect(d.getByTestId("help-status")).toHaveText("");
      await rlt.setFail("ai_help_open_link", "open_failed");
      await d.getByTestId("help-open").click();
      await expect(d.getByTestId("help-status")).toHaveText(rlt.t("help.model.openfail"));
      await expect(d.getByTestId("help-url")).toHaveText("github.com/openai/codex");
      // Khong bao gio gui URL
      for (const call of await rlt.calls("ai_help_open_link")) expect(JSON.stringify(call.args)).not.toMatch(/https?:|\./);
    });

    test("AC-HM-18: ngoai tuyen van mo va hien du noi dung", async ({ page, rlt }) => {
      await page.context().setOffline(true);
      for (const t of TOPICS) {
        await qbtn(page, t).click();
        const d = dlg(page, t);
        await expect(d.getByTestId("help-steps").locator("> li").first()).toBeVisible();
        await expect(d.getByTestId("help-url")).toBeVisible();
        await page.keyboard.press("Escape");
      }
      await page.context().setOffline(false);
    });

    test("AC-HM-19: rong toi da 560 px, cao toi da 80% cua so, noi dung cuon ben trong; 360 px khong tran ngang trong hop", async ({ page, rlt }) => {
      await qbtn(page, "agy").click();
      const d = dlg(page, "agy");
      let box = (await d.boundingBox())!;
      expect(box.width).toBeLessThanOrEqual(560.5);
      expect(box.height).toBeLessThanOrEqual(page.viewportSize()!.height * 0.8 + 1);
      const body = d.locator(".dbody");
      expect(await body.evaluate(el => el.scrollHeight > el.clientHeight)).toBe(true); // noi dung dai: cuon trong hop, header/footer van dung yen
      await expect(page.getByTestId("help-close")).toBeInViewport();
      await expect(d.locator("footer")).toBeInViewport();
      await page.setViewportSize({ width: 360, height: 640 });
      box = (await d.boundingBox())!;
      expect(box.x).toBeGreaterThanOrEqual(0); expect(box.x + box.width).toBeLessThanOrEqual(360.5);
      expect(await d.evaluate(el => el.scrollWidth <= el.clientWidth + 1)).toBe(true);
      expect(await body.evaluate(el => el.scrollWidth <= el.clientWidth + 1)).toBe(true);
    });
  });
}
