// Lop gia cua Tauri cho test e2e. Dat o tang test, KHONG nam trong src/. Ham `installTauriMock` duoc tiem vao trang
// bang page.addInitScript truoc khi ung dung chay, nen phai tu chua (khong tham chieu bien ngoai).
//
// Mo phong dung hop dong that cua @tauri-apps/api/core:
//   - invoke(cmd, args) -> window.__TAURI_INTERNALS__.invoke
//   - Channel dung transformCallback; tin nhan gui xuong co dang { index, message } (dung thu tu), giong Rust.
// Moi lenh duoc ghi vao `__rlt.calls`; lenh la (khong co trong bang) bi tu choi va ghi vao `__rlt.unhandled` de test bat.

export interface MockSeed {
  locale: "en" | "vi" | "pt-PT";
  // Lan dau chay that: khong gieo `rlt.ui.locale` (app tu chon theo ngon ngu he dieu hanh), va `osLang` la danh sach navigator.languages.
  // Khi do `locale` chi la ngon ngu test KY VONG app tu chon.
  noLocaleSeed?: boolean;
  osLang?: string[];
  // Phien ban What's New da xem (khoa rlt.ui.whatsNewSeen), chi dat khi chua co gia tri (nhu locale).
  // Khong dat = "999.0.0" (da xem, de khong che cac test khac); null = lan mo dau tien (modal hien).
  whatsNewSeen?: string | null;
  hasKey: boolean;
  consent: boolean;
  aiKeys: { gemini: boolean; openai: boolean; compat?: boolean };
  // Nha cung cap da dong y gui TAI LIEU tu truoc (mac dinh khong ai: phai bam Dong y o hop dong y, giong ban that).
  aiDocConsent?: Record<string, boolean>;
  // Hanh dong nhanh co san luc mo (thay 3 chip mac dinh): origin null = chip tu tao. [] = khong co chip nao.
  aiChips?: { origin: string | null; name: string | null; prompt: string | null; window_minutes: number }[];
  // Phien chinh chua co dong loi noi nao: chip co khung thoi gian > 0 bi chan (AC-162.3), khung 0 van gui duoc.
  aiEmptyTranscript?: boolean;
  // Nha cung cap da dong y gui ANH tu truoc (rieng voi tai lieu, ADR-22 QD-9).
  aiImageConsent?: Record<string, boolean>;
  // Nha cung cap da dong y gui SESSION KHAC tu truoc (rieng voi tai lieu va anh, ADR-24).
  aiSesConsent?: Record<string, boolean>;
  sessions: unknown[];
  details: Record<string, unknown>;
  // Lenh -> ma loi se bi tu choi (chuoi ngan nhu Rust). Doi duoc trong luc chay bang __rlt.fail.
  fail: Record<string, string>;
  // Ban chup dong chu cua popup phu de (lenh subtitle_lines): cac dong da co truoc khi popup mo.
  subtitleLines?: unknown[];
  // Anh chup theo phien (lenh session_captures): sessionId -> CaptureRow[]. Mac dinh khong co anh.
  captures?: Record<string, unknown[]>;
  // So anh docx khong doc duoc ma session_export bao ve (mac dinh 0: khong canh bao).
  exportMissing?: number;
  // Cong tac "Speaker labels (experimental)" luc dau (record_prefs_get); mac dinh tat.
  speakerLabels?: boolean;
  // N-3 (AC-N3-07.7): true = backend bao 'nguoi dung cu chua xem thong bao nang cap' (Rust tra true chi khi hang so mac dinh BAT, cong tac tat, chua xem).
  speakerNotice?: boolean;
  // N-7: du an thuat ngu co san (de test chon du an o man Ghi).
  glossaryProjects?: { id: number; name: string }[];
  // N-5: trang thai nhac cuoc hop ban dau (mac dinh TAT, chua xac nhan phap ly, khong co app nao dang cho).
  meeting?: Partial<{ enabled: boolean; legalAck: boolean; invite: "none" | "pending" | "done"; silent: boolean; pendingApp: "zoom" | "teams" | null; permission: "unknown" | "denied" | "granted" | "elevated" }>;
  // Chong quen tat phien (spec qt-v1): ban chup GuardView ban dau (gop de len mac dinh). Doi trong luc chay bang __rlt.setGuard(patch).
  guard?: Record<string, unknown>;
  lease?: Record<string, unknown>;
  // N-2: bien ban co san theo phien va ngon ngu (mac dinh khong co bien ban nao). `doc` bo trong = ban nhap mau cua AI.
  minutes?: { sessionId: string; lang: "en" | "pt-PT"; doc?: any; hasAi?: boolean; hasPrev?: boolean }[];
  // Trang thai CLI gia ban dau (ai_cli_status), gop de len mac dinh; va cac cong tac cua cai CLI gia (KHONG cai that):
  // installNpmMissing = may khong co npm; installFail = lan cai gia thoat loi; installSteps = so lan poll truoc khi xong.
  cli?: Record<string, { path: string | null; version: string | null; status: string }>;
  installNpmMissing?: boolean;
  installFail?: boolean;
  installSteps?: number;
  // Usage Logs (stale-while-revalidate). cached = ban Soniox da luu (lenh usage_week_cached); live = so Soniox ma
  // usage_week_source tra ve; liveFail = ly do du phong cuc bo (vd "network") thay cho live; hold = giu usage_week_source
  // cho den khi test goi __rlt.releaseUsage(). Moi thoi diem la epoch giay. Mac dinh: khong cache, nguon tra du phong "no_key".
  usage?: { cached?: { costUsdMicros: number; fetchedAt: number }; live?: { costUsdMicros: number; fetchedAt: number }; liveFail?: string; hold?: boolean };
  // Google Drive: trang thai ban dau cua drive_connection_status va ket qua cua drive_sync_now.
  drive?: { state?: string; email?: string | null; builtin?: boolean };
  // Tai khoan (dang nhap Google): trang thai ban dau cua `account_status`. KHONG co Google that, KHONG co khoa that.
  // `signInResult`: "signed_in" (mac dinh) | "needs_terms" | "device_limit" = ket qua cua account_sign_in; `deleteError` = loi cua account_delete.
  account?: { configured?: boolean; state?: string; email?: string | null; plan?: string | null; remainingSeconds?: number | null; blockedV1?: boolean; simulated?: boolean; activeLease?: boolean; devices?: { deviceId: string; name: string; current: boolean }[]; signInResult?: string; deleteError?: string };
  // Quyen macOS (Welcome cap quyen). Mac dinh: da cap het (modal khong hien). mic: authorized|notDetermined|denied|restricted;
  // screen: granted|denied (doc nhanh); screenProbe = ket qua do that khi screen khong phai granted (denied|needsrestart|granted); ax: true|false.
  // Doi trong luc chay bang __rlt.setPerm({...}) (mo phong nguoi dung bat cong tac trong Cai dat He thong). micAnswer = ket qua hop thoai xin mic.
  perms?: { mic?: string; screen?: string; screenProbe?: string; ax?: boolean; micAnswer?: string };
  // Co dat thi ghi khoa "Dung hien lai" (rlt.ui.permWelcomeOff) truoc khi app chay.
  permWelcomeOff?: boolean;
  // Ban cap nhat ma update_check bao (US-33). Khong dat = khong co ban moi.
  update?: { version: string; notes?: string } | null;
  // Dong bo Javis (ADR-23): cau hinh ban dau (ghi de len mac dinh TAT, chua co token) va ket qua cua thu ket noi.
  javis?: Record<string, any>;
  javisTest?: { ok: boolean; code: string };
  driveSyncAll?: { total: number; synced: number; failed: number; waiting: number; oauthConnected: boolean };
  // Doi tuong ban dau cua cua so Hoi AI noi (lenh ask_target): trang `ask-ai.html` doc cai nay. Khong dat = chua co phien nao.
  askTarget?: { sessionId: string | null; summary?: boolean };
  // Hoi AI qua Javis (ADR-25): cau hinh ban dau cua mock 13 lenh `javis_ask_*` (KHONG phai Javis that, KHONG token that).
  // `token`: true = da luu mot token gia. Token chi vao mock qua javis_ask_set_token va khong bao gio duoc tra ra ngoai.
  // Huong dan lan dau (hoan-thien-1): true = KHONG danh dau "da xong" truoc khi app chay (mac dinh danh dau, de cac test khac khong bi che).
  firstRun?: boolean;
  // Han muc Soniox gia: ngan sach (micro-USD, null = chua dat) va da dung trong thang. Tra qua quota_get; doi trong luc chay bang __rlt.setQuota.
  quota?: { budgetMicros: number | null; usedMicros: number; stale?: boolean };
  // Dia gia (disk_status): so byte trong. Doi bang __rlt.setDisk({freeBytes}).
  disk?: { freeBytes: number | null };
  // Du lieu va sao luu (data_info) va bao cao nang cap (upgrade_report).
  dataInfo?: { dataDir: string; backups: { name: string; bytes: number; createdAt: string; keepUntil: string }[] };
  upgrade?: { fromVersion: number; toVersion: number; backupName: string | null; backupBytes: number; keptUntil: string | null; at: string } | null;
  javisAsk?: { syncOverlap?: boolean; baseUrl?: string; token?: boolean; consent?: boolean; agent?: string | null; project?: string | null; brains?: { label: string; path: string; state?: string }[]; defaultIndex?: number };
}

