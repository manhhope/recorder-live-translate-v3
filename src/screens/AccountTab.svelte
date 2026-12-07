<script lang="ts">
  import { onMount } from "svelte";
  import { _ } from "../i18n/index.ts";
  import Icon from "../lib/Icon.svelte";
  import * as api from "../lib/api.ts";
  import { accountErrKey, formatRemaining, isCancelled, planPending, screenOf } from "../lib/account-ui.ts";
  import type { AccountStatus, DeviceView, LoginOut } from "../lib/account-ui.ts";

  let status = $state<AccountStatus | null>(null);
  let busy = $state(false);
  /** Dang cho trinh duyet (lenh account_sign_in hoac account_delete chua tra ve). */
  let waiting = $state(false);
  let err = $state<string | null>(null);
  let justSignedIn = $state(false);
  let termsVersion = $state<string | null>(null);
  let termsAccepted = $state(false);
  let limitDevices = $state<DeviceView[] | null>(null);
  let confirmSignOut = $state(false);
  let confirmDelete = $state(false);

  const screen = $derived(screenOf(status, waiting));
  const left = $derived(formatRemaining(status?.remainingSeconds ?? null));
  const stateKey = $derived(
    status?.state === "signed_in" ? "acct.state.signedin"
      : status?.state === "signed_in_unverified" ? "acct.state.unverified"
      : status?.state === "reauth_required" ? "acct.state.reauth"
      : "acct.state.signedout");
  const planKey = $derived(status?.plan === "trial" ? "acct.plan.trial" : "acct.plan.none");

  function clearMsgs() { err = null; justSignedIn = false; }
  function fail(e: unknown) {
    const c = api.errCode(e);
    if (!isCancelled(c)) err = c;
  }

  async function reload() {
    try { status = await api.accountStatus(); } catch (e) { fail(e); }
  }
  /** Hoi may chu (co the khong co mang): loi mang khong lam mat trang thai da luu. */
  async function refresh() {
    try { await api.accountRefresh(); } catch (e) { const c = api.errCode(e); if (c === "account_reauth_required") err = c; }
    await reload();
  }
  onMount(async () => {
    await reload();
    if (status?.configured && (status.state === "signed_in" || status.state === "signed_in_unverified")) await refresh();
  });

  function handle(out: LoginOut) {
    termsVersion = null; limitDevices = null;
    if (out.result === "needs_terms") { termsVersion = out.termsVersion ?? ""; return; }
    if (out.result === "device_limit") { limitDevices = out.devices; return; }
    status = out.status; justSignedIn = true; termsAccepted = false;
  }

  async function signIn() {
    busy = true; waiting = true; clearMsgs();
    try { handle(await api.accountSignIn()); } catch (e) { fail(e); }
    waiting = false; busy = false;
    await reload();
  }
  async function cancel() {
    try { await api.accountSignInCancel(); } catch (e) { fail(e); }
  }
  async function reopen() {
    try { await api.accountSignInReopen(); } catch (e) { fail(e); }
  }
  async function resume(accept: boolean, replaceId: string | null) {
    busy = true; clearMsgs();
    if (accept) termsAccepted = true;
    try { handle(await api.accountResumeLogin(termsAccepted, replaceId)); } catch (e) { termsVersion = null; limitDevices = null; fail(e); }
    busy = false;
    await reload();
  }
  function declineTerms() { termsVersion = null; termsAccepted = false; }

  async function signOut(all: boolean) {
    if (status?.activeLease && !confirmSignOut) { confirmSignOut = true; return; }
    busy = true; clearMsgs(); confirmSignOut = false;
    try { status = await api.accountSignOut(all); } catch (e) { fail(e); }
    busy = false;
  }
  async function deleteAccount() {
    busy = true; waiting = true; clearMsgs();
    try { status = await api.accountDelete(); confirmDelete = false; } catch (e) { fail(e); }
    waiting = false; busy = false;
    await reload();
  }
</script>

<h3>{$_("set.tab.account")}</h3>

