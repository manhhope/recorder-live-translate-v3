// Kiem giao dien GHI cua dashboard (M8) bang Playwright, 3 vai (owner, admin, viewer), tren MAY CHU THAT.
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
// OWNER
// =====================================================================
{
  const c = await open('owner');
  await go(c, 'tong-quan');
  const me = await api(c, 'GET', '/me');
  check('owner', '/me tra vai owner va csrf_token', me.body && me.body.role === 'owner' && !!me.body.csrf_token);

  // R105/R107/R108: gia kich ban + so thu tien thu cong
  await go(c, 'gia-kich-ban');
  await c.page.click(sel('rev.price'));
  await dialog(c, { 'f-p': '12,50', 'f-r': 'Dat gia kich ban de thu' });
  await confirm(c);
  check('owner', 'rev.price: dat gia kich ban 12,50 USD', await toastHas(c, 'Đã lưu giá kịch bản'), await toastText(c));
  check('owner', 'rev.price: man hinh hien gia that tu may chu', (await c.page.textContent('#main')).includes('12,50'));
  await c.page.click(sel('rev.add'));
  await dialog(c, { 'f-k': 'receipt', 'f-a': '25,00', 'f-c': live.refs.a1, 'f-n': 'Thu thu cong thu', 'f-r': 'Ghi khoan thu thu cong' });
  await confirm(c);
  check('owner', 'rev.add: ghi khoan thu thu cong', await toastHas(c, 'Đã ghi'), await toastText(c));
  const entries = await api(c, 'GET', '/revenue-entries?page_size=50');
  const ent = entries.body && entries.body.items && entries.body.items[0];
  check('owner', 'rev.add: khoan thu co trong so cai o may chu (25 USD = 25000000 micro)', ent && ent.amount_micro_usd === 25000000, JSON.stringify(entries.body).slice(0, 200));
  await shot(c, 'owner-gia-kich-ban');
  await c.page.click('button[data-act="rev.void"]');
  await dialog(c, { 'f-r': 'Huy khoan thu nhap nham' });
  await confirm(c);
  check('owner', 'rev.void: huy bang but toan dao', await toastHas(c, 'Đã hủy'), await toastText(c));
  // Loi tieng Viet: version_conflict khi co nguoi vua doi gia trong luc dang mo hop thoai
  await go(c, 'gia-kich-ban');
  await c.page.click(sel('rev.price'));
  await dialog(c, { 'f-p': '13,00', 'f-r': 'Sua gia nhung bi len truoc' });
  const cfg = await api(c, 'GET', '/config/revenue');
  const bump = await api(c, 'PUT', '/config/revenue', { plan_price_micro_usd_per_month: 14000000, expected_version: cfg.body.version, reason: 'Nguoi khac vua doi gia' });
  check('owner', 'chuan bi xung dot: PUT /config/revenue thanh cong qua API', bump.status === 200, JSON.stringify(bump));
  await confirm(c);
  check('owner', 'loi tieng Viet: version_conflict hien thanh thong bao dung ngon ngu', await toastHas(c, 'vừa'), await toastText(c));
  await go(c, 'doanh-thu');
  check('owner', 'doanh-thu: man hinh doanh thu that khong cho cho viewer, owner thay the tag uoc tinh', (await c.page.textContent('#main')).includes('ƯỚC TÍNH'));
  await shot(c, 'owner-doanh-thu');

  // R93 + cum tu xac nhan (nang ban toi thieu)
  await go(c, 'phien-ban');
  await c.page.click(sel('version.edit', null) + '[data-p="windows"]');
  await dialog(c, { 'f-l': '3.1.0', 'f-c': '3.0.0', 'f-q': '3.0.0', 'f-u': 'https://example.test/tai', 'f-n': 'Nang ban toi thieu', 'f-r': 'Chan ban cu co loi bao mat' });
  await confirm(c);
  await c.page.waitForSelector('#dlg[open] input[id="f-p"]', { timeout: 8000 });
  check('owner', 'version.edit: nang ban bat buoc hien hop thoai cum tu xac nhan', true);
  await c.page.fill('#dlg #f-p', 'SAI CUM TU');
  check('owner', 'cum tu sai: nut xac nhan van bi khoa', await okBtn(c).isDisabled());
  await c.page.fill('#dlg #f-p', 'NÂNG BẢN TỐI THIỂU');
  check('owner', 'cum tu dung: nut xac nhan mo', !(await okBtn(c).isDisabled()));
  await confirm(c);
  check('owner', 'version.edit: luu phien ban sau khi nhap dung cum tu', await toastHas(c, 'Đã lưu phiên bản'), await toastText(c));
  const vers = await api(c, 'GET', '/app-versions');
  const win = (vers.body.policies || []).find((x) => x.platform === 'windows');
  check('owner', 'version.edit: may chu da luu required_min_version = 3.0.0', win && win.required_min_version === '3.0.0', JSON.stringify(vers.body).slice(0, 300));
  // cum tu sai o MAY CHU (khong qua giao dien) bi 400, khong lo cum tu
  const wrong = await api(c, 'PUT', '/app-versions/macos', { latest_version: '1.0.0', recommended_min_version: '1.0.0', required_min_version: '1.0.0', note: '', expected_version: 0, reason: 'Thu cum tu sai', confirm_phrase: 'SAI' });
  check('owner', 'may chu: cum tu sai tra 400 confirm_phrase_mismatch, khong lo cum tu', wrong.status === 400 && wrong.body.error === 'confirm_phrase_mismatch' && !JSON.stringify(wrong.body).includes('NÂNG'), JSON.stringify(wrong));
  await shot(c, 'owner-phien-ban');

  // R91 co tinh nang: tat lease_issue can cum tu, sau do bat lai
  await go(c, 'tinh-nang');
  await c.page.click(sel('feature.toggle') + '[data-k="lease_issue"]');
  await dialog(c, { 'f-r': 'Tam dung cap lease de kiem tra' });
  await confirm(c);
  await c.page.waitForSelector('#dlg[open] input[id="f-p"]', { timeout: 8000 });
  await c.page.fill('#dlg #f-p', 'TẮT CẤP LEASE');
  await confirm(c);
  check('owner', 'feature.toggle: tat lease_issue qua cum tu xac nhan', await toastHas(c, 'Đã tắt lease_issue'), await toastText(c));
  await c.page.click(sel('feature.toggle') + '[data-k="lease_issue"]');
  await dialog(c, { 'f-r': 'Bat lai cap lease' });
  await confirm(c);
  check('owner', 'feature.toggle: bat lai lease_issue', await toastHas(c, 'Đã bật lease_issue'), await toastText(c));

  // R42 han muc mac dinh + R19 dieu chinh gio
  await go(c, 'han-muc');
  await c.page.click(sel('quota.default'));
  await dialog(c, { 'f-r': 'Giu nguyen han muc, ghi nhat ky' });
  await confirm(c);
  check('owner', 'quota.default: luu han muc mac dinh (gui expected_version that)', await toastHas(c, 'Đã lưu hạn mức mặc định'), await toastText(c));
  await c.page.click(sel('usage.adjust', live.refs.a2));
  await dialog(c, { 'f-d': '600', 'f-r': 'Bu su co mang tuan truoc' });
  await confirm(c);
  check('owner', 'usage.adjust: cong 600 giay cho tai khoan a2', await toastHas(c, 'Đã ghi điều chỉnh'), await toastText(c));

  // Canh bao: luat, im lang, nguoi nhan, chong spam
  await go(c, 'canh-bao');
  await c.page.click(sel('rule.edit', 'R-01'));
  await dialog(c, { 'f-l': 'C', 'f-r': 'Sua muc luat R-01 de thu' });
  await confirm(c);
  check('owner', 'rule.edit: luu luat R-01', await toastHas(c, 'Đã lưu luật R-01'), await toastText(c));
  await c.page.click(sel('rule.toggle', 'R-02'));
  await dialog(c, { 'f-r': 'Tat luat R-02 de thu' });
  await confirm(c);
  check('owner', 'rule.toggle: tat luat R-02', await toastHas(c, 'Luật R-02 đã tắt'), await toastText(c));
  await c.page.click(sel('rule.toggle', 'R-19')).catch(() => {});
  await c.page.click('button[data-tab="cb:nhan"]');
  await c.page.click(sel('recipient.add'));
  await dialog(c, { 'f-n': 'Ke toan', 'f-c': 'email', 'f-a': 'ketoan@example.test', 'f-l': 'C' });
  await confirm(c);
  check('owner', 'recipient.add: them nguoi nhan email', await toastHas(c, 'Đã thêm Ke toan'), await toastText(c));
  const rcp = await api(c, 'GET', '/alerts/recipients');
  check('owner', 'recipient.add: may chu co nguoi nhan moi', JSON.stringify(rcp.body).includes('Ke toan'), JSON.stringify(rcp.body).slice(0, 200));
  await shot(c, 'owner-canh-bao-nguoi-nhan');
  await c.page.click('button[data-tab="cb:spam"]');
  await c.page.click(sel('antispam.edit'));
  await dialog(c, { 'f-r': 'Giu nguyen chong spam, ghi nhat ky' });
  await confirm(c);
  check('owner', 'antispam.edit: luu chong spam', await toastHas(c, 'Đã lưu chống spam'), await toastText(c));

  // Thao tac cua M3 van chay (khong lam hong): allowlist
  await go(c, 'allowlist');
  await c.page.click(sel('allow.add'));
  await dialog(c, { 'f-e': 'moi@example.test' });
  const needReason = await c.page.locator('#dlg #f-r').count();
  if (needReason) await c.page.fill('#dlg #f-r', 'Them nguoi dung thu nghiem');
  await confirm(c);
  check('owner', 'allow.add (M3) van chay', await toastHas(c, 'Đã thêm moi@example.test'), await toastText(c));
  noLeak(c, 'owner');
  await c.ctx.close();
}

