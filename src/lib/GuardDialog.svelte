<script lang="ts">
  // Chong quen tat phien (spec qt-v1): hop thoai "Con ghi khong?" (lop 1) va "Gia han them mot gio?" (lop 2) dung chung mot the.
  // Chi hien thi va tra loi; Rust tu dung phien khi het han chot. So giay tinh tu han chot TUYET DOI moi 250 ms (AC-QT02.6).
  // Khong cuop tieu diem cua so, khong phat am thanh (AC-QT03.6). Esc = Tiep tuc ghi; Enter bam nut mac dinh (AC-QT02.7).
  import { tick } from "svelte";
  import { _ } from "../i18n/index.ts";
  import Icon from "./Icon.svelte";
  import { modal } from "./modal.ts";
  import { guard, answerGuard } from "./guard.svelte.ts";
  import { AUTOCLOSED_MS, TICK_MS, countdownSeconds, promptText, shouldAnnounce } from "./guard.ts";

  const p = $derived(guard.view.prompt);
  const open = $derived(p !== null);
  const notice = $derived(guard.view.notice);
  const text = $derived(p ? promptText(p) : null);

  let now = $state(Date.now());
  $effect(() => {
    if (!open) return;
    now = Date.now();
    const id = setInterval(() => { now = Date.now(); }, TICK_MS);
    return () => clearInterval(id);
  });
  const secs = $derived(p ? countdownSeconds(p.deadlineMs, now, p.totalSec) : 0);

  // Vung doc cho trinh doc man hinh: chi cap nhat o 60, 30, 10 giay (AC-QT02.7), khong doc moi giay.
  let said: number | null = null;
  let srText = $state("");
  $effect(() => {
    if (!open) { said = null; srText = ""; return; }
    if (shouldAnnounce(said, secs)) srText = $_("guard.prompt.countdown", { values: { seconds: secs } });
    said = secs;
  });

  let keepBtn = $state<HTMLButtonElement>();
  $effect(() => { if (open) void tick().then(() => keepBtn?.focus()); });

  // Dong bao "da nghe thay giong noi" 3 giay (AC-QT02.3); backend cung gui lai ban chup khong co `notice`.
  let showAuto = $state(false);
  $effect(() => {
    if (notice !== "autoclosed") { showAuto = false; return; }
    showAuto = true;
    const id = setTimeout(() => { showAuto = false; }, AUTOCLOSED_MS);
    return () => clearTimeout(id);
  });

  function onKey(e: KeyboardEvent) {
    if (!open || e.key !== "Enter" || e.defaultPrevented || e.target instanceof HTMLButtonElement) return;
    e.preventDefault();
    void answerGuard(true);
  }
</script>

<svelte:window onkeydown={onKey} />

{#if p && text}
  <div class="tdlg wn-scrim" data-testid="guard-scrim">
    <div class="card wn" role="dialog" aria-modal="true" aria-labelledby="guard-t" aria-describedby="guard-b" data-testid="guard-dialog" data-kind={p.kind}
      use:modal={{ id: "guard-prompt", onClose: () => { void answerGuard(true); } }}>
      <header class="wn-h"><h3 id="guard-t"><Icon name="warn" />{$_(text.titleKey)}</h3></header>
      <div class="wn-b">
        <p id="guard-b" data-testid="guard-body">{$_(text.bodyKey, { values: text.bodyValues })}</p>
        <p class="hint" data-testid="guard-countdown">{$_(text.countdownKey, { values: { seconds: secs } })}</p>
        <div class="sr-only" role="status" aria-live="polite" data-testid="guard-sr">{srText}</div>
      </div>
      <footer class="wn-f" style="gap:8px">
        <button type="button" class="btn" data-testid="guard-stop" onclick={() => void answerGuard(false)}>{$_(text.stopKey)}</button>
        <button type="button" class="btn primary" data-testid="guard-keep" bind:this={keepBtn} onclick={() => void answerGuard(true)}>{$_(text.keepKey)}</button>
      </footer>
    </div>
  </div>
{/if}
{#if showAuto}
  <div class="banner" role="status" data-testid="guard-autoclosed" style="position:fixed;right:12px;bottom:12px;z-index:40"><Icon name="check" /><span>{$_("guard.prompt.autoclosed")}</span></div>
{/if}
