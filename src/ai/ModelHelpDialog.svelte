<script lang="ts">
  // Hop thoai huong dan cai dat mot model (spec-huong-dan-model.md, AC-HM-01..20). Noi dung la chuoi tinh trong app nen doc duoc
  // khi khong co mang; chi nut "Open in browser" can mang va chi gui TEN chu de (Rust giu URL). Esc di qua ngan xep lop (ADR-19).
  import { onMount, tick } from "svelte";
  import { _ } from "svelte-i18n";
  import Icon from "../lib/Icon.svelte";
  import { pushLayer } from "../lib/layers.svelte.ts";
  import * as api from "./api.ts";
  import { HELP, TOPIC_PROVIDER, copyLabelN, detectOs, richParts, stepKey, stepsFor } from "./model-help.ts";
  import type { HelpOs, HelpTopic } from "./model-help.ts";

  let { topic, onClose, onGoField }: { topic: HelpTopic; onClose: () => void; onGoField?: () => void } = $props();

  const uid = Math.random().toString(36).slice(2, 8);
  const entry = $derived(HELP[topic]);
  let os = $state<HelpOs>(detectOs());
  let status = $state<null | "copied" | "fail">(null);
  const steps = $derived(stepsFor(topic, os));
  const label = $derived($_(api.providerLabelKey(TOPIC_PROVIDER[topic])));
  const kindKey = $derived(`help.model.kind.${entry.kind}`);
  const OSES: { id: HelpOs; name: string }[] = [{ id: "mac", name: "macOS" }, { id: "win", name: "Windows" }];

  let root: HTMLDivElement;
  let titleEl: HTMLHeadingElement;

  // Dua lop len DAU body (de phu tren moi thu) va khoa phan nen: khong bam, khong Tab vao duoc (AC-HM-06, AC-HM-07).
  function portal(node: HTMLElement) {
    document.body.appendChild(node);
    return { destroy() { node.remove(); } };
  }
  onMount(() => {
    const app = document.querySelector<HTMLElement>(".app");
    app?.setAttribute("inert", "");
    const unlayer = pushLayer("model-help", onClose);
    void tick().then(() => titleEl?.focus());
    return () => { unlayer(); app?.removeAttribute("inert"); };
  });

  // Dong khi nhan VA nha deu tren nen mo (keo tu trong hop ra ngoai khong dong), dong luc click de tieu diem khong bi mousedown lay lai.
  let downOnScrim = false;

  function focusables(): HTMLElement[] {
    return [...root.querySelectorAll<HTMLElement>("button,a[href],input,select,textarea,[tabindex]")]
      .filter(el => !(el as HTMLButtonElement).disabled && el.getAttribute("tabindex") !== "-1" && el.offsetParent !== null);
  }
  function onKey(e: KeyboardEvent) {
    const tab = (e.target as HTMLElement).closest?.('[role="tab"]');
    if (tab && ["ArrowRight", "ArrowLeft", "Home", "End"].includes(e.key)) {
      e.preventDefault();
      const next: HelpOs = e.key === "ArrowRight" || e.key === "End" ? "win" : "mac";
      setOs(next, true);
      return;
    }
    if (e.key !== "Tab") return;
    const f = focusables();
    if (!f.length) return;
    const a = document.activeElement;
    if (e.shiftKey && (a === f[0] || a === titleEl)) { e.preventDefault(); f[f.length - 1].focus(); }
    else if (!e.shiftKey && a === f[f.length - 1]) { e.preventDefault(); f[0].focus(); }
  }
  async function setOs(next: HelpOs, focus = false) {
    os = next; status = null;
    if (focus) { await tick(); root.querySelector<HTMLElement>(`[data-os="${next}"]`)?.focus(); }
  }

  async function copy(cmd: string, codeEl: HTMLElement | null) {
    try {
      await navigator.clipboard.writeText(cmd);
      status = "copied";
    } catch {
      // Khong chep duoc (quyen clipboard): boi den lenh de nguoi dung tu chep bang phim tat; khong bao "Copied" sai.
      status = null;
      if (codeEl) { const r = document.createRange(); r.selectNodeContents(codeEl); const s = getSelection(); s?.removeAllRanges(); s?.addRange(r); }
    }
  }
  async function openLink() {
    try { await api.helpOpenLink(topic); status = null; } catch { status = "fail"; }
  }
</script>