<div class="card" data-testid="account-card">
  <h4>{$_("acct.title")}</h4>
  <div class="hint" style="margin:0 0 8px">{$_("acct.desc")}</div>

  {#if screen === "not_configured"}
    <div class="hint" data-testid="acct-notconfigured"><Icon name="info" /> {$_("acct.notconfigured")}</div>

  {:else if screen === "waiting"}
    <div class="rw">
      <div role="status" data-testid="acct-waiting"><Icon name="refresh" /> {$_("auth.google.waiting")}</div>
      <div class="rr">
        <button type="button" class="btn sm ghost" onclick={reopen}>{$_("auth.google.reopen")}</button>
        <button type="button" class="btn sm" onclick={cancel}>{$_("auth.google.cancel")}</button>
      </div>
    </div>
    {#if confirmDelete}<div class="hint" role="status">{$_("auth.delete.reauth")}</div>{/if}

  {:else if termsVersion !== null}
    <div class="rw" data-testid="acct-terms">
      <div><b>{$_("acct.terms.title")}</b><small>{$_("acct.terms.body", { values: { version: termsVersion } })}</small></div>
      <div class="rr">
        <button type="button" class="btn sm ghost" disabled={busy} onclick={declineTerms}>{$_("acct.terms.decline")}</button>
        <button type="button" class="btn sm primary" data-testid="acct-terms-accept" disabled={busy} onclick={() => resume(true, null)}>{$_("acct.terms.accept")}</button>
      </div>
    </div>

  {:else if limitDevices}
    <div class="hint" data-testid="acct-devlimit"><Icon name="warn" /> {$_("acct.devices.limit")}</div>
    {#each limitDevices as d (d.deviceId)}
      <div class="rw">
        <div><b>{d.name}</b></div>
        <div class="rr">
          <button type="button" class="btn sm" disabled={busy} onclick={() => resume(false, d.deviceId)}>{$_("acct.devices.replace")}</button>
        </div>
      </div>
    {/each}

  {:else if screen === "signed_out" || screen === "reauth"}
    <div class="rw">
      <div><b>{$_("acct.state")}</b><small>{$_("auth.google.note")}</small></div>
      <div class="rr">
        <span class="bd" data-testid="acct-state"><Icon name="info" />{$_(stateKey)}</span>
        <button type="button" class="btn sm primary" data-testid="acct-signin" disabled={busy} onclick={signIn}><Icon name="link" />{$_("auth.google.button")}</button>
      </div>
    </div>
    {#if screen === "reauth"}<div class="hint" data-testid="acct-reauth"><Icon name="warn" /> {$_("auth.reauth.required")}</div>{/if}

  {:else if status}
    <div class="rw">
      <div><b data-testid="acct-email">{$_("acct.as", { values: { email: status.email ?? "" } })}</b></div>
      <div class="rr"><span class="bd ok" data-testid="acct-state"><Icon name="check" />{$_(stateKey)}</span></div>
    </div>
    <div class="rw">
      <div><b>{$_("acct.plan")}</b></div>
      <div class="rr" data-testid="acct-plan">{$_(planKey)}</div>
    </div>
    {#if left}
      <div class="rw">
        <div><b>{$_("acct.remaining")}</b></div>
        <div class="rr" data-testid="acct-remaining">{$_("acct.remaining.value", { values: { h: left.h, m: left.m } })}</div>
      </div>
    {/if}
    {#if planPending(status)}
      <div class="hint" data-testid="acct-pending"><Icon name="info" /> {$_("acct.pending")}</div>
    {/if}
    {#if status.simulated}
      <div class="hint" data-testid="acct-simulated"><Icon name="warn" /> {$_("acct.simulated")}</div>
    {/if}
    <div class="hint">{$_("acct.byok")}</div>

    <div class="rw">
      <div><b>{$_("acct.devices")}</b></div>
    </div>
    {#each status.devices as d (d.deviceId)}
      <div class="rw" data-testid="acct-device">
        <div>{d.name}{#if d.current} <small>{$_("acct.devices.this")}</small>{/if}</div>
      </div>
    {/each}

    <div class="rw">
      <div><small>{$_("auth.signOut.note")}</small>
        <button type="button" class="btn sm ghost" data-testid="acct-revoke-help" onclick={() => api.accountOpenGooglePermissions()}><Icon name="link" />{$_("auth.revoke.help")}</button>
      </div>
      <div class="rr">
        <button type="button" class="btn sm" data-testid="acct-signout" disabled={busy} onclick={() => signOut(false)}>{$_("auth.signOut")}</button>
        <button type="button" class="btn sm ghost" data-testid="acct-signout-all" disabled={busy} onclick={() => signOut(true)}>{$_("acct.signout.all")}</button>
      </div>
    </div>
    {#if confirmSignOut}
      <div class="hint" role="alert" data-testid="acct-signout-confirm"><Icon name="warn" /> {$_("auth.signOut.confirmRunning")}
        <button type="button" class="btn sm primary" onclick={() => signOut(false)}>{$_("auth.signOut")}</button>
        <button type="button" class="btn sm ghost" onclick={() => (confirmSignOut = false)}>{$_("common.cancel")}</button>
      </div>
    {/if}

    <div class="rw">
      <div><b>{$_("acct.delete")}</b><small>{$_("acct.delete.desc")}</small></div>
      <div class="rr">
        <button type="button" class="btn sm ghost" data-testid="acct-delete" disabled={busy} aria-expanded={confirmDelete} onclick={() => (confirmDelete = !confirmDelete)}><Icon name="trash" />{$_("acct.delete")}</button>
      </div>
    </div>
    {#if confirmDelete}
      <div class="hint" data-testid="acct-delete-panel">{$_("auth.delete.notice")}</div>
      <div class="rw">
        <div><b>{$_("auth.delete.reauth")}</b></div>
        <div class="rr">
          <button type="button" class="btn sm primary" data-testid="acct-delete-confirm" disabled={busy} onclick={deleteAccount}><Icon name="trash" />{$_("acct.delete.confirm")}</button>
          <button type="button" class="btn sm ghost" disabled={busy} onclick={() => (confirmDelete = false)}>{$_("common.cancel")}</button>
        </div>
      </div>
    {/if}
  {/if}

  {#if justSignedIn && status && (status.state === "signed_in" || status.state === "signed_in_unverified")}
    <div class="hint" role="status" data-testid="acct-welcome"><Icon name="check" /> {$_("auth.google.return")}</div>
  {/if}
  {#if err}
    <div class="hint" role="alert" data-testid="acct-err"><span class="bd rec"><Icon name="warn" />{$_(accountErrKey(err))}</span></div>
  {/if}
</div>
