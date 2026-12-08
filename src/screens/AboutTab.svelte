<script lang="ts">
  // Tab "Gioi thieu" (UX-2, V10): phien ban, tac gia, Co gi moi, phap ly va ho tro. Quyen o PermissionsTab, Cap nhat o UpdatesTab.
  import { onMount } from "svelte";
  import { _ } from "../i18n/index.ts";
  import Icon from "../lib/Icon.svelte";
  import * as api from "../lib/api.ts";
  import { openWhatsNew } from "../lib/whats-new.svelte.ts";
  import { APP_AUTHOR } from "../lib/author.ts";
  import LicencesDialog from "../lib/LicencesDialog.svelte";
  import ReportDialog from "../lib/ReportDialog.svelte";
  import { SHOW_LEGAL_LINKS, SUPPORT } from "../lib/support.ts";

  const h = (k: string, v?: Record<string, string | number>) => $_("h1." + k, v ? { values: v } : undefined);
  let licOpen = $state(false);
  let repOpen = $state(false);
  let expState = $state<"idle" | "ok" | "err">("idle");
  let expName = $state("");
  let diagCopied = $state(false);
  async function exportLogs() {
    expState = "idle";
    try { const r = await api.diagExportLogs(); expName = r.name; expState = "ok"; } catch { expState = "err"; }
  }
  async function copyDiag() {
    try { await navigator.clipboard.writeText(await api.diagText()); diagCopied = true; setTimeout(() => (diagCopied = false), 2000); } catch { /* khong co quyen clipboard: khong bao da chep */ }
  }
  let linkErr = $state(false);
  async function openDoc(url: string) {
    linkErr = false;
    try { await api.openExternal(url); } catch { linkErr = true; }
  }

  let version = $state("");
  onMount(async () => {
    try { version = await api.coreVersion(); } catch { version = ""; }
  });
</script>

<h3>{$_("set.tab.about")}</h3>

<div class="card">
  <h4>{$_("set.about.app")}</h4>
  <div class="rw"><b>{$_("set.about.version")}</b><div class="rr"><code>{version}</code></div></div>
  <div class="rw"><b>{$_("set.about.author")}</b><div class="rr"><span data-testid="about-author">{APP_AUTHOR}</span></div></div>
  <div class="rw"><b>{h("ab.name")}</b><div class="rr"><span data-testid="about-copy">{h("ab.copy")}</span></div></div>
  <div class="rw"><b>{$_("set.about.whatsnew")}</b><div class="rr"><button type="button" class="btn sm" data-testid="whatsnew-open" onclick={openWhatsNew}>{$_("wn.open")}</button></div></div>
</div>

<div class="card ab-sec">
  <h4>{h("ab.legal")}</h4>
  {#if SHOW_LEGAL_LINKS}
    <div class="rw"><b>{h("ab.eula")}</b><div class="rr"><button type="button" class="btn sm" data-testid="about-eula" onclick={() => openDoc(SUPPORT.eulaUrl)}>{h("g.view")}</button></div></div>
    <div class="rw"><b>{h("ab.priv")}</b><div class="rr"><button type="button" class="btn sm" data-testid="about-privacy" onclick={() => openDoc(SUPPORT.privacyUrl)}>{h("g.view")}</button></div></div>
  {/if}
  <div class="rw"><div><b>{h("ab.lic")}</b><small>{h("ab.lic.d")}</small></div><div class="rr"><button type="button" class="btn sm" data-testid="lic-open" onclick={() => (licOpen = true)}>{h("g.view")}</button></div></div>
  {#if linkErr}<div class="rw"><span class="bd rec" role="alert" data-testid="about-link-err"><Icon name="warn" />{h("ab.link.err")}</span></div>{/if}
</div>

<div class="card ab-sec">
  <h4>{h("ab.help")}</h4>
  <div class="rw"><div><b>{h("ab.sup")}</b></div><div class="rr"><a href={`mailto:${SUPPORT.email}`} data-testid="about-support">{SUPPORT.email}</a></div></div>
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

{#if licOpen}<LicencesDialog onclose={() => (licOpen = false)} />{/if}
{#if repOpen}<ReportDialog onclose={() => (repOpen = false)} />{/if}

