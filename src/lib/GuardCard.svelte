<script lang="ts">
  // Chong quen tat phien (spec qt-v1): muc "Tu dung khi im lang" trong tab Chung. Tai khoan: 5 den 30 phut, khong tat duoc.
  // BYOK: co "Tat", nhung phai qua hop xac nhan neu chon (AC-QT04.3). Chon Huy giu nguyen gia tri cu.
  import { onMount } from "svelte";
  import { _ } from "../i18n/index.ts";
  import Icon from "./Icon.svelte";
  import { modal } from "./modal.ts";
  import { guard, refreshGuard, setAfter } from "./guard.svelte.ts";
  import { afterOptions, channelKey, fromSelectValue, needsOffConfirm, toSelectValue } from "./guard.ts";

  onMount(() => { void refreshGuard(); });
  const v = $derived(guard.view);
  const opts = $derived(afterOptions(v));
  let confirmOpen = $state(false);
  let okBtn = $state<HTMLButtonElement>();

  async function pick(e: Event & { currentTarget: HTMLSelectElement }) {
    const el = e.currentTarget;
    const minutes = fromSelectValue(el.value);
    if (needsOffConfirm(minutes)) { el.value = toSelectValue(v.afterMin); confirmOpen = true; return; }
    if (!(await setAfter(minutes))) el.value = toSelectValue(guard.view.afterMin);
  }
  async function confirmOff() { confirmOpen = false; await setAfter(null, true); }
  $effect(() => { if (confirmOpen) okBtn?.focus(); });
</script>

<div class="card" data-testid="guard-settings">
  <h3 style="margin:0 0 6px">{$_("guard.settings.title")}</h3>
  <div class="rw">
    <div><b>{$_("guard.settings.after")}</b><small>{$_("guard.settings.desc")}</small></div>
    <div class="rr">
      <select class="n7sel" aria-label={$_("guard.settings.after")} data-testid="guard-after" value={toSelectValue(v.afterMin)} disabled={guard.busy} onchange={pick}>
        {#each opts as o (o.value ?? "off")}
          <option value={toSelectValue(o.value)}>{$_(o.key, { values: o.values ?? {} })}</option>
        {/each}
      </select>
    </div>
  </div>
  <div class="hint" data-testid="guard-channel" data-on={v.channelOn}>{$_(channelKey(v))}</div>
  {#if v.clamped}<div class="hint" role="status" data-testid="guard-clamped"><span class="bd warn"><Icon name="warn" />{$_("guard.settings.clamped")}</span></div>{/if}
  {#if guard.err}<div class="hint" role="alert"><span class="bd rec"><Icon name="warn" />{$_("set.gen.err")}</span></div>{/if}
</div>

{#if confirmOpen}
  <div class="tdlg wn-scrim">
    <div class="card wn" role="dialog" aria-modal="true" aria-labelledby="guard-off-t" data-testid="guard-off-confirm"
      use:modal={{ id: "guard-off-confirm", onClose: () => { confirmOpen = false; } }}>
      <header class="wn-h"><h3 id="guard-off-t"><Icon name="warn" />{$_("guard.off.confirm.title")}</h3></header>
      <div class="wn-b"><p>{$_("guard.off.confirm.body")}</p></div>
      <footer class="wn-f" style="gap:8px">
        <button type="button" class="btn" data-testid="guard-off-cancel" onclick={() => { confirmOpen = false; }}>{$_("guard.off.confirm.cancel")}</button>
        <button type="button" class="btn primary" data-testid="guard-off-ok" bind:this={okBtn} onclick={() => void confirmOff()}>{$_("guard.off.confirm.ok")}</button>
      </footer>
    </div>
  </div>
{/if}
