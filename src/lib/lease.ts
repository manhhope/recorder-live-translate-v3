// Lease dich vu (ADR-26 muc 19): logic thuan cua giao dien, khong DOM, test bang `node --test`.
// Rust (`lease_run`) quyet dinh moi thu; o day chi chon khoa i18n va muc nghiem trong cua mot ban chup.
import type { LeaseView } from "./api.ts";

export const LEASE_EVENT = "lease://changed";

export const EMPTY_LEASE: LeaseView = {
  active: false, warn: null, offline: false, autoRetryExhausted: false, fatal: null, resetsAt: null, capType: null,
  capWarn: false, capWarn5: false, capReached: false, remainingSeconds: null,
};

export type LeaseBannerKind = "fatal" | "exhausted" | "offline" | "capReached" | "capWarn5" | "capWarn" | "warn";
export type LeaseBanner = { kind: LeaseBannerKind; key: string; level: "info" | "warn" | "crit" };

/** Ma dut khoat da biet -> khoa i18n; ma la -> `lease.fatal.other`. Khoa i18n khong chua dau gach duoi. */
export function fatalKey(code: string): string {
  const k = "lease.fatal." + code.replace(/_/g, "");
  return KNOWN_FATAL.has(code) ? k : "lease.fatal.other";
}
const KNOWN_FATAL = new Set([
  "quota_exhausted", "cap_day", "cap_month", "blocked_v1", "session_revoked", "account_locked", "reauth_required", "not_signed_in", "server_ended",
]);

/** Mot thong bao duy nhat, theo thu tu nghiem trong; null = khong hien gi. */
export function leaseBanner(v: LeaseView): LeaseBanner | null {
  if (!v.active && !v.fatal) return null;
  if (v.fatal) return { kind: "fatal", key: fatalKey(v.fatal), level: "crit" };
  if (v.autoRetryExhausted) return { kind: "exhausted", key: "lease.exhausted", level: "crit" };
  if (v.offline) return { kind: "offline", key: "lease.offline", level: "crit" };
  if (v.capReached) return { kind: "capReached", key: "lease.cap.reached", level: "crit" };
  if (v.capWarn5) return { kind: "capWarn5", key: "lease.cap.warn5", level: "warn" };
  if (v.capWarn) return { kind: "capWarn", key: "lease.cap.warn", level: "warn" };
  if (v.warn === "urgent") return { kind: "warn", key: "lease.warn.urgent", level: "crit" };
  if (v.warn === "bar") return { kind: "warn", key: "lease.warn.bar", level: "warn" };
  if (v.warn === "notice") return { kind: "warn", key: "lease.warn.notice", level: "warn" };
  if (v.warn === "icon") return { kind: "warn", key: "lease.warn.icon", level: "info" };
  return null;
}

/** Gio phut con lai de hien ("1 h 05 min"); null neu may chu khong gui. */
export function remainingParts(sec: number | null): { h: number; m: number } | null {
  if (sec == null || sec < 0) return null;
  return { h: Math.floor(sec / 3600), m: Math.floor((sec % 3600) / 60) };
}

/** Moc reset (epoch giay) -> Date, hoac null. */
export function resetDate(resetsAt: number | null): Date | null {
  return resetsAt == null ? null : new Date(resetsAt * 1000);
}
