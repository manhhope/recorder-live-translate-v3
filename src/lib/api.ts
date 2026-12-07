// Cau noi giua giao dien va cac lenh Tauri cua phien ghi va bien ban (M3). KHONG co ham nao tra khoa Soniox:
// `saveApiKey` chi gui khoa di; giao dien chi biet `hasApiKey` (co / chua co).
import { Channel, invoke } from "@tauri-apps/api/core";

export type RecordMode = "system" | "mic" | "mixed";
export type SessionStateName = "idle" | "recording" | "paused" | "stopping";
export type StatusCode = "permission" | "audio_device" | "auth" | "rejected" | "quota" | "network" | "timeout" | "storage" | "internal";

/** `speakerKey`: khoa nguoi noi (ADR-20) khi phien bat "nhan nguoi noi", nguoc lai `null`/vang. Ten doc qua `speakersList`. */
export interface LineDto { captionLineId: number; seq: number; offsetMs: number; sourceLang: string; sourceText: string; translatedText: string | null; speakerKey?: string | null;
  /** Chu cua CHINH cau vua chot: dong hien thi co the gom nhieu cau (cai dat gop dong), nen cat chu tam theo phan nay. */
  fragmentSource?: string; fragmentTranslation?: string;
  /** N-3: id cac cau (caption_lines) tao nen dong hien thi nay; dung de sua nhan tung dong. Vang = chi chinh dong nay. */
  fragmentIds?: number[];
  /** N-3: bit 1 = cau ngan, 2 = ke thua nguoi truoc, 4 = thieu so. 0/vang = chac chan. */
  speakerGuess?: number;
  /** N-3: nguoi dung da sua nhan tay (backend chi gui khi nap lai giua phien; man Ghi cap nhat tai cho). */
  speakerEdited?: boolean }
export type { PartialDto } from "./live.ts";
import type { PartialDto } from "./live.ts";
import type { Locale } from "../i18n/format.ts";
import type { AccountStatus, LoginOut as AccountLoginOut } from "./account-ui.ts";
export type UiEvent =
  | { kind: "state"; state: SessionStateName }
  | { kind: "line"; line: LineDto }
  | { kind: "partial"; partial: PartialDto | null }
  | { kind: "level"; level: number }
  /** Nguoi noi moi cua phien (ADR-20), den TRUOC dong dau tien cua nguoi do. */
  | { kind: "speaker"; speakerKey: string; ordinal: number; streamTag: string }
  /** `detail`: ly do ky thuat, chi khi `code` = `rejected` (Soniox gui kem) hoac `network` (giai doan/loai/nguyen nhan). */
  | { kind: "status"; code: StatusCode | null; detail?: string }
  | { kind: "stopped"; sessionId: string; lines: number; durationMs: number; drained: boolean }
  /** Thong bao ma phien van chay: che do tron ha xuong chi he thong (khong co micro), hoac het quota (ghi cuc bo, khong dich). */
  | { kind: "notice"; code: "mixed_no_mic" | "translation_quota" | "context_reduced" }
  /** N-7: so thuat ngu da gui Soniox luc mo phien va so khong gui duoc vi gioi han. Chi so, khong co chu. */
  | { kind: "vocabulary"; sent: number; skipped: number };

export interface StartParams { targetLang: string; listenLangs: string[]; mode: RecordMode; title?: string | null; /** N-7: du an thuat ngu; null/bo trong = chi thuat ngu Chung. */ projectId?: number | null }
/** `speakerLabels`: cong tac "Speaker labels (experimental)", mac dinh tat; bi khoa khi dang ghi (Rust tra `recording_locked`). */
export interface RecordPrefs { targetLang: string; listenLangs: string[]; mode: RecordMode; uiLanguage: string; speakerLabels: boolean }
/** `mic`: notDetermined | denied | restricted | authorized. */
export interface PermissionsOut { mic: string; screen: string; platform?: string }
export type DriveConnState = "not_configured" | "disconnected" | "connected";
export interface DriveConnOut { state: DriveConnState; email: string | null; builtin: boolean }
export interface DriveSyncAllOut { total: number; synced: number; failed: number; waiting: number; oauthConnected: boolean }
export interface DriveDisconnectOut { revoked: boolean }

export interface SessionRow {
  sessionId: string; title: string; startedAt: string; durationMs: number | null; status: string;
  audioSourceMode: string; targetLang: string; lines: number; attachedImages: number; syncStatus: string;
  /** Phien nay da bat nhan nguoi noi luc mo (ban chup cai dat). */
  speakerLabels?: boolean;
}
export interface LineRow {
  captionLineId: number; seq: number; lineType: string; source: string; offsetMs: number;
  sourceLang: string | null; sourceText: string | null; translatedText: string | null; highlighted: boolean; note: string | null;
  speakerKey?: string | null;
  /** N-3: khoa goc Soniox (khong doi khi sua tay), da sua tay, cac bit doan (xem `LineDto.speakerGuess`). */
  rawSpeakerKey?: string | null; speakerEdited?: boolean; speakerGuess?: number;
}
/** `displayName` = ten do chu dat (du lieu ca nhan, chi nam trong phien); `null` = hien `Speaker N`. */
export interface SpeakerRow { speakerKey: string; streamTag: string; ordinal: number; displayName: string | null;
  /** N-3: nhan nay dang duoc gop vao nhan khac; `null`/vang = dung rieng. */
  mergedIntoKey?: string | null }
