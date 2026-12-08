// Kiem CHU HIEN THI bat buoc cua dashboard (M9): moi dong la mot AC giao dien, doc tren may chu that.
// Chu bi cam (so gia cung trong mockup) phai khong con. Chay: PLAYWRIGHT_DIR=<...> node ui-test/texts.mjs
// Thoat 0 neu tat ca dat, 1 neu co dong hong.
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const server = path.join(here, '..');
const out = process.argv[2] || '/tmp/rlt-texts';
const dir = process.env.RLT_UI_LIVE_DIR || '/tmp/rlt-live-texts';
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

const browser = await chromium.launch();
const CHECKS = [
  // [vai, man, AC, mo ta, kiem(textcua #main) -> true]
  ['owner', 'tong-quan', 'AD10.3', 'ghi ro moc UTC', (t) => /UTC/.test(t)],
  ['owner', 'tong-quan', 'AD13.1', 'Loi 5xx 15 phut: chua do (khong con so gia 0)', (t) => /Lỗi 5xx 15 phút\s*chưa đo được/.test(t)],
  ['owner', 'tong-quan', 'AD13.1', 'Dia trong: chua do (khong con 62 %)', (t) => /Đĩa trống\s*chưa đo được/.test(t) && !/62 %/.test(t)],
  ['owner', 'tong-quan', 'AD13.4', 'Sao luu: chua co kich ban sao luu (khong con 07/12 03:00)', (t) => /Sao lưu gần nhất\s*chưa có kịch bản sao lưu/.test(t) && !/07\/12 03:00/.test(t)],
  ['owner', 'tong-quan', 'AD13.1', 'Ghi co so du lieu lay tu /health that', (t) => /Ghi cơ sở dữ liệu\s*(được|không ghi được)/.test(t)],
  ['owner', 'tong-quan', 'AD13.7', 'ghi ro khong tu bao duoc khi may chet', (t) => /không tự báo được khi cả máy hoặc tiến trình chết/.test(t)],
  ['owner', 'tong-quan', 'AD13.2', 'suc khoe moi: co so giay, chua co chu du lieu cu', (t) => /Sức khỏe cập nhật \d+ giây trước/.test(t) && !/dữ liệu cũ/.test(t)],
  ['owner', 'tong-quan', 'AD13.2', 'suc khoe cu hon 60 giay: hien "du lieu cu"', (t) => /dữ liệu cũ/.test(t), async (page) => { await page.evaluate(() => { window.RLT_LIVE.healthAt -= 120000; window.RLT.rerender(); }); await page.waitForTimeout(300); }],
  ['owner', 'tai-khoan', 'AD08.2', 'tai khoan co lease chay: hop xac nhan thu hoi noi "khong dung lease"', (t) => /Thu hồi phiên không dừng lease đang chạy/.test(t), async (page) => { await page.goto(live.base + '/admin/#/tai-khoan/' + live.refs.a4); await page.waitForFunction(() => window.RLT_LIVE && window.RLT_LIVE.ready); await page.waitForTimeout(500); await page.locator('button[data-act="session.revoke"]').first().click(); await page.waitForSelector('#dlg[open]'); }, '#dlg'],
  ['viewer', 'tong-quan', 'AD13.9', 'viewer van thay du chi bao suc khoe', (t) => /Sao lưu gần nhất\s*chưa có kịch bản sao lưu/.test(t)],
  ['owner', 'tran-chi', 'AD11.5', 'Chi that theo Soniox: chua co du lieu', (t) => /Chi thật theo Soniox\s*chưa có dữ liệu/.test(t)],
  ['owner', 'tong-quan', 'AD11.2', 'nhan uoc tinh, khong phai hoa don', (t) => /không phải hóa đơn/.test(t)],
  ['owner', 'allowlist', 'AD06.1', 'backend mo phong: co chua co hieu luc', (t) => /cờ chưa có hiệu lực/.test(t)],
  ['admin', 'allowlist', 'AD06.2', 'admin chi bat duoc, khong tat', (t) => /chỉ owner tắt được/.test(t)],
  ['owner', 'xu-huong', 'AD22.7', 'nhan ngay kem UTC', (t) => /UTC/.test(t)],
  ['owner', 'xu-huong', 'AD22.2', 'diem hom nay danh dau chua tron', (t) => /chưa trọn/.test(t)],
  ['viewer', 'doanh-thu', 'AD24.x', 'viewer khong xem doanh thu', (t) => /Chỉ chủ và quản trị xem|không xem doanh thu|Viewer không/.test(t)],
];
const ctxs = {};
const results = [];
for (const [role, route, ac, what, test, prep, scope] of CHECKS) {
  if (!ctxs[role]) { const ctx = await browser.newContext({ viewport: { width: 1440, height: 900 } }); await ctx.addCookies([{ name: 'rlt_admin', value: live.cookies[role], url: live.base }]); ctxs[role] = await ctx.newPage(); ctxs[role].setDefaultTimeout(8000); }
  const page = ctxs[role];
  await page.goto(live.base + '/admin/#/' + route);
  await page.waitForFunction(() => window.RLT_LIVE && window.RLT_LIVE.ready, null, { timeout: 20000 });
  await page.waitForFunction((r) => location.hash === '#/' + r, route);
  await page.waitForTimeout(300);
  if (prep) await prep(page);
  const t = await page.evaluate((sc) => (document.querySelector(sc || '#main') || document.body).innerText.replace(/\s+/g, ' '), scope);
  const ok = !!test(t.replace(/ ([A-Za-zÀ-ỹ])/g, ' $1'));
  results.push({ role, route, ac, what, ok });
  if (!ok) console.log('   noi dung: ...' + t.slice(Math.max(0, t.indexOf('Sức khỏe') - 80), t.indexOf('Sức khỏe') + 200));
  console.log((ok ? 'DAT  ' : 'HONG ') + role.padEnd(6) + route.padEnd(11) + ac.padEnd(8) + what);
}
await browser.close();
const bad = results.filter((r) => !r.ok);
console.log('Tong ' + results.length + ' dong, dat ' + (results.length - bad.length) + ', hong ' + bad.length);
fs.writeFileSync(path.join(out, 'texts.json'), JSON.stringify(results, null, 1));
process.exit(bad.length ? 1 : 0);
