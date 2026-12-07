//! Han muc Soniox con lai (D2, D3) theo UOC TINH: `quota_get`, `quota_budget_set`.
//!
//! - Dung API `GET /v1/organization/balance` can khoa to chuc (`snx_org_`), KHONG luu o dot nay, nen so "da dung" la tong chi
//!   phi THANG UTC hien tai tu `GET /v1/usage/summary` (khoa API thuong da luu), con "ngan sach" do nguoi dung tu nhap.
//!   Vi vay `basis` luon la `estimate`: so con lai la uoc tinh, khong phai so du that cua tai khoan.
//! - Thang UTC: [ngay 1 00:00Z, ngay 1 thang sau 00:00Z) (thang 12 sang thang 1 nam sau da co test).
//! - Cache 60 giay chong bam lien tuc, tam ngung 60 giay sau 429 (cung hang so voi `usage_week_source`). Loi mang/may chu/429 ma
//!   da co so Soniox cua CUNG thang thi tra so do kem `stale = true`; khong co hoac thieu khoa/khoa sai thi roi ve uoc tinh cuc bo
//!   tu `usage_logs` (`source = local`, `stale = true`, `reason` = ma loi).
//! - Ngan sach luu trong `quota-budget.json` o thu muc du lieu (giong cai dat phu de), khong dung schema SQL.
//! - Khoa chi doc trong `rlt_features::soniox_usage`; ket qua, log va loi khong bao gio chua khoa hay than phan hoi.

use crate::session::records::Res;
use crate::session::usage_soniox::{now_secs, CACHE_TTL_SECS, RATE_LIMIT_PAUSE_SECS};
use rlt_features::soniox_usage::{self as su, SonioxUsageClient, UsageApiError};
use rlt_secrets::SecretStore;
use rlt_store::Store;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub const BUDGET_FILE: &str = "quota-budget.json";
/// Tran hop ly cua ngan sach: 100.000 USD (micro-USD).
pub const MAX_BUDGET_MICROS: i64 = 100_000 * 1_000_000;
/// Mo man hinh (`refresh = false`) dung lai so da lay trong vong ngan nay; bam Lam moi (`refresh = true`) chi dung cache 60 giay.
pub const PASSIVE_TTL_SECS: i64 = 300;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuotaOut {
    /// `null` neu chua dat ngan sach.
    pub budget_micros: Option<i64>,
    /// Chi phi Soniox thang UTC hien tai (micro-USD).
    pub used_micros: i64,
    /// `max(0, budget - used)`; `null` neu chua dat ngan sach.
    pub left_micros: Option<i64>,
    /// `soniox` (so tu API usage) | `local` (uoc tinh tu usage_logs cuc bo).
    pub source: String,
    /// Luon `estimate`.
    pub basis: String,
    /// Thoi diem lay so `used_micros`, RFC 3339 UTC.
    pub read_at: String,
    /// true khi so khong moi (loi mang/429 giu so cu) hoac la uoc tinh cuc bo.
    pub stale: bool,
    /// Ma loi (`no_key`, `unauthorized`, `forbidden`, `rate_limited`, `network`, `server`, `bad_response`, `keychain`) khi `stale`.
    pub reason: Option<String>,
}

// ---------------------------------------------------------------- thang UTC

/// `[dau thang, dau thang sau)` theo epoch giay UTC chua `now`.
pub fn month_bounds(now: i64) -> (i64, i64) {
    let d = su::days_to_date(now.div_euclid(86_400));
    let y: i64 = d.get(0..4).and_then(|s| s.parse().ok()).unwrap_or(1970);
    let m: i64 = d.get(5..7).and_then(|s| s.parse().ok()).unwrap_or(1);
    let first =
        |y: i64, m: i64| su::date_to_days(&format!("{y:04}-{m:02}-01")).unwrap_or(0) * 86_400;
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    (first(y, m), first(ny, nm))
}

// ---------------------------------------------------------------- ngan sach

pub fn load_budget(dir: &Path) -> Option<i64> {
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join(BUDGET_FILE)).ok()?).ok()?;
    let n = v.get("budgetMicros")?.as_i64()?;
    (0..=MAX_BUDGET_MICROS).contains(&n).then_some(n)
}

