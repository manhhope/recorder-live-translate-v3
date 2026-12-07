// Bien ban hop (N-2): kieu du lieu, lenh Tauri va logic sua thuan (kiem bang node --test).
// Noi dung bien ban la du lieu nhay cam: khong ghi vao nhat ky, khong dua vao {@html}.
import { Channel, invoke } from "@tauri-apps/api/core";
import type { Provider } from "./api.ts";
import type { MinutesProvider } from "./minutes-gate.ts";
import type { SummaryPlan, SummaryProgress, TargetLang } from "./summary.ts";

export type Origin = "ai" | "edited" | "user";
export interface Block { text: string; origin: Origin; excluded: boolean }
export interface Point { id: number; text: string; origin: Origin; excluded: boolean; refs: string[] }
export interface Action {
  id: number; task: string; origin: Origin;
  owner: string | null; owner_origin: Origin; due: string | null; due_origin: Origin;
  removed_owner: string | null; removed_due: string | null; excluded: boolean; refs: string[];
}
export interface MinutesDoc {
  version: number; summary: Block; points: Point[]; actions: Action[]; notes: Block;
  removed_count: number; translated: boolean;
}
export interface MinutesOut {
  lang: TargetLang; doc: MinutesDoc; hasAi: boolean; hasPrev: boolean; provider: string | null; updatedAt: string; unreviewed: number;
  /** N-3: nhan nguoi noi da doi sau khi bien ban luu; chi nhac, khong tu tao lai. */
  speakersStale?: boolean;
}
export interface MinutesDraftOut {
  status: "completed" | "failed" | "cancelled"; errorCode: string | null; failedAt: number | null; plan: SummaryPlan; minutes: MinutesOut | null;
}
export interface SourceLine { clock: string; source: string; translation: string }
export type Template = "full" | "brief" | "actions" | "cited";
export type MinFormat = "docx" | "md";
export type MinContent = "both" | "translation" | "source";
export interface ExportArgs { template: Template; format: MinFormat; footer: boolean; content: MinContent; attachTranscript: boolean; withSpeakers: boolean; labelLang: TargetLang }
export interface ExportOut { path: string; missingImages: number; warning: string | null }

// Gioi han (AC-121.7), khop Rust (`minutes::MAX_*`).
export const MAX_SUMMARY_CHARS = 10_000;
export const MAX_ITEMS = 200;
export const MAX_ITEM_CHARS = 2_000;
export const MAX_HISTORY = 100;
export const AUTOSAVE_MS = 2_000;
export const TEMPLATES: Template[] = ["full", "brief", "actions", "cited"];
export const FORMATS: MinFormat[] = ["docx", "md"];
export const CONTENTS: MinContent[] = ["both", "translation", "source"];

export const minutesGet = (sessionId: string, lang: string) => invoke<MinutesOut | null>("minutes_get", { sessionId, lang });
export const minutesLangs = (sessionId: string) => invoke<string[]>("minutes_langs", { sessionId });
export const minutesSessions = () => invoke<string[]>("minutes_sessions");
export const minutesBlank = (sessionId: string, lang: string) => invoke<MinutesOut>("minutes_blank", { sessionId, lang });
export const minutesSave = (sessionId: string, lang: string, doc: MinutesDoc) => invoke<void>("minutes_save", { sessionId, lang, doc });
export const minutesRestoreAi = (sessionId: string, lang: string) => invoke<MinutesOut>("minutes_restore_ai", { sessionId, lang });
export const minutesRestorePrev = (sessionId: string, lang: string) => invoke<MinutesOut>("minutes_restore_prev", { sessionId, lang });
export const minutesDelete = (sessionId: string, lang: string) => invoke<boolean>("minutes_delete", { sessionId, lang });
export const minutesSources = (sessionId: string, refs: string[]) => invoke<SourceLine[]>("minutes_sources", { sessionId, refs });
export const minutesPreview = (sessionId: string, lang: string, args: ExportArgs) => invoke<string>("minutes_preview", { sessionId, lang, args });
export const minutesExport = (sessionId: string, lang: string, args: ExportArgs, dir: string | null) =>
  invoke<ExportOut | null>("minutes_export", { sessionId, lang, args, dir });

