<script lang="ts">
  // Bo chon session phu (ADR-24, US-68): loc theo ten + khoang ngay (AND), tick nhieu dong, xac nhan MOT lan.
  // Chi doc danh sach tu may (khong gui gi di); dong y chi can khi gan/gui. Khong co lich: hai o ngay go tay theo ngon ngu giao dien (lech da ghi o bao cao).
  import { onDestroy, onMount, untrack } from "svelte";
  import { _, locale } from "svelte-i18n";
  import Icon from "../lib/Icon.svelte";
  import { pushLayer } from "../lib/layers.svelte.ts";
  import { formatDate, formatNumber } from "../i18n/format.ts";
  import * as api from "./api.ts";
  import { QUICKS, checkRange, diffSelection, formatUiDate, langPair, parseUiDate, quickRange, rowState, selectAllInResults, shortDuration, type Quick, type UiLoc } from "./ses-ui.ts";

  // `attached`: session phu da gan (tick san, theo thu tu gan). `onConfirm` nhan cac id da tick va tieu de/ngay de khay dung ngay.
  export interface PickInfo { title: string; started_at: string; live: boolean }
  let { currentId, attached, onConfirm, onBack }: {
    currentId: string; attached: { session_id: string; title: string; started_at: string; live: boolean }[]; onConfirm: (sel: string[], info: Record<string, PickInfo>) => void; onBack: () => void;
  } = $props();
  const attachedIds = untrack(() => attached.map(a => a.session_id));
  const known: Record<string, PickInfo> = untrack(() => Object.fromEntries(attached.map(a => [a.session_id, { title: a.title, started_at: a.started_at, live: a.live }])));

  const loc = $derived<UiLoc>($locale === "pt-PT" ? "pt-PT" : "en");
  let name = $state("");
  let quick = $state<Quick>("all");
  let fromText = $state("");
  let toText = $state("");
  let rows = $state<api.SessionBrief[]>([]);
  let sel = $state<string[]>([...attachedIds]);
  let loaded = $state(false);
  let errCode = $state<string | null>(null);
  let cap = $state<{ n: number; m: number } | null>(null);
  let seq = 0;
  let timer: ReturnType<typeof setTimeout> | undefined;

  let prevLoc: UiLoc = untrack(() => loc);
  const rng = $derived(checkRange(fromText, toText, loc));
  const addN = $derived(diffSelection(attachedIds, sel).add.length);
  const changed = $derived(addN > 0 || diffSelection(attachedIds, sel).remove.length > 0);
  const full = $derived(sel.length >= api.SES_MAX);
  const canAll = $derived(rows.some(r => rowState(r, currentId) === "ok" && !sel.includes(r.session_id)) && !full);
  const nf = (n: number) => formatNumber(n, loc);
  const tz = Intl.DateTimeFormat().resolvedOptions().timeZone;
  const when = (iso: string) => { const t = Date.parse(iso); return Number.isNaN(t) ? iso : formatDate(t, loc, { dateStyle: "medium", timeStyle: "short", timeZone: tz }); };
  const example = $derived(formatUiDate("2026-12-31", loc));

  async function load() {
    const my = ++seq;
    const r = rng;
    // Ngay khong hop le / sai thu tu: giu nguyen danh sach (AC-68.30), loi hien tai o.
    if (!r.ok) return;
    try {
      const list = await api.sesList(r.from, r.to, name.trim() || null, null);
      if (my !== seq) return;
      for (const b of list) known[b.session_id] = { title: b.title, started_at: b.started_at, live: b.live };
      rows = list; errCode = null;
    } catch (e) { if (my === seq) errCode = String(e); } finally { if (my === seq) loaded = true; }
  }
  function later() { clearTimeout(timer); timer = setTimeout(() => void load(), 120); }
  function applyQuick(q: Exclude<Quick, "custom">) {
    quick = q;
    const r = quickRange(q, new Date());
    fromText = r.from ? formatUiDate(r.from, loc) : "";
    toText = r.to ? formatUiDate(r.to, loc) : "";
    later();
  }
  function editDates() { quick = "custom"; later(); }
  function clearDates() { applyQuick("all"); }
  // Doi ngon ngu giao dien khi bo chon dang mo: giu gia tri ngay, chi doi cach hien (AC-68.36).
  $effect(() => {
    const now = loc;
    if (now === prevLoc) return;
    const was = prevLoc; prevLoc = now;
    const re = (t: string) => { const p = parseUiDate(t, was); return typeof p === "object" ? formatUiDate(p.iso, now) : t; };
    fromText = re(fromText); toText = re(toText);
  });

  function toggle(r: api.SessionBrief) {
    cap = null;
    sel = sel.includes(r.session_id) ? sel.filter(s => s !== r.session_id) : [...sel, r.session_id];
  }
  function selectAll() {
    const r = selectAllInResults(rows, sel, currentId);
    sel = r.sel;
    cap = r.skipped > 0 ? { n: r.sel.length, m: r.skipped } : null;
  }
  function clearSel() { sel = []; cap = null; }

  onMount(() => { void load(); return pushLayer("ses-picker", onBack); });
  onDestroy(() => clearTimeout(timer));
