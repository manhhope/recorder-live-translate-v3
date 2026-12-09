/*
  core.js (bản ĐẦY ĐỦ của v3a) - lõi dùng chung: dữ liệu MÔ PHỎNG, định dạng số, tăng giảm N-1/N-7, vai, trạng thái, hộp xác nhận, toast, tab, con trỏ biểu đồ.
  Mở rộng so với v3a: nạp thêm data.js (RLT_SEED), định tuyến có tham số (#/tai-khoan/<mã>), hộp xác nhận có ô tích, bảng quyền đủ 17 màn.
  Chứa: dữ liệu MÔ PHỎNG, định dạng số, tính tăng giảm N-1/N-7, vai, trạng thái, hộp xác nhận, toast, tab, con trỏ biểu đồ.
  KHÔNG phải code sản phẩm. Mọi số là dữ liệu mẫu, không chép vào code.
  Phần hiển thị (HTML, CSS, biểu đồ) nằm ở render.js của từng phương án.
*/
(function () {
  'use strict';
  const SEED = window.RLT_SEED;

  /* ---------- Định dạng (không bao giờ ra NaN, Infinity) ---------- */
  const isNum = (x) => typeof x === 'number' && isFinite(x);
  const n = (x, d = 0) => (isNum(x) ? x.toLocaleString('vi-VN', { minimumFractionDigits: d, maximumFractionDigits: d }) : 'n/a');
  const usd = (x, d = 2) => (isNum(x) ? n(x, d) + ' USD' : 'n/a');
  const sec = (x) => (isNum(x) ? n(x) + ' giây' : 'n/a');
  const dur = (x) => {
    if (!isNum(x)) return 'n/a';
    const h = Math.floor(x / 3600), m = Math.floor((x % 3600) / 60);
    return h + ' g ' + String(m).padStart(2, '0') + ' p';
  };
  const clock = (x) => {
    if (!isNum(x)) return 'n/a';
    const m = Math.floor(x / 60), s = x % 60;
    return m + ':' + String(s).padStart(2, '0');
  };
  const pct = (x, d = 1) => (isNum(x) ? n(x, d) + '%' : 'n/a');
  const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

  /*
    Tăng giảm so với mốc.
    kind: 'cost' = tăng là XẤU; 'good' = tăng là TỐT (doanh thu, khách hàng); 'flat' = trung tính (giây dùng).
    Mốc bằng 0: phần trăm hiện 'mới' (khi giá trị hiện tại khác 0) hoặc 'n/a' (cả hai bằng 0); KHÔNG chia cho 0.
  */
  function delta(cur, base, kind, fmt) {
    const f = fmt || ((v) => n(v));
    if (!isNum(cur) || !isNum(base)) {
      return { ok: false, dir: 0, tone: 'na', absTxt: 'n/a', pctTxt: 'n/a', sr: 'không có dữ liệu so sánh' };
    }
    const abs = cur - base, dir = Math.sign(abs);
    const sg = dir > 0 ? '+' : dir < 0 ? '−' : '';
    let pctTxt;
    if (base === 0) pctTxt = cur === 0 ? 'n/a' : 'mới';
    else if (dir === 0) pctTxt = '0,0%';
    else pctTxt = sg + n(Math.abs(abs / base) * 100, 1) + '%';
    let tone = 'flat';
    if (dir !== 0) {
      if (kind === 'cost') tone = dir > 0 ? 'bad' : 'good';
      else if (kind === 'good') tone = dir > 0 ? 'good' : 'bad';
    }
    const absTxt = dir === 0 ? '0' : sg + f(Math.abs(abs));
    const word = dir > 0 ? 'tăng' : dir < 0 ? 'giảm' : 'không đổi';
    const judge = tone === 'bad' ? 'bất lợi' : tone === 'good' ? 'có lợi' : 'trung tính';
    return { ok: true, abs, dir, tone, absTxt, pctTxt, sr: word + ' ' + absTxt + ', ' + pctTxt + ', ' + judge };
  }

  /* ---------- Dữ liệu MÔ PHỎNG ---------- */
  // 14 ngày, từ 24/11 đến 07/12/2026. Chỉ số cuối là N (hôm nay, tính đến 18:27, CHƯA HẾT NGÀY), N-1 = 06/12, N-7 = 30/11.
  const DAY_LABELS = ['24/11', '25/11', '26/11', '27/11', '28/11', '29/11', '30/11', '01/12', '02/12', '03/12', '04/12', '05/12', '06/12', '07/12'];
  const PRICE_HIGH = 0.24; // USD mỗi giờ, đơn giá cao (ước tính nội bộ, chưa đo thật)
  const USED = [7100, 7800, 8400, 8100, 9300, 7600, 8900, 6400, 8100, 9600, 9300, 10300, 12700, 36300];
  const SERIES = {
    customers_total: { label: 'Tổng khách hàng', field: 'customers_total', kind: 'good', unit: 'khách', fmt: (v) => n(v), vals: [36, 36, 37, 37, 38, 38, 39, 39, 40, 41, 41, 43, 44, 47] },
    customers_paying: { label: 'Khách trả phí', field: 'customers_paying', kind: 'good', unit: 'khách', fmt: (v) => n(v), vals: [0, 0, 0, 0, 0, 0, 0, 2, 2, 3, 3, 4, 5, 6] },
    customers_active_day: { label: 'Khách có dùng trong ngày', field: 'customers_active_day', kind: 'good', unit: 'khách', fmt: (v) => n(v), vals: [6, 7, 6, 7, 8, 7, 8, 8, 9, 9, 8, 9, 10, 10] },
    used_seconds_day: { label: 'Giây dùng mỗi ngày', field: 'used_seconds_day', kind: 'flat', unit: 'giây', fmt: (v) => sec(v), vals: USED },
    est_cost_usd_day: { label: 'Chi ước tính mỗi ngày', field: 'est_cost_usd_day', kind: 'cost', unit: 'USD', fmt: (v) => usd(v), vals: USED.map((s) => Math.round((s / 3600) * PRICE_HIGH * 100) / 100) },
    est_revenue_usd_day: { label: 'Doanh thu ước tính mỗi ngày', field: 'est_revenue_usd_day', kind: 'good', unit: 'USD', fmt: (v) => usd(v), vals: [0, 0, 0, 0, 0, 0, 0, 3.2, 3.2, 4.8, 4.8, 6.4, 8, 9.6] }, // = khách trả phí × giá kịch bản gói tháng (48 USD) ÷ 30
  };
  const NOW = 13;

  const ACCOUNTS = [
    ['acc_k7m2', 'lan.pham@mau.example', 'paid', 'active', '2026-11-03', '07/12 18:20', 2, true, 10800, 32400, true],
    ['acc_p3d9', 'minh.tran@mau.example', 'paid', 'active', '2026-11-05', '07/12 18:25', 1, true, 9000, 21600, true],
    ['acc_h8x1', 'thao.nguyen@mau.example', 'paid', 'active', '2026-11-12', '07/12 17:48', 3, true, 5400, 14400, true],
    ['acc_w2q6', 'hung.le@mau.example', 'paid', 'active', '2026-11-18', '07/12 18:02', 1, true, 3600, 9000, true],
    ['acc_t5r4', 'an.vo@mau.example', 'paid', 'active', '2026-11-21', '07/12 15:10', 1, false, 2700, 5400, true],
    ['acc_e9n8', 'khoa.dang@mau.example', 'paid', 'active', '2026-11-25', '07/12 11:36', 2, false, 1800, 3600, true],
    ['acc_b4c7', 'mai.hoang@mau.example', 'trial', 'active', '2026-12-01', '07/12 10:05', 1, false, 1200, 2700, true],
    ['acc_f1y3', 'duc.bui@mau.example', 'trial', 'active', '2026-12-02', '06/12 21:14', 1, false, 900, 1800, true],
    ['acc_j6s5', 'vy.ngo@mau.example', 'trial', 'active', '2026-12-04', '06/12 09:40', 1, false, 600, 900, true],
    ['acc_m0z2', 'tuan.do@mau.example', 'trial', 'locked', '2026-12-05', '05/12 14:22', 1, false, 300, 600, false],
    ['acc_u8a1', 'hoa.ly@mau.example', 'trial', 'active', '2026-12-06', '06/12 20:02', 1, false, 0, 300, true],
    ['acc_d3g6', 'son.kieu@mau.example', 'trial', 'active', '2026-12-07', '07/12 08:15', 0, false, 0, 0, true],
    ['acc_1d02', null, 'trial', 'deleted', '2026-11-10', '14/11 09:30', 0, false, 0, 0, false],
  ].map((r) => ({ account_ref: r[0], email: r[1], plan: r[2], status: r[3], created_at: r[4], last_seen_at: r[5], device_count: r[6], has_active_lease: r[7], used_seconds_today: r[8], used_seconds_month: r[9], in_allowlist: r[10] }));

  const LEASES = [
    ['ls_7f3a91', 'acc_k7m2', 'lan.pham@mau.example', 'MAY-LAN-01', '16:40', 6480, 6420, 7200, 9, 3, 'đo bằng đồng hồ server'],
    ['ls_2c8e04', 'acc_p3d9', 'minh.tran@mau.example', 'LAPTOP-MINH', '17:15', 4380, 4320, 5400, 14, 2, 'app tự báo'],
    ['ls_9b15d7', 'acc_h8x1', 'thao.nguyen@mau.example', 'THAO-PC', '17:52', 2100, 2040, 3600, 41, 1, 'app tự báo'],
    ['ls_4e6a20', 'acc_w2q6', 'hung.le@mau.example', 'HUNG-DESK', '18:05', 1320, 1260, 3600, 118, 0, 'app tự báo'],
  ].map((r) => ({ lease_id: r[0], account_ref: r[1], email: r[2], device_name: r[3], started_at: r[4], elapsed_seconds: r[5], reported_seconds: r[6], reserved_seconds: r[7], heartbeat_age_seconds: r[8], renew_count: r[9], seconds_source: r[10] }));

  const RULES = [
    ['R-01', 'Một người chạm 80% hạn mức ngày', '>= 8.640 giây trong ngày UTC', 'T', true, ''], ['R-02', 'Một người chạm 80% hạn mức tháng', '>= 57.600 giây', 'T', true, ''],
    ['R-03', 'Một người chạm 80% dùng thử', '>= 2.880 giây', 'T', true, ''], ['R-04', 'Một người chạm 100% hạn mức', 'remaining_seconds <= 0', 'T', true, ''],
    ['R-05', 'Chạm trần ngày liên tiếp', '>= 3 ngày UTC liên tiếp', 'C', true, ''], ['R-06', 'Chi ngày chạm 80% ngân sách', '>= 2,40 USD của 3,00 USD', 'C', true, ''],
    ['R-07', 'Chi ngày chạm 100% ngân sách', '>= 3,00 USD (tự bật dừng mức 1)', 'K', true, ''], ['R-08', 'Chi tháng chạm 80% ngân sách', '>= 8,00 USD của 10,00 USD', 'C', true, ''],
    ['R-09', 'Chi tháng chạm 100% ngân sách', '>= 10,00 USD (tự bật dừng mức 1)', 'K', true, ''], ['R-10', 'Số dư Soniox ước tính còn thấp', '< 3 USD cảnh báo, < 1 USD khẩn', 'C', false, 'Tắt tới khi chủ nhập số dư'],
    ['R-11', 'Luồng đồng thời gần trần', '>= 8/10 kéo dài >= 5 phút', 'C', true, ''], ['R-12', 'Bị từ chối vì đầy', 'capacity_full >= 3 lần trong 10 phút', 'C', true, ''],
    ['R-13', 'Tỉ lệ lỗi cấp lease cao', '> 5% trong 5 phút, tối thiểu 20 yêu cầu', 'C', true, ''], ['R-14', '/healthz không trả lời', '2 lần kiểm liên tiếp cách 60 giây', 'K', true, 'Cần giám sát bên ngoài'],
    ['R-15', 'Bộ quét nền hỏng hoặc lease treo', 'Lease quá hạn nhịp thêm 60 giây, hoặc bộ quét ngừng > 45 giây', 'K', true, ''], ['R-16', 'Lỗi 5xx tăng', '>= 5 lỗi 5xx trong 5 phút', 'C', true, ''],
    ['R-17', 'Đĩa sắp đầy', 'Trống < 15% cảnh báo, < 5% khẩn', 'C', true, ''], ['R-18', 'Sao lưu quá cũ', 'Bản gần nhất > 26 giờ', 'C', false, 'Tắt tới khi có kịch bản sao lưu'],
    ['R-19', 'Cấu hình nguy hiểm khi chạy thật', 'backend real và (fake_idp bật, hoặc blocked_v1 tắt, hoặc secret không 600, hoặc thiếu pepper)', 'K', true, 'Không tắt hẳn được'],
    ['R-20', 'Đăng nhập app thất bại nhiều', '>= 10 lần trong 10 phút', 'C', true, ''], ['R-21', 'Nhiều email lạ thử vào app', 'email_not_allowed từ >= 3 email khác nhau trong 60 phút', 'C', true, ''],
    ['R-22', 'Đăng nhập quản trị thất bại', '>= 3 lần trong 10 phút, hoặc bất kỳ email ngoài danh sách quản trị', 'C', true, ''], ['R-23', 'Tài khoản mới bất thường', '>= 5 tài khoản mới trong 24 giờ', 'T', true, ''],
  ].map((r) => ({ rule_id: r[0], rule_name: r[1], threshold: r[2], level: r[3], enabled: r[4], note: r[5], snoozed: 0 }));

  const RECIPIENTS = [
    { recipient_name: 'Chủ dự án (owner)', channel: 'Zalo qua Javis', address: 'zalo:***4821', min_level: 'T' },
    { recipient_name: 'Quản trị viên A (admin)', channel: 'Zalo qua Javis', address: 'zalo:***0937', min_level: 'C' },
    { recipient_name: 'Email dự phòng', channel: 'Email (làm sau)', address: 'chưa đặt', min_level: 'K' },
  ];
  const ANTISPAM = [
    ['quiet_interval_warn_minutes', 'Khoảng lặng giữa hai cảnh báo (Cảnh báo)', '60', 'phút'],
    ['quiet_interval_urgent_minutes', 'Khoảng lặng giữa hai cảnh báo (Khẩn)', '15', 'phút'],
    ['urgent_max_per_incident', 'Số tin Khẩn tối đa mỗi sự cố', '4', 'tin'],
    ['channel_max_per_hour', 'Số tin tối đa mỗi kênh mỗi giờ', '20', 'tin'],
    ['daily_digest_time', 'Giờ gửi bản tóm tắt ngày', '08:00', 'giờ Maputo'],
    ['quiet_hours_enabled', 'Giờ yên tĩnh', 'tắt', ''],
  ];

  function freshData() {
    return {
      accounts: JSON.parse(JSON.stringify(ACCOUNTS)),
      leases: JSON.parse(JSON.stringify(LEASES)),
      rules: JSON.parse(JSON.stringify(RULES)),
      pause: { level: 0, reason: '' },
      budget: { budget_day_usd: 3, budget_month_usd: 10, price_low_usd_per_hour: 0.12, price_high_usd_per_hour: 0.24 },
      ended: [],
    };
  }
  const D = freshData();
  const TODAY = { used: USED[NOW], cost: SERIES.est_cost_usd_day.vals[NOW], month_used: 92700, month_cost: 6.18, lease_streams_active: 4, lease_cap: 10 };

  /* ---------- Vai và quyền ---------- */
  const ROLES = { owner: 'owner', admin: 'admin', viewer: 'viewer' };
  const PERM = {
    'lease.terminate': ['owner', 'admin'],
    'account.lock': ['owner', 'admin'],
    'sessions.revoke_all': ['owner'],
    'pause.12': ['owner', 'admin'],
    'pause.3': ['owner', 'admin'],
    'resume': ['owner', 'admin'],
    'budget.edit': ['owner'],
    'balance.edit': ['owner'],
    'alert.edit': ['owner'],
    'alert.snooze': ['owner', 'admin'],
  };
  Object.assign(PERM, SEED.PERM);
  const can = (a) => (PERM[a] || []).indexOf(S.role) >= 0;
  const denyWhy = (a) => 'Cần vai ' + (PERM[a] || []).join(' hoặc ') + '. Vai hiện tại: ' + S.role + '.';

  /* ---------- Trạng thái toàn cục ---------- */
  const Q = new URLSearchParams(location.search);
  const S = {
    role: ['owner', 'admin', 'viewer'].includes(Q.get('role')) ? Q.get('role') : 'owner',
    state: ['ok', 'loading', 'empty', 'error'].includes(Q.get('state')) ? Q.get('state') : 'ok',
    theme: Q.get('theme') || '',
    fields: Q.get('fields') === '1',
    tabs: {},
    ui: {},
    login: ['default', 'authenticating', 'admin_not_allowed', 'rate_limited', 'admin_unavailable', 'session_expired'].includes(Q.get('login')) ? Q.get('login') : 'default',
    cfg: null,
  };
  function freshX() {
    const x = SEED.fresh();
    if (Q.get('price') === 'none') x.rev.price_usd = null;
    if (Q.get('blocked') === '0') x.blocked_v1 = false;
    if (Q.get('env') === '1') x.env_block = true;
    if (Q.get('backend') === 'real') x.backend = 'real';
    return x;
  }
  const X = freshX();
  const ROUTES = ['dang-nhap', 'tong-quan', 'xu-huong', 'doanh-thu', 'gia-kich-ban', 'tai-khoan', 'allowlist', 'phut-dung', 'han-muc', 'lease', 'tran-chi', 'canh-bao', 'nhat-ky', 'dang-nhap-loi', 'phien-ban', 'tinh-nang'];
  const hashParts = () => (location.hash || '').replace(/^#\/?/, '').split('?')[0].split('/');
  const route = () => { const r = hashParts()[0]; return ROUTES.indexOf(r) >= 0 ? r : 'tong-quan'; };
  const param = () => decodeURIComponent(hashParts()[1] || '');
  const UTCNOTE = '00:00 UTC = 02:00 giờ của bạn (Maputo, UTC+2)';


  const ICONS = {
    inbox: '<path d="M22 12h-6l-2 3h-4l-2-3H2"/><path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"/>',
    alert: '<path d="M10.29 3.86 1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z"/><path d="M12 9v4M12 17h.01"/>',
    lock: '<rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>',
    circle: '<circle cx="12" cy="12" r="9"/>',
    check: '<circle cx="12" cy="12" r="9"/><path d="m8 12 3 3 5-6"/>',
    stop: '<polygon points="7.86 2 16.14 2 22 7.86 22 16.14 16.14 22 7.86 22 2 16.14 2 7.86 7.86 2"/><path d="M12 8v5M12 16h.01"/>',
    wallet: '<path d="M20 12V8H6a2 2 0 0 1 0-4h12v4"/><path d="M4 6v12a2 2 0 0 0 2 2h14v-4"/><path d="M18 12a2 2 0 0 0 0 4h4v-4z"/>',
    'bell-off': '<path d="M8.7 3A6 6 0 0 1 18 8c0 2.7.6 4.5 1.3 5.8M17 17H3s3-2 3-9c0-.9.2-1.7.5-2.5"/><path d="M10.3 21a1.9 1.9 0 0 0 3.4 0M2 2l20 20"/>',
    bell: '<path d="M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9"/><path d="M13.7 21a2 2 0 0 1-3.4 0"/>',
    grid: '<rect x="3" y="3" width="7" height="9"/><rect x="14" y="3" width="7" height="5"/><rect x="14" y="12" width="7" height="9"/><rect x="3" y="16" width="7" height="5"/>',
    users: '<path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M22 21v-2a4 4 0 0 0-3-3.9M16 3.1a4 4 0 0 1 0 7.8"/>',
    pulse: '<path d="M22 12h-4l-3 9L9 3l-3 9H2"/>',
    gauge: '<path d="m12 14 4-4"/><path d="M3.3 19a10 10 0 1 1 17.4 0"/>',
    up: '<path d="M12 5l8 13H4z" fill="currentColor" stroke="none"/>',
    down: '<path d="M12 19 4 6h16z" fill="currentColor" stroke="none"/>',
    flat: '<rect x="5" y="10" width="14" height="4" rx="1" fill="currentColor" stroke="none"/>',
    na: '<path d="M6 12h12" />',
    shield: '<path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/>',
    info: '<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 8h.01"/>',
    key: '<circle cx="7.5" cy="15.5" r="4.5"/><path d="m10.7 12.3 9.8-9.8M16 7l3 3"/>',
    list: '<path d="M8 6h13M8 12h13M8 18h13M3 6h.01M3 12h.01M3 18h.01"/>',
    chart: '<path d="M3 3v18h18"/><path d="m7 15 4-5 3 3 5-7"/>',
    clock: '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>',
    coin: '<circle cx="12" cy="12" r="9"/><path d="M14.5 9a2.5 2 0 0 0-2.5-1.5c-1.4 0-2.5.7-2.5 1.8 0 2.4 5 1.2 5 3.7 0 1.1-1.1 1.8-2.5 1.8A2.5 2 0 0 1 9.5 14.5M12 6v1.5M12 16.5V18"/>',
    toggle: '<rect x="2" y="7" width="20" height="10" rx="5"/><circle cx="8" cy="12" r="2.5"/>',
    download: '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4M7 10l5 5 5-5M12 15V3"/>',
    plus: '<path d="M12 5v14M5 12h14"/>',
    trash: '<path d="M3 6h18M8 6V4h8v2M6 6l1 14h10l1-14"/>',
    back: '<path d="m15 18-6-6 6-6"/>',
    cpu: '<rect x="5" y="5" width="14" height="14" rx="2"/><path d="M9 1v4M15 1v4M9 19v4M15 19v4M1 9h4M1 15h4M19 9h4M19 15h4"/>',
  };
  const sprite = () => '<svg width="0" height="0" style="position:absolute" aria-hidden="true" focusable="false">' + Object.keys(ICONS).map((k) => '<symbol id="i-' + k + '" viewBox="0 0 24 24">' + ICONS[k] + '</symbol>').join('') + '</svg>';
  const ic = (name, cls) => '<svg class="ic ' + (cls || '') + '" aria-hidden="true" viewBox="0 0 24 24"><use href="#i-' + name + '"/></svg>';
  /* Mũi tên tăng giảm: luôn kèm dấu và chữ, màu chỉ là lớp phụ */
  const arrow = (d) => ic(d.dir > 0 ? 'up' : d.dir < 0 ? 'down' : d.ok ? 'flat' : 'na', 'ar');

  /* ---------- Gói bốn trạng thái ---------- */
  // opts: { ok: html, skeleton: html, emptyTitle, emptyHint, emptyAct }
  function stateWrap(opts) {
    const st = S.state;
    if (st === 'loading') {
      return '<div class="st st-loading" role="status" aria-busy="true"><span class="sr">Đang tải dữ liệu…</span>' + (opts.skeleton || '<div class="sk-line"></div><div class="sk-line"></div><div class="sk-line short"></div>') + '</div>';
    }
    if (st === 'empty') {
      return '<div class="st st-empty"><svg class="ic" aria-hidden="true" viewBox="0 0 24 24"><use href="#i-inbox"/></svg><div><p class="st-t">' + esc(opts.emptyTitle || 'Chưa có dữ liệu') + '</p><p class="st-h">' + esc(opts.emptyHint || '') + '</p></div></div>';
    }
    if (st === 'error') {
      return '<div class="st st-error" role="alert"><svg class="ic" aria-hidden="true" viewBox="0 0 24 24"><use href="#i-alert"/></svg><div><p class="st-t">Không tải được dữ liệu</p><p class="st-h">Máy chủ trả 503 <code>admin_unavailable</code>. Số liệu cũ không được hiện để tránh nhầm. <span class="st-mock">(Lỗi mô phỏng)</span></p><button type="button" class="btn" data-act="retry">Thử lại</button></div></div>';
    }
    return opts.ok;
  }

  /* ---------- Nút theo vai ---------- */
  // Trả về nút bấm được, hoặc nút KHÓA (aria-disabled, vẫn focus được) kèm lý do khi bấm.
  function actBtn(perm, label, attrs, cls, icon) {
    const ic = icon ? '<svg class="ic" aria-hidden="true" viewBox="0 0 24 24"><use href="#i-' + icon + '"/></svg>' : '';
    if (can(perm)) return '<button type="button" class="btn ' + (cls || '') + '" ' + (attrs || '') + '>' + ic + label + '</button>';
    return '<button type="button" class="btn is-locked ' + (cls || '') + '" aria-disabled="true" data-deny="' + esc(denyWhy(perm)) + '">' + '<svg class="ic" aria-hidden="true" viewBox="0 0 24 24"><use href="#i-lock"/></svg>' + label + '</button>';
  }
  // Nhãn kèm tên field (hiện khi bật "Hiện tên field")
  const L = (text, field) => esc(text) + (field ? '<code class="fn">' + field + '</code>' : '');

  /* ---------- Toast ---------- */
  function toast(msg) {
    let t = document.getElementById('toast');
    if (!t) { t = document.createElement('div'); t.id = 'toast'; t.setAttribute('role', 'status'); t.setAttribute('aria-live', 'polite'); document.body.appendChild(t); }
    t.textContent = msg; t.classList.add('on');
    clearTimeout(toast._t); toast._t = setTimeout(() => t.classList.remove('on'), 4200);
  }

  /* ---------- Hộp xác nhận (<dialog>) ---------- */
  let lastInvoker = null;
  // cfg: {title, tone:'danger'|'', icon, body(html), fields:[{id,label,type:'text'|'select'|'textarea'|'phrase',options,phrase,minlen,help,value,field}], confirm, onConfirm(values)}
  function openDialog(cfg, invoker) {
    let dlg = document.getElementById('dlg');
    if (dlg) { if (dlg.open) dlg.close('cancel'); dlg.remove(); } // hộp mới mỗi lần mở: tránh dồn trình nghe sự kiện của lần trước
    dlg = document.createElement('dialog'); dlg.id = 'dlg'; document.body.appendChild(dlg);
    lastInvoker = invoker || document.activeElement;
    const reqs = cfg.fields.filter((f) => f.req).map((f) => '<li data-req="' + f.id + '"><svg class="ic" aria-hidden="true" viewBox="0 0 24 24"><use href="#i-circle"/></svg><span>' + esc(f.req) + '</span></li>').join('');
    const flds = cfg.fields.map((f) => {
      let ctl;
      if (f.type === 'check') return '<div class="field"><label class="ck" for="' + f.id + '"><input type="checkbox" id="' + f.id + '"' + (f.checked ? ' checked' : '') + '><span>' + L(f.label, f.field) + '</span></label>' + (f.help ? '<span class="hint">' + esc(f.help) + '</span>' : '') + '</div>';
      if (f.type === 'select') ctl = '<select class="fld" id="' + f.id + '"><option value="">Chọn…</option>' + f.options.map((o) => '<option value="' + esc(o[0]) + '">' + esc(o[1]) + '</option>').join('') + '</select>';
      else if (f.type === 'textarea') ctl = '<textarea class="fld" id="' + f.id + '" rows="2"></textarea>';
      else ctl = '<input class="fld" id="' + f.id + '" type="text" autocomplete="off" inputmode="' + (f.mode || 'text') + '" value="' + esc(f.value || '') + '">';
      return '<div class="field"><label for="' + f.id + '">' + L(f.label, f.field) + '</label>' + ctl + (f.help ? '<span class="hint">' + esc(f.help) + '</span>' : '') + '<span class="ferr" id="' + f.id + '-e" role="alert"></span></div>';
    }).join('');
    dlg.className = 'dlg ' + (cfg.tone === 'danger' ? 'dlg-danger' : '');
    dlg.setAttribute('aria-labelledby', 'dlg-t');
    dlg.setAttribute('aria-describedby', 'dlg-d');
    dlg.innerHTML = '<form method="dialog" novalidate><h2 id="dlg-t"><svg class="ic" aria-hidden="true" viewBox="0 0 24 24"><use href="#i-' + (cfg.icon || 'alert') + '"/></svg>' + esc(cfg.title) + '</h2>' +
      '<div id="dlg-d" class="dlg-body">' + cfg.body + '</div>' +
      (cfg.fields.some((f) => f.req) ? '<ul class="req" aria-label="Điều kiện để xác nhận">' + reqs + '</ul>' : '') + flds +
      '<div class="acts"><button type="button" class="btn" data-dlg="cancel">Hủy</button><button type="button" class="btn ' + (cfg.tone === 'danger' ? 'danger' : 'primary') + '" data-dlg="ok" disabled>' + esc(cfg.confirm) + '</button></div></form>';
    const ok = dlg.querySelector('[data-dlg=ok]');
    const check = () => {
      let all = true; const vals = {};
      cfg.fields.forEach((f) => {
        const el = dlg.querySelector('#' + f.id); const v = el.type === 'checkbox' ? (el.checked ? '1' : '') : el.value; vals[f.id] = v;
        let good = true;
        if (f.type === 'check') good = true;
        else if (f.phrase) good = v.trim() === f.phrase;
        else if (f.minlen) good = v.trim().length >= f.minlen;
        else if (f.type === 'select') good = v !== '';
        else if (f.validate) { const m = f.validate(v, (id) => dlg.querySelector('#' + id).value); good = !m; dlg.querySelector('#' + f.id + '-e').textContent = v && m ? m : ''; el.setAttribute('aria-invalid', v && m ? 'true' : 'false'); }
        const li = dlg.querySelector('[data-req="' + f.id + '"]');
        if (li) { li.classList.toggle('met', good); li.querySelector('use').setAttribute('href', good ? '#i-check' : '#i-circle'); }
        if (!good) all = false;
      });
      ok.disabled = !all; ok._vals = vals;
    };
    dlg.addEventListener('input', check); dlg.addEventListener('change', check);
    dlg.querySelector('[data-dlg=cancel]').addEventListener('click', () => dlg.close('cancel'));
    ok.addEventListener('click', () => { if (ok.disabled) return; const v = ok._vals; dlg.close('ok'); cfg.onConfirm(v); });
    dlg.addEventListener('close', function onc() {
      dlg.removeEventListener('close', onc);
      if (dlg.returnValue === 'ok') return; // sau xác nhận màn được vẽ lại, focus do render lo
      if (lastInvoker && lastInvoker.isConnected) lastInvoker.focus();
    });
    check(); dlg.showModal();
    const first = dlg.querySelector('input, select, textarea') || dlg.querySelector('[data-dlg=cancel]');
    first.focus();
  }

  /* ---------- Hành động (mô phỏng, không gọi máy chủ) ---------- */
  const A = {
    retry() { setState('ok'); toast('Đã thử lại (mô phỏng): tải được dữ liệu.'); },
    'lease.terminate'(ds, el) {
      const ls = D.leases.find((l) => l.lease_id === ds.id); if (!ls) return;
      window.RLT.openDialog({
        title: 'Ngắt khẩn cấp lease ' + ls.lease_id, tone: 'danger', icon: 'stop',
        body: '<p>Tài khoản <b>' + esc(ls.email) + '</b> (<code>' + ls.account_ref + '</code>), thiết bị ' + esc(ls.device_name) + '. Trong 5 giây máy chủ đặt lease <code>ended</code> với <code>end_reason = admin_terminated</code>, ngừng cộng giây và nhả chỗ. App nhận <code>lease_ended</code> ở nhịp tim kế tiếp.</p>' +
          '<div class="note"><b>Giới hạn (AC-AD09.5):</b> ngắt lease dừng việc tính và cấp ở máy chủ, không đảm bảo ngắt luồng WebSocket tới Soniox. App bị sửa không chịu dừng vẫn có thể giữ luồng tới khoảng 61 phút kể từ lúc cấp, tiền vẫn chảy trong khoảng đó.</div>',
        fields: [{ id: 'f-why', type: 'select', label: 'Lý do', field: 'reason', req: 'Chọn lý do', options: [['abuse', 'Nghi ngờ lạm dụng'], ['share', 'Nghi ngờ chia sẻ tài khoản'], ['cost', 'Chi phí tăng bất thường'], ['test', 'Thử nghiệm vận hành']] }],
        confirm: 'Ngắt lease ngay',
        onConfirm() { D.leases = D.leases.filter((l) => l.lease_id !== ls.lease_id); D.ended.push(ls.lease_id); const a = D.accounts.find((x) => x.account_ref === ls.account_ref); if (a) a.has_active_lease = false; rerender('h1'); toast('Đã ngắt lease ' + ls.lease_id + ' (mô phỏng). Nhật ký: lease.terminate, kết quả ok.'); },
      }, el);
    },
    'account.lock'(ds, el) {
      const a = D.accounts.find((x) => x.account_ref === ds.id); if (!a) return;
      const lock = a.status !== 'locked';
      window.RLT.openDialog({
        title: (lock ? 'Khóa tài khoản ' : 'Mở khóa tài khoản ') + a.account_ref, tone: lock ? 'danger' : '', icon: lock ? 'lock' : 'check',
        body: '<p>' + esc(a.email) + '. ' + (lock ? 'Khóa thì mọi phiên bị thu hồi và lease mới bị từ chối với mã <code>account_locked</code>.' : 'Mở khóa cho phép đăng nhập và cấp lease trở lại.') + '</p>',
        fields: [{ id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 }],
        confirm: lock ? 'Khóa tài khoản' : 'Mở khóa',
        onConfirm() { a.status = lock ? 'locked' : 'active'; if (lock) a.has_active_lease = false; rerender('h1'); toast((lock ? 'Đã khóa ' : 'Đã mở khóa ') + a.account_ref + ' (mô phỏng).'); },
      }, el);
    },
    'sessions.revoke_all'(ds, el) {
      window.RLT.openDialog({
        title: 'Thu hồi mọi phiên đăng nhập', tone: 'danger', icon: 'stop',
        body: '<p>Mọi tài khoản phải đăng nhập lại. Lease đang chạy không bị cắt (dùng ngắt khẩn cấp ở màn Lease nếu cần).</p>',
        fields: [{ id: 'f-p', type: 'phrase', label: 'Gõ cụm từ xác nhận', req: 'Gõ đúng THU HỒI TẤT CẢ', phrase: 'THU HỒI TẤT CẢ' }],
        confirm: 'Thu hồi mọi phiên',
        onConfirm() { rerender('h1'); toast('Đã thu hồi mọi phiên (mô phỏng).'); },
      }, el);
    },
    'pause.12'(ds, el) {
      window.RLT.openDialog({
        title: 'Bật dừng toàn bộ', tone: 'danger', icon: 'stop',
        body: '<p>Lease mới nhận 503 <code>service_paused</code> kèm <code>retry_after_seconds</code> từ 60 trở lên. BYOK không bị ảnh hưởng. Hiệu lực trong 60 giây. Phiên đang chạy không bị cắt.</p>',
        fields: [
          { id: 'f-l', type: 'select', label: 'Mức', field: 'service_pause_level', req: 'Chọn mức', options: [['1', 'Mức 1: chặn lease mới'], ['2', 'Mức 2: chặn lease mới và gia hạn']] },
          { id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 }],
        confirm: 'Bật dừng',
        onConfirm(v) { D.pause.level = +v['f-l']; D.pause.reason = v['f-r']; rerender('h1'); toast('Đã bật dừng mức ' + v['f-l'] + ' (mô phỏng). Cảnh báo R-04 tới owner.'); },
      }, el);
    },
    'pause.3'(ds, el) {
      window.RLT.openDialog({
        title: 'Dừng mức 3: ngắt mọi lease', tone: 'danger', icon: 'alert',
        body: '<p>Mọi lease đang chạy (' + D.leases.length + ' lease trong mẫu) bị ngắt, mỗi lease theo cách ngắt khẩn cấp, một dòng nhật ký có danh sách. Cảnh báo Khẩn tới owner ngay.</p>',
        fields: [
          { id: 'f-p', type: 'phrase', label: 'Gõ cụm từ xác nhận', req: 'Gõ đúng NGẮT TẤT CẢ', phrase: 'NGẮT TẤT CẢ' },
          { id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 10 ký tự)', minlen: 10 }],
        confirm: 'Ngắt tất cả',
        onConfirm(v) { D.pause.level = 3; D.pause.reason = v['f-r']; D.leases.forEach((l) => D.ended.push(l.lease_id)); D.leases = []; D.accounts.forEach((a) => { a.has_active_lease = false; }); rerender('h1'); toast('Đã dừng mức 3 và ngắt mọi lease (mô phỏng).'); },
      }, el);
    },
    resume(ds, el) {
      window.RLT.openDialog({
        title: 'Mở lại dịch vụ', icon: 'check',
        body: '<p>Nếu công tắc tự bật do chạm trần chi mà chi vẫn từ 100% ngân sách, việc mở lại bị từ chối và chỉ owner mở lại được.</p>',
        fields: [{ id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 }],
        confirm: 'Mở lại',
        onConfirm() { D.pause.level = 0; D.pause.reason = ''; rerender('h1'); toast('Đã mở lại dịch vụ (mô phỏng).'); },
      }, el);
    },
    'budget.edit'(ds, el) {
      const num = (v) => { const x = parseFloat(String(v).replace(',', '.')); return isFinite(x) ? x : NaN; };
      window.RLT.openDialog({
        title: 'Đổi trần chi', icon: 'wallet',
        body: '<p>Trần tính theo đơn giá cao ' + n(D.budget.price_high_usd_per_hour, 2) + ' USD mỗi giờ, cửa sổ UTC. Giá trị trống, không phải số hoặc âm thì dùng mặc định, không bao giờ hiểu là không giới hạn. Cảnh báo tới owner ngay.</p>',
        fields: [
          { id: 'f-d', type: 'text', mode: 'decimal', label: 'Trần ngày (USD)', field: 'budget_day_usd', value: n(D.budget.budget_day_usd, 2), req: 'Trần ngày là số lớn hơn 0', validate: (v) => (num(v) > 0 ? '' : 'Nhập số lớn hơn 0') },
          { id: 'f-m', type: 'text', mode: 'decimal', label: 'Trần tháng (USD)', field: 'budget_month_usd', value: n(D.budget.budget_month_usd, 2), req: 'Trần tháng không nhỏ hơn trần ngày', validate: (v, get) => (num(v) > 0 ? (num(v) >= num(get('f-d')) ? '' : 'Trần tháng phải không nhỏ hơn trần ngày') : 'Nhập số lớn hơn 0') },
          { id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 }],
        confirm: 'Lưu trần chi',
        onConfirm(v) { const d = num(v['f-d']), m = num(v['f-m']); if (d > 0) D.budget.budget_day_usd = d; if (m > 0) D.budget.budget_month_usd = m; rerender('h1'); toast('Đã lưu trần chi (mô phỏng).'); },
      }, el);
    },
    'balance.edit'(ds, el) {
      const num = (v) => { const x = parseFloat(String(v).replace(',', '.')); return isFinite(x) ? x : NaN; };
      window.RLT.openDialog({
        title: 'Nhập số dư Soniox', icon: 'wallet',
        body: '<p>Số dư do bạn đọc ở trang Soniox rồi nhập tay, tính tại thời điểm bấm lưu. Dashboard chỉ trừ chi tiêu ước tính từ lúc đó để ra số còn lại ước tính; đây không phải số dư thật. Mọi lần nhập đều ghi nhật ký.</p>',
        fields: [
          { id: 'f-b', type: 'text', mode: 'decimal', label: 'Số dư (USD)', field: 'balance_usd', req: 'Số dư là số không âm', validate: (v) => (num(v) >= 0 ? '' : 'Nhập số không âm') },
          { id: 'f-n', type: 'textarea', label: 'Ghi chú (tùy chọn)', field: 'note' }],
        confirm: 'Lưu số dư',
        onConfirm() { window.RLT.toast('Đã lưu số dư (mô phỏng).'); },
      }, el);
    },
    'alert.snooze'(ds, el) {
      const r = D.rules.find((x) => x.rule_id === ds.id); if (!r) return;
      window.RLT.openDialog({
        title: 'Tạm im lặng luật ' + r.rule_id, icon: 'bell-off',
        body: '<p>' + esc(r.rule_name) + '. Admin chỉ tạm im lặng tối đa 24 giờ; owner vẫn nhận các sự kiện luôn báo.</p>',
        fields: [
          { id: 'f-h', type: 'select', label: 'Thời gian', field: 'snooze_hours', req: 'Chọn thời gian', options: [['1', '1 giờ'], ['4', '4 giờ'], ['24', '24 giờ']] },
          { id: 'f-r', type: 'textarea', label: 'Lý do', field: 'reason', req: 'Nhập lý do (từ 5 ký tự)', minlen: 5 }],
        confirm: 'Tạm im lặng',
        onConfirm(v) { r.snoozed = +v['f-h']; rerender('h1'); toast('Luật ' + r.rule_id + ' im lặng ' + v['f-h'] + ' giờ (mô phỏng).'); },
      }, el);
    },
    'rule.toggle'(ds, el) {
      const r = D.rules.find((x) => x.rule_id === ds.id); if (!r) return;
      if (r.rule_id === 'R-19') { toast('Luật R-19 không tắt hẳn được, chỉ đổi kênh nhận.'); return; }
      r.enabled = !r.enabled; rerender(null, '[data-act="rule.toggle"][data-id="' + r.rule_id + '"]');
      toast('Luật ' + r.rule_id + (r.enabled ? ' đã bật' : ' đã tắt') + ' (mô phỏng). Nhật ký: alert.rule.set.');
    },
    reset() { Object.assign(D, freshData()); Object.assign(X, freshX()); S.tabs = {}; S.ui = {}; rerender('h1'); toast('Đã đặt lại dữ liệu mẫu.'); },
  };

  /* ---------- Vẽ lại, tab, điều khiển ---------- */
  let renderFn = null;
  function rerender(focusSel, afterSel) {
    if (!renderFn) return;
    renderFn(route());
    const f = focusSel === 'h1' ? (document.querySelector('#main h1') || document.querySelector('h1')) : afterSel ? document.querySelector(afterSel) : null;
    if (f) { if (focusSel === 'h1') f.setAttribute('tabindex', '-1'); f.focus(); }
  }
  function setState(v) { S.state = v; const r = document.querySelector('input[name=dstate][value=' + v + ']'); if (r) r.checked = true; rerender(); }
  function applyTheme(t) { if (t) { S.theme = t; document.documentElement.setAttribute('data-theme', t); } }

  function mockBar(defaultTheme) {
    if (!S.theme) S.theme = defaultTheme;
    const radio = (name, val, txt, cur) => '<label class="rd"><input type="radio" name="' + name + '" value="' + val + '"' + (cur === val ? ' checked' : '') + '><span>' + txt + '</span></label>';
    return '<form class="mockbar" aria-label="Thanh mockup, không thuộc sản phẩm" onsubmit="return false">' +
      '<b class="mb-tag">MOCKUP</b>' +
      '<fieldset><legend>Vai</legend>' + radio('role', 'owner', 'owner', S.role) + radio('role', 'admin', 'admin', S.role) + radio('role', 'viewer', 'viewer', S.role) + '</fieldset>' +
      '<fieldset><legend>Trạng thái dữ liệu</legend>' + radio('dstate', 'ok', 'bình thường', S.state) + radio('dstate', 'loading', 'đang tải', S.state) + radio('dstate', 'empty', 'trống', S.state) + radio('dstate', 'error', 'lỗi', S.state) + '</fieldset>' +
      '<fieldset><legend>Giao diện</legend>' + radio('theme', 'light', 'sáng', S.theme) + radio('theme', 'dark', 'tối', S.theme) + '</fieldset>' +
      '<label class="rd"><input type="checkbox" id="mb-fields"' + (S.fields ? ' checked' : '') + '><span>Hiện tên field</span></label>' +
      '<span id="mbx" class="mbx"></span>' +
      '<button type="button" class="btn sm" data-act="reset">Đặt lại dữ liệu mẫu</button></form>';
  }

  function bind(renderer) {
    renderFn = renderer;
    document.documentElement.setAttribute('data-theme', S.theme || 'light');
    document.body.classList.toggle('show-fn', S.fields);
    document.addEventListener('change', (e) => {
      const t = e.target;
      if (t.name === 'role') { S.role = t.value; rerender(); }
      else if (t.name === 'dstate') { S.state = t.value; rerender(); }
      else if (t.name === 'theme') { applyTheme(t.value); }
      else if (t.id === 'mb-fields') { S.fields = t.checked; document.body.classList.toggle('show-fn', S.fields); }
    });
    document.addEventListener('click', (e) => {
      const sk = e.target.closest('.skip'); // liên kết bỏ qua: không đổi hash (hash là đường dẫn màn hình), chỉ đưa focus vào nội dung chính
      if (sk) { e.preventDefault(); const m = document.getElementById('main'); if (m) { m.setAttribute('tabindex', '-1'); m.focus(); } return; }
      const b = e.target.closest('[data-act],[data-tab],[data-deny]'); if (!b) return;
      if (b.hasAttribute('data-deny')) { toast(b.getAttribute('data-deny')); return; }
      if (b.dataset.tab) { const [g, v] = b.dataset.tab.split(':'); S.tabs[g] = v; rerender(null, '[data-tab="' + b.dataset.tab + '"]'); return; }
      const fn = A[b.dataset.act]; if (fn) fn(b.dataset, b);
    });
    document.addEventListener('keydown', (e) => {
      const t = e.target;
      if (t.getAttribute && t.getAttribute('role') === 'tab' && ['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(e.key)) {
        const tabs = Array.from(t.closest('[role=tablist]').querySelectorAll('[role=tab]')); let i = tabs.indexOf(t);
        i = e.key === 'Home' ? 0 : e.key === 'End' ? tabs.length - 1 : (i + (e.key === 'ArrowRight' ? 1 : -1) + tabs.length) % tabs.length;
        e.preventDefault(); tabs[i].click();
      }
    });
    window.addEventListener('hashchange', () => rerender('h1'));
    renderFn(route());
  }

  /* ---------- Con trỏ biểu đồ (chuột và bàn phím) ---------- */
  // root: phần tử .chart (tabindex=0). count: số điểm. cb(idx) cập nhật hiển thị. Mũi tên trái/phải, Home, End.
  function bindCursor(root, count, cb, startIdx) {
    let idx = startIdx == null ? count - 1 : startIdx;
    const svg = root.querySelector('svg');
    const set = (i) => { idx = Math.max(0, Math.min(count - 1, i)); cb(idx); };
    root.addEventListener('keydown', (e) => {
      const k = { ArrowLeft: idx - 1, ArrowRight: idx + 1, Home: 0, End: count - 1 }[e.key];
      if (k != null) { e.preventDefault(); set(k); }
    });
    if (svg) svg.addEventListener('pointermove', (e) => {
      const r = svg.getBoundingClientRect(); const f = (e.clientX - r.left) / r.width;
      const vb = svg.viewBox.baseVal; const x = f * vb.width; const pl = +root.dataset.pl || 0, pr = +root.dataset.pr || 0;
      set(Math.round(((x - pl) / (vb.width - pl - pr)) * (count - 1)));
    });
    root.addEventListener('focus', () => cb(idx));
    cb(idx);
  }

  window.RLT = { X, SEED, param, UTCNOTE, setState, D, S, SERIES, DAY_LABELS, NOW, TODAY, ACCOUNTS, RECIPIENTS, ANTISPAM, PRICE_HIGH, n, usd, sec, dur, clock, pct, esc, isNum, delta, can, denyWhy, route, ROUTES, stateWrap, actBtn, L, toast, openDialog, A, bind, mockBar, bindCursor, rerender, sprite, ic, arrow };
})();
