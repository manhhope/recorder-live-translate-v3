<script lang="ts">
    import { onMount } from "svelte";
  import { _, currentLocale, locale, setLocale } from "./i18n/index.ts";
  import * as api from "./lib/api.ts";
  import Icon from "./lib/Icon.svelte";
  import Record from "./screens/Record.svelte";
  import Sessions from "./screens/Sessions.svelte";
  import Settings from "./screens/Settings.svelte";
  import AskFab from "./lib/AskFab.svelte";
  import Toast from "./lib/Toast.svelte";
  import WhatsNew from "./lib/WhatsNew.svelte";
  import PermWelcome from "./lib/PermWelcome.svelte";
  import FirstRun from "./lib/FirstRun.svelte";
  import UpgradeDone from "./lib/UpgradeDone.svelte";
  import MeetingDialogs from "./lib/MeetingDialogs.svelte";
  import GuardDialog from "./lib/GuardDialog.svelte";
  import { refreshGuard, onGuardChanged } from "./lib/guard.svelte.ts";
  import { GUARD_EVENT } from "./lib/guard.ts";
  import { refreshMeeting, onMeetingChanged, openLegal } from "./lib/meeting.svelte.ts";
  import { upgradeDone, evaluateUpgradeDone } from "./lib/upgrade-done.svelte.ts";
  import { firstRun, evaluateFirstRun } from "./lib/first-run.svelte.ts";
  import { permWelcome, evaluatePermWelcome } from "./lib/perm-welcome.svelte.ts";
  import { whatsNew, evaluateWhatsNew } from "./lib/whats-new.svelte.ts";
  import { listen } from "@tauri-apps/api/event";
  import { get } from "svelte/store";
  import { upd, startAutoUpdate } from "./lib/update.svelte.ts";
  import { loadShareSpeakerNames } from "./lib/drive-prefs.ts";
  import { app, applyTheme, syncAskTarget, type Screen, type SettingsTabId } from "./lib/app.svelte.ts";
  import { noticeDetail, noticeText, type NoticePayload } from "./lib/notice.ts";
  import { showToast } from "./lib/toast.svelte.ts";
  import { startDiskWatch } from "./lib/disk.svelte.ts";

  const tr = (k: string): string => get(_)(k);
  const items: { id: Screen; icon: string; key: string }[] = [
    { id: "rec", icon: "mic", key: "nav.record" },
    { id: "ses", icon: "clock", key: "nav.sessions" },
  ];
  // Dong bo khay he thong voi ngon ngu hien tai va ap dung tuy chon giu may thuc da luu (loi thi bo qua: vo chua san sang).
  onMount(() => {
    void api.shellSetLocale(currentLocale()).catch(() => {});
    // Lua chon "gui ten nguoi noi" nam o localStorage; day sang thread dong bo Javis (bo nho, khong luu DB). Loi thi bo qua.
    void api.javisSaveConfig({ sendSpeakerNames: loadShareSpeakerNames() }).catch(() => {});
    if (localStorage.getItem(api.KEEP_AWAKE_KEY) === "1") void api.shellSetKeepAwake(true).catch(() => {});
    // What's New: sau khi giao dien da ve xong (khung hinh ke tiep), hien mot lan neu phien ban doi so voi lan xem truoc.
    // Thu tu: Welcome cap quyen truoc (chi khi con quyen bat buoc chua cap), What's New sau; Welcome dong xong thi tu goi What's New.
    // Lan chay dau (chua co khoa Soniox): huong dan 3 buoc di truoc, no da gom buoc cap quyen nen Welcome cap quyen nhuong cho no.
    requestAnimationFrame(() => {
      void evaluateUpgradeDone().then(up => up ? true : evaluateFirstRun().then(first => first ? true : evaluatePermWelcome()), () => false)
        .then(shown => { if (!shown) evaluateWhatsNew(); }, () => evaluateWhatsNew());
    });
    // N-5: Rust la nguon su that cua the nhac. Keo trang thai luc khoi dong va moi lan cua so lay lai tieu diem (bam toast khong co callback tren Windows).
    void refreshMeeting();
    // Chong quen tat phien: Rust la nguon su that cua hop thoai; lay lai khi cua so duoc mo lai (AC-QT02.6: han chot la moc tuyet doi).
    void refreshGuard();
    const onFocus = () => { void refreshMeeting(); void refreshGuard(); };
    window.addEventListener("focus", onFocus);
    const stopDisk = startDiskWatch(); // het cho khi dang ghi: backend tu tam dung, man Ghi hien banner
    const stopUpd = startAutoUpdate(); // US-33: kiem nen sau vai giay, chi khi cong tu dong bat
    const SETTINGS_TABS: SettingsTabId[] = ["general", "translate", "shortcuts", "glossary", "subtitle", "usage", "drive", "javis", "account", "about", "permissions", "updates"];
    const unsub = [
      // Phim tat Hoi AI mo cua so rieng o Rust; man chinh chi con nhan lenh "mo Cai dat" tu cua so do (the Chua cau hinh).
      listen<{ action?: string; tab?: string }>("shell://deeplink", e => {
        if (e.payload?.action !== "settings") return;
        const tab = SETTINGS_TABS.find(t => t === e.payload?.tab) ?? "translate";
        app.settingsTab = tab; app.screen = "set";
      }),
      // record_toggle (ADR-22 QD-4): dang ghi thi dung; chua ghi thi sang man Ghi va yeu cau bat dau (man Ghi lo phan con lai).
      listen<api.MeetingView>("meeting://changed", e => onMeetingChanged(e.payload)),
      listen<api.GuardView>(GUARD_EVENT, e => onGuardChanged(e.payload)),
      listen<string>("meeting://open-card", () => { void refreshMeeting(); }),
      listen<null>("meeting://need-legal", () => openLegal()),
      listen<string>("shell://shortcut", e => { if (e.payload === "record_toggle") void recordToggle(); }),
      listen<NoticePayload>("shell://notice", e => {
        const p = e.payload;
        showToast(noticeText(p, k => { const v = tr(k); return v === k ? null : v; }, tr("notice.generic")), noticeDetail(p));
      }),
    ];
    return () => { window.removeEventListener("focus", onFocus); stopUpd(); stopDisk(); for (const u of unsub) void u.then(f => f()).catch(() => {}); };
  });
  async function recordToggle() {
    if (app.recording) { try { await api.sessionStop(); } catch (e) { showToast(tr("notice.generic"), api.errCode(e)); } return; }
    app.screen = "rec";
    app.recStartReq++;
  }
  // Rust giu "phien dang hoi" de phim tat Hoi AI mo dung phien (ADR-22 QD-2).
  $effect(() => { void app.viewingSession; void app.lastSession; void app.recording; void syncAskTarget(); });
  const bannerText = $derived($_("set.upd.banner", { values: { version: upd.info?.version ?? "" } }));
  const isPt = $derived($locale === "pt-PT");
  const dark = $derived(app.theme === "dark" || (app.theme === "system" && matchMedia("(prefers-color-scheme: dark)").matches));
