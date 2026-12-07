/*
  live.js - noi bo thiet ke v3a (mock) voi API quan tri CHI DOC o cong 8788 (M2).
  Nap SAU data.js, core.js, render.js, screens-a.js, screens-b.js, screens-c.js; thay boot.js.
  Cach lam: giu nguyen HTML/CSS/JS cua thiet ke, chi DO DAY lai cac kho du lieu mock (D, X, TODAY, SERIES, ...) bang du lieu that
  tu /admin/api/v1/*, roi ve lai. Thao tac GHI chua mo o M2: moi nut ghi chi hien thong bao.
  Du lieu thieu nguon do (chua co o may chu) la null, khong bao gio 0; man doanh thu va gia kich ban doi sang M5.
*/
(function () {
  'use strict';
  const R = RLT, X = R.X, D = R.D, S = R.S, TODAY = R.TODAY, SEED = R.SEED, SERIES = R.SERIES, esc = R.esc;
  const API = '/admin/api/v1';
  const live = { me: null, detail: {}, notMeasured: [], error: null, ready: false };
  window.RLT_LIVE = live;

  /* ---------- Goi API ---------- */
  async function get(path) {
    const r = await fetch(API + path, { credentials: 'same-origin', headers: { accept: 'application/json' } });
    let body = null;
    try { body = await r.json(); } catch (e) { body = null; }
    if (!r.ok) { const err = new Error('http ' + r.status); err.status = r.status; err.body = body; throw err; }
    return body;
  }
  // Mot man co the bi tu choi theo vai (403): bo qua phan do, khong lam hong ca trang.
  async function soft(path) {
    try { return await get(path); } catch (e) { if (e.status === 403 || e.status === 404) return null; throw e; }
  }

  /* ---------- Dinh dang (gio Maputo = UTC+2, thiet ke ghi ro) ---------- */
  const p2 = (n) => String(n).padStart(2, '0');
  const loc = (iso) => (iso ? new Date(Date.parse(iso) + 2 * 3600 * 1000) : null);
  const fDM = (iso) => { const d = loc(iso); return d ? p2(d.getUTCDate()) + '/' + p2(d.getUTCMonth() + 1) : ''; };
  const fHM = (iso) => { const d = loc(iso); return d ? p2(d.getUTCHours()) + ':' + p2(d.getUTCMinutes()) : ''; };
  const fDMHM = (iso) => (iso ? fDM(iso) + ' ' + fHM(iso) : '');
  const fDMYHM = (iso) => { const d = loc(iso); return d ? fDM(iso) + '/' + d.getUTCFullYear() + ' ' + fHM(iso) : ''; };
  const fDMY = (iso) => { const d = loc(iso); return d ? fDM(iso) + '/' + d.getUTCFullYear() : ''; };
  const fYMD = (iso) => { const d = loc(iso); return d ? d.getUTCFullYear() + '-' + p2(d.getUTCMonth() + 1) + '-' + p2(d.getUTCDate()) : ''; };
  const fISOLocal = (iso) => { const d = loc(iso); return d ? d.getUTCFullYear() + '-' + p2(d.getUTCMonth() + 1) + '-' + p2(d.getUTCDate()) + 'T' + p2(d.getUTCHours()) + ':' + p2(d.getUTCMinutes()) : ''; };
  const num = (v) => (typeof v === 'number' && isFinite(v) ? v : null);
  const compact = (v) => (v == null ? '' : typeof v === 'string' ? v : JSON.stringify(v).replace(/^\{|\}$/g, '').replace(/"/g, ''));
  const SRC = { provider: 'nhà cung cấp báo', reported: 'app tự báo', observed: 'đo bằng đồng hồ server' };

  /* ---------- Do day cac kho du lieu ---------- */
  function fillAccounts(live1, del) {
    const rows = [];
    (live1 ? live1.items : []).forEach((a) => rows.push({
      account_ref: a.account_ref, email: a.email, plan: a.plan === 'trial' ? 'trial' : 'paid', status: a.status, created_at: fYMD(a.created_at), last_seen_at: fDMHM(a.last_seen_at),
      device_count: a.devices || 0, has_active_lease: !!a.has_active_lease, used_seconds_today: a.usage_today_seconds || 0, used_seconds_month: a.usage_month_seconds || 0, in_allowlist: !!a.in_allowlist,
    }));
    (del ? del.items : []).forEach((a) => rows.push({
      account_ref: a.account_ref, email: null, plan: a.plan === 'trial' ? 'trial' : 'paid', status: 'deleted', created_at: fYMD(a.created_at), last_seen_at: fDMHM(a.deleted_at),
      device_count: 0, has_active_lease: false, used_seconds_today: 0, used_seconds_month: 0, in_allowlist: false,
    }));
    D.accounts.splice(0, D.accounts.length, ...rows);
    R.ACCOUNTS.splice(0, R.ACCOUNTS.length, ...rows);
  }

  function fillLeases(l) {
    const items = (l ? l.items : []).map((x) => ({
      lease_id: x.lease_id, account_ref: x.account_ref, email: x.email, device_name: x.device_ref || '', started_at: fHM(x.started_at),
      elapsed_seconds: num(x.elapsed_seconds), reported_seconds: num(x.seconds), reserved_seconds: num(x.reserved_seconds), heartbeat_age_seconds: num(x.heartbeat_age_seconds),
      renew_count: num(x.renewals), seconds_source: SRC[x.seconds_source] || 'chưa đo được',
    }));
    D.leases.splice(0, D.leases.length, ...items);
    D.ended.splice(0, D.ended.length);
  }

  function fillRules(r) {
    const items = (r ? r.items : []).map((x) => ({
      rule_id: x.rule_code, rule_name: x.title, threshold: compact(x.params) || '(không tham số)', level: x.level, enabled: !!x.enabled,
      note: x.snoozed_until ? 'Im lặng tới ' + fDMHM(x.snoozed_until) : '', snoozed: x.snoozed_until ? 1 : 0,
    }));
    D.rules.splice(0, D.rules.length, ...items);
  }

  function fillRecipients(rc, st) {
    const items = (rc ? rc.items : []).map((x) => ({
      recipient_name: x.display_name, channel: x.channel === 'zalo_via_javis' ? 'Zalo qua Javis' : x.channel === 'email' ? 'Email' : x.channel, address: x.address, min_level: x.min_level,
    }));
    R.RECIPIENTS.splice(0, R.RECIPIENTS.length, ...items);
    X.recipients = items.map((r) => Object.assign({}, r));
    X.tests = {};
    if (st) {
      const q = st.quiet || {};
      X.antispam = { warn: Math.round(st.cooldown_warn_seconds / 60), urgent: Math.round(st.cooldown_urgent_seconds / 60), per_incident: st.urgent_max_per_incident, per_hour: st.channel_cap_per_hour, digest: p2(st.digest_hour_local) + ':00', quiet: !!q.enabled, quiet_range: q.enabled ? p2(q.start_hour) + ':00 đến ' + p2(q.end_hour) + ':00' : '' };
      const rows = [
        ['quiet_interval_warn_minutes', 'Khoảng lặng giữa hai cảnh báo (Cảnh báo)', String(X.antispam.warn), 'phút'],
        ['quiet_interval_urgent_minutes', 'Khoảng lặng giữa hai cảnh báo (Khẩn)', String(X.antispam.urgent), 'phút'],
        ['urgent_max_per_incident', 'Số tin Khẩn tối đa mỗi sự cố', String(st.urgent_max_per_incident), 'tin'],
        ['channel_max_per_hour', 'Số tin tối đa mỗi kênh mỗi giờ', String(st.channel_cap_per_hour), 'tin'],
        ['daily_digest_time', 'Giờ gửi bản tóm tắt ngày', X.antispam.digest, 'giờ ' + (st.digest_tz || 'Maputo')],
        ['quiet_hours_enabled', 'Giờ yên tĩnh', q.enabled ? 'bật' : 'tắt', ''],
      ];
      R.ANTISPAM.splice(0, R.ANTISPAM.length, ...rows);
    }
  }

  function fillAudit(a, codes) {
    const rows = (a ? a.items : []).map((x) => ({
      occurred_at: fISOLocal(x.at), actor_email: x.actor_email, actor_role: x.actor_role, action_code: x.action, target: [x.target_type, x.target_id].filter(Boolean).join(' '),
      before_value: compact(x.before), after_value: compact(x.after), reason: x.reason || '', result: x.result, request_id: x.request_id || '',
    }));
    SEED.AUDIT.splice(0, SEED.AUDIT.length, ...rows);
    rows.forEach((r) => { if (SEED.AUDIT_CODES.indexOf(r.action_code) < 0) SEED.AUDIT_CODES.push(r.action_code); });
    X.audit_extra = [];
    void codes;
  }

  function fillFailures(f, h) {
    const rows = (f ? f.items : []).map((x) => ({ occurred_at: fISOLocal(x.last_at), source: x.place, error_code: x.code, email: x.email, client_origin: x.source || 'không rõ, sau proxy', count: x.count }));
    SEED.FAILED.splice(0, SEED.FAILED.length, ...rows);
    if (h && SEED.FAIL_HOURLY) {
      const v = (h.items || []).map((i) => (i.app || 0) + (i.dashboard || 0));
      SEED.FAIL_HOURLY.splice(0, SEED.FAIL_HOURLY.length, ...v);
    }
  }

  function fillTrend(usage35, priceHigh) {
    // Chuoi ngay UTC lien tuc, ngay khong co lease = 0 giay that (khong phai thieu so lieu).
    const map = {};
    ((usage35 && usage35.rows) || []).forEach((r) => { map[r.key] = r.seconds; });
    const today = new Date(); const base = Date.UTC(today.getUTCFullYear(), today.getUTCMonth(), today.getUTCDate());
    const days = []; for (let i = 34; i >= 0; i--) days.push(new Date(base - i * 86400000));
    const key = (d) => d.getUTCFullYear() + '-' + p2(d.getUTCMonth() + 1) + '-' + p2(d.getUTCDate());
    const lab = (d) => p2(d.getUTCDate()) + '/' + p2(d.getUTCMonth() + 1);
    const used = days.map((d) => (map[key(d)] != null ? map[key(d)] : 0));
    const cost = used.map((s) => Math.round((s / 3600) * priceHigh * 100) / 100);
    const nulls = days.map(() => null);
    const T = SEED.TREND;
    T.labels.splice(0, T.labels.length, ...days.map(lab));
    const rows = (usage35 && usage35.rows) || [];
    T.first_data_day = rows.length ? rows[0].key.split('-').reverse().join('/') : null;
    T.metrics.used_seconds_day.vals = used;
    T.metrics.est_cost_usd_day.vals = cost;
    T.metrics.sessions_day.vals = nulls.slice();
    T.metrics.dau.vals = nulls.slice();
    T.metrics.new_accounts_day.vals = nulls.slice();
    // 14 ngay cuoi cho man tong quan; DAY_LABELS dung chung.
    R.DAY_LABELS.splice(0, R.DAY_LABELS.length, ...days.slice(-14).map(lab));
    SERIES.used_seconds_day.vals = used.slice(-14);
    SERIES.est_cost_usd_day.vals = cost.slice(-14);
    ['customers_total', 'customers_paying', 'customers_active_day', 'est_revenue_usd_day'].forEach((k) => { SERIES[k].vals = nulls.slice(-14); });
    return { used, cost };
  }

  async function loadAll() {
    const role = (live.me && live.me.role) || S.role;
    const [ov, bud, svc, qd, acc, accDel, ls, rules, rcp, rst, al, vers, feats, blk, health, usage35, audit, fails, failsH] = await Promise.all([
      get('/overview'), soft('/budget'), soft('/service'), soft('/config/quota-defaults'), get('/accounts?page_size=100&sort=created_at&dir=desc'), soft('/accounts?status=deleted&page_size=100'),
      get('/leases?state=active&page_size=100'), soft('/alerts/rules'), soft('/alerts/recipients'), soft('/alerts/settings'), soft('/allowlist'), soft('/app-versions'), soft('/features'), soft('/blocked-v1'), soft('/health'),
      get('/usage?by=day&from=' + ymdUtc(-34) + '&to=' + ymdUtc(0)), ...(role === 'viewer' ? [null, null, null] : [soft('/audit?page_size=100'), soft('/auth-failures?page_size=100'), soft('/auth-failures/hourly')]),
    ]);
    // So lieu tong quan
    const hi = (o) => (o && o.high != null ? o.high : null);
    TODAY.used = ov.usage_today_seconds; TODAY.month_used = ov.usage_month_seconds;
    TODAY.cost = hi(ov.est_cost_today_usd); TODAY.month_cost = hi(ov.est_cost_month_usd);
    TODAY.lease_streams_active = ov.leases_active; TODAY.lease_cap = ov.leases_capacity;
    D.pause.level = ov.service ? ov.service.level : 0; D.pause.reason = (ov.service && ov.service.source) || '';
    X.blocked_v1 = !!(ov.blocked_v1 && ov.blocked_v1.effective);
    X.env_block = !!(ov.blocked_v1 && ov.blocked_v1.env);
    X.backend = ov.backend === 'real' ? 'real' : 'simulated';
    live.overview = ov; live.health = health;
    live.notMeasured = (health && health.not_measured) || [];
    if (bud) {
      D.budget.budget_day_usd = bud.day_usd; D.budget.budget_month_usd = bud.month_usd;
      D.budget.price_low_usd_per_hour = bud.pricing.low_usd_per_hour; D.budget.price_high_usd_per_hour = bud.pricing.high_usd_per_hour;
    } else if (ov.budget) { D.budget.budget_day_usd = ov.budget.day_usd; D.budget.budget_month_usd = ov.budget.month_usd; }
    if (qd) X.quota_default = { cap_day_seconds: qd.cap_day_seconds, cap_month_seconds: qd.cap_month_seconds, cap_warn_ratio: qd.cap_warn_ratio, H_trial: qd.trial_seconds, admin_quota_multiplier: qd.admin_quota_multiplier };
    fillAccounts(acc, accDel);
    live.accountsTotal = acc.total;
    fillLeases(ls);
    fillRules(rules);
    fillRecipients(rcp, rst);
    // Allowlist: ghep ma tai khoan theo email.
    const byEmail = {}; D.accounts.forEach((a) => { if (a.email) byEmail[a.email.toLowerCase()] = a.account_ref; });
    const items = (al ? al.items : []).map((x) => ({ email: x.email, added_by: x.added_by || '', added_at: fDMYHM(x.added_at), account_ref: byEmail[x.email.toLowerCase()] || null, registered: !!x.has_account }));
    X.allow.splice(0, X.allow.length, ...items); X.allow_total = items.length;
    // Han muc rieng: R41 tung tai khoan (khong co route liet ke), toi da 100 tai khoan dau.
    const refs = D.accounts.filter((a) => a.status !== 'deleted').map((a) => a.account_ref);
    const quotas = role === 'viewer' || !qd ? [] : await Promise.all(refs.map((r) => soft('/accounts/' + encodeURIComponent(r) + '/quota').catch(() => null)));
    const ovs = [];
    quotas.forEach((q, i) => {
      if (q && q.override) { const o = q.override; const a = D.accounts.find((x) => x.account_ref === refs[i]); ovs.push({ account_ref: refs[i], email: a ? a.email : '', cap_day_seconds: o.cap_day_seconds, cap_month_seconds: o.cap_month_seconds, trial_seconds: o.trial_seconds, expires_at: o.expires_at ? fDMY(o.expires_at) : '', set_by: o.set_by_role || '', set_at: fDMHM(o.updated_at), reason: o.reason || '' }); }
    });
    X.overrides.splice(0, X.overrides.length, ...ovs);
    X.adjustments.splice(0, X.adjustments.length);
    // Phien ban va tinh nang
    if (vers) {
      const v = {};
      vers.policies.forEach((p) => { v[p.platform] = { latest_version: p.latest_version, recommended_min_version: p.recommended_min_version, required_min_version: p.required_min_version, download_url: p.download_url || '', note: p.note || '', updated_at: fDMHM(p.updated_at), updated_by: '', version: p.version }; });
      ['windows', 'macos'].forEach((k) => { if (!v[k]) v[k] = { latest_version: '0.0.0', recommended_min_version: '0.0.0', required_min_version: '0.0.0', download_url: '', note: 'Chưa đặt chính sách cho nền tảng này: không chặn bản nào.', updated_at: '', updated_by: '', version: 0 }; });
      X.versions = v; X.version_telemetry = (vers.distribution || []).length > 0; live.distribution = vers.distribution || [];
    }
    if (feats) X.features = feats.items.map((f) => ({ feature_key: f.feature_key, description: f.description, default_value: f.default_value, current_value: f.current_value, on_error_default: f.on_error_default, scope: f.scope, updated_at: f.updated_at ? fDMHM(f.updated_at) : '', updated_by: '' }));
    fillAudit(audit);
    fillFailures(fails, failsH);
    const price = X.backend ? D.budget.price_high_usd_per_hour : 0.24;
    fillTrend(usage35, price);
    // Doanh thu: chua co o M2 (route doanh thu den o M5). Khong de so mau lot vao.
    X.rev.price_usd = null; X.rev.entries = []; X.rev.conflict = false;
    live.counts = { customers: ov.customers };
    void blk;
  }

  function ymdUtc(offsetDays) {
    const t = new Date(); const d = new Date(Date.UTC(t.getUTCFullYear(), t.getUTCMonth(), t.getUTCDate() + offsetDays));
    return d.getUTCFullYear() + '-' + p2(d.getUTCMonth() + 1) + '-' + p2(d.getUTCDate());
  }

  async function loadDetail(ref) {
    if (!ref || live.detail[ref] === 'loading') return;
    live.detail[ref] = 'loading';
    try {
      const d = await get('/accounts/' + encodeURIComponent(ref));
      live.detail[ref] = d;
      X.adjustments.splice(0, X.adjustments.length, ...((d.adjustments || []).map((x, i) => ({ adj_id: 'adj_' + i, account_ref: ref, delta_seconds: x.delta_seconds, source: x.source, reason: x.reason || '', by: x.actor_email || '', at: fDMHM(x.at) }))));
    } catch (e) { live.detail[ref] = { error: e.status || 'network' }; }
    R.rerender();
  }

  /* ---------- Man hinh doi sang "chua co o M2" ---------- */
  function notYet(title, code, why) {
    return { code, title, body: '<div class="st st-empty"><svg class="ic" aria-hidden="true" viewBox="0 0 24 24"><use href="#i-info"/></svg><div><p class="st-t">Chưa có ở mốc này</p><p class="st-h">' + esc(why) + '</p></div></div>' };
  }
  const SC = R.H.SCREENS;
  ['doanh-thu', 'gia-kich-ban'].forEach((k) => {
    const orig = SC[k]; const code = orig ? orig().code : 'AD';
    SC[k] = function () {
      return notYet(R.H.TITLE[k] || k, code, 'Doanh thu và giá kịch bản thuộc mốc M5 (cần bảng ghi doanh thu và quyền owner). Mốc M2 chỉ đọc, nên giao diện không hiện số doanh thu nào, kể cả số mẫu.');
    };
  });

  // Chi tiet tai khoan: thay bang thiet bi va lich su lease THAT sau khi ve.
  const origDetail = SC['tai-khoan'];
  SC['tai-khoan'] = function (ref) {
    const sc = origDetail(ref);
    if (!ref) return sc;
    const d = live.detail[ref];
    if (!d) { setTimeout(() => loadDetail(ref), 0); return sc; }
    const prev = sc.after;
    sc.after = function (app) {
      if (prev) prev(app);
      if (d === 'loading' || d.error || d.status === 'deleted') return;
      const cards = app.querySelectorAll('main section.grid article.card');
      const table = (cap, cols, rows) => '<div class="tscroll" tabindex="0" role="region" aria-label="' + esc(cap) + '"><table class="t"><caption class="sr">' + esc(cap) + '</caption><thead><tr>' + cols.map((c) => '<th scope="col">' + esc(c) + '</th>').join('') + '</tr></thead><tbody>' + (rows.length ? rows.join('') : '<tr><td colspan="' + cols.length + '">Chưa có dữ liệu</td></tr>') + '</tbody></table></div>';
      if (cards[0]) {
        cards[0].innerHTML = '<h2>Thiết bị và phiên</h2>' + table('Thiết bị của tài khoản ' + ref, ['Mã thiết bị', 'Tên', 'Thấy lần cuối', 'Phiên'],
          (d.devices || []).map((x) => '<tr><td class="mono">' + esc(x.device_ref) + '</td><td>' + esc(x.name) + '</td><td class="mono">' + esc(fDMHM(x.last_seen_at)) + '</td><td>' + (x.revoked ? 'đã thu hồi' : 'còn hiệu lực') + '</td></tr>')) +
          '<p class="mut sm">Phiên đăng nhập đang hiệu lực: ' + R.n(d.sessions_active) + (d.sessions_expire_at ? ', hết hạn gần nhất ' + esc(fDMHM(d.sessions_expire_at)) : '') + '.</p>';
      }
      if (cards[1]) {
        cards[1].innerHTML = '<h2>Lịch sử lease 90 ngày</h2>' + table('Lịch sử lease', ['Lease', 'Bắt đầu', 'Giây', 'Nguồn giây', 'Kết thúc'],
          (d.leases || []).map((x) => '<tr><td class="mono">' + esc(x.lease_id) + '</td><td class="mono">' + esc(fDMHM(x.started_at)) + '</td><td class="num">' + R.n(x.seconds) + '</td><td>' + esc(SRC[x.seconds_source] || 'chưa đo được') + '</td><td>' + esc(x.end_reason || (x.ended_at ? '' : 'đang chạy')) + '</td></tr>'));
      }
    };
    return sc;
  };

  /* ---------- Chan thao tac ghi, vo hieu thanh bar mock ---------- */
  const READ_OK = ['nk.tz', 'retry'];
  Object.keys(R.A).forEach((k) => {
    if (READ_OK.indexOf(k) >= 0) return;
    R.A[k] = function () { R.toast('Thao tác ghi chưa mở ở mốc M2 (giao diện chỉ đọc). Việc này làm ở các mốc sau.'); };
  });
  R.A['login.go'] = function () { location.href = API + '/auth/google/start'; };

  /* ---------- Ve lai co sua nhan MO PHONG -> THAT ---------- */
  function polish() {
    const app = document.getElementById('app'); if (!app) return;
    app.querySelectorAll('.tag.mo').forEach((t) => { t.textContent = 'DỮ LIỆU THẬT'; t.classList.remove('mo'); });
    app.querySelectorAll('.tz').forEach((t) => { t.textContent = t.textContent.replace(', mô phỏng)', ')'); });
    app.querySelectorAll('.strip li').forEach((li) => { const sl = li.querySelector('.sl'); if (sl && sl.textContent === 'Cập nhật') { const v = li.querySelector('.sv'); if (v) v.textContent = fDMHM(new Date().toISOString()) + ' (UTC+2)'; } });
    const walker = document.createTreeWalker(app, NodeFilter.SHOW_TEXT); let tn;
    while ((tn = walker.nextNode())) { if (/mô phỏng/i.test(tn.nodeValue)) tn.nodeValue = tn.nodeValue.replace(/, mô phỏng\)/g, ')').replace(/ \(mô phỏng\)/g, ''); }
    document.title = document.title.replace(' (mockup, MÔ PHỎNG)', '').replace('Sayboth Ops v3a', 'Sayboth Ops');
    app.querySelectorAll('.env').forEach((e) => { e.textContent = 'OPS'; });
    if (live.notMeasured.length && !document.getElementById('nm-note') && R.route() === 'tong-quan') {
      const main = document.getElementById('main');
      if (main) main.insertAdjacentHTML('beforeend', '<p id="nm-note" class="mut sm">Chưa đo được ở máy chủ (hiện n/a, không phải 0): ' + live.notMeasured.map((x) => '<code>' + esc(x) + '</code>').join(', ') + '.</p>');
    }
  }

  /* ---------- Khoi dong ---------- */
  document.getElementById('mockhost').style.display = 'none';
  let busy = false;
  async function refresh(first) {
    if (busy) return; busy = true;
    try {
      if (!live.me) {
        try { live.me = await get('/me'); } catch (e) {
          if (e.status === 401) { S.state = 'ok'; S.login = 'default'; if (R.route() !== 'dang-nhap') location.hash = '#/dang-nhap'; R.rerender(); return; }
          throw e;
        }
      }
      S.role = live.me.role;
      if (R.route() === 'dang-nhap') { location.hash = '#/tong-quan'; }
      await loadAll();
      live.ready = true; live.error = null; S.state = 'ok';
    } catch (e) {
      live.error = e; S.state = e.status === 401 ? 'ok' : 'error';
      if (e.status === 401) { live.me = null; location.hash = '#/dang-nhap'; }
    } finally { busy = false; }
    if (first || true) R.rerender();
  }

  const baseRender = R.H.render;
  R.H.render = function (route) { baseRender(route); polish(); };
  S.state = 'loading';
  R.bind(R.H.render);
  window.addEventListener('hashchange', () => { if (live.me && route() !== 'dang-nhap') refresh(false); });
  function route() { return R.route(); }
  refresh(true);
})();
