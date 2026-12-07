// Cau noi giua giao dien Hoi AI va lenh Tauri (M3-07, M3-08). KHONG co ham nao doc khoa API:
// `setApiKey` chi gui khoa di, khong lay lai. Moi DTO chi co `has_key`.
import { Channel, invoke } from "@tauri-apps/api/core";

export type Provider = "gemini" | "openai" | "ollama" | "compat" | "claude_cli" | "codex_cli" | "antigravity_cli";
// Nguon chip (`origin` o ai_chips; `custom` = chip tu tao). Luot chat luu `chip_kind` = nguon hoac `custom`.
export type ChipKind = "summary" | "explain" | "action_items" | "what_now" | "custom";

// `image_consented`: dong y gui ANH (rieng); `accepts_images`: nha cung cap doc duoc anh (nguon: backend, khong tu doan).
// `doc_consented`: dong y gui TAI LIEU toi nha cung cap nay (rieng voi `consented` cho ban ghi). Ollama o may nay khong can.
export interface ProviderSettings { provider: Provider; model_name: string; base_url: string | null; has_key: boolean; consented: boolean; doc_consented: boolean; image_consented: boolean; accepts_images: boolean; ses_consented: boolean }
export type ReplyLangMode = "target" | "ui" | "fixed";
export interface AiSettings {
  default_provider: Provider | null; context_max_chars: number; doc_context_max_chars: number; context_max_turns: number;
  providers: ProviderSettings[];
  // Session phu (ADR-24): ngan sach ky tu rieng (5.000 den 200.000) va cong tat gui ten nguoi noi (mac dinh tat).
  ses_context_max_chars: number; send_speaker_names: boolean;
  // Hanh dong nhanh: ten chu trong cuoc hop (%my_name%) va ngon ngu AI tra loi (%reply_lang%).
  my_name: string | null; reply_lang_mode: ReplyLangMode; reply_lang_fixed: string | null;
}
export interface AiSettingsInput {
  default_provider: Provider | null; context_max_chars: number; doc_context_max_chars?: number | null; context_max_turns: number;
  providers: { provider: Provider; model_name: string | null; base_url: string | null }[];
  ses_context_max_chars?: number | null; send_speaker_names?: boolean | null;
  my_name?: string | null; reply_lang_mode?: ReplyLangMode | null; reply_lang_fixed?: string | null;
}
export interface Conversation { conversation_id: number; session_id: string; provider: string; model_name: string | null; title: string | null; updated_at: string }
export interface Message {
  message_id: number; conversation_id: number; role: "user" | "assistant"; reply_to_message_id: number | null;
  chip_kind: ChipKind | null; chip_label?: string | null; content: string; status: "streaming" | "completed" | "failed";
  model_name: string | null; error_code: string | null; context_truncated: boolean | null;
  // Tai lieu (ADR-21): chi co o tin tra loi sau khi hoi kem tai lieu.
  context_doc_truncated?: boolean | null; docs_used?: MessageDocument[]; doc_refs?: string[];
  // Anh (ADR-22 phan 3): chi SO anh da gui kem tin nguoi dung; anh khong luu o dau ca.
  image_count?: number;
  // Session phu (ADR-24): chi co o tin tra loi sau khi hoi kem session khac.
  sessions_used?: MessageSession[]; ses_refs?: string[];
}
/** `session_id` rong khi session da bi xoa; `session_name` la ten chup lai luc gui. */
export interface MessageSession { label: string; session_id: string | null; session_name: string; chars_sent: number; lines_used: number; lines_total: number; chunks_used: number; chunks_total: number }
export interface MessageDocument { label: string; document_id: number | null; document_name: string; chars_sent: number; chunks_used: number; chunks_total: number }
// `kind` (ADR-25): `text` = ban chup TOAN BO cau tra loi (thay the, khong noi them), `status` = dong trang thai cua Javis, `still_working` = qua 60 giay,
// `brain_check` = ket qua kiem brain (`match` | `mismatch` | `unconfirmed`; `detail` la duong may chu bao khi `mismatch`). Nha cung cap khac chi gui `text`.
export type StreamKind = "text" | "status" | "still_working" | "brain_check";
export interface StreamUpdate { assistant_message_id: number; text: string; kind?: StreamKind; detail?: string | null }
export interface AskOutcome {
  conversation_id: number; user_message_id: number; assistant_message_id: number; status: "completed" | "failed"; error_code: string | null; text: string;
  doc_refs?: string[]; context_doc_truncated?: boolean;
  ses_refs?: string[]; context_ses_truncated?: boolean;
}
/** `javis` = tro ly Javis cua nguoi dung (ADR-25): khong nam trong `AiSettings.providers`, cau hinh o muc Hoi Javis cua tab Javis. */
export type AskProvider = Provider | "javis";
export interface AskParams { session_id: string; conversation_id: number | null; text: string | null; chip_id: number | null; provider: AskProvider | null; ui_lang: string; attach_document_ids?: number[]; attach_image_ids?: number[]; attach_session_ids?: string[] }

