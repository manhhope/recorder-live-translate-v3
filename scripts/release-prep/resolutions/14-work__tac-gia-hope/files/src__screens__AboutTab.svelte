<script lang="ts">
  // Tab "Gioi thieu va quyen": phien ban, trang thai tung quyen (micro, ghi man hinh, Accessibility), the Cap nhat (UpdateCard).
  // Nut "Mo Cai dat He thong" goi lenh backend open_system_settings (whitelist pane). Accessibility khong co hop thoai xin quyen.
  import { onMount } from "svelte";
  import { _ } from "../i18n/index.ts";
  import Icon from "../lib/Icon.svelte";
  import * as api from "../lib/api.ts";
  import { openWhatsNew } from "../lib/whats-new.svelte.ts";
  import UpdateCard from "./UpdateCard.svelte";
  import { openPermWelcome } from "../lib/perm-welcome.svelte.ts";
  import { APP_AUTHOR } from "../lib/author.ts";
  import LicencesDialog from "../lib/LicencesDialog.svelte";
  import ReportDialog from "../lib/ReportDialog.svelte";
  import { SUPPORT } from "../lib/support.ts";
  import { formatBytes } from "../lib/disk.ts";
  import { formatDate, locale, currentLocale } from "../i18n/index.ts";

  const h = (k: string, v?: Record<string, string | number>) => $_("h1." + k, v ? { values: v } : undefined);
  const loc = $derived(($locale as "en" | "pt-PT") ?? currentLocale());
  let licOpen = $state(false);
  let repOpen = $state(false);
  let expState = $state<"idle" | "ok" | "err">("idle");
  let expName = $state("");
  let diagCopied = $state(false);
  let dataErr = $state(false);
  let dinfo = $state<api.DataInfo | null>(null);
  let delState = $state<"idle" | "confirm" | "done">("idle");
  const bkBytes = $derived((dinfo?.backups ?? []).reduce((a, b) => a + b.bytes, 0));
  const bkUntil = $derived((dinfo?.backups ?? []).map(b => b.keepUntil).sort().slice(-1)[0] ?? "");

  async function loadData() {
    dataErr = false;
    try { dinfo = await api.dataInfo(); } catch { dataErr = true; }
  }
  async function exportLogs() {
    expState = "idle";
    try { const r = await api.diagExportLogs(); expName = r.name; expState = "ok"; } catch { expState = "err"; }
  }
  async function copyDiag() {
    try { await navigator.clipboard.writeText(await api.diagText()); diagCopied = true; setTimeout(() => (diagCopied = false), 2000); } catch { /* khong co quyen clipboard: khong bao da chep */ }
  }
  async function delBackups() {
    if (delState !== "confirm") { delState = "confirm"; return; }
    try { await api.dataDeleteBackups(); delState = "done"; await loadData(); } catch { delState = "idle"; dataErr = true; }
  }
  const ph = (v: string, k: string) => v.trim() || h(k);

  let version = $state("");
  let mic = $state<string | null>(null);
  let screen = $state<string | null>(null);
  let ax = $state<boolean | null>(null);
  let onlyMic = $state(false); // Windows: khong co Ghi man hinh / Accessibility
  let err = $state(false);
  let busy = $state(false);
  let errKeyShown = $state<string | null>(null);
  let opened = $state(false);
  let openedScreen = $state(false); // da mo Cai dat > Ghi man hinh tu man nay (tin hieu cho "can khoi dong lai")

  const errKey = (c: string) => api.errKeyOf(c, k => $_(k) !== k);
  const stateKey = (s: string) => "set.perm.s." + s.toLowerCase();
  const needsRestart = $derived(screen === "needsrestart");
  const okOf = (s: string | null) => s === "authorized" || s === "granted";

  async function load() {
    err = false; errKeyShown = null;
    try { const p = await api.permissionsStatus(); mic = p.mic; screen = p.screen; onlyMic = p.platform === "windows"; } catch { err = true; }
    if (!onlyMic) try { ax = await api.axStatus(); } catch { err = true; }
  }
  // Check again: doc nhanh, neu ghi man hinh van "denied" thi do that (SCShareableContent) de phan biet cho khoi dong lai.
  async function recheck() {
    await load();
    if (screen === "denied" || screen === "needsrestart") {
      try { screen = await api.screenPermissionCheck(openedScreen); } catch (e) { errKeyShown = errKey(api.errCode(e)); }
    }
  }
  async function restart() {
    errKeyShown = null;
    try { await api.restartApp(); } catch (e) { errKeyShown = errKey(api.errCode(e)); }
  }
  onMount(async () => {
    try { version = await api.coreVersion(); } catch { version = ""; }
    await load();
    void loadData();
  });
  async function requestMic() {
    busy = true;
    errKeyShown = null;
    try { mic = await api.micPermissionRequest(); } catch (e) { errKeyShown = errKey(api.errCode(e)); }
    busy = false;
  }
  async function openSettings(pane: api.SettingsPane) {
    errKeyShown = null; opened = false;
    try { await api.openSystemSettings(pane); opened = true; if (pane === "screen_recording") openedScreen = true; } catch (e) { errKeyShown = errKey(api.errCode(e)); }
  }