export function installTauriMock(seed: MockSeed): void {
  const w = window as unknown as Record<string, any>;
  const clone = <T>(v: T): T => JSON.parse(JSON.stringify(v));
  try {
    if (!seed.noLocaleSeed && !localStorage.getItem("rlt.ui.locale")) localStorage.setItem("rlt.ui.locale", seed.locale);
  } catch { /* bo qua */ }
  if (seed.osLang) {
    const langs = seed.osLang;
    Object.defineProperty(navigator, "languages", { get: () => langs, configurable: true });
    Object.defineProperty(navigator, "language", { get: () => langs[0], configurable: true });
  }
  try { if (seed.permWelcomeOff && localStorage.getItem("rlt.ui.permWelcomeOff") === null) localStorage.setItem("rlt.ui.permWelcomeOff", "1"); } catch { /* bo qua */ }
  try {
    const wn = seed.whatsNewSeen === undefined ? "999.0.0" : seed.whatsNewSeen;
    if (wn && localStorage.getItem("rlt.ui.whatsNewSeen") === null) localStorage.setItem("rlt.ui.whatsNewSeen", wn);
  } catch { /* bo qua */ }

  try { if (!seed.firstRun && localStorage.getItem("rlt.ui.firstRunDone") === null) localStorage.setItem("rlt.ui.firstRunDone", "1"); } catch { /* bo qua */ }

  const callbacks = new Map<number, (m: unknown) => void>();
  let nextCb = 1;
  const state: any = {
    hasKey: seed.hasKey,
    quota: { budgetMicros: null, usedMicros: 0, stale: false, ...(seed.quota ?? {}) } as { budgetMicros: number | null; usedMicros: number; stale: boolean },
    disk: { freeBytes: 120_000_000_000, ...(seed.disk ?? {}) } as { freeBytes: number | null },
    dataInfo: seed.dataInfo ?? { dataDir: "/Users/a/Library/Application Support/com.mmola.recorderlivetranslate", backups: [] as any[] },
    upgrade: seed.upgrade ?? null,
    consent: seed.consent,
    run: "idle",
    channelId: null as number | null,
    channelIndex: 0,
    lineCount: 0,
    lineIds: new Set<number>(),
    sessions: clone(seed.sessions),
    details: clone(seed.details),
    captures: clone(seed.captures ?? {}) as Record<string, any[]>,
    aiKeys: { ...seed.aiKeys },
    ai: {
      default_provider: null, context_max_chars: 60000, doc_context_max_chars: 40000, ses_context_max_chars: 40000, send_speaker_names: false, context_max_turns: 10,
      models: { gemini: "gemini-2.5-flash", openai: "gpt-4.1-mini", ollama: "qwen2.5:1.5b", compat: "", claude_cli: "", codex_cli: "", antigravity_cli: "" } as Record<string, string>,
      compatUrl: "http://localhost:1234/v1",
      compatModels: ["qwen2.5-7b-instruct", "llama-3.1-8b"] as string[],
      my_name: null as string | null, reply_lang_mode: "target", reply_lang_fixed: null as string | null,
    },
    // Hanh dong nhanh (US-160): bang ai_chips gia. origin null = chip tu tao; name/prompt null = theo mac dinh cua origin.
    chips: (seed.aiChips ?? [
      { origin: "summary", name: null, prompt: null, window_minutes: 0 },
      { origin: "explain", name: null, prompt: null, window_minutes: 0 },
      { origin: "action_items", name: null, prompt: null, window_minutes: 0 },
    ]).map((c, i) => ({ id: i + 1, ...c })) as { id: number; origin: string | null; name: string | null; prompt: string | null; window_minutes: number }[],
    emptyTranscript: !!seed.aiEmptyTranscript,
    nextChip: (seed.aiChips ?? [1, 2, 3]).length + 1,
    // Dang nhap CLI gia: chi du lieu gia, KHONG BAO GIO dung link/ma that.
    login: null as null | { phase: string; url: string | null; device_code: string | null; error: string | null; needs_code: boolean; remaining_secs: number; provider: string },
    loginCalls: [] as string[],
    loginPolls: 0,
    // Trang thai CLI gia (ai_cli_status): chi duong dan/phien ban gia, khong cham CLI that.
    cli: {
      claude_cli: { path: "/opt/homebrew/bin/claude", version: "2.1.332 (Claude Code)", status: "not_logged_in" },
      codex_cli: { path: "/opt/homebrew/bin/codex", version: "codex-cli 0.166.0", status: "not_logged_in" },
      antigravity_cli: { path: null, version: null, status: "not_installed" },
      ...(seed.cli ?? {}),
    } as Record<string, { path: string | null; version: string | null; status: string }>,
    // Cai CLI gia: chi ghi nhan lenh goi, khong chay gi. Lenh/trang cai la hang so, giong backend that.
    install: null as null | { provider: string; phase: string; error: string | null; tail: string[]; remaining_secs: number },
    installCalls: [] as string[],
    installPolls: 0,
    usageCleared: false,
    aiConsent: {} as Record<string, boolean>,
    // Tai lieu (ADR-21): thu vien gia, gan theo cuoc chat, dong y rieng cho tai lieu.
    aiDocConsent: { ...(seed.aiDocConsent ?? {}) } as Record<string, boolean>,
    // Anh dan vao (ADR-22 phan 3): kho RAM gia; anh chi o day, KHONG vao lich su (tin chi co `image_count`).
    aiImageConsent: { ...(seed.aiImageConsent ?? {}) } as Record<string, boolean>,
    // Session phu (ADR-24): dong y rieng, danh sach gan theo cuoc chat (thu tu gan = S2..S4).
    aiSesConsent: { ...(seed.aiSesConsent ?? {}) } as Record<string, boolean>,
    sesAttached: {} as Record<number, string[]>,
    images: [] as { id: number; bytes: number }[],
    nextImage: 1,
    docs: [] as any[],
    docAttached: {} as Record<number, number[]>,
    nextDoc: 1,
    convs: [] as any[],
    msgs: {} as Record<number, any[]>,
    listeners: [] as { event: string; id: number; cb: number }[],
    nextConv: 1,
    jv: (() => {
      const j = seed.javisAsk ?? {};
      const brains = (j.brains ?? []).map((b, i) => ({ brain_id: i + 1, label: b.label, path: b.path, server_path: null, verify_state: b.state ?? "unverified", verified_at: null, is_default: i === (j.defaultIndex ?? 0) }));
      return { base_url: j.baseUrl ?? null, lan_confirmed: false, agent: j.agent ?? null, project: j.project ?? null, token_saved: !!j.token, consent: !!j.consent, syncOverlap: !!j.syncOverlap, brains, nextBrain: brains.length + 1, lastCheck: null as string | null, lastVersion: null as string | null };
    })(),
    nextMsg: 1,
    exportMissing: seed.exportMissing ?? 0,
    shortcuts: [
      ["quick_translate", "CommandOrControl+Shift+T"], ["inline_translate", "CommandOrControl+Shift+I"], ["ask_ai", "CommandOrControl+Shift+A"],
      ["region_capture", "CommandOrControl+Shift+S"], ["subtitle_toggle", "CommandOrControl+Alt+L"], ["record_toggle", "CommandOrControl+Alt+R"],
      ["main_toggle", "CommandOrControl+Alt+O"], ["screenshot_translate", "CommandOrControl+Alt+T"],
    ].map(([action, accelerator]) => ({ action, accelerator, enabled: true, registered: true, error_key: null, error_detail: null })) as any[],
    askTarget: { sessionId: seed.askTarget?.sessionId ?? null, summary: !!seed.askTarget?.summary, seq: 1 } as { sessionId: string | null; summary: boolean; seq: number },
    askPrefs: { shareScreen: false },
    // Cai dat cua so phu de (Rust: SubtitleSettings). Tran do trong suot 28 khop OPACITY_MAX (alpha nen >= 0,72).
    subtitle: { display_mode: "bilingual", font_size_pt: 24, source_color: "#FFFFFF", translation_color: "#FFD60A", opacity_percent: 28, hidden_from_capture: false, position_locked: false, click_through: false } as any,
    speakerLabels: seed.speakerLabels ?? false,
    speakerNotice: seed.speakerNotice ?? false,
    // N-7: thuat ngu theo pham vi (Chung / Du an / Cuoc hop). Du lieu gia, nho trong bo nho cua trang.
    // N-2: bien ban (Rust: minutes_* va ai_minutes_*). Khoa = `${sessionId}|${lang}`; moi muc giu doc hien tai, ban AI goc va ban truoc.
    // N-5: ban chup MeetingView (nguon su that o Rust `meeting_*`); cac lenh tra ve ban chup moi sau moi thay doi.
    meeting: { enabled: false, legalAck: false, invite: "none", apps: [{ id: "zoom", name: "Zoom", muted: false }, { id: "teams", name: "Microsoft Teams", muted: false }], silent: false, snoozedUntilMs: null, pendingApp: null, permission: "unknown", ...(seed.meeting ?? {}) } as any,
    // Chong quen tat phien: ban chup GuardView (nguon su that o Rust `guard_*`).
    guard: { mode: "byok", afterMin: 10, options: [5, 10, 15, 20, 30, 45, 60, 90, 120], canTurnOff: true, channelOn: false, clamped: false, prompt: null, lastEnd: null, notice: null, ...(seed.guard ?? {}) } as any,
    minutes: {} as Record<string, { lang: string; doc: any; aiDoc: any | null; prev: any | null; provider: string | null }>,
    gloss: { terms: [] as any[], projects: (seed.glossaryProjects ?? []).map(p => ({ ...p, note: null, useGlobal: true, sendToSoniox: true, sendToAi: true })) as any[], nextId: 100, sessionProject: {} as Record<string, number | null> },
    segment: { mergeEnabled: true, pauseSeconds: 10, maxWords: 70, maxDurationSeconds: 60 },
    liveSpeakers: {} as Record<string, any[]>,
    n3: {} as Record<string, { manual: Record<number, string>; merged: Record<string, string> }>,
    perms: { mic: "authorized", screen: "granted", screenProbe: "denied", ax: true, micAnswer: "authorized", ...(seed.perms ?? {}) } as any,
    drive: { state: "disconnected", email: null, builtin: false, ...(seed.drive ?? {}) } as any,
    account: {
      configured: true, state: "signed_out", email: null, plan: null, remainingSeconds: null, blockedV1: true, simulated: true,
      devices: [] as any[], activeLease: false, signingIn: false, ...(seed.account ?? {}),
    } as any,
    // Lease dich vu (`lease_run`): chi co su kien `lease://changed`, khong co lenh. `startError` = ma loi khi xin lease dau.
    lease: { startError: null as string | null, ...(seed.lease ?? {}) } as any,
    // Gia lap lenh javis_*: token KHONG bao gio duoc luu hay tra ve, chi bat co `hasToken` (giong Rust).
    javis: {
      enabled: false, baseUrl: null, hookId: null, brainLabel: null, intervalSec: 15, blockMinutes: 30, sendTitle: true,
      consentValid: false, consentVersion: "2026-12", hasToken: false, blocks: [],
      status: { state: "off", pending: 0, failed: 0, waitingNetwork: 0, delivered: 0, lastDeliveredAt: null, lastErrorCode: null, backfillDone: 0, backfillTotal: 0 },
      ...(seed.javis ?? {}),
    } as any,
  };
  const rlt: any = { calls: [] as { cmd: string; args: any }[], unhandled: [] as string[], state, fail: { ...seed.fail }, delay: {} as Record<string, number> };
  w.__rlt = rlt;
  rlt.update = seed.update ?? null;
  // Tai lieu da co san trong thu vien (khong gan vao cuoc chat nao), de test nut "Add" cua Saved documents.
  rlt.addLibDoc = (name: string, format = "pdf") => { state.docs.push({ document_id: state.nextDoc++, display_name: name, format, page_count: 3, md_chars: 1200, est_tokens: 400, original_bytes: 900, warnings: [], created_at: "2026-11-14T10:00:00Z", last_used_at: null }); };
  rlt.setUpdate = (u: any) => { rlt.update = u; };
  rlt.setPerm = (p: any) => { Object.assign(state.perms, p); };
  // Chong quen tat phien: doi ban chup va phat su kien toan cuc `guard://changed` nhu Rust.
  rlt.setGuard = (patch: any) => { Object.assign(state.guard, patch); rlt.emitEvent("guard://changed", JSON.parse(JSON.stringify(state.guard))); };
  // Lease dich vu: phat `lease://changed` nhu Rust (ban chup LeaseView, camelCase, khong co khoa).
  rlt.setLease = (patch: any) => {
    const base = { active: true, warn: null, offline: false, autoRetryExhausted: false, fatal: null, resetsAt: null, capType: null, capWarn: false, capWarn5: false, capReached: false, remainingSeconds: null };
    state.lease.view = { ...(state.lease.view ?? base), ...patch };
    rlt.emitEvent("lease://changed", JSON.parse(JSON.stringify(state.lease.view)));
  };
  rlt.setQuota = (q: any) => { Object.assign(state.quota, q); };
  rlt.setDisk = (d: any) => { Object.assign(state.disk, d); };
  rlt.subtitleLines = clone(seed.subtitleLines ?? []);

  rlt.usage = clone(seed.usage ?? {});
  rlt.emit = (event: unknown) => {
    const ev = event as any;
    if (ev && ev.kind === "line") {
      state.lineIds.add(ev.line.captionLineId); state.lineCount = state.lineIds.size;
      // Backend that luu dong chot vao store: `session_lines` doc lai tu day.
      state.lines = (state.lines ?? []).filter((l: any) => l.captionLineId !== ev.line.captionLineId).concat([ev.line]);
    }
    if (ev && ev.kind === "speaker") {
      const l = (state.liveSpeakers["sess-live"] ??= []);
      if (!l.some((x: any) => x.speakerKey === ev.speakerKey)) l.push({ speakerKey: ev.speakerKey, streamTag: ev.streamTag, ordinal: ev.ordinal, displayName: null });
    }
    const cb = callbacks.get(state.channelId);
    if (!cb) throw new Error("khong co Channel dang mo");
    cb({ index: state.channelIndex++, message: event });
  };
  // Su kien Tauri (listen): giong `plugin:event|listen`; test phat bang __rlt.emitEvent(ten, payload).
  rlt.emitEvent = (event: string, payload: unknown) => {
    for (const l of state.listeners.filter((x: any) => x.event === event)) callbacks.get(l.cb)?.({ event, id: l.id, payload });
  };
  w.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() { /* khong can */ } };
  const emitState = (s: string) => { state.run = s; rlt.emit({ kind: "state", state: s }); };

  // Giong `doc_needs_no_consent` cua Rust: Ollama / compat loopback khong can dong y gui session khac.
  const sesConsentOf = (p: string) => !!state.aiSesConsent[p] || p === "ollama" || (p === "compat" && /^https?:\/\/(localhost|127\.0\.0\.1|\[::1\])(:|\/|$)/i.test(state.ai.compatUrl));
  const aiSettings = () => ({
    default_provider: state.ai.default_provider,
    context_max_chars: state.ai.context_max_chars,
    doc_context_max_chars: state.ai.doc_context_max_chars,
    ses_context_max_chars: state.ai.ses_context_max_chars,
    send_speaker_names: state.ai.send_speaker_names,
    context_max_turns: state.ai.context_max_turns,
    providers: (["gemini", "openai", "ollama", "compat", "claude_cli", "codex_cli", "antigravity_cli"] as const).map(p => ({
      provider: p, model_name: state.ai.models[p], has_key: p === "claude_cli" || p === "codex_cli" || p === "antigravity_cli" ? true : p === "ollama" ? false : !!(state.aiKeys as any)[p],
      base_url: p === "ollama" ? "http://localhost:11434" : p === "compat" ? state.ai.compatUrl : null,
      // Loopback (LM Studio tren may nay) coi nhu da dong y (AC-57.10); dia chi khac can dong y.
      // Ollama/compat o may nay (loopback) khong can dong y gui tai lieu; con lai can dong y rieng.
      doc_consented: !!state.aiDocConsent[p] || (p === "ollama") || (p === "compat" && /^https?:\/\/(localhost|127\.0\.0\.1|\[::1\])(:|\/|$)/i.test(state.ai.compatUrl)),
      // Loopback (Ollama/compat o may nay) khong can dong y gui anh; Ollama Cloud va moi CLI thi can. CLI Claude/Antigravity chua doc anh; Codex doc anh qua `exec -i` (cli::CODEX_IMAGES).
      image_consented: !!state.aiImageConsent[p] || (p === "ollama") || (p === "compat" && /^https?:\/\/(localhost|127\.0\.0\.1|\[::1\])(:|\/|$)/i.test(state.ai.compatUrl)),
      ses_consented: sesConsentOf(p),
      accepts_images: !(p === "claude_cli" || p === "antigravity_cli"),
      consented: p === "compat" ? (!!state.aiConsent[p] || /^https?:\/\/(localhost|127\.0\.0\.1|\[::1\])(:|\/|$)/i.test(state.ai.compatUrl)) : !!state.aiConsent[p],
    })),
    my_name: state.ai.my_name, reply_lang_mode: state.ai.reply_lang_mode, reply_lang_fixed: state.ai.reply_lang_fixed,
  });

  // ---- Hanh dong nhanh: giong luat cua crates/rlt-ai/src/chips.rs (gioi han, trung ten, bien la, vi tri 1..n) ----
  const CHIP_DEF: Record<string, { en: string; pt: string; prompt: string; win: number }> = {
    summary: { en: "Summarise", pt: "Resumir", win: 0, prompt: "Summarise this transcript in 5 bullet points, naming the key decisions and who is responsible. Reply in %reply_lang%." },
    explain: { en: "Explain", pt: "Explicar", win: 0, prompt: "Explain the selected passage in simple language; if nothing is selected, explain the most recent content. Reply in %reply_lang%." },
    action_items: { en: "Action items", pt: "Tarefas", win: 0, prompt: "List the action items in the transcript, with the owner and deadline when available. Reply in %reply_lang%." },
    what_now: { en: "What now", pt: "E agora?", win: 10, prompt: "You are helping %my_name% during a live meeting (%session_lang_pair%). Focus on the last %recent_minutes% minutes (from %recent_from%). Write each part in %reply_langs%, in that order." },
  };
  const CHIP_VARS = ["source_lang", "target_lang", "ui_lang", "session_lang_pair", "reply_lang", "reply_langs", "my_name", "speakers", "now", "recent_from", "recent_minutes"];
  const CHIP_SAMPLE: Record<string, string> = { source_lang: "English", target_lang: "Portuguese (Portugal)", ui_lang: "English", session_lang_pair: "English to Portuguese (Portugal)", reply_lang: "Portuguese (Portugal)", reply_langs: "Vietnamese, then English", my_name: "Ana", speakers: "S1: Ana; S2: Rui", now: "00:42", recent_from: "00:32", recent_minutes: "10" };
  const chipName = (c: any, ui: string) => c.name ?? (c.origin ? (ui === "pt-PT" ? CHIP_DEF[c.origin].pt : CHIP_DEF[c.origin].en) : "");
  const chipPrompt = (c: any) => c.prompt ?? (c.origin ? CHIP_DEF[c.origin].prompt : "");
  const chipDto = (c: any, i: number, ui = "en") => ({
    id: c.id, position: i + 1, origin: c.origin, name: c.name, prompt: chipPrompt(c), prompt_is_default: c.prompt === null && !!c.origin,
    window_minutes: c.window_minutes, can_reset: !!c.origin && (c.name !== null || c.prompt !== null || c.window_minutes !== CHIP_DEF[c.origin].win),
  });
  const chipsState = () => ({ chips: state.chips.map((c: any, i: number) => chipDto(c, i)), max: 8, my_name: state.ai.my_name, reply_lang_mode: state.ai.reply_lang_mode, reply_lang_fixed: state.ai.reply_lang_fixed, latest_session_id: state.sessions.length ? (state.sessions as any[])[0].sessionId : null });
  const chipVarsIn = (p: string) => { const out: string[] = []; for (const m of p.matchAll(/%([a-z_]+)%/g)) out.push(m[1]); return out; };
  const chipIssues = (own: number | null, name: string, prompt: string, win: number, ui: string) => {
    const iss: any[] = [];
    const n = name.split(/\s+/).filter(Boolean).join(" ");
    if (!n) iss.push({ code: "name_empty" });
    else if ([...n].length > 24) iss.push({ code: "name_long" });
    else if (state.chips.some((c: any) => c.id !== own && chipName(c, ui).toLowerCase() === n.toLowerCase())) iss.push({ code: "name_dup" });
    const pl = [...prompt.trim()].length;
    if (!pl) iss.push({ code: "prompt_empty" }); else if (pl > 1000) iss.push({ code: "prompt_long" });
    if (!Number.isInteger(win) || win < 0 || win > 120) iss.push({ code: "window_range" });
    const unk = chipVarsIn(prompt.replace(/%%/g, "")).filter(v => !CHIP_VARS.includes(v));
    if (unk.length) iss.push({ code: "var_unknown", names: unk, hint: CHIP_VARS.find(v => v.startsWith(unk[0].slice(0, 3))) ?? "reply_lang" });
    return iss;
  };
  const chipExpand = (prompt: string) => prompt.replace(/%%/g, "\u0000").replace(/%([a-z_]+)%/g, (_m, v) => CHIP_SAMPLE[v] ?? "%" + v + "%").replace(/\u0000/g, "%");
  const chipOrigin = (id: number) => state.chips.find((c: any) => c.id === id);
  // Cau hoi cua chip: ten hien + prompt da thay bien (giong `resolve`), dung cho ai_ask.
  const chipAsk = (id: number | null | undefined, ui: string) => {
    if (id == null) return null;
    const c = chipOrigin(id);
    if (!c) throw "chip_not_found";
    if (state.emptyTranscript && c.window_minutes > 0) throw "chip_no_content";
    return { chip: c, label: chipName(c, ui), text: chipExpand(chipPrompt(c)) };
  };

  // Giong `require_doc_consent` cua Rust: dinh kem tai lieu vao cuoc chat can nha cung cap CUA CUOC CHAT da dong y gui tai lieu (Ollama/compat loopback khong can).
  const docConsentOk = (p: string) => aiSettings().providers.find((x: any) => x.provider === p)?.doc_consented === true;
  const sesAttachedDto = (convId: number) => (state.sesAttached[convId] ?? []).map((id: string, i: number) => {
    const r = state.sessions.find((x: any) => x.sessionId === id);
    return { session_id: id, title: r?.title ?? id, started_at: r?.startedAt ?? "", duration_ms: r?.durationMs ?? null, target_lang: r?.targetLang ?? "", listen_langs: "en", has_text: (r?.lines ?? 0) > 0, live: r?.status === "recording", label: "S" + (i + 2) };
  });
  const convProvider = (id: number) => state.convs.find((c: any) => c.conversation_id === id)?.provider ?? "gemini";

  const lineText = (l: any) => `${l.sourceText ?? ""} ${l.translatedText ?? ""}`.toLowerCase();

  const localWeek = (wk: number, reason: string) => {
    const ms = wk === 0 && !state.usageCleared ? [0, 1_800_000, 3_600_000, 900_000, 5_400_000, 0, 0] : [0, 0, 0, 0, 0, 0, 0];
    const total = ms.reduce((x, y) => x + y, 0);
    return {
      source: "local", basis: "local", reason, weekStart: "2026-11-09", weekEnd: "2026-11-15",
      days: ms.map((audioMs, i) => ({ date: "2026-11-" + String(9 + i).padStart(2, "0"), audioMs, costUsdMicros: Math.round(audioMs * 0.07), apiCostUsdMicros: 0, playgroundCostUsdMicros: 0, requests: audioMs ? 1 : 0 })),
      totalCostUsdMicros: Math.round(total * 0.07), totalAudioMs: total, apiCostUsdMicros: 0, playgroundCostUsdMicros: 0, totalRequests: total ? 4 : 0,
      models: [], estimated: true, cached: false, fetchedAt: 0, sessionsCount: total ? 4 : 0, failedStartCount: 0,
    };
  };
  const sonioxWeek = (cost: number, fetchedAt: number, cached: boolean) => {
    const ms = [0, 1_200_000, 2_400_000, 600_000, 3_600_000, 0, 0];
    return {
      source: "soniox", basis: "local", tzOffsetSecs: 0, reason: null, weekStart: "2026-11-09", weekEnd: "2026-11-15",
      days: ms.map((audioMs, i) => ({ date: "2026-11-" + String(9 + i).padStart(2, "0"), audioMs, costUsdMicros: Math.round(cost / 4), apiCostUsdMicros: Math.round(cost / 4), playgroundCostUsdMicros: 0, requests: audioMs ? 1 : 0 })),
      totalCostUsdMicros: cost, totalAudioMs: ms.reduce((x, y) => x + y, 0), apiCostUsdMicros: cost, playgroundCostUsdMicros: 0, totalRequests: 4,
      models: [{ model: "stt-rt-v4", costUsdMicros: cost, audioMs: 7_800_000, requests: 4 }], estimated: false, cached, fetchedAt, sessionsCount: 0, failedStartCount: 0,
    };
  };


  // ---- Hoi AI qua Javis (mock): KHONG Javis that, KHONG token that. Moi tra ve deu khong chua token. ----
  rlt.jvTokens = [] as string[]; // cac token gia ma giao dien da gui di (de test kiem chung la chi di mot chieu)
  rlt.jvTest = { ok: true, version: "0.686.7" } as { ok: boolean; version?: string | null; code?: string };
  rlt.jvVerify = { state: "verified", reported: null } as { state: string; reported: string | null };
  rlt.jvScenario = "ok" as string; // ok | mismatch | unconfirmed | hold | fail:<ma>
  rlt.jvAsks = [] as any[];
  const jvClass = (u: string) => {
    if (/^https:\/\//i.test(u)) return "https";
    if (/^http:\/\/(localhost|127\.0\.0\.1|\[::1\])(:|\/|$)/i.test(u)) return "loopback";
    if (/^http:\/\/(10\.|192\.168\.|172\.(1[6-9]|2\d|3[01])\.)/.test(u)) return "lan";
    if (/^http:\/\//i.test(u)) return "insecure";
    return "invalid";
  };
  const jvDef = () => state.jv.brains.find((b: any) => b.is_default) ?? null;
  const jvCfg = () => ({
    base_url: state.jv.base_url, url_class: state.jv.base_url ? jvClass(state.jv.base_url) : null, lan_confirmed: state.jv.lan_confirmed,
    agent: state.jv.agent, project: state.jv.project, default_brain_id: jvDef()?.brain_id ?? null,
    token_saved: state.jv.token_saved, token_saved_at: state.jv.token_saved ? "2026-12-06T07:00:00Z" : null,
    consent_version: state.jv.consent ? "1" : null, consent_current: state.jv.consent, doc_consent_current: false,
    verify_consent_version: null, image_consent_version: null, last_check_at: state.jv.lastCheck, last_server_version: state.jv.lastVersion,
    brains: clone(state.jv.brains),
  });
  const jvStatus = () => {
    const b = jvDef();
    const reason = !state.jv.base_url ? "javis_not_configured" : !b ? "javis_no_brain" : !state.jv.token_saved ? "no_key" : !state.jv.consent ? "consent_required" : null;
    return { ready: reason === null, reason, token_saved: state.jv.token_saved, consent_current: state.jv.consent, doc_consent_current: false,
      default_brain_id: b?.brain_id ?? null, default_brain_state: b?.verify_state ?? null, default_brain_label: b?.label ?? null, default_brain_path: b?.path ?? null, agent: state.jv.agent, sync_overlap: state.jv.syncOverlap };
  };
  const jvSend = (ch: number | undefined, i: number, m: any) => { if (ch !== undefined) callbacks.get(ch)?.({ index: i, message: m }); };
  const javisAsk = async (a: any) => {
    const p = a.params;
    const chipA = chipAsk(p.chip_id, p.ui_lang ?? "en");
    const st = jvStatus();
    if (!st.ready) throw st.reason === "consent_required" ? "consent_required" : "provider_not_configured";
    if ((p.attach_image_ids ?? []).length) throw "javis_no_images";
    if ((p.attach_session_ids ?? []).length) throw "javis_no_other_sessions";
    let conv = state.convs.find((c: any) => c.conversation_id === p.conversation_id);
    if (!conv) {
      conv = { conversation_id: state.nextConv++, session_id: p.session_id, provider: "javis", model_name: "javis", title: p.text ?? chipA?.label, updated_at: "2026-12-06T08:00:00Z" };
      state.convs.push(conv); state.msgs[conv.conversation_id] = [];
    }
    const list = state.msgs[conv.conversation_id];
    const mk = (role: string, content: string, reply: number | null, model: string | null) => ({
      message_id: state.nextMsg++, conversation_id: conv.conversation_id, role, reply_to_message_id: reply, chip_kind: null,
      content, status: "completed", model_name: model, error_code: null, context_truncated: null, image_count: 0,
    });
    const u = mk("user", p.text ?? chipA!.text, null, null);
    const ai: any = mk("assistant", "", u.message_id, "javis");
    list.push(u, ai);
    rlt.jvAsks.push({ text: p.text, provider: p.provider, conversation_id: p.conversation_id, attach_document_ids: p.attach_document_ids ?? [], attach_image_ids: p.attach_image_ids ?? [], attach_session_ids: p.attach_session_ids ?? [] });
    const ch = a.onUpdate?.id;
    let k = 0;
    const fin = (status: string, code: string | null, text = "") => {
      ai.status = status; ai.error_code = code; ai.content = text;
      return { conversation_id: conv.conversation_id, user_message_id: u.message_id, assistant_message_id: ai.message_id, status, error_code: code, text, doc_refs: [], context_doc_truncated: false, ses_refs: [], context_ses_truncated: false };
    };
    const sc: string = rlt.jvScenario;
    if (sc === "hold") {
      jvSend(ch, k++, { assistant_message_id: ai.message_id, text: "Reading the brain", kind: "status" });
      const how = await new Promise<string>(res => { rlt.jvRelease = (h: string) => { rlt.jvRelease = undefined; res(h); }; rlt.jvStill = () => jvSend(ch, k++, { assistant_message_id: ai.message_id, text: "", kind: "still_working" }); });
      if (how === "cancel") return fin("failed", "provider_cancelled");
    }
    if (sc.startsWith("fail:")) return fin("failed", sc.slice(5));
    jvSend(ch, k++, { assistant_message_id: ai.message_id, text: "Reading the brain", kind: "status" });
    jvSend(ch, k++, { assistant_message_id: ai.message_id, text: "Writing the answer", kind: "status" });
    const reply = "Javis answer to: " + (p.text ?? chipA!.label);
    if (sc === "mismatch") {
      jvSend(ch, k++, { assistant_message_id: ai.message_id, text: "mismatch", kind: "brain_check", detail: "/srv/javis/brains/Other" });
      return fin("failed", "javis_wrong_brain");
    }
    jvSend(ch, k++, { assistant_message_id: ai.message_id, text: reply, kind: "text" });
    jvSend(ch, k++, { assistant_message_id: ai.message_id, text: sc === "unconfirmed" ? "unconfirmed" : "match", kind: "brain_check" });
    return fin("completed", null, reply);
  };
  // N-2: bien ban. Ban AI mau co hai y, mot viec co nguoi phu trach va han nop, moc nguon 00:12.
  const minBlankDoc = () => ({ version: 1, summary: { text: "", origin: "user", excluded: false }, points: [], actions: [], notes: { text: "", origin: "user", excluded: false }, removed_count: 0, translated: false });
  const minAiDoc = () => ({
    version: 1,
    summary: { text: "The team agreed to ship on Friday. <b>not bold</b>", origin: "ai", excluded: false },
    points: [
      { id: 1, text: "Ship Friday", origin: "ai", excluded: false, refs: ["00:12"] },
      { id: 2, text: "Budget approved", origin: "ai", excluded: false, refs: [] },
    ],
    actions: [{ id: 1, task: "Ana sends the release notes", origin: "ai", owner: "Ana", owner_origin: "ai", due: "Friday", due_origin: "ai", removed_owner: null, removed_due: null, excluded: false, refs: ["00:12"] }],
    notes: { text: "", origin: "ai", excluded: false },
    removed_count: 0, translated: false,
  });
  const minOut = (sessionId: string, lang: string) => {
    const m = state.minutes[sessionId + "|" + lang];
    if (!m) return null;
    const d = m.doc;
    const unrev = (d.summary.text.trim() !== "" && d.summary.origin === "ai" && !d.summary.excluded ? 1 : 0)
      + d.points.filter((x: any) => x.origin === "ai" && !x.excluded).length + d.actions.filter((x: any) => x.origin === "ai" && !x.excluded).length;
    return { lang: m.lang, doc: clone(d), hasAi: !!m.aiDoc, hasPrev: !!m.prev, provider: m.provider, updatedAt: "2026-11-20T10:00:00Z", unreviewed: unrev };
  };
  for (const m of seed.minutes ?? []) {
    const doc = clone(m.doc ?? minAiDoc());
    state.minutes[m.sessionId + "|" + m.lang] = { lang: m.lang, doc, aiDoc: m.hasAi === false ? null : clone(doc), prev: m.hasPrev ? clone(minBlankDoc()) : null, provider: "gemini" };
  }
  const handlers: Record<string, (a: any, opt?: any) => unknown> = {
    consent_get: () => state.consent,
    consent_accept: () => { state.consent = true; },
    soniox_has_api_key: () => state.hasKey,
    soniox_save_api_key: () => { state.hasKey = true; },
    soniox_clear_api_key: () => { state.hasKey = false; },
    soniox_test_connection: () => undefined,
    soniox_diag_realtime: () => ({ ok: false, code: "network", detail: "connect/tls_cert: invalid peer certificate: UnknownIssuer", elapsedMs: 120 }),
    diag_open_logs: () => "C:\\Users\\a\\AppData\\Roaming\\com.mmola.recorderlivetranslate\\logs",
    permissions_status: () => ({ mic: state.perms.mic, screen: state.perms.screen }),
    mic_permission_request: () => { state.perms.mic = state.perms.micAnswer; return state.perms.mic; },
    screen_permission_check: () => (state.perms.screen === "granted" ? "granted" : state.perms.screenProbe),
    open_system_settings: () => undefined,
    restart_app: () => undefined,
    // US-33: ban moi dat bang __rlt.setUpdate({version, notes}) hoac seed.update; khong co = "da moi nhat". Loi dat qua __rlt.fail (update_signature...).
    update_check: () => (rlt.update ? { version: rlt.update.version, currentVersion: "0.1.0", notes: rlt.update.notes ?? null, pubDate: null } : null),
    update_download: (a) => {
      const ch = Number(String(a.onEvent?.id ?? a.onEvent));
      for (const downloaded of [250_000, 500_000, 1_000_000]) callbacks.get(ch)?.({ kind: "progress", downloaded, total: 1_000_000 });
      callbacks.get(ch)?.({ kind: "finished" });
    },
    update_install: () => { rlt.installed = (rlt.installed ?? 0) + 1; },
    // settings.auto_update_enabled (cot DB that); mac dinh 1.
    update_auto_get: () => localStorage.getItem("__mock.autoUpdateDb") !== "0", // song qua reload nhu mot cot DB
    update_auto_set: (a) => { localStorage.setItem("__mock.autoUpdateDb", a.on ? "1" : "0"); },
    // Hop dong: Rust `RecordPrefs` co `speakerLabels` (mac dinh false); `record_prefs_set` tra `recording_locked` neu dang ghi va cong tac doi (records::set_prefs_checked).
    record_prefs_get: () => ({ targetLang: "pt-PT", listenLangs: ["en"], mode: "mixed", uiLanguage: "pt-PT", speakerLabels: state.speakerLabels }),
    record_prefs_set: (a) => {
      if (state.run !== "idle" && a.prefs.speakerLabels !== state.speakerLabels) throw "recording_locked";
      state.speakerLabels = a.prefs.speakerLabels === true;
    },
    // Hop dong: Rust `SegmentPrefs` (settings.segment_*): mac dinh bat, nghi 10 s, 70 tu, 60 s; Rust tu choi ngoai khoang (prefs_invalid). Doi luc dang ghi van duoc.
    segment_prefs_get: () => clone(state.segment),
    segment_prefs_set: (a) => {
      const p = a.prefs;
      if (p.pauseSeconds < 1 || p.pauseSeconds > 30 || p.maxWords < 30 || p.maxWords > 120 || p.maxWords % 5 || p.maxDurationSeconds < 20 || p.maxDurationSeconds > 120 || p.maxDurationSeconds % 5) throw "prefs_invalid";
      state.segment = clone(p);
      (window as any).__segSaved = ((window as any).__segSaved ?? 0) + 1;
    },
    // Hop dong: Rust `speakers_list(session_id) -> Vec<SpeakerRow>` va `speaker_rename(session_id, speaker_key, display_name)`:
    // cat/gop khoang trang, rong = xoa ten, > 24 ky tu = speaker_name_invalid, trung ten nguoi khac (khong phan biet hoa thuong) = speaker_name_duplicate.
    speakers_list: (a) => clone(state.details[a.sessionId]?.speakers ?? state.liveSpeakers[a.sessionId] ?? []),
    speaker_rename: (a) => {
      const list: any[] | undefined = state.details[a.sessionId]?.speakers ?? state.liveSpeakers[a.sessionId];
      const sp = list?.find((x: any) => x.speakerKey === a.speakerKey);
      if (!sp) throw "not_found";
      const name = String(a.displayName).split(/\s+/).filter(Boolean).join(" ");
      if ([...name].length > 24) throw "speaker_name_invalid";
      if (name && list!.some((x: any) => x.speakerKey !== a.speakerKey && (x.displayName ?? "").toLowerCase() === name.toLowerCase())) throw "speaker_name_duplicate";
      sp.displayName = name || null;
    },
    // N-3: sua / gop nhan nguoi noi. Du lieu gia: nhan sua tay theo dong va quan he gop theo nguoi noi, session_get tinh nhan hieu luc.
    speaker_notice_get: () => !!state.speakerNotice,
    speaker_notice_seen: () => { state.speakerNotice = false; },
    speaker_merge_suggestions: () => [],
    speaker_counters_get: (a) => {
      const n3 = state.n3[a.sessionId] ?? { manual: {}, merged: {} };
      return { labeledLines: 0, editedLines: Object.keys(n3.manual).length, speakers: (state.details[a.sessionId]?.speakers ?? []).length, merged: Object.keys(n3.merged).length };
    },
    speaker_merge_decline: () => undefined,
    speaker_following_lines: (a) => {
      const lines: any[] = state.details[a.sessionId]?.lines ?? [];
      const at = lines.findIndex((l: any) => l.captionLineId === a.captionLineId);
      return at < 0 ? [] : lines.slice(at + 1).filter((l: any) => l.lineType !== "gap").map((l: any) => l.captionLineId);
    },
    speaker_fix_lines: (a) => {
      const n3 = (state.n3[a.sessionId] ??= { manual: {}, merged: {} });
      const prev = (a.captionLineIds as number[]).map((id) => ({ captionLineId: id, speakerKeyManual: n3.manual[id] ?? null }));
      for (const id of a.captionLineIds as number[]) { if (a.speakerKey) n3.manual[id] = a.speakerKey; else delete n3.manual[id]; }
      return prev;
    },
    speaker_fix_undo: (a) => {
      const n3 = (state.n3[a.sessionId] ??= { manual: {}, merged: {} });
      for (const p of a.prev as any[]) { if (p.speakerKeyManual) n3.manual[p.captionLineId] = p.speakerKeyManual; else delete n3.manual[p.captionLineId]; }
    },
    speaker_create: (a) => {
      const list: any[] = state.details[a.sessionId]?.speakers ?? (state.liveSpeakers[a.sessionId] ??= []);
      const ordinal = Math.max(0, ...list.map((x: any) => x.ordinal)) + 1;
      const key = `manual:${ordinal}`;
      list.push({ speakerKey: key, streamTag: "mix", ordinal, displayName: null });
      return key;
    },
    speaker_merge: (a) => {
      if (a.fromKey === a.intoKey) throw "speaker_merge_self";
      const n3 = (state.n3[a.sessionId] ??= { manual: {}, merged: {} });
      for (let k: string | undefined = a.intoKey; k; k = n3.merged[k]) if (k === a.fromKey) throw "speaker_merge_cycle";
      n3.merged[a.fromKey] = a.intoKey;
      const sp = (state.details[a.sessionId]?.speakers ?? state.liveSpeakers[a.sessionId] ?? []).find((x: any) => x.speakerKey === a.fromKey);
      if (sp) sp.mergedIntoKey = a.intoKey;
    },
    speaker_unmerge: (a) => {
      const n3 = (state.n3[a.sessionId] ??= { manual: {}, merged: {} });
      delete n3.merged[a.speakerKey];
      const sp = (state.details[a.sessionId]?.speakers ?? state.liveSpeakers[a.sessionId] ?? []).find((x: any) => x.speakerKey === a.speakerKey);
      if (sp) sp.mergedIntoKey = null;
    },
    session_state: () => [state.run, state.run === "idle" ? null : "sess-live"],
    session_lines: () => (state.run === "idle" ? [] : clone(state.lines ?? [])),
    session_start: (a) => {
      // Che do tai khoan (guard.mode === "account"): khong can khoa Soniox, phien dung lease (state.lease.startError gia lap loi xin lease).
      const acctMode = state.guard.mode === "account";
      if (!state.hasKey && !acctMode) throw "key_missing";
      if (!state.consent) throw "consent_required";
      if (state.run !== "idle") throw "already_recording";
      if (acctMode && state.lease.startError) throw state.lease.startError;
      state.channelId = Number(String(a.onEvent.id ?? a.onEvent));
      state.channelIndex = 0; state.lineCount = 0; state.lineIds = new Set<number>(); state.lines = []; state.liveSpeakers = {};
      // Rust phat su kien sau khi lenh tra ve; hoan lai de giong thu tu that.
      state.src = { sys: a.params.mode !== "mic", mic: a.params.mode !== "system" }; state.autoPaused = false;
      queueMicrotask(() => emitState("recording"));
      return "sess-live";
    },
    session_pause: () => { if (state.run !== "recording") throw "invalid_state"; queueMicrotask(() => emitState("paused")); },
    // Cong tac nguon giua phien (khop Rust): tat het -> Tam dung tu dong; bat lai mot nguon -> ghi tiep; thieu quyen -> ma loi.
    session_set_source: (a) => {
      if (state.run !== "recording" && state.run !== "paused") throw "not_recording";
      const k = a.kind === "mic" ? "mic" : a.kind === "system" ? "sys" : null;
      if (!k || typeof a.on !== "boolean") throw "invalid_state";
      state.src[k] = a.on;
      if (!state.src.sys && !state.src.mic && state.run === "recording") { state.autoPaused = true; queueMicrotask(() => emitState("paused")); }
      else if ((state.src.sys || state.src.mic) && state.run === "paused" && state.autoPaused) { state.autoPaused = false; queueMicrotask(() => emitState("recording")); }
    },
    session_stop: () => {
      if (state.run === "idle") throw "not_recording";
      queueMicrotask(() => {
        emitState("stopping");
        rlt.emit({ kind: "stopped", sessionId: "sess-live", lines: state.lineCount, durationMs: 62_000, drained: true });
        emitState("idle");
      });
    },
    session_new: () => { const was = state.run !== "idle"; if (was) queueMicrotask(() => emitState("idle")); return was; },

    // Giong Rust: attachedImages = so anh DA dinh kem (isAttached) cua phien, tinh tu state.captures.
    sessions_list: () => clone(state.sessions).map((r: any) => ({ ...r, attachedImages: (state.captures[r.sessionId] ?? []).filter((c: any) => c.isAttached).length })),
    session_get: (a) => {
      const d = state.details[a.sessionId];
      if (!d) throw "not_found";
      const out: any = clone(d);
      out.session.attachedImages = (state.captures[a.sessionId] ?? []).filter((c: any) => c.isAttached).length;
      // N-3: nhan hieu luc = nhan sua tay neu co, khong thi nhan goc; roi theo chuoi gop (khong vong).
      const n3 = state.n3[a.sessionId];
      if (n3) {
        for (const l of out.lines) {
          if (l.lineType === "gap") continue;
          const raw = l.rawSpeakerKey ?? l.speakerKey ?? null;
          let key = n3.manual[l.captionLineId] ?? raw;
          for (let i = 0; key && n3.merged[key] && i < 20; i++) key = n3.merged[key];
          l.rawSpeakerKey = raw;
          l.speakerKey = key;
          l.speakerEdited = n3.manual[l.captionLineId] != null;
        }
      }
      return out;
    },
    session_rename: (a) => {
      const row = state.sessions.find((s: any) => s.sessionId === a.sessionId);
      if (!row) throw "not_found";
      row.title = a.title;
      if (state.details[a.sessionId]) state.details[a.sessionId].session.title = a.title;
    },
    session_delete: (a) => { state.sessions = state.sessions.filter((s: any) => s.sessionId !== a.sessionId); delete state.details[a.sessionId]; return true; },
    records_search: (a) => {
      const q = String(a.query).toLowerCase();
      const lines: any[] = [];
      for (const [sid, d] of Object.entries<any>(state.details)) {
        for (const l of d.lines) {
          if (l.lineType !== "gap" && lineText(l).includes(q)) {
            lines.push({ captionLineId: l.captionLineId, sessionId: sid, offsetMs: l.offsetMs, snippet: l.translatedText ?? l.sourceText });
          }
        }
      }
      return { lines, notes: [], terms: [] };
    },
    // Hop dong: Rust `session_captures(session_id) -> Result<Vec<CaptureRow>, String>` (src-tauri/src/capture/mod.rs),
    // api.ts `sessionCaptures(sessionId) -> CaptureRow[]`. Phien test khong co anh chup nen tra mang rong (hop le), khong bia dong anh.
    session_captures: (a) => clone(state.captures[a.sessionId] ?? []),
    // Hop dong: Rust `session_capture_attach(session_id, screen_capture_id, attached) -> Result<bool, String>`.
    session_capture_attach: (a) => {
      const c = (state.captures[a.sessionId] ?? []).find((x: any) => x.screenCaptureId === a.screenCaptureId);
      if (!c) throw "not_found";
      c.isAttached = a.attached;
      return a.attached;
    },
    // Hop dong: Rust `session_export(session_id, format, content, ui_lang, dir, with_speakers?) -> Result<Option<{path, missingImages, warning}>, String>`.
    // `dir` = thu muc khoi dau cua hop thoai luu (null = Documents). Hop thoai luu gia: state.savePick = thu muc nguoi dung chon
    // (khong dat = giu thu muc khoi dau), null = nguoi dung huy -> lenh tra null (khong ghi). Mock ghi lai ten goi y trong state.lastSuggest.
    session_export: (a) => {
      state.lastSuggest = { name: `${a.sessionId}.${a.format}`, dir: a.dir ?? "/Users/test/Documents" };
      if (state.savePick === null) return null;
      return {
        path: `${state.savePick ?? a.dir ?? "/Users/test/Documents"}/${a.sessionId}.${a.format}`,
        missingImages: state.exportMissing ?? 0,
        warning: state.exportMissing ? "export_image_missing" : null,
      };
    },
    highlight_toggle: (a) => {
      const l = state.details[a.sessionId].lines.find((x: any) => x.captionLineId === a.captionLineId);
      l.highlighted = !l.highlighted;
      return l.highlighted;
    },
    glossary_list: () => [],
    // N-7 (hop dong: src-tauri/src/glossary, api.ts `glossary*`). Pham vi = { kind: "global" | "project" | "meeting", projectId?, sessionId? }.
    // Mock giu dung hinh dang tra ve; phan chong lop `effective` va gioi han nam o test Rust (glossary_n7), khong lap lai o day.
    glossary_terms: (a: any) => {
      const sc = a.scope ?? { kind: "global" };
      return clone(state.gloss.terms.filter((t: any) => t.scope === sc.kind && (sc.kind !== "project" || t.projectId === (sc.projectId ?? null)) && (sc.kind !== "meeting" || t.sessionId === (sc.sessionId ?? null))));
    },
    glossary_add_in: (a: any) => {
      const sc = a.scope ?? { kind: "global" }, t = a.term;
      const id = state.gloss.nextId++;
      state.gloss.terms.push({ id, termSource: t.termSource, termTarget: t.termTarget ?? null, keepOriginal: !!t.keepOriginal, kind: t.kind ?? "term", pinned: !!t.pinned, scope: sc.kind, projectId: sc.projectId ?? null, sessionId: sc.sessionId ?? null, addedFrom: "manual", sourceLang: t.sourceLang, targetLang: t.targetLang });
      return id;
    },
    glossary_edit: (a: any) => {
      const t = state.gloss.terms.find((x: any) => x.id === a.id);
      if (!t) throw "not_found";
      Object.assign(t, { termSource: a.term.termSource, termTarget: a.term.termTarget ?? null, keepOriginal: !!a.term.keepOriginal, kind: a.term.kind, pinned: !!a.term.pinned });
    },
    glossary_promote: (a: any) => {
      const t = state.gloss.terms.find((x: any) => x.id === a.id);
      if (!t) throw "not_found";
      const id = state.gloss.nextId++;
      state.gloss.terms.push({ ...clone(t), id, scope: a.to.kind, projectId: a.to.projectId ?? null, sessionId: a.to.sessionId ?? null, addedFrom: "promoted" });
      return { status: "copied", id };
    },
    glossary_projects: () => clone(state.gloss.projects.map((p: any) => ({ ...p, termCount: state.gloss.terms.filter((t: any) => t.scope === "project" && t.projectId === p.id).length, sessionCount: 0 }))),
    glossary_project_create: (a: any) => {
      if (state.gloss.projects.some((p: any) => p.name === a.name)) throw "project_exists";
      const id = state.gloss.nextId++;
      state.gloss.projects.push({ id, name: a.name, note: a.note ?? null, useGlobal: true, sendToSoniox: true, sendToAi: true });
      return id;
    },
    glossary_project_update: (a: any) => { const p = state.gloss.projects.find((x: any) => x.id === a.id); if (!p) throw "not_found"; p.name = a.name; p.note = a.note ?? null; },
    glossary_project_flags: (a: any) => { const p = state.gloss.projects.find((x: any) => x.id === a.id); if (!p) throw "not_found"; Object.assign(p, { useGlobal: !!a.useGlobal, sendToSoniox: !!a.sendToSoniox, sendToAi: !!a.sendToAi }); },
    glossary_project_impact: (a: any) => ({ terms: state.gloss.terms.filter((t: any) => t.scope === "project" && t.projectId === a.id).length, meetings: 0 }),
    glossary_project_delete: (a: any) => {
      const n = state.gloss.projects.length;
      state.gloss.projects = state.gloss.projects.filter((p: any) => p.id !== a.id);
      state.gloss.terms = state.gloss.terms.filter((t: any) => !(t.scope === "project" && t.projectId === a.id));
      return state.gloss.projects.length < n;
    },
    glossary_preview: (a: any) => {
      const n = state.gloss.terms.length;
      return { sent: n, skipped: 0, total: n, global: state.gloss.terms.filter((t: any) => t.scope === "global").length, project: state.gloss.terms.filter((t: any) => t.scope === "project").length, meeting: state.gloss.terms.filter((t: any) => t.scope === "meeting").length, chars: 0, conflicts: [] };
    },
    glossary_import_csv_in: () => ({ imported: 0, duplicateLines: [], invalidLines: [] }),
    glossary_export_csv: () => "source,target,keep_original,kind,pinned\n",
    glossary_check: () => [],
    glossary_check_lines: () => [],
    session_set_project: (a: any) => { state.gloss.sessionProject[a.sessionId] = a.projectId ?? null; },
    session_get_project: (a: any) => state.gloss.sessionProject[a.sessionId] ?? null,
    drive_status: () => ["not_connected", null],
    shell_set_locale: () => undefined,
    shell_set_recording: () => undefined,
    shell_set_keep_awake: () => undefined,
    autostart_get: () => false,
    autostart_set: (a: any) => !!a.enabled,
    core_version: () => "0.1.0",
    // hoan-thien-1: han muc Soniox (uoc tinh), dia, du lieu va sao luu, nhat ky, giay phep. Chi du lieu gia.
    quota_get: () => {
      const q = state.quota;
      return { budgetMicros: q.budgetMicros, usedMicros: q.usedMicros, leftMicros: q.budgetMicros === null ? null : q.budgetMicros - q.usedMicros, source: "local", basis: "estimate", readAt: "2026-12-06T10:12:00Z", stale: !!q.stale, reason: null };
    },
    quota_budget_set: (a: any) => { state.quota.budgetMicros = a.micros ?? null; },
    disk_status: () => {
      const f = state.disk.freeBytes;
      return { freeBytes: f, dir: "/Users/a/Library/Application Support/com.mmola.recorderlivetranslate", warnBelowBytes: 500_000_000, resumeAtBytes: 200_000_000, pauseBelowBytes: 50_000_000, low: f !== null && f < 500_000_000, canResume: f !== null && f >= 200_000_000 };
    },
    session_resume: () => { if (state.run !== "paused") throw "invalid_state"; if (state.src && !state.src.sys && !state.src.mic) throw "no_source"; if (state.disk.freeBytes !== null && state.disk.freeBytes < 200_000_000) throw "disk_low"; queueMicrotask(() => emitState("recording")); },
    upgrade_report: () => clone(state.upgrade),
    data_info: () => clone(state.dataInfo),
    data_delete_backups: () => { const n = state.dataInfo.backups.length; state.dataInfo.backups = []; return n; },
    data_open_folder: () => undefined,
    diag_export_logs: () => ({ path: "/Users/a/Downloads/rlt-logs-20261206.zip", name: "rlt-logs-20261206.zip" }),
    diag_text: () => "Sayboth 0.1.0\nmacOS 15 arm64",
    notice_text: () => "RUST\nanyhow 1.0.104 | Apache-2.0 OR MIT | https://github.com/dtolnay/anyhow\ntokio 1.40.0 | MIT | https://tokio.rs\nNPM\nsvelte@5.0.0 | MIT | https://svelte.dev\nFULL LICENCE TEXTS - RUST\n",
    open_external: () => undefined,
    quick_ax_status: () => state.perms.ax,
    // Dung dang tra ve that cua Rust (shell/shortcuts.rs): 6 hanh dong, phim mac dinh that, co trang thai.
    shortcuts_status: () => clone(state.shortcuts),
    shortcut_rebind: (a: any) => { const s = state.shortcuts.find((x: any) => x.action === a.action); if (s) { s.accelerator = a.accelerator; s.registered = s.enabled; } return clone(state.shortcuts); },
    shortcut_set_enabled: (a: any) => { const s = state.shortcuts.find((x: any) => x.action === a.action); if (s) { s.enabled = !!a.enabled; s.registered = !!a.enabled; } return clone(state.shortcuts); },
    // ADR-22: xoa phim, khoi phuc tat ca, tam ngung/dang ky lai khi gan phim, hien cua so chinh.
    shortcut_clear: (a: any) => { const s = state.shortcuts.find((x: any) => x.action === a.action); if (s) { s.accelerator = ""; s.registered = false; } return clone(state.shortcuts); },
    shortcut_reset_all: () => {
      const defs: Record<string, string> = { quick_translate: "CommandOrControl+Shift+T", inline_translate: "CommandOrControl+Shift+I", ask_ai: "CommandOrControl+Shift+A", region_capture: "CommandOrControl+Shift+S", subtitle_toggle: "CommandOrControl+Alt+L", record_toggle: "CommandOrControl+Alt+R", main_toggle: "CommandOrControl+Alt+O", screenshot_translate: "CommandOrControl+Alt+T" };
      for (const s of state.shortcuts) { s.accelerator = defs[s.action]; s.enabled = true; s.registered = true; }
      return clone(state.shortcuts);
    },
    shortcut_suspend: () => { state.scSuspended = true; },
    shortcut_resume: () => { state.scSuspended = false; return clone(state.shortcuts); },
    shell_show_main: () => undefined,
    // Hoi AI noi (cua so rieng o Rust): mock chi ghi lai lenh va giu "doi tuong" nhu Rust (seq tang, co tom tat chi tra mot lan).
    ask_ai_toggle: () => undefined,
    ask_ai_open: (a: any) => { state.askTarget = { sessionId: a.sessionId ?? state.askTarget.sessionId, summary: !!a.summary, seq: state.askTarget.seq + 1 }; },
    ask_ai_hide: () => undefined,
    ask_ai_open_settings: () => undefined,
    ask_target: () => { const t = clone(state.askTarget); state.askTarget.summary = false; return t; },
    ask_target_set: (a: any) => { if (state.askTarget.sessionId !== a.sessionId) state.askTarget = { sessionId: a.sessionId ?? null, summary: false, seq: state.askTarget.seq + 1 }; },
    ask_ai_prefs_get: () => clone(state.askPrefs),
    ask_ai_prefs_set: (a: any) => { state.askPrefs.shareScreen = !!a.shareScreen; return clone(state.askPrefs); },
    ask_ai_reset_position: () => undefined,
    subtitle_open: () => undefined,
    subtitle_close: () => undefined,
    subtitle_font_step: (a: any) => { state.subtitle.font_size_pt = Math.min(36, Math.max(12, state.subtitle.font_size_pt + 2 * Math.sign(a.delta))); return clone(state.subtitle); },
    subtitle_set_mode: (a: any) => { state.subtitle.display_mode = a.mode; return clone(state.subtitle); },
    subtitle_set_color: (a: any) => { state.subtitle[a.which === "source" ? "source_color" : "translation_color"] = String(a.hex).toUpperCase(); return clone(state.subtitle); },
    subtitle_set_opacity: (a: any) => { state.subtitle.opacity_percent = Math.min(28, Math.max(0, Number(a.percent))); return clone(state.subtitle); },
    subtitle_set_hidden: (a: any) => { state.subtitle.hidden_from_capture = !!a.hidden; return clone(state.subtitle); },
    subtitle_reset_colors: () => { state.subtitle.source_color = "#D0D6DC"; state.subtitle.translation_color = "#FFFFFF"; return clone(state.subtitle); },
    subtitle_set_locked: (a: any) => { state.subtitle.position_locked = !!a.locked; return clone(state.subtitle); },
    subtitle_set_click_through: (a: any) => { state.subtitle.click_through = !!a.enabled; return clone(state.subtitle); },
    subtitle_reset_position: () => undefined,
    subtitle_lines: () => clone(rlt.subtitleLines ?? []),
    subtitle_get: () => clone(state.subtitle),
    // Hop dong: Rust `drive_connection_status() -> {state, email, builtin}`. `drive_connect` CHO den khi test goi
    // `__rlt.driveFinish("ok" | ma loi)`; `drive_connect_cancel` ket thuc no bang `drive_auth_cancelled`.
    drive_connection_status: () => clone(state.drive),
    drive_save_client_config: () => { state.drive.state = "disconnected"; return clone(state.drive); },
    drive_connect: () => new Promise((resolve, reject) => {
      rlt.driveFinish = (r: string) => {
        rlt.driveFinish = null;
        if (r === "ok") { state.drive = { ...state.drive, state: "connected", email: "chu@example.com" }; resolve(clone(state.drive)); }
        else reject(r);
      };
    }),
    drive_connect_cancel: () => { rlt.driveFinish?.("drive_auth_cancelled"); },
    drive_disconnect: () => { state.drive = { ...state.drive, state: "disconnected", email: null }; return { revoked: true }; },
    drive_sync_now: () => seed.driveSyncAll ?? { total: 2, synced: 2, failed: 0, waiting: 0, oauthConnected: true },
    // Hop dong: Rust `account_*` (src-tauri/src/account/mod.rs). `account_sign_in` CHO den khi test goi
    // `__rlt.accountFinish("ok" | ma loi)`; `account_sign_in_cancel` ket thuc no bang `account_cancelled`.
    account_status: () => clone(state.account),
    account_refresh: () => clone(state.account),
    account_sign_in: () => new Promise((resolve, reject) => {
      state.account.signingIn = true;
      rlt.accountFinish = (r: string) => {
        rlt.accountFinish = null;
        state.account.signingIn = false;
        if (r !== "ok") { reject(r); return; }
        const kind = seed.account?.signInResult ?? "signed_in";
        if (kind === "needs_terms") { resolve({ result: "needs_terms", termsVersion: "2026-12", devices: [], created: false, trialGrantedSeconds: 0, status: clone(state.account) }); return; }
        if (kind === "device_limit") { resolve({ result: "device_limit", termsVersion: null, devices: [{ deviceId: "d1", name: "Office PC", current: false }, { deviceId: "d2", name: "Laptop", current: false }], created: false, trialGrantedSeconds: 0, status: clone(state.account) }); return; }
        state.account = { ...state.account, state: "signed_in", email: "chu@example.com", plan: "trial", remainingSeconds: 3600, devices: [{ deviceId: "me", name: "This PC", current: true }] }; if (!state.hasKey) state.guard.mode = "account"; // giong Rust detect_mode: da dang nhap + khong co khoa Soniox rieng = che do tai khoan
        resolve({ result: "signed_in", termsVersion: null, devices: [], created: true, trialGrantedSeconds: 3600, status: clone(state.account) });
      };
    }),
    account_sign_in_cancel: () => { rlt.accountFinish?.("account_cancelled"); },
    account_sign_in_reopen: () => true,
    account_open_google_permissions: () => true,
    account_resume_login: (a: any) => {
      if (!a.acceptTerms && !a.replaceDeviceId) return { result: "needs_terms", termsVersion: "2026-12", devices: [], created: false, trialGrantedSeconds: 0, status: clone(state.account) };
      state.account = { ...state.account, state: "signed_in", email: "chu@example.com", plan: "trial", remainingSeconds: 3600, devices: [{ deviceId: "me", name: "This PC", current: true }] }; if (!state.hasKey) state.guard.mode = "account"; // giong Rust detect_mode: da dang nhap + khong co khoa Soniox rieng = che do tai khoan
      return { result: "signed_in", termsVersion: null, devices: [], created: true, trialGrantedSeconds: 3600, status: clone(state.account) };
    },
    account_sign_out: () => { state.account = { ...state.account, state: "signed_out", email: null, plan: null, remainingSeconds: null, devices: [], activeLease: false }; state.guard.mode = "byok"; return clone(state.account); },
    account_delete: () => {
      if (seed.account?.deleteError) throw seed.account.deleteError;
      state.account = { ...state.account, state: "signed_out", email: null, plan: null, remainingSeconds: null, devices: [], activeLease: false };
      return clone(state.account);
    },
    javis_get_config: () => clone(state.javis),
    javis_save_config: (a: any) => {
      const i = a.input ?? {}, j = state.javis;
      if (i.baseUrl !== undefined) j.baseUrl = i.baseUrl;
      if (i.hookId !== undefined) j.hookId = i.hookId;
      if (i.intervalSec !== undefined) { if (i.intervalSec < 5 || i.intervalSec > 60) throw "javis.interval_invalid"; j.intervalSec = i.intervalSec; }
      if (i.blockMinutes !== undefined) { if (i.blockMinutes < 10 || i.blockMinutes > 60) throw "javis.block_invalid"; j.blockMinutes = i.blockMinutes; }
      if (i.sendTitle !== undefined) j.sendTitle = i.sendTitle;
      if (i.clearToken) j.hasToken = false;
      if (typeof i.token === "string" && i.token.trim()) j.hasToken = true;
      if (i.acceptConsent) j.consentValid = true;
      if (i.enabled === true) {
        if (!j.hasToken) throw "javis.no_token";
        if (!j.consentValid) throw "javis.consent_required";
        j.enabled = true; j.status = { ...j.status, state: "idle" };
      } else if (i.enabled === false) { j.enabled = false; j.status = { ...j.status, state: "off" }; }
      return clone(j);
    },
    javis_action: (a: any) => {
      const j = state.javis;
      if (a.op === "disconnect") {
        state.javis = { ...j, enabled: false, baseUrl: null, hookId: null, hasToken: false, consentValid: false, blocks: [], status: { ...j.status, state: "off", pending: 0 } };
        return { ok: true, code: "javis.ok", config: clone(state.javis) };
      }
      if (a.op === "retry_now") return { ok: true, code: "javis.ok", config: clone(j) };
      const r = seed.javisTest ?? { ok: true, code: "javis.ok" };
      return { ok: r.ok, code: r.code, config: clone(j) };
    },
    deepl_has_key: () => false,
    drive_sync: () => ({ status: "not_connected", attempts: 0, oauthConnected: false }),
    import_dotnet_pick: () => ({ totalRows: 12, tables: [["sessions", 12]] }),

    usage_week: (a) => {
      if (state.usageCleared || a.date !== rlt.thisMonday) {
        return { days: Array.from({ length: 7 }, (_v, i) => ({ localDate: a.date + "#" + i, audioMs: 0, estCostUsdMicros: 0, calls: 0 })), totalAudioMs: 0, totalEstCostUsdMicros: 0, estimated: true };
      }
      const ms = [0, 1_800_000, 3_600_000, 900_000, 5_400_000, 0, 0];
      return {
        days: ms.map((audioMs, i) => ({ localDate: a.date + "#" + i, audioMs, estCostUsdMicros: Math.round(audioMs * 0.00007 * 1000), calls: audioMs ? 1 : 0 })),
        totalAudioMs: ms.reduce((x, y) => x + y, 0),
        totalEstCostUsdMicros: Math.round(ms.reduce((x, y) => x + y, 0) * 0.07),
        estimated: true,
      };
    },
    usage_week_cached: (a) => {
      const c = rlt.usage.cached;
      return c && !state.usageCleared ? sonioxWeek(c.costUsdMicros, c.fetchedAt, true) : localWeek(a.weeksAgo as number, "no_cache");
    },
    usage_week_source: async (a) => {
      if (rlt.usage.hold) await new Promise<void>(r => { rlt.releaseUsage = () => { rlt.usage.hold = false; r(); }; });
      const u = rlt.usage;
      if (u.liveFail) return localWeek(a.weeksAgo as number, u.liveFail);
      if (u.live) return sonioxWeek(u.live.costUsdMicros, u.live.fetchedAt, false);
      return localWeek(a.weeksAgo as number, "no_key");
    },
    usage_export_week_csv: () => "source,day_basis,date,day_start,day_end,audio_seconds,requests,cost_usd,api_cost_usd,playground_cost_usd\nlocal_estimate,local,2026-11-09,2026-11-09T00:00:00+00:00,2026-11-10T00:00:00+00:00,1800,1,0.126,0,0\n",
    usage_export_csv: () => "date,audio_ms,cost\n2026-11-09,1800000,0.126\n",
    usage_clear: () => { state.usageCleared = true; return 4; },

    ai_get_settings: () => aiSettings(),
    ai_save_settings: (a) => {
      const i = a.input;
      state.ai.default_provider = i.default_provider; state.ai.context_max_chars = i.context_max_chars; if (i.doc_context_max_chars != null) state.ai.doc_context_max_chars = i.doc_context_max_chars; if (i.ses_context_max_chars != null) state.ai.ses_context_max_chars = i.ses_context_max_chars; if (i.send_speaker_names != null) state.ai.send_speaker_names = i.send_speaker_names; state.ai.context_max_turns = i.context_max_turns;
      for (const p of i.providers) {
        if (p.model_name) state.ai.models[p.provider] = p.model_name;
        if (p.provider === "compat" && p.base_url) state.ai.compatUrl = p.base_url;
      }
      if (i.my_name != null) {
        const n = String(i.my_name).split(/\s+/).filter(Boolean).join(" ");
        if ([...n].length > 40) throw "chip_my_name_length";
        state.ai.my_name = n || null;
      }
      if (i.reply_lang_mode) state.ai.reply_lang_mode = i.reply_lang_mode;
      if (i.reply_lang_fixed != null) {
        if ([...String(i.reply_lang_fixed).trim()].length > 16) throw "chip_reply_lang_invalid";
        state.ai.reply_lang_fixed = String(i.reply_lang_fixed).trim() || null;
      }
    },
    ai_chips_list: () => chipsState(),
    ai_chip_save: (a) => {
      const i = a.input, ui = a.uiLang ?? "en";
      const iss = chipIssues(i.id ?? null, i.name, i.prompt, i.window_minutes, ui);
      if (iss.length) throw "chip_" + iss[0].code;
      const name = i.name.split(/\s+/).filter(Boolean).join(" "), prompt = i.prompt.trim();
      if (i.id == null) {
        if (state.chips.length >= 8) throw "chip_limit_reached";
        state.chips.push({ id: state.nextChip++, origin: null, name, prompt, window_minutes: i.window_minutes });
        return chipDto(state.chips[state.chips.length - 1], state.chips.length - 1, ui);
      }
      const c = chipOrigin(i.id);
      if (!c) throw "chip_not_found";
      if (c.origin) {
        const d = CHIP_DEF[c.origin];
        c.name = name === d.en || name === d.pt ? null : name;
        c.prompt = prompt === d.prompt ? null : prompt;
      } else { c.name = name; c.prompt = prompt; }
      c.window_minutes = i.window_minutes;
      return chipDto(c, state.chips.indexOf(c), ui);
    },
    ai_chip_add_template: (a) => {
      if (state.chips.length >= 8) throw "chip_limit_reached";
      const ui = a.uiLang ?? "en";
      if (state.chips.some((c: any) => chipName(c, ui).toLowerCase() === CHIP_DEF.what_now[ui === "pt-PT" ? "pt" : "en"].toLowerCase())) throw "chip_name_dup";
      state.chips.push({ id: state.nextChip++, origin: "what_now", name: null, prompt: null, window_minutes: 10 });
      return chipDto(state.chips[state.chips.length - 1], state.chips.length - 1, ui);
    },
    ai_chip_delete: (a) => {
      const i = state.chips.findIndex((c: any) => c.id === a.id);
      if (i < 0) throw "chip_not_found";
      state.chips.splice(i, 1);
    },
    ai_chip_move: (a) => {
      const i = state.chips.findIndex((c: any) => c.id === a.id);
      if (i < 0) throw "chip_not_found";
      const j = i + a.delta;
      if (j >= 0 && j < state.chips.length) { const [c] = state.chips.splice(i, 1); state.chips.splice(j, 0, c); }
      return state.chips.map((c: any, k: number) => chipDto(c, k));
    },
    ai_chip_reset: (a) => {
      const c = chipOrigin(a.id);
      if (!c) throw "chip_not_found";
      if (!c.origin) throw "chip_no_default";
      c.name = null; c.prompt = null; c.window_minutes = CHIP_DEF[c.origin].win;
      return chipDto(c, state.chips.indexOf(c));
    },
    ai_chips_restore_defaults: () => {
      const missing = ["summary", "explain", "action_items"].filter(o => !state.chips.some((c: any) => c.origin === o));
      const keep = state.chips.filter((c: any) => c.origin !== "summary" && c.origin !== "explain" && c.origin !== "action_items");
      if (3 + keep.length > 8) throw "chip_limit_reached";
      void missing;
      state.chips = [
        ...["summary", "explain", "action_items"].map(o => ({ id: state.nextChip++, origin: o, name: null, prompt: null, window_minutes: 0 })),
        ...keep,
      ];
      return state.chips.map((c: any, k: number) => chipDto(c, k));
    },
    ai_chip_preview: (a) => {
      const iss = chipIssues(-1, "x", a.prompt, a.windowMinutes, a.uiLang ?? "en").filter(x => x.code === "var_unknown" || x.code === "prompt_empty" || x.code === "prompt_long" || x.code === "window_range");
      const segs: any[] = [];
      const re = /%%|%([a-z_]+)%/g;
      let last = 0, m: RegExpExecArray | null;
      const text = a.prompt.trim();
      while ((m = re.exec(text))) {
        if (m.index > last) segs.push({ text: text.slice(last, m.index), kind: "text" });
        if (m[0] === "%%") segs.push({ text: "%", kind: "text" });
        else if (CHIP_VARS.includes(m[1])) segs.push({ text: (a.useLatest && m[1] === "speakers" ? "S1: Latest" : CHIP_SAMPLE[m[1]]), kind: "value" });
        else segs.push({ text: m[0], kind: "unknown" });
        last = m.index + m[0].length;
      }
      if (last < text.length) segs.push({ text: text.slice(last), kind: "text" });
      return { segments: segs, len: segs.reduce((n: number, x: any) => n + [...x.text].length, 0), issues: iss, source: a.useLatest ? "latest" : "sample" };
    },
    ai_set_api_key: (a) => { state.aiKeys[a.provider] = true; },
    ai_clear_api_key: (a) => { state.aiKeys[a.provider] = false; },
    ai_test_connection: () => undefined,
    // Mo trinh duyet gia: KHONG mo gi that; lan goi (chi co `topic`) nam trong rlt.calls; gia lap loi bang rlt.fail.ai_help_open_link.
    ai_help_open_link: () => undefined,
    ai_cli_status: (a) => clone(state.cli[a.provider] ?? { path: null, version: null, status: "unknown" }),
    ai_login_start: (a) => {
      state.loginCalls.push("start:" + a.provider); state.loginPolls = 0;
      state.login = a.provider === "codex_cli"
        ? { phase: "waiting_user", url: "https://auth.openai.com/codex/device", device_code: "ABCD-12345", error: null, needs_code: false, remaining_secs: 600, provider: a.provider }
        : { phase: "waiting_user", url: "https://claude.ai/oauth/authorize?fake=1", device_code: null, error: null, needs_code: true, remaining_secs: 600, provider: a.provider };
    },
    ai_login_code: (a) => { state.loginCalls.push("code:" + String(a.value).length); if (state.login) { state.login.phase = "done"; state.login.needs_code = false; state.cli[state.login.provider].status = "ready"; } },
    ai_login_poll: () => {
      // Codex gia: sau vai lan hoi thi coi nhu nguoi dung da nhap ma tren trang (khong co buoc dan ma).
      if (state.login?.provider === "codex_cli" && state.login.phase === "waiting_user" && ++state.loginPolls > 3) {
        state.login.phase = "done"; state.cli.codex_cli.status = "ready";
      }
      return state.login ? { ...state.login, provider: undefined } : null;
    },
    ai_login_cancel: () => { state.loginCalls.push("cancel"); if (state.login) state.login.phase = "cancelled"; },
    ai_login_open: () => { state.loginCalls.push("open"); },
    ai_install_info: (a) => {
      const agy = a.provider === "antigravity_cli";
      return {
        command: a.provider === "codex_cli" ? "npm install -g @openai/codex" : agy ? "curl -fsSL https://antigravity.google/cli/install.sh | bash" : "curl -fsSL https://claude.ai/install.sh | bash",
        page: a.provider === "codex_cli" ? "https://github.com/openai/codex" : agy ? "https://antigravity.google/cli" : "https://claude.com/claude-code",
        can_run: a.provider !== "claude_cli" && !(a.provider === "codex_cli" && seed.installNpmMissing),
        npm_missing: a.provider === "codex_cli" && !!seed.installNpmMissing,
      };
    },
    ai_install_start: (a) => {
      if (a.provider === "claude_cli") throw "install_unsupported";
      state.installCalls.push("start:" + a.provider); state.installPolls = 0;
      state.install = { provider: a.provider, phase: "running", error: null, tail: ["fake: downloading"], remaining_secs: 600 };
    },
    ai_install_poll: () => {
      const i = state.install;
      if (i && i.phase === "running" && ++state.installPolls > (seed.installSteps ?? 2)) {
        if (seed.installFail) { i.phase = "failed"; i.error = "install_failed"; i.tail = ["fake: EACCES permission denied"]; }
        else { i.phase = "done"; i.tail = ["fake: done"]; state.cli[i.provider] = { path: "/fake/bin/" + i.provider, version: "fake 1.0", status: "not_logged_in" }; }
      }
      return i ? { phase: i.phase, error: i.error, tail: i.tail, remaining_secs: i.remaining_secs } : null;
    },
    ai_install_cancel: () => { state.installCalls.push("cancel"); if (state.install?.phase === "running") state.install.phase = "cancelled"; },
    ai_install_open_page: (a) => { state.installCalls.push("page:" + a.provider); },
    ai_list_models: () => clone(state.ai.compatModels),
    "plugin:event|listen": (a) => { const id = state.listeners.length + 1; state.listeners.push({ event: a.event, id, cb: a.handler }); return id; },
    "plugin:window|start_dragging": () => undefined,
    "plugin:event|unlisten": (a) => { state.listeners = state.listeners.filter((l: any) => !(l.event === a.event && l.id === a.eventId)); },
    ai_accept_consent: (a) => { state.aiConsent[a.provider] = true; },
    // ---- Tai lieu (ADR-21). Nhan THAN NHI PHAN tho (Uint8Array) + header, giong lenh that. ----
    ai_doc_import: (a, opt) => {
      const bytes: Uint8Array = a;
      const h = opt?.headers ?? {};
      const name = decodeURIComponent(h["x-file-name"] ?? "");
      const conv = h["x-conversation-id"] ? Number(h["x-conversation-id"]) : null;
      const m = /\.(pdf|docx|pptx)$/i.exec(name);
      if (!m) throw "doc_unsupported";
      if (/scan/i.test(name)) throw "doc_empty_text";
      if (/locked/i.test(name)) throw "doc_encrypted";
      if (/broken/i.test(name)) throw "doc_corrupt";
      const magic = Array.from(bytes.slice(0, 4)).map(b => String.fromCharCode(b)).join("");
      let d = state.docs.find((x: any) => x.display_name === name && x.original_bytes === bytes.length);
      const reused = !!d;
      if (!d) {
        const fmt = m[1].toLowerCase();
        d = { document_id: state.nextDoc++, display_name: name, format: fmt, page_count: fmt === "docx" ? null : fmt === "pptx" ? 5 : 3, md_chars: 1200 + bytes.length % 500, est_tokens: 400, original_bytes: bytes.length, warnings: [], created_at: "2026-11-14T10:00:00Z", last_used_at: null };
        state.docs.push(d);
      }
      rlt.docImports = (rlt.docImports ?? []).concat([{ name, bytes: bytes.length, magic, conversation_id: conv }]);
      if (conv !== null) {
        // Rust: tai lieu da duoc luu vao thu vien, nhung gan vao cuoc chat bi tu choi neu chua dong y.
        if (!docConsentOk(convProvider(conv))) throw "doc_consent_required";
        const att = state.docAttached[conv] ?? (state.docAttached[conv] = []);
        if (att.length >= 5 && !att.includes(d.document_id)) throw "doc_limit_reached";
        if (!att.includes(d.document_id)) att.push(d.document_id);
      }
      return { ...clone(d), reused };
    },
    ai_doc_list: () => clone(state.docs),
    ai_doc_list_attached: (a) => (state.docAttached[a.conversationId] ?? []).map((id: number) => clone(state.docs.find((d: any) => d.document_id === id))),
    ai_doc_attach: (a) => { if (!docConsentOk(convProvider(a.conversationId))) throw "doc_consent_required"; const att = state.docAttached[a.conversationId] ?? (state.docAttached[a.conversationId] = []); if (!att.includes(a.documentId)) att.push(a.documentId); },
    ai_doc_detach: (a) => { state.docAttached[a.conversationId] = (state.docAttached[a.conversationId] ?? []).filter((id: number) => id !== a.documentId); },
    ai_doc_delete: (a) => {
      state.docs = state.docs.filter((d: any) => d.document_id !== a.documentId);
      let n = 0;
      for (const k of Object.keys(state.docAttached)) { const b = state.docAttached[k as any].length; state.docAttached[k as any] = state.docAttached[k as any].filter((id: number) => id !== a.documentId); n += b - state.docAttached[k as any].length; }
      return { deleted: true, detached_from: n };
    },
    ai_doc_preview: (a) => {
      const d = state.docs.find((x: any) => x.document_id === a.documentId);
      if (!d) throw "doc_missing";
      const unit = d.format === "pptx" ? "slide" : "p";
      const full = [1, 2, 3].map(i => `-- ${unit === "p" ? "p." + i : "slide " + i} --\nPREVIEW ${d.display_name} part ${i}\n`).join("");
      const key = a.anchor as string | null;
      const at = key ? full.indexOf(`-- ${key.startsWith("s:") ? "slide " + key.slice(2) : "p." + key.slice(2)} --`) : -1;
      return { text: Array.from(full).slice(a.offset, a.offset + a.limit).join(""), total_chars: full.length, offset: a.offset, anchor_offset: at >= 0 ? at : null };
    },
    // ---- Anh dan vao (ADR-22 phan 3). Than nhi phan tho, kiem dinh dang bang byte dau (khong tin Content-Type). ----
    ai_image_add: (a) => {
      const bytes: Uint8Array = a;
      const png = bytes[0] === 0x89 && bytes[1] === 0x50 && bytes[2] === 0x4e && bytes[3] === 0x47;
      const jpg = bytes[0] === 0xff && bytes[1] === 0xd8 && bytes[2] === 0xff;
      if (!png && !jpg) throw "image_format";
      if (state.images.length >= 4) throw "image_too_many";
      if (state.images.reduce((s: number, i: any) => s + i.bytes, 0) + bytes.length > 10 * 1024 * 1024) throw "image_total_too_big";
      const id = state.nextImage++;
      state.images.push({ id, bytes: bytes.length });
      rlt.imageAdds = (rlt.imageAdds ?? []).concat([{ bytes: bytes.length, mime: png ? "image/png" : "image/jpeg" }]);
      const big = bytes.length > 1_000_000;
      return { image_id: id, mime: png ? "image/png" : "image/jpeg", width: big ? 2048 : 640, height: big ? 1152 : 480, bytes: bytes.length, resized: big,
        thumb: png ? "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==" : null };
    },
    ai_image_remove: (a) => { const n = state.images.length; state.images = state.images.filter((i: any) => i.id !== a.imageId); return state.images.length < n; },
    ai_image_accept_consent: (a) => { state.aiImageConsent[a.provider] = true; },
    ai_image_revoke_consent: (a) => { state.aiImageConsent[a.provider] = false; },
    ai_doc_accept_consent: (a) => { state.aiDocConsent[a.provider] = true; },
    ai_doc_revoke_consent: (a) => { state.aiDocConsent[a.provider] = false; },
    // ---- Session phu (ADR-24). Danh sach lay tu `state.sessions`; `__rlt.sesGone` = id da bi xoa (mo phong xoa sau khi da hoi). ----
    ai_ses_list: (a) => {
      const day = (v: string | null) => (v == null ? null : /^\d{4}-\d{2}-\d{2}$/.test(v) && v >= "2000-01-01" && v <= "2100-12-31" ? v : "bad");
      const from = day(a.from), to = day(a.to);
      if (from === "bad" || to === "bad") throw "invalid_date";
      if (from && to && from > to) throw "date_order";
      const nm = (a.name ?? "").toLowerCase();
      return state.sessions
        .filter((r: any) => r.sessionId !== a.excludeSessionId && !(rlt.sesGone ?? []).includes(r.sessionId))
        .filter((r: any) => { const d = new Date(r.startedAt); const ld = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`; return (!from || ld >= from) && (!to || ld <= to); })
        .filter((r: any) => !nm || r.title.toLowerCase().includes(nm))
        .map((r: any) => ({ session_id: r.sessionId, title: r.title, started_at: r.startedAt, duration_ms: r.durationMs, target_lang: r.targetLang, listen_langs: "en", has_text: r.lines > 0, live: r.status === "recording" }));
    },
    ai_ses_list_attached: (a) => sesAttachedDto(a.conversationId),
    ai_ses_apply: (a) => {
      const att = state.sesAttached[a.conversationId] ?? (state.sesAttached[a.conversationId] = []);
      const conv = state.convs.find((c: any) => c.conversation_id === a.conversationId);
      const results: any[] = [];
      for (const id of a.remove) { const i = att.indexOf(id); if (i >= 0) att.splice(i, 1); results.push({ session_id: id, status: "ok" }); }
      for (const id of a.add) {
        const r = state.sessions.find((x: any) => x.sessionId === id);
        const status = !sesConsentOf(conv?.provider ?? "gemini") ? "consent_required" : id === conv?.session_id ? "self" : !r || (rlt.sesGone ?? []).includes(id) ? "missing" : r.lines === 0 ? "empty" : att.includes(id) ? "ok" : att.length >= 3 ? "limit_reached" : "ok";
        if (status === "ok" && !att.includes(id)) att.push(id);
        results.push({ session_id: id, status });
      }
      return { results, attached: sesAttachedDto(a.conversationId) };
    },
    ai_ses_preview: (a) => {
      const r = state.sessions.find((x: any) => x.sessionId === a.sessionId);
      if (!r || !(state.sesAttached[a.conversationId] ?? []).includes(a.sessionId)) throw "ses_missing";
      return { session_name: r.title, text: "[00:00:05] PREVIEW LINE ONE of " + r.title + "\n[00:01:05] PREVIEW LINE TWO\n", lines_shown: 2, lines_total: 2 };
    },
    ai_ses_accept_consent: (a) => { state.aiSesConsent[a.provider] = true; },
    ai_ses_revoke_consent: (a) => { state.aiSesConsent[a.provider] = false; },
    ai_doc_stats: () => ({ count: state.docs.length, total_md_chars: state.docs.reduce((n: number, d: any) => n + d.md_chars, 0), total_original_bytes: state.docs.reduce((n: number, d: any) => n + d.original_bytes, 0) }),
    ai_list_conversations: (a) => state.convs.filter((c: any) => c.session_id === a.sessionId).map(clone),
    // Session da bi xoa sau khi hoi: tin cu giu ten nhung `session_id` ve null (nhan thanh chu, khong bam duoc).
    ai_list_messages: (a) => clone(state.msgs[a.conversationId] ?? []).map((m: any) => m.sessions_used ? { ...m, sessions_used: m.sessions_used.map((u: any) => (rlt.sesGone ?? []).includes(u.session_id) ? { ...u, session_id: null } : u) } : m),
    ai_clear_history: (a) => { const n = (state.msgs[a.conversationId] ?? []).length; state.msgs[a.conversationId] = []; return n; },
    ai_delete_conversation: (a) => { state.convs = state.convs.filter((c: any) => c.conversation_id !== a.conversationId); return true; },
    // Hoi AI qua Javis (13 lenh). Khong lenh nao tra token; set_token chi nhan.
    javis_ask_get_config: () => jvCfg(),
    javis_ask_save_config: (a) => {
      const u = String(a.baseUrl ?? "").trim();
      const c = jvClass(u);
      if (c === "invalid") throw "javis_url_invalid";
      if (c === "insecure") throw "javis_url_insecure";
      if (c === "lan" && !a.lanAck && !(state.jv.lan_confirmed && state.jv.base_url === u)) throw "javis_lan_confirm_required";
      state.jv.base_url = u; state.jv.lan_confirmed = c === "lan"; state.jv.agent = a.agent ?? null; state.jv.project = a.project ?? null;
    },
    javis_ask_set_token: (a) => {
      if (!a.acknowledgedAllBrains) throw "javis_ack_required";
      const t = String(a.token ?? "");
      if (t.length < 8 || /\s/.test(t)) throw "javis_token_format";
      if (t === "FAKE-SYNC-TOKEN-0000") throw "javis_token_same_as_sync";
      rlt.jvTokens.push(t);
      state.jv.token_saved = true;
    },
    javis_ask_clear_token: () => { state.jv.token_saved = false; },
    javis_ask_brain_save: (a) => {
      const path = String(a.path ?? "").trim();
      if (!/^([a-zA-Z]:[\\/]|\/)/.test(path)) throw "javis_brain_path_invalid";
      if (state.jv.brains.some((b: any) => b.path === path && b.brain_id !== a.brainId)) throw "javis_brain_duplicate";
      if (a.brainId == null) {
        if (state.jv.brains.length >= 10) throw "javis_brain_limit_reached";
        const id = state.jv.nextBrain++;
        state.jv.brains.push({ brain_id: id, label: a.label, path, server_path: null, verify_state: "unverified", verified_at: null, is_default: false });
        return id;
      }
      const b = state.jv.brains.find((x: any) => x.brain_id === a.brainId);
      if (b) { if (b.path !== path) { b.verify_state = "unverified"; b.server_path = null; } b.label = a.label; b.path = path; }
      return a.brainId;
    },
    javis_ask_brain_remove: (a) => {
      const was = state.jv.brains.find((b: any) => b.brain_id === a.brainId);
      state.jv.brains = state.jv.brains.filter((b: any) => b.brain_id !== a.brainId);
      if (was?.is_default && state.jv.brains[0]) state.jv.brains[0].is_default = true;
    },
    javis_ask_brain_set_default: (a) => { for (const b of state.jv.brains) b.is_default = b.brain_id === a.brainId; },
    javis_ask_test_connection: () => {
      if (!rlt.jvTest.ok) throw rlt.jvTest.code;
      state.jv.lastCheck = "2026-12-06T08:00:00Z"; state.jv.lastVersion = rlt.jvTest.version ?? null;
      return { ok: true, server_version: rlt.jvTest.version ?? null };
    },
    javis_ask_status: () => jvStatus(),
    javis_ask_accept_consent: () => { state.jv.consent = true; },
    javis_ask_revoke_consent: () => { state.jv.consent = false; },
    javis_ask_verify_brain: (a) => {
      if (!a.verifyConsentAck) throw "javis_ack_required";
      const r = rlt.jvVerify;
      const b = state.jv.brains.find((x: any) => x.brain_id === a.brainId);
      if (b) b.verify_state = r.state;
      return { state: r.state, selected: b?.path ?? "", reported: r.reported };
    },
    javis_ask_use_brain_anyway: (a) => {
      const b = state.jv.brains.find((x: any) => x.brain_id === a.brainId);
      if (b) { b.server_path = a.serverPath; b.verify_state = "verified"; }
    },
    ai_cancel: () => { rlt.sum?.release?.(); rlt.jvRelease?.("cancel"); },
    // Tom tat (US-63/64): ke hoach va ket qua do test cau hinh qua rlt.sum; huy giai phong lenh dang treo.
    ai_summary_plan: (a) => {
      const base = { total_chars: 12_000, sent_chars: 12_000, input_cut: false, dropped_head: false, cap_chars: 200_000, chunks: 1, calls: 1, ...(rlt.sum?.plan ?? {}) };
      return { ...base, calls: base.calls + (a.translate ? 1 : 0), translate: !!a.translate };
    },
    ai_summarize: async (a) => {
      const cfg = rlt.sum ?? (rlt.sum = {});
      rlt.sumRuns = (rlt.sumRuns ?? []).concat([{ session_id: a.sessionId, provider: a.provider, ui_lang: a.uiLang, translate_to: a.translateTo }]);
      const plan = { total_chars: 12_000, sent_chars: 12_000, input_cut: false, dropped_head: false, cap_chars: 200_000, chunks: 1, calls: 1, ...(cfg.plan ?? {}), translate: !!a.translateTo };
      const out = (status: string, parts: any, translated: any, failed_at: number | null = null, error_code: string | null = null) => ({ status, error_code, failed_at, parts, translated, plan });
      const send = (stage: string, index: number, total: number) => { const ch = a.onProgress?.id; if (ch !== undefined) callbacks.get(ch)?.({ index: 0, message: { stage, index, total } }); };
      send("map", 1, plan.chunks);
      if (cfg.hold) {
        await new Promise<void>(r => { cfg.release = () => { cfg.release = undefined; r(); }; });
        return out("cancelled", null, null, 1);
      }
      if (cfg.fail) return out("failed", null, null, cfg.failAt ?? 1, cfg.fail);
      const parts = cfg.parts ?? { summary: "The team agreed to ship on Friday. <b>not bold</b>", key_points: ["Ship Friday", "Budget approved"], action_items: ["Ana sends the release notes"] };
      let translated: any = null;
      if (a.translateTo) { send("translate", 1, 1); translated = cfg.translated ?? { summary: "TRANSLATED " + parts.summary, key_points: ["T1"], action_items: ["T2"] }; }
      return out("completed", parts, translated);
    },
    // N-5 G1: nhac ghi am cuoc hop. Mock theo luat cua Rust: bat can xac nhan phap ly (loi `legal_required`), khong bao gio tu ghi.
    meeting_get: () => clone(state.meeting),
    meeting_set_enabled: (a: any) => {
      const m = state.meeting;
      if (a.on && !a.legalAck && !m.legalAck) throw "legal_required";
      if (a.on && a.legalAck) m.legalAck = true;
      m.enabled = !!a.on; if (!a.on) m.pendingApp = null;
      return clone(m);
    },
    meeting_dismiss_invite: () => { state.meeting.invite = "done"; return clone(state.meeting); },
    meeting_note_recording_success: () => { if (!state.meeting.enabled && state.meeting.invite === "none") state.meeting.invite = "pending"; return clone(state.meeting); },
    meeting_set_app_muted: (a: any) => { const x = state.meeting.apps.find((v: any) => v.id === a.appId); if (x) x.muted = !!a.muted; return clone(state.meeting); },
    meeting_respond: (a: any) => {
      const m = state.meeting;
      if (a.kind === "mute" && a.appId) { const x = m.apps.find((v: any) => v.id === a.appId); if (x) x.muted = true; }
      if (a.kind === "snooze") m.snoozedUntilMs = 1_900_000_000_000;
      m.pendingApp = null;
      return clone(m);
    },
    meeting_clear_data: () => { state.meeting.invite = "none"; state.meeting.silent = false; state.meeting.snoozedUntilMs = null; state.meeting.apps.forEach((v: any) => { v.muted = false; }); return clone(state.meeting); },
    meeting_reset_silent: () => { state.meeting.silent = false; return clone(state.meeting); },
    meeting_request_permission: () => { state.meeting.permission = "granted"; return clone(state.meeting); },
    // Chong quen tat phien (hop dong: src/lib/api.ts `guard*`). Loi la chuoi ngan nhu Rust: guard_confirm_required, guard_not_allowed.
    guard_get: () => clone(state.guard),
    guard_set_after: (a: any) => {
      const g = state.guard;
      if (a.minutes === null && (g.mode !== "byok" || !g.canTurnOff)) throw "guard_not_allowed";
      if (a.minutes !== null && !g.options.includes(a.minutes)) throw "guard_not_allowed";
      if (a.minutes === null && !a.confirmOff) throw "guard_confirm_required";
      g.afterMin = a.minutes;
      return clone(g);
    },
    guard_answer: (a: any) => {
      const g = state.guard;
      if (g.prompt) {
        if (a.keep) g.prompt = null;
        else { g.lastEnd = { reason: g.prompt.kind === "renew" ? "renew_declined" : "idle", minutes: g.prompt.silentMin, atMs: Date.now() }; g.prompt = null; if (state.run !== "idle") queueMicrotask(() => emitState("idle")); }
      }
      rlt.emitEvent("guard://changed", clone(g));
      return clone(g);
    },
    guard_dismiss_end: () => { state.guard.lastEnd = null; return clone(state.guard); },
    // N-2 (hop dong: src/ai/minutes.ts, Rust `minutes_*`, `ai_minutes_*`). Mock giu dung hinh dang tra ve va ba ban (hien tai, AI goc, ban truoc);
    // logic bat bien (ban AI goc bat bien, chi giu mot ban truoc) kiem o test Rust `rlt-store/tests/minutes.rs`, khong lap lai o day.
    minutes_langs: (a: any) => Object.keys(state.minutes).filter(k => k.startsWith(a.sessionId + "|")).map(k => k.split("|")[1]),
    minutes_sessions: () => [...new Set(Object.keys(state.minutes).map(k => k.split("|")[0]))],
    minutes_get: (a: any) => minOut(a.sessionId, a.lang),
    minutes_blank: (a: any) => {
      state.minutes[a.sessionId + "|" + a.lang] = { lang: a.lang, doc: minBlankDoc(), aiDoc: null, prev: null, provider: null };
      return minOut(a.sessionId, a.lang);
    },
    minutes_save: (a: any) => { const m = state.minutes[a.sessionId + "|" + a.lang]; if (!m) throw "minutes_storage"; m.doc = clone(a.doc); },
    minutes_restore_ai: (a: any) => {
      const m = state.minutes[a.sessionId + "|" + a.lang]; if (!m?.aiDoc) throw "minutes_empty";
      m.prev = m.doc; m.doc = clone(m.aiDoc); return minOut(a.sessionId, a.lang);
    },
    minutes_restore_prev: (a: any) => {
      const m = state.minutes[a.sessionId + "|" + a.lang]; if (!m?.prev) throw "minutes_empty";
      [m.doc, m.prev] = [m.prev, m.doc]; return minOut(a.sessionId, a.lang);
    },
    minutes_delete: (a: any) => delete state.minutes[a.sessionId + "|" + a.lang],
    minutes_sources: (a: any) => a.refs.map((r: string) => ({ clock: r, source: "Source line at " + r, translation: "Linha de origem " + r })),
    minutes_preview: (a: any) => `PREVIEW ${a.args.template}/${a.args.format}/${a.args.labelLang}\n` + JSON.stringify(state.minutes[a.sessionId + "|" + a.lang]?.doc?.summary?.text ?? ""),
    minutes_export: (a: any) => {
      state.lastSuggest = { name: `${a.sessionId}-minutes.${a.args.format}`, dir: a.dir ?? "/Users/test/Documents" };
      if (state.savePick === null) return null;
      return { path: `${state.savePick ?? a.dir ?? "/Users/test/Documents"}/${a.sessionId}-minutes.${a.args.format}`, missingImages: 0, warning: null };
    },
    ai_minutes_draft: async (a: any) => {
      const cfg = rlt.sum ?? (rlt.sum = {});
      rlt.minRuns = (rlt.minRuns ?? []).concat([{ session_id: a.sessionId, lang: a.lang, provider: a.provider }]);
      const plan = { total_chars: 12_000, sent_chars: 12_000, input_cut: false, dropped_head: false, cap_chars: 200_000, chunks: 1, calls: 1, ...(cfg.plan ?? {}), translate: false };
      const out = (status: string, minutes: any, failed_at: number | null = null, error_code: string | null = null) => ({ status, errorCode: error_code, failedAt: failed_at, plan, minutes });
      const ch = a.onProgress?.id;
      if (ch !== undefined) callbacks.get(ch)?.({ index: 0, message: { stage: "map", index: 1, total: plan.chunks } });
      if (cfg.hold) {
        await new Promise<void>(r => { cfg.release = () => { cfg.release = undefined; r(); }; });
        return out("cancelled", null, 1);
      }
      if (cfg.fail) return out("failed", null, cfg.failAt ?? 1, cfg.fail);
      const key = a.sessionId + "|" + a.lang, old = state.minutes[key];
      const doc = clone(cfg.minutesDoc ?? minAiDoc());
      state.minutes[key] = { lang: a.lang, doc, aiDoc: clone(doc), prev: old ? old.doc : null, provider: a.provider ?? "gemini" };
      return out("completed", minOut(a.sessionId, a.lang));
    },
    ai_minutes_translate: (a: any) => {
      const from = state.minutes[a.sessionId + "|" + a.fromLang]; if (!from) throw "minutes_empty";
      const to = a.fromLang === "en" ? "pt-PT" : "en", d = clone(from.doc);
      d.summary.text = "TRANSLATED " + d.summary.text; d.points.forEach((p: any) => { p.text = "T " + p.text; }); d.translated = true;
      state.minutes[a.sessionId + "|" + to] = { lang: to, doc: d, aiDoc: null, prev: null, provider: a.provider ?? "gemini" };
      return minOut(a.sessionId, to);
    },
    ai_ask: async (a) => {
      const p = a.params;
      const chipA = chipAsk(p.chip_id, a.params.ui_lang ?? "en");
      if (p.provider === "javis" || state.convs.some((c: any) => c.conversation_id === p.conversation_id && c.provider === "javis")) return javisAsk(a);
      let conv = state.convs.find((c: any) => c.conversation_id === p.conversation_id);
      if (!conv) {
        conv = { conversation_id: state.nextConv++, session_id: p.session_id, provider: p.provider ?? "gemini", model_name: null, title: p.text ?? chipA?.label, updated_at: "2026-11-14T10:00:00Z" };
        state.convs.push(conv); state.msgs[conv.conversation_id] = [];
      }
      const list = state.msgs[conv.conversation_id];
      // Cong gui anh, dung thu tu cua Rust: anh con ton tai -> nha cung cap doc duoc anh -> da dong y gui anh. Khong bao gio gui chu khong.
      const imgIds: number[] = p.attach_image_ids ?? [];
      if (imgIds.length) {
        const prov = aiSettings().providers.find((x: any) => x.provider === (p.provider ?? "gemini"));
        if (!imgIds.every(id => state.images.some((i: any) => i.id === id))) throw "image_expired";
        if (!prov?.accepts_images) throw "provider_no_vision";
        if (!prov?.image_consented) throw "image_consent_required";
      }
      const attachIds: number[] = p.attach_document_ids ?? [];
      if (attachIds.length || (state.docAttached[conv.conversation_id] ?? []).length) {
        if (!docConsentOk(p.provider ?? "gemini")) throw "doc_consent_required";
        const att = state.docAttached[conv.conversation_id] ?? (state.docAttached[conv.conversation_id] = []);
        for (const id of attachIds) if (!att.includes(id)) att.push(id);
      }
      // Session phu (giong `prepare_ses`): can dong y cua nha cung cap, toi da 3, chi nhan session co that va co chu.
      const sesIds: string[] = p.attach_session_ids ?? [];
      if (sesIds.length || (state.sesAttached[conv.conversation_id] ?? []).length) {
        if (!sesConsentOf(p.provider ?? "gemini")) throw "ses_consent_required";
        const att = state.sesAttached[conv.conversation_id] ?? (state.sesAttached[conv.conversation_id] = []);
        for (const id of sesIds) {
          const r = state.sessions.find((x: any) => x.sessionId === id);
          if (id === p.session_id) throw "ses_self";
          if (!r || (rlt.sesGone ?? []).includes(id)) throw "ses_missing";
          if (r.lines === 0) throw "ses_empty";
          if (!att.includes(id)) { if (att.length >= 3) throw "ses_limit_reached"; att.push(id); }
        }
      }
      const mk = (role: string, content: string, chip: string | null, reply: number | null) => ({
        message_id: state.nextMsg++, conversation_id: conv.conversation_id, role, reply_to_message_id: reply, chip_kind: chip,
        chip_label: role === "user" && chipA ? chipA.label : null,
        content, status: "completed", model_name: null, error_code: null, context_truncated: null, image_count: 0,
      });
      const u = mk("user", p.text ?? chipA!.text, chipA ? (chipA.chip.origin ?? "custom") : null, null);
      u.image_count = imgIds.length;
      state.images = state.images.filter((i: any) => !imgIds.includes(i.id));
      let reply = "Reply to: " + (p.text ?? chipA!.label) + " (turn " + (list.filter((m: any) => m.role === "user").length + 1) + ")";
      const used = (state.docAttached[conv.conversation_id] ?? []).map((id: number, i: number) => ({ d: state.docs.find((x: any) => x.document_id === id), label: "D" + (i + 1) }));
      // Co tai lieu: tra loi co trich dan [D1 p.1] / [D2 slide 2] / [D3 §Intro]; "[D9 p.1]" la nhan khong co that nen KHONG thanh chip.
      const refs: string[] = used.map((x: any) => x.d.format === "pptx" ? x.label + " slide 2" : x.d.format === "docx" ? x.label + " §Intro" : x.label + " p.1");
      if (used.length) reply += " " + refs.map(r => "[" + r + "]").join(" ") + " [D9 p.1] [x](http://evil.example) ![i](http://evil.example/i.png)";
      const ai: any = mk("assistant", reply, null, u.message_id);
      if (used.length) {
        ai.docs_used = used.map((x: any) => ({ label: x.label, document_id: x.d.document_id, document_name: x.d.display_name, chars_sent: x.d.md_chars, chunks_used: 2, chunks_total: 3 }));
        ai.doc_refs = refs; ai.context_doc_truncated = true;
      }
      const sesUsed = (state.sesAttached[conv.conversation_id] ?? []).map((id: string, i: number) => ({ id, r: state.sessions.find((x: any) => x.sessionId === id), label: "S" + (i + 2) }));
      // Co session phu: tra loi co trich dan [S2 00:01:05]; "[S4 00:00:01]" la nhan khong co that nen KHONG thanh chip.
      const sesRefs: string[] = sesUsed.map((x: any) => x.label + " 00:01:05");
      if (sesUsed.length) {
        reply += " " + sesRefs.map(r => "[" + r + "]").join(" ") + " [S4 00:00:01]";
        ai.content = reply;
        ai.sessions_used = sesUsed.map((x: any, i: number) => ({ label: x.label, session_id: x.id, session_name: x.r?.title ?? x.id, chars_sent: 100, lines_used: i === 0 ? 1 : 2, lines_total: i === 0 ? 3 : 2, chunks_used: 1, chunks_total: 1 }));
        ai.ses_refs = sesRefs; ai.context_ses_truncated = true;
      }
      list.push(u, ai);
      rlt.aiAsks = (rlt.aiAsks ?? []).concat([{ session_id: p.session_id, text: p.text, chip: chipA ? (chipA.chip.origin ?? "custom") : null, chip_id: p.chip_id ?? null, chip_text: chipA?.text ?? null, conversation_id: p.conversation_id, attach_document_ids: p.attach_document_ids ?? [], attach_image_ids: imgIds, attach_session_ids: p.attach_session_ids ?? [] }]);
      const ch = a.onUpdate?.id;
      // Test giu cau tra loi dang chay: phat mot doan dang do roi doi `__rlt.aiRelease()` moi xong.
      if (rlt.aiHold) {
        if (ch !== undefined) callbacks.get(ch)?.({ index: 0, message: { assistant_message_id: ai.message_id, text: "Partial answer" } });
        await new Promise<void>(res => { rlt.aiRelease = () => { rlt.aiHold = false; res(); }; });
      }
      if (ch !== undefined) callbacks.get(ch)?.({ index: 1, message: { assistant_message_id: ai.message_id, text: reply } });
      return { conversation_id: conv.conversation_id, user_message_id: u.message_id, assistant_message_id: ai.message_id, status: "completed", error_code: null, text: reply, doc_refs: ai.doc_refs ?? [], context_doc_truncated: !!ai.context_doc_truncated, ses_refs: ai.ses_refs ?? [], context_ses_truncated: !!ai.context_ses_truncated };
    },
  };

  w.__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: "main" }, currentWebview: { windowLabel: "main", label: "main" } },
    transformCallback(cb: (m: unknown) => void) { const id = nextCb++; callbacks.set(id, cb); return id; },
    unregisterCallback(id: number) { callbacks.delete(id); },
    async invoke(cmd: string, args: any = {}, options?: any) {
      // Than nhi phan tho (ai_doc_import): chi ghi do dai, khong nhan ban sao ca tep vao nhat ky goi.
      rlt.calls.push({ cmd, args: args instanceof Uint8Array ? { bytes: args.length, headers: options?.headers } : clone(args ?? {}) });
      const h = handlers[cmd];
      if (!h) { rlt.unhandled.push(cmd); throw "mock_unhandled:" + cmd; }
      // Mot nhip bat dong bo that, nhu mot lenh IPC.
      await Promise.resolve();
      // Lenh cham (ms) hoac treo han (-1): mo phong luong UI Windows bi ket, lenh khong bao gio tra ve.
      const wait = rlt.delay[cmd];
      if (wait === -1) await new Promise(() => {});
      else if (wait) await new Promise(r => setTimeout(r, wait));
      const code = rlt.fail[cmd];
      if (code) throw code;
      return h(args, options);
    },
  };
  // Thu Hai dau tuan hien tai theo cung cong thuc voi giao dien (UTC), de tuan 0 co du lieu.
  const d = new Date(); const utc = new Date(Date.UTC(d.getUTCFullYear(), d.getUTCMonth(), d.getUTCDate()));
  rlt.thisMonday = utc.toISOString().slice(0, 10);
}