export function draftMinutes(sessionId: string, lang: TargetLang, provider: MinutesProvider | null, onProgress: (p: SummaryProgress) => void) {
  const ch = new Channel<SummaryProgress>();
  ch.onmessage = onProgress;
  return invoke<MinutesDraftOut>("ai_minutes_draft", { sessionId, lang, provider, onProgress: ch });
}
export const translateMinutes = (sessionId: string, fromLang: TargetLang, provider: MinutesProvider | null) =>
  invoke<MinutesOut>("ai_minutes_translate", { sessionId, fromLang, provider });

// ---------------------------------------------------------------- sua thuan (khong doi doi tuong cu)

export type Section = "points" | "actions";
const clone = <T>(o: T): T => JSON.parse(JSON.stringify(o)) as T;
/** Sua chu thi nguon goc `ai` thanh `edited`; `edited` va `user` giu nguyen (AC-121.1). */
const touched = (o: Origin): Origin => (o === "user" ? "user" : "edited");

/** Do dai toi da cua mot truong; `null` neu khong gioi han. Tom tat/ghi chu 10.000, moi muc 2.000 (AC-121.7). */
export const maxChars = (kind: "summary" | "notes" | "item"): number => (kind === "item" ? MAX_ITEM_CHARS : MAX_SUMMARY_CHARS);
export const tooLong = (text: string, kind: "summary" | "notes" | "item"): boolean => [...text].length > maxChars(kind);

export function setBlock(d: MinutesDoc, which: "summary" | "notes", text: string): MinutesDoc {
  if (tooLong(text, which)) return d;
  const o = clone(d);
  o[which] = { ...o[which], text, origin: touched(o[which].origin) };
  return o;
}
export function setPointText(d: MinutesDoc, id: number, text: string): MinutesDoc {
  if (tooLong(text, "item")) return d;
  const o = clone(d);
  const p = o.points.find(x => x.id === id);
  if (!p) return d;
  p.text = text; p.origin = touched(p.origin);
  return o;
}
export function setActionText(d: MinutesDoc, id: number, task: string): MinutesDoc {
  if (tooLong(task, "item")) return d;
  const o = clone(d);
  const a = o.actions.find(x => x.id === id);
  if (!a) return d;
  a.task = task; a.origin = touched(a.origin);
  return o;
}
/** Nguoi go owner/due: gia tri nguoi dung khong bi kiem co hoc va khong bi xoa (AC-123.6), nen origin = `user`. */
export function setActionField(d: MinutesDoc, id: number, field: "owner" | "due", value: string): MinutesDoc {
  if (tooLong(value, "item")) return d;
  const o = clone(d);
  const a = o.actions.find(x => x.id === id);
  if (!a) return d;
  const v = value.trim() === "" ? null : value;
  if (field === "owner") { a.owner = v; a.owner_origin = v === null ? "ai" : "user"; if (v !== null) a.removed_owner = null; }
  else { a.due = v; a.due_origin = v === null ? "ai" : "user"; if (v !== null) a.removed_due = null; }
  return o;
}
export const nextId = (items: { id: number }[]): number => items.reduce((m, x) => Math.max(m, x.id), 0) + 1;

