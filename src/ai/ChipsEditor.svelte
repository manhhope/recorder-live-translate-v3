<script lang="ts">
  // Quan ly hanh dong nhanh (US-160..US-165): them, doi ten, sua prompt, xoa, sap xep, dat lai ve mac dinh, xem truoc.
  // Moi thao tac luu NGAY vao kho (khong cho nut "Luu" cua tab). Prompt khong chua khoa hay du lieu bi mat.
  import { onMount, tick } from "svelte";
  import { _, locale } from "svelte-i18n";
  import type { Locale } from "../i18n/format.ts";
  import Icon from "../lib/Icon.svelte";
  import * as api from "./api.ts";
  import type { Chip, ChipIssue, ChipPreview } from "./api.ts";
  import { chipErrKey, chipNameDup, localIssues } from "./chip-ui.ts";

  const uiLang = $derived(($locale as Locale) ?? "en"); // Rust hieu ca "vi" (bien %ui_lang% = Vietnamese; ten chip mac dinh vi dung tieng Anh)
  const nameOf = (c: Pick<Chip, "name" | "origin">) => api.chipLabel(c, k => $_(k));

  let chips = $state<Chip[]>([]);
  let latest = $state<string | null>(null);
  let loaded = $state(false);
  let loadErr = $state(false);
  let status = $state<string | null>(null);
  let error = $state<string | null>(null);

  // Ban nhap dang sua: `id` null = chip moi.
  let draft = $state<{ id: number | null; name: string; prompt: string; window: number } | null>(null);
  let useLatest = $state(false);
  let preview = $state<ChipPreview | null>(null);
  // Hop xac nhan dang mo (alertdialog): xoa/dat lai theo chip, khoi phuc 3 chip, hoac giai thich khi khoi phuc vuot gioi han.
  let confirm = $state<{ kind: "delete" | "reset" | "restore" | "blocked"; id?: number } | null>(null);
  let promptEl = $state<HTMLTextAreaElement | null>(null);
  let nameEl = $state<HTMLInputElement | null>(null);
  let varPick = $state("");
  let seq = 0;

  const full = $derived(chips.length >= api.CHIP_MAX);
  const hasWhatNow = $derived(chips.some(c => c.origin === "what_now"));
  // Chip khong phai 3 chip co san (tu tao, mau "What now"): giu nguyen khi khoi phuc va don xuong sau 3 chip co san.
  const ownCount = $derived(chips.filter(c => !c.origin || c.origin === "what_now").length);
  const restoreTotal = $derived(3 + ownCount);
  const canRestoreAll = $derived(restoreTotal <= api.CHIP_MAX);
  const editing = $derived(draft ? (chips.find(c => c.id === draft!.id) ?? null) : null);

  const issues = $derived.by<ChipIssue[]>(() => {
    if (!draft) return [];
    const own = localIssues(draft.name, draft.prompt, draft.window);
    if (!own.some(i => i.code === "name_empty" || i.code === "name_long") && chipNameDup(draft.name, draft.id, chips.map(c => ({ id: c.id, name: nameOf(c) }))))
      own.push({ code: "name_dup" });
    const remote = (preview?.issues ?? []).filter(i => i.code === "var_unknown" || i.code === "expanded");
    return [...own, ...remote];
  });
  const canSave = $derived(!!draft && issues.length === 0);

  function fail(e: unknown) { error = String(e); status = null; }
  function ok(key: string) { status = key; error = null; }

  async function reload() {
    try {
      const st = await api.chipsList();
      chips = st.chips; latest = st.latest_session_id; loaded = true; loadErr = false;
    } catch { loadErr = true; loaded = true; }
  }
  onMount(reload);

  async function runPreview() {
    if (!draft) { preview = null; return; }
    const my = ++seq;
    try {
      const p = await api.chipPreview(draft.prompt, Number(draft.window) || 0, useLatest && !!latest, uiLang);
      if (my === seq) preview = p;
    } catch { if (my === seq) preview = null; }
  }
  // Xem truoc cap nhat khi ban nhap, khung thoi gian hoac nguon du lieu doi (khong goi mang, chi doc kho cuc bo).
  $effect(() => { if (draft) { void draft.prompt; void draft.window; void useLatest; void uiLang; void runPreview(); } });

  async function startEdit(c: Chip) {
    confirm = null; status = null; error = null;
    draft = { id: c.id, name: nameOf(c), prompt: c.prompt, window: c.window_minutes };
    await tick(); nameEl?.focus();
  }
  async function startNew() {
    if (full) return;
    confirm = null; status = null; error = null;
    draft = { id: null, name: "", prompt: "", window: 0 };
    await tick(); nameEl?.focus();
  }
  function cancel() { draft = null; preview = null; }

  async function save() {
    if (!draft || !canSave) return;
    try {
      const saved = await api.chipSave({ id: draft.id, name: draft.name, prompt: draft.prompt, window_minutes: Number(draft.window) || 0 }, uiLang);
      await reload();
      ok("set.ai.chip.saved");
      draft = null; preview = null;
      await tick();
      document.querySelector<HTMLElement>(`[data-chip-edit="${saved.id}"]`)?.focus();
    } catch (e) { fail(e); }
  }
  async function addTemplate() {
    try { await api.chipAddTemplate("what_now", uiLang); await reload(); ok("set.ai.chip.added"); } catch (e) { fail(e); }
  }
  async function move(c: Chip, d: -1 | 1) {
    try { chips = await api.chipMove(c.id, d); status = null; error = null; await tick(); document.querySelector<HTMLElement>(`[data-chip-move="${c.id}:${d}"]`)?.focus(); } catch (e) { fail(e); }
  }
  async function remove(c: Chip) {
    try {
      await api.chipDelete(c.id);
      confirm = null; if (draft?.id === c.id) cancel();
      await reload(); ok("set.ai.chip.deleted");
    } catch (e) { fail(e); }
  }
  // Hop xac nhan: focus o nut Huy, Esc = huy (AC-160.5, AC-165.3).
  async function ask(c: { kind: "delete" | "reset" | "restore" | "blocked"; id?: number }) {
    confirm = c; await tick();
    document.querySelector<HTMLElement>("[data-chip-confirm] [data-chip-cancel]")?.focus();
  }
  async function closeConfirm(back?: string) {
    confirm = null; await tick();
    if (back) document.querySelector<HTMLElement>(back)?.focus();
  }
  function onConfirmKey(e: KeyboardEvent, back: string) {
    if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); void closeConfirm(back); }
  }
  async function reset(c: Chip) {
    confirm = null;
    try {
      await api.chipReset(c.id); await reload(); ok("set.ai.chip.reset_done");
      const fresh = chips.find(x => x.id === c.id); if (fresh && draft?.id === c.id) await startEdit(fresh);
    } catch (e) { fail(e); }
  }
  async function restoreAll() {
    confirm = null;
    try { await api.chipsRestoreDefaults(); await reload(); ok("set.ai.chip.restored"); } catch (e) { fail(e); }
  }
  async function insertVar() {
    if (!draft || !varPick) return;
    const tok = `%${varPick}%`;
    const el = promptEl;
    const a = el?.selectionStart ?? draft.prompt.length, b = el?.selectionEnd ?? a;
    draft.prompt = draft.prompt.slice(0, a) + tok + draft.prompt.slice(b);
    varPick = "";
    await tick();
    el?.focus(); el?.setSelectionRange(a + tok.length, a + tok.length);
  }
  const issueText = (i: ChipIssue) => $_(chipErrKey(i.code), { values: { names: (i.names ?? []).map(n => `%${n}%`).join(", "), hint: i.hint ? `%${i.hint}%` : "", n: i.n ?? 0, max: api.CHIP_EXPANDED_MAX } });
