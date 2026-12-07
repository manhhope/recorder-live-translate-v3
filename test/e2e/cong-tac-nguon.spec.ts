import { test, expect } from "./fixtures.ts";

// Cong tac Am thanh he thong / Micro GIUA PHIEN: bam la co hieu luc ngay (goi `session_set_source` xuong Rust),
// tat het thi phien Tam dung (dong luong Soniox), bat lai thi ghi tiep, thieu quyen thi bao loi ro.
test.describe("Cong tac nguon am thanh giua phien", () => {
  const sys = (page: import("@playwright/test").Page) => page.locator(".srcb").nth(0);
  const mic = (page: import("@playwright/test").Page) => page.locator(".srcb").nth(1);

  test("bat dau khi micro tat, bat micro giua phien: giao dien bao Rust bat micro", async ({ page, rlt }) => {
    await rlt.open();
    await mic(page).click(); // truoc khi ghi: chi doi lua chon, chua co phien de bao
    expect(await rlt.calls("session_set_source")).toHaveLength(0);
    await rlt.startRecording();
    const [start] = await rlt.calls("session_start");
    expect(start.args.params.mode).toBe("system");

    await mic(page).click();
    await expect(mic(page)).toHaveAttribute("aria-pressed", "true");
    const calls = await rlt.calls("session_set_source");
    expect(calls).toHaveLength(1);
    expect(calls[0].args).toMatchObject({ kind: "mic", on: true });
  });

  test("bat dau khi he thong tat, bat he thong giua phien", async ({ page, rlt }) => {
    await rlt.open();
    await sys(page).click();
    await rlt.startRecording();
    expect((await rlt.calls("session_start"))[0].args.params.mode).toBe("mic");

    await sys(page).click();
    await expect(sys(page)).toHaveAttribute("aria-pressed", "true");
    const calls = await rlt.calls("session_set_source");
    expect(calls).toHaveLength(1);
    expect(calls[0].args).toMatchObject({ kind: "system", on: true });
  });

  for (const [name, pick, kind] of [["micro", mic, "mic"], ["am thanh he thong", sys, "system"]] as const) {
    test(`bat dau khi ${name} bat, tat giua phien: bao Rust ngung thu nguon do`, async ({ page, rlt }) => {
      await rlt.open();
      await rlt.startRecording();
      await pick(page).click();
      await expect(pick(page)).toHaveAttribute("aria-pressed", "false");
      const calls = await rlt.calls("session_set_source");
      expect(calls).toHaveLength(1);
      expect(calls[0].args).toMatchObject({ kind, on: false });
      // Nguon con lai van bat, phien van dang ghi.
      await expect(rlt.btn("tool.pause")).toBeVisible();
    });
  }

  test("tat het hai nguon: phien Tam dung, khong tiep tuc duoc; bat lai mot nguon thi ghi tiep", async ({ page, rlt }) => {
    await rlt.open();
    await rlt.startRecording();
    await sys(page).click();
    await mic(page).click();
    await expect(page.locator(".foot .sb")).toContainText(rlt.t("status.paused"));
    await expect(rlt.btn("tool.resume")).toBeDisabled();

    await mic(page).click();
    await expect(page.locator(".bd.rec")).toContainText(rlt.t("tool.badge.rec"));
    await expect(rlt.btn("tool.pause")).toBeVisible();
    const calls = await rlt.calls("session_set_source");
    expect(calls.map(c => `${c.args.kind}:${c.args.on}`)).toEqual(["system:false", "mic:false", "mic:true"]);
  });

  test("thieu quyen khi bat nguon: hien loi ro, cong tac ve lai trang thai cu", async ({ page, rlt }) => {
    await rlt.open();
    await sys(page).click(); // bat dau chi voi micro
    await rlt.startRecording();
    await rlt.setFail("session_set_source", "permission_screen");
    await sys(page).click();
    await expect(page.getByRole("alert").filter({ hasText: rlt.t("err.permissionscreen") })).toBeVisible();
    await expect(sys(page)).toHaveAttribute("aria-pressed", "false");
    // Phien van ghi tiep bang micro.
    await expect(rlt.btn("tool.pause")).toBeVisible();
  });
  // Unslop #11: trong luc doi Rust tra loi, ca hai nut nguon bi khoa (disabled) va bam dup chi gui MOT lenh.
  test("dang doi Rust doi nguon: hai nut bi khoa, bam dup chi goi mot lan, xong thi mo lai", async ({ page, rlt }) => {
    await rlt.open();
    await rlt.startRecording();
    await rlt.setDelay("session_set_source", 600);
    await mic(page).click();
    await expect(mic(page)).toBeDisabled();
    await expect(sys(page)).toBeDisabled();
    await mic(page).dispatchEvent("click"); // bam lan hai khi nut dang khoa: khong duoc gui them lenh
    await expect(mic(page)).toBeEnabled();
    await expect(sys(page)).toBeEnabled();
    await expect(mic(page)).toHaveAttribute("aria-pressed", "false"); // micro mac dinh bat, mot lan bam thi tat
    expect(await rlt.calls("session_set_source")).toHaveLength(1);
  });
});
