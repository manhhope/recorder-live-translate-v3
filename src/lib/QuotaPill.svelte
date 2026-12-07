<script lang="ts">
  // Vien thuoc han muc Soniox o thanh cong cu tren man Ghi (hoan-thien-1 muc 2). Bam vao mo tab Soniox.
  import { _, formatCurrency, locale, currentLocale } from "../i18n/index.ts";
  import type { Locale } from "../i18n/format.ts";
  import Icon from "./Icon.svelte";
  import { app } from "./app.svelte.ts";
  import { quota } from "./quota.svelte.ts";
  import { leftPct, quotaState, microsToUsd } from "./quota.ts";

  const loc = $derived(($locale as Locale) ?? currentLocale());
  const st = $derived(quotaState(quota.q, quota.loading, quota.failed));
  const pct = $derived(leftPct(quota.q));
  const left = $derived(quota.q?.leftMicros != null ? formatCurrency(microsToUsd(Math.max(0, quota.q.leftMicros)), loc) : "");
  const cls = $derived(st === "low" ? "warn" : st === "crit" || st === "out" ? "crit" : "");
  const text = $derived(
    st === "nodata" ? $_("h1.q.pill.nodata") : st === "load" ? $_("h1.q.pill.load") : st === "out" ? $_("h1.q.pill.out")
      : st === "err" ? $_("h1.q.pill.err", { values: { left } }) : $_("h1.q.pill.ok", { values: { left } }),
  );
  // `nodata` (chua dat ngan sach) khong phai "on": dung bieu tuong trung tinh `info`, khong dung dau tick.
  const icon = $derived(st === "low" || st === "crit" || st === "out" || st === "err" ? "warn" : st === "load" ? "spinner" : st === "nodata" ? "info" : "check");
  function go() { app.settingsTab = "usage"; app.screen = "set"; }
</script>

<button type="button" class="qpill {cls}" data-testid="quota-pill" data-state={st} data-icon={icon} title={$_("h1.q.pill.title")} aria-label={$_("h1.q.label") + ": " + text} onclick={go}>
  <Icon name={icon} />
  <span>{text}</span>
  {#if pct !== null && st !== "nodata"}<span class="qbar {cls}" aria-hidden="true"><i style="width:{pct}%"></i></span>{/if}
</button>
