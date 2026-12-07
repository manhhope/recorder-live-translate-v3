<script lang="ts">
  // Du lieu da cap nhat: tu -> den phien ban, ten va dung luong ban sao luu, han giu (hoac ghi chu "khong co ban sao luu").
  import { onMount } from "svelte";
  import { _, formatDate, locale, currentLocale, decimalSep } from "../i18n/index.ts";
  import type { Locale } from "../i18n/format.ts";
  import Icon from "./Icon.svelte";
  import { upgradeDone, closeUpgradeDone } from "./upgrade-done.svelte.ts";
  import { formatBytes } from "./disk.ts";
  import { pushLayer } from "./layers.svelte.ts";

  const t = (k: string, v?: Record<string, string | number>) => $_("h1." + k, v ? { values: v } : undefined);
  const loc = $derived(($locale as Locale) ?? currentLocale());
  const r = $derived(upgradeDone.report);
  let okBtn = $state<HTMLButtonElement>();
  onMount(() => { okBtn?.focus(); return pushLayer("upgrade-done", closeUpgradeDone); });
</script>

<div class="tdlg wn-scrim">
  <div class="card wn" role="dialog" aria-modal="true" aria-labelledby="ud-t" data-testid="upgrade-done">
    <header class="wn-h"><h3 id="ud-t"><Icon name="check" />{t("mg.ok.t")}</h3></header>
    <div class="wn-b mg-b">
      <p>{t("mg.ok.b")}</p>
      {#if r}
        <p class="hint">{t("mg.from", { from: r.fromVersion, to: r.toVersion })}</p>
        {#if r.backupName}
          <p class="hint" data-testid="upgrade-keep">{t("mg.keep", { name: r.backupName, size: formatBytes(r.backupBytes, decimalSep(loc)), date: r.keptUntil ? formatDate(new Date(r.keptUntil), loc) : "" })}</p>
        {:else}
          <p class="hint" data-testid="upgrade-nobk">{t("mg.nobk.done")}</p>
        {/if}
      {/if}
    </div>
    <footer class="wn-f"><button type="button" class="btn primary" bind:this={okBtn} data-testid="upgrade-done-ok" onclick={closeUpgradeDone}>{t("mg.done.btn")}</button></footer>
  </div>
</div>
