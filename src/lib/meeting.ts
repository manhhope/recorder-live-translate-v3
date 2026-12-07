// N-5 G1: logic thuan cua giao dien nhac cuoc hop (khong DOM, khong Tauri). Moi quyet dinh hien the/hop thoai nam o day de test duoc.
import type { MeetingView, MeetingAppId } from "./api.ts";

export const EMPTY_VIEW: MeetingView = { enabled: false, legalAck: false, invite: "none", apps: [], silent: false, snoozedUntilMs: null, pendingApp: null, permission: "unknown" };

/** Moi `invoke` loi `legal_required` nghia la chua bam xac nhan phap ly; UI phai mo hop thoai chan, khong tu bat. */
export const needsLegal = (err: unknown): boolean => String((err as { message?: string })?.message ?? err).includes("legal_required");

/** Mot lan duy nhat sau lan ghi thanh cong dau tien (AC-N5-01.2): chi khi dang tat va chua tung moi. */
export const shouldShowInvite = (v: MeetingView): boolean => !v.enabled && v.invite === "pending";

/** The "Ghi cuoc hop nay?" chi hien khi dang bat, co app cho va chua o che do im lang. */
export const shouldShowCard = (v: MeetingView): boolean => v.enabled && v.pendingApp !== null;

/** Ghi chi 1 nguon (chi mic) thi goi y chon Ca hai de thu giong nguoi khac; he thong tat thi cung vay. */
export const needsSourceHint = (sysOn: boolean, micOn: boolean): boolean => micOn && !sysOn;

export const appName = (v: MeetingView, id: MeetingAppId | null): string => v.apps.find(a => a.id === id)?.name ?? "";

/** Chi khi ket thuc ghi co noi dung moi tinh la lan ghi thanh cong (lines > 0). */
export const isSuccessfulStop = (lines: number): boolean => lines > 0;

/** Trang thai the quyen thong bao -> cac nut hien ra. */
export function permActions(p: MeetingView["permission"]): { ask: boolean; openSettings: boolean; adminNote: boolean; denied: boolean } {
  return { ask: p === "unknown", openSettings: p === "denied", adminNote: p === "elevated", denied: p === "denied" };
}

/** Gio tam hoan hien trong ngon ngu nguoi dung; null neu da het han. */
export function snoozeLabel(untilMs: number | null, nowMs: number, fmt: (d: Date) => string): string | null {
  return untilMs !== null && untilMs > nowMs ? fmt(new Date(untilMs)) : null;
}
