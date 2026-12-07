<script lang="ts">
  // Tab "Tro ly AI" trong Cai dat (phuong an A, US-47). Khoa API chi NHAP VAO: o nhap la mat khau, bi xoa ngay sau khi
  // luu, va giao dien chi biet "da co khoa / chua co" (`has_key`). Khong co duong nao doc khoa tu Keychain ve day.
  import { onMount, onDestroy, tick } from "svelte";
  import { _, locale } from "svelte-i18n";
  import Icon from "../lib/Icon.svelte";
  import LoadError from "../lib/LoadError.svelte";
  import { withTimeout } from "../lib/ipc.ts";
  import * as api from "./api.ts";
  import type { AiSettings, ChipKind, Provider } from "./api.ts";
  import ModelHelpDialog from "./ModelHelpDialog.svelte";
  import { HELP, TOPIC_PROVIDER, providerTopic } from "./model-help.ts";
  import type { HelpTopic } from "./model-help.ts";

  const CHIPS: { kind: ChipKind; label: string; def: string }[] = [
    { kind: "summary", label: "ask.chip.summary", def: "set.ai.p1" },
    { kind: "explain", label: "ask.chip.explain", def: "set.ai.p2" },
    { kind: "action_items", label: "ask.chip.todo", def: "set.ai.p3" },
  ];
  const MAX_PROMPT = 2000;
  const KEYED: Provider[] = ["gemini", "openai"];

  let s = $state<AiSettings | null>(null);
  let defaultProvider = $state<Provider | null>(null);
  let models = $state<Record<string, string>>({});
  let ollamaUrl = $state("");
  let compatUrl = $state("");
  let cliPaths = $state<Record<string, string>>({ claude_cli: "", codex_cli: "", antigravity_cli: "" });
  let compatModels = $state<string[]>([]);
  let compatList = $state<"idle" | "running" | "ok" | "manual">("idle");
  let chars = $state(60000);
  let turns = $state(10);
  let docChars = $state(40000);
  // Session phu (ADR-24): ngan sach ky tu rieng va cong tat gui ten nguoi noi (mac dinh TAT, bat phai xac nhan).
  let sesChars = $state(40000);
  let namesOn = $state(false);
  let namesAsk = $state(false);
  let docStats = $state<api.DocStats | null>(null);
  let prompts = $state<Record<string, string>>({});
  let keyInput = $state<Record<string, string>>({ gemini: "", openai: "", compat: "" });
  let show = $state<Record<string, boolean>>({});
  let test = $state<Record<string, "idle" | "running" | "ok" | string>>({});
  let saved = $state(false);
  let error = $state<string | null>(null);
  let loading = $state(true);
  let loadErr = $state<string | null>(null);
  // Mac dinh don gian (hoan-thien-1 muc 3): 1 danh sach chon model + 1 the cua model dang chon; phan con lai nam trong "Nang cao" (dong san).
  const SIMPLE: Provider[] = ["gemini", "openai", "ollama", "compat"];
  let shownProv = $state<Provider | null>(null);
  let advOpen = $state(false);
  const simpleProvs = $derived(SIMPLE.filter(p => provs.includes(p)));
  const card = $derived(shownProv && simpleProvs.includes(shownProv) ? shownProv : (simpleProvs[0] ?? null));
  const keyedState = (p: Provider) => (KEYED.includes(p) ? (hasKey(p) ? ["ok", "h1.ai.st.saved"] : ["warn", "h1.ai.st.none"]) : ["ok", "h1.ai.st.local"]);
  function pickProv(p: Provider) { shownProv = p; defaultProvider = p; }

  // Nha cung cap hien/chon duoc do backend quyet; Codex TAT mac dinh nen khong nam trong cac danh sach nay (RV 🔴-2).
  const provs = $derived(api.enabledProviders(api.PROVIDERS, s));
  const cliProvs = $derived(api.enabledProviders(api.CLI_PROVIDERS, s));
  const hasKey = (p: Provider) => s?.providers.find(x => x.provider === p)?.has_key ?? false;
  // Endpoint tuong thich khong co model mac dinh gia (AC-57.5): ten model do nguoi dung nhap hoac chon.
  const defModel = (p: Provider) => ({ gemini: "gemini-2.5-flash", openai: "gpt-4.1-mini", ollama: "qwen2.5:1.5b", compat: "", claude_cli: "", codex_cli: "", antigravity_cli: "" })[p];
  // Duong dan CLI nhu phia Rust (`rlt_ai::cli::validate_path_override`): rong la tu do; con lai la duong dan tuyet doi, khong xuong dong.
  const pathOk = (raw: string) => { const t = raw.trim(); return !t || (t.length <= 500 && !/[\u0000-\u001f\u007f]/.test(t) && (t.startsWith("/") || /^[A-Za-z]:[\\/]/.test(t))); };
  const cliPathOk = $derived(cliProvs.every(p => pathOk(cliPaths[p] ?? "")));
  const compatUrlOk = $derived(api.validCompatUrl(compatUrl));
  const compatModelOk = $derived(!!models.compat?.trim());
  const compatHint = $derived(
    compatList === "ok" ? $_("set.compat.models.count", { values: { count: compatModels.length } })
    : compatList === "manual" ? $_("set.compat.models.manual")
    : !compatModelOk ? $_("set.compat.model.required")
    : $_("set.compat.model.hint"));
  const defPrompt = (k: ChipKind) => $_(CHIPS.find(c => c.kind === k)!.def);

  function load(v: AiSettings) {
    s = v; defaultProvider = v.default_provider;
    if (v.default_provider && SIMPLE.includes(v.default_provider)) shownProv = v.default_provider;
    else if (v.default_provider) advOpen = true; // mac dinh la CLI: mo "Nang cao" de thay no
 chars = v.context_max_chars; turns = v.context_max_turns; docChars = v.doc_context_max_chars;
    sesChars = v.ses_context_max_chars; namesOn = v.send_speaker_names; namesAsk = false;
    for (const p of v.providers) models[p.provider] = p.model_name;
    ollamaUrl = v.providers.find(p => p.provider === "ollama")?.base_url ?? "";
    compatUrl = v.providers.find(p => p.provider === "compat")?.base_url ?? api.COMPAT_DEFAULT_URL;
    for (const p of api.CLI_PROVIDERS) cliPaths[p] = v.providers.find(x => x.provider === p)?.base_url ?? "";
    for (const c of v.chip_prompts) prompts[c.chip] = c.prompt ?? defPrompt(c.chip);
  }
  async function refresh() { load(await withTimeout(api.getSettings())); docStats = await api.docStats().catch(() => null); }
  // Ollama / endpoint tuong thich o chinh may nay khong can dong y gui tai lieu, nen khong co gi de thu hoi.
  const LOOPBACK = /^https?:\/\/(localhost|127\.0\.0\.1|\[::1\])(:|\/|$)/i;
  const docConsentRows = $derived(provs.map(p => ({ p, on: s?.providers.find(x => x.provider === p)?.doc_consented ?? false }))
    .map(r => ({ ...r, local: (r.p === "ollama" && LOOPBACK.test(ollamaUrl)) || (r.p === "compat" && LOOPBACK.test(compatUrl)) })));
  // Dong y gui ANH (ADR-22 QD-9): rieng tung nha cung cap; Ollama/tuong thich o may nay khong can. Thu hoi chi o cua so main.
  const imgConsentRows = $derived(provs.map(p => ({ p, on: s?.providers.find(x => x.provider === p)?.image_consented ?? false, can: s?.providers.find(x => x.provider === p)?.accepts_images ?? false }))
    .map(r => ({ ...r, local: (r.p === "ollama" && LOOPBACK.test(ollamaUrl)) || (r.p === "compat" && LOOPBACK.test(compatUrl)) }))
    .filter(r => r.can));
  async function revokeImages(p: Provider) { try { await api.imageRevokeConsent(p); await refresh(); } catch (e) { error = String(e); } }
  const sesConsentRows = $derived(provs.map(p => ({ p, on: s?.providers.find(x => x.provider === p)?.ses_consented ?? false }))
    .map(r => ({ ...r, local: (r.p === "ollama" && LOOPBACK.test(ollamaUrl || "http://localhost:11434")) || (r.p === "compat" && LOOPBACK.test(compatUrl)) })));
  async function revokeSes(p: Provider) { try { await api.sesRevokeConsent(p); await refresh(); } catch (e) { error = String(e); } }
  function toggleNames(on: boolean) { if (on) namesAsk = true; else { namesOn = false; namesAsk = false; } }
  async function revokeDocs(p: Provider) { try { await api.docRevokeConsent(p); await refresh(); } catch (e) { error = String(e); } }
  async function firstLoad() {
    loading = true; loadErr = null;
    try { await refresh(); } catch (e) { loadErr = e === "ipc_timeout" ? "set.load.timeout" : "set.load.err"; }
    loading = false;
  }

  async function saveKey(p: Provider) {
    const v = keyInput[p].trim();
    if (!v) return;
    error = null;
    try { await api.setApiKey(p, v); keyInput[p] = ""; show[p] = false; await refresh(); }
    catch (e) { error = String(e); }
  }
  async function removeKey(p: Provider) {
    try { await api.clearApiKey(p); await refresh(); } catch (e) { error = String(e); }
  }
  async function runTest(p: Provider) {
    test[p] = "running";
    try { await persist(); await api.testConnection(p); test[p] = "ok"; }
    catch (e) { test[p] = String(e); }
  }
  // Dang nhap CLI trong app. Backend giu link/ma; day chi hien, mo, chep va nhap ma dan. Khong ghi nhat ky, khong luu.
  let login = $state<api.LoginSnapshot | null>(null);
  let loginFor = $state<Provider | null>(null);
  let loginErr = $state<string | null>(null);
  let pasted = $state("");
  let copied = $state(false);
  let timer: ReturnType<typeof setInterval> | null = null;
  const busy = $derived(api.loginActive(login));
  function stopPoll() { if (timer) { clearInterval(timer); timer = null; } }
  async function poll() {
    try {
      login = await api.loginPoll();
      if (!api.loginActive(login)) {
        stopPoll();
        if (login?.phase === "done") { test[loginFor ?? "claude_cli"] = "idle"; if (loginFor) void recheck(loginFor); }
      }
    } catch { stopPoll(); }
  }
  async function startLogin(p: Provider) {
    loginErr = null; pasted = ""; copied = false; loginFor = p; login = null;
    try { await persist(); await api.loginStart(p); } catch (e) { loginErr = String(e); return; }
    await poll(); stopPoll(); timer = setInterval(poll, 1000);
  }
  async function sendCode() {
    const v = pasted.trim(); if (!v) return;
    try { await api.loginCode(v); pasted = ""; loginErr = null; await poll(); } catch (e) { loginErr = String(e); }
  }
  async function cancelLogin() { try { await api.loginCancel(); } catch { /* da dung */ } await poll(); }
  async function openLogin() { try { await api.loginOpen(); } catch (e) { loginErr = String(e); } }
  async function copyLink() {
    if (!login?.url) return;
    try { await navigator.clipboard.writeText(login.url); copied = true; setTimeout(() => (copied = false), 2000); } catch { loginErr = "login_copy_failed"; }
  }
  async function copyDeviceCode() {
    if (!login?.device_code) return;
    try { await navigator.clipboard.writeText(login.device_code); codeCopied = true; setTimeout(() => (codeCopied = false), 2000); } catch { loginErr = "login_copy_failed"; }
  }
  let codeCopied = $state(false);
  const remainingText = (n: number) => $_("set.login.remaining", { values: { time: `${Math.floor(n / 60)}:${String(n % 60).padStart(2, "0")}` } });
  // Tu do CLI khi mo tab: duong dan, phien ban, trang thai dang nhap (theo ma thoat cua CLI, KHONG doc file token).
  let cli = $state<Partial<Record<Provider, api.CliInfo | "checking">>>({});
  async function recheck(p: Provider) {
    cli[p] = "checking";
    try { cli[p] = await api.cliStatus(p); } catch { cli[p] = { path: null, version: null, status: "unknown" }; }
    if (info(p)?.status === "not_installed") { try { instInfo[p] = await api.installInfo(p); } catch { /* khong co lenh cai de hien */ } }
  }
  // Cai CLI trong app. Lenh/trang cai la hang so o backend; day chi hoi dong y, hien tien trinh va goi lai kiem tra.
  let instInfo = $state<Partial<Record<Provider, api.InstallInfo>>>({});
  let confirmFor = $state<Provider | null>(null);
  let inst = $state<api.InstallSnapshot | null>(null);
  let instFor = $state<Provider | null>(null);
  let instErr = $state<string | null>(null);
  let instNote = $state<{ p: Provider; key: string; command?: string; url?: string } | null>(null);
  let instTimer: ReturnType<typeof setInterval> | null = null;
  const instBusy = $derived(api.installActive(inst));
  function stopInstPoll() { if (instTimer) { clearInterval(instTimer); instTimer = null; } }
  async function pollInstall() {
    try {
      inst = await api.installPoll();
      if (!api.installActive(inst)) {
        stopInstPoll();
        if (inst?.phase === "done" && instFor) {
          const p = instFor; await recheck(p);
          if (info(p)?.status === "not_installed") instNote = { p, key: "set.install.notfound" };
        }
      }
    } catch { stopInstPoll(); }
  }
  async function runInstall(p: Provider) {
    confirmFor = null; instErr = null; instNote = null; instFor = p; inst = null;
    try { await api.installStart(p); } catch (e) { instErr = String(e); return; }
    await pollInstall(); stopInstPoll(); if (api.installActive(inst)) instTimer = setInterval(pollInstall, 1000);
  }
  const noteText = (n: { key: string; url?: string }) => $_(n.key, { values: { url: n.url ?? "" } });
  async function cancelInstall() { try { await api.installCancel(); } catch { /* da dung */ } await pollInstall(); }
  async function copyAndOpen(p: Provider) {
    const cmd = instInfo[p]?.command; instNote = null;
    if (!cmd) return;
    let ok = true;
    try { await navigator.clipboard.writeText(cmd); } catch { ok = false; }
    try { await api.installOpenPage(p); instNote = { p, key: ok ? "set.install.copied" : "set.install.copyfail", command: cmd }; }
    catch { instNote = { p, key: "set.install.openfail", command: cmd, url: instInfo[p]?.page }; }
  }
  async function recheckSaved(p: Provider) { try { await persist(); } catch { /* van kiem theo cai dat cu */ } await recheck(p); }
  const info = (p: Provider): api.CliInfo | null => { const v = cli[p]; return v && v !== "checking" ? v : null; };
  const foundText = (p: Provider) => $_("set.cli.found", { values: { path: info(p)?.path ?? "", version: info(p)?.version ?? "" } });
  const stKey = (p: Provider) => { const v = cli[p]; return api.cliStatusKey(!v || v === "checking" ? "checking" : v.status); };
  // M1: roi tab giua chung dang nhap thi huy, de khong con tien trinh CLI chay ngam.
  onDestroy(() => { stopPoll(); stopInstPoll(); if (instBusy) void api.installCancel().catch(() => {}); if (busy) void api.loginCancel().catch(() => {}); });
  async function persist() {
    const input: api.AiSettingsInput = {
      default_provider: defaultProvider,
      context_max_chars: Number(chars), doc_context_max_chars: Number(docChars), context_max_turns: Number(turns),
      ses_context_max_chars: Number(sesChars), send_speaker_names: namesOn,
      providers: provs.map(p => ({
        provider: p,
        model_name: models[p]?.trim() && models[p].trim() !== defModel(p) ? models[p].trim() : null,
        base_url: p === "ollama" ? (ollamaUrl.trim() || null) : p === "compat" ? (compatUrl.trim() || null) : api.isCli(p) ? (cliPaths[p]?.trim() || null) : null,
      })),
      chip_prompts: CHIPS.map(c => ({ chip: c.kind, prompt: prompts[c.kind]?.trim() && prompts[c.kind].trim() !== defPrompt(c.kind) ? prompts[c.kind].trim() : null })),
    };
    await withTimeout(api.saveSettings(input));
  }
  async function save() {
    error = null; saved = false;
    try { await persist(); await refresh(); saved = true; } catch (e) { error = String(e); }
  }
  function resetTab() {
    defaultProvider = null; shownProv = null; chars = 60000; docChars = 40000; sesChars = 40000; namesOn = false; namesAsk = false; turns = 10;
    for (const p of provs) models[p] = defModel(p);
    ollamaUrl = "http://localhost:11434";
    compatUrl = api.COMPAT_DEFAULT_URL; compatModels = []; compatList = "idle";
    for (const p of cliProvs) cliPaths[p] = "";
    for (const c of CHIPS) prompts[c.kind] = defPrompt(c.kind);
  }
  const testText = (p: Provider) => {
    const t = test[p];
    if (!t || t === "idle") return "";
    if (t === "running") return $_("ai.test.running");
    if (t === "ok") return $_("ai.test.ok");
    return $_(api.errKey(t, p));
  };
  // Lay danh sach model tu `GET {base}/models` (AC-57.4). Loi thi KHONG bao do: chi chuyen sang nhap tay.
  async function loadModels() {
    compatList = "running"; compatModels = [];
    try { await persist(); compatModels = await api.listModels("compat"); compatList = compatModels.length ? "ok" : "manual"; }
    catch { compatList = "manual"; }
  }
  // Doi ngon ngu thi prompt mac dinh (chua sua) doi theo.
  $effect(() => { void $locale; if (s) for (const c of s.chip_prompts) if (c.prompt === null) prompts[c.chip] = defPrompt(c.chip); });

  // Huong dan cai dat tung model (nut "?"): hop thoai dung ngan xep lop Esc; dong thi tra tieu diem ve dung nut "?" da mo no (AC-HM-05).
  let helpTopic_ = $state<HelpTopic | null>(null);
  let helpOpener: HTMLElement | null = null;
  const helpTopic = (p: Provider): HelpTopic | null => providerTopic(p);
  const kindOf = (p: Provider) => HELP[providerTopic(p) ?? "gemini"].kind;
  function openHelp(t: HelpTopic, el: HTMLElement) { helpOpener = el; helpTopic_ = t; }
  function closeHelp() { helpTopic_ = null; const el = helpOpener; helpOpener = null; void tick().then(() => el?.focus()); }
  function goKeyField(t: HelpTopic) {
    const p = TOPIC_PROVIDER[t];
    helpTopic_ = null; helpOpener = null;
    if (SIMPLE.includes(p)) shownProv = p; // the key card of a simple provider shows only while it is the shown one
    void tick().then(() => { const f = document.querySelector<HTMLInputElement>(`[data-keyfield="${p}"]`); f?.scrollIntoView({ block: "center" }); f?.focus(); });
  }

  onMount(() => { void firstLoad().then(() => { for (const p of cliProvs) void recheck(p); }); });
