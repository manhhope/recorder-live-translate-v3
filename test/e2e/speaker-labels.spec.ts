// Nhan nguoi noi (ADR-20, T-S9): chip o man Ghi va Lich su, hop doi ten la mot lop Esc, cong tac thu nghiem
// mac dinh TAT va bi khoa khi dang ghi. Lop Tauri la gia (tauri-mock.ts): chua kiem voi giong that va Soniox that.
import { test, expect, type Rlt } from "./fixtures.ts";
import { DETAILS, LABELLED, LABELLED_DETAIL, SESSIONS } from "./data.ts";
import type { Page } from "@playwright/test";

const seed = { sessions: [...SESSIONS, LABELLED], details: { ...DETAILS, ...LABELLED_DETAIL } };
const chips = (page: Page) => page.getByTestId("spk-chip");
const pop = (page: Page) => page.getByTestId("spk-pop");
const spk = (key: string, ordinal: number) => ({ kind: "speaker", speakerKey: key, ordinal, streamTag: "mix" });
const sline = (rlt: Rlt, id: number, seq: number, src: string, dst: string, key: string) => {
  const e: any = rlt.line(id, seq, src, dst);
  e.line.speakerKey = key;
  return e;
};
async function toTranslateTab(page: Page, rlt: Rlt) {
  await rlt.nav("nav.settings").click();
  await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t("set.tab.translate") }).click();
}

test.describe("Nhan nguoi noi: man Ghi", () => {
  test("chip hien ma S1/S2 canh ten nguon, khong co chip khi dong khong co nguoi noi", async ({ page, rlt }) => {
    await rlt.open();
    await rlt.startRecording();
    await rlt.emit(rlt.line(1, 1, "No label here", "Sem etiqueta"));
    await rlt.emit(spk("mix:0:1", 1));
    await rlt.emit(sline(rlt, 2, 2, "Good morning", "Bom dia", "mix:0:1"));
    await rlt.emit(spk("mix:0:2", 2));
    await rlt.emit(sline(rlt, 3, 3, "Thank you", "Obrigado", "mix:0:2"));
    await expect(page.locator(".ln:not(.live)")).toHaveCount(3);
    await expect(chips(page)).toHaveCount(2);
    await expect(chips(page).nth(0).getByTestId("spk-code")).toHaveText("S1");
    await expect(chips(page).nth(1).getByTestId("spk-code")).toHaveText("S2");
    // Chip nam trong hang meta cua dong (canh ten nguon), khong nam o dong "dang nghe".
    await expect(page.locator(".ln:not(.live) .meta").nth(1).getByTestId("spk-chip")).toHaveCount(1);
    await expect(page.locator(".ln.live").getByTestId("spk-chip")).toHaveCount(0);
    // Chip co chu chu khong chi mau; ten truy cap ghi ten nguoi noi.
    await expect(chips(page).nth(0)).toHaveAccessibleName(new RegExp("^" + rlt.t("spk.default", { n: 1 })));
  });

  test("bam chip mo hop doi ten, Esc dong dung hop do va tra tieu diem ve chip", async ({ page, rlt }) => {
    await rlt.open();
    await rlt.startRecording();
    await rlt.emit(spk("mix:0:1", 1));
    await rlt.emit(sline(rlt, 1, 1, "Good morning", "Bom dia", "mix:0:1"));
    await chips(page).first().click();
    await expect(pop(page)).toBeVisible();
    await expect(page.getByRole("textbox", { name: rlt.t("spk.rename.label") })).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(pop(page)).toBeHidden();
    await expect(chips(page).first()).toBeFocused();
    // Va khong co lop nao khac bi dong: phien van dang ghi.
    await expect(rlt.btn("tool.stop")).toBeVisible();
  });

  test("doi ten: gui dung lenh, chip doi thanh chu cai dau + ten, ten rong ve mac dinh", async ({ page, rlt }) => {
    await rlt.open();
    await rlt.startRecording();
    await rlt.emit(spk("mix:0:1", 1));
    await rlt.emit(sline(rlt, 1, 1, "Good morning", "Bom dia", "mix:0:1"));
    await chips(page).first().click();
    await page.getByRole("textbox", { name: rlt.t("spk.rename.label") }).fill("  Ana   Silva ");
    await page.keyboard.press("Enter");
    await expect(pop(page)).toBeHidden();
    const [call] = await rlt.calls("speaker_rename");
    expect(call.args).toEqual({ sessionId: "sess-live", speakerKey: "mix:0:1", displayName: "  Ana   Silva " });
    await expect(chips(page).first().getByTestId("spk-code")).toHaveText("AS");
    await expect(chips(page).first().getByTestId("spk-name")).toHaveText("Ana Silva");
    // Ve ten mac dinh.
    await chips(page).first().click();
    await page.getByTestId("spk-reset").click();
    await expect(chips(page).first().getByTestId("spk-code")).toHaveText("S1");
    await expect(chips(page).first().getByTestId("spk-name")).toHaveCount(0);
  });

  test("trung ten nguoi khac bi chan (khong gui), ten qua 24 ky tu bi chan", async ({ page, rlt }) => {
    await rlt.open();
    await rlt.startRecording();
    await rlt.emit(spk("mix:0:1", 1));
    await rlt.emit(sline(rlt, 1, 1, "Good morning", "Bom dia", "mix:0:1"));
    await rlt.emit(spk("mix:0:2", 2));
    await rlt.emit(sline(rlt, 2, 2, "Thank you", "Obrigado", "mix:0:2"));
    await chips(page).nth(0).click();
    await page.getByRole("textbox", { name: rlt.t("spk.rename.label") }).fill("Ana");
    await page.getByTestId("spk-save").click();
    await expect(chips(page).nth(0).getByTestId("spk-name")).toHaveText("Ana");
    await chips(page).nth(1).click();
    const box = page.getByRole("textbox", { name: rlt.t("spk.rename.label") });
    await box.fill(" ana ");
    await expect(page.getByTestId("spk-err")).toHaveText(rlt.t("spk.rename.dup"));
    await expect(page.getByTestId("spk-save")).toBeDisabled();
    await box.fill("x".repeat(25));
    await expect(page.getByTestId("spk-err")).toHaveText(rlt.t("spk.rename.long"));
    await expect(page.getByTestId("spk-count")).toHaveText(rlt.t("spk.rename.count", { n: 25 }));
    expect(await rlt.calls("speaker_rename")).toHaveLength(1);
  });

  test("loi tu backend (trung ten) hien trong hop, khong dong hop", async ({ page, rlt }) => {
    await rlt.open();
    await rlt.startRecording();
    await rlt.emit(spk("mix:0:1", 1));
    await rlt.emit(sline(rlt, 1, 1, "Good morning", "Bom dia", "mix:0:1"));
    await rlt.setFail("speaker_rename", "speaker_name_duplicate");
    await chips(page).first().click();
    await page.getByRole("textbox", { name: rlt.t("spk.rename.label") }).fill("Bo");
    await page.getByTestId("spk-save").click();
    await expect(page.getByTestId("spk-err")).toHaveText(rlt.t("spk.rename.dup"));
    await expect(pop(page)).toBeVisible();
  });

  test("bat nhan thi gui speakerLabels khi Bat dau; mac dinh gui false", async ({ rlt }) => {
    await rlt.open();
    await rlt.startRecording();
    const [p] = await rlt.calls("record_prefs_set");
    expect(p.args.prefs.speakerLabels).toBe(false);
  });
});

