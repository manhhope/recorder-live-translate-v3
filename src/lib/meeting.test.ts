import { test } from "node:test";
import assert from "node:assert/strict";
import { EMPTY_VIEW, needsLegal, shouldShowInvite, shouldShowCard, needsSourceHint, isSuccessfulStop, permActions, snoozeLabel, appName } from "./meeting.ts";

test("mac dinh: tat, khong moi, khong the", () => {
  assert.equal(EMPTY_VIEW.enabled, false);
  assert.equal(shouldShowInvite(EMPTY_VIEW), false);
  assert.equal(shouldShowCard(EMPTY_VIEW), false);
});
test("loi legal_required nhan ra tu chuoi va tu Error", () => {
  assert.equal(needsLegal("legal_required"), true);
  assert.equal(needsLegal(new Error("legal_required")), true);
  assert.equal(needsLegal({ message: "legal_required" }), true);
  assert.equal(needsLegal("khac"), false);
});
test("loi moi chi khi dang tat va invite = pending; da moi/da bat thi khong", () => {
  assert.equal(shouldShowInvite({ ...EMPTY_VIEW, invite: "pending" }), true);
  assert.equal(shouldShowInvite({ ...EMPTY_VIEW, invite: "done" }), false);
  assert.equal(shouldShowInvite({ ...EMPTY_VIEW, invite: "pending", enabled: true }), false);
});
test("the chi hien khi bat va co app cho", () => {
  assert.equal(shouldShowCard({ ...EMPTY_VIEW, enabled: true, pendingApp: "zoom" }), true);
  assert.equal(shouldShowCard({ ...EMPTY_VIEW, enabled: true }), false);
  assert.equal(shouldShowCard({ ...EMPTY_VIEW, pendingApp: "zoom" }), false);
});
test("goi y nguon chi khi chi co mic", () => {
  assert.equal(needsSourceHint(false, true), true);
  assert.equal(needsSourceHint(true, true), false);
  assert.equal(needsSourceHint(true, false), false);
});
test("ghi thanh cong khi co dong noi dung", () => {
  assert.equal(isSuccessfulStop(0), false);
  assert.equal(isSuccessfulStop(3), true);
});
test("nut quyen thong bao theo trang thai", () => {
  assert.deepEqual(permActions("unknown"), { ask: true, openSettings: false, adminNote: false, denied: false });
  assert.deepEqual(permActions("denied"), { ask: false, openSettings: true, adminNote: false, denied: true });
  assert.deepEqual(permActions("granted"), { ask: false, openSettings: false, adminNote: false, denied: false });
  assert.equal(permActions("elevated").adminNote, true);
});
test("snoozeLabel null khi het han hoac khong co", () => {
  assert.equal(snoozeLabel(null, 10, () => "x"), null);
  assert.equal(snoozeLabel(5, 10, () => "x"), null);
  assert.equal(snoozeLabel(20, 10, () => "x"), "x");
});
test("appName tra ten hien thi", () => {
  assert.equal(appName({ ...EMPTY_VIEW, apps: [{ id: "zoom", name: "Zoom", muted: false }] }, "zoom"), "Zoom");
  assert.equal(appName(EMPTY_VIEW, null), "");
});