export interface SessionDetail { session: SessionRow; lines: LineRow[]; syncLastAt: string | null; speakers?: SpeakerRow[] }
export interface HitRow { captionLineId: number; sessionId: string; offsetMs: number; snippet: string }
export interface NoteRow { sessionId: string; captionLineId: number | null; note: string | null }
export interface TermRow { id: number; termSource: string; termTarget: string | null; keepOriginal: boolean; sourceLang: string; targetLang: string }
export interface SearchOut { lines: HitRow[]; notes: NoteRow[]; terms: TermRow[] }
export interface DayRow { localDate: string; audioMs: number; estCostUsdMicros: number; calls: number }
export interface WeekOut { days: DayRow[]; totalAudioMs: number; totalEstCostUsdMicros: number; estimated: boolean; sessionsCount: number; failedStartCount: number }
export interface DriveOut { status: string; attempts: number; oauthConnected: boolean }
export interface ImportOut { totalRows: number; tables: [string, number][] }

export function newChannel(onEvent: (e: UiEvent) => void): Channel<UiEvent> {
  const ch = new Channel<UiEvent>();
  ch.onmessage = onEvent;
  return ch;
}

export const sessionStart = (params: StartParams, onEvent: Channel<UiEvent>) => invoke<string>("session_start", { params, onEvent });
export const sessionPause = () => invoke<void>("session_pause");
export const sessionResume = () => invoke<void>("session_resume");
/** Cong tac Micro / Am thanh he thong giua phien. Loi (thieu quyen macOS...) la ma `err.*`; khong doi gi khi loi. */
export const sessionSetSource = (kind: "mic" | "system", on: boolean) =>
  invoke<void>("session_set_source", { kind, on });
export const sessionStop = () => invoke<void>("session_stop");
export const sessionNew = () => invoke<boolean>("session_new");
export const sessionState = () => invoke<[string, string | null]>("session_state");
/** Cac dong da chot cua phien dang chay (rong khi idle): man Ghi nap lai sau khi chuyen man giua phien. */
export const sessionLines = () => invoke<LineDto[]>("session_lines");
export const consentGet = () => invoke<boolean>("consent_get");
export const consentAccept = () => invoke<void>("consent_accept");
export const saveApiKey = (value: string) => invoke<void>("soniox_save_api_key", { value });
export const hasApiKey = () => invoke<boolean>("soniox_has_api_key");
export const clearApiKey = () => invoke<void>("soniox_clear_api_key");
/** Mo thu muc nhat ky chan doan (Explorer/Finder); tra duong dan. */
export const diagOpenLogs = () => invoke<string>("diag_open_logs");
export const testConnection = () => invoke<void>("soniox_test_connection");
export interface RealtimeDiag { ok: boolean; code: string; detail?: string; elapsedMs: number }
/** "Test realtime connection": thu rieng WebSocket Soniox, khong ghi am. `detail` la ly do ky thuat, khong chua khoa. */
export const diagRealtime = () => invoke<RealtimeDiag>("soniox_diag_realtime");
export const permissionsStatus = () => invoke<PermissionsOut>("permissions_status");
/** `granted` | `denied` | `needsrestart` | `unknown`. Do that SCShareableContent: chi goi khi nguoi dung bam Check again. */
export const screenPermissionCheck = (settingsOpened: boolean) => invoke<string>("screen_permission_check", { settingsOpened });
export const restartApp = () => invoke<void>("restart_app");

// ---- Cap nhat tu dong (US-33). Ma loi: update_network | update_signature | update_manifest | update_notconfigured | update_install | update_busy | update_recording | update_none | update_nodownload.
export interface UpdateInfo { version: string; currentVersion: string; notes: string | null; pubDate: string | null }
export type UpdateEvent = { kind: "progress"; downloaded: number; total: number | null } | { kind: "finished" };
export const updateCheck = () => invoke<UpdateInfo | null>("update_check");
export const updateDownload = (onProgress: (e: UpdateEvent) => void) => {
  const ch = new Channel<UpdateEvent>();
  ch.onmessage = onProgress;
  return invoke<void>("update_download", { onEvent: ch });
};
export const updateInstall = () => invoke<void>("update_install");
export const updateAutoGet = () => invoke<boolean>("update_auto_get");
export const updateAutoSet = (on: boolean) => invoke<void>("update_auto_set", { on });
export const prefsGet = () => invoke<RecordPrefs>("record_prefs_get");
export const prefsSet = (prefs: RecordPrefs) => invoke<void>("record_prefs_set", { prefs });
/** Gop dong hien thi (cua so ghi va phu de). Doi duoc ca luc dang ghi: ap dung tu cau chot ke tiep. */
export interface SegmentPrefs { mergeEnabled: boolean; pauseSeconds: number; maxWords: number; maxDurationSeconds: number }
export const segmentPrefsGet = () => invoke<SegmentPrefs>("segment_prefs_get");
export const segmentPrefsSet = (prefs: SegmentPrefs) => invoke<void>("segment_prefs_set", { prefs });

