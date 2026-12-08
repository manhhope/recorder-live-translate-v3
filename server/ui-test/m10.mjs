// Kiem hai nut C4 cua M10 (dang xuat moi thiet bi; owner thu hoi moi phien quan tri) bang Playwright, 3 vai (owner, admin, viewer), tren MAY CHU THAT.
// May chu la `cargo test --test admin_ui_live` (serve_admin tren cong loopback, Google gia, du lieu mau nho); script tu khoi dong
// no, doi tep live.json, chay kich ban, roi tao tep `stop` de may chu thoat.
// Chay:  PLAYWRIGHT_DIR=<thu muc co node_modules/playwright> node ui-test/write.mjs [thu-muc-anh]
// Thoat 0 khi moi kiem tra dat, 1 neu co kiem tra hong.
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const server = path.join(here, '..');
const shots = process.argv[2] || '/tmp/rlt-live-shots';
const dir = process.env.RLT_UI_LIVE_DIR || '/tmp/rlt-live';
const require = createRequire((process.env.PLAYWRIGHT_DIR || process.cwd()) + '/');
const { chromium } = require('playwright');
fs.mkdirSync(shots, { recursive: true });
fs.rmSync(dir, { recursive: true, force: true });

// ---------- khoi dong may chu that ----------
const child = spawn('cargo', ['test', '--test', 'admin_ui_live', '--', '--nocapture'], { cwd: server, env: { ...process.env, RLT_UI_LIVE_DIR: dir }, stdio: ['ignore', 'pipe', 'pipe'] });
let childLog = '';
child.stdout.on('data', (d) => { childLog += d; });
child.stderr.on('data', (d) => { childLog += d; });
let childDead = false;
const childExit = new Promise((r) => child.on('exit', (code) => { childDead = true; r(code); }));
const live = await (async () => {
  for (let i = 0; i < 600; i++) {
    if (fs.existsSync(path.join(dir, 'live.json'))) return JSON.parse(fs.readFileSync(path.join(dir, 'live.json'), 'utf8'));
    if (childDead) { console.error(childLog.slice(-3000)); throw new Error('may chu that thoat truoc khi len'); }
    await new Promise((r) => setTimeout(r, 500));
  }
  console.error(childLog.slice(-3000)); throw new Error('may chu that khong len sau 5 phut');
})();
console.log('May chu that:', live.base);

process.on('exit', () => { try { fs.writeFileSync(path.join(dir, 'stop'), ''); } catch (e) { /* da don */ } });
const results = [];
let bad = 0;
function check(role, name, ok, detail) {
  results.push({ role, name, ok: !!ok, detail: detail || '' });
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
  return { ctx, page, errs, role };
}
async function go(c, route) {
  await c.page.goto(live.base + '/admin/#/' + route);
  await c.page.waitForFunction(() => window.RLT_LIVE && window.RLT_LIVE.ready, null, { timeout: 20000 });
  await c.page.waitForFunction((r) => location.hash === '#/' + r, route);
  await c.page.waitForTimeout(250);
}
const toastText = (c) => c.page.evaluate(() => (document.getElementById('toast') || {}).textContent || '');
async function toastHas(c, text) {
  try { await c.page.waitForFunction((t) => { const e = document.getElementById('toast'); return e && e.classList.contains('on') && e.textContent.includes(t); }, text, { timeout: 8000 }); return true; } catch (e) { return false; }
}
const sel = (act, id) => `button[data-act="${act}"]` + (id ? `[data-id="${id}"]` : '');
async function dialog(c, fill) {
  await c.page.waitForSelector('#dlg[open]', { timeout: 5000 });
  for (const [id, v] of Object.entries(fill)) {
    const el = c.page.locator('#dlg #' + id);
    const tag = await el.evaluate((e) => e.tagName + ':' + (e.type || ''));
    if (tag.startsWith('SELECT')) await el.selectOption(v);
    else if (tag.endsWith('checkbox')) { if ((await el.isChecked()) !== !!v) await el.click(); }
    else await el.fill(v);
  }
}
const okBtn = (c) => c.page.locator('#dlg [data-dlg=ok]');
async function confirm(c) { await okBtn(c).click(); }
async function api(c, method, p, body, opts = {}) {
  return c.page.evaluate(async ([method, p, body, opts]) => {
    const csrf = opts.noCsrf ? null : (await (await fetch('/admin/api/v1/me', { credentials: 'same-origin' })).json()).csrf_token;
    const h = { 'content-type': 'application/json' };
    if (csrf) h['x-csrf-token'] = csrf;
    const r = await fetch('/admin/api/v1' + p, { method, credentials: 'same-origin', headers: h, body: body ? JSON.stringify(body) : undefined });
    let j = null; try { j = await r.json(); } catch (e) { /* khong co than */ }
    return { status: r.status, body: j };
  }, [method, p, body || null, opts]);
}
async function shot(c, name) { await c.page.screenshot({ path: path.join(shots, name + '.png') }); }
const noLeak = (c, name) => check(c.role, name + ': khong co loi JS trong trang', c.errs.length === 0, c.errs.join(' | '));

