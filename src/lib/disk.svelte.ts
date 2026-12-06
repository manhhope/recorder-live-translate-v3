// Canh dia (hoan-thien-1 muc 5): doc disk_status dinh ky, nghe su kien disk://paused tu backend (phien tu tam dung vi het cho).
import { listen } from "@tauri-apps/api/event";
import * as api from "./api.ts";
import { canContinue } from "./disk.ts";

export const disk = $state({
  status: null as api.DiskStatus | null,
  paused: false, // backend da tu tam dung (chua duoc go)
  audioMs: null as number | null,
  resumeErr: false,
  busy: false,
});

export async function pollDisk(): Promise<void> {
  try { disk.status = await api.diskStatus(); } catch { /* giu so cu */ }
}

/** Goi mot lan luc khoi dong app (App.svelte): giu nghe ca khi man Ghi dang bi go. */
export function startDiskWatch(): () => void {
  const un = listen<api.DiskPausedEvent>("disk://paused", e => {
    disk.paused = true; disk.resumeErr = false; disk.audioMs = e.payload?.audioMs ?? null;
    void pollDisk();
  });
  return () => { void un.then(f => f()).catch(() => {}); };
}

export function clearDiskPause(): void { disk.paused = false; disk.resumeErr = false; }

/** Nut "Tiep tuc": doc lai cho trong; du thi goi session_resume. Backend cung tu choi bang `disk_low` neu van thieu. */
export async function continueAfterDisk(): Promise<void> {
  disk.busy = true; disk.resumeErr = false;
  await pollDisk();
  if (!canContinue(disk.status)) { disk.resumeErr = true; disk.busy = false; return; }
  try { await api.sessionResume(); clearDiskPause(); }
  catch (e) { disk.resumeErr = true; void e; }
  disk.busy = false;
}
