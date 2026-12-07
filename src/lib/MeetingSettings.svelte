<script lang="ts">
  // N-5 G1: muc "Nhac cuoc hop" trong tab Chung. Mac dinh TAT. Chi nhac, khong tu ghi.
  import { onMount } from "svelte";
  import { _, currentLocale } from "../i18n/index.ts";
  import Icon from "./Icon.svelte";
  import * as api from "./api.ts";
  import { meeting, refreshMeeting, enableMeeting, disableMeeting, setAppMuted, clearMeetingData, resetSilent, requestNotifyPermission } from "./meeting.svelte.ts";
  import { permActions, snoozeLabel } from "./meeting.ts";

  onMount(() => { void refreshMeeting(); });
  const v = $derived(meeting.view);
  const pa = $derived(permActions(v.permission));
  const snooze = $derived(snoozeLabel(v.snoozedUntilMs, Date.now(), d => d.toLocaleTimeString(currentLocale(), { hour: "2-digit", minute: "2-digit" })));
  const openNotif = () => { void api.openSystemSettings("notifications").catch(() => {}); };
</script>

<div class="card" data-testid="meeting-settings">
  <h3 style="margin:0 0 6px">{$_("meet.set.title")}</h3>
  <div class="rw">
    <div><b>{$_("meet.set.toggle")}</b>
      <small>{$_("meet.set.hint1")}</small><small>{$_("meet.set.hint2")}</small><small>{$_("meet.set.hint3")}</small>
      <small>{$_("meet.set.limit")}</small></div>
    <div class="rr">
      <span class="bd {v.enabled ? 'ok' : ''}" data-testid="meeting-status">{$_(v.enabled ? "meet.set.watching" : "meet.set.off")}</span>
      <input type="checkbox" class="chk" role="switch" aria-label={$_("meet.set.toggle")} checked={v.enabled} disabled={meeting.busy}
        onchange={e => { if (e.currentTarget.checked) void enableMeeting(false); else void disableMeeting(); if (!v.enabled) e.currentTarget.checked = false; }} />
    </div>
  </div>
  {#if v.enabled}
    <div class="rw"><div><b>{$_("meet.set.apps")}</b></div>
      <div class="rr">
        {#each v.apps as a (a.id)}
          <label class="hint" style="margin:0"><input type="checkbox" class="chk" checked={!a.muted} aria-label={a.name} onchange={e => void setAppMuted(a.id, !e.currentTarget.checked)} /> {a.name}</label>
        {/each}
      </div></div>
    {#if snooze}<div class="hint" role="status">{$_("meet.set.snoozed", { values: { time: snooze } })}</div>{/if}
    {#if v.silent}
      <div class="hint" role="status" data-testid="meeting-silent">{$_("meet.set.silent")}
        <button type="button" class="btn sm" onclick={() => void resetSilent()}>{$_("meet.set.silent.reset")}</button></div>
    {/if}
  {/if}
  <div class="rw" data-testid="meeting-perm" data-state={v.permission}>
    <div><b>{$_("meet.perm.title")}</b>
      {#if pa.denied}<small>{$_("meet.perm.denied.hint")}</small>{/if}
      {#if pa.adminNote}<small><Icon name="warn" /> {$_("meet.perm.admin")}</small>{/if}</div>
    <div class="rr">
      {#if v.permission !== "elevated"}<span class="bd {v.permission === 'granted' ? 'ok' : pa.denied ? 'warn' : ''}">{$_("meet.perm." + v.permission)}</span>{/if}
      {#if pa.ask}<button type="button" class="btn sm" disabled={meeting.busy} onclick={() => void requestNotifyPermission()}>{$_("meet.perm.ask")}</button>{/if}
      {#if pa.openSettings}<button type="button" class="btn sm" onclick={openNotif}><Icon name="link" />{$_("meet.perm.open")}</button>{/if}
    </div>
  </div>
  <div class="rw"><div></div>
    <div class="rr"><button type="button" class="btn sm" data-testid="meeting-clear" onclick={() => void clearMeetingData()}><Icon name="trash" />{$_("meet.set.clear")}</button></div></div>
  {#if meeting.err}<div class="hint" role="alert"><span class="bd rec"><Icon name="warn" />{$_("notice.generic")}</span></div>{/if}
</div>
