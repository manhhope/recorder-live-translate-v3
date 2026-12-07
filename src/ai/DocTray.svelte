<script lang="ts">
  // Dong tai lieu MOT HANG trong popup Hoi AI (thiet ke docs/ho-ai-popup-gon.md, thay khay mo san cua ADR-21).
  // Mac dinh chi hien muc dau + chip "+N". Bam dong (hoac +N) mo danh sach day du dang popover phu len khung chat, moi muc co nut go.
  // Tep bi tu choi hien thanh dong do chong tren dong tai lieu, co nut Bo qua. Khong co duong dan hay ma bam: chi `document_id`.
  import { tick, type Snippet } from "svelte";
  import { _, locale } from "svelte-i18n";
  import Icon from "../lib/Icon.svelte";
  import { formatNumber, type Locale } from "../i18n/format.ts";
  import { DOC_MAX_PER_CHAT, type DocumentDto } from "./api.ts";
  import { DOC_TYPE_LABEL, docMeta, docMetaShort, shortCount } from "./doc-ui.ts";

  export interface PendingDoc { key: number; name: string; errKey: string | null; errValues?: Record<string, string | number> }
  /** Tep dang cho nguoi dung dong y gui tai lieu (chua chuyen doi, chua gan). */
  export interface WaitingDoc { name: string; n: number }
  let { docs, pending, waiting = null, open, lineEl = $bindable(), onToggle, onRemove, onEmpty, onDismiss, onOpen, info }: {
    docs: DocumentDto[]; pending: PendingDoc[]; waiting?: WaitingDoc | null; open: boolean; lineEl?: HTMLButtonElement;
    onToggle: () => void; onRemove: (id: number) => Promise<boolean>; onEmpty: () => void; onDismiss: (key: number) => void; onOpen: (id: number) => void;
    /** Nut (i) dat cuoi dong tai lieu; khi khong co dong thi cha tu dat o hang chip nhanh. */
    info?: Snippet;
  } = $props();

  const loc = $derived(($locale as Locale) ?? "en");
  const nf = (n: number) => formatNumber(n, loc);
  const meta = (d: DocumentDto) => docMeta(d, (k, v) => $_(k, { values: v }), nf);
  const metaShort = (d: DocumentDto) => docMetaShort(d, (k, v) => $_(k, { values: v }), n => shortCount(n, loc));
  const typeOf = (f: string) => DOC_TYPE_LABEL[f] ?? f.toUpperCase();

  const errs = $derived(pending.filter(p => !!p.errKey));
  const conv = $derived(pending.filter(p => !p.errKey));
  const total = $derived(docs.length + conv.length + (waiting?.n ?? 0));
  const rest = $derived(total - 1);
  const first = $derived(docs[0] ?? null);
  const firstName = $derived(first?.display_name ?? conv[0]?.name ?? waiting?.name ?? "");
  const metaText = $derived(waiting ? $_("ask.doc.waiting") : conv.length ? $_("ask.doc.converting") : first ? metaShort(first) : "");
  const lineLabel = $derived(`${firstName}, ${metaText}${rest > 0 ? `, +${rest}` : ""}. ${$_("ask.doc.line.show")}`);
  const hasRows = $derived(docs.length + conv.length > 0);
  let root: HTMLElement | undefined = $state();

  async function rm(i: number, id: number) {
    if (!(await onRemove(id))) return;
    await tick();
    const btns = root?.querySelectorAll<HTMLElement>("[data-rm]");
    if (btns && btns.length) btns[Math.min(i, btns.length - 1)].focus();
    else onEmpty();
  }
</script>

