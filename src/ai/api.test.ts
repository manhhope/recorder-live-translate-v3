import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { CLI_PROVIDERS, PROVIDERS, canLogin, cliKey, docBudgetTokens, docFormatOfName, cliStatusKey, enabledProviders, errKey, imagesFromClipboard, imgErrKey, isCli, isImageErr, isPastableImage, loginActive, loginErrKey, providerLabelKey, signInPrimary } from "./api.ts";

const load = (l: string) => JSON.parse(readFileSync(new URL(`../locales/${l}.json`, import.meta.url), "utf8")) as Record<string, string>;

test("Codex va Claude deu la nha cung cap CLI (Codex chi hien khi backend bat co)", () => {
  assert.deepEqual(CLI_PROVIDERS, ["claude_cli", "codex_cli", "antigravity_cli"]);
  for (const p of CLI_PROVIDERS) { assert.ok(PROVIDERS.includes(p)); assert.ok(isCli(p)); }
  assert.ok(!isCli("openai") && !isCli(null));
  assert.equal(providerLabelKey("codex_cli"), "ai.provider.codexcli");
});

test("loi CLI cua Codex dung chuoi rieng, cac nha cung cap khac giu nguyen", () => {
  assert.equal(errKey("cli_not_installed", "codex_cli"), "ai.err.cli.notinstalled.codex");
  assert.equal(errKey("cli_not_installed", "claude_cli"), "ai.err.cli.notinstalled");
  assert.equal(errKey("provider_rate_limited", "codex_cli"), "ai.err.rate");
  assert.equal(errKey("khong_biet", "codex_cli"), "ai.err.generic");
  assert.equal(cliKey("set.cli.title", "codex_cli"), "set.cli.title.codex");
  assert.equal(cliKey("set.cli.title", "claude_cli"), "set.cli.title");
});

test("moi chuoi CLI cua Codex co du trong en va pt-PT", () => {
  const codes = ["cli_not_installed", "cli_not_logged_in", "cli_login_expired", "cli_quota_exhausted", "cli_timeout", "cli_unknown"];
  const keys = [
    ...codes.map(c => errKey(c, "codex_cli")),
    ...["set.cli.title", "set.cli.path", "set.cli.path.hint", "set.cli.need", "ask.cli.risk", "ai.consent.cli.title", "ai.consent.cli.body"].map(k => cliKey(k, "codex_cli")),
    providerLabelKey("codex_cli"),
  ];
  for (const l of ["en", "pt-PT"]) { const m = load(l); for (const k of keys) assert.ok(m[k], `${l}: ${k}`); }
});

test("Codex BAT mac dinh (3.0.6): giao dien liet ke dung nha cung cap backend tra ve", () => {
  const all = { providers: PROVIDERS.map(provider => ({ provider })) };
  assert.deepEqual(enabledProviders(CLI_PROVIDERS, all), ["claude_cli", "codex_cli", "antigravity_cli"]);
  // Chua co du lieu backend: hien du (ban mac dinh bat Codex).
  assert.deepEqual(enabledProviders(CLI_PROVIDERS, null), ["claude_cli", "codex_cli", "antigravity_cli"]);
  // Build tat co (`--no-default-features`): backend khong tra Codex thi khong hien.
  const off = { providers: (["gemini", "openai", "ollama", "compat", "claude_cli", "antigravity_cli"] as const).map(provider => ({ provider })) };
  assert.deepEqual(enabledProviders(CLI_PROVIDERS, off), ["claude_cli", "antigravity_cli"]);
});

test("tu do CLI: Sign in la nut chinh khi da cai ma chua dang nhap; agy khong co nut", () => {
  const info = (status: "ready" | "not_installed" | "not_logged_in" | "unknown") => ({ path: "/x/claude", version: "1", status });
  assert.ok(signInPrimary("claude_cli", info("not_logged_in")));
  assert.ok(signInPrimary("codex_cli", info("unknown")));
  assert.ok(!signInPrimary("claude_cli", info("ready")));
  assert.ok(!signInPrimary("claude_cli", info("not_installed")));
  assert.ok(!signInPrimary("claude_cli", null));
  assert.ok(!signInPrimary("antigravity_cli", info("not_logged_in")));
  assert.equal(cliStatusKey("not_logged_in"), "set.cli.st.notloggedin");
});