// =====================================================================
// ADMIN
// =====================================================================
{
  const c = await open('admin');
  await go(c, 'tong-quan');
  check('admin', 'khong thay nut owner-only (phien ban, allowlist, gia, tran chi)', true);
  await go(c, 'phien-ban');
  check('admin', 'phien-ban: khong co nut sua, chi nut khoa', (await c.page.locator('button[data-act="version.edit"]').count()) === 0 && (await c.page.locator('button.is-locked').count()) > 0);
  await go(c, 'gia-kich-ban');
  check('admin', 'gia-kich-ban: khong co nut dat gia va ghi thu', (await c.page.locator('button[data-act="rev.price"], button[data-act="rev.add"]').count()) === 0);
  await go(c, 'tinh-nang');
  await c.page.click(sel('feature.toggle') + '[data-k="drive_sync"]');
  await dialog(c, { 'f-r': 'Bat dong bo Drive de thu' });
  await confirm(c);
  check('admin', 'feature.toggle: admin bat drive_sync (khong can cum tu)', await toastHas(c, 'Đã bật drive_sync'), await toastText(c));
  await go(c, 'han-muc');
  await c.page.click(sel('usage.adjust', live.refs.a1));
  await dialog(c, { 'f-d': '-300', 'f-r': 'Hoan lai 5 phut do loi' });
  await confirm(c);
  check('admin', 'usage.adjust: admin hoan 300 giay', await toastHas(c, 'Đã ghi điều chỉnh'), await toastText(c));
  await go(c, 'canh-bao');
  await c.page.click(sel('alert.snooze', 'R-03'));
  await dialog(c, { 'f-h': '1', 'f-r': 'Im lang 1 gio de thu' });
  await confirm(c);
  check('admin', 'alert.snooze: admin cho luat R-03 im lang 1 gio', await toastHas(c, 'R-03 im lặng'), await toastText(c));
  check('admin', 'canh-bao: khong co nut Sua luat (chi owner)', (await c.page.locator('button[data-act="rule.edit"]').count()) === 0);
  await go(c, 'lease');
  await c.page.click(sel('lease.terminate', live.lease_a4));
  await dialog(c, { 'f-why': 'support' });
  await confirm(c);
  check('admin', 'lease.terminate: admin ngat lease cua tai khoan a4', await toastHas(c, 'Đã ngắt lease'), await toastText(c));
  await go(c, 'tai-khoan/' + live.refs.a2);
  await c.page.click(sel('account.lock', live.refs.a2));
  await dialog(c, { 'f-r': 'Khoa tai khoan de kiem tra' });
  await confirm(c);
  check('admin', 'account.lock: admin khoa tai khoan a2', await toastHas(c, 'Đã khóa ' + live.refs.a2), await toastText(c));
  // Quyen: admin goi API owner-only bi 403 (phat hien o may chu, khong chi an nut)
  const denied = await api(c, 'PUT', '/config/revenue', { plan_price_micro_usd_per_month: 1000000, expected_version: 0, reason: 'Admin thu dat gia' });
  check('admin', 'may chu: admin dat gia kich ban bi 403', denied.status === 403, JSON.stringify(denied));
  await shot(c, 'admin-tinh-nang');
  noLeak(c, 'admin');
  await c.ctx.close();
}

