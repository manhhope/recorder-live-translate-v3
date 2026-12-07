<script lang="ts">
  // Huong dan lan chay dau (hoan-thien-1 muc 1): 3 buoc, quyen -> khoa Soniox -> nguon am thanh. Doi ngon ngu ngay o dau hop thoai.
  import { onMount } from "svelte";
  import { _, locale, setLocale } from "../i18n/index.ts";
  import Icon from "./Icon.svelte";
  import LangSelect from "./LangSelect.svelte";
  import * as api from "./api.ts";
  import { app } from "./app.svelte.ts";
  import { classifyKeyTest, normalizeKey, SONIOX_CONSOLE_URL, SONIOX_PRICES_URL, type Audio } from "./first-run.ts";
  import { closeFirstRun } from "./first-run.svelte.ts";
  import { isAllowed } from "./perm-welcome.ts";
  import { permWelcome, refreshPerms, allowMic, openPane } from "./perm-welcome.svelte.ts";
  import { pushLayer } from "./layers.svelte.ts";
  import { PLAN_SLOT_VISIBLE } from "./support.ts";

  const t = (k: string, v?: Record<string, string | number>) => $_("h1." + k, v ? { values: v } : undefined);
  const STEPS = ["fr.s1", "fr.s2", "fr.s3"];
  let step = $state(0);
  let root = $state<HTMLElement>();
  let keyInput = $state("");
  let keyState = $state<"idle" | "testing" | "ok" | "bad" | "offline" | "other" | "empty">("idle");
  let keySaved = $state(false);
  let skipped = $state(false);
  let showHow = $state(false);
  let linkErr = $state(false);
  let audio = $state<Audio>("mixed");
  let finishing = $state(false);
  const isPt = $derived($locale === "pt-PT");
  const mic = $derived(permWelcome.states.mic);
  const showScreen = $derived(permWelcome.keys.length > 1);

  onMount(() => {
    const prev = document.activeElement as HTMLElement | null;
    void refreshPerms();
    const onFocus = () => { void refreshPerms(); };
    window.addEventListener("focus", onFocus);
    const pop = pushLayer("first-run", closeFirstRun);
    api.prefsGet().then(p => { app.dst = p.targetLang; audio = p.mode; }).catch(() => {});
    return () => { pop(); window.removeEventListener("focus", onFocus); try { prev?.focus?.(); } catch { /* bo qua */ } };
  });

  function onKey(e: KeyboardEvent) {
    if (e.key !== "Tab" || !root) return;
    const f = [...root.querySelectorAll<HTMLElement>("button:not([disabled]), input:not([disabled]), summary, a[href]")];
    if (!f.length) return;
    const first = f[0], last = f[f.length - 1];
    if (e.shiftKey && document.activeElement === first) { e.preventDefault(); last.focus(); }
    else if (!e.shiftKey && document.activeElement === last) { e.preventDefault(); first.focus(); }
  }

  async function open(url: string) {
    linkErr = false;
    try { await api.openExternal(url); } catch { linkErr = true; }
  }

  async function testAndSave() {
    const k = normalizeKey(keyInput);
    if (!k) { keyState = "empty"; return; }
    keyState = "testing";
    try { await api.saveApiKey(k); } catch { keyState = "other"; return; }
    let code: string | null = null;
    try { await api.testConnection(); } catch (e) { code = api.errCode(e); }
    const r = classifyKeyTest(code);
    if (r === "bad") { try { await api.clearApiKey(); } catch { /* bo qua */ } keySaved = false; keyState = "bad"; return; }
    keySaved = true; keyInput = "";
    keyState = r === "ok" ? "ok" : r; // offline/other: da luu, chua kiem duoc
  }
  function saveWithoutTest() { keyState = "ok"; keyInput = ""; skipped = false; step = 2; }

  async function finish() {
    finishing = true;
    try {
      const p = await api.prefsGet();
      await api.prefsSet({ ...p, targetLang: app.dst, mode: audio, uiLanguage: isPt ? "pt-PT" : "en" });
      app.sysOn = audio !== "mic"; app.micOn = audio !== "system";
    } catch { /* khong chan: nguoi dung chinh lai o man Ghi */ }
    finishing = false;
    closeFirstRun();
  }

  const AUDIO_OPTS: { v: Audio; k: string }[] = [{ v: "mic", k: "fr.a.mic" }, { v: "system", k: "fr.a.sys" }, { v: "mixed", k: "fr.a.both" }];
