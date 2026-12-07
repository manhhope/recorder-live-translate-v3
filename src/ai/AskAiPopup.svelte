<script lang="ts">
  // Popup noi "Hoi AI" (phuong an A, US-46). Noi dung mo hinh luon hien bang van ban thuan
  // (`{...}` cua Svelte), KHONG dung {@html}; sanitizer o Rust da bo the va lien ket nguy hiem.
  import { onDestroy, onMount, tick, untrack } from "svelte";
  import { _, locale } from "svelte-i18n";
  import { contentLocale, type Locale } from "../i18n/format.ts";
  import Icon from "../lib/Icon.svelte";
  import { pushLayer } from "../lib/layers.svelte.ts";
  import * as api from "./api.ts";
  import MinutesCard from "./MinutesCard.svelte";
  import ImageTray from "./ImageTray.svelte";
  import DocTray, { type PendingDoc, type WaitingDoc } from "./DocTray.svelte";
  import DocLibrary from "./DocLibrary.svelte";
  import DocPreview from "./DocPreview.svelte";
  import SesPicker, { type PickInfo } from "./SesPicker.svelte";
  import SesTray, { type TrayItem } from "./SesTray.svelte";
  import SesPreview from "./SesPreview.svelte";
  import { anyPartial, contextIsBig, diffSelection, isLocalProvider, pendingLabel, sesOfLabel, sesSentList } from "./ses-ui.ts";
  import { splitCitations } from "./citations.ts";
  import { fmtMb, upsertDoc } from "./doc-ui.ts";
  import JavisSheets from "./JavisSheets.svelte";
  import { minutesGate, providerReady } from "./minutes-gate.ts";
  import { brainWarn, javisErrKey, javisRetryAllowed, jvConfigured, jvNeedsConsent, jvNeedsSetup, JV_LINE_START, nextLine, parseBrainCheck, verifyFirstNeeded, type BrainCheckInfo, type JvLine } from "./javis-ui.ts";
  import type { AiSettings, Chip, Conversation, Message, Provider } from "./api.ts";

  // `summary` (nut Tom tat o man chi tiet, US-63): true thi hien the Tom tat thay cho cuoc chat.
  // `floating`: dang la cua so Hoi AI noi (ADR-22): hang tieu de keo duoc (data-tauri-drag-region), lap day khung cha; thu nho chi hien khi cha truyen `onMinimize`.
  // `busy` co the bind de nut noi hien vong quay khi popup dong ma van dang tra loi. `focusSeq` tang -> dua con tro vao o nhap.
  let { sessionId, onOpenSettings = () => {}, onClose = () => {}, onMinimize, floating = false, busy = $bindable(false), focusSeq = 0, summary = $bindable(false) }: {
    sessionId: string; onOpenSettings?: () => void; onClose?: () => void; onMinimize?: () => void; floating?: boolean; busy?: boolean; focusSeq?: number; summary?: boolean;
  } = $props();

  const MAX = 1000;

  // Phien dang HIEN trong popup. `sessionId` (dich moi) co the doi khi popup mo lai o ngu canh khac; popup KHONG dung lai,
  // nen ban nhap (`input`) giu nguyen va cau tra loi dang chay khong mat. Dang tra loi thi cho xong roi moi doi phien.
  let active = $state(untrack(() => sessionId));
  const switching = $derived(sessionId !== active);

  let settings = $state<AiSettings | null>(null);
  let convs = $state<Conversation[]>([]);
  let convId = $state<number | null>(null);
  let msgs = $state<Message[]>([]);
  let provider = $state<Provider | null>(null);
  let input = $state("");
  // Hoi AI qua Javis (ADR-25). Javis KHONG nam trong `settings.providers`: `useJv` = dang chon Javis; `provider` van la nha cung cap thuong de quay lai.
  // Cua so nay chi goi 4 lenh Javis (D-4): javisStatus, javisAcceptConsent, javisVerifyBrain, javisUseBrainAnyway. Khong lenh nao tra token hay cau hinh.
  let useJv = $state(false);
  let jv = $state<api.JavisStatus | null>(null);
  let jvLine = $state<JvLine | null>(null);
  // Ket qua kiem brain cua tung cau tra loi: chi giu trong bo nho cua phien popup nay (khong luu vao lich su).
  let jvChecks = $state<Record<number, BrainCheckInfo>>({});
  let jvAdopted = $state<number[]>([]);
  let jvDlg = $state(false);
  let jvVerifying = $state(false);
  let jvVerify = $state<{ state: "verified" | "mismatch" | "unconfirmed"; path: string | null } | null>(null);
  let jvSendAnyway = $state(false);
  let jvFirst = $state<number | "text" | null>(null);
  // Mot popover mo mot luc (bang doi chat, (i), danh sach tai lieu, menu kep giay); moi cai la mot lop Esc.
  type Pop = "hist" | "info" | "tray" | "attach" | "ses" | "more";
  let pop = $state<Pop | null>(null);
  let confirmClear = $state(false);
  let toast = $state(false);
  let toastTimer: ReturnType<typeof setTimeout> | undefined;
  // Bam kep giay lan dau khi nha cung cap chua dong y gui tai lieu: tam dong y hien ngay (truoc menu / hop chon tep).
  let docAsk = $state(false);
  let errCode = $state<string | null>(null);
  let riskAck = $state(false);
  let scroller: HTMLElement | undefined = $state();
  let taEl: HTMLTextAreaElement | undefined = $state();
  let rootEl: HTMLElement | undefined = $state();

  // Anh dan vao (ADR-22 phan 3). `imgs` = anh trong khay (byte o lai trong RAM cua Rust, o day chi con anh thu nho);
  // `imgPrep` = so anh dang chuan bi; `imgNote` = thong bao tam (loi hoac "da thu nho"); `imgAsk` = hop dong y gui anh dang mo.
  let imgs = $state<api.ImageAdded[]>([]);
  let imgPrep = $state(0);
  let imgNote = $state<{ key: string; values?: Record<string, string | number>; info?: boolean } | null>(null);
  let imgAsk = $state(false);

  // Tai lieu (ADR-21). `docs` = khay (dang gan vao cuoc chat, hoac cho gan khi chua co cuoc chat); `pend` = dong dang chuyen doi / loi.
  let docs = $state<api.DocumentDto[]>([]);
  let pend = $state<PendingDoc[]>([]);
  let pendSeq = 0;
  let libOpen = $state(false);
  let libCount = $state(0);
  let dragging = $state(false);
  let preview = $state<{ id: number; name: string; anchor: string | null } | null>(null);
  let fileEl: HTMLInputElement | undefined = $state();

  // Session phu (ADR-24). `ses` = khay (da gan vao cuoc chat, hoac cho gan khi chua co cuoc chat; nhan S2..S4 theo thu tu gan).
  // `sesOpen` = bo chon dang mo; `sesWait` = lua chon dang CHO dong y gui session; `sesPrev` = xem truoc chi doc.
  let ses = $state<TrayItem[]>([]);
  let sesOpen = $state(false);
  let sesWait = $state<{ sel: string[]; info: Record<string, PickInfo> } | null>(null);
  let sesPrev = $state<{ id: string; name: string; time: string | null } | null>(null);
  let sesLineEl: HTMLButtonElement | undefined = $state();
  // Viec dinh kem dang CHO dong y gui tai lieu (nha cung cap chua dong y): hop dong y hien ngay, bam Dong y thi lam tiep.
  let waitFiles = $state<File[]>([]);
  let waitLib = $state<api.DocumentDto | null>(null);
  let consentEl: HTMLElement | undefined = $state();
  let histBtn: HTMLButtonElement | undefined = $state();
  let clipEl: HTMLButtonElement | undefined = $state();
  let infoEl: HTMLButtonElement | undefined = $state();
  let lineEl: HTMLButtonElement | undefined = $state();
  let menuEl: HTMLElement | undefined = $state();
  // Hanh dong nhanh (US-160): danh sach do nguoi dung cau hinh, doc tu kho moi lan mo va moi lan cua so duoc chu y.
  let chips = $state<Chip[]>([]);
  let chipsW = $state(0);
  let chipW = $state<number[]>([]);
  let moreEl: HTMLButtonElement | undefined = $state();
  let measureEl: HTMLElement | undefined = $state();
  const chipName = (c: Chip) => api.chipLabel(c, k => $_(k));
  async function loadChips() { chips = await api.chipsList().then(r => r.chips).catch(() => chips); }
  // Mot hang 24px: pill vua hang thi hien, du thi vao menu "Them" (chieu rong do tu ban sao an, khong phu thuoc phong chu).
  const MORE_W = 76, INFO_W = 34, GAP = 6;
  const shown = $derived.by(() => {
    if (chipW.length !== chips.length || chipsW <= 0) return chips.length;
    const room = chipsW - (lineShown ? 0 : INFO_W);
    let used = 0, n = 0;
    for (const w of chipW) { if (used + w + (n ? GAP : 0) > room) break; used += w + (n ? GAP : 0); n++; }
    if (n === chips.length) return n;
    n = 0; used = 0;
    for (const w of chipW) { if (used + w + (n ? GAP : 0) + GAP + MORE_W > room) break; used += w + (n ? GAP : 0); n++; }
    return n;
  });
  $effect(() => { void chips; void $locale; void tick().then(() => { chipW = Array.from(measureEl?.children ?? [], el => Math.ceil((el as HTMLElement).getBoundingClientRect().width)); }); });
  let cancelEl: HTMLButtonElement | undefined = $state();

  // Esc dong LOP TREN CUNG truoc (xac nhan xoa, tam dong y tai lieu, popover/menu), Esc cuoi moi dong popup (ADR-19 R-P4).
  // Esc di qua `pushLayer` (bat o cap window) nen khong qua nut: tra tieu diem ve nut mo ra no ngay trong ham dong.
  const popTrigger = (p: Pop) => ({ hist: histBtn, info: infoEl, tray: lineEl, attach: clipEl, ses: sesLineEl, more: moreEl })[p];
  function closePop(focus = true) {
    const p = pop;
    pop = null;
    if (focus && p) void tick().then(() => popTrigger(p)?.focus());
  }
  $effect(() => { if (pop) return pushLayer("ask-pop-" + pop, () => closePop()); });
  $effect(() => { if (confirmClear) return pushLayer("ask-clear-confirm", () => { confirmClear = false; void tick().then(() => histBtn?.focus()); }); });
  // Bam ra ngoai popover (nhung van trong popup) thi dong; bam nut mo ra no thi de nut tu bat/tat.
  function onRootDown(e: PointerEvent) {
    if (!pop) return;
    const zone = (e.target as Element | null)?.closest?.("[data-pop-zone]")?.getAttribute("data-pop-zone");
    if (zone !== pop) pop = null;
  }
  $effect(() => { if (pop === "ses" && ses.length === 0) pop = null; });
  $effect(() => { if (pop === "tray" && docs.length + pend.filter(p => !p.errKey).length === 0) pop = null; });
  // Mo popup: dua con tro vao o nhap. Cho den khi cai dat nap xong (o nhap bi khoa luc chua biet co khoa/dong y hay chua);
  // neu o nhap van bi khoa thi dua vao nut dau tien con dung duoc.
  let wantFocus = false;
  $effect(() => { if (focusSeq) { wantFocus = true; void tick().then(tryFocus); } });
  $effect(() => { void settings; void ready; void needConsent; if (wantFocus) void tick().then(tryFocus); });
  function tryFocus() {
    if (!wantFocus || !settings) return;
    wantFocus = false;
    if (taEl && !taEl.disabled) taEl.focus();
    else rootEl?.querySelector<HTMLElement>("button:not([disabled]), select:not([disabled])")?.focus();
  }

  const pname = $derived(useJv ? $_("ask.jv.name") : provider ? $_(api.providerLabelKey(provider)) : "");
  const cli = $derived(!useJv && api.isCli(provider));

  const cur = $derived(settings?.providers.find(p => p.provider === provider) ?? null);
  // Endpoint tuong thich co khoa tuy chon: san sang khi da co ten model (AC-57.3, AC-57.5).
  const ready = $derived(useJv ? jvConfigured(jv) : providerReady(cur));
  // Bien ban luon chay bang nha cung cap THUONG (`provider`), ke ca khi o chon dang la Javis: dieu kien chay khong doc `ready`/`needConsent` o tren (la cua Javis luc do).
  const minGate = $derived(minutesGate({ useJavis: useJv, provider: cur }));
  const needConsent = $derived(useJv ? jvNeedsConsent(jv) : ready && !!cur && !cur.consented);
  // Dong y gui TAI LIEU rieng theo nha cung cap (Ollama/compat tren may nay khong can). Chi hoi khi that su co tai lieu.
  const needDocConsent = $derived(!useJv && ready && !!cur && !cur.doc_consented && (docs.length > 0 || waitFiles.length > 0 || waitLib !== null || docAsk));
  const waiting = $derived(waitFiles.length > 0 || waitLib !== null);
  // Dong y gui SESSION khac rieng theo nha cung cap (Ollama/compat loopback khong can). Hoi khi co session phu gan san hoac dang cho gan.
  const sesLocal = $derived(isLocalProvider(cur));
  const needSesConsent = $derived(!useJv && ready && !!cur && !cur.ses_consented && (ses.length > 0 || sesWait !== null));
  const sesNames = $derived(sesWait ? sesWait.sel.map(id => sesWait!.info[id]?.title ?? "").filter(Boolean) : ses.map(s => s.title));
  const sesStrip = $derived(sesLocal ? $_("ask.ses.strip.local") : $_("ask.ses.strip", { values: { provider: pname, list: sesSentList(ses) } }));
  /** Tong ky tu uoc tinh: phien chinh + phien phu + tai lieu theo NGAN SACH da cai (tran tren, khong do bang tay). */
  const bigContext = $derived(!!settings && contextIsBig(settings.context_max_chars + (ses.length ? settings.ses_context_max_chars : 0) + (docs.length ? settings.doc_context_max_chars : 0)));
  /** Nha cung cap dang chon chua dong y gui tai lieu: phai hoi TRUOC khi goi nhap/gan (Rust tu choi gan khi chua dong y). */
  const docConsentMissing = () => ready && !!cur && !cur.doc_consented;
  const converting = $derived(pend.some(p => !p.errKey));
  const docFull = $derived(docs.length + pend.filter(p => !p.errKey).length >= api.DOC_MAX_PER_CHAT);
  // Anh: nha cung cap khong doc duoc anh -> chan Gui va bao ro (khong bao gio bo anh roi gui chu); chua dong y gui anh -> hoi truoc khi gui.
  const imgNoVision = $derived(imgs.length > 0 && (useJv || (!!cur && !cur.accepts_images)));
  // Javis chi nhan chu: tai lieu va session phu dang nam trong khay thi chan Gui va noi ro (khong bao gio lang le bo di).
  const jvAttachBlock = $derived(useJv && (docs.length > 0 || ses.length > 0));
  const imgFull = $derived(imgs.length + imgPrep >= api.IMG_MAX);
  const imgMsg = $derived<{ key: string; values?: Record<string, string | number>; info?: boolean } | null>(
    imgNote ?? (useJv && imgs.length > 0 ? { key: "ask.jv.no_images" } : jvAttachBlock ? { key: "ask.jv.no_files" }
      : imgNoVision ? { key: api.imgErrKey("provider_no_vision", provider), values: { provider: pname } }
      : imgs.length > 0 && !input.trim() ? { key: "ask.img.need_text" } : null));
  const imgConsentTitle = $derived($_("ask.img.consent_title", { values: { provider: pname } }));
  const imgConsentBody = $derived($_("ask.img.consent_body", { values: { provider: pname } }));
  const blocked = $derived(busy || !ready || needConsent || needDocConsent || needSesConsent || converting || imgPrep > 0 || imgNoVision || imgAsk || jvAttachBlock);
  const canClear = $derived(!busy && convId !== null && msgs.length > 0);
  const sname = $derived(useJv ? $_("ask.jv.name") : !provider ? $_("ask.model.none") : provider === "codex_cli" ? $_("ask.model.short.codex") : provider === "claude_cli" ? $_("ask.model.short.claude") : $_(api.providerLabelKey(provider)));
  // Chip nha cung cap: ho phach = dang nhap CLI, xanh = san sang, do = thieu khoa. Khong chi dung mau: ten day du nam trong tooltip va danh sach chon.
  const dot = $derived(useJv ? (jvNeedsSetup(jv) || !jv ? "warn" : "ok") : cli ? "warn" : ready ? "ok" : "err");
  const infoTodo = $derived(cli && needConsent);
  const infoName = $derived($_("ask.info") + (infoTodo ? ": " + $_("ask.info.todo") : ""));
  const waitInfo = $derived<WaitingDoc | null>(waiting ? { name: waitFiles[0]?.name ?? waitLib?.display_name ?? "", n: waitFiles.length + (waitLib ? 1 : 0) } : null);
  const lineShown = $derived(docs.length + pend.filter(p => !p.errKey).length + (waitInfo?.n ?? 0) > 0);
  // Noi dung AI tao ra (tom tat, bien ban) chi co en va pt-PT: giao dien tieng Viet dung tam en. Bien %ui_lang% cua cau hoi theo dung ngon ngu giao dien.
  const lang = $derived(contentLocale($locale));
  const uiLang = $derived(($locale as Locale) ?? "en");
  const lastFailed = $derived(msgs.length > 0 && msgs[msgs.length - 1].role === "assistant" && msgs[msgs.length - 1].status === "failed" ? msgs[msgs.length - 1] : null);

  const consentTitle = $derived(cli ? $_(api.cliKey("ai.consent.cli.title", provider)) : $_("ai.consent.title", { values: { provider: pname } }));
  const consentBody = $derived(cli ? $_(api.cliKey("ai.consent.cli.body", provider)) : $_("ai.consent.body", { values: { provider: pname } }));
  const docConsentTitle = $derived($_("ai.consent.doc.title", { values: { provider: pname } }));
  const docConsentBody = $derived(cli ? $_("ai.consent.doc.cli.body") : $_("ai.consent.doc.body", { values: { provider: pname } }));
  /** Nha cung cap doc duoc anh khong: Gemini/OpenAI co; Ollama/tuong thich tuy model; con lai theo backend. */
  const capKey = (p: api.ProviderSettings) => !p.accepts_images ? "ask.img.capability_no" : p.provider === "ollama" || p.provider === "compat" ? "ask.img.capability_unknown" : "ask.img.capability_yes";
  function optLabel(p: api.ProviderSettings): string {
    const n = $_(api.providerLabelKey(p.provider)) + (imgs.length > 0 ? " · " + $_(capKey(p)) : "");
    if (api.isCli(p.provider)) return "⚠ " + n;
    if (p.provider === "compat") return p.model_name.trim() ? n : n + " · " + $_("ask.model.nomodel");
    return p.has_key ? n : n + " · " + $_("ask.model.nokey");
  }

  const refreshJv = async () => { jv = await api.javisStatus().catch(() => null); };
  /** Doi nha cung cap: Javis la mot nhom rieng. Doi nhom giua chung mot cuoc chat thi bat dau cuoc chat moi (cuoc chat thuoc ve mot nhom). */
  function onProv(e: Event) {
    const v = (e.currentTarget as HTMLSelectElement).value;
    const toJv = v === "javis";
    if (toJv !== useJv && convId !== null) newChat();
    jvVerify = null; jvFirst = null; errCode = null;
    if (toJv) { useJv = true; void refreshJv(); } else { useJv = false; provider = v as Provider; }
  }
  /** Huy hop dong y Javis: quay lai nha cung cap thuong (neu khong thi hop dong y se hien lai ngay). */
  function leaveJv() { useJv = false; void tick().then(() => taEl?.focus()); }
  async function agreeJv() {
    try { await api.javisAcceptConsent("text"); } catch (e) { errCode = String(e); return; }
    await refreshJv();
    void tick().then(() => taEl?.focus());
  }
  async function doVerify() {
    const id = jv?.default_brain_id;
    if (id == null || jvVerifying) return;
    jvVerifying = true;
    try {
      const r = await api.javisVerifyBrain(id, true);
      jvDlg = false;
      jvVerify = { state: r.state, path: r.reported };
      await refreshJv();
      const pending = jvFirst;
      jvFirst = null;
      if (r.state === "verified" && pending) startAsk(pending === "text" ? null : (chips.find(c => c.id === pending) ?? null));
    } catch (e) { jvDlg = false; jvFirst = null; errCode = String(e); }
    finally { jvVerifying = false; }
  }
  /** "Dung brain nay": nhan duong may chu bao la brain that (luu lai, danh dau da xac minh). Chua gui lai gi. */
  async function useBrain(path: string, msgId?: number) {
    const id = jv?.default_brain_id;
    if (id == null) return;
    try {
      await api.javisUseBrainAnyway(id, path);
      if (msgId !== undefined) jvAdopted = [...jvAdopted, msgId];
      jvVerify = null;
      await refreshJv();
    } catch (e) { errCode = String(e); }
  }
  function sendAnyway() {
    const f = jvFirst;
    jvSendAnyway = true; jvFirst = null;
    if (f) startAsk(f === "text" ? null : (chips.find(c => c.id === f) ?? null));
  }
  const jvWork = (m: Message) => useJv && m.role === "assistant" && m.status === "streaming";
  const retryOk = (m: Message) => !useJv || javisRetryAllowed(m.error_code) || (m.error_code === "javis_wrong_brain" && jvAdopted.includes(m.message_id));

  async function reload() {
    settings = await api.getSettings();
    void refreshJv();
    if (!provider) provider = settings.default_provider ?? settings.providers.find(p => p.has_key && !api.isCli(p.provider))?.provider ?? null;
    const sid = active;
    const list = await api.listConversations(sid);
    if (sid !== active) return; // doi phien giua luc nap: bo ket qua cu
    convs = list;
    if (convId === null && convs.length) await open(convs[0].conversation_id);
  }
  /** Chuyen sang phien moi: bo cuoc tro chuyen cu, nap lai cua phien moi, GIU ban nhap. */
  function switchSession(next: string) {
    active = next;
    convId = null; msgs = []; convs = []; pop = null; errCode = null; ses = []; sesPrev = null; sesWait = null;
    reload().catch(e => (errCode = String(e)));
  }
  $effect(() => { const want = sessionId; if (want !== untrack(() => active) && !busy) untrack(() => switchSession(want)); });
  async function open(id: number) {
    useJv = convs.find(c => c.conversation_id === id)?.provider === "javis";
    jvVerify = null; jvFirst = null;
    convId = id; pop = null; errCode = null; pend = []; preview = null;
    // B-2a: doi phien (hoac mo cuoc khac) giua cac lan await thi bo ket qua cu, khong ghi de khay cua phien moi.
    const sid = active;
    const stale = () => sid !== active || convId !== id;
    const m = await api.listMessages(id);
    if (stale()) return;
    msgs = m;
    const d = await api.docListAttached(id).catch(() => []);
    if (stale()) return;
    docs = d;
    const s = await loadSes(id);
    if (stale()) return;
    ses = s;
    sesPrev = null;
    await scrollDown();
  }
  async function scrollDown() { await tick(); scroller?.scrollTo({ top: scroller.scrollHeight }); }
  function newChat() { convId = null; msgs = []; docs = []; pend = []; ses = []; sesPrev = null; preview = null; pop = null; errCode = null; void tick().then(() => taEl?.focus()); }

  const toItem = (a: api.AttachedSession): TrayItem => ({ session_id: a.session_id, title: a.title, started_at: a.started_at, label: a.label, live: a.live });
  const loadSes = (id: number) => api.sesListAttached(id).then(l => l.map(toItem)).catch(() => []);

  function patch(u: api.StreamUpdate) {
    // Javis (ADR-25): `status` THAY dong dang hien, `still_working` doi sang hop "Van dang xu ly", `brain_check` ghi ket qua kiem brain. Khong gi trong so nay noi them chu.
    if (u.kind === "status" || u.kind === "still_working") { jvLine = nextLine(jvLine ?? JV_LINE_START, u); scrollDown(); return; }
    const bc = parseBrainCheck(u);
    if (bc) { jvChecks = { ...jvChecks, [u.assistant_message_id]: bc }; return; }
    const i = msgs.findIndex(m => m.message_id === u.assistant_message_id);
    if (i >= 0) msgs[i] = { ...msgs[i], content: u.text, status: "streaming" };
    scrollDown();
  }

  /** Chuoi loi co bien (nha cung cap, so anh toi da) de cac ma `image_*` / `provider_no_vision` khong hien `{provider}` tho. */
  const errText = (code: string | null | undefined) => {
    const jk = useJv ? javisErrKey(code) : null;
    return jk ? $_(jk) : $_(api.imgErrKey(code, provider), { values: { provider: pname, max: api.IMG_MAX, size: "" } });
  };

  async function run(job: (onUpdate: (u: api.StreamUpdate) => void) => Promise<api.AskOutcome>, optimistic: Message[], sentImgs: number[] = []) {
    if (busy) return;
    busy = true; errCode = null;
    if (useJv) jvLine = JV_LINE_START;
    const before = msgs;
    msgs = [...msgs, ...optimistic];
    scrollDown();
    try {
      const out = await job(patch);
      // Tin da duoc tao: anh gan vao tin do (Thu lai dung lai o phia Rust), khay trong.
      if (sentImgs.length) imgs = imgs.filter(i => !sentImgs.includes(i.image_id));
      convId = out.conversation_id;
      msgs = await api.listMessages(out.conversation_id);
      convs = await api.listConversations(active);
      ses = await loadSes(out.conversation_id);
    } catch (e) {
      msgs = before; errCode = String(e);
      // Anh het han (da bi go o phia Rust): bo khoi khay de nguoi dung dan lai. Chua dong y gui anh: hoi, khong hien nhu loi.
      if (errCode === "image_expired") imgs = [];
      if (errCode === "image_consent_required") { imgAsk = true; errCode = null; }
      if (errCode?.startsWith("ses_")) {
        // Session bi xoa / rong / chua dong y: nap lai khay va cai dat de giao dien khop voi lop loi.
        settings = await api.getSettings().catch(() => settings);
        if (convId !== null) ses = await loadSes(convId);
        if (errCode === "ses_consent_required" && needSesConsent) errCode = null;
      }
      if (convId !== null) {
        msgs = await api.listMessages(convId).catch(() => before);
        if (String(e).startsWith("doc_")) docs = await api.docListAttached(convId).catch(() => docs);
      }
    } finally { busy = false; jvLine = null; scrollDown(); }
  }

  function startAsk(chip: Chip | null) {
    const text = chip ? null : input.trim();
    if (!chip && !text) return;
    // Brain chua xac minh: hoi MOT lan "Xac minh truoc / Van gui" (khong gui gi cho den khi chon).
    if (useJv && verifyFirstNeeded(jv?.default_brain_state, jvSendAnyway)) { jvFirst = chip ? chip.id : "text"; return; }
    jvFirst = null; jvVerify = null;
    const ids = chip ? [] : imgs.map(i => i.image_id);
    if (ids.length && cur && !cur.image_consented) { imgAsk = true; return; }
    const stubUser: Message = { message_id: -1, conversation_id: convId ?? -1, role: "user", reply_to_message_id: null, chip_kind: chip ? (chip.origin ?? "custom") : null, chip_label: chip ? chipName(chip) : null, content: chip ? chipName(chip) : text!, status: "completed", model_name: null, error_code: null, context_truncated: null, context_doc_truncated: null, docs_used: [], doc_refs: [], image_count: ids.length, sessions_used: [], ses_refs: [] };
    const stubAi: Message = { ...stubUser, message_id: -2, role: "assistant", content: "", status: "streaming", chip_kind: null };
    const params: api.AskParams = { session_id: active, conversation_id: convId, text, chip_id: chip ? chip.id : null, provider: useJv ? "javis" : provider, ui_lang: uiLang, attach_document_ids: docs.map(d => d.document_id), attach_image_ids: ids, attach_session_ids: ses.map(s => s.session_id) };
    if (!chip) input = "";
    stubAi.message_id = -2;
    imgNote = null;
    run(onUpdate => api.ask(params, onUpdate), [stubUser, stubAi], ids);
  }
  function doRetry() {
    if (!lastFailed) return;
    const id = lastFailed.message_id;
    const i = msgs.findIndex(m => m.message_id === id);
    if (i >= 0) msgs[i] = { ...msgs[i], content: "", status: "streaming", error_code: null };
    run(onUpdate => api.retry(id, useJv ? "javis" : provider, onUpdate), []);
  }
  /** "Clear chat history" nam trong bang dong ho: hoi lai truoc khi xoa (chi xoa cuoc chat dang mo). */
  function askClear() {
    if (!canClear) return;
    pop = null;
    confirmClear = true;
    void tick().then(() => cancelEl?.focus());
  }
  async function doClear() {
    if (convId === null) { confirmClear = false; return; }
    try {
      await api.clearHistory(convId);
      msgs = []; errCode = null; toast = true;
      clearTimeout(toastTimer);
      toastTimer = setTimeout(() => (toast = false), 4000);
    } catch (e) { errCode = String(e); }
    confirmClear = false;
    void tick().then(() => histBtn?.focus());
  }
  /** Tab xoay vong giua Huy va Xoa trong hop xac nhan. */
  function trapConfirm(e: KeyboardEvent) {
    if (e.key !== "Tab") return;
    const bs = Array.from((e.currentTarget as HTMLElement).querySelectorAll<HTMLElement>("button"));
    const f = bs[0], l = bs[bs.length - 1];
    if (e.shiftKey && document.activeElement === f) { e.preventDefault(); l.focus(); }
    else if (!e.shiftKey && document.activeElement === l) { e.preventDefault(); f.focus(); }
  }
  async function agreeDocs() {
    if (!provider || (cli && !riskAck)) return;
    await api.docAcceptConsent(provider);
    riskAck = false;
    settings = await api.getSettings();
    // Lam tiep viec dinh kem da bam truoc do (khong bat chu bam lai).
    const files = waitFiles, lib = waitLib;
    const thenMenu = docAsk && !files.length && !lib;
    docAsk = false; waitFiles = []; waitLib = null;
    if (files.length) await addFiles(files);
    if (lib) { try { await addFromLibrary(lib); } catch (e) { errCode = String(e); } }
    if (thenMenu) void openAttach();
  }
  /** Huy tam dong y (nut Huy hoac Esc): bo viec dinh kem dang cho, tra tieu diem ve kep giay. */
  function cancelWaiting() { waitFiles = []; waitLib = null; docAsk = false; riskAck = false; void tick().then(() => clipEl?.focus()); }
  // Tam dong y tai lieu co the huy (Esc) khi la do nguoi dung vua bam kep giay / tha tep; con tai lieu da gan san thi phai tra loi.
  $effect(() => { if (needDocConsent && (waiting || docAsk)) return pushLayer("ask-doc-consent", cancelWaiting); });
  // Hop dong y moi hien: dua tieu diem vao do de nguoi dung thay va bam duoc ngay (ke ca cua so nho).
  $effect(() => { if (needDocConsent) void tick().then(() => { consentEl?.scrollIntoView?.({ block: "nearest" }); consentEl?.querySelector<HTMLElement>("input, button:not([disabled])")?.focus(); }); });
  // ---- Session phu: chon, gan, go, dong y ----
  const sesConsentMissing = () => ready && !!cur && !cur.ses_consented;
  /** Bo chon xac nhan MOT lan: dong y truoc (neu thieu) roi ap them/go cung luc. */
  function sesChoose(sel: string[], info: Record<string, PickInfo>) {
    sesOpen = false;
    if (sesConsentMissing() && diffSelection(ses.map(s => s.session_id), sel).add.length > 0) { sesWait = { sel, info }; return; }
    void sesCommit(sel, info);
  }
  async function sesCommit(sel: string[], info: Record<string, PickInfo>) {
    const d = diffSelection(ses.map(s => s.session_id), sel);
    errCode = null;
    try {
      if (convId !== null) {
        const r = await api.sesApply(convId, d.add, d.remove);
        ses = r.attached.map(toItem);
        const bad = r.results.find(x => x.status !== "ok");
        if (bad) errCode = bad.status.startsWith("ses_") ? bad.status : "ses_" + bad.status;
      } else {
        const keep = ses.filter(s => sel.includes(s.session_id));
        const add = d.add.map(id => ({ session_id: id, title: info[id]?.title ?? "", started_at: info[id]?.started_at ?? "", label: "", live: info[id]?.live ?? false }));
        ses = [...keep, ...add].map((s, i) => ({ ...s, label: pendingLabel(i) }));
      }
    } catch (e) { errCode = String(e); }
    void tick().then(() => clipEl?.focus());
  }
  async function agreeSes() {
    if (!provider || (cli && !riskAck)) return;
    try { await api.sesAcceptConsent(provider); } catch (e) { errCode = String(e); return; }
    riskAck = false;
    settings = await api.getSettings();
    const w = sesWait; sesWait = null;
    if (w) await sesCommit(w.sel, w.info);
  }
  /** Huy tam dong y session (nut Huy hoac Esc): khong gan gi, khong gui gi. */
  function cancelSesWait() { sesWait = null; riskAck = false; void tick().then(() => clipEl?.focus()); }
  $effect(() => { if (needSesConsent && sesWait) return pushLayer("ask-ses-consent", cancelSesWait); });
  $effect(() => { if (needSesConsent) void tick().then(() => { consentEl?.scrollIntoView?.({ block: "nearest" }); consentEl?.querySelector<HTMLElement>("input, button:not([disabled])")?.focus(); }); });
  async function removeSes(id: string): Promise<boolean> {
    try {
      if (convId !== null) ses = (await api.sesApply(convId, [], [id])).attached.map(toItem);
      else ses = ses.filter(s => s.session_id !== id).map((s, i) => ({ ...s, label: pendingLabel(i) }));
      return true;
    } catch (e) { errCode = String(e); return false; }
  }
  /** Bam chip `[S2 00:12:30]`: xem truoc chi doc trong popup (khong dieu huong khoi man dang xem). */
  function openSesCite(m: Message, n: number, time: string) {
    const u = sesOfLabel(m, n);
    if (u?.session_id && m.conversation_id > 0) sesPrev = { id: u.session_id, name: u.session_name, time };
  }

  async function agreeImages() {
    if (!provider || (cli && !riskAck)) return;
    try { await api.imageAcceptConsent(provider); } catch (e) { errCode = String(e); return; }
    riskAck = false; imgAsk = false;
    settings = await api.getSettings();
    startAsk(null);
  }
  /** Huy hop dong y anh (nut Huy hoac Esc): anh van o trong khay, chua gui gi. */
  function cancelImgAsk() { imgAsk = false; riskAck = false; void tick().then(() => taEl?.focus()); }
  $effect(() => { if (imgAsk) return pushLayer("ask-img-consent", cancelImgAsk); });
  $effect(() => { if (imgAsk) void tick().then(() => { consentEl?.scrollIntoView?.({ block: "nearest" }); consentEl?.querySelector<HTMLElement>("input, button:not([disabled])")?.focus(); }); });
  $effect(() => { if (imgs.length === 0) imgAsk = false; });

  // ---- Anh dan vao: chi tu su kien `paste` cua o chat, khong quyen clipboard (ADR-22 QD-6) ----
  async function onPaste(e: ClipboardEvent) {
    const dt = e.clipboardData;
    // Javis chi nhan chu: dan anh thi bao ro, khong luu anh nao.
    if (useJv) { if (!dt?.getData("text/plain") && api.imagesFromClipboard(dt).length) { e.preventDefault(); imgNote = { key: "ask.jv.no_images" }; } return; }
    // Co chu thi giu hanh vi dan chu mac dinh (kem anh cung khong lam gi them); khong co anh PNG/JPEG hop le thi khong lam gi.
    if (dt?.getData("text/plain")) return;
    const files = api.imagesFromClipboard(dt);
    if (!files.length) return;
    e.preventDefault();
    imgNote = null;
    for (const f of files) {
      if (imgs.length + imgPrep >= api.IMG_MAX) { imgNote = { key: "ask.img.too_many", values: { max: api.IMG_MAX } }; return; }
      if (f.size > api.IMG_MAX_BYTES) { imgNote = { key: "ask.img.too_big", values: { size: fmtMb(f.size), max: fmtMb(api.IMG_MAX_BYTES) } }; continue; }
      imgPrep++;
      try {
        const a = await api.imageAdd(f);
        imgs = [...imgs, a];
        if (a.resized) imgNote = { key: "ask.img.shrunk", values: { w: a.width, h: a.height }, info: true };
      } catch (er) {
        const code = String(er);
        imgNote = { key: api.errKey(code, provider) === "ai.err.generic" ? "ask.img.err.generic" : api.errKey(code, provider), values: { max: api.IMG_MAX, size: fmtMb(f.size) } };
      } finally { imgPrep--; }
    }
  }
  async function removeImg(id: number) {
    try { await api.imageRemove(id); } catch { /* da khong con: bo khoi khay la du */ }
    imgs = imgs.filter(i => i.image_id !== id);
    imgNote = null;
    void tick().then(() => taEl?.focus());
  }

  async function agree() {
    if (!provider || (cli && !riskAck)) return;
    await api.acceptConsent(provider);
    riskAck = false;
    await reload();
  }
  // ---- Tai lieu: nhap, go, thu vien, xem truoc ----
  const pendErr = (code: string): string => api.errKey(code, provider);
  async function addFiles(files: File[]) {
    if (pop === "attach") pop = null;
    libOpen = false;
    if (docConsentMissing()) { waitFiles = [...waitFiles, ...files]; return; }
    for (let i = 0; i < files.length; i++) {
      const f = files[i];
      const key = ++pendSeq;
      if (docs.length + pend.filter(p => !p.errKey).length >= api.DOC_MAX_PER_CHAT) { pend = [...pend, { key, name: f.name, errKey: "ask.doc.err.max", errValues: { n: api.DOC_MAX_PER_CHAT } }]; continue; }
      if (!api.docFormatOfName(f.name)) { pend = [...pend, { key, name: f.name, errKey: "ask.doc.err.type" }]; continue; }
      if (f.size > api.DOC_MAX_FILE_BYTES) { pend = [...pend, { key, name: f.name, errKey: "ask.doc.err.size", errValues: { max: fmtMb(api.DOC_MAX_FILE_BYTES) } }]; continue; }
      pend = [...pend, { key, name: f.name, errKey: null }];
      try {
        const d = await api.docImport(f, convId);
        pend = pend.filter(p => p.key !== key);
        docs = upsertDoc(docs, d);
      } catch (e) {
        if (String(e) === "doc_consent_required" && docConsentMissing()) {
          // Backend van tu choi vi chua dong y (vd. cai dat doi): bo dong loi, hoi dong y roi thu lai tep nay va cac tep sau.
          pend = pend.filter(p => p.key !== key);
          waitFiles = [...waitFiles, ...files.slice(i)];
          return;
        }
        pend = pend.map(p => (p.key === key ? { ...p, errKey: pendErr(String(e)) } : p));
      }
    }
  }
  function onPick(e: Event) {
    const el = e.currentTarget as HTMLInputElement;
    const files = Array.from(el.files ?? []);
    el.value = "";
    void addFiles(files);
  }
  async function removeDoc(id: number): Promise<boolean> {
    if (convId !== null) { try { await api.docDetach(convId, id); } catch (e) { errCode = String(e); return false; } }
    docs = docs.filter(d => d.document_id !== id);
    return true;
  }
  async function addFromLibrary(d: api.DocumentDto) {
    // Thu vien phu kin popup (che hop dong y): dong thu vien de hop dong y hien ra, bam Dong y thi tu them tai lieu nay.
    const hold = () => { waitLib = d; libOpen = false; };
    if (docConsentMissing()) { hold(); return; }
    if (convId !== null) {
      try { await api.docAttach(convId, d.document_id); }
      catch (e) { if (String(e) === "doc_consent_required" && docConsentMissing()) { hold(); return; } throw e; }
    }
    docs = upsertDoc(docs, d);
  }
  /** Kep giay: lan dau chua dong y thi hien tam dong y NGAY (khong mo menu hay hop chon tep truoc); da dong y thi mo menu. */
  function clipClick() {
    if (pop === "attach") { closePop(); return; }
    if (useJv) { pop = "attach"; return; }
    if (docConsentMissing()) { pop = null; docAsk = true; return; }
    void openAttach();
  }
  async function openAttach() {
    pop = "attach";
    void api.docList().then(l => (libCount = l.length)).catch(() => {});
    await tick();
    menuEl?.querySelector<HTMLElement>('[role="menuitem"]:not([aria-disabled="true"])')?.focus();
  }
  function onMenuKey(e: KeyboardEvent) {
    const items = Array.from((e.currentTarget as HTMLElement).querySelectorAll<HTMLElement>('[role="menuitem"]:not([aria-disabled="true"])'));
    const i = items.indexOf(document.activeElement as HTMLElement);
    const go = (n: number) => { e.preventDefault(); items[(n + items.length) % items.length]?.focus(); };
    if (e.key === "ArrowDown") go(i + 1);
    else if (e.key === "ArrowUp") go(i - 1);
    else if (e.key === "Home") go(0);
    else if (e.key === "End") go(items.length - 1);
    else if (e.key === "Tab") pop = null;
  }
  async function openMore() {
    if (pop === "more") { closePop(); return; }
    pop = "more";
    await tick();
    menuEl?.querySelector<HTMLElement>('[role="menuitem"]')?.focus();
  }
  function onMoreKey(e: KeyboardEvent) { if (e.key === "ArrowUp" || e.key === "ArrowDown") { e.preventDefault(); void openMore(); } }
  function onClipKey(e: KeyboardEvent) {
    if (e.key === "ArrowDown" && pop !== "attach" && !useJv && !docConsentMissing() && ready) { e.preventDefault(); void openAttach(); }
  }
  const hasFiles = (e: DragEvent) => Array.from(e.dataTransfer?.types ?? []).includes("Files");
  function onDragOver(e: DragEvent) { if (summary || useJv || !hasFiles(e)) return; e.preventDefault(); dragging = true; }
  function onDragLeave(e: DragEvent) { if (!rootEl?.contains(e.relatedTarget as Node | null)) dragging = false; }
  function onDrop(e: DragEvent) {
    if (!hasFiles(e)) return;
    e.preventDefault(); dragging = false;
    if (useJv) { imgNote = { key: "ask.jv.no_files" }; return; }
    if (!summary) void addFiles(Array.from(e.dataTransfer?.files ?? []));
  }
  /** Bam chip `[D1 p.3]`: mo xem truoc o dung vi tri. `D<n>` la thu tu trong `docs_used` cua chinh tin nhan do. */
  function openCite(m: Message, doc: number, anchor: string | null) {
    const u = m.docs_used?.[doc - 1];
    if (u?.document_id != null) preview = { id: u.document_id, name: u.document_name, anchor };
  }
  const partial = (m: Message) => (m.docs_used ?? []).filter(u => u.chunks_total > u.chunks_used).slice(0, 3);

  function onKey(e: KeyboardEvent) {
    if (e.key === "Enter" && !e.shiftKey && !e.isComposing) { e.preventDefault(); startAsk(null); }
  }
  // Dau tich "da chep" chi o bong bong vua bam, ~1,5 giay roi tro lai icon.
  let copiedId = $state<number | null>(null);
  let copiedTimer: ReturnType<typeof setTimeout> | undefined;
  async function copy(id: number, t: string) {
    try { await navigator.clipboard.writeText(t); } catch { return; /* khong co quyen clipboard: khong bao da chep */ }
    copiedId = id;
    clearTimeout(copiedTimer);
    copiedTimer = setTimeout(() => (copiedId = null), 1500);
  }

  onDestroy(() => { clearTimeout(copiedTimer); clearTimeout(toastTimer); for (const i of imgs) void api.imageRemove(i.image_id).catch(() => {}); });
  // Cai dat Javis co the doi o cua so chinh trong luc popup dang mo: nap lai trang thai khi cua so duoc chu y.
  const onFocus = () => { void loadChips(); if (useJv) void refreshJv(); };
  onMount(() => { void loadChips(); reload().catch(e => (errCode = String(e))); window.addEventListener("focus", onFocus); return () => window.removeEventListener("focus", onFocus); });
