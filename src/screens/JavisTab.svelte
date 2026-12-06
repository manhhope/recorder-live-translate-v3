<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { _ } from "../i18n/index.ts";
  import Icon from "../lib/Icon.svelte";
  import * as api from "../lib/api.ts";
  import type { JavisConfig, JavisStatus } from "../lib/api.ts";
  import AskJavisCard from "./AskJavisCard.svelte";
  import { loadShareSpeakerNames, saveShareSpeakerNames } from "../lib/drive-prefs.ts";

  // Dong bo truc tiep len Javis (ADR-23, US-83/85). Token chi di mot chieu: giao dien gui di roi quen, chi biet `hasToken`.
  let cfg = $state<JavisConfig | null>(null);
  let baseUrl = $state("");
  let hookId = $state("");
  let token = $state("");
  let showToken = $state(false);
  let replacing = $state(false);
  let intervalSec = $state(15);
  let blockMinutes = $state(30);
  let hideTitle = $state(false);
  let shareNames = $state(loadShareSpeakerNames());
  let busy = $state(false);
  let testing = $state(false);
  let test = $state<{ ok: boolean; code: string } | null>(null);
  let err = $state<string | null>(null);
  let consentOpen = $state(false);
  let confirmDisc = $state(false);

  /** Ma loi Rust `javis.xxx` hoac `xxx` -> khoa `set.javis.err.<ten>`; ten la co alias de khop nhan cua mockup. */
  const ERR_ALIAS: Record<string, string> = { network: "unreachable", server_error: "unavailable" };
  function errText(code: string | null): string {
    const raw = (code ?? "").replace(/^javis\./, "");
    const name = (ERR_ALIAS[raw] ?? raw).replace(/_/g, "");
    const k = `set.javis.err.${name}`;
    return $_(name && $_(k) !== k ? k : "set.javis.err.generic");
  }

  const filled = $derived(!!(cfg?.baseUrl && cfg?.hookId && cfg?.hasToken));
  const insecure = $derived(/^http:\/\//i.test(baseUrl.trim()));
  const st = $derived<JavisStatus | null>(cfg?.status ?? null);
  const dirty = $derived(
    !!cfg && (baseUrl.trim() !== (cfg.baseUrl ?? "") || hookId.trim() !== (cfg.hookId ?? "") || token.trim() !== ""
      || intervalSec !== cfg.intervalSec || blockMinutes !== cfg.blockMinutes || hideTitle === cfg.sendTitle),
  );
  const canTest = $derived((baseUrl.trim() !== "" && hookId.trim() !== "" && (token.trim() !== "" || !!cfg?.hasToken)) && !testing && !busy);

  function adopt(c: JavisConfig) {
    cfg = c;
    baseUrl = c.baseUrl ?? "";
    hookId = c.hookId ?? "";
    intervalSec = c.intervalSec;
    blockMinutes = c.blockMinutes;
    hideTitle = !c.sendTitle;
    token = "";
    showToken = false;
    replacing = false;
  }
  async function refresh() {
    try { adopt(await api.javisGetConfig()); } catch (e) { err = api.errCode(e); }
  }
  onMount(() => {
    void refresh();
    // Trang thai day tu thread nen; chi gom so dem va ma loi, khong co token, dia chi hay noi dung.
    const un = listen<JavisStatus>("javis://status", e => {
      if (cfg) cfg = { ...cfg, status: e.payload };
      void api.javisGetConfig().then(c => { cfg = c; }).catch(() => {});
    });
    return () => { void un.then(f => f()).catch(() => {}); };
  });

  function formInput(): api.JavisConfigIn {
    return {
      baseUrl: baseUrl.trim(), hookId: hookId.trim(), intervalSec, blockMinutes, sendTitle: !hideTitle,
      ...(token.trim() ? { token: token.trim() } : {}),
    };
  }
  async function persist(extra: api.JavisConfigIn = {}): Promise<boolean> {
    busy = true; err = null;
    try { adopt(await api.javisSaveConfig({ ...formInput(), ...extra })); busy = false; return true; }
    catch (e) { err = api.errCode(e); busy = false; return false; }
  }
  async function save() { test = null; await persist(); }

  async function runTest() {
    testing = true; test = null; err = null;
    try {
      if (dirty && !(await persist())) { testing = false; return; }
      const r = await api.javisAction("test_connection");
      test = { ok: r.ok, code: r.code };
      if (r.config) adopt(r.config);
    } catch (e) { err = api.errCode(e); }
    testing = false;
  }
  const testMsg = $derived.by(() => {
    if (!test) return null;
    if (test.ok) return $_("set.javis.test.ok");
    if (test.code === "javis.unauthorized") return $_("set.javis.test.fail.auth");
    if (test.code === "javis.network") return $_("set.javis.test.fail.net");
    return $_("set.javis.test.fail.other");
  });

  async function onLive(want: boolean) {
    err = null;
    if (!want) { await persist({ enabled: false }); return; }
    if (cfg?.consentValid) { await persist({ enabled: true }); return; }
    consentOpen = true; // hop thoai dong y lan dau (hoac doi dia chi)
  }
  async function agree() {
    consentOpen = false;
    await persist({ enabled: true, acceptConsent: true });
  }
  async function retry() {
    try { const r = await api.javisAction("retry_now"); if (r.config) adopt(r.config); } catch (e) { err = api.errCode(e); }
  }
  async function disconnect() {
    confirmDisc = false; busy = true; err = null; test = null;
    try { const r = await api.javisAction("disconnect"); if (r.config) adopt(r.config); } catch (e) { err = api.errCode(e); }
    busy = false;
  }
  async function onNames(on: boolean) {
    shareNames = on;
    saveShareSpeakerNames(on);
    try { await api.javisSaveConfig({ sendSpeakerNames: on }); } catch (e) { err = api.errCode(e); }
  }

  function hhmmss(iso: string | null): string {
    if (!iso) return "";
    const d = new Date(iso);
    return Number.isNaN(d.getTime()) ? "" : d.toLocaleTimeString([], { hour12: false });
  }
  function startLabel(iso: string): string {
    const d = new Date(iso);
    return Number.isNaN(d.getTime()) ? iso : d.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", hour12: false });
  }
  const lastPush = $derived(hhmmss(st?.lastDeliveredAt ?? null));
  const backfillPct = $derived(st && st.backfillTotal > 0 ? Math.round((st.backfillDone / st.backfillTotal) * 100) : 0);
</script>

<h3>{$_("set.tab.javis")}</h3>

<div class="card">
  <h4>{$_("set.javis.title")}</h4>
  <div class="hint" style="margin:0 0 8px">{$_("set.javis.intro")}</div>

  <div class="rw">
    <div><b>{$_("set.javis.address")}</b><small>{$_("set.javis.address.hint")}</small></div>
    <div class="rr">
      <label class="fld" class:err={insecure}><Icon name="link" /><input type="text" autocomplete="off" spellcheck="false" data-testid="javis-address" aria-label={$_("set.javis.address")} bind:value={baseUrl} /></label>
    </div>
  </div>
  {#if insecure}
    <div class="hint" role="alert" data-testid="javis-insecure"><span class="sb warn"><Icon name="warn" /><b>{$_("set.javis.insecure")}</b></span> {$_("set.javis.insecure.confirm")}</div>
  {/if}

  <div class="rw">
    <div><b>{$_("set.javis.hook")}</b><small>{$_("set.javis.hook.hint")}</small></div>
    <div class="rr">
      <label class="fld"><Icon name="key" /><input type="text" autocomplete="off" spellcheck="false" data-testid="javis-hook" aria-label={$_("set.javis.hook")} bind:value={hookId} /></label>
    </div>
  </div>

  <div class="rw">
    <div><b>{$_("set.javis.token")}</b><small>{$_("set.javis.token.note")}</small></div>
    <div class="rr">
      {#if cfg?.hasToken && !replacing}
        <span class="sb ok" data-testid="javis-token-saved"><Icon name="check" />{$_("set.javis.token.saved")}</span>
        <button type="button" class="btn sm ghost" onclick={() => (replacing = true)}>{$_("set.javis.token.replace")}</button>
      {:else}
        <label class="fld"><Icon name="lock" />
          <input type={showToken ? "text" : "password"} autocomplete="off" spellcheck="false" data-testid="javis-token" aria-label={$_("set.javis.token")} placeholder={$_("set.javis.token.ph")} bind:value={token} />
          {#if token}
            <button type="button" class="btn sm icon ghost" aria-label={$_("set.key.show")} aria-pressed={showToken} title={$_("set.key.show")} onclick={() => (showToken = !showToken)}><Icon name="eye" /></button>
          {/if}
        </label>
      {/if}
    </div>
  </div>

  <div class="rw">
    <div><b>{$_("set.javis.brain")}</b><small>{$_("set.javis.brain.note")}</small></div>
    <div class="rr"></div>
  </div>

  <div class="rw">
    <div><b>{$_("set.javis.interval")}</b><small>{$_("set.javis.interval.range")}</small></div>
    <div class="rr">
      <label class="fld"><input type="number" min="5" max="60" step="1" data-testid="javis-interval" aria-label={$_("set.javis.interval")} bind:value={intervalSec} /></label>
    </div>
  </div>
  <div class="rw">
    <div><b>{$_("set.javis.block")}</b><small>{$_("set.javis.block.range")}</small></div>
    <div class="rr">
      <label class="fld"><input type="number" min="10" max="60" step="1" data-testid="javis-block" aria-label={$_("set.javis.block")} bind:value={blockMinutes} /></label>
    </div>
  </div>
  <div class="rw">
    <div><b>{$_("set.javis.sendtitle")}</b></div>
    <div class="rr"><input type="checkbox" class="chk" data-testid="javis-hide-title" aria-label={$_("set.javis.sendtitle")} bind:checked={hideTitle} /></div>
  </div>
  <div class="rw">
    <div><b>{$_("set.javis.names")}</b><small>{$_("set.javis.names.hint")}</small></div>
    <div class="rr"><input type="checkbox" class="chk" role="switch" data-testid="javis-names-toggle" aria-label={$_("set.javis.names")} checked={shareNames} onchange={(e) => onNames(e.currentTarget.checked)} /></div>
  </div>

  <div class="rw">
    <div></div>
    <div class="rr">
      <button type="button" class="btn sm primary" data-testid="javis-save" disabled={busy || !dirty || !baseUrl.trim() || !hookId.trim()} onclick={save}>{$_("set.javis.save")}</button>
      <button type="button" class="btn sm" data-testid="javis-test" disabled={!canTest} onclick={runTest}><Icon name="refresh" />{$_("set.javis.test")}</button>
    </div>
  </div>
  {#if testMsg}
    <div class="hint" role={test?.ok ? "status" : "alert"} data-testid="javis-test-result">
      <span class="sb {test?.ok ? 'ok' : 'err'}"><Icon name={test?.ok ? "check" : "warn"} />{testMsg}</span>
    </div>
  {/if}
  {#if err}
    <div class="hint" role="alert" data-testid="javis-error"><span class="bd rec"><Icon name="warn" />{errText(err)}</span></div>
  {/if}

  <div class="rw">
    <div><b>{$_("set.javis.live")}</b>{#if !filled}<small>{$_("set.javis.live.locked")}</small>{/if}</div>
    <div class="rr">
      <input type="checkbox" class="chk" role="switch" data-testid="javis-live-toggle" aria-label={$_("set.javis.live")} checked={cfg?.enabled ?? false} disabled={!filled || busy}
        onchange={(e) => { const want = e.currentTarget.checked; e.currentTarget.checked = cfg?.enabled ?? false; void onLive(want); }} />
    </div>
  </div>

  <div class="javis-stat" data-testid="javis-status" data-state={st?.state ?? "off"}>
    {#if !cfg?.enabled}
      <span class="sb"><Icon name="info" />{$_("set.javis.status.off")}</span>
    {:else if st?.state === "backfill"}
      <div class="grow">
        <div class="sb">{$_("set.javis.status.backfill", { values: { k: st.backfillDone, n: st.backfillTotal } })}</div>
        <div class="pb" role="progressbar" aria-valuemin="0" aria-valuemax={st.backfillTotal} aria-valuenow={st.backfillDone} aria-label={$_("set.javis.status.backfill", { values: { k: st.backfillDone, n: st.backfillTotal } })}><i style="width:{backfillPct}%"></i></div>
      </div>
    {:else if st?.state === "error"}
      <span class="sb err" role="alert"><Icon name="warn" /><b>{errText(st.lastErrorCode)}</b></span>
      {#if st.pending > 0}<span class="k">{$_("set.javis.status.pending", { values: { n: st.pending } })}</span>{/if}
      <button type="button" class="btn sm" onclick={retry}><Icon name="refresh" />{$_("set.javis.retry")}</button>
    {:else if st?.state === "waiting_network"}
      <span class="sb warn"><Icon name="clock" />{$_("set.javis.status.waitingnetwork")}</span>
      <span class="k">{$_("set.javis.status.pending", { values: { n: st.waitingNetwork || st.pending } })}</span>
      <button type="button" class="btn sm" onclick={retry}><Icon name="refresh" />{$_("set.javis.retry")}</button>
    {:else if st && st.pending > 0}
      <span class="sb warn"><Icon name="clock" />{$_(st.state === "pushing" ? "set.javis.status.pushing" : "set.javis.status.pending", { values: { n: st.pending } })}</span>
      <button type="button" class="btn sm" onclick={retry}><Icon name="refresh" />{$_("set.javis.retry")}</button>
    {:else}
      <span class="sb {st?.state === 'pushing' ? '' : 'ok'}"><Icon name={st?.state === "pushing" ? "refresh" : "check"} />{$_(st?.state === "pushing" ? "set.javis.status.pushing" : "set.javis.status.idle")}</span>
    {/if}
    {#if cfg?.enabled && lastPush}
      <span class="k">{$_("set.javis.status.last")}</span><span class="tm" data-testid="javis-last">{lastPush}</span>
    {/if}
  </div>

  {#if cfg && cfg.blocks.length > 0}
    <div class="rw"><div><b>{$_("set.javis.queue")}</b></div><div class="rr"></div></div>
    <ul class="javis-blocks" data-testid="javis-blocks">
      {#each cfg.blocks as b (b.blockStart + b.part)}
        <li>
          <span class="tm">{startLabel(b.blockStart)}{b.part ? ` ${b.part}` : ""}</span>
          <span>{$_("set.javis.queue.lines", { values: { n: b.lines } })}</span>
          <span class="bd {b.state === 'delivered' ? 'ok' : b.state === 'failed' ? 'rec' : 'warn'}">{$_(`set.javis.blk.${b.state.replace(/_/g, "")}`)}</span>
          {#if b.lastErrorCode && b.state !== "delivered"}<small>{errText(b.lastErrorCode)}</small>{/if}
        </li>
      {/each}
    </ul>
  {:else if cfg?.enabled}
    <div class="hint">{$_("set.javis.queue.empty")}</div>
  {/if}

  {#if filled}
    <div class="rw">
      <div>{#if confirmDisc}<small data-testid="javis-disc-confirm">{$_("set.javis.disconnect.confirm")}</small>{/if}</div>
      <div class="rr">
        {#if confirmDisc}
          <button type="button" class="btn sm ghost" onclick={() => (confirmDisc = false)}>{$_("common.cancel")}</button>
          <button type="button" class="btn sm primary" data-testid="javis-disc-yes" disabled={busy} onclick={disconnect}>{$_("set.javis.disconnect")}</button>
        {:else}
          <button type="button" class="btn sm ghost" data-testid="javis-disconnect" disabled={busy} onclick={() => (confirmDisc = true)}>{$_("set.javis.disconnect")}</button>
        {/if}
      </div>
    </div>
  {/if}
</div>

<AskJavisCard />

{#if consentOpen}
  <div class="javis-scrim">
    <div class="javis-dlg" role="alertdialog" aria-modal="true" aria-labelledby="javis-c-t" data-testid="javis-consent">
      <b id="javis-c-t">{$_("javis.consent.title")}</b>
      <ul>
        <li><Icon name="upload" /><span>{$_("javis.consent.data")}</span></li>
        <li><Icon name="link" /><span>{$_("javis.consent.where")}</span></li>
        <li><Icon name="close" /><span>{$_("javis.consent.not")}</span></li>
        <li><Icon name="info" /><span>{$_("javis.consent.stt")}</span></li>
        <li><Icon name="info" /><span>{$_("javis.consent.speakers")}</span></li>
        <li class="w"><Icon name="warn" /><span>{$_("javis.consent.legal")}</span></li>
      </ul>
      <div class="ba">
        <button type="button" class="btn" data-testid="javis-consent-decline" onclick={() => (consentOpen = false)}>{$_("javis.consent.decline")}</button>
        <button type="button" class="btn primary" data-testid="javis-consent-agree" onclick={agree}>{$_("javis.consent.agree")}</button>
      </div>
    </div>
  </div>
{/if}

<style>
  .javis-stat{display:flex;align-items:center;gap:10px;flex-wrap:wrap;padding:10px 0;border-bottom:1px solid var(--rlt-line)}
  .javis-stat .grow{flex:1;min-width:0}
  .javis-stat .k{color:var(--rlt-text2);font-size:11px}
  .tm{font-family:var(--rlt-mono, ui-monospace, monospace);font-size:12px}
  .pb{height:6px;border-radius:99px;background:var(--rlt-line);margin-top:6px;overflow:hidden}
  .pb i{display:block;height:100%;background:var(--rlt-acc)}
  .javis-blocks{list-style:none;margin:0;padding:0;display:flex;flex-direction:column;gap:6px}
  .javis-blocks li{display:flex;align-items:center;gap:10px;font-size:12px}
  .javis-blocks small{color:var(--rlt-text2)}
  .javis-scrim{position:fixed;inset:0;background:rgba(0,0,0,.45);display:flex;align-items:center;justify-content:center;padding:12px;z-index:50}
  .javis-dlg{background:var(--rlt-card);border:1px solid var(--rlt-line);border-radius:var(--rlt-rb);padding:18px;max-width:460px;width:100%;display:flex;flex-direction:column;gap:12px}
  .javis-dlg ul{list-style:none;margin:0;padding:0;display:flex;flex-direction:column;gap:8px;font-size:12px}
  .javis-dlg li{display:flex;gap:8px;align-items:flex-start}
  .javis-dlg li.w{color:var(--rlt-warn)}
  .javis-dlg .ba{display:flex;justify-content:flex-end;gap:8px}
</style>
