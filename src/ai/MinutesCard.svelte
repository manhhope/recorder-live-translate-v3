<script lang="ts">
  // Bien ban hop (N-2: US-120 den US-128), nam trong cua so Hoi AI o cho cua the Tom tat. Moi chu cua mo hinh va cua nguoi
  // dung hien bang van ban thuan ({...} cua Svelte, tuc textContent), KHONG chen HTML tho (AC-121.8). Nha cung cap va hop
  // thoai dong y do AskAiPopup quan ly; viec mo, sua, luu, doi mau va xuat chay cuc bo, khong can mang (AC-128.1).
  import { onDestroy, onMount } from "svelte";
  import { _ } from "svelte-i18n";
  import { formatNumber } from "../i18n/format.ts";
  import { rememberDir } from "../lib/export-dir.ts";
  import { speakersList } from "../lib/api.ts";
  import * as api from "./api.ts";
  import * as sm from "./summary.ts";
  import * as mn from "./minutes.ts";
  import type { Provider } from "./api.ts";
  import { javisErrKey, javisSettingsErrKey } from "./javis-ui.ts";
  import type { MinutesGate, MinutesProvider } from "./minutes-gate.ts";
  import type { SummaryPlan, SummaryProgress, TargetLang } from "./summary.ts";

  // `canRun`, `notice`, `runWith` do AskAiPopup tinh (minutes-gate.ts): `runWith` la nguon thuc su goi ("javis" khi o chon la Javis).
  let { sessionId, provider, runWith, lang, canRun, notice = null, onBack }: {
    sessionId: string; provider: Provider | null; runWith: MinutesProvider | null; lang: TargetLang; canRun: boolean; notice?: MinutesGate["notice"]; onBack: () => void;
  } = $props();

  let loading = $state(true);
  let langs = $state<string[]>([]);
  let docLang = $state<TargetLang>("en");
  let mo = $state<mn.MinutesOut | null>(null);
  let h = $state<mn.History | null>(null);
  let saveState = $state<"idle" | "saving" | "saved" | "error">("idle");
  let plan = $state<SummaryPlan | null>(null);
  let planErr = $state<string | null>(null);
  let busy = $state<"" | "draft" | "translate">("");
  let progress = $state<SummaryProgress | null>(null);
  let errCode = $state<string | null>(null);
  let cancelled = $state(false);
  let confirm = $state<null | "regen" | "ai" | "prev">(null);
  let open = $state<Record<string, mn.SourceLine[] | "gone">>({});
  let limitMsg = $state<{ kind: "item" | "summary"; key: string } | null>(null);

  // Xuat
  let expOpen = $state(false);
  let prefs = $state(mn.loadMinPrefs(localStorage));
  let attach = $state(false);
  let labelPick = $state<TargetLang | null>(null);
  const labelLang = $derived<TargetLang>(labelPick ?? lang);
  let preview = $state<string | null>(null);
  let expBusy = $state(false);
  let expErr = $state<string | null>(null);
  let expDone = $state<string | null>(null);
  // N-3: phien co nhan nguoi noi => nhac kiem ten truoc khi chia se (AC-N3-08.4).
  let spkCount = $state(0);

  const doc = $derived(h?.present ?? null);
  const num = (n: number) => formatNumber(n, lang);
  const auto = mn.autosaver(d => mn.minutesSave(sessionId, docLang, d), s => (saveState = s));
  const noticeTexts = $derived((plan ? sm.cutNotices(plan) : []).map(n => ({ key: n.key, text: $_(n.key, { values: { total: num(n.values.total ?? 0), cap: num(n.values.cap ?? 0), n: n.values.n ?? 0 } }) })));
  const estimateText = $derived(plan ? $_("sum.estimate", { values: { chars: num(plan.sent_chars), calls: plan.calls, chunks: plan.chunks } }) : "");
  const progressText = $derived(progress ? $_(sm.progressKey(progress.stage), { values: { i: progress.index, n: progress.total } }) : "");
  const unreviewed = $derived(doc ? mn.unreviewedCount(doc) : 0);
  const otherLang = $derived(sm.translateTarget(docLang));
  const langName = (l: string) => $_(l === "pt-PT" ? "lang.pt" : "lang.en");
  // Loi cua Javis (ma `javis_*` va vai ma chung nhu "het han cho") co cau rieng; ma khac (vd `consent_required`, `minutes_parse`) dung bang chung.
  const jvErrKey = (c: string) => javisErrKey(c) ?? (c.startsWith("javis_") ? javisSettingsErrKey(c) : null);
  const errText = (c: string) => $_(mn.minErrKey(c) ?? (runWith === "javis" ? jvErrKey(c) : null) ?? api.errKey(c, provider));
  const args = (): mn.ExportArgs => ({ template: prefs.template, format: prefs.format, footer: prefs.footer, content: prefs.content, attachTranscript: attach, withSpeakers: prefs.withSpeakers, labelLang });

  async function loadPlan() {
    planErr = null;
    try { plan = await sm.summaryPlan(sessionId, false); } catch (e) { plan = null; planErr = String(e); }
  }
  async function load(l: string) {
    const m = await mn.minutesGet(sessionId, l);
    if (m) setMinutes(m);
    return m;
  }
  function setMinutes(m: mn.MinutesOut) {
    mo = m; docLang = m.lang; h = mn.newHistory(m.doc); open = {}; confirm = null; preview = null; expDone = null;
    if (!langs.includes(m.lang)) langs = [...langs, m.lang];
  }
  function apply(next: mn.MinutesDoc) {
    if (!h || next === h.present) return;
    h = mn.commit(h, next); auto.schedule(next);
  }
  function step(kind: "undo" | "redo") {
    if (!h) return;
    h = kind === "undo" ? mn.undo(h) : mn.redo(h);
    auto.schedule(h.present);
  }
  /** Cap nhat tu mot lan go; vuot gioi han thi khong doi doc va bao (AC-121.7), khong cat im lang. */
  function edit(key: string, kind: "item" | "summary", text: string, next: () => mn.MinutesDoc) {
    if (mn.tooLong(text, kind === "item" ? "item" : "summary")) { limitMsg = { kind, key }; return; }
    limitMsg = null; apply(next());
  }
  const limitText = (key: string) => (limitMsg?.key === key ? $_("min.err.toolong", { values: { max: num(mn.maxChars(limitMsg.kind)) } }) : "");

  async function flush() { await auto.flush(); return saveState !== "error"; }
  async function goBack() { if (await flush()) onBack(); }

  async function runDraft() {
    if (busy || !canRun) return;
    if (mo && confirm === null) { confirm = "regen"; return; }
    confirm = null;
    if (!(await flush())) return;
    busy = "draft"; errCode = null; cancelled = false; progress = null;
    try {
      const out = await mn.draftMinutes(sessionId, lang, runWith, p => (progress = p));
      if (out.status === "completed" && out.minutes) setMinutes(out.minutes);
      else if (out.status === "cancelled") cancelled = true;
      else errCode = out.errorCode ?? "minutes_parse";
    } catch (e) { errCode = mn.errCode(e); }
    finally { busy = ""; progress = null; }
  }
  async function blank() {
    errCode = null;
    try { setMinutes(await mn.minutesBlank(sessionId, lang)); } catch (e) { errCode = mn.errCode(e); }
  }
  async function restore(kind: "ai" | "prev") {
    if (confirm !== kind) { confirm = kind; return; }
    confirm = null; errCode = null;
    if (!(await flush())) return;
    try { setMinutes(await (kind === "ai" ? mn.minutesRestoreAi : mn.minutesRestorePrev)(sessionId, docLang)); }
    catch (e) { errCode = mn.errCode(e); }
  }
  async function translate() {
    if (busy || !canRun || !mo) return;
    if (!(await flush())) return;
    busy = "translate"; errCode = null; cancelled = false;
    try { setMinutes(await mn.translateMinutes(sessionId, docLang, runWith)); }
    catch (e) { const c = mn.errCode(e); if (c === "provider_cancelled") cancelled = true; else errCode = c; }
    finally { busy = ""; }
  }
  // Mau tab cua WAI-ARIA: mui ten trai/phai (vong lai), Home/End; chi tab dang chon nam trong thu tu Tab; chon ngay khi chuyen.
  function tabKey(e: KeyboardEvent) {
    const n = langs.length, i = Math.max(0, langs.indexOf(docLang));
    const to = e.key === "ArrowRight" ? (i + 1) % n : e.key === "ArrowLeft" ? (i - 1 + n) % n : e.key === "Home" ? 0 : e.key === "End" ? n - 1 : -1;
    if (to < 0) return;
    e.preventDefault();
    const l = langs[to];
    void switchLang(l).then(() => { if (docLang === l) document.getElementById(`min-tab-${l}`)?.focus(); });
  }
  async function switchLang(l: string) {
    if (l === docLang || !(await flush())) return;
    await load(l);
  }
  async function toggleRef(key: string, ref: string) {
    if (open[key]) { const { [key]: _x, ...rest } = open; open = rest; return; }
    try { const r = await mn.minutesSources(sessionId, [ref]); open = { ...open, [key]: r.length ? r : "gone" }; }
    catch { open = { ...open, [key]: "gone" }; }
  }

  async function showPreview() {
    expErr = null;
    if (preview !== null) { preview = null; return; }
    if (!(await flush())) return;
    try { preview = await mn.minutesPreview(sessionId, docLang, args()); } catch (e) { expErr = mn.errCode(e); }
  }
  async function doExport() {
    if (expBusy) return;
    expBusy = true; expErr = null; expDone = null;
    try {
      if (!(await flush())) return;
      mn.saveMinPrefs(localStorage, prefs);
      const out = await mn.minutesExport(sessionId, docLang, args(), prefs.dir);
      if (out) { expDone = out.path; prefs = { ...prefs, dir: rememberDir(prefs.dir, out.path) }; mn.saveMinPrefs(localStorage, prefs); }
    } catch (e) { expErr = mn.errCode(e); }
    finally { expBusy = false; }
  }
  const cancel = () => { void api.cancelAsk(); };
  const keyMove = (e: KeyboardEvent, s: mn.Section, id: number) => {
    if (!e.altKey || (e.key !== "ArrowUp" && e.key !== "ArrowDown")) return;
    e.preventDefault(); apply(mn.moveItem(doc!, s, id, e.key === "ArrowUp" ? -1 : 1));
  };

  onMount(async () => {
    speakersList(sessionId).then(r => (spkCount = r.length)).catch(() => {});
    try {
      langs = await mn.minutesLangs(sessionId);
      const first = langs.includes(lang) ? lang : langs[0];
      if (first) await load(first); else await loadPlan();
    } catch (e) { errCode = mn.errCode(e); }
    finally { loading = false; }
  });
  onDestroy(() => { void auto.flush(); });
