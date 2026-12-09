// Kiem ke DIEU KHIEN cua dashboard (M9): moi nut, tab, bo loc, o tim, lien ket tren 17 man hinh, 3 vai, may chu that.
// Muc tieu: tim dieu khien GIA (bam ma khong co tac dung that, hoac hien thong bao "chua noi") va nut ghi sai vai.
// Chay:  PLAYWRIGHT_DIR=<thu muc co node_modules/playwright> node ui-test/controls.mjs [thu-muc-ket-qua]
// Thoat 0 neu khong co dieu khien gia, 1 neu co.
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const server = path.join(here, '..');
const out = process.argv[2] || '/tmp/rlt-controls';
const dir = process.env.RLT_UI_LIVE_DIR || '/tmp/rlt-live';
const require = createRequire((process.env.PLAYWRIGHT_DIR || process.cwd()) + '/');
const { chromium } = require('playwright');
fs.mkdirSync(out, { recursive: true });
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
  console.error(childLog.slice(-3000)); throw new Error('may chu that khong len sau 10 phut');
})();
console.log('May chu that:', live.base);
process.on('exit', () => { try { fs.writeFileSync(path.join(dir, 'stop'), ''); } catch (e) { /* da don */ } });

const ROUTES = ['tong-quan', 'xu-huong', 'doanh-thu', 'gia-kich-ban', 'tai-khoan', 'tai-khoan/' + live.refs.a1, 'allowlist', 'phut-dung', 'han-muc', 'lease', 'tran-chi', 'canh-bao', 'nhat-ky', 'dang-nhap-loi', 'phien-ban', 'tinh-nang', 'dang-nhap'];

const browser = await chromium.launch();
browser.on('disconnected', () => console.log('CHROMIUM DISCONNECTED', new Date().toISOString()));
const findings = [];
const rows = [];
function add(role, route, kind, label, verdict, detail) {
  rows.push({ role, route, kind, label, verdict, detail: detail || '' });
  if (verdict === 'GIA' || verdict === 'HONG') findings.push({ role, route, kind, label, verdict, detail });
}

async function open(role) {
  const ctx = await browser.newContext({ viewport: { width: 1440, height: 900 } });
  if (role !== 'anon') await ctx.addCookies([{ name: 'rlt_admin', value: live.cookies[role], url: live.base }]);
  const page = await ctx.newPage();
  page.setDefaultTimeout(6000);
  const errs = [];
  page.on('pageerror', (e) => errs.push(e.message));
  page.on('dialog', (d) => d.dismiss());
  return { ctx, page, errs, role };
}
async function go(c, route) {
  await c.page.goto(live.base + '/admin/#/' + route);
  if (c.role === 'anon') { await c.page.waitForTimeout(800); return; }
  await c.page.waitForFunction(() => window.RLT_LIVE && window.RLT_LIVE.ready, null, { timeout: 20000 });
  await c.page.waitForFunction((r) => location.hash === '#/' + r, route);
  await c.page.waitForTimeout(250);
}
const toast = (c) => c.page.evaluate(() => { const e = document.getElementById('toast'); return e && e.classList.contains('on') ? e.textContent : ''; });
const snap = (c) => c.page.evaluate(() => { const m = document.getElementById('main'); return m ? m.innerHTML.length + ':' + (m.querySelectorAll('tbody tr').length) + ':' + m.innerText.length : ''; });
async function closeDlg(c) {
  const open = await c.page.locator('#dlg[open]').count();
  if (open) { const cancel = c.page.locator('#dlg [data-dlg=cancel], #dlg [data-dlg=close]'); if (await cancel.count()) await cancel.first().click(); else await c.page.keyboard.press('Escape'); await c.page.waitForTimeout(100); }
}

// Liet ke dieu khien trong #main + header, theo chi muc de bam lai sau khi trang ve lai.
async function listControls(c) {
  return c.page.evaluate(() => {
    const root = document.getElementById('app') || document.body;
    const out = [];
    root.querySelectorAll('#main button, #main select, #main input, #main a[href], header button, header a[href], nav a[href]').forEach((e, i) => {
      if (e.closest('#mockhost') || e.closest('form.mockbar')) return;
      const tag = e.tagName.toLowerCase();
      out.push({ i, tag, type: e.type || '', act: e.dataset.act || '', tab: e.dataset.tab || '', deny: e.hasAttribute('data-deny'), id: e.id || '', href: e.getAttribute('href') || '', role: e.getAttribute('role') || '', text: (e.textContent || e.getAttribute('aria-label') || e.placeholder || '').trim().slice(0, 50) });
    });
    return out;
  });
}
const nth = (c, i) => c.page.locator('#main button, #main select, #main input, #main a[href], header button, header a[href], nav a[href]').evaluateAll((els, i) => { const e = els.filter((x) => !(x.closest('#mockhost') || x.closest('form.mockbar')))[i]; e.setAttribute('data-ctl', String(i)); return true; }, i).then(() => c.page.locator('[data-ctl="' + i + '"]'));