</script>

<div class="app">
  <nav class="nav" aria-label={$_("nav.tools")}>
    {#each items as n (n.id)}
      <button type="button" class="ni {app.screen === n.id ? 'on' : ''}" aria-current={app.screen === n.id ? "page" : undefined} onclick={() => (app.screen = n.id)}>
        <Icon name={n.icon} /><span>{$_(n.key)}</span>
      </button>
    {/each}
    <div class="nsp"></div>
    <button type="button" class="ni {app.screen === 'set' ? 'on' : ''}" aria-current={app.screen === "set" ? "page" : undefined} onclick={() => (app.screen = "set")}>
      <Icon name="gear" /><span>{$_("nav.settings")}</span>
    </button>
    <div class="ntools">
      <button type="button" class="btn sm" aria-label="{isPt ? "PT" : "EN"}: {$_(isPt ? "ui.lang.to.en" : "ui.lang.to.pt")}" title={$_("ui.lang.btn")} onclick={() => api.setUiLocale(setLocale, isPt ? "en" : "pt-PT")}>
        <Icon name="globe" />{isPt ? "PT" : "EN"}
      </button>
      <button type="button" class="btn sm icon" aria-label={$_(dark ? "theme.to.light" : "theme.to.dark")} title={$_(dark ? "theme.dark.hint" : "theme.light.hint")}
        onclick={() => applyTheme(dark ? "light" : "dark")}>
        <Icon name={dark ? "moon" : "sun"} />
      </button>
    </div>
  </nav>
  <main class="main">
    {#if app.screen === "rec"}<Record />{:else if app.screen === "ses"}<Sessions />{:else}<Settings bind:tab={app.settingsTab} />{/if}
  </main>
</div>
{#if upd.phase === "ready" && !upd.dismissed && app.screen !== "set"}
  <div class="banner" role="status" data-testid="update-banner" style="position:fixed;right:12px;bottom:12px;z-index:30">
    <span>{bannerText}</span>
    <button type="button" class="btn sm primary" data-testid="update-banner-open" onclick={() => (app.screen = "set")}>{$_("set.upd.bannergo")}</button>
    <button type="button" class="btn sm" data-testid="update-banner-later" onclick={() => (upd.dismissed = true)}>{$_("set.upd.bannerlater")}</button>
  </div>
{/if}
<AskFab />
<Toast />
{#if upgradeDone.open}<UpgradeDone />{/if}
{#if firstRun.open}<FirstRun />{/if}
{#if permWelcome.open}<PermWelcome />{/if}
{#if whatsNew.open}<WhatsNew />{/if}
<MeetingDialogs />
<GuardDialog />
