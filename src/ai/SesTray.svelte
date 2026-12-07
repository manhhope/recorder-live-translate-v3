<script lang="ts">
  // Khay session phu MOT HANG (ADR-24), cung kieu khay tai lieu: chip dau + "+N", bam mo danh sach co nut go.
  // Go chi xoa lien ket, session khong bi xoa. Khong hien duong dan hay ma noi bo.
  import { tick } from "svelte";
  import { _, locale } from "svelte-i18n";
  import Icon from "../lib/Icon.svelte";
  import { formatDate, type Locale } from "../i18n/format.ts";
  import { SES_MAX } from "./api.ts";

  export interface TrayItem { session_id: string; title: string; started_at: string; label: string; live: boolean }
  let { items, open, lineEl = $bindable(), onToggle, onRemove, onEmpty }: {
    items: TrayItem[]; open: boolean; lineEl?: HTMLButtonElement;
    onToggle: () => void; onRemove: (id: string) => Promise<boolean>; onEmpty: () => void;
  } = $props();

  const loc = $derived(($locale as Locale) ?? "en");
  const tz = Intl.DateTimeFormat().resolvedOptions().timeZone;
  const day = (iso: string) => { const t = Date.parse(iso); return Number.isNaN(t) ? iso : formatDate(t, loc, { dateStyle: "medium", timeZone: tz }); };
  const first = $derived(items[0]);
  const rest = $derived(items.length - 1);
  const lineLabel = $derived(`${first?.title ?? ""}, ${first ? day(first.started_at) : ""}${rest > 0 ? `, +${rest}` : ""}. ${$_("ask.ses.picker.title")}`);
  let root: HTMLElement | undefined = $state();

  async function rm(i: number, id: string) {
    if (!(await onRemove(id))) return;
    await tick();
    const btns = root?.querySelectorAll<HTMLElement>("[data-rm]");
    if (btns && btns.length) btns[Math.min(i, btns.length - 1)].focus();
    else onEmpty();
  }
</script>

{#if items.length > 0}
  <div class="swrap" bind:this={root} data-pop-zone="ses-tray">
    <button type="button" class="sline" class:open bind:this={lineEl} data-testid="ses-line" aria-expanded={open} aria-controls="ask-ses-tray" aria-label={lineLabel} title={$_("ask.ses.picker.title")} onclick={onToggle}>
      <span class="stag" aria-hidden="true">{first.label}</span>
      <span class="nm">{first.title}</span>
      <span class="mt">{day(first.started_at)}{#if first.live} · {$_("ask.ses.live")}{/if}</span>
      {#if rest > 0}<span class="cnt" aria-hidden="true" data-testid="ses-more">+{rest}</span>{/if}
    </button>
    {#if open}
      <div class="pop tray" id="ask-ses-tray" role="group" aria-label={$_("ask.ses.picker.title")} data-testid="ses-tray">
        <div class="ph"><b>{$_("ask.ses.picker.title")}</b><span>{$_("ask.ses.sel.count", { values: { n: items.length, max: SES_MAX } })}</span></div>
        <div class="dlist">
          {#each items as s, i (s.session_id)}
            <div class="trow" data-testid="ses-row-tray">
              <span class="stag" aria-hidden="true">{s.label}</span>
              <span class="tn"><span class="dname" title={s.title}>{s.title}</span><span class="dmeta">{day(s.started_at)}{#if s.live} · {$_("ask.ses.live")}{/if}</span></span>
              <button type="button" class="btn icon sm ghost rmb" data-rm={s.session_id} aria-label={$_("ask.ses.remove", { values: { name: s.title } })} title={$_("ask.ses.remove", { values: { name: s.title } })} onclick={() => rm(i, s.session_id)}><Icon name="close" /></button>
            </div>
          {/each}
        </div>
      </div>
    {/if}
  </div>
{/if}

<style>
  .swrap{position:relative;display:flex;height:30px;flex:none}
  .sline{flex:1;min-width:0;display:flex;align-items:center;gap:8px;height:30px;padding:0 6px;border:1px solid var(--rlt-line);border-radius:var(--rlt-rb);background:var(--rlt-bg,transparent);color:var(--rlt-text);font:inherit;text-align:left;cursor:pointer}
  .sline.open{background:var(--rlt-sel,var(--rlt-ctl))}
  .stag{flex:none;min-width:24px;height:18px;padding:0 4px;box-sizing:border-box;border-radius:4px;display:grid;place-items:center;font:700 10px ui-monospace,"SF Mono",Menlo,monospace;border:1px solid var(--rlt-acc,var(--rlt-fill));color:var(--rlt-acc,var(--rlt-fill))}
  .nm{flex:1;min-width:0;font-weight:600;font-size:12px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  .mt{flex:none;font-size:11px;color:var(--rlt-text2);white-space:nowrap}
  .cnt{flex:none;height:20px;padding:0 7px;border-radius:99px;background:var(--rlt-ctl);font-size:11px;font-weight:600;line-height:20px}
  .pop{position:absolute;z-index:20;background:var(--rlt-card);border:1px solid var(--rlt-line);border-radius:var(--rlt-rc);box-shadow:var(--rlt-sh2);padding:4px;text-align:left}
  .tray{bottom:calc(100% + 6px);left:0;right:0}
  .ph{display:flex;align-items:center;gap:8px;padding:4px 8px;font-size:11px;color:var(--rlt-text2)}
  .ph b{color:var(--rlt-text);font-size:12px;font-weight:600;margin-right:auto}
  .dlist{max-height:132px;overflow:auto;display:flex;flex-direction:column}
  .trow{display:flex;gap:8px;align-items:center;min-height:40px;padding:0 2px 0 6px;border-top:1px solid var(--rlt-line)}
  .tn{flex:1;min-width:0;display:flex;flex-direction:column}
  .dname{font-weight:600;font-size:12px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  .dmeta{font-size:11px;color:var(--rlt-text2);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  .rmb{color:var(--rlt-text2);width:28px;height:28px}
</style>