/** Nguoi noi cua mot phien theo thu tu xuat hien. */
export const speakersList = (sessionId: string) => invoke<SpeakerRow[]>("speakers_list", { sessionId });
/** Doi ten nguoi noi; ten rong = ve ten mac dinh. Loi: `speaker_name_invalid`, `speaker_name_duplicate`, `not_found`. */
export const speakerRename = (sessionId: string, speakerKey: string, displayName: string) =>
  invoke<void>("speaker_rename", { sessionId, speakerKey, displayName });

/** N-3: sua / gop nhan nguoi noi. Loi: `speaker_merge_cycle`, `speaker_merge_self`, `speaker_unknown`, `speaker_key_unknown`, `speaker_name_*`. */
export interface LinePrevSpeaker { captionLineId: number; speakerKeyManual: string | null }
export interface MergeSuggestion { fromKey: string; intoKey: string }
export interface SpeakerCounters { labeledLines: number; editedLines: number; speakers: number; merged: number }
/** Id cac dong tu `captionLineId` den het phien co cung nhan hieu luc voi no (de sua "ca cac dong sau"). */
export const speakerFollowingLines = (sessionId: string, captionLineId: number) => invoke<number[]>("speaker_following_lines", { sessionId, captionLineId });
/** Gan `speakerKey` cho cac dong (null = bo sua tay, ve nhan goc). Tra ve gia tri cu de hoan tac. */
export const speakerFixLines = (sessionId: string, captionLineIds: number[], speakerKey: string | null) =>
  invoke<LinePrevSpeaker[]>("speaker_fix_lines", { sessionId, captionLineIds, speakerKey });
export const speakerFixUndo = (sessionId: string, prev: LinePrevSpeaker[]) => invoke<void>("speaker_fix_undo", { sessionId, prev });
/** Tao nguoi noi moi (chua co ten) va tra khoa. */
export const speakerCreate = (sessionId: string) => invoke<string>("speaker_create", { sessionId });
export const speakerMerge = (sessionId: string, fromKey: string, intoKey: string) => invoke<void>("speaker_merge", { sessionId, fromKey, intoKey });
export const speakerUnmerge = (sessionId: string, speakerKey: string) => invoke<void>("speaker_unmerge", { sessionId, speakerKey });
export const speakerMergeDecline = (sessionId: string, keyA: string, keyB: string) => invoke<void>("speaker_merge_decline", { sessionId, keyA, keyB });
export const speakerMergeSuggestions = (sessionId: string) => invoke<MergeSuggestion[]>("speaker_merge_suggestions", { sessionId });
export const speakerCountersGet = (sessionId: string) => invoke<SpeakerCounters>("speaker_counters_get", { sessionId });
/** Thong bao nang cap cho nguoi dung cu: chi `true` khi hang so mac dinh bat, cong tac dang tat va chua xem. */
export const speakerNoticeGet = () => invoke<boolean>("speaker_notice_get");
export const speakerNoticeSeen = () => invoke<void>("speaker_notice_seen");

export const sessionsList = (limit = 100, offset = 0) => invoke<SessionRow[]>("sessions_list", { limit, offset });
export const sessionGet = (sessionId: string) => invoke<SessionDetail>("session_get", { sessionId });
export const sessionRename = (sessionId: string, title: string) => invoke<void>("session_rename", { sessionId, title });
export const sessionDelete = (sessionId: string) => invoke<boolean>("session_delete", { sessionId });
export const recordsSearch = (query: string, sessionId?: string) => invoke<SearchOut>("records_search", { query, sessionId: sessionId ?? null });
export type ExportFormat = "md" | "txt" | "srt" | "docx";
export type ExportContent = "both" | "translation" | "source";
export interface ExportOut { path: string; missingImages: number; warning: string | null }
/** Mo hop thoai luu cua macOS (ten goi y theo phien, thu muc khoi dau = `dir` da nho hoac Documents) roi ghi file. `null` = nguoi dung huy (khong ghi, khong loi). `warning` = `export_image_missing`. */
export const sessionExport = (sessionId: string, format: ExportFormat, content: ExportContent, uiLang: string, dir: string | null, withSpeakers = true, speakerNote = true) =>
  invoke<ExportOut | null>("session_export", { sessionId, format, content, uiLang, dir, withSpeakers, speakerNote });
export const highlightToggle = (sessionId: string, captionLineId: number, note: string | null = null) =>
  invoke<boolean>("highlight_toggle", { sessionId, captionLineId, note });
