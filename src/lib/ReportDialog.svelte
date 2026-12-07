<script lang="ts">
  // Bao loi: soan noi dung bao cao (mo ta + thong tin he thong). Nhat ky KHONG dinh kem mac dinh; chi khi nguoi dung tich o.
  // "Mo thu nhap" can dia chi ho tro (chua cau hinh thi vo hieu); "Chep noi dung" luon dung duoc.
  import { onMount } from "svelte";
  import { _ } from "../i18n/index.ts";
  import Icon from "./Icon.svelte";
  import * as api from "./api.ts";
  import { SUPPORT, hasSupportEmail, mailtoUrl } from "./support.ts";
  import { pushLayer } from "./layers.svelte.ts";

  let { onclose }: { onclose: () => void } = $props();
  const t = (k: string, v?: Record<string, string | number>) => $_("h1." + k, v ? { values: v } : undefined);
  let what = $state("");
  let reply = $state("");
  let withLogs = $state(false); // KHONG tich san
  let busy = $state(false);
  let err = $state(false);
  let copied = $state(false);
  let ta = $state<HTMLTextAreaElement>();
  const canMail = hasSupportEmail();

  onMount(() => { ta?.focus(); return pushLayer("report", onclose); });

  async function compose(): Promise<string> {
    let diag = "";
    try { diag = await api.diagText(); } catch { /* van soan duoc phan mo ta */ }
    let logLine = "";
    if (withLogs) { try { const f = await api.diagExportLogs(); logLine = `\n\nLogs: ${f.name}`; } catch { /* nhat ky loi khong chan bao cao */ } }
    return `${what.trim()}${reply.trim() ? `\n\nReply to: ${reply.trim()}` : ""}\n\n---\n${diag}${logLine}`;
  }
  async function copy() {
    busy = true; err = false;
    const body = await compose();
    try { await navigator.clipboard.writeText(body); copied = true; setTimeout(() => (copied = false), 2000); } catch { err = true; }
    busy = false;
  }
  async function mail() {
    if (!canMail) return;
    busy = true; err = false;
    const body = await compose();
    try { window.open(mailtoUrl(SUPPORT.email, "Recorder Live Translate", body)); } catch { err = true; }
    busy = false;
  }
</script>

<div class="tdlg wn-scrim">
  <div class="card wn ab-rp" role="dialog" aria-modal="true" aria-labelledby="rp-t" data-testid="report-dialog">
    <header class="wn-h">
      <h3 id="rp-t"><Icon name="warn" />{t("rp.title")}</h3>
      <button type="button" class="btn icon ghost" aria-label={t("g.close")} title={t("g.close")} onclick={onclose}><Icon name="close" /></button>
    </header>
    <div class="wn-b">
      <p class="hint">{t("rp.sub")}</p>
      <label for="rp-what"><b>{t("rp.what")}</b></label>
      <textarea id="rp-what" bind:this={ta} bind:value={what} placeholder={t("rp.what.ph")} data-testid="rp-what"></textarea>
      <label for="rp-mail"><b>{t("rp.mail")}</b></label>
      <input id="rp-mail" type="email" bind:value={reply} autocomplete="off" />
      <div class="ab-inc">
        <b>{t("rp.inc")}</b>
        <label><input type="checkbox" checked disabled /> <span>{t("rp.inc1")}</span></label>
        <label><input type="checkbox" bind:checked={withLogs} data-testid="rp-logs" /> <span>{t("rp.inc2")}<br /><small class="hint">{t("rp.inc2.d")}</small></span></label>
      </div>
      <p class="hint">{t("rp.never")}</p>
      {#if !canMail}<p class="hint" data-testid="rp-nomail"><Icon name="info" /> {t("ab.report.nomail")}</p>{/if}
      {#if err}<span class="bd rec" role="alert"><Icon name="warn" />{t("rp.err")}</span>{/if}
    </div>
    <footer class="wn-f" style="gap:8px">
      <button type="button" class="btn" disabled={busy} data-testid="rp-copy" onclick={copy}><Icon name={copied ? "check" : "copy"} />{copied ? t("g.copied") : t("rp.copy")}</button>
      <button type="button" class="btn primary" disabled={busy || !canMail} data-testid="rp-mail-open" onclick={mail}><Icon name="link" />{t("rp.open")}</button>
    </footer>
  </div>
</div>