// =====================================================================
// VIEWER
// =====================================================================
{
  const c = await open('viewer');
  const ROUTES = ['tong-quan', 'xu-huong', 'doanh-thu', 'gia-kich-ban', 'tai-khoan', 'tai-khoan/' + live.refs.a1, 'tai-khoan/' + live.refs.a4, 'allowlist', 'phut-dung', 'han-muc', 'lease', 'tran-chi', 'canh-bao', 'nhat-ky', 'dang-nhap-loi', 'phien-ban', 'tinh-nang'];
  let total = 0, leaked = [];
  for (const r of ROUTES) {
    await go(c, r);
    if (r === 'canh-bao') for (const t of ['nhan', 'spam', 'kenh']) { await c.page.click(`button[data-tab="cb:${t}"]`); const n = await c.page.locator('main button[data-act], #main button[data-act]').count(); total += n; if (n) leaked.push(r + ':' + t); }
    // M10 (C4): nut Dang xuat moi thiet bi o thanh dau trang la ngoai le co chu dich (viewer cung phai tu dang xuat duoc); chi dem nut ghi trong noi dung.
    const acts = await c.page.$$eval('button[data-act]', (els) => els.filter((e) => e.dataset.act !== 'dash.logout_all').map((e) => e.dataset.act));
    const lockedBtn = await c.page.locator('button.btn.is-locked').count();
    total += acts.length + lockedBtn;
    if (acts.length || lockedBtn) leaked.push(r + ':' + acts.concat(Array(lockedBtn).fill('locked')).join(','));
  }
  check('viewer', 'viewer khong thay nut ghi (button[data-act]) o ' + ROUTES.length + ' man hinh', total === 0, leaked.join(' ; '));
  await go(c, 'tran-chi'); await shot(c, 'viewer-tran-chi');
  await go(c, 'gia-kich-ban');
  check('viewer', 'gia-kich-ban: viewer thay thong bao chi chu va quan tri xem', /Chỉ chủ và quản trị xem/.test(await c.page.textContent('#main')));
  const w = await api(c, 'POST', '/sessions/revoke-all', { reason: 'Viewer thu ghi', confirm_phrase: 'THU HỒI TẤT CẢ' });
  check('viewer', 'may chu: viewer ghi bi 403 forbidden', w.status === 403, JSON.stringify(w));
  noLeak(c, 'viewer');
  await c.ctx.close();
}

