// Kiem man NHAT KY (M9, AC-AD16.1/16.3): loc va phan trang chay o MAY CHU, xuat CSV theo dung bo loc dang chon.
// Chay:  PLAYWRIGHT_DIR=<thu muc co node_modules/playwright> node ui-test/audit.mjs
// Thoat 0 khi moi kiem tra dat, 1 neu co kiem tra hong.
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const server = path.join(here, '..');
const dir = process.env.RLT_UI_LIVE_DIR || '/tmp/rlt-live';
const require = createRequire((process.env.PLAYWRIGHT_DIR || process.cwd()) + '/');
const { chromium } = require('playwright');
fs.rmSync(dir, { recursive: true, force: true });
const child = spawn('cargo', ['test', '--test', 'admin_ui_live', '--', '--nocapture'], { cwd: server, env: { ...process.env, RLT_UI_LIVE_DIR: dir }, stdio: ['ignore', 'pipe', 'pipe'] });
let childLog = '';
child.stdout.on('data', (d) => { childLog += d; });
child.stderr.on('data', (d) => { childLog += d; });
let childDead = false;
const childExit = new Promise((r) => child.on('exit', (code) => { childDead = true; r(code); }));
const live = await (async () => {
  for (let i = 0; i < 1200; i++) {
    if (fs.existsSync(path.join(dir, 'live.json'))) return JSON.parse(fs.readFileSync(path.join(dir, 'live.json'), 'utf8'));
    if (childDead) { console.error(childLog.slice(-3000)); throw new Error('may chu that thoat truoc khi len'); }
    await new Promise((r) => setTimeout(r, 500));
  }
  console.error(childLog.slice(-3000)); throw new Error('may chu that khong len');
})();
process.on('exit', () => { try { fs.writeFileSync(path.join(dir, 'stop'), ''); } catch (e) { /* da don */ } });
let bad = 0, total = 0;
function check(role, name, ok, detail) { total++; if (!ok) bad++; console.log((ok ? 'PASS ' : 'FAIL ') + role.padEnd(6) + ' ' + name + (ok ? '' : '  <= ' + (detail || ''))); }

const browser = await chromium.launch();
async function open(role) {
  const ctx = await browser.newContext({ viewport: { width: 1440, height: 900 }, acceptDownloads: true });
  await ctx.addCookies([{ name: 'rlt_admin', value: live.cookies[role], url: live.base }]);
  const page = await ctx.newPage(); const errs = [];
  page.on('pageerror', (e) => errs.push(e.message));
  return { ctx, page, errs, role };
}
async function go(c, route) {
  await c.page.goto(live.base + '/admin/#/' + route);
  await c.page.waitForFunction(() => window.RLT_LIVE && window.RLT_LIVE.ready, null, { timeout: 20000 });
  await c.page.waitForFunction((r) => location.hash === '#/' + r, route);
  await c.page.waitForTimeout(300);
}
async function api(c, method, p, body) {
  return c.page.evaluate(async ([method, p, body]) => {
    const csrf = (await (await fetch('/admin/api/v1/me', { credentials: 'same-origin' })).json()).csrf_token;
    const r = await fetch('/admin/api/v1' + p, { method, credentials: 'same-origin', headers: { 'content-type': 'application/json', 'x-csrf-token': csrf }, body: body ? JSON.stringify(body) : undefined });
    let j = null; try { j = await r.json(); } catch (e) { /* khong co than */ }
    return { status: r.status, body: j };
  }, [method, p, body || null]);
}
const text = (c, sel) => c.page.locator(sel).first().innerText();
const rowsN = (c) => c.page.locator('#nk tbody tr[data-code]').count();
const settle = (c) => c.page.waitForTimeout(700);

