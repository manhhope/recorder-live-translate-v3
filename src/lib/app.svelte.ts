// Trang thai giao dien dung chung.
import { DEFAULT_DST, DEFAULT_SRC } from "./langs.ts";
import * as api from "./api.ts";
import { pickAskTarget } from "./ask-target.ts";

/** Khoa localStorage: nguoi dung tat nut Hoi AI noi (ADR-19 cau hoi mo 3). Muc thanh ben va nut o man Ghi van mo popup. */
export const ASK_FAB_HIDDEN_KEY = "rlt.ask.fab.hidden";
const readFabHidden = () => { try { return globalThis.localStorage?.getItem(ASK_FAB_HIDDEN_KEY) === "1"; } catch { return false; } };

export type Screen = "rec" | "ses" | "ask" | "set";
export type SettingsTabId = "general" | "translate" | "shortcuts" | "glossary" | "subtitle" | "usage" | "drive" | "about";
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
  /** Phien man Hoi AI dang hoi; null = tu chon phien moi nhat. */
  askSession: null as string | null,
  settingsTab: "general" as SettingsTabId,
  /** Popup Hoi AI noi (ADR-19): dang mo / da tung mo (giu nguyen noi dung, an di khi dong) / thu nho thanh vien thuoc. */
  askOpen: false,
  askMounted: false,
  askMin: false,
  /** Phien popup dang hoi; null = chua co phien nao. */
  askTarget: null as string | null,
  /** Tang moi lan mo de popup dua con tro vao o nhap. */
  askFocus: 0,
  /** Phien dang xem o man Phien (chi tiet); null neu khong o do. */
  viewingSession: null as string | null,
  askFabHidden: readFabHidden(),
});

/** Mo popup Hoi AI o goc cua so chinh (nut Record, thanh ben, phim tat/deeplink ask_ai). KHONG doi man hinh, nen Record van song. */
export async function openAskPopup(sessionId: string | null = null) {
  let target = pickAskTarget({ explicit: sessionId, viewing: app.viewingSession, recording: app.recording ? app.lastSession : null, last: app.lastSession });
  if (!target) { try { target = pickAskTarget({ newest: (await api.sessionsList())[0]?.sessionId }); } catch { /* khong doc duoc danh sach: popup bao chua co ban ghi */ } }
  app.askTarget = target;
  app.askMounted = true;
  app.askMin = false;
  app.askOpen = true;
  app.askFocus++;
}

export function closeAskPopup() { app.askOpen = false; app.askMin = false; }

/** Muc thanh ben: dang mo thi dong, con lai thi mo. */
export function toggleAskPopup() {
  if (app.askOpen && !app.askMin) closeAskPopup(); else void openAskPopup();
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
