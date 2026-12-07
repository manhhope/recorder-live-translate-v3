<script lang="ts">
  import { onMount } from "svelte";
  import { _, formatDate, currentLocale, locale } from "../i18n/index.ts";
  import type { Locale } from "../i18n/format.ts";
  import Icon from "../lib/Icon.svelte";
  import TermContext from "../lib/TermContext.svelte";
  import SpeakerChip from "../lib/SpeakerChip.svelte";
  import SpeakerUndoBar from "../lib/SpeakerUndoBar.svelte";
  import { makeSpeakerActions } from "../lib/speaker-actions.svelte.ts";
  import { lineMark } from "../lib/speakers.ts";
  import ExportDialog from "../lib/ExportDialog.svelte";
  import { DEFAULT_DST } from "../lib/langs.ts";
  import { app, fmtClock } from "../lib/app.svelte.ts";
  import * as api from "../lib/api.ts";
  import { minutesLangs } from "../ai/minutes.ts";
  import { loadShareSpeakerNames } from "../lib/drive-prefs.ts";
  import { sessionSubline, linesLabel } from "../lib/session-meta.ts";
  import type { SessionRow, SessionDetail, SearchOut } from "../lib/api.ts";
  import { linesToText, matchPercent } from "../lib/glossary-ui.ts";

  let rows = $state<SessionRow[]>([]);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let notice = $state<string | null>(null);
  let q = $state("");
  let hits = $state<SearchOut | null>(null);
  let detail = $state<SessionDetail | null>(null);
  let caps = $state<api.CaptureRow[]>([]);
  let drive = $state<api.DriveOut | null>(null);
  let renaming = $state<string | null>(null);
  let confirmDel = $state<string | null>(null);
  // Cua so Hoi AI noi (ADR-22) uu tien phien dang xem o day; roi man hinh thi tra ve null.
  $effect(() => { app.viewingSession = detail?.session.sessionId ?? null; return () => { app.viewingSession = null; }; });
  let exportOpen = $state(false);
  // N-2: phien da co bien ban thi nut "Tom tat" doi nhan thanh "Bien ban" va mo bien ban da luu (AC-127.1).
  let hasMinutes = $state(false);
  $effect(() => {
    const id = detail?.session.sessionId;
    if (!id) { hasMinutes = false; return; }
    const check = () => { void minutesLangs(id).then(l => { if (detail?.session.sessionId === id) hasMinutes = l.length > 0; }).catch(() => { hasMinutes = false; }); };
    check();
    window.addEventListener("focus", check);
    return () => window.removeEventListener("focus", check);
  });
  // N-7: du an cua phien va bao cao "Kiem tra thuat ngu" (uoc luong, khong phai cam ket).
  let projects = $state<api.ProjectRow[]>([]);
  let sesProject = $state<number | null>(null);
  let check = $state<api.CheckRowOut[] | null>(null);
  let checkLines = $state<{ termId: number; lines: api.CheckLineOut[] } | null>(null);
  let copied = $state(false);

  const loc = $derived(($locale as Locale) ?? currentLocale());
  const errKey = (c: string) => api.errKeyOf(c, k => $_(k) !== k);
  const linesLbl = (n: number) => linesLabel(n, (k, v) => $_(k, { values: v }));
  const driveLbl = (st: string) => { const k = api.driveKeyOf(st); return $_(k) === k ? $_("ses.drive.unknown") : $_(k); };
  const dur = (ms: number | null) => (ms == null ? "--:--:--" : fmtClock(Math.floor(ms / 1000)));
  const when = (iso: string) => formatDate(Date.parse(iso), loc, { day: "2-digit", month: "2-digit" });
  const subline = (s: SessionRow) =>
    sessionSubline(`${meta(s)} · ${linesLbl(s.lines)}`, s.attachedImages, (k, v) => $_(k, { values: v }));
  const meta = (s: SessionRow) => [when(s.startedAt), dur(s.durationMs), s.targetLang].join(" · ");
  const BADGE: Record<string, { cls: string; icon: string; key: string }> = {
    completed: { cls: "ok", icon: "check", key: "ses.saved" },
    recording: { cls: "warn", icon: "refresh", key: "ses.recording" },
    error: { cls: "rec", icon: "warn", key: "ses.saveerr" },
  };
  const badge = (s: SessionRow) => BADGE[s.status] ?? BADGE.completed;

  async function load() {
    loading = true; error = null;
    try { rows = await api.sessionsList(); } catch (e) { error = api.errCode(e); }
    loading = false;
  }
  onMount(load);

  // Thong bao "Saved to ... .docx" / nhap DB chi la tin nhat thoi: tu an sau NOTICE_MS; huy hen gio khi doi man (effect cleanup).
  const NOTICE_MS = 6000;
  $effect(() => {
    if (!notice) return;
    const t = setTimeout(() => (notice = null), NOTICE_MS);
    return () => clearTimeout(t);
  });

  let searchSeq = 0;
  $effect(() => {
    const term = q.trim();
    const my = ++searchSeq;
    if (!term) { hits = null; return; }
    api.recordsSearch(term).then(r => { if (my === searchSeq) hits = r; }).catch(e => { if (my === searchSeq) error = api.errCode(e); });
  });

  async function open(id: string) {
    error = null; notice = null; drive = null; exportOpen = false; check = null; checkLines = null; copied = false;
    try { detail = await api.sessionGet(id); } catch (e) { error = api.errCode(e); }
    try { [projects, sesProject] = await Promise.all([api.glossaryProjects(), api.sessionGetProject(id)]); } catch { projects = []; sesProject = null; }
    caps = [];
    try { caps = await api.sessionCaptures(id); } catch { /* chi tiet van hien du khi khong doc duoc anh */ }
  }
  async function guard(fn: () => Promise<void>) {
    error = null;
    try { await fn(); } catch (e) { error = api.errCode(e); }
  }
  const onExported = (out: api.ExportOut) => {
    exportOpen = false; error = null;
    notice = $_("exp.saved", { values: { path: out.path } });
    if (out.missingImages > 0) notice += " " + $_("err.exportimagemissing", { values: { n: out.missingImages } });
  };
  const attach = (c: api.CaptureRow) => guard(async () => {
    if (!detail) return;
    try { await api.sessionCaptureAttach(detail.session.sessionId, c.screenCaptureId, !c.isAttached); }
    catch { throw "attach_failed"; }
    caps = await api.sessionCaptures(detail.session.sessionId);
    // So anh o dong phu (chi tiet + danh sach) theo kip theo so anh dang dinh kem.
    const n = caps.filter(x => x.isAttached).length;
    detail.session.attachedImages = n;
    const r = rows.find(x => x.sessionId === detail?.session.sessionId);
    if (r) r.attachedImages = n;
  });
  const spkOf = (key: string | null | undefined) => (key ? detail?.speakers?.find(x => x.speakerKey === key) : undefined);
  const renameSpeaker = async (key: string, name: string) => {
    if (!detail) return;
    await api.speakerRename(detail.session.sessionId, key, name); // loi (trung ten...) quay lai hop doi ten, khong len banner
    detail = await api.sessionGet(detail.session.sessionId);
  };
  const refreshDetail = async () => { if (detail) detail = await api.sessionGet(detail.session.sessionId); };
  const spkActions = makeSpeakerActions(() => detail?.session.sessionId ?? null, refreshDetail);
  const star = (lineId: number) => guard(async () => {
    if (!detail) return;
    await api.highlightToggle(detail.session.sessionId, lineId);
    detail = await api.sessionGet(detail.session.sessionId);
  });
  const setProject = (v: string) => guard(async () => {
    if (!detail) return;
    const id = v ? Number(v) : null;
    await api.sessionSetProject(detail.session.sessionId, id);
    sesProject = id;
  });
  const runCheck = () => guard(async () => { if (detail) { check = await api.glossaryCheck(detail.session.sessionId); checkLines = null; copied = false; } });
  const showLines = (termId: number) => guard(async () => {
    if (detail) { checkLines = { termId, lines: await api.glossaryCheckLines(detail.session.sessionId, termId) }; copied = false; }
  });
  const copyLines = async () => {
    if (!checkLines) return;
    try { await navigator.clipboard.writeText(linesToText(checkLines.lines)); copied = true; } catch { /* sao chep that bai thi nguoi dung van doc duoc danh sach */ }
  };
  const sync = () => guard(async () => { if (detail) drive = await api.driveSync(detail.session.sessionId, loadShareSpeakerNames()); });
  const rename = (id: string, title: string) => guard(async () => {
    await api.sessionRename(id, title.trim()); renaming = null;
    await load();
    if (detail?.session.sessionId === id) detail = await api.sessionGet(id);
  });
  const remove = (id: string) => guard(async () => {
    await api.sessionDelete(id); confirmDel = null;
    if (detail?.session.sessionId === id) detail = null;
    await load();
  });
  const importNet = () => guard(async () => {
    const r = await api.importDotnetPick();
    if (r) { notice = $_("ses.import.done", { values: { n: r.totalRows } }); await load(); }
  });
