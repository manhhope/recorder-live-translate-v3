<script lang="ts">
  // Nut tron Hoi AI noi o goc cua so chinh (ADR-22): chi BAT/TAT cua so Hoi AI noi (cua so rieng, o Rust). Khong con popup
  // trong cua so chinh. Cua so noi nho noi dung cuoc tro chuyen, nen nut khong can giu trang thai.
  import { _ } from "../i18n/index.ts";
  import Icon from "./Icon.svelte";
  import { app } from "./app.svelte.ts";
  import * as api from "./api.ts";

  let strip = $state(0);
  // Khoang trong duoi cung: thanh trang thai (.foot) cua man Ghi, de nut khong de len no.
  $effect(() => {
    void app.screen;
    let ro: ResizeObserver | undefined;
    let dead = false;
    queueMicrotask(() => {
      if (dead) return;
      const foot = document.querySelector<HTMLElement>(".main .foot");
      if (!foot) { strip = 0; return; }
      strip = foot.offsetHeight;
      ro = new ResizeObserver(() => { strip = foot.offsetHeight; });
      ro.observe(foot);
    });
    return () => { dead = true; ro?.disconnect(); };
  });
</script>

{#if !app.askFabHidden}
  <div class="ask-layer" style="--strip:{strip}px">
    <button type="button" class="fab" aria-label={$_("ask.fab.open")} title={$_("ask.fab.open")} data-testid="ask-fab"
      onclick={() => void api.askAiToggle().catch(() => {})}>
      <Icon name="sparkle" />
    </button>
  </div>
{/if}

<style>
  .ask-layer{position:fixed;right:16px;bottom:calc(var(--strip,0px) + 14px);z-index:38}
  .fab{position:relative;width:44px;height:44px;border-radius:50%;border:0;background:var(--rlt-fill);color:var(--rlt-onfill);display:grid;place-items:center;box-shadow:var(--rlt-sh2);cursor:pointer}
  .fab :global(.i){width:20px;height:20px}
</style>
