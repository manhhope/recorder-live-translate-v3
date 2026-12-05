<script lang="ts">
  // Gop dong hien thi (cua so ghi va cua so phu de): mot dong dai hon thay vi mot dong moi lan Soniox chot cau.
  // Chi doi cach HIEN: bien ban/xuat file van mot cau mot hang. Doi duoc ca luc dang ghi: ap dung tu cau chot ke tiep,
  // dong dang hien khong bi doi. Khac nguoi noi thi luon xuong dong moi (khi bat "Label speakers").
  import { onMount } from "svelte";
  import { _ } from "../i18n/index.ts";
  import Icon from "../lib/Icon.svelte";
  import * as api from "../lib/api.ts";
  import { clampSegment, SEGMENT_LIMITS as L } from "../lib/segment-prefs.ts";

  let prefs = $state<api.SegmentPrefs | null>(null);
  let err = $state<string | null>(null);
  let busy = $state(false);

  onMount(async () => {
    try { prefs = await api.segmentPrefsGet(); } catch (e) { err = api.errKeyOf(api.errCode(e), k => $_(k) !== k); }
  });

  async function save(next: api.SegmentPrefs) {
    if (!prefs) return;
    const before = prefs;
    prefs = next; busy = true; err = null;
    try { await api.segmentPrefsSet(next); }
    catch (e) { prefs = before; err = api.errKeyOf(api.errCode(e), k => $_(k) !== k); }
    finally { busy = false; }
  }
  const num = (e: Event) => Number((e.currentTarget as HTMLInputElement).value);
</script>

<div class="card" data-testid="seg-card">
  <div class="rw">
    <div><b>{$_("seg.set.title")}</b><small>{$_("seg.set.hint")}</small><small>{$_("seg.set.speaker")}</small></div>
    <div class="rr">
      <input type="checkbox" class="chk" role="switch" data-testid="seg-toggle" aria-label={$_("seg.set.title")}
        checked={prefs?.mergeEnabled ?? true} disabled={!prefs || busy}
        onchange={(e) => prefs && save({ ...prefs, mergeEnabled: e.currentTarget.checked })} />
    </div>
  </div>
  {#if prefs?.mergeEnabled}
    <div class="rw">
      <div><b>{$_("seg.set.pause")}</b><small>{$_("seg.set.pause.hint")}</small></div>
      <div class="rr">
        <input type="range" data-testid="seg-pause" min={L.pauseSeconds.min} max={L.pauseSeconds.max} step={L.pauseSeconds.step}
          aria-label={$_("seg.set.pause")} value={prefs.pauseSeconds} disabled={busy}
          onchange={(e) => save({ ...prefs!, pauseSeconds: clampSegment("pauseSeconds", num(e)) })} />
        <code class="hint" style="margin:0" data-testid="seg-pause-val">{$_("seg.set.seconds", { values: { n: prefs.pauseSeconds } })}</code>
      </div>
    </div>
    <div class="rw">
      <div><b>{$_("seg.set.words")}</b><small>{$_("seg.set.words.hint")}</small></div>
      <div class="rr">
        <input type="range" data-testid="seg-words" min={L.maxWords.min} max={L.maxWords.max} step={L.maxWords.step}
          aria-label={$_("seg.set.words")} value={prefs.maxWords} disabled={busy}
          onchange={(e) => save({ ...prefs!, maxWords: clampSegment("maxWords", num(e)) })} />
        <code class="hint" style="margin:0" data-testid="seg-words-val">{$_("seg.set.wordsn", { values: { n: prefs.maxWords } })}</code>
      </div>
    </div>
    <div class="rw">
      <div><b>{$_("seg.set.duration")}</b><small>{$_("seg.set.duration.hint")}</small></div>
      <div class="rr">
        <input type="range" data-testid="seg-duration" min={L.maxDurationSeconds.min} max={L.maxDurationSeconds.max} step={L.maxDurationSeconds.step}
          aria-label={$_("seg.set.duration")} value={prefs.maxDurationSeconds} disabled={busy}
          onchange={(e) => save({ ...prefs!, maxDurationSeconds: clampSegment("maxDurationSeconds", num(e)) })} />
        <code class="hint" style="margin:0" data-testid="seg-duration-val">{$_("seg.set.seconds", { values: { n: prefs.maxDurationSeconds } })}</code>
      </div>
    </div>
  {/if}
  <div class="hint">{$_("seg.set.apply")}</div>
  {#if err}<div class="hint" role="alert"><span class="bd rec"><Icon name="warn" />{$_(err)}</span></div>{/if}
</div>
