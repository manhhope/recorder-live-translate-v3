<script lang="ts">
  // Popup noi "Hoi AI" (phuong an A, US-46). Noi dung mo hinh luon hien bang van ban thuan
  // (`{...}` cua Svelte), KHONG dung {@html}; sanitizer o Rust da bo the va lien ket nguy hiem.
  import { onDestroy, onMount, tick, untrack } from "svelte";
  import { _, locale } from "svelte-i18n";
  import Icon from "../lib/Icon.svelte";
  import { dismiss } from "../lib/dismiss.ts";
  import { pushLayer } from "../lib/layers.svelte.ts";
  import * as api from "./api.ts";
  import SummaryCard from "./SummaryCard.svelte";
  import DocTray, { type PendingDoc } from "./DocTray.svelte";
  import DocLibrary from "./DocLibrary.svelte";
  import DocPreview from "./DocPreview.svelte";
  import { splitCitations } from "./citations.ts";
  import { fmtMb, upsertDoc } from "./doc-ui.ts";
  import type { AiSettings, ChipKind, Conversation, Message, Provider } from "./api.ts";

  // `summary` (nut Tom tat o man chi tiet, US-63): true thi hien the Tom tat thay cho cuoc chat.
  // `floating`: dang la popup noi o goc cua so chinh (ADR-19): co hang tieu de + thu nho, lap day khung cha.
  // `busy` co the bind de nut noi hien vong quay khi popup dong ma van dang tra loi. `focusSeq` tang -> dua con tro vao o nhap.
  let { sessionId, onOpenSettings = () => {}, onClose = () => {}, onMinimize, floating = false, busy = $bindable(false), focusSeq = 0, summary = $bindable(false) }: {
    sessionId: string; onOpenSettings?: () => void; onClose?: () => void; onMinimize?: () => void; floating?: boolean; busy?: boolean; focusSeq?: number; summary?: boolean;
  } = $props();

  const CHIPS: { kind: ChipKind; label: string }[] = [
    { kind: "summary", label: "ask.chip.summary" },
    { kind: "explain", label: "ask.chip.explain" },
    { kind: "action_items", label: "ask.chip.todo" },
  ];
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
  let showList = $state(false);
  let errCode = $state<string | null>(null);
  let riskAck = $state(false);
  let scroller: HTMLElement | undefined = $state();
  let taEl: HTMLTextAreaElement | undefined = $state();
  let rootEl: HTMLElement | undefined = $state();

  // Tai lieu (ADR-21). `docs` = khay (dang gan vao cuoc chat, hoac cho gan khi chua co cuoc chat); `pend` = dong dang chuyen doi / loi.
  let docs = $state<api.DocumentDto[]>([]);
  let pend = $state<PendingDoc[]>([]);
  let pendSeq = 0;
  let menuOpen = $state(false);
  let libOpen = $state(false);
  let libCount = $state(0);
  let dragging = $state(false);
  let preview = $state<{ id: number; name: string; anchor: string | null } | null>(null);
  let fileEl: HTMLInputElement | undefined = $state();
  // Viec dinh kem dang CHO dong y gui tai lieu (nha cung cap chua dong y): hop dong y hien ngay, bam Dong y thi lam tiep.
  let waitFiles = $state<File[]>([]);
  let waitLib = $state<api.DocumentDto | null>(null);
  let consentEl: HTMLElement | undefined = $state();

  // Esc dau tien dong danh sach cuoc tro chuyen, Esc thu hai moi dong popup (ADR-19 R-P4, mockup).
  $effect(() => { if (showList) return pushLayer("ask-chat-list", () => { showList = false; }); });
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

  const cur = $derived(settings?.providers.find(p => p.provider === provider) ?? null);
  // Endpoint tuong thich co khoa tuy chon: san sang khi da co ten model (AC-57.3, AC-57.5).
  const ready = $derived(!!cur && (cur.has_key || (cur.provider === "compat" && !!cur.model_name.trim())));
  const needConsent = $derived(ready && !!cur && !cur.consented);
  // Dong y gui TAI LIEU rieng theo nha cung cap (Ollama/compat tren may nay khong can). Chi hoi khi that su co tai lieu.
  const needDocConsent = $derived(ready && !!cur && !cur.doc_consented && (docs.length > 0 || waitFiles.length > 0 || waitLib !== null));
  const waiting = $derived(waitFiles.length > 0 || waitLib !== null);
  /** Nha cung cap dang chon chua dong y gui tai lieu: phai hoi TRUOC khi goi nhap/gan (Rust tu choi gan khi chua dong y). */
  const docConsentMissing = () => ready && !!cur && !cur.doc_consented;
  const converting = $derived(pend.some(p => !p.errKey));
  const docFull = $derived(docs.length + pend.filter(p => !p.errKey).length >= api.DOC_MAX_PER_CHAT);
  const blocked = $derived(busy || !ready || needConsent || needDocConsent || converting);
  const lang = $derived($locale === "pt-PT" ? "pt-PT" : "en");
  const lastFailed = $derived(msgs.length > 0 && msgs[msgs.length - 1].role === "assistant" && msgs[msgs.length - 1].status === "failed" ? msgs[msgs.length - 1] : null);

  const pname = $derived(provider ? $_(api.providerLabelKey(provider)) : "");
  const cli = $derived(api.isCli(provider));
  const consentTitle = $derived(cli ? $_(api.cliKey("ai.consent.cli.title", provider)) : $_("ai.consent.title", { values: { provider: pname } }));
  const consentBody = $derived(cli ? $_(api.cliKey("ai.consent.cli.body", provider)) : $_("ai.consent.body", { values: { provider: pname } }));
  const docConsentTitle = $derived($_("ai.consent.doc.title", { values: { provider: pname } }));
  const docConsentBody = $derived(cli ? $_("ai.consent.doc.cli.body") : $_("ai.consent.doc.body", { values: { provider: pname } }));
  function optLabel(p: api.ProviderSettings): string {
    const n = $_(api.providerLabelKey(p.provider));
    if (api.isCli(p.provider)) return "⚠ " + n;
    if (p.provider === "compat") return p.model_name.trim() ? n : n + " · " + $_("ask.model.nomodel");
    return p.has_key ? n : n + " · " + $_("ask.model.nokey");
  }

  async function reload() {
    settings = await api.getSettings();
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
    convId = null; msgs = []; convs = []; showList = false; errCode = null;
    reload().catch(e => (errCode = String(e)));
  }
  $effect(() => { const want = sessionId; if (want !== untrack(() => active) && !busy) untrack(() => switchSession(want)); });
  async function open(id: number) {
    convId = id; showList = false; errCode = null; pend = []; preview = null;
    msgs = await api.listMessages(id);
    docs = await api.docListAttached(id).catch(() => []);
    await scrollDown();
  }
  async function scrollDown() { await tick(); scroller?.scrollTo({ top: scroller.scrollHeight }); }
  function newChat() { convId = null; msgs = []; docs = []; pend = []; preview = null; showList = false; errCode = null; }

  function patch(u: api.StreamUpdate) {
    const i = msgs.findIndex(m => m.message_id === u.assistant_message_id);
    if (i >= 0) msgs[i] = { ...msgs[i], content: u.text, status: "streaming" };
    scrollDown();
  }

  async function run(job: (onUpdate: (u: api.StreamUpdate) => void) => Promise<api.AskOutcome>, optimistic: Message[]) {
    if (busy) return;
    busy = true; errCode = null;
    const before = msgs;
    msgs = [...msgs, ...optimistic];
    scrollDown();
    try {
      const out = await job(patch);
      convId = out.conversation_id;
      msgs = await api.listMessages(out.conversation_id);
      convs = await api.listConversations(active);
    } catch (e) {
      msgs = before; errCode = String(e);
      if (convId !== null) {
        msgs = await api.listMessages(convId).catch(() => before);
        if (String(e).startsWith("doc_")) docs = await api.docListAttached(convId).catch(() => docs);
      }
    } finally { busy = false; scrollDown(); }
  }

  function startAsk(chip: ChipKind | null) {
    const text = chip ? null : input.trim();
    if (!chip && !text) return;
    const stubUser: Message = { message_id: -1, conversation_id: convId ?? -1, role: "user", reply_to_message_id: null, chip_kind: chip, content: chip ? $_(CHIPS.find(c => c.kind === chip)!.label) : text!, status: "completed", model_name: null, error_code: null, context_truncated: null, context_doc_truncated: null, docs_used: [], doc_refs: [] };
    const stubAi: Message = { ...stubUser, message_id: -2, role: "assistant", content: "", status: "streaming", chip_kind: null };
    const params: api.AskParams = { session_id: active, conversation_id: convId, text, chip, provider, ui_lang: lang, attach_document_ids: docs.map(d => d.document_id) };
    if (!chip) input = "";
    stubAi.message_id = -2;
    run(onUpdate => api.ask(params, onUpdate), [stubUser, stubAi]);
  }
  function doRetry() {
    if (!lastFailed) return;
    const id = lastFailed.message_id;
    const i = msgs.findIndex(m => m.message_id === id);
    if (i >= 0) msgs[i] = { ...msgs[i], content: "", status: "streaming", error_code: null };
    run(onUpdate => api.retry(id, provider, onUpdate), []);
  }
  async function clear() {
    if (convId === null) return;
    await api.clearHistory(convId);
    msgs = []; errCode = null;
  }
  async function agreeDocs() {
    if (!provider || (cli && !riskAck)) return;
    await api.docAcceptConsent(provider);
    riskAck = false;
    settings = await api.getSettings();
    // Lam tiep viec dinh kem da bam truoc do (khong bat chu bam lai).
    const files = waitFiles, lib = waitLib;
    waitFiles = []; waitLib = null;
    if (files.length) await addFiles(files);
    if (lib) { try { await addFromLibrary(lib); } catch (e) { errCode = String(e); } }
  }
  function cancelWaiting() { waitFiles = []; waitLib = null; riskAck = false; }
  // Hop dong y moi hien: dua tieu diem vao do de nguoi dung thay va bam duoc ngay (ke ca cua so nho).
  $effect(() => { if (waiting && needDocConsent) void tick().then(() => { consentEl?.scrollIntoView?.({ block: "nearest" }); consentEl?.querySelector<HTMLElement>("input, button:not([disabled])")?.focus(); }); });
  async function agree() {
    if (!provider || (cli && !riskAck)) return;
    await api.acceptConsent(provider);
    riskAck = false;
    await reload();
  }
  // ---- Tai lieu: nhap, go, thu vien, xem truoc ----
  const pendErr = (code: string): string => api.errKey(code, provider);
  async function addFiles(files: File[]) {
    menuOpen = false; libOpen = false;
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
  async function removeDoc(id: number) {
    if (convId !== null) { try { await api.docDetach(convId, id); } catch (e) { errCode = String(e); return; } }
    docs = docs.filter(d => d.document_id !== id);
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
  async function openMenu() {
    menuOpen = !menuOpen;
    if (menuOpen) libCount = (await api.docList().catch(() => [])).length;
  }
  $effect(() => { if (menuOpen) return pushLayer("ask-doc-menu", () => { menuOpen = false; }); });
  const hasFiles = (e: DragEvent) => Array.from(e.dataTransfer?.types ?? []).includes("Files");
  function onDragOver(e: DragEvent) { if (summary || !hasFiles(e)) return; e.preventDefault(); dragging = true; }
  function onDragLeave(e: DragEvent) { if (!rootEl?.contains(e.relatedTarget as Node | null)) dragging = false; }
  function onDrop(e: DragEvent) {
    if (!hasFiles(e)) return;
    e.preventDefault(); dragging = false;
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

  onDestroy(() => clearTimeout(copiedTimer));
  onMount(() => { reload().catch(e => (errCode = String(e))); });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<section class="ask" class:flt={floating} class:dragging aria-label={$_("ask.input")} bind:this={rootEl} use:dismiss={{ open: showList, onClose: () => (showList = false), restoreFocus: ".acts .btn" }}
  ondragover={onDragOver} ondragleave={onDragLeave} ondrop={onDrop}>
  {#if dragging}
    <div class="drop" aria-hidden="true"><Icon name="upload" /><b>{$_("ask.doc.drop.title")}</b><span>{$_("ask.doc.drop.hint")}</span></div>
  {/if}
  {#if floating}
    <div class="ttl">
      <b><Icon name="sparkle" />{$_("ask.pop.title")}</b>
      <div class="acts">
        <button type="button" class="btn icon sm ghost" aria-label={$_("ask.pop.minimize")} title={$_("ask.pop.minimize")} onclick={() => onMinimize?.()}><Icon name="minus" /></button>
        <button type="button" class="btn icon sm ghost" aria-label={$_("ask.pop.close")} title={$_("ask.pop.close")} onclick={onClose}><Icon name="close" /></button>
      </div>
    </div>
  {/if}
  <header class="hd">
    <label class="mdl">
      <span class="vh">{$_("ask.model.pick")}</span>
      <select class="sel" aria-label={$_("ask.model.pick")} bind:value={provider} disabled={busy}>
        {#if !provider}<option value={null}>{$_("ask.model.none")}</option>{/if}
        {#each settings?.providers ?? [] as p (p.provider)}
          <option value={p.provider}>{optLabel(p)}</option>
        {/each}
      </select>
    </label>
    <div class="acts">
      <button type="button" class="btn sm ghost" onclick={() => (showList = !showList)} aria-expanded={showList}>{$_("ask.list.title")} ({convs.length}/20)</button>
      <button type="button" class="btn sm ghost" onclick={newChat} disabled={busy}><Icon name="plus" />{$_("ask.chat.new")}</button>
      <button type="button" class="btn sm ghost" onclick={clear} disabled={busy || convId === null || msgs.length === 0}><Icon name="trash" />{$_("ask.clear")}</button>
      {#if !floating}<button type="button" class="btn icon sm ghost" aria-label={$_("common.close")} onclick={onClose}><Icon name="close" /></button>{/if}
    </div>
  </header>

  {#if showList}
    <ul class="list" aria-label={$_("ask.list.title")}>
      {#each convs as c (c.conversation_id)}
        <li><button type="button" class="btn sm ghost" onclick={() => open(c.conversation_id)}>{c.title ?? $_("ask.chat.new")}</button></li>
      {/each}
      {#if convs.length >= 20}<li class="hint">{$_("ask.chat.max")}</li>{/if}
    </ul>
  {/if}

  {#if cli}<p class="hint risk" data-testid="cli-risk"><Icon name="warn" /> {$_(api.cliKey("ask.cli.risk", provider))}</p>{/if}

  {#if settings && !ready}
    <div class="banner" role="status">
      <div><b>{$_("ask.nocfg.title")}</b><div class="hint">{$_("ask.nocfg.hint")}</div></div>
      <button type="button" class="btn sm" onclick={onOpenSettings}>{$_("ask.open.ai")}</button>
    </div>
  {:else if needConsent && provider}
    <div class="banner" role="alertdialog" aria-label={consentTitle}>
      <div><b>{consentTitle}</b>
        <div class="hint">{consentBody}</div>
        {#if cli}<label class="hint ack"><input type="checkbox" bind:checked={riskAck} />{$_("ai.consent.cli.check")}</label>{/if}</div>
      <button type="button" class="btn sm primary" disabled={cli && !riskAck} onclick={agree}>{$_("ask.consent.ok")}</button>
    </div>
  {:else if needDocConsent && provider}
    <div class="banner" role="alertdialog" aria-label={docConsentTitle} data-testid="doc-consent" bind:this={consentEl}>
      <div class="bt"><b>{docConsentTitle}</b>
        <div class="hint">{docConsentBody}</div>
        {#if cli}<label class="hint ack"><input type="checkbox" bind:checked={riskAck} />{$_("ai.consent.cli.check")}</label>{/if}</div>
      <div class="ba">
        <button type="button" class="btn sm primary" disabled={cli && !riskAck} onclick={agreeDocs}>{$_("ask.consent.ok")}</button>
        {#if waiting}<button type="button" class="btn sm ghost" onclick={cancelWaiting}>{$_("common.cancel")}</button>{/if}
      </div>
    </div>
  {/if}

  {#if switching}<p class="hint" role="status">{$_("ask.pop.switch.wait")}</p>{/if}

  {#if summary}
    <SummaryCard sessionId={active} {provider} {lang} canRun={ready && !needConsent} onBack={() => (summary = false)} />
  {:else}
  <div class="log" bind:this={scroller} aria-live="polite">
    {#if msgs.length === 0}<p class="hint greet">{$_("ask.greet")}<br />{$_("ask.doc.greet.hint")}</p>{/if}
    {#each msgs as m (m.message_id)}
      <div class="msg {m.role} {m.status}">
        <div class="bw">
          <div class="bub">{#if m.role === "assistant" && m.doc_refs?.length}{#each splitCitations(m.content, m.doc_refs) as part}{#if part.kind === "chip"}<button type="button" class="cite" title={$_("ask.doc.cite", { values: { label: part.label } })} aria-label={$_("ask.doc.cite", { values: { label: part.label } })} onclick={() => openCite(m, part.doc, part.anchor)}>{part.label}</button>{:else}{part.text}{/if}{/each}{:else}{m.content}{/if}{#if m.status === "streaming" && !m.content}<span class="dots" aria-label={$_("ai.thinking")}>…</span>{/if}</div>
          {#if m.role === "assistant" && m.status === "completed"}
            {@const done = copiedId === m.message_id}
            <button type="button" class="cp" class:done={done} title={$_(done ? "ask.copied" : "ask.copy")} aria-label={$_(done ? "ask.copied" : "ask.copy")} onclick={() => copy(m.message_id, m.content)}><Icon name={done ? "check" : "copy"} /></button>
          {/if}
        </div>
        {#if m.role === "assistant" && m.docs_used?.length}
          <div class="used" data-testid="doc-used">
            <span>{$_(m.docs_used.length === 1 ? "ask.doc.used.one" : "ask.doc.used.other", { values: { n: m.docs_used.length } })}</span>
            {#each partial(m) as u (u.label)}<span>{$_("ask.doc.chunks", { values: { used: u.chunks_used, total: u.chunks_total, name: u.document_name } })}</span>{/each}
            {#if m.context_doc_truncated}<span class="warn">{$_("ask.doc.trunc")}</span>{/if}
          </div>
        {/if}
        {#if m.status === "failed"}
          <div class="err" role="alert">{$_(api.errKey(m.error_code, provider))} {$_("ask.err.keep")}</div>
        {/if}
      </div>
    {/each}
    {#if errCode && !lastFailed}<div class="err" role="alert">{$_(api.errKey(errCode, provider))}</div>{/if}
  </div>

  <div class="chips" role="group" aria-label={$_("ai.chips")}>
    {#each CHIPS as c (c.kind)}
      <button type="button" class="btn sm" disabled={blocked} onclick={() => startAsk(c.kind)}>{$_(c.label)}</button>
    {/each}
    {#if lastFailed}<button type="button" class="btn sm primary" disabled={busy} onclick={doRetry}><Icon name="refresh" />{$_("common.retry")}</button>{/if}
    {#if busy}<button type="button" class="btn sm danger" onclick={() => api.cancelAsk()}>{$_("ai.stop")}</button>{/if}
  </div>

  <DocTray {docs} pending={pend} onRemove={removeDoc} onDismiss={key => (pend = pend.filter(p => p.key !== key))} onOpen={id => (preview = { id, name: docs.find(d => d.document_id === id)?.display_name ?? "", anchor: null })} />
  {#if docs.length && cur?.doc_consented}<p class="hint strip" data-testid="doc-strip"><Icon name="info" /> {$_("ask.doc.strip", { values: { provider: pname } })}</p>{/if}

  <div class="row">
    <button type="button" class="btn icon" aria-haspopup="menu" aria-expanded={menuOpen} aria-label={$_("ask.doc.attach")} title={$_("ask.doc.attach")} disabled={!ready} onclick={openMenu}><Icon name="clip" /></button>
    <textarea class="ta" rows="2" maxlength={MAX} placeholder={$_(settings && !ready ? "ask.pop.nokey.input" : "ask.input")} aria-label={$_("ask.input")} bind:this={taEl} bind:value={input} onkeydown={onKey} disabled={!ready || needConsent}></textarea>
    <button type="button" class="btn primary" disabled={blocked || !input.trim()} onclick={() => startAsk(null)}>{$_("common.send")}</button>
  </div>
  {#if menuOpen}
    <div class="dmenu" role="menu" aria-label={$_("ask.doc.attach")}>
      <button type="button" class="mi" role="menuitem" disabled={docFull} onclick={() => fileEl?.click()}><Icon name="upload" />{$_("ask.doc.menu.upload")}</button>
      <button type="button" class="mi" role="menuitem" onclick={() => { menuOpen = false; libOpen = true; }}><Icon name="book" />{$_("ask.doc.menu.saved", { values: { n: libCount } })}</button>
      <p class="hint">{$_("ask.doc.formats", { values: { max: fmtMb(api.DOC_MAX_FILE_BYTES) } })}</p>
      {#if docFull}<p class="hint e">{$_("ask.doc.err.max", { values: { n: api.DOC_MAX_PER_CHAT } })}</p>{/if}
      <p class="hint">{$_("ask.doc.privacy", { values: { provider: pname } })}</p>
    </div>
  {/if}
  <input bind:this={fileEl} type="file" class="vh" multiple accept={api.DOC_ACCEPT} tabindex="-1" aria-hidden="true" data-testid="doc-file-input" onchange={onPick} />
  {/if}
  {#if libOpen}
    <DocLibrary attachedIds={docs.map(d => d.document_id)} full={docFull} onAdd={addFromLibrary} onDeleted={id => (docs = docs.filter(d => d.document_id !== id))} onBack={() => (libOpen = false)} />
  {/if}
  {#if preview}
    <DocPreview documentId={preview.id} name={preview.name} anchor={preview.anchor} onClose={() => (preview = null)} />
  {/if}
</section>

<style>
  .ask{position:relative;display:flex;flex-direction:column;gap:8px;width:390px;max-width:100%;height:100%;min-height:420px;overflow:hidden;background:var(--rlt-card);border:1px solid var(--rlt-line);border-radius:var(--rlt-rc);box-shadow:var(--rlt-sh2);padding:12px;box-sizing:border-box;color:var(--rlt-text)}
  .ask.flt{width:100%;min-height:0;box-shadow:none;border:0;border-radius:0;background:transparent}
  .ttl{display:flex;justify-content:space-between;align-items:center;gap:8px}
  .ttl b{display:flex;align-items:center;gap:6px;font-size:var(--rlt-fh,14px)}
  .hd{display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap}
  .acts{display:flex;gap:2px;flex-wrap:wrap;align-items:center}
  .vh{position:absolute;width:1px;height:1px;overflow:hidden;clip:rect(0 0 0 0)}
  .list{list-style:none;margin:0;padding:6px;border:1px solid var(--rlt-line);border-radius:var(--rlt-rb);max-height:140px;overflow:auto}
  .log{flex:1 1 0;min-height:0;overflow:auto;display:flex;flex-direction:column;gap:10px;padding:2px}
  .greet{margin:auto;text-align:center}
  .msg{display:flex;flex-direction:column;max-width:92%}
  .msg.user{align-self:flex-end;align-items:flex-end}
  .bub{white-space:pre-wrap;overflow-wrap:anywhere;padding:8px 10px;border-radius:var(--rlt-rb);border:1px solid var(--rlt-line);background:var(--rlt-bg,transparent);font-size:var(--rlt-fs)}
  .bw{position:relative}
  .msg.assistant.completed .bub{padding-bottom:34px}
  .cp{position:absolute;right:6px;bottom:6px;width:26px;height:26px;padding:0;display:inline-flex;align-items:center;justify-content:center;border-radius:var(--rlt-rb);border:1px solid transparent;background:transparent;color:var(--rlt-text2);cursor:pointer}
  .cp:hover{background:var(--rlt-ctl);color:var(--rlt-text)}
  .cp.done{color:var(--rlt-ok)}
  .msg.user .bub{background:var(--rlt-fill);color:var(--rlt-onfill);border-color:transparent}
  .msg.failed .bub:empty{display:none}
  .err{color:var(--rlt-rec);font-size:12px;margin-top:4px}
  .chips,.row{display:flex;gap:6px;align-items:flex-end;flex-wrap:wrap}
  .row .ta{flex:1;min-height:40px;resize:none}
  .risk{display:flex;gap:6px;align-items:center;margin:0}
  .ack{display:flex;gap:6px;align-items:center;margin-top:6px}
  .drop{position:absolute;inset:0;z-index:10;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:6px;text-align:center;padding:28px;border:2px dashed var(--rlt-acc,var(--rlt-fill));border-radius:var(--rlt-rc);background:var(--rlt-card);color:var(--rlt-acc,var(--rlt-fill));pointer-events:none}
  .drop b{color:var(--rlt-text)}.drop span{color:var(--rlt-text2);font-size:12px}
  .cite{display:inline;margin:0 1px;padding:0 5px;border-radius:99px;border:1px solid var(--rlt-acc,var(--rlt-fill));background:transparent;color:var(--rlt-acc,var(--rlt-fill));font-size:11px;font-weight:600;line-height:1.6;cursor:pointer}
  .cite:hover{background:var(--rlt-sel,var(--rlt-ctl))}
  .used{display:flex;flex-direction:column;gap:1px;margin-top:3px;font-size:11px;color:var(--rlt-text2)}
  .used .warn{color:var(--rlt-warn)}
  .strip{display:flex;gap:6px;align-items:center;margin:0}
  .dmenu{position:absolute;left:12px;bottom:56px;width:300px;max-width:calc(100% - 24px);background:var(--rlt-card);border:1px solid var(--rlt-line);border-radius:var(--rlt-rc);box-shadow:var(--rlt-sh2);padding:4px;z-index:9;display:flex;flex-direction:column}
  .dmenu .mi{display:flex;gap:8px;align-items:center;height:32px;width:100%;border:0;background:transparent;border-radius:5px;padding:0 8px;text-align:left;font-size:12px;color:inherit;cursor:pointer}
  .dmenu .mi:hover:not([disabled]){background:var(--rlt-sel,var(--rlt-ctl))}
  .dmenu .mi[disabled]{opacity:.45;cursor:default}
  .dmenu .hint{padding:4px 8px 2px;margin:0}
  .dmenu .hint.e{color:var(--rlt-rec)}
  .banner .bt{flex:1;min-width:0}
  .banner .ba{flex:none;display:flex;flex-direction:column;gap:4px}
  .banner b{font-size:12px}
  .banner .hint{font-size:11px;line-height:1.35}
  .banner{flex:none;display:flex;gap:8px;align-items:center;justify-content:space-between;padding:8px 10px;border:1px solid var(--rlt-warn);border-radius:var(--rlt-rb)}
</style>