// =====================================================================
// 3 vai: nut "Dang xuat moi thiet bi" ai cung thay; nut "Thu hoi moi phien quan tri" CHI owner thay.
// =====================================================================
const hasBtn = (c, act) => c.page.locator(`header.top button[data-act="${act}"]`).count();
for (const role of ['viewer', 'admin', 'owner']) {
  const c = await open(role);
  await go(c, 'tong-quan');
  check(role, 'co nut Dang xuat moi thiet bi', (await hasBtn(c, 'dash.logout_all')) === 1);
  check(role, role === 'owner' ? 'owner thay nut Thu hoi moi phien quan tri' : 'khong thay nut Thu hoi moi phien quan tri', (await hasBtn(c, 'dash.revoke_all')) === (role === 'owner' ? 1 : 0));
  await shot(c, 'm10-header-' + role);
  noLeak(c, role + ' header');
  await c.ctx.close();
}

// viewer: dang xuat moi thiet bi that su thu hoi phien cua minh, ve man dang nhap, phien cu 401; owner van song
{
  const v = await open('viewer');
  const o = await open('owner');
  await go(o, 'tong-quan');
  await go(v, 'tong-quan');
  await v.page.click('button[data-act="dash.logout_all"]');
  await dialog(v, {});
  await shot(v, 'm10-dialog-logout-all');
  await confirm(v);
  check('viewer', 'logout-all: thong bao da thu hoi phien', await toastHas(v, 'Đã thu hồi'), await toastText(v));
  await v.page.waitForFunction(() => location.hash === '#/dang-nhap', null, { timeout: 8000 });
  check('viewer', 'logout-all: ve man dang nhap', true);
  const after = await api(v, 'GET', '/me');
  check('viewer', 'logout-all: phien cu bi tu choi (401)', after.status === 401, JSON.stringify(after));
  const own = await api(o, 'GET', '/me');
  check('owner', 'logout-all cua viewer khong dong phien owner', own.status === 200, JSON.stringify(own));
  await v.ctx.close();

  // owner: thu hoi moi phien quan tri can ly do va dung cum tu, sau do admin cung bi dang xuat
  const a = await open('admin');
  await go(a, 'tong-quan');
  await go(o, 'tong-quan');
  await o.page.click('button[data-act="dash.revoke_all"]');
  await dialog(o, { 'f-r': 'Thu thu hoi moi phien' });
  await o.page.fill('#dlg #f-p', 'SAI CUM TU');
  check('owner', 'revoke_all: cum tu sai thi nut xac nhan bi khoa', await okBtn(o).isDisabled());
  await o.page.fill('#dlg #f-p', 'THU HỒI PHIÊN QUẢN TRỊ');
  check('owner', 'revoke_all: cum tu dung thi nut xac nhan mo', !(await okBtn(o).isDisabled()));
  await shot(o, 'm10-dialog-revoke-all');
  await confirm(o);
  check('owner', 'revoke_all: thong bao da thu hoi', await toastHas(o, 'phiên quản trị'), await toastText(o));
  await o.page.waitForFunction(() => location.hash === '#/dang-nhap', null, { timeout: 8000 });
  const ownAfter = await api(o, 'GET', '/me');
  const admAfter = await api(a, 'GET', '/me');
  check('owner', 'revoke_all: phien owner bi thu hoi (401)', ownAfter.status === 401, JSON.stringify(ownAfter));
  check('admin', 'revoke_all: phien admin cung bi thu hoi (401)', admAfter.status === 401, JSON.stringify(admAfter));
  noLeak(o, 'owner revoke_all');
  await o.ctx.close(); await a.ctx.close();
}

await browser.close();
fs.writeFileSync(path.join(dir, 'stop'), '');
await Promise.race([childExit, new Promise((r) => setTimeout(r, 15000))]);
fs.writeFileSync(path.join(shots, 'ket-qua.json'), JSON.stringify({ at: new Date().toISOString(), base: live.base, total: results.length, failed: bad, results }, null, 1));
console.log(`\nTong ${results.length} kiem tra, ${bad} hong. Anh va ket-qua.json o ${shots}`);
process.exit(bad ? 1 : 0);
