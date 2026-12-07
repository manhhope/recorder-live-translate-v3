<script lang="ts">
  // Tab "Thuat ngu" (N-7): thuat ngu theo pham vi (Chung / du an), sua duoc, ghim, chuyen len, nhap/xuat CSV v2, xem truoc gui Soniox.
  import { onMount } from "svelte";
  import { _ } from "../i18n/index.ts";
  import Icon from "../lib/Icon.svelte";
  import * as api from "../lib/api.ts";
  import type { PreviewOut, ProjectRow, ScopedTerm, TermKind } from "../lib/api.ts";
  import { csvFileName, csvSummary, MAX_PINNED, pinsLeft, scopeArg } from "../lib/glossary-ui.ts";
  import { DEFAULT_DST, DEFAULT_SRC, LANGS } from "../lib/langs.ts";

  const KINDS: [TermKind, string][] = [["term", "n7.term.kind.term"], ["person", "n7.term.kind.person"], ["organization", "n7.term.kind.org"], ["product", "n7.term.kind.product"]];

  let projects = $state<ProjectRow[]>([]);
  let pick = $state<"global" | number>("global"); // pham vi dang xem
  let terms = $state<ScopedTerm[]>([]);
  let loading = $state(true);
  let src = $state("");
  let dst = $state("");
  let keep = $state(false);
  let kind = $state<TermKind>("term");
  let pinned = $state(false);
  let srcLang = $state(DEFAULT_SRC);
  let dstLang = $state(DEFAULT_DST);
  let err = $state<string | null>(null);
  let note = $state<string | null>(null);
  let confirmDel = $state<number | null>(null);
  let fileEl = $state<HTMLInputElement | null>(null);
  let edit = $state<{ id: number; src: string; dst: string; keep: boolean; kind: TermKind; pinned: boolean } | null>(null);
  let newName = $state("");
  let newNote = $state("");
  let renaming = $state<{ name: string; note: string } | null>(null);
  let projDel = $state<{ terms: number; meetings: number } | null>(null);
  let preview = $state<PreviewOut | null>(null);
  let promoAsk = $state<{ id: number; to: "global" | number } | null>(null);

  const errKey = (c: string) => api.errKeyOf(c, k => $_(k) !== k);
  const project = $derived(typeof pick === "number" ? (projects.find(p => p.id === pick) ?? null) : null);
  const pinnedCount = $derived(terms.filter(t => t.pinned).length);
  const scope = () => scopeArg(pick);
  const bad = (e: unknown) => { err = api.errCode(e); };

  async function loadProjects() { try { projects = await api.glossaryProjects(); } catch (e) { bad(e); } }
  async function load() {
    loading = true;
    try { terms = await api.glossaryTerms(scope()); } catch (e) { bad(e); }
    loading = false;
  }
  onMount(async () => { await loadProjects(); await load(); });
  async function choose(p: "global" | number) { pick = p; edit = null; renaming = null; projDel = null; preview = null; err = null; note = null; await load(); }

  async function add() {
    err = null; note = null;
    if (!src.trim()) { note = $_("set.gl.needtext"); return; }
    if (!keep && !dst.trim()) { note = $_("set.gl.need.tr"); return; }
    try {
      await api.glossaryAddIn(scope(), { termSource: src.trim(), termTarget: keep ? null : dst.trim(), keepOriginal: keep, kind, pinned, sourceLang: srcLang, targetLang: dstLang });
      src = ""; dst = ""; keep = false; pinned = false; kind = "term"; note = $_("set.gl.added");
      await load(); await loadProjects();
    } catch (e) { bad(e); }
  }
  async function remove(id: number) {
    err = null; note = null;
    try { await api.glossaryDelete(id); confirmDel = null; await load(); await loadProjects(); } catch (e) { bad(e); }
  }
  function startEdit(t: ScopedTerm) { edit = { id: t.id, src: t.termSource, dst: t.termTarget ?? "", keep: t.keepOriginal, kind: t.kind, pinned: t.pinned }; err = null; note = null; }
  async function saveEdit() {
    if (!edit) return;
    err = null;
    try {
      await api.glossaryEdit(edit.id, { termSource: edit.src.trim(), termTarget: edit.keep ? null : edit.dst.trim(), keepOriginal: edit.keep, kind: edit.kind, pinned: edit.pinned });
      edit = null; await load();
    } catch (e) { bad(e); }
  }

  // Chuyen len: tu du an len Chung, hoac tu Chung len mot du an. Trung nguon thi hoi giu cu hay thay.
  async function promote(id: number, to: "global" | number, onConflict: "ask" | "keep" | "replace") {
    err = null; note = null;
    try {
      const r = await api.glossaryPromote(id, scopeArg(to), onConflict);
      if (r.status === "exists" && onConflict === "ask") { promoAsk = { id, to }; return; }
      promoAsk = null;
      note = $_(r.status === "replaced" ? "n7.term.replaced" : "n7.term.promoted");
      await loadProjects();
    } catch (e) { bad(e); }
  }

  async function createProject() {
    err = null; note = null;
    try {
      const id = await api.glossaryProjectCreate(newName, newNote.trim() || null);
      newName = ""; newNote = ""; await loadProjects(); await choose(id); note = $_("n7.project.created");
    } catch (e) { bad(e); }
  }
  async function saveRename() {
    if (!project || !renaming) return;
    err = null;
    try { await api.glossaryProjectUpdate(project.id, renaming.name, renaming.note.trim() || null); renaming = null; await loadProjects(); } catch (e) { bad(e); }
  }
  async function setFlags(useGlobal: boolean, sendToSoniox: boolean, sendToAi: boolean) {
    if (!project) return;
    err = null;
    try { await api.glossaryProjectFlags(project.id, useGlobal, sendToSoniox, sendToAi); await loadProjects(); } catch (e) { bad(e); }
  }
  async function askDeleteProject() {
    if (!project) return;
    try { projDel = await api.glossaryProjectImpact(project.id); } catch (e) { bad(e); }
  }
  async function deleteProject() {
    if (!project) return;
    try { await api.glossaryProjectDelete(project.id); projDel = null; await loadProjects(); await choose("global"); } catch (e) { bad(e); }
  }

  async function showPreview() {
    err = null;
    try {
      preview = await api.glossaryPreview({ targetLang: dstLang, listenLangs: [], projectId: typeof pick === "number" ? pick : null });
    } catch (e) { bad(e); }
  }

  async function onFile(e: Event & { currentTarget: HTMLInputElement }) {
    const f = e.currentTarget.files?.[0];
    e.currentTarget.value = "";
    if (!f) return;
    err = null; note = null;
    try {
      const s = csvSummary(await api.glossaryImportCsvIn(scope(), await f.text(), srcLang, dstLang));
      note = $_("n7.csv.done", { values: { n: s.imported, d: s.duplicates, i: s.invalid } })
        + (s.invalid ? " " + $_("n7.csv.invalid.lines", { values: { list: s.invalidList } }) : "")
        + (s.duplicates ? " " + $_("n7.csv.duplicate.lines", { values: { list: s.duplicateList } }) : "");
      await load(); await loadProjects();
    } catch (er) { bad(er); }
  }
  async function exportCsv() {
    err = null; note = null;
    try {
      const csv = await api.glossaryExportCsv(scope());
      const a = document.createElement("a");
      a.href = URL.createObjectURL(new Blob([csv], { type: "text/csv;charset=utf-8" }));
      a.download = csvFileName(project?.name ?? "global");
      a.click();
      URL.revokeObjectURL(a.href);
    } catch (e) { bad(e); }
  }
  const kindLabel = (k: TermKind) => $_(KINDS.find(x => x[0] === k)?.[1] ?? "n7.term.kind.term");
