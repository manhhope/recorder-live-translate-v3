// Logic thuan cua giao dien "Hoi AI qua Javis" (ADR-25): khong Svelte, khong goi lenh, de test bang node --test.
import type { BrainState, JavisStatus, StreamUpdate } from "./api.ts";

/** Ma `reason` cua `javis_ask_status` nghia la phai vao Cai dat truoc (chua co dia chi / brain / token). */
const SETUP_REASONS = ["javis_not_configured", "javis_no_brain", "no_key"];

/** Chua cau hinh xong: o nhap khoa, hien nut "Mo Cai dat". `null` = chua nap xong (khong coi la thieu cau hinh). */
export const jvNeedsSetup = (s: JavisStatus | null): boolean => !!s && !s.ready && SETUP_REASONS.includes(s.reason ?? "");
/** Da cau hinh nhung chua dong y gui noi dung cho Javis (hop dong y 5 y cua AC-108.2). */
export const jvNeedsConsent = (s: JavisStatus | null): boolean => !!s && !s.ready && s.reason === "consent_required";
/** Co the hoi duoc (san sang, hoac chi con thieu dong y). */
export const jvConfigured = (s: JavisStatus | null): boolean => !!s && (s.ready || s.reason === "consent_required");

export type BrainCheck = "match" | "mismatch" | "unconfirmed";
export interface BrainCheckInfo { state: BrainCheck; path: string | null }

/** `brain_check` cua luong tra loi: `text` = ket qua, `detail` = duong may chu bao (chi khi `mismatch`). Cap/khong hop le thi null. */
export function parseBrainCheck(u: StreamUpdate): BrainCheckInfo | null {
  if (u.kind !== "brain_check") return null;
  if (u.text !== "match" && u.text !== "mismatch" && u.text !== "unconfirmed") return null;
  const path = u.text === "mismatch" && u.detail ? u.detail.slice(0, 500) : null;
  return { state: u.text, path };
}

/** Trang thai dong cho dang cho cua mot luot: dong status MOI THAY dong cu, khong xep chong (AC-106). */
export interface JvLine { phase: "sent" | "status" | "still"; content: string }
export const JV_LINE_START: JvLine = { phase: "sent", content: "" };
/** `text` va `brain_check` khong doi dong cho (text se thay ca bong bong); `status` thay noi dung; `still_working` chi doi pha, giu dong status gan nhat. */
export function nextLine(cur: JvLine, u: StreamUpdate): JvLine {
  if (u.kind === "status") return { phase: cur.phase === "still" ? "still" : "status", content: u.text };
  if (u.kind === "still_working") return { phase: "still", content: cur.content };
  return cur;
}

/** Khoa i18n cho ma loi cua Javis (ADR-25 phan 15). Ma la khoa, khong bao gio la cau chu tu may chu. */
const ERR_KEYS: Record<string, string> = {
  provider_unauthorized: "ask.jv.err.token",
  javis_forbidden: "ask.jv.err.forbidden",
  provider_rate_limited: "ask.jv.err.rate",
  javis_turn_limit: "ask.jv.err.rate",
  javis_agent_not_found: "ask.jv.err.agent",
  provider_unreachable: "ask.jv.err.network",
  javis_server_error: "ask.jv.err.unavailable",
  javis_timeout: "ask.jv.timeout",
  javis_connection_lost: "ask.jv.lost",
  provider_bad_response: "ask.jv.err.stream",
  provider_cancelled: "ask.jv.cancelled",
  javis_busy: "ask.jv.one_at_a_time",
  javis_no_images: "ask.jv.no_images",
  javis_no_other_sessions: "ask.jv.no_files",
  provider_not_configured: "ask.jv.setup_needed",
};
export const javisErrKey = (code: string | null | undefined): string | null => (code ? ERR_KEYS[code] ?? null : null);

/** Ma loi o man Cai dat (va vai ma chung) co cau rieng trong `ai.err.*`. Bang tinh: khong do khoa luc chay (do se in canh bao i18n). */
const SETTINGS_ERR_KEYS: Record<string, string> = {
  javis_forbidden: "ai.err.javis_forbidden",
  javis_agent_not_found: "ai.err.javis_agent_not_found",
  javis_server_error: "ai.err.javis_server_error",
  javis_timeout: "ai.err.javis_timeout",
  javis_connection_lost: "ai.err.javis_connection_lost",
  javis_no_brain: "ai.err.javis_no_brain",
  javis_not_configured: "ai.err.javis_not_configured",
  javis_url_insecure: "ai.err.javis_url_insecure",
  javis_url_invalid: "ai.err.javis_url_invalid",
  javis_lan_confirm_required: "ai.err.javis_lan_confirm_required",
  javis_ack_required: "ai.err.javis_ack_required",
  javis_token_format: "ai.err.javis_token_format",
  javis_token_same_as_sync: "ai.err.javis_token_same_as_sync",
  javis_brain_duplicate: "ai.err.javis_brain_duplicate",
  javis_brain_path_invalid: "ai.err.javis_brain_path_invalid",
  javis_brain_limit_reached: "ai.err.javis_brain_limit_reached",
  javis_message_too_long: "ai.err.javis_message_too_long",
  javis_wrong_brain: "ai.err.javis_wrong_brain",
};
export const javisSettingsErrKey = (code: string | null | undefined): string => (code && SETTINGS_ERR_KEYS[code]) || javisErrKey(code) || "ai.err.generic";

/** Loi ma bam "Thu lai" khong giup duoc: phai sua o Cai dat, hoac da co hop canh bao rieng. */
const NO_RETRY = new Set(["javis_agent_not_found", "javis_no_images", "javis_no_other_sessions", "provider_not_configured", "consent_required", "javis_busy", "javis_wrong_brain"]);
export const javisRetryAllowed = (code: string | null | undefined): boolean => !code || !NO_RETRY.has(code);

/** Hoi hop "Xac minh truoc / Van gui": chi khi brain mac dinh chua xac minh va chua chon "Van gui" trong phien popup nay. */
export const verifyFirstNeeded = (state: BrainState | null | undefined, sendAnyway: boolean): boolean => state === "unverified" && !sendAnyway;

/** Dau hieu canh bao tren cau tra loi: do (sai brain), vang (chua xac nhan), hoac khong. */
export const brainWarn = (c: BrainCheckInfo | null | undefined): "red" | "yellow" | null => (c?.state === "mismatch" ? "red" : c?.state === "unconfirmed" ? "yellow" : null);

/** Token chi vao qua `javisSetToken`; moi DTO tra ve giao dien khong duoc chua token, dia chi, hay khoa nao co chu "token" ngoai `token_saved*`. */
export function leaksToken(value: unknown, token: string): boolean {
  if (!token) return false;
  return JSON.stringify(value ?? null).includes(token);
}
/** 4 lenh duy nhat cua so Hoi AI noi duoc goi (D-4); `check:caps` canh giu phia tep quyen, ham nay canh giu phia giao dien. */
export const ASK_AI_JAVIS_COMMANDS = ["javis_ask_status", "javis_ask_accept_consent", "javis_ask_verify_brain", "javis_ask_use_brain_anyway"] as const;
