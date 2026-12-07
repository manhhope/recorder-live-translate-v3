// Phien ghi DANG CHAY song o day (module toan cuc), khong phai trong component Record. Truoc day state/lines/live/
// level/status nam trong Record.svelte va kenh su kien (Channel) gan voi onEvent cua no; chuyen Cai dat/Phien thi Record
// bi go, dong ho dung, mat phu de va nut Dung/Tam dung roi vao trang thai lech voi backend (loi win-test e1079c0).
import * as api from "./api.ts";
import type { LineDto, SessionStateName, StatusCode } from "./api.ts";
import { app } from "./app.svelte.ts";
import { noteRecordingSuccess } from "./meeting.svelte.ts";
import { isSuccessfulStop } from "./meeting.ts";
import { afterLine, fromPartial, type LiveText } from "./live.ts";
import { normalizeName, type SpeakerInfo } from "./speakers.ts";
import { makeSpeakerActions } from "./speaker-actions.svelte.ts";

export const rec = $state({
  state: "idle" as SessionStateName,
  lines: [] as LineDto[],
  live: null as LiveText | null,
  level: 0,
  status: null as StatusCode | null,
  statusDetail: null as string | null,
  notices: [] as string[],
  /** N-7: so thuat ngu da gui / khong gui duoc luc mo phien (chi so). */
  vocab: null as { sent: number; skipped: number } | null,
  lastStop: null as { lines: number; drained: boolean } | null,
  sessionId: null as string | null,
  /** Nguoi noi cua phien dang hien tren man hinh (ADR-20), theo khoa. Rong khi khong bat nhan. */
  speakers: {} as Record<string, SpeakerInfo>,
  /** N-3: cap nhan co the la cung mot nguoi (sau khi noi lai), chua bam "Khong". */
  suggestions: [] as api.MergeSuggestion[],
  /** N-3: nguoi dung da dong hint "nhieu giong" / "khong co nhan" trong phien nay. */
  hintsClosed: { unavailable: false } as { unavailable: boolean },
  /** Phien cua cac dong dang hien: giu lai sau khi Dung de van doi ten duoc nguoi noi. */
  shownSessionId: null as string | null,
});

let timer: ReturnType<typeof setInterval> | undefined;
// Giu tham chieu kenh de no song suot phien (khong phu thuoc vong doi component).
let channel: ReturnType<typeof api.newChannel> | null = null;

export function setState(s: SessionStateName) {
  rec.state = s;
  app.recording = s !== "idle";
  void api.shellSetRecording(s === "recording").catch(() => {});
  clearInterval(timer);
  timer = undefined;
  if (s === "recording") timer = setInterval(() => app.seconds++, 1000);
}

/** Xoa man hinh phien cu va dat lai cac gia tri theo phien (nut Bat dau, Phien moi). */
export function resetForNewSession() {
  rec.lines = []; rec.live = null; rec.level = 0; rec.status = null; rec.statusDetail = null; rec.notices = []; rec.vocab = null; rec.lastStop = null;
  rec.speakers = {}; rec.shownSessionId = null; rec.suggestions = []; rec.hintsClosed = { unavailable: false };
}

export function upsertLine(l: LineDto) {
  const i = rec.lines.findIndex(x => x.captionLineId === l.captionLineId);
  if (i >= 0) rec.lines[i] = l; else rec.lines.push(l);
}

export function onEvent(e: api.UiEvent) {
  if (e.kind === "partial") rec.live = fromPartial(e.partial);
  else if (e.kind === "state") {
    if (e.state === "idle") rec.live = null;
    if (e.state === "recording" && rec.state === "idle") { app.seconds = 0; rec.level = 0; }
    setState(e.state);
    void api.sessionState().then(st => { rec.sessionId = st[1]; if (st[1]) { rec.shownSessionId = st[1]; app.lastSession = st[1]; } }).catch(() => {});
  } else if (e.kind === "line") {
    upsertLine(e.line);
    rec.live = afterLine(rec.live, e.line);
  } else if (e.kind === "speaker") {
    if (!rec.speakers[e.speakerKey]) {
      rec.speakers[e.speakerKey] = { speakerKey: e.speakerKey, streamTag: e.streamTag, ordinal: e.ordinal, displayName: null, mergedIntoKey: null };
      void loadSuggestions(); // nhan moi sau khi Soniox noi lai co the la nguoi cu (AC-N3-05.3)
    }
  } else if (e.kind === "level") rec.level = e.level;
  else if (e.kind === "status") { rec.status = e.code; rec.statusDetail = e.code === "rejected" || e.code === "network" ? (e.detail ?? null) : null; }
  else if (e.kind === "vocabulary") rec.vocab = { sent: e.sent, skipped: e.skipped };
  else if (e.kind === "notice") { if (!rec.notices.includes(e.code)) rec.notices.push(e.code); }
  else if (e.kind === "stopped") { rec.lastStop = { lines: e.lines, drained: e.drained }; rec.shownSessionId = e.sessionId; app.lastSession = e.sessionId; if (isSuccessfulStop(e.lines)) void noteRecordingSuccess(); }
}

