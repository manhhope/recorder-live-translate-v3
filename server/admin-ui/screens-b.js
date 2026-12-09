/*
  screens-b.js - nhóm màn VẬN HÀNH và NHẬT KÝ: AD-S10 cảnh báo (4 tab), AD-S11 nhật ký kiểm toán, AD-S12 nhật ký đăng nhập thất bại.
  Kèm hai thành phần dùng chung: R.audit (ghi một dòng nhật ký mô phỏng) và H.bars (biểu đồ cột có khoảng trống, trục từ 0).
  Dữ liệu MÔ PHỎNG. Không chép vào code sản phẩm.
*/
(function () {
  'use strict';
  const R = RLT, H = R.H, { n, usd, esc, L, S, D, X } = R;
  const ic = R.ic, SC = H.SCREENS, sk = H.sk, SEED = R.SEED;
  const emailOk = (v) => /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(String(v).trim());
  const intIn = (v, lo, hi) => { const t = String(v).trim(); return /^\d+$/.test(t) && +t >= lo && +t <= hi; };
  const LVN = { T: 'Thông tin', C: 'Cảnh báo', K: 'Khẩn' }, LVI = { T: 'info', C: 'alert', K: 'stop' };
  const lvChip = (l) => '<span class="chip lv-' + l + '">' + ic(LVI[l]) + l + ' ' + LVN[l] + '</span>';
  const who = () => (S.role === 'owner' ? 'chu@mau.example' : S.role === 'admin' ? 'van.admin@mau.example' : 'xem@mau.example');

  /* ---------- Trạng thái thêm của mô phỏng (đặt lại cùng nút "Đặt lại dữ liệu mẫu") ---------- */
  const EXTRA = ['audit_extra', 'recipients', 'tests', 'antispam', 'javis_down'];
  const baseReset = R.A.reset;
  R.A.reset = function () { EXTRA.forEach((k) => { delete X[k]; }); return baseReset.apply(this, arguments); };
  const ensure = () => {
    if (!X.recipients) X.recipients = R.RECIPIENTS.map((r) => Object.assign({}, r));
    if (!X.tests) X.tests = { 'Quản trị viên A (admin)': { r: 'error', at: '06/12 22:10', msg: 'Javis không phản hồi sau 15 giây' } };
    if (!X.antispam) X.antispam = { warn: 60, urgent: 15, per_incident: 4, per_hour: 20, digest: '08:00', quiet: false, quiet_range: '' };
    if (!X.audit_extra) X.audit_extra = [];
  };
  /* Ghi một dòng vào nhật ký kiểm toán mô phỏng (hiện ở AD-S11, mới nhất trước) */
  R.audit = function (code, target, before, after, reason, result) {
    ensure();
    const k = X.audit_extra.length;
    X.audit_extra.unshift({ occurred_at: '2026-12-07T19:' + String(Math.min(59, 42 + k)).padStart(2, '0'), actor_email: who(), actor_role: S.role, action_code: code, target: target || '', before_value: before || '', after_value: after || '', reason: reason || '', result: result || 'ok', request_id: 'req_n' + (0x51a0 + k * 7).toString(16) });
  };

  /* ---------- Biểu đồ cột dùng chung (trục từ 0, có khoảng trống, vùng chưa có dữ liệu, cột hôm nay nét đứt) ---------- */
  /* vals[i]: số, null = ngày thiếu dữ liệu (để trống), undefined = trước khi hệ thống có dữ liệu. o: {max, yfmt, tip(i,v), ticks(i)->text|'', today, alt, noDataText} */
  H.bars = function (vals, o) {
    const W = 600, HT = 200, pl = o.pl || 46, pr = 10, pt = 14, pb = 28, N = vals.length, slot = (W - pl - pr) / N, bw = Math.max(1.6, slot * 0.66);
    const x = (i) => pl + slot * (i + 0.5), y = (v) => pt + (HT - pt - pb) * (1 - v / o.max);
    let g = '';
    for (let t = 0; t <= 4; t++) { const v = (o.max * t) / 4; g += '<line class="gl" x1="' + pl + '" x2="' + (W - pr) + '" y1="' + y(v).toFixed(1) + '" y2="' + y(v).toFixed(1) + '"/><text class="ax" x="' + (pl - 6) + '" y="' + (y(v) + 4).toFixed(1) + '" text-anchor="end">' + esc(o.yfmt(v)) + '</text>'; }
    let pre = 0; while (pre < N && vals[pre] === undefined) pre++;
    if (pre > 0) g += '<rect class="nodata" x="' + pl + '" y="' + pt + '" width="' + (slot * pre).toFixed(1) + '" height="' + (HT - pt - pb) + '"><title>' + esc(o.noDataText || 'chưa có dữ liệu') + '</title></rect>' + (slot * pre > 120 ? '<text class="axw" x="' + (pl + 8) + '" y="' + (pt + 16) + '">' + esc(o.noDataText || 'chưa có dữ liệu') + '</text>' : '');
    vals.forEach((v, i) => {
      if (v === undefined) return;
      if (v === null) { g += '<line class="gapx" x1="' + x(i).toFixed(1) + '" x2="' + x(i).toFixed(1) + '" y1="' + (pt + 6) + '" y2="' + (HT - pb) + '"><title>' + esc(o.tip(i, null)) + '</title></line>'; return; }
      const today = o.today === i;
      g += '<rect class="col' + (today ? ' today' : '') + '" x="' + (x(i) - bw / 2).toFixed(1) + '" y="' + y(v).toFixed(1) + '" width="' + bw.toFixed(1) + '" height="' + Math.max(0, HT - pb - y(v)).toFixed(1) + '"><title>' + esc(o.tip(i, v)) + '</title></rect>';
    });
    for (let i = 0; i < N; i++) { const t = o.ticks(i); if (t) g += '<text class="ax" x="' + x(i).toFixed(1) + '" y="' + (HT - 9) + '" text-anchor="middle">' + esc(t) + '</text>'; }
    return '<div class="chart" role="img" aria-label="' + esc(o.alt) + '"><svg viewBox="0 0 ' + W + ' ' + HT + '" role="presentation">' + g + '</svg></div>';
  };

  /* ========== AD-S10 cảnh báo (4 tab) ========== */
  const addrMask = (ch, v) => (ch === 'zalo' ? 'zalo:***' + v.slice(-4) : v.replace(/^(.).*(@.*)$/, '$1***$2'));
  R.A['rule.edit'] = function (ds, el) {
    const r = D.rules.find((x) => x.rule_id === ds.id); if (!r) return;
    R.openDialog({
      title: 'Sửa luật ' + r.rule_id, icon: 'bell', body: '<p>' + esc(r.rule_name) + '. Ngưỡng và mức đổi qua cấu hình, hiệu lực trong 60 giây, không cần phát hành lại máy chủ. Ngưỡng sai dạng thì máy chủ dùng mặc định.</p><p class="mut sm">Ngưỡng hiện tại: <code>' + esc(r.threshold) + '</code></p>',
      fields: [
        { id: 'f-t', type: 'text', label: 'Ngưỡng mới', field: 'threshold', value: r.threshold, req: 'Ngưỡng từ 3 ký tự', minlen: 3 },
        { id: 'f-l', type: 'select', label: 'Mức', field: 'level', req: 'Chọn mức', options: [['T', 'T Thông tin (không đẩy, vào tóm tắt ngày)'], ['C', 'C Cảnh báo'], ['K', 'K Khẩn']] },
        { id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 }],
      confirm: 'Lưu luật',
      onConfirm(v) { const old = r.threshold + ' / ' + r.level; r.threshold = v['f-t'].trim(); r.level = v['f-l']; R.audit('alert.rule_update', r.rule_id, old, r.threshold + ' / ' + r.level, v['f-r']); R.rerender(null, '[data-act="rule.edit"][data-id="' + r.rule_id + '"]'); R.toast('Đã lưu luật ' + r.rule_id + ' (mô phỏng). Nhật ký: alert.rule_update.'); },
    }, el);
  };
  R.A['recipient.add'] = function (ds, el) {
    ensure();
    R.openDialog({
      title: 'Thêm người nhận cảnh báo', icon: 'plus', body: '<p>Chỉ owner sửa danh sách này. Thông tin xác thực của kênh gửi chỉ ghi vào, không đọc ra. Tin cảnh báo dùng mã mờ tài khoản, không chứa email đầy đủ.</p>',
      fields: [
        { id: 'f-n', type: 'text', label: 'Tên gọi', field: 'recipient_name', req: 'Tên gọi từ 2 ký tự', minlen: 2 },
        { id: 'f-c', type: 'select', label: 'Kênh', field: 'channel', req: 'Chọn kênh', options: [['zalo', 'Zalo qua Javis'], ['email', 'Email (đường dự phòng)']] },
        { id: 'f-a', type: 'text', label: 'Mã cuộc trò chuyện Zalo hoặc địa chỉ email', field: 'address', req: 'Địa chỉ đúng dạng của kênh đã chọn', validate: (v, get) => { const c = get('f-c'); if (!c) return 'Chọn kênh trước'; if (c === 'zalo') return /^\d{6,20}$/.test(v.trim()) ? '' : 'Mã Zalo là dãy 6 đến 20 chữ số'; return emailOk(v) ? '' : 'Nhập email đúng dạng ten@mien.com'; } },
        { id: 'f-t', type: 'text', mode: 'numeric', label: 'Loại Zalo: 0 = người, 1 = nhóm (để trống nếu email)', field: 'threadType', req: 'Zalo: 0 hoặc 1. Email: để trống', validate: (v, get) => { const c = get('f-c'); if (c === 'email') return v.trim() ? 'Email không có loại, để trống' : ''; return /^[01]$/.test(v.trim()) ? '' : 'Nhập 0 (người) hoặc 1 (nhóm)'; } },
        { id: 'f-l', type: 'select', label: 'Mức tối thiểu nhận được', field: 'min_level', req: 'Chọn mức tối thiểu', options: [['T', 'T Thông tin trở lên'], ['C', 'C Cảnh báo trở lên'], ['K', 'K Chỉ Khẩn']] }],
      confirm: 'Thêm người nhận',
      onConfirm(v) { const ch = v['f-c']; X.recipients.push({ recipient_name: v['f-n'].trim(), channel: ch === 'zalo' ? 'Zalo qua Javis' : 'Email (dự phòng)', address: addrMask(ch, v['f-a'].trim()), min_level: v['f-l'] }); R.audit('alert.recipient_update', v['f-n'].trim(), '', ch + ', mức ' + v['f-l'], ''); R.rerender('h1'); R.toast('Đã thêm ' + v['f-n'].trim() + ' (mô phỏng). Nhật ký: alert.recipient_update.'); },
    }, el);
  };
  R.A['recipient.remove'] = function (ds, el) {
    ensure(); const i = +ds.id, r = X.recipients[i]; if (!r) return;
    R.openDialog({
      title: 'Gỡ người nhận ' + r.recipient_name, tone: 'danger', icon: 'trash', body: '<p>Người này sẽ không nhận cảnh báo nữa. Chưa có ai nhận thì chỉ còn banner trên dashboard, không có tin ngoài.</p>',
      fields: [{ id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 }], confirm: 'Gỡ người nhận',
      onConfirm(v) { X.recipients.splice(i, 1); delete X.tests[r.recipient_name]; R.audit('alert.recipient_update', r.recipient_name, r.channel, 'đã gỡ', v['f-r']); R.rerender('h1'); R.toast('Đã gỡ ' + r.recipient_name + ' (mô phỏng).'); },
    }, el);
  };
  R.A['alert.test'] = function (ds, el) {
    ensure(); const i = +ds.id, r = X.recipients[i]; if (!r) return;
    R.openDialog({
      title: 'Gửi tin thử tới ' + r.recipient_name, icon: 'bell', body: '<p>Gửi một tin có ghi rõ <b>[TIN THỬ]</b> qua ' + esc(r.channel) + ' tới <code>' + esc(r.address) + '</code>. Kết quả (ok hoặc lỗi kèm lý do ngắn) hiện trong 15 giây. Tin thử không tính vào trần 20 tin mỗi giờ.</p>',
      fields: [], confirm: 'Gửi tin thử',
      onConfirm() {
        X.tests[r.recipient_name] = { r: 'pending', at: '07/12 19:42' };
        R.rerender(null, '[data-act="alert.test"][data-id="' + i + '"]');
        setTimeout(() => {
          const noAddr = /chưa đặt/.test(r.address), down = r.channel.indexOf('Zalo') === 0 && X.javis_down;
          const res = noAddr ? { r: 'error', msg: 'Chưa đặt địa chỉ hoặc khóa gửi email (làm sau)', sec: 1.1 } : down ? { r: 'error', msg: 'Javis không phản hồi sau 15 giây', sec: 15 } : { r: 'ok', msg: 'Đã gửi, nhận trả lời sau 2,4 giây', sec: 2.4 };
          X.tests[r.recipient_name] = Object.assign({ at: '07/12 19:42' }, res);
          R.audit('alert.test_send', r.recipient_name + ' (' + r.channel + ')', '', '', res.r === 'ok' ? '' : res.msg, res.r);
          R.rerender(null, '[data-act="alert.test"][data-id="' + i + '"]'); R.toast(res.r === 'ok' ? 'Tin thử tới ' + r.recipient_name + ': ok (mô phỏng).' : 'Tin thử tới ' + r.recipient_name + ': lỗi, ' + res.msg + '.');
        }, 700);
      },
    }, el);
  };
  R.A['antispam.edit'] = function (ds, el) {
    ensure(); const a = X.antispam;
    R.openDialog({
      title: 'Sửa chống spam', icon: 'bell-off', body: '<p>Mặc định là đề xuất, chưa đo (AC-AD15.4). Đổi có hiệu lực trong 60 giây. Bản tin Thông tin không đẩy ra ngoài, chỉ vào tóm tắt ngày.</p>',
      fields: [
        { id: 'f-w', type: 'text', mode: 'numeric', label: 'Khoảng lặng Cảnh báo (phút, 5 đến 1.440)', field: 'quiet_interval_warn_minutes', value: String(a.warn), req: 'Số nguyên từ 5 đến 1.440', validate: (v) => (intIn(v, 5, 1440) ? '' : 'Nhập số nguyên từ 5 đến 1.440') },
        { id: 'f-u', type: 'text', mode: 'numeric', label: 'Khoảng lặng Khẩn (phút, 1 đến 240)', field: 'quiet_interval_urgent_minutes', value: String(a.urgent), req: 'Số nguyên từ 1 đến 240', validate: (v) => (intIn(v, 1, 240) ? '' : 'Nhập số nguyên từ 1 đến 240') },
        { id: 'f-i', type: 'text', mode: 'numeric', label: 'Số tin Khẩn tối đa mỗi sự cố (1 đến 20)', field: 'urgent_max_per_incident', value: String(a.per_incident), req: 'Số nguyên từ 1 đến 20', validate: (v) => (intIn(v, 1, 20) ? '' : 'Nhập số nguyên từ 1 đến 20') },
        { id: 'f-h', type: 'text', mode: 'numeric', label: 'Trần tin mỗi giờ toàn kênh (5 đến 120)', field: 'channel_max_per_hour', value: String(a.per_hour), req: 'Số nguyên từ 5 đến 120', validate: (v) => (intIn(v, 5, 120) ? '' : 'Nhập số nguyên từ 5 đến 120') },
        { id: 'f-d', type: 'text', mode: 'text', label: 'Giờ gửi tóm tắt ngày (hh:mm, giờ Maputo)', field: 'daily_digest_time', value: a.digest, req: 'Đúng dạng hh:mm', validate: (v) => (/^([01]\d|2[0-3]):[0-5]\d$/.test(v.trim()) ? '' : 'Nhập đúng dạng hh:mm, ví dụ 08:00') },
        { id: 'f-q', type: 'check', label: 'Bật giờ yên tĩnh (chỉ Khẩn được gửi)', field: 'quiet_hours_enabled', checked: a.quiet },
        { id: 'f-qr', type: 'text', mode: 'text', label: 'Khoảng giờ yên tĩnh (hh:mm-hh:mm, chỉ cần khi bật)', field: 'quiet_hours', value: a.quiet_range, validate: (v, get) => { const on = document.getElementById('f-q').checked; if (!on) return ''; return /^([01]\d|2[0-3]):[0-5]\d-([01]\d|2[0-3]):[0-5]\d$/.test(v.trim()) ? '' : 'Bật giờ yên tĩnh thì nhập đúng dạng 22:00-06:00'; } },
        { id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 }],
      confirm: 'Lưu chống spam',
      onConfirm(v) { const old = JSON.stringify(a); Object.assign(a, { warn: +v['f-w'], urgent: +v['f-u'], per_incident: +v['f-i'], per_hour: +v['f-h'], digest: v['f-d'].trim(), quiet: !!v['f-q'], quiet_range: v['f-q'] ? v['f-qr'].trim() : '' }); R.audit('alert.channel_update', 'chống spam', old, JSON.stringify(a), v['f-r']); R.rerender(null, '[data-act="antispam.edit"]'); R.toast('Đã lưu chống spam (mô phỏng). Nhật ký: alert.channel_update.'); },
    }, el);
  };

  SC['canh-bao'] = function () {
    ensure();
    const tab = S.tabs.cb || 'luat', T = X.tests, a = X.antispam;
    const tabs = [['luat', 'Luật (' + D.rules.length + ' trên 23)'], ['nhan', 'Người nhận (' + X.recipients.length + ')'], ['spam', 'Chống spam'], ['kenh', 'Kênh và tóm tắt ngày']];
    const tablist = '<div role="tablist" class="tabs" aria-label="Nhóm cấu hình cảnh báo">' + tabs.map((t) => '<button role="tab" type="button" id="tab-' + t[0] + '" aria-selected="' + (tab === t[0]) + '" tabindex="' + (tab === t[0] ? 0 : -1) + '" data-tab="cb:' + t[0] + '">' + t[1] + '</button>').join('') + '</div>';
    const th = (cols) => '<thead><tr>' + cols.map((c) => '<th scope="col">' + (c[2] ? L(c[1], c[0]) : esc(c[1])) + '</th>').join('') + '</tr></thead>';
    const testsAll = Object.keys(T).map((k) => T[k]);
    const allFail = testsAll.length > 0 && X.recipients.length > 0 && X.recipients.every((r) => T[r.recipient_name] && T[r.recipient_name].r === 'error');
    let panel;
    if (tab === 'luat') {
      const rows = D.rules.map((r) => {
        const fixed = r.rule_id === 'R-19';
        const sw = R.can('alert.edit') && !fixed ? '<button type="button" role="switch" class="sw" aria-checked="' + r.enabled + '" aria-label="Bật luật ' + r.rule_id + '" data-act="rule.toggle" data-id="' + r.rule_id + '"><i></i></button>'
          : '<button type="button" role="switch" class="sw is-locked" aria-checked="' + r.enabled + '" aria-disabled="true" aria-label="Bật luật ' + r.rule_id + ' (khóa)" data-deny="' + esc(fixed ? 'R-19 là luật an toàn cố định: không tắt hẳn được, chỉ đổi người nhận.' : R.denyWhy('alert.edit')) + '"><i></i></button>';
        const edit = fixed ? '<button type="button" class="btn sm is-locked" aria-disabled="true" data-deny="R-19 là luật an toàn cố định: không sửa ngưỡng, không tắt.">' + ic('lock') + 'Sửa</button>' : R.actBtn('alert.edit', 'Sửa', 'data-act="rule.edit" data-id="' + r.rule_id + '"', 'sm', 'key');
        return '<tr data-lv="' + r.level + '"><td class="mono">' + r.rule_id + '</td><td>' + esc(r.rule_name) + (r.note ? '<br><span class="mut sm">' + esc(r.note) + '</span>' : '') + '</td><td class="mono thr">' + esc(r.threshold) + '</td><td>' + lvChip(r.level) + '</td><td>' + sw + ' <span class="mut sm">' + (r.enabled ? 'bật' : 'tắt') + '</span></td><td>' + (r.snoozed ? '<span class="chip warn">' + ic('bell-off') + 'im lặng ' + r.snoozed + ' giờ</span> ' : '') + '<span class="row">' + edit + R.actBtn('alert.snooze', 'Im lặng', 'data-act="alert.snooze" data-id="' + r.rule_id + '"', 'sm', 'bell-off') + '</span></td></tr>';
      }).join('');
      panel = (allFail ? '' : '') + '<div class="toolbar"><label class="fl"><span>Lọc theo mức</span><select id="cb-lv" class="fld"><option value="">Tất cả mức</option><option value="T">T Thông tin</option><option value="C">C Cảnh báo</option><option value="K">K Khẩn</option></select></label><span class="cnt" id="cb-cnt" aria-live="polite">' + D.rules.length + ' luật</span></div>' +
        '<div class="tscroll" tabindex="0" role="region" aria-label="Bảng luật, cuộn ngang được"><table class="t" id="cb-rules"><caption class="sr">Luật cảnh báo R-01 đến R-23. Owner sửa ngưỡng và mức. Admin chỉ tạm im lặng tối đa 24 giờ.</caption>' + th([['rule_id', 'Mã', 1], ['rule_name', 'Tên luật', 1], ['threshold', 'Ngưỡng', 1], ['level', 'Mức', 1], ['enabled', 'Bật', 1], ['snooze_hours', 'Sửa và tạm im lặng', 1]]) + '<tbody>' + rows + '</tbody></table></div>' +
        '<div class="note"><b>Sự kiện luôn báo tới owner</b> (AC-AD15.10), không có ngưỡng, không tắt, không im lặng được: tắt blocked_v1; dừng toàn bộ đổi trạng thái; thêm hoặc xóa allowlist; đổi trần chi; thu hồi mọi phiên; ngắt mọi lease; admin nâng hạn mức vượt mặc định; ghi nhận xoay khóa.</div>' +
        '<p class="mut sm">Owner sửa luật, ngưỡng, mức. Admin chỉ tạm im lặng một luật tối đa 24 giờ, tự hết hạn, không có nút tắt hẳn (AC-AD15.8). Viewer chỉ xem.</p>';
    } else if (tab === 'nhan') {
      const rows = X.recipients.map((r, i) => {
        const t = T[r.recipient_name];
        const tc = !t ? '<span class="mut sm">chưa thử</span>' : t.r === 'pending' ? '<span class="chip">' + ic('clock') + 'đang gửi…</span>' : t.r === 'ok' ? '<span class="chip ok">' + ic('check') + 'ok, ' + esc(t.at) + '</span><br><span class="mut sm">' + esc(t.msg) + '</span>' : '<span class="chip bad">' + ic('alert') + 'lỗi, ' + esc(t.at) + '</span><br><span class="mut sm">' + esc(t.msg) + '</span>';
        return '<tr><td>' + esc(r.recipient_name) + '</td><td>' + esc(r.channel) + '</td><td class="mono">' + esc(r.address) + '</td><td>' + lvChip(r.min_level) + '</td><td aria-live="polite">' + tc + '</td><td><span class="row">' + R.actBtn('alert.test', 'Gửi thử', 'data-act="alert.test" data-id="' + i + '"', 'sm', 'bell') + R.actBtn('alert.edit', 'Gỡ', 'data-act="recipient.remove" data-id="' + i + '"', 'sm', 'trash') + '</span></td></tr>';
      }).join('');
      panel = '<div class="ph2"><p class="mut sm">Zalo cần mã cuộc trò chuyện và loại (người hoặc nhóm). Email cần địa chỉ. Chưa đặt người nhận nào thì chỉ có banner trên dashboard, không gửi ra ngoài.</p><span class="sp"></span>' + R.actBtn('alert.edit', 'Thêm người nhận', 'data-act="recipient.add"', 'sm primary', 'plus') + '</div>' +
        '<div class="tscroll" tabindex="0" role="region" aria-label="Bảng người nhận, cuộn ngang được"><table class="t"><caption class="sr">Người nhận cảnh báo và kết quả gửi thử gần nhất</caption>' + th([['recipient_name', 'Người nhận', 1], ['channel', 'Kênh', 1], ['address', 'Địa chỉ (che bớt)', 1], ['min_level', 'Mức tối thiểu', 1], ['alert.test_send', 'Gửi thử gần nhất', 1], ['', 'Thao tác']]) + '<tbody>' + (rows || '<tr><td colspan="6" class="mut">Chưa có người nhận. Thêm ít nhất một người để nhận cảnh báo ngoài dashboard.</td></tr>') + '</tbody></table></div>' +
        '<p class="mut sm">Chỉ owner sửa danh sách và gửi thử (AC-AD15.2, AC-AD15.3). Tin thử ghi rõ là thử.</p>';
    } else if (tab === 'spam') {
      const kv = [['quiet_interval_warn_minutes', 'Khoảng lặng giữa hai cảnh báo (Cảnh báo)', a.warn + ' phút'], ['quiet_interval_urgent_minutes', 'Khoảng lặng giữa hai cảnh báo (Khẩn)', a.urgent + ' phút'], ['urgent_max_per_incident', 'Số tin Khẩn tối đa mỗi sự cố', a.per_incident + ' tin'], ['channel_max_per_hour', 'Trần tin mỗi giờ toàn kênh', a.per_hour + ' tin'], ['daily_digest_time', 'Giờ gửi tóm tắt ngày', a.digest + ' giờ Maputo'], ['quiet_hours_enabled', 'Giờ yên tĩnh', a.quiet ? 'bật, ' + a.quiet_range : 'tắt']];
      panel = '<dl class="kv wide">' + kv.map((r) => '<div><dt>' + L(r[1], r[0]) + '</dt><dd class="mono">' + esc(r[2]) + '</dd></div>').join('') + '</dl>' +
        '<div class="row">' + R.actBtn('alert.edit', 'Sửa chống spam', 'data-act="antispam.edit"', 'sm primary', 'key') + '</div>' +
        '<ul class="bul"><li>Cùng một luật và đối tượng: Cảnh báo chờ ' + a.warn + ' phút, Khẩn chờ ' + a.urgent + ' phút và tối đa ' + a.per_incident + ' tin cho một sự cố, sau đó gộp vào tóm tắt.</li><li>Vượt ' + a.per_hour + ' tin mỗi giờ thì gửi một tin "còn N cảnh báo bị gộp, xem dashboard".</li><li>Điều kiện hết thì gửi một tin "đã hết" cho Khẩn và Cảnh báo.</li><li>Thông tin không đẩy, chỉ vào tóm tắt ngày. Giờ yên tĩnh: chỉ Khẩn được gửi.</li></ul>' +
        '<p class="mut sm"><span class="tag est">ĐỀ XUẤT</span> Mọi giá trị mặc định là đề xuất, chưa đo (AC-AD15.4).</p>';
    } else {
      const zalo = X.recipients.some((r) => r.channel.indexOf('Zalo') === 0), mail = X.recipients.some((r) => r.channel.indexOf('Email') === 0 && !/chưa đặt/.test(r.address));
      panel = '<section class="grid g2"><article class="card"><h3>Kênh gửi</h3><dl class="kv wide"><div><dt>Zalo qua Javis</dt><dd>' + (zalo ? '<span class="chip ok">' + ic('check') + 'đã đặt</span>' : '<span class="chip">chưa đặt</span>') + ' <span class="mut sm">Phụ thuộc Javis cùng máy [CẦN XÁC MINH]</span></dd></div><div><dt>Email (dự phòng)</dt><dd>' + (mail ? '<span class="chip ok">' + ic('check') + 'đã đặt</span>' : '<span class="chip">chưa đặt, làm sau</span>') + '</dd></div></dl>' +
        '<p class="mut sm">Khóa và thông tin xác thực của kênh chỉ <b>ghi vào</b>, không đọc ra: giao diện chỉ hiện "đã đặt" hoặc "chưa đặt" (AC-AD15.9, SEC-05).</p>' +
        '<ol class="bul"><li>Gửi kênh chính lỗi thì thử kênh phụ (nếu người nhận có).</li><li>Cả hai lỗi thì hiện banner "không gửi được cảnh báo" và ghi một dòng vào nhật ký vận hành.</li><li>Thử lại tối đa 3 lần, cách nhau tăng dần, không thử vô hạn (AC-AD15.6).</li></ol>' +
        (allFail ? '<div class="banner err" role="alert">' + ic('alert') + '<div><b>Không gửi được cảnh báo:</b> tin thử tới mọi người nhận đều lỗi. Kiểm tra Javis hoặc kênh email.</div></div>' : '') + '</article>' +
        '<article class="card"><h3>Tóm tắt ngày <span class="tag mo">MÔ PHỎNG</span></h3><p class="mut sm">Một tin mỗi ngày lúc ' + esc(a.digest) + ' (giờ Maputo). <b>Gửi cả khi không có gì xảy ra</b>, để chủ biết hệ thống cảnh báo còn sống (AC-AD15.5).</p>' +
        '<blockquote class="msg"><b>[TÓM TẮT NGÀY 07/12]</b><br>Phút dùng hôm qua: 211 phút (12.700 giây)<br>Chi ước tính: 0,85 USD<br>Tài khoản chạm 80%: 1, chạm 100%: 1<br>Sự cố: 0<br>Xem chi tiết: dashboard (địa chỉ tailnet)</blockquote>' +
        '<p class="mut sm">Tin dùng mã mờ tài khoản, không có email đầy đủ, token hay secret.</p></article></section>';
    }
    const ok = tablist + '<div role="tabpanel" aria-labelledby="tab-' + tab + '" class="panel" tabindex="0">' + panel + '</div>';
    return {
      code: 'AD-S10',
      body: R.stateWrap({ ok, skeleton: [1, 2, 3, 4, 5, 6].map(() => sk(26)).join(''), emptyTitle: 'Chưa có luật cảnh báo', emptyHint: 'Luật mặc định R-01 đến R-23 được nạp khi owner lưu cấu hình đầu tiên.' }),
      mbx: '<label class="rd"><input type="checkbox" id="mb-javis"' + (X.javis_down ? ' checked' : '') + '><span>Javis không phản hồi (gửi thử Zalo lỗi)</span></label>',
      after(app) {
        const sel = app.querySelector('#cb-lv'); if (!sel) return;
        sel.value = S.ui.cblv || '';
        const f = () => { S.ui.cblv = sel.value; let c = 0; app.querySelectorAll('#cb-rules tbody tr').forEach((tr) => { const s = !sel.value || tr.dataset.lv === sel.value; tr.hidden = !s; if (s) c++; }); app.querySelector('#cb-cnt').textContent = c + ' luật'; };
        sel.addEventListener('change', f); f();
      },
    };
  };

  /* ========== AD-S11 nhật ký kiểm toán ========== */
  const parseIso = (s) => { const m = s.match(/^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2})$/); return Date.UTC(+m[1], +m[2] - 1, +m[3], +m[4], +m[5]); };
  const p2 = (v) => String(v).padStart(2, '0');
  const fmtT = (ms) => { const d = new Date(ms); return p2(d.getUTCDate()) + '/' + p2(d.getUTCMonth() + 1) + ' ' + p2(d.getUTCHours()) + ':' + p2(d.getUTCMinutes()); };
  const dayKey = (ms) => { const d = new Date(ms); return d.getUTCFullYear() + '-' + p2(d.getUTCMonth() + 1) + '-' + p2(d.getUTCDate()); };
  const resChip = (r) => (r === 'ok' ? '<span class="chip ok">' + ic('check') + 'Thành công</span>' : r === 'denied' ? '<span class="chip bad">' + ic('lock') + 'Bị từ chối</span>' : r === 'noop' ? '<span class="chip">' + ic('flat') + 'Không đổi</span>' : '<span class="chip bad">' + ic('alert') + 'Lỗi</span>');
  R.A['nk.tz'] = function (ds) { S.ui.tz = ds.v; R.rerender(null, '[data-act="nk.tz"][data-v="' + ds.v + '"]'); };
  R.A['audit.export'] = function (ds, el) {
    const vis = Array.from(document.querySelectorAll('#nk tbody tr[data-code]')).filter((t) => !t.hidden).length;
    R.openDialog({
      title: 'Xuất CSV nhật ký kiểm toán', icon: 'download', body: '<p>Xuất <b>' + vis + ' dòng</b> đang hiện theo bộ lọc. Tệp không chứa secret hay token (chúng không bao giờ được lưu). <b>Việc xuất tự ghi vào nhật ký</b> với mã <code>audit.export</code>.</p>',
      fields: [], confirm: 'Xuất CSV',
      onConfirm() { R.audit('audit.export', 'bộ lọc hiện tại', '', vis + ' dòng', ''); R.rerender(null, '[data-act="audit.export"]'); R.toast('Đã tạo audit-2026-12-07.csv (' + vis + ' dòng, mô phỏng). Dòng audit.export đã vào nhật ký.'); },
    }, el);
  };
  SC['nhat-ky'] = function () {
    ensure();
    if (!R.can('audit.view')) return { code: 'AD-S11', body: H.gateBox({ why: 'role', title: 'Chỉ chủ và quản trị xem nhật ký kiểm toán', hint: 'Vai viewer bị từ chối (AC-AD16.5, ma trận quyền dòng 3). Nhờ owner hoặc admin.' }) };
    const tz = S.ui.tz || 'local', F = S.ui.nk = S.ui.nk || {};
    const LV = window.RLT_LIVE, A = LV && LV.audit ? LV.audit : { total: 0, page: 1, size: 50, actors: {}, error: null };
    // Thu tu do may chu quyet (moi nhat truoc, theo id); trinh duyet khong sap xep lai, khong loc lai.
    const all = X.audit_extra.concat(SEED.AUDIT);
    const actors = Array.from(new Set(Object.keys(A.actors).concat(F.actor ? [F.actor] : [], all.map((r) => r.actor_email)))).sort();
    const pages = Math.max(1, Math.ceil(A.total / A.size));
    const codes = SEED.AUDIT_CODES.slice().sort();
    const rows = all.map((r) => {
      const ms = parseIso(r.occurred_at), utc = ms - 2 * 3600 * 1000, shown = tz === 'utc' ? utc : ms;
      const ba = r.before_value || r.after_value ? '<span class="ba"><span class="mut">trước:</span> ' + (r.before_value ? esc(r.before_value) : '<i class="mut">trống</i>') + '<br><span class="mut">sau:</span> ' + (r.after_value ? esc(r.after_value) : '<i class="mut">trống</i>') + '</span>' : '<span class="mut sm">không có giá trị đổi</span>';
      return '<tr data-code="' + r.action_code + '" data-actor="' + esc(r.actor_email) + '" data-res="' + r.result + '" data-day="' + dayKey(ms) + '" data-text="' + esc((r.request_id + ' ' + r.target + ' ' + r.reason).toLowerCase()) + '"><td class="mono nw"><time datetime="' + new Date(utc).toISOString() + '" title="UTC: ' + fmtT(utc) + ' | Maputo (UTC+2): ' + fmtT(ms) + '">' + fmtT(shown) + '</time></td><td>' + esc(r.actor_email) + '<br><span class="chip">' + esc(r.actor_role) + '</span></td><td class="mono">' + r.action_code + '</td><td>' + (r.target ? esc(r.target) : '<span class="mut">-</span>') + '</td><td>' + ba + '</td><td>' + (r.reason ? esc(r.reason) : '<span class="mut">-</span>') + '</td><td>' + resChip(r.result) + '</td><td class="mono">' + r.request_id + '</td></tr>';
    }).join('');
    const seg = (v, t) => '<button type="button" class="btn sm" data-act="nk.tz" data-v="' + v + '" aria-pressed="' + (tz === v) + '">' + t + '</button>';
    const opt = (list, cur, fmt) => list.map((v) => '<option value="' + esc(v) + '"' + (cur === v ? ' selected' : '') + '>' + esc(fmt ? fmt(v) : v) + '</option>').join('');
    const ok = '<div class="toolbar" role="search" aria-label="Lọc nhật ký kiểm toán">' +
      '<label class="fl"><span>Người làm</span><select id="nk-actor" class="fld"><option value="">Tất cả</option>' + opt(actors, F.actor) + '</select></label>' +
      '<label class="fl"><span>Mã hành động</span><select id="nk-code" class="fld"><option value="">Tất cả (' + codes.length + ' mã)</option>' + opt(codes, F.code) + '</select></label>' +
      '<label class="fl"><span>Kết quả</span><select id="nk-res" class="fld"><option value="">Tất cả</option>' + opt(['ok', 'denied', 'noop', 'error'], F.res, (v) => ({ ok: 'Thành công', denied: 'Bị từ chối', noop: 'Không đổi', error: 'Lỗi' }[v])) + '</select></label>' +
      '<label class="fl"><span>Từ ngày</span><input id="nk-from" type="date" class="fld" value="' + esc(F.from || '') + '"></label><label class="fl"><span>Đến ngày</span><input id="nk-to" type="date" class="fld" value="' + esc(F.to || '') + '"></label>' +
      '<label class="fl"><span>Tìm mã yêu cầu, đối tượng, lý do</span><input id="nk-q" type="search" class="fld" autocomplete="off" value="' + esc(F.q || '') + '" placeholder="vd req_b41e07 hoặc acc_m0z2"></label></div>' +
      '<div class="toolbar"><span class="cnt" id="nk-cnt" aria-live="polite"></span><span class="sp"></span><div class="seg" role="group" aria-label="Múi giờ hiển thị">' + seg('local', 'Giờ Maputo (UTC+2)') + seg('utc', 'UTC') + '</div>' + R.actBtn('audit.export', 'Xuất CSV theo bộ lọc', 'data-act="audit.export"', 'sm primary', 'download') + '</div>' +
      '<div class="tscroll" tabindex="0" role="region" aria-label="Bảng nhật ký kiểm toán, cuộn ngang được"><table class="t" id="nk"><caption class="sr">Nhật ký kiểm toán, mới nhất trước. Chỉ thêm, không có sửa hay xóa.</caption><thead><tr>' + [['occurred_at', 'Thời điểm (' + (tz === 'utc' ? 'UTC' : 'Maputo') + ')'], ['actor_email', 'Người làm'], ['action_code', 'Mã hành động'], ['target', 'Đối tượng'], ['before_value', 'Giá trị trước và sau'], ['reason', 'Lý do'], ['result', 'Kết quả'], ['request_id', 'Mã yêu cầu']].map((c) => '<th scope="col">' + L(c[1], c[0]) + '</th>').join('') + '</tr></thead><tbody>' + rows + '<tr id="nk-empty" hidden><td colspan="8" class="mut">Không có dòng nào khớp bộ lọc. Bỏ bớt điều kiện lọc.</td></tr></tbody></table></div>' +
      (A.error ? '<p class="err sm" role="alert">' + esc(A.error) + '</p>' : '') + '<div class="ph2"><p class="mut sm" id="nk-page">Trang ' + A.page + ' trên ' + pages + ', ' + A.size + ' dòng mỗi trang.</p><span class="sp"></span><button type="button" class="btn sm" id="nk-prev"' + (A.page <= 1 ? ' disabled' : '') + '>Trang trước</button><button type="button" class="btn sm" id="nk-next"' + (A.page >= pages ? ' disabled' : '') + '>Trang sau</button></div>' +
      '<p class="mut sm">Nhật ký chỉ thêm, <b>không có nút sửa hay xóa</b>. Secret không bao giờ được lưu nên không có gì cần che (AC-AD16.2). Rê chuột lên giờ để xem cả UTC và giờ Maputo. Bộ lọc và phân trang chạy ở máy chủ, nên "Xuất CSV theo bộ lọc" lấy đúng những dòng đang lọc.</p>';
    return {
      code: 'AD-S11', body: R.stateWrap({ ok, skeleton: sk(52) + sk(300), emptyTitle: 'Nhật ký còn trống', emptyHint: 'Chưa có thao tác nào được ghi. Mỗi lần đăng nhập, khóa tài khoản hay đổi cấu hình sẽ thêm một dòng.' }),
      after(app) {
        const g = (id) => app.querySelector('#' + id); if (!g('nk')) return;
        const apply = (id) => {
          F.actor = g('nk-actor').value; F.code = g('nk-code').value; F.res = g('nk-res').value; F.from = g('nk-from').value; F.to = g('nk-to').value; F.q = g('nk-q').value;
          LV.queryAudit(F, 1).then(() => { const e = document.getElementById(id); if (e) { e.focus(); if (e.setSelectionRange && e.type === 'search') { const l = e.value.length; e.setSelectionRange(l, l); } } });
        };
        let timer = null;
        ['nk-actor', 'nk-code', 'nk-res', 'nk-from', 'nk-to'].forEach((id) => g(id).addEventListener('change', () => apply(id)));
        g('nk-q').addEventListener('input', () => { clearTimeout(timer); timer = setTimeout(() => apply('nk-q'), 350); });
        g('nk-empty').hidden = all.length > 0;
        g('nk-cnt').textContent = A.total + ' dòng khớp bộ lọc' + (all.length < A.total ? ' (đang xem ' + all.length + ')' : '');
        g('nk-prev').addEventListener('click', () => { LV.queryAudit(F, A.page - 1); });
        g('nk-next').addEventListener('click', () => { LV.queryAudit(F, A.page + 1); });
      },
    };
  };

  /* ========== AD-S12 đăng nhập thất bại ========== */
  const ERR = { email_not_allowed: 'Email không có trong allowlist', invalid_token: 'id_token sai chữ ký hoặc hết hạn', nonce_invalid: 'nonce không hợp lệ', nonce_expired: 'nonce hết hạn', nonce_reused: 'nonce đã dùng', rate_limited: 'Vượt giới hạn tần suất', account_locked: 'Tài khoản đã bị khóa', device_limit: 'Quá số thiết bị cho phép', admin_not_allowed: 'Email không thuộc danh sách quản trị' };
  SC['dang-nhap-loi'] = function () {
    if (!R.can('failure.view')) return { code: 'AD-S12', body: H.gateBox({ why: 'role', title: 'Chỉ chủ và quản trị xem nhật ký đăng nhập thất bại', hint: 'Vai viewer bị từ chối (AC-AD17.6). Nhờ owner hoặc admin.' }) };
    const F = S.ui.fl = S.ui.fl || {};
    const LV = window.RLT_LIVE, FL = LV && LV.fails ? LV.fails : { total: 0, hourly: [], error: null };
    const list = SEED.FAILED; // may chu da loc theo ma loi va noi xay ra
    // 24 giờ gần nhất từ máy chủ (/auth-failures/hourly, giờ UTC), đổi sang giờ Maputo (UTC+2). Biểu đồ lọc được theo nơi xảy ra, không lọc theo mã lỗi (API không gộp theo mã).
    const hrs = FL.hourly.slice(-24);
    const hours = hrs.length ? hrs.map((x) => (F.src === 'app' ? x.app : F.src === 'dashboard' ? x.dashboard : x.app + x.dashboard)) : new Array(24).fill(0);
    const hlab = hrs.map((x) => p2((+x.hour_start.slice(11, 13) + 2) % 24) + ':00');
    const tot = hours.reduce((s, v) => s + v, 0), mx = Math.max(4, Math.ceil(Math.max.apply(null, hours) / 4) * 4);
    const lab = (i) => hlab[i] || '';
    const chart = H.bars(hours, { max: mx, yfmt: (v) => n(v), tip: (i, v) => lab(i) + ' đến ' + p2(((+lab(i).slice(0, 2)) + 1) % 24) + ':00: ' + v + ' lần thất bại', ticks: (i) => (i % 3 === 0 ? lab(i) : ''), today: 23, alt: 'Biểu đồ cột số lần đăng nhập thất bại theo giờ trong 24 giờ gần nhất, tổng ' + tot + ' lần. Cột giờ hiện tại vẽ nét đứt vì chưa trọn giờ. Đọc số liệu chi tiết ở bảng bên dưới.' });
    const opt = (list2, cur, fmt) => list2.map((v) => '<option value="' + v + '"' + (cur === v ? ' selected' : '') + '>' + esc(fmt ? fmt(v) : v) + '</option>').join('');
    const rows = list.map((r) => '<tr><td class="mono nw">' + r.occurred_at.slice(8, 10) + '/' + r.occurred_at.slice(5, 7) + ' ' + r.occurred_at.slice(11) + '</td><td><span class="chip">' + (r.source === 'app' ? 'app' : 'dashboard') + '</span></td><td class="mono">' + r.error_code + '<br><span class="mut sm">' + esc(ERR[r.error_code] || '') + '</span></td><td>' + (r.email ? esc(r.email) : '<span class="mut">không có (id_token chưa qua kiểm chữ ký)</span>') + '</td><td class="mut">' + esc(r.client_origin) + '</td><td class="num">' + (r.count > 1 ? n(r.count) + ' lần gộp' : '1 lần') + '</td></tr>').join('');
    const ok = '<section class="grid g21"><article class="card"><h2>' + L('Thất bại theo giờ, 24 giờ gần nhất', 'failed_login_hourly') + '</h2>' + chart +
      '<p class="mut sm">Giờ Maputo (UTC+2). Tổng <b>' + tot + '</b> lần trong 24 giờ' + (F.src ? ' (đã lọc theo nơi xảy ra)' : '') + '. Cột nét đứt là giờ hiện tại, chưa trọn giờ.' + (F.code ? ' Biểu đồ không lọc theo mã lỗi.' : '') + ' Trục tung bắt đầu từ 0.</p></article>' +
      '<article class="card"><h2>Quy tắc ghi</h2><ul class="bul"><li><b>Gộp:</b> cùng (nơi, mã lỗi, email) trong cùng một phút thành một dòng có bộ đếm.</li><li><b>Giữ:</b> 30 ngày và tối đa 10.000 dòng, vượt thì xóa dòng cũ nhất.</li><li><b>Nỗ lực tốt nhất:</b> ghi lỗi thì không đổi kết quả đăng nhập (khác với nhật ký kiểm toán).</li><li><b>Không lưu</b> id_token, mã, nonce. Email chỉ hiện khi token đã qua kiểm chữ ký.</li><li>Luật R-20 đến R-22 dùng dữ liệu này (<a class="lk" href="#/canh-bao">xem cảnh báo</a>).</li></ul></article></section>' +
      '<section class="card"><div class="toolbar"><label class="fl"><span>Mã lỗi</span><select id="fl-code" class="fld"><option value="">Tất cả mã</option>' + opt(Object.keys(ERR), F.code) + '</select></label><label class="fl"><span>Nơi xảy ra</span><select id="fl-src" class="fld"><option value="">App và dashboard</option>' + opt(['app', 'dashboard'], F.src) + '</select></label><span class="cnt" aria-live="polite">' + FL.total + ' dòng gộp' + (list.length < FL.total ? ' (đang xem ' + list.length + ' dòng mới nhất)' : '') + '</span></div>' + (FL.error ? '<p class="err sm" role="alert">' + esc(FL.error) + '</p>' : '') +
      '<div class="tscroll" tabindex="0" role="region" aria-label="Bảng đăng nhập thất bại, cuộn ngang được"><table class="t"><caption class="sr">Đăng nhập thất bại đã gộp theo phút, mới nhất trước</caption><thead><tr>' + [['occurred_at', 'Thời điểm (Maputo)'], ['source', 'Nơi'], ['error_code', 'Mã lỗi'], ['email', 'Email'], ['client_origin', 'Nguồn kết nối'], ['count', 'Số lần']].map((c) => '<th scope="col">' + L(c[1], c[0]) + '</th>').join('') + '</tr></thead><tbody>' + (rows || '<tr><td colspan="6" class="mut">Không có lần thất bại nào khớp bộ lọc.</td></tr>') + '</tbody></table></div>' +
      '<p class="mut sm"><span class="tag est">ĐỀ XUẤT</span> Nguồn kết nối ghi "không rõ, sau proxy" cho đến khi có IP thật (F20). <span class="tag mo">MÔ PHỎNG</span></p></section>';
    return {
      code: 'AD-S12', body: R.stateWrap({ ok, skeleton: '<section class="grid g21"><article class="card">' + sk(220) + '</article><article class="card">' + sk(220) + '</article></section>', emptyTitle: 'Chưa có lần đăng nhập thất bại nào', emptyHint: 'Trong 30 ngày qua không ai đăng nhập sai. Dòng đầu tiên sẽ hiện ở đây khi có lỗi.' }),
      after(app) {
        const c = app.querySelector('#fl-code'), s = app.querySelector('#fl-src'); if (!c) return;
        c.addEventListener('change', () => { F.code = c.value; LV.queryFailures(F).then(() => { const e = document.getElementById('fl-code'); if (e) e.focus(); }); }); s.addEventListener('change', () => { F.src = s.value; LV.queryFailures(F).then(() => { const e = document.getElementById('fl-src'); if (e) e.focus(); }); });
      },
    };
  };
})();
