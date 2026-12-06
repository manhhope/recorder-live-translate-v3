// NOTICE phai ghi cong MOI goi npm ma ban phat hanh giao dien that su chua (review truoc-ban-1, muc do 1:
// @tauri-apps/api nam o devDependencies nhung duoc Vite gop vao bundle nen bi sot).
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { bundledPackages, importedPackages } from "../../scripts/npm-notice-data.mjs";

const notice = readFileSync(new URL("../../NOTICE", import.meta.url), "utf8");
const raw = JSON.parse(readFileSync(new URL("../../third-party/license-checker-npm-production.json", import.meta.url), "utf8")) as Record<string, { licenses: string }>;

/** Phan "NPM PACKAGES" cua NOTICE: moi dong `ten@phienban | giay phep | kho`. */
const npmListed = (() => {
  const start = notice.indexOf("NPM PACKAGES (");
  const end = notice.indexOf("\nNOTES\n", start);
  return notice
    .slice(start, end)
    .split("\n")
    .filter((l) => l.includes(" | "))
    .map((l) => l.split(" | ")[0]);
})();
const nameOf = (id: string) => id.slice(0, id.lastIndexOf("@"));
const listedNames = new Set(npmListed.map(nameOf));

test("moi goi duoc import tu src/ (ngoai goi noi bo) co ten trong NOTICE", () => {
  const imported = importedPackages();
  assert.ok(imported.includes("@tauri-apps/api"), "quet import phai thay @tauri-apps/api");
  assert.ok(imported.includes("svelte-i18n"));
  for (const p of imported) assert.ok(listedNames.has(p), `NOTICE thieu goi npm duoc import: ${p}`);
});

test("moi goi that su vao bundle (sourcemap cua vite build) co ten trong NOTICE", () => {
  const bundled = bundledPackages();
  assert.ok(bundled.length >= 5, `bundle phai chua nhieu goi, doc duoc: ${bundled.join(",")}`);
  for (const p of bundled) assert.ok(listedNames.has(p), `NOTICE thieu goi npm nam trong bundle: ${p}`);
});

test("NOTICE khop tep du lieu tho (chua quen chay lai gen-notice)", () => {
  assert.deepEqual([...npmListed].sort(), Object.keys(raw).sort());
});

test("tep du lieu tho khong con muc cua chinh goi goc (UNLICENSED gay hieu nham)", () => {
  assert.ok(!Object.keys(raw).some((k) => k.startsWith("recorder-live-translate")));
  assert.ok(!Object.values(raw).some((v) => v.licenses === "UNLICENSED"));
});

test("van ban giay phep cua @tauri-apps/api nam trong NOTICE", () => {
  assert.match(notice, /@tauri-apps\/api@\d[^\n]* \(Apache-2\.0 OR MIT\)\n\nMIT License/);
});
