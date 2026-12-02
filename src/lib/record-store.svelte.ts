// Trang thai man Ghi giu o cap ung dung (ADR-19 T-P7, R-P2). Truoc day cac dong chu, chu tam, trang thai va dong ho nam
// trong Record.svelte: doi man (Phien, Cai dat...) khi dang ghi thi Record bi huy, man Ghi quay lai trong va dong ho dung,
// va kenh su kien van tro vao ham cua ban da huy. Gio kenh ghi thang vao `rec`, dong ho la MOT bo dem o day, nen Record
// huy hay dung lai deu khong mat gi. Khong doi hop dong voi Rust.
import { app } from "./app.svelte.ts";
import * as api from "./api.ts";
import type { LineDto, SessionStateName, StatusCode } from "./api.ts";
import { afterFinal, fromPartial, type LiveText } from "./live.ts";

export const rec = $state({
  state: "idle" as SessionStateName,
  lines: [] as LineDto[],
  /** Chu tam (token chua chot): moi ban THAY ban truoc, dong chot den thi bo phan da chot. */
  live: null as LiveText | null,
  level: 0,
  status: null as StatusCode | null,
  notices: [] as string[],
  lastStop: null as { lines: number; drained: boolean } | null,
  sessionId: null as string | null,
});

let timer: ReturnType<typeof setInterval> | undefined;

/** Dat trang thai phien; dong ho `app.seconds` chi chay khi dang ghi (khong chay luc tam dung). Goi lai nhieu lan an toan. */
export function setRecState(s: SessionStateName) {
  rec.state = s;
  app.recording = s !== "idle";
  void api.shellSetRecording(s === "recording").catch(() => {});
  clearInterval(timer);
  timer = s === "recording" ? setInterval(() => app.seconds++, 1000) : undefined;
}

/** Ghi nho phien dang/vua ghi (man Hoi AI va popup Hoi AI dung `app.lastSession`). */
export function setRecSession(id: string | null) {
  rec.sessionId = id;
  if (id) app.lastSession = id;
}

/** Xoa man hinh de bat dau phien moi (dong chu, thong bao, dong "da dung"). */
export function resetRecScreen() {
  rec.lines = [];
  rec.lastStop = null;
}

export function onRecEvent(e: api.UiEvent) {
  if (e.kind === "partial") rec.live = fromPartial(e.partial);
  else if (e.kind === "state") {
    if (e.state === "idle") rec.live = null;
    if (e.state === "recording" && rec.state === "idle") { app.seconds = 0; rec.level = 0; }
    setRecState(e.state);
    void api.sessionState().then(st => setRecSession(st[1])).catch(() => {});
  } else if (e.kind === "line") {
    const i = rec.lines.findIndex(l => l.captionLineId === e.line.captionLineId);
    if (i >= 0) rec.lines[i] = e.line; else rec.lines.push(e.line);
    rec.live = afterFinal(rec.live, e.line.sourceText, e.line.translatedText);
  } else if (e.kind === "level") rec.level = e.level;
  else if (e.kind === "status") rec.status = e.code;
  else if (e.kind === "notice") { if (!rec.notices.includes(e.code)) rec.notices.push(e.code); }
  else if (e.kind === "stopped") rec.lastStop = { lines: e.lines, drained: e.drained };
}
