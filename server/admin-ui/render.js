/* render.js của v3a "Bàn điều khiển vận hành": mật độ cao, tối là mặc định, biểu đồ đường có đánh dấu N, N-1, N-7. Dữ liệu MÔ PHỎNG. */
(function () {
  'use strict';
  const R = RLT, { n, usd, sec, dur, clock, esc, delta, L, S, D, SERIES, DAY_LABELS, NOW, TODAY } = R;
  const ratio = (a, b) => (R.isNum(a) && R.isNum(b) && b > 0 ? (a / b) * 100 : NaN);
  const ic = R.ic;
  /* 5 nhóm ở thanh trên, mỗi nhóm có hàng màn con (đủ 17 màn). Mã AD-S13 đến S17 là [ĐỀ XUẤT]. */
  const GROUPS = [
    ['phan-tich', 'Phân tích', 'chart', [['tong-quan', 'Tổng quan', 'AD-S02'], ['xu-huong', 'Xu hướng 7/30/90 ngày', 'AD-S15'], ['doanh-thu', 'Doanh thu và biên lợi nhuận', 'AD-S16'], ['gia-kich-ban', 'Giá kịch bản và thu tiền', 'AD-S17']]],
    ['tai-khoan', 'Tài khoản', 'users', [['tai-khoan', 'Danh sách', 'AD-S03'], ['allowlist', 'Allowlist và blocked_v1', 'AD-S05'], ['phut-dung', 'Phút dùng', 'AD-S08'], ['han-muc', 'Hạn mức từng người', 'AD-S09']]],
    ['van-hanh', 'Vận hành', 'pulse', [['lease', 'Lease đang chạy', 'AD-S06'], ['tran-chi', 'Trần chi và dừng', 'AD-S07'], ['canh-bao', 'Cảnh báo', 'AD-S10']]],
    ['he-thong', 'Hệ thống', 'toggle', [['phien-ban', 'Phiên bản app', 'AD-S13'], ['tinh-nang', 'Cờ tính năng', 'AD-S14']]],
    ['nhat-ky', 'Nhật ký', 'list', [['nhat-ky', 'Kiểm toán', 'AD-S11'], ['dang-nhap-loi', 'Đăng nhập thất bại', 'AD-S12']]],
  ];
  const groupOf = (route) => GROUPS.find((g) => g[3].some((m) => m[0] === route)) || GROUPS[0];
  const TITLE = { 'dang-nhap': 'Đăng nhập quản trị', 'tong-quan': 'Tổng quan', 'xu-huong': 'Xu hướng 7, 30, 90 ngày', 'doanh-thu': 'Doanh thu ước tính và biên lợi nhuận', 'gia-kich-ban': 'Giá kịch bản và ghi nhận thu tiền', 'tai-khoan': 'Danh sách tài khoản', allowlist: 'Allowlist và công tắc blocked_v1', 'phut-dung': 'Phút dùng', 'han-muc': 'Hạn mức từng người', lease: 'Lease đang chạy', 'tran-chi': 'Trần chi và dừng toàn bộ', 'canh-bao': 'Cấu hình cảnh báo', 'nhat-ky': 'Nhật ký kiểm toán', 'dang-nhap-loi': 'Nhật ký đăng nhập thất bại', 'phien-ban': 'Phiên bản app', 'tinh-nang': 'Cờ tính năng' };
  const X = R.X;
  /* Doanh thu ước tính = khách trả phí × giá kịch bản gói tháng ÷ 30 (đặt giá thì tính lại; chưa đặt thì cổng chặn, không tự điền: Q-AD5=A) */
  const recalcRev = () => { const p = X.rev.price_usd; if (R.isNum(p)) SERIES.est_revenue_usd_day.vals = SERIES.customers_paying.vals.map((c) => Math.round(((c * p) / 30) * 100) / 100); };
  /* Cổng doanh thu theo vai (Q-AD4=A) và theo giá kịch bản (Q-AD5=A). Trả null nếu được xem, ngược lại trả {why, title, hint}. */
  const revGate = () => {
    if (!R.can('revenue.view')) return { why: 'role', title: 'Chỉ chủ và quản trị xem', hint: 'Vai viewer không thấy doanh thu và biên lợi nhuận (Q-AD4 mặc định A). Nhờ owner hoặc admin.' };
    if (!R.isNum(X.rev.price_usd)) return { why: 'price', title: 'Chưa đặt giá kịch bản', hint: 'Không tự điền giá (Q-AD5 mặc định A). Owner đặt giá ở màn Giá kịch bản để thấy doanh thu ước tính.' };
    return null;
  };
  const gateBox = (g) => '<div class="st st-gate"><svg class="ic" aria-hidden="true" viewBox="0 0 24 24"><use href="#i-' + (g.why === 'role' ? 'lock' : 'info') + '"/></svg><div><p class="st-t">' + esc(g.title) + '</p><p class="st-h">' + esc(g.hint) + (g.why === 'price' ? ' <a href="#/gia-kich-ban">Mở màn Giá kịch bản</a>' : '') + '</p></div></div>';

  /* ---------- Thành phần nhỏ ---------- */
  const dB = (d) => '<span class="dl t-' + d.tone + '"><span aria-hidden="true">' + R.arrow(d) + '<b>' + esc(d.absTxt) + '</b> <i>' + esc(d.pctTxt) + '</i></span><span class="sr">' + esc(d.sr) + '</span></span>';
  const judge = (d) => (d.tone === 'bad' ? 'bất lợi' : d.tone === 'good' ? 'có lợi' : d.tone === 'na' ? 'n/a' : 'trung tính');
  const unitSplit = (s) => esc(s).replace(/ (USD|giây)$/, '<small> $1</small>');
  const cmp = (key, i) => { const s = SERIES[key]; return { d1: delta(s.vals[i], s.vals[i - 1], s.kind, s.fmt), d7: delta(s.vals[i], s.vals[i - 7], s.kind, s.fmt) }; };
  const spark = (vals) => {
    const w = 84, h = 22, mx = Math.max.apply(null, vals) || 1;
    const pts = vals.map((v, i) => [(i / (vals.length - 1)) * (w - 4) + 2, h - 3 - (v / mx) * (h - 6)]);
    return '<svg class="spark" viewBox="0 0 ' + w + ' ' + h + '" aria-hidden="true"><polyline points="' + pts.map((p) => p[0].toFixed(1) + ',' + p[1].toFixed(1)).join(' ') + '"/><circle cx="' + pts[pts.length - 1][0].toFixed(1) + '" cy="' + pts[pts.length - 1][1].toFixed(1) + '" r="2.4"/></svg>';
  };
  const bar = (p, cls) => '<span class="bar ' + (cls || '') + '" role="img" aria-label="' + (R.isNum(p) ? n(p, 1) + ' phần trăm' : 'n/a') + '"><i style="width:' + (R.isNum(p) ? Math.min(100, p) : 0) + '%"></i></span>';
  const pctCls = (p) => (!R.isNum(p) ? '' : p >= 100 ? 'bad' : p >= 80 ? 'warn' : 'ok');
  const sk = (h) => '<div class="sk-box" style="height:' + h + 'px"></div>';

  /* ---------- Biểu đồ đường (v3a) ---------- */
  function lineChart(key, o) {
    const ser = SERIES[key], v = ser.vals, W = 600, H = 214, pl = 48, pr = 14, pt = 16, pb = 28;
    const x = (i) => pl + ((W - pl - pr) * i) / (v.length - 1), y = (val) => pt + (H - pt - pb) * (1 - val / o.max);
    let g = '';
    for (let t = 0; t <= 4; t++) { const val = (o.max * t) / 4; g += '<line class="gl" x1="' + pl + '" x2="' + (W - pr) + '" y1="' + y(val).toFixed(1) + '" y2="' + y(val).toFixed(1) + '"/><text class="ax" x="' + (pl - 6) + '" y="' + (y(val) + 4).toFixed(1) + '" text-anchor="end">' + n(val, o.dec || 0) + '</text>'; }
    DAY_LABELS.forEach((d, i) => { g += '<text class="ax" x="' + x(i).toFixed(1) + '" y="' + (H - 8) + '" text-anchor="middle">' + d.slice(0, 5) + '</text>'; });
    if (o.cap) g += '<line class="cap" x1="' + pl + '" x2="' + (W - pr) + '" y1="' + y(o.cap).toFixed(1) + '" y2="' + y(o.cap).toFixed(1) + '"/><text class="axw" x="' + (pl + 6) + '" y="' + (y(o.cap) - 5).toFixed(1) + '">' + o.capLabel + '</text>';
    const pts = v.map((val, i) => x(i).toFixed(1) + ',' + y(val).toFixed(1)).join(' ');
    const guide = (i, cls) => '<line class="gd ' + cls + '" x1="' + x(i).toFixed(1) + '" x2="' + x(i).toFixed(1) + '" y1="' + y(v[i]).toFixed(1) + '" y2="' + (H - pb) + '"/>';
    g += guide(NOW - 7, 'm7') + guide(NOW - 1, 'm1') + guide(NOW, 'm0');
    g += '<polyline class="ln" points="' + pts + '"/>';
    g += v.map((val, i) => '<circle class="pt" data-i="' + i + '" cx="' + x(i).toFixed(1) + '" cy="' + y(val).toFixed(1) + '" r="2.4"/>').join('');
    // N-7: tam giác; N-1: hình thoi; N: vòng tròn đặc
    const cx7 = x(NOW - 7), cy7 = y(v[NOW - 7]), cx1 = x(NOW - 1), cy1 = y(v[NOW - 1]), c0 = x(NOW), cy0 = y(v[NOW]);
    g += '<path class="mk m7" d="M' + cx7 + ' ' + (cy7 - 6) + ' l6 11 h-12 z"/><text class="ml m7" x="' + cx7 + '" y="' + (cy7 - 11) + '" text-anchor="middle">N-7</text>';
    g += '<path class="mk m1" d="M' + cx1 + ' ' + (cy1 - 6) + ' l6 6 l-6 6 l-6 -6 z"/><text class="ml m1" x="' + cx1 + '" y="' + (cy1 - 11) + '" text-anchor="middle">N-1</text>';
    g += '<circle class="mk m0" cx="' + c0 + '" cy="' + cy0 + '" r="6"/><text class="ml m0" x="' + (c0 - 11) + '" y="' + (cy0 + 4) + '" text-anchor="end">N</text>';
    g += '<line class="cur" x1="0" x2="0" y1="' + pt + '" y2="' + (H - pb) + '"/>';
    return '<div class="chart" tabindex="0" role="group" data-key="' + key + '" data-pl="' + pl + '" data-pr="' + pr + '" aria-label="Biểu đồ đường ' + esc(ser.label) + ' 14 ngày. Dùng mũi tên trái phải để đọc từng ngày, Home và End để nhảy tới đầu hoặc cuối."><svg viewBox="0 0 ' + W + ' ' + H + '" role="presentation">' + g + '</svg></div>' +
      '<p class="readout" id="ro-' + key + '" aria-live="polite"></p>';
  }
  // R3-07: gio/ngay that cua trinh duyet (khong chuoi go cung); do lech UTC tinh tu may nguoi dung.
  const p2 = (v) => String(v).padStart(2, '0');
  const hmNow = () => { const d = new Date(); return p2(d.getHours()) + ':' + p2(d.getMinutes()); };
  const stampNow = () => { const d = new Date(), o = -d.getTimezoneOffset(), a = Math.abs(o); return p2(d.getDate()) + '/' + p2(d.getMonth() + 1) + ' ' + hmNow() + ' (UTC' + (o < 0 ? '-' : '+') + Math.floor(a / 60) + (a % 60 ? ':' + p2(a % 60) : '') + ')'; };
  const legend = (cap) => '<ul class="legend"><li><svg class="lgs" viewBox="0 0 16 16"><circle cx="8" cy="8" r="5.5" class="mk m0"/></svg>N hôm nay (' + DAY_LABELS[NOW] + ', đến ' + hmNow() + ')</li><li><svg class="lgs" viewBox="0 0 16 16"><path class="mk m1" d="M8 2l6 6-6 6-6-6z"/></svg>N-1 (' + DAY_LABELS[NOW - 1] + ')</li><li><svg class="lgs" viewBox="0 0 16 16"><path class="mk m7" d="M8 2l7 12H1z"/></svg>N-7 (' + DAY_LABELS[NOW - 7] + ')</li>' + (cap ? '<li><svg class="lgs" viewBox="0 0 16 16"><path class="cap" d="M0 8h16"/></svg>' + cap + '</li>' : '') + '</ul>';
  const readoutHtml = (key, i) => {
    const ser = SERIES[key]; const a = i >= 1 ? delta(ser.vals[i], ser.vals[i - 1], ser.kind, ser.fmt) : null, b = i >= 7 ? delta(ser.vals[i], ser.vals[i - 7], ser.kind, ser.fmt) : null;
    return '<b class="rd-d">' + DAY_LABELS[i] + (i === NOW ? ' (N)' : i === NOW - 1 ? ' (N-1)' : i === NOW - 7 ? ' (N-7)' : '') + '</b> <b class="rd-v">' + esc(ser.fmt(ser.vals[i])) + '</b>' +
      '<span class="rd-c">so ngày trước ' + (a ? dB(a) : 'n/a') + '</span><span class="rd-c">so 7 ngày trước ' + (b ? dB(b) : 'n/a') + '</span>';
  };

  /* ---------- Màn hình ---------- */
  function noteEst() { return '<p class="note-est"><span class="tag est">ƯỚC TÍNH</span> Mọi số tiền là ước tính, không phải hóa đơn; giây tính gồm cả khoảng im lặng. Doanh thu ƯỚC TÍNH = số khách trả phí × giá kịch bản gói tháng ÷ 30 (giá đang đặt: ' + (R.isNum(X.rev.price_usd) ? usd(X.rev.price_usd) : 'chưa đặt') + '). <b>Thanh toán còn hoãn</b>, chưa có hóa đơn hay đối soát. Chi phí tính theo đơn giá cao ' + n(D.budget.price_high_usd_per_hour, 2) + ' USD mỗi giờ.</p>'; }


  /* AC-AD09.2: so lan bi tu choi vi day trong 24 gio; tu 8 lan tro len co chu va bieu tuong canh bao. */
  const CAP_FULL_WARN = 8;
  function capFullText() {
    const x = TODAY.capacity_full_24h;
    if (!R.isNum(x)) return 'chưa đo được';
    return n(x) + ' lần trong 24 giờ' + (x >= CAP_FULL_WARN ? ': nhiều, người dùng đang bị từ chối vì máy chủ đầy luồng, cân nhắc nâng trần luồng' : '');
  }
  function capFullChip() {
    const x = TODAY.capacity_full_24h;
    if (!R.isNum(x)) return '';
    const hi = x >= CAP_FULL_WARN;
    return '<span class="chip' + (hi ? ' warn' : '') + '" id="capfull">' + (hi ? ic('alert') : ic('pulse')) + 'Bị từ chối vì đầy (24 giờ): <b>' + n(x) + '</b>' + (hi ? ' (nhiều)' : '') + '</span>';
  }
  /* AC-AD20.5, AD21.3, AD23.7: the phan tich that. Gia tri null la "khong co nguon" (khong phai 0); nguon tron co ty le; cu hon 120 giay la du lieu cu. */
  const AN_STALE_SECONDS = 120;
  function anMetricText(m) {
    if (!m || m.value === null || m.value === undefined) return 'không có nguồn';
    return n(m.value);
  }
  function anSourceText(m) {
    if (!m) return '';
    const x = m.source_mix;
    if (x) return 'gồm nhiều nguồn: ' + x.reconciled_pct + '% reconciled, ' + x.reported_pct + '% reported, ' + x.observed_pct + '% observed';
    return m.source_label ? 'nguồn ' + m.source_label : '';
  }
  // AD23.4/AD23.5: so voi hom qua, mui ten + dau bang chu, mau theo polarity; so chua tron/tai dung thi mo (muted) kem nhan.
  function anDelta(m, id) {
    if (!m) return '';
    const micro = m.unit === 'micro_usd', d = micro ? m.delta_1d_micro_usd : m.delta_1d;
    if (d === null || d === undefined) return '<span class="mut" id="' + id + '">so hôm qua: n/a</span>';
    // AD23.4: |pct| < 5% (may chu tra trend 'flat') -> '▬ khong doi', trung tinh; khong dung dau cua d.
    const flat5 = m.trend_1d === 'flat';
    const dir = flat5 ? 0 : d > 0 ? 1 : d < 0 ? -1 : 0, pol = m.polarity;
    const tone = dir === 0 || pol === 'neutral' || pol === 'caution' ? 'flat' : ((pol === 'up_bad') === (dir > 0) ? 'bad' : 'good');
    const full = !m.ref_1d || m.ref_1d.data_status === 'complete';
    // AD21.4: delta chi phi la KHOANG (dau thap den dau cao), vd +0,06 den +0,12 USD.
    const dl = micro && typeof m.delta_low_1d_micro_usd === 'number' ? m.delta_low_1d_micro_usd : null;
    const sg = (v) => (v > 0 ? '+' : v < 0 ? '-' : '');
    const mag = micro ? (dl !== null ? sg(dl) + usd(Math.abs(dl) / 1e6) + ' đến ' + sg(d) + usd(Math.abs(d) / 1e6) : usd(Math.abs(d) / 1e6)) : n(Math.abs(d));
    const word = dir > 0 ? '▲ tăng ' : dir < 0 ? '▼ giảm ' : '▬ không đổi ';
    const pct = m.pct_1d !== null && m.pct_1d !== undefined ? ' (' + (m.pct_1d > 0 ? '+' : m.pct_1d < 0 ? '-' : '') + n(Math.abs(m.pct_1d), 1) + '%)' : '';
    const judge = tone === 'bad' ? 'bất lợi' : tone === 'good' ? 'có lợi' : 'trung tính';
    return '<span class="dl t-' + (full ? tone : 'na') + (full ? '' : ' muted') + '" id="' + id + '">so hôm qua ' + word + esc(mag) + esc(pct) + ', ' + judge + '</span>' +
      (full ? '' : ' <span class="chip" id="' + id + '-lbl">so với ngày chưa trọn hoặc số tái dựng</span>');
  }
  function anBlock() {
    const lv = window.RLT_LIVE, a = lv && lv.an;
    if (!a) return '<p class="cs" id="an-card">Chưa tải được số liệu phân tích.</p>';
    const by = {}; (a.metrics || []).forEach((m) => { by[m.key] = m; });
    const age = Math.round((Date.now() - lv.anAt) / 1000);
    const stale = age > AN_STALE_SECONDS;
    const at = String(a.computed_at || '').slice(11, 19);
    return '<div id="an-card"><dl class="kv"><div><dt>' + L('Giây dùng hôm nay', 'seconds_eff') + '</dt><dd id="an-sec">' + esc(anMetricText(by.seconds_eff)) + ' <span class="pc" id="an-src">' + esc(anSourceText(by.seconds_eff)) + '</span></dd></div>' +
      '<div><dt>Giây dùng so hôm qua</dt><dd>' + anDelta(by.seconds_eff, 'an-d-sec') + '</dd></div><div><dt>Chi ước tính (đơn giá cao)</dt><dd>' + anDelta(by.cost_micro_usd, 'an-d-cost') + '</dd></div>' +
      '<div><dt>' + L('Tài khoản đã xóa (M-08b)', 'accounts_deleted') + '</dt><dd id="an-del">' + esc(anMetricText(by.accounts_deleted)) + '</dd></div></dl>' +
      '<p class="cs" id="an-age">Tính lúc ' + esc(at) + ' UTC, ' + age + ' giây trước' + (stale ? ' <span class="chip warn" id="an-stale">' + ic('alert') + 'dữ liệu cũ</span>' : '') + '.</p></div>';
  }
  R.stampNow = stampNow; R.anBlock = anBlock; R.anMetricText = anMetricText; R.anSourceText = anSourceText;


  // AD13.1: 11 chi bao suc khoe (a den k), moi chi bao co trang thai bang chu (Tot, Chu y, Loi) + bieu tuong + gio cap nhat. Khong do duoc thi "Chu y, chua do duoc", khong bia so.
  function healthIndicators() {
    const h = (window.RLT_LIVE && window.RLT_LIVE.health) || null;
    if (!h) return '';
    const at = 'cập nhật ' + String(h.computed_at || '').slice(11, 19) + ' UTC';
    const miss = (v) => v === null || v === undefined;
    const ST = { tot: ['Tốt', 'check', 'good'], chuy: ['Chú ý', 'alert', 'warn'], loi: ['Lỗi', 'stop', 'bad'] };
    const sec = h.secrets_status || {}, secMissing = Object.keys(sec).filter((k) => sec[k] !== 'set');
    const ls = h.lease_streams || {}, lsP = ls.max > 0 ? (ls.used / ls.max) * 100 : 0;
    const warns = h.config_warnings || [];
    const kb = (b) => (b >= 1048576 ? n(b / 1048576, 1) + ' MB' : n(Math.round(b / 1024)) + ' KB');
    const rows = [
      ['a', 'Máy chủ', h.server_up === true ? 'tot' : 'loi', h.server_up === true ? 'đang chạy' : 'không phản hồi'],
      ['b', 'Ghi cơ sở dữ liệu', h.db_writable === true ? 'tot' : 'loi', h.db_writable === true ? 'ghi được' : 'không ghi được'],
      ['c', 'Bộ quét lần chạy gần nhất', miss(h.sweeper_last_run) ? 'chuy' : 'tot', miss(h.sweeper_last_run) ? 'chưa đo được' : String(h.sweeper_last_run)],
      ['d', 'Luồng đồng thời', lsP >= 100 ? 'loi' : lsP >= 80 ? 'chuy' : 'tot', n(ls.used) + ' trên ' + n(ls.max)],
      ['e', 'Đĩa trống', miss(h.disk_free) ? 'chuy' : 'tot', miss(h.disk_free) ? 'chưa đo được' : String(h.disk_free)],
      ['f', 'Kích thước cơ sở dữ liệu', miss(h.db_size) ? 'chuy' : 'tot', miss(h.db_size) ? 'chưa đo được' : kb(h.db_size)],
      ['g', 'Kích thước nhật ký', miss(h.log_size) ? 'chuy' : 'tot', miss(h.log_size) ? 'chưa đo được' : String(h.log_size)],
      ['h', 'Lỗi 5xx trong 15 phút', miss(h.errors_5xx_15m) ? 'chuy' : (h.errors_5xx_15m > 0 ? 'chuy' : 'tot'), miss(h.errors_5xx_15m) ? 'chưa đo được' : String(h.errors_5xx_15m)],
      ['i', 'Chế độ và phiên bản', 'tot', (h.mode === 'real' ? 'thật' : 'mô phỏng') + ', ' + String(h.version || '')],
      ['j', 'Sao lưu gần nhất', miss(h.backup_last) ? 'chuy' : 'tot', miss(h.backup_last) ? 'chưa có kịch bản sao lưu' : String(h.backup_last)],
      ['k', 'Bí mật và cấu hình', secMissing.length ? 'loi' : (warnings_len(warns) || h.admin_list_ok === false) ? 'chuy' : 'tot', secMissing.length ? 'thiếu: ' + secMissing.join(', ') : warnings_len(warns) ? warnings_len(warns) + ' cảnh báo cấu hình' : (h.admin_list_ok === false ? 'danh sách quản trị có vấn đề' : 'đủ, không có cảnh báo')],
    ];
    function warnings_len(w) { return Array.isArray(w) ? w.length : 0; }
    return '<ul class="hind" id="hv-ind" aria-label="Chỉ báo sức khỏe máy chủ">' + rows.map((r) => {
      const st = ST[r[2]];
      return '<li data-hi="' + r[0] + '" class="hi-' + st[2] + '"><span class="hi-k">' + r[0] + '</span> <b>' + esc(r[1]) + '</b>: <span class="chip hi-chip">' + ic(st[1]) + '<span class="hi-st">' + st[0] + '</span></span> <span class="hi-v">' + esc(r[3]) + '</span> <span class="mut sm hi-at">' + esc(at) + '</span></li>';
    }).join('') + '</ul>';
  }
  /* AC-AD13.2: khoi suc khoe + phan tich cua Tong quan; tach rieng de 15 giay cap nhat lai DUNG khoi nay, khong ve lai ca man hinh. */
  function homeHealthHtml() {
    return '<div id="hv-box">' + '<dl class="kv">' + [['lease_streams_active', 'Luồng đồng thời', TODAY.lease_streams_active + ' trên ' + TODAY.lease_cap], ['capacity_full_24h', 'Bị từ chối vì đầy luồng', capFullText()], ['service_pause_level', 'Dừng toàn bộ', 'mức ' + D.pause.level], ['backend_mode', 'Chế độ máy chủ', X.backend === 'real' ? 'thật' : 'mô phỏng'], ['errors_5xx_15m', 'Lỗi 5xx 15 phút', hv('errors_5xx_15m', 'chưa đo được')], ['db_writable', 'Ghi cơ sở dữ liệu', hv('db_writable', 'chưa đo được')], ['disk_free_percent', 'Đĩa trống', hv('disk_free', 'chưa đo được')], ['last_backup_at', 'Sao lưu gần nhất', hv('backup_last', 'chưa có kịch bản sao lưu')]].map((r) => '<div><dt>' + L(r[1], r[0]) + '</dt><dd>' + esc(r[2]) + '</dd></div>').join('') + '</dl>' + healthIndicators() + '<p class="cs">' + hv('_age', '') + '</p>' + anBlock() + '</div>';
  }
  R.homeHealthHtml = homeHealthHtml;

  // Giá trị sức khỏe lấy từ /health thật; null hoặc thiếu thì ghi rõ là chưa đo, không bịa số.
  function hv(key, na) {
    const h = (window.RLT_LIVE && window.RLT_LIVE.health) || null;
    if (key === '_age') { const at = window.RLT_LIVE && window.RLT_LIVE.healthAt; if (!at) return na; const s = Math.round((Date.now() - at) / 1000); return 'Sức khỏe cập nhật ' + s + ' giây trước' + (s > 60 ? ' (dữ liệu cũ)' : '') + '.'; }
    if (!h || h[key] === null || h[key] === undefined) return na;
    if (typeof h[key] === 'boolean') return h[key] ? 'được' : 'không ghi được';
    return String(h[key]);
  }

  function sTongQuan() {
    const gate = revGate();
    const tiles = [['customers_total'], ['customers_paying', 'ƯỚC TÍNH ĐỊNH NGHĨA'], ['customers_active_day'], ['used_seconds_day'], ['est_cost_usd_day'], ['est_revenue_usd_day', 'ƯỚC TÍNH']].map((t) => {
      const ser = SERIES[t[0]], c = cmp(t[0], NOW), val = ser.vals[NOW];
      if (t[0] === 'est_revenue_usd_day' && gate) return '<article class="kpi kpi-gate"><h3>' + L(ser.label, ser.field) + ' <span class="tag est">ƯỚC TÍNH</span></h3><p class="v v-na">' + (gate.why === 'role' ? ic('lock') + 'Chỉ chủ và quản trị xem' : 'chưa đặt giá kịch bản') + '</p><p class="cs">' + (gate.why === 'role' ? 'Viewer không xem doanh thu.' : '<a href="#/gia-kich-ban">Đặt giá kịch bản</a> để thấy số.') + '</p></article>';
      return '<article class="kpi"><h3>' + L(ser.label, ser.field) + (t[1] === 'ƯỚC TÍNH' ? ' <span class="tag est">ƯỚC TÍNH</span>' : '') + '</h3><p class="v">' + unitSplit(ser.fmt(val)) + '</p>' +
        '<dl class="cm"><div><dt>N-1</dt><dd>' + dB(c.d1) + '</dd></div><div><dt>N-7</dt><dd>' + dB(c.d7) + '</dd></div></dl>' + spark(ser.vals) + '</article>';
    }).join('');
    const rows = ['customers_total', 'customers_paying', 'customers_active_day', 'used_seconds_day', 'est_cost_usd_day', 'est_revenue_usd_day'].filter((k) => !(k === 'est_revenue_usd_day' && gate)).map((k) => {
      const ser = SERIES[k], c = cmp(k, NOW), v = ser.vals;
      const j = c.d1.tone === 'bad' || c.d7.tone === 'bad' ? 'bad' : c.d1.tone === 'good' || c.d7.tone === 'good' ? 'good' : 'flat';
      return '<tr><th scope="row">' + L(ser.label, ser.field) + (k === 'est_revenue_usd_day' ? ' <span class="tag est">ƯỚC TÍNH</span>' : '') + '</th><td class="num">' + esc(ser.fmt(v[NOW])) + '</td><td class="num">' + esc(ser.fmt(v[NOW - 1])) + '</td><td class="num">' + dB(c.d1) + '</td><td class="num">' + esc(ser.fmt(v[NOW - 7])) + '</td><td class="num">' + dB(c.d7) + '</td><td class="j-' + j + '">' + (j === 'bad' ? 'bất lợi' : j === 'good' ? 'có lợi' : 'trung tính') + '</td><td>' + spark(v) + '</td></tr>';
    }).join('');
    const dayP = ratio(TODAY.cost, D.budget.budget_day_usd), monP = ratio(TODAY.month_cost, D.budget.budget_month_usd);
    const ok = '<section class="grid g6" aria-label="Chỉ số chính, so sánh N-1 và N-7">' + tiles + '</section>' +
      '<p class="note-est wide"><span class="tag mo">MÔ PHỎNG</span> N là hôm nay <b>tính đến ' + new Date(Date.now() + 2 * 3600 * 1000).toISOString().slice(11, 16) + ' (UTC+2), chưa hết ngày</b>, nên so với N-1 và N-7 (đủ ngày) thường lệch lên. Mốc so sánh bằng 0 hiện <b>mới</b> hoặc <b>n/a</b>. Chi phí tăng là <span class="t-bad">xấu</span>, doanh thu và khách hàng tăng là <span class="t-good">tốt</span>, giây dùng trung tính.</p>' +
      '<section class="grid g2"><article class="card"><h2>' + L('Giây dùng theo ngày, 14 ngày', 'used_seconds_day') + '</h2>' + lineChart('used_seconds_day', { max: 48000, cap: Math.round((D.budget.budget_day_usd / D.budget.price_high_usd_per_hour) * 3600), capLabel: 'trần ngày ' + n(Math.round((D.budget.budget_day_usd / D.budget.price_high_usd_per_hour) * 3600)) + ' giây' }) + legend('trần chi ngày quy ra giây') + '</article>' +
      '<article class="card"><h2>' + L('Doanh thu ước tính theo ngày, 14 ngày', 'est_revenue_usd_day') + ' <span class="tag est">ƯỚC TÍNH</span></h2>' + (gate ? gateBox(gate) : lineChart('est_revenue_usd_day', { max: 12, dec: 0 }) + legend('')) + '</article></section>' +
      '<section class="grid g21"><article class="card"><h2>So sánh hôm nay với N-1 và N-7</h2><div class="tscroll" tabindex="0" role="region" aria-label="Bảng so sánh, cuộn ngang được"><table class="t"><caption class="sr">So sánh sáu chỉ số của hôm nay (N) với hôm qua (N-1) và bảy ngày trước (N-7), kèm chênh tuyệt đối, phần trăm và đánh giá</caption><thead><tr><th scope="col">Chỉ số</th><th scope="col" class="num">N 07/12</th><th scope="col" class="num">N-1 06/12</th><th scope="col" class="num">So N-1 (tuyệt đối, %)</th><th scope="col" class="num">N-7 30/11</th><th scope="col" class="num">So N-7 (tuyệt đối, %)</th><th scope="col">Đánh giá</th><th scope="col">14 ngày</th></tr></thead><tbody>' + rows + '</tbody></table></div>' + noteEst() + '</article>' +
      '<article class="card"><h2>Trần chi và hệ thống</h2><div class="cap2"><div><p class="cl">' + L('Chi hôm nay', 'est_cost_today_usd') + '</p><p class="cv">' + usd(TODAY.cost) + ' <small>/ ' + usd(D.budget.budget_day_usd) + '</small></p>' + bar(dayP, pctCls(dayP)) + '<p class="cs">' + n(dayP, 1) + '% , còn ' + usd(D.budget.budget_day_usd - TODAY.cost) + '</p></div><div><p class="cl">' + L('Chi tháng 12', 'est_cost_month_usd') + '</p><p class="cv">' + usd(TODAY.month_cost) + ' <small>/ ' + usd(D.budget.budget_month_usd) + '</small></p>' + bar(monP, pctCls(monP)) + '<p class="cs">' + n(monP, 1) + '%</p></div></div>' +
      homeHealthHtml() + '<p class="cs">Bảng điều khiển chạy cùng máy với máy chủ nên không tự báo được khi cả máy hoặc tiến trình chết. Cần một nơi giám sát bên ngoài.</p></article></section>';
    const skel = '<section class="grid g6">' + [1, 2, 3, 4, 5, 6].map(() => '<article class="kpi">' + sk(92) + '</article>').join('') + '</section><section class="grid g2"><article class="card">' + sk(260) + '</article><article class="card">' + sk(260) + '</article></section>';
    return { code: 'AD-S02', body: R.stateWrap({ ok, skeleton: skel, emptyTitle: 'Chưa có số liệu để tổng hợp', emptyHint: 'Dịch vụ chưa cấp lease nào. Số khách, giây dùng, chi và doanh thu ước tính xuất hiện sau lease đầu tiên.' }), banner: true };
  }

  function sTaiKhoan() {
    const acc = D.accounts, CAP = (window.RLT_LIVE && window.RLT_LIVE.noQuota) ? null : ((X.quota_default && X.quota_default.cap_day_seconds) || null); // AD10.5: chua co han muc (F9) thi khong dien tran gia
    const accTotal = (window.RLT_LIVE && window.RLT_LIVE.accountsTotal != null) ? window.RLT_LIVE.accountsTotal : acc.length;
    const rows = acc.map((a) => {
      const p = ratio(a.used_seconds_today, CAP), del = a.status === 'deleted';
      const stChip = del ? '<span class="chip">' + ic('trash') + 'Đã xóa</span>' : '<span class="chip ' + (a.status === 'locked' ? 'bad' : 'ok') + '">' + ic(a.status === 'locked' ? 'lock' : 'check') + (a.status === 'locked' ? 'Đã khóa' : 'Hoạt động') + '</span>';
      const act = del ? '<span class="mut sm">không có thao tác</span>' : R.actBtn('account.lock', a.status === 'locked' ? 'Mở khóa' : 'Khóa', 'data-act="account.lock" data-id="' + a.account_ref + '"', 'sm');
      return '<tr data-ref="' + a.account_ref + '" data-text="' + esc(((a.email || '') + ' ' + a.account_ref).toLowerCase()) + '" data-st="' + a.status + '" data-p="' + (R.isNum(p) ? p : 0) + '"><td class="mono"><a class="lk" href="#/tai-khoan/' + a.account_ref + '" aria-label="Mở chi tiết tài khoản ' + a.account_ref + '">' + a.account_ref + '</a></td><td>' + (a.email ? esc(a.email) : '<span class="mut">không có (đã xóa)</span>') + '</td><td>' + (a.plan === 'paid' ? 'Trả phí' : 'Dùng thử') + '</td><td>' + stChip + '</td><td class="mono">' + a.created_at + '</td><td class="mono">' + a.last_seen_at + '</td><td class="num">' + a.device_count + '</td><td>' + (a.has_active_lease ? '<span class="chip ok">' + ic('pulse') + 'Có</span>' : '<span class="mut">Không</span>') + '</td><td class="num">' + n(a.used_seconds_today) + '<span class="pc ' + pctCls(p) + '">' + (R.isNum(p) ? n(p, 0) + '%' : 'chưa có hạn mức') + '</span></td><td class="num">' + n(a.used_seconds_month) + '</td><td>' + (a.in_allowlist ? 'Có' : 'Không') + '</td><td>' + act + '</td></tr>';
    }).join('');
    const sT = acc.reduce((s, a) => s + a.used_seconds_today, 0), sM = acc.reduce((s, a) => s + a.used_seconds_month, 0);
    const ok = '<div class="toolbar"><label class="fl"><span>Tìm email hoặc mã</span><input id="q" type="search" class="fld" autocomplete="off" placeholder="vd lan.pham"></label>' +
      '<label class="fl"><span>Trạng thái</span><select id="fst" class="fld"><option value="">Tất cả</option><option value="active">Hoạt động</option><option value="locked">Đã khóa</option><option value="deleted">Đã xóa</option></select></label>' +
      '<label class="ck"><input id="f80" type="checkbox"' + (window.RLT_LIVE && window.RLT_LIVE.f80 ? ' checked' : '') + '><span>Từ 80% hạn mức ngày (' + n(CAP) + ' giây)</span></label><span class="cnt" aria-live="polite" id="cnt">' + acc.length + ' trên ' + accTotal + ' tài khoản' + (acc.length < accTotal ? ' (đã tải ' + acc.length + ' mới nhất)' : '') + '</span>' +
      '<span class="sp"></span>' + R.actBtn('sessions.revoke_all', 'Thu hồi mọi phiên', 'data-act="sessions.revoke_all"', 'sm', 'stop') + '</div>' +
      '<div class="tscroll" tabindex="0" role="region" aria-label="Bảng tài khoản, cuộn ngang được"><table class="t" id="acct"><caption class="sr">Danh sách tài khoản, mười ba dòng đầu theo giây dùng hôm nay, gồm một tài khoản đã xóa</caption><thead><tr>' + [['account_ref', 'Mã'], ['email', 'Email'], ['plan', 'Gói'], ['status', 'Trạng thái'], ['created_at', 'Tạo'], ['last_seen_at', 'Thấy lần cuối'], ['device_count', 'Máy'], ['has_active_lease', 'Lease'], ['used_seconds_today', 'Hôm nay (giây)'], ['used_seconds_month', 'Tháng (giây)'], ['in_allowlist', 'Allowlist']].map((c, i) => '<th scope="col"' + (i === 6 || i === 8 || i === 9 ? ' class="num"' : '') + '>' + L(c[1], c[0]) + '</th>').join('') + '<th scope="col">Thao tác</th></tr></thead><tbody>' + rows + '</tbody><tfoot><tr><th scope="row" colspan="8">Cộng 13 dòng đang hiện (34 tài khoản còn lại: 0 giây hôm nay, dữ liệu mẫu)</th><td class="num">' + n(sT) + '</td><td class="num">' + n(sM) + '</td><td colspan="2"></td></tr></tfoot></table></div>' +
      '<p class="mut sm">Hạn mức ngày mặc định ' + n(CAP) + ' giây (' + Math.round(CAP / 36) / 100 + ' giờ). Tổng hôm nay khớp ' + n(TODAY.used) + ' giây ở màn Tổng quan, tổng tháng khớp ' + n(TODAY.month_used) + ' giây.</p>';
    return { code: 'AD-S03', body: R.stateWrap({ ok, skeleton: [1, 2, 3, 4, 5, 6, 7, 8].map(() => sk(26)).join(''), emptyTitle: 'Chưa có tài khoản nào', emptyHint: 'Thêm email vào allowlist rồi mời người dùng đăng nhập bằng Google.' }) };
  }

  function sLease() {
    const L0 = D.leases;
    const rows = L0.map((l) => {
      const slow = l.heartbeat_age_seconds > 90;
      return '<tr><td class="mono">' + l.lease_id + '</td><td class="mono">' + l.account_ref + '</td><td>' + esc(l.email) + '</td><td>' + esc(l.device_name) + '</td><td class="mono">' + l.started_at + '</td><td class="num">' + dur(l.elapsed_seconds) + '</td><td class="num">' + n(l.reported_seconds) + '<span class="pc">' + esc(l.seconds_source) + '</span></td><td class="num">' + n(l.reserved_seconds) + '</td><td class="num">' + (slow ? '<span class="chip warn">' + ic('alert') + n(l.heartbeat_age_seconds) + ' giây, chậm</span>' : n(l.heartbeat_age_seconds) + ' giây') + '</td><td class="num">' + l.renew_count + '</td><td>' + R.actBtn('lease.terminate', 'Ngắt khẩn cấp', 'data-act="lease.terminate" data-id="' + l.lease_id + '"', 'sm danger', 'stop') + '</td></tr>';
    }).join('');
    const body = L0.length === 0 && S.state === 'ok' ? '<div class="st st-empty"><svg class="ic" aria-hidden="true" viewBox="0 0 24 24"><use href="#i-inbox"/></svg><div><p class="st-t">Không có lease nào đang chạy</p><p class="st-h">Mọi lease đã kết thúc hoặc bị ngắt. Lease mới xuất hiện khi người dùng bắt đầu ghi âm.</p></div></div>' :
      R.stateWrap({
        ok: '<div class="chips"><span class="chip">' + ic('pulse') + L('Luồng đang chạy', 'lease_streams_active') + ': <b>' + L0.length + ' trên ' + TODAY.lease_cap + '</b></span>' + capFullChip() + '<span class="chip">Đã ngắt trong phiên mockup: <b>' + D.ended.length + '</b></span><span class="chip warn">' + ic('alert') + 'Ngắt lease không đảm bảo cắt WebSocket tới Soniox (tới khoảng 61 phút)</span></div>' +
          '<div class="tscroll" tabindex="0" role="region" aria-label="Bảng lease, cuộn ngang được"><table class="t"><caption class="sr">Lease đang chạy kèm nút ngắt khẩn cấp</caption><thead><tr>' + [['lease_id', 'Lease'], ['account_ref', 'Tài khoản'], ['email', 'Email'], ['device_name', 'Thiết bị'], ['started_at', 'Bắt đầu'], ['elapsed_seconds', 'Đã chạy'], ['reported_seconds', 'Giây báo cáo (nguồn)'], ['reserved_seconds', 'Giữ chỗ (giây)'], ['heartbeat_age_seconds', 'Tuổi nhịp tim'], ['renew_count', 'Gia hạn']].map((c, i) => '<th scope="col"' + (i >= 5 ? ' class="num"' : '') + '>' + L(c[1], c[0]) + '</th>').join('') + '<th scope="col">Thao tác</th></tr></thead><tbody>' + rows + '</tbody></table></div>',
        skeleton: [1, 2, 3, 4].map(() => sk(28)).join(''), emptyTitle: 'Không có lease nào đang chạy', emptyHint: 'Lease mới xuất hiện khi người dùng bắt đầu ghi âm.',
      });
    return { code: 'AD-S06', body };
  }

  function balText(k) {
    const b = D.budget.balance;
    if (!b) return k === 'usd' ? 'chưa nhập' : 'n/a';
    if (k === 'usd') return usd(b.usd) + ' (nhập tay)';
    if (k === 'at') return b.noted_at;
    return usd(b.est_remaining_usd) + ' (ước tính: số nhập tay trừ chi tiêu ước tính từ lúc nhập, không phải số dư thật)';
  }

  function sTranChi() {
    const dayP = ratio(TODAY.cost, D.budget.budget_day_usd), monP = ratio(TODAY.month_cost, D.budget.budget_month_usd), lv = D.pause.level;
    const LV = [['0', 'Chạy bình thường', 'Lease mới cấp được.'], ['1', 'Dừng mức 1', 'Chặn lease mới (503 service_paused).'], ['2', 'Dừng mức 2', 'Chặn lease mới và gia hạn.'], ['3', 'Dừng mức 3', 'Ngắt mọi lease đang chạy.']];
    const ok = '<section class="grid g2"><article class="card"><h2>Chi so với trần</h2><div class="cap2"><div><p class="cl">' + L('Hôm nay', 'budget_day_usd') + '</p><p class="cv">' + usd(TODAY.cost) + ' <small>/ ' + usd(D.budget.budget_day_usd) + '</small></p>' + bar(dayP, pctCls(dayP)) + '<p class="cs">' + n(dayP, 1) + '%, còn ' + usd(D.budget.budget_day_usd - TODAY.cost) + ' trước khi tự bật dừng mức 1 (R-07)</p></div><div><p class="cl">' + L('Tháng 12', 'budget_month_usd') + '</p><p class="cv">' + usd(TODAY.month_cost) + ' <small>/ ' + usd(D.budget.budget_month_usd) + '</small></p>' + bar(monP, pctCls(monP)) + '<p class="cs">' + n(monP, 1) + '%</p></div></div>' +
      '<dl class="kv">' + [['price_low_usd_per_hour', 'Đơn giá thấp', n(D.budget.price_low_usd_per_hour, 2) + ' USD/giờ (theo bảng giá, chưa kiểm lại)'], ['price_high_usd_per_hour', 'Đơn giá cao', n(D.budget.price_high_usd_per_hour, 2) + ' USD/giờ (ước tính nội bộ, chưa đo)'], ['soniox_balance_usd', 'Số dư Soniox nhập tay', balText('usd')], ['soniox_balance_noted_at', 'Ngày nhập số dư', balText('at')], ['soniox_balance_est_remaining_usd', 'Còn lại ước tính', balText('est')], ['soniox_real_spend_usd', 'Chi thật theo Soniox', 'chưa có dữ liệu (chờ đối soát F17, không điền số ước tính vào đây)']].map((r) => '<div><dt>' + L(r[1], r[0]) + '</dt><dd>' + esc(r[2]) + '</dd></div>').join('') + '</dl>' +
      '<div class="row">' + R.actBtn('budget.edit', 'Đổi trần chi', 'data-act="budget.edit"', 'sm', 'wallet') + R.actBtn('balance.edit', 'Nhập số dư Soniox', 'data-act="balance.edit"', 'sm', 'wallet') + '</div></article>' +
      '<article class="card' + (lv > 0 ? ' alert' : '') + '"><h2>' + L('Dừng toàn bộ', 'service_pause_level') + '</h2><p class="lvbig" role="status"><span class="led ' + (lv > 0 ? 'bad' : 'ok') + '" aria-hidden="true"></span>Mức ' + lv + ': ' + LV[lv][1] + '</p>' +
      '<ol class="lvs">' + LV.map((r) => '<li class="' + (+r[0] === lv ? 'cur' : '') + '"' + (+r[0] === lv ? ' aria-current="true"' : '') + '><b>Mức ' + r[0] + '</b> ' + r[2] + '</li>').join('') + '</ol>' +
      '<div class="row">' + R.actBtn('pause.12', 'Dừng mức 1 hoặc 2', 'data-act="pause.12"', 'sm danger', 'stop') + R.actBtn('pause.3', 'Dừng mức 3: ngắt mọi lease', 'data-act="pause.3"', 'sm danger', 'alert') + R.actBtn('resume', 'Mở lại dịch vụ', 'data-act="resume"', 'sm', 'check') + '</div>' +
      '<p class="mut sm">Trạng thái lưu bền; lỗi đọc trạng thái được coi là mức 1. Hiệu lực trong 60 giây. Admin mở lại được khi dừng do tay và chi chưa chạm trần; chạm trần thì chỉ owner.</p></article></section>';
    return { code: 'AD-S07', body: R.stateWrap({ ok, skeleton: '<section class="grid g2"><article class="card">' + sk(220) + '</article><article class="card">' + sk(220) + '</article></section>', emptyTitle: 'Chưa đặt trần chi', emptyHint: 'Đang dùng mặc định: 3 USD mỗi ngày, 10 USD mỗi tháng. Owner đặt trần ở đây.' }) };
  }

  function sCanhBao() {
    const tab = S.tabs.cb || 'luat';
    const LVN = { T: 'Thông tin', C: 'Cảnh báo', K: 'Khẩn' };
    const tabs = [['luat', 'Luật (12 trên 23)'], ['nhan', 'Người nhận'], ['spam', 'Chống spam']];
    const tablist = '<div role="tablist" class="tabs" aria-label="Nhóm cấu hình cảnh báo">' + tabs.map((t) => '<button role="tab" type="button" id="tab-' + t[0] + '" aria-selected="' + (tab === t[0]) + '" tabindex="' + (tab === t[0] ? 0 : -1) + '" data-tab="cb:' + t[0] + '">' + t[1] + '</button>').join('') + '</div>';
    let panel;
    if (tab === 'luat') {
      const rows = D.rules.map((r) => {
        const sw = R.can('alert.edit') ? '<button type="button" role="switch" class="sw" aria-checked="' + r.enabled + '" aria-label="Bật luật ' + r.rule_id + '" data-act="rule.toggle" data-id="' + r.rule_id + '"><i></i></button>' : '<button type="button" role="switch" class="sw is-locked" aria-checked="' + r.enabled + '" aria-disabled="true" aria-label="Bật luật ' + r.rule_id + ' (khóa)" data-deny="' + esc(R.denyWhy('alert.edit')) + '"><i></i></button>';
        return '<tr><td class="mono">' + r.rule_id + '</td><td>' + esc(r.rule_name) + '</td><td class="mono">' + esc(r.threshold) + '</td><td><span class="chip lv-' + r.level + '">' + r.level + ' ' + LVN[r.level] + '</span></td><td>' + sw + ' <span class="mut sm">' + (r.enabled ? 'bật' : 'tắt') + '</span></td><td>' + (r.snoozed ? '<span class="chip warn">im lặng ' + r.snoozed + ' giờ</span> ' : '') + R.actBtn('alert.snooze', 'Tạm im lặng', 'data-act="alert.snooze" data-id="' + r.rule_id + '"', 'sm', 'bell-off') + '</td></tr>';
      }).join('');
      panel = '<div class="tscroll" tabindex="0" role="region" aria-label="Bảng luật, cuộn ngang được"><table class="t"><caption class="sr">Luật cảnh báo</caption><thead><tr>' + [['rule_id', 'Mã'], ['rule_name', 'Tên luật'], ['threshold', 'Ngưỡng'], ['level', 'Mức'], ['enabled', 'Bật']].map((c) => '<th scope="col">' + L(c[1], c[0]) + '</th>').join('') + '<th scope="col">' + L('Tạm im lặng', 'snooze_hours') + '</th></tr></thead><tbody>' + rows + '</tbody></table></div>' +
        '<p class="mut sm">Sự kiện luôn báo tới owner, không tắt được: dừng toàn bộ bật, đăng nhập admin lạ, đổi trần chi, thu hồi mọi phiên.</p>';
    } else if (tab === 'nhan') {
      panel = '<div class="tscroll" tabindex="0" role="region" aria-label="Bảng người nhận"><table class="t"><caption class="sr">Người nhận cảnh báo</caption><thead><tr>' + [['recipient_name', 'Người nhận'], ['channel', 'Kênh'], ['address', 'Địa chỉ'], ['min_level', 'Mức tối thiểu']].map((c) => '<th scope="col">' + L(c[1], c[0]) + '</th>').join('') + '</tr></thead><tbody>' + R.RECIPIENTS.map((r) => '<tr><td>' + esc(r.recipient_name) + '</td><td>' + esc(r.channel) + '</td><td class="mono">' + esc(r.address) + '</td><td><span class="chip lv-' + r.min_level + '">' + r.min_level + ' ' + LVN[r.min_level] + '</span></td></tr>').join('') + '</tbody></table></div><div class="row">' + R.actBtn('alert.edit', 'Thêm người nhận', 'data-act="reset"', 'sm') + '</div>';
    } else {
      panel = '<dl class="kv wide">' + R.ANTISPAM.map((r) => '<div><dt>' + L(r[1], r[0]) + '</dt><dd class="mono">' + esc(r[2]) + ' ' + esc(r[3]) + '</dd></div>').join('') + '</dl><div class="row">' + R.actBtn('alert.edit', 'Sửa chống spam', 'data-act="reset"', 'sm') + '</div>';
    }
    const ok = tablist + '<div role="tabpanel" aria-labelledby="tab-' + tab + '" class="panel" tabindex="0">' + panel + '</div>';
    return { code: 'AD-S10', body: R.stateWrap({ ok, skeleton: [1, 2, 3, 4, 5, 6].map(() => sk(26)).join(''), emptyTitle: 'Chưa có luật cảnh báo', emptyHint: 'Luật mặc định R-01 đến R-23 được nạp khi owner lưu cấu hình đầu tiên.' }) };
  }

  const SCREENS = { 'tong-quan': sTongQuan, 'tai-khoan': sTaiKhoan, lease: sLease, 'tran-chi': sTranChi, 'canh-bao': sCanhBao };

  /* ---------- Khung trang ---------- */
  function shell(route) {
    const grp = groupOf(route);
    const dayP = ratio(TODAY.cost, D.budget.budget_day_usd), monP = ratio(TODAY.month_cost, D.budget.budget_month_usd), lv = D.pause.level;
    const bad = S.state === 'error', ld = S.state === 'loading', mask = (v) => (bad ? 'không tải được' : ld ? 'đang tải…' : v); // lỗi hoặc đang tải: không hiện số cũ ở dải trạng thái
    const strip = [
      ['Dịch vụ', lv === 0 ? '<span class="led ok" aria-hidden="true"></span>chạy, mức 0' : '<span class="led bad" aria-hidden="true"></span>dừng mức ' + lv, lv === 0 ? 'ok' : 'bad'],
      ['Chi hôm nay', mask(usd(TODAY.cost) + ' / ' + usd(D.budget.budget_day_usd) + ' · <b>' + n(dayP, 1) + '%</b>'), bad || ld ? '' : pctCls(dayP)],
      ['Chi tháng', mask(usd(TODAY.month_cost) + ' / ' + usd(D.budget.budget_month_usd) + ' · <b>' + n(monP, 1) + '%</b>'), bad || ld ? '' : pctCls(monP)],
      ['Luồng', mask(D.leases.length + ' / ' + TODAY.lease_cap), ''],
      ['blocked_v1', X.blocked_v1 ? 'bật' : 'TẮT', X.blocked_v1 ? '' : 'warn'],
      ['Cập nhật', stampNow(), ''],
    ].map((s) => '<li class="' + s[2] + '"><span class="sl">' + s[0] + '</span> <span class="sv">' + s[1] + '</span></li>').join('');
    return '<header class="top"><div class="brand"><span class="logo" aria-hidden="true">S</span><b>Sayboth</b><span class="env">OPS v3a đầy đủ</span></div>' +
      '<nav aria-label="Nhóm màn hình"><ul>' + GROUPS.map((g, i) => '<li><a href="#/' + g[3][0][0] + '"' + (grp === g ? ' aria-current="true"' : '') + '><span class="no">0' + (i + 1) + '</span>' + ic(g[2]) + g[1] + '</a></li>').join('') + '</ul></nav>' +
      '<div class="who"><span class="tag mo">MÔ PHỎNG</span><span class="role">' + ic('shield') + S.role + '</span><a class="btn sm" href="#/dang-nhap">' + ic('back') + 'Màn đăng nhập</a></div></header>' +
      '<nav class="subnav" aria-label="Màn hình trong nhóm ' + esc(grp[1]) + '"><ul>' + grp[3].map((m) => '<li><a href="#/' + m[0] + '"' + (route === m[0] ? ' aria-current="page"' : '') + '>' + m[1] + '<span class="no">' + m[2] + '</span></a></li>').join('') + '</ul></nav>' +
      '<ul class="strip" aria-label="Chỉ số luôn hiện">' + strip + '</ul>';
  }

  function render(route) {
    const app = document.getElementById('app');
    recalcRev();
    const sc = SCREENS[route](R.param()), lv = D.pause.level;
    const mbx = document.getElementById('mbx'); if (mbx) mbx.innerHTML = sc.mbx || '';
    if (sc.bare) { app.innerHTML = R.sprite() + '<main id="main" class="bare">' + sc.body + '</main>'; document.title = TITLE[route] + ' · Sayboth Ops v3a (mockup, MÔ PHỎNG)'; return; }
    let banner = '';
    if (S.state === 'ok') {
      if (lv > 0) banner += '<div class="banner err" role="alert">' + ic('stop') + '<div><b>Dịch vụ đang dừng mức ' + lv + '.</b> ' + (lv === 1 ? 'Lease mới nhận 503 service_paused.' : lv === 2 ? 'Lease mới và gia hạn bị chặn.' : 'Mọi lease đã bị ngắt.') + '</div></div>';
      else if (sc.banner && ratio(TODAY.cost, D.budget.budget_day_usd) >= 80) banner += '<div class="banner warn" role="status">' + ic('alert') + '<div><b>R-01: chi ngày đã chạm ' + n(ratio(TODAY.cost, D.budget.budget_day_usd), 1) + '% trần.</b> Còn ' + usd(D.budget.budget_day_usd - TODAY.cost) + ' trước khi tự bật dừng mức 1. <a href="#/tran-chi">Xem trần chi</a></div></div>';
    }
    app.innerHTML = R.sprite() + shell(route) + '<main id="main"><div class="ph"><h1>' + (sc.title || TITLE[route]) + '</h1><span class="code">' + sc.code + '</span><span class="sp"></span><span class="tz">Giờ Maputo (UTC+2), mốc ngày theo UTC. ' + R.UTCNOTE + '</span></div>' + banner + sc.body + '</main>';
    document.title = (sc.title || TITLE[route]) + ' · Sayboth Ops v3a (mockup, MÔ PHỎNG)';
    if (sc.after) sc.after(app);
    // biểu đồ: con trỏ chuột và bàn phím
    app.querySelectorAll('.chart[data-key]').forEach((el) => {
      const key = el.dataset.key, pts = el.querySelectorAll('.pt'), cur = el.querySelector('.cur'), ro = document.getElementById('ro-' + key);
      R.bindCursor(el, pts.length, (i) => {
        const p = pts[i]; cur.setAttribute('x1', p.getAttribute('cx')); cur.setAttribute('x2', p.getAttribute('cx'));
        pts.forEach((q) => q.classList.remove('on')); p.classList.add('on'); ro.innerHTML = readoutHtml(key, i);
      }, NOW);
    });
    // bộ lọc bảng tài khoản (chỉ ẩn dòng, không vẽ lại)
    const q = document.getElementById('q');
    if (q) {
      const apply = () => {
        const t = q.value.trim().toLowerCase(), st = document.getElementById('fst').value, h = document.getElementById('f80').checked; let c = 0;
        document.querySelectorAll('#acct tbody tr').forEach((tr) => { const show = (!t || tr.dataset.text.indexOf(t) >= 0) && (!st || tr.dataset.st === st) && (!h || +tr.dataset.p >= 80); tr.hidden = !show; if (show) c++; });
        const tot = (window.RLT_LIVE && window.RLT_LIVE.accountsTotal != null) ? window.RLT_LIVE.accountsTotal : D.accounts.length;
        document.getElementById('cnt').textContent = c + ' trên ' + tot + ' tài khoản' + (D.accounts.length < tot ? ' (lọc trong ' + D.accounts.length + ' đã tải)' : '');
      };
      q.addEventListener('input', apply); document.getElementById('fst').addEventListener('change', apply); document.getElementById('f80').addEventListener('change', (ev) => { const lv = window.RLT_LIVE; if (lv && lv.queryAccounts) lv.queryAccounts(ev.target.checked); else apply(); });
    }
  }

  /* Chia sẻ cho screens-a.js, screens-b.js. boot.js nối bind sau khi mọi màn đã đăng ký. */
  R.H = { dB, judge, unitSplit, cmp, spark, bar, pctCls, sk, ratio, lineChart, legend, readoutHtml, noteEst, GROUPS, TITLE, SCREENS, render, recalcRev, revGate, gateBox, X };
})();
