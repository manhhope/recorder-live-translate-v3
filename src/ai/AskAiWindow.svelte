<script lang="ts">
  // Noi dung cua cua so Tauri "ask-ai" (ADR-22): cua so noi rieng, KHONG phai popup trong cua so chinh.
  // Phien dang hoi den tu Rust (`ask_target` + su kien `ask-ai://target`), khong con `?session=`. `seq` chong xu ly hai lan
  // cung mot yeu cau (su kien den truoc lan doc lai hoac nguoc lai).
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { _ } from "../i18n/index.ts";
  import Icon from "../lib/Icon.svelte";
  import { pushLayer } from "../lib/layers.svelte.ts";
  import AskAiPopup from "./AskAiPopup.svelte";
  import { EV_ASK_FOCUS, EV_ASK_TARGET, askAiHide, askAiOpenSettings, askTarget, type AskTarget } from "./api.ts";

  let sessionId = $state<string | null>(null);
  let summary = $state(false);
  let focusSeq = $state(0);
  let busy = $state(false);
  let loaded = $state(false);
  let lastSeq = -1;

  function apply(t: AskTarget) {
    if (t.seq === lastSeq) return;
    lastSeq = t.seq;
    sessionId = t.sessionId;
    summary = t.summary;
    focusSeq++;
  }
  const hide = () => { void askAiHide().catch(() => {}); };

  // Lop Esc nen: Esc cuoi cung an cua so (ADR-22). Cac lop trong popup (popover, xac nhan xoa...) dong truoc.
  $effect(() => pushLayer("ask-window", hide));

  onMount(() => {
    const subs = [
      listen<AskTarget>(EV_ASK_TARGET, e => apply(e.payload)),
      listen(EV_ASK_FOCUS, () => { focusSeq++; }),
    ];
    // Nghe truoc roi moi doc, de khong bo lo yeu cau den giua hai buoc.
    void askTarget().then(apply).catch(() => {}).finally(() => { loaded = true; });
    return () => { for (const s of subs) void s.then(f => f()).catch(() => {}); };
  });
</script>

<div class="win" data-testid="ask-window">
  {#if sessionId}
    <!-- Khong dung {#key}: doi phien do chinh popup lo (giu ban nhap, cho cau tra loi dang chay xong roi moi doi). -->
    <AskAiPopup floating {sessionId} bind:summary bind:busy {focusSeq} onOpenSettings={() => void askAiOpenSettings().catch(() => {})} onClose={hide} />
  {:else if loaded}
    <div class="empty">
      <div class="ttl" data-tauri-drag-region>
        <b data-tauri-drag-region><Icon name="sparkle" />{$_("ask.pop.title")}</b>
        <button type="button" class="btn icon sm ghost" aria-label={$_("ask.pop.close")} title={$_("ask.pop.close")} data-testid="ask-close" onclick={hide}><Icon name="close" /></button>
      </div>
      <p class="hint" role="status">{$_("ai.no.session")}</p>
    </div>
  {/if}
</div>

<style>
  .win{height:100vh;display:flex;flex-direction:column;background:var(--rlt-card);border:1px solid var(--rlt-line);border-radius:var(--rlt-rw,12px);overflow:hidden}
  .win :global(.ask){flex:1;min-height:0}
  .empty{display:flex;flex-direction:column;gap:10px;padding:12px}
  .ttl{display:flex;justify-content:space-between;align-items:center}
  .ttl b{display:flex;align-items:center;gap:6px}
</style>
