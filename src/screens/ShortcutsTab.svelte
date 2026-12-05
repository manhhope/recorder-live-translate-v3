<script lang="ts">
  // Tab "Phim tat": xem, doi, xoa, dat lai, bao trung, bat/tat tung phim toan cuc (AC-50.x, ADR-22 QD-3). Loi do Rust tra da dich san.
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { _ } from "../i18n/index.ts";
  import Icon from "../lib/Icon.svelte";
  import * as api from "../lib/api.ts";
  import type { ShortcutAction, ShortcutStatus } from "../lib/api.ts";
  import { acceleratorFromEvent, canonicalAccel, displayAccel, hasMainModifier, isReservedAccel, needsTwoModifiers } from "../lib/accel.ts";
  import { pushLayer } from "../lib/layers.svelte.ts";

  type Msg = { action: ShortcutAction; text: string; takeover?: { other: ShortcutAction; accel: string } };
  let list = $state<ShortcutStatus[]>([]);
  let capturing = $state<ShortcutAction | null>(null);
  let msg = $state<Msg | null>(null);
  let loadErr = $state(false);
  let confirmAll = $state(false);
  // Hanh dong moi cua Rust ma giao dien chua biet mac dinh: khong duoc de vo ca tab (canonicalAccel(undefined) nem loi luc ve).
  const defaultOf = (s: ShortcutStatus) => api.SHORTCUT_DEFAULTS[s.action] ?? s.accelerator;
  const unassigned = (s: ShortcutStatus) => !s.accelerator;
  const sameAsDefault = (s: ShortcutStatus) => !unassigned(s) && canonicalAccel(s.accelerator) === canonicalAccel(defaultOf(s));
  const nameOf = (a: ShortcutAction) => $_(api.shortcutKeyOf(a));

  const reload = async () => { try { list = await api.shortcutsStatus(); loadErr = false; } catch { loadErr = true; } };
  onMount(() => {
    void reload();
    // Doi tu noi khac (khoi phuc, tray, cua so khac): doc lai de bang luon dung voi Rust.
    const un = listen("shell://shortcuts-changed", () => { if (!capturing) void reload(); });
    return () => { void un.then(f => f()).catch(() => {}); };
  });
  // Dang gan phim: Esc huy viec gan truoc, khong dong cua so Hoi AI dang mo (so lop Esc, ADR-19). Phim van duoc onKey bat o duoi.
  $effect(() => (capturing ? pushLayer("shortcut-capture", () => (capturing = null)) : undefined));
  // AC-70.1: trong luc gan phim, tam ngung moi phim toan cuc de bam to hop dang dung khong kich hoat chinh no; xong thi dang ky lai.
  $effect(() => {
    if (!capturing) return;
    void api.shortcutSuspend().catch(() => {});
    return () => { void api.shortcutResume().then(l => { list = l; }).catch(() => {}); };
  });

  async function apply(action: ShortcutAction, accel: string) {
    msg = null;
    if (!hasMainModifier(accel)) { msg = { action, text: $_("set.sc.needmod") }; return; }
    if (isReservedAccel(accel)) { msg = { action, text: $_("set.sc.reserved") }; return; }
    if (needsTwoModifiers(accel)) { msg = { action, text: $_("set.sc.needmod2") }; return; }
    const clash = list.find(s => s.action !== action && !unassigned(s) && canonicalAccel(s.accelerator) === canonicalAccel(accel));
    if (clash) { msg = { action, text: $_("set.sc.dup", { values: { other: nameOf(clash.action) } }), takeover: { other: clash.action, accel } }; return; }
    try { list = await api.shortcutRebind(action, accel); }
    catch (e) { msg = { action, text: api.errCode(e) }; }
  }
  /** Lay phim dang trung: xoa khoi hanh dong kia roi gan cho hanh dong nay; loi thi tra phim cho hanh dong kia. */
  async function takeOver(action: ShortcutAction, other: ShortcutAction, accel: string) {
    const prev = list.find(s => s.action === other)?.accelerator ?? "";
    msg = null;
    try {
      await api.shortcutClear(other);
      list = await api.shortcutRebind(action, accel);
    } catch (e) {
      msg = { action, text: api.errCode(e) };
      if (prev) { try { list = await api.shortcutRebind(other, prev); } catch { await reload(); } } else await reload();
    }
  }
  async function clear(action: ShortcutAction) {
    msg = null;
    try { list = await api.shortcutClear(action); }
    catch (e) { msg = { action, text: api.errCode(e) }; }
  }
  async function resetAll() {
    confirmAll = false; msg = null;
    try { list = await api.shortcutResetAll(); } catch { loadErr = true; }
  }
  async function setEnabled(action: ShortcutAction, on: boolean) {
    msg = null;
    try { list = await api.shortcutSetEnabled(action, on); }
    catch (e) { msg = { action, text: api.errCode(e) }; list = await api.shortcutsStatus().catch(() => list); }
  }
  function onKey(e: KeyboardEvent) {
    if (!capturing) return;
    e.preventDefault(); e.stopPropagation();
    if (e.key === "Escape") { capturing = null; return; }
    const a = capturing;
    // AC-70.6: Backspace/Delete tran (khong phim bo tro) trong luc gan phim = xoa phim, dua ve "Chua gan".
    if ((e.key === "Backspace" || e.key === "Delete") && !e.metaKey && !e.ctrlKey && !e.altKey && !e.shiftKey) { capturing = null; void clear(a); return; }
    const accel = acceleratorFromEvent(e);
    if (!accel) return;
    capturing = null;
    void apply(a, accel);
  }
