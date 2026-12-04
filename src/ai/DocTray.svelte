<script lang="ts">
  // Khay tai lieu trong popup Hoi AI (ADR-21, mockup popup-ask-ai-documents.html). Moi dong: nhan loai tep, ten, meta,
  // nut go. Dong dang chuyen doi co thanh chay; dong loi co nut "Bo qua". Khong co duong dan hay ma bam: chi `document_id`.
  import { _, locale } from "svelte-i18n";
  import Icon from "../lib/Icon.svelte";
  import { formatNumber } from "../i18n/format.ts";
  import { DOC_MAX_PER_CHAT, type DocumentDto } from "./api.ts";
  import { DOC_TYPE_LABEL, docMeta } from "./doc-ui.ts";

  export interface PendingDoc { key: number; name: string; errKey: string | null; errValues?: Record<string, string | number> }
  let { docs, pending, onRemove, onDismiss, onOpen }: {
    docs: DocumentDto[]; pending: PendingDoc[]; onRemove: (id: number) => void; onDismiss: (key: number) => void; onOpen: (id: number) => void;
  } = $props();

  const loc = $derived($locale === "pt-PT" ? "pt-PT" : "en");
  const nf = (n: number) => formatNumber(n, loc);
  const meta = (d: DocumentDto) => docMeta(d, (k, v) => $_(k, { values: v }), nf);
  const typeOf = (f: string) => DOC_TYPE_LABEL[f] ?? f.toUpperCase();
</script>

{#if docs.length || pending.length}
  <div class="dtray" role="group" aria-label={$_("ask.doc.tray.title")} data-testid="doc-tray">
    <div class="dth"><b>{$_("ask.doc.tray.title")}</b><span>{$_("ask.doc.tray.count", { values: { n: docs.length, max: DOC_MAX_PER_CHAT } })}</span></div>
    <div class="dlist">
      {#each docs as d (d.document_id)}
        <div class="drow" data-testid="doc-row">
          <span class="dtype t-{d.format}">{typeOf(d.format)}</span>
          <button type="button" class="dmain open" onclick={() => onOpen(d.document_id)} title={d.display_name}>
            <span class="dname">{d.display_name}</span>
            <span class="dmeta">{meta(d)}</span>
          </button>
          <button type="button" class="btn icon sm ghost" aria-label={$_("ask.doc.remove", { values: { name: d.display_name } })} title={$_("ask.doc.remove", { values: { name: d.display_name } })} onclick={() => onRemove(d.document_id)}><Icon name="close" /></button>
          {#if d.reused}<div class="dx hint">{$_("ask.doc.reused")}</div>{/if}
        </div>
      {/each}
      {#each pending as p (p.key)}
        <div class="drow" class:bad={!!p.errKey} data-testid={p.errKey ? "doc-row-err" : "doc-row-busy"}>
          <span class="dtype">{p.errKey ? "!" : "..."}</span>
          <div class="dmain">
            <div class="dname">{p.name}</div>
            {#if p.errKey}
              <div class="dmeta e" role="alert">{$_(p.errKey, { values: p.errValues })}</div>
            {:else}
              <div class="dmeta">{$_("ask.doc.converting")}</div><div class="dbar"><i></i></div>
            {/if}
          </div>
          {#if p.errKey}<button type="button" class="btn sm ghost" onclick={() => onDismiss(p.key)}>{$_("ask.doc.dismiss")}</button>{/if}
        </div>
      {/each}
    </div>
  </div>
{/if}

<style>
  .dtray{margin:0;border:1px solid var(--rlt-line);border-radius:var(--rlt-rb);background:var(--rlt-bg,transparent);flex:0 1 auto;display:flex;flex-direction:column;min-height:0;overflow:hidden}
  .dth{display:flex;align-items:center;gap:8px;padding:4px 8px;font-size:11px;color:var(--rlt-text2)}
  .dth b{color:var(--rlt-text);font-size:12px;font-weight:600;margin-right:auto}
  .dlist{max-height:112px;min-height:44px;overflow:auto;display:flex;flex-direction:column;border-top:1px solid var(--rlt-line)}
  .drow{display:flex;flex-wrap:wrap;gap:4px 8px;align-items:center;padding:5px 4px 5px 8px;border-bottom:1px solid var(--rlt-line)}
  .drow:last-child{border-bottom:0}
  .drow.bad{background:color-mix(in srgb,var(--rlt-rec) 8%,transparent)}
  .dtype{flex:none;width:36px;height:26px;border-radius:5px;display:grid;place-items:center;font:700 10px ui-monospace,"SF Mono",Menlo,monospace;border:1.5px solid currentColor;color:var(--rlt-text2)}
  .t-pdf{color:var(--rlt-rec)}.t-pptx{color:var(--rlt-warn)}.t-docx{color:var(--rlt-acc,var(--rlt-fill))}
  .dmain{flex:1;min-width:0;text-align:left}
  .open{border:0;background:transparent;padding:0;cursor:pointer;color:inherit;font:inherit;display:flex;flex-direction:column}
  .open:hover .dname{text-decoration:underline}
  .dname{font-weight:600;font-size:12px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;display:block}
  .dmeta{font-size:11px;color:var(--rlt-text2);white-space:nowrap;overflow:hidden;text-overflow:ellipsis;display:block}
  .dmeta.e{color:var(--rlt-rec);white-space:normal}
  .dx{flex-basis:100%;padding-left:44px;margin:0}
  .hint{font-size:11px;color:var(--rlt-text2)}
  .dbar{height:3px;border-radius:2px;background:var(--rlt-ctl);overflow:hidden;margin-top:4px}
  .dbar i{display:block;height:100%;width:40%;background:var(--rlt-acc,var(--rlt-fill));border-radius:2px;animation:slide 1.2s ease-in-out infinite}
  @keyframes slide{0%{margin-left:-40%}100%{margin-left:100%}}
  @media (prefers-reduced-motion:reduce){.dbar i{animation:none;margin-left:0;width:60%}}
</style>
