<script lang="ts">
  // Tab "Quyen" (UX-2, V10 + V11): trang thai ba quyen tu cung nguon voi hop thoai Welcome (permWelcome). Phan biet "Chua hoi" va "Da tu choi":
  // he thong khong cho biet voi Ghi man hinh / Accessibility, nen "Da tu choi" = da mo Cai dat He thong tu app (nho qua lan khoi dong) ma van thieu.
  import { onMount } from "svelte";
  import { _ } from "../i18n/index.ts";
  import Icon from "../lib/Icon.svelte";
  import * as api from "../lib/api.ts";
  import { allowMic, openPane, openPermWelcome, permWelcome, refreshPerms, restartNow } from "../lib/perm-welcome.svelte.ts";
  import { isAllowed, type PermKey } from "../lib/perm-welcome.ts";

  const NAME: Record<PermKey, string> = { mic: "set.perm.mic", screen: "set.perm.screen", ax: "set.perm.ax" };
  const errKey = (c: string) => api.errKeyOf(c, k => $_(k) !== k);
  const winMic = $derived(permWelcome.keys.length === 1);
  let opened = $state(false);

  /** Mot dong huong dan theo (quyen, trang thai); chuoi rong thi khong hien gi (da cap). */
  function hint(k: PermKey, st: string): string {
    if (st === "allowed") return "";
    if (k === "mic") return st === "denied" ? (winMic ? "pw.mic.denied.win" : "pw.mic.denied") : "set.perm.hint.mic.notasked";
    if (k === "screen") return st === "needsrestart" ? "pw.screen.restart" : st === "denied" ? "set.perm.hint.screen.denied" : "set.perm.hint.screen.notasked";
    return st === "denied" ? "set.perm.axhelp" : "set.perm.hint.ax.notasked";
  }
  async function open(k: PermKey) { await openPane(k); opened = permWelcome.errCode === null; }

  onMount(() => {
    void refreshPerms();
    const back = () => { if (document.visibilityState === "visible") void refreshPerms(); };
    window.addEventListener("focus", back);
    document.addEventListener("visibilitychange", back);
    return () => { window.removeEventListener("focus", back); document.removeEventListener("visibilitychange", back); };
  });
</script>

<h3>{$_("set.tab.permissions")}</h3>

<div class="card" data-testid="perm-card">
  <h4>{$_("set.perm.title")}</h4>
  <div class="hint" style="margin:0 0 8px">{$_("set.perm.desc")}</div>

  {#each permWelcome.keys as k (k)}
    {@const st = permWelcome.states[k]}
    {@const hk = hint(k, st)}
    <div class="rw" data-testid={"perm-" + k} data-state={st}>
      <div><b>{$_(NAME[k])}</b>{#if hk}<small>{$_(hk)}</small>{/if}</div>
      <div class="rr">
        <span class="bd {isAllowed(st) ? 'ok' : st === 'notasked' ? '' : 'warn'}"><Icon name={isAllowed(st) ? "check" : st === "notasked" ? "info" : "warn"} />{$_("pw.s." + st)}</span>
        {#if k === "mic" && st === "notasked"}
          <button type="button" class="btn sm primary" disabled={permWelcome.busy} onclick={allowMic}>{$_("set.perm.request")}</button>
        {:else if !isAllowed(st)}
          <button type="button" class="btn sm" onclick={() => open(k)}><Icon name="link" />{$_("set.perm.opensys")}</button>
        {/if}
        {#if k === "screen" && st === "needsrestart"}
          <button type="button" class="btn sm primary" onclick={restartNow}><Icon name="refresh" />{$_("set.perm.restart")}</button>
        {/if}
      </div>
    </div>
  {/each}

  {#if permWelcome.states.screen === "needsrestart"}<div class="hint" style="margin:4px 0 0"><Icon name="info" /> {$_("set.perm.screenhelp")}</div>{/if}
  <div class="tl2" style="margin-top:8px">
    <button type="button" class="btn sm" onclick={() => refreshPerms()}><Icon name="refresh" />{$_("set.perm.recheck")}</button>
    <button type="button" class="btn sm" data-testid="perm-welcome-open" onclick={() => openPermWelcome()}><Icon name="shield" />{$_("pw.review")}</button>
    {#if opened}<span class="hint" style="margin:0"><Icon name="info" /> {$_("set.perm.openedhint")}</span>{/if}
    {#if permWelcome.errCode}<span class="bd rec" role="alert"><Icon name="warn" />{$_(errKey(permWelcome.errCode))}</span>{/if}
    {#if permWelcome.err}<span class="bd rec" role="alert"><Icon name="warn" />{$_("set.perm.err")}</span>{/if}
  </div>
</div>
