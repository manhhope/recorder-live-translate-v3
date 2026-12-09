// Kiem giao dien M2 bang Playwright. Dung phan hoi API THAT (xuat tu cac handler Rust bang test
// `xuat_du_lieu_that_cho_kiem_giao_dien`) va phuc vu thu muc admin-ui nhu may chu 8788.
// Chay: RLT_UI_FIXTURE_DIR=/tmp/rlt-ui cargo test --test admin_read xuat_du_lieu
//       PLAYWRIGHT_DIR=<thu muc co node_modules/playwright> node ui-test/smoke.mjs /tmp/rlt-ui
import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const ui = path.join(here, '..', 'admin-ui');
const out = process.argv[2] || '/tmp/rlt-ui';
const require = createRequire((process.env.PLAYWRIGHT_DIR || process.cwd()) + '/');
const { chromium } = require('playwright');
const fx = JSON.parse(fs.readFileSync(path.join(out, 'fixtures.json'), 'utf8'));
const MIME = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.css': 'text/css; charset=utf-8', '.woff2': 'font/woff2' };

const srv = http.createServer((req, res) => {
  const u = new URL(req.url, 'http://x');
  const role = /rlt_admin=(\w+)/.exec(req.headers.cookie || '')?.[1];
  if (u.pathname.startsWith('/admin/api/v1/')) {
    const key = u.pathname.slice('/admin/api/v1'.length) + u.search;
    if (!role || !fx[role]) { res.writeHead(401, { 'content-type': 'application/json' }); return res.end('{"error":"unauthenticated"}'); }
    const hit = fx[role][key];
    if (!hit) { res.writeHead(404, { 'content-type': 'application/json' }); return res.end(JSON.stringify({ error: 'not_found', key })); }
    res.writeHead(hit.status, { 'content-type': 'application/json' });
    return res.end(JSON.stringify(hit.body));
  }
  let p = u.pathname === '/admin/' ? '/index.html' : u.pathname.replace(/^\/admin/, '');
  const f = path.join(ui, path.normalize(p));
  if (!f.startsWith(ui) || !fs.existsSync(f) || fs.statSync(f).isDirectory()) { res.writeHead(404); return res.end('404'); }
  res.writeHead(200, { 'content-type': MIME[path.extname(f)] || 'application/octet-stream' });
  res.end(fs.readFileSync(f));
});
await new Promise((r) => srv.listen(0, '127.0.0.1', r));
const base = 'http://127.0.0.1:' + srv.address().port;

const SCREENS = ['tong-quan', 'xu-huong', 'doanh-thu', 'gia-kich-ban', 'tai-khoan', 'tai-khoan/ref_a1', 'tai-khoan/ref_gone', 'allowlist', 'phut-dung', 'han-muc', 'lease', 'tran-chi', 'canh-bao', 'nhat-ky', 'dang-nhap-loi', 'phien-ban', 'tinh-nang'];
// Chi tim SO doanh thu, khong tim nhan menu ("Doanh thu va bien loi nhuan" la ten man hinh, khong phai du lieu).
const REVENUE = /(doanh thu|est_revenue|price_usd_per_month|biên lợi nhuận)[^\n]{0,30}\d+[.,]?\d*\s*(USD|\$|%)|\$\s*\d+[.,]\d{2}[^\n]{0,20}(doanh thu|thu về)/i;
const browser = await chromium.launch();
const results = [];
let bad = 0;
fs.mkdirSync(path.join(out, 'shots'), { recursive: true });

for (const role of ['owner', 'admin', 'viewer']) {
  const ctx = await browser.newContext({ viewport: { width: 1440, height: 900 } });
  // Dong bang dong ho trinh duyet o ngay cua du lieu xuat (fx.now_utc): khoa /usage?from&to phu thuoc ngay hom nay.
  await ctx.clock.setFixedTime(new Date(fx.now_utc * 1000));
  await ctx.addCookies([{ name: 'rlt_admin', value: role, url: base }]);
  const page = await ctx.newPage();
  const errs = [];
  page.on('pageerror', (e) => errs.push('pageerror: ' + e.message));
  page.on('console', (m) => { if (m.type() === 'error') errs.push('console: ' + m.text()); });
  page.on('requestfailed', (r) => { if (!/ERR_ABORTED/.test(r.failure()?.errorText || '')) errs.push('requestfailed: ' + r.url()); });
  const sink = [];
  page.on('response', (r) => { if (r.status() >= 400 && r.url().includes('/admin/api/')) sink.push(r.status() + ' ' + r.url().replace(base, '')); });
  for (const s of SCREENS) {
    errs.length = 0; sink.length = 0;
    await page.goto(base + '/admin/#/' + s);
    await page.waitForSelector('#main h1', { timeout: 8000 }).catch(() => {});
    await page.waitForTimeout(500);
    const text = await page.evaluate(() => document.body.innerText);
    const h1 = await page.evaluate(() => (document.querySelector('#main h1') || {}).textContent || '');
    const problems = [];
    if (!h1) problems.push('khong co h1');
    if (/\bNaN\b|\bundefined\b|\[object Object\]|\bnull\b/.test(text)) problems.push('co chu NaN/undefined/null: ' + (text.match(/.{20}(NaN|undefined|\[object Object\]|\bnull\b).{20}/) || [''])[0].replace(/\n/g, ' '));
    if (role === 'viewer' && REVENUE.test(text) && !/Chưa có ở mốc này/.test(text) && !/không có quyền|chưa có quyền|Chỉ owner/i.test(text)) problems.push('viewer thay chu doanh thu: ' + (text.match(/.{0,50}(doanh thu|est_revenue|price_usd_per_month|biên lợi nhuận).{0,50}/i) || [''])[0].replace(/\n/g, ' '));
    if (errs.length) problems.push(...errs);
    if (sink.length) problems.push('API loi: ' + sink.join(', '));
    if (problems.length) bad++;
    results.push({ role, screen: s, h1: h1.slice(0, 60), problems });
    if (role === 'owner' || s === 'tong-quan') await page.screenshot({ path: path.join(out, 'shots', role + '-' + s.replace('/', '_') + '.png'), fullPage: false });
  }
  await ctx.close();
}
// Chua dang nhap: phai ve man dang nhap.
{
  const ctx = await browser.newContext(); const page = await ctx.newPage();
  await page.goto(base + '/admin/#/tong-quan'); await page.waitForTimeout(800);
  const hash = await page.evaluate(() => location.hash);
  const ok = hash === '#/dang-nhap';
  results.push({ role: 'none', screen: 'tong-quan', h1: hash, problems: ok ? [] : ['khong chuyen ve dang-nhap: ' + hash] });
  if (!ok) bad++;
  await page.screenshot({ path: path.join(out, 'shots', 'chua-dang-nhap.png') });
  await ctx.close();
}
await browser.close(); srv.close();
for (const r of results) console.log((r.problems.length ? 'LOI ' : 'OK  ') + r.role.padEnd(7) + r.screen.padEnd(20) + r.h1 + (r.problems.length ? '\n      - ' + r.problems.join('\n      - ') : ''));
console.log(`\nTong: ${results.length} lan mo, ${bad} lan co van de`);
process.exit(bad ? 1 : 0);
