<script lang="ts">
  // Thanh "Dong da chuyen sang {name}. [Hoan tac]" sau khi sua nhan (AC-N3-04.3). Dung chung cho man Ghi va man Phien.
  import { _ } from "../i18n/index.ts";
  import Icon from "./Icon.svelte";
  import { spkUndo, closeUndo, undoLast } from "./speaker-actions.svelte.ts";

  let { refresh, onError }: { refresh: () => Promise<void>; onError?: (code: string) => void } = $props();
</script>

{#if spkUndo.open}
  <div class="spkundo" role="status" data-testid="spk-undo-bar">
    <span>{$_("spk.fix.done", { values: { name: spkUndo.name } })}</span>
    <button type="button" class="btn sm" data-testid="spk-undo" onclick={() => undoLast(refresh).catch(() => onError?.("err.generic"))}>{$_("spk.fix.undo")}</button>
    <button type="button" class="btn sm icon" aria-label={$_("common.close")} onclick={closeUndo}><Icon name="close" /></button>
  </div>
{/if}

<style>
  .spkundo { display: flex; align-items: center; gap: 8px; margin: 6px 12px; padding: 6px 10px; border-radius: 8px; background: var(--rlt-card); border: 1px solid var(--rlt-line); color: var(--rlt-text); font-size: 12px; }
  .spkundo span { flex: 1; }
</style>
