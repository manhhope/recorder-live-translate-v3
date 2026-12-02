// Nhan nguoi noi (ADR-20, thiet ke popup-ask-ai-speaker-labels muc 3): ham thuan cho chip va hop doi ten.
// Khong dung rune/DOM de test duoc bang `node --test`.

export interface SpeakerInfo { speakerKey: string; streamTag: string; ordinal: number; displayName: string | null }

/** Ten toi da (thiet ke SP-09); Rust cung chan o `rename_speaker`. */
export const MAX_NAME = 24;
/** Soniox phan biet toi da 15 nguoi; tu nguoi thu 16 chip xam co dau + (SP-06). */
export const MAX_DISTINCT = 15;
/** So sac trong bang mau: nguoi 1-8 chip dac, nguoi 9-15 dung lai 8 sac do o dang vien rong. */
export const PALETTE_SIZE = 8;

export interface ChipLook {
  /** Sac 0..7, `null` = chip xam "nguoi khac". */
  slot: number | null;
  outline: boolean;
  other: boolean;
}

export function chipLook(ordinal: number): ChipLook {
  if (!Number.isInteger(ordinal) || ordinal < 1 || ordinal > MAX_DISTINCT) return { slot: null, outline: false, other: true };
  const i = ordinal - 1;
  return { slot: i % PALETTE_SIZE, outline: i >= PALETTE_SIZE, other: false };
}

/** Cat, gop khoang trang (giong Rust `rename_speaker`). */
export function normalizeName(raw: string): string {
  return raw.split(/\s+/u).filter(Boolean).join(" ");
}

/** Chu cai dau cua toi da hai tu dau (SP-07): "Ana Silva" -> "AS". */
export function initials(name: string): string {
  return normalizeName(name).split(" ").slice(0, 2).map(w => Array.from(w)[0] ?? "").join("").toUpperCase();
}

export type NameProblem = "too_long" | "duplicate" | "control";

/** Kiem ten truoc khi gui (ten rong la hop le = ve ten mac dinh). `others`: ten cua cac nguoi noi KHAC trong phien. */
export function nameProblem(raw: string, others: readonly (string | null)[]): NameProblem | null {
  const n = normalizeName(raw);
  if (Array.from(n).length > MAX_NAME) return "too_long";
  // eslint-disable-next-line no-control-regex
  if (/[\u0000-\u001f\u007f-\u009f]/u.test(n)) return "control";
  if (n && others.some(o => o && o.toLowerCase() === n.toLowerCase())) return "duplicate";
  return null;
}

/** Ten hien thi: ten do chu dat hoac "Speaker N" (`defaultName` la ham dich `spk.default`). */
export function speakerName(s: Pick<SpeakerInfo, "ordinal" | "displayName">, defaultName: (n: number) => string): string {
  return s.displayName?.trim() ? s.displayName : defaultName(s.ordinal);
}

/** Chu tren chip: ma ("S3") khi chua doi ten, chu cai dau khi da doi ten, "+" cho nguoi thu 16 tro di. */
export function chipText(s: Pick<SpeakerInfo, "ordinal" | "displayName">, code: (n: number) => string): string {
  if (chipLook(s.ordinal).other) return "+";
  return s.displayName?.trim() ? initials(s.displayName) : code(s.ordinal);
}

/** Cac ten da dung boi nguoi noi khac. */
export const otherNames = (all: readonly SpeakerInfo[], key: string): (string | null)[] =>
  all.filter(s => s.speakerKey !== key).map(s => s.displayName);