test.describe("Nhan nguoi noi: cong tac thu nghiem", () => {
  test("mac dinh TAT, bat duoc khi khong ghi, giu qua lan mo lai tab", async ({ page, rlt }) => {
    await rlt.open();
    await toTranslateTab(page, rlt);
    const sw = page.getByTestId("spk-toggle");
    await expect(sw).not.toBeChecked();
    await expect(sw).toBeEnabled();
    await expect(page.getByTestId("spk-card")).toContainText(rlt.t("spk.set.badge"));
    await expect(page.getByTestId("spk-card")).toContainText(rlt.t("spk.set.cost"));
    await sw.check();
    const calls = await rlt.calls("record_prefs_set");
    expect(calls.at(-1)!.args.prefs.speakerLabels).toBe(true);
    await rlt.nav("nav.record").click();
    await toTranslateTab(page, rlt);
    await expect(page.getByTestId("spk-toggle")).toBeChecked();
  });

  test("bi khoa khi dang ghi (co thong bao), mo khoa khi dung; Bat dau giu gia tri dang bat", async ({ page, rlt }) => {
    await rlt.open({ speakerLabels: true });
    await rlt.startRecording();
    expect((await rlt.calls("record_prefs_set"))[0].args.prefs.speakerLabels).toBe(true);
    await toTranslateTab(page, rlt);
    await expect(page.getByTestId("spk-toggle")).toBeDisabled();
    await expect(page.getByTestId("spk-locked")).toHaveText(rlt.t("spk.set.locked"));
    await rlt.nav("nav.record").click();
    await rlt.btn("tool.stop").click();
    await expect(rlt.btn("tool.start")).toBeVisible();
    await toTranslateTab(page, rlt);
    await expect(page.getByTestId("spk-toggle")).toBeEnabled();
    await expect(page.getByTestId("spk-locked")).toHaveCount(0);
  });

  test("backend tu choi doi khi dang ghi: cong tac quay ve gia tri cu va bao loi", async ({ page, rlt }) => {
    await rlt.open();
    await toTranslateTab(page, rlt);
    await rlt.setFail("record_prefs_set", "recording_locked");
    await page.getByTestId("spk-toggle").check({ force: true }).catch(() => {});
    await expect(page.getByTestId("spk-toggle")).not.toBeChecked();
    await expect(page.getByRole("alert").filter({ hasText: rlt.t("err.recordinglocked") })).toBeVisible();
  });
});

