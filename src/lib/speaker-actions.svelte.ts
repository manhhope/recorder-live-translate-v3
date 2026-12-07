// Sua nhan nguoi noi (N-3): trang thai "Hoan tac" dung chung cho man Ghi va man Phien, va bo thao tac cho chip.
// Moi thao tac chi dung IPC cuc bo (khong mang, khong ton tien; AC-N3-04.6).
import * as api from "./api.ts";
import { UNDO_WINDOW_MS, type LineCtx, type SpeakerActions } from "./speakers.ts";

/** Thanh hoan tac: hien it nhat 8 giay sau khi sua (AC-N3-04.3). Mot lan sua tai mot thoi diem. */
export const spkUndo = $state({ open: false, sessionId: "", name: "", prev: [] as api.LinePrevSpeaker[] });
let timer: ReturnType<typeof setTimeout> | undefined;
/** Tang moi khi nhan thay doi (de man hinh khac, vd bien ban, biet nhan da doi). */
export const spkRev = $state({ n: 0 });

export function closeUndo() {
  clearTimeout(timer); timer = undefined;
  spkUndo.open = false; spkUndo.prev = [];
}
function showUndo(sessionId: string, name: string, prev: api.LinePrevSpeaker[]) {
  clearTimeout(timer);
  spkUndo.open = true; spkUndo.sessionId = sessionId; spkUndo.name = name; spkUndo.prev = prev;
  // Cua so dong hoi dai hon muc toi thieu 8 giay de nguoi dung kip doc.
  timer = setTimeout(closeUndo, UNDO_WINDOW_MS + 4000);
}

/** Hoan tac lan sua gan nhat. `refresh` nap lai du lieu hien thi. */
export async function undoLast(refresh: () => Promise<void>) {
  if (!spkUndo.open) return;
  const { sessionId, prev } = spkUndo;
  closeUndo();
  await api.speakerFixUndo(sessionId, prev);
  spkRev.n++;
  await refresh();
}

/**
 * `sessionId`: phien cua cac dong dang hien; `refresh`: nap lai dong va nguoi noi tu backend sau moi thay doi.
 */
export function makeSpeakerActions(sessionId: () => string | null, refresh: () => Promise<void>): SpeakerActions {
  const sid = () => { const s = sessionId(); if (!s) throw "not_found"; return s; };
  async function ids(line: LineCtx, following: boolean): Promise<number[]> {
    const s = sid();
    if (!following || line.captionLineIds.length === 0) return line.captionLineIds;
    // "Cac dong sau" tinh tu cau CUOI cua dong hien thi: cau dau co the nam trong cung dong gop.
    const last = line.captionLineIds[line.captionLineIds.length - 1];
    const more = await api.speakerFollowingLines(s, last);
    return [...new Set([...line.captionLineIds, ...more])];
  }
  async function fix(line: LineCtx, key: string | null, following: boolean, doneName: string) {
    const s = sid();
    const prev = await api.speakerFixLines(s, await ids(line, following), key);
    spkRev.n++;
    if (key === null) closeUndo(); else showUndo(s, doneName, prev);
    await refresh();
  }
  return {
    fixLines: (line, key, following, doneName) => fix(line, key, following, doneName),
    async fixToNew(line, following, doneName) {
      const s = sid();
      const key = await api.speakerCreate(s);
      await refresh(); // nguoi moi phai co trong danh sach truoc khi hien ten
      const info = (await api.speakersList(s)).find(x => x.speakerKey === key);
      await fix(line, key, following, doneName(info?.ordinal ?? 0));
    },
    async merge(from, into) { await api.speakerMerge(sid(), from, into); spkRev.n++; await refresh(); },
    async unmerge(key) { await api.speakerUnmerge(sid(), key); spkRev.n++; await refresh(); },
  };
}
