<script lang="ts">
  // The han muc Soniox o tab "Soniox va muc dung": trang thai (ok/low/crit/out/err/nodata/load), thanh, ngan sach thang.
  import { onMount } from "svelte";
  import { _, formatCurrency, formatTime, locale, currentLocale } from "../i18n/index.ts";
  import type { Locale } from "../i18n/format.ts";
  import Icon from "./Icon.svelte";
  import * as api from "./api.ts";
  import { quota, loadQuota } from "./quota.svelte.ts";
  import { leftPct, microsToUsd, parseBudgetUsd, quotaState } from "./quota.ts";
  import { openExternal } from "./api.ts";
  import { SONIOX_CONSOLE_URL } from "./first-run.ts";
  import { PLAN_SLOT_VISIBLE } from "./support.ts";

  const loc = $derived(($locale as Locale) ?? currentLocale());
  const st = $derived(quotaState(quota.q, quota.loading, quota.failed));
  const pct = $derived(leftPct(quota.q));
  const money = (m: number) => formatCurrency(microsToUsd(m), loc);
  const left = $derived(quota.q?.leftMicros != null ? money(Math.max(0, quota.q.leftMicros)) : "");
  const total = $derived(quota.q?.budgetMicros != null ? money(quota.q.budgetMicros) : "");
  const tz = Intl.DateTimeFormat().resolvedOptions().timeZone;
  const time = $derived(quota.q ? formatTime(new Date(quota.q.readAt), loc, tz) : "");
  const tone = $derived(st === "low" ? "warn" : st === "crit" || st === "out" ? "crit" : st === "ok" ? "ok" : st === "err" ? "warn" : "");
  const icon = $derived(st === "ok" ? "check" : st === "load" ? "spinner" : st === "out" ? "stop" : st === "nodata" ? "info" : "warn");
  let budgetText = $state("");
  let budgetErr = $state(false);
  let saving = $state(false);
  let linkErr = $state(false);

  onMount(() => { void loadQuota(true).then(() => { if (quota.q?.budgetMicros != null && !budgetText) budgetText = String(microsToUsd(quota.q.budgetMicros)); }); });

  async function saveBudget() {
    const m = parseBudgetUsd(budgetText);
    if (m === null) { budgetErr = true; return; }
    budgetErr = false; saving = true;
    try { await api.quotaBudgetSet(m); } catch { budgetErr = true; }
    saving = false;
    if (!budgetErr) await loadQuota(false);
  }
  async function clearBudget() {
    saving = true;
    try { await api.quotaBudgetSet(null); budgetText = ""; budgetErr = false; } catch { budgetErr = true; }
    saving = false;
    await loadQuota(false);
  }
  async function add() { linkErr = false; try { await openExternal(SONIOX_CONSOLE_URL); } catch { linkErr = true; } }
</script>

<div class="card qcard" data-testid="quota-card" data-state={st}>
  <h4>{$_("h1.q.label")} <span class="bd">{$_("h1.q.est")}</span></h4>
  <div class="qhead {tone}" role="status" aria-live="polite">
    <Icon name={icon} />
    <span class="qt">
      {#if st === "load"}<b>{$_("h1.q.load.t")}</b>
      {:else if st === "nodata"}<b>{$_("h1.q.nodata.t")}</b><span class="hint">{$_("h1.q.nodata.b")}</span>
      {:else if st === "ok"}<b>{$_("h1.q.val", { values: { left, total } })}</b>
      {:else if st === "low"}<b>{$_("h1.q.low.t", { values: { left } })}</b><span class="hint">{$_("h1.q.low.b")}</span>
      {:else if st === "crit"}<b>{$_("h1.q.crit.t", { values: { left } })}</b><span class="hint">{$_("h1.q.crit.b")}</span>
      {:else if st === "out"}<b>{$_("h1.q.out.t")}</b><span class="hint">{$_("h1.q.out.b")}</span>
      {:else}<b>{$_("h1.q.err.t")}</b><span class="hint">{$_("h1.q.err.b", { values: { time } })}</span>{/if}
    </span>
  </div>
  {#if pct !== null && st !== "nodata" && st !== "load"}
    <div class="qbar big {tone === 'ok' ? '' : tone} {st === 'err' ? 'stale' : ''}" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow={pct} aria-label={$_("h1.q.label")}><i style="width:{pct}%"></i></div>
  {/if}
  {#if quota.q}<p class="hint" data-testid="quota-src">{$_("h1.q.src", { values: { time } })} {$_("h1.q.month", { values: { used: money(quota.q.usedMicros) } })}</p>{/if}
  <div class="rw">
    <div><b>{$_("h1.q.budget.label")}</b><small>{$_("h1.q.budget.hint")}</small></div>
    <div class="rr">
      <label class="fld"><input type="text" inputmode="decimal" autocomplete="off" aria-label={$_("h1.q.budget.label")} data-testid="quota-budget" bind:value={budgetText} /></label>
      <button type="button" class="btn sm primary" disabled={saving} data-testid="quota-budget-save" onclick={saveBudget}>{$_("h1.q.budget.save")}</button>
      {#if quota.q?.budgetMicros != null}<button type="button" class="btn sm ghost" disabled={saving} onclick={clearBudget}>{$_("h1.q.budget.clear")}</button>{/if}
      {#if budgetErr}<span class="bd rec" role="alert" data-testid="quota-budget-err"><Icon name="warn" />{$_("h1.q.budget.bad")}</span>{/if}
    </div>
  </div>
  <div class="tl2">
    <button type="button" class="btn sm" disabled={quota.loading} data-testid="quota-refresh" onclick={() => loadQuota(true)}><Icon name="refresh" />{$_("h1.q.refresh")}</button>
    <button type="button" class="btn sm" data-testid="quota-add" onclick={add}><Icon name="link" />{$_("h1.q.add")}</button>
    {#if linkErr}<span class="bd rec" role="alert"><Icon name="warn" />{$_("notice.generic")}</span>{/if}
  </div>
  {#if PLAN_SLOT_VISIBLE}<div class="ab-ph" data-testid="quota-plan-slot">{$_("h1.q.plan")}</div>{/if}
</div>