export const glossaryList = () => invoke<TermRow[]>("glossary_list");
export const usageWeek = (date: string, provider: string | null = "soniox") => invoke<WeekOut>("usage_week", { date, provider });
export const usageExportCsv = () => invoke<string>("usage_export_csv");
export interface UsageDayOut { date: string; audioMs: number; costUsdMicros: number; apiCostUsdMicros: number; playgroundCostUsdMicros: number; requests: number; startAt?: string; endAt?: string }
export interface UsageModelOut { model: string; costUsdMicros: number; audioMs: number; requests: number }
/** `source`: soniox (API that, ngay theo gio may) | local (uoc tinh cuc bo, ngay gio may). `reason`: ly do roi ve cuc bo. */
export interface UsageSourceOut {
  source: "soniox" | "local"; basis: "local"; tzOffsetSecs?: number; reason: string | null; weekStart: string; weekEnd: string;
  days: UsageDayOut[]; totalCostUsdMicros: number; totalAudioMs: number; apiCostUsdMicros: number; playgroundCostUsdMicros: number;
  totalRequests: number; models: UsageModelOut[]; estimated: boolean; cached: boolean; fetchedAt: number; sessionsCount: number; failedStartCount: number;
}
export const usageWeekSource = (weeksAgo: number) => invoke<UsageSourceOut>("usage_week_source", { weeksAgo });
export const usageExportWeekCsv = (weeksAgo: number) => invoke<string>("usage_export_week_csv", { weeksAgo });
/** Ban dau cho tab: so Soniox da luu (cached=true, fetchedAt = luc lay that) hoac uoc tinh cuc bo (reason `no_cache`). Khong dung mang. */
export const usageWeekCached = (weeksAgo: number) => invoke<UsageSourceOut>("usage_week_cached", { weeksAgo });
export const usageClear = () => invoke<number>("usage_clear");
export const driveStatus = (sessionId: string) => invoke<[string, string | null]>("drive_status", { sessionId });
/** `shareSpeakerNames` (mac dinh tat) = co gui ten nguoi noi len Drive; thieu = tat (S-1). */
export const driveSync = (sessionId: string, shareSpeakerNames = false) => invoke<DriveOut>("drive_sync", { sessionId, shareSpeakerNames });
export type SettingsPane = "accessibility" | "microphone" | "screen_recording" | "notifications";
export const openSystemSettings = (pane: SettingsPane) => invoke<void>("open_system_settings", { pane });
export const micPermissionRequest = () => invoke<string>("mic_permission_request");
export const driveConnectionStatus = () => invoke<DriveConnOut>("drive_connection_status");
export const driveSaveClientConfig = (clientId: string, clientSecret: string | null = null) =>
  invoke<DriveConnOut>("drive_save_client_config", { clientId, clientSecret });
export const driveConnect = () => invoke<DriveConnOut>("drive_connect");
export const driveDisconnect = () => invoke<DriveDisconnectOut>("drive_disconnect");
export const importDotnetPick = () => invoke<ImportOut | null>("import_dotnet_pick");
export const driveConnectCancel = () => invoke<void>("drive_connect_cancel");
export const driveSyncNow = (shareSpeakerNames = false) => invoke<DriveSyncAllOut>("drive_sync_now", { shareSpeakerNames });

// ---- Tai khoan (dang nhap Google, khung dich vu; hop dong DTO o src/lib/account-ui.ts) ----
export const accountStatus = () => invoke<AccountStatus>("account_status");
export const accountRefresh = () => invoke<AccountStatus>("account_refresh");
export const accountSignIn = () => invoke<AccountLoginOut>("account_sign_in");
export const accountSignInCancel = () => invoke<void>("account_sign_in_cancel");
export const accountSignInReopen = () => invoke<boolean>("account_sign_in_reopen");
export const accountResumeLogin = (acceptTerms: boolean, replaceDeviceId: string | null = null) =>
  invoke<AccountLoginOut>("account_resume_login", { acceptTerms, replaceDeviceId });
export const accountSignOut = (allDevices = false) => invoke<AccountStatus>("account_sign_out", { allDevices });
export const accountDelete = () => invoke<AccountStatus>("account_delete");

// ---- Dong bo truc tiep len Javis (ADR-23). Giao dien KHONG bao gio nhan lai token, chi `hasToken`. ----
export type JavisState = "off" | "idle" | "pushing" | "backfill" | "ok" | "waiting_network" | "error";
export interface JavisStatus {
  state: JavisState; pending: number; failed: number; waitingNetwork: number; delivered: number;
  lastDeliveredAt: string | null; lastErrorCode: string | null; backfillDone: number; backfillTotal: number;
}
export interface JavisBlock {
  blockStart: string; part: string; state: string; lines: number; final: boolean; attempts: number;
  lastErrorCode: string | null; lastHttpStatus: number | null; deliveredAt: string | null;
}
export interface JavisConfig {
  enabled: boolean; baseUrl: string | null; hookId: string | null; brainLabel: string | null; intervalSec: number; blockMinutes: number;
  sendTitle: boolean; consentValid: boolean; consentVersion: string; hasToken: boolean; status: JavisStatus; blocks: JavisBlock[];
}
export interface JavisConfigIn {
  baseUrl?: string; hookId?: string; intervalSec?: number; blockMinutes?: number; sendTitle?: boolean; enabled?: boolean;
  /** Chi gui di, khong bao gio nhan ve. Chuoi rong = giu token cu. */
  token?: string; clearToken?: boolean; acceptConsent?: boolean; sendSpeakerNames?: boolean;
}
export interface JavisActionOut { ok: boolean; code: string; config: JavisConfig | null }
export const javisGetConfig = () => invoke<JavisConfig>("javis_get_config");
export const javisSaveConfig = (input: JavisConfigIn) => invoke<JavisConfig>("javis_save_config", { input });
export const javisAction = (op: "test_connection" | "retry_now" | "disconnect") => invoke<JavisActionOut>("javis_action", { op });

