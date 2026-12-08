import { test } from "node:test";
import assert from "node:assert/strict";
import {
  EMPTY_VIEW, GUARD_EVENT, countdownSeconds, isExpired, shouldAnnounce, promptText, endLabel,
  showOffChip, showEndCard, canStartRecording, afterOptions, toSelectValue, fromSelectValue, needsOffConfirm, channelKey, AUTOCLOSED_MS,
} from "./guard.ts";
import type { GuardPrompt, GuardView } from "./api.ts";

const prompt = (p: Partial<GuardPrompt> = {}): GuardPrompt => ({ kind: "idle", body: "silent", silentMin: 10, deadlineMs: 0, totalSec: 60, ...p });
const view = (v: Partial<GuardView> = {}): GuardView => ({ ...EMPTY_VIEW, ...v });

test("AC-QT02.6: dem nguoc tinh tu han chot tuyet doi, lam tron len", () => {
  assert.equal(countdownSeconds(60_000, 0), 60);
  assert.equal(countdownSeconds(60_000, 100), 60);
  assert.equal(countdownSeconds(60_000, 59_600), 1);
  assert.equal(countdownSeconds(60_000, 30_000), 30);
});
test("AC-QT02.6: han chot da qua thi hien 0 va bi coi la het han", () => {
  assert.equal(countdownSeconds(60_000, 61_000), 0);
  assert.equal(isExpired(60_000, 60_000), true);
  assert.equal(isExpired(60_000, 59_999), false);
});
test("AC-QT02.6: dong ho lech khong bao gio hien qua tong so giay", () => {
  assert.equal(countdownSeconds(90_000, 0), 60);
  assert.equal(countdownSeconds(90_000, 0, 120), 90);
});
test("AC-QT02.6: mo lai sau khi may ngu van dung (sai so khong tich luy)", () => {
  assert.equal(countdownSeconds(1_000_000 + 60_000, 1_000_000 + 45_000), 15);
});
test("AC-QT02.7: nguoi doc man hinh chi nghe o moc 60, 30, 10 giay", () => {
  assert.equal(shouldAnnounce(null, 60), true);
  assert.equal(shouldAnnounce(60, 59), false);
  assert.equal(shouldAnnounce(31, 30), true);
  assert.equal(shouldAnnounce(30, 29), false);
  assert.equal(shouldAnnounce(11, 10), true);
  assert.equal(shouldAnnounce(10, 9), false);
});
test("AC-QT02.7: khong doc khi da ve 0", () => {
  assert.equal(shouldAnnounce(1, 0), false);
});
test("AC-QT02.7: mo hop thoai giua chung (con 45 giay) doc ngay mot lan", () => {
  assert.equal(shouldAnnounce(null, 45), true);
  assert.equal(shouldAnnounce(45, 44), false);
});
test("AC-QT03.1: hop thoai lop 1 chon khoa im lang va khoa co tieng on", () => {
  assert.equal(promptText(prompt()).bodyKey, "guard.prompt.body.silent");
  assert.equal(promptText(prompt({ body: "noise" })).bodyKey, "guard.prompt.body.noise");
  assert.equal(promptText(prompt({ silentMin: 15 })).bodyValues.minutes, 15);
});
test("AC-QT06.1: hop thoai gia han dung bo chuoi guard.renew.*", () => {
  const t = promptText(prompt({ kind: "renew" }));
  assert.equal(t.titleKey, "guard.renew.title");
  assert.equal(t.keepKey, "guard.renew.keep");
  assert.equal(t.stopKey, "guard.renew.stop");
});
test("AC-QT01.6: nhan ly do dung theo loai", () => {
  assert.deepEqual(endLabel({ reason: "idle", minutes: 10, atMs: 1 }), { key: "guard.end.idle", values: { minutes: 10 } });
  assert.equal(endLabel({ reason: "renew_declined", minutes: 0, atMs: 1 }).key, "guard.end.renewDeclined");
});
test("AC-QT04.4: nhan Tu dung: tat chi hien khi dang ghi va da tat", () => {
  assert.equal(showOffChip(view({ afterMin: null }), true), true);
  assert.equal(showOffChip(view({ afterMin: null }), false), false);
  assert.equal(showOffChip(view({ afterMin: 10 }), true), false);
});
test("AC-QT01.8: the da tu dung chi hien khi khong con ghi", () => {
  const e = { reason: "idle" as const, minutes: 10, atMs: 1 };
  assert.equal(showEndCard(view({ lastEnd: e }), false), true);
  assert.equal(showEndCard(view({ lastEnd: e }), true), false);
  assert.equal(showEndCard(view(), false), false);
});
test("AC-QT04.1: che do BYOK co them lua chon Tat o cuoi", () => {
  const o = afterOptions(view({ mode: "byok", canTurnOff: true }));
  assert.equal(o[o.length - 1].value, null);
  assert.equal(o.length, EMPTY_VIEW.options.length + 1);
});
test("AC-QT04.2: che do tai khoan chi 5, 10, 15, 20, 30 va khong co Tat", () => {
  const o = afterOptions(view({ mode: "account", options: [5, 10, 15, 20, 30], canTurnOff: false }));
  assert.deepEqual(o.map(x => x.value), [5, 10, 15, 20, 30]);
  assert.equal(afterOptions(view({ mode: "account", options: [5], canTurnOff: true })).some(x => x.value === null), false);
});
test("AC-QT04.3: chi chon Tat moi can xac nhan", () => {
  assert.equal(needsOffConfirm(null), true);
  assert.equal(needsOffConfirm(15), false);
  assert.equal(fromSelectValue(toSelectValue(null)), null);
  assert.equal(fromSelectValue(toSelectValue(30)), 30);
});
test("AC-QT04.7: dong kenh canh bao theo trang thai", () => {
  assert.equal(channelKey(view({ channelOn: true })), "guard.settings.channel.on");
  assert.equal(channelKey(view({ channelOn: false })), "guard.settings.channel.off");
});
test("AC-QT02.3: dong da tu dong dong hien 3 giay, su kien toan cuc dung ten hop dong", () => {
  assert.equal(AUTOCLOSED_MS, 3000);
  assert.equal(GUARD_EVENT, "guard://changed");
});

test("canStart: co khoa HOAC che do tai khoan thi duoc bat dau; thieu ca hai thi khong", () => {
  assert.equal(canStartRecording(true, view({ mode: "byok" })), true);
  assert.equal(canStartRecording(false, view({ mode: "account" })), true);
  assert.equal(canStartRecording(true, view({ mode: "account" })), true);
  assert.equal(canStartRecording(false, view({ mode: "byok" })), false);
});