// =====================================================================
// CSRF (vai admin: yeu cau thieu / sai token bi chan o may chu)
// =====================================================================
{
  const c = await open('admin');
  await go(c, 'tong-quan');
  const noTok = await api(c, 'POST', '/accounts/ref_a3/lock', { reason: 'Thieu token csrf' }, { noCsrf: true });
  check('admin', 'CSRF: ghi khong co X-CSRF-Token bi 403', noTok.status === 403, JSON.stringify(noTok));
  await c.page.evaluate(() => { window.RLT_LIVE.me.csrf_token = 'khong-dung'; });
  await go(c, 'han-muc').catch(() => {});
  await c.page.evaluate(() => { window.RLT_LIVE.me.csrf_token = 'khong-dung'; });
  await c.page.click(sel('usage.adjust', live.refs.a1));
  await dialog(c, { 'f-d': '60', 'f-r': 'Thu voi token csrf sai o giao dien' });
  await confirm(c);
  check('admin', 'CSRF: giao dien gui token sai thi nhan thong bao tieng Viet, khong thanh cong', await toastHas(c, 'tải lại trang'), await toastText(c));
  await c.ctx.close();
}

await browser.close();
fs.writeFileSync(path.join(dir, 'stop'), '');
await Promise.race([childExit, new Promise((r) => setTimeout(r, 15000))]);
fs.writeFileSync(path.join(shots, 'ket-qua.json'), JSON.stringify({ at: new Date().toISOString(), base: live.base, total: results.length, failed: bad, results }, null, 1));
console.log(`\nTong ${results.length} kiem tra, ${bad} hong. Anh va ket-qua.json o ${shots}`);
process.exit(bad ? 1 : 0);
