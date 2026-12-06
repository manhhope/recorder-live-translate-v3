// N-5 G1: trang thai nhac cuoc hop o giao dien. Nguon su that o Rust (`meeting_get`); day chi giu ban chup moi nhat.
// Khong bao gio tu bat dau ghi: "Bat dau ghi" chi chay khi nguoi dung bam nut o the.
import * as api from "./api.ts";
import { EMPTY_VIEW, needsLegal } from "./meeting.ts";
import { app } from "./app.svelte.ts";

export const meeting = $state({ view: { ...EMPTY_VIEW } as api.MeetingView, legalOpen: false, busy: false, err: "" });

const take = (v: api.MeetingView) => { meeting.view = v; };

export async function refreshMeeting(): Promise<void> {
  try { take(await api.meetingGet()); } catch { /* vo chua san sang: giu ban chup cu */ }
}
export const onMeetingChanged = (v: api.MeetingView) => take(v);

/** Bat: Rust tu choi `legal_required` neu chua xac nhan, khi do mo hop thoai chan (AC-N5-09.1). */
export async function enableMeeting(legalAck = false): Promise<void> {
  meeting.busy = true; meeting.err = "";
  try { take(await api.meetingSetEnabled(true, legalAck)); meeting.legalOpen = false; }
  catch (e) { if (needsLegal(e)) meeting.legalOpen = true; else meeting.err = api.errCode(e); }
  finally { meeting.busy = false; }
}
export async function disableMeeting(): Promise<void> {
  meeting.busy = true; meeting.err = "";
  try { take(await api.meetingSetEnabled(false, false)); } catch (e) { meeting.err = api.errCode(e); }
  finally { meeting.busy = false; }
}
export const openLegal = () => { meeting.legalOpen = true; };
export const cancelLegal = () => { meeting.legalOpen = false; };
export const confirmLegal = () => enableMeeting(true);

export async function dismissInvite(): Promise<void> {
  try { take(await api.meetingDismissInvite()); } catch { /* bo qua */ }
}
/** Sau khi ket thuc mot lan ghi co noi dung: Rust danh dau de moi mot lan (AC-N5-01.2). */
export async function noteRecordingSuccess(): Promise<void> {
  try { take(await api.meetingNoteRecordingSuccess()); } catch { /* bo qua */ }
}

async function respond(kind: api.MeetingRespondKind, id: api.MeetingAppId | null): Promise<void> {
  try { take(await api.meetingRespond(kind, id)); } catch { await refreshMeeting(); }
}
/** Chi chay khi nguoi dung bam nut: dung luong ghi san co cua man Ghi. */
export async function cardStart(): Promise<void> {
  await respond("opened", meeting.view.pendingApp);
  app.screen = "rec";
  app.recStartReq++;
}
export const cardSnooze = () => respond("snooze", meeting.view.pendingApp);
export const cardDismiss = () => respond("dismiss", meeting.view.pendingApp);
export const cardMute = () => respond("mute", meeting.view.pendingApp);

export async function setAppMuted(id: api.MeetingAppId, muted: boolean): Promise<void> {
  try { take(await api.meetingSetAppMuted(id, muted)); } catch { await refreshMeeting(); }
}
export async function clearMeetingData(): Promise<void> {
  try { take(await api.meetingClearData()); } catch { /* bo qua */ }
}
export async function resetSilent(): Promise<void> {
  try { take(await api.meetingResetSilent()); } catch { /* bo qua */ }
}
export async function requestNotifyPermission(): Promise<void> {
  meeting.busy = true;
  try { take(await api.meetingRequestPermission()); } catch { await refreshMeeting(); }
  finally { meeting.busy = false; }
}
