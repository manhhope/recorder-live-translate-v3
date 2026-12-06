// Lap danh sach goi npm THAT SU nam trong ban phat hanh giao dien, roi ghi third-party/license-checker-npm-production.json
// (cung hinh dang voi dau ra cua license-checker, de scripts/gen-notice.mjs doc).
//
// Vi sao khong dung `license-checker --production`: no chi doc `dependencies`, nen bo sot goi nam o
// `devDependencies` nhung duoc Vite gop vao bundle (vd @tauri-apps/api) - review truoc-ban-1 muc do 1.
// Cach lam: 1) `vite build --sourcemap` ra thu muc tam, doc cac `node_modules/<goi>` trong sourcemap = goi that su vao bundle;
//           2) them cac goi nguon `import` tu src/ (phong khi tree-shaking bo bot);
//           3) lay bao dong theo `dependencies` (bo qua devDependencies/optional) cua cac goi do, de NOTICE la tap cha an toan.
// Chay: node scripts/npm-notice-data.mjs   roi   node scripts/gen-notice.mjs
import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const OWN_NPM = /^recorder-live-translate/;

/** Ten goi tu mot specifier (`@tauri-apps/api/core` -> `@tauri-apps/api`); null neu la duong dan tuong doi / node: / noi bo. */
export function pkgOf(spec) {
  if (/^(\.|\/|node:|\$|#)/.test(spec)) return null;
  const p = spec.split("/");
  return spec.startsWith("@") ? p.slice(0, 2).join("/") : p[0];
}

/** Moi goi ben ngoai ma tep nguon trong src/ `import` (bo tep test: chi chay bang node, khong vao bundle). */
export function importedPackages(dir = join(root, "src")) {
  const found = new Set();
  const walk = (d) => {
    for (const e of readdirSync(d, { withFileTypes: true })) {
      const f = join(d, e.name);
      if (e.isDirectory()) walk(f);
      else if (/\.(ts|svelte|js|mjs)$/.test(e.name) && !/\.test\.(ts|js|mjs)$/.test(e.name)) {
        const src = readFileSync(f, "utf8");
        for (const m of src.matchAll(/(?:^|[\s;}])(?:import|export)\s[^"';]*?from\s*["']([^"']+)["']|(?:^|[\s;}])import\s*["']([^"']+)["']|\bimport\(\s*["']([^"']+)["']\s*\)/gm)) {
          const p = pkgOf(m[1] ?? m[2] ?? m[3]);
          if (p) found.add(p);
        }
      }
    }
  };
  walk(dir);
  return [...found].sort();
}

/** Goi nam trong sourcemap cua ban build that. */
export function bundledPackages() {
  const out = mkdtempSync(join(tmpdir(), "rlt-bundle-"));
  try {
    execFileSync(process.execPath, [join(root, "node_modules/vite/bin/vite.js"), "build", "--sourcemap", "--outDir", out, "--emptyOutDir"], { cwd: root, stdio: "pipe" });
    const set = new Set();
    const walk = (d) => {
      for (const e of readdirSync(d, { withFileTypes: true })) {
        const f = join(d, e.name);
        if (e.isDirectory()) walk(f);
        else if (e.name.endsWith(".map")) {
          for (const s of JSON.parse(readFileSync(f, "utf8")).sources ?? []) {
            const i = s.lastIndexOf("node_modules/");
            if (i < 0) continue;
            const r = s.slice(i + "node_modules/".length).split("/");
            set.add(r[0].startsWith("@") ? `${r[0]}/${r[1]}` : r[0]);
          }
        }
      }
    };
    walk(out);
    return [...set].sort();
  } finally {
    rmSync(out, { recursive: true, force: true });
  }
}

/** Tim thu muc cua goi `name` nhu Node: tu thu muc cha di len. */
function locate(name, fromDir) {
  for (let d = fromDir; ; d = dirname(d)) {
    const c = join(d, "node_modules", name);
    if (existsSync(join(c, "package.json"))) return c;
    if (d === root || d === dirname(d)) return null;
  }
}

/** Dua moi dang dia chi kho ve https:// de dong NOTICE doc duoc (shorthand, git://, git@, git+ssh). */
function normRepo(r) {
  let u = r.replace(/^git\+/, "").replace(/\.git(#.*)?$/, "$1");
  if (/^[\w.-]+\/[\w.-]+$/.test(u)) return `https://github.com/${u}`;
  u = u.replace(/^git@([^:]+):/, "https://$1/").replace(/^(git|ssh):\/\//, "https://").replace(/^https:\/\/git@/, "https://");
  return u;
}

function describe(dir) {
  const pj = JSON.parse(readFileSync(join(dir, "package.json"), "utf8"));
  // Tep giay phep van ban: LICENSE(.md|.txt) truoc, roi LICENSE-MIT (goi "A OR B" thi lay nhanh MIT), khong lay LICENSE.spdx.
  const files = readdirSync(dir).filter((f) => /^(licen[cs]e|copying)/i.test(f) && !/\.spdx$/i.test(f));
  const lic = files.find((f) => /^licen[cs]e(\.(md|txt))?$/i.test(f)) ?? files.find((f) => /mit/i.test(f)) ?? files[0];
  const lf = pj.license && typeof pj.license === "object" ? pj.license.type : null;
  const rel = "./" + dir.slice(root.length + 1).split("\\").join("/");
  const repo = typeof pj.repository === "string" ? pj.repository : pj.repository?.url;
  return {
    pj,
    entry: {
      licenses: String(pj.license ?? lf ?? (Array.isArray(pj.licenses) ? pj.licenses.map((l) => l.type).join(" OR ") : "UNKNOWN")),
      ...(repo ? { repository: normRepo(repo) } : {}),
      ...(pj.author?.name || typeof pj.author === "string" ? { publisher: pj.author.name ?? String(pj.author).replace(/\s*[<(].*$/, "") } : {}),
      path: rel,
      ...(lic ? { licenseFile: `${rel}/${lic}` } : {}),
    },
  };
}

export function collect(seeds) {
  const result = {};
  const queue = seeds.map((n) => [n, root]);
  const seen = new Set();
  while (queue.length) {
    const [name, from] = queue.shift();
    const dir = locate(name, from);
    if (!dir) throw new Error(`Khong tim thay goi ${name} trong node_modules (chay npm ci truoc)`);
    if (seen.has(dir)) continue;
    seen.add(dir);
    const { pj, entry } = describe(dir);
    if (OWN_NPM.test(pj.name)) continue;
    result[`${pj.name}@${pj.version}`] = entry;
    for (const dep of Object.keys(pj.dependencies ?? {})) queue.push([dep, dir]);
  }
  return Object.fromEntries(Object.entries(result).sort(([a], [b]) => a.localeCompare(b, "en")));
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const bundled = bundledPackages();
  const imported = importedPackages();
  const seeds = [...new Set([...bundled, ...imported])];
  const data = collect(seeds);
  writeFileSync(join(root, "third-party", "license-checker-npm-production.json"), JSON.stringify(data, null, 2) + "\n");
  console.log(`bundle (sourcemap): ${bundled.join(", ")}`);
  console.log(`import tu src/:     ${imported.join(", ")}`);
  console.log(`third-party/license-checker-npm-production.json: ${Object.keys(data).length} goi`);
}