</script>

<svelte:window onkeydown={onKey} />

<div class="tdlg wn-scrim">
  <div class="card wn fr" role="dialog" aria-modal="true" aria-labelledby="fr-t" bind:this={root} data-testid="first-run">
    <header class="wn-h">
      <h3 id="fr-t"><Icon name="sparkle" />{t("fr.title")}</h3>
      <span class="fr-lang" role="group" aria-label={t("fr.lang")}>
        <button type="button" class="btn sm {isPt ? '' : 'primary'}" aria-pressed={!isPt} data-testid="fr-lang-en" onclick={() => api.setUiLocale(setLocale, "en")}>{t("fr.lang.en")}</button>
        <button type="button" class="btn sm {isPt ? 'primary' : ''}" aria-pressed={isPt} data-testid="fr-lang-pt" onclick={() => api.setUiLocale(setLocale, "pt-PT")}>{t("fr.lang.pt")}</button>
      </span>
      <button type="button" class="btn icon ghost" aria-label={t("g.close")} title={t("g.close")} data-testid="fr-close" onclick={closeFirstRun}><Icon name="close" /></button>
    </header>
    <div class="wn-b" tabindex="0">
      <p class="hint fr-sub">{t("fr.sub")}</p>
      <ol class="fr-steps" aria-label={t("fr.step", { n: step + 1, m: 3 })}>
        {#each STEPS as s, i (s)}
          <li class={i === step ? "on" : i < step ? "done" : ""} aria-current={i === step ? "step" : undefined}><span class="fr-n">{#if i < step}<Icon name="check" />{:else}{i + 1}{/if}</span>{t(s)}</li>
        {/each}
      </ol>

      {#if step === 0}
        <section data-testid="fr-step-1">
          <h4>{t("fr.p.title")}</h4>
          <p class="hint">{t("fr.p.body")}</p>
          <div class="pw-row" data-state={mic}>
            <div class="pw-main"><b>{$_("pw.mic.name")}</b>{#if mic === "denied"}<span class="hint">{t("fr.p.denied")}</span>{/if}</div>
            <div class="pw-act">
              {#if isAllowed(mic)}
                <span class="bd ok" data-testid="fr-mic-ok"><Icon name="check" />{t("fr.p.ok")}</span>
              {:else if mic === "notasked"}
                <button type="button" class="btn sm primary" disabled={permWelcome.busy} data-testid="fr-mic-allow" onclick={allowMic}>{t("fr.p.btn")}</button>
              {:else}
                <button type="button" class="btn sm" onclick={() => openPane("mic")}><Icon name="link" />{t("fr.p.open")}</button>
              {/if}
            </div>
          </div>
          <p class="hint">{t("fr.p.later")}</p>
          {#if showScreen}<p class="hint">{$_("pw.screen.why")}</p>{/if}
        </section>
      {:else if step === 1}
        <section data-testid="fr-step-2">
          <h4>{t("fr.k.title")}</h4>
          <p class="hint">{t("fr.k.body")}</p>
          {#if PLAN_SLOT_VISIBLE}
          <div class="fr-seg" role="tablist">
            <button type="button" role="tab" class="btn sm primary" aria-selected="true">{t("fr.k.own")}</button>
            <button type="button" role="tab" class="btn sm" disabled aria-selected="false" title={t("fr.k.soon")}>{t("fr.k.plan")}<span class="bd">{t("fr.k.soon")}</span></button>
            
          </div>
          {/if}
          <details class="fr-how" bind:open={showHow}>
            <summary data-testid="fr-how">{t("fr.k.how")}</summary>
            <ol>
              <li>{t("fr.k.h1")}</li>
              <li>{t("fr.k.h2")}</li>
              <li>{t("fr.k.h3")}</li>
            </ol>
            <div class="tl2">
              <button type="button" class="btn sm" data-testid="fr-console" onclick={() => open(SONIOX_CONSOLE_URL)}><Icon name="link" />{t("fr.k.console")}</button>
              <button type="button" class="btn sm ghost" onclick={() => open(SONIOX_PRICES_URL)}>{t("fr.k.prices")}</button>
            </div>
            <p class="hint">{t("fr.k.cost")}</p>
            {#if linkErr}<span class="bd rec" role="alert"><Icon name="warn" />{$_("notice.generic")}</span>{/if}
          </details>
          <label class="fld" for="fr-key"><Icon name="key" /><input id="fr-key" type="password" autocomplete="off" aria-label={t("fr.k.field")} placeholder={t("fr.k.ph")} data-testid="fr-key" bind:value={keyInput} disabled={keyState === "testing" || keySaved && keyState === "ok"} /></label>
          <p class="hint">{t("fr.k.store")}</p>
          <div class="tl2" aria-live="polite" data-testid="fr-key-msg" data-state={keyState}>
            {#if keyState === "testing"}<span class="bd spin"><Icon name="spinner" />{t("fr.k.testing")}</span>
            {:else if keyState === "ok"}<span class="bd ok"><Icon name="check" />{t("fr.k.ok")}</span>
            {:else if keyState === "bad"}<span class="bd rec" role="alert"><Icon name="warn" />{t("fr.k.bad")}</span>
            {:else if keyState === "offline"}<span class="bd warn" role="alert"><Icon name="warn" />{t("fr.k.off")}</span>
            {:else if keyState === "empty"}<span class="bd rec" role="alert"><Icon name="warn" />{t("fr.k.empty")}</span>
            {:else if keyState === "other"}<span class="bd rec" role="alert"><Icon name="warn" />{$_("notice.generic")}</span>{/if}
          </div>
          {#if skipped}<p class="hint fr-skip" data-testid="fr-skipnote"><Icon name="info" /> {t("fr.k.skipnote")}</p>{/if}
        </section>
      {:else}
        <section data-testid="fr-step-3">
          <h4>{t("fr.a.title")}</h4>
          <div class="fr-audio" role="radiogroup" aria-label={t("fr.a.title")}>
            {#each AUDIO_OPTS as o (o.v)}
              <label class="pw-row {audio === o.v ? 'hot' : ''}">
                <span class="pw-main"><b>{t(o.k)}</b><span class="hint">{t(o.k + ".d")}</span></span>
                <input type="radio" name="fr-audio" value={o.v} checked={audio === o.v} data-testid={"fr-audio-" + o.v} onchange={() => (audio = o.v)} />
              </label>
            {/each}
          </div>
          <div class="rw"><b>{t("fr.a.into")}</b><div class="rr"><LangSelect bind:value={app.dst} short cls="sw2" ariaKey="cfg.dst.aria" tipKey="cfg.dst.tip" /></div></div>
          {#if !keySaved}<p class="hint" data-testid="fr-nokey"><Icon name="info" /> {t("fr.nokey.note")}</p>{/if}
          <p class="hint">{t("fr.a.note")}</p>
        </section>
      {/if}
    </div>
    <footer class="wn-f pw-f">
      <span class="hint" style="margin:0">{t("fr.step", { n: step + 1, m: 3 })}</span>
      <span class="pw-btns">
        {#if step > 0}<button type="button" class="btn" data-testid="fr-back" onclick={() => (step -= 1)}>{t("g.back")}</button>{/if}
        {#if step === 0}
          <button type="button" class="btn primary" data-testid="fr-next" onclick={() => (step = 1)}>{t("g.next")}</button>
        {:else if step === 1}
          {#if keySaved && keyState === "ok"}
            <button type="button" class="btn primary" data-testid="fr-next" onclick={() => (step = 2)}>{t("g.next")}</button>
          {:else if keySaved}
            <button type="button" class="btn primary" data-testid="fr-offsave" onclick={saveWithoutTest}>{t("fr.k.offsave")}</button>
          {:else}
            <button type="button" class="btn" data-testid="fr-skip" onclick={() => { skipped = true; step = 2; }}>{t("g.skip")}</button>
            <button type="button" class="btn primary" disabled={keyState === "testing"} data-testid="fr-test" onclick={testAndSave}>{t("fr.k.test")}</button>
          {/if}
        {:else}
          <button type="button" class="btn primary" disabled={finishing} data-testid="fr-finish" onclick={finish}>{t("fr.a.go")}</button>
        {/if}
      </span>
    </footer>
  </div>
</div>
