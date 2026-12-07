// N-7: chon du an thuat ngu o man Ghi, thuat ngu rieng cua cuoc hop, va hang chon khong lam man Ghi tran ngang o 720 px.
import { test, expect } from "./fixtures.ts";

const PROJECTS = [{ id: 7, name: "Du an Alfa" }, { id: 8, name: "Projeto Beta com um nome bastante comprido" }];

test.describe("N-7: thuat ngu theo du an o man Ghi", () => {
  test("co o chon du an, mac dinh la khong du an va phien bat dau voi projectId null", async ({ page, rlt }) => {
    await rlt.open({ glossaryProjects: PROJECTS });
    const pick = page.getByRole("combobox", { name: rlt.t("n7.project.pick") });
    await expect(pick).toBeVisible();
    await expect(pick).toHaveValue("");
    await expect(pick.locator("option")).toHaveCount(1 + PROJECTS.length);
    await expect(page.getByTestId("n7-preview")).toBeVisible();
    await rlt.startRecording();
    const [start] = await rlt.calls("session_start");
    expect(start.args.params.projectId).toBeNull();
  });

  test("chon du an thi session_start gui dung projectId va xem truoc duoc tinh lai", async ({ page, rlt }) => {
    await rlt.open({ glossaryProjects: PROJECTS });
    await page.getByRole("combobox", { name: rlt.t("n7.project.pick") }).selectOption("7");
    await expect.poll(async () => (await rlt.calls("glossary_preview")).some(c => c.args.args.projectId === 7)).toBe(true);
    await rlt.startRecording();
    const [start] = await rlt.calls("session_start");
    expect(start.args.params.projectId).toBe(7);
    // Dang ghi thi hang chon bien mat (khong doi du an giua phien).
    await expect(page.getByTestId("n7-config")).toHaveCount(0);
  });

  test("them thuat ngu cuoc hop vao pham vi meeting", async ({ page, rlt }) => {
    await rlt.open();
    await page.getByRole("button", { name: rlt.t("n7.meeting.terms") }).click();
    const grp = page.getByRole("group", { name: rlt.t("n7.meeting.terms") });
    await grp.getByRole("textbox", { name: rlt.t("set.gl.source"), exact: true }).fill("Sayboth");
    await grp.getByRole("textbox", { name: rlt.t("set.gl.target"), exact: true }).fill("Sayboth");
    await grp.getByRole("button", { name: rlt.t("set.gl.save") }).click();
    const add = (await rlt.calls("glossary_add_in")).at(-1)!;
    expect(add.args.scope.kind).toBe("meeting");
    expect(add.args.term.termSource).toBe("Sayboth");
  });

  for (const loc of ["en", "pt-PT"] as const) {
    test(`hang chon du an khong lam man Ghi tran ngang @720 ${loc}`, async ({ page, rlt }) => {
      await page.setViewportSize({ width: 720, height: 700 });
      await rlt.open({ locale: loc, glossaryProjects: PROJECTS });
      await page.getByRole("combobox", { name: rlt.t("n7.project.pick") }).selectOption("8");
      await page.getByRole("button", { name: rlt.t("n7.meeting.terms") }).click();
      const over = await page.evaluate(() => ["html", ".main"].map(s => { const e = s === "html" ? document.documentElement : document.querySelector(s)!; return e.scrollWidth - e.clientWidth; }));
      expect(over.every(x => x <= 0)).toBe(true);
    });
  }
});
