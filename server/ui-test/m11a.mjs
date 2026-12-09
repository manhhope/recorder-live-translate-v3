// Kiem giao dien M11a bang Playwright, 3 vai (owner, admin, viewer), tren MAY CHU THAT (cargo test --test admin_ui_live).
// Phu AD09.2 (chu va bieu tuong khi X>=8), AD11.6 (nhap so du Soniox), AD13.2 (tu lam moi suc khoe 15 giay), AD14.7 (loc >=80% o may chu),
// AD20.5 ("khong co nguon"), AD21.3 (nhan nguon tron), AD23.7 ("du lieu cu" sau 120 giay).
// Chay: PLAYWRIGHT_DIR=<thu muc co node_modules/playwright> node ui-test/m11a.mjs [thu-muc-anh]
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const server = path.join(here, '..');
const shots = process.argv[2] || '/tmp/rlt-m11a-shots';
const dir = process.env.RLT_UI_LIVE_DIR || '/tmp/rlt-live-m11a';
const require = createRequire((process.env.PLAYWRIGHT_DIR || process.cwd()) + '/');
const { chromium } = require('playwright');
fs.mkdirSync(shots, { recursive: true });
fs.rmSync(dir, { recursive: true, force: true });

const child = spawn('cargo', ['test', '--test', 'admin_ui_live', '--', '--nocapture'], { cwd: server, env: { ...process.env, RLT_UI_LIVE_DIR: dir }, stdio: ['ignore', 'pipe', 'pipe'] });
let childLog = '';
child.stdout.on('data', (d) => { childLog += d; });
child.stderr.on('data', (d) => { childLog += d; });
let childDead = false;
child.on('exit', () => { childDead = true; });
const live = await (async () => {
  for (let i = 0; i < 600; i++) {
    if (fs.existsSync(path.join(dir, 'live.json'))) return JSON.parse(fs.readFileSync(path.join(dir, 'live.json'), 'utf8'));
    if (childDead) { console.error(childLog.slice(-3000)); throw new Error('may chu that thoat truoc khi len'); }
    await new Promise((r) => setTimeout(r, 500));
  }
  throw new Error('may chu that khong len');
})();
console.log('May chu that:', live.base);
process.on('exit', () => { try { fs.writeFileSync(path.join(dir, 'stop'), ''); } catch (e) { /* da don */ } });

let bad = 0;
function check(role, name, ok, detail) {
  if (!ok) bad++;
  console.log((ok ? 'PASS ' : 'FAIL ') + role.padEnd(6) + ' ' + name + (ok ? '' : '  <= ' + (detail || '')));
}
const browser = await chromium.launch();
async function open(role) {
  const ctx = await browser.newContext({ viewport: { width: 1440, height: 900 } });
  await ctx.addCookies([{ name: 'rlt_admin', value: live.cookies[role], url: live.base }]);
  const page = await ctx.newPage();
  const errs = [];
  page.on('pageerror', (e) => errs.push(e.message));
  page.on('dialog', (d) => d.dismiss());
  const reqs = [];
  page.on('request', (r) => { if (r.url().includes('/admin/api/')) reqs.push(r.url().replace(live.base, '')); });
  return { ctx, page, errs, reqs, role };
}
async function go(c, route) {
  await c.page.goto(live.base + '/admin/#/' + route);
  await c.page.waitForFunction(() => window.RLT_LIVE && window.RLT_LIVE.ready, null, { timeout: 20000 });
  await c.page.waitForFunction((r) => location.hash === '#/' + r, route);
  await c.page.waitForTimeout(300);
}
const text = (c, sel) => c.page.evaluate((s) => (document.querySelector(s) || {}).textContent || '', sel);
async function dialog(c, fill) {
  await c.page.waitForSelector('#dlg[open]', { timeout: 5000 });
  for (const [id, v] of Object.entries(fill)) await c.page.locator('#dlg #' + id).fill(v);
}
async function toastHas(c, t) {
  try { await c.page.waitForFunction((x) => { const e = document.getElementById('toast'); return e && e.classList.contains('on') && e.textContent.includes(x); }, t, { timeout: 8000 }); return true; } catch (e) { return false; }
}
async function api(c, method, p, body) {
  return c.page.evaluate(async ([method, p, body]) => {
    const csrf = (await (await fetch('/admin/api/v1/me', { credentials: 'same-origin' })).json()).csrf_token;
    const r = await fetch('/admin/api/v1' + p, { method, credentials: 'same-origin', headers: { 'content-type': 'application/json', 'x-csrf-token': csrf }, body: body ? JSON.stringify(body) : undefined });
    let j = null; try { j = await r.json(); } catch (e) { /* khong co than */ }
    return { status: r.status, body: j };
  }, [method, p, body || null]);
}