<div class="dwrap" bind:this={root}>
  {#each errs as p (p.key)}
    <div class="dline derr" role="alert" data-testid="doc-row-err">
      <Icon name="warn" />
      <span class="et"><b class="en">{p.name}</b> {$_(p.errKey!, { values: p.errValues })}</span>
      <button type="button" class="btn icon sm ghost" aria-label={$_("ask.doc.dismiss")} title={$_("ask.doc.dismiss")} onclick={() => onDismiss(p.key)}><Icon name="close" /></button>
    </div>
  {/each}
  {#if total > 0}
    <div class="dl1" data-pop-zone="tray">
      <button type="button" class="dline" class:open bind:this={lineEl} data-testid="doc-line" aria-expanded={open} aria-controls="ask-doc-tray" aria-label={lineLabel} title={$_("ask.doc.line.show")} onclick={onToggle}>
        <span class="dtype" class:t-pdf={first?.format === "pdf"} class:t-pptx={first?.format === "pptx"} class:t-docx={first?.format === "docx"} aria-hidden="true">{first ? typeOf(first.format) : "..."}</span>
        <span class="nm">{firstName}</span>
        <span class="mt" class:wait={!!waiting}>{#if conv.length && !waiting}<span class="spin"><Icon name="refresh" /></span>{/if}{metaText}</span>
        {#if rest > 0}<span class="cnt" aria-hidden="true" data-testid="doc-more">+{rest}</span>{/if}
      </button>
      {#if open && hasRows}
        <div class="pop tray" id="ask-doc-tray" role="group" aria-label={$_("ask.doc.tray.title")} data-testid="doc-tray">
          <div class="ph"><b>{$_("ask.doc.tray.title")}</b><span>{$_("ask.doc.tray.count", { values: { n: docs.length, max: DOC_MAX_PER_CHAT } })}</span></div>
          <div class="dlist">
            {#each docs as d, i (d.document_id)}
              <div class="trow" data-testid="doc-row">
                <span class="dtype t-{d.format}" aria-hidden="true">{typeOf(d.format)}</span>
                <button type="button" class="tn" onclick={() => onOpen(d.document_id)} title={d.display_name}>
                  <span class="dname">{d.display_name}</span>
                  <span class="dmeta">{meta(d)}{#if d.reused} · {$_("ask.doc.reused")}{/if}</span>
                </button>
                <button type="button" class="btn icon sm ghost rm" data-rm={d.document_id} aria-label={$_("ask.doc.remove", { values: { name: d.display_name } })} title={$_("ask.doc.remove", { values: { name: d.display_name } })} onclick={() => rm(i, d.document_id)}><Icon name="close" /></button>
              </div>
            {/each}
            {#each conv as p (p.key)}
              <div class="trow" data-testid="doc-row-busy">
                <span class="dtype" aria-hidden="true">...</span>
                <div class="tn static"><span class="dname">{p.name}</span><span class="dmeta">{$_("ask.doc.converting")}</span><span class="dbar"><i></i></span></div>
              </div>
            {/each}
          </div>
        </div>
      {/if}
      {@render info?.()}
    </div>
  {/if}
</div>

<style>
  .dwrap{display:flex;flex-direction:column;gap:6px;flex:none}
  .dl1{position:relative;display:flex;align-items:center;gap:6px;height:30px}
  .dline{flex:1;min-width:0;display:flex;align-items:center;gap:8px;height:30px;padding:0 6px;border:1px solid var(--rlt-line);border-radius:var(--rlt-rb);background:var(--rlt-bg,transparent);color:var(--rlt-text);font:inherit;text-align:left;cursor:pointer}
  .dline.open{background:var(--rlt-sel,var(--rlt-ctl))}
  .dline .dtype{width:30px;height:18px;border-radius:4px;font-size:9px;border-width:1px}
  .nm{flex:1;min-width:0;font-weight:600;font-size:12px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  .mt{flex:none;font-size:11px;color:var(--rlt-text2);white-space:nowrap;display:inline-flex;gap:4px;align-items:center}
  .mt.wait{color:var(--rlt-warn)}
  .mt :global(.i){width:12px;height:12px}
  .cnt{flex:none;height:20px;padding:0 7px;border-radius:99px;background:var(--rlt-ctl);font-size:11px;font-weight:600;line-height:20px;color:var(--rlt-text)}
  .dline.derr{height:auto;min-height:30px;padding:3px 2px 3px 8px;gap:6px;border-color:var(--rlt-rec);font-size:11px;cursor:default;background:color-mix(in srgb,var(--rlt-rec) 8%,transparent)}
  .dline.derr :global(.i){color:var(--rlt-rec)}
  .dline.derr .et{flex:1;min-width:0;overflow-wrap:anywhere}
  .dline.derr .en{font-weight:600}
  .dtype{flex:none;width:32px;height:20px;border-radius:4px;display:grid;place-items:center;font:700 9px ui-monospace,"SF Mono",Menlo,monospace;border:1px solid currentColor;color:var(--rlt-text2)}
  .t-pdf{color:var(--rlt-rec)}.t-pptx{color:var(--rlt-warn)}.t-docx{color:var(--rlt-acc,var(--rlt-fill))}
  .pop{position:absolute;z-index:20;background:var(--rlt-card);border:1px solid var(--rlt-line);border-radius:var(--rlt-rc);box-shadow:var(--rlt-sh2);padding:4px;text-align:left}
  .tray{bottom:calc(100% + 6px);left:0;right:0}
  .ph{display:flex;align-items:center;gap:8px;padding:4px 8px;font-size:11px;color:var(--rlt-text2)}
  .ph b{color:var(--rlt-text);font-size:12px;font-weight:600;margin-right:auto}
  .dlist{max-height:176px;overflow:auto;display:flex;flex-direction:column;align-items:stretch;flex-wrap:nowrap;gap:0}
  .trow{display:flex;gap:8px;align-items:center;min-height:40px;padding:0 2px 0 6px;border-top:1px solid var(--rlt-line)}
  .tn{flex:1;min-width:0;border:0;background:transparent;text-align:left;padding:0;min-height:36px;display:flex;flex-direction:column;justify-content:center;border-radius:4px;color:inherit;font:inherit;cursor:pointer}
  .tn.static{cursor:default}
  button.tn:hover .dname{text-decoration:underline}
  .dname{font-weight:600;font-size:12px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;display:block}
  .dmeta{font-size:11px;color:var(--rlt-text2);white-space:nowrap;overflow:hidden;text-overflow:ellipsis;display:block}
  .rm{color:var(--rlt-text2);width:28px;height:28px}
  .dbar{display:block;height:3px;border-radius:2px;background:var(--rlt-ctl);overflow:hidden;margin-top:3px}
  .dbar i{display:block;height:100%;width:40%;background:var(--rlt-acc,var(--rlt-fill));border-radius:2px;animation:slide 1.2s ease-in-out infinite}
  @keyframes slide{0%{margin-left:-40%}100%{margin-left:100%}}
  @media (prefers-reduced-motion:reduce){.dbar i{animation:none;margin-left:0;width:60%}}
</style>
