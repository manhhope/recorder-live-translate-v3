// Chong quen tat phien: trang thai giao dien. Nguon su that o Rust (`guard_get`); day chi giu ban chup moi nhat,
// cap nhat tu su kien `guard://changed`. Khong bao gio tu dung hay tu ghi: moi quyet dinh nam o backend.
import * as api from "./api.ts";
import { EMPTY_VIEW, canStartRecording } from "./guard.ts";

// `hasKey`: da co khoa Soniox rieng (man Ghi nap luc mo va cap nhat khi luu/mat khoa). `canStart` gop dieu kien khoa: co khoa hoac che do tai khoan.
export const guard = $state({
  view: { ...EMPTY_VIEW } as api.GuardView, busy: false, err: "", hasKey: true,
  get canStart(): boolean { return canStartRecording(this.hasKey, this.view); },
});

const take = (v: api.GuardView) => { guard.view = v; };

export async function refreshGuard(): Promise<void> {
  try { take(await api.guardGet()); } catch { /* vo chua san sang: giu ban chup cu */ }
}
export const onGuardChanged = (v: api.GuardView) => take(v);

/** Doi so phut tu dung. Tat (null) can `confirmOff` (nguoi dung da bam xac nhan); Rust tu choi neu thieu. Tra ve true neu da ap dung. */
export async function setAfter(minutes: number | null, confirmOff = false): Promise<boolean> {
  guard.busy = true; guard.err = "";
  try { take(await api.guardSetAfter(minutes, confirmOff)); return true; }
  catch (e) { guard.err = api.errCode(e); await refreshGuard(); return false; }
  finally { guard.busy = false; }
}

/** Tra loi hop thoai: keep = true la "Tiep tuc ghi", false la "Dung ngay". */
export async function answerGuard(keep: boolean): Promise<void> {
  try { take(await api.guardAnswer(keep)); } catch { await refreshGuard(); }
}
export async function dismissEnd(): Promise<void> {
  try { take(await api.guardDismissEnd()); } catch { await refreshGuard(); }
}