/// Luu (hoac xoa khi `None`) ngan sach. `Err("budget_invalid")` khi am hoac vuot tran; `Err("save_failed")` khi khong ghi duoc.
pub fn save_budget(dir: &Path, micros: Option<i64>) -> Result<(), String> {
    let path = dir.join(BUDGET_FILE);
    match micros {
        None => match std::fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err("save_failed".into()),
        },
        Some(n) if !(0..=MAX_BUDGET_MICROS).contains(&n) => Err("budget_invalid".into()),
        Some(n) => {
            let body = serde_json::json!({ "budgetMicros": n }).to_string();
            crate::subtitle::settings::write_atomic(&path, body.as_bytes())
                .map_err(|_| "save_failed".to_string())
        }
    }
}

// ---------------------------------------------------------------- so da dung

/// Uoc tinh cuc bo: tong `est_cost_usd_micros` cua Soniox co `occurred_at` (UTC) trong `[start, end)`.
pub fn local_month_micros(store: &Store, start: i64, end: i64) -> Res<i64> {
    store
        .conn()
        .query_row(
            "SELECT COALESCE(SUM(est_cost_usd_micros), 0) FROM usage_logs
             WHERE provider = 'soniox'
               AND julianday(occurred_at) >= julianday(?1) AND julianday(occurred_at) < julianday(?2)",
            [su::epoch_to_utc_rfc3339(start), su::epoch_to_utc_rfc3339(end)],
            |r| r.get::<_, i64>(0),
        )
        .map_err(|e| e.to_string())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Used {
    pub source: &'static str,
    pub micros: i64,
    pub read_at: i64,
    pub stale: bool,
    pub reason: Option<String>,
}

#[derive(Debug, Clone)]
struct LastOk {
    month_start: i64,
    at: i64,
    micros: i64,
}

#[derive(Default)]
struct Inner {
    last_ok: Option<LastOk>,
    /// Khong goi Soniox truoc moc nay (epoch giay).
    paused_until: i64,
}

#[derive(Default)]
pub struct QuotaCache {
    inner: Mutex<Inner>,
    /// Giu trong luc goi mang: nhieu lan bam lien tiep chi tao MOT lan goi.
    flight: Mutex<()>,
}

/// Loi nao thi dung so cu cua cung thang (loi tam thoi) thay vi roi ve uoc tinh cuc bo (khoa mat/sai).
fn keeps_last_value(e: UsageApiError) -> bool {
    matches!(
        e,
        UsageApiError::RateLimited
            | UsageApiError::Network
            | UsageApiError::Server
            | UsageApiError::BadResponse
    )
}

impl QuotaCache {
    /// So thang UTC tu Soniox, co cache. `Err` = ma ly do de roi ve uoc tinh cuc bo. KHONG dung toi store.
    pub fn soniox_month(
        &self,
        client: &SonioxUsageClient,
        secrets: &dyn SecretStore,
        now: i64,
        refresh: bool,
    ) -> Result<Used, UsageApiError> {
        let (start, end) = month_bounds(now);
        let _flight = self.flight.lock().unwrap_or_else(|e| e.into_inner());
        let ttl = if refresh {
            CACHE_TTL_SECS
        } else {
            PASSIVE_TTL_SECS
        };
        let same_month = |c: &Inner| {
            c.last_ok
                .clone()
                .filter(|l| l.month_start == start && now >= l.at)
        };
        let stale_or = |c: &Inner, e: UsageApiError| match same_month(c) {
            Some(l) if keeps_last_value(e) => Ok(Used {
                source: "soniox",
                micros: l.micros,
                read_at: l.at,
                stale: true,
                reason: Some(e.code().into()),
            }),
            _ => Err(e),
        };
        {
            let c = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(l) = same_month(&c).filter(|l| now - l.at < ttl) {
                return Ok(Used {
                    source: "soniox",
                    micros: l.micros,
                    read_at: l.at,
                    stale: false,
                    reason: None,
                });
            }
            if now < c.paused_until {
                return stale_or(&c, UsageApiError::RateLimited);
            }
        }
        let fetched = SonioxUsageClient::read_key(secrets).and_then(|key| {
            client.fetch_summary(
                &key,
                &su::epoch_to_utc_rfc3339(start),
                &su::epoch_to_utc_rfc3339(end),
            )
        });
        let mut c = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        match fetched {
            Ok(sum) => {
                let micros = su::e10_to_micros(sum.total.total_cost_e10).max(0);
                c.last_ok = Some(LastOk {
                    month_start: start,
                    at: now,
                    micros,
                });
                Ok(Used {
                    source: "soniox",
                    micros,
                    read_at: now,
                    stale: false,
                    reason: None,
                })
            }
            Err(e) => {
                if e == UsageApiError::RateLimited {
                    c.paused_until = now + RATE_LIMIT_PAUSE_SECS;
                }
                stale_or(&c, e)
            }
        }
    }
}

/// Ghep so da dung va ngan sach thanh ket qua tra ve giao dien.
pub fn assemble(used: &Used, budget: Option<i64>) -> QuotaOut {
    QuotaOut {
        budget_micros: budget,
        used_micros: used.micros,
        left_micros: budget.map(|b| (b - used.micros).max(0)),
        source: used.source.into(),
        basis: "estimate".into(),
        read_at: su::epoch_to_utc_rfc3339(used.read_at),
        stale: used.stale,
        reason: used.reason.clone(),
    }
}

/// Toan bo luong, voi store/khach/kho khoa do ben goi cap (test dung may chu gia): Soniox neu duoc, neu khong thi cuc bo.
pub fn resolve(
    cache: &QuotaCache,
    store: &Mutex<Store>,
    client: &SonioxUsageClient,
    secrets: &dyn SecretStore,
    dir: &Path,
    now: i64,
    refresh: bool,
) -> Res<QuotaOut> {
    let used = match cache.soniox_month(client, secrets, now, refresh) {
        Ok(u) => u,
        Err(e) => {
            let (start, end) = month_bounds(now);
            let s = store.lock().unwrap_or_else(|e| e.into_inner());
            Used {
                source: "local",
                micros: local_month_micros(&s, start, end)?,
                read_at: now,
                stale: true,
                reason: Some(e.code().into()),
            }
        }
    };
    crate::diag::log(
        "quota",
        &format!(
            "source={} stale={} reason={}",
            used.source,
            used.stale,
            used.reason.as_deref().unwrap_or("-")
        ),
    );
    Ok(assemble(&used, load_budget(dir)))
}

// ---------------------------------------------------------------- lenh Tauri

pub struct QuotaState {
    dir: PathBuf,
    cache: Arc<QuotaCache>,
}

impl QuotaState {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            cache: Arc::new(QuotaCache::default()),
        }
    }
}

