// Trang thai giao dien dung chung.
import { DEFAULT_DST, DEFAULT_SRC } from "./langs.ts";
import * as api from "./api.ts";
import { pickAskTarget } from "./ask-target.ts";

/** Khoa localStorage: nguoi dung tat nut Hoi AI noi (ADR-19 cau hoi mo 3). Muc thanh ben va nut o man Ghi van mo popup. */
export const ASK_FAB_HIDDEN_KEY = "rlt.ask.fab.hidden";
const readFabHidden = () => { try { return globalThis.localStorage?.getItem(ASK_FAB_HIDDEN_KEY) === "1"; } catch { return false; } };

export type Screen = "rec" | "ses" | "ask" | "set";
export type SettingsTabId = "general" | "translate" | "shortcuts" | "glossary" | "subtitle" | "usage" | "drive" | "javis" | "account" | "about" | "permissions" | "updates";
export type Level = "idle" | "quiet" | "talk" | "clip" | "none";

export const app = $state({
  screen: "rec" as Screen,
  recording: false,
  seconds: 0,
  src: DEFAULT_SRC,
  dst: DEFAULT_DST,
  sysOn: true,
  micOn: true,
  view: "both" as "both" | "dst" | "src",
  theme: "system" as "system" | "light" | "dark",
  /** Phien ghi gan nhat (dang ghi hoac vua ghi xong); man Hoi AI dung no khi khong chon phien khac. */
  lastSession: null as string | null,
  settingsTab: "general" as SettingsTabId,
  /** Phien dang xem o man Phien (chi tiet); null neu khong o do. */
  viewingSession: null as string | null,
  askFabHidden: readFabHidden(),
  /** Tang khi phim tat `record_toggle` yeu cau BAT DAU ghi; man Ghi tieu thu dung mot lan (ADR-22 QD-4). */
  recStartReq: 0,
  /** So yeu cau da xu ly (Record chi chay mot lan cho moi yeu cau, ke ca khi man Ghi vua duoc gan lai). */
  recStartHandled: 0,
});

/** Phien ma cua so Hoi AI noi se hoi (ADR-22 QD-2): phien dang xem > dang ghi > vua ghi > moi nhat. Rust giu ket qua de phim tat mo dung phien. */
export async function syncAskTarget() {
  let target = pickAskTarget({ viewing: app.viewingSession, recording: app.recording ? app.lastSession : null, last: app.lastSession });
  if (!target) { try { target = pickAskTarget({ newest: (await api.sessionsList())[0]?.sessionId }); } catch { /* khong doc duoc danh sach: cua so bao chua co ban ghi */ } }
  try { await api.askTargetSet(target); } catch { /* vo chua san sang */ }
}

export function setAskFabHidden(hidden: boolean) {
  app.askFabHidden = hidden;
  try { globalThis.localStorage?.setItem(ASK_FAB_HIDDEN_KEY, hidden ? "1" : "0"); } catch { /* bo qua */ }
}

/** Nhay toi Cai dat, muc "Dich va AI" (noi nhap khoa va chon mo hinh). */
export function openAiSettings() {
  app.settingsTab = "translate";
  app.screen = "set";
}

export function applyTheme(t: "system" | "light" | "dark") {
  app.theme = t;
  const el = document.documentElement;
  if (t === "system") el.removeAttribute("data-theme"); else el.setAttribute("data-theme", t);
}

export function fmtClock(total: number): string {
  const h = Math.floor(total / 3600), m = Math.floor((total % 3600) / 60), s = total % 60;
  return [h, m, s].map(n => String(n).padStart(2, "0")).join(":");
}
