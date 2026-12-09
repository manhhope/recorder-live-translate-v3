//! Vai, quyen va bang route cua dashboard (ADR-27 muc 6, 24.3).
//!
//! - `Perm` la quyen (26 quyen: 23 cua muc 6 + `view.revenue`, `view.revenue.detail`, `revenue.write` cua muc 24.3).
//! - `PERM_ROLES` (qua `Role::allows`) la bang duy nhat noi quyen voi vai. Thao tac chua khai bao quyen la khong chay:
//!   `validate_routes` tu choi khoi dong (AC-AD02.5).
//! - `OPERATIONS` la 27 thao tac cua spec (hang 24 dung lai `view.core`, nen 27 hang nhung 26 quyen).
//! - `ADMIN_ROUTES` (`admin_routes()`) la bang route that. M1 chi co R01, R01b, R02, R03; cac route sau them vao day.

use super::audit::{ActorRole, AuditAction};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    Owner,
    Admin,
    Viewer,
}

impl Role {
    pub const ALL: [Role; 3] = [Role::Owner, Role::Admin, Role::Viewer];

    pub fn as_str(self) -> &'static str {
        match self {
            Role::Owner => "owner",
            Role::Admin => "admin",
            Role::Viewer => "viewer",
        }
    }

    pub fn parse(s: &str) -> Option<Role> {
        Role::ALL.into_iter().find(|r| r.as_str() == s)
    }

    pub fn actor_role(self) -> ActorRole {
        match self {
            Role::Owner => ActorRole::Owner,
            Role::Admin => ActorRole::Admin,
            Role::Viewer => ActorRole::Viewer,
        }
    }

    /// Vai nay duoc quyen `p` khong (tra tu `PERM_ROLES`).
    pub fn allows(self, p: Perm) -> bool {
        p.roles().contains(&self)
    }
}

macro_rules! perms {
    ($($variant:ident => $code:literal : [$($role:ident),*]),+ $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Perm { $($variant),+ }
        impl Perm {
            pub const ALL: &'static [Perm] = &[$(Perm::$variant),+];
            pub fn code(self) -> &'static str {
                match self { $(Perm::$variant => $code),+ }
            }
            /// Bang `PERM_ROLES`: vai nao co quyen nay.
            pub fn roles(self) -> &'static [Role] {
                match self { $(Perm::$variant => &[$(Role::$role),*]),+ }
            }
        }
    };
}

perms! {
    ViewCore => "view.core": [Owner, Admin, Viewer],
    ViewConfig => "view.config": [Owner, Admin, Viewer],
    ViewAudit => "view.audit": [Owner, Admin],
    AcctLock => "acct.lock": [Owner, Admin],
    SessionRevokeAccount => "session.revoke_account": [Owner, Admin],
    SessionRevokeAll => "session.revoke_all": [Owner],
    LeaseTerminate => "lease.terminate": [Owner, Admin],
    ServicePauseSoft => "service.pause_soft": [Owner, Admin],
    ServicePauseHard => "service.pause_hard": [Owner, Admin],
    ServiceResume => "service.resume": [Owner, Admin],
    BudgetWrite => "budget.write": [Owner],
    QuotaOverride => "quota.override": [Owner, Admin],
    QuotaDefault => "quota.default": [Owner],
    AllowlistWrite => "allowlist.write": [Owner],
    BlockedEnable => "blocked.enable": [Owner, Admin],
    BlockedDisable => "blocked.disable": [Owner],
    AlertConfig => "alert.config": [Owner],
    AlertSnooze => "alert.snooze": [Owner, Admin],
    AlertTest => "alert.test": [Owner, Admin],
    FeatureSet => "feature.set": [Owner, Admin],
    AppverWrite => "appver.write": [Owner],
    SecretNote => "secret.note": [Owner],
    AdminList => "admin.list": [Owner],
    ViewRevenue => "view.revenue": [Owner, Admin],
    ViewRevenueDetail => "view.revenue.detail": [Owner],
    RevenueWrite => "revenue.write": [Owner],
}