</script>

<div class="sp" role="dialog" aria-modal="true" aria-label={$_("ask.ses.picker.title")} data-testid="ses-picker">
  <div class="lh">
    <button type="button" class="btn icon sm ghost" aria-label={$_("ask.doc.lib.back")} title={$_("ask.doc.lib.back")} onclick={onBack}><Icon name="arrow" /></button>
    <b>{$_("ask.ses.picker.title")}</b>
  </div>
  <input class="srch" type="search" placeholder={$_("ask.ses.search")} aria-label={$_("ask.ses.search")} bind:value={name} oninput={later} data-testid="ses-search" />
  <div class="quick" role="group" aria-label={$_("ask.ses.date.custom")}>
    {#each QUICKS as q (q)}
      <button type="button" class="btn sm pill" class:on={quick === q} aria-pressed={quick === q} data-testid={"ses-q-" + q} onclick={() => applyQuick(q)}>{$_("ask.ses.range." + q)}</button>
    {/each}
  </div>
  <div class="dates">
    <label class="df"><span>{$_("ask.ses.date.from")}</span>
      <input type="text" inputmode="numeric" placeholder={example} aria-label={$_("ask.ses.date.pick_from")} aria-invalid={rng.errFrom || rng.errOrder ? "true" : undefined} aria-describedby={rng.errFrom ? "ses-e-from" : rng.errOrder ? "ses-e-ord" : undefined} bind:value={fromText} oninput={editDates} data-testid="ses-from" /></label>
    <label class="df"><span>{$_("ask.ses.date.to")}</span>
      <input type="text" inputmode="numeric" placeholder={example} aria-label={$_("ask.ses.date.pick_to")} aria-invalid={rng.errTo || rng.errOrder ? "true" : undefined} aria-describedby={rng.errTo ? "ses-e-to" : rng.errOrder ? "ses-e-ord" : undefined} bind:value={toText} oninput={editDates} data-testid="ses-to" /></label>
    <button type="button" class="btn sm ghost" disabled={!fromText && !toText} onclick={clearDates} data-testid="ses-clear-dates">{$_("ask.ses.date.clear")}</button>
  </div>
  {#if rng.errFrom}<p class="e" id="ses-e-from" role="alert">{$_("ask.ses.date.err_invalid")}</p>{/if}
  {#if rng.errTo}<p class="e" id="ses-e-to" role="alert">{$_("ask.ses.date.err_invalid")}</p>{/if}
  {#if rng.errOrder}<p class="e" id="ses-e-ord" role="alert">{$_("ask.ses.date.err_order")}</p>{/if}
  {#if errCode}<p class="e" role="alert">{$_(api.errKey(errCode, null))}</p>{/if}

  <div class="bar">
    <span class="hint" data-testid="ses-found">{$_("ask.ses.found", { values: { n: nf(rows.length) } })}</span>
    <span class="hint cnt" aria-live="polite" data-testid="ses-count">{$_("ask.ses.sel.count", { values: { n: sel.length, max: api.SES_MAX } })}</span>
  </div>
  <div class="bar">
    <button type="button" class="btn sm" disabled={!canAll} onclick={selectAll} data-testid="ses-all">{$_("ask.ses.sel.all")}</button>
    <button type="button" class="btn sm ghost" disabled={sel.length === 0} onclick={clearSel} data-testid="ses-clear">{$_("ask.ses.sel.clear")}</button>
  </div>
  {#if cap}<p class="hint w" role="status" data-testid="ses-capped">{$_("ask.ses.sel.capped", { values: { n: cap.n, max: api.SES_MAX, m: cap.m } })}</p>{/if}
  {#if full}<p class="hint">{$_("ask.ses.max", { values: { n: api.SES_MAX } })}</p>{/if}

  <div class="list" role="list">
    {#if loaded && rows.length === 0}<p class="empty" data-testid="ses-none">{$_("ask.ses.none")}</p>{/if}
    {#each rows as r (r.session_id)}
      {@const st = rowState(r, currentId)}
      {@const on = sel.includes(r.session_id)}
      <label class="row" class:dim={st !== "ok"} role="listitem" data-testid="ses-row" data-session={r.session_id}>
        <input type="checkbox" checked={on} disabled={st !== "ok" || (!on && full)} onchange={() => toggle(r)} aria-label={r.title} />
        <span class="rm">
          <span class="nm" title={r.title}>{r.title}</span>
          <span class="mt">{when(r.started_at)}{#if r.duration_ms != null} · {shortDuration(r.duration_ms)}{/if} · {langPair(r)}
            {#if st === "current"} · <i>{$_("ask.ses.current")}</i>{:else if st === "empty"} · <i>{$_("ask.ses.empty")}</i>{:else if r.live} · <i class="rec">{$_("ask.ses.live")}</i>{/if}</span>
        </span>
      </label>
    {/each}
  </div>
  <div class="foot">
    <button type="button" class="btn sm ghost" onclick={onBack}>{$_("common.cancel")}</button>
    <button type="button" class="btn sm primary" disabled={!changed || !rng.ok} onclick={() => onConfirm(sel, known)} data-testid="ses-confirm">{addN > 0 ? $_("ask.ses.confirm", { values: { n: addN } }) : $_("ask.ses.update")}</button>
  </div>
</div>

<style>
  .sp{position:absolute;inset:0;background:var(--rlt-card);z-index:11;display:flex;flex-direction:column;padding:10px 12px;gap:6px;overflow:hidden}
  .lh{display:flex;align-items:center;gap:8px}.lh b{margin-right:auto;font-size:var(--rlt-fh,14px)}
  .srch{width:100%;box-sizing:border-box}
  .quick{display:flex;gap:4px;flex-wrap:wrap}
  .quick .pill{height:24px;padding:0 10px;border-radius:99px;background:transparent;border:1px solid var(--rlt-line);color:var(--rlt-text)}
  .quick .pill.on{background:var(--rlt-sel,var(--rlt-ctl));font-weight:600}
  .dates{display:flex;gap:6px;align-items:flex-end;flex-wrap:wrap}
  .df{display:flex;flex-direction:column;gap:2px;font-size:11px;color:var(--rlt-text2);flex:1;min-width:96px}
  .df input{width:100%;box-sizing:border-box}
  .df input[aria-invalid="true"]{border-color:var(--rlt-rec)}
  .e{margin:0;font-size:11px;color:var(--rlt-rec)}
  .bar{display:flex;gap:6px;align-items:center;flex-wrap:wrap}
  .bar .cnt{margin-left:auto}
  .hint{font-size:11px;color:var(--rlt-text2);margin:0}.hint.w{color:var(--rlt-warn)}
  .list{flex:1;min-height:0;overflow:auto;display:flex;flex-direction:column}
  .empty{margin:auto;padding:20px;text-align:center;color:var(--rlt-text2)}
  .row{display:flex;gap:8px;align-items:center;padding:7px 4px;border-bottom:1px solid var(--rlt-line);cursor:pointer}
  .row.dim{opacity:.55;cursor:default}
  .rm{flex:1;min-width:0;display:flex;flex-direction:column}
  .nm{font-weight:600;font-size:12px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  .mt{font-size:11px;color:var(--rlt-text2);overflow-wrap:anywhere}
  .mt i{font-style:normal;font-weight:600}.mt .rec{color:var(--rlt-rec)}
  .foot{display:flex;gap:8px;justify-content:flex-end}
</style>