</script>

<div class="card" data-testid="chips-editor">
  <h4>{$_("set.ai.chips.title")}</h4>
  <p class="hint">{$_("set.ai.chips.hint")}</p>

  {#if !loaded}
    <p class="hint" role="status">{$_("common.loading")}</p>
  {:else if loadErr}
    <p class="hint" role="alert">{$_("set.ai.chips.load_err")}</p>
    <button type="button" class="btn sm" onclick={reload}>{$_("common.retry")}</button>
  {:else}
    <div class="top">
      <span class="cntc" data-testid="chip-count">{$_("set.ai.chips.count", { values: { n: chips.length, max: api.CHIP_MAX } })}</span>
      <div class="acts">
        <button type="button" class="btn sm" data-testid="chip-add" disabled={full} onclick={startNew}><Icon name="plus" />{$_("set.ai.chips.add")}</button>
        <button type="button" class="btn sm" data-testid="chip-add-template" disabled={full || hasWhatNow} onclick={addTemplate}>{$_("set.ai.chips.add_template")}</button>
        <button type="button" class="btn sm" data-testid="chip-restore" aria-haspopup="dialog" onclick={() => ask({ kind: canRestoreAll ? "restore" : "blocked" })}><Icon name="refresh" />{$_("set.ai.chips.restore")}</button>
      </div>
    </div>
    {#if confirm?.kind === "restore" || confirm?.kind === "blocked"}
      {@const blocked = confirm.kind === "blocked"}
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
      <div class="dlg top-dlg" role="alertdialog" tabindex="-1" aria-label={$_(blocked ? "set.ai.chips.restore_blocked_title" : "set.ai.chips.restore_title")} data-chip-confirm data-testid={blocked ? "chip-restore-blocked" : "chip-restore-confirm"} onkeydown={e => onConfirmKey(e, '[data-testid="chip-restore"]')}>
        <p>{#if blocked}{$_("set.ai.chips.restore_blocked_body", { values: { total: restoreTotal, max: api.CHIP_MAX, over: restoreTotal - api.CHIP_MAX } })}{:else}{$_("set.ai.chips.restore_body", { values: { n: ownCount } })}{/if}</p>
        <div class="acts">
          {#if !blocked}<button type="button" class="btn sm primary" data-testid="chip-restore-ok" onclick={restoreAll}>{$_("set.ai.chips.restore_ok")}</button>{/if}
          <button type="button" class="btn sm" data-chip-cancel data-testid="chip-confirm-cancel" onclick={() => closeConfirm('[data-testid="chip-restore"]')}>{$_(blocked ? "common.close" : "common.cancel")}</button>
        </div>
      </div>
    {/if}
    {#if full}<p class="hint" data-testid="chip-full">{$_("set.ai.chips.full", { values: { max: api.CHIP_MAX } })}</p>{/if}

    {#if chips.length === 0}
      <p class="hint" data-testid="chip-empty">{$_("set.ai.chips.empty")}</p>
    {/if}

    <ol class="rows" aria-label={$_("set.ai.chips.title")}>
      {#each chips as c, i (c.id)}
        <li class="row" data-testid="chip-row">
          <span class="nm" data-testid="chip-name">{nameOf(c)}</span>
          {#if c.window_minutes > 0}<span class="tp">{$_("set.ai.chip.window_tag", { values: { n: c.window_minutes } })}</span>{/if}
          <span class="sp"></span>
          <button type="button" class="qb up" data-chip-move="{c.id}:-1" aria-label={$_("set.ai.chip.up", { values: { name: nameOf(c) } })} title={$_("set.ai.chip.up", { values: { name: nameOf(c) } })} disabled={i === 0} onclick={() => move(c, -1)}><Icon name="chev" /></button>
          <button type="button" class="qb down" data-chip-move="{c.id}:1" aria-label={$_("set.ai.chip.down", { values: { name: nameOf(c) } })} title={$_("set.ai.chip.down", { values: { name: nameOf(c) } })} disabled={i === chips.length - 1} onclick={() => move(c, 1)}><Icon name="chev" /></button>
          <button type="button" class="btn sm" data-chip-edit={c.id} aria-label={$_("set.ai.chip.edit", { values: { name: nameOf(c) } })} onclick={() => startEdit(c)}><Icon name="edit" />{$_("set.ai.chip.edit_btn")}</button>
          <button type="button" class="btn sm destr" data-chip-del={c.id} aria-label={$_("set.ai.chip.delete", { values: { name: nameOf(c) } })} aria-haspopup="dialog" onclick={() => ask({ kind: "delete", id: c.id })}><Icon name="trash" /></button>
        </li>
        {#if confirm?.kind === "delete" && confirm.id === c.id}
          <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
          <li class="dlg" role="alertdialog" tabindex="-1" aria-label={$_("set.ai.chip.delete_title", { values: { name: nameOf(c) } })} data-chip-confirm data-testid="chip-delete-confirm" onkeydown={e => onConfirmKey(e, `[data-chip-del="${c.id}"]`)}>
            <p>{$_("set.ai.chip.delete_body", { values: { name: nameOf(c) } })}</p>
            <div class="acts">
              <button type="button" class="btn sm destr" data-testid="chip-delete-ok" onclick={() => remove(c)}>{$_("common.delete")}</button>
              <button type="button" class="btn sm" data-chip-cancel data-testid="chip-confirm-cancel" onclick={() => closeConfirm(`[data-chip-del="${c.id}"]`)}>{$_("common.cancel")}</button>
            </div>
          </li>
        {/if}
      {/each}
    </ol>

    {#if draft}
      <div class="ed" role="group" aria-label={$_(draft.id === null ? "set.ai.chip.new" : "set.ai.chip.editing")} data-testid="chip-form">
        <label class="lab2" for="chip-name-in">{$_("set.ai.chip.name")}</label>
        <input id="chip-name-in" class="in" bind:this={nameEl} maxlength={api.CHIP_NAME_MAX + 8} autocomplete="off" bind:value={draft.name} />
        <div class="cnt">{[...draft.name.trim()].length} / {api.CHIP_NAME_MAX}</div>

        <label class="lab2" for="chip-prompt-in">{$_("set.ai.chip.prompt")}</label>
        <textarea id="chip-prompt-in" class="ta" rows="5" bind:this={promptEl} bind:value={draft.prompt}></textarea>
        <div class="cnt" data-testid="chip-prompt-count">{[...draft.prompt.trim()].length} / {api.CHIP_PROMPT_MAX}</div>
        <p class="hint" data-testid="chip-prompt-note">{$_("set.ai.chip.prompt.note")}</p>
        <p class="hint warn" data-testid="chip-warn-secret">{$_("set.ai.chip.warn.secret")}</p>

        <div class="line">
          <label class="lab2" for="chip-var">{$_("set.ai.chip.insert_var")}</label>
          <select id="chip-var" class="in sel" bind:value={varPick} onchange={insertVar} data-testid="chip-var">
            <option value="">{$_("set.ai.chip.pick_var")}</option>
            {#each api.CHIP_VARS as v (v)}<option value={v}>%{v}%</option>{/each}
          </select>
        </div>

        <div class="line">
          <label class="lab2" for="chip-window">{$_("set.ai.chip.window")}</label>
          <input id="chip-window" class="in num" type="number" min="0" max={api.CHIP_WINDOW_MAX} bind:value={draft.window} />
          <span class="hint">{$_("set.ai.chip.window_hint")}</span>
        </div>

        <div class="pv" data-testid="chip-preview">
          <div class="line">
            <b>{$_("set.ai.chip.preview")}</b>
            <label class="rd"><input type="radio" name="chip-pv-src" checked={!useLatest} onchange={() => (useLatest = false)} />{$_("set.ai.chip.pv_sample")}</label>
            <label class="rd"><input type="radio" name="chip-pv-src" checked={useLatest} disabled={!latest} onchange={() => (useLatest = true)} />{$_("set.ai.chip.pv_latest")}</label>
          </div>
          <div class="pvt" aria-live="polite">{#if preview}{#each preview.segments as sg}<span class="sg {sg.kind}">{sg.text}</span>{/each}{/if}</div>
          {#if preview}<div class="cnt" data-testid="chip-pv-len">{$_("set.ai.chip.pv_len", { values: { n: preview.len, max: api.CHIP_EXPANDED_MAX } })}</div>{/if}
        </div>

        {#if issues.length}
          <ul class="errs" role="alert" data-testid="chip-issues">
            {#each issues as i (i.code)}<li data-code={i.code}>{issueText(i)}</li>{/each}
          </ul>
        {/if}

        <div class="acts">
          <button type="button" class="btn sm primary" data-testid="chip-save" disabled={!canSave} onclick={save}>{$_("ai.settings.save")}</button>
          <button type="button" class="btn sm" onclick={cancel}>{$_("common.cancel")}</button>
          {#if editing?.can_reset}<button type="button" class="btn sm ghost" data-testid="chip-reset" aria-haspopup="dialog" onclick={() => ask({ kind: "reset", id: editing!.id })}>{$_("set.ai.chip.reset")}</button>{/if}
        </div>
        {#if confirm?.kind === "reset" && editing && confirm.id === editing.id}
          <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
          <div class="dlg in-form" role="alertdialog" tabindex="-1" aria-label={$_("set.ai.chip.reset_title", { values: { name: nameOf(editing) } })} data-chip-confirm data-testid="chip-reset-confirm" onkeydown={e => onConfirmKey(e, '[data-testid="chip-reset"]')}>
            <p>{$_("set.ai.chip.reset_body", { values: { name: nameOf(editing) } })}</p>
            <div class="acts">
              <button type="button" class="btn sm destr" data-testid="chip-reset-ok" onclick={() => reset(editing!)}>{$_("set.ai.chip.reset_ok")}</button>
              <button type="button" class="btn sm" data-chip-cancel data-testid="chip-confirm-cancel" onclick={() => closeConfirm('[data-testid="chip-reset"]')}>{$_("common.cancel")}</button>
            </div>
          </div>
        {/if}
      </div>
    {/if}

    {#if status}<p class="hint" role="status" data-testid="chip-status">{$_(status)}</p>{/if}
    {#if error}<p class="hint err" role="alert" data-testid="chip-error">{$_(chipErrKey(error.replace(/^chip_/, "")))}</p>{/if}
  {/if}
</div>

<style>
  .top { display: flex; align-items: center; justify-content: space-between; gap: 8px; flex-wrap: wrap; margin: 6px 0; }
  .cntc { font: 600 12px var(--rlt-font); color: var(--rlt-text2); }
  .acts { display: flex; gap: 6px; flex-wrap: wrap; align-items: center; }
  .rows { list-style: none; margin: 4px 0 8px; padding: 6px; border: 1px solid var(--rlt-line); border-radius: var(--rlt-rc); background: var(--rlt-card); }
  .row { display: flex; align-items: center; gap: 6px; min-height: 34px; padding: 0 4px 0 8px; border-radius: var(--rlt-rb); }
  .row:hover { background: var(--rlt-ctl); }
  .nm { overflow-wrap: anywhere; }
  .sp { flex: 1; }
  .tp { font: 600 10px var(--rlt-font); padding: 1px 7px; border-radius: 99px; border: 1px solid var(--rlt-line); color: var(--rlt-text2); white-space: nowrap; }
  .qb { flex: none; width: 28px; height: 28px; padding: 0; border: 0; border-radius: 50%; background: transparent; color: var(--rlt-text2); display: grid; place-items: center; cursor: pointer; }
  .qb:hover:not(:disabled) { color: var(--rlt-acc); background: var(--rlt-card); }
  .qb:disabled { opacity: .35; cursor: default; }
  .qb :global(.i) { width: 18px; height: 18px; }
  .qb.up :global(.i) { transform: rotate(-90deg); }
  .qb.down :global(.i) { transform: rotate(90deg); }
  .destr { color: var(--rlt-rec); }
  .dlg { list-style: none; margin: 2px 8px 6px; padding: 8px 10px; border: 1px solid var(--rlt-rec); border-radius: var(--rlt-rb); }
  .dlg p { margin: 0 0 6px; }
  .dlg.top-dlg, .dlg.in-form { display: block; margin: 6px 0; }
  .warn { color: var(--rlt-rec); }
  .ed { border: 1px solid var(--rlt-line); border-radius: var(--rlt-rc); padding: 10px; margin-top: 8px; display: flex; flex-direction: column; gap: 4px; }
  .lab2 { font: 600 12px var(--rlt-font); color: var(--rlt-text2); margin-top: 6px; }
  .in { border: 1px solid var(--rlt-line); border-radius: var(--rlt-rb); background: var(--rlt-card); color: var(--rlt-text); padding: 6px 8px; font-size: var(--rlt-fs); font-family: inherit; }
  .in.num { width: 90px; }
  .in.sel { min-width: 180px; }
  .line { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .pv { margin-top: 6px; padding: 8px; border: 1px dashed var(--rlt-line); border-radius: var(--rlt-rb); }
  .pvt { white-space: pre-wrap; overflow-wrap: anywhere; font-size: 12px; max-height: 180px; overflow: auto; margin-top: 4px; }
  .sg.value { background: var(--rlt-sel); border-radius: 3px; }
  .sg.default { background: var(--rlt-sel); border-radius: 3px; font-style: italic; }
  .sg.unknown { color: var(--rlt-rec); text-decoration: underline wavy; }
  .rd { display: inline-flex; align-items: center; gap: 4px; font-size: 12px; }
  .errs { margin: 6px 0 0; padding-left: 18px; color: var(--rlt-rec); font-size: 12px; }
  .err { color: var(--rlt-rec); }
</style>
