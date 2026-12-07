<script lang="ts">
  // Chip nguoi noi + hop doi ten (ADR-20, thiet ke SP-02/SP-07/SP-08..10). Chip luon co chu (S3 / chu cai dau / +), mau chi la dau hieu thu hai.
  // Hop doi ten la mot lop trong so Esc (layers.svelte.ts): Esc dong dung hop nay roi dung lai.
  import { tick } from "svelte";
  import { _ } from "../i18n/index.ts";
  import { pushLayer } from "./layers.svelte.ts";
  import { candidates, chipLook, chipText, MAX_NAME, mergeTargets, nameProblem, normalizeName, otherNames, speakerErrKey, speakerName, type LineCtx, type SpeakerActions, type SpeakerInfo } from "./speakers.ts";

  let { speaker, all, onSave, line, actions }: {
    speaker: SpeakerInfo;
    /** Tat ca nguoi noi cua phien (de bat ten trung). */
    all: readonly SpeakerInfo[];
    /** Luu ten (rong = ve ten mac dinh). Nem ma loi (`speaker_name_duplicate`...) neu that bai. */
    onSave: (speakerKey: string, name: string) => Promise<void>;
    /** N-3: dong ma chip nay dang gan; co thi hop chip them muc "doi nguoi noi cua dong". */
    line?: LineCtx;
    /** N-3: sua nhan va gop. Vang thi hop chi doi ten (nhu truoc). */
    actions?: SpeakerActions;
  } = $props();

  let open = $state(false);
  let draft = $state("");
  let err = $state<string | null>(null);
  let busy = $state(false);
  let pos = $state({ top: 0, left: 0 });
  let btn = $state<HTMLButtonElement | undefined>();
  let input = $state<HTMLInputElement | undefined>();
  let release: (() => void) | null = null;
  const uid = $props.id();
  let following = $state(false);
  let mergeFrom = $state<SpeakerInfo | null>(null); // dang chon dich gop
  let mergeInto = $state<SpeakerInfo | null>(null); // dich da chon, cho xac nhan
  const defName = (n: number) => $_("spk.default", { values: { n } });
  const nameOf = (x: SpeakerInfo) => speakerName(x, defName);
  const shown = $derived(line ? candidates(all, speaker.speakerKey) : []);
  const targets = $derived(mergeFrom ? mergeTargets(all, mergeFrom.speakerKey) : []);
  const mergedIn = $derived(all.filter(x => x.mergedIntoKey === speaker.speakerKey));
  const edited = $derived(!!line?.edited);
  const guess = $derived(!!line?.guess && !edited);
  const ariaName = $derived(edited ? `${name}. ${$_("spk.fix.edited")}` : guess ? `${$_("spk.guess", { values: { name } })}. ${$_("spk.guess.tip")}` : name);

  const name = $derived(speakerName(speaker, n => $_("spk.default", { values: { n } })));
  const text = $derived(chipText(speaker, n => $_("spk.code", { values: { n } })));
  const look = $derived(chipLook(speaker.ordinal));
  const renamed = $derived(!!speaker.displayName?.trim());
  const count = $derived(Array.from(normalizeName(draft)).length);
  const countLbl = $derived($_("spk.rename.count", { values: { n: count } }));
  const problem = $derived(nameProblem(draft, otherNames(all, speaker.speakerKey)));
  const problemKey = $derived(problem === "duplicate" ? "spk.rename.dup" : problem ? "spk.rename.long" : null);

  async function show() {
    if (open) return;
    draft = speaker.displayName ?? "";
    err = null; following = false; mergeFrom = null; mergeInto = null;
    const r = btn?.getBoundingClientRect();
    if (r) pos = { top: Math.round(r.bottom + 6), left: Math.max(8, Math.min(Math.round(r.left), innerWidth - 296)) };
    open = true;
    release = pushLayer("speaker-rename", () => close());
    await tick();
    input?.focus(); input?.select();
  }
  function close(focusBack = true) {
    release?.(); release = null; open = false;
    if (focusBack) btn?.focus();
  }
  /** Chay mot thao tac sua nhan; loi hien trong hop, thanh cong thi dong hop. */
  async function run(fn: () => Promise<void>) {
    if (busy) return;
    busy = true; err = null;
    try { await fn(); close(); }
    catch (e) { err = speakerErrKey(e); }
    finally { busy = false; }
  }
  const moveTo = (x: SpeakerInfo) => run(() => actions!.fixLines(line!, x.speakerKey, following, nameOf(x)));
  const moveToNew = () => run(() => actions!.fixToNew(line!, following, defName));
  const restore = () => run(() => actions!.fixLines(line!, null, false, ""));
  function arrows(e: KeyboardEvent) {
    if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
    const items = Array.from(document.getElementById(uid)?.querySelectorAll<HTMLElement>("[data-spk-item]") ?? []);
    const i = items.indexOf(document.activeElement as HTMLElement);
    if (items.length === 0) return;
    e.preventDefault();
    items[(i + (e.key === "ArrowDown" ? 1 : -1) + items.length) % items.length]?.focus();
  }
  async function save(value: string) {
    if (busy) return;
    busy = true; err = null;
    try { await onSave(speaker.speakerKey, value); close(); }
    catch (e) {
      const c = typeof e === "string" ? e : (e as { message?: string })?.message ?? "";
      err = c.startsWith("speaker_name_duplicate") ? "spk.rename.dup" : c.startsWith("speaker_name_invalid") ? "spk.rename.long" : "err.generic";
    } finally { busy = false; }
  }
  function outside(e: PointerEvent) {
    if (!open) return;
    const t = e.target as Node;
    if (!btn?.contains(t) && !document.getElementById(uid)?.contains(t)) close(false);
  }
  $effect(() => () => { release?.(); release = null; });
