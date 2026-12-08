// Chong quen tat phien (spec qt-v1): logic thuan cua giao dien, khong DOM, test bang `node --test`.
// Rust giu nguon su that (idle, lease, dung phien); o day chi tinh so giay con lai tu han chot tuyet doi,
// chon khoa i18n cho hop thoai va quyet dinh nhung gi hien o cac man.
import type { GuardEnd, GuardPrompt, GuardView } from "./api.ts";

/** Su kien Tauri toan cuc: cua so chinh va cua so phu de S01 cung nghe. */
export const GUARD_EVENT = "guard://changed";

export const EMPTY_VIEW: GuardView = {
  mode: "byok", afterMin: 10, options: [5, 10, 15, 20, 30, 45, 60, 90, 120], canTurnOff: true, channelOn: false, clamped: false,
  prompt: null, lastEnd: null, notice: null,
};

/** Du dieu kien khoa de bat dau ghi: co khoa Soniox rieng HOAC dang o che do tai khoan (dung lease cua dich vu, khong can khoa). */
export const canStartRecording = (hasKey: boolean, v: GuardView): boolean => hasKey || v.mode === "account";

/** Dem nguoc cho phep nguoi doc man hinh doc: 60, 30, 10 giay (AC-QT02.7). */
export const ANNOUNCE_AT = [60, 30, 10] as const;
/** Dong bao "da tu dong dong vi co nguoi noi" hien 3 giay (AC-QT02.3). */
export const AUTOCLOSED_MS = 3000;
/** Nhip cap nhat so giay tren man hinh; con so luon tinh lai tu han chot, nen nhip cham van khong sai. */
export const TICK_MS = 250;

/**
 * So giay con lai, lam tron len (con 0,4 s van hien 1 de nguoi dung thay duoc), khong am. Tinh tu han chot tuyet doi
 * nen sai so <= 1 giay ke ca khi cua so vua duoc mo lai sau khi may ngu (AC-QT02.6). `totalSec` ke tran de dong ho lech khong hien 61.
 */
export function countdownSeconds(deadlineMs: number, nowMs: number, totalSec = 60): number {
  const left = Math.ceil((deadlineMs - nowMs) / 1000);
  return Math.min(Math.max(0, left), totalSec);
}

/** Da qua han chot: Rust dung phien ngay, khong mo dem nguoc moi (AC-QT02.6). */
export const isExpired = (deadlineMs: number, nowMs: number): boolean => nowMs >= deadlineMs;

/** Trinh doc man hinh chi doc o cac moc 60/30/10, moi moc mot lan (khong doc moi giay). `prev` = gia tri da doc truoc do (null = chua doc gi). */
export function shouldAnnounce(prev: number | null, cur: number): boolean {
  if (prev === null) return ANNOUNCE_AT.some(t => cur <= t) && cur > 0;
  return ANNOUNCE_AT.some(t => prev > t && cur <= t) && cur > 0;
}

export interface PromptText {
  titleKey: string; bodyKey: string; keepKey: string; stopKey: string; countdownKey: string;
  bodyValues: { minutes: number };
}
/** Khoa chuoi cua hop thoai: lop 1 (im lang) va lop 2 (gia han lease) dung cung mot the (spec 5.3). */
export function promptText(p: GuardPrompt): PromptText {
  const renew = p.kind === "renew";
  return {
    titleKey: renew ? "guard.renew.title" : "guard.prompt.title",
    bodyKey: renew ? "guard.renew.body" : p.body === "noise" ? "guard.prompt.body.noise" : "guard.prompt.body.silent",
    keepKey: renew ? "guard.renew.keep" : "guard.prompt.keep",
    stopKey: renew ? "guard.renew.stop" : "guard.prompt.stop",
    countdownKey: "guard.prompt.countdown",
    bodyValues: { minutes: p.silentMin },
  };
}

/** Nhan ly do dung (AC-QT01.6, AC-QT06.4). */
export function endLabel(e: GuardEnd): { key: string; values: { minutes: number } } {
  return { key: e.reason === "renew_declined" ? "guard.end.renewDeclined" : "guard.end.idle", values: { minutes: e.minutes } };
}

/** Nhan nho "Tu dung: tat" tren man Ghi khi dang ghi ma da tat (AC-QT04.4). */
export const showOffChip = (v: GuardView, recording: boolean): boolean => recording && v.afterMin === null;

/** The "da tu dung" chi hien khi khong con ghi (AC-QT01.8, AC-QT03.5). */
export const showEndCard = (v: GuardView, recording: boolean): boolean => !recording && v.lastEnd !== null;

export interface AfterOption { value: number | null; key: string; values?: { n: number } }
/** Danh sach lua chon theo che do: tai khoan 5 den 30 va khong co "Tat"; BYOK them "Tat" (AC-QT04.1, AC-QT04.2). */
export function afterOptions(v: GuardView): AfterOption[] {
  const list: AfterOption[] = v.options.map(n => ({ value: n, key: "guard.settings.minutes", values: { n } }));
  if (v.canTurnOff && v.mode === "byok") list.push({ value: null, key: "guard.settings.off" });
  return list;
}

/** Gia tri <select> <-> so phut. */
export const OFF_VALUE = "off";
export const toSelectValue = (m: number | null): string => (m === null ? OFF_VALUE : String(m));
export const fromSelectValue = (s: string): number | null => (s === OFF_VALUE ? null : Number(s));

/** Chon "Tat" can hop thoai xac nhan; doi sang gia tri khac thi ap dung ngay (AC-QT04.3). */
export const needsOffConfirm = (minutes: number | null): boolean => minutes === null;

/** Dong thong bao kenh canh bao (AC-QT04.7, AC-QT03.3). */
export const channelKey = (v: GuardView): string => (v.channelOn ? "guard.settings.channel.on" : "guard.settings.channel.off");
