// Kiem giao dien M11c bang Playwright, 3 vai (owner, admin, viewer), tren MAY CHU THAT (cargo test --test admin_ui_live).
// Phu R3-01/AD06.4 (blocked_v1 TAT + backend that => banner Khan o moi man hinh, ben vung), R3-08 (banner tu lam moi 15 giay), R3-07 (khong chuoi gio cung), R3-03 (quy tac 5%), R3-04 (khoang delta chi phi), R3-09/AD10.5 (100%, vuot tran, chua co han muc).
// Cac cho NOI RO la "gia lap phan hoi API" (page.route) chi do phan HIEN THI cua giao dien; so lieu phia may chu da co test Rust rieng (tests/admin_m11b.rs).
// Chay: PLAYWRIGHT_DIR=<thu muc co node_modules/playwright> node ui-test/m11c.mjs [thu-muc-anh]
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const server = path.join(here, '..');
const shots = process.argv[2] || '/tmp/rlt-m11c-shots';
const dir = process.env.RLT_UI_LIVE_DIR || '/tmp/rlt-live-m11c';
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



async function reload(c, route) {
  await c.page.goto(live.base + '/admin/?r=' + Date.now() + '#/' + route);
  await c.page.waitForFunction(() => window.RLT_LIVE && window.RLT_LIVE.ready, null, { timeout: 20000 });
  await c.page.waitForFunction((r) => location.hash === '#/' + r, route);
  await c.page.waitForTimeout(300);
}
// Gia lap /overview: backend ('real'|'simulated') va co blocked_v1 (effective). Chi doi phan HIEN THI; may chu that da co test Rust (tests/admin_m11c.rs).
async function fakeOverview(c, backend, blockedOn) {
  await c.page.unroute('**/admin/api/v1/overview').catch(() => {});
  await c.page.route('**/admin/api/v1/overview', async (route) => {
    const r = await route.fetch(); const j = await r.json();
    j.backend = backend; j.blocked_v1 = { ...(j.blocked_v1 || {}), effective: blockedOn };
    await route.fulfill({ response: r, json: j });
  });
}
const gb = (c) => text(c, '#gbanner');

