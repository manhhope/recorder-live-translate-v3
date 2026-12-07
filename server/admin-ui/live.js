/*
  live.js - noi bo thiet ke v3a (mock) voi API quan tri o cong 8788 (M2 doc, M3 ghi).
  Nap SAU data.js, core.js, render.js, screens-a.js, screens-b.js, screens-c.js; thay boot.js.
  Cach lam: giu nguyen HTML/CSS/JS cua thiet ke, chi DO DAY lai cac kho du lieu mock (D, X, TODAY, SERIES, ...) bang du lieu that
  tu /admin/api/v1/*, roi ve lai. Thao tac GHI cua M3 goi API that kem X-CSRF-Token; cac thao tac thuoc M4/M5 van chi hien thong bao.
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


  // Thao tac GHI (M3): moi yeu cau mang X-CSRF-Token lay tu /me. May chu chan neu thieu hoac sai (403 csrf_invalid).
  async function send(method, path, body) {
    const headers = { accept: 'application/json', 'content-type': 'application/json' };
    if (live.me && live.me.csrf_token) headers['x-csrf-token'] = live.me.csrf_token;
    const r = await fetch(API + path, { method, credentials: 'same-origin', headers, body: body == null ? '{}' : JSON.stringify(body) });
    const ctype = r.headers.get('content-type') || '';
    if (!r.ok) {
      let b = null; try { b = await r.json(); } catch (e) { b = null; }
      const err = new Error('http ' + r.status); err.status = r.status; err.body = b; throw err;
    }
    return ctype.indexOf('application/json') >= 0 ? r.json() : r;
  }
  const ERR = {
    csrf_invalid: 'Phiên làm việc đã đổi, hãy tải lại trang rồi thử lại.',
    forbidden_role: 'Vai hiện tại không có quyền làm việc này.',
    reason_required: 'Cần nhập lý do (từ 5 ký tự).',
    confirm_phrase_mismatch: 'Cụm từ xác nhận chưa đúng.',
    quota_above_admin_limit: 'Vượt giới hạn của admin (tối đa gấp đôi mặc định). Nhờ owner đặt.',
    version_conflict: 'Cấu hình vừa bị người khác đổi. Đã tải lại, hãy kiểm tra rồi thử lại.',
    not_found: 'Không tìm thấy đối tượng (có thể vừa bị xóa).',
    already_paused: 'Dịch vụ đang dừng ở mức cao hơn. Mở lại trước rồi đặt mức mới.',
    budget_cap_reached: 'Chi vẫn từ 100% trần. Nâng trần trước khi mở lại.',
    flag_active: 'Tệp cờ khẩn cấp ở máy chủ còn bật; gỡ tệp đó trước.',
    blocked_by_environment: 'blocked_v1 đang bị ép bật bởi biến môi trường hoặc tệp cờ; đổi ở máy chủ trước.',
    cannot_remove_self: 'Không tự gỡ chính mình khỏi allowlist.',
    would_empty_allowlist: 'Không thể gỡ email cuối cùng: danh sách sẽ trống.',
    rate_limited: 'Thao tác quá nhanh, chờ một lát rồi thử lại.',
  };
  function explain(e) {
    const b = e && e.body; const code = b && b.error;
    if (code === 'quota_above_admin_limit' && b.limit != null) return ERR[code] + ' (' + b.field + ': tối đa ' + R.n(b.limit) + ').';
    if (code === 'forbidden_role' && b.detail === 'budget_pause_owner_only') return 'Dừng do chạm trần chi: chỉ owner mở lại được.';
    if (code && ERR[code]) return ERR[code];
    if (b && b.message) return b.message + (code ? ' (' + code + ')' : '');
    return e && e.status ? 'Máy chủ trả lỗi ' + e.status + '.' : 'Không gọi được máy chủ.';
  }
  // Chay mot thao tac ghi: thanh cong thi tai lai du lieu that va bao ket qua; that bai thi bao ro ma loi, khong doi gi o giao dien.
  async function act(fn, okMsg) {
    try {
      const res = await fn();
      live.detail = {};
      try { await loadAll(); } catch (e) { /* so lieu se duoc tai lai o lan sau */ }
      R.rerender('h1');
      R.toast(typeof okMsg === 'function' ? okMsg(res) : okMsg);
    } catch (e) {
      if (e && e.body && e.body.error === 'version_conflict') { try { await loadAll(); R.rerender(); } catch (x) { /* giu nguyen */ } }
      R.toast(explain(e));
    }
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
      live.budgetVersion = bud.version;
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

  /* ---------- Thao tac ghi: nen hop thoai xac nhan cua thiet ke, doi phan xu ly sang API that ---------- */
  // Giu nguyen hop thoai cua thiet ke (cum tu xac nhan, ly do, truong nhap) va chi thay noi dung xu ly khi bam xac nhan.
  // `tweak(cfg)` sua cau hinh hop thoai (them truong, doi lua chon); `handler(values, ds)` goi API.
  const REAL = {};
  function realAction(name, tweak, handler) {
    const orig = R.A[name]; REAL[name] = true;
    R.A[name] = function (ds, el) {
      const open = R.openDialog;
      R.openDialog = function (cfg, inv) {
        R.openDialog = open;
        if (tweak) tweak(cfg, ds);
        cfg.onConfirm = function (v) { handler(v, ds); };
        open(cfg, inv);
      };
      try { orig(ds, el); } finally { R.openDialog = open; }
    };
  }
  const ref = (x) => encodeURIComponent(x);
  const money = (v) => { const t = String(v).trim().replace(/\s/g, ''); return t.indexOf(',') >= 0 ? t.replace(/\./g, '').replace(',', '.') : t; };
  const noteFor = (v) => (v['f-n'] ? { note: v['f-n'].trim() } : {});

  realAction('lease.terminate', (cfg) => {
    cfg.fields = [
      { id: 'f-why', type: 'select', label: 'Lý do', field: 'reason_code', req: 'Chọn lý do', options: [['abuse', 'Nghi ngờ lạm dụng'], ['cost', 'Chi phí tăng bất thường'], ['support', 'Hỗ trợ khách'], ['other', 'Khác (cần ghi chú)']] },
      { id: 'f-n', type: 'textarea', label: 'Ghi chú (bắt buộc nếu chọn Khác)', field: 'note' }];
    cfg.fields[1].validate = (v, get) => (get('f-why') === 'other' && v.trim().length < 5 ? 'Nhập ghi chú từ 5 ký tự' : '');
  }, (v, ds) => act(() => send('POST', '/leases/' + ref(ds.id) + '/terminate', Object.assign({ reason_code: v['f-why'] }, noteFor(v))),
    (r) => (r && r.result === 'noop' ? 'Lease đã kết thúc từ trước. ' : 'Đã ngắt lease ở máy chủ. ') + (r && r.note ? r.note + '.' : '')));

  realAction('account.lock', null, (v, ds) => {
    const a = D.accounts.find((x) => x.account_ref === ds.id); const lock = !a || a.status !== 'locked';
    const body = lock ? { reason: v['f-r'].trim(), revoke_sessions: !!v['f-s'], end_leases: !!v['f-l'] } : { reason: v['f-r'].trim() };
    return act(() => send('POST', '/accounts/' + ref(ds.id) + (lock ? '/lock' : '/unlock'), body),
      (r) => (r && r.result === 'noop' ? 'Không đổi: tài khoản đã ở trạng thái này.' : lock ? 'Đã khóa ' + ds.id + ' (phiên thu hồi: ' + R.n(r.sessions_revoked) + ', lease ngắt: ' + R.n(r.leases_ended) + ').' : 'Đã mở khóa ' + ds.id + '. Phiên đã thu hồi không tự khôi phục.'));
  });

  realAction('session.revoke', null, (v, ds) => act(() => send('POST', '/accounts/' + ref(ds.id) + '/sessions/revoke',
    ds.dev ? { scope: 'device', device_ref: ds.dev, reason: v['f-r'].trim() } : { scope: 'account', reason: v['f-r'].trim() }),
  (r) => 'Đã thu hồi ' + R.n(r.sessions_revoked) + ' phiên.'));

  realAction('sessions.revoke_all', (cfg) => {
    cfg.fields.push({ id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 });
  }, (v) => act(() => send('POST', '/sessions/revoke-all', { reason: v['f-r'].trim(), confirm_phrase: v['f-p'].trim() }), (r) => 'Đã thu hồi ' + R.n(r.sessions_revoked) + ' phiên. Mọi người phải đăng nhập lại.'));

  realAction('pause.12', null, (v) => act(() => send('POST', '/service/pause', { level: +v['f-l'], reason: v['f-r'].trim() }), (r) => (r && r.result === 'noop' ? 'Không đổi: đã ở mức này.' : 'Đã bật dừng mức ' + v['f-l'] + '. Lease đang chạy không bị cắt.')));
  realAction('pause.3', null, (v) => act(() => send('POST', '/service/pause', { level: 3, reason: v['f-r'].trim(), confirm_phrase: v['f-p'].trim() }), (r) => 'Đã dừng mức 3: ngắt ' + R.n(r.leases_ended) + ' lease ở máy chủ. Luồng Soniox đã cấp tự hết hạn tối đa khoảng 61 phút.'));
  realAction('resume', null, (v) => act(() => send('POST', '/service/resume', { reason: v['f-r'].trim() }), (r) => (r && r.result === 'noop' ? 'Dịch vụ không đang dừng.' : 'Đã mở lại dịch vụ.')));

  realAction('budget.edit', null, (v) => {
    const body = { budget_day_usd: money(v['f-d']), budget_month_usd: money(v['f-m']), expected_version: live.budgetVersion, reason: v['f-r'].trim() };
    const put = async () => {
      try { return await send('PUT', '/budget', body); } catch (e) {
        // Tran moi se chan dich vu ngay: may chu doi them cum tu CHAN NGAY.
        if (e.body && e.body.error === 'confirm_phrase_mismatch' && !body.confirm_phrase) {
          return new Promise((resolve, reject) => {
            R.openDialog({
              title: 'Trần mới chặn dịch vụ ngay', tone: 'danger', icon: 'alert',
              body: '<p>Chi hiện tại đã chạm trần mới (hoặc trần bằng 0), nên lease mới bị chặn ngay khi lưu. Phiên đang chạy không bị cắt và chỉ owner mở lại được.</p>',
              fields: [{ id: 'f-p', type: 'phrase', label: 'Gõ cụm từ xác nhận', req: 'Gõ đúng CHẶN NGAY', phrase: 'CHẶN NGAY' }],
              confirm: 'Lưu và chặn ngay',
              onConfirm(w) { body.confirm_phrase = w['f-p'].trim(); send('PUT', '/budget', body).then(resolve, reject); },
            }, null);
          });
        }
        throw e;
      }
    };
    return act(put, 'Đã lưu trần chi (phiên bản ' + (live.budgetVersion + 1) + ').');
  });

  realAction('blocked.on', null, (v) => act(() => send('POST', '/blocked-v1/enable', { reason: v['f-r'].trim() }), (r) => (r && r.result === 'noop' ? 'blocked_v1 đã bật từ trước.' : 'Đã bật blocked_v1.')));
  realAction('blocked.off', null, (v) => act(() => send('POST', '/blocked-v1/disable', { reason: v['f-r'].trim(), confirm_phrase: v['f-p'].trim(), soniox_consent_ref: v['f-c'].trim() }), (r) => (r && r.effective === false ? 'Đã tắt blocked_v1.' : 'blocked_v1 vẫn bật do cấu hình máy chủ.')));

  realAction('allow.add', null, (v) => act(() => send('POST', '/allowlist', { email: v['f-e'].trim() }), (r) => (r && r.result === 'noop' ? 'Email đã có trong allowlist.' : 'Đã thêm ' + v['f-e'].trim().toLowerCase() + '.')));
  realAction('allow.remove', (cfg) => { cfg.fields = cfg.fields.filter((f) => f.id !== 'f-s'); cfg.body += '<p class="mut sm">Gỡ thì phiên đang mở và lease đang chạy của email này bị thu hồi luôn.</p>'; },
    (v, ds) => act(() => send('POST', '/allowlist/remove', { email: ds.id, reason: v['f-r'].trim() }), (r) => 'Đã gỡ ' + ds.id + ' (phiên thu hồi: ' + R.n(r.sessions_revoked) + ', lease ngắt: ' + R.n(r.leases_ended) + ').'));

  const dmy = (t) => { const m = /^(\d{2})\/(\d{2})\/(\d{4})$/.exec(String(t).trim()); return m ? m[3] + '-' + m[2] + '-' + m[1] + 'T23:59:59Z' : null; };
  realAction('quota.override', null, (v, ds) => {
    const body = { reason: v['f-r'].trim() }; const d = String(v['f-d']).trim(), m = String(v['f-m']).trim(), x = dmy(v['f-x']);
    if (d) body.cap_day_seconds = parseInt(d.replace(/\D/g, ''), 10);
    if (m) body.cap_month_seconds = parseInt(m.replace(/\D/g, ''), 10);
    if (x) body.expires_at = x;
    if (d === '' && m === '') { R.toast('Nhập hạn ngày hoặc hạn tháng.'); return Promise.resolve(); }
    return act(() => send('PUT', '/accounts/' + ref(ds.id) + '/quota-override', body), (r) => 'Đã lưu hạn mức riêng cho ' + ds.id + (r && r.override && r.override.raised ? ' (vượt 2 lần mặc định, ghi nhận owner).' : '.'));
  });
  realAction('quota.clear', null, (v, ds) => act(() => send('DELETE', '/accounts/' + ref(ds.id) + '/quota-override', { reason: v['f-r'].trim() }), (r) => (r && r.result === 'noop' ? 'Không có hạn riêng để xóa.' : 'Đã xóa hạn mức riêng.')));

  // Xuat nhat ky: goi API roi tai tep CSV ve may. Viec xuat tu ghi mot dong audit.export o may chu.
  realAction('audit.export', (cfg) => { cfg.body = '<p>Xuất toàn bộ nhật ký kiểm toán ra tệp CSV. Tệp không chứa secret hay token (chúng không bao giờ được lưu). <b>Việc xuất tự ghi vào nhật ký</b> với mã <code>audit.export</code>.</p>'; },
    () => act(async () => {
      const r = await send('POST', '/audit/export', { format: 'csv', filters: {} });
      const blob = await r.blob(); const a = document.createElement('a');
      a.href = URL.createObjectURL(blob); a.download = 'audit.csv'; document.body.appendChild(a); a.click(); a.remove();
      setTimeout(() => URL.revokeObjectURL(a.href), 1000);
      return { rows: 0 };
    }, 'Đã tạo audit.csv. Dòng audit.export đã vào nhật ký.'));

  // Phan con lai (canh bao, hat nhan hang muc, phien ban, tinh nang, doanh thu, don gia, dieu chinh gio) thuoc M4/M5: chi bao.
  const READ_OK = ['nk.tz', 'retry'];
  Object.keys(R.A).forEach((k) => {
    if (READ_OK.indexOf(k) >= 0 || REAL[k]) return;
    R.A[k] = function () { R.toast('Thao tác này chưa mở (thuộc mốc M4 hoặc M5). M3 chỉ mở: ngắt lease, khóa tài khoản, thu hồi phiên, dừng và mở lại, trần chi, allowlist, blocked_v1, hạn mức riêng, xuất nhật ký.'); };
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
