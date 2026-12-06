<script lang="ts">
  // "Hoi AI qua Javis" (ADR-25) trong tab Javis cua Cai dat. Dung 13 lenh javis_ask_* (chi cua so main co du; cua so ask-ai chi co 4, D-4).
  // TOKEN CHI DI MOT CHIEU: o nhap -> javisSetToken -> o nhap xoa ngay. Giao dien chi biet `token_saved` va khong bao gio nhan token ve.
  import { onDestroy, onMount } from "svelte";
  import { _ } from "../i18n/index.ts";
  import Icon from "../lib/Icon.svelte";
  import { errCode } from "../lib/api.ts";
  import * as api from "../ai/api.ts";
  import { javisSettingsErrKey } from "../ai/javis-ui.ts";
  import JavisSheets from "../ai/JavisSheets.svelte";
  import { pushLayer } from "../lib/layers.svelte.ts";

  const MAX_BRAINS = 10;
  const FIELD_MAX = 200;

  let cfg = $state<api.JavisSettings | null>(null);
  let addr = $state("");
  let agent = $state("");
  let project = $state("");
  let tokenInput = $state("");
  let busy = $state(false);
  let note = $state<{ field: "addr" | "token" | "brain" | "agent" | "test" | "verify"; code: string } | null>(null);
  // Hop xac nhan: "token mo moi brain" (khi luu token), "dia chi mang noi bo" (Rust tra javis_lan_confirm_required).
  let dlg = $state<null | "save" | "lan" | "verify">(null);
  let form = $state<null | { id: number | null; label: string; path: string; err: "short" | "dup" | "limit" | null }>(null);
  let removeId = $state<number | null>(null);
  let test = $state<null | { phase: "loading" } | { phase: "ok"; version: string | null; at: string } | { phase: "err"; code: string }>(null);
  let wait = $state(0);
  let timer: ReturnType<typeof setInterval> | undefined;
  let verifying = $state(false);
  let verifyRes = $state<null | { state: "verified" | "mismatch" | "unconfirmed"; reported: string | null }>(null);

  const brains = $derived(cfg?.brains ?? []);
  const def = $derived(brains.find(b => b.is_default) ?? null);
  const tokenSaved = $derived(!!cfg?.token_saved);
  const savedAddr = $derived(!!cfg?.base_url);
  const ready = $derived(savedAddr && tokenSaved && !!def);
  const addrDirty = $derived(addr.trim() !== (cfg?.base_url ?? ""));
  const metaDirty = $derived(agent.trim() !== (cfg?.agent ?? "") || project.trim() !== (cfg?.project ?? ""));
  const lan = $derived(cfg?.url_class === "lan" && cfg.lan_confirmed);

  function adopt(c: api.JavisSettings) {
    cfg = c;
    addr = c.base_url ?? "";
    agent = c.agent ?? "";
    project = c.project ?? "";
  }
  async function refresh() { try { adopt(await api.javisGetConfig()); } catch (e) { note = { field: "addr", code: errCode(e) }; } }
  onMount(() => { void refresh(); });
  onDestroy(() => { if (timer) clearInterval(timer); });

  /** Ma loi -> chu. Ma Cai dat (`javis_*`) co khoa `ai.err.<ma>`; ma luc goi Javis (`provider_*`) dung bang khoa `ask.jv.err.*`. */
  function errText(code: string): string { return $_(javisSettingsErrKey(code)); }

  async function run<T>(f: () => Promise<T>, field: NonNullable<typeof note>["field"]): Promise<T | null> {
    busy = true; note = null;
    try { return await f(); } catch (e) { note = { field, code: errCode(e) }; return null; } finally { busy = false; }
  }

  // ---- Dia chi, agent, project --------------------------------------------------------------------------
  async function saveConfig(lanAck: boolean) {
    const r = await run(() => api.javisSaveConfig({
      baseUrl: addr.trim(), agent: agent.trim() || null, project: project.trim() || null,
      defaultBrainId: def?.brain_id ?? null, lanAck,
    }), "addr");
    if (note?.code === "javis_lan_confirm_required") { note = null; dlg = "lan"; return; }
    if (r !== null || !note) { dlg = null; await refresh(); }
  }
  const saveAddrMeta = () => saveConfig(false);

  // ---- Token (chi gui di) --------------------------------------------------------------------------------
  const tokenOk = $derived(tokenInput.trim().length > 0);
  function askSaveToken() { if (tokenOk) dlg = "save"; }
  async function saveToken() {
    const t = tokenInput.trim();
    dlg = null;
    busy = true; note = null;
    try {
      await api.javisSetToken(t, true);
    } catch (e) { note = { field: "token", code: errCode(e) }; busy = false; return; }
    tokenInput = "";
    busy = false;
    await refresh();
  }
  async function clearToken() { tokenInput = ""; await run(() => api.javisClearToken(), "token"); await refresh(); }

  // ---- Brain ----------------------------------------------------------------------------------------------
  function openForm(id: number | null) {
    const b = brains.find(x => x.brain_id === id);
    form = { id, label: b?.label ?? "", path: b?.path ?? "", err: null };
  }
  /** Duong day du (tuyet doi, Windows hoac Unix): ten ngan nhu "EMBA" khong duoc nhan. */
  const fullPath = (p: string) => /^([a-zA-Z]:[\\/]|\\\\|\/|~[\\/])/.test(p.trim());
  const pathBad = $derived(!!form && form.path.trim() !== "" && !fullPath(form.path));
  async function saveBrain() {
    if (!form || pathBad || !form.path.trim()) return;
    const path = form.path.trim();
    const label = form.label.trim() || path.split(/[\\/]/).filter(Boolean).pop() || path;
    const first = brains.length === 0;
    const id = await run(() => api.javisBrainSave(form!.id, label, path), "brain");
    if (id === null) {
      const c = note?.code;
      if (c === "javis_brain_duplicate") { form.err = "dup"; note = null; }
      else if (c === "javis_brain_path_invalid") { form.err = "short"; note = null; }
      else if (c === "javis_brain_limit_reached") { form.err = "limit"; note = null; }
      return;
    }
    if (first) await run(() => api.javisBrainSetDefault(id), "brain");
    form = null;
    verifyRes = null;
    await refresh();
  }
  async function makeDefault(id: number) { await run(() => api.javisBrainSetDefault(id), "brain"); verifyRes = null; await refresh(); }
  async function removeBrain() {
    const id = removeId; removeId = null;
    if (id === null) return;
    await run(() => api.javisBrainRemove(id), "brain");
    verifyRes = null;
    await refresh();
  }

  // ---- Thu ket noi (429 khoa nut 60 giay, dem nguoc) ------------------------------------------------------
  function lock60() {
    wait = 60;
    if (timer) clearInterval(timer);
    timer = setInterval(() => { wait -= 1; if (wait <= 0 && timer) { clearInterval(timer); timer = undefined; } }, 1000);
  }
  async function doTest() {
    test = { phase: "loading" };
    try {
      const r = await api.javisTestConnection();
      test = { phase: "ok", version: r.server_version, at: new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }) };
    } catch (e) {
      const c = errCode(e);
      test = { phase: "err", code: c };
      if (c === "provider_rate_limited") lock60();
    }
  }

  // ---- Xac minh brain -------------------------------------------------------------------------------------
  async function doVerify() {
    if (!def || verifying) return;
    verifying = true;
    try {
      const r = await api.javisVerifyBrain(def.brain_id, true);
      dlg = null;
      verifyRes = { state: r.state, reported: r.reported };
      await refresh();
    } catch (e) { dlg = null; note = { field: "verify", code: errCode(e) }; }
    finally { verifying = false; }
  }
  async function useReported() {
    if (!def || !verifyRes?.reported) return;
    await run(() => api.javisUseBrainAnyway(def.brain_id, verifyRes!.reported!), "verify");
    verifyRes = null;
    await refresh();
  }

  $effect(() => { if (dlg === "save" || dlg === "lan") return pushLayer("ask-javis-card-" + dlg, () => (dlg = null)); });
  const stKey = (s: api.BrainState) => s === "verified" ? "set.javis.ask.brain_st.verified" : s === "unverified" ? "set.javis.ask.brain_st.unverified"
    : s === "mismatch" ? "ask.jv.wrong_brain_tag" : "ask.jv.brain_unconfirmed_tag";
  const stCls = (s: api.BrainState) => s === "verified" ? "ok" : s === "mismatch" ? "err" : s === "unconfirmed" ? "warn" : "mut";
