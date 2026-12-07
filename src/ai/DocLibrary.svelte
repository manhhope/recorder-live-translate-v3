<script lang="ts">
  // Thu vien tai lieu da luu (ADR-21): them lai vao cuoc chat, hoac xoa han (co xac nhan). Phu kin popup nhu mockup.
  import { onMount } from "svelte";
  import { _, locale } from "svelte-i18n";
  import Icon from "../lib/Icon.svelte";
  import { pushLayer } from "../lib/layers.svelte.ts";
  import { formatDate, formatNumber, type Locale } from "../i18n/format.ts";
  import * as api from "./api.ts";
  import { DOC_TYPE_LABEL, docMeta } from "./doc-ui.ts";

  let { attachedIds, full, onAdd, onDeleted, onBack }: {
    attachedIds: number[]; full: boolean; onAdd: (d: api.DocumentDto) => Promise<void>; onDeleted: (id: number) => void; onBack: () => void;
  } = $props();

  let list = $state<api.DocumentDto[]>([]);
  let loaded = $state(false);
  let confirmId = $state<number | null>(null);
  let errCode = $state<string | null>(null);
  const loc = $derived(($locale as Locale) ?? "en");
  const nf = (n: number) => formatNumber(n, loc);
  const meta = (d: api.DocumentDto) => docMeta(d, (k, v) => $_(k, { values: v }), nf);
  const day = (iso: string) => { const t = Date.parse(iso.includes("T") || iso.endsWith("Z") ? iso : iso.replace(" ", "T") + "Z"); return Number.isNaN(t) ? iso : formatDate(t, loc, { dateStyle: "medium" }); };

  async function refresh() { try { list = await api.docList(); errCode = null; } catch (e) { errCode = String(e); } finally { loaded = true; } }
  async function add(d: api.DocumentDto) { errCode = null; try { await onAdd(d); } catch (e) { errCode = String(e); } }
  async function del(id: number) {
    try { await api.docDelete(id); confirmId = null; onDeleted(id); await refresh(); } catch (e) { errCode = String(e); }
  }
  onMount(() => { void refresh(); return pushLayer("doc-library", onBack); });
</script>

<div class="dlib" role="dialog" aria-modal="true" aria-label={$_("ask.doc.lib.title")} data-testid="doc-library">
  <div class="lh">
    <button type="button" class="btn icon sm ghost" aria-label={$_("ask.doc.lib.back")} title={$_("ask.doc.lib.back")} onclick={onBack}><Icon name="arrow" /></button>
    <b>{$_("ask.doc.lib.title")}</b>
    <span class="hint">{$_("ask.doc.lib.count", { values: { n: list.length } })}</span>
  </div>
  {#if errCode}<div class="err" role="alert">{$_(api.errKey(errCode, null))}</div>{/if}
  <div class="dl">
    {#if loaded && list.length === 0}<p class="empty">{$_("ask.doc.lib.empty")}</p>{/if}
    {#each list as d (d.document_id)}
      {#if confirmId === d.document_id}
        <div class="lrow confirm" role="alertdialog" aria-label={$_("ask.doc.lib.confirm.title")}>
          <div class="lm"><b>{$_("ask.doc.lib.confirm.title")}</b><div class="hint">{$_("ask.doc.lib.confirm.body")}</div></div>
          <button type="button" class="btn sm danger" onclick={() => del(d.document_id)}>{$_("ask.doc.lib.confirm.yes")}</button>
          <button type="button" class="btn sm ghost" onclick={() => (confirmId = null)}>{$_("common.cancel")}</button>
        </div>
      {:else}
        {@const on = attachedIds.includes(d.document_id)}
        <div class="lrow" data-testid="lib-row">
          <span class="dtype t-{d.format}">{DOC_TYPE_LABEL[d.format] ?? d.format}</span>
          <div class="lm"><div class="dname" title={d.display_name}>{d.display_name}</div><div class="hint">{meta(d)} · {$_("ask.doc.lib.saved", { values: { date: day(d.created_at) } })}</div></div>
          <button type="button" class="btn sm" disabled={on || full} onclick={() => add(d)}>{$_(on ? "ask.doc.lib.added" : "ask.doc.lib.add")}</button>
          <button type="button" class="btn icon sm ghost" aria-label={$_("ask.doc.lib.delete")} title={$_("ask.doc.lib.delete")} onclick={() => (confirmId = d.document_id)}><Icon name="trash" /></button>
        </div>
      {/if}
    {/each}
  </div>
</div>

<style>
  .dlib{position:absolute;inset:0;background:var(--rlt-card);z-index:11;display:flex;flex-direction:column;padding:10px 12px;gap:6px}
  .lh{display:flex;align-items:center;gap:8px}.lh b{margin-right:auto;font-size:var(--rlt-fh,14px)}
  .dl{flex:1;min-height:0;overflow:auto;display:flex;flex-direction:column}
  .empty{margin:auto;padding:24px;text-align:center;color:var(--rlt-text2)}
  .lrow{display:flex;gap:8px;align-items:center;padding:8px 4px;border-bottom:1px solid var(--rlt-line)}
  .lrow.confirm{background:color-mix(in srgb,var(--rlt-rec) 8%,transparent);flex-wrap:wrap}
  .lrow.confirm b{color:var(--rlt-rec)}
  .lm{flex:1;min-width:0}
  .dname{font-weight:600;font-size:12px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  .hint{font-size:11px;color:var(--rlt-text2);margin:0}
  .dtype{flex:none;width:36px;height:26px;border-radius:5px;display:grid;place-items:center;font:700 10px ui-monospace,"SF Mono",Menlo,monospace;border:1.5px solid currentColor;color:var(--rlt-text2)}
  .t-pdf{color:var(--rlt-rec)}.t-pptx{color:var(--rlt-warn)}.t-docx{color:var(--rlt-acc,var(--rlt-fill))}
  .err{color:var(--rlt-rec);font-size:12px}
</style>
