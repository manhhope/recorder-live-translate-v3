/*
  live.js - noi bo thiet ke v3a (mock) voi API quan tri o cong 8788 (M2 doc, M3 ghi).
  Nap SAU data.js, core.js, render.js, screens-a.js, screens-b.js, screens-c.js; thay boot.js.
  Cach lam: giu nguyen HTML/CSS/JS cua thiet ke, chi DO DAY lai cac kho du lieu mock (D, X, TODAY, SERIES, ...) bang du lieu that
  tu /admin/api/v1/*, roi ve lai. Moi thao tac GHI (M3 va M8) goi API that kem X-CSRF-Token; vai viewer khong thay nut ghi.
  Du lieu thieu nguon do (chua co o may chu) la null, khong bao gio 0.
*/
(function () {
  'use strict';
  const R = RLT, X = R.X, D = R.D, S = R.S, TODAY = R.TODAY, SEED = R.SEED, SERIES = R.SERIES, esc = R.esc;
  const API = '/admin/api/v1';
  const live = { me: null, detail: {}, notMeasured: [], error: null, ready: false, audit: { total: 0, page: 1, size: 50, actors: {}, error: null }, fails: { total: 0, hourly: [], error: null } };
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
    invalid_field: 'Giá trị nhập chưa hợp lệ.',
    invalid_origin: 'Yêu cầu bị chặn vì nguồn gửi không khớp địa chỉ dashboard. Mở lại dashboard từ địa chỉ chính thức.',
    account_deleted: 'Tài khoản đã bị xóa, không thao tác được.',
    no_quota_cycle: 'Tài khoản chưa có chu kỳ hạn mức để điều chỉnh.',
    rule_always_on: 'Luật R-19 là luật an toàn cố định: luôn bật, luôn mức Khẩn.',
    snooze_too_long: 'Chỉ được tạm im lặng tối đa 24 giờ.',
    too_many_recipients: 'Đã đủ số người nhận tối đa. Gỡ bớt trước khi thêm.',
    recipient_inactive: 'Người nhận này đang tắt.',
    test_pending: 'Đang có một tin thử chưa xong cho người nhận này.',
    test_rate_limited: 'Gửi thử quá nhiều lần trong một giờ, chờ rồi thử lại.',
    entry_is_void: 'Dòng này đã là bút toán đảo, không hủy được nữa.',
    entry_already_voided: 'Khoản này đã được hủy từ trước.',
    app_update_required: 'Bản app quá cũ: cần cập nhật trước khi dùng.',
    unauthorized: 'Phiên đăng nhập đã hết, hãy tải lại trang để đăng nhập lại.',
  };
  function explain(e) {
    const b = e && e.body; const code = b && b.error;
    if (code === 'quota_above_admin_limit' && b.limit != null) return ERR[code] + ' (' + b.field + ': tối đa ' + R.n(b.limit) + ').';
    if (code === 'forbidden_role' && b.detail === 'budget_pause_owner_only') return 'Dừng do chạm trần chi: chỉ owner mở lại được.';
    if (code && ERR[code]) return ERR[code] + (code === 'invalid_field' && b.field ? ' (trường ' + b.field + (b.message ? ': ' + b.message : '') + ')' : '');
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
    live.rulesRaw = {}; (r ? r.items : []).forEach((x) => { live.rulesRaw[x.rule_code] = x; });
  }

  function fillRecipients(rc, st) {
    const act = (rc ? rc.items : []).filter((x) => x.active !== false);
    live.rcpRaw = act;
    const items = act.map((x) => ({
      recipient_name: x.display_name, channel: x.channel === 'zalo' || x.channel === 'zalo_via_javis' ? 'Zalo qua Javis' : x.channel === 'email' ? 'Email' : x.channel, address: x.address, min_level: x.min_level,
    }));
    R.RECIPIENTS.splice(0, R.RECIPIENTS.length, ...items);
    X.recipients = items.map((r) => Object.assign({}, r));
    X.tests = live.tests || (live.tests = {});
    live.settings = st || null;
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
    live.audit.total = a ? a.total : 0; live.audit.page = a ? a.page : 1; live.audit.size = a ? a.page_size : 50;
    rows.forEach((r) => { if (r.actor_email) live.audit.actors[r.actor_email] = true; });
    void codes;
  }

  // Bo loc cua man nhat ky (M9, AC-AD16.1): loc va phan trang o MAY CHU, khong cat bot du lieu o trinh duyet.
  function auditQs(F) {
    const q = []; const add = (k, v) => { if (v) q.push(k + '=' + encodeURIComponent(v)); };
    add('actor', F.actor); add('action', F.code); add('result', F.res); add('from', F.from); add('to', F.to); add('q', (F.q || '').trim());
    return q;
  }
  live.auditFilters = (F) => { const f = {}; const set = (k, v) => { if (v) f[k] = v; }; set('actor', F.actor); set('action', F.code); set('result', F.res); set('from', F.from); set('to', F.to); set('q', (F.q || '').trim()); return f; };
  live.queryAudit = async function (F, page) {
    const qs = auditQs(F).concat(['page=' + (page || 1), 'page_size=50']);
    try { fillAudit(await get('/audit?' + qs.join('&'))); live.audit.error = null; } catch (e) { live.audit.error = e.status === 400 ? 'Bộ lọc chưa hợp lệ (ví dụ ngày sai định dạng).' : 'Không tải được nhật ký, thử lại.'; }
    R.rerender();
  };

  function fillFailures(f, h) {
    const rows = (f ? f.items : []).map((x) => ({ occurred_at: fISOLocal(x.last_at), source: x.place, error_code: x.code, email: x.email, client_origin: x.source || 'không rõ, sau proxy', count: x.count }));
    SEED.FAILED.splice(0, SEED.FAILED.length, ...rows);
    live.fails.total = f ? f.total : 0;
    if (h) live.fails.hourly = h.items || [];
  }
  // Bo loc man dang nhap that bai (M9, AC-AD17): loc theo ma loi va noi xay ra o MAY CHU, khong cat bot 100 dong dau o trinh duyet.
  const failQs = (F) => ['page_size=100'].concat(F.src ? ['place=' + encodeURIComponent(F.src)] : [], F.code ? ['code=' + encodeURIComponent(F.code)] : []).join('&');
  // AC-AD14.7: loc "tu 80% han muc" o MAY CHU (khong chi 100 dong da tai).
  live.f80 = false;
  live.queryAccounts = async function (on) {
    live.f80 = !!on;
    try {
      const acc = await get('/accounts?page_size=100&sort=created_at&dir=desc' + (on ? '&used_ge_pct=80' : ''));
      const del = on ? null : await soft('/accounts?status=deleted&page_size=100');
      fillAccounts(acc, del); live.accountsTotal = acc.total;
    } catch (e) { R.toast('Không tải được danh sách, thử lại.'); }
    R.rerender();
  };
  live.queryFailures = async function (F) {
    try { fillFailures(await get('/auth-failures?' + failQs(F))); live.fails.error = null; } catch (e) { live.fails.error = 'Không tải được danh sách, thử lại.'; }
    R.rerender();
  };

  function fillTrend(usage35, priceHigh) {
    // Chuoi ngay UTC lien tuc, ngay khong co lease = 0 giay that (khong phai thieu so lieu).
    const map = {};
    ((usage35 && usage35.rows) || []).forEach((r) => { map[r.key] = r.seconds; });
    const today = new Date(); const base = Date.UTC(today.getUTCFullYear(), today.getUTCMonth(), today.getUTCDate());
    const days = []; for (let i = 34; i >= 0; i--) days.push(new Date(base - i * 86400000));
    const key = (d) => d.getUTCFullYear() + '-' + p2(d.getUTCMonth() + 1) + '-' + p2(d.getUTCDate());
    const lab = (d) => p2(d.getUTCDate()) + '/' + p2(d.getUTCMonth() + 1);
    // AD22.2/AD22.4: ngay truoc ngay co du lieu dau tien de TRONG (null), khong dien 0.
    const firstKey = ((usage35 && usage35.rows) || []).length ? usage35.rows[0].key : null;
    const used = days.map((d) => (firstKey && key(d) < firstKey ? null : (map[key(d)] != null ? map[key(d)] : 0)));
    const cost = used.map((s) => (s === null ? null : Math.round((s / 3600) * priceHigh * 100) / 100));
    const nulls = days.map(() => null);
    const T = SEED.TREND;
    T.labels.splice(0, T.labels.length, ...days.map(lab));
    const rows = (usage35 && usage35.rows) || [];
    T.first_idx = firstKey ? Math.max(0, days.findIndex((d) => key(d) >= firstKey)) : 35;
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

  function fillRevenue(cfg, ent, mon) {
    const r = X.rev;
    r.price_usd = cfg && cfg.plan_price_micro_usd_per_month != null ? cfg.plan_price_micro_usd_per_month / 1e6 : null;
    r.version = cfg ? cfg.version : 0; r.updated_at = cfg && cfg.updated_at ? fDMHM(cfg.updated_at) : ''; r.updated_by = (cfg && cfg.updated_by) || ''; r.conflict = false;
    const items = ent ? ent.items.slice().sort((a, b) => (a.created_at < b.created_at ? -1 : a.created_at > b.created_at ? 1 : 0)) : [];
    r.entries = items.map((e) => ({ id: e.entry_id, kind: e.kind, usd: e.amount_micro_usd / 1e6, day: String(e.recorded_for).split('-').reverse().join('/'),
      account_ref: e.account_ref || '', note: e.note || '', reason: e.reason || '', by: e.actor_email || '', at: fDMHM(e.created_at), voids: e.voids_entry_id || null }));
    r.net = ent && ent.totals ? ent.totals.net_micro_usd / 1e6 : null;
    r.redacted = !!(ent && ent.redacted);
    live.revMonth = mon;
  }

  // AC-AD23.7: so lieu phan tich giu computed_at cua may chu; tai that bai thi giu so cu (anAt khong doi) de giao dien bao "du lieu cu" sau 120 giay.
  async function loadAnalytics() {
    try { const a = await soft('/analytics/summary?keys=seconds_eff,cost_micro_usd,accounts_deleted'); if (a) { live.an = a; live.anAt = Date.now(); } } catch (e) { /* giu so cu */ }
  }

  async function loadAll() {
    const role = (live.me && live.me.role) || S.role;
    const [ov, bud, svc, qd, acc, accDel, ls, rules, rcp, rst, al, vers, feats, blk, health, usage35, audit, fails, failsH] = await Promise.all([
      get('/overview'), soft('/budget'), soft('/service'), soft('/config/quota-defaults'), get('/accounts?page_size=100&sort=created_at&dir=desc'), soft('/accounts?status=deleted&page_size=100'),
      get('/leases?state=active&page_size=100'), soft('/alerts/rules'), soft('/alerts/recipients'), soft('/alerts/settings'), soft('/allowlist'), soft('/app-versions'), soft('/features'), soft('/blocked-v1'), soft('/health'),
      get('/usage?by=day&from=' + ymdUtc(-34) + '&to=' + ymdUtc(0)), ...(role === 'viewer' ? [null, null, null] : [soft('/audit?' + auditQs((S.ui && S.ui.nk) || {}).concat(['page=' + live.audit.page, 'page_size=50']).join('&')), soft('/auth-failures?' + failQs((S.ui && S.ui.fl) || {})), soft('/auth-failures/hourly')]),
    ]);
    // So lieu tong quan
    const hi = (o) => (o && o.high != null ? o.high : null);
    TODAY.used = ov.usage_today_seconds; TODAY.month_used = ov.usage_month_seconds;
    TODAY.cost = hi(ov.est_cost_today_usd); TODAY.month_cost = hi(ov.est_cost_month_usd);
    TODAY.lease_streams_active = ov.leases_active; TODAY.lease_cap = ov.leases_capacity;
    TODAY.capacity_full_24h = typeof ov.capacity_full_24h === 'number' ? ov.capacity_full_24h : null;
    D.pause.level = ov.service ? ov.service.level : 0; D.pause.reason = (ov.service && ov.service.source) || '';
    X.blocked_v1 = !!(ov.blocked_v1 && ov.blocked_v1.effective);
    X.env_block = !!(ov.blocked_v1 && ov.blocked_v1.env);
    X.backend = ov.backend === 'real' ? 'real' : 'simulated';
    live.overview = ov; live.health = health; live.healthAt = Date.now();
    try { live.events = await soft('/alerts/events?active=true&page_size=50'); } catch (e) { live.events = live.events || null; }
    await loadAnalytics();
    live.notMeasured = (health && health.not_measured) || [];
    if (bud) {
      live.budgetVersion = bud.version;
      D.budget.budget_day_usd = bud.day_usd; D.budget.budget_month_usd = bud.month_usd;
      D.budget.price_low_usd_per_hour = bud.pricing.low_usd_per_hour; D.budget.price_high_usd_per_hour = bud.pricing.high_usd_per_hour;
      D.budget.balance = bud.balance_note ? { usd: bud.balance_note.usd, noted_at: fDMHM(bud.balance_note.noted_at), est_remaining_usd: bud.balance_note.est_remaining_usd } : null;
    } else if (ov.budget) { D.budget.budget_day_usd = ov.budget.day_usd; D.budget.budget_month_usd = ov.budget.month_usd; }
    live.noQuota = !qd; // AD10.5: khong doc duoc han muc mac dinh (F9) thi giao dien ghi "chua co han muc", khong dung tran gia cua du lieu mau
    if (qd) live.quotaVersion = qd.version;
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
      if (q && q.override) { const o = q.override; const a = D.accounts.find((x) => x.account_ref === refs[i]); ovs.push({ account_ref: refs[i], email: a ? a.email : '', cap_day_seconds: o.cap_day_seconds, cap_month_seconds: o.cap_month_seconds, expires_at: o.expires_at ? fDMY(o.expires_at) : '', set_by: o.set_by_role || '', set_at: fDMHM(o.updated_at), reason: o.reason || '' }); }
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
    // Doanh thu (M5): chi owner va admin doc duoc; viewer khong goi, khong co so mau lot vao.
    if (role === 'viewer') fillRevenue(null, null, null);
    else {
      const [rcfg, rent, rmon] = await Promise.all([soft('/config/revenue').catch(() => null), soft('/revenue-entries?page_size=100').catch(() => null), soft('/analytics/revenue').catch(() => null)]);
      fillRevenue(rcfg, rent, rmon);
    }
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

  const SC = R.H.SCREENS;
  // Doanh thu va bien loi nhuan (R102): so that tu may chu, moi so danh nhan ƯỚC TÍNH hoac THỦ CÔNG. Viewer khong goi API nay.
  const PRE = {
    scenario_price_not_set: 'Chưa đặt giá kịch bản: owner đặt ở màn Giá kịch bản và thu tiền, doanh thu ước tính để trống đến lúc đó.',
    no_plan_snapshot_for_month: 'Chưa có số khách trả phí của tháng này nên chưa tính được doanh thu ước tính.',
    no_manual_entries: 'Chưa có khoản thu thủ công nào trong tháng.',
    cost_days_missing: 'Một số ngày trong tháng chưa có số chi, chi hiện là phần đã đo được.',
    simulated_data: 'Máy chủ đang dùng dữ liệu giả lập, không phải dữ liệu thật.',
  };
  SC['doanh-thu'] = function () {
    const H = R.H;
    if (!R.can('revenue.view')) return { code: 'AD-S16', body: H.gateBox({ why: 'role', title: 'Chỉ chủ và quản trị xem', hint: 'Vai viewer không thấy doanh thu và biên lợi nhuận. Nhờ owner hoặc admin.' }) };
    const m = live.revMonth;
    if (!m) return { code: 'AD-S16', body: '<div class="st st-error" role="alert"><div><p class="st-t">Không tải được doanh thu</p><p class="st-h">Máy chủ chưa trả số doanh thu. Tải lại trang sau ít phút.</p></div></div>' };
    const t = m.tiers, sc = t.scenario, man = t.manual, mg = m.margin, mu = (v) => R.usd(v / 1e6);
    const rng = (x) => (x ? mu(x.low_micro_usd) + ' đến ' + mu(x.high_micro_usd) : 'n/a');
    const pct = (b) => (b && b.state === 'ok' && b.pct_low != null ? ' (biên ' + R.n(b.pct_low, 0) + '% đến ' + R.n(b.pct_high, 0) + '%)' : '');
    const mgText = (b) => (b && b.state === 'ok' ? mu(b.low_micro_usd) + ' đến ' + mu(b.high_micro_usd) + pct(b) : 'n/a');
    const part = m.partial && m.partial.is_partial ? '<p class="mut sm">Tháng chưa trọn: ' + m.partial.days_elapsed + '/' + m.partial.days_in_month + ' ngày (giờ UTC).</p>' : '';
    const pre = (m.preconditions || []).map((c) => '<li>' + esc(PRE[c] || c) + '</li>').join('');
    const ok = '<div class="note est"><b>ƯỚC TÍNH, không phải doanh thu thật.</b> Doanh thu ước tính = khách trả phí × giá kịch bản mỗi tháng. Chi lấy khoảng đơn giá thấp đến cao. Chưa trừ phí thanh toán, thuế, hạ tầng, hỗ trợ.</div>' + part +
      '<section class="grid g3">' +
      '<article class="card"><h3>Doanh thu ước tính tháng ' + esc(m.month) + ' <span class="tag est">ƯỚC TÍNH</span></h3>' + (sc.available ? '<p class="big">' + mu(sc.revenue_micro_usd) + '</p><p class="mut sm">' + R.n(sc.plan_accounts) + ' khách trả phí × giá ' + mu(sc.plan_price_micro_usd_per_month) + ' mỗi tháng (cấu hình v' + sc.config_version + ').</p>' : '<p class="big mut">chưa tính được</p><p class="mut sm">Thẻ để trống, không tự điền.</p>') + '</article>' +
      '<article class="card"><h3>Thu thủ công đã nhập <span class="tag est">THỦ CÔNG, chưa đối soát</span></h3><p class="big">' + mu(man.net_micro_usd) + '</p><p class="mut sm">Thu ' + mu(man.receipts_micro_usd) + ', hoàn ' + mu(man.refunds_micro_usd) + ', ' + R.n(man.entries) + ' bút toán. Tách riêng, không cộng vào doanh thu ước tính. <a class="lk" href="#/gia-kich-ban">Xem sổ thu tiền</a></p></article>' +
      '<article class="card"><h3>Doanh thu thật</h3><p class="big mut">chưa có</p><p class="mut sm">Cần giai đoạn 3: cổng thanh toán, đối soát, hóa đơn, hoàn tiền, thuế.</p></article></section>' +
      '<section class="grid g3">' +
      '<article class="card"><h3>Chi ước tính tháng này <span class="tag est">ƯỚC TÍNH</span></h3><p class="big">' + rng(m.cost.total) + '</p><p class="mut sm">Đơn giá thấp đến cao, ước tính nội bộ, chưa đo thật.</p></article>' +
      '<article class="card"><h3>Chi của người dùng thử <span class="tag est">ƯỚC TÍNH</span></h3><p class="big">' + rng(m.cost.trial) + '</p><p class="mut sm">Chi cho tài khoản chưa trả phí, đã tính trong chi chung. Khách trả phí: ' + rng(m.cost.paying) + '.</p></article>' +
      '<article class="card"><h3>Biên lợi nhuận ước tính <span class="tag est">ƯỚC TÍNH</span></h3><p class="big">' + mgText(mg.scenario) + '</p><p class="mut sm">Theo giá kịch bản. Theo thu thủ công: ' + mgText(mg.manual) + '. Chưa tính phí thanh toán, thuế, hạ tầng, hỗ trợ.</p></article></section>' +
      (pre ? '<section class="card"><h2>Còn thiếu gì</h2><ul class="bul">' + pre + '</ul></section>' : '') +
      '<p class="mut sm">Số này tính ở máy chủ. Bảng theo từng người (owner) chưa có trên giao diện, API đã có.</p>';
    return { code: 'AD-S16', body: ok };
  };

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

  realAction('balance.edit', null, (v) => {
    const t = new Date(); const asOf = new Date(t.getTime() - 1000).toISOString().replace(/\.\d+Z$/, 'Z');
    return act(() => send('PUT', '/balance-note', Object.assign({ balance_usd: money(v['f-b']), as_of: asOf }, noteFor(v))), 'Đã lưu số dư Soniox nhập tay.');
  });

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

  // C4 (M10): dang xuat moi thiet bi (moi vai) va thu hoi moi phien QUAN TRI (chi owner). Hai nut nam o thanh dau trang (polish()).
  // Khong phai realAction vi khong co ban mo phong de nen; xong thi ve man dang nhap.
  const backToLogin = () => { live.me = null; live.ready = false; S.state = 'ok'; S.login = 'default'; location.hash = '#/dang-nhap'; R.rerender(); };
  R.A['dash.logout_all'] = function (ds, el) {
    R.openDialog({
      title: 'Đăng xuất mọi thiết bị', icon: 'back',
      body: '<p>Mọi phiên dashboard của riêng bạn (kể cả trên máy khác) bị thu hồi. Người khác không bị ảnh hưởng.</p>',
      fields: [], confirm: 'Đăng xuất mọi thiết bị',
      onConfirm() {
        send('POST', '/auth/logout-all', {}).then((r) => { backToLogin(); R.toast('Đã thu hồi ' + R.n(r.sessions_revoked) + ' phiên của bạn.'); }, (e) => R.toast(explain(e)));
      },
    }, el);
  };
  R.A['dash.revoke_all'] = function (ds, el) {
    R.openDialog({
      title: 'Thu hồi mọi phiên quản trị', tone: 'danger', icon: 'stop',
      body: '<p>Mọi quản trị viên (cả bạn) phải đăng nhập lại. Không đụng tới phiên của app người dùng. Dùng khi nghi lộ cookie phiên.</p>',
      fields: [
        { id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 },
        { id: 'f-p', type: 'phrase', label: 'Gõ cụm từ xác nhận', req: 'Gõ đúng THU HỒI PHIÊN QUẢN TRỊ', phrase: 'THU HỒI PHIÊN QUẢN TRỊ' }],
      confirm: 'Thu hồi mọi phiên quản trị',
      onConfirm(v) {
        send('POST', '/auth/dashboard-sessions/revoke-all', { reason: v['f-r'].trim(), confirm_phrase: v['f-p'].trim() })
          .then((r) => { backToLogin(); R.toast('Đã thu hồi ' + R.n(r.sessions_revoked) + ' phiên quản trị.'); }, (e) => R.toast(explain(e)));
      },
    }, el);
  };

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
  realAction('audit.export', (cfg) => { cfg.body = '<p>Xuất nhật ký kiểm toán theo bộ lọc đang chọn (không chọn gì thì xuất tất cả) ra tệp CSV. Tệp không chứa secret hay token (chúng không bao giờ được lưu). <b>Việc xuất tự ghi vào nhật ký</b> với mã <code>audit.export</code>.</p>'; },
    () => act(async () => {
      const r = await send('POST', '/audit/export', { format: 'csv', filters: live.auditFilters(S.ui.nk || {}) });
      const blob = await r.blob(); const a = document.createElement('a');
      a.href = URL.createObjectURL(blob); a.download = 'audit.csv'; document.body.appendChild(a); a.click(); a.remove();
      setTimeout(() => URL.revokeObjectURL(a.href), 1000);
      return { rows: 0 };
    }, 'Đã tạo audit.csv. Dòng audit.export đã vào nhật ký.'));

  /* ---------- M8: phan ghi con lai (dieu chinh gio, mac dinh han muc, phien ban, co, doanh thu, canh bao) ---------- */
  const reasonOf = (v) => String(v['f-r'] || '').trim();
  const intOf = (t) => parseInt(String(t).replace(/[^\d-]/g, ''), 10);
  // Gui yeu cau ghi; neu may chu doi cum tu xac nhan thi hien hop thoai voi DUNG cum tu cua may chu roi gui lai.
  function sendPhrase(method, path, body, phrase, title, html, okLabel) {
    return send(method, path, body).catch((e) => {
      if (!(e.body && e.body.error === 'confirm_phrase_mismatch') || body.confirm_phrase) throw e;
      return new Promise((resolve, reject) => {
        R.openDialog({
          title, tone: 'danger', icon: 'alert', body: html,
          fields: [{ id: 'f-p', type: 'phrase', label: 'Gõ cụm từ xác nhận', req: 'Gõ đúng ' + phrase, phrase }],
          confirm: okLabel,
          onConfirm(w) { body.confirm_phrase = w['f-p'].trim(); send(method, path, body).then(resolve, reject); },
        }, null);
      });
    });
  }

  realAction('usage.adjust', null, (v, ds) => act(() => send('POST', '/accounts/' + ref(ds.id) + '/usage-adjustments', { delta_seconds: intOf(v['f-d']), reason: reasonOf(v) }),
    (r) => 'Đã ghi điều chỉnh ' + (intOf(v['f-d']) > 0 ? '+' : '') + R.n(intOf(v['f-d'])) + ' giây cho ' + ds.id + '.' + (r && r.result === 'noop' ? ' (không đổi)' : '')));

  realAction('quota.default', null, (v) => act(() => send('PUT', '/config/quota-defaults', {
    cap_day_seconds: intOf(v['f-d']), cap_month_seconds: intOf(v['f-m']), cap_warn_ratio: parseFloat(String(v['f-w']).replace(',', '.')), trial_seconds: intOf(v['f-t']), expected_version: live.quotaVersion, reason: reasonOf(v),
  }), 'Đã lưu hạn mức mặc định.'));

  realAction('version.edit', null, (v, ds) => {
    const body = { latest_version: v['f-l'].trim(), recommended_min_version: v['f-c'].trim(), required_min_version: v['f-q'].trim(), note: (v['f-n'] || '').trim(), expected_version: (X.versions[ds.p] && X.versions[ds.p].version) || 0, reason: reasonOf(v) };
    const url = (v['f-u'] || '').trim(); if (url) body.download_url = url;
    return act(() => sendPhrase('PUT', '/app-versions/' + ds.p, body, 'NÂNG BẢN TỐI THIỂU', 'Nâng bản bắt buộc: chặn app cũ',
      '<p>Máy dưới <b>' + esc(body.required_min_version) + '</b> sẽ không nhận lease mới (mã <code>app_update_required</code>). Phiên đang chạy không bị cắt. Ghi âm cục bộ, khóa tự mang, xem lại và xuất vẫn dùng được.</p>', 'Chặn bản cũ'),
    (r) => 'Đã lưu phiên bản ' + ds.p + (r && r.devices_blocked_estimate != null ? ' (ước tính ' + R.n(r.devices_blocked_estimate) + ' thiết bị bị chặn).' : '.'));
  });

  realAction('feature.toggle', null, (v, ds) => {
    const f = X.features.find((x) => x.feature_key === ds.k); if (!f) return Promise.resolve();
    const to = !f.current_value; const body = { enabled: to, reason: reasonOf(v) };
    return act(() => sendPhrase('PUT', '/features/' + ref(ds.k), body, 'TẮT CẤP LEASE', 'Tắt cấp lease mới',
      '<p>Tắt cờ <code>lease_issue</code> là ngừng cấp lease mới cho mọi người.</p>', 'Tắt cấp lease'), 'Đã ' + (to ? 'bật ' : 'tắt ') + ds.k + '.');
  });

  // Doanh thu (M5): gia kich ban va so thu tien thu cong. Tien luu micro-USD, chi gui so nguyen.
  const toMicro = (t) => Math.round(parseFloat(money(t)) * 1e6);
  const todayDmy = () => { const d = new Date(); return p2(d.getUTCDate()) + '/' + p2(d.getUTCMonth() + 1) + '/' + d.getUTCFullYear(); };
  const rid = () => 'ui-' + Date.now().toString(36) + '-' + Math.random().toString(36).slice(2, 10);
  realAction('rev.price', null, (v) => act(() => send('PUT', '/config/revenue', { plan_price_micro_usd_per_month: toMicro(v['f-p']), expected_version: X.rev.version, reason: reasonOf(v) }),
    'Đã lưu giá kịch bản. Doanh thu ước tính tính lại ở máy chủ.'));
  realAction('rev.add', (cfg) => {
    cfg.fields.forEach((f) => { if (f.id === 'f-d') f.value = todayDmy(); if (f.id === 'f-c') f.validate = (t) => (!t.trim() || /^[A-Za-z0-9_-]{3,40}$/.test(t.trim()) ? '' : 'Mã tài khoản gồm chữ, số, gạch, hoặc để trống'); });
    cfg.fields.splice(0, 0, { id: 'f-k', type: 'select', label: 'Loại', field: 'kind', req: 'Chọn loại', options: [['receipt', 'Thu tiền'], ['refund', 'Hoàn tiền (số âm)']] });
  }, (v) => {
    const body = { client_request_id: rid(), kind: v['f-k'], amount_micro_usd: toMicro(v['f-a']), recorded_for: String(v['f-d']).trim().split('/').reverse().join('-'), reason: reasonOf(v) };
    if ((v['f-c'] || '').trim()) body.account_ref = v['f-c'].trim();
    if ((v['f-n'] || '').trim()) body.note = v['f-n'].trim();
    return act(() => send('POST', '/revenue-entries', body), (r) => (r && r.result === 'noop' ? 'Khoản này đã ghi từ trước.' : 'Đã ghi khoản thu ' + ((r && r.entry && r.entry.entry_id) || '') + '.'));
  });
  realAction('rev.void', null, (v, ds) => act(() => send('POST', '/revenue-entries/' + ref(ds.id) + '/void', { reason: reasonOf(v) }), 'Đã hủy ' + ds.id + ' bằng bút toán đảo.'));

  // Canh bao (M4): luat, nguoi nhan, chong spam, gui thu.
  const lvText = { T: 'T Thông tin', C: 'C Cảnh báo', K: 'K Khẩn' };
  realAction('rule.edit', (cfg, ds) => {
    const raw = live.rulesRaw[ds.id]; if (!raw) return;
    const fields = [];
    Object.keys(raw.params || {}).forEach((k) => {
      const val = raw.params[k], id = 'p-' + k;
      if (typeof val === 'boolean') fields.push({ id, type: 'check', label: k, field: k, checked: val });
      else if (typeof val === 'number') fields.push({ id, type: 'text', mode: 'decimal', label: k, field: k, value: String(val), req: k + ': số không âm', validate: (t) => (/^\d+([.,]\d+)?$/.test(t.trim()) ? '' : 'Nhập số không âm') });
      else fields.push({ id, type: 'text', label: k, field: k, value: String(val), req: k + ': không để trống', minlen: 1 });
    });
    fields.push({ id: 'f-l', type: 'select', label: 'Mức (chọn lại mức hiện tại nếu giữ nguyên)', field: 'level', req: 'Chọn mức', options: [['T', lvText.T], ['C', lvText.C], ['K', lvText.K]] });
    fields.push({ id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 });
    cfg.fields = fields;
    cfg.body = '<p>' + esc(raw.title) + '. Ngưỡng và mức đổi qua cấu hình, hiệu lực trong 60 giây. Mức hiện tại: <b>' + esc(raw.level) + '</b>.</p>';
  }, (v, ds) => {
    const raw = live.rulesRaw[ds.id]; if (!raw) return Promise.resolve();
    const params = {};
    Object.keys(raw.params || {}).forEach((k) => { const val = raw.params[k], x = v['p-' + k]; params[k] = typeof val === 'boolean' ? !!x : typeof val === 'number' ? parseFloat(String(x).replace(',', '.')) : String(x).trim(); });
    return act(() => send('PUT', '/alerts/rules/' + ref(ds.id), { expected_version: raw.version, reason: reasonOf(v), level: v['f-l'], params }), 'Đã lưu luật ' + ds.id + '.');
  });

  R.A['rule.toggle'] = function (ds, el) {
    const raw = live.rulesRaw && live.rulesRaw[ds.id]; if (!raw) return;
    if (ds.id === 'R-19') { R.toast(ERR.rule_always_on); return; }
    const to = !raw.enabled;
    R.openDialog({
      title: (to ? 'Bật luật ' : 'Tắt luật ') + ds.id, icon: 'bell', body: '<p>' + esc(raw.title) + '. Đổi thành <b>' + (to ? 'BẬT' : 'TẮT') + '</b>, hiệu lực trong 60 giây.</p>',
      fields: [{ id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 }], confirm: to ? 'Bật luật' : 'Tắt luật',
      onConfirm(v) { act(() => send('PUT', '/alerts/rules/' + ref(ds.id), { expected_version: raw.version, reason: reasonOf(v), enabled: to }), 'Luật ' + ds.id + (to ? ' đã bật.' : ' đã tắt.')); },
    }, el);
  };
  REAL['rule.toggle'] = true;

  realAction('alert.snooze', null, (v, ds) => act(() => send('POST', '/alerts/rules/' + ref(ds.id) + '/snooze', { duration_minutes: parseInt(v['f-h'], 10) * 60, reason: reasonOf(v) }), 'Luật ' + ds.id + ' im lặng ' + v['f-h'] + ' giờ.'));

  realAction('recipient.add', (cfg) => {
    cfg.fields.forEach((f) => { if (f.id === 'f-a') { const base = f.validate; f.validate = (t, get) => (get('f-c') === 'zalo' ? (/^[A-Za-z0-9_-]{3,64}$/.test(t.trim()) ? '' : 'Mã cuộc trò chuyện Zalo gồm chữ, số, gạch, 3 đến 64 ký tự') : base(t, get)); } });
  }, (v) => {
    const ch = v['f-c']; const body = { display_name: v['f-n'].trim(), channel: ch, address: v['f-a'].trim(), min_level: v['f-l'], active: true, reason: 'Thêm người nhận ' + v['f-n'].trim() };
    if (ch === 'zalo') body.zalo_thread_type = parseInt(v['f-t'], 10);
    return act(() => send('PUT', '/alerts/recipients', body), 'Đã thêm ' + body.display_name + '.');
  });
  realAction('recipient.remove', null, (v, ds) => {
    const raw = live.rcpRaw && live.rcpRaw[+ds.id]; if (!raw) return Promise.resolve();
    const body = { id: raw.id, expected_version: raw.version, display_name: raw.display_name, channel: raw.channel, address: raw.address, min_level: raw.min_level, active: false, reason: reasonOf(v) };
    if (raw.channel === 'zalo' && raw.zalo_thread_type != null) body.zalo_thread_type = raw.zalo_thread_type;
    if (raw.fallback_channel && raw.fallback_address) { body.fallback_channel = raw.fallback_channel; body.fallback_address = raw.fallback_address; }
    return act(() => send('PUT', '/alerts/recipients', body), 'Đã gỡ ' + raw.display_name + '.');
  });
  realAction('alert.test', null, async (v, ds) => {
    const raw = live.rcpRaw && live.rcpRaw[+ds.id]; if (!raw) return;
    const name = raw.display_name; const stamp = () => fDMHM(new Date().toISOString());
    live.tests[name] = { r: 'pending', at: stamp() }; R.rerender(null, '[data-act="alert.test"][data-id="' + ds.id + '"]');
    try {
      const first = await send('POST', '/alerts/test', { recipient_id: raw.id });
      let res = null;
      for (let i = 0; i < 40 && !res; i++) {
        await new Promise((ok) => setTimeout(ok, 1500));
        const st = await get('/alerts/test/' + ref(first.outbox_id));
        if (st.state === 'delivered') res = { r: 'ok', msg: st.email_fallback_sent ? 'Đã gửi qua email dự phòng' : 'Đã gửi' };
        else if (st.state === 'failed') res = { r: 'error', msg: st.message || 'Gửi thất bại' };
      }
      live.tests[name] = Object.assign({ at: stamp() }, res || { r: 'error', msg: 'Chưa có kết quả sau 60 giây' });
    } catch (e) { live.tests[name] = { r: 'error', msg: explain(e), at: stamp() }; }
    R.rerender(null, '[data-act="alert.test"][data-id="' + ds.id + '"]');
    R.toast('Tin thử tới ' + name + ': ' + (live.tests[name].r === 'ok' ? 'ok.' : 'lỗi, ' + live.tests[name].msg));
  });

  realAction('antispam.edit', null, (v) => {
    const q = !!v['f-q']; const qr = /^(\d\d):\d\d-(\d\d):\d\d$/.exec(String(v['f-qr'] || '').trim());
    const body = { cooldown_warn_seconds: parseInt(v['f-w'], 10) * 60, cooldown_urgent_seconds: parseInt(v['f-u'], 10) * 60, urgent_max_per_incident: parseInt(v['f-i'], 10), channel_cap_per_hour: parseInt(v['f-h'], 10),
      digest_hour_local: parseInt(String(v['f-d']).trim().slice(0, 2), 10), quiet: { enabled: q, start_hour: q && qr ? parseInt(qr[1], 10) : 22, end_hour: q && qr ? parseInt(qr[2], 10) : 6 }, expected_version: live.settings ? live.settings.version : 0, reason: reasonOf(v) };
    return act(() => send('PUT', '/alerts/settings', body), 'Đã lưu chống spam.');
  });

  // Moi thao tac ghi con lai chua noi API that se bao ro, khong gia vo thanh cong.
  const READ_OK = ['nk.tz', 'retry', 'dash.logout_all', 'dash.revoke_all']; // C4: hai nut dau trang, khong dat REAL de viewer van thay nut dang xuat
  Object.keys(R.A).forEach((k) => {
    if (READ_OK.indexOf(k) >= 0 || REAL[k]) return;
    R.A[k] = function () { R.toast('Thao tác này chưa nối với máy chủ.'); };
  });
  R.A['login.go'] = function () { location.href = API + '/auth/google/start'; };

  /* ---------- Ve lai co sua nhan MO PHONG -> THAT ---------- */
  /* Banner toan cuc (R3-01, R3-08). AD06.4: backend THAT ma blocked_v1 TAT = ban app cu duoc goi may chu that (ton tien Soniox):
     banner Khan hien o MOI man hinh, ben vung toi khi bat lai. Co BAT (an toan) thi KHONG hien gi ve blocked_v1. */
  function gbannerHtml() {
    const items = (live.events && live.events.items) || [];
    const off = X.backend === 'real' && !X.blocked_v1;
    const k = items.filter((e) => e.level === 'K' && !(off && e.subject_key === 'blocked_v1_off')), c = items.filter((e) => e.level === 'C'), fail = items.filter((e) => e.delivery_failed);
    let h = '';
    if (off) h += '<div class="banner err" id="bn-blocked-off" role="alert">' + R.ic('stop') + '<div><b>Khẩn: blocked_v1 đang TẮT trên máy chủ thật.</b> Bản app cũ đang được phép gọi máy chủ thật (tốn chi phí Soniox) cho tới khi bật lại blocked_v1.</div></div>';
    if (k.length) h += '<div class="banner err" role="alert">' + R.ic('stop') + '<div><b>Khẩn: ' + k.length + ' sự cố đang mở.</b> ' + k.slice(0, 3).map((e) => esc(e.rule_code + ' ' + e.title)).join('; ') + '</div></div>';
    if (c.length) h += '<div class="banner warn" role="status">' + R.ic('alert') + '<div><b>Cảnh báo: ' + c.length + ' sự cố đang mở.</b> ' + c.slice(0, 3).map((e) => esc(e.rule_code + ' ' + e.title)).join('; ') + '</div></div>';
    if (fail.length) h += '<div class="banner err" role="alert">' + R.ic('stop') + '<div><b>Không gửi được cảnh báo.</b> ' + fail.length + ' sự cố chưa tới người nhận qua mọi kênh; kiểm tra ở màn Cảnh báo.</div></div>';
    return h;
  }
  /* Dung lai banner tai cho (khong ve lai ca man hinh) sau khi lam moi su co/co. */
  function refreshBanner() {
    const app = document.getElementById('app'); if (!app || S.state !== 'ok' || app.querySelector('main.bare')) return;
    const h = gbannerHtml(), box = app.querySelector('#gbanner');
    if (box) { if (h) { if (box.innerHTML !== h) box.innerHTML = h; } else box.remove(); }
    else if (h) { const ph = app.querySelector('main .ph'); if (ph) ph.insertAdjacentHTML('afterend', '<div id="gbanner">' + h + '</div>'); }
  }
  function polish() {
    const app = document.getElementById('app'); if (!app) return;
    const simulated = X.backend !== 'real';
    // AD10.7/AD21.7: nhan theo dung nguon. Mo phong giu nhan MO PHONG, that moi ghi DU LIEU THAT.
    if (simulated) {
      app.querySelectorAll('.tag').forEach((t) => { if (/DỮ LIỆU THẬT/.test(t.textContent)) { t.textContent = 'MÔ PHỎNG'; t.classList.add('mo'); } });
    } else {
      app.querySelectorAll('.tag.mo').forEach((t) => { t.textContent = 'DỮ LIỆU THẬT'; t.classList.remove('mo'); });
      app.querySelectorAll('.tz').forEach((t) => { t.textContent = t.textContent.replace(', mô phỏng)', ')'); });
    }
    app.querySelectorAll('.strip li').forEach((li) => { const sl = li.querySelector('.sl'); if (sl && sl.textContent === 'Cập nhật') { const v = li.querySelector('.sv'); if (v) v.textContent = R.stampNow(); } });
    const walker = document.createTreeWalker(app, NodeFilter.SHOW_TEXT); let tn;
    while (!simulated && (tn = walker.nextNode())) { if (/mô phỏng/i.test(tn.nodeValue)) tn.nodeValue = tn.nodeValue.replace(/, mô phỏng\)/g, ')').replace(/ \(mô phỏng\)/g, ''); }
    // Viewer chi doc: go moi nut ghi va moi phan tu khoa, khong de nut mo hop thoai roi moi bi tu choi.
    if (live.me && live.me.role === 'viewer') {
      app.querySelectorAll('button[data-act]').forEach((b) => { if (REAL[b.dataset.act]) b.remove(); });
      app.querySelectorAll('button.btn.is-locked').forEach((b) => b.remove());
    }
    // AD06.4/AD15.11/AD15.6: banner toan cuc (chi dat 1 lan, tren moi man hinh): su co Khan/Canh bao dang mo, backend that ma blocked_v1 TAT, khong gui duoc canh bao.
    if (S.state === 'ok' && !app.querySelector('#gbanner') && !app.querySelector('main.bare')) {
      const h = gbannerHtml();
      if (h) { const ph = app.querySelector('main .ph'); if (ph) ph.insertAdjacentHTML('afterend', '<div id="gbanner">' + h + '</div>'); }
    }
    const who = app.querySelector('.who');
    if (who && live.me && !who.querySelector('[data-act="dash.logout_all"]')) {
      const back = who.querySelector('a.btn'); if (back) back.remove();
      who.insertAdjacentHTML('beforeend', '<button type="button" class="btn sm" data-act="dash.logout_all">Đăng xuất mọi thiết bị</button>' +
        (live.me.role === 'owner' ? '<button type="button" class="btn sm danger" data-act="dash.revoke_all">Thu hồi mọi phiên quản trị</button>' : ''));
    }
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
  // AC-AD13.2: giao dien tu lam moi suc khoe (va so lieu phan tich) moi 15 giay tren man Tong quan, khong can bam.
  live.healthMs = 15000;
  setInterval(async () => {
    if (!live.me || busy || document.hidden) return;
    // R3-08/AD06.4: banner toan cuc tu cap nhat o MOI man hinh (su co moi, co blocked_v1/backend doi) theo cung nhip 15 giay.
    try {
      const [ev, ov] = await Promise.all([soft('/alerts/events?active=true&page_size=50'), soft('/overview')]);
      if (ev) live.events = ev;
      if (ov) { X.blocked_v1 = !!(ov.blocked_v1 && ov.blocked_v1.effective); X.env_block = !!(ov.blocked_v1 && ov.blocked_v1.env); X.backend = ov.backend === 'real' ? 'real' : 'simulated'; live.overview = ov; }
      refreshBanner();
    } catch (e) { /* giu banner cu */ }
    if (route() !== 'tong-quan') return;
    try { const h = await soft('/health'); if (h) { live.health = h; live.healthAt = Date.now(); live.notMeasured = h.not_measured || []; } } catch (e) { /* giu so cu: nhan "du lieu cu" tu hien */ }
    await loadAnalytics();
    // Chi thay khoi suc khoe + phan tich, khong ve lai ca man hinh (giu nguyen tieu diem, cuon, o dang nhap).
    const box = document.getElementById('hv-box');
    if (box && route() === 'tong-quan') box.outerHTML = R.homeHealthHtml();
  }, live.healthMs);
})();