/** Nap lai nguoi noi (va ten da dat) tu backend; giu nguoi noi vua den chua kip luu. */
export async function loadSpeakers(sessionId: string) {
  for (const r of await api.speakersList(sessionId)) rec.speakers[r.speakerKey] = { speakerKey: r.speakerKey, streamTag: r.streamTag, ordinal: r.ordinal, displayName: r.displayName, mergedIntoKey: r.mergedIntoKey ?? null };
}

/** Nap goi y gop cua phien dang hien (khong goi mang). */
export async function loadSuggestions() {
  const sid = rec.shownSessionId ?? rec.sessionId;
  if (!sid) return;
  try { rec.suggestions = await api.speakerMergeSuggestions(sid); } catch { rec.suggestions = []; }
}

export async function declineSuggestion(s: api.MergeSuggestion) {
  const sid = rec.shownSessionId ?? rec.sessionId;
  if (!sid) return;
  await api.speakerMergeDecline(sid, s.fromKey, s.intoKey);
  rec.suggestions = rec.suggestions.filter(x => x !== s);
}

/**
 * Nap lai nhan hieu luc (sua tay, gop, dau doan) tu kho cho cac dong dang hien. Dong hien thi co the gom nhieu cau:
 * lay nhan cua cau dau; coi la "da sua" neu cau nao bi sua. Dung ca khi phien da dung (khi do khong con dong "dang chay").
 */
export async function refreshSpeakerLines() {
  const sid = rec.shownSessionId ?? rec.sessionId;
  if (!sid) return;
  const d = await api.sessionGet(sid);
  const by = new Map(d.lines.map(l => [l.captionLineId, l] as const));
  for (const l of rec.lines) {
    const ids = l.fragmentIds?.length ? l.fragmentIds : [l.captionLineId];
    const first = by.get(ids[0]);
    if (!first) continue;
    const edited = ids.some(i => by.get(i)?.speakerEdited);
    l.speakerKey = first.speakerKey ?? l.speakerKey;
    l.speakerEdited = edited;
    l.speakerGuess = edited ? 0 : first.speakerGuess ?? l.speakerGuess ?? 0;
  }
  await loadSpeakers(sid);
  await loadSuggestions();
}

/** Thao tac sua nhan cho chip trong man Ghi. */
export const recSpeakerActions = makeSpeakerActions(() => rec.shownSessionId ?? rec.sessionId, refreshSpeakerLines);

/** Doi ten nguoi noi cua phien dang hien; ten rong = ve ten mac dinh. Loi cua backend duoc nem lai de hop doi ten hien. */
export async function renameSpeaker(speakerKey: string, name: string) {
  const sid = rec.shownSessionId ?? rec.sessionId;
  if (!sid) throw "not_found";
  await api.speakerRename(sid, speakerKey, name);
  const sp = rec.speakers[speakerKey];
  if (sp) sp.displayName = normalizeName(name) || null;
}

/** Kenh moi cho `session_start`; do store giu nen khong bi huy khi roi man Ghi. */
export function openChannel() {
  channel = api.newChannel(onEvent);
  return channel;
}

/**
 * Doi chieu voi backend: backend la nguon dung. Goi khi man Ghi gan lai va khi Dung/Tam dung bao `not_recording`.
 * - backend idle ma giao dien con tuong dang ghi (su kien idle roi mat) -> ve idle;
 * - backend dang ghi: lay trang thai that va nap lai dong chot (hop cac dong dang co, khong mat dong moi hon).
 */
export async function sync() {
  const [name, id] = await api.sessionState();
  rec.sessionId = id;
  if (id) { rec.shownSessionId = id; app.lastSession = id; }
  if (name === "idle") {
    if (rec.state !== "idle") { rec.live = null; setState("idle"); }
    return;
  }
  if (rec.state !== name) setState(name as SessionStateName);
  else if (name === "recording" && timer === undefined) setState("recording");
  try { for (const l of await api.sessionLines()) upsertLine(l); rec.lines.sort((a, b) => a.seq - b.seq); if (id) { await loadSpeakers(id); await loadSuggestions(); } } catch { /* backend cu: giu nguyen nhung gi da co */ }
}
