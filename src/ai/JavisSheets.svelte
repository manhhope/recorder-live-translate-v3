<script lang="ts">
  // Hop dong y gui noi dung cho Javis (AC-108.2) va hop xac nhan "Xac minh brain" (AC-103, D4) trong popup Hoi AI.
  // Hai hop dung chung chan nut co dinh: noi dung cuon, nut luon thay. Khong goi lenh nao: cha lo viec goi (D-4: chi 4 lenh).
  import { onMount, tick } from "svelte";
  import { _ } from "svelte-i18n";
  import Icon from "../lib/Icon.svelte";
  import { pushLayer } from "../lib/layers.svelte.ts";

  let { kind, brainPath = null, overlap = false, busy = false, onOk, onCancel }: {
    kind: "consent" | "verify"; brainPath?: string | null; overlap?: boolean; busy?: boolean; onOk: () => void; onCancel: () => void;
  } = $props();

  let root: HTMLElement | undefined = $state();
  onMount(() => { void tick().then(() => root?.querySelector<HTMLElement>("button.primary")?.focus()); });
  $effect(() => pushLayer("ask-javis-" + kind, onCancel));
  const POINTS = ["ask.jv.consent.hop1", "ask.jv.consent.hop2", "ask.jv.consent.session"] as const;
</script>

<div class="scrim" data-testid={kind === "consent" ? "jv-consent" : "jv-verify-dlg"}>
  <div class="sheet" role="alertdialog" aria-modal="true" aria-labelledby="jv-sheet-t" bind:this={root}>
    <div class="sb">
      {#if kind === "consent"}
        <b class="tt" id="jv-sheet-t">{$_("ask.jv.consent.title")}</b>
        <ol>
          {#each POINTS as k, i (k)}<li><span class="n">{i + 1}</span><span>{$_(k)}</span></li>{/each}
          <li class="key"><span class="n">4</span><span>{#if brainPath}{$_("ask.jv.consent.brain_path", { values: { path: brainPath } })}<br />{/if}{$_("ask.jv.consent.allbrains")}</span></li>
          <li><span class="n">5</span><span>{$_("ask.jv.consent.brain")}</span></li>
        </ol>
        <h5>{$_("ask.jv.consent.extra")}</h5>
        <ul>
          <li><Icon name="warn" /><span>{$_("ask.jv.consent.full_access")}</span></li>
          <li><Icon name="info" /><span>{$_("ask.jv.leaves_trace")}</span></li>
          <li><Icon name="info" /><span>{$_("ask.jv.session_title")}</span></li>
          {#if overlap}<li data-testid="jv-overlap"><Icon name="warn" /><span>{$_("ask.jv.consent.overlap")}</span></li>{/if}
        </ul>
      {:else}
        <b class="tt" id="jv-sheet-t">{$_("set.javis.ask.verify_title")}</b>
        {#if brainPath}<p>{$_("ask.jv.consent.brain_path", { values: { path: brainPath } })}</p>{/if}
        <p class="w">{$_("ask.jv.consent.verify")}</p>
        <p>{$_("ask.jv.consent.allbrains")}</p>
      {/if}
    </div>
    <div class="sf">
      <button type="button" class="btn sm" disabled={busy} onclick={onCancel}>{$_("ask.jv.consent.cancel")}</button>
      <button type="button" class="btn sm primary" disabled={busy} onclick={onOk}>{kind === "consent" ? $_("ask.jv.consent.ok") : $_("ask.jv.verify_brain")}</button>
    </div>
  </div>
</div>

<style>
  .scrim{position:absolute;inset:0;z-index:35;background:rgba(0,0,0,.42);display:flex;align-items:flex-end;justify-content:center;padding:10px;box-sizing:border-box}
  .sheet{display:flex;flex-direction:column;width:100%;max-height:100%;background:var(--rlt-card);border:1px solid var(--rlt-warn);border-radius:var(--rlt-rc);box-shadow:var(--rlt-sh2);text-align:left}
  .sb{flex:1 1 auto;min-height:0;overflow:auto;padding:12px 12px 6px;overflow-wrap:anywhere}
  .tt{display:block;font-size:var(--rlt-fh,14px);font-weight:600;margin-bottom:8px}
  ol,ul{margin:0;padding:0;list-style:none;display:flex;flex-direction:column;gap:8px}
  li{display:flex;gap:8px;align-items:flex-start;font-size:12px;line-height:1.4;color:var(--rlt-text)}
  li.key{border:1px solid var(--rlt-warn);border-radius:var(--rlt-rb);padding:6px 8px}
  .n{flex:none;width:18px;height:18px;border-radius:50%;border:1px solid var(--rlt-line);display:grid;place-items:center;font-size:11px;font-weight:600;color:var(--rlt-text2)}
  h5{margin:12px 0 6px;font-size:11px;font-weight:600;color:var(--rlt-text2)}
  ul li{color:var(--rlt-text2);font-size:11px}
  ul li :global(.i){flex:none;width:14px;height:14px;margin-top:1px}
  ul li:first-child :global(.i), ul li[data-testid="jv-overlap"] :global(.i){color:var(--rlt-warn)}
  p{margin:0 0 8px;font-size:12px;line-height:1.4;color:var(--rlt-text2)}
  p.w{color:var(--rlt-text)}
  .sf{flex:none;display:flex;gap:8px;justify-content:flex-end;flex-wrap:wrap;padding:8px 12px 10px;border-top:1px solid var(--rlt-line)}
  .sf .btn{white-space:normal;height:auto;min-height:24px;padding-top:3px;padding-bottom:3px;text-align:center}
</style>
