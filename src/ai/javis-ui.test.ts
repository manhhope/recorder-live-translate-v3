import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import {
  jvNeedsSetup, jvNeedsConsent, jvConfigured, parseBrainCheck, nextLine, JV_LINE_START, javisErrKey, javisSettingsErrKey, javisRetryAllowed,
  verifyFirstNeeded, brainWarn, leaksToken, ASK_AI_JAVIS_COMMANDS,
} from "./javis-ui.ts";
import type { JavisStatus, StreamUpdate } from "./api.ts";

const st = (over: Partial<JavisStatus>): JavisStatus => ({
  ready: false, reason: null, token_saved: true, consent_current: true, doc_consent_current: false,
  default_brain_id: 1, default_brain_state: "verified", default_brain_label: "EMBA", default_brain_path: "/b/EMBA", agent: null, sync_overlap: false, ...over,
});
const up = (kind: StreamUpdate["kind"], text: string, detail?: string): StreamUpdate => ({ assistant_message_id: 7, text, kind, detail });

test("trang thai cau hinh: thieu dia chi/brain/token thi vao Cai dat, thieu dong y thi hien hop dong y", () => {
  assert.equal(jvNeedsSetup(null), false);
  assert.equal(jvNeedsSetup(st({ reason: "javis_not_configured" })), true);
  assert.equal(jvNeedsSetup(st({ reason: "javis_no_brain" })), true);
  assert.equal(jvNeedsSetup(st({ reason: "no_key" })), true);
  assert.equal(jvNeedsSetup(st({ reason: "consent_required" })), false);
  assert.equal(jvNeedsConsent(st({ reason: "consent_required" })), true);
  assert.equal(jvNeedsConsent(st({ ready: true })), false);
  assert.equal(jvConfigured(st({ ready: true })), true);
  assert.equal(jvConfigured(st({ reason: "consent_required" })), true);
  assert.equal(jvConfigured(st({ reason: "no_key" })), false);
});

test("brain_check: chi 3 gia tri hop le; duong chi di kem khi mismatch va bi cat o 500 ky tu", () => {
  assert.deepEqual(parseBrainCheck(up("brain_check", "match")), { state: "match", path: null });
  assert.deepEqual(parseBrainCheck(up("brain_check", "mismatch", "/srv/b/Sales")), { state: "mismatch", path: "/srv/b/Sales" });
  assert.deepEqual(parseBrainCheck(up("brain_check", "match", "/x")), { state: "match", path: null });
  assert.equal(parseBrainCheck(up("brain_check", "weird")), null);
  assert.equal(parseBrainCheck(up("text", "match")), null);
  assert.equal(parseBrainCheck(up("brain_check", "mismatch", "x".repeat(900)))!.path!.length, 500);
});

test("dong trang thai THAY the chu khong xep chong; sau 60 giay giu dong cuoi; text khong doi dong", () => {
  let l = JV_LINE_START;
  assert.equal(l.phase, "sent");
  l = nextLine(l, up("status", "Reading the brain wiki"));
  assert.deepEqual(l, { phase: "status", content: "Reading the brain wiki" });
  l = nextLine(l, up("status", "Checking the pricing notes"));
  assert.deepEqual(l, { phase: "status", content: "Checking the pricing notes" });
  l = nextLine(l, up("still_working", ""));
  assert.deepEqual(l, { phase: "still", content: "Checking the pricing notes" });
  l = nextLine(l, up("status", "Almost there"));
  assert.deepEqual(l, { phase: "still", content: "Almost there" });
  assert.equal(nextLine(l, up("text", "answer")), l);
  assert.equal(nextLine(l, up("brain_check", "match")), l);
  assert.equal(nextLine(l, { assistant_message_id: 7, text: "plain provider update" }), l);
});

test("moi ma loi cua Javis co khoa i18n; ma la gi khong lot ra chuoi may chu", () => {
  const codes = ["provider_unauthorized", "javis_forbidden", "provider_rate_limited", "javis_agent_not_found", "provider_unreachable", "javis_server_error", "javis_timeout", "javis_connection_lost", "provider_bad_response", "provider_cancelled", "javis_busy", "javis_turn_limit"];
  for (const c of codes) assert.match(javisErrKey(c) ?? "", /^ask\.jv\./, c);
  assert.equal(javisErrKey("javis_wrong_brain"), null);
  assert.equal(javisErrKey("some server text"), null);
  assert.equal(javisErrKey(null), null);
});

