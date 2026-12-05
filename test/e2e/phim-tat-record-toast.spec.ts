// ADR-22: phim tat record_toggle (QD-4), toast shell://notice (QD-5) va hai cong tac Hoi AI o tab Chung.
import { test, expect } from "./fixtures.ts";

const emitShortcut = (page: any, action: string) => page.evaluate((a: string) => (window as any).__rlt.emitEvent("shell://shortcut", a), action);
const emitNotice = (page: any, p: unknown) => page.evaluate((x: unknown) => (window as any).__rlt.emitEvent("shell://notice", x), p);

test.describe("Phim tat record_toggle (QD-4)", () => {
  test("chua ghi: sang man Ghi va bat dau ghi voi cai dat hien tai", async ({ page, rlt }) => {
    await rlt.open();
    await rlt.nav("nav.sessions").click();
    expect(await rlt.calls("session_start")).toHaveLength(0);
    await emitShortcut(page, "record_toggle");
    await expect.poll(async () => (await rlt.calls("session_start")).length).toBe(1);
    await expect(rlt.btn("tool.pause")).toBeVisible();
    expect(await rlt.calls("shell_show_main")).toHaveLength(0);
  });

  test("dang ghi: dung phien (session_stop)", async ({ page, rlt }) => {
    await rlt.open();
    await rlt.startRecording();
    await emitShortcut(page, "record_toggle");
    await expect.poll(async () => (await rlt.calls("session_stop")).length).toBe(1);
    await expect(rlt.btn("tool.pause")).toHaveCount(0);
  });

  test("thieu khoa API: khong ghi, hien cua so chinh (shell_show_main) de nguoi dung xu ly", async ({ page, rlt }) => {
    await rlt.open({ hasKey: false });
    await emitShortcut(page, "record_toggle");
    await expect.poll(async () => (await rlt.calls("shell_show_main")).length).toBe(1);
    expect(await rlt.calls("session_start")).toHaveLength(0);
  });

  test("thieu dong y: khong ghi, hien cua so chinh", async ({ page, rlt }) => {
    await rlt.open({ consent: false });
    await emitShortcut(page, "record_toggle");
    await expect.poll(async () => (await rlt.calls("shell_show_main")).length).toBe(1);
    expect(await rlt.calls("session_start")).toHaveLength(0);
  });

  test("hanh dong khac cua shell://shortcut khong kich hoat ghi", async ({ page, rlt }) => {
    await rlt.open();
    await emitShortcut(page, "subtitle_toggle");
    await page.waitForTimeout(300);
    expect(await rlt.calls("session_start")).toHaveLength(0);
  });
});

test.describe("Toast thong bao tu vo ung dung (QD-5)", () => {
  test("hien cau da dich cua Rust, co chi tiet ngan; nut dong an toast", async ({ page, rlt }) => {
    await rlt.open();
    await emitNotice(page, { key: "shell.shortcut.err.taken", text: "Atalho em uso por outra app", detail: "CommandOrControl+Alt+O" });
    const t = page.getByTestId("toast");
    await expect(t).toContainText("Atalho em uso por outra app");
    await expect(t).toContainText("CommandOrControl+Alt+O");
    await page.getByTestId("toast-close").click();
    await expect(t).toHaveCount(0);
  });

  test("khong co chu: dung cau chung, khong bao gio lo khoa tho", async ({ page, rlt }) => {
    await rlt.open();
    rlt.allowConsole.push("missing key: shell.khong.ton.tai"); // tra khoa khong co: canh bao i18n la dung y
    await emitNotice(page, { key: "shell.khong.ton.tai" });
    const t = page.getByTestId("toast");
    await expect(t).toContainText(rlt.t("notice.generic"));
    await expect(t).not.toContainText("shell.khong.ton.tai");
  });

  test("tu an sau ~5 giay; thong bao moi thay thong bao cu", async ({ page, rlt }) => {
    await page.clock.install();
    await rlt.open();
    await emitNotice(page, { text: "Primeiro" });
    await expect(page.getByTestId("toast")).toContainText("Primeiro");
    await emitNotice(page, { text: "Segundo" });
    await expect(page.getByTestId("toast")).toContainText("Segundo");
    await expect(page.getByTestId("toast")).not.toContainText("Primeiro");
    await page.clock.fastForward(4000);
    await expect(page.getByTestId("toast")).toBeVisible();
    await page.clock.fastForward(1500);
    await expect(page.getByTestId("toast")).toHaveCount(0);
  });
});

test.describe("Tab Chung: Hoi AI noi", () => {
  test("cong tac chia se man hinh goi ask_ai_prefs_set; nut dat lai vi tri goi ask_ai_reset_position", async ({ page, rlt }) => {
    await rlt.open();
    await rlt.nav("nav.settings").click();
    const sw = page.getByTestId("ask-share");
    await expect(sw).not.toBeChecked();
    await sw.check();
    await expect.poll(async () => (await rlt.calls("ask_ai_prefs_set")).length).toBe(1);
    expect((await rlt.calls("ask_ai_prefs_set"))[0].args).toEqual({ shareScreen: true });
    await page.getByTestId("ask-reset-pos").click();
    await expect.poll(async () => (await rlt.calls("ask_ai_reset_position")).length).toBe(1);
    await expect(page.getByTestId("ask-reset-pos")).toContainText(rlt.t("set.gen.askpos.done"));
  });
});