/// So con lai theo uoc tinh. `refresh = false`: dung lai so vua lay (toi 5 phut); `true`: chi dung cache 60 giay.
/// Goi mang chay tren luong rieng. Khong bao gio tra loi vi API: that bai thi roi ve uoc tinh cuc bo kem `reason`.
#[tauri::command]
pub async fn quota_get(
    s: tauri::State<'_, crate::session::SessionState>,
    q: tauri::State<'_, QuotaState>,
    refresh: bool,
) -> Res<QuotaOut> {
    let (cache, dir, store) = (q.cache.clone(), q.dir.clone(), s.svc.store.clone());
    tauri::async_runtime::spawn_blocking(move || {
        let client =
            SonioxUsageClient::new(su::DEFAULT_BASE_URL).map_err(|e| e.code().to_string())?;
        resolve(
            &cache,
            &store,
            &client,
            crate::ai::secret_store().as_ref(),
            &dir,
            now_secs(),
            refresh,
        )
    })
    .await
    .map_err(|_| "task_failed".to_string())?
}

/// Dat (hoac xoa bang `null`) ngan sach thang, don vi micro-USD. `budget_invalid` neu am hoac qua tran.
#[tauri::command]
pub async fn quota_budget_set(q: tauri::State<'_, QuotaState>, micros: Option<i64>) -> Res<()> {
    save_budget(&q.dir, micros)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rlt_features::usage::{record_usage, UsageRecord};
    use rlt_secrets::{InMemorySecretStore, SecretKind, SecretValue};
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const KEY: &str = "FAKE-QUOTA-KEY-do-not-leak-c41b9";
    const SUM: &str = include_str!("../../fixtures/soniox/usage-summary-week.json");
    /// Tong chi phi trong fixture: 0.1881 USD.
    const SUM_MICROS: i64 = 188_100;
    // 2026-12-15T10:00:00Z
    const NOW: i64 = 1_797_328_800;

    struct Fake {
        base: String,
        hits: Arc<AtomicUsize>,
        lines: Arc<Mutex<Vec<String>>>,
    }

    /// May chu gia: `status` quyet dinh ma tra ve (200 = fixture tong hop, khac = than co lan khoa de kiem khong ro ri).
    fn fake(status: Arc<AtomicUsize>) -> Fake {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        let hits = Arc::new(AtomicUsize::new(0));
        let lines = Arc::new(Mutex::new(Vec::new()));
        let (h2, l2) = (hits.clone(), lines.clone());
        std::thread::spawn(move || {
            for mut s in l.incoming().flatten() {
                let (status, hits, lines) = (status.clone(), h2.clone(), l2.clone());
                std::thread::spawn(move || {
                    let mut buf = vec![0u8; 4096];
                    let n = s.read(&mut buf).unwrap_or(0);
                    let line = String::from_utf8_lossy(&buf[..n])
                        .lines()
                        .next()
                        .unwrap_or("")
                        .to_string();
                    lines.lock().unwrap().push(line);
                    hits.fetch_add(1, Ordering::SeqCst);
                    let code = status.load(Ordering::SeqCst) as u16;
                    let body = if code == 200 {
                        SUM.to_string()
                    } else {
                        format!("{{\"message\":\"echo {KEY}\"}}")
                    };
                    let _ = write!(s, "HTTP/1.1 {code} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                });
            }
        });
        Fake { base, hits, lines }
    }

    fn st(code: u16) -> Arc<AtomicUsize> {
        Arc::new(AtomicUsize::new(code as usize))
    }

    fn secrets(with_key: bool) -> InMemorySecretStore {
        let s = InMemorySecretStore::new();
        if with_key {
            s.set(SecretKind::Soniox, &SecretValue::new(KEY)).unwrap();
        }
        s
    }

    fn tmpdir(tag: &str) -> PathBuf {
        use std::sync::atomic::AtomicU32;
        static N: AtomicU32 = AtomicU32::new(0);
        let p = std::env::temp_dir().join(format!(
            "rlt-quota-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    fn usage_row(st: &Store, at: &str, micros: i64, provider: &str) {
        record_usage(
            st,
            &UsageRecord {
                occurred_at: at.into(),
                local_date: at[..10].into(),
                provider: provider.into(),
                usage_kind: "session".into(),
                session_id: None,
                audio_ms: 1000,
                chars_translated: 0,
                input_tokens: 0,
                output_tokens: 0,
                est_cost_usd_micros: micros,
                price_table_date: None,
            },
        )
        .unwrap();
    }

    fn store_with_usage() -> Arc<Mutex<Store>> {
        let s = Store::open_in_memory().unwrap();
        usage_row(&s, "2026-12-01T00:00:00Z", 1_000, "soniox"); // dung moc dau thang: tinh
        usage_row(&s, "2026-12-14T09:00:00.250Z", 2_000, "soniox");
        usage_row(&s, "2026-12-31T23:59:59.999Z", 4_000, "soniox"); // cuoi thang: tinh
        usage_row(&s, "2026-11-30T23:59:59Z", 50_000, "soniox"); // thang truoc: khong
        usage_row(&s, "2027-01-01T00:00:00Z", 60_000, "soniox"); // thang sau: khong
        usage_row(&s, "2026-12-10T00:00:00Z", 70_000, "gemini"); // nha cung cap khac: khong
        Arc::new(Mutex::new(s))
    }

    fn run(
        cache: &QuotaCache,
        f: &Fake,
        sec: &InMemorySecretStore,
        dir: &Path,
        now: i64,
        refresh: bool,
    ) -> QuotaOut {
        let c = SonioxUsageClient::new(&f.base).unwrap();
        resolve(cache, &store_with_usage(), &c, sec, dir, now, refresh).unwrap()
    }

    // ---- thang UTC

    fn utc(y: i64, m: i64, d: i64, h: i64, mi: i64, s: i64) -> i64 {
        su::date_to_days(&format!("{y:04}-{m:02}-{d:02}")).unwrap() * 86_400
            + h * 3600
            + mi * 60
            + s
    }

    #[test]
    fn month_bounds_regular_month_and_exact_edges() {
        let start = utc(2026, 12, 1, 0, 0, 0);
        let end = utc(2027, 1, 1, 0, 0, 0);
        assert_eq!(month_bounds(NOW), (start, end));
        // dung 00:00:00Z ngay 1 thuoc thang do; 1 giay truoc thuoc thang truoc
        assert_eq!(month_bounds(start), (start, end));
        assert_eq!(month_bounds(end - 1), (start, end));
        let nov = (utc(2026, 11, 1, 0, 0, 0), start);
        assert_eq!(month_bounds(start - 1), nov);
        assert_eq!(month_bounds(end), (end, utc(2027, 2, 1, 0, 0, 0)));
    }

    #[test]
    fn month_bounds_december_rolls_into_january_and_leap_february() {
        let (s, e) = month_bounds(utc(2026, 12, 31, 23, 59, 59));
        assert_eq!(su::epoch_to_utc_rfc3339(s), "2026-12-01T00:00:00Z");
        assert_eq!(su::epoch_to_utc_rfc3339(e), "2027-01-01T00:00:00Z");
        let (s, e) = month_bounds(utc(2028, 2, 29, 12, 0, 0));
        assert_eq!(su::epoch_to_utc_rfc3339(s), "2028-02-01T00:00:00Z");
        assert_eq!(su::epoch_to_utc_rfc3339(e), "2028-03-01T00:00:00Z");
        let (s, e) = month_bounds(utc(2027, 1, 1, 0, 0, 0));
        assert_eq!(su::epoch_to_utc_rfc3339(s), "2027-01-01T00:00:00Z");
        assert_eq!(su::epoch_to_utc_rfc3339(e), "2027-02-01T00:00:00Z");
    }

    // ---- ngan sach

    #[test]
    fn budget_roundtrip_validation_and_clear() {
        let d = tmpdir("budget");
        assert_eq!(load_budget(&d), None);
        save_budget(&d, Some(20_000_000)).unwrap();
        assert_eq!(load_budget(&d), Some(20_000_000));
        save_budget(&d, Some(0)).unwrap();
        assert_eq!(load_budget(&d), Some(0));
        save_budget(&d, Some(MAX_BUDGET_MICROS)).unwrap();
        assert_eq!(load_budget(&d), Some(MAX_BUDGET_MICROS));
        for bad in [-1, i64::MIN, MAX_BUDGET_MICROS + 1, i64::MAX] {
            assert_eq!(save_budget(&d, Some(bad)), Err("budget_invalid".into()));
        }
        assert_eq!(
            load_budget(&d),
            Some(MAX_BUDGET_MICROS),
            "gia tri sai khong ghi de"
        );
        save_budget(&d, None).unwrap();
        assert_eq!(load_budget(&d), None);
        save_budget(&d, None).unwrap(); // xoa khi chua co: khong loi
                                        // tep hong / gia tri ngoai khoang bi bo qua
        std::fs::write(d.join(BUDGET_FILE), "{ hong").unwrap();
        assert_eq!(load_budget(&d), None);
        std::fs::write(d.join(BUDGET_FILE), r#"{"budgetMicros": -5}"#).unwrap();
        assert_eq!(load_budget(&d), None);
        let _ = std::fs::remove_dir_all(&d);
    }

    // ---- so da dung

    #[test]
    fn soniox_month_uses_summary_for_the_utc_month_and_json_shape() {
        let f = fake(st(200));
        let d = tmpdir("ok");
        save_budget(&d, Some(1_000_000)).unwrap();
        let cache = QuotaCache::default();
        let q = run(&cache, &f, &secrets(true), &d, NOW, true);
        assert_eq!(q.used_micros, SUM_MICROS);
        assert_eq!(q.budget_micros, Some(1_000_000));
        assert_eq!(q.left_micros, Some(1_000_000 - SUM_MICROS));
        assert_eq!(
            (
                q.source.as_str(),
                q.basis.as_str(),
                q.stale,
                q.reason.clone()
            ),
            ("soniox", "estimate", false, None)
        );
        assert_eq!(q.read_at, su::epoch_to_utc_rfc3339(NOW));
        // cua so goi len Soniox dung la thang UTC, cuoi thang 12 sang thang 1 nam sau
        let line = f.lines.lock().unwrap()[0].clone();
        assert!(line.contains("/v1/usage/summary"), "{line}");
        assert!(
            line.contains("start_time=2026-12-01T00%3A00%3A00Z"),
            "{line}"
        );
        assert!(line.contains("end_time=2027-01-01T00%3A00%3A00Z"), "{line}");
        let v = serde_json::to_value(&q).unwrap();
        for k in [
            "budgetMicros",
            "usedMicros",
            "leftMicros",
            "source",
            "basis",
            "readAt",
            "stale",
            "reason",
        ] {
            assert!(v.get(k).is_some(), "thieu {k}");
        }
        assert!(!v.to_string().contains(KEY));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn no_budget_means_null_left_and_overspend_clamps_to_zero() {
        let f = fake(st(200));
        let d = tmpdir("nobudget");
        let q = run(&QuotaCache::default(), &f, &secrets(true), &d, NOW, true);
        assert_eq!((q.budget_micros, q.left_micros), (None, None));
        assert!(serde_json::to_value(&q).unwrap()["leftMicros"].is_null());
        save_budget(&d, Some(100)).unwrap();
        let q = run(&QuotaCache::default(), &f, &secrets(true), &d, NOW, true);
        assert_eq!(q.left_micros, Some(0));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn refresh_within_60s_is_cached_then_calls_again_after_ttl() {
        let f = fake(st(200));
        let d = tmpdir("ttl");
        let (cache, sec) = (QuotaCache::default(), secrets(true));
        let a = run(&cache, &f, &sec, &d, NOW, true);
        assert_eq!(f.hits.load(Ordering::SeqCst), 1);
        for i in 1..=5 {
            let b = run(&cache, &f, &sec, &d, NOW + i, true);
            assert_eq!(b.used_micros, a.used_micros);
            assert_eq!(b.read_at, a.read_at, "gio lay la gio that su hoi Soniox");
            assert!(!b.stale);
        }
        assert_eq!(
            f.hits.load(Ordering::SeqCst),
            1,
            "bam lien tuc khong goi them"
        );
        let c = run(&cache, &f, &sec, &d, NOW + CACHE_TTL_SECS + 1, true);
        assert_eq!(f.hits.load(Ordering::SeqCst), 2);
        assert_eq!(
            c.read_at,
            su::epoch_to_utc_rfc3339(NOW + CACHE_TTL_SECS + 1)
        );
        // refresh = false dung lai so toi 5 phut
        let p = run(&cache, &f, &sec, &d, NOW + CACHE_TTL_SECS + 100, false);
        assert_eq!(f.hits.load(Ordering::SeqCst), 2);
        assert_eq!(p.read_at, c.read_at);
        run(
            &cache,
            &f,
            &sec,
            &d,
            NOW + CACHE_TTL_SECS + 1 + PASSIVE_TTL_SECS,
            false,
        );
        assert_eq!(f.hits.load(Ordering::SeqCst), 3);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn new_month_does_not_reuse_previous_month_cache() {
        let f = fake(st(200));
        let d = tmpdir("month");
        let (cache, sec) = (QuotaCache::default(), secrets(true));
        run(&cache, &f, &sec, &d, utc(2026, 12, 31, 23, 59, 50), true);
        assert_eq!(f.hits.load(Ordering::SeqCst), 1);
        run(&cache, &f, &sec, &d, utc(2027, 1, 1, 0, 0, 5), false);
        assert_eq!(
            f.hits.load(Ordering::SeqCst),
            2,
            "sang thang moi phai hoi lai"
        );
        let line = f.lines.lock().unwrap()[1].clone();
        assert!(
            line.contains("start_time=2027-01-01T00%3A00%3A00Z"),
            "{line}"
        );
        assert!(line.contains("end_time=2027-02-01T00%3A00%3A00Z"), "{line}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn missing_key_falls_back_to_local_month_with_reason_and_no_network() {
        let f = fake(st(200));
        let d = tmpdir("nokey");
        let q = run(&QuotaCache::default(), &f, &secrets(false), &d, NOW, true);
        assert_eq!(f.hits.load(Ordering::SeqCst), 0);
        assert_eq!(
            (q.source.as_str(), q.stale, q.reason.as_deref()),
            ("local", true, Some("no_key"))
        );
        // chi cac dong Soniox trong [2026-12-01, 2027-01-01) UTC: 1000 + 2000 + 4000
        assert_eq!(q.used_micros, 7_000);
        assert_eq!(q.basis, "estimate");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn rate_limit_pauses_calls_for_60s_and_falls_back_to_local() {
        let f = fake(st(429));
        let d = tmpdir("429");
        let (cache, sec) = (QuotaCache::default(), secrets(true));
        let a = run(&cache, &f, &sec, &d, NOW, true);
        assert_eq!(f.hits.load(Ordering::SeqCst), 1);
        assert_eq!(
            (a.source.as_str(), a.reason.as_deref(), a.stale),
            ("local", Some("rate_limited"), true)
        );
        // trong 60 giay: khong goi them
        run(&cache, &f, &sec, &d, NOW + 30, true);
        run(&cache, &f, &sec, &d, NOW + RATE_LIMIT_PAUSE_SECS - 1, true);
        assert_eq!(f.hits.load(Ordering::SeqCst), 1);
        // het tam ngung: thu lai
        run(&cache, &f, &sec, &d, NOW + RATE_LIMIT_PAUSE_SECS, true);
        assert_eq!(f.hits.load(Ordering::SeqCst), 2);
        assert!(!serde_json::to_string(&a).unwrap().contains(KEY));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn transient_failure_after_success_keeps_last_soniox_value_marked_stale() {
        let code = st(200);
        let f = fake(code.clone());
        let d = tmpdir("stale");
        let (cache, sec) = (QuotaCache::default(), secrets(true));
        let a = run(&cache, &f, &sec, &d, NOW, true);
        code.store(500, Ordering::SeqCst);
        let b = run(&cache, &f, &sec, &d, NOW + 120, true);
        assert_eq!(b.used_micros, a.used_micros);
        assert_eq!(
            (b.source.as_str(), b.stale, b.reason.as_deref()),
            ("soniox", true, Some("server"))
        );
        assert_eq!(b.read_at, a.read_at, "gio doc la gio cua so cu");
        // khoa sai (401) thi KHONG giu so cu: ve uoc tinh cuc bo
        code.store(401, Ordering::SeqCst);
        let c = run(&cache, &f, &sec, &d, NOW + 240, true);
        assert_eq!(
            (c.source.as_str(), c.reason.as_deref()),
            ("local", Some("unauthorized"))
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn network_error_falls_back_to_local() {
        // cong khong ai nghe
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        drop(l);
        let d = tmpdir("net");
        let c = SonioxUsageClient::new(&base).unwrap();
        let q = resolve(
            &QuotaCache::default(),
            &store_with_usage(),
            &c,
            &secrets(true),
            &d,
            NOW,
            true,
        )
        .unwrap();
        assert_eq!(
            (q.source.as_str(), q.reason.as_deref()),
            ("local", Some("network"))
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn key_never_leaks_into_output_or_error_codes() {
        for code in [200u16, 401, 403, 429, 500] {
            let f = fake(st(code));
            let d = tmpdir("leak");
            let q = run(&QuotaCache::default(), &f, &secrets(true), &d, NOW, true);
            let all = format!("{q:?} {}", serde_json::to_string(&q).unwrap());
            assert!(!all.contains(KEY), "code {code}: {all}");
            assert!(
                !all.contains("echo"),
                "than phan hoi loi khong duoc lot ra: {all}"
            );
            let _ = std::fs::remove_dir_all(&d);
        }
    }

    #[test]
    fn local_month_sum_respects_half_open_bounds() {
        let s = Store::open_in_memory().unwrap();
        usage_row(&s, "2026-12-01T00:00:00Z", 1, "soniox");
        usage_row(&s, "2026-12-01T00:00:00.000Z", 10, "soniox");
        usage_row(&s, "2026-11-30T23:59:59.999Z", 100, "soniox");
        usage_row(&s, "2027-01-01T00:00:00.000Z", 1000, "soniox");
        let (a, b) = month_bounds(NOW);
        assert_eq!(local_month_micros(&s, a, b).unwrap(), 11);
        let (a, b) = month_bounds(utc(2027, 1, 20, 0, 0, 0));
        assert_eq!(local_month_micros(&s, a, b).unwrap(), 1000);
    }
}