async function audit(c, route, tabKey) {
  const list = await listControls(c);
  for (const k of list) {
    const label = (k.tag + (k.act ? '[' + k.act + ']' : '') + (k.tab ? '[tab ' + k.tab + ']' : '') + (k.id ? '#' + k.id : '') + ' ' + (k.href || '') + ' "' + k.text + '"').trim();
    try {
      if (process.env.CTL_TRACE) console.log('  >', c.role, route, label);
      // dieu khien an khong the bam: bo qua
      const loc = k.id && k.tag !== 'a' ? c.page.locator('#main #' + k.id).first() : await nth(c, k.i);
      if (!(await loc.isVisible())) { add(c.role, route, k.tag, label, 'AN', 'khong hien'); continue; }
      if (k.href && k.href.startsWith('#/')) { add(c.role, route, 'a', label, 'OK', 'lien ket noi bo'); continue; }
      if (k.href) { add(c.role, route, 'a', label, 'OK', 'lien ket ngoai/tep'); continue; }
      if (k.tag === 'input' && (k.type === 'search' || k.type === 'text' || k.type === 'date')) {
        const before = await snap(c);
        const orig = await loc.inputValue();
        if (k.type === 'date') await loc.fill('2026-01-01'); else await loc.fill('zzz-khong-co');
        await c.page.waitForTimeout(900); // o tim co tre 350ms roi hoi may chu
        const after = await snap(c);
        const back = k.id ? c.page.locator('#main #' + k.id).first() : loc;
        await back.fill(orig).catch(() => {});
        await c.page.waitForTimeout(900);
        add(c.role, route, 'input', label, before !== after ? 'OK' : 'GIA', before !== after ? 'loc doi bang' : 'go chu ma khong doi gi');
        continue;
      }
      if (k.tag === 'input' && k.type === 'checkbox') {
        const before = await snap(c); const was = await loc.isChecked();
        await loc.setChecked(!was, { force: true }); await c.page.waitForTimeout(250); const after = await snap(c);
        await loc.setChecked(was, { force: true }).catch(() => {});
        await c.page.waitForTimeout(800); // loc o may chu (AD14.7): doi danh sach tai lai truoc khi di tiep
        add(c.role, route, 'input', label, before !== after ? 'OK' : 'GIA', before !== after ? 'loc doi bang' : 'tich ma khong doi gi');
        continue;
      }
      if (k.tag === 'select') {
        const opts = await loc.evaluate((e) => Array.from(e.options).map((o) => o.value));
        const orig = await loc.inputValue();
        const before = await snap(c);
        const pick = opts.filter((v) => v !== '' && v !== orig).pop();
        if (pick === undefined) { add(c.role, route, 'select', label, 'OK', 'khong co lua chon (du lieu rong)'); continue; }
        await loc.selectOption(pick); await c.page.waitForTimeout(600);
        const after = await snap(c);
        const back = k.id ? c.page.locator('#main #' + k.id).first() : loc;
        await back.selectOption(orig).catch(() => {});
        await c.page.waitForTimeout(600);
        add(c.role, route, 'select', label, before !== after ? 'OK' : 'GIA', before !== after ? 'loc doi bang' : 'chon ma khong doi gi (co the do loc khong khop hang nao)');
        continue;
      }
      if (k.tag === 'button') {
        if (k.deny) {
          await loc.dispatchEvent('click'); await c.page.waitForTimeout(150);
          const t = await toast(c);
          add(c.role, route, 'khoa', label, t ? 'OK' : 'GIA', 'toast: ' + t.slice(0, 80));
          continue;
        }
        if (k.tab) { add(c.role, route, 'tab', label, 'OK', 'tab duoc duyet rieng'); continue; }
        if (k.act) {
          await loc.dispatchEvent('click'); await c.page.waitForTimeout(250);
          const t = await toast(c);
          const dlgOpen = (await c.page.locator('#dlg[open]').count()) > 0;
          if (/chưa nối/.test(t)) add(c.role, route, 'nut', label, 'GIA', 'toast: ' + t);
          else if (dlgOpen) { add(c.role, route, 'nut', label, 'OK', 'mo hop thoai'); await closeDlg(c); }
          else add(c.role, route, 'nut', label, 'DOC', 'khong mo hop thoai; toast: ' + t.slice(0, 60));
          continue;
        }
        // nut khong co data-act (vd tab role, switch)
        const before = await snap(c); await loc.dispatchEvent('click'); await c.page.waitForTimeout(150);
        add(c.role, route, 'nut', label, before !== (await snap(c)) || (await toast(c)) ? 'OK' : 'GIA', 'nut khong co data-act');
      }
    } catch (e) {
      // Nut dang nhap that dieu huong sang /auth/google/start: trang bi huy la bang chung no chay.
      if (/Execution context was destroyed/.test(e.message) && /login\.go/.test(label)) add(c.role, route, k.tag, label, 'OK', 'dieu huong sang Google (trang bi thay)');
      else add(c.role, route, k.tag, label, 'HONG', String(e.message).split('\n')[0].slice(0, 160));
    }
  }
  return 'DONE';
}

