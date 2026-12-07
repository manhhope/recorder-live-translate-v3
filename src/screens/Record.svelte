<script lang="ts">
  import { platformize } from "../lib/platform.ts";
  import { onMount, untrack } from "svelte";
  import { _, locale, decimalSep, isLocale } from "../i18n/index.ts";
  import Icon from "../lib/Icon.svelte";
  import LangSelect from "../lib/LangSelect.svelte";
  import SourceButton from "../lib/SourceButton.svelte";
  import SpeakerChip from "../lib/SpeakerChip.svelte";
  import SpeakerHints from "../lib/SpeakerHints.svelte";
  import SpeakerUndoBar from "../lib/SpeakerUndoBar.svelte";
  import TermContext from "../lib/TermContext.svelte";
  import TranscriptPrefs from "../lib/TranscriptPrefs.svelte";
  import { cssVars, loadPrefs, savePrefs } from "../lib/transcript-prefs.ts";
  import { app, fmtClock, type Level } from "../lib/app.svelte.ts";
  import { AUTO } from "../lib/langs.ts";
  import * as api from "../lib/api.ts";
  import { openPermWelcome, remindMissingOnStart, openPane, permWelcome, refreshPerms } from "../lib/perm-welcome.svelte.ts";
  import { paneForStartError, missingRequired } from "../lib/perm-welcome.ts";
  import { isWindows } from "../lib/platform.ts";
  import type { LineDto, StatusCode } from "../lib/api.ts";
  import { Follow } from "../lib/follow.svelte.ts";
  import QuotaPill from "../lib/QuotaPill.svelte";
  import LeaseBanner from "../lib/LeaseBanner.svelte";
  import { loadQuota } from "../lib/quota.svelte.ts";
  import { disk, pollDisk, continueAfterDisk, clearDiskPause } from "../lib/disk.svelte.ts";
  import { bytesShort, canContinue, diskBanner, formatBytes } from "../lib/disk.ts";
  import { rec, resetForNewSession, openChannel, sync, renameSpeaker, recSpeakerActions, refreshSpeakerLines } from "../lib/rec.svelte.ts";
  import { lineMark, resolveMerged } from "../lib/speakers.ts";
  import { scopeArg } from "../lib/glossary-ui.ts";
  import { DEFAULT_SRC } from "../lib/langs.ts";
  import { modal } from "../lib/modal.ts";
  import { guard, dismissEnd, refreshGuard } from "../lib/guard.svelte.ts";
  import { endLabel, showEndCard, showOffChip } from "../lib/guard.ts";

  let errCode = $state<string | null>(null);
  let errTech = $state<string | null>(null);
  let hasKey = $state(true);
  let consent = $state(true);
  let askConsent = $state(false);
  let askKey = $state(false);
  let keyInput = $state("");
  let busy = $state(false);
  let spkOn = $state(false); // "Speaker labels (experimental)": doc tu prefs, chi giu de gui lai nguyen gia tri khi luu
  let loaded = $state(false);
  const follow = new Follow();

  // N-7: du an thuat ngu cua phien sap ghi, xem truoc so thuat ngu se gui, va thuat ngu rieng cua cuoc hop (nhap, vao phien khi bam Bat dau).
  let projects = $state<api.ProjectRow[]>([]);
  let projectId = $state<number | null>(null);
  let pv = $state<api.PreviewOut | null>(null);
  let mtOpen = $state(false);
  let mtSrc = $state("");
  let mtDst = $state("");
  let mtErr = $state<string | null>(null);
  let mtCount = $state(0);
  async function loadProjects() { try { projects = await api.glossaryProjects(); } catch { projects = []; } }
  async function loadPreview() {
    try { pv = await api.glossaryPreview({ targetLang: app.dst, listenLangs: app.src === AUTO ? [] : [app.src], projectId, meetingDraft: true }); } catch { pv = null; }
  }
  $effect(() => { void app.dst; void app.src; void projectId; if (loaded && !active) untrack(() => { void loadPreview(); }); });
  async function addMeetingTerm() {
    mtErr = null;
    if (!mtSrc.trim() || !mtDst.trim()) { mtErr = "set.gl.need.tr"; return; }
    try {
      await api.glossaryAddIn(scopeArg("meeting"), { termSource: mtSrc.trim(), termTarget: mtDst.trim(), keepOriginal: false, sourceLang: app.src === AUTO ? DEFAULT_SRC : app.src, targetLang: app.dst });
      mtSrc = ""; mtDst = ""; mtCount += 1; await loadPreview();
    } catch (e) { mtErr = errKey(api.errCode(e)); }
  }

  // Tuy chinh hien thi transcript: nho lan sau, ap ngay. `view` dung chung voi bo chuyen Both/Dich/Nguon (app.view).
  let tp = $state(loadPrefs());
  app.view = tp.view;
  const mq = typeof matchMedia === "function" ? matchMedia("(prefers-color-scheme: dark)") : null;
  let sysDark = $state(mq?.matches ?? false);
  $effect(() => { const f = () => (sysDark = mq!.matches); mq?.addEventListener("change", f); return () => mq?.removeEventListener("change", f); });
  const dark = $derived(app.theme === "dark" || (app.theme === "system" && sysDark));
  const tpStyle = $derived(cssVars(tp, dark));
  $effect(() => savePrefs({ ...tp, view: app.view }));

  // Phien dang chay song trong `rec` (store toan cuc): component nay co the bi go/gan lai bat cu luc nao.
  const state = $derived(rec.state);
  const lines = $derived(rec.lines);
  const level = $derived(rec.level);
  const status = $derived(rec.status);
  const statusDetail = $derived(rec.statusDetail);
  const sessionId = $derived(rec.sessionId);
  const lastStop = $derived(rec.lastStop);
  const notices = $derived(rec.notices);
  const live = $derived(rec.live);
  const speakers = $derived(Object.values(rec.speakers).sort((a, b) => a.ordinal - b.ordinal));
  const active = $derived(state !== "idle");
  const mode = $derived<api.RecordMode | null>(app.sysOn && app.micOn ? "mixed" : app.sysOn ? "system" : app.micOn ? "mic" : null);
  const lvl = $derived<Level>(!active || state === "paused" ? "idle" : level > 0.9 ? "clip" : level > 0.03 ? "talk" : "quiet");
  const sysLevel = $derived<Level>(app.sysOn ? (status === "permission" && active ? "none" : lvl) : "idle");
  const micLevel = $derived<Level>(app.micOn ? lvl : "idle");
  const views = [["both", "rec.view.both"], ["dst", "rec.view.dst"], ["src", "rec.view.src"]] as const;
  const STATUS_KEY: Record<StatusCode, string> = {
    permission: "status.perm", audio_device: "status.audiodevice", auth: "status.badkey", rejected: "status.rejected", quota: "status.quota", network: "status.offline", timeout: "status.timeout", storage: "status.storage", internal: "status.internal",
  };
  const statusKey = $derived(
    status ? STATUS_KEY[status] : state === "paused" ? "status.paused" : state === "stopping" ? "status.stopping"
      : state === "recording" ? (level > 0.03 ? "status.listening" : "status.silent") : "status.ready",
  );
  const permPane = $derived(errCode ? paneForStartError(errCode, isWindows()) : null);
  const permsOk = $derived(permWelcome.loaded && missingRequired(permWelcome.states).length === 0);
  // Che do tai khoan (da dang nhap, khong co khoa rieng): khong can khoa Soniox, phien dung lease cua dich vu.
  const accountMode = $derived(guard.view.mode === "account");
  const ready = $derived((hasKey || accountMode) && permsOk && !!mode);
  const errKey = (c: string) => api.errKeyOf(c, k => $_(k) !== k);

  // Dia day: doc dung luong dinh ky; banner "day" khi backend da tu tam dung, "thap" khi con duoi 500 MB.
  const dec = $derived(decimalSep($locale));
  const diskBn = $derived(diskBanner(disk.status, disk.paused && state === "paused"));
  const diskCan = $derived(canContinue(disk.status));
  $effect(() => { if (state === "idle" || state === "recording") clearDiskPause(); });
  $effect(() => { void pollDisk(); const id = setInterval(() => void pollDisk(), 10000); return () => clearInterval(id); });
  // Han muc Soniox: doc khi vao man hinh va sau moi phien ghi (muc dung vua tang).
  $effect(() => { if (hasKey && state === "idle") untrack(() => { void loadQuota(false); }); }); // untrack: loadQuota doc quota.loading, khong thi effect tu kich lai vo han

  onMount(() => {
    void refreshGuard();
    (async () => {
      try {
        const [p, k, c] = await Promise.all([api.prefsGet(), api.hasApiKey(), api.consentGet()]);
        app.dst = p.targetLang;
        app.src = p.listenLangs.length === 1 ? p.listenLangs[0] : AUTO;
        app.sysOn = p.mode !== "mic";
        app.micOn = p.mode !== "system";
        spkOn = p.speakerLabels === true;
        hasKey = k; consent = c;
        await loadProjects();
        if (!permWelcome.loaded) void refreshPerms();
        await sync(); // phien dang chay (chuyen man roi ve): nap lai trang thai that + dong chot tu backend
      } catch (e) { errCode = api.errCode(e); }
      loaded = true;
    })();
  });

  async function begin() {
    if (!mode) return;
    busy = true; errCode = null; errTech = null; resetForNewSession();
    try {
      const listenLangs = app.src === AUTO ? [] : [app.src];
      await api.prefsSet({ targetLang: app.dst, listenLangs, mode, uiLanguage: isLocale($locale) ? $locale : "en", speakerLabels: spkOn });
      await api.sessionStart({ targetLang: app.dst, listenLangs, mode, projectId }, openChannel());
      mtCount = 0;
    } catch (e) {
      const c = api.errCode(e);
      if (c === "key_missing") { hasKey = false; askKey = true; }
      else if (c === "consent_required") { consent = false; askConsent = true; }
      else { errCode = c; errTech = api.errDetail(e); void remindMissingOnStart(c); } // thieu quyen: nhac dung quyen thieu (toi da mot lan moi lan mo app), thong bao loi van o lai
    } finally { busy = false; }
  }

  async function start() {
    await refreshGuard(); // vua dang nhap o Cai dat thi che do da doi: lay lai truoc khi hoi khoa
    if (!hasKey && !accountMode) { askKey = true; return; }
    if (!consent) { askConsent = true; return; }
    await begin();
  }

  // Phim tat record_toggle (ADR-22 QD-4): bat dau ghi voi cai dat hien tai. Thieu khoa/dong y/quyen/nguon thi hien cua so chinh de nguoi dung xu ly.
  async function startFromShortcut() {
    if (active || busy) return;
    if (!mode) { void api.shellShowMain().catch(() => {}); return; }
    await start();
    if (askKey || askConsent || errCode) void api.shellShowMain().catch(() => {});
  }
  $effect(() => {
    if (!loaded || app.recStartReq === app.recStartHandled) return;
    app.recStartHandled = app.recStartReq;
    void startFromShortcut();
  });

  async function acceptConsent() {
    try { await api.consentAccept(); consent = true; askConsent = false; await start(); }
    catch (e) { errCode = api.errCode(e); }
  }

  async function saveKey() {
    const v = keyInput.trim();
    if (!v) return;
    try { await api.saveApiKey(v); keyInput = ""; hasKey = true; askKey = false; await start(); }
    catch (e) { errCode = api.errCode(e); }
  }

  async function act(fn: () => Promise<unknown>) {
    errCode = null;
    try { await fn(); } catch (e) {
      errCode = api.errCode(e);
      // Giao dien lech backend (not_recording/invalid_state/session_closed): doi chieu lai thay vi ket o "Dang ghi".
      if (errCode === "not_recording" || errCode === "invalid_state" || errCode === "session_closed") {
        try { await sync(); if (rec.state === "idle") errCode = null; } catch { /* giu loi goc */ }
      }
    }
  }
  // Chong quen tat phien: nhan "Tu dung: tat" khi dang ghi (AC-QT04.4); the "da tu dung" + nut Ghi lai khi khong con ghi (AC-QT01.8).
  const offChip = $derived(showOffChip(guard.view, active));
  const endCard = $derived(showEndCard(guard.view, active) && guard.view.lastEnd ? endLabel(guard.view.lastEnd) : null);
  /** Ghi lai: di dung duong nut Bat dau (yeu cau bat dau cua man Ghi), khong co duong rieng. */
  async function resumeAfterGuard() { await dismissEnd(); app.recStartReq++; }
  const stop = () => act(api.sessionStop);
  const togglePause = () => act(state === "paused" ? api.sessionResume : api.sessionPause);

  /** Cong tac Micro / Am thanh he thong. Chua ghi: chi doi cai dat bat dau. Dang ghi: hoi loi truoc, THANH CONG moi doi nut
   *  (that bai, vd thieu quyen macOS: nut giu nguyen va hien thong bao loi ro, khong im lang). */
  let srcBusy = false;
  async function flipSource(kind: "sys" | "mic") {
    if (srcBusy || state === "stopping") return;
    const next = !(kind === "sys" ? app.sysOn : app.micOn);
    const apply = () => { if (kind === "sys") app.sysOn = next; else app.micOn = next; };
    if (!active) { apply(); return; }
    srcBusy = true; errCode = null;
    try {
      await api.sessionSetSource(kind === "sys" ? "system" : "mic", next);
      apply();
    } catch (e) {
      errCode = api.errCode(e);
      if (errCode === "not_recording" || errCode === "invalid_state" || errCode === "session_closed") {
        try { await sync(); if (rec.state === "idle") { errCode = null; apply(); } } catch { /* giu loi goc */ }
      }
    } finally { srcBusy = false; }
  }

  /** US-45: ghi dang chay thi dung roi xoa man hinh; dang rong thi chi xoa man hinh. */
  async function newSession() {
    await act(async () => { await api.sessionNew(); resetForNewSession(); app.seconds = 0; });
  }
  /** Chup vung: chi khi dang co phien; the capture overlay doc phien va moc thoi gian tu localStorage. */
  async function capture() {
    if (!sessionId) return;
    localStorage.setItem("rlt.capture.session", sessionId);
    localStorage.setItem("rlt.capture.offset_ms", String(app.seconds * 1000));
    await act(api.captureBegin);
  }
  const openSubtitle = () => act(api.subtitleOpen);
  function toggle() { if (active) void stop(); else void start(); }
  const stoppedLbl = (n: number) => $_("rec.stopped", { values: { n } });
  const text = (l: LineDto) => l.translatedText?.trim() ?? "";
  // V2: chi dong moi nhat duoc doc len (vung aria-live rieng), khong phai ca danh sach.
  const latest = $derived(lines.length ? lines[lines.length - 1] : null);
  const latestSaid = $derived(!latest ? "" : app.view === "src" ? latest.sourceText : text(latest) || latest.sourceText);