test("Thu lai: khong cho khi phai sua Cai dat hoac da co hop canh bao rieng; con lai cho", () => {
  for (const c of ["javis_agent_not_found", "javis_no_images", "javis_wrong_brain", "provider_not_configured", "javis_busy"]) assert.equal(javisRetryAllowed(c), false, c);
  for (const c of ["provider_unauthorized", "javis_forbidden", "provider_rate_limited", "javis_timeout", "javis_connection_lost", "provider_cancelled"]) assert.equal(javisRetryAllowed(c), true, c);
});

test("Xac minh truoc / Van gui: hoi dung mot lan, chi voi brain chua xac minh", () => {
  assert.equal(verifyFirstNeeded("unverified", false), true);
  assert.equal(verifyFirstNeeded("unverified", true), false);
  for (const s of ["verified", "mismatch", "unconfirmed", null] as const) assert.equal(verifyFirstNeeded(s, false), false, String(s));
});

test("canh bao brain: sai = do, chua xac nhan = vang, khop hoac khong co = khong", () => {
  assert.equal(brainWarn({ state: "mismatch", path: "/p" }), "red");
  assert.equal(brainWarn({ state: "unconfirmed", path: null }), "yellow");
  assert.equal(brainWarn({ state: "match", path: null }), null);
  assert.equal(brainWarn(undefined), null);
});

test("leaksToken bat duoc token trong moi dang du lieu", () => {
  assert.equal(leaksToken({ token_saved: true }, "jvs_secret123"), false);
  assert.equal(leaksToken({ a: ["x jvs_secret123 y"] }, "jvs_secret123"), true);
  assert.equal(leaksToken(null, "jvs_secret123"), false);
});

// ----- Token KHONG BAO GIO tro ve giao dien (tieu chi xong: "chi hien Token saved") -----
const root = path.join(import.meta.dirname, "..", "..");
const read = (p: string) => fs.readFileSync(path.join(root, p), "utf8");

test("api.ts: chi javisSetToken nhan token va khong ham javis nao tra ve chuoi/khoa 'token' thuc", () => {
  const api = read("src/ai/api.ts");
  assert.match(api, /javisSetToken = \(token: string, acknowledgedAllBrains: boolean\) => invoke<void>/);
  assert.match(api, /javisClearToken = \(\) => invoke<void>/);
  // moi DTO chi co dau hieu da luu: khong truong kieu `token: string` trong cac interface Javis
  const dto = api.slice(api.indexOf("// ---------- Hoi AI qua Javis"));
  const ifaces = [...dto.matchAll(/export interface (\w+) \{([^}]*)\}/g)].filter(m => m[1] !== "JavisConfigInput");
  assert.ok(ifaces.length >= 4);
  for (const [, name, body] of ifaces) assert.doesNotMatch(body, /\btoken\s*:/, name + " co truong token");
  assert.match(dto, /token_saved: boolean/);
});

test("giao dien Javis: o nhap token xoa gia tri ngay sau khi luu va chi hien 'Token saved'", () => {
  const card = read("src/screens/AskJavisCard.svelte");
  assert.match(card, /javisSetToken\(/);
  assert.match(card, /tokenInput = ""/);
  assert.match(card, /set\.javis\.ask\.token_saved/);
  assert.doesNotMatch(card, /javisGetToken|get_token|reveal|showToken/);
});

test("cua so Hoi AI chi goi dung 4 lenh Javis cho phep (D-4)", () => {
  const popup = [read("src/ai/AskAiPopup.svelte"), read("src/ai/JavisSheets.svelte")].join("\n");
  const used = new Set([...popup.matchAll(/api\.(javis[A-Za-z]+)/g)].map(m => m[1]));
  const allowed = new Set(["javisStatus", "javisAcceptConsent", "javisVerifyBrain", "javisUseBrainAnyway"]);
  for (const u of used) assert.ok(allowed.has(u), `${u} khong duoc goi o cua so Hoi AI`);
  assert.equal(ASK_AI_JAVIS_COMMANDS.length, 4);
});

test("javisSettingsErrKey: ma Cai dat co khoa ai.err.*, ma luc goi dung ask.jv.err.*, ma la ve generic", () => {
  assert.equal(javisSettingsErrKey("javis_lan_confirm_required"), "ai.err.javis_lan_confirm_required");
  assert.equal(javisSettingsErrKey("provider_rate_limited"), "ask.jv.err.rate");
  assert.equal(javisSettingsErrKey("khong_biet"), "ai.err.generic");
  assert.equal(javisSettingsErrKey(null), "ai.err.generic");
});
