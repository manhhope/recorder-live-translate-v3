// N-3 (sua / gop nhan nguoi noi) o man Lich su: doi nguoi noi cho mot dong, hoan tac, gop, tach, o ghi chu khi xuat.
// Lop Tauri la gia (tauri-mock.ts): chua kiem voi giong that va Soniox that; kiem thu tren may that la viec cua chu.
import { test, expect, type Rlt } from "./fixtures.ts";
import { DETAILS, LABELLED, LABELLED_DETAIL, SESSIONS } from "./data.ts";
import type { Page } from "@playwright/test";

const seed = { sessions: [...SESSIONS, LABELLED], details: { ...DETAILS, ...LABELLED_DETAIL } };
const chips = (page: Page) => page.getByTestId("spk-chip");
const code = (page: Page, i: number) => chips(page).nth(i).getByTestId("spk-code");
async function openLabelled(page: Page, rlt: Rlt) {
  await rlt.open(seed);
  await rlt.nav("nav.sessions").click();
  await page.locator(".sesrow", { hasText: "Labelled call" }).getByRole("button", { name: /Labelled call/ }).click();
  await expect(chips(page)).toHaveCount(3);
}

test.describe("Nhan nguoi noi N-3: Lich su", () => {
  test("doi nguoi noi cua mot dong: chip doi, co dau da sua, hoan tac tra lai nhan cu", async ({ page, rlt }) => {
    await openLabelled(page, rlt);
    await chips(page).nth(0).click();
    await page.locator('[data-testid="spk-fix-to"][data-speaker="mix:0:2"]').click();
    await expect(code(page, 0)).toHaveText("S2");
    await expect(chips(page).nth(0).getByTestId("spk-edited")).toHaveCount(1);
    await expect(code(page, 2)).toHaveText("S1");
    const [fix] = await rlt.calls("speaker_fix_lines");
    expect(fix.args).toMatchObject({ sessionId: "s-labelled", captionLineIds: [20], speakerKey: "mix:0:2" });
    await expect(page.getByTestId("spk-undo-bar")).toBeVisible();
    await page.getByTestId("spk-undo").click();
    await expect(code(page, 0)).toHaveText("S1");
    await expect(chips(page).nth(0).getByTestId("spk-edited")).toHaveCount(0);
    expect((await rlt.calls("speaker_fix_undo")).length).toBe(1);
  });

  test("gop hai nguoi noi roi tach lai: nhan theo nguoi dich, tach ve nhan goc", async ({ page, rlt }) => {
    await openLabelled(page, rlt);
    await chips(page).nth(0).click();
    await page.getByTestId("spk-merge-open").click();
    await page.locator('[data-testid="spk-merge-to"][data-speaker="mix:0:2"]').click();
    await expect(page.getByTestId("spk-merge-confirm")).toBeVisible();
    await page.getByTestId("spk-merge-go").click();
    await expect(code(page, 0)).toHaveText("S2");
    await expect(code(page, 2)).toHaveText("S2");
    const [m] = await rlt.calls("speaker_merge");
    expect(m.args).toMatchObject({ sessionId: "s-labelled", fromKey: "mix:0:1", intoKey: "mix:0:2" });
    await chips(page).nth(0).click();
    await page.locator('[data-testid="spk-unmerge"][data-speaker="mix:0:1"]').click();
    await expect(code(page, 0)).toHaveText("S1");
    await expect(code(page, 1)).toHaveText("S2");
    expect((await rlt.calls("speaker_unmerge")).length).toBe(1);
  });

  test("chi con mot nguoi noi sau khi gop: nut Gop khong con de gop tiep", async ({ page, rlt }) => {
    await openLabelled(page, rlt);
    await chips(page).nth(0).click();
    await page.getByTestId("spk-merge-open").click();
    await page.locator('[data-testid="spk-merge-to"][data-speaker="mix:0:2"]').click();
    await page.getByTestId("spk-merge-go").click();
    await expect(code(page, 0)).toHaveText("S2");
    await chips(page).nth(1).click();
    await expect(page.getByTestId("spk-merge-open")).toHaveCount(0);
  });
});

test.describe("Nhan nguoi noi N-3: xuat file", () => {
  test("o ghi chu 'nhan do may doan' mac dinh bat, bo chon thi gui speakerNote=false", async ({ page, rlt }) => {
    await openLabelled(page, rlt);
    await page.getByRole("button", { name: rlt.t("exp.open") }).click();
    const note = page.getByTestId("exp-speaker-note");
    await expect(note).toBeChecked();
    await note.uncheck();
    await page.getByRole("dialog").getByRole("button", { name: rlt.t("exp.go") }).click();
    await expect.poll(async () => (await rlt.calls("session_export")).length).toBe(1);
    const [c] = await rlt.calls("session_export");
    expect(c.args).toMatchObject({ withSpeakers: true, speakerNote: false });
  });
});

async function toTranslateTab(page: Page, rlt: Rlt) {
  await rlt.nav("nav.settings").click();
  await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t("set.tab.translate") }).click();
}

test.describe("Nhan nguoi noi N-3: cai dat", () => {
  test("thong bao nang cap khong hien khi backend tra false, doan rieng tu luon hien", async ({ page, rlt }) => {
    await rlt.open(seed);
    await rlt.nav("nav.settings").click();
    await page.getByRole("navigation", { name: rlt.t("nav.settings") }).getByRole("button", { name: rlt.t("set.tab.translate") }).click();
    await expect(page.getByTestId("spk-privacy")).toBeVisible();
    await expect(page.getByTestId("spk-notice")).toHaveCount(0);
  });

  // AC-N3-07.7 (review N-3 muc 9.6): hop thoai nang cap "Bat" / "De tat". Backend that chi tra `true` khi hang so mac dinh doi sang BAT
  // (hien la TAT, nen o ban phat hanh nay thong bao khong bao gio hien); e2e nay kiem phan giao dien bang cach seed `speakerNotice`.
  test("thong bao nang cap: hien khi backend bao chua xem; 'Bat' bat cong tac roi danh dau da xem", async ({ page, rlt }) => {
    await rlt.open({ ...seed, speakerNotice: true });
    await toTranslateTab(page, rlt);
    await expect(page.getByTestId("spk-notice")).toBeVisible();
    await expect(page.getByTestId("spk-toggle")).not.toBeChecked();
    await page.getByTestId("spk-notice-on").click();
    await expect(page.getByTestId("spk-notice")).toHaveCount(0);
    await expect(page.getByTestId("spk-toggle")).toBeChecked();
    expect((await rlt.calls("record_prefs_set")).at(-1)!.args.prefs.speakerLabels).toBe(true);
    expect((await rlt.calls("speaker_notice_seen")).length).toBe(1);
  });

  test("thong bao nang cap: 'De tat' giu cong tac tat, danh dau da xem, khong hien lai khi mo lai tab", async ({ page, rlt }) => {
    await rlt.open({ ...seed, speakerNotice: true });
    await toTranslateTab(page, rlt);
    await expect(page.getByTestId("spk-notice")).toBeVisible();
    await page.getByTestId("spk-notice-off").click();
    await expect(page.getByTestId("spk-notice")).toHaveCount(0);
    await expect(page.getByTestId("spk-toggle")).not.toBeChecked();
    expect(await rlt.calls("record_prefs_set")).toHaveLength(0);
    expect((await rlt.calls("speaker_notice_seen")).length).toBe(1);
    await rlt.nav("nav.record").click();
    await toTranslateTab(page, rlt);
    await expect(page.getByTestId("spk-card")).toBeVisible();
    await expect(page.getByTestId("spk-notice")).toHaveCount(0);
  });
});
