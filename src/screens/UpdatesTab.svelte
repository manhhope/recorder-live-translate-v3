<script lang="ts">
  // Tab "Cap nhat" (UX-2, V10): the Cap nhat + the "Du lieu va sao luu" (ban sao luu sinh ra khi nang cap nen o chung mot noi).
  import { onMount } from "svelte";
  import { _ } from "../i18n/index.ts";
  import type { Locale } from "../i18n/format.ts";
  import Icon from "../lib/Icon.svelte";
  import * as api from "../lib/api.ts";
  import UpdateCard from "./UpdateCard.svelte";
  import { formatBytes } from "../lib/disk.ts";
  import { formatDate, locale, currentLocale, decimalSep } from "../i18n/index.ts";

  const h = (k: string, v?: Record<string, string | number>) => $_("h1." + k, v ? { values: v } : undefined);
  const loc = $derived(($locale as Locale) ?? currentLocale());
  let dataErr = $state(false);
  let dinfo = $state<api.DataInfo | null>(null);
  let delState = $state<"idle" | "confirm" | "done">("idle");
  const bkBytes = $derived((dinfo?.backups ?? []).reduce((a, b) => a + b.bytes, 0));
  const bkUntil = $derived((dinfo?.backups ?? []).map(b => b.keepUntil).sort().slice(-1)[0] ?? "");

  async function loadData() {
    dataErr = false;
    try { dinfo = await api.dataInfo(); } catch { dataErr = true; }
  }
  async function delBackups() {
    if (delState !== "confirm") { delState = "confirm"; return; }
    try { await api.dataDeleteBackups(); delState = "done"; await loadData(); } catch { delState = "idle"; dataErr = true; }
  }
  onMount(() => { void loadData(); });
</script>

<h3>{$_("set.tab.updates")}</h3>

<UpdateCard />

<div class="card ab-sec" data-testid="data-card">
  <h4>{h("ab.data")}</h4>
  {#if dataErr}<p class="hint" role="alert"><Icon name="warn" /> {h("ab.data.err")}</p>{/if}
  <div class="rw"><b>{h("ab.data.folder")}</b>
    <div class="rr"><code data-testid="data-dir" style="overflow-wrap:anywhere">{dinfo?.dataDir ?? ""}</code>
      <button type="button" class="btn sm" data-testid="data-open" onclick={() => api.dataOpenFolder().catch(() => (dataErr = true))}>{h("g.show")}</button></div>
  </div>
  <div class="rw"><div><b>{h("ab.data.bk")}</b>
      <small data-testid="data-bk">{#if dinfo && dinfo.backups.length}{h("ab.data.bk.d", { count: dinfo.backups.length, size: formatBytes(bkBytes, decimalSep(loc)), date: bkUntil ? formatDate(new Date(bkUntil), loc) : "" })}{:else}{h("ab.data.none")}{/if}</small></div>
    <div class="rr">
      {#if dinfo && dinfo.backups.length}
        {#if delState === "confirm"}<span class="hint" role="status" style="margin:0">{h("ab.data.del.q")}</span>{/if}
        <button type="button" class="btn sm {delState === 'confirm' ? 'primary' : ''}" data-testid="data-del" onclick={delBackups}>{delState === "confirm" ? h("g.done") : h("ab.data.del")}</button>
        {#if delState === "confirm"}<button type="button" class="btn sm ghost" onclick={() => (delState = "idle")}>{h("g.cancel")}</button>{/if}
      {:else if delState === "done"}<span class="bd ok" role="status"><Icon name="check" />{h("ab.data.del.ok")}</span>{/if}
    </div>
  </div>
</div>
