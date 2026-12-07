<script lang="ts">
  // Goi y nho, khong chan, cua nhan nguoi noi trong man Ghi (N-3): nhieu giong (AC-N3-02.5), khong co nhan (AC-N3-02.6),
  // co the la cung mot nguoi sau khi noi lai (AC-N3-05.3).
  import { _ } from "../i18n/index.ts";
  import { app } from "./app.svelte.ts";
  import { rec, declineSuggestion, recSpeakerActions } from "./rec.svelte.ts";
  import { showManyVoicesHint, speakerName, unavailableHint, visibleSuggestions } from "./speakers.ts";

  let { enabled }: { enabled: boolean } = $props();
  let err = $state<string | null>(null);

  const all = $derived(Object.values(rec.speakers));
  const sug = $derived(visibleSuggestions(rec.suggestions, all)[0] ?? null);
  const many = $derived(enabled && showManyVoicesHint(rec.lines, all));
  const none = $derived(enabled && rec.state === "recording" && !rec.hintsClosed.unavailable && unavailableHint(rec.lines, app.seconds * 1000));
  const nm = (key: string) => { const s = rec.speakers[key]; return s ? speakerName(s, n => $_("spk.default", { values: { n } })) : key; };

  async function merge() {
    if (!sug) return;
    err = null;
    try { await recSpeakerActions.merge(sug.fromKey, sug.intoKey); }
    catch { err = "spk.merge.cycle"; }
  }
</script>

{#if sug && enabled}
  <div class="spkhint" role="status" data-testid="spk-merge-hint">
    <span>{$_("spk.merge.hint", { values: { a: nm(sug.fromKey), b: nm(sug.intoKey) } })}</span>
    <button type="button" class="btn sm primary" data-testid="spk-hint-merge" onclick={merge}>{$_("spk.merge.yes")}</button>
    <button type="button" class="btn sm" data-testid="spk-hint-no" onclick={() => void declineSuggestion(sug)}>{$_("spk.merge.no")}</button>
    {#if err}<small class="bad" role="alert">{$_(err)}</small>{/if}
  </div>
{/if}
{#if many}<div class="spkhint" role="status" data-testid="spk-many-hint"><span>{$_("spk.rec.hint.many")}</span></div>{/if}
{#if none}
  <div class="spkhint" role="status" data-testid="spk-unavailable-hint">
    <span>{$_("spk.unavailable")}</span>
    <button type="button" class="btn sm" onclick={() => (rec.hintsClosed.unavailable = true)}>{$_("common.close")}</button>
  </div>
{/if}

<style>
  .spkhint { display: flex; align-items: center; flex-wrap: wrap; gap: 8px; margin: 6px 12px; padding: 6px 10px; border-radius: 8px; background: var(--rlt-card); border: 1px solid var(--rlt-line); color: var(--rlt-text); font-size: 12px; }
  .spkhint span { flex: 1; min-width: 12ch; }
  .bad { color: #B3261E; }
</style>