</script>

<svelte:window onkeydowncapture={onKey} />

<h3>{$_("set.tab.shortcuts")}</h3>

<div class="card">
  <h4>{$_("set.sc.title")}</h4>
  <div class="hint" style="margin:0 0 8px">{$_("set.sc.hint")}</div>
  {#if loadErr}<div class="hint"><span class="bd rec"><Icon name="warn" />{$_("err.generic")}</span></div>{/if}
  {#each list as s (s.action)}
    <div class="rw" data-testid="sc-row-{s.action}">
      <div>
        <b>{nameOf(s.action)}</b>
        {#if unassigned(s)}
          <small>{$_("set.sc.unassigned.hint")}</small>
        {:else}
          <small>{$_(s.registered ? "set.sc.registered" : "set.sc.notregistered")}{#if s.error_key && $_(s.error_key) !== s.error_key} {"·"} {$_(s.error_key)}{/if}</small>
        {/if}
        {#if msg?.action === s.action}
          <small role="alert"><span class="bd rec"><Icon name="warn" />{msg.text}</span>
            {#if msg.takeover}<button type="button" class="btn sm" data-testid="sc-takeover" onclick={() => takeOver(s.action, msg!.takeover!.other, msg!.takeover!.accel)}>{$_("set.sc.takeover")}</button>{/if}
          </small>
        {/if}
      </div>
      <div class="rr">
        <kbd class="acc-kbd" aria-label={s.accelerator || $_("set.sc.unassigned")}>{capturing === s.action ? $_("set.sc.press") : unassigned(s) ? $_("set.sc.unassigned") : displayAccel(s.accelerator)}</kbd>
        {#if capturing === s.action}
          <button type="button" class="btn sm" onclick={() => (capturing = null)}>{$_("common.cancel")}</button>
        {:else}
          <button type="button" class="btn sm" onclick={() => (capturing = s.action)}>{$_("set.sc.change")}</button>
        {/if}
        <button type="button" class="btn sm ghost" disabled={unassigned(s)} data-testid="sc-clear-{s.action}" onclick={() => clear(s.action)}>{$_("set.sc.clear")}</button>
        <button type="button" class="btn sm ghost" disabled={sameAsDefault(s)}
          onclick={() => apply(s.action, defaultOf(s))}><Icon name="refresh" />{$_("set.sc.reset")}</button>
        <input type="checkbox" class="chk" role="switch" aria-label={$_("set.sc.enabled")} title={$_("set.sc.enabled")} checked={s.enabled} disabled={unassigned(s)}
          onchange={(e) => setEnabled(s.action, e.currentTarget.checked)} />
      </div>
    </div>
  {/each}
  <div class="rw">
    <div><small>{$_("set.sc.resetall.hint")}</small></div>
    <div class="rr">
      {#if confirmAll}
        <span role="alertdialog" aria-label={$_("set.sc.resetall")}>{$_("set.sc.resetall.confirm")}</span>
        <button type="button" class="btn sm primary" data-testid="sc-resetall-yes" onclick={resetAll}>{$_("set.sc.resetall.yes")}</button>
        <button type="button" class="btn sm" onclick={() => (confirmAll = false)}>{$_("common.cancel")}</button>
      {:else}
        <button type="button" class="btn sm" data-testid="sc-resetall" onclick={() => (confirmAll = true)}><Icon name="refresh" />{$_("set.sc.resetall")}</button>
      {/if}
    </div>
  </div>
</div>
