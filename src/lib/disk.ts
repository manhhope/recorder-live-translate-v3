// Dia day (hoan-thien-1 muc 5): dinh dang dung luong va chon banner. Thuan TS de test.
import type { DiskStatus } from "./api.ts";

/** "38 MB", "1.2 GB": he thap phan (1 MB = 1.000.000 byte), khop cach he dieu hanh bao dung luong. */
export function formatBytes(n: number | null | undefined, decimal = "."): string {
  if (n === null || n === undefined || !Number.isFinite(n) || n < 0) return "?";
  const units = ["B", "KB", "MB", "GB", "TB"];
  let v = n; let i = 0;
  while (v >= 1000 && i < units.length - 1) { v /= 1000; i++; }
  const s = i <= 1 ? String(Math.round(v)) : v >= 100 ? String(Math.round(v)) : v.toFixed(v >= 10 ? 0 : 1);
  return `${decimal === "," ? s.replace(".", ",") : s} ${units[i]}`;
}

export type DiskBanner = "none" | "low" | "full";
/** `paused` = phien dang tam dung vi het cho (su kien disk://paused chua duoc go). Banner "full" thang "low". */
export function diskBanner(s: Pick<DiskStatus, "low"> | null, paused: boolean): DiskBanner {
  if (paused) return "full";
  return s?.low ? "low" : "none";
}

/** Nut Tiep tuc chi bam duoc khi con trong >= nguong tiep tuc (so voi backend), co tin hieu freeBytes null thi khong cho. */
export function canContinue(s: Pick<DiskStatus, "freeBytes" | "resumeAtBytes"> | null): boolean {
  return !!s && s.freeBytes !== null && s.freeBytes >= s.resumeAtBytes;
}

/** Con thieu bao nhieu byte de tiep tuc (0 neu du hoac khong biet). */
export function bytesShort(s: Pick<DiskStatus, "freeBytes" | "resumeAtBytes"> | null): number {
  if (!s || s.freeBytes === null) return 0;
  return Math.max(0, s.resumeAtBytes - s.freeBytes);
}
