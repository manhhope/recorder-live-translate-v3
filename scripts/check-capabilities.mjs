// Kiem tra tinh (CI): moi lenh Tauri tu dinh nghia trong manifest ma src/lib/api.ts goi phai co `allow-<lenh>`
// o it nhat mot file trong src-tauri/capabilities/ (lenh cua so phu de nam o overlay.json, con lai o main.json). Thieu quyen thi Tauri ACL tu choi luc chay, giao dien chi thay loi chung.
import fs from "node:fs";
const build = fs.readFileSync("src-tauri/build.rs", "utf8");
const manifest = new Set([...build.slice(build.indexOf("APP_COMMANDS"), build.indexOf("];")).matchAll(/"([a-z0-9_]+)"/g)].map(m => m[1]));
const sessionSrc = fs.readFileSync("src-tauri/src/session/mod.rs", "utf8");
const api = fs.readFileSync("src/lib/api.ts", "utf8");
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