// Danh sach DAY DU cac gia tri co the co. Nha cung cap nao that su hien/chon duoc do BACKEND quyet (`AiSettings.providers`):
// `codex_cli` BAT mac dinh tu 3.0.6 (tinh nang Cargo `codex-cli`); van loc qua `enabledProviders` de build tat co van dung.
export const PROVIDERS: Provider[] = ["gemini", "openai", "ollama", "compat", "claude_cli", "codex_cli", "antigravity_cli"];
export const CLI_PROVIDERS: Provider[] = ["claude_cli", "codex_cli", "antigravity_cli"];
// Nha cung cap chay qua CLI da dang nhap: khong co khoa, gui ban ghi ra dich vu cua nha cung cap CLI (US-58..US-62).
export const isCli = (p: Provider | null | undefined): boolean => p === "claude_cli" || p === "codex_cli" || p === "antigravity_cli";
// Chi giu nha cung cap ma backend tra ve trong cai dat (nguon su that duy nhat cho viec bat/tat).
export const enabledProviders = (list: Provider[], s: { providers: { provider: Provider }[] } | null | undefined): Provider[] =>
  s ? list.filter(p => s.providers.some(x => x.provider === p)) : list;
export const COMPAT_DEFAULT_URL = "http://localhost:1234/v1";