/// Mot trong 27 thao tac cua ma tran quyen (ADR muc 6 va 24.3).
#[derive(Debug, Clone, Copy)]
pub struct Operation {
    pub no: u8,
    pub name: &'static str,
    pub perm: Perm,
    /// Thao tac ghi (can CSRF, Origin va dong nhat ky).
    pub write: bool,
}

pub const OPERATIONS: [Operation; 27] = [
    Operation { no: 1, name: "view_core", perm: Perm::ViewCore, write: false },
    Operation { no: 2, name: "view_config", perm: Perm::ViewConfig, write: false },
    Operation { no: 3, name: "view_audit", perm: Perm::ViewAudit, write: false },
    Operation { no: 4, name: "acct_lock", perm: Perm::AcctLock, write: true },
    Operation { no: 5, name: "session_revoke_account", perm: Perm::SessionRevokeAccount, write: true },
    Operation { no: 6, name: "session_revoke_all", perm: Perm::SessionRevokeAll, write: true },
    Operation { no: 7, name: "lease_terminate", perm: Perm::LeaseTerminate, write: true },
    Operation { no: 8, name: "service_pause_soft", perm: Perm::ServicePauseSoft, write: true },
    Operation { no: 9, name: "service_pause_hard", perm: Perm::ServicePauseHard, write: true },
    Operation { no: 10, name: "service_resume", perm: Perm::ServiceResume, write: true },
    Operation { no: 11, name: "budget_write", perm: Perm::BudgetWrite, write: true },
    Operation { no: 12, name: "quota_override", perm: Perm::QuotaOverride, write: true },
    Operation { no: 13, name: "quota_default", perm: Perm::QuotaDefault, write: true },
    Operation { no: 14, name: "allowlist_write", perm: Perm::AllowlistWrite, write: true },
    Operation { no: 15, name: "blocked_enable", perm: Perm::BlockedEnable, write: true },
    Operation { no: 16, name: "blocked_disable", perm: Perm::BlockedDisable, write: true },
    Operation { no: 17, name: "alert_config", perm: Perm::AlertConfig, write: true },
    Operation { no: 18, name: "alert_snooze", perm: Perm::AlertSnooze, write: true },
    Operation { no: 19, name: "alert_test", perm: Perm::AlertTest, write: true },
    Operation { no: 20, name: "feature_set", perm: Perm::FeatureSet, write: true },
    Operation { no: 21, name: "appver_write", perm: Perm::AppverWrite, write: true },
    Operation { no: 22, name: "secret_note", perm: Perm::SecretNote, write: true },
    Operation { no: 23, name: "admin_list", perm: Perm::AdminList, write: false },
    Operation { no: 24, name: "view_metrics", perm: Perm::ViewCore, write: false },
    Operation { no: 25, name: "view_revenue", perm: Perm::ViewRevenue, write: false },
    Operation { no: 26, name: "view_revenue_detail", perm: Perm::ViewRevenueDetail, write: false },
    Operation { no: 27, name: "revenue_write", perm: Perm::RevenueWrite, write: true },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermSpec {
    /// Chua khai bao: server KHONG khoi dong (AC-AD02.5).
    Undeclared,
    /// Khong can phien (R01, R01b).
    Public,
    /// Moi phien da dang nhap, moi vai (R02, R03).
    AnySession,
    Perm(Perm),
    /// Token dich vu cua Javis (`Authorization: Bearer rlts_...`), CHI cho R87/R88. Khong dung cookie phien, khong co vai.
    ServiceToken,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Read,
    Write,
}

pub type Handler = fn(&super::AdminService, &super::server::AdminRequest) -> Result<super::server::AdminResponse, crate::service::ApiError>;

#[derive(Clone, Copy)]
pub struct RouteDef {
    pub code: &'static str,
    pub method: &'static str,
    /// Duong dan sau `/admin/api/v1`; doan bat dau bang `:` la tham so.
    pub pattern: &'static str,
    pub perm: PermSpec,
    pub kind: Kind,
    /// Ma audit cua thao tac ghi (bat buoc voi route ghi).
    pub audit: Option<AuditAction>,
    pub handler: Handler,
}

/// Bang route that cua dashboard. M1: R01, R01b, R02, R03.
pub fn admin_routes() -> Vec<RouteDef> {
    use super::handlers as h;
    use super::read as r;
    use super::write as w;
    use super::alerts_api as aa;
    use super::analytics as an;
    use super::revenue as rv;
    use super::config_api as cf;
    vec![
        RouteDef { code: "R01", method: "GET", pattern: "/auth/google/start", perm: PermSpec::Public, kind: Kind::Read, audit: None, handler: h::google_start },
        RouteDef { code: "R01b", method: "GET", pattern: "/auth/google/callback", perm: PermSpec::Public, kind: Kind::Write, audit: Some(AuditAction::AdminLogin), handler: h::google_callback },
        RouteDef { code: "R02", method: "POST", pattern: "/auth/logout", perm: PermSpec::AnySession, kind: Kind::Write, audit: Some(AuditAction::AdminLogout), handler: h::logout },
        RouteDef { code: "R02b", method: "POST", pattern: "/auth/logout-all", perm: PermSpec::AnySession, kind: Kind::Write, audit: Some(AuditAction::AdminLogout), handler: h::logout_all },
        RouteDef { code: "R02c", method: "POST", pattern: "/auth/dashboard-sessions/revoke-all", perm: PermSpec::Perm(Perm::SessionRevokeAll), kind: Kind::Write, audit: Some(AuditAction::AdminLogout), handler: h::dashboard_sessions_revoke_all },
        RouteDef { code: "R03", method: "GET", pattern: "/me", perm: PermSpec::AnySession, kind: Kind::Read, audit: None, handler: h::me },
        RouteDef { code: "R10", method: "GET", pattern: "/overview", perm: PermSpec::Perm(Perm::ViewCore), kind: Kind::Read, audit: None, handler: r::overview },
        RouteDef { code: "R11", method: "GET", pattern: "/accounts", perm: PermSpec::Perm(Perm::ViewCore), kind: Kind::Read, audit: None, handler: r::accounts_list },
        RouteDef { code: "R12", method: "GET", pattern: "/accounts/:account_ref", perm: PermSpec::Perm(Perm::ViewCore), kind: Kind::Read, audit: None, handler: r::account_detail },
        RouteDef { code: "R13", method: "GET", pattern: "/sessions/summary", perm: PermSpec::Perm(Perm::ViewCore), kind: Kind::Read, audit: None, handler: r::sessions_summary },
        RouteDef { code: "R20", method: "GET", pattern: "/leases", perm: PermSpec::Perm(Perm::ViewCore), kind: Kind::Read, audit: None, handler: r::leases },
        RouteDef { code: "R22", method: "GET", pattern: "/usage", perm: PermSpec::Perm(Perm::ViewCore), kind: Kind::Read, audit: None, handler: r::usage },
        RouteDef { code: "R23", method: "GET", pattern: "/spend", perm: PermSpec::Perm(Perm::ViewCore), kind: Kind::Read, audit: None, handler: r::spend },
        RouteDef { code: "R24", method: "GET", pattern: "/health", perm: PermSpec::Perm(Perm::ViewCore), kind: Kind::Read, audit: None, handler: r::health },
        RouteDef { code: "R30", method: "GET", pattern: "/service", perm: PermSpec::Perm(Perm::ViewConfig), kind: Kind::Read, audit: None, handler: r::service },
        RouteDef { code: "R34", method: "GET", pattern: "/budget", perm: PermSpec::Perm(Perm::ViewConfig), kind: Kind::Read, audit: None, handler: r::budget },
        RouteDef { code: "R40", method: "GET", pattern: "/config/quota-defaults", perm: PermSpec::Perm(Perm::ViewConfig), kind: Kind::Read, audit: None, handler: r::quota_defaults },
        RouteDef { code: "R41", method: "GET", pattern: "/accounts/:account_ref/quota", perm: PermSpec::Perm(Perm::ViewConfig), kind: Kind::Read, audit: None, handler: r::account_quota },
        RouteDef { code: "R50", method: "GET", pattern: "/allowlist", perm: PermSpec::Perm(Perm::ViewConfig), kind: Kind::Read, audit: None, handler: r::allowlist },
        RouteDef { code: "R53", method: "GET", pattern: "/blocked-v1", perm: PermSpec::Perm(Perm::ViewConfig), kind: Kind::Read, audit: None, handler: r::blocked_v1 },
        RouteDef { code: "R60", method: "GET", pattern: "/alerts/events", perm: PermSpec::Perm(Perm::ViewCore), kind: Kind::Read, audit: None, handler: r::alert_events },
        RouteDef { code: "R61", method: "GET", pattern: "/alerts/rules", perm: PermSpec::Perm(Perm::ViewConfig), kind: Kind::Read, audit: None, handler: r::alert_rules },
        RouteDef { code: "R70", method: "GET", pattern: "/audit", perm: PermSpec::Perm(Perm::ViewAudit), kind: Kind::Read, audit: None, handler: r::audit_list },
        RouteDef { code: "R72", method: "GET", pattern: "/auth-failures", perm: PermSpec::Perm(Perm::ViewAudit), kind: Kind::Read, audit: None, handler: r::auth_failures },
        RouteDef { code: "R73", method: "GET", pattern: "/auth-failures/hourly", perm: PermSpec::Perm(Perm::ViewAudit), kind: Kind::Read, audit: None, handler: r::auth_failures_hourly },
        RouteDef { code: "R81", method: "GET", pattern: "/alerts/recipients", perm: PermSpec::Perm(Perm::ViewConfig), kind: Kind::Read, audit: None, handler: r::alert_recipients },
        RouteDef { code: "R83", method: "GET", pattern: "/alerts/settings", perm: PermSpec::Perm(Perm::ViewConfig), kind: Kind::Read, audit: None, handler: r::alert_settings },
        RouteDef { code: "R90", method: "GET", pattern: "/app-versions", perm: PermSpec::Perm(Perm::ViewConfig), kind: Kind::Read, audit: None, handler: r::app_versions },
        RouteDef { code: "R92", method: "GET", pattern: "/features", perm: PermSpec::Perm(Perm::ViewConfig), kind: Kind::Read, audit: None, handler: r::features },
        RouteDef { code: "R95", method: "GET", pattern: "/secrets/status", perm: PermSpec::Perm(Perm::ViewConfig), kind: Kind::Read, audit: None, handler: r::secrets_status },
        RouteDef { code: "R97", method: "GET", pattern: "/admins", perm: PermSpec::Perm(Perm::AdminList), kind: Kind::Read, audit: None, handler: r::admins },
        RouteDef { code: "R14", method: "POST", pattern: "/accounts/:account_ref/lock", perm: PermSpec::Perm(Perm::AcctLock), kind: Kind::Write, audit: Some(AuditAction::AccountLock), handler: w::account_lock },
        RouteDef { code: "R15", method: "POST", pattern: "/accounts/:account_ref/unlock", perm: PermSpec::Perm(Perm::AcctLock), kind: Kind::Write, audit: Some(AuditAction::AccountUnlock), handler: w::account_unlock },
        RouteDef { code: "R16", method: "POST", pattern: "/accounts/:account_ref/sessions/revoke", perm: PermSpec::Perm(Perm::SessionRevokeAccount), kind: Kind::Write, audit: Some(AuditAction::SessionRevokeAccount), handler: w::sessions_revoke },
        RouteDef { code: "R17", method: "POST", pattern: "/sessions/revoke-all", perm: PermSpec::Perm(Perm::SessionRevokeAll), kind: Kind::Write, audit: Some(AuditAction::SessionRevokeAll), handler: w::sessions_revoke_all },
        RouteDef { code: "R18", method: "PUT", pattern: "/accounts/:account_ref/quota-override", perm: PermSpec::Perm(Perm::QuotaOverride), kind: Kind::Write, audit: Some(AuditAction::QuotaOverrideSet), handler: w::quota_override_set },
        RouteDef { code: "R18b", method: "DELETE", pattern: "/accounts/:account_ref/quota-override", perm: PermSpec::Perm(Perm::QuotaOverride), kind: Kind::Write, audit: Some(AuditAction::QuotaOverrideClear), handler: w::quota_override_clear },
        RouteDef { code: "R19", method: "POST", pattern: "/accounts/:account_ref/usage-adjustments", perm: PermSpec::Perm(Perm::QuotaOverride), kind: Kind::Write, audit: Some(AuditAction::QuotaAdjust), handler: cf::usage_adjust },
        RouteDef { code: "R42", method: "PUT", pattern: "/config/quota-defaults", perm: PermSpec::Perm(Perm::QuotaDefault), kind: Kind::Write, audit: Some(AuditAction::QuotaDefaultUpdate), handler: cf::quota_defaults_put },
        RouteDef { code: "R91", method: "PUT", pattern: "/features/:key", perm: PermSpec::Perm(Perm::FeatureSet), kind: Kind::Write, audit: Some(AuditAction::FeatureSet), handler: cf::feature_set },
        RouteDef { code: "R93", method: "PUT", pattern: "/app-versions/:platform", perm: PermSpec::Perm(Perm::AppverWrite), kind: Kind::Write, audit: Some(AuditAction::AppVersionUpdate), handler: cf::app_version_put },
        RouteDef { code: "R96", method: "POST", pattern: "/secrets/:name/rotation-noted", perm: PermSpec::Perm(Perm::SecretNote), kind: Kind::Write, audit: Some(AuditAction::SecretRotationNoted), handler: cf::secret_rotation_noted },
        RouteDef { code: "R21", method: "POST", pattern: "/leases/:lease_id/terminate", perm: PermSpec::Perm(Perm::LeaseTerminate), kind: Kind::Write, audit: Some(AuditAction::LeaseTerminate), handler: w::lease_terminate },
        RouteDef { code: "R32", method: "POST", pattern: "/service/pause", perm: PermSpec::Perm(Perm::ServicePauseSoft), kind: Kind::Write, audit: Some(AuditAction::ServicePause), handler: w::service_pause },
        RouteDef { code: "R33", method: "POST", pattern: "/service/resume", perm: PermSpec::Perm(Perm::ServiceResume), kind: Kind::Write, audit: Some(AuditAction::ServiceResume), handler: w::service_resume },
        RouteDef { code: "R34b", method: "PUT", pattern: "/budget", perm: PermSpec::Perm(Perm::BudgetWrite), kind: Kind::Write, audit: Some(AuditAction::BudgetUpdate), handler: w::budget_put },
        RouteDef { code: "R35", method: "PUT", pattern: "/pricing", perm: PermSpec::Perm(Perm::BudgetWrite), kind: Kind::Write, audit: Some(AuditAction::PricingUpdate), handler: w::pricing_put },
        RouteDef { code: "R36", method: "PUT", pattern: "/balance-note", perm: PermSpec::Perm(Perm::BudgetWrite), kind: Kind::Write, audit: Some(AuditAction::BalanceNote), handler: w::balance_note_put },
        RouteDef { code: "R51", method: "POST", pattern: "/allowlist", perm: PermSpec::Perm(Perm::AllowlistWrite), kind: Kind::Write, audit: Some(AuditAction::AllowlistAdd), handler: w::allowlist_add },
        RouteDef { code: "R52", method: "POST", pattern: "/allowlist/remove", perm: PermSpec::Perm(Perm::AllowlistWrite), kind: Kind::Write, audit: Some(AuditAction::AllowlistRemove), handler: w::allowlist_remove },
        RouteDef { code: "R54", method: "POST", pattern: "/blocked-v1/enable", perm: PermSpec::Perm(Perm::BlockedEnable), kind: Kind::Write, audit: Some(AuditAction::BlockedV1Enable), handler: w::blocked_v1_enable },
        RouteDef { code: "R55", method: "POST", pattern: "/blocked-v1/disable", perm: PermSpec::Perm(Perm::BlockedDisable), kind: Kind::Write, audit: Some(AuditAction::BlockedV1Disable), handler: w::blocked_v1_disable },
        RouteDef { code: "R71", method: "POST", pattern: "/audit/export", perm: PermSpec::Perm(Perm::ViewAudit), kind: Kind::Write, audit: Some(AuditAction::AuditExport), handler: w::audit_export },
        RouteDef { code: "R80", method: "PUT", pattern: "/alerts/rules/:rule_code", perm: PermSpec::Perm(Perm::AlertConfig), kind: Kind::Write, audit: Some(AuditAction::AlertRuleUpdate), handler: aa::rule_put },
        RouteDef { code: "R82", method: "PUT", pattern: "/alerts/recipients", perm: PermSpec::Perm(Perm::AlertConfig), kind: Kind::Write, audit: Some(AuditAction::AlertRecipientUpdate), handler: aa::recipient_put },
        RouteDef { code: "R84", method: "PUT", pattern: "/alerts/settings", perm: PermSpec::Perm(Perm::AlertConfig), kind: Kind::Write, audit: Some(AuditAction::AlertChannelUpdate), handler: aa::settings_put },
        RouteDef { code: "R85", method: "POST", pattern: "/alerts/rules/:rule_code/snooze", perm: PermSpec::Perm(Perm::AlertSnooze), kind: Kind::Write, audit: Some(AuditAction::AlertSnooze), handler: aa::rule_snooze },
        RouteDef { code: "R86", method: "POST", pattern: "/alerts/test", perm: PermSpec::Perm(Perm::AlertTest), kind: Kind::Write, audit: Some(AuditAction::AlertTestSend), handler: aa::test_send },
        RouteDef { code: "R86b", method: "GET", pattern: "/alerts/test/:outbox_id", perm: PermSpec::Perm(Perm::AlertTest), kind: Kind::Read, audit: None, handler: aa::test_result },
        RouteDef { code: "R100", method: "GET", pattern: "/analytics/summary", perm: PermSpec::Perm(Perm::ViewCore), kind: Kind::Read, audit: None, handler: an::summary },
        RouteDef { code: "R101", method: "GET", pattern: "/analytics/timeseries", perm: PermSpec::Perm(Perm::ViewCore), kind: Kind::Read, audit: None, handler: an::timeseries },
        RouteDef { code: "R102", method: "GET", pattern: "/analytics/revenue", perm: PermSpec::Perm(Perm::ViewRevenue), kind: Kind::Read, audit: None, handler: rv::month_revenue },
        RouteDef { code: "R103", method: "GET", pattern: "/analytics/revenue/by-account", perm: PermSpec::Perm(Perm::ViewRevenueDetail), kind: Kind::Read, audit: None, handler: rv::by_account },
        RouteDef { code: "R104", method: "GET", pattern: "/config/revenue", perm: PermSpec::Perm(Perm::ViewRevenue), kind: Kind::Read, audit: None, handler: rv::config_get },
        RouteDef { code: "R105", method: "PUT", pattern: "/config/revenue", perm: PermSpec::Perm(Perm::RevenueWrite), kind: Kind::Write, audit: Some(AuditAction::RevenueScenarioUpdate), handler: rv::config_put },
        RouteDef { code: "R106", method: "GET", pattern: "/revenue-entries", perm: PermSpec::Perm(Perm::ViewRevenue), kind: Kind::Read, audit: None, handler: rv::entries_list },
        RouteDef { code: "R107", method: "POST", pattern: "/revenue-entries", perm: PermSpec::Perm(Perm::RevenueWrite), kind: Kind::Write, audit: Some(AuditAction::RevenueEntryAdd), handler: rv::entry_add },
        RouteDef { code: "R108", method: "POST", pattern: "/revenue-entries/:entry_id/void", perm: PermSpec::Perm(Perm::RevenueWrite), kind: Kind::Write, audit: Some(AuditAction::RevenueEntryVoid), handler: rv::entry_void },
        // R87/R88: Javis keo hang doi va bao ket qua (ADR gui Zalo qua Javis). Xac thuc bang token dich vu, KHONG co phien/CSRF/Origin;
        // khai la Kind::Read de khong di qua duong ghi cua nguoi dung (khong co nguoi lam de ghi nhat ky).
        RouteDef { code: "R87", method: "GET", pattern: "/alerts/outbox", perm: PermSpec::ServiceToken, kind: Kind::Read, audit: None, handler: aa::outbox_pull },
        RouteDef { code: "R88", method: "POST", pattern: "/alerts/outbox/ack", perm: PermSpec::ServiceToken, kind: Kind::Read, audit: None, handler: aa::outbox_ack },
    ]
}

/// Moi thao tac trong `OPERATIONS` thanh mot route thu (`/_op/<so>`), xu ly tra `{"ok":true}`. CHI de kiem thu ma tran
/// 27 x 3 tren cung ma xu ly voi route that; `AdminService::new` khong bao gio nap cac route nay.
pub fn operation_probe_routes() -> Vec<RouteDef> {
    use super::handlers as h;
    // Moi thao tac mot chuoi `&'static str` rieng (chi cho kiem thu, ro ri co chu y).
    OPERATIONS
        .iter()
        .map(|op| {
            let pattern: &'static str = Box::leak(format!("/_op/{}", op.no).into_boxed_str());
            RouteDef {
                code: op.name,
                method: if op.write { "POST" } else { "GET" },
                pattern,
                perm: PermSpec::Perm(op.perm),
                kind: if op.write { Kind::Write } else { Kind::Read },
                audit: if op.write { Some(AuditAction::FeatureSet) } else { None },
                handler: h::probe,
            }
        })
        .collect()
}

/// Kiem tra bang route; sai la server khong khoi dong.
pub fn validate_routes(routes: &[RouteDef]) -> Result<(), String> {
    let mut seen: HashSet<(&str, &str)> = HashSet::new();
    for r in routes {
        if !r.pattern.starts_with('/') {
            return Err(format!("route {}: duong dan phai bat dau bang /", r.code));
        }
        if r.perm == PermSpec::Undeclared {
            return Err(format!("route {} {} {}: chua khai bao quyen", r.code, r.method, r.pattern));
        }
        if !seen.insert((r.method, r.pattern)) {
            return Err(format!("route {} {} {}: trung lap", r.code, r.method, r.pattern));
        }
        if r.perm == PermSpec::ServiceToken && (r.kind != Kind::Read || r.audit.is_some()) {
            return Err(format!("route {} {}: token dich vu chi cho route doc/khong nhat ky nguoi dung", r.code, r.pattern));
        }
        if r.kind == Kind::Write && r.audit.is_none() {
            return Err(format!("route ghi {} {} {}: thieu ma audit", r.code, r.method, r.pattern));
        }
        if r.kind == Kind::Write && !matches!(r.method, "POST" | "PUT" | "DELETE" | "PATCH") && !matches!(r.perm, PermSpec::Public) {
            return Err(format!("route ghi {} {}: phuong thuc {} khong doi trang thai an toan", r.code, r.pattern, r.method));
        }
        if let (Kind::Write, PermSpec::Perm(p)) = (r.kind, r.perm) {
            if Role::Viewer.allows(p) {
                return Err(format!("route ghi {} {}: vai viewer khong duoc phep ghi", r.code, r.pattern));
            }
        }
    }
    Ok(())
}

/// Giai ma `%XX` trong mot doan duong dan (id lease co dau `:` nen trinh duyet gui `%3A`). Chuoi hong giu nguyen.
fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        if b[i] == b'%' && i + 2 < b.len() && hex(b[i + 1]).is_some() && hex(b[i + 2]).is_some() {
            out.push((hex(b[i + 1]).unwrap() * 16 + hex(b[i + 2]).unwrap()) as u8);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| s.to_string())
}