</script>

<div class="tool">
  <div class="tl">
    <button type="button" class="btn" disabled={busy} onclick={newSession}><Icon name="plus" />{$_("tool.new")}<kbd>{platformize("⌘N")}</kbd></button>
    {#if active}
      <button type="button" class="btn stop" disabled={state === "stopping"} onclick={toggle}><Icon name="stop" />{$_("tool.stop")}<kbd>{platformize("⌘.")}</kbd></button>
      <button type="button" class="btn" disabled={state === "stopping" || (state === "paused" && !mode)} title={$_("guard.pause.nobill")} data-testid="pause-btn" onclick={togglePause}>
        <Icon name={state === "paused" ? "play" : "pause"} />{$_(state === "paused" ? "tool.resume" : "tool.pause")}
      </button>
      {#if state === "paused"}<span class="hint" data-testid="pause-nobill">{$_("guard.pause.nobill")}</span>{/if}
      {#if state === "paused" && !mode}<span class="hint" data-testid="pause-nosrc">{$_("guard.pause.nosrc")}</span>{/if}
      <span class="tm">{fmtClock(app.seconds)}</span>
    {:else}
      <button type="button" class="btn primary" disabled={busy || !mode || !loaded} onclick={toggle}><Icon name="play" />{$_("tool.start")}<kbd>{platformize("⌘.")}</kbd></button>
    {/if}
  </div>
  <div class="tr2">
    <button type="button" class="btn" onclick={openSubtitle}><Icon name="caption" />{$_("rec.subtitle.open")}</button>
    <button type="button" class="btn" disabled={!active || !sessionId} title={active ? $_("rec.capture") : $_("rec.capture.needsession")} onclick={capture}><Icon name="crop" />{$_("rec.capture")}</button>
    {#if hasKey}<QuotaPill />{/if}
    {#if offChip}<span class="bd warn" data-testid="guard-off-chip"><Icon name="warn" />{$_("guard.off.chip")}</span>{/if}
    <span class="bd {state === 'recording' ? 'rec' : ''}"><Icon name="dot" />{$_(state === "recording" ? "tool.badge.rec" : statusKey)}</span>
  </div>
</div>

{#if endCard}
  <div class="banner" role="status" data-testid="guard-end" style="margin:8px 18px"><Icon name="stop" />
    <span class="grow">{$_(endCard.key, { values: endCard.values })}</span>
    <button type="button" class="btn sm primary" data-testid="guard-resume" disabled={busy || !loaded || !mode} onclick={() => void resumeAfterGuard()}><Icon name="mic" />{$_("guard.end.resume")}</button>
    <button type="button" class="btn sm icon ghost" data-testid="guard-end-close" aria-label={$_("common.close")} onclick={() => void dismissEnd()}><Icon name="close" /></button></div>
{/if}

{#if diskBn === "low"}
  <div class="banner dkbn" role="status" data-testid="disk-low" style="margin:8px 18px"><Icon name="warn" />
    <span class="grow"><b>{$_("h1.dk.low.t")}</b> {$_("h1.dk.low.b", { values: { free: formatBytes(disk.status?.freeBytes, dec) } })}</span>
    <button type="button" class="btn sm" onclick={() => api.dataOpenFolder().catch(() => {})}>{$_("h1.dk.folder")}</button></div>
{:else if diskBn === "full"}
  <div class="banner dkbn crit" role="alert" data-testid="disk-full" style="margin:8px 18px"><Icon name="stop" />
    <span class="grow"><b>{$_("h1.dk.full.t")}</b> {$_("h1.dk.full.b", { values: { time: fmtClock(Math.floor((disk.audioMs ?? app.seconds * 1000) / 1000)) } })}
      {#if !diskCan}<span class="hint" data-testid="disk-wait">{$_("h1.dk.wait", { values: { need: formatBytes(disk.status?.resumeAtBytes, dec) } })} {$_("h1.dk.cont.low", { values: { need: formatBytes(bytesShort(disk.status), dec) } })}</span>{/if}
      {#if disk.resumeErr}<span class="hint" role="alert">{$_("h1.dk.cont.low", { values: { need: formatBytes(bytesShort(disk.status), dec) } })}</span>{/if}</span>
    <button type="button" class="btn sm" onclick={() => api.dataOpenFolder().catch(() => {})}>{$_("h1.dk.folder")}</button>
    <button type="button" class="btn sm primary" disabled={!diskCan || disk.busy} data-testid="disk-continue" onclick={continueAfterDisk}>{$_("h1.dk.cont")}</button>
    <button type="button" class="btn sm" data-testid="disk-stop" onclick={stop}>{$_("h1.dk.stop")}</button></div>
{/if}

{#if rec.vocab && rec.vocab.skipped > 0}
  <div class="card" role="status" data-testid="vocab-notice" style="margin:8px 18px"><span class="bd warn"><Icon name="warn" />{$_("n7.sent.notice", { values: { sent: rec.vocab.sent, skipped: rec.vocab.skipped } })}</span></div>
{/if}

<LeaseBanner />

{#each notices as n (n)}
  <div class="card" role="status" style="margin:8px 18px"><span class="bd warn"><Icon name="warn" />{$_("rec.notice." + n.replace(/_/g, ""))}</span></div>
{/each}

<div class="cfg {active ? 'lock' : ''}" role="group" aria-label={$_("cfg.group.aria")}>
  <div class="cg lg2" role="group" aria-label={$_("cfg.lang.group")}>
    <span class="seg" role="radiogroup" aria-label={$_("cfg.mode.group")}>
      <button type="button" class="on" role="radio" aria-checked="true" aria-label={$_("cfg.mode.one.aria")} data-tip={$_("cfg.mode.one.tip")}>{$_("cfg.mode.one")}</button>
      <button type="button" class="off" role="radio" aria-checked="false" aria-disabled="true" aria-label={$_("cfg.mode.two.aria")} data-tip={$_("cfg.mode.two.tip")}>{$_("cfg.mode.two")}<Icon name="lock" /></button>
    </span>
    <span class="lsub">
      <LangSelect bind:value={app.src} withAuto short cls="sw1" locked={active} ariaKey="cfg.src.aria" tipKey="cfg.src.tip" />
      <span class="ar2" role="img" aria-label={$_("cfg.arrow.aria")} data-tip={$_("cfg.arrow.tip")}><Icon name="arrow" /></span>
      <LangSelect bind:value={app.dst} short cls="sw2" locked={active} ariaKey="cfg.dst.aria" tipKey="cfg.dst.tip" />
    </span>
  </div>
  <span class="vsep" role="separator" aria-orientation="vertical"></span>
  <div class="cg sr" role="group" aria-label={$_("cfg.audio.group")}>
    <SourceButton kind="sys" on={app.sysOn} level={sysLevel} onToggle={() => void flipSource("sys")} />
    <SourceButton kind="mic" on={app.micOn} level={micLevel} onToggle={() => void flipSource("mic")} />
  </div>
</div>

{#if !active}
  <div class="n7cfg" role="group" aria-label={$_("n7.project.pick")} data-testid="n7-config">
    <div class="n7g">
      <label class="hint" style="margin:0">{$_("n7.project.pick")}
        <select class="n7sel" aria-label={$_("n7.project.pick")} value={projectId ?? ""} onchange={e => { const v = e.currentTarget.value; projectId = v ? Number(v) : null; }}>
          <option value="">{$_("n7.project.none")}</option>
          {#each projects as p (p.id)}<option value={p.id}>{p.name}</option>{/each}
        </select>
      </label>
      {#if pv}<span class="hint" style="margin:0" data-testid="n7-preview">{$_("n7.preview.counts", { values: { sent: pv.sent, skipped: pv.skipped } })}</span>{/if}
      <button type="button" class="btn sm" aria-expanded={mtOpen} onclick={() => (mtOpen = !mtOpen)}><Icon name="book" />{$_("n7.meeting.terms")}{mtCount ? ` (${mtCount})` : ""}</button>
    </div>
    {#if mtOpen}
      <div class="n7g" role="group" aria-label={$_("n7.meeting.terms")}>
        <span class="hint" style="margin:0">{$_("n7.meeting.hint")}</span>
        <label class="fld"><input aria-label={$_("set.gl.source")} maxlength="200" bind:value={mtSrc} /></label>
        <label class="fld"><input aria-label={$_("set.gl.target")} maxlength="200" bind:value={mtDst} /></label>
        <button type="button" class="btn sm primary" onclick={addMeetingTerm}><Icon name="plus" />{$_("set.gl.save")}</button>
        {#if mtErr}<span class="bd rec" role="alert"><Icon name="warn" />{$_(mtErr)}</span>{/if}
      </div>
    {/if}
  </div>
{/if}

{#if status === "rejected"}
  <div class="card" role="alert" data-testid="rejected-banner" style="margin:8px 18px"><span class="bd rec"><Icon name="warn" />{$_("err.rejected")}</span>
    {#if statusDetail}<div data-testid="rejected-detail" style="margin-top:6px;font-size:12px;opacity:.85">{statusDetail}</div>{/if}</div>
{/if}

{#if status === "network" && statusDetail}
  <div class="card" role="status" data-testid="network-banner" style="margin:8px 18px"><span class="bd rec"><Icon name="warn" />{$_("err.network")}</span>
    <div data-testid="network-detail" style="margin-top:6px;font-size:12px;opacity:.85;word-break:break-word">{statusDetail}</div></div>
{/if}

{#if errCode}
  <div class="card" role="alert" style="margin:8px 18px"><span class="bd rec"><Icon name="warn" />{$_(errKey(errCode))}</span>
    {#if errTech}<div data-testid="err-tech" style="margin-top:6px;font-size:12px;opacity:.85;word-break:break-word">{$_("err.tech")}: {errTech}</div>{/if}
    {#if permPane}
      <div data-testid="perm-todo" style="margin-top:6px;font-size:12px">{$_(isWindows() ? "rec.perm.todo.win" : "rec.perm.todo")}</div>
      <div class="tl2" style="margin-top:8px">
        <button type="button" class="btn sm primary" data-testid="perm-open-settings" onclick={() => openPane(permPane === "microphone" ? "mic" : "screen")}><Icon name="link" />{$_("set.perm.opensys")}</button>
        <button type="button" class="btn sm" data-testid="perm-review" onclick={() => openPermWelcome(errCode === "permission_mic" ? "mic" : "screen")}><Icon name="shield" />{$_("pw.review")}</button>
      </div>
    {/if}</div>
{/if}

{#if askConsent}
  <div class="card" role="dialog" aria-modal="true" aria-labelledby="consent-t" style="margin:8px 18px" use:modal={{ id: "rec-consent", onClose: () => (askConsent = false) }}>
    <h4 id="consent-t">{$_("rec.consent.title")}</h4>
    <p>{$_("rec.consent.body")}</p>
    <div class="tl2">
      <button type="button" class="btn primary" onclick={acceptConsent}>{$_("rec.consent.accept")}</button>
      <button type="button" class="btn" onclick={() => (askConsent = false)}>{$_("common.cancel")}</button>
    </div>
  </div>
{/if}

{#if askKey}
  <div class="card" role="dialog" aria-modal="true" aria-labelledby="key-t" style="margin:8px 18px" use:modal={{ id: "rec-key", onClose: () => (askKey = false) }}>
    <h4 id="key-t">{$_("rec.key.title")}</h4>
    <p>{$_("rec.key.body")}</p>
    <div class="tl2">
      <label class="fld grow"><Icon name="key" /><input type="password" autocomplete="off" aria-label={$_("set.soniox.key")} placeholder={$_("rec.key.placeholder")} bind:value={keyInput} /></label>
      <button type="button" class="btn primary" disabled={!keyInput.trim()} onclick={saveKey}>{$_("rec.key.save")}</button>
      <button type="button" class="btn" onclick={() => (askKey = false)}>{$_("common.cancel")}</button>
    </div>
  </div>
{/if}

{#if active || lines.length}
  <SpeakerHints enabled={spkOn || speakers.length > 0} />
  <SpeakerUndoBar refresh={refreshSpeakerLines} />
  <div class="rowx">
    <span class="seg" role="group" aria-label={$_("rec.view.group")}>
      {#each views as [v, key] (v)}
        <button type="button" class={app.view === v ? "on" : ""} aria-pressed={app.view === v} onclick={() => (app.view = v)}>{$_(key)}</button>
      {/each}
    </span>
    {#if lastStop}<span class="hint">{stoppedLbl(lastStop.lines)}{#if !lastStop.drained} {$_("rec.stopped.partial")}{/if}</span>{/if}
  </div>
  <div class="trw">
  <div class="trs" use:follow.action style={tpStyle}>
  <TermContext dstLang={app.dst} sessionId={sessionId}>
  <div class="sr-only" role="log" aria-live="polite" aria-relevant="additions" data-testid="rec-latest">{#key latest?.captionLineId}{#if latestSaid}<p>{latestSaid}</p>{/if}{/key}</div>
  <div class="tr">
    {#each lines as l (l.captionLineId)}
      <div class="ln {text(l) ? '' : 'prov'}" data-lang={l.sourceLang}>
        <span class="ts">{fmtClock(Math.floor(l.offsetMs / 1000))}</span>
        <div class="tx">
          <div class="meta"><b>{$_(mode === "mic" ? "src.name.mic" : "src.name.sys")}</b><span class="lg">{l.sourceLang}</span>
            {#if l.speakerKey}
              {@const ek = resolveMerged(l.speakerKey, speakers)}
              {#if rec.speakers[ek]}<SpeakerChip speaker={rec.speakers[ek]} all={speakers} onSave={renameSpeaker} actions={recSpeakerActions}
                line={{ captionLineIds: l.fragmentIds?.length ? l.fragmentIds : [l.captionLineId], edited: lineMark(l) === "edited", guess: lineMark(l) === "guess" }} />{/if}
            {/if}
            {#if !text(l)}<span class="pv">{$_("ln.provisional")}</span>{/if}</div>
          {#if app.view !== "dst"}<div class="src">{l.sourceText}</div>{/if}
          {#if app.view !== "src" && text(l)}<div class="dst">{text(l)}</div>{/if}
        </div>
      </div>
    {/each}
    {#if live}
      <div class="ln live" data-lang={live.lang}><span class="ts">{fmtClock(Math.floor(live.offsetMs / 1000))}</span>
        <div class="tx">
          <div class="meta"><b>{$_((mode === "mixed" ? live.origin === "mic" : mode === "mic") ? "src.name.mic" : "src.name.sys")}</b><span class="lg">{live.lang}</span><span class="pv">{$_("ln.listening")}</span></div>
          {#if app.view !== "dst"}<div class="src">{live.source}</div>{/if}
          {#if app.view !== "src" && live.translation}<div class="dst">{live.translation}...</div>{/if}
        </div>
      </div>
    {:else if active}
      <div class="ln live"><span class="ts">{fmtClock(app.seconds)}</span>
        <div class="tx"><div class="meta"><b>{$_(mode === "mic" ? "src.name.mic" : "src.name.sys")}</b><span class="pv">{$_("ln.listening")}</span></div><div class="dst">...</div></div>
      </div>
    {/if}
  </div>
  </TermContext>
  </div>
  {#if follow.away}<button type="button" class="jump" onclick={follow.jump}>{$_("rec.jump.latest")}</button>{/if}
  </div>
{:else}
  <div class="empty" data-testid="rec-empty"><Icon name="mic" /><b>{$_("rec.empty.title")}</b><span>{$_(!mode ? "rec.empty.nosrc" : "rec.empty.hint")}</span>
    {#if loaded}
      <ol class="cl" data-testid="checklist" aria-label={$_("cl.title")}>
        <li class={hasKey ? "done" : ""} data-testid="cl-key"><Icon name={hasKey ? "check" : "dot"} /><span>{hasKey ? $_("cl.key") + ": " + $_("cl.key.ok") : $_("rec.key.missing")}</span>
          {#if !hasKey}<button type="button" class="btn sm" onclick={() => (askKey = true)}>{$_("cl.key.add")}</button>{/if}</li>
        <li class={permsOk ? "done" : ""} data-testid="cl-perm"><Icon name={permsOk ? "check" : "dot"} /><span>{$_("cl.perm")}: {permsOk ? $_("cl.perm.ok") : ""}</span>
          {#if !permsOk && permWelcome.loaded}<button type="button" class="btn sm" onclick={() => openPermWelcome()}>{$_("pw.review")}</button>{/if}</li>
        <li class={mode ? "done" : ""} data-testid="cl-src"><Icon name={mode ? "check" : "dot"} /><span>{$_("cl.src")}: {mode ? $_("cl.src.ok") : $_("cl.src.off")}</span></li>
      </ol>
      <button type="button" class="btn primary" data-testid="cl-go" disabled={!ready || busy} onclick={toggle}>{$_("cl.go")}</button>
      {#if !ready}<span class="hint">{$_("cl.wait")}</span>{/if}
    {/if}
  </div>
{/if}

<div class="foot">
  <span class="sb {state === 'recording' && !status ? 'ok' : ''}"><Icon name={active ? "mic" : "dot"} /><b>{$_(statusKey)}</b></span>
  <TranscriptPrefs bind:prefs={tp} bind:view={app.view} {dark} />
</div>
