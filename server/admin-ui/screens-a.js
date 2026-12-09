/*
  screens-a.js - nhóm màn TÀI KHOẢN: AD-S01 đăng nhập, AD-S04 chi tiết tài khoản (kể cả đã xóa), AD-S05 allowlist và blocked_v1, AD-S08 phút dùng, AD-S09 hạn mức từng người.
  Dữ liệu MÔ PHỎNG. Không chép vào code sản phẩm. Tên field theo ghi-chu-doi-chieu.md; field mới [ĐỀ XUẤT] ghi ở ghi-chu-doi-chieu.md của thư mục này.
*/
(function () {
  'use strict';
  const R = RLT, H = R.H, { n, usd, dur, esc, L, S, D, X, SERIES, TODAY, NOW } = R;
  const ic = R.ic, SC = H.SCREENS;
  const sk = H.sk, ratio = H.ratio;
  const acct = (ref) => D.accounts.find((a) => a.account_ref === ref);
  const lockedBtn = (label, reason, cls, icon) => '<button type="button" class="btn is-locked ' + (cls || '') + '" aria-disabled="true" data-deny="' + esc(reason) + '">' + ic('lock') + label + '</button>';
  const chip = (txt, cls, icon) => '<span class="chip ' + (cls || '') + '">' + (icon ? ic(icon) : '') + txt + '</span>';
  const isDel = (a) => a.status === 'deleted';
  const hm = (s) => (R.isNum(s) ? Math.floor(Math.abs(s) / 3600) + ' g ' + String(Math.floor((Math.abs(s) % 3600) / 60)).padStart(2, '0') + ' p' : 'n/a');
  const wait = (who) => 'Cần vai ' + who + '. Vai hiện tại: ' + S.role + '.';
  const DEF = () => X.quota_default;
  const override = (ref) => X.overrides.find((o) => o.account_ref === ref);
  const effDay = (ref) => { const o = override(ref); return o && R.isNum(o.cap_day_seconds) ? o.cap_day_seconds : DEF().cap_day_seconds; };
  const effMonth = (ref) => { const o = override(ref); return o && R.isNum(o.cap_month_seconds) ? o.cap_month_seconds : DEF().cap_month_seconds; };
  const adjTotal = (ref) => X.adjustments.filter((a) => a.account_ref === ref).reduce((s, a) => s + a.delta_seconds, 0);
  const sec = (v) => n(v) + ' giây';
  const parseInt10 = (v) => { const t = String(v).replace(/[.\s]/g, '').replace(',', '.'); return /^-?\d+$/.test(t) ? parseInt(t, 10) : NaN; };

  /* ========== AD-S01 đăng nhập (6 trạng thái) ========== */
  const LOGIN = {
    default: { t: 'Sẵn sàng đăng nhập', btn: 'Đăng nhập bằng Google', note: '' },
    authenticating: { t: 'Đang xác thực với Google', btn: 'Đang xác thực…' },
    admin_not_allowed: { t: 'Không có quyền quản trị', code: 'admin_not_allowed', http: 403, msg: 'Tài khoản Google này không nằm trong danh sách quản trị. Nhờ owner thêm email của bạn, rồi đăng nhập lại.' },
    rate_limited: { t: 'Thử quá nhiều lần', code: 'rate_limited', http: 429, msg: 'Có quá nhiều lần đăng nhập thất bại từ nguồn này. Chờ 5 phút rồi thử lại. Bộ đếm không đổi dù bạn bấm nhiều lần.' },
    admin_unavailable: { t: 'Máy chủ quản trị chưa sẵn sàng', code: 'admin_unavailable', http: 503, msg: 'Máy chủ quản trị tạm thời không đáp ứng. Thử lại sau ít phút. Nếu lặp lại, báo owner.' },
    session_expired: { t: 'Phiên đã hết hạn', code: 'session_expired', http: 401, msg: 'Phiên đăng nhập kết thúc vì 30 phút không hoạt động (hoặc đã đủ 8 giờ). Đăng nhập lại để tiếp tục. Thao tác chưa lưu đã mất.' },
  };
  SC['dang-nhap'] = function () {
    const st = S.login, c = LOGIN[st];
    const busy = st === 'authenticating', limited = st === 'rate_limited';
    let msg = '';
    if (c.code) {
      const info = st === 'session_expired';
      msg = '<div class="banner ' + (info ? 'warn' : 'err') + '" role="' + (info ? 'status' : 'alert') + '" id="lg-msg">' + ic(info ? 'clock' : st === 'admin_unavailable' ? 'alert' : 'stop') + '<div><b>' + esc(c.t) + '</b> <code>' + c.http + ' ' + c.code + '</code><br>' + esc(c.msg) + (limited ? '<br><span class="mono">Thử lại sau: <b>4:52</b> (<code>retry_after_seconds</code> 300)</span>' : '') + '</div></div>';
    }
    const btnLabel = busy ? '<span class="spin" aria-hidden="true"></span>' + c.btn : st === 'session_expired' ? 'Đăng nhập lại bằng Google' : st === 'admin_unavailable' ? 'Thử lại' : 'Đăng nhập bằng Google';
    const dis = busy || limited;
    const body = '<div class="login-wrap"><section class="login-card" aria-labelledby="lg-h"><div class="brand lg-brand"><span class="logo" aria-hidden="true">S</span><b>Sayboth</b><span class="env">OPS v3a đầy đủ</span></div>' +
      '<h1 id="lg-h">Đăng nhập quản trị</h1><p class="mut">Chỉ dành cho owner, admin và viewer đã được cấp quyền. Chỉ truy cập được qua mạng Tailscale của dự án.</p>' + msg +
      '<div class="lg-btn"><button type="button" class="btn primary lg" data-act="login.go"' + (dis ? ' aria-disabled="true" disabled' : '') + (busy ? ' aria-busy="true"' : '') + '>' + (busy ? '' : '<svg class="ic" aria-hidden="true" viewBox="0 0 24 24"><use href="#i-key"/></svg>') + btnLabel + '</button></div>' +
      '<ul class="lg-facts"><li>' + ic('clock') + '<span>Phiên hết hạn sau <b>30 phút</b> không hoạt động, hoặc tối đa <b>8 giờ</b>.</span></li><li>' + ic('shield') + '<span>Mọi lần đăng nhập, kể cả thất bại, được ghi vào nhật ký (nhật ký kiểm toán và nhật ký đăng nhập thất bại).</span></li><li>' + ic('info') + '<span>Không có ô mật khẩu: chỉ đăng nhập bằng Google, không lưu mật khẩu nào.</span></li></ul>' +
      '</section></div>';
    return {
      code: 'AD-S01', bare: true, body,
      mbx: '<fieldset><legend>Trạng thái đăng nhập</legend>' + Object.keys(LOGIN).map((k) => '<label class="rd"><input type="radio" name="lstate" value="' + k + '"' + (S.login === k ? ' checked' : '') + '><span>' + k.replace(/_/g, ' ') + '</span></label>').join('') + '</fieldset>',
    };
  };
  R.A['login.go'] = function () { R.toast('Mô phỏng: Google xác thực xong, chuyển vào bảng điều khiển.'); location.hash = '#/tong-quan'; };

  /* ========== Hộp thoại dùng chung của nhóm tài khoản ========== */
  R.A['account.lock'] = function (ds, el) {
    const a = acct(ds.id); if (!a || isDel(a)) return;
    const lock = a.status !== 'locked';
    R.openDialog({
      title: (lock ? 'Khóa tài khoản ' : 'Mở khóa tài khoản ') + a.account_ref, tone: lock ? 'danger' : '', icon: lock ? 'lock' : 'check',
      body: '<p>' + esc(a.email) + '. ' + (lock ? 'Khóa thì tài khoản không đăng nhập hay cấp lease mới được (<code>account_locked</code>). Chọn thêm việc xử lý phiên và lease đang chạy.' : 'Mở khóa cho phép đăng nhập và cấp lease trở lại. Phiên đã thu hồi không tự khôi phục.') + '</p>',
      fields: (lock ? [
        { id: 'f-s', type: 'check', label: 'Thu hồi mọi phiên đăng nhập của tài khoản này', field: 'revoke_sessions', checked: true, help: 'Mặc định bật: người dùng phải đăng nhập lại (và sẽ bị từ chối).' },
        { id: 'f-l', type: 'check', label: 'Ngắt các lease đang chạy', field: 'end_leases', checked: true, help: 'Mặc định bật. Ngắt lease không đảm bảo cắt luồng Soniox ngay (xem màn Lease).' }] : []).concat([
        { id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 }]),
      confirm: lock ? 'Khóa tài khoản' : 'Mở khóa',
      onConfirm(v) { a.status = lock ? 'locked' : 'active'; if (lock && v['f-l']) { a.has_active_lease = false; D.leases = D.leases.filter((l) => l.account_ref !== a.account_ref); } if (lock && v['f-s']) X.sessions_revoked[a.account_ref] = true; R.rerender('h1'); R.toast((lock ? 'Đã khóa ' : 'Đã mở khóa ') + a.account_ref + ' (mô phỏng). Nhật ký: account.' + (lock ? 'lock' : 'unlock') + '.'); },
    }, el);
  };
  R.A['session.revoke'] = function (ds, el) {
    const a = acct(ds.id); if (!a) return; const dev = ds.dev || '';
    R.openDialog({
      title: dev ? 'Thu hồi phiên của thiết bị ' + dev : 'Thu hồi mọi phiên của ' + a.account_ref, tone: 'danger', icon: 'stop',
      body: '<p>' + esc(a.email) + '. ' + (dev ? 'Chỉ phiên trên thiết bị này bị thu hồi (<code>session.revoke_device</code>).' : 'Mọi thiết bị của tài khoản phải đăng nhập lại (<code>session.revoke_account</code>).') + ' Lease đang chạy không bị cắt: dùng nút Ngắt khẩn cấp ở màn Lease nếu cần.</p>' + (a.has_active_lease ? '<p class="banner warn" role="status"><b>Tài khoản này đang có lease chạy.</b> Thu hồi phiên không dừng lease đang chạy; muốn dừng hãy ngắt lease ở màn Lease.</p>' : ''),
      fields: [{ id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 }],
      confirm: dev ? 'Thu hồi phiên thiết bị' : 'Thu hồi mọi phiên',
      onConfirm() { if (dev) X.revoked_devices[dev] = true; else X.sessions_revoked[a.account_ref] = true; R.rerender('h1'); R.toast('Đã thu hồi phiên (mô phỏng). Nhật ký: session.revoke_' + (dev ? 'device' : 'account') + '.'); },
    }, el);
  };
  R.A['usage.adjust'] = function (ds, el) {
    const a = acct(ds.id); if (!a || isDel(a)) return;
    R.openDialog({
      title: 'Điều chỉnh giờ dùng của ' + a.account_ref, icon: 'clock',
      body: '<p>' + esc(a.email) + '. Cộng hoặc trừ giây vào số đã dùng (bù sự cố, sửa nhầm). Ghi vào <code>usage_adjustment</code> với nguồn <code>manual</code>, không sửa số gốc. Số dương là cộng thêm giây đã dùng; số âm là hoàn lại.</p>',
      fields: [
        { id: 'f-d', type: 'text', mode: 'numeric', label: 'Số giây điều chỉnh (âm để hoàn lại)', field: 'delta_seconds', req: 'Số nguyên khác 0, trong khoảng -86.400 đến 86.400', validate: (v) => { const x = parseInt10(v); return !isFinite(x) || x === 0 ? 'Nhập số nguyên khác 0, ví dụ 1800 hoặc -600' : Math.abs(x) > 86400 ? 'Tối đa 86.400 giây (24 giờ) mỗi lần' : ''; } },
        { id: 'f-r', type: 'textarea', label: 'Lý do (bắt buộc, vào nhật ký)', field: 'reason', req: 'Nhập lý do từ 10 ký tự', minlen: 10 }],
      confirm: 'Ghi điều chỉnh',
      onConfirm(v) { const d = parseInt10(v['f-d']); X.adjustments.unshift({ adj_id: 'adj_' + (X.adjustments.length + 1), account_ref: a.account_ref, delta_seconds: d, source: 'manual', reason: v['f-r'], by: S.role + '@mau.example', at: '07/12 19:42' }); R.rerender('h1'); R.toast('Đã ghi điều chỉnh ' + (d > 0 ? '+' : '') + n(d) + ' giây (mô phỏng). Nhật ký: quota.adjust.'); },
    }, el);
  };

  /* ========== AD-S04 chi tiết tài khoản ========== */
  const devicesOf = (a) => {
    const base = (a.email || 'x').split('@')[0].split('.')[0].toUpperCase();
    const oses = ['windows', 'macos'];
    return Array.from({ length: a.device_count }, (_, i) => ({ device_id: 'dv_' + a.account_ref.slice(4) + i, device_name: (D.leases.find((l) => l.account_ref === a.account_ref && i === 0) || {}).device_name || (i === 0 ? 'MAY-' + base + '-01' : 'MAY-' + base + '-0' + (i + 1)), os: oses[i % 2], app_version: i % 2 ? '0.9.3' : '0.9.4', last_seen_at: i === 0 ? a.last_seen_at : '06/12 21:30', first_seen_at: '0' + (3 + i) + '/11/2026' }));
  };
  const leaseHist = (a) => {
    const ends = [['client_stop', 'App dừng'], ['heartbeat_timeout', 'Mất nhịp tim'], ['admin_terminated', 'Admin ngắt'], ['client_stop', 'App dừng'], ['cap_reached', 'Chạm hạn mức'], ['client_stop', 'App dừng']];
    const seed = parseInt(a.account_ref.slice(4).replace(/\D/g, '') || '3', 10) + 3;
    const days = ['07/12', '06/12', '05/12', '03/12', '30/11', '27/11'];
    return days.map((d, i) => ({ lease_id: 'ls_' + (0x1a00 + seed * 37 + i * 11).toString(16), day: d, seconds: i === 0 ? a.used_seconds_today : Math.max(0, ((seed * 413 + i * 977) % 5400) + 300), end: i === 0 && a.has_active_lease ? ['running', 'đang chạy'] : ends[i] }));
  };
  SC._list = SC['tai-khoan'];
  SC['tai-khoan'] = function (ref) {
    if (!ref) return SC._list();
    const a = acct(ref);
    if (!a) {
      return { code: 'AD-S04', title: 'Không tìm thấy tài khoản', body: '<div class="st st-empty"><svg class="ic" aria-hidden="true" viewBox="0 0 24 24"><use href="#i-inbox"/></svg><div><p class="st-t">Không có tài khoản mã ' + esc(ref) + '</p><p class="st-h">Mã sai hoặc đã bị gỡ. <a href="#/tai-khoan">Về danh sách tài khoản</a></p></div></div>' };
    }
    const back = '<p class="crumb"><a href="#/tai-khoan">' + ic('back') + 'Danh sách tài khoản</a></p>';
    if (isDel(a)) {
      const ok = back + '<section class="card del-card"><h2>' + L('Tài khoản đã xóa', 'status') + '</h2>' +
        '<dl class="kv wide">' + [['account_ref', 'Mã không đọc được', a.account_ref], ['status', 'Trạng thái', 'đã xóa (deleted)'], ['created_at', 'Tạo', '10/11/2026'], ['deleted_at', 'Xóa lúc [ĐỀ XUẤT]', '14/11/2026 09:30'], ['email', 'Email', 'không còn (đã xóa)'], ['used_seconds_month', 'Giây dùng tháng này', '0']].map((r) => '<div><dt>' + L(r[1], r[0]) + '</dt><dd class="' + (r[0] === 'account_ref' ? 'mono' : '') + '">' + esc(r[2]) + '</dd></div>').join('') + '</dl>' +
        '<div class="note-est wide">' + ic('info') + ' Chỉ còn mã không đọc được (<code>opaque_ref</code>) và trạng thái. Email, thiết bị, phiên và lịch sử lease đã gỡ theo yêu cầu xóa dữ liệu; số liệu tổng hợp theo ngày vẫn giữ. <b>Không có nút khóa hay mở khóa</b> cho tài khoản đã xóa.</div>' +
        '<div class="row">' + lockedBtn('Khóa', 'Tài khoản đã xóa: không còn thao tác.', 'sm') + lockedBtn('Mở khóa', 'Tài khoản đã xóa: không còn thao tác.', 'sm') + lockedBtn('Thu hồi phiên', 'Không còn phiên nào để thu hồi.', 'sm') + '</div></section>';
      return { code: 'AD-S04', title: 'Chi tiết tài khoản ' + a.account_ref + ' (đã xóa)', body: R.stateWrap({ ok, skeleton: sk(200), emptyTitle: 'Không còn dữ liệu của tài khoản này', emptyHint: 'Đã xóa theo yêu cầu.' }) };
    }
    const devs = devicesOf(a), hist = leaseHist(a), adj = X.adjustments.filter((x) => x.account_ref === a.account_ref), o = override(a.account_ref);
    const pDay = ratio(a.used_seconds_today + adjTotal(a.account_ref), effDay(a.account_ref));
    const locked = a.status === 'locked';
    const head = back + '<section class="card"><div class="acc-head"><div><p class="mono big">' + a.account_ref + '</p><p>' + esc(a.email) + '</p></div><div class="chips">' + chip(a.plan === 'paid' ? 'Trả phí' : 'Dùng thử', '') + (locked ? chip('Đã khóa', 'bad', 'lock') : chip('Hoạt động', 'ok', 'check')) + (a.has_active_lease ? chip('Có lease đang chạy', 'ok', 'pulse') : '') + (o ? chip('Có hạn mức riêng', 'warn', 'gauge') : '') + '</div></div>' +
      '<dl class="kv wide">' + [['created_at', 'Tạo', a.created_at], ['last_seen_at', 'Thấy lần cuối', a.last_seen_at], ['in_allowlist', 'Trong allowlist', a.in_allowlist ? 'có' : 'không'], ['device_count', 'Số thiết bị', a.device_count], ['used_seconds_today', 'Hôm nay', n(a.used_seconds_today) + ' giây (' + (R.isNum(pDay) ? n(pDay, 0) + '% hạn mức ngày' : 'n/a') + ')'], ['used_seconds_month', 'Tháng 12', n(a.used_seconds_month) + ' giây'], ['cap_day_seconds', 'Hạn mức ngày hiệu lực', n(effDay(a.account_ref)) + ' giây' + (o && R.isNum(o.cap_day_seconds) ? ' (riêng)' : ' (mặc định)')], ['cap_month_seconds', 'Hạn mức tháng hiệu lực', n(effMonth(a.account_ref)) + ' giây' + (o && R.isNum(o.cap_month_seconds) ? ' (riêng)' : ' (mặc định)')]].map((r) => '<div><dt>' + L(r[1], r[0]) + '</dt><dd>' + esc(r[2]) + '</dd></div>').join('') + '</dl>' +
      '<div class="row">' + R.actBtn('account.lock', locked ? 'Mở khóa' : 'Khóa tài khoản', 'data-act="account.lock" data-id="' + a.account_ref + '"', 'sm' + (locked ? '' : ' danger'), locked ? 'check' : 'lock') + R.actBtn('session.revoke', 'Thu hồi mọi phiên của tài khoản', 'data-act="session.revoke" data-id="' + a.account_ref + '"', 'sm', 'stop') + R.actBtn('usage.adjust', 'Điều chỉnh giờ dùng', 'data-act="usage.adjust" data-id="' + a.account_ref + '"', 'sm', 'clock') + '<a class="btn sm" href="#/han-muc">' + ic('gauge') + 'Hạn mức riêng</a></div></section>';
    const devTbl = '<div class="tscroll" tabindex="0" role="region" aria-label="Bảng thiết bị, cuộn ngang được"><table class="t"><caption class="sr">Thiết bị của tài khoản ' + a.account_ref + '</caption><thead><tr>' + [['device_name', 'Thiết bị'], ['os', 'Hệ điều hành'], ['app_version', 'Bản app'], ['first_seen_at', 'Thấy lần đầu'], ['last_seen_at', 'Thấy lần cuối']].map((c) => '<th scope="col">' + L(c[1], c[0]) + '</th>').join('') + '<th scope="col">Phiên</th><th scope="col">Thao tác</th></tr></thead><tbody>' +
      devs.map((d) => { const rv = X.revoked_devices[d.device_id] || X.sessions_revoked[a.account_ref] || locked; return '<tr><td>' + esc(d.device_name) + '</td><td>' + d.os + '</td><td class="mono">' + d.app_version + '</td><td class="mono">' + d.first_seen_at + '</td><td class="mono">' + d.last_seen_at + '</td><td>' + (rv ? chip('đã thu hồi', 'bad', 'lock') : chip('còn hiệu lực', 'ok', 'check')) + '</td><td>' + R.actBtn('session.revoke', 'Thu hồi phiên', 'data-act="session.revoke" data-id="' + a.account_ref + '" data-dev="' + d.device_id + '"', 'sm') + '</td></tr>'; }).join('') + (devs.length ? '' : '<tr><td colspan="7" class="mut">Chưa có thiết bị nào.</td></tr>') + '</tbody></table></div>';
    const hTbl = '<div class="tscroll" tabindex="0" role="region" aria-label="Lịch sử lease 90 ngày, cuộn ngang được"><table class="t"><caption class="sr">Lịch sử lease 90 ngày gần nhất, sáu dòng đầu</caption><thead><tr>' + [['lease_id', 'Lease'], ['day', 'Ngày (UTC)'], ['reported_seconds', 'Giây'], ['end_reason', 'Kết thúc']].map((c, i) => '<th scope="col"' + (i === 2 ? ' class="num"' : '') + '>' + L(c[1], c[0]) + '</th>').join('') + '</tr></thead><tbody>' + hist.map((h) => '<tr><td class="mono">' + h.lease_id + '</td><td class="mono">' + h.day + '</td><td class="num">' + n(h.seconds) + '</td><td>' + (h.end[0] === 'running' ? chip('đang chạy', 'ok', 'pulse') : esc(h.end[1]) + ' <code class="fnx">' + h.end[0] + '</code>') + '</td></tr>').join('') + '</tbody></table></div><p class="mut sm">MÔ PHỎNG: sáu trong tối đa 90 ngày lease. Dòng hôm nay khớp ' + n(a.used_seconds_today) + ' giây ở danh sách.</p>';
    const aTbl = adj.length ? '<div class="tscroll" tabindex="0" role="region" aria-label="Bảng điều chỉnh giờ"><table class="t"><caption class="sr">Điều chỉnh giờ dùng thủ công</caption><thead><tr>' + [['delta_seconds', 'Giây'], ['source', 'Nguồn'], ['reason', 'Lý do'], ['by', 'Người ghi'], ['at', 'Lúc']].map((c, i) => '<th scope="col"' + (i === 0 ? ' class="num"' : '') + '>' + L(c[1], c[0]) + '</th>').join('') + '</tr></thead><tbody>' + adj.map((x) => '<tr><td class="num ' + (x.delta_seconds < 0 ? 't-good' : 't-bad') + '">' + (x.delta_seconds > 0 ? '+' : '−') + n(Math.abs(x.delta_seconds)) + '</td><td class="mono">' + x.source + '</td><td>' + esc(x.reason) + '</td><td>' + esc(x.by) + '</td><td class="mono">' + x.at + '</td></tr>').join('') + '</tbody></table></div>' : '<p class="mut">Chưa có điều chỉnh nào. Giờ dùng đang bằng số máy chủ ghi.</p>';
    const ok = head + '<section class="grid g2"><article class="card"><h2>Thiết bị và phiên</h2>' + devTbl + '</article><article class="card"><h2>Lịch sử lease 90 ngày</h2>' + hTbl + '</article></section>' +
      '<section class="card"><h2>' + L('Điều chỉnh giờ dùng', 'usage_adjustment') + '</h2>' + aTbl + '</section>';
    return { code: 'AD-S04', title: 'Chi tiết tài khoản ' + a.account_ref, body: R.stateWrap({ ok, skeleton: sk(120) + sk(260), emptyTitle: 'Tài khoản chưa có hoạt động nào', emptyHint: 'Chưa có thiết bị, phiên hay lease. Sau lần đăng nhập đầu tiên, dữ liệu xuất hiện ở đây.' }) };
  };

  /* ========== AD-S05 allowlist và blocked_v1 ========== */
  const emailOk = (v) => /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(v.trim());
  R.A['blocked.on'] = function (ds, el) {
    R.openDialog({
      title: 'Bật lại blocked_v1', icon: 'shield', body: '<p>Chặn lại mọi đăng nhập app từ bản v1 (không có tài khoản). Người dùng v1 phải nâng cấp. Admin và owner đều bật được.</p>',
      fields: [{ id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 }], confirm: 'Bật blocked_v1',
      onConfirm() { X.blocked_v1 = true; R.rerender('h1'); R.toast('Đã bật blocked_v1 (mô phỏng). Nhật ký: blocked_v1.enable.'); },
    }, el);
  };
  R.A['blocked.off'] = function (ds, el) {
    R.openDialog({
      title: 'Tắt blocked_v1', tone: 'danger', icon: 'alert',
      body: '<p>Tắt thì app v1 (chưa có tài khoản) được dùng dịch vụ trở lại. Chỉ owner tắt được. Cảnh báo Khẩn R-19 tới owner nếu máy chủ đang chạy thật.</p>' +
        '<div class="note"><b>Điều khoản Soniox (ToS §3 và §18):</b> mở lại cho bản v1 chỉ hợp lệ khi đã có sự đồng ý của Soniox về việc dùng chung khóa. Nhập mã tham chiếu văn bản đồng ý (V-1) bên dưới. Không có mã thì không tắt được.</div>',
      fields: [
        { id: 'f-p', type: 'phrase', label: 'Gõ cụm từ xác nhận', req: 'Gõ đúng TẮT BLOCKED_V1', phrase: 'TẮT BLOCKED_V1' },
        { id: 'f-c', type: 'text', label: 'Mã tham chiếu đồng ý của Soniox (V-1)', field: 'soniox_consent_ref [ĐỀ XUẤT]', req: 'Nhập mã tham chiếu (từ 6 ký tự)', minlen: 6, help: 'Ví dụ SNX-2026-0412. Chỉ lưu mã, không đính kèm hợp đồng.' },
        { id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 10 ký tự)', minlen: 10 }],
      confirm: 'Tắt blocked_v1',
      onConfirm() { X.blocked_v1 = false; R.rerender('h1'); R.toast('Đã tắt blocked_v1 (mô phỏng). Nhật ký: blocked_v1.disable.'); },
    }, el);
  };
  R.A['allow.add'] = function (ds, el) {
    R.openDialog({
      title: 'Thêm email vào allowlist', icon: 'plus', body: '<p>Chỉ email trong danh sách mới đăng nhập được app. Chưa gửi thư mời: người dùng tự đăng nhập bằng Google.</p>',
      fields: [{ id: 'f-e', type: 'text', mode: 'email', label: 'Email', field: 'email', req: 'Email hợp lệ và chưa có trong danh sách', validate: (v) => (!emailOk(v) ? 'Nhập email đúng dạng ten@mien.com' : X.allow.some((a) => a.email === v.trim().toLowerCase()) ? 'Email này đã có trong allowlist' : '') }],
      confirm: 'Thêm vào allowlist',
      onConfirm(v) { X.allow.push({ email: v['f-e'].trim().toLowerCase(), added_by: S.role + '@mau.example', added_at: '07/12/2026 19:42', account_ref: null, registered: false }); X.allow_total += 1; R.rerender('h1'); R.toast('Đã thêm ' + v['f-e'] + ' (mô phỏng). Nhật ký: allowlist.add.'); },
    }, el);
  };
  R.A['allow.remove'] = function (ds, el) {
    const row = X.allow.find((a) => a.email === ds.id); if (!row) return;
    R.openDialog({
      title: 'Gỡ ' + row.email + ' khỏi allowlist', tone: 'danger', icon: 'trash',
      body: '<p>Email này sẽ không đăng nhập được nữa. Danh sách không được để trống: hiện còn ' + X.allow.length + ' email trong mẫu.</p>',
      fields: [
        { id: 'f-s', type: 'check', label: 'Thu hồi phiên và ngắt lease đang chạy của email này', field: 'revoke_and_end', checked: true, help: 'Mặc định bật. Bỏ chọn thì phiên đang mở còn dùng được đến khi hết hạn.' },
        { id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 }],
      confirm: 'Gỡ khỏi allowlist',
      onConfirm(v) { X.allow = X.allow.filter((a) => a.email !== row.email); X.allow_total -= 1; if (v['f-s'] && row.account_ref) { X.sessions_revoked[row.account_ref] = true; D.leases = D.leases.filter((l) => l.account_ref !== row.account_ref); } R.rerender('h1'); R.toast('Đã gỡ ' + row.email + ' (mô phỏng). Nhật ký: allowlist.remove.'); },
    }, el);
  };
  SC.allowlist = function () {
    const real = X.backend === 'real', on = X.blocked_v1, env = X.env_block;
    let offBtn;
    if (S.role === 'viewer') offBtn = lockedBtn('Tắt blocked_v1', wait('owner'), 'sm', 'shield');
    else if (S.role === 'admin') offBtn = lockedBtn('Tắt blocked_v1', 'Admin chỉ bật được, không tắt được (máy chủ trả 403 forbidden). Nhờ owner.', 'sm', 'shield');
    else if (env) offBtn = lockedBtn('Tắt blocked_v1', 'Biến môi trường RLT_ACCOUNT_BLOCKED_V1 đang giữ công tắc bật. Bảng điều khiển không tắt được: đổi trên máy chủ rồi khởi động lại.', 'sm', 'shield');
    else offBtn = '<button type="button" class="btn sm danger" data-act="blocked.off">' + ic('alert') + 'Tắt blocked_v1</button>';
    const onBtn = R.actBtn('blocked_v1.enable', 'Bật blocked_v1', 'data-act="blocked.on"', 'sm', 'shield');
    const backendBanner = real ? '<div class="banner err" role="status">' + ic('alert') + '<div><b>Máy chủ đang chạy THẬT</b> (<code>backend_mode = real</code>). Mọi thay đổi ở đây tác động tới người dùng thật.</div></div>' : '<div class="banner warn" role="status">' + ic('info') + '<div><b>Máy chủ đang MÔ PHỎNG</b> (<code>backend_mode = simulated</code>). Công tắc đổi được nhưng cờ chưa có hiệu lực với người dùng thật.</div></div>';
    const envBanner = env ? '<div class="banner err" role="alert">' + ic('lock') + '<div><b>Biến môi trường <code>RLT_ACCOUNT_BLOCKED_V1</code> đang bật công tắc.</b> Bảng điều khiển không tắt được; owner phải đổi cấu hình máy chủ rồi khởi động lại. Công tắc vẫn bật lại được nếu đang tắt.</div></div>' : '';
    const sw = '<section class="card' + (on ? '' : ' alert') + '"><h2>' + L('Công tắc blocked_v1', 'blocked_v1') + '</h2><p class="lvbig" role="status"><span class="led ' + (on ? 'ok' : 'bad') + '" aria-hidden="true"></span>' + (on ? 'Đang BẬT: app v1 bị chặn' : 'Đang TẮT: app v1 dùng được') + '</p>' +
      '<p class="mut">Khi bật, bản app v1 (không có tài khoản) không lấy được lease. Tắt chỉ khi đã có đồng ý của Soniox (V-1). Admin và owner đều bật được; <b>chỉ owner tắt được</b>.</p>' +
      '<div class="row">' + (on ? offBtn : onBtn + offBtn) + '</div></section>';
    const rows = X.allow.map((a) => '<tr><td>' + esc(a.email) + '</td><td>' + esc(a.added_by) + '</td><td class="mono">' + a.added_at + '</td><td>' + (a.registered ? chip('đã đăng ký', 'ok', 'check') + ' <a class="lk mono" href="#/tai-khoan/' + a.account_ref + '">' + a.account_ref + '</a>' : chip('chưa đăng ký', '', 'circle')) + '</td><td>' + (X.allow.length <= 1 ? lockedBtn('Gỡ', 'Không được để allowlist trống: còn một email cuối cùng.', 'sm', 'trash') : R.actBtn('allowlist.edit', 'Gỡ', 'data-act="allow.remove" data-id="' + esc(a.email) + '"', 'sm', 'trash')) + '</td></tr>').join('');
    const ok = backendBanner + envBanner + '<section class="grid g21"><article class="card"><div class="ph2"><h2>' + L('Allowlist', 'in_allowlist') + '</h2><span class="sp"></span>' + R.actBtn('allowlist.edit', 'Thêm email', 'data-act="allow.add"', 'sm primary', 'plus') + '</div><p class="mut sm" aria-live="polite">Hiện ' + X.allow.length + ' trên ' + n(X.allow_total) + ' email (mẫu rút gọn). Không được để danh sách trống.</p>' +
      '<div class="tscroll" tabindex="0" role="region" aria-label="Bảng allowlist, cuộn ngang được"><table class="t"><caption class="sr">Danh sách email được phép đăng nhập app</caption><thead><tr>' + [['email', 'Email'], ['added_by', 'Thêm bởi'], ['added_at', 'Thêm lúc'], ['registered', 'Đăng ký']].map((c) => '<th scope="col">' + L(c[1], c[0]) + '</th>').join('') + '<th scope="col">Thao tác</th></tr></thead><tbody>' + rows + '</tbody></table></div></article>' + sw + '</section>';
    return {
      code: 'AD-S05', body: R.stateWrap({ ok, skeleton: sk(60) + sk(240), emptyTitle: 'Allowlist đang trống', emptyHint: 'Không ai đăng nhập được app v3. Thêm ít nhất một email. (Trạng thái này chỉ xảy ra lúc mới cài.)' }),
      mbx: '<label class="rd"><input type="checkbox" id="mb-real"' + (real ? ' checked' : '') + '><span>máy chủ thật</span></label><label class="rd"><input type="checkbox" id="mb-env"' + (env ? ' checked' : '') + '><span>env chặn blocked_v1</span></label>',
    };
  };

  /* ========== AD-S08 phút dùng ========== */
  const colChart = (vals, labels, o) => {
    const W = 600, H = 200, pl = 52, pr = 12, pt = 14, pb = 28, mx = o.max, bw = ((W - pl - pr) / vals.length) * 0.62;
    const x = (i) => pl + ((W - pl - pr) * (i + 0.5)) / vals.length, y = (v) => pt + (H - pt - pb) * (1 - v / mx);
    let g = '';
    for (let t = 0; t <= 4; t++) { const v = (mx * t) / 4; g += '<line class="gl" x1="' + pl + '" x2="' + (W - pr) + '" y1="' + y(v).toFixed(1) + '" y2="' + y(v).toFixed(1) + '"/><text class="ax" x="' + (pl - 6) + '" y="' + (y(v) + 4).toFixed(1) + '" text-anchor="end">' + n(v) + '</text>'; }
    vals.forEach((v, i) => { const today = o.today === i; g += '<rect class="col' + (today ? ' today' : '') + '" x="' + (x(i) - bw / 2).toFixed(1) + '" y="' + y(v).toFixed(1) + '" width="' + bw.toFixed(1) + '" height="' + (H - pb - y(v)).toFixed(1) + '"><title>' + labels[i] + ': ' + n(v) + ' giây' + (today ? ' (chưa trọn ngày)' : '') + '</title></rect><text class="ax" x="' + x(i).toFixed(1) + '" y="' + (H - 9) + '" text-anchor="middle">' + labels[i].slice(0, 5) + '</text>'; });
    if (o.cap) g += '<line class="cap" x1="' + pl + '" x2="' + (W - pr) + '" y1="' + y(o.cap).toFixed(1) + '" y2="' + y(o.cap).toFixed(1) + '"/><text class="axw" x="' + (pl + 6) + '" y="' + (y(o.cap) - 5).toFixed(1) + '">' + o.capLabel + '</text>';
    return '<div class="chart" role="img" aria-label="' + esc(o.alt) + '"><svg viewBox="0 0 ' + W + ' ' + H + '" role="presentation">' + g + '</svg></div>';
  };
  SC['phut-dung'] = function () {
    const tab = S.tabs.pd || 'ngay';
    const tabs = [['ngay', 'Theo ngày'], ['thang', 'Theo tháng'], ['nguoi', 'Theo người']];
    const tl = '<div role="tablist" class="tabs" aria-label="Cách xem phút dùng">' + tabs.map((t) => '<button role="tab" type="button" id="tab-pd-' + t[0] + '" aria-selected="' + (tab === t[0]) + '" tabindex="' + (tab === t[0] ? 0 : -1) + '" data-tab="pd:' + t[0] + '">' + t[1] + '</button>').join('') + '</div>';
    let panel;
    const price = D.budget.price_high_usd_per_hour;
    if (tab === 'ngay') {
      const v = SERIES.used_seconds_day.vals, lab = R.DAY_LABELS;
      const rows = v.map((s, i) => { const d = i ? R.delta(s, v[i - 1], 'flat', (x) => n(x)) : null; return '<tr><th scope="row" class="mono">' + lab[i] + (i === NOW ? ' <span class="chip warn">chưa trọn ngày</span>' : '') + '</th><td class="num">' + n(s) + '</td><td class="num">' + n(Math.round(s / 60)) + '</td><td class="num">' + hm(s) + '</td><td class="num">' + usd((s / 3600) * price) + '</td><td class="num">' + usd((s / 3600) * D.budget.price_low_usd_per_hour) + '</td><td class="num">' + (d ? H.dB(d) : 'n/a') + '</td></tr>'; }).join('');
      panel = '<p class="note-est wide"><span class="tag mo">MÔ PHỎNG</span> Ngày tính theo <b>UTC</b>: ' + esc(R.UTCNOTE) + '. Cột hôm nay (' + String(new Date().getUTCDate()).padStart(2, '0') + '/' + String(new Date().getUTCMonth() + 1).padStart(2, '0') + ') <b>chưa trọn ngày</b>, vẽ viền nét đứt.</p><section class="card">' +
        colChart(v, lab, { max: 48000, today: NOW, cap: Math.round((D.budget.budget_day_usd / price) * 3600), capLabel: 'trần ngày ' + n(Math.round((D.budget.budget_day_usd / price) * 3600)) + ' giây', alt: 'Biểu đồ cột giây dùng 14 ngày, cao nhất hôm nay 36.300 giây chưa trọn ngày. Số liệu đầy đủ ở bảng bên dưới.' }) +
        '<ul class="legend"><li><svg class="lgs" viewBox="0 0 16 16"><rect x="3" y="3" width="10" height="11" class="col"/></svg>Ngày trọn</li><li><svg class="lgs" viewBox="0 0 16 16"><rect x="3" y="3" width="10" height="11" class="col today"/></svg>Hôm nay, chưa trọn ngày</li><li><svg class="lgs" viewBox="0 0 16 16"><path class="cap" d="M0 8h16"/></svg>Trần chi ngày quy ra giây</li></ul></section>' +
        '<section class="card"><h2>' + L('Giây dùng theo ngày', 'used_seconds_day') + '</h2><div class="tscroll" tabindex="0" role="region" aria-label="Bảng phút dùng theo ngày, cuộn ngang được"><table class="t"><caption class="sr">Giây dùng và chi ước tính 14 ngày, so với ngày liền trước</caption><thead><tr><th scope="col">Ngày (UTC)</th><th scope="col" class="num">Giây</th><th scope="col" class="num">Phút</th><th scope="col" class="num">Giờ phút</th><th scope="col" class="num">' + L('Chi (giá cao)', 'est_cost_usd_day') + '</th><th scope="col" class="num">Chi (giá thấp)</th><th scope="col" class="num">So ngày trước</th></tr></thead><tbody>' + rows + '</tbody></table></div><p class="mut sm">Giá cao ' + n(price, 2) + ' và giá thấp ' + n(D.budget.price_low_usd_per_hour, 2) + ' USD mỗi giờ. Chi là ước tính, chưa đối soát với Soniox. Chênh so ngày trước trung tính (giây dùng không xấu hay tốt), riêng hôm nay lệch lên vì chưa trọn ngày.</p></section>';
    } else if (tab === 'thang') {
      const tr = R.SEED.TREND.metrics.used_seconds_day.vals, nov = tr.slice(0, 28).reduce((s, x) => s + (x || 0), 0), dec = TODAY.month_used;
      const rows = [['12/2026 (đến 07/12, chưa trọn tháng)', dec, TODAY.month_cost, true], ['11/2026 (từ 03/11, có dữ liệu 28 ngày)', nov, (nov / 3600) * price, false]].map((r) => '<tr><th scope="row">' + r[0] + '</th><td class="num">' + n(r[1]) + '</td><td class="num">' + hm(r[1]) + '</td><td class="num">' + usd(r[2]) + '</td><td class="num">' + usd(D.budget.budget_month_usd) + '</td><td class="num">' + n(ratio(r[2], D.budget.budget_month_usd), 1) + '%</td></tr>').join('');
      panel = '<p class="note-est wide">Tháng hiện tại chưa trọn tháng. Tổng tháng này khớp ' + n(TODAY.month_used) + ' giây ở màn Tổng quan.</p><section class="card"><div class="tscroll" tabindex="0" role="region" aria-label="Bảng phút dùng theo tháng"><table class="t"><caption class="sr">Giây dùng và chi theo tháng</caption><thead><tr><th scope="col">Tháng (UTC)</th><th scope="col" class="num">Giây</th><th scope="col" class="num">Giờ phút</th><th scope="col" class="num">Chi ước tính</th><th scope="col" class="num">' + L('Trần tháng', 'budget_month_usd') + '</th><th scope="col" class="num">Đã dùng trần</th></tr></thead><tbody>' + rows + '</tbody></table></div></section>';
    } else {
      const list = D.accounts.filter((a) => a.used_seconds_month > 0).sort((a, b) => b.used_seconds_month - a.used_seconds_month);
      const rows = list.map((a) => { const sh = ratio(a.used_seconds_month, TODAY.month_used); return '<tr><td class="mono"><a class="lk" href="#/tai-khoan/' + a.account_ref + '">' + a.account_ref + '</a></td><td>' + esc(a.email) + '</td><td class="num">' + n(a.used_seconds_today) + '</td><td class="num">' + n(a.used_seconds_month) + '</td><td class="num">' + hm(a.used_seconds_month) + '</td><td class="num">' + n(sh, 1) + '%' + H.bar(sh, '') + '</td></tr>'; }).join('');
      panel = '<section class="card"><div class="tscroll" tabindex="0" role="region" aria-label="Bảng phút dùng theo người, cuộn ngang được"><table class="t"><caption class="sr">Phút dùng theo tài khoản, xếp theo giây dùng tháng này</caption><thead><tr><th scope="col">Mã</th><th scope="col">Email</th><th scope="col" class="num">Hôm nay (giây)</th><th scope="col" class="num">' + L('Tháng (giây)', 'used_seconds_month') + '</th><th scope="col" class="num">Giờ phút</th><th scope="col" class="num">Tỉ trọng tháng</th></tr></thead><tbody>' + rows + '</tbody><tfoot><tr><th scope="row" colspan="2">Cộng ' + list.length + ' tài khoản có dùng</th><td class="num">' + n(list.reduce((s, a) => s + a.used_seconds_today, 0)) + '</td><td class="num">' + n(list.reduce((s, a) => s + a.used_seconds_month, 0)) + '</td><td colspan="2"></td></tr></tfoot></table></div><p class="mut sm">Tổng khớp ' + n(TODAY.used) + ' giây hôm nay và ' + n(TODAY.month_used) + ' giây tháng ở màn Tổng quan.</p></section>';
    }
    const ok = tl + '<div role="tabpanel" aria-labelledby="tab-pd-' + tab + '" class="panel" tabindex="0">' + panel + '</div>';
    return { code: 'AD-S08', body: R.stateWrap({ ok, skeleton: sk(220) + sk(160), emptyTitle: 'Chưa có phút dùng nào', emptyHint: 'Chưa có lease nào kết thúc. Phút dùng xuất hiện sau lease đầu tiên.' }) };
  };

  /* ========== AD-S09 hạn mức từng người ========== */
  const maxAdminDay = () => DEF().cap_day_seconds * DEF().admin_quota_multiplier, maxAdminMonth = () => DEF().cap_month_seconds * DEF().admin_quota_multiplier;
  R.A['quota.default'] = function (ds, el) {
    R.openDialog({
      title: 'Sửa hạn mức mặc định', icon: 'gauge', body: '<p>Áp cho mọi người chưa có hạn mức riêng. Chỉ owner sửa. Có hiệu lực từ ngày UTC kế tiếp cho hạn ngày, ngay cho hạn tháng.</p>',
      fields: [
        { id: 'f-d', type: 'text', mode: 'numeric', label: 'Hạn mức ngày (giây)', field: 'cap_day_seconds', value: String(DEF().cap_day_seconds), req: 'Ngày: số nguyên từ 0 đến 86.400', validate: (v) => { const x = parseInt10(v); return !isFinite(x) || x < 0 ? 'Nhập số nguyên không âm' : x > 86400 ? 'Tối đa 86.400 giây (24 giờ)' : ''; } },
        { id: 'f-m', type: 'text', mode: 'numeric', label: 'Hạn mức tháng (giây)', field: 'cap_month_seconds', value: String(DEF().cap_month_seconds), req: 'Tháng: không nhỏ hơn ngày, tối đa 2.678.400', validate: (v, get) => { const x = parseInt10(v); return !isFinite(x) || x < 0 ? 'Nhập số nguyên không âm' : x > 2678400 ? 'Tối đa 2.678.400 giây (31 ngày)' : x < parseInt10(get('f-d')) ? 'Hạn tháng phải không nhỏ hơn hạn ngày' : ''; } },
        { id: 'f-w', type: 'text', mode: 'decimal', label: 'Ngưỡng cảnh báo (tỉ lệ 0,5 đến 0,99)', field: 'cap_warn_ratio', value: n(DEF().cap_warn_ratio, 2), req: 'Ngưỡng cảnh báo từ 0,5 đến 0,99', validate: (v) => { const x = parseFloat(String(v).replace(',', '.')); return !isFinite(x) || x < 0.5 || x > 0.99 ? 'Nhập số từ 0,5 đến 0,99' : ''; } },
        { id: 'f-t', type: 'text', mode: 'numeric', label: 'Giờ dùng thử (giây)', field: 'H_trial', value: String(DEF().H_trial), req: 'Dùng thử: số nguyên không âm', validate: (v) => (!isFinite(parseInt10(v)) || parseInt10(v) < 0 ? 'Nhập số nguyên không âm' : '') },
        { id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 }],
      confirm: 'Lưu mặc định',
      onConfirm(v) { Object.assign(DEF(), { cap_day_seconds: parseInt10(v['f-d']), cap_month_seconds: parseInt10(v['f-m']), cap_warn_ratio: parseFloat(String(v['f-w']).replace(',', '.')), H_trial: parseInt10(v['f-t']) }); R.rerender('h1'); R.toast('Đã lưu hạn mức mặc định (mô phỏng). Nhật ký: quota.default_update.'); },
    }, el);
  };
  R.A['quota.override'] = function (ds, el) {
    const a = acct(ds.id); if (!a) return; const admin = S.role === 'admin';
    const o = override(a.account_ref);
    R.openDialog({
      title: 'Hạn mức riêng cho ' + a.account_ref, icon: 'gauge',
      body: '<p>' + esc(a.email) + '. Để trống một ô là giữ mặc định. Đặt <b>0</b> nghĩa là <b>chặn dùng</b>, không phải không giới hạn.</p>' + (admin ? '<div class="note"><b>Vai admin:</b> chỉ nâng tối đa gấp ' + DEF().admin_quota_multiplier + ' lần mặc định (ngày ' + n(maxAdminDay()) + ' giây, tháng ' + n(maxAdminMonth()) + ' giây). Vượt thì máy chủ trả 403 <code>quota_above_admin_limit</code>; nhờ owner.</div>' : '<p class="mut sm">Vai owner: chỉ bị giới hạn ngày tối đa 86.400 giây, tháng tối đa 2.678.400 giây.</p>'),
      fields: [
        { id: 'f-d', type: 'text', mode: 'numeric', label: 'Hạn mức ngày (giây)', field: 'cap_day_seconds', value: o && R.isNum(o.cap_day_seconds) ? String(o.cap_day_seconds) : '', req: 'Ngày: trống hoặc số nguyên trong giới hạn của vai', validate: (v) => { if (!String(v).trim()) return ''; const x = parseInt10(v); return !isFinite(x) || x < 0 ? 'Nhập số nguyên không âm' : x > 86400 ? 'Tối đa 86.400 giây' : admin && x > maxAdminDay() ? 'Vượt giới hạn admin (' + n(maxAdminDay()) + ' giây): quota_above_admin_limit' : ''; } },
        { id: 'f-m', type: 'text', mode: 'numeric', label: 'Hạn mức tháng (giây)', field: 'cap_month_seconds', value: o && R.isNum(o.cap_month_seconds) ? String(o.cap_month_seconds) : '', req: 'Tháng: trống hoặc số nguyên trong giới hạn của vai', validate: (v) => { if (!String(v).trim()) return ''; const x = parseInt10(v); return !isFinite(x) || x < 0 ? 'Nhập số nguyên không âm' : x > 2678400 ? 'Tối đa 2.678.400 giây' : admin && x > maxAdminMonth() ? 'Vượt giới hạn admin (' + n(maxAdminMonth()) + ' giây): quota_above_admin_limit' : ''; } },
        { id: 'f-x', type: 'text', mode: 'text', label: 'Hết hiệu lực (dd/mm/yyyy, trống = không hết)', field: 'expires_at [ĐỀ XUẤT]', value: o ? o.expires_at : '', req: 'Ngày hết hạn đúng dạng dd/mm/yyyy hoặc để trống', validate: (v) => (!String(v).trim() || /^\d{2}\/\d{2}\/\d{4}$/.test(v.trim()) ? '' : 'Nhập dạng 10/12/2026') },
        { id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 }],
      confirm: 'Lưu hạn mức riêng',
      onConfirm(v) {
        const d = String(v['f-d']).trim() ? parseInt10(v['f-d']) : null, m = String(v['f-m']).trim() ? parseInt10(v['f-m']) : null;
        const cur = override(a.account_ref); const rec = { account_ref: a.account_ref, email: a.email, cap_day_seconds: d, cap_month_seconds: m, trial_seconds: null, expires_at: v['f-x'].trim(), set_by: S.role + '@mau.example', set_at: '07/12 19:42', reason: v['f-r'] };
        if (cur) Object.assign(cur, rec); else X.overrides.push(rec); R.rerender('h1'); R.toast('Đã lưu hạn mức riêng ' + a.account_ref + ' (mô phỏng). Nhật ký: quota.override_set.');
      },
    }, el);
  };
  R.A['quota.clear'] = function (ds, el) {
    const a = acct(ds.id), o = override(ds.id); if (!a || !o) return;
    R.openDialog({
      title: 'Xóa hạn mức riêng của ' + a.account_ref, icon: 'trash', body: '<p>' + esc(a.email) + ' trở về hạn mức mặc định (ngày ' + n(DEF().cap_day_seconds) + ' giây, tháng ' + n(DEF().cap_month_seconds) + ' giây).</p>',
      fields: [{ id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 }], confirm: 'Xóa hạn mức riêng',
      onConfirm() { X.overrides = X.overrides.filter((x) => x.account_ref !== a.account_ref); R.rerender('h1'); R.toast('Đã xóa hạn mức riêng (mô phỏng). Nhật ký: quota.override_clear.'); },
    }, el);
  };
  SC['han-muc'] = function () {
    const d = DEF();
    const defCard = '<section class="card"><div class="ph2"><h2>Hạn mức mặc định</h2><span class="sp"></span>' + R.actBtn('quota.default', 'Sửa mặc định', 'data-act="quota.default"', 'sm', 'gauge') + '</div><dl class="kv wide">' + [['cap_day_seconds', 'Ngày', n(d.cap_day_seconds) + ' giây (' + hm(d.cap_day_seconds) + ')'], ['cap_month_seconds', 'Tháng', n(d.cap_month_seconds) + ' giây (' + hm(d.cap_month_seconds) + ')'], ['cap_warn_ratio', 'Ngưỡng cảnh báo', n(d.cap_warn_ratio * 100, 0) + '%'], ['H_trial', 'Giờ dùng thử', n(d.H_trial) + ' giây (' + hm(d.H_trial) + ')'], ['admin_quota_multiplier', 'Trần admin được nâng', 'gấp ' + d.admin_quota_multiplier + ' lần: ' + n(maxAdminDay()) + ' giây/ngày']].map((r) => '<div><dt>' + L(r[1], r[0]) + '</dt><dd>' + esc(r[2]) + '</dd></div>').join('') + '</dl><p class="mut sm">Owner sửa mặc định (ngày tối đa 86.400 giây, tháng tối đa 2.678.400 giây). Admin đặt hạn riêng cho từng người, tối đa gấp đôi mặc định.</p></section>';
    const rows = D.accounts.filter((a) => !isDel(a)).map((a) => {
      const day = effDay(a.account_ref), used = a.used_seconds_today + adjTotal(a.account_ref), p = ratio(used, day), o = override(a.account_ref);
      return '<tr data-text="' + esc(((a.email || '') + ' ' + a.account_ref).toLowerCase()) + '" data-p="' + (R.isNum(p) ? p : 0) + '"><td class="mono"><a class="lk" href="#/tai-khoan/' + a.account_ref + '">' + a.account_ref + '</a></td><td>' + esc(a.email) + '</td><td>' + (a.plan === 'paid' ? 'Trả phí' : 'Dùng thử') + '</td><td class="num">' + n(day) + (o && R.isNum(o.cap_day_seconds) ? ' ' + chip('riêng', 'warn') : '') + '</td><td class="num">' + n(effMonth(a.account_ref)) + '</td><td class="num">' + n(used) + (adjTotal(a.account_ref) ? '<span class="pc">' + (adjTotal(a.account_ref) > 0 ? '+' : '−') + n(Math.abs(adjTotal(a.account_ref))) + ' chỉnh tay</span>' : '') + '<span class="pc ' + H.pctCls(p) + '">' + (R.isNum(p) ? n(p, 0) + '%' : 'n/a') + '</span></td><td class="mono">' + (o && o.expires_at ? o.expires_at : '-') + '</td><td class="act">' + R.actBtn('quota.override', o ? 'Sửa hạn riêng' : 'Đặt hạn riêng', 'data-act="quota.override" data-id="' + a.account_ref + '"', 'sm', 'gauge') + (o ? R.actBtn('quota.override', 'Xóa', 'data-act="quota.clear" data-id="' + a.account_ref + '"', 'sm', 'trash') : '') + R.actBtn('usage.adjust', 'Chỉnh giờ', 'data-act="usage.adjust" data-id="' + a.account_ref + '"', 'sm', 'clock') + '</td></tr>';
    }).join('');
    const tbl = '<div class="toolbar"><label class="fl"><span>Tìm email hoặc mã</span><input id="q2" type="search" class="fld" autocomplete="off" placeholder="vd minh.tran"></label><label class="ck"><input id="f802" type="checkbox"><span>Từ 80% hạn mức ngày</span></label><span class="cnt" aria-live="polite" id="cnt2">' + D.accounts.filter((a) => !isDel(a)).length + ' tài khoản đang hiện</span></div>' +
      '<div class="tscroll" tabindex="0" role="region" aria-label="Bảng hạn mức từng người, cuộn ngang được"><table class="t" id="qt"><caption class="sr">Hạn mức hiệu lực của từng tài khoản và thao tác</caption><thead><tr>' + [['account_ref', 'Mã'], ['email', 'Email'], ['plan', 'Gói'], ['cap_day_seconds', 'Hạn ngày (giây)'], ['cap_month_seconds', 'Hạn tháng (giây)'], ['used_seconds_today', 'Đã dùng hôm nay'], ['expires_at', 'Hết hạn riêng']].map((c, i) => '<th scope="col"' + (i >= 3 && i <= 5 ? ' class="num"' : '') + '>' + L(c[1], c[0]) + '</th>').join('') + '<th scope="col">Thao tác</th></tr></thead><tbody>' + rows + '</tbody></table></div><p class="mut sm">Chỉnh giờ ghi vào <code>usage_adjustment</code> (nguồn manual), cần lý do từ 10 ký tự, có trong nhật ký kiểm toán.</p>';
    const ok = defCard + '<section class="card"><h2>Hạn mức từng người</h2>' + tbl + '</section>';
    return {
      code: 'AD-S09', body: R.stateWrap({ ok, skeleton: sk(120) + sk(220), emptyTitle: 'Chưa có tài khoản nào', emptyHint: 'Hạn mức riêng đặt được sau khi có tài khoản.' }),
      after(app) {
        const q = app.querySelector('#q2'); if (!q) return;
        const f = () => { const t = q.value.trim().toLowerCase(), h = app.querySelector('#f802').checked; let c = 0; app.querySelectorAll('#qt tbody tr').forEach((tr) => { const s = (!t || tr.dataset.text.indexOf(t) >= 0) && (!h || +tr.dataset.p >= 80); tr.hidden = !s; if (s) c++; }); app.querySelector('#cnt2').textContent = c + ' tài khoản đang hiện'; };
        q.addEventListener('input', f); app.querySelector('#f802').addEventListener('change', f);
      },
    };
  };

  H.colChart = colChart;
  /* Danh sách tài khoản gốc của v3a được giữ làm SC._list (xem render.js: sTaiKhoan) */
})();
