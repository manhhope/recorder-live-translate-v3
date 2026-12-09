/*
  data.js - dữ liệu MÔ PHỎNG và bảng quyền BỔ SUNG cho bộ thiết kế đầy đủ v3a. Nạp TRƯỚC core.js.
  Mọi số là dữ liệu mẫu, KHÔNG chép vào code sản phẩm. Số phải khớp với core.js (hôm nay 36.300 giây, tháng 92.700 giây, 6 khách trả phí).
  Tên field theo ghi-chu-doi-chieu.md; field mới đánh dấu [ĐỀ XUẤT] trong ghi-chu-doi-chieu.md của thư mục này.
*/
window.RLT_SEED = (function () {
  'use strict';

  /* Quyền thêm so với v3a. Vai: owner, admin, viewer. Xem mục "Ma trận quyền" trong mo-ta-phuong-an.md */
  const PERM = {
    'account.detail_act': ['owner', 'admin'],
    'session.revoke': ['owner', 'admin'],
    'usage.adjust': ['owner', 'admin'],
    'allowlist.edit': ['owner'],
    'blocked_v1.enable': ['owner', 'admin'],
    'blocked_v1.disable': ['owner'],
    'quota.default': ['owner'],
    'quota.override': ['owner', 'admin'],
    'app_version.edit': ['owner'],
    'feature.toggle': ['owner', 'admin'],
    'audit.view': ['owner', 'admin'],
    'audit.export': ['owner', 'admin'],
    'failure.view': ['owner', 'admin'],
    'revenue.view': ['owner', 'admin'],
    'revenue.detail': ['owner'],
    'revenue.write': ['owner'],
    'alert.test': ['owner', 'admin'],
  };

  /* ---------- Chuỗi 35 ngày cho xu hướng (03/11 đến 07/12/2026, UTC). 14 giá trị cuối khớp core.js ---------- */
  const FIRST = [600, 900, 1500, 1800, 2100, 2400, 2700, 3000, 3300, 3600, 3300, 3900, 4200, 4500, 4800, null, 5100, 5400, 5700, 6000, 6300];
  const USED14 = [7100, 7800, 8400, 8100, 9300, 7600, 8900, 6400, 8100, 9600, 9300, 10300, 12700, 36300];
  const DAU14 = [6, 7, 6, 7, 8, 7, 8, 8, 9, 9, 8, 9, 10, 10];
  const DAU_FIRST = [1, 1, 2, 2, 3, 3, 3, 4, 4, 4, 5, 5, 5, null, 5, 6, 6, 6, 6, 7, 7];
  const NEW14 = [0, 1, 0, 0, 1, 0, 1, 0, 1, 1, 0, 2, 1, 3]; // khách mới mỗi ngày (khớp customers_total 36 đến 47)
  const NEW_FIRST = [3, 2, 2, 1, 2, 1, 1, 2, 1, 1, 1, 1, 1, null, 1, 1, 1, 1, 1, 1, 1];
  const labels = [];
  for (let i = 0; i < 35; i++) { const d = new Date(Date.UTC(2026, 10, 3 + i)); labels.push(String(d.getUTCDate()).padStart(2, '0') + '/' + String(d.getUTCMonth() + 1).padStart(2, '0')); }
  const used = FIRST.concat(USED14);
  const TREND = {
    labels,
    first_data_day: '03/11/2026',
    metrics: {
      used_seconds_day: { label: 'Phút dùng mỗi ngày', field: 'used_seconds_day', unit: 'giây', kind: 'flat', vals: used, axis: 'minutes', cut: [0.62, 0.66] },
      sessions_day: { label: 'Số phiên hợp lệ mỗi ngày', field: 'sessions_day', unit: 'phiên', kind: 'flat', vals: used.map((v) => (v == null ? null : Math.max(1, Math.round(v / 1450)))), cut: [0.64, 0.7] },
      dau: { label: 'Khách dùng trong ngày (DAU)', field: 'dau', unit: 'khách', kind: 'good', vals: DAU_FIRST.concat(DAU14), cut: [0.8, 0.8] },
      new_accounts_day: { label: 'Khách mới mỗi ngày', field: 'new_accounts_day', unit: 'khách', kind: 'good', vals: NEW_FIRST.concat(NEW14), cut: [0.75, 0.75] },
      est_cost_usd_day: { label: 'Chi ước tính mỗi ngày (đơn giá cao)', field: 'est_cost_usd_day', unit: 'USD', kind: 'cost', vals: used.map((v) => (v == null ? null : Math.round((v / 3600) * 0.24 * 100) / 100)), cut: [0.62, 0.66] },
    },
    order: ['used_seconds_day', 'sessions_day', 'dau', 'new_accounts_day', 'est_cost_usd_day'],
  };

  /* ---------- Hạn mức mặc định (AC-AD14.1) ---------- */
  const QUOTA_DEFAULT = { cap_day_seconds: 10800, cap_month_seconds: 72000, cap_warn_ratio: 0.8, H_trial: 3600, admin_quota_multiplier: 2 };

  /* ---------- Dữ liệu thay đổi được (đặt lại bằng nút "Đặt lại dữ liệu mẫu") ---------- */
  function fresh() {
    return {
      backend: 'simulated',            // simulated | real (giả lập ở màn allowlist)
      env_block: false,                // RLT_ACCOUNT_BLOCKED_V1 đặt bật lúc khởi động (AC-AD06.5)
      blocked_v1: true,
      allow: [
        ['lan.pham@mau.example', 'chu@mau.example', '03/11/2026 09:10', 'acc_k7m2'],
        ['minh.tran@mau.example', 'chu@mau.example', '05/11/2026 10:02', 'acc_p3d9'],
        ['thao.nguyen@mau.example', 'chu@mau.example', '12/11/2026 08:44', 'acc_h8x1'],
        ['hung.le@mau.example', 'chu@mau.example', '18/11/2026 14:30', 'acc_w2q6'],
        ['an.vo@mau.example', 'chu@mau.example', '21/11/2026 09:01', 'acc_t5r4'],
        ['khoa.dang@mau.example', 'chu@mau.example', '25/11/2026 16:15', 'acc_e9n8'],
        ['mai.hoang@mau.example', 'chu@mau.example', '01/12/2026 08:20', 'acc_b4c7'],
        ['duc.bui@mau.example', 'chu@mau.example', '02/12/2026 09:55', 'acc_f1y3'],
        ['vy.ngo@mau.example', 'chu@mau.example', '04/12/2026 11:12', 'acc_j6s5'],
        ['tuan.do@mau.example', 'chu@mau.example', '05/12/2026 13:40', 'acc_m0z2'],
        ['hoa.ly@mau.example', 'chu@mau.example', '06/12/2026 19:48', 'acc_u8a1'],
        ['son.kieu@mau.example', 'chu@mau.example', '07/12/2026 08:02', 'acc_d3g6'],
        ['ngoc.anh@mau.example', 'chu@mau.example', '07/12/2026 15:05', null],
        ['khach.moi@mau.example', 'chu@mau.example', '07/12/2026 16:20', null],
      ].map((r) => ({ email: r[0], added_by: r[1], added_at: r[2], account_ref: r[3], registered: !!r[3] })),
      allow_total: 47,
      overrides: [
        { account_ref: 'acc_p3d9', email: 'minh.tran@mau.example', cap_day_seconds: 21600, cap_month_seconds: null, trial_seconds: null, expires_at: '10/12/2026', set_by: 'van.admin@mau.example', set_at: '07/12 15:58', reason: 'Họp dài cả ngày, đã báo chủ' },
        { account_ref: 'acc_h8x1', email: 'thao.nguyen@mau.example', cap_day_seconds: null, cap_month_seconds: 108000, trial_seconds: null, expires_at: '', set_by: 'chu@mau.example', set_at: '02/12 10:20', reason: 'Khách trả phí dùng nhiều, owner duyệt' },
      ],
      quota_default: Object.assign({}, QUOTA_DEFAULT),
      adjustments: [
        { adj_id: 'adj_01', account_ref: 'acc_k7m2', delta_seconds: 1800, source: 'manual', reason: 'Bù 30 phút do sự cố máy chủ ngày 05/12', by: 'chu@mau.example', at: '05/12 20:14' },
        { adj_id: 'adj_02', account_ref: 'acc_t5r4', delta_seconds: -600, source: 'manual', reason: 'Trừ 10 phút cộng nhầm hôm trước', by: 'van.admin@mau.example', at: '06/12 09:30' },
      ],
      revoked_devices: {},
      sessions_revoked: {},
      versions: {
        windows: { latest_version: '0.9.4', recommended_min_version: '0.9.2', required_min_version: '0.9.0', download_url: 'https://tai.mau.example/rlt/windows', note: 'Bản 0.9.4 sửa lỗi mất chữ khi nghẽn mạng.', updated_at: '05/12 10:12', updated_by: 'chu@mau.example', version: 3 },
        macos: { latest_version: '0.9.3', recommended_min_version: '0.9.1', required_min_version: '0.8.5', download_url: 'https://tai.mau.example/rlt/macos', note: '', updated_at: '28/11 17:40', updated_by: 'chu@mau.example', version: 2 },
      },
      version_telemetry: false,        // app đã gửi app_version chưa (AC-AD18.4: [Chưa có])
      features: [
        { feature_key: 'ask_ai_javis', description: 'Hỏi AI qua Javis', default_value: true, current_value: true, on_error_default: 'off', scope: 'app', updated_at: '28/11 09:00', updated_by: 'chu@mau.example' },
        { feature_key: 'drive_sync', description: 'Đồng bộ Google Drive', default_value: true, current_value: true, on_error_default: 'keep_last', scope: 'app', updated_at: '28/11 09:00', updated_by: 'chu@mau.example' },
        { feature_key: 'meeting_detect', description: 'Phát hiện cuộc họp', default_value: true, current_value: false, on_error_default: 'off', scope: 'app', updated_at: '07/12 11:50', updated_by: 'chu@mau.example' },
        { feature_key: 'ai_summary', description: 'Tóm tắt bằng AI', default_value: true, current_value: true, on_error_default: 'off', scope: 'app', updated_at: '28/11 09:00', updated_by: 'chu@mau.example' },
        { feature_key: 'lease_issue', description: 'Cấp lease (tính năng thuộc server)', default_value: true, current_value: true, on_error_default: 'keep_last', scope: 'server', updated_at: '28/11 09:00', updated_by: 'chu@mau.example' },
      ],
      rev: {
        price_usd: 48, version: 4, updated_at: '04/12 08:30', updated_by: 'chu@mau.example', conflict: false, conflict_by: 'chu.2@mau.example', conflict_price: 52,
        entries: [
          { id: 'rev_01', kind: 'receipt', usd: 48, day: '04/12/2026', account_ref: 'acc_k7m2', note: 'Chuyển khoản tháng 12', reason: 'Khách chuyển khoản, đã xem sao kê', by: 'chu@mau.example', at: '04/12 09:10', voids: null },
          { id: 'rev_02', kind: 'receipt', usd: 48, day: '05/12/2026', account_ref: 'acc_p3d9', note: 'Chuyển khoản tháng 12', reason: 'Khách chuyển khoản, đã xem sao kê', by: 'chu@mau.example', at: '05/12 10:02', voids: null },
          { id: 'rev_03', kind: 'receipt', usd: 48, day: '06/12/2026', account_ref: 'acc_h8x1', note: 'Tiền mặt tại văn phòng', reason: 'Nhận tiền mặt, có biên nhận giấy', by: 'chu@mau.example', at: '06/12 09:12', voids: null },
          { id: 'rev_04', kind: 'receipt', usd: 48, day: '06/12/2026', account_ref: 'acc_w2q6', note: 'Nhập nhầm tài khoản', reason: 'Nhập lúc vội, chưa kiểm tra', by: 'chu@mau.example', at: '06/12 09:40', voids: null },
          { id: 'rev_05', kind: 'void', usd: -48, day: '06/12/2026', account_ref: 'acc_w2q6', note: 'Hủy rev_04', reason: 'Nhập nhầm, khoản này chưa thu', by: 'chu@mau.example', at: '06/12 09:48', voids: 'rev_04' },
        ],
      },
    };
  }

  /* ---------- Nhật ký kiểm toán (giờ Maputo UTC+2; hiển thị đổi sang UTC được) ---------- */
  const AUDIT = [
    ['2026-12-07T18:12', 'van.admin@mau.example', 'admin', 'lease.terminate', 'ls_1d93c8 (acc_t5r4)', 'state=active', 'state=ended, end_reason=admin_terminated', 'Nghi ngờ chia sẻ tài khoản', 'ok', 'req_b41e07'],
    ['2026-12-07T17:40', 'xem@mau.example', 'viewer', 'account.lock', 'acc_m0z2', '', '', '', 'denied', 'req_b3f2a9'],
    ['2026-12-07T16:20', 'chu@mau.example', 'owner', 'allowlist.add', 'khach.moi@mau.example', '', 'in_allowlist=true', '', 'ok', 'req_b2d610'],
    ['2026-12-07T15:58', 'van.admin@mau.example', 'admin', 'quota.override_set', 'acc_p3d9', 'cap_day_seconds=10800', 'cap_day_seconds=21600', 'Họp dài cả ngày, đã báo chủ', 'ok', 'req_b27c44'],
    ['2026-12-07T15:30', 'van.admin@mau.example', 'admin', 'quota.override_set', 'acc_b4c7', 'cap_day_seconds=10800', 'cap_day_seconds=32400 (quota_above_admin_limit)', 'Thử vượt 2 lần', 'denied', 'req_b2051e'],
    ['2026-12-07T14:12', 'chu@mau.example', 'owner', 'budget.update', 'budget_day_usd', '5,00', '3,00', 'Chốt Q-AD2: giữ 3 và 10 USD', 'ok', 'req_b18a73'],
    ['2026-12-07T12:05', 'van.admin@mau.example', 'admin', 'account.lock', 'acc_m0z2', 'status=active', 'status=locked (thu hồi phiên, ngắt lease)', 'Email nghi ngờ lạm dụng', 'ok', 'req_b0c9d2'],
    ['2026-12-07T11:50', 'chu@mau.example', 'owner', 'feature.set', 'meeting_detect', 'current_value=true', 'current_value=false', 'Lỗi nhận diện trên macOS', 'ok', 'req_b0a118'],
    ['2026-12-07T09:30', 'van.admin@mau.example', 'admin', 'blocked_v1.enable', 'blocked_v1', 'true', 'true', '', 'noop', 'req_af7e30'],
    ['2026-12-07T09:28', 'van.admin@mau.example', 'admin', 'admin.login', '', '', '', '', 'ok', 'req_af7d88'],
    ['2026-12-07T09:20', 'chu@mau.example', 'owner', 'admin.login', '', '', '', '', 'ok', 'req_af6c01'],
    ['2026-12-06T22:10', 'chu@mau.example', 'owner', 'alert.test_send', 'Quản trị viên A (Zalo)', '', '', 'Javis không phản hồi sau 15 giây', 'error', 'req_ae91f5'],
    ['2026-12-06T18:00', 'chu@mau.example', 'owner', 'pricing.update', 'price_high_usd_per_hour', '0,20', '0,24', 'Theo ước tính nội bộ', 'ok', 'req_ae1b22'],
    ['2026-12-06T09:48', 'chu@mau.example', 'owner', 'revenue.entry_void', 'rev_04 (acc_w2q6)', 'amount_usd=48,00', 'bút toán đảo -48,00', 'Nhập nhầm, khoản này chưa thu', 'ok', 'req_ad4e19'],
    ['2026-12-06T09:40', 'chu@mau.example', 'owner', 'revenue.entry_add', 'acc_w2q6', '', 'amount_usd=48,00, recorded_for=06/12/2026', 'Nhập lúc vội, chưa kiểm tra', 'ok', 'req_ad4a07'],
    ['2026-12-04T08:30', 'chu@mau.example', 'owner', 'revenue.scenario_update', 'plan_price_usd_per_month', 'chưa đặt', '48,00', 'Giá thử cho kịch bản gói tháng', 'ok', 'req_a8021c'],
  ].map((r) => ({ occurred_at: r[0], actor_email: r[1], actor_role: r[2], action_code: r[3], target: r[4], before_value: r[5], after_value: r[6], reason: r[7], result: r[8], request_id: r[9] }));
  const AUDIT_CODES = ['admin.login', 'admin.logout', 'account.view_detail', 'account.lock', 'account.unlock', 'session.revoke_device', 'session.revoke_account', 'session.revoke_all', 'lease.terminate', 'service.pause', 'service.resume', 'budget.update', 'pricing.update', 'allowlist.add', 'allowlist.remove', 'blocked_v1.enable', 'blocked_v1.disable', 'quota.default_update', 'quota.override_set', 'quota.override_clear', 'quota.adjust', 'alert.rule_update', 'alert.channel_update', 'alert.recipient_update', 'alert.snooze', 'alert.test_send', 'app_version.update', 'feature.set', 'secret.rotation_noted', 'balance.note', 'audit.export', 'revenue.scenario_update', 'revenue.entry_add', 'revenue.entry_void'];

  /* ---------- Log đăng nhập thất bại (không có id_token, nonce) ---------- */
  const FAILED = [
    ['2026-12-07T17:07', 'dashboard', 'admin_not_allowed', 'bao.ly@mau.example', 1],
    ['2026-12-07T16:51', 'app', 'email_not_allowed', 'la.nguoi@mau.example', 4],
    ['2026-12-07T16:30', 'app', 'invalid_token', null, 2],
    ['2026-12-07T15:48', 'app', 'nonce_reused', 'hung.le@mau.example', 1],
    ['2026-12-07T14:15', 'app', 'account_locked', 'tuan.do@mau.example', 3],
    ['2026-12-07T10:02', 'app', 'device_limit', 'thao.nguyen@mau.example', 1],
    ['2026-12-06T23:40', 'app', 'rate_limited', null, 12],
    ['2026-12-06T21:05', 'app', 'email_not_allowed', 'khong.biet@mau.example', 2],
  ].map((r) => ({ occurred_at: r[0], source: r[1], error_code: r[2], email: r[3], client_origin: 'không rõ, sau proxy', count: r[4] }));
  const FAIL_HOURLY = [0, 0, 0, 1, 0, 0, 0, 1, 2, 1, 0, 1, 1, 0, 3, 2, 5, 4, 1, 0, 2, 0, 12, 1]; // 24 giờ gần nhất, từ 19:00 hôm qua đến 18:00 hôm nay (Maputo)

  return { PERM, TREND, fresh, AUDIT, AUDIT_CODES, FAILED, FAIL_HOURLY, QUOTA_DEFAULT };
})();
