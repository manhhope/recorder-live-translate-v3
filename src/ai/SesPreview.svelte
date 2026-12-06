<script lang="ts">
  // Xem truoc CHI DOC cua mot session phu (ADR-24): van ban thuan trong <pre>, khong {@html}, khong dieu huong khoi man dang xem.
  // Cuon toi dong co moc gio duoc bam (xap xi theo ti le ky tu; chua neo chinh xac, ghi o bao cao).
  import { onMount, tick } from "svelte";
  import { _ } from "svelte-i18n";
  import Icon from "../lib/Icon.svelte";
  import { pushLayer } from "../lib/layers.svelte.ts";
  import * as api from "./api.ts";

  let { conversationId, sessionId, name, time = null, onClose }: { conversationId: number; sessionId: string; name: string; time?: string | null; onClose: () => void } = $props();
  let text = $state("");
  let shown = $state(0);
  let total = $state(0);
  let loading = $state(true);
  let errCode = $state<string | null>(null);
  let pre: HTMLElement | undefined = $state();

  onMount(() => {
    const unlayer = pushLayer("ses-preview", onClose);
    void (async () => {
      try {
        const p = await api.sesPreview(conversationId, sessionId);
        text = p.text; shown = p.lines_shown; total = p.lines_total;
      } catch (e) { errCode = String(e); } finally { loading = false; }
      await tick();
      if (time && pre) {
        const at = text.indexOf(`[${time}]`);
        if (at > 0) pre.scrollTo({ top: Math.max(0, (at / Math.max(1, text.length)) * pre.scrollHeight - 24) });
      }
    })();
    return unlayer;
  });
</script>

<div class="prev" role="dialog" aria-modal="true" aria-label={name} data-testid="ses-preview">
  <div class="ph">
    <b title={name}>{name}</b>
    <button type="button" class="btn icon sm ghost" aria-label={$_("ask.doc.prev.close")} title={$_("ask.doc.prev.close")} onclick={onClose}><Icon name="close" /></button>
  </div>
  {#if total > 0}<p class="hint">{$_("ask.ses.lines", { values: { used: shown, total, name } })}</p>{/if}
  {#if errCode}<div class="err" role="alert">{$_(api.errKey(errCode, null))}</div>{/if}
  {#if loading}<p class="hint">{$_("ask.doc.prev.loading")}</p>{/if}
  <pre class="pre" bind:this={pre} data-testid="ses-preview-text">{text}</pre>
</div>

<style>
  .prev{position:absolute;inset:0;z-index:12;background:var(--rlt-card);display:flex;flex-direction:column;gap:6px;padding:10px 12px}
  .ph{display:flex;align-items:center;justify-content:space-between;gap:8px}
  .ph b{min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:var(--rlt-fh,14px)}
  .hint{margin:0;font-size:11px;color:var(--rlt-text2)}
  .pre{flex:1;min-height:0;overflow:auto;margin:0;white-space:pre-wrap;overflow-wrap:anywhere;font:12px/1.5 ui-monospace,"SF Mono",Menlo,monospace;background:var(--rlt-bg,transparent);border:1px solid var(--rlt-line);border-radius:var(--rlt-rb);padding:8px;color:var(--rlt-text)}
  .err{color:var(--rlt-rec);font-size:12px}
</style>
