// Kiem tra tinh (CI): moi lenh Tauri tu dinh nghia trong manifest ma src/lib/api.ts goi phai co `allow-<lenh>`
// o it nhat mot file trong src-tauri/capabilities/ (lenh cua so phu de nam o overlay.json, con lai o main.json). Thieu quyen thi Tauri ACL tu choi luc chay, giao dien chi thay loi chung.
import fs from "node:fs";
const build = fs.readFileSync("src-tauri/build.rs", "utf8");
const manifest = new Set([...build.slice(build.indexOf("APP_COMMANDS"), build.indexOf("];")).matchAll(/"([a-z0-9_]+)"/g)].map(m => m[1]));
const sessionSrc = fs.readFileSync("src-tauri/src/session/mod.rs", "utf8");
// N-2: lenh bien ban nam o src/ai/minutes.ts (goi tu cua so Hoi AI va man Phien), cung phai co quyen.
const api = fs.readFileSync("src/lib/api.ts", "utf8") + fs.readFileSync("src/ai/minutes.ts", "utf8");
const called = new Set([...api.matchAll(/invoke(?:<[^>]*>)?\(\s*"([a-z0-9_]+)"/g)].map(m => m[1]));
const main = fs.readdirSync("src-tauri/capabilities").filter(f => f.endsWith(".json"))
  .flatMap(f => JSON.parse(fs.readFileSync("src-tauri/capabilities/" + f, "utf8")).permissions);
const missing = [...called].filter(c => manifest.has(c) && !main.includes("allow-" + c.replace(/_/g, "-")));
const unregistered = [...called].filter(c => !manifest.has(c) && !sessionSrc.includes(`fn ${c}(`) && !/^plugin:/.test(c));
if (missing.length) { console.error("capabilities thieu quyen cho lenh:", missing.join(", ")); process.exit(1); }
console.log(`OK: ${called.size} lenh goi tu api.ts, ${[...called].filter(c => manifest.has(c)).length} nam trong manifest va deu duoc cap quyen`);
if (unregistered.length) console.log("Luu y (khong nam trong manifest, ACL khong kiem):", unregistered.join(", "));

// US-33: quyen cap nhat chi duoc o cua so `main` (khong cua so phu, khong quyen `updater:*` cua plugin, khong `process:*`).
const bad = [];
for (const f of fs.readdirSync("src-tauri/capabilities").filter(x => x.endsWith(".json"))) {
  const cap = JSON.parse(fs.readFileSync("src-tauri/capabilities/" + f, "utf8"));
  const perms = cap.permissions.map(p => (typeof p === "string" ? p : p.identifier));
  const upd = perms.filter(p => /^allow-update-/.test(p) || /^updater:/.test(p) || /^process:/.test(p));
  const isMain = JSON.stringify(cap.windows) === JSON.stringify(["main"]);
  if (upd.length && !(f === "main.json" && isMain && upd.every(p => /^allow-update-/.test(p)))) bad.push(`${f}: ${upd.join(", ")}`);
}
if (bad.length) { console.error("quyen cap nhat nam ngoai cua so main hoac dung quyen plugin:", bad.join(" | ")); process.exit(1); }
console.log("OK: quyen cap nhat chi o capabilities/main.json (cua so main), khong cap updater:* / process:*");

const askAi = JSON.parse(fs.readFileSync("src-tauri/capabilities/ask-ai.json", "utf8"));
const expectedDocs = ["allow-ai-doc-import", "allow-ai-doc-list", "allow-ai-doc-list-attached", "allow-ai-doc-attach", "allow-ai-doc-detach", "allow-ai-doc-preview", "allow-ai-doc-accept-consent"];
const actualDocs = askAi.permissions.filter(p => p.startsWith("allow-ai-doc-"));
if (JSON.stringify(actualDocs.sort()) !== JSON.stringify([...expectedDocs].sort())) {
  console.error("ask-ai.json phai cap dung 7 lenh tai lieu can thiet:", actualDocs.join(", "));
  process.exit(1);
}
console.log("OK: ask-ai chi co 7 quyen tai lieu can cho upload/xem/gan, khong co quyen thong ke/xoa/thu hoi");

// ADR-22 QD-10 (anh dan vao Hoi AI): ask-ai chi co 3 lenh anh (them, go, dong y gui anh). Khong co lenh thu hoi
// (thu hoi chi o main), khong quyen clipboard, fs, shell, dialog, http: anh di qua su kien `paste` cua o chat.
const expectedImgs = ["allow-ai-image-add", "allow-ai-image-remove", "allow-ai-image-accept-consent"];
const actualImgs = askAi.permissions.filter(p => typeof p === "string" && p.startsWith("allow-ai-image-"));
if (JSON.stringify([...actualImgs].sort()) !== JSON.stringify([...expectedImgs].sort())) {
  console.error("ask-ai.json phai cap dung 3 lenh anh (them, go, dong y gui anh):", actualImgs.join(", "));
  process.exit(1);
}
const forbidden = askAi.permissions.map(p => (typeof p === "string" ? p : p.identifier))
  .filter(p => /^(clipboard-manager|fs|shell|dialog|http|opener)[:-]/.test(p));
if (forbidden.length) { console.error("ask-ai.json khong duoc cap quyen clipboard/fs/shell/dialog/http:", forbidden.join(", ")); process.exit(1); }
const mainCap = JSON.parse(fs.readFileSync("src-tauri/capabilities/main.json", "utf8"));
if (!mainCap.permissions.includes("allow-ai-image-revoke-consent")) { console.error("main.json thieu allow-ai-image-revoke-consent"); process.exit(1); }
console.log("OK: ask-ai chi co 3 quyen anh (them, go, dong y gui anh), khong clipboard/fs/shell/dialog/http; thu hoi dong y gui anh chi o main");

// ADR-24 (session phu trong Hoi AI): ask-ai co dung 5 lenh session, thu hoi dong y chi o main.
const expectedSes = ["allow-ai-ses-list", "allow-ai-ses-list-attached", "allow-ai-ses-apply", "allow-ai-ses-preview", "allow-ai-ses-accept-consent"];
const actualSes = askAi.permissions.filter(p => typeof p === "string" && p.startsWith("allow-ai-ses-"));
if (JSON.stringify([...actualSes].sort()) !== JSON.stringify([...expectedSes].sort())) {
  console.error("ask-ai.json phai cap dung 5 lenh session phu:", actualSes.join(", "));
  process.exit(1);
}
if (!mainCap.permissions.includes("allow-ai-ses-revoke-consent")) { console.error("main.json thieu allow-ai-ses-revoke-consent"); process.exit(1); }
console.log("OK: ask-ai chi co 5 quyen session phu; thu hoi dong y gui session chi o main");

// ADR-25 (Hoi AI qua Javis) + D-4 (Dev Lead): 13 lenh `javis_ask_*`. Cua so main co du 13. Cua so Hoi AI noi (ask-ai) co DUNG 4 lenh
// (status, accept_consent, verify_brain, use_brain_anyway), khong lenh nao tra token hay cau hinh. MOI lenh con lai, o ask-ai va moi cua so phu khac, la THUA.
// Kiem: (1) THUA quyen o cua so phu, (2) ask-ai co dung 4 quyen, (3) lenh goi tu giao dien ma khong co trong manifest, (4) manifest du 13 lenh va du quyen o main.
const JAVIS_ASK = ["get_config", "save_config", "set_token", "clear_token", "brain_save", "brain_remove", "brain_set_default", "test_connection", "status", "accept_consent", "revoke_consent", "verify_brain", "use_brain_anyway"].map(c => "javis_ask_" + c);
const ASK_AI_JAVIS = ["status", "accept_consent", "verify_brain", "use_brain_anyway"].map(c => "javis_ask_" + c);
const permName = p => (typeof p === "string" ? p : p.identifier);
const kebabPerm = c => "allow-" + c.replace(/_/g, "-");
const surplus = [];
for (const f of fs.readdirSync("src-tauri/capabilities").filter(x => x.endsWith(".json") && x !== "main.json")) {
  const cap = JSON.parse(fs.readFileSync("src-tauri/capabilities/" + f, "utf8"));
  const allowed = f === "ask-ai.json" ? ASK_AI_JAVIS.map(kebabPerm) : [];
  for (const p of cap.permissions.map(permName)) if (/^allow-javis-ask-/.test(p) && !allowed.includes(p)) surplus.push(`${f}: ${p}`);
}
if (surplus.length) { console.error("THUA quyen javis_ask_* ngoai main.json (ask-ai chi duoc 4 lenh cua D-4):", surplus.join(" | ")); process.exit(1); }
const askAiJavis = askAi.permissions.map(permName).filter(p => /^allow-javis-ask-/.test(p));
if (JSON.stringify([...askAiJavis].sort()) !== JSON.stringify(ASK_AI_JAVIS.map(kebabPerm).sort())) {
  console.error("ask-ai.json phai cap dung 4 quyen javis_ask_* (D-4), dang co:", askAiJavis.join(", ") || "(khong)");
  process.exit(1);
}
const uiSrc = ["src/lib/api.ts", "src/ai/api.ts"].filter(f => fs.existsSync(f)).map(f => fs.readFileSync(f, "utf8")).join("\n");
const javisCalled = [...new Set([...uiSrc.matchAll(/invoke(?:<[^>]*>)?\(\s*"(javis_ask_[a-z0-9_]+)"/g)].map(m => m[1]))];
const notInManifest = javisCalled.filter(c => !manifest.has(c));
if (notInManifest.length) { console.error("giao dien goi lenh javis_ask_* khong co trong APP_COMMANDS:", notInManifest.join(", ")); process.exit(1); }
const manifestJavis = [...manifest].filter(c => c.startsWith("javis_ask_"));
if (JSON.stringify([...manifestJavis].sort()) !== JSON.stringify([...JAVIS_ASK].sort())) {
  console.error("APP_COMMANDS phai co dung 13 lenh javis_ask_*, dang co:", manifestJavis.join(", "));
  process.exit(1);
}
const mainPerms = mainCap.permissions.map(permName);
const lacking = JAVIS_ASK.filter(c => !mainPerms.includes(kebabPerm(c)));
if (lacking.length) { console.error("main.json thieu quyen:", lacking.map(kebabPerm).join(", ")); process.exit(1); }
console.log(`OK: 13 lenh javis_ask_* co trong manifest, du quyen o main.json; ask-ai co dung 4 (${ASK_AI_JAVIS.map(c => c.replace("javis_ask_", "")).join(", ")}); khong quyen thua o cua so phu (giao dien goi ${javisCalled.length} lenh)`);

// Huong dan model ("?" o Default model): lenh mo trang chinh thuc chi o cua so main, chi nhan TEN chu de (enum), khong nhan URL.
const helpPerm = "allow-ai-help-open-link";
const helpCaps = fs.readdirSync("src-tauri/capabilities").filter(f => f.endsWith(".json"))
  .filter(f => JSON.parse(fs.readFileSync("src-tauri/capabilities/" + f, "utf8")).permissions.map(permName).includes(helpPerm));
if (JSON.stringify(helpCaps) !== JSON.stringify(["main.json"])) { console.error("allow-ai-help-open-link phai chi o main.json, dang o:", helpCaps.join(", ") || "(khong dau)"); process.exit(1); }
if (!manifest.has("ai_help_open_link")) { console.error("APP_COMMANDS thieu ai_help_open_link"); process.exit(1); }
const helpFn = fs.readFileSync("src-tauri/src/ai/mod.rs", "utf8").match(/pub async fn ai_help_open_link\(([^)]*)\)/);
if (!helpFn || !/topic:\s*rlt_ai::help::HelpTopic/.test(helpFn[1]) || /url|String|&str/i.test(helpFn[1].replace("rlt_ai::help::HelpTopic", ""))) { console.error("ai_help_open_link chi duoc nhan HelpTopic, khong nhan URL/chuoi"); process.exit(1); }
const helpUi = fs.readFileSync("src/ai/api.ts", "utf8");
if (!/invoke<void>\("ai_help_open_link", \{ topic \}\)/.test(helpUi)) { console.error("giao dien phai goi ai_help_open_link chi voi { topic }"); process.exit(1); }
console.log("OK: ai_help_open_link chi o main.json, tham so la HelpTopic (khong URL), giao dien chi gui ten chu de");