/** Ma loi tra ve la chuoi ngan (vd `key_missing`); dua ve mot khoa i18n `err.*`, khong ro thi `err.generic`. */
export function errCode(e: unknown): string {
  const raw = typeof e === "string" ? e : (e as { message?: string })?.message ?? "unknown";
  const i = raw.indexOf("|");
  return i < 0 ? raw : raw.slice(0, i);
}
/** Dong ky thuat ngan sau dau `|` (chi `storage` va `internal` mang theo), Rust da scrub va cat 200 ky tu; khong co thi `null`. */
export function errDetail(e: unknown): string | null {
  const raw = typeof e === "string" ? e : (e as { message?: string })?.message ?? "";
  const i = raw.indexOf("|");
  const d = i < 0 ? "" : raw.slice(i + 1).trim();
  return d ? d.slice(0, 200) : null;
}
export function usd(micros: number): number { return micros / 1_000_000; }
export function mondayOf(offsetWeeks: number, now = new Date()): string {
  const d = new Date(Date.UTC(now.getUTCFullYear(), now.getUTCMonth(), now.getUTCDate()));
  d.setUTCDate(d.getUTCDate() - offsetWeeks * 7);
  return d.toISOString().slice(0, 10);
}

/** Khoa i18n cho mot ma loi; ma la khong biet thi dung `err.generic`. Khoa i18n khong chua dau gach duoi. */
export function errKeyOf(code: string, known: (key: string) => boolean): string {
  const k = "err." + code.replace(/_/g, "");
  return known(k) ? k : "err.generic";
}
export const driveKeyOf = (status: string) => "ses.drive." + status.replace(/_/g, "");

// ---- Cai dat: vo ung dung, phim tat, phu de, thuat ngu, DeepL, quyen (M3 loi goi giao dien) ----
export type ShortcutAction = "quick_translate" | "inline_translate" | "ask_ai" | "region_capture" | "subtitle_toggle" | "record_toggle" | "main_toggle" | "screenshot_translate";
export interface ShortcutStatus { action: ShortcutAction; accelerator: string; enabled: boolean; registered: boolean; error_key: string | null; error_detail: string | null }
export type DisplayMode = "bilingual" | "translation_only" | "source_only";
export interface SubtitleSettings { display_mode: DisplayMode; font_size_pt: number; source_color: string; translation_color: string; opacity_percent: number; hidden_from_capture: boolean; position_locked: boolean; click_through: boolean }
export interface TermInput { termSource: string; termTarget: string | null; keepOriginal: boolean; sourceLang: string; targetLang: string }
export interface DeeplUsage { character_count: number; character_limit: number }

export const SHORTCUT_ACTIONS: ShortcutAction[] = ["quick_translate", "inline_translate", "ask_ai", "region_capture", "subtitle_toggle", "record_toggle", "main_toggle", "screenshot_translate"];
/** Mac dinh cua Rust (`ShortcutAction::default_accelerator`); dung de nut "Dat lai". */
export const SHORTCUT_DEFAULTS: Record<ShortcutAction, string> = {
  quick_translate: "CommandOrControl+Shift+T", inline_translate: "CommandOrControl+Shift+I",
  ask_ai: "CommandOrControl+Shift+A", region_capture: "CommandOrControl+Shift+S",
  subtitle_toggle: "CommandOrControl+Alt+L", record_toggle: "CommandOrControl+Alt+R",
  main_toggle: "CommandOrControl+Alt+O", screenshot_translate: "CommandOrControl+Alt+T",
};
/** Khoa i18n `set.sc.a.*` cua mot hanh dong (khoa i18n khong chua dau gach duoi). */
export const shortcutKeyOf = (a: ShortcutAction) => "set.sc.a." + a.replace(/_/g, "");

export const shellSetLocale = (locale: string) => invoke<void>("shell_set_locale", { locale });
/** Bao vo ung dung dang ghi hay khong: dieu khien khay he thong va che do giu may thuc. */
export const shellSetRecording = (recording: boolean) => invoke<void>("shell_set_recording", { recording });
export const shellSetKeepAwake = (enabled: boolean) => invoke<void>("shell_set_keep_awake", { enabled });
export const autostartGet = () => invoke<boolean>("autostart_get");
export const autostartSet = (enabled: boolean) => invoke<boolean>("autostart_set", { enabled });
export const shortcutsStatus = () => invoke<ShortcutStatus[]>("shortcuts_status");
export const shortcutRebind = (action: ShortcutAction, accelerator: string) => invoke<ShortcutStatus[]>("shortcut_rebind", { action, accelerator });
export const shortcutSetEnabled = (action: ShortcutAction, enabled: boolean) => invoke<ShortcutStatus[]>("shortcut_set_enabled", { action, enabled });
/** "Xoa phim": hanh dong ve "Chua gan", phim tra lai cho he dieu hanh (AC-70.6). */
export const shortcutClear = (action: ShortcutAction) => invoke<ShortcutStatus[]>("shortcut_clear", { action });
export const shortcutResetAll = () => invoke<ShortcutStatus[]>("shortcut_reset_all");
/** Tam ngung moi phim toan cuc trong luc ghi phim moi (AC-70.1); luon goi `shortcutResume` khi xong. */
export const shortcutSuspend = () => invoke<void>("shortcut_suspend");
export const shortcutResume = () => invoke<ShortcutStatus[]>("shortcut_resume");
/** Hien cua so chinh khi `record_toggle` can nguoi dung (thieu khoa, dong y, quyen) ma cua so dang an. */
export const shellShowMain = () => invoke<void>("shell_show_main");