</script>

{#if s}
<div class="card">
  <h4>{$_("h1.ai.title")}</h4>
  <fieldset class="aifs" data-testid="ai-simple">
    <legend>{$_("h1.ai.default")}</legend>
    <p class="hint">{$_("h1.ai.default.hint")}</p>
    {#each simpleProvs as p (p)}
      {@const st = keyedState(p)}
      <div class="aipick {card === p ? 'sel' : ''}">
        <label><input type="radio" name="ai-prov" value={p} checked={defaultProvider === p} data-testid="ai-prov-{p}" onchange={() => pickProv(p)} /><span>{$_("h1.ai.p." + p)}</span></label>
        <span class="bd {st[0]}">{$_(st[1])}</span>
      </div>
    {/each}

  <div class="aicard" data-testid="ai-card-{card}">
    {#each KEYED as p (p)}
      {#if card === p}
      <div class="card">
        <h4>{$_(api.providerLabelKey(p))}</h4>
        <div class="rw"><b>{$_("set.apikey")}</b>
          <div class="rr">
            <label class="fld {hasKey(p) ? '' : 'err'}"><Icon name="key" />
              <input type={show[p] ? "text" : "password"} data-keyfield={p} autocomplete="off" spellcheck="false" aria-label={$_("set.apikey")}
                placeholder={hasKey(p) ? $_("ai.key.saved") : $_("set.key.none")} bind:value={keyInput[p]} />
              <button type="button" class="btn icon sm ghost" aria-label={$_("set.key.show")} onclick={() => (show[p] = !show[p])}><Icon name="eye" /></button>
            </label>
            {#if hasKey(p)}<span class="bd ok">{$_("ai.key.saved")}</span>{/if}
          </div>
        </div>
        <div class="rr" style="padding:6px 0">
          <button type="button" class="btn sm primary" disabled={!keyInput[p].trim()} onclick={() => saveKey(p)}>{$_("ai.key.save")}</button>
          {#if hasKey(p)}<button type="button" class="btn sm danger" onclick={() => removeKey(p)}>{$_("ai.key.remove")}</button>{/if}
        </div>
        <div class="rw"><b>{$_("set.model.name")}</b>
          <div class="rr"><label class="fld"><input aria-label={$_("set.model.name")} bind:value={models[p]} /></label>
            <button type="button" class="btn sm ghost" onclick={() => (models[p] = defModel(p))}><Icon name="refresh" />{$_("common.default")}</button></div>
        </div>
        <div class="rr" style="padding-top:6px">
          <button type="button" class="btn sm" disabled={!hasKey(p) || test[p] === "running"} onclick={() => runTest(p)}>{$_("set.test")}</button>
          <span class="hint" role="status">{testText(p)}</span>
        </div>
      </div>
      {/if}
    {/each}

  {#if card === "compat"}
  <div class="card" style="margin-top:14px" data-testid="compat-card">
    <h4>{$_("set.compat.title")}</h4>
    <div class="rw"><b>{$_("set.compat.url")}</b>
      <div class="rr"><label class="fld {compatUrlOk ? '' : 'err'}"><input aria-label={$_("set.compat.url")} aria-invalid={!compatUrlOk} autocomplete="off" spellcheck="false" bind:value={compatUrl} /></label>
        <button type="button" class="btn sm ghost" onclick={() => (compatUrl = api.COMPAT_DEFAULT_URL)}><Icon name="refresh" />{$_("common.default")}</button></div></div>
    <p class="hint" role={compatUrlOk ? undefined : "alert"}>{compatUrlOk ? $_("set.compat.url.hint") : $_("set.compat.url.bad")}</p>
    <div class="rw"><b>{$_("set.model.name")}</b>
      <div class="rr"><label class="fld"><input list="compat-models" aria-label={$_("set.model.name")} autocomplete="off" spellcheck="false" bind:value={models.compat} /></label>
        <datalist id="compat-models">{#each compatModels as m (m)}<option value={m}></option>{/each}</datalist>
        <button type="button" class="btn sm" disabled={!compatUrlOk || compatList === "running"} onclick={loadModels}>{$_("set.compat.models.load")}</button></div></div>
    <p class="hint" role="status">{compatHint}</p>
    <div class="rw"><b>{$_("set.compat.key")}</b>
      <div class="rr">
        <label class="fld"><Icon name="key" />
          <input data-keyfield="compat" type={show.compat ? "text" : "password"} autocomplete="off" spellcheck="false" aria-label={$_("set.compat.key")}
            placeholder={hasKey("compat") ? $_("ai.key.saved") : $_("set.compat.key.none")} bind:value={keyInput.compat} />
          <button type="button" class="btn icon sm ghost" aria-label={$_("set.key.show")} onclick={() => (show.compat = !show.compat)}><Icon name="eye" /></button>
        </label>
        {#if hasKey("compat")}<span class="bd ok">{$_("ai.key.saved")}</span>{/if}
      </div>
    </div>
    <div class="rr" style="padding:6px 0">
      <button type="button" class="btn sm primary" disabled={!keyInput.compat.trim()} onclick={() => saveKey("compat")}>{$_("ai.key.save")}</button>
      {#if hasKey("compat")}<button type="button" class="btn sm danger" onclick={() => removeKey("compat")}>{$_("ai.key.remove")}</button>{/if}
    </div>
    <div class="rr" style="padding-top:6px">
      <button type="button" class="btn sm" disabled={!compatUrlOk || !compatModelOk || test.compat === "running"} onclick={() => runTest("compat")}>{$_("set.test")}</button>
      <span class="hint" role="status">{testText("compat")}</span>
    </div>
    <p class="hint">{$_("set.compat.need")}</p>
    <p class="hint">{$_("set.compat.privacy")}</p>
  </div>
  {/if}

  {#if card === "ollama"}
  <div class="card" style="margin-top:14px">
    <h4>{$_("set.ollama.local")}</h4>
    <div class="rw"><b>{"URL"}</b><div class="rr"><label class="fld"><input aria-label={"URL"} bind:value={ollamaUrl} /></label></div></div>
    <div class="rw"><b>{$_("set.model.name")}</b>
      <div class="rr"><label class="fld"><input aria-label={$_("set.model.name")} bind:value={models.ollama} /></label>
        <button type="button" class="btn sm ghost" onclick={() => (models.ollama = defModel("ollama"))}><Icon name="refresh" />{$_("common.default")}</button></div></div>
    <div class="rr" style="padding-top:6px">
      <button type="button" class="btn sm" disabled={test.ollama === "running"} onclick={() => runTest("ollama")}>{$_("set.test")}</button>
      <span class="hint" role="status">{testText("ollama")}</span>
    </div>
    <p class="hint">{$_("set.ollama.need")}</p>
  </div>
  {/if}
  </div>
  </fieldset>
</div>

<details class="card aiadv" data-testid="ai-adv" bind:open={advOpen}>
  <summary>{$_("h1.ai.adv")} <span class="hint" style="margin:0 0 0 8px;font-weight:400">{$_("h1.ai.adv.hint")}</span></summary>
  <div class="rw" style="margin-top:10px" data-testid="ai-default-full">
    <div><b>{$_("set.ai.default.hint")}</b><small>{$_("set.ai.default.note")}</small></div>
  </div>
  <div class="mrows" role="radiogroup" aria-label={$_("ask.model.pick")} data-testid="model-radiogroup">
    <div class="mrow" class:on={defaultProvider === null}>
      <label><input type="radio" name="default-model" value="" checked={defaultProvider === null} onchange={() => (defaultProvider = null)} /><span class="nm">{$_("ask.model.none")}</span></label>
      <span class="ph"></span>
    </div>
    {#each provs as p (p)}
      {@const t = helpTopic(p)}
      <div class="mrow" class:on={defaultProvider === p}>
        <label><input type="radio" name="default-model" value={p} checked={defaultProvider === p} onchange={() => { defaultProvider = p; if (SIMPLE.includes(p)) shownProv = p; }} />
          <span class="nm">{$_(api.providerLabelKey(p))}</span><span class="tp">{$_("help.model.kind." + kindOf(p))}</span></label>
        {#if t}
          {@const lab = $_("help.model.btn", { values: { provider: $_(api.providerLabelKey(p)) } })}
          <button type="button" class="qbtn" data-testid="model-help-{t}" aria-haspopup="dialog" aria-label={lab} title={lab} onclick={(e) => openHelp(t, e.currentTarget)}><Icon name="help" /></button>
        {/if}
      </div>
    {/each}
  </div>
  {#if cliProvs.length}<p class="hint risk" data-testid="cli-risk" style="margin-top:14px"><Icon name="warn" /> {$_("set.cli.risk")}</p>{/if}
  {#each cliProvs as p (p)}
  <div class="card" style="margin-top:8px" data-testid="cli-card-{p}">
    <h4>{$_(api.cliKey("set.cli.title", p))}</h4>
    <div class="rw" data-testid="cli-status-{p}">
      <div>
        <span class="bd {info(p)?.status === 'ready' ? 'ok' : ''}" role="status" data-testid="cli-st-{p}">{$_(stKey(p))}</span>
        {#if info(p)?.path}
          <small data-testid="cli-found-{p}">{foundText(p)}</small>
        {/if}
      </div>
      <div class="rr">
        {#if api.signInPrimary(p, info(p))}
          <button type="button" class="btn sm primary" disabled={busy} onclick={() => startLogin(p)}>{$_("set.login.btn")}</button>
        {/if}
        <button type="button" class="btn sm ghost" disabled={cli[p] === "checking" || (busy && loginFor === p)} onclick={() => recheckSaved(p)}><Icon name="refresh" />{$_("set.cli.recheck")}</button>
      </div>
    </div>
    {#if info(p)?.status === "not_installed"}
      <p class="hint" data-testid="cli-install-{p}">{$_(api.cliKey("set.cli.install", p))}</p>
      {#if instInfo[p]}
      <div class="rr" style="padding:6px 0" data-testid="install-btns-{p}">
        {#if api.canInstallHere(p)}
          <button type="button" class="btn sm primary" data-testid="install-run-{p}" disabled={!instInfo[p].can_run || instBusy || confirmFor === p} onclick={() => { confirmFor = p; instNote = null; }}>{$_("set.install.run")}</button>
        {/if}
        <button type="button" class="btn sm" data-testid="install-copy-{p}" onclick={() => copyAndOpen(p)}>{$_("set.install.copyopen")}</button>
      </div>
      {#if instInfo[p].npm_missing}<p class="hint errbox" role="alert" data-testid="install-nonpm-{p}">{$_("set.install.nonpm")}</p>{/if}
      {#if confirmFor === p}
      <div class="hint" role="alertdialog" aria-label={$_("set.install.confirm.title")} data-testid="install-confirm-{p}">
        <p><b>{$_("set.install.confirm.title")}</b></p>
        <p>{$_("set.install.confirm.body")}</p>
        <code class="mono" style="word-break:break-all" data-testid="install-confirm-cmd-{p}">{instInfo[p].command}</code>
        <div class="rr" style="padding-top:6px">
          <button type="button" class="btn sm primary" data-testid="install-confirm-ok-{p}" onclick={() => runInstall(p)}>{$_("set.install.confirm.ok")}</button>
          <button type="button" class="btn sm" data-testid="install-confirm-no-{p}" onclick={() => (confirmFor = null)}>{$_("set.install.confirm.no")}</button>
        </div>
      </div>
      {/if}
      {/if}
      {#if instFor === p && (inst || instErr)}
      <div class="hint {instErr || inst?.phase === 'failed' ? 'errbox' : ''}" role="status" data-testid="install-state-{p}">
        {#if instErr}<span role="alert">{$_(api.installErrKey(instErr))}</span>
        {:else if inst?.phase === "running"}{$_("set.install.running")}
          <div class="rr" style="padding-top:6px"><button type="button" class="btn sm" data-testid="install-cancel-{p}" onclick={cancelInstall}>{$_("set.install.cancel")}</button></div>
        {:else if inst?.phase === "done"}{$_("set.install.done")}
        {:else if inst?.phase === "cancelled"}{$_("set.install.cancelled")}
        {:else if inst?.phase === "failed"}<span role="alert">{$_(api.installErrKey(inst.error))}</span>{/if}
        {#if inst?.tail.length}<pre class="mono" style="white-space:pre-wrap;margin:4px 0 0" data-testid="install-tail-{p}">{inst.tail.join("\n")}</pre>{/if}
      </div>
      {/if}
      {#if instNote?.p === p}
      <p class="hint" role="status" data-testid="install-note-{p}">{noteText(instNote)}{#if instNote.command && instNote.key !== "set.install.openfail"}<br /><code class="mono" style="word-break:break-all" data-testid="install-note-cmd-{p}">{instNote.command}</code>{/if}</p>
      {/if}
    {:else if info(p)?.status === "not_logged_in" || info(p)?.status === "unknown"}
      <p class="hint" data-testid="cli-help-{p}">{$_(api.cliKey("set.cli.notloggedin.help", p))}</p>
    {/if}
    {#if api.canLogin(p)}
    {#if busy && loginFor === p}
    <div class="rr" style="padding-top:6px" data-testid="login-{p}">
      <button type="button" class="btn sm" onclick={cancelLogin}>{$_("set.login.cancel")}</button>
    </div>
    {:else if !api.signInPrimary(p, info(p)) && info(p)?.status === "ready"}
    <div class="rr" style="padding-top:6px" data-testid="login-{p}">
      <button type="button" class="btn sm ghost" disabled={busy} onclick={() => startLogin(p)}>{$_("set.login.again")}</button>
    </div>
    {/if}
    {#if loginFor === p && (login || loginErr)}
      <div class="hint" role="status" data-testid="login-state-{p}">
        {#if loginErr}<span role="alert">{$_(api.loginErrKey(loginErr, p))}</span>
        {:else if login?.phase === "starting"}{$_("set.login.starting")}
        {:else if login?.phase === "done"}{$_("set.login.done")}
        {:else if login?.phase === "cancelled"}{$_("set.login.cancelled")}
        {:else if login?.phase === "failed"}<span role="alert">{$_(api.loginErrKey(login.error, p))}</span>
        {:else if login?.phase === "verifying"}{$_("set.login.verifying")}
        {:else if login}
          {#if login.device_code}
            <p>{$_("set.login.devicecode")}</p>
            <div class="rr" style="padding:4px 0">
              <b class="mono" style="font-size:1.8em;letter-spacing:0.12em" data-testid="login-device-code">{login.device_code}</b>
              <button type="button" class="btn sm" onclick={copyDeviceCode}>{codeCopied ? $_("set.login.copied") : $_("set.login.copycode")}</button>
            </div>
          {/if}
          {#if login.url}
            <p>{$_("set.login.link")}</p>
            <code class="mono" style="word-break:break-all" data-testid="login-url">{login.url}</code>
            <div class="rr" style="padding-top:6px">
              <button type="button" class="btn sm primary" onclick={openLogin}>{login.device_code ? $_("set.login.opendevice") : $_("set.login.open")}</button>
              <button type="button" class="btn sm" onclick={copyLink}>{copied ? $_("set.login.copied") : $_("set.login.copy")}</button>
            </div>
          {:else}{$_("set.login.starting")}{/if}
          {#if login.needs_code}
            <div class="rw"><b>{$_("set.login.code")}</b>
              <div class="rr"><label class="fld"><input aria-label={$_("set.login.code")} type="password" autocomplete="off" spellcheck="false" bind:value={pasted} /></label>
                <button type="button" class="btn sm primary" disabled={!pasted.trim() || login.phase === "code_sent"} onclick={sendCode}>{$_("set.login.verify")}</button></div></div>
          {/if}
          <p>{remainingText(login.remaining_secs)}</p>
        {/if}
      </div>
    {/if}
    {:else if p === "antigravity_cli"}
    <p class="hint" data-testid="agy-signin-note">{$_("set.cli.signin.agy")}</p>
    {/if}
    <details class="adv" data-testid="cli-adv-{p}">
      <summary>{$_("set.cli.adv")}</summary>
      <div class="rw"><b>{$_(api.cliKey("set.cli.path", p))}</b>
        <div class="rr"><label class="fld {pathOk(cliPaths[p] ?? '') ? '' : 'err'}"><input aria-label={$_(api.cliKey("set.cli.path", p))} aria-invalid={!pathOk(cliPaths[p] ?? "")} autocomplete="off" spellcheck="false" bind:value={cliPaths[p]} /></label></div></div>
      <p class="hint">{$_(api.cliKey("set.cli.path.hint", p))}</p>
      <div class="rr" style="padding-top:6px">
        <button type="button" class="btn sm" disabled={!pathOk(cliPaths[p] ?? "") || test[p] === "running"} onclick={() => runTest(p)}>{$_("set.test")}</button>
        <span class="hint" role="status">{testText(p)}</span>
      </div>
    </details>
    {#if !pathOk(cliPaths[p] ?? "")}<p class="hint" role="alert">{$_("set.cli.path.bad")}</p>{/if}
    <p class="hint">{$_(api.cliKey("set.cli.need", p))}</p>
  </div>
  {/each}

<div class="card">
  <h4>{$_("set.ai.prompts")}</h4>
  {#each CHIPS as c (c.kind)}
    <div class="lab"><span>{$_(c.label)}</span><button type="button" class="btn sm ghost" onclick={() => (prompts[c.kind] = defPrompt(c.kind))}>{$_("common.restore")}</button></div>
    <textarea class="ta" rows="2" maxlength={MAX_PROMPT} aria-label={$_(c.label)} bind:value={prompts[c.kind]}></textarea>
    <div class="cnt">{(prompts[c.kind] ?? "").length} / {MAX_PROMPT}</div>
  {/each}
</div>

<div class="card">
  <h4>{$_("set.ai.ctx")}</h4>
  <div class="rw"><b>{$_("set.ai.chars")}</b><div class="rr"><label class="fld"><input type="number" min="2000" max="200000" step="1000" aria-label={$_("set.ai.chars")} bind:value={chars} /></label><span class="hint">{$_("set.ai.chars.range")}</span></div></div>
  <div class="rw"><b>{$_("set.ai.turns")}</b><div class="rr"><label class="fld"><input type="number" min="0" max="20" aria-label={$_("set.ai.turns")} bind:value={turns} /></label><span class="hint">{$_("set.ai.turns.range")}</span></div></div>
</div>

<div class="card" data-testid="doc-settings">
  <h4>{$_("set.doc.title")}</h4>
  <p class="hint">{$_("set.doc.hint")}</p>
  <div class="rw"><b>{$_("set.doc.chars")}</b><div class="rr"><label class="fld"><input type="number" min="5000" max="200000" step="1000" aria-label={$_("set.doc.chars")} bind:value={docChars} /></label><span class="hint">{$_("set.doc.chars.hint")}</span></div></div>
  {#if docStats}<p class="hint" data-testid="doc-stats">{$_("set.doc.stats", { values: { n: docStats.count, chars: docStats.total_md_chars.toLocaleString($locale === "pt-PT" ? "pt-PT" : "en") } })}</p>{/if}
  {#each docConsentRows as r (r.p)}
    <div class="rw"><b>{$_("set.doc.consent", { values: { provider: $_(api.providerLabelKey(r.p)) } })}</b>
      <div class="rr"><span class="hint">{$_(r.on ? "set.doc.consent.on" : "set.doc.consent.off")}</span>
        {#if r.on && !r.local}<button type="button" class="btn sm" onclick={() => revokeDocs(r.p)}>{$_("set.doc.revoke")}</button>{/if}</div></div>
  {/each}
  <div class="rw" data-testid="ses-budget-row"><b>{$_("settings.ses.budget")}</b><div class="rr"><label class="fld"><input type="number" min="5000" max="200000" step="1000" aria-label={$_("settings.ses.budget")} bind:value={sesChars} data-testid="ses-budget" /></label></div></div>
  <div class="rw" data-testid="ses-names-row"><b>{$_("settings.ses.names")}</b>
    <div class="rr"><label class="fld"><input type="checkbox" role="switch" checked={namesOn || namesAsk} aria-label={$_("settings.ses.names")} data-testid="ses-names" onchange={e => toggleNames(e.currentTarget.checked)} /></label></div></div>
  {#if namesAsk}
    <div class="hint" role="alertdialog" aria-label={$_("settings.ses.names")} data-testid="ses-names-confirm">
      <p>{$_("settings.ses.names.warn")}</p>
      <div class="rr">
        <button type="button" class="btn sm primary" data-testid="ses-names-ok" onclick={() => { namesOn = true; namesAsk = false; }}>{$_("settings.ses.names.confirm")}</button>
        <button type="button" class="btn sm" onclick={() => (namesAsk = false)}>{$_("common.cancel")}</button>
      </div>
    </div>
  {:else if namesOn}<p class="hint" data-testid="ses-names-warn">{$_("settings.ses.names.warn")}</p>{/if}
  {#each sesConsentRows as r (r.p)}
    <div class="rw" data-testid="ses-consent-row"><b>{$_(api.providerLabelKey(r.p))}</b>
      <div class="rr"><span class="hint">{$_(r.on ? "set.doc.consent.on" : "set.doc.consent.off")}</span>
        {#if r.on && !r.local}<button type="button" class="btn sm" data-testid={`ses-revoke-${r.p}`} onclick={() => revokeSes(r.p)}>{$_("settings.ses.revoke")}</button>{/if}</div></div>
  {/each}
  {#each imgConsentRows as r (r.p)}
    <div class="rw" data-testid="img-consent-row"><b>{$_("set.img.consent", { values: { provider: $_(api.providerLabelKey(r.p)) } })}</b>
      <div class="rr"><span class="hint">{$_(r.on ? "set.img.consent.on" : "set.img.consent.off")}</span>
        {#if r.on && !r.local}<button type="button" class="btn sm" data-testid={`img-revoke-${r.p}`} onclick={() => revokeImages(r.p)}>{$_("ask.img.consent_revoke")}</button>{/if}</div></div>
  {/each}
</div>
</details>

<div class="tl2">
  <button type="button" class="btn primary" disabled={!compatUrlOk || !cliPathOk} onclick={save}>{$_("ai.settings.save")}</button>
  <button type="button" class="btn" onclick={resetTab}><Icon name="refresh" />{$_("set.reset.tab")}</button>
  <span class="hint">{$_("set.reset.nokey")}</span>
  {#if saved}<span class="bd ok" role="status">{$_("ai.settings.saved")}</span>{/if}
  {#if error}<span class="bd rec" role="alert">{$_(error === "ipc_timeout" ? "set.load.timeout" : api.errKey(error))}</span>{/if}
</div>
{:else if loadErr}
  <LoadError message={$_(loadErr)} busy={loading} onretry={firstLoad} />
{:else}
  <p class="hint" role="status">{$_("common.loading")}</p>
{/if}

{#if helpTopic_}
  <ModelHelpDialog topic={helpTopic_} onClose={closeHelp} onGoField={() => goKeyField(helpTopic_!)} />
{/if}

<style>
  .mrows { border: 1px solid var(--rlt-line); border-radius: var(--rlt-rc); background: var(--rlt-card); padding: 6px; margin: 4px 0 8px; }
  .mrow { display: flex; align-items: center; gap: 6px; min-height: 34px; border-radius: var(--rlt-rb); padding: 0 4px 0 8px; }
  .mrow:hover { background: var(--rlt-ctl); }
  .mrow.on { background: var(--rlt-sel); }
  .mrow label { flex: 1; min-width: 0; display: flex; align-items: center; gap: 8px; min-height: 32px; cursor: pointer; }
  .mrow input { margin: 0; accent-color: var(--rlt-fill); }
  .mrow .nm { overflow-wrap: anywhere; }
  .mrow .ph { width: 28px; flex: none; }
  .tp { font: 600 10px var(--rlt-font); padding: 1px 7px; border-radius: 99px; border: 1px solid var(--rlt-line); color: var(--rlt-text2); white-space: nowrap; }
  .qbtn { flex: none; width: 28px; height: 28px; padding: 0; border: 0; border-radius: 50%; background: transparent; color: var(--rlt-text2); display: grid; place-items: center; cursor: pointer; }
  .qbtn:hover { color: var(--rlt-acc); background: var(--rlt-card); }
  .qbtn :global(.i) { width: 20px; height: 20px; }
</style>
