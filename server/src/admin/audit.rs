//! Nhat ky kiem toan quan tri (ADR-27 muc 6 va 25.6, SEC-06, AC-AD03.1).
//!
//! Quy tac cung: thao tac ghi cua quan tri vien va dong nhat ky nam TRONG MOT GIAO DICH. Khong ghi duoc dong nhat ky
//! thi thao tac bi huy (`with_audit` tra loi 500, khong dong nao thay doi). Bang nay chi them, trigger o DB chan sua/xoa.
//! Danh sach ma hanh dong nam o `enum AuditAction` (34 ma) va bang `audit_action_code` (34 dong): test doi chieu hai chieu.

use crate::service::{ApiError, Service};
use rusqlite::{params, Transaction, TransactionBehavior};
use serde_json::{json, Value};

macro_rules! audit_actions {
    ($($variant:ident => $code:literal),+ $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum AuditAction { $($variant),+ }
        impl AuditAction {
            pub const ALL: &'static [AuditAction] = &[$(AuditAction::$variant),+];
            /// Ma luu o cot `action` (khop `audit_action_code.code`).
            pub fn code(self) -> &'static str {
                match self { $(AuditAction::$variant => $code),+ }
            }
        }
    };
}

audit_actions! {
    AdminLogin => "admin.login",
    AdminLogout => "admin.logout",
    AccountViewDetail => "account.view_detail",
    AccountLock => "account.lock",
    AccountUnlock => "account.unlock",
    SessionRevokeDevice => "session.revoke_device",
    SessionRevokeAccount => "session.revoke_account",
    SessionRevokeAll => "session.revoke_all",
    LeaseTerminate => "lease.terminate",
    ServicePause => "service.pause",
    ServiceResume => "service.resume",
    BudgetUpdate => "budget.update",
    PricingUpdate => "pricing.update",
    AllowlistAdd => "allowlist.add",
    AllowlistRemove => "allowlist.remove",
    BlockedV1Enable => "blocked_v1.enable",
    BlockedV1Disable => "blocked_v1.disable",
    QuotaDefaultUpdate => "quota.default_update",
    QuotaOverrideSet => "quota.override_set",
    QuotaOverrideClear => "quota.override_clear",
    QuotaAdjust => "quota.adjust",
    AlertRuleUpdate => "alert.rule_update",
    AlertChannelUpdate => "alert.channel_update",
    AlertRecipientUpdate => "alert.recipient_update",
    AlertSnooze => "alert.snooze",
    AlertTestSend => "alert.test_send",
    AppVersionUpdate => "app_version.update",
    FeatureSet => "feature.set",
    SecretRotationNoted => "secret.rotation_noted",
    BalanceNote => "balance.note",
    AuditExport => "audit.export",
    RevenueScenarioUpdate => "revenue.scenario_update",
    RevenueEntryAdd => "revenue.entry_add",
    RevenueEntryVoid => "revenue.entry_void",
}

/// Vai ghi vao cot `actor_role`. `System` la tu dong, `Cli` la duong khan cap tren may (chua co ma hanh dong rieng o M1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActorRole {
    Owner,
    Admin,
    Viewer,
    System,
    Cli,
}

