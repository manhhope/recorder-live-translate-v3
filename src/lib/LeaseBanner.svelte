<script lang="ts">
  // Lease dich vu (ADR-26 muc 19): mot dong thong bao ve ket noi / han muc khi dang ghi o che do tai khoan.
  // Ban ghi luon tiep tuc o may nay; day chi noi cho nguoi dung biet dich vu dang the nao.
  import { _, locale, isLocale } from "../i18n/index.ts";
  import Icon from "./Icon.svelte";
  import { lease } from "./lease.svelte.ts";
  import { leaseBanner, remainingParts, resetDate } from "./lease.ts";
  import { formatDate } from "../i18n/format.ts";

  const v = $derived(lease.view);
  const b = $derived(leaseBanner(v));
  const rem = $derived(remainingParts(v.remainingSeconds));
  const reset = $derived(resetDate(v.resetsAt));
  const resetText = $derived(reset
    ? formatDate(reset, isLocale($locale) ? $locale : "en", { day: "2-digit", month: "2-digit", hour: "2-digit", minute: "2-digit", timeZone: undefined })
    : "");
</script>

{#if b}
  <div class="banner {b.level === 'crit' ? 'crit' : ''}" role={b.level === "crit" ? "alert" : "status"} data-testid="lease-banner" data-kind={b.kind} data-level={b.level} style="margin:8px 18px">
    <Icon name={b.kind === "fatal" ? "stop" : "warn"} />
    <span class="grow">{$_(b.key)}
      {#if reset && (v.fatal || v.capReached)}<span class="hint" data-testid="lease-resets">{$_("lease.resets", { values: { time: resetText } })}</span>{/if}
      {#if rem && (v.capWarn || v.capWarn5)}<span class="hint" data-testid="lease-remaining">{$_("lease.remaining", { values: { h: rem.h, m: rem.m } })}</span>{/if}
    </span>
  </div>
{/if}