{#snippet rich(text: string)}{#each richParts(text) as p}{#if p.code}<code class="inl">{p.text}</code>{:else}{p.text}{/if}{/each}{/snippet}
{#snippet cmdBlock(cmd: string, n: string)}
  {@const lab = $_("help.model.copy", { values: { n } })}
  <div class="cmd">
    <code>{cmd}</code>
    <button type="button" class="cpy" aria-label={lab} title={lab} onclick={(e) => copy(cmd, e.currentTarget.parentElement?.querySelector("code") ?? null)}><Icon name="copy" /></button>
  </div>
{/snippet}
{#snippet keyNote()}
  <div class="nt" role="note" data-testid="help-keynote"><Icon name="key" /><p>{$_(os === "mac" ? "help.model.keymac" : "help.model.keywin")}</p></div>
{/snippet}

<div use:portal class="hm-lh" role="presentation" data-testid="model-help-layer" onpointerdown={(e) => { downOnScrim = e.target === e.currentTarget; }} onclick={(e) => { if (downOnScrim && e.target === e.currentTarget) onClose(); downOnScrim = false; }}>
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div class="hm-dlg" role="dialog" aria-modal="true" aria-labelledby="hmt-{uid}" data-testid="help-dialog-{topic}" bind:this={root} onkeydown={onKey}>
    <header>
      <div class="hd">
        <h2 id="hmt-{uid}" tabindex="-1" bind:this={titleEl}>{$_("help.model.title", { values: { provider: label } })}</h2>
        <span class="tp">{$_(kindKey)}</span>
      </div>
      <button type="button" class="btn sm" data-testid="help-close" onclick={onClose}><Icon name="close" /><span>{$_("help.model.close")}</span></button>
    </header>
    <div class="dbody">
      <div class="os" role="tablist" aria-label={$_("help.model.os")}>
        {#each OSES as o (o.id)}
          <button type="button" role="tab" id="hmo-{uid}-{o.id}" data-os={o.id} data-testid="help-os-{o.id}" aria-selected={os === o.id}
            aria-controls="hmp-{uid}" tabindex={os === o.id ? 0 : -1} onclick={() => setOs(o.id)}>{o.name}</button>
        {/each}
      </div>
      <div role="tabpanel" id="hmp-{uid}" aria-labelledby="hmo-{uid}-{os}">
        {#each entry.top as k (k)}
          {#if k === "risk"}
            <div class="nt warn" role="note" data-testid="help-risk"><Icon name="warn" /><p>{$_("set.cli.risk")}</p></div>
          {:else if k === "needagy"}
            <div class="nt" role="note"><Icon name="info" /><p>{$_("set.cli.need.agy")}</p></div>
          {:else}
            {@render keyNote()}
          {/if}
        {/each}
        <ol class="steps" data-testid="help-steps">
          {#each steps as s, i (s.id)}
            <li>
              {#if s.text}<p>{@render rich($_(stepKey(topic, s.id)))}</p>{/if}
              {#if s.urlBlock}<div class="cmd urlonly"><code>{s.urlBlock}</code></div>{/if}
              {#if s.cmd}{@render cmdBlock(s.cmd, copyLabelN(i + 1, false))}{/if}
              {#if s.keyNote}{@render keyNote()}{/if}
              {#each (s.alts ?? []).filter(a => a.os === os) as a (a.id)}
                <p class="altl">{@render rich($_(stepKey(topic, a.id)))}</p>
                {@render cmdBlock(a.cmd, copyLabelN(i + 1, true))}
              {/each}
            </li>
          {/each}
        </ol>
        <div class="offc">
          <span class="u" data-testid="help-url">{entry.url}</span>
          <button type="button" class="btn sm" data-testid="help-open" onclick={openLink}><Icon name="ext" /><span>{$_("help.model.open")}</span></button>
        </div>
      </div>
      <p class="live {status === 'copied' ? 'ok' : status === 'fail' ? 'err' : ''}" role="status" data-testid="help-status">
        {#if status === "copied"}<Icon name="check" /><span>{$_("help.model.copied")}</span>
        {:else if status === "fail"}<Icon name="warn" /><span>{$_("help.model.openfail")}</span>{/if}
      </p>
    </div>
    <footer>
      <p>{$_("help.model.checked")}</p>
      {#if entry.goField && onGoField}
        <button type="button" class="btn sm" data-testid="help-gofield" onclick={onGoField}><Icon name="key" /><span>{$_("help.model.gofield")}</span></button>
      {/if}
    </footer>
  </div>
</div>

<style>
  .hm-lh { position: fixed; inset: 0; z-index: 70; display: flex; align-items: center; justify-content: center; background: rgba(0, 0, 0, 0.28); padding: 12px; }
  .hm-dlg { position: relative; display: flex; flex-direction: column; width: min(560px, 100%); max-height: 80vh; background: var(--rlt-card); color: var(--rlt-text); border: 1px solid var(--rlt-line); border-radius: var(--rlt-rw); box-shadow: var(--rlt-sh2); overflow: hidden; }
  header { flex: none; display: flex; align-items: flex-start; gap: 8px; padding: 12px 14px 8px; }
  header .hd { flex: 1; min-width: 0; }
  h2 { font: 600 var(--rlt-fh) / 1.3 var(--rlt-font); margin: 0; overflow-wrap: anywhere; }
  h2:focus { outline: none; }
  h2:focus-visible { outline: 2px solid var(--rlt-acc); outline-offset: 2px; border-radius: 4px; }
  .tp { display: inline-block; margin-top: 4px; font: 600 10px var(--rlt-font); padding: 1px 7px; border-radius: 99px; border: 1px solid var(--rlt-line); color: var(--rlt-text2); white-space: nowrap; }
  .dbody { flex: 1 1 auto; min-height: 0; overflow-y: auto; overflow-x: hidden; padding: 0 14px 10px; }
  .os { display: inline-flex; gap: 2px; padding: 2px; margin: 4px 0 10px; border: 1px solid var(--rlt-line); border-radius: var(--rlt-rb); background: var(--rlt-ctl); }
  .os button { border: 0; background: transparent; padding: 3px 12px; border-radius: 4px; color: var(--rlt-text2); cursor: pointer; font: inherit; }
  .os button[aria-selected="true"] { background: var(--rlt-card); color: var(--rlt-text); font-weight: 600; box-shadow: var(--rlt-sh1); }
  .nt { display: flex; gap: 8px; align-items: flex-start; margin: 0 0 10px; padding: 8px 10px; border: 1px solid var(--rlt-line); border-radius: var(--rlt-rb); background: var(--rlt-bg); font-size: 12px; }
  .nt.warn { border-color: var(--rlt-warn); }
  .nt.warn :global(.i) { color: var(--rlt-warn); }
  .nt p { margin: 0; overflow-wrap: anywhere; }
  ol.steps { margin: 0; padding: 0; list-style: none; counter-reset: s; }
  ol.steps > li { counter-increment: s; position: relative; padding: 0 0 12px 30px; overflow-wrap: anywhere; }
  ol.steps > li::before { content: counter(s); position: absolute; left: 0; top: 0; width: 22px; height: 22px; border-radius: 50%; background: var(--rlt-ctl); border: 1px solid var(--rlt-line); display: grid; place-items: center; font: 600 11px var(--rlt-font); color: var(--rlt-text); }
  ol.steps p { margin: 0 0 6px; }
  .cmd { display: flex; align-items: stretch; margin: 6px 0; border: 1px solid var(--rlt-line); border-radius: var(--rlt-rb); background: var(--rlt-bg); min-width: 0; }
  .cmd code { flex: 1; min-width: 0; padding: 7px 9px; font: 12px / 1.45 var(--rlt-mono); white-space: pre-wrap; overflow-wrap: anywhere; word-break: break-word; user-select: all; }
  .cpy { flex: none; width: 34px; border: 0; border-left: 1px solid var(--rlt-line); background: transparent; color: var(--rlt-text2); display: grid; place-items: center; border-radius: 0 var(--rlt-rb) var(--rlt-rb) 0; cursor: pointer; }
  .cpy:hover { color: var(--rlt-acc); background: var(--rlt-ctl); }
  .altl { font-size: 12px; color: var(--rlt-text2); margin: 8px 0 0; }
  .inl { font: 12px var(--rlt-mono); background: var(--rlt-bg); border: 1px solid var(--rlt-line); border-radius: 4px; padding: 0 4px; user-select: all; overflow-wrap: anywhere; }
  .offc { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; margin: 2px 0 4px; padding: 8px 0 0; border-top: 1px solid var(--rlt-line); }
  .offc .u { font: 12px var(--rlt-mono); user-select: all; overflow-wrap: anywhere; min-width: 0; }
  .live { min-height: 20px; margin: 4px 0 0; font-size: 12px; display: flex; gap: 6px; align-items: center; }
  .live.ok { color: var(--rlt-ok); }
  .live.err { color: var(--rlt-rec); }
  footer { flex: none; border-top: 1px solid var(--rlt-line); padding: 8px 14px; display: flex; gap: 10px; align-items: center; justify-content: space-between; flex-wrap: wrap; background: var(--rlt-card); }
  footer p { margin: 0; font-size: 11px; color: var(--rlt-text2); flex: 1 1 240px; }
  :global(.hm-dlg *:focus-visible) { outline: 2px solid var(--rlt-acc); outline-offset: 2px; }
</style>
