//! API lease GIA LAP (R-1): `/v1/lease`, `/heartbeat`, `/renew`, `/end`.
//!
//! Khoa tra ve la KHOA GIA do may chu tu sinh, ws_url tro vao ten mien `.invalid`. Khong co dong ma nao
//! goi nha cung cap that, khong co khoa goc trong ma (ADR-26 muc 12). `blocked_v1` chan duong that.
//!
//! Do dem thanh toan (R-2, bao thu): luot bi tinh `min(reserved, max(may chu quan sat, app bao))`.
//! Het han nhip tim: tinh den `nhip cuoi + TTL`, tuc khong bao gio it hon nhung gi may chu thay.

use crate::config::LeaseBackend;
use crate::service::{ApiError, ApiResult, AuthCtx, Service};
use crate::util::random_hex;
use rusqlite::{params, OptionalExtension, Transaction};
use serde_json::{json, Value};

const SIM_WS_URL: &str = "wss://stt.simulated.invalid/v1/stream";
const SIM_KEY_TTL: i64 = 60;
const SIM_REGION: &str = "sim-eu";

struct LeaseRow {
    account_id: Option<String>,
    reserved: i64,
    reported: i64,
    started_at: i64,
    state: String,
    charged: i64,
    end_reason: Option<String>,
    reconnects: i64,
}

fn load(tx: &Transaction, id: &str) -> ApiResult<Option<LeaseRow>> {
    Ok(tx
        .query_row(
            "SELECT account_id, reserved_seconds, reported_seconds, started_at, state, charged_seconds, end_reason, reconnect_count
             FROM lease WHERE id = ?1",
            params![id],
            |r| {
                Ok(LeaseRow {
                    account_id: r.get(0)?,
                    reserved: r.get(1)?,
                    reported: r.get(2)?,
                    started_at: r.get(3)?,
                    state: r.get(4)?,
                    charged: r.get(5)?,
                    end_reason: r.get(6)?,
                    reconnects: r.get(7)?,
                })
            },
        )
        .optional()?)
}

/// Dong so mot lease dang chay: tinh thoi gian bao thu, tra phan giu cho, cong vao `used`.
pub(crate) fn settle(tx: &Transaction, id: &str, now: i64, reason: &str, server_obs: Option<i64>) -> ApiResult<i64> {
    let l = load(tx, id)?.ok_or_else(|| ApiError::new(404, "lease_not_found", "khong co lease"))?;
    if l.state != "active" {
        return Ok(l.charged);
    }
    let obs = server_obs.unwrap_or(now - l.started_at).max(0);
    let charged = obs.max(l.reported).min(l.reserved);
    tx.execute(
        "UPDATE lease SET state = ?1, end_reason = ?2, charged_seconds = ?3, provider_seconds = reported_seconds, ended_at = ?4 WHERE id = ?5",
        params![if reason == "heartbeat_ttl" { "expired" } else { "ended" }, reason, charged, now, id],
    )?;
    if let Some(acc) = &l.account_id {
        tx.execute(
            "UPDATE quota_cycle SET used_seconds = used_seconds + ?1, reserved_seconds = MAX(0, reserved_seconds - ?2)
             WHERE account_id = ?3 AND cycle_start = (SELECT MAX(cycle_start) FROM quota_cycle WHERE account_id = ?3)",
            params![charged, l.reserved, acc],
        )?;
    }
    if reason == "heartbeat_ttl" {
        tx.execute(
            "INSERT INTO usage_adjustment (id, lease_id, delta_seconds, source, created_at) VALUES (?1,?2,?3,'ttl',?4)",
            params![random_hex::<8>(), id, charged - l.reported, now],
        )?;
    }
    Ok(charged)
}

fn sim_grant(lease_id: &str, expires_at: i64, max_session: i64) -> Value {
    json!({
        "lease_id": lease_id,
        "ws_url": SIM_WS_URL,
        "auth": format!("sim_{}", random_hex::<20>()),
        "expires_at": expires_at,
        "max_session_seconds": max_session,
        "region": SIM_REGION,
        "simulated": true,
    })
}

impl Service {
    /// Chan duong that. Phai chay truoc moi viec khac cua API lease (sau xac thuc).
    fn require_simulated(&self) -> ApiResult<()> {
        match self.cfg.lease_backend {
            LeaseBackend::Simulated => Ok(()),
            LeaseBackend::Real if self.cfg.blocked_v1 => Err(ApiError::new(
                403,
                "blocked_v1",
                "cap lease that dang bi chan (blocked_v1) cho den khi co van ban dong y cua nha cung cap (V-1)",
            )),
            LeaseBackend::Real => Err(ApiError::new(501, "real_backend_not_implemented", "duong cap lease that chua duoc cai dat")),
        }
    }

