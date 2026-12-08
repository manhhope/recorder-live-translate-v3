/*
  screens-c.js - AD-S13 phiên bản app, AD-S14 cờ tính năng, AD-S15 xu hướng 7/30/90 ngày, AD-S16 doanh thu và biên lợi nhuận ước tính, AD-S17 giá kịch bản và thu tiền thủ công.
  Dữ liệu MÔ PHỎNG. Không chép vào code sản phẩm. Nạp SAU screens-b.js (dùng H.bars, R.audit).
*/
(function () {
  'use strict';
  const R = RLT, H = R.H, { n, usd, esc, L, S, X, D } = R;
  const ic = R.ic, SC = H.SCREENS, sk = H.sk, SEED = R.SEED, TREND = SEED.TREND;
  const p2 = (v) => String(v).padStart(2, '0');
  const extraKeys = ['rev_ui'];
  const baseReset = R.A.reset;
  R.A.reset = function () { extraKeys.forEach((k) => { delete X[k]; }); return baseReset.apply(this, arguments); };

  /* ========== AD-S13 phiên bản app ========== */
  const PLAT = { windows: 'Windows', macos: 'macOS' };
  const VER = /^\d+\.\d+\.\d+$/;
  const cmpV = (a, b) => { const x = a.split('.').map(Number), y = b.split('.').map(Number); for (let i = 0; i < 3; i++) { if (x[i] !== y[i]) return x[i] - y[i]; } return 0; };
  const DEV = { windows: { '0.9.4': 3, '0.9.2': 4, '0.9.0': 2, '0.8.7': 1 }, macos: { '0.9.3': 2, '0.9.1': 1, '0.8.5': 1 } };
  const blockedCount = (plat, req) => (X.version_telemetry ? Object.keys(DEV[plat]).filter((v) => cmpV(v, req) < 0).reduce((s, v) => s + DEV[plat][v], 0) : null);
  const urlOk = (u) => /^https:\/\/[^\s?#]+$/.test(u) && !/(token|key|secret|password)/i.test(u);

  R.A['version.edit'] = function (ds, el) {
    const pl = ds.p, v = X.versions[pl];
    R.openDialog({
      title: 'Sửa phiên bản ' + PLAT[pl], icon: 'key',
      body: '<p>Quy tắc: <b>tối thiểu bắt buộc ≤ tối thiểu khuyến nghị ≤ mới nhất</b>. Đổi có hiệu lực trong 60 giây. Dashboard chỉ khai báo số, không phát hành bản cài.</p><p class="mut sm">Hiện tại: bắt buộc ' + v.required_min_version + ', khuyến nghị ' + v.recommended_min_version + ', mới nhất ' + v.latest_version + ' (phiên bản cấu hình ' + v.version + ').</p>',
      fields: [
        { id: 'f-l', type: 'text', mode: 'text', label: 'Bản mới nhất (x.y.z)', field: 'latest_version', value: v.latest_version, req: 'Đúng dạng x.y.z, ví dụ 0.9.4', validate: (s) => (VER.test(s.trim()) ? '' : 'Nhập đúng dạng x.y.z, ví dụ 0.9.4') },
        { id: 'f-c', type: 'text', mode: 'text', label: 'Khuyến nghị tối thiểu (x.y.z)', field: 'recommended_min_version', value: v.recommended_min_version, req: 'Đúng dạng và không lớn hơn bản mới nhất', validate: (s, get) => (!VER.test(s.trim()) ? 'Nhập đúng dạng x.y.z' : VER.test(get('f-l').trim()) && cmpV(s.trim(), get('f-l').trim()) > 0 ? 'Khuyến nghị không được lớn hơn bản mới nhất' : '') },
        { id: 'f-q', type: 'text', mode: 'text', label: 'Bắt buộc tối thiểu (x.y.z)', field: 'required_min_version', value: v.required_min_version, req: 'Đúng dạng và không lớn hơn khuyến nghị', validate: (s, get) => (!VER.test(s.trim()) ? 'Nhập đúng dạng x.y.z' : VER.test(get('f-c').trim()) && cmpV(s.trim(), get('f-c').trim()) > 0 ? 'Bắt buộc không được lớn hơn khuyến nghị' : '') },
        { id: 'f-u', type: 'text', mode: 'url', label: 'Địa chỉ tải (https, không chứa token hay khóa)', field: 'download_url', value: v.download_url, req: 'Địa chỉ https sạch, không có token', validate: (s) => (urlOk(s.trim()) ? '' : 'Dùng địa chỉ https, không có ? # hay từ token, key') },
        { id: 'f-n', type: 'text', mode: 'text', label: 'Ghi chú ngắn (tối đa 140 ký tự, có thể để trống)', field: 'note', value: v.note, validate: (s) => (s.length <= 140 ? '' : 'Tối đa 140 ký tự, đang ' + s.length) },
        { id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 }],
      confirm: 'Lưu phiên bản',
      onConfirm(f) {
        const nv = { latest_version: f['f-l'].trim(), recommended_min_version: f['f-c'].trim(), required_min_version: f['f-q'].trim(), download_url: f['f-u'].trim(), note: f['f-n'] };
        const finish = () => { const old = v.required_min_version + '/' + v.recommended_min_version + '/' + v.latest_version; Object.assign(v, nv, { version: v.version + 1, updated_at: '07/12 19:4' + (X.audit_extra ? Math.min(9, X.audit_extra.length) : 0), updated_by: S.role === 'owner' ? 'chu@mau.example' : S.role === 'admin' ? 'van.admin@mau.example' : 'xem@mau.example' }); R.audit('app_version.update', PLAT[pl], old, nv.required_min_version + '/' + nv.recommended_min_version + '/' + nv.latest_version, f['f-r']); R.rerender('h1'); R.toast('Đã lưu phiên bản ' + PLAT[pl] + ' (mô phỏng). Nhật ký: app_version.update.'); };
        if (cmpV(nv.required_min_version, v.required_min_version) > 0) {
          const bc = blockedCount(pl, nv.required_min_version);
          R.openDialog({
            title: 'Nâng bản bắt buộc: chặn ' + PLAT[pl] + ' cũ', tone: 'danger', icon: 'stop',
            body: '<p>Máy dưới <b>' + nv.required_min_version + '</b> sẽ <b>không nhận lease mới</b> (mã app_update_required). Phiên đang chạy không bị cắt. Ghi âm cục bộ, khóa tự mang, xem lại và xuất vẫn dùng được.</p><p class="warnline">' + ic('alert') + (bc === null ? 'Chưa biết bao nhiêu máy bị chặn: app chưa gửi số phiên bản [Chưa có].' : bc + ' thiết bị đang dùng bản thấp hơn sẽ bị chặn cấp lease mới.') + '</p>',
            fields: [{ id: 'f-p', type: 'phrase', label: 'Gõ cụm từ xác nhận', req: 'Gõ đúng CHẶN ' + PLAT[pl].toUpperCase(), phrase: 'CHẶN ' + PLAT[pl].toUpperCase() }], confirm: 'Chặn bản cũ',
            onConfirm: finish,
          }, el);
        } else finish();
      },
    }, el);
  };

  SC['phien-ban'] = function () {
    const cards = ['windows', 'macos'].map((pl) => {
      const v = X.versions[pl], bc = blockedCount(pl, v.required_min_version);
      const devs = X.version_telemetry ? '<table class="t sm"><caption class="sr">Thiết bị theo phiên bản, ' + PLAT[pl] + '</caption><thead><tr><th scope="col">Phiên bản</th><th scope="col" class="num">Thiết bị</th><th scope="col">Trạng thái</th></tr></thead><tbody>' + Object.keys(DEV[pl]).map((k) => '<tr><td class="mono">' + k + '</td><td class="num">' + DEV[pl][k] + '</td><td>' + (cmpV(k, v.required_min_version) < 0 ? '<span class="chip bad">' + ic('stop') + 'bị chặn lease mới</span>' : cmpV(k, v.recommended_min_version) < 0 ? '<span class="chip warn">' + ic('alert') + 'nhắc cập nhật</span>' : '<span class="chip ok">' + ic('check') + 'ổn</span>') + '</td></tr>').join('') + '</tbody></table>' : '<p class="mut sm">' + ic('info') + 'Chưa có số thiết bị theo phiên bản: app chưa gửi app_version <span class="tag est">Chưa có</span>.</p>';
      return '<article class="card"><h2>' + PLAT[pl] + '</h2><dl class="kv wide">' +
        [['latest_version', 'Mới nhất', v.latest_version], ['recommended_min_version', 'Khuyến nghị tối thiểu', v.recommended_min_version], ['required_min_version', 'Bắt buộc tối thiểu', v.required_min_version], ['download_url', 'Địa chỉ tải', v.download_url], ['note', 'Ghi chú', v.note || 'không có'], ['version', 'Phiên bản cấu hình', 'v' + v.version + ', ' + v.updated_at + ' bởi ' + v.updated_by]].map((r) => '<div><dt>' + L(r[1], r[0]) + '</dt><dd class="' + (r[0] === 'download_url' ? 'mono brk' : r[0] === 'note' ? '' : 'mono') + '">' + esc(r[2]) + '</dd></div>').join('') + '</dl>' +
        '<p class="' + (bc ? 'warnline' : 'mut sm') + '">' + (bc === null ? ic('info') + 'Số máy bị chặn: chưa biết [Chưa có].' : bc ? ic('alert') + bc + ' thiết bị đang bị chặn lease mới.' : 'Không thiết bị nào bị chặn.') + '</p>' + devs +
        '<div class="row">' + R.actBtn('app_version.edit', 'Sửa phiên bản ' + PLAT[pl], 'data-act="version.edit" data-p="' + pl + '"', 'sm primary', 'key') + '</div></article>';
    }).join('');
    const ok = '<div class="note"><b>Chính sách:</b> dưới <b>bắt buộc tối thiểu</b> thì không nhận lease mới (app_update_required). Dưới <b>khuyến nghị</b> thì chỉ nhắc cập nhật. Phiên đang chạy <b>không bị cắt</b>. Không chặn BYOK, ghi âm cục bộ, xem lại hay xuất. Hiệu lực trong 60 giây. Dashboard chỉ khai báo số, <b>không phát hành bản cài</b> [CẦN XÁC MINH].</div><section class="grid g2">' + cards + '</section>' +
      '<p class="mut sm">Chỉ owner sửa (AC-AD18). Admin và viewer xem. Mọi thay đổi vào nhật ký với mã app_version.update. <span class="tag est">ĐỀ XUẤT</span> Màn mới AD-S13, bảng cấu hình theo nền tảng.</p>';
    return {
      code: 'AD-S13', body: R.stateWrap({ ok, skeleton: '<section class="grid g2"><article class="card">' + sk(240) + '</article><article class="card">' + sk(240) + '</article></section>', emptyTitle: 'Chưa khai báo phiên bản', emptyHint: 'Owner nhập bản mới nhất và bản tối thiểu cho Windows và macOS để app biết khi nào cần nhắc cập nhật.' }),
      mbx: '<label class="rd"><input type="checkbox" id="mb-tele"' + (X.version_telemetry ? ' checked' : '') + '><span>App đã gửi số phiên bản</span></label>',
    };
  };

  /* ========== AD-S14 cờ tính năng ========== */
  R.A['feature.toggle'] = function (ds, el) {
    const f = X.features.find((x) => x.feature_key === ds.k); if (!f) return; const to = !f.current_value, server = f.scope === 'server';
    R.openDialog({
      title: (to ? 'Bật ' : 'Tắt ') + f.feature_key, tone: server && !to ? 'danger' : '', icon: 'toggle',
      body: '<p>' + esc(f.description) + '. Đổi thành <b>' + (to ? 'BẬT' : 'TẮT') + '</b>. Hiệu lực ' + (server ? 'trong <b>60 giây</b> (tính năng thuộc server)' : 'khi app tải lại cấu hình, <b>tối đa 15 phút</b> <span class="tag est">ĐỀ XUẤT</span>') + '. Khi không đọc được cấu hình, app dùng "' + (f.on_error_default === 'off' ? 'tắt' : 'giữ giá trị cuối') + '".</p>' + (server && !to ? '<p class="warnline">' + ic('alert') + 'Tắt cờ này là ngừng cấp lease mới cho mọi người.</p>' : ''),
      fields: [{ id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 }], confirm: to ? 'Bật tính năng' : 'Tắt tính năng',
      onConfirm(v) { f.current_value = to; f.updated_at = '07/12 19:4' + Math.min(9, (X.audit_extra || []).length); f.updated_by = S.role === 'owner' ? 'chu@mau.example' : 'van.admin@mau.example'; R.audit('feature.set', f.feature_key, 'current_value=' + !to, 'current_value=' + to, v['f-r']); R.rerender(null, '[data-act="feature.toggle"][data-k="' + f.feature_key + '"]'); R.toast('Đã ' + (to ? 'bật ' : 'tắt ') + f.feature_key + ' (mô phỏng). Nhật ký: feature.set.'); },
    }, el);
  };
  SC['tinh-nang'] = function () {
    const chip = (b) => (b ? '<span class="chip ok">' + ic('check') + 'Bật</span>' : '<span class="chip bad">' + ic('stop') + 'Tắt</span>');
    const rows = X.features.map((f) => {
      const btn = R.actBtn('feature.toggle', f.current_value ? 'Tắt' : 'Bật', 'data-act="feature.toggle" data-k="' + f.feature_key + '"', 'sm', 'toggle');
      return '<tr><td class="mono">' + f.feature_key + '</td><td>' + esc(f.description) + '</td><td><span class="chip">' + (f.scope === 'server' ? 'server' : 'app') + '</span></td><td>' + chip(f.default_value) + '</td><td>' + chip(f.current_value) + (f.current_value !== f.default_value ? ' <span class="chip warn">' + ic('alert') + 'khác mặc định</span>' : '') + '</td><td>' + (f.on_error_default === 'off' ? 'tắt' : 'giữ giá trị cuối') + '</td><td>' + (f.scope === 'server' ? '≤ 60 giây' : '≤ 15 phút <span class="tag est">ĐỀ XUẤT</span>') + '</td><td class="mut sm">' + f.updated_at + '<br>' + esc(f.updated_by) + '</td><td>' + btn + '</td></tr>';
    }).join('');
    const ok = '<div class="tscroll" tabindex="0" role="region" aria-label="Bảng cờ tính năng, cuộn ngang được"><table class="t"><caption class="sr">Cờ tính năng. Owner và admin bật tắt, viewer chỉ xem.</caption><thead><tr>' + [['feature_key', 'Cờ'], ['description', 'Mô tả'], ['scope', 'Thuộc'], ['default_value', 'Mặc định'], ['current_value', 'Hiện tại'], ['on_error_default', 'Khi lỗi cấu hình'], ['', 'Hiệu lực sau'], ['updated_at', 'Cập nhật'], ['', 'Thao tác']].map((c) => '<th scope="col">' + (c[0] ? L(c[1], c[0]) : esc(c[1])) + '</th>').join('') + '</tr></thead><tbody>' + rows + '</tbody></table></div>' +
      '<div class="note"><b>Phạm vi:</b> chỉ các cờ có sẵn. Tính năng lõi (ghi âm cục bộ, BYOK, lịch sử, xuất) <b>không nằm trong danh sách</b> và không tắt được từ đây. Màn này không tạo cờ mới. App đọc cờ qua điểm cấu hình riêng <span class="tag est">Chưa có</span>.</div>' +
      '<p class="mut sm">Cờ thuộc server hiệu lực trong 60 giây. Cờ thuộc app có hiệu lực khi app tải lại cấu hình, tối đa 15 phút <span class="tag est">ĐỀ XUẤT</span>. Mọi lần đổi vào nhật ký với mã feature.set.</p>';
    return { code: 'AD-S14', body: R.stateWrap({ ok, skeleton: [1, 2, 3, 4, 5].map(() => sk(34)).join(''), emptyTitle: 'Chưa có cờ tính năng', emptyHint: 'Khi sản phẩm khai báo cờ đầu tiên, nó hiện ở đây để owner và admin bật tắt.' }) };
  };

  /* ========== AD-S15 xu hướng 7/30/90 ngày ========== */
  const TODAY_I = 34;
  const fmtVal = (m, v) => (m.axis === 'minutes' ? n(Math.round(v / 60)) + ' phút' : m.unit === 'USD' ? usd(v) : n(v) + ' ' + m.unit);
  const avg = (a) => { const v = a.filter((x) => R.isNum(x)); return v.length ? v.reduce((s, x) => s + x, 0) / v.length : NaN; };
  R.A['xh.hint'] = function () { };
  SC['xu-huong'] = function () {
    const range = +(S.tabs.xh || 30), view = S.tabs.xhm || 'chart';
    const tabs = [[7, '7 ngày'], [30, '30 ngày'], [90, '90 ngày']];
    const tabsHtml = '<div role="tablist" class="tabs" aria-label="Khoảng thời gian">' + tabs.map((t) => '<button role="tab" type="button" id="xh-' + t[0] + '" aria-selected="' + (range === t[0]) + '" tabindex="' + (range === t[0] ? 0 : -1) + '" data-tab="xh:' + t[0] + '">' + t[1] + '</button>').join('') + '</div>' +
      '<div class="toolbar"><div class="seg" role="group" aria-label="Kiểu xem"><button type="button" class="btn sm" data-tab="xhm:chart" aria-pressed="' + (view === 'chart') + '">Biểu đồ</button><button type="button" class="btn sm" data-tab="xhm:table" aria-pressed="' + (view === 'table') + '">Bảng số</button></div><span class="sp"></span><span class="mut sm">' + R.UTCNOTE + '</span></div>';
    const idx = []; for (let i = TODAY_I - range + 1; i <= TODAY_I; i++) idx.push(i);
    const lab = TREND.labels;
    let body;
    if (view === 'chart') {
      body = '<section class="grid g2">' + TREND.order.map((key) => {
        const m = TREND.metrics[key], win = idx.map((i) => (i < 0 || i < (TREND.first_idx || 0) ? undefined : m.vals[i]));
        const have = idx.filter((i) => i >= 0 && R.isNum(m.vals[i]));
        const mx0 = Math.max.apply(null, have.map((i) => m.vals[i]));
        const step = m.axis === 'minutes' ? 3600 : m.unit === 'USD' ? 0.5 : 2;
        const max = Math.max(step * 2, Math.ceil(mx0 / step) * step);
        const everyN = range === 7 ? 1 : range === 30 ? 5 : 15;
        // trung bình mỗi ngày trên các ngày TRỌN (bỏ hôm nay), so với N ngày liền trước đó
        const cur = avg(idx.filter((i) => i < TODAY_I).map((i) => m.vals[i]));
        const prevIdx = []; for (let i = TODAY_I - 2 * range + 1; i <= TODAY_I - range; i++) prevIdx.push(i);
        const prevHave = prevIdx.filter((i) => i >= 0 && R.isNum(m.vals[i]));
        const enough = prevHave.length >= Math.ceil(range * 0.8);
        const pv = enough ? avg(prevHave.map((i) => m.vals[i])) : NaN, d = R.delta(cur, pv, m.kind, (v) => fmtVal(m, v));
        const chart = H.bars(win, { max, yfmt: (v) => (m.axis === 'minutes' ? n(Math.round(v / 60)) : m.unit === 'USD' ? n(v, 1) : n(v)), today: range - 1, noDataText: 'chưa có dữ liệu (mới có từ ' + TREND.first_data_day + ' UTC)', tip: (k, v) => lab[idx[k]] + ' UTC: ' + (v === null ? 'không có dữ liệu' : fmtVal(m, v)) + (k === range - 1 ? ' (chưa trọn ngày, đến ' + new Date().toISOString().slice(11, 16) + ' UTC)' : ''), ticks: (k) => (k === range - 1 || (k % everyN === 0 && range - 1 - k >= Math.ceil(everyN / 2)) ? lab[idx[k]] : ''), alt: m.label + ', ' + range + ' ngày gần nhất, giờ UTC. Trung bình mỗi ngày trọn: ' + (R.isNum(cur) ? fmtVal(m, cur) : 'n/a') + '. Số chi tiết có trong chế độ Bảng số.' });
        const gaps = idx.filter((i) => i >= (TREND.first_idx || 0) && m.vals[i] === null).length;
        return '<article class="card"><h2>' + L(m.label, m.field) + '</h2><div class="kpi-line"><b class="big">' + (R.isNum(cur) ? esc(fmtVal(m, cur)) : 'n/a') + '</b><span class="mut sm"> trung bình mỗi ngày trọn (không tính hôm nay)</span></div>' +
          '<p class="cmp">' + (enough ? 'So với ' + range + ' ngày trước đó: ' + H.dB(d) : '<span class="mut">So với ' + range + ' ngày trước đó: n/a, chưa đủ ' + range + ' ngày trước (dữ liệu bắt đầu ' + TREND.first_data_day + ')</span>') + '</p>' + chart +
          '<p class="mut sm">' + (gaps ? gaps + ' ngày thiếu dữ liệu, để trống (không vẽ thành 0). ' : '') + 'Cột nét đứt là hôm nay, chưa trọn ngày.</p></article>';
      }).join('') + '</section>' +
        (range === 90 ? '<div class="note">' + ic('info') + 'Hệ thống mới có dữ liệu từ <b>' + TREND.first_data_day + ' (UTC)</b>, nên khung 90 ngày chỉ có ' + idx.filter((i) => i >= 0 && R.isNum(TREND.metrics.used_seconds_day.vals[i])).length + ' ngày, phần trước đó để trống, không điền 0.</div>' : '') +
        (range === 30 ? '<div class="note">' + ic('info') + 'Khung 30 ngày: chỉ có ' + Math.max(0, TREND.metrics.used_seconds_day.vals.slice(0, TODAY_I - 29).filter((v) => R.isNum(v)).length) + ' ngày trước kỳ này nên so sánh với 30 ngày trước hiện n/a khi chưa đủ 80%. Khi đủ dữ liệu sẽ tự hiện.</div>' : '');
    } else {
      const rows = idx.slice().reverse().map((i) => '<tr><th scope="row" class="mono">' + (i < 0 ? '-' : lab[i]) + (i === TODAY_I ? ' <span class="chip warn">chưa trọn</span>' : '') + '</th>' + TREND.order.map((k) => { const m = TREND.metrics[k]; const v = i < 0 ? undefined : m.vals[i]; return '<td class="num">' + (v === undefined ? '<span class="mut">chưa có dữ liệu</span>' : v === null ? '<span class="mut">không có dữ liệu</span>' : esc(fmtVal(m, v))) + '</td>'; }).join('') + '</tr>').join('');
      body = '<div class="tscroll tall" tabindex="0" role="region" aria-label="Bảng số xu hướng, cuộn được"><table class="t"><caption class="sr">Xu hướng ' + range + ' ngày, giờ UTC, mới nhất trước</caption><thead><tr><th scope="col">Ngày (UTC)</th>' + TREND.order.map((k) => '<th scope="col">' + L(TREND.metrics[k].label, TREND.metrics[k].field) + '</th>').join('') + '</tr></thead><tbody>' + rows + '</tbody></table></div>';
    }
    const note = '<p class="mut sm">Ngày tính theo UTC (Q-AD6=A): ' + R.UTCNOTE + '. Cả ba vai xem được màn này; chỉ số chi ước tính không lộ doanh thu. Chi dùng đơn giá cao.</p>';
    return { code: 'AD-S15', body: R.stateWrap({ ok: tabsHtml + body + note, skeleton: '<section class="grid g2">' + [1, 2, 3, 4].map(() => '<article class="card">' + sk(210) + '</article>').join('') + '</section>', emptyTitle: 'Chưa có dữ liệu xu hướng', emptyHint: 'Cần ít nhất một ngày trọn đã được gộp theo ngày UTC.' }) };
  };

  /* ========== AD-S16 doanh thu và biên lợi nhuận ước tính ========== */
  const SER = R.SERIES;
  H.revMbx = function () {
    return '<label class="rd"><input type="checkbox" id="mb-price"' + (X.rev.price_usd === null ? ' checked' : '') + '><span>Chưa đặt giá kịch bản</span></label><label class="rd"><input type="checkbox" id="mb-conf"' + (X.rev.conflict ? ' checked' : '') + '><span>Có người khác vừa đổi giá (xung đột)</span></label>';
  };
  SC['doanh-thu'] = function () {
    const gate = H.revGate();
    if (gate && gate.why === 'role') return { code: 'AD-S16', body: H.gateBox(gate), mbx: H.revMbx() };
    if (gate) return { code: 'AD-S16', body: H.gateBox(gate) + '<section class="grid g3"><article class="card"><h3>Doanh thu ước tính tháng này</h3><p class="big mut">chưa đặt giá kịch bản</p><p class="mut sm">Thẻ để trống, không tự điền (Q-AD5=A).</p></article><article class="card"><h3>Doanh thu thật</h3><p class="big mut">chưa có</p><p class="mut sm">Cần giai đoạn 3 (thanh toán).</p></article><article class="card"><h3>Chi ước tính tháng này</h3><p class="big">' + usd(R.TODAY.month_cost) + '</p><p class="mut sm">Khoảng ' + usd(R.TODAY.month_cost / 2) + ' đến ' + usd(R.TODAY.month_cost) + ' (đơn giá thấp đến cao)</p></article></section>', mbx: H.revMbx() };
    const lo = Math.round(R.TODAY.month_cost / 2 * 100) / 100, hi = R.TODAY.month_cost;
    const R2 = SER.est_revenue_usd_day.vals.slice(7).reduce((s, v) => s + v, 0); // tháng này (từ 01/12), 7 ngày
    const net = X.rev.entries.reduce((s, e) => s + e.usd, 0);
    const trial = { lo: 0.21, hi: 0.42 };
    const margin = (cost) => R2 - cost;
    const isOwner = S.role === 'owner';
    const rev = SER.est_revenue_usd_day.vals, cost = SER.est_cost_usd_day.vals;
    const win = rev.map((v, i) => (i >= 7 ? v : v));
    const chart = H.bars(win, { max: 12, yfmt: (v) => n(v), today: 13, tip: (i, v) => R.DAY_LABELS[i] + ': ' + usd(v) + ' ước tính' + (i === 13 ? ' (chưa trọn ngày)' : ''), ticks: (i) => (i % 2 === 1 || i === 13 ? R.DAY_LABELS[i] : ''), alt: 'Doanh thu ước tính mỗi ngày, 14 ngày gần nhất. Chỉ có doanh thu từ 01/12 vì khách trả phí đầu tiên bắt đầu từ ngày đó. Hôm nay chưa trọn ngày.' });
    const prevRev = 0, d = R.delta(R2, prevRev, 'good', usd);
    const per = SEED_PER();
    const ok = '<div class="note est">' + ic('info') + '<b>ƯỚC TÍNH, không phải doanh thu thật.</b> Doanh thu ước tính = khách trả phí × giá kịch bản <b>' + usd(X.rev.price_usd) + '</b> mỗi tháng ÷ 30. Chi dùng khoảng đơn giá thấp đến cao. Chưa trừ phí thanh toán, thuế, hạ tầng, hỗ trợ.</div>' +
      '<section class="grid g3">' +
      '<article class="card"><h3>' + L('Doanh thu ước tính tháng này', 'est_revenue_usd_month') + ' <span class="tag est">ƯỚC TÍNH</span></h3><p class="big">' + usd(R2) + '</p><p class="cmp">So với tháng trước: ' + H.dB(d) + '</p><p class="mut sm">Cộng 01/12 đến 07/12 (07/12 chưa trọn ngày). Không áp dụng N-1 hay N-7 cho thẻ tháng.</p></article>' +
      '<article class="card"><h3>Thu thủ công đã nhập <span class="tag est">THỦ CÔNG, chưa đối soát</span></h3><p class="big">' + usd(net) + '</p><p class="mut sm">Tổng ròng ' + X.rev.entries.length + ' bút toán (đã trừ bút toán đảo). Tách riêng, <b>không cộng vào</b> doanh thu ước tính. <a class="lk" href="#/gia-kich-ban">Xem sổ thu tiền</a></p></article>' +
      '<article class="card"><h3>Doanh thu thật</h3><p class="big mut">chưa có</p><p class="mut sm">Cần giai đoạn 3: cổng thanh toán, đối soát, hóa đơn, hoàn tiền, thuế.</p></article></section>' +
      '<section class="grid g3"><article class="card"><h3>' + L('Chi ước tính tháng này', 'est_cost_usd_month') + '</h3><p class="big">' + usd(lo) + ' đến ' + usd(hi) + '</p><p class="mut sm">Đơn giá thấp ' + usd(0.12) + ' và cao ' + usd(0.24) + ' mỗi giờ, ước tính nội bộ, chưa đo thật. Tháng trước: n/a (dữ liệu bắt đầu ' + TREND.first_data_day + ').</p></article>' +
      '<article class="card"><h3>Chi của người dùng thử <span class="tag est">ƯỚC TÍNH</span></h3><p class="big">' + usd(trial.lo) + ' đến ' + usd(trial.hi) + '</p><p class="mut sm">Chi cho tài khoản chưa trả phí, tính vào chi chung.</p></article>' +
      '<article class="card"><h3>' + L('Biên lợi nhuận ước tính', 'est_margin') + ' <span class="tag est">ƯỚC TÍNH</span></h3><p class="big">' + usd(margin(hi)) + ' đến ' + usd(margin(lo)) + '</p><p class="mut sm">= doanh thu ước tính trừ chi. Phần trăm biên: ' + (R2 > 0 ? n((margin(hi) / R2) * 100, 0) + '% đến ' + n((margin(lo) / R2) * 100, 0) + '%' : 'n/a vì chưa có doanh thu') + '. Chưa tính phí thanh toán, thuế, hạ tầng, hỗ trợ.</p></article></section>' +
      '<section class="card"><h2>' + L('Doanh thu ước tính theo ngày, 14 ngày', 'est_revenue_usd_day') + ' <span class="tag est">ƯỚC TÍNH</span></h2>' + chart + '<p class="mut sm">Trục bắt đầu từ 0. Doanh thu chỉ có từ 01/12 (khách trả phí đầu tiên). Cột nét đứt là hôm nay, chưa trọn ngày.</p></section>' +
      '<section class="card"><h2>Theo từng người</h2>' + (isOwner ? '<div class="tscroll" tabindex="0" role="region" aria-label="Bảng theo từng người, cuộn ngang được"><table class="t"><caption class="sr">Doanh thu ước tính và chi theo từng người, chỉ owner thấy</caption><thead><tr><th scope="col">Tài khoản</th><th scope="col">Gói</th><th scope="col" class="num">Doanh thu ước tính tháng</th><th scope="col" class="num">Chi ước tính tháng</th></tr></thead><tbody>' + per + '</tbody></table></div>' : '<div class="st st-gate">' + ic('lock') + '<div><p class="st-t">Chỉ chủ xem theo từng người</p><p class="st-h">Admin thấy tổng, không thấy chi tiết từng tài khoản (Q-AD4=A).</p></div></div>') + '</section>' +
      '<p class="mut sm">Kịch bản giá là con số giả định để so sánh, không phải giá đã công bố.</p>';
    return { code: 'AD-S16', body: R.stateWrap({ ok, skeleton: '<section class="grid g3">' + [1, 2, 3].map(() => '<article class="card">' + sk(110) + '</article>').join('') + '</section>' + sk(220), emptyTitle: 'Chưa có dữ liệu doanh thu', emptyHint: 'Cần giá kịch bản và ít nhất một khách trả phí.' }), mbx: H.revMbx() };
  };
  function SEED_PER() {
    const paying = R.ACCOUNTS.filter((a) => a.plan === 'paid' && a.status === 'active');
    return paying.map((a) => { const rv = Math.round((X.rev.price_usd * 7) / 30 * 100) / 100, c = Math.round((a.used_seconds_month / 3600) * 0.24 * 100) / 100; return '<tr><td class="mono">' + a.account_ref + '</td><td>trả phí</td><td class="num">' + usd(rv) + '</td><td class="num">' + usd(c) + '</td></tr>'; }).join('') || '<tr><td colspan="4" class="mut">Chưa có khách trả phí.</td></tr>';
  }

  /* ========== AD-S17 giá kịch bản và thu tiền thủ công ========== */
  const dateOk = (s) => { const m = String(s).trim().match(/^(\d{2})\/(\d{2})\/(\d{4})$/); if (!m) return 'Nhập đúng dạng dd/mm/yyyy'; const d = new Date(Date.UTC(+m[3], +m[2] - 1, +m[1])); if (d.getUTCMonth() !== +m[2] - 1) return 'Ngày không tồn tại'; if (d.getTime() > (window.RLT_LIVE ? Date.now() : Date.UTC(2026, 11, 7))) return 'Không được ghi ngày ở tương lai'; return ''; };
  R.A['rev.price'] = function (ds, el) {
    const r = X.rev;
    const open = () => R.openDialog({
      title: 'Đặt giá kịch bản gói tháng', icon: 'coin', body: '<p>Giá này chỉ để <b>ước tính</b>, không phải giá đã công bố. Đổi giá thì doanh thu ước tính tính lại cho cả 14 ngày. Phiên bản hiện tại: v' + r.version + '.</p>',
      fields: [
        { id: 'f-p', type: 'text', mode: 'decimal', label: 'Giá mỗi tháng (USD, lớn hơn 0 và tối đa 10.000)', field: 'plan_price_usd_per_month', value: r.price_usd === null ? '' : String(r.price_usd).replace('.', ','), req: 'Số lớn hơn 0, tối đa 10.000', validate: (s) => { const v = parseFloat(String(s).replace(',', '.')); return /^\d+([.,]\d{1,2})?$/.test(s.trim()) && v > 0 && v <= 10000 ? '' : 'Nhập số USD lớn hơn 0 và tối đa 10.000, tối đa 2 chữ số thập phân'; } },
        { id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 }],
      confirm: 'Lưu giá kịch bản',
      onConfirm(v) { const old = r.price_usd === null ? 'chưa đặt' : usd(r.price_usd), pr = parseFloat(v['f-p'].replace(',', '.')); r.price_usd = pr; r.version += 1; r.conflict = false; r.updated_at = '07/12 19:4' + Math.min(9, (X.audit_extra || []).length); r.updated_by = 'chu@mau.example'; R.audit('revenue.scenario_update', 'plan_price_usd_per_month', old, usd(pr), v['f-r']); R.rerender('h1'); R.toast('Đã lưu giá kịch bản ' + usd(pr) + ' (mô phỏng). Doanh thu ước tính đã tính lại.'); },
    }, el);
    if (r.conflict) {
      R.openDialog({
        title: 'Có người vừa đổi giá', tone: 'danger', icon: 'alert', body: '<p><code>version_conflict</code>: <b>' + esc(r.conflict_by) + '</b> vừa đặt giá <b>' + usd(r.conflict_price) + '</b> khi bạn đang sửa bản v' + r.version + '. Lưu đè sẽ mất thay đổi của họ. Hãy tải lại giá mới rồi quyết định.</p>',
        fields: [], confirm: 'Tải lại giá mới',
        onConfirm() { r.price_usd = r.conflict_price; r.version += 1; r.conflict = false; r.updated_by = r.conflict_by; r.updated_at = '07/12 19:41'; R.rerender('h1'); R.toast('Đã tải lại giá mới ' + usd(r.price_usd) + '. Mở lại hộp để sửa tiếp nếu cần.'); },
      }, el);
    } else open();
  };
  R.A['rev.add'] = function (ds, el) {
    const r = X.rev;
    R.openDialog({
      title: 'Ghi nhận khoản thu thủ công', icon: 'wallet', body: '<p>Khoản này là <b>THỦ CÔNG, chưa đối soát</b>. Không sửa được sau khi lưu, chỉ hủy bằng bút toán đảo. Lưu bằng micro-USD (1 USD = 1.000.000).</p>',
      fields: [
        { id: 'f-a', type: 'text', mode: 'decimal', label: 'Số tiền (USD, lớn hơn 0 và tối đa 1.000.000)', field: 'amount_usd', req: 'Số lớn hơn 0, tối đa 1.000.000', validate: (s) => { const v = parseFloat(s.replace(',', '.')); return /^\d+([.,]\d{1,2})?$/.test(s.trim()) && v > 0 && v <= 1000000 ? '' : 'Nhập số USD lớn hơn 0, tối đa 1.000.000, tối đa 2 chữ số thập phân'; } },
        { id: 'f-d', type: 'text', mode: 'text', label: 'Ngày thu (dd/mm/yyyy, không ở tương lai)', field: 'recorded_for', value: '07/12/2026', req: 'Ngày hợp lệ, không ở tương lai', validate: dateOk },
        { id: 'f-c', type: 'text', mode: 'text', label: 'Tài khoản (tùy chọn, mã acc_…)', field: 'account_ref', validate: (s) => (!s.trim() || /^acc_[a-z0-9]{4}$/.test(s.trim()) ? '' : 'Mã dạng acc_k7m2, hoặc để trống') },
        { id: 'f-n', type: 'text', mode: 'text', label: 'Ghi chú (tùy chọn, tối đa 140 ký tự)', field: 'note', validate: (s) => (s.length <= 140 ? '' : 'Tối đa 140 ký tự') },
        { id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 }],
      confirm: 'Ghi nhận khoản thu',
      onConfirm(v) { const id = 'rev_' + p2(r.entries.length + 1), amt = parseFloat(v['f-a'].replace(',', '.')); r.entries.push({ id, kind: 'receipt', usd: amt, day: v['f-d'].trim(), account_ref: v['f-c'].trim() || '', note: v['f-n'].trim(), reason: v['f-r'], by: 'chu@mau.example', at: '07/12 19:4' + Math.min(9, (X.audit_extra || []).length), voids: null }); R.audit('revenue.entry_add', id + (v['f-c'].trim() ? ' (' + v['f-c'].trim() + ')' : ''), '', 'amount_usd=' + usd(amt) + ', recorded_for=' + v['f-d'].trim(), v['f-r']); R.rerender('h1'); R.toast('Đã ghi ' + id + ' (mô phỏng). Nhật ký: revenue.entry_add.'); },
    }, el);
  };
  R.A['rev.void'] = function (ds, el) {
    const r = X.rev, e = r.entries.find((x) => x.id === ds.id); if (!e) return;
    R.openDialog({
      title: 'Hủy khoản ' + e.id + ' bằng bút toán đảo', tone: 'danger', icon: 'trash', body: '<p>Khoản <b>' + usd(e.usd) + '</b> ngày ' + e.day + ' không bị xóa. Hệ thống thêm một bút toán đảo <b>' + usd(-e.usd) + '</b>, cả hai dòng đều được giữ để đối chiếu.</p>',
      fields: [{ id: 'f-r', type: 'textarea', label: 'Lý do hủy', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 }], confirm: 'Hủy bằng bút toán đảo',
      onConfirm(v) { const id = 'rev_' + p2(r.entries.length + 1); r.entries.push({ id, kind: 'void', usd: -e.usd, day: '07/12/2026', account_ref: e.account_ref, note: 'Hủy ' + e.id, reason: v['f-r'], by: 'chu@mau.example', at: '07/12 19:4' + Math.min(9, (X.audit_extra || []).length), voids: e.id }); R.audit('revenue.entry_void', e.id + (e.account_ref ? ' (' + e.account_ref + ')' : ''), 'amount_usd=' + usd(e.usd), 'bút toán đảo ' + usd(-e.usd), v['f-r']); R.rerender('h1'); R.toast('Đã hủy ' + e.id + ' bằng bút toán đảo ' + id + ' (mô phỏng).'); },
    }, el);
  };
  SC['gia-kich-ban'] = function () {
    if (!R.can('revenue.view')) return { code: 'AD-S17', body: H.gateBox({ why: 'role', title: 'Chỉ chủ và quản trị xem', hint: 'Vai viewer không thấy giá kịch bản và sổ thu tiền (Q-AD4 mặc định A).' }), mbx: H.revMbx() };
    const r = X.rev, owner = R.can('revenue.write'), detail = R.can('revenue.detail');
    const voided = {}; r.entries.forEach((e) => { if (e.voids) voided[e.voids] = e.id; });
    const net = R.isNum(r.net) ? r.net : r.entries.reduce((s, e) => s + e.usd, 0);
    const priceCard = '<article class="card"><h2>' + L('Giá kịch bản gói tháng', 'plan_price_usd_per_month') + ' <span class="tag est">ƯỚC TÍNH</span></h2>' + (r.price_usd === null ? '<p class="big mut">chưa đặt giá kịch bản</p><p class="mut sm">Doanh thu ước tính để trống cho đến khi owner đặt giá. Không tự điền (Q-AD5=A).</p>' : '<p class="big">' + usd(r.price_usd) + '<small> mỗi tháng</small></p><p class="mut sm">Phiên bản v' + r.version + ', ' + r.updated_at + ' bởi ' + esc(r.updated_by) + '. Doanh thu ngày = khách trả phí × giá ÷ 30.</p>') +
      (r.conflict ? '<div class="banner err" role="alert">' + ic('alert') + '<div><b>Có người vừa đổi giá:</b> ' + esc(r.conflict_by) + ' đặt ' + usd(r.conflict_price) + '. Lưu sẽ báo version_conflict.</div></div>' : '') +
      '<div class="row">' + R.actBtn('revenue.write', r.price_usd === null ? 'Đặt giá kịch bản' : 'Sửa giá kịch bản', 'data-act="rev.price"', 'sm primary', 'coin') + '</div>' + (owner ? '' : '<p class="mut sm">Chỉ owner đặt giá. Bạn đang xem ở chế độ chỉ đọc.</p>') + '</article>';
    const ledgerCard = '<article class="card"><h2>Tổng thu thủ công <span class="tag est">THỦ CÔNG, chưa đối soát</span></h2><p class="big">' + usd(net) + '</p><p class="mut sm">Tổng ròng ' + r.entries.length + ' bút toán, đã trừ bút toán đảo. Không phải doanh thu thật, chưa đối soát với sao kê hay cổng thanh toán.</p><div class="row">' + R.actBtn('revenue.write', 'Ghi nhận khoản thu', 'data-act="rev.add"', 'sm primary', 'plus') + '</div></article>';
    let table;
    if (!detail) table = '<div class="st st-gate">' + ic('lock') + '<div><p class="st-t">Chỉ chủ xem từng khoản thu</p><p class="st-h">Admin thấy tổng ròng ở trên, không thấy chi tiết từng khoản và từng người (Q-AD4=A).</p></div></div>';
    else {
      const rows = r.entries.slice().reverse().map((e) => { const isV = e.kind === 'void', struck = !!voided[e.id]; return '<tr' + (struck ? ' class="void"' : '') + '><td class="mono">' + e.id + '</td><td>' + (isV ? '<span class="chip warn">' + ic('flat') + 'Bút toán đảo của ' + esc(e.voids) + '</span>' : struck ? '<span class="chip">Đã hủy bởi ' + voided[e.id] + '</span>' : '<span class="chip ok">' + ic('check') + (e.kind === 'refund' ? 'Hoàn tiền' : 'Thu') + '</span>') + '</td><td class="num mono">' + (struck ? '<s>' + usd(e.usd) + '</s>' : usd(e.usd)) + '</td><td class="mono">' + e.day + '</td><td class="mono">' + (e.account_ref ? esc(e.account_ref) : '<span class="mut">-</span>') + '</td><td>' + esc(e.note || '') + '<br><span class="mut sm">' + esc(e.reason) + '</span></td><td class="mut sm">' + esc(e.by) + '<br>' + e.at + '</td><td>' + (!isV && !struck ? R.actBtn('revenue.write', 'Hủy', 'data-act="rev.void" data-id="' + e.id + '"', 'sm', 'trash') : '<span class="mut sm">-</span>') + '</td></tr>'; }).join('');
      table = '<div class="tscroll" tabindex="0" role="region" aria-label="Sổ thu tiền thủ công, cuộn ngang được"><table class="t"><caption class="sr">Sổ thu tiền thủ công, mới nhất trước. Khoản đã hủy giữ nguyên và gạch ngang, kèm bút toán đảo.</caption><thead><tr>' + [['id', 'Mã'], ['kind', 'Loại'], ['amount_usd', 'Số tiền'], ['recorded_for', 'Ngày thu'], ['account_ref', 'Tài khoản'], ['note', 'Ghi chú và lý do'], ['by', 'Người ghi'], ['', 'Thao tác']].map((c) => '<th scope="col"' + (c[0] === 'amount_usd' ? ' class="num"' : '') + '>' + (c[0] ? L(c[1], c[0]) : esc(c[1])) + '</th>').join('') + '</tr></thead><tbody>' + (rows || '<tr><td colspan="8" class="mut">Chưa có khoản thu nào. Dùng "Ghi nhận khoản thu" khi nhận tiền.</td></tr>') + '</tbody></table></div>';
    }
    const ok = '<div class="note est">' + ic('info') + 'Khoản thu ở đây là <b>THỦ CÔNG, chưa đối soát</b>: owner tự nhập, không nối cổng thanh toán. Không sửa, không xóa: sai thì hủy bằng bút toán đảo, cả hai dòng được giữ.</div><section class="grid g2">' + priceCard + ledgerCard + '</section><section class="card"><h2>Sổ thu tiền thủ công</h2>' + table + '</section><p class="mut sm"><span class="tag mo">MÔ PHỎNG</span> Màn mới AD-S17 <span class="tag est">ĐỀ XUẤT</span>.</p>';
    return { code: 'AD-S17', body: R.stateWrap({ ok, skeleton: '<section class="grid g2"><article class="card">' + sk(150) + '</article><article class="card">' + sk(150) + '</article></section>' + sk(200), emptyTitle: 'Chưa có giá và chưa có khoản thu', emptyHint: 'Owner đặt giá kịch bản, rồi ghi nhận khoản thu khi nhận tiền thật.' }), mbx: H.revMbx() };
  };
})();
