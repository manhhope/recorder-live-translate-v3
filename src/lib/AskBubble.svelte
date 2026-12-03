<script lang="ts">
  // Nut Hoi AI noi + popup o goc cua so chinh (ADR-19, phuong an B). Chi la lop phu: KHONG doi `app.screen`,
  // nen man Ghi van song (dong ho va dong chu khong ngat). Popup duoc giu song va chi an khi dong, de giu ban nhap,
  // cuoc tro chuyen va cau tra loi dang chay. Kich thuoc/z-index theo docs/design-system-v3/popup-ask-ai-speaker-labels.html.
  import { tick } from "svelte";
  import { _ } from "../i18n/index.ts";
  import Icon from "./Icon.svelte";
  import AskAiPopup from "../ai/AskAiPopup.svelte";
  import { app, closeAskPopup, openAskPopup, openAiSettings } from "./app.svelte.ts";
  import { pushLayer } from "./layers.svelte.ts";

  let busy = $state(false);
  let ready = $state(false);
  let wasBusy = false;
  let fabEl: HTMLButtonElement | undefined = $state();
  let popEl: HTMLElement | undefined = $state();
  let pillEl: HTMLElement | undefined = $state();
  // Khoang trong duoi cung: thanh trang thai (.foot) cua man Ghi, de nut khong de len no. Man khac khong co thi 0.
  let strip = $state(0);

  const shown = $derived(app.askOpen && !app.askMin);
  const pill = $derived(app.askOpen && app.askMin);

  // Dang tra loi xong luc popup khong hien => bao "co cau tra loi moi" bang cham xanh; mo ra la het.
  $effect(() => {
    if (wasBusy && !busy && !shown) ready = true;
    wasBusy = busy;
  });
  $effect(() => { if (shown) ready = false; });

  // Esc dong dung mot lop: popup mo la mot lop (danh sach cuoc tro chuyen o trong nam tren no).
  $effect(() => { if (shown) return pushLayer("ask-popup", close); });

  // Bam ra ngoai popup/nut thi dong; bam trong thi giu. Muc thanh ben tu xu ly bat/tat; menu chuot phai thuat ngu (.ctxmenu) va hop thoai them thuat ngu (.tdlg) la cua popup nen cung khong tinh la "ben ngoai" (ADR-19).
  $effect(() => {
    if (!shown) return;
    const down = (e: PointerEvent) => {
      const t = e.target as Element | null;
      if (!t || popEl?.contains(t) || fabEl?.contains(t) || t.closest("[data-ask-trigger], .ctxmenu, .tdlg")) return;
      closeAskPopup();
    };
    window.addEventListener("pointerdown", down, true);
    return () => window.removeEventListener("pointerdown", down, true);
  });

  // Do chieu cao .foot cua man dang hien (man Ghi) va theo doi khi no doi.
  $effect(() => {
    void app.screen;
    let ro: ResizeObserver | undefined;
    let dead = false;
    void tick().then(() => {
      if (dead) return;
      const foot = document.querySelector<HTMLElement>(".main .foot");
      if (!foot) { strip = 0; return; }
      strip = foot.offsetHeight;
      ro = new ResizeObserver(() => { strip = foot.offsetHeight; });
      ro.observe(foot);
    });
    return () => { dead = true; ro?.disconnect(); };
  });

  function close() {
    closeAskPopup();
    // Tra tieu diem ve nut noi (neu dang hien) sau khi no duoc ve lai.
    void tick().then(() => fabEl?.focus());
  }
  /** "Mo Cai dat" tu popup: dong popup roi nhay toi muc Dich va AI, de popup khong de len Cai dat. */
  function openSettings() { closeAskPopup(); openAiSettings(); }
  function minimize() { app.askMin = true; void tick().then(() => pillEl?.querySelector<HTMLElement>(".pr")?.focus()); }
  function restore() { app.askMin = false; app.askFocus++; }

  const fabLabel = $derived($_(busy ? "ask.fab.busy" : ready ? "ask.fab.ready" : "ask.fab.open"));
</script>