/// Khop `pattern` voi `path`; tra danh sach tham so (`:ten`) neu khop.
pub fn match_pattern(pattern: &str, path: &str) -> Option<Vec<(String, String)>> {
    let (mut ps, mut xs) = (pattern.split('/'), path.split('/'));
    let mut params = Vec::new();
    loop {
        match (ps.next(), xs.next()) {
            (None, None) => return Some(params),
            (Some(p), Some(x)) if p.starts_with(':') && !x.is_empty() => params.push((p[1..].to_string(), percent_decode(x))),
            (Some(p), Some(x)) if p == x => {}
            _ => return None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dummy(_: &super::super::AdminService, _: &super::super::server::AdminRequest) -> Result<super::super::server::AdminResponse, crate::service::ApiError> {
        unreachable!()
    }

    fn route(perm: PermSpec, kind: Kind, audit: Option<AuditAction>) -> RouteDef {
        RouteDef { code: "T", method: if kind == Kind::Write { "POST" } else { "GET" }, pattern: "/t", perm, kind, audit, handler: dummy }
    }

    #[test]
    fn tham_so_duong_dan_duoc_giai_ma_phan_tram() {
        let p = match_pattern("/leases/:lease_id/terminate", "/leases/ref_ab%3Acd12/terminate").unwrap();
        assert_eq!(p, vec![("lease_id".to_string(), "ref_ab:cd12".to_string())]);
        let p = match_pattern("/leases/:lease_id/terminate", "/leases/a%zz%3/terminate").unwrap();
        assert_eq!(p[0].1, "a%zz%3");
    }

    #[test]
    fn co_26_quyen_va_27_thao_tac() {
        assert_eq!(Perm::ALL.len(), 26);
        assert_eq!(OPERATIONS.len(), 27);
        let distinct: HashSet<&str> = Perm::ALL.iter().map(|p| p.code()).collect();
        assert_eq!(distinct.len(), 26);
        for (i, op) in OPERATIONS.iter().enumerate() {
            assert_eq!(op.no as usize, i + 1);
        }
        // moi quyen xuat hien it nhat mot lan trong thao tac
        let used: HashSet<Perm> = OPERATIONS.iter().map(|o| o.perm).collect();
        assert_eq!(used.len(), 26);
    }

    #[test]
    fn viewer_chi_co_view_core_va_view_config() {
        let v: Vec<&str> = Perm::ALL.iter().filter(|p| Role::Viewer.allows(**p)).map(|p| p.code()).collect();
        assert_eq!(v, vec!["view.core", "view.config"]);
    }

    #[test]
    fn admin_thieu_dung_11_quyen_cua_owner() {
        let lacks: Vec<&str> = Perm::ALL.iter().filter(|p| Role::Owner.allows(**p) && !Role::Admin.allows(**p)).map(|p| p.code()).collect();
        assert_eq!(
            lacks,
            vec!["session.revoke_all", "budget.write", "quota.default", "allowlist.write", "blocked.disable", "alert.config", "appver.write", "secret.note", "admin.list", "view.revenue.detail", "revenue.write"]
        );
        assert!(Perm::ALL.iter().all(|p| Role::Owner.allows(*p)));
    }

    #[test]
    fn route_that_hop_le() {
        validate_routes(&admin_routes()).unwrap();
        validate_routes(&operation_probe_routes()).unwrap();
    }

    #[test]
    fn route_chua_khai_bao_quyen_bi_tu_choi() {
        let e = validate_routes(&[route(PermSpec::Undeclared, Kind::Read, None)]).unwrap_err();
        assert!(e.contains("chua khai bao quyen"), "{e}");
    }

    #[test]
    fn route_trung_ghi_thieu_audit_va_viewer_ghi_bi_tu_choi() {
        let a = route(PermSpec::Perm(Perm::ViewCore), Kind::Read, None);
        assert!(validate_routes(&[a, a]).unwrap_err().contains("trung lap"));
        let w = route(PermSpec::Perm(Perm::AcctLock), Kind::Write, None);
        assert!(validate_routes(&[w]).unwrap_err().contains("thieu ma audit"));
        let w = route(PermSpec::Perm(Perm::ViewCore), Kind::Write, Some(AuditAction::FeatureSet));
        assert!(validate_routes(&[w]).unwrap_err().contains("viewer"));
    }

    #[test]
    fn route_token_dich_vu_khong_duoc_la_route_ghi() {
        let w = route(PermSpec::ServiceToken, Kind::Write, Some(AuditAction::FeatureSet));
        assert!(validate_routes(&[w]).unwrap_err().contains("token dich vu"));
        assert!(validate_routes(&[route(PermSpec::ServiceToken, Kind::Read, None)]).is_ok());
    }

    #[test]
    fn khop_duong_dan() {
        assert_eq!(match_pattern("/me", "/me"), Some(vec![]));
        assert_eq!(match_pattern("/accounts/:id", "/accounts/abc"), Some(vec![("id".into(), "abc".into())]));
        assert_eq!(match_pattern("/accounts/:id", "/accounts/"), None);
        assert_eq!(match_pattern("/me", "/me/x"), None);
        assert_eq!(match_pattern("/me/x", "/me"), None);
    }
}