</script>

<div class="card ajc" data-testid="ask-javis-card">
  <h4>{$_("set.javis.ask.title")}</h4>
  <p class="intro">{$_("set.javis.ask.intro")}</p>
  <div class="limits">
    <div><Icon name="text" /><span>{$_("ask.jv.text_only")}</span></div>
    <div><Icon name="info" /><span>{$_("ask.jv.no_streaming")}</span></div>
  </div>
  <!-- Hop CO DINH, luon hien: token nay mo moi brain tren may chu Javis. -->
  <div class="fixwarn" role="note" data-testid="ajc-allbrains"><Icon name="warn" /><span><b>{$_("set.javis.ask.all_brains")}</b></span></div>

  <div class="fr">
    <label class="lab" for="ajc-addr">{$_("set.javis.ask.addr")}</label>
    <div class="line">
      <div class="fld grow" class:err={note?.field === "addr"}>
        <input id="ajc-addr" type="text" autocomplete="off" spellcheck="false" maxlength={FIELD_MAX} placeholder={$_("set.javis.ask.addr_ph")} data-testid="ajc-addr" bind:value={addr} />
      </div>
      <button type="button" class="btn" data-testid="ajc-addr-save" disabled={busy || !addr.trim() || !(addrDirty || metaDirty)} onclick={saveAddrMeta}>{$_("set.javis.ask.brain_save")}</button>
    </div>
    {#if note?.field === "addr"}<div class="msg err" role="alert"><Icon name="xc" /><span>{errText(note.code)}</span></div>{/if}
    {#if lan && !addrDirty}<div class="msg warn"><Icon name="warn" /><span>{$_("set.javis.ask.lan_tag")}</span></div>{/if}
    <div class="hint">{$_("set.javis.ask.addr_http")}</div>
  </div>

  <div class="fr">
    <label class="lab" for={tokenSaved ? undefined : "ajc-token"}>{$_("set.javis.ask.token")}</label>
    {#if tokenSaved}
      <div class="line">
        <span class="msg ok" data-testid="ajc-token-saved"><Icon name="check" /><b>{$_("set.javis.ask.token_saved")}</b></span>
        <button type="button" class="btn sm" data-testid="ajc-token-remove" disabled={busy} onclick={clearToken}><Icon name="trash" />{$_("set.javis.ask.token_remove")}</button>
      </div>
    {:else}
      <div class="line">
        <div class="fld grow" class:err={note?.field === "token"}><Icon name="lock" /><input id="ajc-token" type="password" autocomplete="off" spellcheck="false" maxlength={FIELD_MAX} placeholder={$_("set.javis.ask.token_ph")} data-testid="ajc-token" bind:value={tokenInput} /></div>
        <button type="button" class="btn primary" data-testid="ajc-token-save" disabled={busy || !tokenOk} onclick={askSaveToken}>{$_("set.javis.ask.token_save")}</button>
      </div>
      {#if !note || note.field !== "token"}<div class="hint" data-testid="ajc-token-none">{$_("set.javis.ask.token_none")}</div>{/if}
    {/if}
    {#if note?.field === "token"}<div class="msg err" role="alert" data-testid="ajc-token-err"><Icon name="xc" /><span>{note.code === "javis_token_format" ? $_("set.javis.ask.token_bad") : note.code === "javis_token_same_as_sync" ? $_("set.javis.ask.diff_token") : errText(note.code)}</span></div>{/if}
    <div class="hint">{$_("set.javis.ask.token_guide")}</div>
    <div class="hint">{$_("set.javis.ask.rotate")}</div>
  </div>

  <div class="fr">
    <div class="lab">{$_("set.javis.ask.brain")}</div>
    <div class="blist" data-testid="ajc-brains">
      {#each brains as b (b.brain_id)}
        <div class="brain" class:def={b.is_default} data-testid="ajc-brain">
          <div class="bm">
            <div class="bn">{b.label}{#if b.is_default}<span class="chip">{$_("set.javis.ask.brain_default")}</span>{/if}<span class="chip {stCls(b.verify_state)}" data-testid="ajc-brain-state">{#if b.verify_state === "verified"}<Icon name="check" />{:else if b.verify_state === "mismatch" || b.verify_state === "unconfirmed"}<Icon name="warn" />{/if}{$_(stKey(b.verify_state))}</span></div>
            <div class="bp">{b.path}</div>
          </div>
          <div class="ba">
            {#if !b.is_default}<button type="button" class="btn sm ghost" disabled={busy} onclick={() => makeDefault(b.brain_id)}>{$_("set.javis.ask.brain_make_default")}</button>{/if}
            <button type="button" class="btn sm ghost" disabled={busy} onclick={() => openForm(b.brain_id)}><Icon name="edit" />{$_("set.javis.ask.brain_edit")}</button>
            <button type="button" class="btn sm ghost" disabled={busy} onclick={() => (removeId = b.brain_id)}><Icon name="trash" />{$_("set.javis.ask.brain_delete")}</button>
          </div>
          {#if removeId === b.brain_id}
            <div class="rm" role="alert">
              <span>{$_("set.javis.ask.brain_delete")}: {b.label}?</span>
              <button type="button" class="btn sm" onclick={() => (removeId = null)}>{$_("set.javis.ask.cancel")}</button>
              <button type="button" class="btn sm danger" data-testid="ajc-brain-delete-ok" onclick={removeBrain}>{$_("set.javis.ask.brain_delete")}</button>
            </div>
          {/if}
        </div>
      {:else}
        <div class="hint" data-testid="ajc-brain-none">{$_("set.javis.ask.brain_none")}</div>
      {/each}
    </div>
    {#if form}
      <div class="bform" data-testid="ajc-brain-form">
        <div>
          <label class="lab sm" for="ajc-bl">{$_("set.javis.ask.brain_label")}</label>
          <div class="fld"><input id="ajc-bl" type="text" maxlength={80} data-testid="ajc-brain-label" bind:value={form.label} /></div>
        </div>
        <div>
          <label class="lab sm" for="ajc-bp">{$_("set.javis.ask.brain_path")}</label>
          <div class="fld mono" class:err={pathBad || !!form.err}><input id="ajc-bp" type="text" autocomplete="off" spellcheck="false" maxlength={FIELD_MAX} data-testid="ajc-brain-path" bind:value={form.path} oninput={() => { if (form) form.err = null; }} /></div>
          {#if pathBad || form.err === "short"}<div class="msg err" role="alert" data-testid="ajc-brain-short"><Icon name="xc" /><span>{$_("set.javis.ask.brain_short")}</span></div>
          {:else if form.err === "dup"}<div class="msg err" role="alert"><Icon name="xc" /><span>{$_("set.javis.ask.brain_dup")}</span></div>
          {:else if form.err === "limit"}<div class="msg err" role="alert"><Icon name="xc" /><span>{$_("set.javis.ask.brain_limit")}</span></div>{/if}
        </div>
        <div class="fa">
          <button type="button" class="btn" onclick={() => (form = null)}>{$_("set.javis.ask.cancel")}</button>
          <button type="button" class="btn primary" data-testid="ajc-brain-save" disabled={busy || !form.path.trim() || pathBad} onclick={saveBrain}>{$_("set.javis.ask.brain_save")}</button>
        </div>
      </div>
    {/if}
    {#if note?.field === "brain"}<div class="msg err" role="alert"><Icon name="xc" /><span>{errText(note.code)}</span></div>{/if}
    <div><button type="button" class="btn" data-testid="ajc-brain-add" disabled={busy || brains.length >= MAX_BRAINS || !!form} onclick={() => openForm(null)}><Icon name="plus" />{$_("set.javis.ask.brain_add")}</button></div>
    {#if brains.length >= MAX_BRAINS}<div class="hint">{$_("set.javis.ask.brain_limit")}</div>{/if}
  </div>

  <div class="fr">
    <div class="two">
      <div>
        <label class="lab sm" for="ajc-agent">{$_("set.javis.ask.agent")}</label>
        <div class="fld mono"><input id="ajc-agent" type="text" autocomplete="off" spellcheck="false" maxlength={80} placeholder={$_("set.javis.ask.empty_ph")} data-testid="ajc-agent" bind:value={agent} /></div>
      </div>
      <div>
        <label class="lab sm" for="ajc-project">{$_("set.javis.ask.project")}</label>
        <div class="fld mono"><input id="ajc-project" type="text" autocomplete="off" spellcheck="false" maxlength={80} placeholder={$_("set.javis.ask.empty_ph")} data-testid="ajc-project" bind:value={project} /></div>
      </div>
    </div>
    <div class="hint">{$_("set.javis.ask.agent_guide")}</div>
  </div>

  <div class="fr">
    <div class="trow">
      <button type="button" class="btn" data-testid="ajc-test" disabled={!savedAddr || busy || test?.phase === "loading" || wait > 0} onclick={doTest}>
        {#if test?.phase === "loading"}<Icon name="spinner" /><span>{$_("set.javis.ask.testing")}</span>{:else}{$_("set.javis.ask.test")}{/if}
      </button>
      <div class="st" aria-live="polite" data-testid="ajc-test-res">
        {#if !ready && !test}<div class="hint nm">{$_("set.javis.ask.need_setup")}</div>{/if}
        {#if test?.phase === "ok"}
          <div class="msg ok"><Icon name="check" /><span>{test.version ? $_("set.javis.ask.connected", { values: { version: test.version } }) : $_("set.javis.ask.connected_nov")}</span></div>
          <div class="hint nm">{$_("set.javis.ask.checked", { values: { time: test.at } })}</div>
        {:else if test?.phase === "err"}
          <div class="msg err" role="alert"><Icon name="xc" /><span>{errText(test.code)}</span></div>
          {#if wait > 0}<div class="hint nm">{$_("set.javis.ask.test_wait", { values: { s: wait } })}</div>{/if}
        {/if}
      </div>
    </div>
  </div>

  <div class="fr">
    <div class="trow">
      <button type="button" class="btn" data-testid="ajc-verify" disabled={!ready || verifying || busy} onclick={() => (dlg = "verify")}>
        {#if verifying}<Icon name="spinner" /><span>{$_("ask.jv.verifying")}</span>{:else}<Icon name="brain" />{$_("ask.jv.verify_brain")}{/if}
      </button>
      <div class="st" aria-live="polite" data-testid="ajc-verify-res">
        {#if verifyRes?.state === "verified"}<div class="msg ok"><Icon name="check" /><span>{$_("ask.jv.brain_ok", { values: { name: def?.label ?? "" } })}</span></div>
        {:else if verifyRes?.state === "mismatch"}
          <div class="wb red" role="alert"><div class="et"><Icon name="warn" /><span>{verifyRes.reported ? $_("ask.jv.wrong_brain", { values: { path: verifyRes.reported } }) : $_("ask.jv.wrong_brain_tag")}</span></div>
            {#if verifyRes.reported}<div class="fa"><button type="button" class="btn sm" data-testid="ajc-use-brain" disabled={busy} onclick={useReported}>{$_("ask.jv.use_brain")}</button></div>{/if}</div>
        {:else if verifyRes?.state === "unconfirmed"}
          <div class="wb yel" role="alert"><div class="et"><Icon name="warn" /><span>{$_("ask.jv.brain_unconfirmed")}</span></div></div>
        {/if}
        {#if note?.field === "verify"}<div class="msg err" role="alert"><Icon name="xc" /><span>{errText(note.code)}</span></div>{/if}
      </div>
    </div>
  </div>

  <!-- Nhac luon hien: Javis giu dau vet moi cau hoi trong brain; xoa chat o day khong xoa o do. -->
  <div class="hint rem" data-testid="ajc-reminder"><Icon name="info" /><span>{$_("ask.jv.leaves_trace")}</span></div>

  {#if dlg === "save"}
    <div class="scrimc" data-testid="ajc-dlg-save">
      <div class="dlg" role="alertdialog" aria-modal="true" aria-labelledby="ajc-save-t">
        <b id="ajc-save-t">{$_("set.javis.ask.save_title")}</b>
        <p class="w">{$_("set.javis.ask.all_brains")}</p>
        <div class="fa">
          <button type="button" class="btn" onclick={() => (dlg = null)}>{$_("set.javis.ask.cancel")}</button>
          <button type="button" class="btn primary" data-testid="ajc-dlg-save-ok" onclick={saveToken}>{$_("set.javis.ask.all_brains_ok")}</button>
        </div>
      </div>
    </div>
  {/if}
  {#if dlg === "lan"}
    <div class="scrimc" data-testid="ajc-dlg-lan">
      <div class="dlg" role="alertdialog" aria-modal="true" aria-labelledby="ajc-lan-t">
        <b id="ajc-lan-t">{$_("set.javis.ask.addr")}</b>
        <p class="w">{$_("set.javis.ask.lan_confirm")}</p>
        <div class="fa">
          <button type="button" class="btn" onclick={() => (dlg = null)}>{$_("set.javis.ask.cancel")}</button>
          <button type="button" class="btn primary" data-testid="ajc-dlg-lan-ok" onclick={() => saveConfig(true)}>{$_("set.javis.ask.lan_use")}</button>
        </div>
      </div>
    </div>
  {/if}
  {#if dlg === "verify"}
    <JavisSheets kind="verify" brainPath={def?.path ?? null} busy={verifying} onOk={doVerify} onCancel={() => (dlg = null)} />
  {/if}
</div>

<style>
  .ajc{margin-top:14px;min-width:0;overflow-wrap:anywhere}
  .ajc h4{margin:0 0 2px}
  .intro{margin:0 0 8px;font-size:12px;color:var(--rlt-text2)}
  .limits{display:flex;flex-direction:column;gap:3px;margin:0 0 10px;padding:8px 10px;border:1px solid var(--rlt-line);border-radius:var(--rlt-rb);font-size:12px}
  .limits div{display:flex;gap:6px;align-items:flex-start}
  .limits :global(.i){flex:none;color:var(--rlt-text2);margin-top:1px}
  .fixwarn{display:flex;gap:8px;align-items:flex-start;margin:0 0 12px;padding:8px 10px;border:1px solid var(--rlt-warn);border-radius:var(--rlt-rb);font-size:12px;line-height:1.4}
  .fixwarn :global(.i){flex:none;color:var(--rlt-warn);margin-top:1px}
  .fr{display:flex;flex-direction:column;gap:4px;padding:8px 0;border-top:1px solid var(--rlt-line)}
  .lab{font-weight:600;font-size:12px}
  .lab.sm{display:block;margin-bottom:3px}
  .line{display:flex;gap:8px;align-items:center;flex-wrap:wrap}
  .fld{min-width:0;max-width:100%}
  .line .fld.grow{flex:1 1 220px}
  .fld.mono input{font:12px var(--rlt-mono, ui-monospace, monospace)}
  .fld{width:100%;box-sizing:border-box}
  .line .fld{width:auto}
  .hint{font-size:11px;color:var(--rlt-text2);margin:0;line-height:1.4}
  .hint.nm{margin:0}
  .rem{display:flex;gap:6px;align-items:flex-start;margin-top:6px;padding-top:8px;border-top:1px solid var(--rlt-line)}
  .rem :global(.i){flex:none;margin-top:1px}
  .msg{display:flex;gap:6px;align-items:flex-start;font-size:12px;line-height:1.4}
  .msg :global(.i){flex:none;margin-top:1px}
  .msg.ok{color:var(--rlt-ok)}.msg.err{color:var(--rlt-rec)}.msg.warn{color:var(--rlt-warn)}
  .chip{white-space:nowrap;display:inline-flex;align-items:center;gap:4px;padding:1px 8px;border-radius:99px;border:1px solid var(--rlt-line);font-size:11px;font-weight:600;line-height:1.5}
  .chip :global(.i){width:12px;height:12px}
  .chip.ok{color:var(--rlt-ok);border-color:var(--rlt-ok)}.chip.warn{color:var(--rlt-warn);border-color:var(--rlt-warn)}.chip.err{color:var(--rlt-rec);border-color:var(--rlt-rec)}.chip.mut{color:var(--rlt-text2)}
  .blist{display:flex;flex-direction:column;gap:6px}
  .brain{display:flex;gap:10px;align-items:flex-start;padding:8px;border:1px solid var(--rlt-line);border-radius:var(--rlt-rb);flex-wrap:wrap}
  .brain.def{border-color:var(--rlt-acc, var(--rlt-text))}
  .bm{flex:1 1 220px;min-width:0}
  .bn{display:flex;gap:6px;align-items:center;flex-wrap:wrap;font-weight:600}
  .bp{font:11px var(--rlt-mono, ui-monospace, monospace);color:var(--rlt-text2);overflow-wrap:anywhere;margin-top:2px}
  .ba{display:flex;gap:2px;align-items:center;flex-wrap:wrap}
  .rm{flex:1 0 100%;display:flex;gap:8px;align-items:center;flex-wrap:wrap;font-size:12px}
  .bform{display:flex;flex-direction:column;gap:8px;padding:10px;border:1px solid var(--rlt-acc, var(--rlt-text));border-radius:var(--rlt-rb)}
  .fa{display:flex;gap:8px;justify-content:flex-end;flex-wrap:wrap}
  .two{display:grid;grid-template-columns:repeat(auto-fit,minmax(180px,1fr));gap:10px}
  .trow{display:flex;gap:10px;align-items:flex-start;flex-wrap:wrap}
  .st{flex:1 1 200px;min-width:0;display:flex;flex-direction:column;gap:3px;padding-top:4px}
  /* Nhan pt-PT dai: cho nut xuong dong thay vi tran ra ngoai khung. */
  .btn{white-space:normal;height:auto;min-height:var(--rlt-hc, 28px);max-width:100%;text-align:center;line-height:1.25;padding-top:4px;padding-bottom:4px}
  .btn.sm{min-height:24px}
  .btn.ghost{background:transparent;border-color:transparent}
  .btn.danger{color:var(--rlt-rec);border-color:var(--rlt-rec);background:transparent}
  .btn :global(.i){flex:none}
  .wb{display:flex;flex-direction:column;gap:6px;padding:6px 8px;border:1px solid var(--rlt-warn);border-radius:var(--rlt-rb);font-size:12px}
  .wb.red{border-color:var(--rlt-rec)}.wb.red :global(.i){color:var(--rlt-rec)}.wb.yel :global(.i){color:var(--rlt-warn)}
  .wb .et{display:flex;gap:6px;align-items:flex-start}
  .wb .et :global(.i){flex:none;margin-top:1px}
  .scrimc{position:fixed;inset:0;background:rgba(0,0,0,.45);display:flex;align-items:center;justify-content:center;padding:12px;z-index:50}
  .dlg{background:var(--rlt-card);border:1px solid var(--rlt-line);border-radius:var(--rlt-rb);padding:18px;max-width:460px;width:100%;display:flex;flex-direction:column;gap:12px;max-height:calc(100vh - 24px);overflow:auto}
  .dlg p{margin:0;font-size:12px}
  .dlg p.w{color:var(--rlt-warn)}
</style>