<div class="ask-layer" style="--strip:{strip}px">
  {#if !app.askOpen && !app.askFabHidden}
    <button type="button" class="fab" class:busy class:ready bind:this={fabEl} aria-label={fabLabel} title={busy ? $_("ask.pop.bg") : fabLabel}
      aria-expanded="false" data-testid="ask-fab" onclick={() => void openAskPopup()}>
      <Icon name="sparkle" />
    </button>
  {/if}

  {#if app.askMounted}
    <section class="askp" role="dialog" aria-label={$_("ask.pop.title")} data-testid="ask-popup" bind:this={popEl} hidden={!shown} inert={!shown}>
      {#if app.askTarget}
        <AskAiPopup floating sessionId={app.askTarget} bind:busy focusSeq={app.askFocus} onOpenSettings={openSettings} onClose={close} onMinimize={minimize} />
      {:else}
        <div class="empty">
          <div class="ttl">
            <b><Icon name="sparkle" />{$_("ask.pop.title")}</b>
            <button type="button" class="btn icon sm ghost" aria-label={$_("ask.pop.close")} title={$_("ask.pop.close")} onclick={close}><Icon name="close" /></button>
          </div>
          <p class="hint" role="status">{$_("ai.no.session")}</p>
        </div>
      {/if}
    </section>
  {/if}

  {#if pill}
    <div class="minp" bind:this={pillEl} class:busy data-testid="ask-pill">
      <button type="button" class="pr" aria-label={$_("ask.pop.restore")} onclick={restore}>
        <Icon name="sparkle" /><b>{$_("ask.pop.title")}</b>
        <span class="st" class:ok={ready && !busy}>{busy ? $_("ask.pop.answering") : ready ? $_("ask.pop.ready") : ""}</span>
      </button>
      <button type="button" class="btn icon sm ghost" aria-label={$_("ask.pop.close")} title={$_("ask.pop.close")} onclick={close}><Icon name="close" /></button>
    </div>
  {/if}
</div>

<style>
  .ask-layer{position:fixed;right:16px;bottom:calc(var(--strip,0px) + 14px);z-index:38;pointer-events:none}
  .ask-layer > *{pointer-events:auto}
  .fab{position:relative;width:44px;height:44px;border-radius:50%;border:0;background:var(--rlt-fill);color:var(--rlt-onfill);display:grid;place-items:center;box-shadow:var(--rlt-sh2);cursor:pointer}
  .fab :global(.i){width:20px;height:20px}
  .fab.busy::before{content:"";position:absolute;inset:-5px;border-radius:50%;border:2.5px solid var(--rlt-sel);border-top-color:var(--rlt-acc);animation:askspin 1s linear infinite}
  .fab.ready::after{content:"";position:absolute;top:-2px;right:-2px;width:14px;height:14px;border-radius:50%;background:var(--rlt-ok);border:2px solid var(--rlt-bg)}
  @keyframes askspin{to{transform:rotate(360deg)}}
  @media (prefers-reduced-motion:reduce){.fab.busy::before{animation:none;border-color:var(--rlt-acc)}}
  .askp{position:relative;z-index:46;width:360px;max-width:calc(100vw - 24px);height:min(430px,calc(100vh - var(--strip,0px) - 62px));background:var(--rlt-card);border:1px solid var(--rlt-line);border-radius:var(--rlt-rw,12px);box-shadow:var(--rlt-sh2);display:flex;flex-direction:column;overflow:hidden}
  .askp[hidden]{display:none}
  .askp :global(.ask){flex:1;min-height:0}
  .empty{display:flex;flex-direction:column;gap:10px;padding:12px}
  .ttl{display:flex;justify-content:space-between;align-items:center}
  .ttl b{display:flex;align-items:center;gap:6px}
  .minp{position:relative;z-index:46;width:250px;height:40px;border-radius:var(--rlt-rw,12px);background:var(--rlt-card);border:1px solid var(--rlt-line);box-shadow:var(--rlt-sh2);display:flex;align-items:center;gap:6px;padding:0 6px 0 4px}
  .pr{flex:1;min-width:0;display:flex;align-items:center;gap:6px;height:100%;border:0;background:none;color:var(--rlt-text);padding:0 8px;cursor:pointer;font:inherit;text-align:left}
  .pr .st{margin-left:auto;font-size:11px;color:var(--rlt-text2);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  .pr .st.ok{color:var(--rlt-ok)}
  .minp.busy .pr .st{color:var(--rlt-acc)}
</style>
