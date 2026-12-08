import { test } from "node:test";
import assert from "node:assert/strict";
import { EMPTY_LEASE, LEASE_EVENT, fatalKey, leaseBanner, remainingParts, resetDate } from "./lease.ts";
import type { LeaseView } from "./api.ts";
import en from "../locales/en.json" with { type: "json" };
import vi from "../locales/vi.json" with { type: "json" };
import pt from "../locales/pt-PT.json" with { type: "json" };

const v = (p: Partial<LeaseView> = {}): LeaseView => ({ ...EMPTY_LEASE, active: true, ...p });

test("su kien trung ten voi Rust lease_run::EVENT", () => {
  assert.equal(LEASE_EVENT, "lease://changed");
});

test("khong hien gi khi lease khong chay hoac binh thuong", () => {
  assert.equal(leaseBanner(EMPTY_LEASE), null);
  assert.equal(leaseBanner(v()), null);
});

test("thang canh bao 19.5: icon < notice < bar < urgent, chi urgent la do", () => {
  assert.deepEqual(leaseBanner(v({ warn: "icon" }))?.level, "info");
  assert.deepEqual(leaseBanner(v({ warn: "notice" }))?.level, "warn");
  assert.deepEqual(leaseBanner(v({ warn: "bar" }))?.level, "warn");
  assert.deepEqual(leaseBanner(v({ warn: "urgent" }))?.level, "crit");
});

test("thu tu nghiem trong: fatal > het 30 phut > ngoai tuyen > han muc > canh bao", () => {
  const all = v({ fatal: "cap_day", autoRetryExhausted: true, offline: true, capReached: true, capWarn5: true, capWarn: true, warn: "urgent" });
  assert.equal(leaseBanner(all)?.kind, "fatal");
  assert.equal(leaseBanner({ ...all, fatal: null })?.kind, "exhausted");
  assert.equal(leaseBanner({ ...all, fatal: null, autoRetryExhausted: false })?.kind, "offline");
  assert.equal(leaseBanner({ ...all, fatal: null, autoRetryExhausted: false, offline: false })?.kind, "capReached");
  assert.equal(leaseBanner(v({ capWarn5: true, capWarn: true, warn: "urgent" }))?.kind, "capWarn5");
  assert.equal(leaseBanner(v({ capWarn: true, warn: "urgent" }))?.kind, "capWarn");
});

test("ma dut khoat van hien sau khi lease da dong (phien dung vi han muc)", () => {
  assert.equal(leaseBanner({ ...EMPTY_LEASE, fatal: "quota_exhausted" })?.kind, "fatal");
});

test("moi ma dut khoat cua may chu co khoa i18n trong ca 3 ngon ngu; ma la roi ve lease.fatal.other", () => {
  for (const c of ["quota_exhausted", "cap_day", "cap_month", "blocked_v1", "session_revoked", "account_locked", "reauth_required", "not_signed_in", "server_ended"]) {
    const k = fatalKey(c);
    assert.notEqual(k, "lease.fatal.other", c);
    for (const d of [en, vi, pt] as Record<string, string>[]) assert.ok(d[k], `${k}`);
  }
  assert.equal(fatalKey("something_new"), "lease.fatal.other");
});

test("moi khoa lease.* va err.lease* ma banner/Rust co the sinh ra deu co mat o 3 ngon ngu va khong co em dash", () => {
  const keys = Object.keys(en).filter(k => k.startsWith("lease.") || k.startsWith("err.lease") || k.startsWith("rec.notice.catchup"));
  assert.ok(keys.length >= 30);
  for (const k of keys) for (const d of [en, vi, pt] as Record<string, string>[]) {
    assert.ok(d[k], k);
    assert.ok(!d[k].includes("—"), k);
  }
});

test("ma loi xin lease cua Rust (start_error_code) ra khoa err.* co that", () => {
  const rust = ["lease_reauth", "lease_network", "lease_unavailable", "lease_internal", "lease_quota_exhausted", "lease_cap_day", "lease_cap_month", "lease_blocked_v1", "lease_session_revoked", "lease_account_locked", "lease_active"];
  for (const c of rust) {
    const k = "err." + c.replace(/_/g, "");
    assert.ok((en as Record<string, string>)[k], k);
  }
});

test("gio phut con lai va moc reset", () => {
  assert.deepEqual(remainingParts(3900), { h: 1, m: 5 });
  assert.deepEqual(remainingParts(240), { h: 0, m: 4 });
  assert.equal(remainingParts(null), null);
  assert.equal(remainingParts(-1), null);
  assert.equal(resetDate(null), null);
  assert.equal(resetDate(1_800_000_000)?.getTime(), 1_800_000_000_000);
});
