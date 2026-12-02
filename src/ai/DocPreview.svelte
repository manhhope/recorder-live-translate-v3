<script lang="ts">
  // Xem truoc tai lieu (ADR-21): CHI la van ban thuan trong <pre>. Khong {@html}, khong lien ket, khong anh:
  // tai lieu la du lieu khong tin cay, nen khong bao gio duoc dung de dung giao dien.
  import { onMount, tick } from "svelte";
  import { _ } from "svelte-i18n";
  import Icon from "../lib/Icon.svelte";
  import { pushLayer } from "../lib/layers.svelte.ts";
  import * as api from "./api.ts";

  let { documentId, name, anchor = null, onClose }: { documentId: number; name: string; anchor?: string | null; onClose: () => void } = $props();

  let text = $state("");
  let start = $state(0);
  let end = $state(0);
  let total = $state(0);
  let loading = $state(true);
  let errCode = $state<string | null>(null);
  let pre: HTMLElement | undefined = $state();

  async function load(from: number, append: boolean) {
    loading = true; errCode = null;
    try {
      const p = await api.docPreview(documentId, null, from, api.DOC_PREVIEW_PAGE);
      text = append ? text + p.text : p.text;
      if (!append) start = p.offset;
      end = p.offset + Array.from(p.text).length;
      total = p.total_chars;
    } catch (e) { errCode = String(e); } finally { loading = false; }
  }
  onMount(() => {
    const unlayer = pushLayer("doc-preview", onClose);
    void (async () => {
      let from = 0;
      if (anchor) {
        try { const a = await api.docPreview(documentId, anchor, 0, 1); from = a.anchor_offset ?? 0; } catch { /* mo tu dau */ }
      }
      await load(from, false);
      await tick();
      pre?.scrollTo({ top: 0 });
    })();
    return unlayer;
  });
</script>

<div class="prev" role="dialog" aria-modal="true" aria-label={$_("ask.doc.prev.title")}>
  <div class="ph">
    <b title={name}>{name}</b>
    <button type="button" class="btn icon sm ghost" aria-label={$_("ask.doc.prev.close")} title={$_("ask.doc.prev.close")} onclick={onClose}><Icon name="close" /></button>
  </div>
  <p class="hint warn">{$_("ask.doc.prev.warn")}</p>
  {#if errCode}<div class="err" role="alert">{$_(api.errKey(errCode, null))}</div>{/if}
  <pre class="pre" bind:this={pre} data-testid="doc-preview-text">{text}</pre>
  <div class="pf">
    {#if loading}<span class="hint">{$_("ask.doc.prev.loading")}</span>{/if}
    {#if start > 0 && !loading}<button type="button" class="btn sm ghost" onclick={() => load(0, false)}>{$_("ask.doc.prev.start")}</button>{/if}
    {#if end < total && !loading}<button type="button" class="btn sm" onclick={() => load(end, true)}>{$_("ask.doc.prev.more")}</button>{/if}
  </div>
</div>

<style>
  .prev{position:absolute;inset:0;z-index:12;background:var(--rlt-card);display:flex;flex-direction:column;gap:6px;padding:10px 12px}
  .ph{display:flex;align-items:center;justify-content:space-between;gap:8px}
  .ph b{min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:var(--rlt-fh,14px)}
  .hint{margin:0;font-size:11px;color:var(--rlt-text2)}
  .pre{flex:1;min-height:0;overflow:auto;margin:0;white-space:pre-wrap;overflow-wrap:anywhere;font:12px/1.5 ui-monospace,"SF Mono",Menlo,monospace;background:var(--rlt-bg,transparent);border:1px solid var(--rlt-line);border-radius:var(--rlt-rb);padding:8px;color:var(--rlt-text)}
  .pf{display:flex;gap:6px;align-items:center;min-height:22px}
  .err{color:var(--rlt-rec);font-size:12px}
</style>