test.describe("Nhan nguoi noi: Lich su", () => {
  test("bien ban co nhan hien chip cung mau voi luc ghi; doi ten cap nhat moi dong cung nguoi", async ({ page, rlt }) => {
    await rlt.open(seed);
    await rlt.nav("nav.sessions").click();
    await page.locator(".sesrow", { hasText: "Labelled call" }).getByRole("button", { name: /Labelled call/ }).click();
    await expect(chips(page)).toHaveCount(3);
    await expect(chips(page).nth(0).getByTestId("spk-code")).toHaveText("S1");
    await expect(chips(page).nth(1).getByTestId("spk-code")).toHaveText("S2");
    await expect(chips(page).nth(2).getByTestId("spk-code")).toHaveText("S1");
    await chips(page).nth(0).click();
    await page.getByRole("textbox", { name: rlt.t("spk.rename.label") }).fill("Rui");
    await page.getByTestId("spk-save").click();
    await expect(chips(page).nth(0).getByTestId("spk-name")).toHaveText("Rui");
    await expect(chips(page).nth(2).getByTestId("spk-name")).toHaveText("Rui");
    await expect(chips(page).nth(1).getByTestId("spk-name")).toHaveCount(0);
    const [c] = await rlt.calls("speaker_rename");
    expect(c.args).toMatchObject({ sessionId: "s-labelled", speakerKey: "mix:0:1", displayName: "Rui" });
  });

  test("phien cu khong co nhan: khong co chip nao", async ({ page, rlt }) => {
    await rlt.open(seed);
    await rlt.nav("nav.sessions").click();
    await page.locator(".sesrow", { hasText: "Weekly product meeting" }).getByRole("button", { name: /Weekly product meeting/ }).click();
    await expect(page.getByText("The pricing page ships on Friday.")).toBeVisible();
    await expect(chips(page)).toHaveCount(0);
  });
});

test.describe("Nhan nguoi noi: xuat file", () => {
  const openExport = async (page: Page, rlt: Rlt, title: string) => {
    await rlt.open(seed);
    await rlt.nav("nav.sessions").click();
    await page.locator(".sesrow", { hasText: title }).getByRole("button", { name: new RegExp(title) }).click();
    await page.getByRole("button", { name: rlt.t("exp.open") }).click();
  };

  test("phien co nhan: o 'Bao gom ten nguoi noi' mac dinh bat, bo chon thi goi lenh voi withSpeakers=false", async ({ page, rlt }) => {
    await openExport(page, rlt, "Labelled call");
    const box = page.getByRole("checkbox", { name: rlt.t("exp.speakers") });
    await expect(box).toBeChecked();
    await page.getByRole("dialog").getByRole("button", { name: rlt.t("exp.go") }).click();
    await expect(page.getByText(rlt.t("exp.saved", { path: "/Users/test/Documents/s-labelled.md" }))).toBeVisible();
    await page.getByRole("button", { name: rlt.t("exp.open") }).click();
    await page.getByRole("checkbox", { name: rlt.t("exp.speakers") }).uncheck();
    await page.getByRole("dialog").getByRole("button", { name: rlt.t("exp.go") }).click();
    await expect.poll(async () => (await rlt.calls("session_export")).length).toBe(2);
    const calls = await rlt.calls("session_export");
    expect(calls[0].args.withSpeakers).toBe(true);
    expect(calls[1].args.withSpeakers).toBe(false);
  });

  test("phien khong co nhan: khong hien o chon ten nguoi noi", async ({ page, rlt }) => {
    await openExport(page, rlt, "Weekly product meeting");
    await expect(page.getByRole("dialog", { name: rlt.t("exp.title") })).toBeVisible();
    await expect(page.getByRole("checkbox", { name: rlt.t("exp.speakers") })).toHaveCount(0);
  });
});