for (const role of ['owner', 'admin', 'viewer']) {
  const c = await open(role);

  // ---- R3-01 / AD06.4: backend THAT + co TAT => banner Khan o MOI man hinh
  await fakeOverview(c, 'real', false);
  for (const r of ['tong-quan', 'lease', 'tai-khoan', 'canh-bao']) {
    await reload(c, r);
    const b = c.page.locator('#gbanner #bn-blocked-off');
    check(role, 'R3-01 backend that + blocked_v1 TAT: banner Khan tren man ' + r + ' (chu + bieu tuong, role=alert)', (await b.count()) === 1 && /Khẩn: blocked_v1 đang TẮT/.test(await b.textContent()) && (await b.locator('svg').count()) >= 1 && (await b.getAttribute('role')) === 'alert', await gb(c));
  }
  // Co BAT (an toan) => khong hien gi ve blocked_v1, o moi man hinh.
  await fakeOverview(c, 'real', true);
  for (const r of ['tong-quan', 'lease', 'tai-khoan']) {
    await reload(c, r);
    check(role, 'R3-01 backend that + blocked_v1 BAT: KHONG co banner ve blocked_v1 tren man ' + r, !/blocked_v1/.test(await gb(c)) && (await c.page.locator('#bn-blocked-off').count()) === 0 && (await c.page.locator('.banner.err').count()) === 0, await gb(c));
  }
  // Backend gia lap + co TAT => khong banner (khong ton tien that).
  await fakeOverview(c, 'simulated', false);
  await reload(c, 'tong-quan');
  check(role, 'R3-01 backend gia lap + blocked_v1 TAT: khong banner Khan', (await c.page.locator('#bn-blocked-off').count()) === 0, await gb(c));

  // ---- R3-08: banner tu lam moi, KHONG chuyen trang, KHONG tai lai
  await fakeOverview(c, 'simulated', true);
  await reload(c, 'lease');
  check(role, 'R3-08 luc dau chua co banner Khan', (await c.page.locator('#bn-blocked-off').count()) === 0);
  await fakeOverview(c, 'real', false);
  let appeared = true;
  try { await c.page.waitForSelector('#bn-blocked-off', { timeout: 20000 }); } catch (e) { appeared = false; }
  check(role, 'R3-08 sau toi da ~15 giay, KHONG dieu huong, banner Khan tu hien o man lease', appeared && location_hash(await c.page.evaluate(() => location.hash)) === 'lease', await gb(c));
  await fakeOverview(c, 'real', true);
  let gone = true;
  try { await c.page.waitForSelector('#bn-blocked-off', { state: 'detached', timeout: 20000 }); } catch (e) { gone = false; }
  check(role, 'R3-08 bat lai co: banner tu bien mat, khong can tai lai trang', gone, await gb(c));
  await c.page.unroute('**/admin/api/v1/overview');

  // ---- R3-07: khong con chuoi gio cung o man tong quan
  await reload(c, 'tong-quan');
  const main = await text(c, '#main');
  const now = await c.page.evaluate(() => { const d = new Date(), p = (x) => String(x).padStart(2, '0'); return p(d.getDate()) + '/' + p(d.getMonth() + 1); });
  check(role, 'R3-07 khong con "07/12, den 18:27" cung', !/đến 18:27/.test(main) && !/18:27/.test(main), main.slice(0, 200));
  const strip = await c.page.evaluate(() => { const e = [...document.querySelectorAll('*')].find((x) => x.children.length === 0 && /^Cập nhật$/.test((x.textContent || '').trim())); return e && e.parentElement ? e.parentElement.textContent : ''; });
  check(role, 'R3-07 dai "Cap nhat" dung ngay gio that cua trinh duyet (' + now + ')', strip.includes(now), strip);

  // ---- R3-03: quy tac 5%. Gia lap phan hoi summary (pct + trend theo may chu), chi do HIEN THI
  const fake = (pct, trend, extra) => c.page.route('**/admin/api/v1/analytics/summary*', async (route) => {
    const r = await route.fetch(); const j = await r.json();
    for (const m of j.metrics) {
      if (m.key === 'cost_micro_usd') { m.delta_1d_micro_usd = pct >= 0 ? 500000 : -500000; m.pct_1d = pct; m.trend_1d = trend; m.polarity = 'up_bad'; m.ref_1d = { ...(m.ref_1d || {}), data_status: 'complete' }; Object.assign(m, extra || {}); }
    }
    await route.fulfill({ response: r, json: j });
  });
  const cost = () => c.page.evaluate(() => { const e = document.getElementById('an-d-cost'); return e ? { cls: e.className, txt: e.textContent } : null; });
  for (const [pct, trend, want, label] of [[3.0, 'flat', /không đổi/, '+3% la khong doi'], [-3.0, 'flat', /không đổi/, '-3% la khong doi'], [4.9, 'flat', /không đổi/, '4,9% van la khong doi'], [5.0, 'up', /▲ tăng/, '5,0% la tang'], [-5.0, 'down', /▼ giảm/, '-5,0% la giam']]) {
    await c.page.unroute('**/admin/api/v1/analytics/summary*').catch(() => {});
    await fake(pct, trend);
    await reload(c, 'tong-quan');
    const x = await cost();
    check(role, 'R3-03/AD23.4 ' + label + ' (mui ten theo quy tac 5%)', !!x && want.test(x.txt) && (trend !== 'flat' || (/▬/.test(x.txt) && !/bất lợi|có lợi/.test(x.txt))), JSON.stringify(x));
  }

  // ---- R3-04: khoang delta chi phi tu dau thap den dau cao
  await c.page.unroute('**/admin/api/v1/analytics/summary*').catch(() => {});
  await fake(25.0, 'up', { delta_low_1d_micro_usd: 300000 });
  await reload(c, 'tong-quan');
  const rg = await cost();
  check(role, 'R3-04/AD21.4 delta chi phi la KHOANG "+0,30 ... den +0,50 USD", khong chi dau cao', !!rg && /đến/.test(rg.txt) && /0[.,]30/.test(rg.txt) && /0[.,]50/.test(rg.txt), JSON.stringify(rg));
  await c.page.unroute('**/admin/api/v1/analytics/summary*');

  // ---- R3-09 / AD10.5: ty le da dung o bien 100%, vuot tran, va chua co han muc
  const fakeAccounts = async (cap) => {
    await c.page.unroute('**/admin/api/v1/accounts?*').catch(() => {});
    await c.page.route((u) => /\/admin\/api\/v1\/accounts$/.test(u.pathname), async (route) => {
      const r = await route.fetch(); const j = await r.json();
      if (j.items && j.items.length > 1) { j.items[0].email = 'cap100@example.test'; j.items[0].usage_today_seconds = cap; j.items[1].email = 'cap111@example.test'; j.items[1].usage_today_seconds = Math.round(cap * 1.11); }
      await route.fulfill({ response: r, json: j });
    });
  };
  await c.page.unrouteAll({ behavior: 'ignoreErrors' });
  await fakeAccounts(10800);
  await reload(c, 'tai-khoan');
  const pcOf = async (em) => (await c.page.locator('main table tbody tr', { hasText: em }).first().locator('.pc').allTextContents()).map((s) => s.trim());
  const p100 = await pcOf('cap100@example.test'), p111 = await pcOf('cap111@example.test');
  check(role, 'AD10.5 dung bang tran (10.800/10.800) hien 100%, mau bao dong (bad)', p100.includes('100%') && (await c.page.locator('main table tbody tr', { hasText: 'cap100@example.test' }).first().locator('.pc.bad').count()) === 1, p100.join('|'));
  check(role, 'AD10.5 vuot tran (11.988/10.800) hien 111%, mau bao dong (bad), khong cat o 100%', p111.includes('111%') && (await c.page.locator('main table tbody tr', { hasText: 'cap111@example.test' }).first().locator('.pc.bad').count()) === 1, p111.join('|'));
  await c.page.unrouteAll({ behavior: 'ignoreErrors' });
  await c.page.route((u) => /\/admin\/api\/v1\/config\/quota-defaults$/.test(u.pathname), (route) => route.fulfill({ status: 404, json: { error: { code: 'not_found' } } }));
  await reload(c, 'tai-khoan');
  const rows = await c.page.locator('main table tbody tr .pc').allTextContents();
  check(role, 'AD10.5 chua co han muc mac dinh (F9): hien "chua co han muc", KHONG dien tran gia', rows.length > 0 && rows.every((s) => /chưa có hạn mức/.test(s)) , rows.slice(0, 4).join('|'));
  await c.page.unrouteAll({ behavior: 'ignoreErrors' });

  check(role, 'khong co loi JS (m11c)', c.errs.length === 0, c.errs.join(' | '));
  await c.page.screenshot({ path: path.join(shots, role + '-m11c.png') });
  await c.ctx.close();
}
function location_hash(h) { return h.replace(/^#\//, ''); }
await browser.close();
console.log(bad ? `\n${bad} KIEM TRA HONG` : '\nTAT CA DAT');
process.exit(bad ? 1 : 0);