</script>

<h3>{$_("set.tab.glossary")}</h3>

<div class="card">
  <div class="rw">
    <b>{$_("n7.project.pick")}</b>
    <div class="rr">
      <select class="sel" aria-label={$_("n7.project.pick")} value={pick} onchange={e => { const v = e.currentTarget.value; void choose(v === "global" ? "global" : Number(v)); }}>
        <option value="global">{$_("n7.scope.global")}</option>
        {#each projects as p (p.id)}<option value={p.id}>{p.name} ({p.termCount})</option>{/each}
      </select>
    </div>
  </div>
  {#if project}
    {#if renaming}
      <div class="rw"><b>{$_("n7.project.name")}</b><div class="rr"><label class="fld"><input aria-label={$_("n7.project.name")} maxlength="80" bind:value={renaming.name} /></label></div></div>
      <div class="rw"><b>{$_("n7.project.note")}</b><div class="rr"><label class="fld"><input aria-label={$_("n7.project.note")} maxlength="500" bind:value={renaming.note} /></label></div></div>
      <div class="tl2"><button type="button" class="btn sm primary" onclick={saveRename}>{$_("n7.term.edit.save")}</button>
        <button type="button" class="btn sm" onclick={() => (renaming = null)}>{$_("common.cancel")}</button></div>
    {:else}
      {#if project.note}<div class="hint">{project.note}</div>{/if}
      <div class="tl2">
        <button type="button" class="btn sm" onclick={() => (renaming = { name: project.name, note: project.note ?? "" })}><Icon name="edit" />{$_("n7.project.edit")}</button>
        {#if projDel}
          <span class="hint" role="alert" style="margin:0">{$_("n7.project.delete.confirm", { values: { terms: projDel.terms, meetings: projDel.meetings } })}</span>
          <button type="button" class="btn sm stop" onclick={deleteProject}>{$_("set.gl.delete.confirm")}</button>
          <button type="button" class="btn sm" onclick={() => (projDel = null)}>{$_("common.cancel")}</button>
        {:else}
          <button type="button" class="btn sm" onclick={askDeleteProject}><Icon name="trash" />{$_("n7.project.delete")}</button>
        {/if}
      </div>
    {/if}
    <div class="rw"><b>{$_("n7.project.useglobal")}</b>
      <div class="rr"><input type="checkbox" class="chk" role="switch" aria-label={$_("n7.project.useglobal")} checked={project.useGlobal} onchange={e => setFlags(e.currentTarget.checked, project.sendToSoniox, project.sendToAi)} /></div></div>
    <div class="rw"><b>{$_("n7.privacy.soniox.toggle")}</b>
      <div class="rr"><input type="checkbox" class="chk" role="switch" aria-label={$_("n7.privacy.soniox.toggle")} checked={project.sendToSoniox} onchange={e => setFlags(project.useGlobal, e.currentTarget.checked, project.sendToAi)} /></div></div>
    <div class="rw"><b>{$_("n7.privacy.ai.toggle")}</b>
      <div class="rr"><input type="checkbox" class="chk" role="switch" aria-label={$_("n7.privacy.ai.toggle")} checked={project.sendToAi} onchange={e => setFlags(project.useGlobal, project.sendToSoniox, e.currentTarget.checked)} /></div></div>
    <div class="hint"><Icon name="shield" /> {$_("n7.privacy.soniox")}</div>
  {/if}
  <div class="rw">
    <b>{$_("n7.project.new")}</b>
    <div class="rr">
      <label class="fld"><input aria-label={$_("n7.project.name")} placeholder={$_("n7.project.name")} maxlength="80" bind:value={newName} /></label>
      <button type="button" class="btn sm" disabled={!newName.trim()} onclick={createProject}><Icon name="plus" />{$_("n7.project.new")}</button>
    </div>
  </div>
</div>

<div class="card">
  <h4>{$_("set.gl.add")}</h4>
  <div class="rw">
    <b>{$_("set.gl.srclang")}</b>
    <div class="rr">
      <select class="sel" aria-label={$_("set.gl.srclang")} bind:value={srcLang}>{#each LANGS as l (l.code)}<option value={l.code}>{$_(l.key)}</option>{/each}</select>
      <select class="sel" aria-label={$_("set.gl.dstlang")} bind:value={dstLang}>{#each LANGS as l (l.code)}<option value={l.code}>{$_(l.key)}</option>{/each}</select>
    </div>
  </div>
  <div class="rw"><b>{$_("set.gl.source")}</b><div class="rr"><label class="fld"><input aria-label={$_("set.gl.source")} maxlength="200" bind:value={src} /></label></div></div>
  <div class="rw"><b>{$_("set.gl.target")}</b><div class="rr"><label class="fld"><input aria-label={$_("set.gl.target")} maxlength="200" disabled={keep} bind:value={dst} /></label></div></div>
  <div class="rw"><b>{$_("set.gl.keep")}</b><div class="rr"><input type="checkbox" class="chk" role="switch" aria-label={$_("set.gl.keep")} bind:checked={keep} /></div></div>
  <div class="rw"><b>{$_("n7.term.kind")}</b>
    <div class="rr"><select class="sel" aria-label={$_("n7.term.kind")} bind:value={kind}>{#each KINDS as [k, key] (k)}<option value={k}>{$_(key)}</option>{/each}</select></div></div>
  <div class="rw"><div><b>{$_("n7.term.pin")}</b><small>{$_("n7.term.pin.hint")}</small></div>
    <div class="rr"><input type="checkbox" class="chk" role="switch" aria-label={$_("n7.term.pin")} disabled={pinsLeft(pinnedCount) === 0} bind:checked={pinned} /></div></div>
  <div class="tl2" style="margin-top:8px">
    <button type="button" class="btn sm primary" onclick={add}><Icon name="plus" />{$_("set.gl.save")}</button>
    <button type="button" class="btn sm" onclick={() => fileEl?.click()}><Icon name="upload" />{$_("n7.csv.import")}</button>
    <button type="button" class="btn sm" onclick={exportCsv}><Icon name="download" />{$_("n7.csv.export")}</button>
    <button type="button" class="btn sm" onclick={showPreview}><Icon name="eye" />{$_("n7.preview.open")}</button>
    <input bind:this={fileEl} type="file" accept=".csv,text/csv" hidden aria-label={$_("n7.csv.import")} onchange={onFile} />
  </div>
  <div class="hint">{$_("n7.csv.warn")}</div>
  {#if note}<div class="hint" role="status">{note}</div>{/if}
  {#if err}<div class="hint" role="alert"><span class="bd rec"><Icon name="warn" />{$_(errKey(err))}</span></div>{/if}
  {#if preview}
    <div class="hint" role="status">
      <b>{$_("n7.preview.counts", { values: { sent: preview.sent, skipped: preview.skipped } })}</b><br />
      {$_("n7.preview.scopes", { values: { g: preview.global, p: preview.project, m: preview.meeting } })}
      {#if preview.conflicts.length}<br />{$_("n7.preview.conflicts", { values: { n: preview.conflicts.length } })}{/if}
      <button type="button" class="btn sm" onclick={() => (preview = null)}>{$_("n7.preview.close")}</button>
    </div>
  {/if}
  <div class="hint">{$_("n7.next.note")}. {$_("n7.cost.note")}</div>
</div>

<div class="card">
  <h4>{$_("nav.glossary")} <small>{$_("n7.term.pinned.count", { values: { n: pinnedCount, max: MAX_PINNED } })}</small></h4>
  {#if loading}
    <div class="empty" style="padding:24px"><Icon name="refresh" /><span>{$_("common.loading")}</span></div>
  {:else if terms.length}
    {#each terms as t (t.id)}
      {#if edit?.id === t.id}
        <div class="rw">
          <div class="rr">
            <label class="fld"><input aria-label={$_("set.gl.source")} maxlength="200" bind:value={edit.src} /></label>
            <label class="fld"><input aria-label={$_("set.gl.target")} maxlength="200" disabled={edit.keep} bind:value={edit.dst} /></label>
            <label class="hint" style="margin:0"><input type="checkbox" class="chk" bind:checked={edit.keep} /> {$_("set.gl.keep")}</label>
            <select class="sel" aria-label={$_("n7.term.kind")} bind:value={edit.kind}>{#each KINDS as [k, key] (k)}<option value={k}>{$_(key)}</option>{/each}</select>
            <label class="hint" style="margin:0"><input type="checkbox" class="chk" bind:checked={edit.pinned} /> {$_("n7.term.pin")}</label>
            <button type="button" class="btn sm primary" onclick={saveEdit}>{$_("n7.term.edit.save")}</button>
            <button type="button" class="btn sm" onclick={() => (edit = null)}>{$_("common.cancel")}</button>
          </div>
        </div>
      {:else}
        <div class="rw">
          <div><b>{#if t.pinned}<Icon name="star" /> {/if}{t.termSource}</b><small>{t.keepOriginal ? $_("set.gl.keeporig") : (t.termTarget ?? "")} {"·"} {t.sourceLang} {"→"} {t.targetLang} {"·"} {kindLabel(t.kind)}</small></div>
          <div class="rr">
            <button type="button" class="btn sm" aria-label={$_("set.gl.edit")} onclick={() => startEdit(t)}><Icon name="edit" />{$_("set.gl.edit")}</button>
            {#if typeof pick === "number"}
              <button type="button" class="btn sm" onclick={() => promote(t.id, "global", "ask")}><Icon name="upload" />{$_("n7.term.promote.global")}</button>
            {:else if projects.length}
              <select class="sel" aria-label={$_("n7.term.promote.project")} value="" onchange={e => { const v = e.currentTarget.value; e.currentTarget.value = ""; if (v) void promote(t.id, Number(v), "ask"); }}>
                <option value="">{$_("n7.term.promote.project")}</option>
                {#each projects as p (p.id)}<option value={p.id}>{p.name}</option>{/each}
              </select>
            {/if}
            {#if confirmDel === t.id}
              <button type="button" class="btn sm stop" onclick={() => remove(t.id)}>{$_("set.gl.delete.confirm")}</button>
              <button type="button" class="btn sm" onclick={() => (confirmDel = null)}>{$_("common.cancel")}</button>
            {:else}
              <button type="button" class="btn sm icon" aria-label={$_("common.delete")} title={$_("common.delete")} onclick={() => (confirmDel = t.id)}><Icon name="trash" /></button>
            {/if}
          </div>
        </div>
        {#if promoAsk?.id === t.id}
          <div class="hint" role="alert">{$_("n7.term.promote.ask")}
            <button type="button" class="btn sm" onclick={() => promoAsk && promote(promoAsk.id, promoAsk.to, "keep")}>{$_("n7.term.replace.old")}</button>
            <button type="button" class="btn sm" onclick={() => promoAsk && promote(promoAsk.id, promoAsk.to, "replace")}>{$_("n7.term.replace.new")}</button>
          </div>
        {/if}
      {/if}
    {/each}
  {:else}
    <div class="empty" style="padding:24px"><Icon name="list" /><b>{$_("set.gl.empty")}</b><span>{$_("set.gl.empty.hint")}</span></div>
  {/if}
</div>