</script>

<svelte:window onpointerdown={outside} />

<button type="button" bind:this={btn} class="spk c{look.slot ?? 'x'} {look.outline ? 'ol' : ''} {look.other ? 'other' : ''} {renamed ? 'named' : ''}"
  data-testid="spk-chip" data-speaker={speaker.speakerKey} aria-haspopup="dialog" aria-expanded={open}
  aria-label={`${ariaName}. ${$_("spk.menu.title")}`} title={guess ? $_("spk.guess.tip") : edited ? $_("spk.fix.edited") : look.other ? $_("spk.other") : name} onclick={() => (open ? close() : void show())}>
  <span class="cd" data-testid="spk-code">{text}</span>{#if renamed}<span class="nm" data-testid="spk-name">{name}</span>{/if}{#if guess}<span class="gs" data-testid="spk-guess" aria-hidden="true">?</span>{/if}{#if edited}<span class="ed" data-testid="spk-edited" aria-hidden="true">&#9998;</span>{/if}
</button>

{#if open}
  <div id={uid} class="spkpop" role="dialog" aria-labelledby="{uid}-t" data-testid="spk-pop" style="top:{pos.top}px;left:{pos.left}px">
    <b id="{uid}-t">{$_("spk.menu.title")}: {name}</b>
    <label class="fld" for="{uid}-i"><span class="vh">{$_("spk.rename.label")}</span>
      <input id="{uid}-i" bind:this={input} bind:value={draft} placeholder={$_("spk.rename.ph")} autocomplete="off" spellcheck="false"
        aria-invalid={!!problemKey || !!err} aria-describedby="{uid}-h"
        onkeydown={(e) => { if (e.key === "Enter" && !e.isComposing) { e.preventDefault(); if (!problem) void save(draft); } }} /></label>
    <small id="{uid}-h" class="hint">{$_("spk.rename.scope")} <span data-testid="spk-count" class={count > MAX_NAME ? "bad" : ""}>{countLbl}</span></small>
    {#if problemKey || err}<small class="bad" role="alert" data-testid="spk-err">{$_((problemKey ?? err)!)}</small>{/if}
    <div class="rr">
      <button type="button" class="btn sm primary" data-testid="spk-save" disabled={busy || !!problem} onclick={() => save(draft)}>{$_("spk.rename.save")}</button>
      {#if renamed}<button type="button" class="btn sm" data-testid="spk-reset" disabled={busy} onclick={() => save("")}>{$_("spk.rename.reset")}</button>{/if}
      <button type="button" class="btn sm" onclick={() => close()}>{$_("common.cancel")}</button>
    </div>
    {#if line && actions}
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
      <div class="sec" role="group" aria-label={$_("spk.fix.menu")} data-testid="spk-fix" onkeydown={arrows}>
        <b>{$_("spk.fix.menu")}</b>
        {#each shown as x (x.speakerKey)}
          <button type="button" class="btn sm opt" data-spk-item data-testid="spk-fix-to" data-speaker={x.speakerKey} disabled={busy} onclick={() => moveTo(x)}>{nameOf(x)}</button>
        {/each}
        <button type="button" class="btn sm opt" data-spk-item data-testid="spk-fix-new" disabled={busy} onclick={moveToNew}>{$_("spk.fix.new")}</button>
        <label class="chkrow"><input type="checkbox" class="chk" data-testid="spk-fix-following" bind:checked={following} />{$_("spk.fix.following")}</label>
        {#if edited}<button type="button" class="btn sm opt" data-spk-item data-testid="spk-fix-restore" disabled={busy} onclick={restore}>{$_("spk.fix.restore")}</button>{/if}
      </div>
    {/if}
    {#if actions}
      <div class="sec" role="group" aria-label={$_("spk.merge.action")} data-testid="spk-merge">
        {#if !mergeFrom}
          {#if all.filter(x => !x.mergedIntoKey).length > 1}
            <button type="button" class="btn sm opt" data-testid="spk-merge-open" onclick={() => { mergeFrom = speaker; mergeInto = null; err = null; }}>{$_("spk.merge.action")}</button>
          {/if}
        {:else if !mergeInto}
          <b>{$_("spk.merge.pick", { values: { a: nameOf(mergeFrom) } })}</b>
          {#each targets as x (x.speakerKey)}
            <button type="button" class="btn sm opt" data-testid="spk-merge-to" data-speaker={x.speakerKey} onclick={() => (mergeInto = x)}>{nameOf(x)}</button>
          {/each}
          {#if targets.length === 0}<small class="hint">{$_("spk.merge.cycle")}</small>{/if}
          <button type="button" class="btn sm" onclick={() => (mergeFrom = null)}>{$_("common.cancel")}</button>
        {:else}
          <small data-testid="spk-merge-confirm">{$_("spk.merge.confirm", { values: { a: nameOf(mergeFrom), b: nameOf(mergeInto) } })}</small>
          <div class="rr">
            <button type="button" class="btn sm primary" data-testid="spk-merge-go" disabled={busy} onclick={() => run(() => actions!.merge(mergeFrom!.speakerKey, mergeInto!.speakerKey))}>{$_("spk.merge.yes")}</button>
            <button type="button" class="btn sm" onclick={() => (mergeInto = null)}>{$_("common.cancel")}</button>
          </div>
        {/if}
        {#each mergedIn as x (x.speakerKey)}
          <button type="button" class="btn sm opt" data-testid="spk-unmerge" data-speaker={x.speakerKey} disabled={busy} onclick={() => run(() => actions!.unmerge(x.speakerKey))}>{$_("spk.merge.undo")}: {nameOf(x)}</button>
        {/each}
      </div>
    {/if}
  </div>
{/if}

<style>
  .spk { --bg: #D1E6F1; --fg: #005B8E; --bd: #0066A1; display: inline-flex; align-items: center; gap: 5px; min-height: 18px; padding: 0 7px; border-radius: 9px; border: 1.5px solid transparent; background: var(--bg); color: var(--fg); font: inherit; font-size: 11px; font-weight: 700; cursor: pointer; }
  .spk .nm { font-weight: 600; max-width: 14ch; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .spk .gs, .spk .ed { font-weight: 700; }
  .spk.ol { background: transparent; border-color: var(--bd); }
  .spk:focus-visible { outline: 2px solid var(--rlt-acc); outline-offset: 2px; }
  /* Bang mau Okabe-Ito (thiet ke muc 3.1); chu/chip nen sang, do tuong phan >= 5,50:1. */
  .c0 { --bg: #D1E6F1; --fg: #005B8E; --bd: #0066A1; }
  .c1 { --bg: #FAEED1; --fg: #7C5600; --bd: #845B00; }
  .c2 { --bg: #D1EEE6; --fg: #00684C; --bd: #007052; }
  .c3 { --bg: #F7E2D1; --fg: #914000; --bd: #A34800; }
  .c4 { --bg: #F6E7EF; --fg: #7E4B68; --bd: #895270; }
  .c5 { --bg: #E1F2FB; --fg: #306582; --bd: #326886; }
  .c6 { --bg: #E5DEF4; --fg: #6041AB; --bd: #6D4AC2; }
  .c7, .cx { --bg: #E2E5E8; --fg: #4D5A66; --bd: #566573; }
  :global(:root[data-theme="dark"]) .c0 { --bg: #1B4760; --fg: #9EC9E2; --bd: #82B9D9; }
  :global(:root[data-theme="dark"]) .c1 { --bg: #73581D; --fg: #F9E8C2; --bd: #E8A50F; }
  :global(:root[data-theme="dark"]) .c2 { --bg: #1B5748; --fg: #A8DECF; --bd: #64C4AA; }
  :global(:root[data-theme="dark"]) .c3 { --bg: #6C3F1D; --fg: #F0C5A3; --bd: #E8A570; }
  :global(:root[data-theme="dark"]) .c4 { --bg: #69495C; --fg: #EFD4E3; --bd: #DBA1C1; }
  :global(:root[data-theme="dark"]) .c5 { --bg: #3C6075; --fg: #D6EDFA; --bd: #67BCEB; }
  :global(:root[data-theme="dark"]) .c6 { --bg: #453766; --fg: #C5B7E7; --bd: #B9A9E2; }
  :global(:root[data-theme="dark"]) .c7, :global(:root[data-theme="dark"]) .cx { --bg: #40464D; --fg: #BFC6CC; --bd: #ABB4BD; }
  @media (prefers-color-scheme: dark) {
    :global(:root:not([data-theme="light"])) .c0 { --bg: #1B4760; --fg: #9EC9E2; --bd: #82B9D9; }
    :global(:root:not([data-theme="light"])) .c1 { --bg: #73581D; --fg: #F9E8C2; --bd: #E8A50F; }
    :global(:root:not([data-theme="light"])) .c2 { --bg: #1B5748; --fg: #A8DECF; --bd: #64C4AA; }
    :global(:root:not([data-theme="light"])) .c3 { --bg: #6C3F1D; --fg: #F0C5A3; --bd: #E8A570; }
    :global(:root:not([data-theme="light"])) .c4 { --bg: #69495C; --fg: #EFD4E3; --bd: #DBA1C1; }
    :global(:root:not([data-theme="light"])) .c5 { --bg: #3C6075; --fg: #D6EDFA; --bd: #67BCEB; }
    :global(:root:not([data-theme="light"])) .c6 { --bg: #453766; --fg: #C5B7E7; --bd: #B9A9E2; }
    :global(:root:not([data-theme="light"])) .c7, :global(:root:not([data-theme="light"])) .cx { --bg: #40464D; --fg: #BFC6CC; --bd: #ABB4BD; }
  }
  .spkpop { position: fixed; z-index: 60; width: 288px; display: flex; flex-direction: column; gap: 8px; padding: 12px; border-radius: 10px; background: var(--rlt-card); color: var(--rlt-text); border: 1px solid var(--rlt-line); box-shadow: 0 8px 28px rgba(0, 0, 0, .28); }
  .spkpop .sec { display: flex; flex-direction: column; gap: 4px; padding-top: 8px; border-top: 1px solid var(--rlt-line); }
  .spkpop .opt { justify-content: flex-start; text-align: left; }
  .spkpop .chkrow { display: flex; align-items: flex-start; gap: 6px; font-size: 12px; }
  .spkpop {  max-height: 70vh; overflow-y: auto; }
  .spkpop .rr { display: flex; gap: 6px; flex-wrap: wrap; }
  .spkpop .bad { color: #B3261E; }
  :global(:root[data-theme="dark"]) .spkpop .bad { color: #FFB4AB; }
</style>
