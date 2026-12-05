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

  onMount(async () => {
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
  {#if err}<div class="hint" role="alert"><span class="bd rec"><Icon name="warn" />{$_(err)}</span></div>{/if}
</div>