/** Them muc moi (nguon goc `user`); chan khi da du 200 muc (AC-121.7). */
export function addItem(d: MinutesDoc, section: Section): MinutesDoc {
  if (d[section].length >= MAX_ITEMS) return d;
  const o = clone(d);
  if (section === "points") o.points.push({ id: nextId(o.points), text: "", origin: "user", excluded: false, refs: [] });
  else o.actions.push({ id: nextId(o.actions), task: "", origin: "user", owner: null, owner_origin: "user", due: null, due_origin: "user", removed_owner: null, removed_due: null, excluded: false, refs: [] });
  return o;
}
export function removeItem(d: MinutesDoc, section: Section, id: number): MinutesDoc {
  const o = clone(d);
  const list = o[section] as { id: number }[];
  const i = list.findIndex(x => x.id === id);
  if (i < 0) return d;
  list.splice(i, 1);
  return o;
}
/** Doi cho len/xuong (`dir` -1 hoac +1); o bien thi khong doi (AC-121.2). */
export function moveItem(d: MinutesDoc, section: Section, id: number, dir: -1 | 1): MinutesDoc {
  const list = d[section] as { id: number }[];
  const i = list.findIndex(x => x.id === id);
  const j = i + dir;
  if (i < 0 || j < 0 || j >= list.length) return d;
  const o = clone(d);
  const l = o[section] as { id: number }[];
  [l[i], l[j]] = [l[j], l[i]];
  return o;
}
/** Bat/tat "bo khoi xuat" (AC-121.3); `which` la tom tat/ghi chu hoac mot muc. */
export function toggleExclude(d: MinutesDoc, target: { block: "summary" | "notes" } | { section: Section; id: number }): MinutesDoc {
  const o = clone(d);
  if ("block" in target) { o[target.block].excluded = !o[target.block].excluded; return o; }
  const it = (o[target.section] as { id: number; excluded: boolean }[]).find(x => x.id === target.id);
  if (!it) return d;
  it.excluded = !it.excluded;
  return o;
}
/** Xoa mot moc nguon la thao tac rieng cua nguoi dung (AC-122.5). */
export function removeRef(d: MinutesDoc, section: Section, id: number, ref: string): MinutesDoc {
  const o = clone(d);
  const it = (o[section] as { id: number; refs: string[] }[]).find(x => x.id === id);
  if (!it || !it.refs.includes(ref)) return d;
  it.refs = it.refs.filter(r => r !== ref);
  return o;
}

// ---------------------------------------------------------------- lich su hoan tac / lam lai (AC-121.4)

export interface History { past: MinutesDoc[]; present: MinutesDoc; future: MinutesDoc[] }
export const newHistory = (d: MinutesDoc): History => ({ past: [], present: d, future: [] });
/** Ghi mot buoc; khong doi (cung doi tuong) thi bo qua. Giu toi da `MAX_HISTORY` buoc (>= 50 theo AC-121.4). */
export function commit(h: History, next: MinutesDoc): History {
  if (next === h.present) return h;
  const past = [...h.past, h.present];
  if (past.length > MAX_HISTORY) past.shift();
  return { past, present: next, future: [] };
}
export const canUndo = (h: History) => h.past.length > 0;
export const canRedo = (h: History) => h.future.length > 0;
export function undo(h: History): History {
  if (!canUndo(h)) return h;
  return { past: h.past.slice(0, -1), present: h.past[h.past.length - 1], future: [h.present, ...h.future] };
}
export function redo(h: History): History {
  if (!canRedo(h)) return h;
  return { past: [...h.past, h.present], present: h.future[0], future: h.future.slice(1) };
}

// ---------------------------------------------------------------- tu luu (AC-121.5)

export interface Autosaver { schedule(doc: MinutesDoc): void; flush(): Promise<void>; cancel(): void }
type Timers = { set: (fn: () => void, ms: number) => unknown; clear: (t: unknown) => void };
const realTimers: Timers = { set: (fn, ms) => setTimeout(fn, ms), clear: t => clearTimeout(t as ReturnType<typeof setTimeout>) };

/** Luu sau `ms` ke tu lan go cuoi (toi da 2 giay). Loi luu bao qua `onState("error")`, khong nuot (AC-121.6). */
export function autosaver(
  save: (doc: MinutesDoc) => Promise<void>,
  onState: (s: "saving" | "saved" | "error") => void,
  ms = AUTOSAVE_MS,
  timers: Timers = realTimers,
): Autosaver {
  let pending: MinutesDoc | null = null;
  let timer: unknown = null;
  let chain: Promise<void> = Promise.resolve();
  const run = (): Promise<void> => {
    if (timer !== null) { timers.clear(timer); timer = null; }
    const doc = pending;
    if (!doc) return chain;
    pending = null;
    onState("saving");
    chain = chain.then(() => save(doc)).then(() => { if (!pending) onState("saved"); }, () => { onState("error"); });
    return chain;
  };
  return {
    schedule(doc) { pending = doc; if (timer !== null) timers.clear(timer); timer = timers.set(() => { timer = null; void run(); }, ms); },
    flush: run,
    cancel() { if (timer !== null) { timers.clear(timer); timer = null; } pending = null; },
  };
}