    /// Dong cac lease het nhip tim hoac het phan giu cho. Goi dinh ky va truoc moi thao tac lease.
    pub fn expire_stale(&self) -> ApiResult<usize> {
        let now = self.clock.now();
        let ttl = self.cfg.heartbeat_ttl;
        let mut g = self.db.lock().unwrap();
        let tx = g.transaction()?;
        let rows: Vec<(String, i64, i64, Option<i64>)> = {
            let mut st = tx.prepare("SELECT id, reserved_seconds, started_at, last_heartbeat_at FROM lease WHERE state = 'active'")?;
            let v = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?.collect::<Result<Vec<_>, _>>()?;
            v
        };
        let mut n = 0;
        for (id, reserved, started, hb) in rows {
            let last = hb.unwrap_or(started);
            if last + ttl < now {
                settle(&tx, &id, now, "heartbeat_ttl", Some(last + ttl - started))?;
                n += 1;
            } else if now - started >= reserved {
                settle(&tx, &id, now, "quota", Some(reserved))?;
                n += 1;
            }
        }
        tx.commit()?;
        Ok(n)
    }

    pub fn sweep(&self) -> usize {
        self.expire_stale().unwrap_or(0)
    }

    pub fn start_lease(&self, ctx: &AuthCtx) -> ApiResult<Value> {
        self.require_simulated()?;
        self.expire_stale()?;
        let now = self.clock.now();
        let mut g = self.db.lock().unwrap();
        let tx = g.transaction()?;

        let per_hour: i64 = tx.query_row(
            "SELECT COUNT(*) FROM lease WHERE account_id = ?1 AND started_at > ?2",
            params![ctx.account_id, now - 3600],
            |r| r.get(0),
        )?;
        if per_hour >= self.cfg.rate_per_hour {
            return Err(ApiError::new(429, "rate_limited", "qua nhieu lease trong mot gio").with(json!({"retry_after": 600})));
        }
        let per_min: i64 = tx.query_row("SELECT COUNT(*) FROM lease WHERE started_at > ?1", params![now - 60], |r| r.get(0))?;
        if per_min >= self.cfg.rate_global_per_min {
            return Err(ApiError::new(429, "rate_limited", "he thong dang qua tai").with(json!({"retry_after": 30})));
        }
        let active: Option<String> = tx
            .query_row("SELECT id FROM lease WHERE account_id = ?1 AND state = 'active'", params![ctx.account_id], |r| r.get(0))
            .optional()?;
        if let Some(id) = active {
            return Err(ApiError::new(409, "lease_active", "tai khoan dang co mot phien dang chay").with(json!({"lease_id": id})));
        }
        let (total, used, reserved): (i64, i64, i64) = tx.query_row(
            "SELECT total_seconds, used_seconds, reserved_seconds FROM quota_cycle WHERE account_id = ?1 ORDER BY cycle_start DESC LIMIT 1",
            params![ctx.account_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        let remaining = total - used - reserved;
        if remaining <= 0 {
            return Err(ApiError::new(402, "quota_exhausted", "het han muc").with(json!({"remaining_seconds": 0})));
        }
        // tran dong thoi toan he thong: cap khi dang < tran - 1 (ADR muc 5, tran 10, cap o 9)
        let live: i64 = tx.query_row("SELECT COUNT(*) FROM lease WHERE state = 'active'", [], |r| r.get(0))?;
        if live >= self.cfg.stream_cap - 1 {
            return Err(ApiError::new(503, "capacity_full", "he thong dang day, thu lai sau").with(json!({"retry_after": 30})));
        }
        let reservation = (remaining + 60).min(self.cfg.lease_max_seconds);
        let opaque: String = tx.query_row("SELECT opaque_ref FROM account WHERE id = ?1", params![ctx.account_id], |r| r.get(0))?;
        let lease_id = format!("{opaque}:{}", random_hex::<8>());
        let grant = sim_grant(&lease_id, now + SIM_KEY_TTL, reservation);
        let key_prefix: String = grant["auth"].as_str().unwrap_or("").chars().take(8).collect();
        let device_id: String = tx.query_row("SELECT device_id FROM device WHERE id = ?1", params![ctx.device_row_id], |r| r.get(0))?;
        tx.execute(
            "INSERT INTO lease (id, account_id, device_id, reserved_seconds, charged_seconds, provider_seconds, provisional_seconds,
                                reported_seconds, reconnect_count, state, backend, key_prefix, started_at, last_heartbeat_at)
             VALUES (?1,?2,?3,?4,0,0,0,0,0,'active','simulated',?5,?6,?6)",
            params![lease_id, ctx.account_id, device_id, reservation, key_prefix, now],
        )?;
        tx.execute(
            "UPDATE quota_cycle SET reserved_seconds = reserved_seconds + ?1
             WHERE account_id = ?2 AND cycle_start = (SELECT MAX(cycle_start) FROM quota_cycle WHERE account_id = ?2)",
            params![reservation, ctx.account_id],
        )?;
        tx.commit()?;
        let mut out = grant;
        out["heartbeat_interval_seconds"] = json!(60);
        out["heartbeat_ttl_seconds"] = json!(self.cfg.heartbeat_ttl);
        Ok(out)
    }

    fn own_active(&self, tx: &Transaction, ctx: &AuthCtx, lease_id: &str) -> ApiResult<LeaseRow> {
        let l = load(tx, lease_id)?
            .filter(|l| l.account_id.as_deref() == Some(ctx.account_id.as_str()))
            .ok_or_else(|| ApiError::new(404, "lease_not_found", "khong co lease"))?;
        if l.state != "active" {
            return Err(ApiError::new(410, "lease_ended", "lease da ket thuc")
                .with(json!({"end_reason": l.end_reason, "charged_seconds": l.charged})));
        }
        Ok(l)
    }

    pub fn heartbeat(&self, ctx: &AuthCtx, lease_id: &str, reported: Option<i64>) -> ApiResult<Value> {
        self.require_simulated()?;
        self.expire_stale()?;
        let now = self.clock.now();
        let mut g = self.db.lock().unwrap();
        let tx = g.transaction()?;
        let l = self.own_active(&tx, ctx, lease_id)?;
        let elapsed = now - l.started_at;
        let rep = reported.unwrap_or(0).clamp(0, l.reserved).max(l.reported);
        tx.execute(
            "UPDATE lease SET last_heartbeat_at = ?1, reported_seconds = ?2, provisional_seconds = ?3 WHERE id = ?4",
            params![now, rep, elapsed, lease_id],
        )?;
        tx.commit()?;
        Ok(json!({"ok": true, "lease_remaining_seconds": (l.reserved - elapsed).max(0), "heartbeat_ttl_seconds": self.cfg.heartbeat_ttl}))
    }

    /// Cap lai khoa gia cho CUNG lease (noi lai sau khi luong dut): khong cap them phan giu cho.
    pub fn renew(&self, ctx: &AuthCtx, lease_id: &str) -> ApiResult<Value> {
        self.require_simulated()?;
        self.expire_stale()?;
        let now = self.clock.now();
        let mut g = self.db.lock().unwrap();
        let tx = g.transaction()?;
        let l = self.own_active(&tx, ctx, lease_id)?;
        let left = l.reserved - (now - l.started_at);
        tx.execute(
            "UPDATE lease SET last_heartbeat_at = ?1, reconnect_count = reconnect_count + 1 WHERE id = ?2",
            params![now, lease_id],
        )?;
        tx.commit()?;
        let mut out = sim_grant(lease_id, now + SIM_KEY_TTL, left.max(0));
        out["reconnect_count"] = json!(l.reconnects + 1);
        Ok(out)
    }

    /// Ket thuc lease. Lap lai thi tra ket qua cu (idempotent).
    pub fn end_lease(&self, ctx: &AuthCtx, lease_id: &str, reported: Option<i64>) -> ApiResult<Value> {
        self.require_simulated()?;
        self.expire_stale()?;
        let now = self.clock.now();
        let mut g = self.db.lock().unwrap();
        let tx = g.transaction()?;
        let l = load(&tx, lease_id)?
            .filter(|l| l.account_id.as_deref() == Some(ctx.account_id.as_str()))
            .ok_or_else(|| ApiError::new(404, "lease_not_found", "khong co lease"))?;
        let charged = if l.state == "active" {
            let rep = reported.unwrap_or(0).clamp(0, l.reserved).max(l.reported);
            tx.execute("UPDATE lease SET reported_seconds = ?1 WHERE id = ?2", params![rep, lease_id])?;
            settle(&tx, lease_id, now, "client", None)?
        } else {
            l.charged
        };
        let remaining: i64 = tx.query_row(
            "SELECT MAX(0, total_seconds - used_seconds - reserved_seconds) FROM quota_cycle WHERE account_id = ?1 ORDER BY cycle_start DESC LIMIT 1",
            params![ctx.account_id],
            |r| r.get(0),
        )?;
        tx.commit()?;
        Ok(json!({"ended": true, "charged_seconds": charged, "remaining_seconds": remaining}))
    }
}