test("moi chuoi moi cua man tu do va dang nhap co du trong en va pt-PT, khong co tieng Viet", () => {
  const keys = [
    ...["checking", "ready", "not_installed", "not_logged_in", "unknown"].map(k => cliStatusKey(k as "ready")),
    "set.cli.found", "set.cli.recheck", "set.cli.adv", "set.login.copycode", "set.login.opendevice", "set.login.verify",
    ...CLI_PROVIDERS.flatMap(p => ["set.cli.install", "set.cli.notloggedin.help"].map(k => cliKey(k, p))),
  ];
  const vi = /[\u0103\u0111\u01a1\u01b0\u1ea0-\u1ef9]/i;
  for (const l of ["en", "pt-PT"]) {
    const m = load(l);
    for (const k of keys) { assert.ok(m[k], `${l}: ${k}`); assert.ok(!vi.test(m[k]), `${l}: ${k} co chu tieng Viet`); }
  }
});

test("Antigravity (agy): chuoi rieng .agy, co du trong en va pt-PT, khong co nut dang nhap", () => {
  assert.equal(cliKey("set.cli.title", "antigravity_cli"), "set.cli.title.agy");
  assert.equal(errKey("cli_timeout", "antigravity_cli"), "ai.err.cli.timeout.agy");
  assert.equal(providerLabelKey("antigravity_cli"), "ai.provider.antigravitycli");
  assert.ok(isCli("antigravity_cli"));
  assert.ok(canLogin("claude_cli") && canLogin("codex_cli") && !canLogin("antigravity_cli") && !canLogin("openai"));
  const codes = ["cli_not_installed", "cli_not_logged_in", "cli_login_expired", "cli_quota_exhausted", "cli_timeout", "cli_unknown"];
  const keys = [
    ...codes.map(c => errKey(c, "antigravity_cli")),
    ...["set.cli.title", "set.cli.path", "set.cli.path.hint", "set.cli.need", "ask.cli.risk", "ai.consent.cli.title", "ai.consent.cli.body"].map(k => cliKey(k, "antigravity_cli")),
    providerLabelKey("antigravity_cli"), "set.cli.signin.agy",
  ];
  for (const l of ["en", "pt-PT"]) { const m = load(l); for (const k of keys) assert.ok(m[k], `${l}: ${k}`); }
});

test("dang nhap CLI: moi ma loi co chuoi trong en va pt-PT, pha dang chay duoc nhan dung", () => {
  const codes = ["cli_not_installed", "login_no_link", "login_expired", "login_timeout", "login_not_saved", "login_already_running",
    "login_invalid_code", "login_unsupported", "login_spawn_failed", "login_unknown", "khong_biet", null];
  for (const l of ["en", "pt-PT"]) { const m = load(l); for (const c of codes) assert.ok(m[loginErrKey(c, "claude_cli")], `${l}: ${c}`); }
  assert.equal(loginErrKey("cli_not_installed", "codex_cli"), "ai.err.cli.notinstalled.codex");
  assert.equal(loginErrKey("khong_biet"), "set.login.err.unknown");
  const snap = (phase: any) => ({ phase, url: null, device_code: null, error: null, needs_code: false, remaining_secs: 1 });
  for (const p of ["starting", "waiting_user", "code_sent", "verifying"]) assert.ok(loginActive(snap(p)));
  for (const p of ["done", "failed", "cancelled"]) assert.ok(!loginActive(snap(p)));
  assert.ok(!loginActive(null));
  for (const l of ["en", "pt-PT"]) { const m = load(l); for (const k of Object.keys(m).filter(k => k.startsWith("set.login."))) assert.ok(m[k]); }
});

test("ma loi doc_* anh xa dung khoa i18n va khoa co du trong en va pt-PT", () => {
  const codes: Record<string, string> = {
    doc_unsupported: "ai.err.doc.unsupported", doc_too_large: "ai.err.doc.toolarge", doc_empty_text: "ai.err.doc.empty",
    doc_encrypted: "ai.err.doc.encrypted", doc_corrupt: "ai.err.doc.corrupt", doc_timeout: "ai.err.doc.timeout",
    doc_limit_reached: "ai.err.doc.limit", doc_missing: "ai.err.doc.missing", doc_consent_required: "ai.err.doc.consent",
  };
  for (const [code, key] of Object.entries(codes)) {
    assert.equal(errKey(code, "gemini"), key, code);
    for (const l of ["en", "pt-PT"]) assert.ok(load(l)[key], `${l} thieu ${key}`);
  }
});

test("docFormatOfName chi nhan pdf, docx, pptx (khong phan biet hoa thuong); docBudgetTokens = ky tu / 3", () => {
  assert.equal(docFormatOfName("Report.PDF"), "pdf");
  assert.equal(docFormatOfName(" deck.pptx "), "pptx");
  assert.equal(docFormatOfName("a.b.docx"), "docx");
  for (const n of ["notes.txt", "old.doc", "slides.ppt", "x.pdf.exe", "pdf"]) assert.equal(docFormatOfName(n), null, n);
  assert.equal(docBudgetTokens(40000), 13333);
  assert.equal(docBudgetTokens(0), 0);
});