</script>

{#if detail}
  {@const d = detail}
  <div class="tool">
    <div class="tl">
      <button type="button" class="btn" onclick={() => { detail = null; notice = null; void load(); }}><Icon name="arrow" />{$_("ses.back")}</button>
      <b>{d.session.title}</b>
    </div>
    <div class="tr2">
      <button type="button" class="btn sm" aria-expanded={exportOpen} onclick={() => (exportOpen = !exportOpen)}><Icon name="download" />{$_("exp.open")}</button>
      <button type="button" class="btn sm" onclick={() => void api.askAiOpen(d.session.sessionId, true).catch(() => {})}><Icon name="list" />{$_(hasMinutes ? "min.open" : "ses.summarize")}</button>
      <button type="button" class="btn sm" onclick={runCheck}><Icon name="check" />{$_("n7.check.open")}</button>
      <button type="button" class="btn sm" onclick={sync}><Icon name="refresh" />{$_("ses.drive.sync")}</button>
    </div>
  </div>
  <div class="hint" style="padding:0 18px">
    <label>{$_("n7.project.of.session")}
      <select class="sel" aria-label={$_("n7.project.of.session")} value={sesProject ?? ""} disabled={d.session.status === "recording"} onchange={e => setProject(e.currentTarget.value)}>
        <option value="">{$_("n7.project.none")}</option>
        {#each projects as p (p.id)}<option value={p.id}>{p.name}</option>{/each}
      </select>
    </label>
  </div>
  {#if check}
    <div class="card" style="margin:8px 18px" data-testid="n7-check">
      <h4>{$_("n7.check.open")}</h4>
      {#if !check.length}
        <div class="hint">{$_("n7.check.empty")}</div>
      {:else}
        <table>
          <thead><tr><th>{$_("n7.check.col.term")}</th><th>{$_("n7.check.col.lines")}</th><th>{$_("n7.check.col.match")}</th><th></th></tr></thead>
          <tbody>
            {#each check as r (r.id)}
              {@const pc = matchPercent(r.sourceLines, r.matchedLines)}
              <tr>
                <td>{r.termSource}{r.termTarget ? ` → ${r.termTarget}` : ""}</td>
                <td>{r.sourceLines}</td>
                <td>{r.matchedLines}{pc === null ? "" : ` (${$_("n7.check.percent", { values: { p: pc } })})`}</td>
                <td><button type="button" class="btn sm" disabled={r.sourceLines === 0} onclick={() => showLines(r.id)}>{$_("n7.check.showlines")}</button></td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
      {#if checkLines}
        {#if checkLines.lines.length}
          <ul>{#each checkLines.lines as l (l.captionLineId)}<li><span class="ts">{fmtClock(Math.floor(l.offsetMs / 1000))}</span> {l.sourceText ?? ""} {"|"} {l.translatedText ?? ""}</li>{/each}</ul>
          <button type="button" class="btn sm" onclick={copyLines}><Icon name="copy" />{$_("n7.check.copy")}</button>
          {#if copied}<span class="hint" role="status">{$_("n7.check.copied")}</span>{/if}
        {:else}<div class="hint">{$_("n7.check.noline")}</div>{/if}
      {/if}
      <div class="hint">{$_("n7.check.note")}</div>
    </div>
  {/if}
  {#if exportOpen}
    <ExportDialog sessionId={d.session.sessionId} uiLang={loc} hasSpeakers={(d.speakers?.length ?? 0) > 0} onClose={() => (exportOpen = false)} onDone={onExported} onError={c => (error = c)} />
  {/if}
  {#if error}<div class="card" role="alert" style="margin:8px 18px"><span class="bd rec"><Icon name="warn" />{$_(errKey(error))}</span></div>{/if}
  {#if notice}<div class="hint" role="status" data-testid="ses-notice" style="padding:0 18px">{notice}</div>{/if}
  <div class="hint" style="padding:0 18px">
    {subline(d.session)} {"·"}
    {driveLbl(drive ? drive.status : d.session.syncStatus)}
    {#if !(drive?.oauthConnected)} {"·"} {$_("ses.drive.nooauth")}{/if}
  </div>
  {#if caps.length}
    <div class="caps" aria-label={$_("ses.captures")}>
      <b>{$_("ses.captures")}</b>
      {#if !caps.some(c => c.isAttached)}<span class="hint">{$_("ses.attach.none")}</span>{/if}
      {#each caps as c (c.screenCaptureId)}
        <figure class="cap">
          {#if c.thumbDataUrl}<img src={c.thumbDataUrl} alt={fmtClock(Math.floor(c.offsetMs / 1000))} />{/if}
          <figcaption class="ts">{fmtClock(Math.floor(c.offsetMs / 1000))}</figcaption>
          <button type="button" class="btn sm" aria-pressed={c.isAttached} onclick={() => attach(c)}>{$_(c.isAttached ? "ses.detach" : "ses.attach")}</button>
        </figure>
      {/each}
    </div>
  {/if}
  <SpeakerUndoBar refresh={refreshDetail} onError={c => (error = c)} />
  {#if d.lines.length}
    <TermContext dstLang={d.session.targetLang || DEFAULT_DST} sessionId={d.session.sessionId}>
    <div class="tr">
      {#each d.lines as l (l.captionLineId)}
        <div class="ln" data-lang={l.sourceLang ?? ""}>
          <span class="ts">{fmtClock(Math.floor(l.offsetMs / 1000))}</span>
          <div class="tx">
            {#if l.lineType === "gap"}<div class="meta"><span class="pv">{$_("ses.gap")}</span></div>
            {:else}
              <div class="meta"><b>{$_(l.source === "mic" ? "src.name.mic" : "src.name.sys")}</b><span class="lg">{l.sourceLang ?? ""}</span>
                {#if spkOf(l.speakerKey)}<SpeakerChip speaker={spkOf(l.speakerKey)!} all={d.speakers ?? []} onSave={renameSpeaker} actions={spkActions}
                  line={{ captionLineIds: [l.captionLineId], edited: lineMark(l) === "edited", guess: lineMark(l) === "guess" }} />{/if}
                <button type="button" class="btn sm icon" aria-pressed={l.highlighted} aria-label={$_("ses.highlight")} title={$_("ses.highlight")} onclick={() => star(l.captionLineId)}><Icon name={l.highlighted ? "check" : "star"} /></button></div>
              <div class="src">{l.sourceText ?? ""}</div>
              {#if l.translatedText}<div class="dst">{l.translatedText}</div>{/if}
              {#if l.note}<div class="hint">{l.note}</div>{/if}
            {/if}
          </div>
        </div>
      {/each}
    </div>
    </TermContext>
  {:else}
    <div class="empty"><Icon name="list" /><span>{$_("ses.nolines")}</span></div>
  {/if}
{:else}
  <div class="tool">
    <div class="tl"><label class="fld"><Icon name="search" /><input type="search" placeholder={$_("ses.search")} aria-label={$_("ses.search")} bind:value={q} /></label></div>
    <div class="tr2">
      <button type="button" class="btn" onclick={importNet}><Icon name="download" />{$_("ses.import")}</button>
      <button type="button" class="btn primary" onclick={() => (app.screen = "rec")}><Icon name="plus" />{$_("tool.new")}</button>
    </div>
  </div>
  {#if error}
    <div class="empty"><Icon name="warn" /><b>{$_(errKey(error))}</b><button type="button" class="btn sm" onclick={load}><Icon name="refresh" />{$_("common.retry")}</button></div>
  {:else if loading}
    <div class="empty"><Icon name="refresh" /><span>{$_("common.loading")}</span></div>
  {:else if hits}
    <div style="padding:6px 18px">
      {#each hits.lines as h (h.captionLineId)}
        <button type="button" class="sesrow" style="width:100%;text-align:left;background:none;border:0;border-bottom:1px solid var(--rlt-line)" onclick={() => open(h.sessionId)}>
          <div><b>{h.snippet}</b><small>{fmtClock(Math.floor(h.offsetMs / 1000))}</small></div>
        </button>
      {/each}
      {#each hits.terms as t (t.id)}<div class="sesrow"><div><b>{t.termSource}</b><small>{t.termTarget ?? ""}</small></div></div>{/each}
      {#if !hits.lines.length && !hits.terms.length && !hits.notes.length}
        <div class="empty"><Icon name="search" /><span>{$_("ses.noresults")}</span></div>
      {/if}
    </div>
  {:else if rows.length}
    {#if notice}<div class="hint" role="status" data-testid="ses-notice" style="padding:0 18px">{notice}</div>{/if}
    <div style="padding:6px 18px">
      {#each rows as s (s.sessionId)}
        {@const b = badge(s)}
        <div class="sesrow">
          {#if renaming === s.sessionId}
            <label class="fld grow"><input value={s.title} aria-label={$_("ses.rename")}
              onkeydown={(e) => { if (e.key === "Enter") void rename(s.sessionId, e.currentTarget.value); if (e.key === "Escape") renaming = null; }} /></label>
          {:else}
            <button type="button" style="background:none;border:0;text-align:left;cursor:pointer;color:inherit;font:inherit" onclick={() => open(s.sessionId)}>
              <b>{s.title}</b><small title={$_("ses.meta.label")}><span class="vh">{$_("ses.meta.label")}: </span>{subline(s)}</small>
            </button>
          {/if}
          <div class="rr">
            <span class="bd {b.cls}"><Icon name={b.icon} />{$_(b.key)}</span>
            <button type="button" class="btn sm" onclick={() => (renaming = s.sessionId)}>{$_("ses.rename")}</button>
            {#if confirmDel === s.sessionId}
              <button type="button" class="btn sm stop" onclick={() => remove(s.sessionId)}>{$_("ses.delete.confirm")}</button>
              <button type="button" class="btn sm" onclick={() => (confirmDel = null)}>{$_("common.cancel")}</button>
            {:else}
              <button type="button" class="btn sm icon" aria-label={$_("common.delete")} title={$_("common.delete")} onclick={() => (confirmDel = s.sessionId)}><Icon name="trash" /></button>
            {/if}
          </div>
        </div>
      {/each}
    </div>
  {:else}
    <div class="empty"><Icon name="clock" /><span>{$_("ses.empty")}</span>
      <button type="button" class="btn primary" data-testid="ses-empty-start" onclick={() => (app.screen = "rec")}><Icon name="play" />{$_("ses.empty.cta")}</button></div>
  {/if}
{/if}

<style>
  .caps { display: flex; flex-wrap: wrap; gap: 10px; align-items: flex-start; padding: 8px 18px; }
  .caps > b { flex: 0 0 100%; font-size: 12px; }
  .cap { margin: 0; text-align: center; }
  .cap img { display: block; max-width: 160px; max-height: 100px; border-radius: 6px; border: 1px solid var(--rlt-line); }
</style>