</script>

{#snippet infoBtn()}
  <span class="iw" data-pop-zone="info">
    <button type="button" class="btn icon ghost ibtn" bind:this={infoEl} aria-expanded={pop === "info"} aria-controls="ask-info" aria-label={infoName} title={infoName} data-testid="ask-info" onclick={() => (pop = pop === "info" ? null : "info")}>
      <Icon name="info" />{#if infoTodo}<span class="nd" aria-hidden="true"></span>{/if}
    </button>
    {#if pop === "info"}
      <div class="pop info" id="ask-info" role="region" aria-label={$_("ask.info")} data-testid="ask-info-pop">
        <b>{pname}</b>
        {#if cli}<p class="ir w" data-testid="info-cli-risk"><Icon name="warn" /><span>{$_(api.cliKey("ask.cli.risk", provider))}</span></p>{/if}
        <p class="ir"><Icon name="info" /><span>{$_("ask.doc.privacy", { values: { provider: pname } })}</span></p>
      </div>
    {/if}
  </span>
{/snippet}

{#snippet provConsent()}
  <div class="sheet" role="alertdialog" aria-labelledby="ask-sheet-t" aria-describedby="ask-sheet-b">
    <b id="ask-sheet-t">{consentTitle}</b>
    <p id="ask-sheet-b">{consentBody}</p>
    {#if cli}<p class="risk" data-testid="cli-risk"><Icon name="warn" /> {$_(api.cliKey("ask.cli.risk", provider))}</p>{/if}
    {#if cli}<label class="ack"><input type="checkbox" bind:checked={riskAck} />{$_("ai.consent.cli.check")}</label>{/if}
    <div class="ba"><button type="button" class="btn sm primary" disabled={cli && !riskAck} onclick={agree}>{$_("ask.consent.ok")}</button></div>
  </div>
{/snippet}

<!-- svelte-ignore a11y_no_static_element_interactions -->
<section class="ask" class:flt={floating} class:dragging aria-label={$_("ask.input")} data-testid="ask-popup" bind:this={rootEl}
  ondragover={onDragOver} ondragleave={onDragLeave} ondrop={onDrop} onpointerdown={onRootDown}>
  {#if dragging}
    <div class="drop" aria-hidden="true"><Icon name="upload" /><b>{$_("ask.doc.drop.title")}</b><span>{$_("ask.doc.drop.hint")}</span></div>
  {/if}
  <!-- Mot hang tieu de: sao, chip nha cung cap, +, doi chat, thu nho, dong. Chu "Hoi AI" chi con la aria-label cua popup. -->
  <div class="hdr" data-tauri-drag-region={floating ? true : undefined}>
    <span class="logo" aria-hidden="true" data-tauri-drag-region={floating ? true : undefined}><Icon name="sparkle" /></span>
    <label class="pchip" class:dis={busy} title={pname || sname}>
      <span class="dot {dot}" aria-hidden="true"></span>
      <span class="pn">{sname}</span>
      <Icon name="chev" />
      <select aria-label={$_("ask.model.pick")} title={pname || sname} value={useJv ? "javis" : provider} onchange={onProv} disabled={busy} data-testid="ask-provider">
        {#if !provider && !useJv}<option value={null}>{$_("ask.model.none")}</option>{/if}
        {#each settings?.providers ?? [] as p (p.provider)}
          <option value={p.provider}>{optLabel(p)}</option>
        {/each}
        <option value="javis">{$_("ask.jv.name")} · {$_("ask.jv.runs_on")}</option>
      </select>
    </label>
    <span class="sp" data-tauri-drag-region={floating ? true : undefined}></span>
    <button type="button" class="btn icon ghost" aria-label={$_("ask.chat.new")} title={$_("ask.chat.new")} onclick={newChat} disabled={busy}><Icon name="plus" /></button>
    <button type="button" class="btn icon ghost" bind:this={histBtn} data-pop-zone="hist" aria-expanded={pop === "hist"} aria-controls="ask-hist" aria-label={`${$_("ask.list.title")} (${convs.length}/20)`} title={`${$_("ask.list.title")} (${convs.length}/20)`} onclick={() => (pop = pop === "hist" ? null : "hist")}><Icon name="clock" /></button>
    {#if floating && onMinimize}<button type="button" class="btn icon ghost" aria-label={$_("ask.pop.minimize")} title={$_("ask.pop.minimize")} onclick={() => onMinimize?.()}><Icon name="minus" /></button>{/if}
    <button type="button" class="btn icon ghost" aria-label={$_(floating ? "ask.pop.close" : "common.close")} title={$_(floating ? "ask.pop.close" : "common.close")} onclick={onClose}><Icon name="close" /></button>
  </div>

  {#if pop === "hist"}
    <div class="pop hist" id="ask-hist" role="group" aria-label={$_("ask.list.title")} data-pop-zone="hist">
      <div class="ph"><b>{$_("ask.list.title")}</b><span>{convs.length}/20</span></div>
      {#each convs as c (c.conversation_id)}
        <button type="button" class="it" aria-current={c.conversation_id === convId ? "true" : undefined} onclick={() => open(c.conversation_id)}>{c.title ?? $_("ask.chat.new")}</button>
      {/each}
      {#if convs.length >= 20}<p class="hint">{$_("ask.chat.max")}</p>{/if}
      <hr />
      <button type="button" class="mi destr" aria-disabled={!canClear} data-testid="ask-clear" onclick={askClear}><Icon name="trash" />{$_("ask.clear")}</button>
    </div>
  {/if}

  {#if switching}<p class="hint" role="status">{$_("ask.pop.switch.wait")}</p>{/if}

  {#if summary}
    <!-- Tom tat dung chung dong y nha cung cap: lan dau thi hien tam dong y ngay tren the (khong bi an trong che do Tom tat). -->
    {#if !useJv && needConsent && provider}<div class="sumc">{@render provConsent()}</div>{/if}
    <MinutesCard sessionId={active} {provider} {lang} canRun={minGate.canRun} notice={minGate.notice} providerName={provider ? $_(api.providerLabelKey(provider)) : ""} onBack={() => (summary = false)} />
  {:else}
  {#if useJv && jvConfigured(jv)}
    <div class="strip" data-testid="jv-strip">
      <div class="r"><span>{$_("ask.jv.runs_on")}</span></div>
      <div class="r"><span>{$_("ask.jv.slow")}</span>{#if jv?.default_brain_label}<span class="jchip mut" data-testid="jv-brain-chip"><Icon name="brain" />{$_("ask.jv.brain_chip", { values: { name: jv.default_brain_label } })}</span>{/if}</div>
    </div>
  {/if}
  {#if settings && !ready && !useJv}
    <div class="banner" role="status">
      <div><b>{$_("ask.nocfg.title")}</b><div class="hint">{$_("ask.nocfg.hint")}</div></div>
      <button type="button" class="btn sm" onclick={onOpenSettings}>{$_("ask.open.ai")}</button>
    </div>
  {/if}

  <div class="mid">
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <div class="log" role="log" tabindex="0" bind:this={scroller} aria-live="polite">
      {#if msgs.length === 0}
        {#if useJv}
          <div class="jvgreet" data-testid="jv-greet">
            <b>{$_("ask.jv.name")}</b>
            {#if jvNeedsSetup(jv)}
              <span>{$_("ask.jv.setup_needed")}</span>
              <div><button type="button" class="btn sm primary" data-testid="jv-open-settings" onclick={onOpenSettings}><Icon name="gear" />{$_("ask.jv.open_settings")}</button></div>
            {:else}
              <span>{$_("ask.jv.text_only")}</span><span>{$_("ask.jv.no_streaming")}</span>
            {/if}
          </div>
        {:else}<p class="hint greet">{$_("ask.greet")}<br />{$_("ask.doc.greet.hint")}</p>{/if}
      {/if}
      {#each msgs as m (m.message_id)}
        <div class="msg {m.role} {m.status}">
          {#if useJv && m.role === "assistant" && m.model_name === "javis" && m.status === "completed"}
            {@const chk = jvChecks[m.message_id]}
            <div class="meta" data-testid="jv-meta">
              <b>{$_("ask.jv.brand")}</b>
              {#if jv?.default_brain_label}<span>{jv.default_brain_label}</span>{/if}
              {#if jv?.agent}<span class="jchip" data-testid="jv-agent">{$_("ask.jv.agent_tag", { values: { slug: jv.agent } })}</span>{/if}
              {#if chk?.state === "match"}<span class="jchip ok" data-testid="jv-tag-ok"><Icon name="check" />{$_("ask.jv.brain_ok", { values: { name: jv?.default_brain_label ?? "" } })}</span>
              {:else if chk?.state === "mismatch"}<span class="jchip err"><Icon name="warn" />{$_("ask.jv.wrong_brain_tag")}</span>
              {:else if chk?.state === "unconfirmed"}<span class="jchip warn" data-testid="jv-tag-unconf"><Icon name="warn" />{$_("ask.jv.brain_unconfirmed_tag")}</span>{/if}
            </div>
          {/if}
          {#if jvWork(m) && jvLine}
            <div class="statbox" class:still={jvLine.phase === "still"} role="status" data-testid="jv-working">
              <div class="sl"><Icon name="spinner" /><span>
                {#if jvLine.phase === "sent"}{$_("ask.jv.sent")}
                {:else if jvLine.phase === "still"}<b>{$_("ask.jv.still_working")}</b>{#if jvLine.content}. {$_("ask.jv.status_line", { values: { content: jvLine.content } })}{/if}
                {:else}{$_("ask.jv.status_line", { values: { content: jvLine.content } })}{/if}
              </span></div>
              {#if jvLine.phase !== "sent"}<div class="cn">{$_("ask.jv.no_streaming")}</div>{/if}
              {#if jvLine.phase === "still"}<div class="ba"><button type="button" class="btn sm danger" data-testid="jv-cancel-wait" onclick={() => api.cancelAsk()}><Icon name="stop" />{$_("ask.jv.cancel_wait")}</button></div>{/if}
            </div>
          {:else if !jvWork(m)}
          <div class="bw">
            <div class="bub">{#if m.role === "assistant" && (m.doc_refs?.length || m.ses_refs?.length)}{#each splitCitations(m.content, m.doc_refs, m.ses_refs) as part}{#if part.kind === "ses"}{@const su = sesOfLabel(m, part.ses)}{#if su?.session_id && convId !== null}<button type="button" class="cite" data-testid="ses-cite" title={$_("ask.ses.cite", { values: { label: part.label } })} aria-label={$_("ask.ses.cite", { values: { label: part.label } })} onclick={() => openSesCite(m, part.ses, part.time)}>{part.label}</button>{:else}<span class="cite dead" data-testid="ses-cite-dead" title={$_("ask.ses.deleted", { values: { name: su?.session_name ?? part.label } })}>{part.label}</span>{/if}{:else if part.kind === "chip"}<button type="button" class="cite" title={$_("ask.doc.cite", { values: { label: part.label } })} aria-label={$_("ask.doc.cite", { values: { label: part.label } })} onclick={() => openCite(m, part.doc, part.anchor)}>{part.label}</button>{:else}{part.text}{/if}{/each}{:else}{m.role === "user" && m.chip_label ? m.chip_label : m.content}{/if}{#if m.status === "streaming" && !m.content}<span class="dots" aria-label={$_("ai.thinking")}>…</span>{/if}</div>
            {#if m.role === "assistant" && m.status === "completed"}
              {@const done = copiedId === m.message_id}
              <button type="button" class="cp" class:done={done} title={$_(done ? "ask.copied" : "ask.copy")} aria-label={$_(done ? "ask.copied" : "ask.copy")} onclick={() => copy(m.message_id, m.content)}><Icon name={done ? "check" : "copy"} /></button>
            {/if}
          </div>
          {/if}
          {#if useJv && m.role === "assistant" && m.model_name === "javis" && m.status === "completed"}
            <div class="src">{$_("ask.jv.from_brain")}</div>
            {#if brainWarn(jvChecks[m.message_id]) === "yellow"}
              <div class="wb yel" role="alert" data-testid="jv-unconfirmed">
                <span class="et"><Icon name="warn" /><span>{$_("ask.jv.brain_unconfirmed")}</span></span>
                <div class="ba"><button type="button" class="btn sm" disabled={busy} onclick={() => (jvDlg = true)}><Icon name="brain" />{$_("ask.jv.verify_brain")}</button></div>
              </div>
            {/if}
          {/if}
          {#if m.role === "user" && (m.image_count ?? 0) > 0}
            <div class="used" data-testid="img-chip">
              <span>{$_((m.image_count ?? 0) === 1 ? "ask.img.sent_one" : "ask.img.sent_many", { values: { n: m.image_count } })}</span>
              {#if msgs.some(o => o.role === "user" && o.message_id > m.message_id)}<span>{$_("ask.img.sent_old")}</span>{/if}
            </div>
          {/if}
          {#if m.role === "assistant" && m.docs_used?.length}
            <div class="used" data-testid="doc-used">
              <span>{$_(m.docs_used.length === 1 ? "ask.doc.used.one" : "ask.doc.used.other", { values: { n: m.docs_used.length } })}</span>
              {#each partial(m) as u (u.label)}<span>{$_("ask.doc.chunks", { values: { used: u.chunks_used, total: u.chunks_total, name: u.document_name } })}</span>{/each}
              {#if m.context_doc_truncated}<span class="warn">{$_("ask.doc.trunc")}</span>{/if}
            </div>
          {/if}
          {#if m.role === "assistant" && m.sessions_used?.length}
            <div class="used" data-testid="ses-used">
              <span>{$_(m.sessions_used.length === 1 ? "ask.ses.used.one" : "ask.ses.used.other", { values: { n: m.sessions_used.length } })}</span>
              {#each m.sessions_used as u (u.label)}<span>{u.session_id === null ? $_("ask.ses.deleted", { values: { name: u.session_name } }) : $_("ask.ses.lines", { values: { used: u.lines_used, total: u.lines_total, name: u.session_name } })}</span>{/each}
              {#if anyPartial(m.sessions_used)}<span class="warn">{$_("ask.ses.trunc")}</span>{/if}
            </div>
          {/if}
          {#if m.status === "failed" && useJv && m.error_code === "javis_wrong_brain"}
            {@const wb = jvChecks[m.message_id]}
            <div class="wb red" role="alert" data-testid="jv-wrong-brain">
              <span class="et"><Icon name="warn" /><span>{wb?.path ? $_("ask.jv.wrong_brain", { values: { path: wb.path } }) : $_("ai.err.javis_wrong_brain")}</span></span>
              <div class="ba">
                {#if wb?.path && !jvAdopted.includes(m.message_id)}<button type="button" class="btn sm" data-testid="jv-use-brain" disabled={busy} onclick={() => useBrain(wb.path!, m.message_id)}>{$_("ask.jv.use_brain")}</button>{/if}
                {#if retryOk(m) && lastFailed && m.message_id === lastFailed.message_id}<button type="button" class="btn sm" disabled={busy} onclick={doRetry}><Icon name="refresh" />{$_("ask.jv.retry")}</button>{/if}
              </div>
            </div>
          {:else if m.status === "failed" && useJv && m.error_code === "provider_cancelled"}
            <div class="err" role="alert" data-testid="jv-cancelled">
              <span class="et"><Icon name="info" /><span><b>{$_("ask.jv.cancelled")}</b>. {$_("ask.jv.cancel_note")}</span></span>
              {#if lastFailed && m.message_id === lastFailed.message_id}<button type="button" class="btn sm" disabled={busy} onclick={doRetry}><Icon name="refresh" />{$_("ask.jv.retry")}</button>{/if}
            </div>
          {:else if m.status === "failed"}
            <div class="err" role="alert">
              <span class="et"><Icon name="warn" /><span>{errText(m.error_code)}{#if !useJv} {$_("ask.err.keep")}{/if}</span></span>
              {#if lastFailed && m.message_id === lastFailed.message_id && retryOk(m)}<button type="button" class="btn sm" disabled={busy} onclick={doRetry}><Icon name="refresh" />{$_(useJv ? "ask.jv.retry" : "common.retry")}</button>{/if}
            </div>
          {/if}
        </div>
      {/each}
      {#if jvFirst}
        <div class="wb yel" role="alert" data-testid="jv-verify-first">
          <span class="et"><Icon name="warn" /><span>{$_("ask.jv.unverified_msg")}</span></span>
          <div class="ba">
            <button type="button" class="btn sm primary" onclick={() => (jvDlg = true)}><Icon name="brain" />{$_("ask.jv.verify_first")}</button>
            <button type="button" class="btn sm" data-testid="jv-send-anyway" onclick={sendAnyway}>{$_("ask.jv.send_anyway")}</button>
          </div>
        </div>
      {/if}
      {#if errCode && !lastFailed}<div class="err" role="alert"><span class="et"><Icon name="warn" /><span>{errText(errCode)}</span></span></div>{/if}
    </div>

    <!-- Tam dong y: nam sat day khung chat, ngay tren o nhap, phu len chat (khong day bo cuc). -->
    {#if needConsent && provider && !useJv}
      {@render provConsent()}
    {:else if imgAsk && provider}
      <div class="sheet" role="alertdialog" aria-labelledby="ask-sheet-t" aria-describedby="ask-sheet-b" data-testid="img-consent" bind:this={consentEl}>
        <b id="ask-sheet-t">{imgConsentTitle}</b>
        <p id="ask-sheet-b">{imgConsentBody}</p>
        {#if cli}<label class="ack"><input type="checkbox" bind:checked={riskAck} />{$_("ai.consent.cli.check")}</label>{/if}
        <div class="ba">
          <button type="button" class="btn sm ghost" onclick={cancelImgAsk}>{$_("common.cancel")}</button>
          <button type="button" class="btn sm primary" disabled={cli && !riskAck} onclick={agreeImages}>{$_("ask.img.consent_accept")}</button>
        </div>
      </div>
    {:else if needDocConsent && provider}
      <div class="sheet" role="alertdialog" aria-labelledby="ask-sheet-t" aria-describedby="ask-sheet-b" data-testid="doc-consent" bind:this={consentEl}>
        <b id="ask-sheet-t">{docConsentTitle}</b>
        <p id="ask-sheet-b">{docConsentBody}</p>
        {#if cli}<label class="ack"><input type="checkbox" bind:checked={riskAck} />{$_("ai.consent.cli.check")}</label>{/if}
        <div class="ba">
          {#if waiting || docAsk}<button type="button" class="btn sm ghost" onclick={cancelWaiting}>{$_("common.cancel")}</button>{/if}
          <button type="button" class="btn sm primary" disabled={cli && !riskAck} onclick={agreeDocs}>{$_("ask.consent.ok")}</button>
        </div>
      </div>
    {:else if needSesConsent && provider}
      <div class="sheet" role="alertdialog" aria-labelledby="ask-sheet-t" aria-describedby="ask-sheet-b" data-testid="ses-consent" bind:this={consentEl}>
        <b id="ask-sheet-t">{$_("ai.consent.ses.title", { values: { provider: pname } })}</b>
        <p id="ask-sheet-b">{cli ? $_("ai.consent.ses.cli.body", { values: { provider: pname } }) : $_("ai.consent.ses.body", { values: { provider: pname } })}</p>
        <ul class="snames" data-testid="ses-consent-names">{#each sesNames as n}<li>{n}</li>{/each}</ul>
        {#if cli}<label class="ack"><input type="checkbox" bind:checked={riskAck} />{$_("ai.consent.cli.check")}</label>{/if}
        <div class="ba">
          {#if sesWait}<button type="button" class="btn sm ghost" onclick={cancelSesWait}>{$_("common.cancel")}</button>{/if}
          <button type="button" class="btn sm primary" disabled={cli && !riskAck} onclick={agreeSes}>{$_("ask.consent.ok")}</button>
        </div>
      </div>
    {/if}
  </div>

  <div class="pfoot">
    {#if docs.length || pend.length || waitInfo}
      <DocTray {docs} pending={pend} waiting={waitInfo} open={pop === "tray"} bind:lineEl onToggle={() => (pop = pop === "tray" ? null : "tray")} onRemove={removeDoc}
        onEmpty={() => closePop(false)} onDismiss={key => (pend = pend.filter(p => p.key !== key))}
        onOpen={id => (preview = { id, name: docs.find(d => d.document_id === id)?.display_name ?? "", anchor: null })} info={infoBtn} />
    {/if}
    {#if ses.length}
      <SesTray items={ses} open={pop === "ses"} bind:lineEl={sesLineEl} onToggle={() => (pop = pop === "ses" ? null : "ses")} onRemove={removeSes} onEmpty={() => closePop(false)} />
      <p class="sstrip" data-testid="ses-strip">{sesStrip}</p>
      {#if bigContext}<p class="sstrip w" role="status" data-testid="ses-big">{$_("ask.ses.big")}</p>{/if}
    {/if}
    {#if imgMsg}
      <div class="inote" class:info={imgMsg.info} role={imgMsg.info ? "status" : "alert"} data-testid={imgMsg.info ? "img-info" : "img-error"}>
        <Icon name={imgMsg.info ? "info" : "warn"} /><span>{$_(imgMsg.key, { values: imgMsg.values })}</span>
        {#if imgNote}<button type="button" class="btn icon sm ghost" aria-label={$_("common.close")} title={$_("common.close")} onclick={() => (imgNote = null)}><Icon name="close" /></button>{/if}
      </div>
    {/if}
    {#if useJv && jvVerify}
      {#if jvVerify.state === "verified"}
        <div class="jok" role="status" data-testid="jv-verify-ok"><Icon name="check" /><span>{$_("ask.jv.brain_ok", { values: { name: jv?.default_brain_label ?? "" } })}</span></div>
      {:else}
        <div class="wb {jvVerify.state === "mismatch" ? "red" : "yel"}" role="alert" data-testid={jvVerify.state === "mismatch" ? "jv-verify-wrong" : "jv-verify-unconf"}>
          <span class="et"><Icon name="warn" /><span>{jvVerify.state === "mismatch" && jvVerify.path ? $_("ask.jv.wrong_brain", { values: { path: jvVerify.path } }) : $_("ask.jv.brain_unconfirmed")}</span></span>
          {#if jvVerify.state === "mismatch" && jvVerify.path}<div class="ba"><button type="button" class="btn sm" onclick={() => useBrain(jvVerify!.path!)}>{$_("ask.jv.use_brain")}</button></div>{/if}
        </div>
      {/if}
    {/if}
    <ImageTray images={imgs} preparing={imgPrep} onRemove={removeImg} />
    <div class="chips" role="group" aria-label={$_("ai.chips")} bind:clientWidth={chipsW} data-testid="ask-chips">
      {#each chips.slice(0, shown) as c (c.id)}
        <button type="button" class="btn sm pill" data-testid="ask-chip" disabled={blocked || imgs.length > 0} onclick={() => startAsk(c)}>{chipName(c)}</button>
      {/each}
      {#if shown < chips.length}
        <button type="button" class="btn sm pill" bind:this={moreEl} data-pop-zone="more" data-testid="ask-chip-more" aria-haspopup="menu" aria-expanded={pop === "more"} disabled={blocked || imgs.length > 0} onclick={() => void openMore()} onkeydown={onMoreKey}>{$_("ask.chip.more")}</button>
      {/if}
      {#if !lineShown}<span class="iwr">{@render infoBtn()}</span>{/if}
      {#if pop === "more"}
        <div class="pop amenu mm" role="menu" tabindex="-1" bind:this={menuEl} data-pop-zone="more" aria-label={$_("ask.chip.more")} onkeydown={onMenuKey} data-testid="ask-chip-menu">
          {#each chips.slice(shown) as c (c.id)}
            <button type="button" class="mi" role="menuitem" tabindex="-1" data-testid="ask-chip-item" onclick={() => { closePop(false); startAsk(c); }}>{chipName(c)}</button>
          {/each}
        </div>
      {/if}
      <div class="meas" aria-hidden="true" bind:this={measureEl}>{#each chips as c (c.id)}<span class="btn sm pill">{chipName(c)}</span>{/each}</div>
    </div>
    {#if useJv}<p class="fh" data-testid="jv-text-only"><Icon name="text" /><span>{busy ? $_("ask.jv.one_at_a_time") : $_("ask.jv.text_only")}</span></p>{/if}
    <div class="inbox">
      <button type="button" class="btn icon ghost" bind:this={clipEl} data-pop-zone="attach" aria-haspopup="menu" aria-expanded={pop === "attach"} aria-label={$_("ask.doc.attach")} title={$_("ask.doc.attach")} disabled={!ready} onclick={clipClick} onkeydown={onClipKey}><Icon name="clip" /></button>
      <textarea class="ta" rows="1" maxlength={MAX} placeholder={$_(useJv ? (ready ? "ask.jv.ph" : "ask.jv.setup_needed") : settings && !ready ? "ask.pop.nokey.input" : "ask.input")} aria-label={$_("ask.input")} bind:this={taEl} bind:value={input} onkeydown={onKey} onpaste={onPaste} disabled={!ready || needConsent}></textarea>
      {#if busy}
        <button type="button" class="sendb stop" aria-label={$_(useJv ? "ask.jv.cancel_wait" : "ai.stop")} title={$_(useJv ? "ask.jv.cancel_wait" : "ai.stop")} data-testid="ask-stop" onclick={() => api.cancelAsk()}><Icon name="stop" /></button>
      {:else}
        <button type="button" class="sendb" aria-label={$_("common.send")} title={$_("common.send")} disabled={blocked || !input.trim()} onclick={() => startAsk(null)}><Icon name="arrow" /></button>
      {/if}
      {#if pop === "attach" && useJv}
        <div class="pop amenu" role="menu" tabindex="-1" data-pop-zone="attach" aria-label={$_("ask.doc.attach")} data-testid="jv-attach-menu">
          <div class="mi" role="menuitem" aria-disabled="true"><Icon name="clip" />{$_("ask.doc.attach")}</div>
          <div class="mi" role="menuitem" aria-disabled="true"><Icon name="clip" />{$_("ask.img.attach")}</div>
          <p class="hint">{$_("ask.jv.no_files")}</p>
        </div>
      {:else if pop === "attach"}
        <div class="pop amenu" role="menu" tabindex="-1" bind:this={menuEl} data-pop-zone="attach" aria-label={$_("ask.doc.attach")} onkeydown={onMenuKey}>
          <button type="button" class="mi" role="menuitem" tabindex="-1" aria-disabled={docFull} onclick={() => { if (!docFull) fileEl?.click(); }}><Icon name="upload" />{$_("ask.doc.menu.upload")}</button>
          <button type="button" class="mi" role="menuitem" tabindex="-1" onclick={() => { pop = null; libOpen = true; }}><Icon name="book" />{$_("ask.doc.menu.saved", { values: { n: libCount } })}</button>
          <hr />
          <button type="button" class="mi" role="menuitem" tabindex="-1" data-testid="ses-menu" onclick={() => { pop = null; sesOpen = true; }}><Icon name="list" />{$_("ask.ses.menu")}</button>
          <p class="hint">{$_("ask.doc.formats", { values: { max: fmtMb(api.DOC_MAX_FILE_BYTES) } })}</p>
          <p class="hint" data-testid="img-paste-hint">{$_("ask.img.paste_hint")}</p>
          {#if docFull}<p class="hint e">{$_("ask.doc.err.max", { values: { n: api.DOC_MAX_PER_CHAT } })}</p>{/if}
        </div>
      {/if}
    </div>
  </div>
  <input bind:this={fileEl} type="file" class="vh" multiple accept={api.DOC_ACCEPT} tabindex="-1" aria-hidden="true" data-testid="doc-file-input" onchange={onPick} />
  {/if}

  {#if useJv && needConsent}
    <JavisSheets kind="consent" brainPath={jv?.default_brain_path ?? null} overlap={jv?.sync_overlap ?? false} onOk={agreeJv} onCancel={leaveJv} />
  {/if}
  {#if useJv && jvDlg}
    <JavisSheets kind="verify" brainPath={jv?.default_brain_path ?? null} busy={jvVerifying} onOk={doVerify} onCancel={() => { jvDlg = false; jvFirst = null; }} />
  {/if}

  {#if confirmClear}
    <div class="scrim">
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
      <div class="dlg" role="alertdialog" aria-modal="true" aria-labelledby="ask-cfm-t" aria-describedby="ask-cfm-b" tabindex="-1" onkeydown={trapConfirm} data-testid="clear-confirm">
        <b id="ask-cfm-t">{$_("ask.clear.confirm.title")}</b>
        <p id="ask-cfm-b">{$_("ask.clear.confirm.body")}</p>
        <div class="ba">
          <button type="button" class="btn" bind:this={cancelEl} onclick={() => { confirmClear = false; void tick().then(() => histBtn?.focus()); }}>{$_("common.cancel")}</button>
          <button type="button" class="btn dangerfill" onclick={doClear}>{$_("ask.clear.confirm.ok")}</button>
        </div>
      </div>
    </div>
  {/if}
  <div class="vh" role="status">{#if busy}{$_("ai.thinking")}{:else if toast}{$_("ask.clear.done")}{/if}</div>

  {#if libOpen}
    <DocLibrary attachedIds={docs.map(d => d.document_id)} full={docFull} onAdd={addFromLibrary} onDeleted={id => (docs = docs.filter(d => d.document_id !== id))} onBack={() => (libOpen = false)} />
  {/if}
  {#if sesOpen}
    <SesPicker currentId={active} attached={ses} onConfirm={sesChoose} onBack={() => { sesOpen = false; void tick().then(() => clipEl?.focus()); }} />
  {/if}
  {#if sesPrev && convId !== null}
    <SesPreview conversationId={convId} sessionId={sesPrev.id} name={sesPrev.name} time={sesPrev.time} onClose={() => (sesPrev = null)} />
  {/if}
  {#if preview}
    <DocPreview documentId={preview.id} name={preview.name} anchor={preview.anchor} onClose={() => (preview = null)} />
  {/if}
</section>

<style>
  .ask{position:relative;display:flex;flex-direction:column;width:390px;max-width:100%;height:100%;min-height:420px;overflow:hidden;background:var(--rlt-card);border:1px solid var(--rlt-line);border-radius:var(--rlt-rc);box-shadow:var(--rlt-sh2);padding:8px 12px 10px;box-sizing:border-box;color:var(--rlt-text);text-align:left}
  .ask.flt{width:100%;min-height:0;box-shadow:none;border:0;border-radius:0;background:transparent}
  .vh{position:absolute;width:1px;height:1px;overflow:hidden;clip:rect(0 0 0 0);white-space:nowrap}
  /* Hang tieu de duy nhat (28 px) */
  .hdr{display:flex;align-items:center;gap:2px;height:28px;flex:none;margin-bottom:6px}
  .hdr .logo{width:28px;height:28px;display:grid;place-items:center;flex:none}
  .hdr .sp{flex:1;min-width:4px}
  .hdr .btn.icon,.ibtn,.inbox .btn.icon{width:28px;height:28px;color:var(--rlt-text2);flex:none}
  .hdr .btn.icon:hover,.ibtn:hover,.inbox .btn.icon:hover:not([disabled]){color:var(--rlt-text);background:var(--rlt-sel,var(--rlt-ctl))}
  .pchip{position:relative;display:inline-flex;align-items:center;gap:6px;height:28px;padding:0 8px;border:1px solid var(--rlt-line);border-radius:8px;font-size:12px;font-weight:500;min-width:0;max-width:200px;margin-left:2px}
  .pchip .pn{min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
  .pchip select{position:absolute;inset:0;width:100%;height:100%;opacity:0;cursor:pointer;font-size:12px}
  .pchip:focus-within{outline:2px solid var(--rlt-acc,var(--rlt-fill));outline-offset:2px}
  .pchip.dis{opacity:.55}
  .dot{width:8px;height:8px;border-radius:50%;flex:none}
  .dot.ok{background:var(--rlt-ok)}.dot.warn{background:var(--rlt-warn)}.dot.err{background:var(--rlt-rec)}
  /* Popover chung */
  .pop{position:absolute;z-index:20;background:var(--rlt-card);border:1px solid var(--rlt-line);border-radius:var(--rlt-rc);box-shadow:var(--rlt-sh2);padding:4px;text-align:left}
  .ph{display:flex;align-items:center;gap:8px;padding:4px 8px;font-size:11px;color:var(--rlt-text2)}
  .ph b{color:var(--rlt-text);font-size:12px;font-weight:600;margin-right:auto}
  .pop.hist{top:42px;left:12px;right:12px;max-height:230px;overflow:auto;display:flex;flex-direction:column;gap:2px}
  .pop .it{display:flex;gap:8px;align-items:center;min-height:30px;padding:0 8px;border-radius:var(--rlt-rb);font-size:12px;border:0;background:transparent;text-align:left;width:100%;color:var(--rlt-text);cursor:pointer}
  .pop .it[aria-current="true"]{background:var(--rlt-sel,var(--rlt-ctl));font-weight:600}
  .pop .it:hover{background:var(--rlt-sel,var(--rlt-ctl))}
  .pop hr{border:0;border-top:1px solid var(--rlt-line);margin:3px 0;width:100%}
  .mi{display:flex;gap:8px;align-items:center;height:32px;width:100%;border:0;background:transparent;border-radius:5px;padding:0 8px;text-align:left;font-size:12px;color:var(--rlt-text);cursor:pointer}
  .mi:hover:not([aria-disabled="true"]){background:var(--rlt-sel,var(--rlt-ctl))}
  .mi[aria-disabled="true"]{opacity:.45;cursor:default}
  .mi.destr{color:var(--rlt-rec)}
  .pop.amenu{bottom:calc(100% + 6px);left:-1px;width:250px;max-width:100%;display:flex;flex-direction:column}
  .pop.amenu .hint{padding:2px 8px;margin:0}
  .pop.amenu .hint.e{color:var(--rlt-rec)}
  .iw{position:relative;flex:none;display:inline-flex}
  .iwr{margin-left:auto;display:inline-flex}
  .ibtn{position:relative}
  .ibtn .nd{position:absolute;top:3px;right:3px;width:9px;height:9px;border-radius:50%;background:var(--rlt-warn);border:2px solid var(--rlt-card)}
  .pop.info{bottom:calc(100% + 6px);right:0;width:300px;max-width:calc(100vw - 48px);padding:10px 12px;display:flex;flex-direction:column;gap:8px;font-size:12px}
  .pop.info b{font-size:12px}
  .pop.info .ir{display:flex;gap:8px;align-items:flex-start;margin:0;color:var(--rlt-text2);font-size:11px;line-height:1.4}
  .pop.info .ir.w :global(.i){color:var(--rlt-warn)}
  .pop.info .ir :global(.i){width:14px;height:14px;margin-top:1px}
  /* Khung chat */
  .mid{position:relative;flex:1 1 0;min-height:0;display:flex}
  .log{flex:1;min-height:0;overflow:auto;display:flex;flex-direction:column;gap:10px;padding:2px}
  .greet{margin:0;text-align:left}
  .msg{display:flex;flex-direction:column;max-width:100%}
  .msg.user{align-self:flex-end;align-items:flex-end;max-width:88%}
  .msg.assistant{align-self:flex-start;align-items:flex-start;text-align:left}
  .bub{white-space:pre-wrap;overflow-wrap:anywhere;padding:8px 10px;border-radius:var(--rlt-rb);font-size:var(--rlt-fs);text-align:left}
  .msg.assistant .bub{border:0;padding:2px;background:transparent}
  .msg.user .bub{background:var(--rlt-ctl);color:var(--rlt-text);border:0;border-radius:10px;padding:8px 12px}
  .bw{position:relative}
  .msg.assistant.completed .bub{padding-bottom:30px}
  .cp{position:absolute;right:0;bottom:2px;width:26px;height:26px;padding:0;display:inline-flex;align-items:center;justify-content:center;border-radius:var(--rlt-rb);border:1px solid transparent;background:transparent;color:var(--rlt-text2);cursor:pointer}
  .cp:hover{background:var(--rlt-ctl);color:var(--rlt-text)}
  .cp.done{color:var(--rlt-ok)}
  .msg.failed .bub:empty{display:none}
  .err{display:flex;gap:8px;align-items:center;justify-content:space-between;border:1px solid var(--rlt-rec);border-radius:var(--rlt-rb);padding:6px 8px;font-size:12px;text-align:left;margin-top:4px}
  .err .et{flex:1;min-width:0;display:flex;gap:6px;align-items:flex-start}
  .err :global(.i){color:var(--rlt-rec)}
  .used{display:flex;flex-direction:column;gap:1px;margin-top:3px;font-size:11px;color:var(--rlt-text2)}
  .used .warn{color:var(--rlt-warn)}
  .cite{display:inline;margin:0 1px;padding:0 5px;border-radius:99px;border:1px solid var(--rlt-acc,var(--rlt-fill));background:transparent;color:var(--rlt-acc,var(--rlt-fill));font-size:11px;font-weight:600;line-height:1.6;cursor:pointer}
  .cite:hover{background:var(--rlt-sel,var(--rlt-ctl))}
  .cite.dead{border-color:var(--rlt-line);color:var(--rlt-text2);cursor:default}
  .cite.dead:hover{background:transparent}
  .sstrip{margin:0;font-size:11px;line-height:1.4;color:var(--rlt-text2);text-align:left}
  .sstrip.w{color:var(--rlt-warn)}
  .snames{margin:6px 0 0;padding-left:16px;font-size:11px;color:var(--rlt-text);overflow-wrap:anywhere}
  /* Tam dong y: phu len day khung chat, khong day bo cuc */
  .sheet{position:absolute;left:0;right:0;bottom:0;z-index:15;max-height:100%;overflow:auto;background:var(--rlt-card);border:1px solid var(--rlt-warn);border-radius:var(--rlt-rb);box-shadow:var(--rlt-sh2);padding:10px;text-align:left}
  .sumc .sheet{position:static;margin:0 0 8px;flex:none}
  .sheet b{display:block;font-size:12px;margin-bottom:4px}
  .sheet p{margin:0;font-size:11px;line-height:1.4;color:var(--rlt-text2)}
  .sheet .risk{display:flex;gap:6px;align-items:flex-start;margin-top:6px}
  .sheet .risk :global(.i){color:var(--rlt-warn);flex:none;margin-top:1px}
  .sheet .ack{display:flex;gap:6px;align-items:flex-start;margin:8px 0 0;font-size:11px;color:var(--rlt-text2)}
  .sheet .ba{display:flex;gap:8px;justify-content:flex-end;margin-top:10px}
  .banner{flex:none;display:flex;gap:8px;align-items:center;justify-content:space-between;padding:8px 10px;margin-bottom:6px;border:1px solid var(--rlt-warn);border-radius:var(--rlt-rb)}
  .banner b{font-size:12px}
  .banner .hint{font-size:11px;line-height:1.35}
  /* Chan: dong tai lieu, chip nhanh, o nhap */
  .pfoot{flex:none;display:flex;flex-direction:column;gap:6px;margin-top:8px}
  .chips{display:flex;gap:6px;align-items:center;min-height:24px;flex-wrap:nowrap;position:relative}
  .chips .meas{position:absolute;left:0;top:0;visibility:hidden;pointer-events:none;display:flex;gap:6px;white-space:nowrap;height:0;overflow:hidden}
  .chips .pill{white-space:nowrap;flex:none}
  .pop.amenu.mm{left:0;bottom:calc(100% + 6px)}
  .chips .pill{height:24px;padding:0 12px;border-radius:99px;background:transparent;border:1px solid var(--rlt-line);color:var(--rlt-text)}
  .chips .iwr :global(.ibtn){margin:-2px 0}
  .inbox{position:relative;display:flex;align-items:center;gap:4px;height:40px;padding:4px;border:1px solid var(--rlt-line);border-radius:10px;background:var(--rlt-card)}
  .inbox:focus-within{border-color:var(--rlt-acc,var(--rlt-fill));box-shadow:0 0 0 1px var(--rlt-acc,var(--rlt-fill))}
  .inbox .ta{flex:1;min-width:0;height:28px;min-height:0;border:0;outline:0;background:transparent;resize:none;padding:4px;line-height:20px;overflow:hidden}
  .inbox .ta::placeholder{color:var(--rlt-text2)}
  .inote{display:flex;gap:6px;align-items:flex-start;padding:5px 8px;border:1px solid var(--rlt-warn);border-radius:var(--rlt-rb);font-size:11px;line-height:1.4;color:var(--rlt-text2);text-align:left}
  .inote.info{border-color:var(--rlt-line)}
  .inote span{flex:1;min-width:0}
  .inote :global(.i){flex:none;margin-top:1px;color:var(--rlt-warn)}
  .inote.info :global(.i){color:var(--rlt-text2)}
  .sendb{flex:none;width:28px;height:28px;border-radius:8px;border:0;background:var(--rlt-fill);color:var(--rlt-onfill);display:grid;place-items:center;padding:0;cursor:pointer}
  .sendb.stop{background:var(--rlt-ctl);color:var(--rlt-text);border:1px solid var(--rlt-line)}
  .sendb.stop :global(.i){fill:currentColor}
  .sendb[disabled]{opacity:.45;cursor:default}
  /* Hop xac nhan xoa lich su */
  .scrim{position:absolute;inset:0;z-index:30;background:rgba(0,0,0,.42);display:grid;place-items:center;padding:16px}
  .dlg{background:var(--rlt-card);border:1px solid var(--rlt-line);border-radius:var(--rlt-rc);box-shadow:var(--rlt-sh2);padding:14px;width:100%;max-width:300px;text-align:left}
  .dlg b{display:block;font-size:var(--rlt-fh,14px);font-weight:600;margin-bottom:4px}
  .dlg p{margin:0 0 12px;font-size:12px;color:var(--rlt-text2)}
  .dlg .ba{display:flex;gap:8px;justify-content:flex-end}
  .btn.dangerfill{background:var(--rlt-rec);color:#fff;border-color:transparent}
  .drop{position:absolute;inset:0;z-index:40;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:6px;text-align:center;padding:28px;border:2px dashed var(--rlt-acc,var(--rlt-fill));border-radius:var(--rlt-rc);background:var(--rlt-card);color:var(--rlt-acc,var(--rlt-fill));pointer-events:none}
  .drop b{color:var(--rlt-text)}.drop span{color:var(--rlt-text2);font-size:12px}
  .pchip :global(.i),.hdr .logo :global(.i){flex:none}
  /* Hoi AI qua Javis */
  .strip{flex:none;display:flex;flex-direction:column;gap:3px;margin:0 0 6px;font-size:11px;color:var(--rlt-text2)}
  .strip .r{display:flex;gap:6px 10px;align-items:center;flex-wrap:wrap;min-width:0}
  .jchip{display:inline-flex;align-items:center;gap:4px;max-width:100%;padding:1px 8px;border-radius:99px;border:1px solid var(--rlt-line);font-size:11px;font-weight:500;color:var(--rlt-text);overflow-wrap:anywhere;line-height:1.5}
  .jchip :global(.i){flex:none;width:12px;height:12px}
  .jchip.mut{color:var(--rlt-text2)}
  .jchip.ok{border-color:var(--rlt-ok);color:var(--rlt-ok)}
  .jchip.err{border-color:var(--rlt-rec);color:var(--rlt-rec)}
  .jchip.warn{border-color:var(--rlt-warn);color:var(--rlt-text)}
  .jchip.warn :global(.i){color:var(--rlt-warn)}
  .jvgreet{display:flex;flex-direction:column;gap:6px;align-items:flex-start;font-size:12px;line-height:1.45;color:var(--rlt-text2);text-align:left}
  .jvgreet b{color:var(--rlt-text);font-size:13px}
  .statbox{display:flex;flex-direction:column;gap:4px;padding:8px 10px;border:1px solid var(--rlt-line);border-radius:var(--rlt-rb);font-size:12px;text-align:left;max-width:100%}
  .statbox.still{border-color:var(--rlt-warn)}
  .statbox .sl{display:flex;gap:8px;align-items:flex-start;overflow-wrap:anywhere}
  .statbox .sl :global(.i){flex:none;width:14px;height:14px;margin-top:2px;animation:jv-spin 1s linear infinite}
  .statbox .cn{font-size:11px;color:var(--rlt-text2)}
  .statbox .ba{display:flex;justify-content:flex-start;margin-top:2px}
  @keyframes jv-spin{to{transform:rotate(360deg)}}
  .meta{display:flex;gap:4px 8px;align-items:center;flex-wrap:wrap;margin-bottom:2px;font-size:11px;color:var(--rlt-text2)}
  .meta b{color:var(--rlt-text)}
  .src{margin-top:2px;font-size:11px;color:var(--rlt-text2)}
  .wb{display:flex;flex-direction:column;gap:6px;margin-top:4px;padding:6px 8px;border:1px solid var(--rlt-warn);border-radius:var(--rlt-rb);font-size:12px;text-align:left;overflow-wrap:anywhere}
  .wb.red{border-color:var(--rlt-rec)}
  .wb.red :global(.i){color:var(--rlt-rec)}
  .wb.yel :global(.i){color:var(--rlt-warn)}
  .wb .et{display:flex;gap:6px;align-items:flex-start}
  .wb .et :global(.i){flex:none;margin-top:1px}
  .wb .ba{display:flex;gap:6px;flex-wrap:wrap;justify-content:flex-start}
  .wb .btn,.statbox .btn,.jvgreet .btn{white-space:normal;height:auto;min-height:24px;padding-top:3px;padding-bottom:3px;text-align:center}
  .jok{display:flex;gap:6px;align-items:flex-start;font-size:11px;color:var(--rlt-ok);text-align:left}
  .jok :global(.i){flex:none;margin-top:1px}
  .fh{display:flex;gap:6px;align-items:flex-start;margin:0;font-size:11px;line-height:1.4;color:var(--rlt-text2);text-align:left}
  .fh :global(.i){flex:none;width:13px;height:13px;margin-top:1px}
  .btn.danger{color:var(--rlt-rec);border-color:var(--rlt-rec);background:transparent}
  @media (prefers-reduced-motion:reduce){*{animation:none!important}}
</style>