impl ActorRole {
    pub fn as_str(self) -> &'static str {
        match self {
            ActorRole::Owner => "owner",
            ActorRole::Admin => "admin",
            ActorRole::Viewer => "viewer",
            ActorRole::System => "system",
            ActorRole::Cli => "cli",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Actor {
    pub email: String,
    pub role: ActorRole,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditResult {
    Ok,
    Denied,
    Error,
    Noop,
}

impl AuditResult {
    fn as_str(self) -> &'static str {
        match self {
            AuditResult::Ok => "ok",
            AuditResult::Denied => "denied",
            AuditResult::Error => "error",
            AuditResult::Noop => "noop",
        }
    }
}

/// Phan noi dung dong nhat ky do thao tac cung cap (actor, ma, thoi gian, request_id do `with_audit` dien).
#[derive(Debug, Clone)]
pub struct AuditDraft {
    pub target_type: Option<String>,
    pub target_id: Option<String>,
    pub before: Option<Value>,
    pub after: Option<Value>,
    pub reason: Option<String>,
    pub result: AuditResult,
    pub detail: Option<Value>,
}

impl AuditDraft {
    pub fn ok() -> AuditDraft {
        AuditDraft { target_type: None, target_id: None, before: None, after: None, reason: None, result: AuditResult::Ok, detail: None }
    }
    pub fn target(mut self, kind: &str, id: &str) -> AuditDraft {
        self.target_type = Some(kind.into());
        self.target_id = Some(id.into());
        self
    }
    pub fn change(mut self, before: Value, after: Value) -> AuditDraft {
        self.before = Some(before);
        self.after = Some(after);
        self
    }
    pub fn reason(mut self, r: &str) -> AuditDraft {
        self.reason = Some(r.into());
        self
    }
    pub fn detail(mut self, d: Value) -> AuditDraft {
        self.detail = Some(d);
        self
    }
    pub fn noop(mut self) -> AuditDraft {
        self.result = AuditResult::Noop;
        self
    }
}

fn internal() -> ApiError {
    ApiError::new(500, "internal", "loi noi bo")
}

fn insert(tx: &Transaction, ts: i64, actor: &Actor, request_id: &str, action: AuditAction, d: &AuditDraft) -> rusqlite::Result<()> {
    let js = |v: &Option<Value>| v.as_ref().map(|x| x.to_string());
    tx.execute(
        "INSERT INTO admin_audit_log (ts, actor_email, actor_role, action, target_type, target_id, before_json, after_json, reason, result, request_id, detail_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![ts, actor.email, actor.role.as_str(), action.code(), d.target_type, d.target_id, js(&d.before), js(&d.after), d.reason, d.result.as_str(), request_id, js(&d.detail)],
    )?;
    Ok(())
}

/// Chay thao tac ghi `f` trong MOT giao dich cung dong nhat ky.
/// - `f` tra `Ok((ket_qua, nhat_ky))`: dong nhat ky duoc them trong cung giao dich roi moi commit. Them dong that bai
///   (vd `before_json` > 4096 ky tu, ma khong co trong bang tra) thi TOAN BO thay doi bi huy va tra 500.
/// - `f` tra loi: giao dich bi huy; sau do ghi mot dong `denied` (403) hoac `error` o giao dich rieng (tot nhat co the).
pub fn with_audit<T>(
    svc: &Service,
    actor: &Actor,
    request_id: &str,
    action: AuditAction,
    f: impl FnOnce(&Transaction) -> Result<(T, AuditDraft), ApiError>,
) -> Result<T, ApiError> {
    let mut conn = svc.db.lock().unwrap_or_else(|e| e.into_inner());
    let now = svc.clock.now();
    let outcome = {
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|_| internal())?;
        match f(&tx) {
            Ok((value, draft)) => {
                insert(&tx, now, actor, request_id, action, &draft).map_err(|_| internal())?;
                tx.commit().map_err(|_| internal())?;
                return Ok(value);
            }
            Err(e) => e, // `tx` roi pham vi: tu huy
        }
    };
    let result = if outcome.status == 403 { AuditResult::Denied } else { AuditResult::Error };
    if let Ok(tx) = conn.transaction_with_behavior(TransactionBehavior::Immediate) {
        let d = AuditDraft { result, detail: Some(json!({"error": outcome.code, "status": outcome.status})), ..AuditDraft::ok() };
        if insert(&tx, now, actor, request_id, action, &d).is_ok() {
            let _ = tx.commit();
        }
    }
    Err(outcome)
}

/// Ghi mot dong khong kem thay doi du lieu (vd `denied` cua mot thao tac bi tu choi truoc khi vao `with_audit`).
pub fn record(svc: &Service, actor: &Actor, request_id: &str, action: AuditAction, draft: AuditDraft) -> Result<(), ApiError> {
    let mut conn = svc.db.lock().unwrap_or_else(|e| e.into_inner());
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|_| internal())?;
    insert(&tx, svc.clock.now(), actor, request_id, action, &draft).map_err(|_| internal())?;
    tx.commit().map_err(|_| internal())
}

