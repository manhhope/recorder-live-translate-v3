// Kiem giao dien M11b bang Playwright, 3 vai (owner, admin, viewer), tren MAY CHU THAT (cargo test --test admin_ui_live).
// Phu AD06.4, AD10.5, AD10.7, AD12.2, AD13.1, AD15.6, AD15.11, AD21.7, AD22.2, AD22.4, AD22.7, AD22.8, AD23.4, AD23.5.
// Cac cho NOI RO la "gia lap phan hoi API" (page.route) chi do phan HIEN THI cua giao dien; so lieu phia may chu da co test Rust rieng (tests/admin_m11b.rs).
// Chay: PLAYWRIGHT_DIR=<thu muc co node_modules/playwright> node ui-test/m11b.mjs [thu-muc-anh]
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const server = path.join(here, '..');
const shots = process.argv[2] || '/tmp/rlt-m11b-shots';
const dir = process.env.RLT_UI_LIVE_DIR || '/tmp/rlt-live-m11b';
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


const EV = (level, extra) => ({ event_id: 'e-' + level, rule_code: level === 'K' ? 'R-05' : 'R-01', title: level === 'K' ? 'Chi vuot tran' : 'Chi cham 80%', level, state: 'open', subject_key: 'x', opened_at: new Date().toISOString(), resolved_at: null, sent_count: 1, suppressed_count: 0, context: {}, delivery_failed: false, ...(extra || {}) });
async function fakeEvents(c, items) {
  await c.page.unroute('**/admin/api/v1/alerts/events*').catch(() => {});
  await c.page.route('**/admin/api/v1/alerts/events*', (route) => route.fulfill({ json: { items, total: items.length, page: 1, page_size: 50 } }));
}
async function reload(c, route) {
  await c.page.goto(live.base + '/admin/?r=' + Date.now() + '#/' + route);
  await c.page.waitForFunction(() => window.RLT_LIVE && window.RLT_LIVE.ready, null, { timeout: 20000 });
  await c.page.waitForFunction((r) => location.hash === '#/' + r, route);
  await c.page.waitForTimeout(300);
}

