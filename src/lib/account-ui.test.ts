import test from "node:test";
import assert from "node:assert/strict";
import { accountErrKey, formatRemaining, isCancelled, planPending, screenOf, type AccountStatus } from "./account-ui.ts";

const st = (o: Partial<AccountStatus> = {}): AccountStatus => ({
  configured: true, state: "signed_out", email: null, plan: null, remainingSeconds: null,
  blockedV1: true, simulated: false, devices: [], activeLease: false, signingIn: false, ...o,
});

test("error codes map to the spec 7.1 keys", () => {
  assert.equal(accountErrKey("account_offline"), "auth.google.offline");
  assert.equal(accountErrKey("account_timeout"), "auth.google.timeout");
  assert.equal(accountErrKey("account_denied"), "auth.google.denied");
  assert.equal(accountErrKey("account_email_unverified"), "auth.google.emailUnverified");
  assert.equal(accountErrKey("account_service_down"), "auth.google.serviceDown");
  assert.equal(accountErrKey("account_reauth_required"), "auth.reauth.required");
  assert.equal(accountErrKey("account_wrong_account"), "auth.delete.wrongAccount");
});

test("server refusal for an email outside the test list gets its own message, not the generic one", () => {
  assert.equal(accountErrKey("account_server_email_not_allowed"), "err.account.notAllowed");
});

test("unknown and server-specific codes fall back to a generic account message", () => {
  assert.equal(accountErrKey("account_server_nonce_used"), "err.account.generic");
  assert.equal(accountErrKey("whatever"), "err.account.generic");
});

test("cancelling is not an error", () => {
  assert.equal(isCancelled("account_cancelled"), true);
  assert.equal(isCancelled("account_denied"), false);
});

test("screen selection: not configured wins, waiting beats signed state", () => {
  assert.equal(screenOf(null, false), "signed_out");
  assert.equal(screenOf(st({ configured: false }), true), "not_configured");
  assert.equal(screenOf(st(), true), "waiting");
  assert.equal(screenOf(st({ signingIn: true }), false), "waiting");
  assert.equal(screenOf(st({ state: "signed_in" }), false), "signed_in");
  assert.equal(screenOf(st({ state: "signed_in_unverified" }), false), "signed_in");
  assert.equal(screenOf(st({ state: "reauth_required" }), false), "reauth");
  assert.equal(screenOf(st(), false), "signed_out");
});

test("remaining time rounds down to minutes and never goes negative", () => {
  assert.equal(formatRemaining(null), null);
  assert.deepEqual(formatRemaining(3600), { h: 1, m: 0 });
  assert.deepEqual(formatRemaining(3599), { h: 0, m: 59 });
  assert.deepEqual(formatRemaining(-5), { h: 0, m: 0 });
  assert.deepEqual(formatRemaining(7260), { h: 2, m: 1 });
});

test("plan is pending while blocked_v1 is on", () => {
  assert.equal(planPending(st()), true);
  assert.equal(planPending(st({ blockedV1: false })), false);
  assert.equal(planPending(null), false);
});
