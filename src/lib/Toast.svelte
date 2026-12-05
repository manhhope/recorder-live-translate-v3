<script lang="ts">
  import { _ } from "../i18n/index.ts";
  import Icon from "./Icon.svelte";
  import { toast, hideToast } from "./toast.svelte.ts";
</script>

{#if toast.text}
  <div class="toast" role="status" aria-live="polite" data-testid="toast">
    <span class="tx">{toast.text}</span>
    {#if toast.detail}<span class="dt">{toast.detail}</span>{/if}
    <button type="button" class="btn icon sm ghost" aria-label={$_("notice.close")} title={$_("notice.close")} data-testid="toast-close" onclick={hideToast}><Icon name="close" /></button>
  </div>
{/if}

<style>
  .toast{position:fixed;left:50%;transform:translateX(-50%);bottom:18px;z-index:60;max-width:min(560px,calc(100vw - 32px));display:flex;align-items:center;gap:10px;padding:10px 12px;border-radius:var(--rlt-rw,12px);background:var(--rlt-card);color:var(--rlt-text);border:1px solid var(--rlt-line);box-shadow:var(--rlt-sh2)}
  .tx{flex:1;min-width:0}
  .dt{font-size:11px;color:var(--rlt-text2);white-space:nowrap;overflow:hidden;text-overflow:ellipsis;max-width:160px}
</style>
