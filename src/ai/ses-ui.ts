// Ham thuan cho giao dien session phu (ADR-24, US-68). Khong cham IPC, khong cham DOM.
import type { Locale } from "../i18n/format.ts";
import { COMPAT_DEFAULT_URL, SES_MAX, type AttachedSession, type MessageSession, type ProviderSettings, type SessionBrief } from "./api.ts";

export type UiLoc = Locale;

/** Ngay hop le toi thieu/toi da (khop `check_date` o Rust, AC-68.30). */
export const DATE_MIN = "2000-01-01";
export const DATE_MAX = "2100-12-31";

const pad = (n: number, w = 2) => String(n).padStart(w, "0");
const isLeap = (y: number) => (y % 4 === 0 && y % 100 !== 0) || y % 400 === 0;
const daysIn = (y: number, m: number) => [31, isLeap(y) ? 29 : 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m - 1];

export const isoOf = (y: number, m: number, d: number) => `${pad(y, 4)}-${pad(m)}-${pad(d)}`;

/** Nhap ngay theo NGON NGU GIAO DIEN (khong theo he dieu hanh): en = thang/ngay/nam, vi va pt-PT = ngay/thang/nam. Dung ca ISO `2026-12-05`. */
export function parseUiDate(text: string, loc: UiLoc): { iso: string } | "empty" | "invalid" {
  const s = text.trim();
  if (!s) return "empty";
  let y: number, m: number, d: number;
  const iso = /^(\d{4})-(\d{1,2})-(\d{1,2})$/.exec(s);
  const sl = /^(\d{1,2})[/.-](\d{1,2})[/.-](\d{4})$/.exec(s);
  if (iso) { y = +iso[1]; m = +iso[2]; d = +iso[3]; }
  else if (sl) { y = +sl[3]; if (loc === "en") { m = +sl[1]; d = +sl[2]; } else { d = +sl[1]; m = +sl[2]; } }
  else return "invalid";
  if (m < 1 || m > 12 || d < 1 || d > daysIn(y, m)) return "invalid";
  const out = isoOf(y, m, d);
  return out < DATE_MIN || out > DATE_MAX ? "invalid" : { iso: out };
}

/** `2026-12-05` -> `12/05/2026` (en) / `05/12/2026` (vi, pt-PT). */
export function formatUiDate(iso: string, loc: UiLoc): string {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(iso);
  if (!m) return iso;
  return loc === "en" ? `${m[2]}/${m[3]}/${m[1]}` : `${m[3]}/${m[2]}/${m[1]}`;
}

/** Ngay lich dia phuong cua mot moc thoi gian (gio may), dang ISO. */
export const localIso = (d: Date): string => isoOf(d.getFullYear(), d.getMonth() + 1, d.getDate());

/** Lui `n` ngay lich (khong cong tru 24 gio, nen dung ca ngay chuyen gio mua he). */
export function addDaysIso(iso: string, n: number): string {
  const [y, m, d] = iso.split("-").map(Number);
  const x = new Date(y, m - 1, d + n);
  return localIso(x);
}

export type Quick = "today" | "d7" | "d30" | "all" | "custom";
export const QUICKS: Exclude<Quick, "custom">[] = ["today", "d7", "d30", "all"];

/** Bo loc nhanh -> hai o ngay (AC-68.29): Hom nay From=To=hom nay; 7 ngay: hom nay tru 6; 30 ngay: tru 29; Tat ca: xoa. */
export function quickRange(q: Exclude<Quick, "custom">, now: Date): { from: string; to: string } {
  const today = localIso(now);
  if (q === "today") return { from: today, to: today };
  if (q === "d7") return { from: addDaysIso(today, -6), to: today };
  if (q === "d30") return { from: addDaysIso(today, -29), to: today };
  return { from: "", to: "" };
}

/** Hai o ngay dang chu nguoi dung -> khoang gui xuong lop loi. Loi: tung o (`invalid`), thu tu (`order`). */
export interface RangeCheck { from: string | null; to: string | null; errFrom: boolean; errTo: boolean; errOrder: boolean; ok: boolean }
export function checkRange(fromText: string, toText: string, loc: UiLoc): RangeCheck {
  const f = parseUiDate(fromText, loc), t = parseUiDate(toText, loc);
  const errFrom = f === "invalid", errTo = t === "invalid";
  const from = typeof f === "object" ? f.iso : null, to = typeof t === "object" ? t.iso : null;
  const errOrder = !errFrom && !errTo && !!from && !!to && from > to;
  return { from, to, errFrom, errTo, errOrder, ok: !errFrom && !errTo && !errOrder };
}

/** Mot dong trong bo chon co chon duoc khong, va neu khong thi vi sao (AC-68.3). */
export type RowState = "ok" | "current" | "empty";
export const rowState = (b: SessionBrief, currentId: string): RowState => b.session_id === currentId ? "current" : !b.has_text ? "empty" : "ok";