</script>

<h3>{$_("set.tab.permissions")}</h3>

<div class="card">
  <h4>{$_("set.about.app")}</h4>
  <div class="rw"><b>{$_("set.about.version")}</b><div class="rr"><code>{version}</code></div></div>
  <div class="rw"><b>{$_("set.about.author")}</b><div class="rr"><span data-testid="about-author">{APP_AUTHOR}</span></div></div>
  <div class="rw"><b>{h("ab.name")}</b><div class="rr"><span class={SUPPORT.company.trim() ? "" : "ab-ph"} data-testid="about-copy">{h("ab.copy", { company: ph(SUPPORT.company, "ab.company") })}</span></div></div>
  <div class="rw"><b>{$_("set.about.whatsnew")}</b><div class="rr"><button type="button" class="btn sm" data-testid="whatsnew-open" onclick={openWhatsNew}>{$_("wn.open")}</button></div></div>
</div>

<div class="card">
  <h4>{$_("set.perm.title")}</h4>
  <div class="hint" style="margin:0 0 8px">{$_("set.perm.desc")}</div>

  <div class="rw">
    <b>{$_("set.perm.mic")}</b>
    <div class="rr">
      {#if mic}<span class="bd {okOf(mic) ? 'ok' : 'warn'}"><Icon name={okOf(mic) ? "check" : "warn"} />{$_(stateKey(mic))}</span>{/if}
      {#if mic === "notDetermined"}
        <button type="button" class="btn sm primary" disabled={busy} onclick={requestMic}>{$_("set.perm.request")}</button>
      {:else if mic === "denied" || mic === "restricted"}
        <button type="button" class="btn sm" onclick={() => openSettings("microphone")}><Icon name="link" />{$_("set.perm.opensys")}</button>
      {/if}
    </div>
  </div>
  {#if !onlyMic}
  <div class="rw">
    <b>{$_("set.perm.screen")}</b>
    <div class="rr">
      {#if screen}<span class="bd {okOf(screen) ? 'ok' : 'warn'}"><Icon name={okOf(screen) ? "check" : "warn"} />{$_(stateKey(screen))}</span>{/if}
      {#if screen === "denied" || needsRestart}
        <button type="button" class="btn sm" onclick={() => openSettings("screen_recording")}><Icon name="link" />{$_("set.perm.opensys")}</button>
      {/if}
      {#if needsRestart}
        <button type="button" class="btn sm primary" onclick={restart}><Icon name="refresh" />{$_("set.perm.restart")}</button>
      {/if}
    </div>
  </div>
  <div class="rw">
    <b>{$_("set.perm.ax")}</b>
    <div class="rr">
      {#if ax !== null}<span class="bd {ax ? 'ok' : 'warn'}"><Icon name={ax ? "check" : "warn"} />{$_(ax ? "set.perm.s.granted" : "set.perm.s.missing")}</span>{/if}
      {#if ax === false}
        <button type="button" class="btn sm" onclick={() => openSettings("accessibility")}><Icon name="link" />{$_("set.perm.opensys")}</button>
      {/if}
    </div>
  </div>
  {/if}
  {#if needsRestart}<div class="hint" style="margin:4px 0 0"><Icon name="info" /> {$_("set.perm.screenhelp")}</div>{/if}
  {#if ax === false}<div class="hint" style="margin:4px 0 0"><Icon name="info" /> {$_("set.perm.axhelp")}</div>{/if}
  <div class="tl2" style="margin-top:8px">
    <button type="button" class="btn sm" onclick={recheck}><Icon name="refresh" />{$_("set.perm.recheck")}</button>
    <button type="button" class="btn sm" data-testid="perm-welcome-open" onclick={() => openPermWelcome()}><Icon name="shield" />{$_("pw.review")}</button>
    {#if opened}<span class="hint" style="margin:0"><Icon name="info" /> {$_("set.perm.openedhint")}</span>{/if}
    {#if errKeyShown}<span class="bd rec" role="alert"><Icon name="warn" />{$_(errKeyShown)}</span>{/if}
    {#if err}<span class="bd rec" role="alert"><Icon name="warn" />{$_("set.perm.err")}</span>{/if}
  </div>
</div>

<div class="card ab-sec">
  <h4>{h("ab.legal")}</h4>
  <div class="rw"><b>{h("ab.eula")}</b><div class="rr"><span class={SUPPORT.eulaUrl.trim() ? "" : "ab-ph"} data-testid="about-eula">{ph(SUPPORT.eulaUrl, "ab.ph.link")}</span></div></div>
  <div class="rw"><b>{h("ab.priv")}</b><div class="rr"><span class={SUPPORT.privacyUrl.trim() ? "" : "ab-ph"} data-testid="about-privacy">{ph(SUPPORT.privacyUrl, "ab.ph.link")}</span></div></div>
  <div class="rw"><div><b>{h("ab.lic")}</b><small>{h("ab.lic.d")}</small></div><div class="rr"><button type="button" class="btn sm" data-testid="lic-open" onclick={() => (licOpen = true)}>{h("g.view")}</button></div></div>
</div>

<div class="card ab-sec">
  <h4>{h("ab.help")}</h4>
  <div class="rw"><div><b>{h("ab.sup")}</b></div><div class="rr"><span class={SUPPORT.email.trim() && SUPPORT.website.trim() ? "" : "ab-ph"} data-testid="about-support">{h("ab.sup.d", { email: ph(SUPPORT.email, "ab.email"), web: ph(SUPPORT.website, "ab.web") })}</span></div></div>
  <div class="rw"><div><b>{h("ab.report")}</b><small>{h("ab.report.d")}</small></div><div class="rr"><button type="button" class="btn sm" data-testid="report-open" onclick={() => (repOpen = true)}><Icon name="warn" />{h("ab.report")}</button></div></div>
  <div class="rw"><div><b>{h("ab.export")}</b><small>{h("ab.export.d")}</small></div>
    <div class="rr">
      <button type="button" class="btn sm" data-testid="logs-export" onclick={exportLogs}><Icon name="download" />{h("ab.export")}</button>
      {#if expState === "ok"}<span class="bd ok" role="status" data-testid="logs-ok"><Icon name="check" />{h("ab.export.ok", { name: expName })}</span>{/if}
      {#if expState === "err"}<span class="bd rec" role="alert" data-testid="logs-err"><Icon name="warn" />{h("ab.export.err")}</span>{/if}
    </div>
  </div>
  <div class="rw"><div><b>{h("ab.diag")}</b><small>{h("ab.diag.d")}</small></div>
    <div class="rr"><button type="button" class="btn sm" data-testid="diag-copy" onclick={copyDiag}><Icon name={diagCopied ? "check" : "copy"} />{diagCopied ? h("ab.diag.ok") : h("g.copy")}</button></div>
  </div>
</div>

<UpdateCard />

<div class="card ab-sec" data-testid="data-card">
  <h4>{h("ab.data")}</h4>
  {#if dataErr}<p class="hint" role="alert"><Icon name="warn" /> {h("ab.data.err")}</p>{/if}
  <div class="rw"><b>{h("ab.data.folder")}</b>
    <div class="rr"><code data-testid="data-dir" style="overflow-wrap:anywhere">{dinfo?.dataDir ?? ""}</code>
      <button type="button" class="btn sm" data-testid="data-open" onclick={() => api.dataOpenFolder().catch(() => (dataErr = true))}>{h("g.show")}</button></div>
  </div>
  <div class="rw"><div><b>{h("ab.data.bk")}</b>
      <small data-testid="data-bk">{#if dinfo && dinfo.backups.length}{h("ab.data.bk.d", { count: dinfo.backups.length, size: formatBytes(bkBytes, loc === "pt-PT" ? "," : "."), date: bkUntil ? formatDate(new Date(bkUntil), loc) : "" })}{:else}{h("ab.data.none")}{/if}</small></div>
    <div class="rr">
      {#if dinfo && dinfo.backups.length}
        {#if delState === "confirm"}<span class="hint" style="margin:0">{h("ab.data.del.q")}</span>{/if}
        <button type="button" class="btn sm {delState === 'confirm' ? 'primary' : ''}" data-testid="data-del" onclick={delBackups}>{delState === "confirm" ? h("g.done") : h("ab.data.del")}</button>
        {#if delState === "confirm"}<button type="button" class="btn sm ghost" onclick={() => (delState = "idle")}>{h("g.cancel")}</button>{/if}
      {:else if delState === "done"}<span class="bd ok" role="status"><Icon name="check" />{h("ab.data.del.ok")}</span>{/if}
    </div>
  </div>
</div>

{#if licOpen}<LicencesDialog onclose={() => (licOpen = false)} />{/if}
{#if repOpen}<ReportDialog onclose={() => (repOpen = false)} />{/if}

