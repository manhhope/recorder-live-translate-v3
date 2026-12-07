// Nhan nguoi noi (ADR-20, thiet ke popup-ask-ai-speaker-labels muc 3): ham thuan cho chip va hop doi ten.
// Khong dung rune/DOM de test duoc bang `node --test`.

export interface SpeakerInfo { speakerKey: string; streamTag: string; ordinal: number; displayName: string | null;
  /** N-3: nhan nay dang duoc gop vao nhan khac. */
  mergedIntoKey?: string | null }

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

// ---- N-3: sua tay, gop, doan, goi y (ham thuan, test bang `node --test`) ----

export const GUESS_SHORT = 1;
export const GUESS_INHERITED = 2;
export const GUESS_MINORITY = 4;
/** Thoi gian toi thieu hien nut "Hoan tac" sau khi sua nhan (AC-N3-04.3). */
export const UNDO_WINDOW_MS = 8000;
/** So nhan khac nhau tu do hien goi y "nhieu giong" (AC-N3-02.5). */
export const MANY_VOICES = 5;
/** So giay tieng noi lien khong co nhan nao thi hien `spk.unavailable` (AC-N3-02.6). */
export const UNAVAILABLE_AFTER_MS = 30_000;

export interface MergeInfo { speakerKey: string; mergedIntoKey?: string | null }

/**
 * Nhan hieu luc sau chuoi gop (A vao B, B vao C => C). An toan khi du lieu co vong: dung lai o khoa dau tien lap lai
 * va tra ve khoa goc, khong treo.
 */
export function resolveMerged(key: string, all: readonly MergeInfo[]): string {
  const into = new Map(all.map(s => [s.speakerKey, s.mergedIntoKey ?? null] as const));
  const seen = new Set<string>([key]);
  let cur = key;
  for (;;) {
    const next = into.get(cur);
    if (!next || !into.has(next)) return cur;
    if (seen.has(next)) return key;
    seen.add(next);
    cur = next;
  }
}

/** Gop `from` vao `into` co tao vong khong (gom `from === into`)? Giong luat Rust `speaker_merge_cycle`. */
export function wouldCycle(from: string, into: string, all: readonly MergeInfo[]): boolean {
  if (from === into) return true;
  return resolveMerged(into, all) === from || resolveMerged(into, all.filter(s => s.speakerKey !== from)) === from;
}

export interface LineMarks { speakerKey?: string | null; speakerEdited?: boolean; speakerGuess?: number }
export type LineMark = "none" | "guess" | "edited";

/** Dong da sua tay KHONG BAO GIO hien dau "doan" (AC-N3-04.5); dong co bit doan hien dau "?" ; con lai khong dau. */
export function lineMark(l: LineMarks): LineMark {
  if (l.speakerEdited) return "edited";
  return (l.speakerGuess ?? 0) !== 0 ? "guess" : "none";
}

/** Chip chi hien khi dong co khoa; dong khong co nhan thi KHONG co chip (khong bia, AC-N3-02.6). */
export const hasChip = (l: LineMarks): boolean => !!l.speakerKey;

/** So nhan khac nhau (da gop) co trong cac dong da chot. */
export function distinctLabels(lines: readonly LineMarks[], all: readonly MergeInfo[]): number {
  const s = new Set<string>();
  for (const l of lines) if (l.speakerKey) s.add(resolveMerged(l.speakerKey, all));
  return s.size;
}

export const showManyVoicesHint = (lines: readonly LineMarks[], all: readonly MergeInfo[]): boolean =>
  distinctLabels(lines, all) >= MANY_VOICES;

export interface TimedLine extends LineMarks { offsetMs: number }
/**
 * Dung khi tu dong dau tien den dong cuoi da chot cua phien bat nhan keo dai >= 30 giay ma KHONG dong nao co nhan
 * (AC-N3-02.6). `nowMs`: moc thoi gian hien tai cua phien (cung don vi voi `offsetMs`).
 */
export function unavailableHint(lines: readonly TimedLine[], nowMs: number): boolean {
  if (lines.length === 0) return false;
  if (lines.some(l => !!l.speakerKey)) return false;
  return nowMs - lines[0].offsetMs >= UNAVAILABLE_AFTER_MS;
}

/** Ung vien khi chon nguoi noi cho mot dong: moi nguoi con hien (chua bi gop di) tru nguoi dang gan. */
export function candidates(all: readonly (SpeakerInfo & MergeInfo)[], currentKey: string | null): (SpeakerInfo & MergeInfo)[] {
  return all.filter(s => !s.mergedIntoKey && s.speakerKey !== currentKey).sort((a, b) => a.ordinal - b.ordinal);
}

/** Ung vien khi gop `from` vao nguoi khac: bo chinh no va moi nguoi ma gop vao se tao vong. */
export function mergeTargets(all: readonly (SpeakerInfo & MergeInfo)[], from: string): (SpeakerInfo & MergeInfo)[] {
  return all.filter(s => !s.mergedIntoKey && s.speakerKey !== from && !wouldCycle(from, s.speakerKey, all)).sort((a, b) => a.ordinal - b.ordinal);
}

/** Con trong cua so hoan tac khong? */
export const undoOpen = (sinceMs: number, nowMs: number): boolean => nowMs - sinceMs < UNDO_WINDOW_MS;

export interface Suggestion { fromKey: string; intoKey: string }
/** Bo goi y chua duoc hien/da bam "No": chi giu cap ma ca hai nhan van ton tai va chua gop vao nhau. */
export function visibleSuggestions(sug: readonly Suggestion[], all: readonly MergeInfo[]): Suggestion[] {
  const alive = new Map(all.map(s => [s.speakerKey, s.mergedIntoKey ?? null] as const));
  return sug.filter(s => alive.has(s.fromKey) && alive.has(s.intoKey) && !alive.get(s.fromKey) && !alive.get(s.intoKey));
}

/** Dong ma mot chip dang sua (N-3). */
export interface LineCtx {
  /** Id cac cau da luu tao nen dong hien thi nay (thuong 1; dong gop dong co nhieu). */
  captionLineIds: number[];
  edited: boolean;
  guess: boolean;
}

/** Cac thao tac sua nhan ma chip goi; man hinh ghi va man phien tu cung cap. Loi duoc nem lai de chip hien. */
export interface SpeakerActions {
  /** `speakerKey` null = ve nhan goc. `following`: kem cac dong sau cung nhan goc. `doneName`: ten hien tren thanh hoan tac. */
  fixLines(line: LineCtx, speakerKey: string | null, following: boolean, doneName: string): Promise<void>;
  /** Tao nguoi noi moi va gan dong cho nguoi do. */
  fixToNew(line: LineCtx, following: boolean, doneName: (ordinal: number) => string): Promise<void>;
  merge(from: string, into: string): Promise<void>;
  unmerge(key: string): Promise<void>;
}

/** Ma loi cua backend -> khoa chuoi giao dien. */
export function speakerErrKey(e: unknown): string {
  const c = typeof e === "string" ? e : (e as { message?: string })?.message ?? "";
  if (c.startsWith("speaker_merge_cycle") || c.startsWith("speaker_merge_self")) return "spk.merge.cycle";
  if (c.startsWith("speaker_name_duplicate")) return "spk.rename.dup";
  if (c.startsWith("speaker_name_invalid")) return "spk.rename.long";
  return "err.generic";
}