// ---- Hoi AI noi (ADR-22): cua so rieng; man chinh chi bat/tat, dat doi tuong va tuy chon ----
export interface AskAiPrefs { shareScreen: boolean }
export const askAiToggle = () => invoke<void>("ask_ai_toggle");
export const askAiOpen = (sessionId: string | null = null, summary = false) => invoke<void>("ask_ai_open", { sessionId, summary });
/** Bao Rust phien dang xem/moi nhat de phim tat mo dung phien (ADR-22 QD-2). */
export const askTargetSet = (sessionId: string | null) => invoke<void>("ask_target_set", { sessionId });
export const askAiPrefsGet = () => invoke<AskAiPrefs>("ask_ai_prefs_get");
export const askAiPrefsSet = (shareScreen: boolean) => invoke<AskAiPrefs>("ask_ai_prefs_set", { shareScreen });
export const askAiResetPosition = () => invoke<void>("ask_ai_reset_position");

export const subtitleOpen = () => invoke<void>("subtitle_open");
export const subtitleClose = () => invoke<void>("subtitle_close");
export const subtitleLines = () => invoke<LineDto[]>("subtitle_lines");
export const subtitleGet = () => invoke<SubtitleSettings>("subtitle_get");
export const subtitleFontStep = (delta: number) => invoke<SubtitleSettings>("subtitle_font_step", { delta });
export const subtitleSetMode = (mode: DisplayMode) => invoke<SubtitleSettings>("subtitle_set_mode", { mode });
export const subtitleSetOpacity = (percent: number) => invoke<SubtitleSettings>("subtitle_set_opacity", { percent });
export const subtitleSetColor = (which: "source" | "translation", hex: string) => invoke<SubtitleSettings>("subtitle_set_color", { which, hex });
export const subtitleResetColors = () => invoke<SubtitleSettings>("subtitle_reset_colors");
export const subtitleSetHidden = (hidden: boolean) => invoke<SubtitleSettings>("subtitle_set_hidden", { hidden });
export const subtitleSetLocked = (locked: boolean) => invoke<SubtitleSettings>("subtitle_set_locked", { locked });
export const subtitleSetClickThrough = (enabled: boolean) => invoke<SubtitleSettings>("subtitle_set_click_through", { enabled });
export const subtitleResetPosition = () => invoke<void>("subtitle_reset_position");

export interface CaptureRow {
  screenCaptureId: number; offsetMs: number; absPath: string; widthPx: number; heightPx: number; byteSize: number; isAttached: boolean; thumbDataUrl: string;
}
/** Anh chup vung cua mot phien, theo moc thoi gian tuong doi (ms). */
export const sessionCaptures = (sessionId: string) => invoke<CaptureRow[]>("session_captures", { sessionId });
export const sessionCaptureAttach = (sessionId: string, screenCaptureId: number, attached: boolean) =>
  invoke<boolean>("session_capture_attach", { sessionId, screenCaptureId, attached });
export const captureBegin = () => invoke<void>("capture_begin");
export const glossaryAdd = (term: TermInput) => invoke<number>("glossary_add", { term });
export const glossaryDelete = (id: number) => invoke<boolean>("glossary_delete", { id });
/** Tra ve [da nhap, trung, dong loi]. */
export const glossaryImportCsv = (csv: string, sourceLang: string, targetLang: string) =>
  invoke<[number, number, number]>("glossary_import_csv", { csv, sourceLang, targetLang });

export const deeplSaveKey = (value: string) => invoke<void>("deepl_save_key", { value });
export const deeplHasKey = () => invoke<boolean>("deepl_has_key");
export const deeplClearKey = () => invoke<void>("deepl_clear_key");
export const deeplTestConnection = () => invoke<DeeplUsage>("deepl_test_connection");
export const axStatus = () => invoke<boolean>("quick_ax_status");
export const coreVersion = () => invoke<string>("core_version");

/** Doi ngon ngu giao dien va bao vo ung dung (khay he thong) cung luc; vo loi thi giao dien van doi. */
export async function setUiLocale(apply: (l: Locale) => Promise<unknown>, l: Locale) {
  await apply(l);
  try { await shellSetLocale(l); } catch { /* vo chua san sang: giao dien da doi */ }
}

export const KEEP_AWAKE_KEY = "rlt.ui.keepAwake";