/// Ghi mot dong nhat ky NEU chua co dong `ok` cung (nguoi lam, ma, doi tuong) trong `window_secs` giay gan day:
/// kiem tra va them nam trong MOT giao dich nen hai yeu cau song song khong tao hai dong (R12 `account.view_detail`, gop 10 phut).
/// Tra `true` khi da them dong moi.
pub fn record_merged(svc: &Service, actor: &Actor, request_id: &str, action: AuditAction, draft: AuditDraft, window_secs: i64) -> Result<bool, ApiError> {
    let mut conn = svc.db.lock().unwrap_or_else(|e| e.into_inner());
    let now = svc.clock.now();
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|_| internal())?;
    let exists: bool = tx
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM admin_audit_log WHERE actor_email = ?1 AND action = ?2 AND target_type IS ?3 AND target_id IS ?4 AND result = 'ok' AND ts > ?5)",
            params![actor.email, action.code(), draft.target_type, draft.target_id, now - window_secs],
            |r| r.get(0),
        )
        .map_err(|_| internal())?;
    if exists {
        return Ok(false);
    }
    insert(&tx, now, actor, request_id, action, &draft).map_err(|_| internal())?;
    tx.commit().map_err(|_| internal())?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Clock, Config};
    use std::collections::BTreeSet;

    fn svc() -> Service {
        Service::in_memory(Config::default(), Clock::frozen(1_800_000_000))
    }

    fn who() -> Actor {
        Actor { email: "chu@example.test".into(), role: ActorRole::Owner }
    }

    #[test]
    fn enum_va_bang_tra_khop_hai_chieu_34_ma() {
        let s = svc();
        let in_db: BTreeSet<String> = s.with_db(|c| {
            c.prepare("SELECT code FROM audit_action_code").unwrap().query_map([], |r| r.get(0)).unwrap().map(|x| x.unwrap()).collect()
        });
        let in_code: BTreeSet<String> = AuditAction::ALL.iter().map(|a| a.code().to_string()).collect();
        assert_eq!(in_db.len(), 34);
        assert_eq!(AuditAction::ALL.len(), 34);
        assert_eq!(in_code.len(), 34, "ma trong enum phai khac nhau");
        assert_eq!(in_code, in_db);
    }

    #[test]
    fn moi_ma_ghi_duoc_vao_nhat_ky() {
        let s = svc();
        for a in AuditAction::ALL {
            record(&s, &who(), "req-x", *a, AuditDraft::ok()).unwrap_or_else(|_| panic!("{}", a.code()));
        }
        let n: i64 = s.with_db(|c| c.query_row("SELECT COUNT(*) FROM admin_audit_log", [], |r| r.get(0)).unwrap());
        assert_eq!(n, 34);
    }

    #[test]
    fn thanh_cong_ghi_thay_doi_va_dong_nhat_ky_cung_luc() {
        let s = svc();
        s.with_db(|c| c.execute_batch("CREATE TABLE t_demo (v INTEGER)").unwrap());
        let r = with_audit(&s, &who(), "req-1", AuditAction::FeatureSet, |tx| {
            tx.execute("INSERT INTO t_demo VALUES (7)", []).map_err(|_| internal())?;
            Ok((7, AuditDraft::ok().target("feature", "demo").change(json!({"v": null}), json!({"v": 7})).reason("thu")))
        })
        .unwrap();
        assert_eq!(r, 7);
        let (n, action, role, before, result, rid): (i64, String, String, String, String, String) = s.with_db(|c| {
            c.query_row("SELECT (SELECT COUNT(*) FROM t_demo), action, actor_role, before_json, result, request_id FROM admin_audit_log", [], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?))
            })
            .unwrap()
        });
        assert_eq!((n, action.as_str(), role.as_str(), result.as_str(), rid.as_str()), (1, "feature.set", "owner", "ok", "req-1"));
        assert_eq!(before, r#"{"v":null}"#);
    }

    /// Dong nhat ky khong ghi duoc (before_json > 4096) thi thao tac bi huy toan bo.
    #[test]
    fn nhat_ky_hong_thi_thao_tac_bi_huy() {
        let s = svc();
        s.with_db(|c| c.execute_batch("CREATE TABLE t_demo (v INTEGER)").unwrap());
        let r = with_audit(&s, &who(), "req-2", AuditAction::FeatureSet, |tx| {
            tx.execute("INSERT INTO t_demo VALUES (1)", []).map_err(|_| internal())?;
            Ok(((), AuditDraft::ok().change(json!({"x": "a".repeat(5000)}), json!({}))))
        });
        assert_eq!(r.unwrap_err().status, 500);
        let (n, a): (i64, i64) = s.with_db(|c| {
            c.query_row("SELECT (SELECT COUNT(*) FROM t_demo), (SELECT COUNT(*) FROM admin_audit_log WHERE result='ok')", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap()
        });
        assert_eq!((n, a), (0, 0), "khong duoc con dau vet cua thao tac");
    }

    #[test]
    fn thao_tac_loi_bi_huy_va_ghi_dong_denied_hoac_error() {
        let s = svc();
        s.with_db(|c| c.execute_batch("CREATE TABLE t_demo (v INTEGER)").unwrap());
        let e = with_audit::<()>(&s, &who(), "req-3", AuditAction::BudgetUpdate, |tx| {
            tx.execute("INSERT INTO t_demo VALUES (1)", []).map_err(|_| internal())?;
            Err(ApiError::new(403, "forbidden_role", "khong du quyen"))
        })
        .unwrap_err();
        assert_eq!(e.code, "forbidden_role");
        let e = with_audit::<()>(&s, &who(), "req-4", AuditAction::BudgetUpdate, |_| Err(ApiError::new(422, "invalid", "x"))).unwrap_err();
        assert_eq!(e.status, 422);
        let rows: Vec<(String, String)> = s.with_db(|c| {
            c.prepare("SELECT request_id, result FROM admin_audit_log ORDER BY id").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(|x| x.unwrap()).collect()
        });
        assert_eq!(rows, vec![("req-3".into(), "denied".into()), ("req-4".into(), "error".into())]);
        let n: i64 = s.with_db(|c| c.query_row("SELECT COUNT(*) FROM t_demo", [], |r| r.get(0)).unwrap());
        assert_eq!(n, 0);
    }

    #[test]
    fn trigger_chan_sua_va_xoa_dong_moi() {
        let s = svc();
        record(&s, &who(), "r", AuditAction::AdminLogin, AuditDraft::ok()).unwrap();
        s.with_db(|c| {
            assert!(c.execute("UPDATE admin_audit_log SET reason='x'", []).is_err());
            assert!(c.execute("DELETE FROM admin_audit_log", []).is_err());
        });
    }
}
