<script lang="ts">
  // Giay phep ben thu ba: danh sach sinh tu tep NOTICE di kem app (lenh notice_text). Tim theo ten/giay phep, chep ca danh sach.
  import { onMount } from "svelte";
  import { _ } from "../i18n/index.ts";
  import Icon from "./Icon.svelte";
  import * as api from "./api.ts";
  import { filterComponents, parseNotice, type Component } from "./notice-parse.ts";
  import { pushLayer } from "./layers.svelte.ts";

  let { onclose }: { onclose: () => void } = $props();
  const t = (k: string, v?: Record<string, string | number>) => $_("h1." + k, v ? { values: v } : undefined);
  let list = $state<Component[]>([]);
  let raw = $state("");
  let loading = $state(true);
  let failed = $state(false);
  let q = $state("");
  let copied = $state(false);
  let inp = $state<HTMLInputElement>();
  const shown = $derived(filterComponents(list, q));

  onMount(() => {
    inp?.focus();
    api.noticeText().then(x => { raw = x; list = parseNotice(x); }, () => { failed = true; }).finally(() => { loading = false; });
    return pushLayer("licences", onclose);
  });
  async function copy() {
    try { await navigator.clipboard.writeText(raw); copied = true; setTimeout(() => (copied = false), 2000); } catch { /* khong co quyen clipboard: khong danh dau da chep */ }
  }
</script>

<div class="tdlg wn-scrim">
  <div class="card wn" role="dialog" aria-modal="true" aria-labelledby="lic-t" data-testid="licences-dialog" style="width:min(640px,94vw)">
    <header class="wn-h">
      <h3 id="lic-t"><Icon name="info" />{t("lic.title")}</h3>
      <button type="button" class="btn icon ghost" aria-label={t("g.close")} title={t("g.close")} onclick={onclose}><Icon name="close" /></button>
    </header>
    <div class="wn-b ab-lic">
      <p class="hint">{t("lic.sub")}</p>
      <input type="search" bind:this={inp} bind:value={q} placeholder={t("lic.search")} aria-label={t("lic.search")} data-testid="lic-search" />
      <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      <div class="ab-lic-list" tabindex="0" role="region" aria-label={t("lic.title")}>
        {#if loading}<p class="hint" style="padding:8px">{t("lic.loading")}</p>
        {:else if failed}<p class="hint" role="alert" style="padding:8px">{t("lic.err")}</p>
        {:else if shown.length === 0}<p class="hint" style="padding:8px" data-testid="lic-none">{t("lic.none")}</p>
        {:else}
          <table>
            <thead><tr><th scope="col">{t("lic.c1")}</th><th scope="col">{t("lic.c2")}</th></tr></thead>
            <tbody>{#each shown as c (c.name + "@" + c.version)}<tr data-testid="lic-row"><td>{c.name} <small class="hint">{c.version}</small></td><td>{c.license}</td></tr>{/each}</tbody>
          </table>
        {/if}
      </div>
    </div>
    <footer class="wn-f" style="gap:8px">
      <button type="button" class="btn" disabled={!raw} data-testid="lic-copy" onclick={copy}><Icon name={copied ? "check" : "copy"} />{copied ? t("g.copied") : t("lic.copy")}</button>
      <button type="button" class="btn primary" onclick={onclose}>{t("g.close")}</button>
    </footer>
  </div>
</div>
