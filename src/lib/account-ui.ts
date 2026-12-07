// Logic thuan cua man Tai khoan (Cai dat > Tai khoan): doi ma loi Rust thanh khoa i18n va suy ra trang thai hien thi.
// Khong goi mang, khong doc o dia: de test bang `node --test`.

/** Khoa i18n cho mot ma loi `account_*` tu Rust. Khoa cua spec 7.1 duoc dung nguyen xi; ma khac dung `err.account.*`. */
const ERR_KEYS: Record<string, string> = {
  account_offline: "auth.google.offline",
  account_timeout: "auth.google.timeout",
  account_denied: "auth.google.denied",
  account_email_unverified: "auth.google.emailUnverified",
  account_service_down: "auth.google.serviceDown",
  account_reauth_required: "auth.reauth.required",
  account_wrong_account: "auth.delete.wrongAccount",
  account_account_locked: "err.account.locked",
  account_server_email_not_allowed: "err.account.notAllowed",
  account_browser_failed: "err.account.browser",
  account_not_configured: "err.account.notconfigured",
  account_busy: "err.account.busy",
  account_not_signed_in: "auth.reauth.required",
};

export function accountErrKey(code: string): string {
  if (ERR_KEYS[code]) return ERR_KEYS[code];
  return "err.account.generic";
}

/** Huy dang nhap la y cua nguoi dung, khong phai loi. */
export const isCancelled = (code: string) => code === "account_cancelled";

export interface DeviceView { deviceId: string; name: string; current: boolean }
export interface AccountStatus {
  configured: boolean;
  state: "signed_out" | "signed_in_unverified" | "signed_in" | "reauth_required" | string;
  email: string | null;
  plan: string | null;
  remainingSeconds: number | null;
  blockedV1: boolean;
  simulated: boolean;
  devices: DeviceView[];
  activeLease: boolean;
  signingIn: boolean;
}
export type LoginResult = "signed_in" | "needs_terms" | "device_limit";
export interface LoginOut {
  result: LoginResult;
  termsVersion: string | null;
  devices: DeviceView[];
  created: boolean;
  trialGrantedSeconds: number;
  status: AccountStatus;
}

export type Screen = "not_configured" | "signed_out" | "waiting" | "signed_in" | "reauth";

/** Man hinh nao hien ra tu trang thai may chu bao ve. `waiting` thang moi thu khac khi dang cho trinh duyet. */
export function screenOf(s: AccountStatus | null, waiting: boolean): Screen {
  if (!s) return "signed_out";
  if (!s.configured) return "not_configured";
  if (waiting || s.signingIn) return "waiting";
  if (s.state === "reauth_required") return "reauth";
  if (s.state === "signed_in" || s.state === "signed_in_unverified") return "signed_in";
  return "signed_out";
}

/** Thoi gian con lai o dang `Hh Mm` (hoac `Mm`); khong am, lam tron xuong phut. */
export function formatRemaining(seconds: number | null): { h: number; m: number } | null {
  if (seconds == null) return null;
  const t = Math.max(0, Math.floor(seconds / 60));
  return { h: Math.floor(t / 60), m: t % 60 };
}

/** Goi tra phi chua mo: co khoa blocked_v1 (mac dinh) thi khong duoc hua gi voi nguoi dung. */
export const planPending = (s: AccountStatus | null) => !!s && s.blockedV1;