// ---------------------------------------------------------------- nhan hien thi

/** Ma loi ngan tu Rust (`Result<_, String>`); bo phan sau dau `|` neu co. Khong tra noi dung bien ban. */
export function errCode(e: unknown): string {
  const raw = typeof e === "string" ? e : (e as { message?: string })?.message ?? "unknown";
  const i = raw.indexOf("|");
  return i < 0 ? raw : raw.slice(0, i);
}

export const originKey = (o: Origin): string => `min.origin.${o}`;
export const templateKey = (t: Template): string => `min.template.${t}`;
/** Ma loi Rust -> khoa i18n; ma la khong biet thi `null` (de goi `api.errKey` o noi goi). */
export function minErrKey(code: string): string | null {
  switch (code) {
    case "minutes_parse": return "min.err.parse";
    case "minutes_storage": return "min.err.save";
    case "min_export_failed": return "min.err.export";
    case "minutes_too_long": return "min.err.toolong";
    case "minutes_empty": return "min.err.nosession";
    case "invalid_input": return "min.err.nosession";
    default: return null;
  }
}
/** Cac muc AI chua duoc nguoi dung dong toi (AC-125.7), tinh o phia giao dien de chi bao truoc khi luu. */
export function unreviewedCount(d: MinutesDoc): number {
  const n = (b: Block) => (b.text.trim() !== "" && b.origin === "ai" && !b.excluded ? 1 : 0);
  return n(d.summary) + d.points.filter(p => p.origin === "ai" && !p.excluded).length + d.actions.filter(a => a.origin === "ai" && !a.excluded).length;
}
/** Nhan trang thai cua gia tri nguoi/han (AC-123.8): `ai` khop ban ghi, `user` nguoi nhap, `removed` bi xoa, `empty`. */
export function valueState(a: Action, f: "owner" | "due"): "ai" | "user" | "removed" | "empty" {
  const v = a[f], o = f === "owner" ? a.owner_origin : a.due_origin, r = f === "owner" ? a.removed_owner : a.removed_due;
  if (v) return o === "ai" ? "ai" : "user";
  return r ? "removed" : "empty";
}

// ---------------------------------------------------------------- nho lua chon xuat (AC-124.1)

export interface MinPrefs { template: Template; format: MinFormat; content: MinContent; footer: boolean; withSpeakers: boolean; dir: string | null }
export const MIN_PREFS_KEY = "rlt.minutes.export";
type PrefStore = Pick<Storage, "getItem" | "setItem">;
/** Mac dinh: mau day du, Word, chan trang bat. Dinh kem ban ghi KHONG nho: moi lan mo mac dinh tat (AC-125.3). */
export function loadMinPrefs(store: PrefStore): MinPrefs {
  const dflt: MinPrefs = { template: "full", format: "docx", content: "both", footer: true, withSpeakers: false, dir: null };
  try {
    const o = JSON.parse(store.getItem(MIN_PREFS_KEY) ?? "{}");
    return {
      template: TEMPLATES.includes(o.template) ? o.template : dflt.template,
      format: FORMATS.includes(o.format) ? o.format : dflt.format,
      content: CONTENTS.includes(o.content) ? o.content : dflt.content,
      footer: typeof o.footer === "boolean" ? o.footer : dflt.footer,
      withSpeakers: typeof o.withSpeakers === "boolean" ? o.withSpeakers : dflt.withSpeakers,
      dir: typeof o.dir === "string" && o.dir ? o.dir : null,
    };
  } catch { return dflt; }
}
export function saveMinPrefs(store: PrefStore, p: MinPrefs): boolean {
  try { store.setItem(MIN_PREFS_KEY, JSON.stringify(p)); return true; } catch { return false; }
}