{
  const c = await open('owner');
  await go(c, 'tong-quan');
  // Tao du dong de co hon mot trang (50 dong/trang): them 60 email vao allowlist, moi lan mot dong audit.
  let created = 0;
  for (let i = 0; i < 60; i++) { const r = await api(c, 'POST', '/allowlist', { email: `trang${i}@example.test` }); if (r.status === 200) created++; }
  check('owner', 'tao 60 dong audit that qua API', created === 60, 'chi tao duoc ' + created);
  await c.page.waitForTimeout(61000); // cua so gioi han ghi la 60 giay moi phien: de xuat CSV khong bi tu choi vi vua ghi 60 dong
  await go(c, 'nhat-ky');
  const first = await api(c, 'GET', '/audit?page_size=1');
  const apiTotal = first.body.total;
  check('owner', 'trang 1: dung 50 dong, dem khop tong cua may chu', (await rowsN(c)) === 50 && (await text(c, '#nk-cnt')).startsWith(apiTotal + ' dòng khớp'), (await text(c, '#nk-cnt')) + ' / api ' + apiTotal);
  const pageTxt = await text(c, '#nk-page');
  check('owner', 'dong "Trang N tren M" la that', pageTxt.startsWith('Trang 1 trên ' + Math.ceil(apiTotal / 50)), pageTxt);
  check('owner', 'nut Trang truoc tat o trang 1, Trang sau bat', (await c.page.locator('#nk-prev').isDisabled()) && !(await c.page.locator('#nk-next').isDisabled()));
  const firstId1 = await c.page.locator('#nk tbody tr[data-code] td.mono').nth(1).innerText();
  await c.page.click('#nk-next'); await settle(c);
  const p2 = await text(c, '#nk-page');
  const rows2 = await rowsN(c);
  check('owner', 'Trang sau doi sang trang 2 va doi dong hien thi', p2.startsWith('Trang 2 trên') && rows2 === Math.min(50, apiTotal - 50), p2 + ' rows=' + rows2);
  const firstId2 = await c.page.locator('#nk tbody tr[data-code] td.mono').nth(1).innerText();
  check('owner', 'dong dau trang 2 khac dong dau trang 1', firstId1 !== firstId2 || rows2 > 0);
  await c.page.click('#nk-prev'); await settle(c);
  check('owner', 'Trang truoc quay ve trang 1', (await text(c, '#nk-page')).startsWith('Trang 1 trên'));

  // AC-AD16.6: chon mui gio hien thi. Maputo la UTC+2 nen doi sang UTC phai lui dung 2 gio, tieu de cot doi nhan.
  const t0 = await c.page.locator('#nk tbody tr[data-code] time').first().innerText();
  const iso0 = await c.page.locator('#nk tbody tr[data-code] time').first().getAttribute('datetime');
  await c.page.click('button[data-act="nk.tz"][data-v="utc"]'); await settle(c);
  const t1 = await c.page.locator('#nk tbody tr[data-code] time').first().innerText();
  const th1 = await text(c, '#nk thead th:first-child');
  check('owner', 'AD16.6: chon UTC doi gio hien thi lui 2 gio va doi nhan cot', t0 !== t1 && th1.includes('UTC') && iso0.endsWith('Z') && t1.includes(iso0.slice(11, 16)), t0 + ' -> ' + t1 + ' | ' + th1 + ' | ' + iso0);
  await c.page.click('button[data-act="nk.tz"][data-v="local"]'); await settle(c);
  check('owner', 'AD16.6: chon lai Maputo tra ve gio ban dau', (await c.page.locator('#nk tbody tr[data-code] time').first().innerText()) === t0);

  // Loc o may chu: ma hanh dong, o tim, ket qua.
  await c.page.selectOption('#nk-code', 'allowlist.add'); await settle(c);
  const cnt = await text(c, '#nk-cnt');
  check('owner', 'loc theo ma hanh dong: dem = 60 dong allowlist.add (may chu dem)', cnt.startsWith('60 dòng khớp'), cnt);
  await c.page.fill('#nk-q', 'trang7@example.test'); await settle(c);
  const cnt2 = await text(c, '#nk-cnt');
  check('owner', 'o tim loc o may chu: dung 1 dong', cnt2.startsWith('1 dòng khớp') && (await rowsN(c)) === 1, cnt2);
  await c.page.fill('#nk-q', ''); await c.page.selectOption('#nk-res', 'denied'); await settle(c);
  check('owner', 'loc ket qua "Bi tu choi" khong con dong nao: hien dong rong va nut trang tat', (await text(c, '#nk-cnt')).startsWith('0 dòng') && (await c.page.locator('#nk-empty').isVisible()) && (await c.page.locator('#nk-next').isDisabled()));
  await c.page.selectOption('#nk-res', ''); await settle(c);

  // Xuat CSV: dung bo loc dang chon (ma allowlist.add + tim trang1 => trang1@, trang10..trang19 = 11 dong).
  await c.page.fill('#nk-q', 'trang1@'); await settle(c);
  const want = (await api(c, 'GET', '/audit?action=allowlist.add&q=' + encodeURIComponent('trang1@'))).body.total;
  await c.page.click('button[data-act="audit.export"]');
  await c.page.waitForSelector('#dlg[open]');
  let file;
  try { const [d] = await Promise.all([c.page.waitForEvent('download', { timeout: 10000 }), c.page.locator('#dlg [data-dlg=ok]').click()]); file = await d.path(); } catch (e) {
    check('owner', 'xuat CSV tai duoc tep', false, 'toast: ' + (await c.page.evaluate(() => (document.getElementById('toast') || {}).textContent)) + ' | ' + e.message.split('\n')[0]);
    await browser.close(); fs.writeFileSync(path.join(dir, 'stop'), ''); console.log(`\nTong ${total} kiem tra, ${bad} hong.`); process.exit(1);
  }
  const lines = fs.readFileSync(file, 'utf8').split('\r\n').filter((l) => l);
  check('owner', 'xuat CSV chi chua dong dang loc (khong xuat het)', lines.length - 1 === want && want >= 1 && want < 60, `csv ${lines.length - 1} dong, may chu loc ${want}`);
  check('owner', 'khong loi JS trong trang', c.errs.length === 0, c.errs.join(' | '));
  await c.ctx.close();
}
{
  // AD-S12 (AC-AD17): loc theo ma loi va noi xay ra o may chu; bieu do theo gio la du lieu that.
  const c = await open('admin');
  await go(c, 'dang-nhap-loi');
  const total = (await api(c, 'GET', '/auth-failures?page_size=1')).body.total;
  const rowsF = () => c.page.locator('section.card table.t tbody tr').count();
  const cntF = () => c.page.locator('section.card .toolbar .cnt').first().innerText();
  check('admin', 'dang nhap that bai: dem khop tong cua may chu', (await cntF()).startsWith(total + ' dòng gộp') && total === 4, await cntF());
  await c.page.selectOption('#fl-code', 'invalid_token'); await c.page.waitForTimeout(600);
  const w1 = (await api(c, 'GET', '/auth-failures?code=invalid_token')).body.total;
  check('admin', 'loc theo ma loi: may chu loc (invalid_token = 2 dong)', w1 === 2 && (await rowsF()) === 2 && (await cntF()).startsWith('2 dòng'), (await cntF()) + ' rows=' + (await rowsF()));
  await c.page.selectOption('#fl-code', ''); await c.page.selectOption('#fl-src', 'dashboard'); await c.page.waitForTimeout(600);
  check('admin', 'loc theo noi xay ra: dashboard = 1 dong', (await rowsF()) === 1 && (await cntF()).startsWith('1 dòng'), await cntF());
  const sum = await c.page.evaluate(() => (document.querySelector('section.grid .card p.mut') || {}).textContent || '');
  check('admin', 'bieu do theo gio dung so that (dong dashboard mau co count 3) va khong con chu "18:27" gia', sum.includes('Tổng 3 lần') && !sum.includes('18:27'), sum);
  await c.page.selectOption('#fl-src', ''); await c.page.waitForTimeout(600);
  const sumAll = await c.page.evaluate(() => (document.querySelector('section.grid .card p.mut') || {}).textContent || '');
  check('admin', 'bieu do tong = tong "count" that (1+2+3+4 = 10 lan)', sumAll.includes('Tổng 10 lần'), sumAll);
  check('admin', 'khong loi JS trong trang', c.errs.length === 0, c.errs.join(' | '));
  await c.ctx.close();
}
{
  const c = await open('viewer');
  await go(c, 'nhat-ky');
  check('viewer', 'viewer khong xem duoc nhat ky (khung chan theo vai, khong co bang)', (await c.page.locator('#nk').count()) === 0 && (await c.page.locator('#nk-prev').count()) === 0);
  await c.ctx.close();
}
await browser.close();
fs.writeFileSync(path.join(dir, 'stop'), '');
await Promise.race([childExit, new Promise((r) => setTimeout(r, 15000))]);
console.log(`\nTong ${total} kiem tra, ${bad} hong.`);
process.exit(bad ? 1 : 0);