for (const role of ['owner', 'admin', 'viewer']) {
  const c = await open(role);
  await go(c, 'tong-quan');
  // AD09.2: X >= 8 thi co chu va bieu tuong canh bao.
  const main = await text(c, '#main');
  check(role, 'AD09.2 tong quan hien 9 lan bi tu choi vi day kem chu canh bao', /Bị từ chối vì đầy luồng/.test(main) && /9 lần trong 24 giờ: nhiều/.test(main) && /nâng trần luồng/.test(main), main.slice(0, 200));
  await go(c, 'lease');
  check(role, 'AD09.2 man lease co the canh bao (bieu tuong) khi X>=8', (await c.page.locator('#capfull.chip.warn svg').count()) === 1 && /9/.test(await text(c, '#capfull')));
  await go(c, 'tong-quan');
  // AD21.3: nhan nguon tron co ty le
  const src = await text(c, '#an-src');
  check(role, 'AD21.3 nhan "gom nhieu nguon: x% reconciled, y% reported, z% observed"', /gồm nhiều nguồn: \d+% reconciled, \d+% reported, \d+% observed/.test(src), src);
  // AD23.7: co computed_at, chua cu
  check(role, 'AD23.7 co gio tinh va chua bao du lieu cu', /Tính lúc \d\d:\d\d:\d\d UTC/.test(await text(c, '#an-age')) && (await c.page.locator('#an-stale').count()) === 0, await text(c, '#an-age'));
  await c.page.evaluate(() => { window.RLT_LIVE.anAt = Date.now() - 121000; window.RLT.rerender(); });
  await c.page.waitForTimeout(300);
  check(role, 'AD23.7 cu hon 120 giay hien "du lieu cu"', (await c.page.locator('#an-stale').count()) === 1 && /dữ liệu cũ/.test(await text(c, '#an-age')), await text(c, '#an-age'));
  await c.page.evaluate(() => { window.RLT_LIVE.anAt = Date.now() - 119000; window.RLT.rerender(); });
  await c.page.waitForTimeout(300);
  check(role, 'AD23.7 119 giay thi chua bao cu', (await c.page.locator('#an-stale').count()) === 0);
  // AD20.5 + AD13.2: chan phan hoi analytics gia null, doi 16 giay de bo dem 15 giay chay
  await c.page.route('**/admin/api/v1/analytics/summary*', async (route) => {
    const r = await route.fetch(); const j = await r.json();
    j.metrics.forEach((m) => { if (m.key === 'accounts_deleted') m.value = null; });
    await route.fulfill({ response: r, json: j });
  });
  const h0 = await c.page.evaluate(() => window.RLT_LIVE.healthAt);
  const n0 = c.reqs.filter((u) => u.startsWith('/admin/api/v1/health')).length + c.reqs.filter((u) => u.startsWith('/health')).length;
  await c.page.waitForFunction((t) => window.RLT_LIVE.healthAt > t, h0, { timeout: 20000 });
  const h1 = await c.page.evaluate(() => window.RLT_LIVE.healthAt);
  check(role, 'AD13.2 suc khoe tu lam moi (healthAt tang, khong bam gi)', h1 > h0 && h1 - h0 <= 20000, h1 - h0);
  check(role, 'AD13.2 chu ky khai bao 15 giay', (await c.page.evaluate(() => window.RLT_LIVE.healthMs)) === 15000);
  await c.page.waitForTimeout(400);
  const del = await text(c, '#an-del');
  check(role, 'AD20.5 M-08b khong co nguon thi hien "khong co nguon", khong hien 0', del.trim() === 'không có nguồn', del);
  check(role, 'khong co loi JS (tong quan)', c.errs.length === 0, c.errs.join(' | '));
  await c.page.screenshot({ path: path.join(shots, role + '-tong-quan.png') });

  // AD14.7: loc >= 80% o may chu
  await c.page.unroute('**/admin/api/v1/analytics/summary*');
  await go(c, 'tai-khoan');
  const total0 = await c.page.locator('#acct tbody tr:not([hidden])').count();
  c.reqs.length = 0;
  await c.page.check('#f80');
  await c.page.waitForFunction(() => window.RLT_LIVE.f80 === true && document.querySelector('#f80') && document.querySelector('#f80').checked, null, { timeout: 8000 });
  await c.page.waitForTimeout(400);
  const asked = c.reqs.some((u) => u.includes('used_ge_pct=80'));
  const rows = await c.page.locator('#acct tbody tr:not([hidden])').count();
  check(role, 'AD14.7 bam loc goi may chu voi used_ge_pct=80', asked, c.reqs.join(','));
  check(role, 'AD14.7 chi con tai khoan dung >=80% han muc (1 dong, truoc loc ' + total0 + ')', rows === 1 && total0 > 1, rows);
  const pc = await c.page.evaluate(() => { const tr = document.querySelector('#acct tbody tr:not([hidden])'); return tr ? +tr.dataset.p : -1; });
  check(role, 'AD14.7 dong con lai co ty le >= 80%', pc >= 80, pc);
  await c.page.uncheck('#f80');
  await c.page.waitForFunction(() => window.RLT_LIVE.f80 === false, null, { timeout: 8000 });
  await c.page.waitForTimeout(400);
  check(role, 'AD14.7 bo loc tra lai danh sach day du', (await c.page.locator('#acct tbody tr:not([hidden])').count()) === total0);
  check(role, 'khong co loi JS (tai khoan)', c.errs.length === 0, c.errs.join(' | '));

  // AD11.6: so du Soniox
  await go(c, 'tran-chi');
  const btn = c.page.locator('button[data-act="balance.edit"]');
  if (role === 'owner') {
    check(role, 'AD11.6 chua nhap thi hien "chua nhap"', /chưa nhập/.test(await text(c, '#main')));
    await btn.click();
    await dialog(c, { 'f-b': '12,50', 'f-n': 'doc o trang Soniox' });
    await c.page.click('#dlg [data-dlg=ok]');
    check(role, 'AD11.6 luu so du bao thanh cong', await toastHas(c, 'Đã lưu số dư Soniox'));
    await c.page.waitForTimeout(500);
    const t = await text(c, '#main');
    check(role, 'AD11.6 hien so du nhap tay va con lai uoc tinh co nhan', /12[.,]50/.test(t) && /Còn lại ước tính/.test(t) && /không phải số dư thật/.test(t), t.slice(0, 300));
    const au = await api(c, 'GET', '/audit?action=balance.note&page_size=5');
    check(role, 'AD11.6 co dong nhat ky balance.note', au.status === 200 && JSON.stringify(au.body).includes('balance.note'), JSON.stringify(au.body).slice(0, 160));
    await c.page.screenshot({ path: path.join(shots, 'owner-tran-chi.png') });
  } else {
    check(role, 'AD11.6 vai ' + role + ' khong co nut nhap so du dung duoc', (await btn.count()) === 0 || (await btn.first().evaluate((b) => b.classList.contains('is-locked') || b.disabled)), '');
    const r = await api(c, 'PUT', '/balance-note', { balance_usd: '5', as_of: new Date(Date.now() - 5000).toISOString().replace(/\.\d+Z$/, 'Z') });
    check(role, 'AD11.6 vai ' + role + ' bi may chu tu choi (403)', r.status === 403, r.status);
  }
  check(role, 'khong co loi JS (tran chi)', c.errs.length === 0, c.errs.join(' | '));
  await c.ctx.close();
}
await browser.close();
console.log(bad ? `\n${bad} KIEM TRA HONG` : '\nTAT CA DAT');
process.exit(bad ? 1 : 0);
