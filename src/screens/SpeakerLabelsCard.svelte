<script lang="ts">
  // Cong tac "Speaker labels (experimental)" (ADR-20, thiet ke SP-01). MAC DINH TAT, bi khoa khi dang ghi:
  // phien ghi chup gia tri luc mo, doi giua chung se lam nua phien co nhan nua khong. Rust cung chan (`recording_locked`).
  import { onMount } from "svelte";
  import { _ } from "../i18n/index.ts";
  import Icon from "../lib/Icon.svelte";
  import * as api from "../lib/api.ts";
  import { rec } from "../lib/rec.svelte.ts";

  let prefs = $state<api.RecordPrefs | null>(null);
  let err = $state<string | null>(null);
  let busy = $state(false);
  const locked = $derived(rec.state !== "idle");
  // N-3 (AC-N3-07.7): thong bao nang cap cho nguoi dung cu. Backend chi tra true khi hang so mac dinh BAT, cong tac dang tat
  // va chua xem; mac dinh phat hanh la TAT nen hien tai khong bao gio hien.
  let notice = $state(false);

  async function answerNotice(on: boolean) {
    try {
      if (on && prefs) { await api.prefsSet({ ...prefs, speakerLabels: true }); prefs = { ...prefs, speakerLabels: true }; }
      await api.speakerNoticeSeen();
      notice = false;
    } catch (e) { err = api.errKeyOf(api.errCode(e), k => $_(k) !== k); }
  }

  onMount(async () => {
    api.speakerNoticeGet().then(v => (notice = v)).catch(() => {});
    try { prefs = await api.prefsGet(); } catch (e) { err = api.errKeyOf(api.errCode(e), k => $_(k) !== k); }
  });

  async function set(on: boolean, box: HTMLInputElement) {
    if (!prefs || locked) { box.checked = prefs?.speakerLabels ?? false; return; }
    busy = true; err = null;
    try { await api.prefsSet({ ...prefs, speakerLabels: on }); prefs = { ...prefs, speakerLabels: on }; }
    catch (e) { box.checked = prefs.speakerLabels; err = api.errKeyOf(api.errCode(e), k => $_(k) !== k); }
    finally { busy = false; }
  }
</script>

<div class="card" data-testid="spk-card">
  <div class="rw {locked ? 'lockrow' : ''}">
    <div><b>{$_("spk.set.title")} <span class="bd">{$_("spk.set.badge")}</span></b><small>{$_("spk.set.hint")}</small><small>{$_("spk.set.cost")}</small>
      {#if locked}<small data-testid="spk-locked"><Icon name="lock" /> {$_("spk.set.locked")}</small>{/if}</div>
    <div class="rr">
      <input type="checkbox" class="chk" role="switch" data-testid="spk-toggle" aria-label={$_("spk.set.title")}
        checked={prefs?.speakerLabels ?? false} disabled={!prefs || locked || busy} title={locked ? $_("spk.set.locked") : undefined}
        onchange={(e) => set(e.currentTarget.checked, e.currentTarget)} />
    </div>
  </div>
  {#if notice && !(prefs?.speakerLabels)}
    <div class="hint" role="region" aria-label={$_("spk.notice.title")} data-testid="spk-notice">
      <b>{$_("spk.notice.title")}</b><small>{$_("spk.notice.body")}</small>
      <span class="rr"><button type="button" class="btn sm primary" data-testid="spk-notice-on" onclick={() => answerNotice(true)}>{$_("spk.notice.on")}</button>
        <button type="button" class="btn sm" data-testid="spk-notice-off" onclick={() => answerNotice(false)}>{$_("spk.notice.off")}</button></span>
    </div>
  {/if}
  <div class="hint" data-testid="spk-privacy">
    <small>{$_("spk.privacy.names")}</small>
    <small>{$_("spk.privacy.voice")}</small>
    <small>{$_("spk.privacy.consent")}</small>
  </div>
  {#if err}<div class="hint" role="alert"><span class="bd rec"><Icon name="warn" />{$_(err)}</span></div>{/if}
</div>
