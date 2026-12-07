<script lang="ts">
  // N-5 G1: hop thoai chan (phap ly), loi moi mot lan, the "Ghi cuoc hop nay?". Mot cai hien tai mot thoi diem.
  // Esc: phap ly = Huy; moi = De sau; the = tam bo qua 5 phut (khong tinh vao 3 lan bo qua).
  import { _ } from "../i18n/index.ts";
  import Icon from "./Icon.svelte";
  import { app } from "./app.svelte.ts";
  import { pushLayer } from "./layers.svelte.ts";
  import { meeting, enableMeeting, confirmLegal, cancelLegal, dismissInvite, cardStart, cardSnooze, cardDismiss, cardMute } from "./meeting.svelte.ts";
  import { shouldShowInvite, shouldShowCard, needsSourceHint, appName } from "./meeting.ts";

  const showLegal = $derived(meeting.legalOpen);
  const showCard = $derived(!showLegal && shouldShowCard(meeting.view));
  const showInvite = $derived(!showLegal && !showCard && !app.recording && shouldShowInvite(meeting.view));
  const name = $derived(appName(meeting.view, meeting.view.pendingApp));

  let okBtn = $state<HTMLButtonElement>();
  let startBtn = $state<HTMLButtonElement>();
  let inviteBtn = $state<HTMLButtonElement>();
  $effect(() => { if (!showLegal) return; okBtn?.focus(); return pushLayer("meeting-legal", cancelLegal); });
  $effect(() => { if (!showCard) return; startBtn?.focus(); return pushLayer("meeting-card", () => { void cardDismiss(); }); });
  $effect(() => { if (!showInvite) return; inviteBtn?.focus(); return pushLayer("meeting-invite", () => { void dismissInvite(); }); });
</script>

{#if showLegal}
  <div class="tdlg wn-scrim">
    <div class="card wn" role="dialog" aria-modal="true" aria-labelledby="mt-legal-t" data-testid="meeting-legal">
      <header class="wn-h"><h3 id="mt-legal-t"><Icon name="shield" />{$_("meet.legal.title")}</h3></header>
      <div class="wn-b"><p>{$_("meet.legal.body")}</p></div>
      <footer class="wn-f" style="gap:8px">
        <button type="button" class="btn" onclick={cancelLegal}>{$_("meet.legal.cancel")}</button>
        <button type="button" class="btn primary" bind:this={okBtn} disabled={meeting.busy} onclick={() => void confirmLegal()}>{$_("meet.legal.ok")}</button>
      </footer>
    </div>
  </div>
{:else if showCard}
  <div class="tdlg wn-scrim">
    <div class="card wn" role="dialog" aria-modal="true" aria-labelledby="mt-card-t" data-testid="meeting-card">
      <header class="wn-h"><h3 id="mt-card-t"><Icon name="mic" />{$_("meet.card.title", { values: { app: name } })}</h3>
        <button type="button" class="btn icon ghost" aria-label={$_("meet.card.snooze")} onclick={() => void cardDismiss()}><Icon name="close" /></button></header>
      <div class="wn-b">
        <p class="hint">{$_("meet.card.late")}</p>
        {#if needsSourceHint(app.sysOn, app.micOn)}<p class="hint" data-testid="meeting-srchint">{$_("meet.card.srchint")}</p>{/if}
        <p class="hint"><Icon name="info" /> {$_("meet.card.legal")}</p>
      </div>
      <footer class="wn-f" style="gap:8px;flex-wrap:wrap">
        <button type="button" class="btn sm" onclick={() => void cardMute()}>{$_("meet.card.mute", { values: { app: name } })}</button>
        <button type="button" class="btn" onclick={() => void cardSnooze()}>{$_("meet.card.snooze")}</button>
        <button type="button" class="btn primary" bind:this={startBtn} onclick={() => void cardStart()}><Icon name="mic" />{$_("meet.card.start")}</button>
      </footer>
    </div>
  </div>
{:else if showInvite}
  <div class="tdlg wn-scrim">
    <div class="card wn" role="dialog" aria-modal="true" aria-labelledby="mt-inv-t" data-testid="meeting-invite">
      <header class="wn-h"><h3 id="mt-inv-t"><Icon name="info" />{$_("meet.invite.title")}</h3></header>
      <div class="wn-b"><p>{$_("meet.invite.body")}</p></div>
      <footer class="wn-f" style="gap:8px">
        <button type="button" class="btn" onclick={() => void dismissInvite()}>{$_("meet.invite.later")}</button>
        <button type="button" class="btn primary" bind:this={inviteBtn} onclick={() => void enableMeeting(false)}>{$_("meet.invite.on")}</button>
      </footer>
    </div>
  </div>
{/if}