// Kiem URL nhu phia Rust (`rlt_ai::compat::validate_base_url`, AC-57.1): http/https, khong user:pw, query, fragment, khoang trang.
export function validCompatUrl(raw: string): boolean {
  const t = raw.trim();
  if (!t || t.length > 500 || /\s/.test(t) || !/^https?:\/\//i.test(t)) return false;
  try {
    const u = new URL(t);
    return !!u.hostname && !u.username && !u.password && !u.search && !u.hash && !t.includes("?") && !t.includes("#");
  } catch { return false; }
}

// Cua so Hoi AI noi (ADR-22): doc doi tuong, an cua so (tra tieu diem), mo Cai dat o man chinh.
export interface AskTarget { sessionId: string | null; summary: boolean; seq: number }
export const EV_ASK_TARGET = "ask-ai://target";
export const EV_ASK_FOCUS = "ask-ai://focus";
export const askTarget = () => invoke<AskTarget>("ask_target");
export const askAiHide = () => invoke<void>("ask_ai_hide");
export const askAiOpenSettings = () => invoke<void>("ask_ai_open_settings");

export const getSettings = () => invoke<AiSettings>("ai_get_settings");
export const saveSettings = (input: AiSettingsInput) => invoke<void>("ai_save_settings", { input });
export const setApiKey = (provider: Provider, value: string) => invoke<void>("ai_set_api_key", { provider, value });
export const clearApiKey = (provider: Provider) => invoke<void>("ai_clear_api_key", { provider });
export const acceptConsent = (provider: Provider) => invoke<void>("ai_accept_consent", { provider });
export const testConnection = (provider: Provider) => invoke<void>("ai_test_connection", { provider });
// Danh sach model cua endpoint tuong thich (AC-57.4). Chi tra ten model.
export const listModels = (provider: Provider) => invoke<string[]>("ai_list_models", { provider });
export const listConversations = (sessionId: string) => invoke<Conversation[]>("ai_list_conversations", { sessionId });
export const listMessages = (conversationId: number) => invoke<Message[]>("ai_list_messages", { conversationId });
export const clearHistory = (conversationId: number) => invoke<number>("ai_clear_history", { conversationId });
export const deleteConversation = (conversationId: number) => invoke<boolean>("ai_delete_conversation", { conversationId });
export const cancelAsk = () => invoke<void>("ai_cancel");

export function ask(params: AskParams, onUpdate: (u: StreamUpdate) => void) {
  const ch = new Channel<StreamUpdate>();
  ch.onmessage = onUpdate;
  return invoke<AskOutcome>("ai_ask", { params, onUpdate: ch });
}
export function retry(assistantMessageId: number, provider: AskProvider | null, onUpdate: (u: StreamUpdate) => void) {
  const ch = new Channel<StreamUpdate>();
  ch.onmessage = onUpdate;
  return invoke<AskOutcome>("ai_retry", { assistantMessageId, provider, onUpdate: ch });
}

// Ma loi tu Rust -> khoa i18n. Ma la chuoi on dinh, khong bao gio chua khoa.
const ERR_KEY: Record<string, string> = {
  provider_unauthorized: "ai.err.unauthorized",
  provider_rate_limited: "ai.err.rate",
  provider_unreachable: "ai.err.unreachable",
  provider_bad_response: "ai.err.badresp",
  provider_model_not_found: "ai.err.model",
  provider_blocked: "ai.err.blocked",
  provider_quota: "ai.err.quota",
  provider_region: "ai.err.region",
  provider_rejected: "ai.err.rejected",
  provider_no_key: "ai.err.nokey",
  provider_not_configured: "ai.err.notconfigured",
  consent_required: "ai.err.consent",
  provider_cancelled: "ai.err.cancelled",
  invalid_input: "ai.err.input",
  store_error: "ai.err.store",
  cli_not_installed: "ai.err.cli.notinstalled",
  cli_not_logged_in: "ai.err.cli.notloggedin",
  cli_login_expired: "ai.err.cli.expired",
  cli_quota_exhausted: "ai.err.cli.quota",
  cli_timeout: "ai.err.cli.timeout",
  cli_unknown: "ai.err.cli.unknown",
  doc_unsupported: "ai.err.doc.unsupported",
  doc_too_large: "ai.err.doc.toolarge",
  doc_empty_text: "ai.err.doc.empty",
  doc_encrypted: "ai.err.doc.encrypted",
  doc_corrupt: "ai.err.doc.corrupt",
  doc_timeout: "ai.err.doc.timeout",
  doc_limit_reached: "ai.err.doc.limit",
  doc_missing: "ai.err.doc.missing",
  doc_consent_required: "ai.err.doc.consent",
  provider_no_vision: "ask.img.no_vision",
  image_too_many: "ask.img.too_many",
  image_too_big: "ask.img.too_big",
  image_total_too_big: "ask.img.total_too_big",
  image_format: "ask.img.bad_format",
  image_read_failed: "ask.img.read_failed",
  image_expired: "ask.img.expired",
  image_consent_required: "ask.img.consent_title",
  ses_consent_required: "ai.err.ses_consent_required",
  ses_limit_reached: "ai.err.ses_limit_reached",
  ses_missing: "ai.err.ses_missing",
  ses_empty: "ai.err.ses_empty",
  ses_self: "ai.err.ses_self",
  context_too_long: "ai.err.context_too_long",
  chip_no_content: "ai.err.chip_no_content",
  invalid_date: "ask.ses.date.err_invalid",
  date_order: "ask.ses.date.err_order",
};
// Loi cua CLI: ban Codex co chuoi rieng (".codex"), de thong bao goi dung ten chuong trinh.
export const errKey = (code: string | null | undefined, provider?: Provider | null): string => {
  if (code === "provider_unreachable" && provider === "compat") return "ai.err.unreachable.compat";
  const k = (code && ERR_KEY[code]) || "ai.err.generic";
  return k.startsWith("ai.err.cli.") ? k + cliSuffix(provider) : k;
};
// Ma loi anh co bien ({provider}, {max}, {size}); CLI khong doc duoc anh dung cau rieng (`no_vision_cli`).
export const imgErrKey = (code: string | null | undefined, provider?: Provider | null): string =>
  code === "provider_no_vision" && isCli(provider) ? "ask.img.no_vision_cli" : errKey(code, provider);
export const isImageErr = (code: string | null | undefined): boolean => !!code && (code.startsWith("image_") || code === "provider_no_vision");
export const providerLabelKey = (p: Provider) => `ai.provider.${p.replace("_", "")}`;
// Chuoi giao dien cua CLI theo nha cung cap: "claude_cli" -> "...cli", "codex_cli" -> "...cli.codex".
export const cliKey = (base: string, p: Provider | null | undefined) => base + cliSuffix(p);
function cliSuffix(p: Provider | null | undefined): string {
  return p === "codex_cli" ? ".codex" : p === "antigravity_cli" ? ".agy" : "";
}

// Dang nhap CLI trong app (3.0.6). Chi Claude (va Codex khi bat tinh nang) co nut dang nhap; agy khong co.
// Backend giu link va ma; giao dien chi hien link (de mo/chep), nhap ma dan, va khong bao gio ghi nhat ky.
export type LoginPhase = "starting" | "waiting_user" | "code_sent" | "verifying" | "done" | "failed" | "cancelled";
export interface LoginSnapshot {
  phase: LoginPhase; url: string | null; device_code: string | null; error: string | null; needs_code: boolean; remaining_secs: number;
}
export const loginStart = (provider: Provider) => invoke<void>("ai_login_start", { provider });
export const loginCode = (value: string) => invoke<void>("ai_login_code", { value });
export const loginPoll = () => invoke<LoginSnapshot | null>("ai_login_poll");
export const loginCancel = () => invoke<void>("ai_login_cancel");
export const loginOpen = () => invoke<void>("ai_login_open");
export const canLogin = (p: Provider): boolean => p === "claude_cli" || p === "codex_cli";

// Tu do CLI khi mo tab AI (3.0.6, luong giong Javis): duong dan tim thay, dong phien ban, trang thai dang nhap.
// Khong co token: trang thai chi tu MA THOAT cua lenh kiem (`claude auth status`, `codex login status`, `agy models`).
export type CliStatus = "ready" | "not_installed" | "not_logged_in" | "unknown";
export interface CliInfo { path: string | null; version: string | null; status: CliStatus }
// Mo trang chinh thuc cua mot chu de huong dan (hop thoai "?"). Chi gui TEN chu de; Rust giu URL co dinh (rlt_ai::help::HelpTopic).
export const helpOpenLink = (topic: string) => invoke<void>("ai_help_open_link", { topic });
export const cliStatus = (provider: Provider) => invoke<CliInfo>("ai_cli_status", { provider });
// Khoa i18n cua dong trang thai: "set.cli.st.ready", "set.cli.st.notloggedin"... (khoa khong dung dau gach duoi).
export const cliStatusKey = (st: CliStatus | "checking") => `set.cli.st.${st.replace(/_/g, "")}`;
// Nut Sign in la hanh dong CHINH khi CLI da cai ma chua dang nhap (hoac chua ro); da dang nhap thi chi la nut phu.
export const signInPrimary = (p: Provider, info: CliInfo | null | undefined): boolean =>
  canLogin(p) && !!info && info.status !== "ready" && info.status !== "not_installed";
export const loginActive = (s: LoginSnapshot | null): boolean =>
  !!s && ["starting", "waiting_user", "code_sent", "verifying"].includes(s.phase);
// Ma loi cua dang nhap -> khoa i18n.
const LOGIN_ERR: Record<string, string> = {
  cli_not_installed: "ai.err.cli.notinstalled", login_no_link: "set.login.err.nolink", login_expired: "set.login.err.expired",
  login_timeout: "set.login.err.timeout", login_not_saved: "set.login.err.notsaved", login_already_running: "set.login.err.busy",
  login_invalid_code: "set.login.err.code", login_unsupported: "set.login.err.unsupported", login_spawn_failed: "set.login.err.spawn",
};
export const loginErrKey = (code: string | null | undefined, provider?: Provider | null): string => {
  const k = (code && LOGIN_ERR[code]) || "set.login.err.unknown";
  return k.startsWith("ai.err.cli.") ? k + cliSuffix(provider) : k;
};

// Cai CLI trong app (3.0.6). Giao dien chi gui TEN nha cung cap; lenh cai, trang cai la hang so o backend
// (`rlt_ai::install`). Claude khong co nut cai giup (`can_run` luon false): chi chep lenh va mo trang cai.
export interface InstallInfo { command: string; page: string; can_run: boolean; npm_missing: boolean }
export type InstallPhase = "running" | "done" | "failed" | "cancelled";
export interface InstallSnapshot { phase: InstallPhase; error: string | null; tail: string[]; remaining_secs: number }
export const installInfo = (provider: Provider) => invoke<InstallInfo>("ai_install_info", { provider });
export const installStart = (provider: Provider) => invoke<void>("ai_install_start", { provider });
export const installPoll = () => invoke<InstallSnapshot | null>("ai_install_poll");
export const installCancel = () => invoke<void>("ai_install_cancel");
export const installOpenPage = (provider: Provider) => invoke<void>("ai_install_open_page", { provider });
export const canInstallHere = (p: Provider): boolean => p === "codex_cli" || p === "antigravity_cli";
export const installActive = (s: InstallSnapshot | null): boolean => s?.phase === "running";
const INSTALL_ERR: Record<string, string> = {
  install_failed: "set.install.err.failed", install_timeout: "set.install.err.timeout", install_npm_missing: "set.install.nonpm",
  install_spawn_failed: "set.install.err.spawn", install_already_running: "set.install.err.busy",
};
export const installErrKey = (code: string | null | undefined): string => (code && INSTALL_ERR[code]) || "set.install.err.unknown";

// ---------- Tai lieu trong Hoi AI (ADR-21) ----------
// Tai lieu la DU LIEU KHONG TIN CAY. Tep duoc chuyen sang .md NGAY TREN MAY; app khong giu tep goc va khong gui di dau de chuyen doi.
// Giao dien khong bao gio nhan duong dan hay ma bam: chi `document_id` va so lieu hien thi. Loi chi la ma `doc_*`.
export type DocFormat = "pdf" | "docx" | "pptx";
export interface DocumentDto {
  document_id: number; display_name: string; format: DocFormat; page_count: number | null; md_chars: number; est_tokens: number;
  original_bytes: number; warnings: string[]; created_at: string; last_used_at: string | null;
  /** Chi co sau khi nhap: true = tep da co trong thu vien nen khong chuyen doi lai. */
  reused?: boolean;
}
export interface DocPreview { text: string; total_chars: number; offset: number; anchor_offset: number | null }
export interface DocStats { count: number; total_md_chars: number; total_original_bytes: number }
export interface DocDeleteOutcome { deleted: boolean; detached_from: number }

/** So tai lieu toi da moi cuoc chat, tep toi da (byte) va dinh dang nhan: khop `rlt-docs` / bang `ai_conversation_documents`. */
export const DOC_MAX_PER_CHAT = 5;
export const DOC_MAX_FILE_BYTES = 25 * 1024 * 1024;
export const DOC_ACCEPT = ".pdf,.docx,.pptx";
export const DOC_PREVIEW_PAGE = 20_000;

/** Dinh dang theo duoi tep (chi de bao loi som, khong phai quyet dinh: backend doc byte dau that). */
export const docFormatOfName = (name: string): DocFormat | null => {
  const m = /\.(pdf|docx|pptx)$/i.exec(name.trim());
  return m ? (m[1].toLowerCase() as DocFormat) : null;
};

/** Nhap mot tep: gui THAN NHI PHAN tho (khong JSON, khong base64). Ten tep di bang header (percent-encoded). */
export async function docImport(file: File, conversationId: number | null): Promise<DocumentDto> {
  const headers: Record<string, string> = { "x-file-name": encodeURIComponent(file.name) };
  if (conversationId !== null) headers["x-conversation-id"] = String(conversationId);
  return invoke<DocumentDto>("ai_doc_import", new Uint8Array(await file.arrayBuffer()), { headers });
}
export const docList = () => invoke<DocumentDto[]>("ai_doc_list");
export const docListAttached = (conversationId: number) => invoke<DocumentDto[]>("ai_doc_list_attached", { conversationId });
export const docAttach = (conversationId: number, documentId: number) => invoke<void>("ai_doc_attach", { conversationId, documentId });
export const docDetach = (conversationId: number, documentId: number) => invoke<void>("ai_doc_detach", { conversationId, documentId });
export const docDelete = (documentId: number) => invoke<DocDeleteOutcome>("ai_doc_delete", { documentId });
export const docPreview = (documentId: number, anchor: string | null, offset = 0, limit = DOC_PREVIEW_PAGE) =>
  invoke<DocPreview>("ai_doc_preview", { documentId, anchor, offset, limit });
export const docAcceptConsent = (provider: Provider) => invoke<void>("ai_doc_accept_consent", { provider });
export const docRevokeConsent = (provider: Provider) => invoke<void>("ai_doc_revoke_consent", { provider });
export const docStats = () => invoke<DocStats>("ai_doc_stats");

/** Uoc tinh token theo cung cong thuc voi phia Rust (ky tu / 3), dung cho thanh ngan sach. */
export const docBudgetTokens = (chars: number): number => Math.round(chars / 3);

// ---------- Anh dan vao Hoi AI (ADR-22 QD-6..QD-10, US-74..79) ----------
// Anh chi vao tu su kien `paste` cua o chat (khong quyen clipboard). Byte anh di sang Rust dang nhi phan tho, o lai trong RAM,
// KHONG vao lich su hay dia. Giao dien chi giu `image_id` va anh thu nho de xem.
export interface ImageAdded { image_id: number; mime: string; width: number; height: number; bytes: number; resized: boolean; thumb: string | null }
export const IMG_MAX = 4;
export const IMG_MAX_BYTES = 32 * 1024 * 1024;
const IMG_MIMES = ["image/png", "image/jpeg"];
/** Chi PNG va JPEG; cac dinh dang khac (gif, webp, bmp...) bi bo qua o buoc dan. */
export const isPastableImage = (f: { type: string }): boolean => IMG_MIMES.includes(f.type.toLowerCase());
/** Lay cac tep anh PNG/JPEG tu clipboardData cua su kien dan (rong neu khong co anh hop le). */
export function imagesFromClipboard(dt: DataTransfer | null | undefined): File[] {
  const out: File[] = [];
  for (const it of Array.from(dt?.items ?? [])) {
    if (it.kind !== "file") continue;
    const f = it.getAsFile();
    if (f && isPastableImage(f)) out.push(f);
  }
  if (!out.length) for (const f of Array.from(dt?.files ?? [])) if (isPastableImage(f)) out.push(f);
  return out;
}
export async function imageAdd(file: Blob): Promise<ImageAdded> {
  return invoke<ImageAdded>("ai_image_add", new Uint8Array(await file.arrayBuffer()));
}
export const imageRemove = (imageId: number) => invoke<boolean>("ai_image_remove", { imageId });
export const imageAcceptConsent = (provider: Provider) => invoke<void>("ai_image_accept_consent", { provider });
export const imageRevokeConsent = (provider: Provider) => invoke<void>("ai_image_revoke_consent", { provider });

// ---------- Session phu trong Hoi AI (ADR-24, US-68) ----------
// Toi da 3 session phu (nhan S2..S4; phien chinh la S1 va khong bao gio hien khi chua co session phu). Noi dung session CHI roi may sau khi
// nguoi dung dong y rieng theo nha cung cap. Giao dien khong nhan duong dan hay ma noi bo: chi `session_id` (UUID cua app) va so lieu hien thi.
export const SES_MAX = 3;
export interface SessionBrief {
  session_id: string; title: string; started_at: string; duration_ms: number | null; target_lang: string; listen_langs: string;
  has_text: boolean; live: boolean;
}
export interface AttachedSession extends SessionBrief { label: string }
export interface SesApplyItem { session_id: string; status: string }
export interface SesApplyResult { results: SesApplyItem[]; attached: AttachedSession[] }
export interface SesPreview { session_name: string; text: string; lines_shown: number; lines_total: number }
export const sesList = (from: string | null, to: string | null, name: string | null, excludeSessionId: string | null) =>
  invoke<SessionBrief[]>("ai_ses_list", { from, to, name, excludeSessionId });
export const sesListAttached = (conversationId: number) => invoke<AttachedSession[]>("ai_ses_list_attached", { conversationId });
export const sesApply = (conversationId: number, add: string[], remove: string[]) => invoke<SesApplyResult>("ai_ses_apply", { conversationId, add, remove });
export const sesPreview = (conversationId: number, sessionId: string) => invoke<SesPreview>("ai_ses_preview", { conversationId, sessionId });
export const sesAcceptConsent = (provider: Provider) => invoke<void>("ai_ses_accept_consent", { provider });
export const sesRevokeConsent = (provider: Provider) => invoke<void>("ai_ses_revoke_consent", { provider });

// ---------- Hoi AI qua Javis (ADR-25, US-100..112) ----------
// 13 lenh `javis_ask_*`. KHONG ham nao tra token ve giao dien: `setToken` chi gui di; moi DTO chi co `token_saved`. Cua so Hoi AI noi chi duoc
// 4 lenh (D-4): `javisStatus`, `javisAcceptConsent`, `javisVerifyBrain`, `javisUseBrainAnyway`; con lai chi o cua so main (Cai dat).
export type BrainState = "unverified" | "verified" | "mismatch" | "unconfirmed";
export interface JavisBrain { brain_id: number; label: string; path: string; server_path: string | null; verify_state: BrainState; verified_at: string | null; is_default: boolean }
export interface JavisSettings {
  base_url: string | null; url_class: "https" | "loopback" | "lan" | "insecure" | "invalid" | null; lan_confirmed: boolean;
  agent: string | null; project: string | null; default_brain_id: number | null;
  token_saved: boolean; token_saved_at: string | null;
  consent_version: string | null; consent_current: boolean; doc_consent_current: boolean;
  verify_consent_version: string | null; image_consent_version: string | null;
  last_check_at: string | null; last_server_version: string | null; brains: JavisBrain[];
}
/** `reason`: `javis_not_configured` | `javis_no_brain` | `no_key` | `consent_required` (chua san sang). Chi nhan hien thi, khong co token hay dia chi. */
export interface JavisStatus {
  ready: boolean; reason: string | null; token_saved: boolean; consent_current: boolean; doc_consent_current: boolean;
  default_brain_id: number | null; default_brain_state: BrainState | null;
  default_brain_label: string | null; default_brain_path: string | null; agent: string | null;
  /** Dong bo Javis dang bat va cung may chu: hop dong y hien canh bao trung noi dung (AC-110.1). */
  sync_overlap: boolean;
}
export interface JavisTest { ok: boolean; server_version: string | null }
export interface JavisVerify { state: "verified" | "mismatch" | "unconfirmed"; selected: string; reported: string | null }
export interface JavisConfigInput { baseUrl: string; agent: string | null; project: string | null; defaultBrainId: number | null; lanAck: boolean }
export const JAVIS_CONSENT_VERSION = "1";

export const javisGetConfig = () => invoke<JavisSettings>("javis_ask_get_config");
export const javisSaveConfig = (i: JavisConfigInput) =>
  invoke<void>("javis_ask_save_config", { baseUrl: i.baseUrl, agent: i.agent, project: i.project, defaultBrainId: i.defaultBrainId, lanAck: i.lanAck });
/** Gui token di va KHONG nhan lai gi. `acknowledgedAllBrains` = da bam "Toi hieu" o hop "token mo moi brain". */
export const javisSetToken = (token: string, acknowledgedAllBrains: boolean) => invoke<void>("javis_ask_set_token", { token, acknowledgedAllBrains });
export const javisClearToken = () => invoke<void>("javis_ask_clear_token");
export const javisBrainSave = (brainId: number | null, label: string, path: string) => invoke<number>("javis_ask_brain_save", { brainId, label, path });
export const javisBrainRemove = (brainId: number) => invoke<void>("javis_ask_brain_remove", { brainId });
export const javisBrainSetDefault = (brainId: number) => invoke<void>("javis_ask_brain_set_default", { brainId });
export const javisTestConnection = () => invoke<JavisTest>("javis_ask_test_connection");
export const javisStatus = () => invoke<JavisStatus>("javis_ask_status");
export const javisAcceptConsent = (kind: "text" | "docs", version: string = JAVIS_CONSENT_VERSION) => invoke<void>("javis_ask_accept_consent", { kind, version });
export const javisRevokeConsent = (kind: "text" | "docs") => invoke<void>("javis_ask_revoke_consent", { kind });
export const javisVerifyBrain = (brainId: number, verifyConsentAck: boolean) => invoke<JavisVerify>("javis_ask_verify_brain", { brainId, verifyConsentAck });
export const javisUseBrainAnyway = (brainId: number, serverPath: string) => invoke<void>("javis_ask_use_brain_anyway", { brainId, serverPath });

// ---------- Hanh dong nhanh tu cau hinh (US-160..US-165) ----------
export const CHIP_MAX = 8, CHIP_NAME_MAX = 24, CHIP_PROMPT_MAX = 1000, CHIP_EXPANDED_MAX = 1500, CHIP_WINDOW_MAX = 120;
export type ChipOrigin = "summary" | "explain" | "action_items" | "what_now";
/** `name` = ten da luu (null = theo chuoi giao dien cua `origin`); `prompt` = prompt hieu luc (da luu hoac mac dinh). */
export interface Chip { id: number; position: number; origin: ChipOrigin | null; name: string | null; prompt: string; prompt_is_default: boolean; window_minutes: number; can_reset: boolean }
export interface ChipsState { chips: Chip[]; max: number; my_name: string | null; reply_lang_mode: ReplyLangMode; reply_lang_fixed: string | null; latest_session_id: string | null }
export interface ChipInput { id: number | null; name: string; prompt: string; window_minutes: number }
export interface ChipIssue { code: string; names?: string[]; hint?: string; n?: number }
export interface ChipSegment { text: string; kind: "text" | "value" | "default" | "unknown" }
export interface ChipPreview { segments: ChipSegment[]; len: number; issues: ChipIssue[]; source: "sample" | "latest" }
export const CHIP_VARS = ["source_lang", "target_lang", "ui_lang", "session_lang_pair", "reply_lang", "reply_langs", "my_name", "speakers", "now", "recent_from", "recent_minutes"] as const;
export const chipsList = () => invoke<ChipsState>("ai_chips_list");
export const chipSave = (input: ChipInput, uiLang: string) => invoke<Chip>("ai_chip_save", { input, uiLang });
export const chipAddTemplate = (origin: "what_now", uiLang: string) => invoke<Chip>("ai_chip_add_template", { origin, uiLang });
export const chipDelete = (id: number) => invoke<void>("ai_chip_delete", { id });
export const chipMove = (id: number, delta: -1 | 1) => invoke<Chip[]>("ai_chip_move", { id, delta });
export const chipReset = (id: number) => invoke<Chip>("ai_chip_reset", { id });
export const chipsRestoreDefaults = () => invoke<Chip[]>("ai_chips_restore_defaults");
export const chipPreview = (prompt: string, windowMinutes: number, useLatest: boolean, uiLang: string) =>
  invoke<ChipPreview>("ai_chip_preview", { prompt, windowMinutes, useLatest, uiLang });
/** Ten hien cua chip: ten da luu, hoac chuoi giao dien theo nguon. `t` la ham dich (khoa `ask.chip.*`). */
export const chipLabel = (c: Pick<Chip, "name" | "origin">, t: (key: string) => string): string =>
  c.name ?? (c.origin ? t(CHIP_NAME_KEY[c.origin]) : "");
export const CHIP_NAME_KEY: Record<ChipOrigin, string> = {
  summary: "ask.chip.summary", explain: "ask.chip.explain", action_items: "ask.chip.todo", what_now: "ask.chip.what_now",
};