for (const role of ['owner', 'admin', 'viewer']) {
  const c = await open(role);
  // ---- Banner toan cuc (AD06.4, AD15.11, AD15.6)
  await go(c, 'tong-quan');
  const base = await text(c, '#gbanner');
  check(role, 'AD06.4 khong co su co thi khong co banner Khan/Canh bao/khong gui duoc', !/Khẩn:|Cảnh báo:|Không gửi được cảnh báo/.test(base), base);
  await fakeEvents(c, [EV('K')]);
  for (const r of ['tong-quan', 'lease', 'tai-khoan']) {
    await reload(c, r);
    const b = c.page.locator('#gbanner .banner.err', { hasText: 'Khẩn: 1' });
    check(role, 'AD06.4 su co K dang mo hien banner Khan tren man ' + r + ' (chu + bieu tuong, role=alert)', (await b.count()) === 1 && (await b.locator('svg').count()) >= 1 && (await b.getAttribute('role')) === 'alert' && /R-05/.test(await b.textContent()), await text(c, '#gbanner'));
  }
  await fakeEvents(c, [EV('C')]);
  await reload(c, 'tong-quan');
  const bc = c.page.locator('#gbanner .banner.warn', { hasText: 'Cảnh báo: 1' });
  check(role, 'AD15.11 su co C hien banner Canh bao co chu va bieu tuong', (await bc.count()) === 1 && (await bc.locator('svg').count()) >= 1 && /R-01/.test(await bc.textContent()), await text(c, '#gbanner'));
  check(role, 'AD15.11 su co C khong hien banner Khan', (await c.page.locator('#gbanner .banner.err', { hasText: 'Khẩn:' }).count()) === 0);
  await fakeEvents(c, [EV('K', { delivery_failed: true })]);
  await reload(c, 'canh-bao');
  const bf = c.page.locator('#gbanner .banner.err', { hasText: 'Không gửi được cảnh báo' });
  check(role, 'AD15.6 su co gui that bai het luot hien banner "Khong gui duoc canh bao" (chu + bieu tuong)', (await bf.count()) === 1 && (await bf.locator('svg').count()) >= 1, await text(c, '#gbanner'));
  await fakeEvents(c, [EV('K', { delivery_failed: false })]);
  await reload(c, 'canh-bao');
  check(role, 'AD15.6 gui duoc thi khong co banner "Khong gui duoc"', (await c.page.locator('#gbanner', { hasText: 'Không gửi được cảnh báo' }).count()) === 0);
  await c.page.unroute('**/admin/api/v1/alerts/events*');
  // R3-01: blocked_v1 dang BAT tren may chu thu (mo phong): trang thai an toan, KHONG co banner nao ve blocked_v1 (viet lai theo spec AD06.4; ban cu khang dinh nguoc).
  await reload(c, 'tai-khoan');
  check(role, 'AD06.4 co blocked_v1 BAT: KHONG co banner blocked_v1 (an toan, khong bao dong)', (await c.page.locator('#gbanner', { hasText: 'blocked_v1' }).count()) === 0 && (await c.page.locator('#gbanner .banner.err').count()) === 0, await text(c, '#gbanner'));

  // ---- Nhan MO PHONG / DU LIEU THAT (AD10.7, AD21.7)
  await reload(c, 'tong-quan');
  const tags = await c.page.evaluate(() => [...document.querySelectorAll('#app .tag')].map((t) => t.textContent.trim()));
  check(role, 'AD10.7 backend gia lap: giu nhan MO PHONG, khong hien "DU LIEU THAT"', tags.includes('MÔ PHỎNG') && !tags.includes('DỮ LIỆU THẬT'), tags.join('|'));
  check(role, 'AD21.7 backend gia lap: tieu de/ghi chu van noi "mo phong"', /mô phỏng/i.test(await text(c, '#main')) || tags.includes('MÔ PHỎNG'));
  await c.page.route('**/admin/api/v1/overview', async (route) => { const r = await route.fetch(); const j = await r.json(); j.backend = 'real'; await route.fulfill({ response: r, json: j }); });
  await reload(c, 'tong-quan');
  const tags2 = await c.page.evaluate(() => [...document.querySelectorAll('#app .tag')].map((t) => t.textContent.trim()));
  check(role, 'AD10.7 backend that (gia lap phan hoi overview): hien "DU LIEU THAT", het nhan MO PHONG', tags2.includes('DỮ LIỆU THẬT') && !tags2.includes('MÔ PHỎNG'), tags2.join('|'));
  check(role, 'AD21.7/AD06.4 backend that + co BAT (gia lap overview.backend): khong banner blocked_v1 (chi hien khi co TAT)', !/blocked_v1/.test(await text(c, '#gbanner')), await text(c, '#gbanner'));
  await c.page.unroute('**/admin/api/v1/overview');

  // ---- Banner 80% tran chi (AD12.2)
  for (const [cost, want] of [[2.4, true], [2.37, false]]) {
    await c.page.route('**/admin/api/v1/overview', async (route) => { const r = await route.fetch(); const j = await r.json(); j.est_cost_today_usd = { low: cost, high: cost }; await route.fulfill({ response: r, json: j }); });
    await reload(c, 'tong-quan');
    const wb = c.page.locator('#main .banner.warn', { hasText: 'R-01' });
    const st = await text(c, '.strip');
    check(role, 'AD12.2 chi ngay ' + (cost / 3 * 100).toFixed(1) + '% tran: ' + (want ? 'co banner Canh bao (chu + bieu tuong)' : 'chua co banner'), want ? (await wb.count()) === 1 && (await wb.locator('svg').count()) >= 1 && /80[.,]0%/.test(await wb.textContent()) : (await wb.count()) === 0, await wb.count() ? await wb.textContent() : 'khong banner');
    check(role, 'AD12.2 thanh tien do hien so va phan tram bang chu', /Chi hôm nay.*\/.*· \d+[.,]\d%/.test(st.replace(/\s+/g, ' ')), st);
    await c.page.unroute('**/admin/api/v1/overview');
  }

  // ---- 11 chi bao suc khoe (AD13.1)
  await reload(c, 'tong-quan');
  const ind = await c.page.evaluate(() => [...document.querySelectorAll('#hv-ind li')].map((li) => ({ k: li.dataset.hi, st: li.querySelector('.hi-st').textContent, svg: li.querySelectorAll('svg').length, at: li.querySelector('.hi-at').textContent, v: li.querySelector('.hi-v').textContent })));
  check(role, 'AD13.1 co dung 11 chi bao a den k', ind.map((i) => i.k).join('') === 'abcdefghijk', JSON.stringify(ind.map((i) => i.k)));
  check(role, 'AD13.1 moi chi bao co trang thai bang chu (Tot/Chu y/Loi), bieu tuong va gio cap nhat', ind.length === 11 && ind.every((i) => ['Tốt', 'Chú ý', 'Lỗi'].includes(i.st) && i.svg >= 1 && /cập nhật \d\d:\d\d:\d\d UTC/.test(i.at)), JSON.stringify(ind.slice(0, 3)));
  const st = Object.fromEntries(ind.map((i) => [i.k, i.st]));
  check(role, 'AD13.1 chi bao do duoc la Tot; chua do duoc (bo quet, dia, nhat ky, 5xx, sao luu) la Chu y, khong bia so', st.a === 'Tốt' && st.b === 'Tốt' && ['c', 'e', 'g', 'h', 'j'].every((k) => st[k] === 'Chú ý') && ind.filter((i) => i.st === 'Chú ý' && /chưa/.test(i.v)).length >= 5, JSON.stringify(st));
  await c.page.route('**/admin/api/v1/health', async (route) => { const r = await route.fetch(); const j = await r.json(); j.db_writable = false; j.server_up = true; j.secrets_status = { ...j.secrets_status, pepper: 'missing' }; await route.fulfill({ response: r, json: j }); });
  await reload(c, 'tong-quan');
  const st2 = await c.page.evaluate(() => Object.fromEntries([...document.querySelectorAll('#hv-ind li')].map((li) => [li.dataset.hi, li.querySelector('.hi-st').textContent])));
  check(role, 'AD13.1 db khong ghi duoc va thieu bi mat thi chi bao b va k bao Loi', st2.b === 'Lỗi' && st2.k === 'Lỗi' && st2.a === 'Tốt', JSON.stringify(st2));
  await c.page.unroute('**/admin/api/v1/health');

  // ---- Ty le da dung (AD10.5)
  for (const r of ['tai-khoan', 'han-muc']) {
    await reload(c, r);
    const row = c.page.locator('main table tbody tr', { hasText: 'u2@example.test' }).first();
    const pc = (await row.locator('.pc').allTextContents()).map((s) => s.trim());
    check(role, 'AD10.5 man ' + r + ': dong u2 (9.180 giay / tran 10.800) hien ty le 85%', pc.includes('85%'), pc.join('|'));
    const row0 = c.page.locator('main table tbody tr', { hasText: 'u4@example.test' }).first();
    check(role, 'AD10.5 man ' + r + ': dong chua dung hien 0%, khong de trong', (await row0.locator('.pc').allTextContents()).map((s) => s.trim()).includes('0%'));
  }

  // ---- Xu huong (AD22.2, AD22.4, AD22.7, AD22.8)
  await reload(c, 'xu-huong');
  await c.page.click('#xh-30');
  await c.page.waitForTimeout(300);
  const tz = await text(c, '#main');
  check(role, 'AD22.7 dau trang ghi quy doi 00:00 UTC sang gio hien thi', /00:00 UTC = \d\d:\d\d giờ của bạn \(Maputo, UTC\+2\)/.test(tz), tz.slice(0, 200));
  const titles = await c.page.evaluate(() => [...document.querySelectorAll('#main .chart rect.col title')].map((t) => t.textContent));
  check(role, 'AD22.7 moi tooltip cot co nhan UTC', titles.length > 0 && titles.every((t) => / UTC/.test(t)), titles.join(' || '));
  const today = await c.page.evaluate(() => [...document.querySelectorAll('#main .chart rect.col.today')].map((r) => ({ t: r.querySelector('title').textContent, d: getComputedStyle(r).strokeDasharray })));
  check(role, 'AD22.2 cot hom nay ve net dut va tooltip "chua tron ngay, den hh:mm UTC" (gio that, khong co dinh)', today.length >= 1 && today.every((x) => x.d !== 'none' && /chưa trọn ngày, đến \d\d:\d\d UTC/.test(x.t)) && !today.some((x) => /16:27/.test(x.t)), JSON.stringify(today));
  const axes = await c.page.evaluate(() => [...document.querySelectorAll('#main .chart svg')].map((svg) => { const t = [...svg.querySelectorAll('text.ax[text-anchor="end"]')].map((e) => ({ y: +e.getAttribute('y'), s: e.textContent })); t.sort((a, b) => b.y - a.y); return t.map((x) => x.s); }));
  check(role, 'AD22.8 truc tung moi bieu do bat dau tu 0 (nhan thap nhat la 0), khong am', axes.length === 5 && axes.every((a) => /^0([.,]0)?$/.test(a[0]) && !a.some((s) => s.startsWith('-'))), JSON.stringify(axes));
  await c.page.click('#xh-90');
  await c.page.waitForTimeout(300);
  const t90 = await c.page.evaluate(() => ({ nodata: document.querySelectorAll('#main .chart rect.nodata').length, cols: document.querySelectorAll('#main .chart rect.col').length, note: document.querySelector('#main .note') ? document.querySelector('#main .note').textContent : '', ttl: [...document.querySelectorAll('#main .chart rect.nodata title')].map((t) => t.textContent) }));
  check(role, 'AD22.4 khung 90 ngay: phan truoc ngay co du lieu dau tien de trong va co chu "moi co tu"', t90.nodata === 5 && t90.ttl.every((x) => /mới có từ \d\d\/\d\d\/\d{4} UTC/.test(x)) && /mới có dữ liệu từ/.test(t90.note), JSON.stringify(t90));
  check(role, 'AD22.4 khong ve cot 0 cho nhung ngay chua co du lieu (chi cot hom nay)', t90.cols <= 2 * 2, t90.cols);
  check(role, 'AD22.4 ghi chu 90 ngay noi so ngay that (khong con "35 ngay" co dinh)', /chỉ có [12] ngày/.test(t90.note), t90.note);

  // ---- Mui ten, dau, mau theo polarity va muted (AD23.4, AD23.5)
  const fakeSummary = (cost1d, secs1d, status) => c.page.route('**/admin/api/v1/analytics/summary*', async (route) => {
    const r = await route.fetch(); const j = await r.json();
    for (const m of j.metrics) {
      if (m.key === 'cost_micro_usd') { m.delta_1d_micro_usd = cost1d; m.pct_1d = cost1d > 0 ? 25.0 : -25.0; m.trend_1d = cost1d > 0 ? 'up' : 'down'; m.polarity = 'up_bad'; m.ref_1d = { ...(m.ref_1d || {}), data_status: status }; }
      if (m.key === 'seconds_eff') { m.delta_1d = secs1d; m.pct_1d = 10.0; m.trend_1d = secs1d > 0 ? 'up' : 'down'; m.polarity = 'caution'; m.ref_1d = { ...(m.ref_1d || {}), data_status: status }; }
    }
    await route.fulfill({ response: r, json: j });
  });
  await fakeSummary(500000, 120, 'complete');
  await reload(c, 'tong-quan');
  const up = await c.page.evaluate(() => { const g = (id) => { const e = document.getElementById(id); return e ? { cls: e.className, txt: e.textContent } : null; }; return { cost: g('an-d-cost'), sec: g('an-d-sec') }; });
  check(role, 'AD23.4 chi phi tang: mui ten ▲, dau "+", chu "tang", mau BAT LOI (t-bad)', !!up.cost && /▲ tăng/.test(up.cost.txt) && /\+25[.,]0%/.test(up.cost.txt) && /bất lợi/.test(up.cost.txt) && /t-bad/.test(up.cost.cls), JSON.stringify(up.cost));
  check(role, 'AD23.4 giay dung tang: trung tinh (t-flat), khong to xanh hay do', !!up.sec && /▲ tăng/.test(up.sec.txt) && /trung tính/.test(up.sec.txt) && /t-flat/.test(up.sec.cls), JSON.stringify(up.sec));
  check(role, 'AD23.5 so day du (complete): khong mo, khong nhan', !/muted/.test(up.cost.cls) && (await c.page.locator('#an-d-cost-lbl').count()) === 0);
  await c.page.unroute('**/admin/api/v1/analytics/summary*');
  await fakeSummary(-500000, -120, 'complete');
  await reload(c, 'tong-quan');
  const dn = await c.page.evaluate(() => { const e = document.getElementById('an-d-cost'); return { cls: e.className, txt: e.textContent }; });
  check(role, 'AD23.4 chi phi giam: mui ten ▼, dau "-", chu "giam", mau CO LOI (t-good)', /▼ giảm/.test(dn.txt) && /-25[.,]0%/.test(dn.txt) && /có lợi/.test(dn.txt) && /t-good/.test(dn.cls), JSON.stringify(dn));
  await c.page.unroute('**/admin/api/v1/analytics/summary*');
  await fakeSummary(500000, 120, 'partial');
  await reload(c, 'tong-quan');
  const mu = await c.page.evaluate(() => { const e = document.getElementById('an-d-cost'); const l = document.getElementById('an-d-cost-lbl'); return { cls: e.className, op: getComputedStyle(e).opacity, lbl: l ? l.textContent : null }; });
  check(role, 'AD23.5 ngay so sanh chua tron (partial): mo (muted, do mo < 1), khong to mau tot/xau, co nhan chu', /muted/.test(mu.cls) && +mu.op < 1 && !/t-bad|t-good/.test(mu.cls) && /chưa trọn|tái dựng/.test(mu.lbl || ''), JSON.stringify(mu));
  await c.page.unroute('**/admin/api/v1/analytics/summary*');
  check(role, 'khong co loi JS (m11b)', c.errs.length === 0, c.errs.join(' | '));
  await c.page.screenshot({ path: path.join(shots, role + '-m11b.png') });
  await c.ctx.close();
}
await browser.close();
console.log(bad ? `\n${bad} KIEM TRA HONG` : '\nTAT CA DAT');
process.exit(bad ? 1 : 0);