export interface SelectAll { sel: string[]; added: number; skipped: number }
/**
 * "Select all in results" (AC-68.33): chi dong DANG HIEN, bo dong khong chon duoc va dong da tick; so cho trong = tran tru so da tick.
 * Tick cac dong dau theo thu tu hien thi cho du tran; `skipped` > 0 thi giao dien PHAI bao ro (khong cat am tham).
 */
export function selectAllInResults(rows: SessionBrief[], sel: string[], currentId: string): SelectAll {
  const room = Math.max(0, SES_MAX - sel.length);
  const cands = rows.filter(r => rowState(r, currentId) === "ok" && !sel.includes(r.session_id));
  const take = cands.slice(0, room);
  return { sel: [...sel, ...take.map(r => r.session_id)], added: take.length, skipped: cands.length - take.length };
}

/** Thay doi so voi cac session da gan: nut la "Add (n)" khi co them moi, "Update" khi chi bo tick (AC-68.35). */
export function diffSelection(attached: string[], sel: string[]): { add: string[]; remove: string[] } {
  return { add: sel.filter(s => !attached.includes(s)), remove: attached.filter(s => !sel.includes(s)) };
}

/** Uoc tinh token cua mot luot: tong ky tu (chinh + phu + tai lieu) / 3, lam tron len (AC-68.9). */
export const estTokens = (chars: number): number => Math.ceil(chars / 3);
export const BIG_CONTEXT_TOKENS = 60_000;
/** Canh bao khi vuot NGUONG (khong chan): 60.000 khong canh bao, 60.001 canh bao. */
export const contextIsBig = (chars: number): boolean => estTokens(chars) > BIG_CONTEXT_TOKENS;

/** Dai "Sessions sent to {provider}: S2 {ten}, S3 {ten}". `labels` theo thu tu gan (S2..S4). */
export function sesSentList(items: { label: string; title: string }[]): string {
  return items.map(i => `${i.label} ${i.title}`).join(", ");
}
/** Nhan thu tu gan cho khay cho (chua co cuoc chat): S2, S3, S4. */
export const pendingLabel = (index: number): string => `S${index + 2}`;

/** Nhan trich dan `S2 00:12:30` -> {n: 2, time: "00:12:30"}; khong dung dang thi null. */
export function parseSesLabel(label: string): { ses: number; time: string } | null {
  const m = /^S([2-4]) (\d{2}):(\d{2}):(\d{2})$/.exec(label);
  return m ? { ses: Number(m[1]), time: `${m[2]}:${m[3]}:${m[4]}` } : null;
}

/** Session cua mot tin tra loi theo nhan `S2`. */
export const sesOfLabel = (m: { sessions_used?: MessageSession[] }, ses: number): MessageSession | null =>
  (m.sessions_used ?? []).find(s => s.label === `S${ses}`) ?? null;

/** Co session nao chi duoc dung mot phan (cho co "Only part of the sessions was used"). */
export const anyPartial = (used: MessageSession[] | undefined): boolean => (used ?? []).some(u => u.lines_used < u.lines_total);

/** Thoi luong "1 h 05 min" / "12 min" / "45 s" gon, khong phu thuoc ngon ngu (chi dung chu so va ky hieu). */
export function shortDuration(ms: number | null): string {
  if (ms == null || ms < 0) return "";
  const s = Math.round(ms / 1000);
  const h = Math.floor(s / 3600), m = Math.floor((s % 3600) / 60), r = s % 60;
  return h > 0 ? `${h}:${pad(m)}:${pad(r)}` : `${m}:${pad(r)}`;
}

/** Cap ngon ngu "en > pt-PT" tu hai chuoi cua phien (nguon co the nhieu ngon ngu, phan cach bang dau phay). */
export const langPair = (b: SessionBrief): string => `${b.listen_langs.split(",").map(s => s.trim()).filter(Boolean).join("+") || "?"} > ${b.target_lang || "?"}`;

export const attachedIds = (list: AttachedSession[]): string[] => list.map(a => a.session_id);

const LOOPBACK = /^https?:\/\/(localhost|127(?:\.\d{1,3}){3}|\[::1\])(?::\d+)?(?:\/|$)/i;
/** Ollama / endpoint tuong thich o dia chi loopback (khop `doc_needs_no_consent` o Rust): khong can dong y, noi dung khong roi may. */
export function isLocalProvider(p: Pick<ProviderSettings, "provider" | "base_url"> | null | undefined): boolean {
  if (!p || (p.provider !== "ollama" && p.provider !== "compat")) return false;
  const url = p.base_url?.trim() || (p.provider === "ollama" ? "http://localhost:11434" : COMPAT_DEFAULT_URL);
  return LOOPBACK.test(url);
}