for (const role of (process.env.CTL_ROLES || 'owner,admin,viewer,anon').split(',')) {
  const c = await open(role);
  const routes = role === 'anon' ? ['dang-nhap'] : (process.env.CTL_ROUTES ? process.env.CTL_ROUTES.split(',') : ROUTES.filter((r) => r !== 'dang-nhap'));
  for (const route of routes) {
   try {
    await go(c, route);
    // "may chu mo phong" la TRANG THAI THAT cua backend_mode (khong phai nhan mockup): bo ra truoc khi tim chu sot.
    // M11b (AD10.7): nhan MO PHONG la DUNG khi backend dang gia lap; chi coi la nhan gia khi backend THAT ma van con chu mo phong.
    const mo = await c.page.evaluate(() => { if (!(window.RLT && window.RLT.X && window.RLT.X.backend === 'real')) return ''; const t = (document.getElementById('app') || document.body).innerText.replace(/(chế độ máy chủ|máy chủ đang)\s+(mô phỏng|MÔ PHỎNG)/gi, '').replace(/backend_mode\s*=\s*simulated/gi, ''); const m = /mô phỏng|MÔ PHỎNG/i.exec(t); return m ? t.slice(Math.max(0, m.index - 40), m.index + 60).replace(/\s+/g, ' ') : ''; });
    if (mo) add(role, route, 'nhan', 'chu "MÔ PHỎNG" con sot tren man hinh', 'GIA', 'nhan mo phong con hien: ...' + mo + '...');
    const reset = await c.page.locator('#app [data-act="reset"]').count();
    if (reset) add(role, route, 'nut', 'data-act="reset" (Dat lai du lieu mau cua mockup)', 'GIA', reset + ' nut');
    // Moi lan audit co the ve lai trang (tab): lap toi khi xong, toi da 3 lan, moi lan chi tinh phan chua audit do nut co dinh chi so.
    await audit(c, route);
    const tabs = await c.page.$$eval('#main [data-tab]', (els) => Array.from(new Set(els.map((e) => e.dataset.tab))));
    for (const t of tabs) {
      await go(c, route);
      const tb = c.page.locator('#main [data-tab="' + t + '"]').first();
      if (!(await tb.count())) continue;
      const before = await snap(c);
      await tb.dispatchEvent('click'); await c.page.waitForTimeout(250);
      const after = await snap(c);
      const sel = await tb.getAttribute('aria-selected').catch(() => null);
      const pressed = await tb.getAttribute('aria-pressed').catch(() => null);
      add(role, route, 'tab', 'tab ' + t, (before !== after || sel === 'true' || pressed === 'true') ? 'OK' : 'GIA', 'doi noi dung/aria: ' + (before !== after));
      await audit(c, route + '@' + t);
    }
   } catch (e) { add(role, route, 'trang', 'duyet man hinh', 'HONG', String(e.message).split('\n')[0].slice(0, 200)); console.log('LOI', role, route, String(e.message).split('\n')[0]); }
  }
  add(role, '*', 'js', 'loi JS trong trang', c.errs.length ? 'HONG' : 'OK', c.errs.join(' | '));
  await c.ctx.close();
}

await browser.close();
fs.writeFileSync(path.join(dir, 'stop'), '');
await Promise.race([childExit, new Promise((r) => setTimeout(r, 15000))]);
fs.writeFileSync(path.join(out, 'controls.json'), JSON.stringify({ at: new Date().toISOString(), total: rows.length, findings, rows }, null, 1));
const by = {};
for (const r of rows) { const k = r.role + '/' + r.verdict; by[k] = (by[k] || 0) + 1; }
console.log('Tong ' + rows.length + ' dieu khien. Theo vai/ket qua:', JSON.stringify(by));
for (const f of findings) console.log(f.verdict + ' ' + f.role.padEnd(6) + ' ' + f.route + '  ' + f.label + '  <= ' + f.detail);
console.log('\n' + findings.length + ' phat hien (GIA/HONG). Chi tiet: ' + path.join(out, 'controls.json'));
process.exit(findings.length ? 1 : 0);