test("giao dien Hoi AI khong ve markdown/HTML tu van ban mo hinh: khong {@html}, <a>, <img>, thu vien markdown", () => {
  // Van ban mo hinh la du lieu khong tin cay (ADR-21 muc 8): chi hien dang van ban thuan; chip trich dan den tu doc_refs.
  const dir = new URL("./", import.meta.url);
  const files = readdirSync(dir).filter(f => f.endsWith(".svelte"));
  assert.ok(files.includes("AskAiPopup.svelte") && files.includes("DocPreview.svelte"));
  for (const f of files) {
    // Bo chu thich de chi bat ma that (chu thich co the nhac den {@html}).
    const src = readFileSync(new URL(f, dir), "utf8").replace(/<!--[\s\S]*?-->/g, "").replace(/\/\*[\s\S]*?\*\//g, "").replace(/^\s*\/\/.*$/gm, "");
    assert.ok(!/\{@html\b/.test(src), `${f} dung {@html}`);
    assert.ok(!/<a[\s>]/.test(src), `${f} co the <a>`);
    // Ngoai le duy nhat: khay anh nguoi dung dan (ImageTray) hien anh thu nho do chinh Rust tao (data URL), khong phai van ban mo hinh.
    if (f !== "ImageTray.svelte") assert.ok(!/<img[\s>]/.test(src), `${f} co the <img>`);
    else for (const m of src.matchAll(/<img\b[^>]*>/g)) assert.ok(/\bsrc=\{im\.thumb\}/.test(m[0]), `ImageTray: <img> chi duoc dung src={im.thumb}: ${m[0]}`);
    assert.ok(!/\bfrom\s+["'](marked|markdown-it|showdown|remark|micromark|snarkdown)/.test(src), `${f} nhap thu vien markdown`);
  }
  const pkg = JSON.parse(readFileSync(new URL("../../package.json", import.meta.url), "utf8"));
  const deps = Object.keys({ ...pkg.dependencies, ...pkg.devDependencies });
  assert.deepEqual(deps.filter(d => /^(marked|markdown-it|showdown|remark|micromark|snarkdown|dompurify)/.test(d)), []);
});

test("dan anh: chi PNG/JPEG tu clipboardData, khong lay gif/webp/van ban", () => {
  assert.ok(isPastableImage({ type: "image/png" }) && isPastableImage({ type: "IMAGE/JPEG" }));
  assert.ok(!isPastableImage({ type: "image/gif" }) && !isPastableImage({ type: "image/webp" }) && !isPastableImage({ type: "" }));
  const png = { type: "image/png" } as File, gif = { type: "image/gif" } as File, jpg = { type: "image/jpeg" } as File;
  const item = (kind: string, f: File | null) => ({ kind, getAsFile: () => f });
  const dt = { items: [item("string", null), item("file", png), item("file", gif), item("file", jpg)], files: [] } as unknown as DataTransfer;
  assert.deepEqual(imagesFromClipboard(dt), [png, jpg]);
  // Khong co `items` (mot so webview) thi doc `files`; khong co gi thi rong.
  assert.deepEqual(imagesFromClipboard({ files: [gif, png] } as unknown as DataTransfer), [png]);
  assert.deepEqual(imagesFromClipboard(null), []);
  assert.deepEqual(imagesFromClipboard({ items: [item("string", null)], files: [] } as unknown as DataTransfer), []);
});

test("dan anh: ma loi anh ra chuoi rieng; CLI khong doc duoc anh dung cau rieng; moi khoa co o en va pt-PT", () => {
  assert.equal(imgErrKey("image_expired"), "ask.img.expired");
  assert.equal(imgErrKey("provider_no_vision", "openai"), "ask.img.no_vision");
  assert.equal(imgErrKey("provider_no_vision", "codex_cli"), "ask.img.no_vision_cli");
  assert.equal(errKey("image_too_big"), "ask.img.too_big");
  assert.ok(isImageErr("image_format") && isImageErr("provider_no_vision") && !isImageErr("provider_unreachable") && !isImageErr(null));
  const en = load("en"), pt = load("pt-PT");
  for (const code of ["image_too_many", "image_too_big", "image_total_too_big", "image_format", "image_read_failed", "image_expired", "image_consent_required", "provider_no_vision"]) {
    const k = imgErrKey(code, "openai");
    assert.ok(en[k] && pt[k], `${code} -> ${k} thieu ban dich`);
  }
});
