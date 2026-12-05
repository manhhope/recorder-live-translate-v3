import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { errKeyOf, driveKeyOf, mondayOf, usd, errCode, errDetail } from "./api.ts";

const en: Record<string, string> = JSON.parse(fs.readFileSync(path.join(import.meta.dirname, "..", "locales", "en.json"), "utf8"));
const known = (k: string) => k in en;

test("ma loi cua Rust deu co khoa i18n, ma la thi roi ve err.generic", () => {
  for (const c of ["key_missing", "consent_required", "already_recording", "session_stuck", "auth", "rejected", "quota", "network", "timeout", "permission", "permission_screen", "permission_mic", "no_mic", "audio_unsupported", "audio_device", "store_error", "storage", "internal", "session_active", "import_failed", "pane_not_allowed", "open_failed", "mic_usage_description_missing", "update_network", "update_signature", "update_manifest", "update_notconfigured", "update_install", "update_busy", "update_recording", "update_none", "update_nodownload"]) {
    assert.notEqual(errKeyOf(c, known), "err.generic", c);
  }
  assert.equal(errKeyOf("khong_biet", known), "err.generic");
});

test("trang thai Drive co khoa i18n", () => {
  for (const s of ["not_connected", "synced", "pending", "syncing", "waiting_network", "error"]) assert.ok(known(driveKeyOf(s)), s);
});

test("errCode lay chuoi ma tu loi Tauri", () => {
  assert.equal(errCode("key_missing"), "key_missing");
  assert.equal(errCode(new Error("x")), "x");
  assert.equal(errCode("storage|loi luu tru: database is locked"), "storage");
  assert.equal(errDetail("storage|loi luu tru: database is locked"), "loi luu tru: database is locked");
  assert.equal(errDetail("network"), null);
  assert.equal(errDetail("storage|" + "x".repeat(500))?.length, 200);
});

test("mondayOf lui theo tuan (UTC) va usd doi micro", () => {
  assert.equal(mondayOf(0, new Date(Date.UTC(2026, 10, 14))), "2026-11-14");
  assert.equal(mondayOf(1, new Date(Date.UTC(2026, 10, 14))), "2026-11-07");
  assert.equal(usd(240_000), 0.24);
});

import { acceleratorFromEvent, canonicalAccel, displayAccel, hasMainModifier } from "./accel.ts";
import { SHORTCUT_ACTIONS, SHORTCUT_DEFAULTS, shortcutKeyOf } from "./api.ts";

test("phim tat: su kien ban phim -> chuoi Tauri, ky hieu hien thi, so trung", () => {
  const ev = (code: string, o: Partial<{ metaKey: boolean; ctrlKey: boolean; altKey: boolean; shiftKey: boolean }> = {}) =>
    ({ code, metaKey: false, ctrlKey: false, altKey: false, shiftKey: false, ...o });
  assert.equal(acceleratorFromEvent(ev("KeyT", { metaKey: true, shiftKey: true })), "Command+Shift+T");
  assert.equal(acceleratorFromEvent(ev("Digit5", { ctrlKey: true })), "Control+5");
  assert.equal(acceleratorFromEvent(ev("ShiftLeft", { shiftKey: true })), null);
  assert.equal(displayAccel("CommandOrControl+Shift+T"), "⇧⌘T");
  assert.equal(canonicalAccel("Shift+Command+T"), canonicalAccel("CommandOrControl+Shift+t"));
  assert.equal(hasMainModifier("Shift+T"), false);
  assert.equal(hasMainModifier("Alt+Shift+T"), true);
});

test("moi hanh dong phim tat co mac dinh va khoa i18n", () => {
  for (const a of SHORTCUT_ACTIONS) { assert.ok(SHORTCUT_DEFAULTS[a]); assert.ok(known(shortcutKeyOf(a)), a); }
});

test("phim tat: hanh dong va phim mac dinh khop voi Rust (shell/shortcuts.rs), khong lech nhu luc Rust them 2 hanh dong", () => {
  const rs = fs.readFileSync(path.join(import.meta.dirname, "..", "..", "src-tauri", "src", "shell", "shortcuts.rs"), "utf8");
  const asStr = rs.slice(rs.indexOf("pub fn as_str"), rs.indexOf("pub fn default_accelerator"));
  const rustActions = [...asStr.matchAll(/=> "([a-z_]+)"/g)].map(m => m[1]);
  assert.ok(rustActions.length >= 6, "khong doc duoc danh sach hanh dong Rust");
  assert.deepEqual([...SHORTCUT_ACTIONS].sort(), [...rustActions].sort());
  const defs = rs.slice(rs.indexOf("pub fn default_accelerator"));
  const rustDefaults = Object.fromEntries([...defs.slice(0, defs.indexOf("}\n}")).matchAll(/ShortcutAction::(\w+) => "([^"]+)"/g)]
    .map(m => [m[1].replace(/[A-Z]/g, (c, i) => (i ? "_" : "") + c.toLowerCase()), m[2]]));
  assert.deepEqual(SHORTCUT_DEFAULTS, rustDefaults);
});