</script>

<section class="min" aria-label={$_("min.title")} data-testid="min-card">
  <header class="hd">
    <b>{$_("min.title")}</b>
    <span class="ind" role="status" aria-live="polite" data-testid="min-save-state">
      {#if saveState === "saving"}{$_("min.saving")}{:else if saveState === "saved"}{$_("min.saved")}{/if}
    </span>
    <button type="button" class="btn sm ghost" onclick={goBack} disabled={!!busy}>{$_("sum.back")}</button>
  </header>

  {#if saveState === "error"}<div class="err" role="alert" data-testid="min-save-err">{$_("min.err.save")}</div>{/if}
  {#if spkCount > 0}<p class="hint" role="note" data-testid="min-spk-warn">{$_("spk.minutes.warn")}</p>{/if}
  {#if mo?.speakersStale && !busy}
    <div class="conf" role="status" data-testid="min-spk-stale">
      <span>{$_("spk.minutes.stale")}</span>
      <button type="button" class="btn sm" disabled={!canRun} onclick={runDraft} data-testid="min-spk-regen">{$_("spk.minutes.regen")}</button>
    </div>
  {/if}
  {#if !canRun && !busy}<p class="hint" data-testid="min-offline">{$_(notice === "javis_setup" ? "min.draft.javis_none" : notice === "noconsent" ? "min.draft.noconsent" : "min.draft.nokey")}</p>{/if}

  {#if loading}
    <p class="hint">{$_("common.loading")}</p>
  {:else}
    <div class="acts">
      {#if busy}
        <button type="button" class="btn sm danger" onclick={cancel}>{$_("common.cancel")}</button>
        {#if progress}<span class="hint" role="status">{progressText}</span>{/if}
      {:else}
        <button type="button" class="btn sm primary" disabled={!canRun || (!mo && !plan)} onclick={runDraft} data-testid="min-draft">{$_(mo ? "min.draft.regen" : "min.draft.create")}</button>
        {#if !mo}<button type="button" class="btn sm" onclick={blank} data-testid="min-blank">{$_("min.draft.blank")}</button>{/if}
      {/if}
    </div>

    {#if !mo}
      {#if planErr}<div class="err" role="alert">{planErr === "invalid_input" ? $_("min.err.nosession") : $_("sum.planerr")}</div>
      {:else if plan}
        <p class="hint" data-testid="min-estimate">{estimateText}</p>
        {#each noticeTexts as n (n.key)}<p class="warn" role="status">{n.text}</p>{/each}
      {/if}
    {/if}
    {#if confirm === "regen"}
      <div class="conf" role="alertdialog" aria-label={$_("min.draft.regen")} data-testid="min-confirm">
        <span>{$_("min.regen.confirm")}</span>
        <button type="button" class="btn sm primary" onclick={runDraft}>{$_("min.draft.regen")}</button>
        <button type="button" class="btn sm ghost" onclick={() => (confirm = null)}>{$_("common.cancel")}</button>
      </div>
    {/if}
    {#if errCode}<div class="err" role="alert" data-testid="min-err">{errText(errCode)}</div>{/if}
    {#if cancelled}<div class="hint" role="status">{$_("sum.cancelled")}</div>{/if}
  {/if}

  {#if doc && mo}
    {#if langs.length > 1}
      <div class="tabs" role="tablist" aria-label={$_("min.export.lang")}>
        {#each langs as l (l)}<button type="button" role="tab" id={`min-tab-${l}`} class="btn sm" class:primary={l === docLang} aria-selected={l === docLang} aria-controls="min-panel" tabindex={l === docLang ? 0 : -1} onkeydown={tabKey} onclick={() => switchLang(l)}>{langName(l)}</button>{/each}
      </div>
    {/if}
    <div class="panel" id="min-panel" role={langs.length > 1 ? "tabpanel" : undefined} aria-labelledby={langs.length > 1 ? `min-tab-${docLang}` : undefined} data-testid="min-panel">
    {#if mo.hasAi}<p class="hint draft" data-testid="min-draft-label">{$_("min.draft.label")}</p>{/if}
    {#if doc.translated}<p class="hint" data-testid="min-translated">{$_("min.translate.label")}</p>{/if}
    <p class="hint"><b>{$_("min.section.info")}</b> {langName(docLang)}{mo.provider ? ` · ${mo.provider}` : ""}</p>
    {#if doc.removed_count > 0}<p class="warn" role="status" data-testid="min-removed-count">{$_("min.check.count", { values: { n: doc.removed_count } })}</p>{/if}

    <div class="tools">
      <button type="button" class="btn sm" onclick={() => step("undo")} disabled={!h || !mn.canUndo(h)}>{$_("min.undo")}</button>
      <button type="button" class="btn sm" onclick={() => step("redo")} disabled={!h || !mn.canRedo(h)}>{$_("min.redo")}</button>
      {#if mo.hasAi}<button type="button" class="btn sm ghost" onclick={() => restore("ai")} disabled={!!busy}>{$_("min.restore.ai")}</button>{/if}
      {#if mo.hasPrev}<button type="button" class="btn sm ghost" onclick={() => restore("prev")} disabled={!!busy}>{$_("min.restore.prev")}</button>{/if}
    </div>
    {#if confirm === "ai" || confirm === "prev"}
      {@const kind = confirm}
      <div class="conf" role="alertdialog" aria-label={$_(kind === "ai" ? "min.restore.ai" : "min.restore.prev")} data-testid="min-confirm">
        <span>{$_(kind === "ai" ? "min.restore.confirm" : "min.restore.prevconfirm")}</span>
        <button type="button" class="btn sm primary" onclick={() => restore(kind)}>{$_(kind === "ai" ? "min.restore.ai" : "min.restore.prev")}</button>
        <button type="button" class="btn sm ghost" onclick={() => (confirm = null)}>{$_("common.cancel")}</button>
      </div>
    {/if}

    {#snippet textBlock(which: "summary" | "notes", title: string)}
      {@const b = doc![which]}
      <div class="sec" class:off={b.excluded}>
        <div class="row">
          <h4 id={`min-h-${which}`}>{title}</h4>
          <span class="tag" data-testid={`min-origin-${which}`}>{$_(mn.originKey(b.origin))}</span>
          <button type="button" class="btn sm ghost" aria-pressed={b.excluded} onclick={() => apply(mn.toggleExclude(doc!, { block: which }))}>{$_(b.excluded ? "min.item.include" : "min.item.exclude")}</button>
        </div>
        <textarea rows="4" aria-labelledby={`min-h-${which}`} value={b.text} data-testid={`min-${which}`}
          oninput={e => edit(which, "summary", e.currentTarget.value, () => mn.setBlock(doc!, which, e.currentTarget.value))}></textarea>
        {#if limitMsg?.key === which}<div class="err" role="alert">{limitText(which)}</div>{/if}
      </div>
    {/snippet}

    {#snippet refs(s: mn.Section, id: number, list: string[])}
      <div class="refs">
        {#if list.length === 0}<span class="hint" data-testid="min-nosource">{$_("min.source.none")}</span>{/if}
        {#each list as r (r)}
          {@const k = `${s}-${id}-${r}`}
          <button type="button" class="btn sm ghost mono" aria-expanded={!!open[k]} aria-label={`${$_("min.source.show")} ${r}`} onclick={() => toggleRef(k, r)} data-testid="min-ref">{r}</button>
          <button type="button" class="btn sm ghost" aria-label={$_("min.ref.remove", { values: { time: r } })} title={$_("min.ref.remove", { values: { time: r } })} onclick={() => apply(mn.removeRef(doc!, s, id, r))}>×</button>
          {#if open[k]}
            <div class="src" data-testid="min-src">
              <b>{$_("min.source.title")}</b>
              {#if open[k] === "gone"}<span>{$_("min.source.gone")}</span>
              {:else}{#each open[k] as l (l.clock + l.source)}
                <div><span class="mono">{$_("min.source.at", { values: { time: l.clock } })}</span> <span>{l.source}</span>{#if l.translation}<br /><span class="hint">{l.translation}</span>{/if}</div>
              {/each}{/if}
            </div>
          {/if}
        {/each}
      </div>
    {/snippet}

    {#snippet itemTools(s: mn.Section, id: number, i: number, n: number, excluded: boolean, origin: mn.Origin)}
      <span class="tag">{$_(mn.originKey(origin))}</span>
      <button type="button" class="btn sm ghost" aria-label={$_("min.item.up")} title={$_("min.item.up")} disabled={i === 0} onclick={() => apply(mn.moveItem(doc!, s, id, -1))}>↑</button>
      <button type="button" class="btn sm ghost" aria-label={$_("min.item.down")} title={$_("min.item.down")} disabled={i === n - 1} onclick={() => apply(mn.moveItem(doc!, s, id, 1))}>↓</button>
      <button type="button" class="btn sm ghost" aria-pressed={excluded} onclick={() => apply(mn.toggleExclude(doc!, { section: s, id }))}>{$_(excluded ? "min.item.include" : "min.item.exclude")}</button>
      <button type="button" class="btn sm ghost" onclick={() => apply(mn.removeItem(doc!, s, id))}>{$_("min.item.remove")}</button>
    {/snippet}

    {@render textBlock("summary", $_("min.section.summary"))}

    <div class="sec">
      <h4>{$_("min.section.points")}</h4>
      {#each doc.points as p, i (p.id)}
        <div class="item" class:off={p.excluded} data-testid="min-point">
          <textarea rows="2" aria-label={$_("min.section.points")} value={p.text} onkeydown={e => keyMove(e, "points", p.id)}
            oninput={e => edit(`p${p.id}`, "item", e.currentTarget.value, () => mn.setPointText(doc!, p.id, e.currentTarget.value))}></textarea>
          {#if limitMsg?.key === `p${p.id}`}<div class="err" role="alert">{limitText(`p${p.id}`)}</div>{/if}
          <div class="row">{@render itemTools("points", p.id, i, doc.points.length, p.excluded, p.origin)}</div>
          {@render refs("points", p.id, p.refs)}
        </div>
      {/each}
      <button type="button" class="btn sm" disabled={doc.points.length >= mn.MAX_ITEMS} onclick={() => apply(mn.addItem(doc!, "points"))}>{$_("min.item.add")}</button>
    </div>

    <div class="sec">
      <h4>{$_("min.section.actions")}</h4>
      {#each doc.actions as a, i (a.id)}
        <div class="item" class:off={a.excluded} data-testid="min-action">
          <label class="f"><span>{$_("min.col.task")}</span>
            <textarea rows="2" value={a.task} onkeydown={e => keyMove(e, "actions", a.id)}
              oninput={e => edit(`a${a.id}`, "item", e.currentTarget.value, () => mn.setActionText(doc!, a.id, e.currentTarget.value))}></textarea></label>
          {#if limitMsg?.key === `a${a.id}`}<div class="err" role="alert">{limitText(`a${a.id}`)}</div>{/if}
          <div class="row">
            {#each ["owner", "due"] as const as f (f)}
              {@const st = mn.valueState(a, f)}
              <label class="f"><span>{$_(f === "owner" ? "min.col.owner" : "min.col.due")}</span>
                <input type="text" value={a[f] ?? ""} placeholder={$_(f === "owner" ? "min.empty.owner" : "min.empty.due")} data-testid={`min-${f}`}
                  oninput={e => edit(`a${a.id}${f}`, "item", e.currentTarget.value, () => mn.setActionField(doc!, a.id, f, e.currentTarget.value))} />
                {#if st === "ai"}<span class="hint ok">{$_("min.check.ok")}</span>{/if}
                {#if st === "removed"}<span class="hint warnt" data-testid="min-removed">{$_("min.check.removed", { values: { value: (f === "owner" ? a.removed_owner : a.removed_due) ?? "" } })}</span>{/if}
              </label>
            {/each}
          </div>
          <div class="row">{@render itemTools("actions", a.id, i, doc.actions.length, a.excluded, a.origin)}</div>
          {@render refs("actions", a.id, a.refs)}
        </div>
      {/each}
      <button type="button" class="btn sm" disabled={doc.actions.length >= mn.MAX_ITEMS} onclick={() => apply(mn.addItem(doc!, "actions"))}>{$_("min.item.add")}</button>
    </div>

    {@render textBlock("notes", $_("min.section.notes"))}

    <div class="tools">
      <button type="button" class="btn sm" disabled={!canRun || !!busy} onclick={translate} data-testid="min-translate">{$_("min.translate.go")} ({langName(otherLang)})</button>
      <button type="button" class="btn sm primary" aria-expanded={expOpen} onclick={() => (expOpen = !expOpen)} data-testid="min-export-open">{$_("exp.open")}</button>
    </div>

    {#if expOpen}
      <div class="sec exp" role="group" aria-label={$_("min.export.title")} data-testid="min-export">
        <h4>{$_("min.export.title")}</h4>
        <label class="f"><span>{$_("min.export.template")}</span>
          <select bind:value={prefs.template} onchange={() => (preview = null)}>{#each mn.TEMPLATES as t (t)}<option value={t}>{$_(mn.templateKey(t))}</option>{/each}</select></label>
        <label class="f"><span>{$_("min.export.format")}</span>
          <select bind:value={prefs.format}>{#each mn.FORMATS as f (f)}<option value={f}>{$_(`min.export.fmt.${f}`)}</option>{/each}</select></label>
        <label class="f"><span>{$_("min.export.lang")}</span>
          <select value={labelLang} onchange={e => { labelPick = e.currentTarget.value as TargetLang; preview = null; }}>{#each ["en", "pt-PT"] as l (l)}<option value={l}>{langName(l)}</option>{/each}</select></label>
        {#if prefs.template === "cited" || attach}
          <label class="f"><span>{$_("exp.content")}</span>
            <select bind:value={prefs.content} onchange={() => (preview = null)}>{#each mn.CONTENTS as c (c)}<option value={c}>{$_(`exp.content.${c}`)}</option>{/each}</select></label>
        {/if}
        <label class="opt"><input type="checkbox" bind:checked={attach} onchange={() => (preview = null)} />{$_("min.export.appendix")}</label>
        {#if attach}<label class="opt"><input type="checkbox" bind:checked={prefs.withSpeakers} />{$_("exp.speakers")}</label>{/if}
        <label class="opt"><input type="checkbox" bind:checked={prefs.footer} onchange={() => (preview = null)} />{$_("min.export.footer")}</label>
        {#if unreviewed > 0}<p class="hint" role="status" data-testid="min-unreviewed">{$_("min.export.unreviewed", { values: { n: unreviewed } })}</p>{/if}
        <div class="acts">
          <button type="button" class="btn sm" onclick={showPreview} disabled={expBusy}>{$_("min.export.preview")}</button>
          <button type="button" class="btn sm primary" onclick={doExport} disabled={expBusy} data-testid="min-export-go">{$_("min.export.go")}</button>
        </div>
        {#if preview !== null}<pre class="prev" data-testid="min-preview">{preview}</pre>{/if}
        {#if expDone}<p class="hint ok" role="status" data-testid="min-export-done">{$_("min.export.done", { values: { path: expDone } })}</p>{/if}
        {#if expErr}<div class="err" role="alert" data-testid="min-export-err">{$_(expErr === "min_export_failed" || expErr === "export_failed" ? "min.err.export" : (mn.minErrKey(expErr) ?? "min.err.export"))}</div>{/if}
      </div>
    {/if}
    </div>
  {/if}
</section>

<style>
  .min{display:flex;flex-direction:column;gap:8px;flex:1;overflow:auto;min-height:0}
  .panel{display:flex;flex-direction:column;gap:8px}
  .hd{display:flex;justify-content:space-between;align-items:center;gap:8px}
  .ind{flex:1;text-align:right;font-size:12px;color:var(--rlt-text2)}
  .acts,.tools,.tabs,.row,.refs{display:flex;gap:6px;align-items:center;flex-wrap:wrap}
  .sec{border:1px solid var(--rlt-line);border-radius:var(--rlt-rb);padding:8px 10px;display:flex;flex-direction:column;gap:6px}
  .sec h4{margin:0;flex:1}
  .item{border-top:1px solid var(--rlt-line);padding-top:6px;display:flex;flex-direction:column;gap:4px}
  .off{opacity:.55}
  textarea,input[type=text],select{width:100%;box-sizing:border-box;font:inherit}
  textarea{resize:vertical;overflow-wrap:anywhere}
  .f{display:flex;flex-direction:column;gap:2px;font-size:12px;flex:1;min-width:140px}
  .opt{display:flex;gap:6px;align-items:center;font-size:var(--rlt-fs)}
  .tag{font-size:11px;border:1px solid var(--rlt-line);border-radius:10px;padding:0 6px;color:var(--rlt-text2)}
  .warn,.conf{margin:0;padding:6px 8px;border:1px solid var(--rlt-warn);border-radius:var(--rlt-rb);font-size:12px}
  .conf{display:flex;gap:8px;align-items:center;flex-wrap:wrap}
  .err{color:var(--rlt-rec);font-size:12px}
  .hint.ok{color:var(--rlt-text2)}
  .warnt{color:var(--rlt-warn)}
  .draft{font-weight:600}
  .mono{font-variant-numeric:tabular-nums}
  .src{flex-basis:100%;border-left:3px solid var(--rlt-line);padding-left:8px;font-size:12px;overflow-wrap:anywhere}
  .prev{white-space:pre-wrap;overflow-wrap:anywhere;max-height:260px;overflow:auto;margin:0;font-size:12px}
</style>