// ===== hoan-thien-1: han muc, dia day, nang cap du lieu, nhat ky =====
export type { QuotaDto } from "./quota.ts";
import type { QuotaDto } from "./quota.ts";
export const quotaGet = (refresh: boolean) => invoke<QuotaDto>("quota_get", { refresh });
export const quotaBudgetSet = (micros: number | null) => invoke<void>("quota_budget_set", { micros });

export interface DiskStatus { freeBytes: number | null; dir: string; warnBelowBytes: number; resumeAtBytes: number; pauseBelowBytes: number; low: boolean; canResume: boolean }
export const diskStatus = () => invoke<DiskStatus>("disk_status");
/** Su kien `disk://paused`: phien tu tam dung vi het cho. */
export interface DiskPausedEvent { freeBytes: number | null; needBytes: number; audioMs?: number | null }

export interface BackupRow { name: string; bytes: number; createdAt: string; keepUntil: string }
export interface DataInfo { dataDir: string; backups: BackupRow[] }
export interface UpgradeReport { fromVersion: number; toVersion: number; backupName: string | null; backupBytes: number | null; keptUntil: string | null; at: string }
export const upgradeReport = () => invoke<UpgradeReport | null>("upgrade_report");
export const dataInfo = () => invoke<DataInfo>("data_info");
export const dataDeleteBackups = () => invoke<number>("data_delete_backups");
export const dataOpenFolder = () => invoke<void>("data_open_folder");

export interface LogsExport { path: string; name: string }
export const diagExportLogs = () => invoke<LogsExport>("diag_export_logs");
export const diagText = () => invoke<string>("diag_text");
export const noticeText = () => invoke<string>("notice_text");
/** Mo link ngoai: backend chi nhan https toi soniox.com (hoac .soniox.com), loai khac tra `url_not_allowed`. */
export const openExternal = (url: string) => invoke<void>("open_external", { url });
export const accountOpenGooglePermissions = () => invoke<boolean>("account_open_google_permissions");

// ---- N-7: thuat ngu theo du an va theo cuoc hop
/** `global` = Chung; `project` can `projectId`; `meeting` can `sessionId` (bo trong = nhap cho phien sap ghi). */
export interface ScopeArg { kind: "global" | "project" | "meeting"; projectId?: number | null; sessionId?: string | null }
export type TermKind = "term" | "person" | "organization" | "product";
export interface ScopedTerm { id: number; termSource: string; termTarget: string | null; keepOriginal: boolean; kind: TermKind; pinned: boolean; scope: string; projectId: number | null; addedFrom: string; sourceLang: string; targetLang: string }
export interface ScopedTermInput { termSource: string; termTarget: string | null; keepOriginal: boolean; kind?: TermKind; pinned?: boolean; sourceLang: string; targetLang: string }
export interface TermEditInput { termSource: string; termTarget: string | null; keepOriginal: boolean; kind: TermKind; pinned: boolean }
export interface ProjectRow { id: number; name: string; note: string | null; useGlobal: boolean; sendToSoniox: boolean; sendToAi: boolean; termCount: number; sessionCount: number }
export interface PreviewArgs { targetLang: string; listenLangs: string[]; projectId?: number | null; meetingDraft?: boolean; sessionId?: string | null }
export interface PreviewOut { sent: number; skipped: number; total: number; global: number; project: number; meeting: number; chars: number; conflicts: { id: number; source: string; scope: string; winnerScope: string; langConflict: boolean }[] }
export interface CsvOut { imported: number; duplicateLines: number[]; invalidLines: number[] }
export interface CheckRowOut { id: number; termSource: string; termTarget: string | null; pinned: boolean; sourceLines: number; matchedLines: number }
export interface CheckLineOut { captionLineId: number; seq: number; offsetMs: number; sourceText: string | null; translatedText: string | null }
export type PromoteOut = { status: "copied" | "exists" | "replaced"; id: number };

export const glossaryTerms = (scope: ScopeArg) => invoke<ScopedTerm[]>("glossary_terms", { scope });
export const glossaryAddIn = (scope: ScopeArg, term: ScopedTermInput) => invoke<number>("glossary_add_in", { scope, term });
export const glossaryEdit = (id: number, term: TermEditInput) => invoke<void>("glossary_edit", { id, term });
export const glossaryPromote = (id: number, to: ScopeArg, onConflict: "ask" | "keep" | "replace") => invoke<PromoteOut>("glossary_promote", { id, to, onConflict });
export const glossaryProjects = () => invoke<ProjectRow[]>("glossary_projects");
export const glossaryProjectCreate = (name: string, note: string | null) => invoke<number>("glossary_project_create", { name, note });
export const glossaryProjectUpdate = (id: number, name: string, note: string | null) => invoke<void>("glossary_project_update", { id, name, note });
export const glossaryProjectFlags = (id: number, useGlobal: boolean, sendToSoniox: boolean, sendToAi: boolean) => invoke<void>("glossary_project_flags", { id, useGlobal, sendToSoniox, sendToAi });
export const glossaryProjectImpact = (id: number) => invoke<{ terms: number; meetings: number }>("glossary_project_impact", { id });
export const glossaryProjectDelete = (id: number) => invoke<boolean>("glossary_project_delete", { id });
export const glossaryPreview = (args: PreviewArgs) => invoke<PreviewOut>("glossary_preview", { args });
export const glossaryImportCsvIn = (scope: ScopeArg, csv: string, sourceLang: string, targetLang: string) => invoke<CsvOut>("glossary_import_csv_in", { scope, csv, sourceLang, targetLang });
export const glossaryExportCsv = (scope: ScopeArg) => invoke<string>("glossary_export_csv", { scope });
export const glossaryCheck = (sessionId: string) => invoke<CheckRowOut[]>("glossary_check", { sessionId });
export const glossaryCheckLines = (sessionId: string, termId: number) => invoke<CheckLineOut[]>("glossary_check_lines", { sessionId, termId });
export const sessionSetProject = (sessionId: string, projectId: number | null) => invoke<void>("session_set_project", { sessionId, projectId });
export const sessionGetProject = (sessionId: string) => invoke<number | null>("session_get_project", { sessionId });

// N-5 G1: nhac ghi am khi co cuoc hop Zoom/Teams. Chi nhac, khong bao gio tu bat dau ghi. Bo tham do mac dinh TAT.
export type MeetingAppId = "zoom" | "teams";
export type MeetingView = {
  enabled: boolean; legalAck: boolean; invite: "none" | "pending" | "done";
  apps: { id: MeetingAppId; name: string; muted: boolean }[];
  silent: boolean; snoozedUntilMs: number | null; pendingApp: MeetingAppId | null;
  permission: "unknown" | "denied" | "granted" | "elevated";
};
export type MeetingRespondKind = "opened" | "snooze" | "dismiss" | "mute";
export const meetingGet = () => invoke<MeetingView>("meeting_get");
export const meetingSetEnabled = (on: boolean, legalAck: boolean) => invoke<MeetingView>("meeting_set_enabled", { on, legalAck });
export const meetingDismissInvite = () => invoke<MeetingView>("meeting_dismiss_invite");
export const meetingNoteRecordingSuccess = () => invoke<MeetingView>("meeting_note_recording_success");
export const meetingSetAppMuted = (appId: MeetingAppId, muted: boolean) => invoke<MeetingView>("meeting_set_app_muted", { appId, muted });
export const meetingRespond = (kind: MeetingRespondKind, appId: MeetingAppId | null = null) => invoke<MeetingView>("meeting_respond", { kind, appId });
export const meetingClearData = () => invoke<MeetingView>("meeting_clear_data");
export const meetingResetSilent = () => invoke<MeetingView>("meeting_reset_silent");
export const meetingRequestPermission = () => invoke<MeetingView>("meeting_request_permission");

// Chong quen tat phien (spec qt-v1). Rust la nguon su that (`guard_*`); giao dien chi hien thi va tra loi.
// `deadlineMs` la moc tuyet doi (epoch ms): so giay con lai luon tinh tu day, khong dem nhip (AC-QT02.6).
export type GuardMode = "byok" | "account";
export type GuardPrompt = { kind: "idle" | "renew"; body: "silent" | "noise"; silentMin: number; deadlineMs: number; totalSec: number };
export type GuardEnd = { reason: "idle" | "renew_declined"; minutes: number; atMs: number };
export type GuardView = {
  mode: GuardMode;
  /** Phut im lang truoc khi hoi; null = Tat (chi BYOK). */
  afterMin: number | null;
  options: number[];
  canTurnOff: boolean;
  /** Quyen thong bao he thong (AC-QT04.7). */
  channelOn: boolean;
  /** Gia tri cu bi ke vao 30 phut khi sang che do tai khoan (AC-QT04.6). */
  clamped: boolean;
  prompt: GuardPrompt | null;
  lastEnd: GuardEnd | null;
  notice: "autoclosed" | null;
};
export const guardGet = () => invoke<GuardView>("guard_get");
/** Loi: `guard_confirm_required` (tat ma chua xac nhan), `guard_not_allowed` (ngoai khoang cho phep). */
export const guardSetAfter = (minutes: number | null, confirmOff = false) => invoke<GuardView>("guard_set_after", { minutes, confirmOff });
export const guardAnswer = (keep: boolean) => invoke<GuardView>("guard_answer", { keep });
export const guardDismissEnd = () => invoke<GuardView>("guard_dismiss_end");

// Lease dich vu (che do tai khoan, ADR-26 muc 19). Rust la nguon su that (`lease_run`); chi co su kien, khong co lenh.
// Khong bao gio chua khoa tam. `fatal`: ma dut khoat (quota_exhausted, cap_day, cap_month, blocked_v1, session_revoked, account_locked, ...).
export type LeaseWarn = "icon" | "notice" | "bar" | "urgent";
export type LeaseView = {
  active: boolean;
  warn: LeaseWarn | null;
  offline: boolean;
  autoRetryExhausted: boolean;
  fatal: string | null;
  resetsAt: number | null;
  capType: string | null;
  capWarn: boolean;
  capWarn5: boolean;
  capReached: boolean;
  remainingSeconds: number | null;
};
