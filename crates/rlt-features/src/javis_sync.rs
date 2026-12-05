//! Dong bo truc tiep noi dung dich len Javis (US-80..86, ADR-23).
//!
//! Thiet ke:
//! - Hang doi ben (`javis_sync_blocks`, V17) KHONG luu noi dung gui; noi dung DUNG LAI tu `caption_lines` moi lan gui
//!   (AC-84.2). Mot hang = mot file tren Javis (khoi thoi gian canh theo dong ho dia phuong, co the tach thanh 3 phan).
//! - Moi lan gui ghi de ca file; khoa chong trung `Idempotency-Key` co BAM NOI DUNG (S8 cua spike) va so the he `gen`.
//! - HTTP di qua trait `JavisClient` (ban that dung reqwest, test dung ban gia), thoi gian qua `Clock`.
//! - Token chi doc tu `SecretStore` MOT LAN moi vong day, chi dua vao header `Authorization`; khong bao gio vao log,
//!   DB hay gia tri tra ve. Loi mang dung lai tu LOAI loi, khong dung `Display` (URL chua ma hook).
//! - Thread rieng (`spawn_worker`) co ket noi SQLite rieng; khong giu `Mutex<Store>` cua pipeline qua mot lan goi mang.

use crate::drive::{MAX_ATTEMPTS, RETRY_DELAYS_SECS};
use crate::export::{hms, Labels};
use crate::{FeatureError, Result};
use rlt_secrets::{SecretKind, SecretStore, SecretValue};
use rlt_store::Store;
use rusqlite::{params, OptionalExtension};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

/// Ten luoc do goi (hook loc theo gia tri nay).
pub const PACKET_SCHEMA: &str = "rlt-live-v1";
/// Phien ban noi dung dong y (AC-85.1); doi noi dung dong y thi doi so nay de hoi lai.
pub const CONSENT_VERSION: &str = "2026-12";
/// Tran than goi cua hook la 256 KiB; app tach khoi khi than JSON da dung vuot ~200 KiB.
pub const SPLIT_LIMIT_BYTES: usize = 200 * 1024;
/// Toi da 500 khoi chua giao (muc 5.3 cua ADR): vuot thi bo khoi cu nhat dang loi/cho mang.
pub const MAX_PENDING_BLOCKS: i64 = 500;
/// Tinh bang giay: cho giua hai yeu cau lien tiep (backfill khong don dap Javis).
pub const MIN_GAP_SECS: u64 = 1;
/// Cho mang: kiem tra lai sau chung nay, khong tinh vao so lan thu.
pub const NETWORK_RECHECK_SECS: i64 = 60;
const PART_SUFFIX: [&str; 3] = ["", "b", "c"];

// ---------------------------------------------------------------- thoi gian

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Doc `YYYY-MM-DDTHH:MM:SS[.fff]Z` (UTC) ra giay Unix.
pub fn parse_iso_utc(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() < 19
        || b[4] != b'-'
        || b[7] != b'-'
        || (b[10] != b'T' && b[10] != b' ')
        || b[13] != b':'
        || b[16] != b':'
    {
        return None;
    }
    let n = |a: usize, z: usize| s.get(a..z)?.parse::<i64>().ok();
    let (y, mo, d, h, mi, se) = (
        n(0, 4)?,
        n(5, 7)?,
        n(8, 10)?,
        n(11, 13)?,
        n(14, 16)?,
        n(17, 19)?,
    );
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || se > 60 {
        return None;
    }
    Some(days_from_civil(y, mo, d) * 86_400 + h * 3600 + mi * 60 + se)
}

/// `YYYY-MM-DDTHH:MM:SSZ` (UTC), dung de so sanh chuoi `next_try_at`.
pub fn fmt_iso_utc(epoch: i64) -> String {
    let (y, m, d, h, mi, s) = civil(epoch);
    format!("{y:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

fn civil(epoch_local: i64) -> (i64, i64, i64, i64, i64, i64) {
    let days = epoch_local.div_euclid(86_400);
    let rem = epoch_local.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    (y, m, d, rem / 3600, (rem / 60) % 60, rem % 60)
}

/// `+02:00` / `-03:30`.
pub fn fmt_offset(off: i64) -> String {
    let sign = if off < 0 { '-' } else { '+' };
    let a = off.abs();
    format!("{sign}{:02}:{:02}", a / 3600, (a / 60) % 60)
}

/// `2099-01-01T08:00:00+02:00` (gio dia phuong kem do lech so).
pub fn fmt_iso_local(epoch: i64, off: i64) -> String {
    let (y, m, d, h, mi, s) = civil(epoch + off);
    format!(
        "{y:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}{}",
        fmt_offset(off)
    )
}

fn offset_at(utc_offset: Option<i64>, epoch: i64) -> i64 {
    utc_offset.unwrap_or_else(|| crate::usage::local_utc_offset_secs(epoch))
}

/// Dong ho cho hang doi va test.
pub trait Clock: Send + Sync {
    fn now_epoch(&self) -> i64;
    /// So ngau nhien trong [0, 1) cho do rung cua lich lui.
    fn rand_unit(&self) -> f64 {
        0.5
    }
}

pub struct SystemClock;
impl Clock for SystemClock {
    fn now_epoch(&self) -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0)
    }
    fn rand_unit(&self) -> f64 {
        let mut b = [0u8; 4];
        if getrandom::fill(&mut b).is_err() {
            return 0.5;
        }
        f64::from(u32::from_le_bytes(b)) / (f64::from(u32::MAX) + 1.0)
    }
}

// ---------------------------------------------------------------- dung noi dung khoi

#[derive(Debug, Clone)]
pub struct RenderCfg {
    /// 10, 15, 20, 30 hoac 60.
    pub block_minutes: i64,
    /// Tat thi tieu de la `Phien <6 ky tu dau cua id>` (AC-85.7).
    pub send_title: bool,
    /// Chi bat khi chu da bat cong tac "gui ten nguoi noi" (tai dung cong tac cua Drive).
    pub include_names: bool,
    /// Nhan theo ngon ngu giao dien: pt-PT hay en.
    pub pt_pt: bool,
    /// None = mui gio may; Some(giay) de test co dinh.
    pub utc_offset: Option<i64>,
}

impl Default for RenderCfg {
    fn default() -> Self {
        Self {
            block_minutes: 30,
            send_title: true,
            include_names: false,
            pt_pt: false,
            utc_offset: None,
        }
    }
}

/// Mot phan cua mot khoi, san sang gui.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedPart {
    pub session_id: String,
    /// Moc dau khoi theo gio dia phuong, ISO kem do lech (khoa trong hang doi).
    pub block_start: String,
    /// `''`, `'b'`, `'c'`.
    pub part: &'static str,
    /// 1..3, la gia tri `part` cua goi.
    pub part_no: usize,
    pub content: String,
    pub hash: String,
    pub first_seq: i64,
    pub last_seq: i64,
    pub line_count: i64,
    pub final_: bool,
    pub split_seqs: Vec<i64>,
    pub y: String,
    pub mo: String,
    pub d: String,
    pub hm: String,
    pub sid: String,
}

struct Entry {
    seq: i64,
    wall: i64,
    text: String,
    lang: Option<String>,
}

fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn yaml_str(s: &str) -> String {
    let t: String = one_line(s).chars().filter(|c| !c.is_control()).collect();
    format!("\"{}\"", t.replace('\\', "\\\\").replace('"', "\\\""))
}

fn sha256_hex(s: &str) -> String {
    let d = Sha256::digest(s.as_bytes());
    d.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn content_hash(content: &str) -> String {
    sha256_hex(content)
}

fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_lowercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

#[allow(clippy::too_many_arguments)]
fn render_part(
    sess: &rlt_store::Session,
    title: &str,
    start: i64,
    off: i64,
    minutes: i64,
    entries: &[&Entry],
    part_no: usize,
    parts_total: usize,
    final_: bool,
    named: bool,
) -> (String, i64, i64) {
    let end = start + minutes * 60;
    let first = entries.first().map(|e| e.seq).unwrap_or(0);
    let last = entries.last().map(|e| e.seq).unwrap_or(0);
    let langs: BTreeSet<&str> = entries.iter().filter_map(|e| e.lang.as_deref()).collect();
    let langs_s = langs.iter().copied().collect::<Vec<_>>().join(", ");
    let (sy, smo, sd, sh, smi, _) = civil(start + off);
    let (_, _, _, eh, emi, _) = civil(end + off);
    let mut out = String::new();
    out.push_str("---\ntype: source\nsource_kind: live-translate\n");
    out.push_str(&format!("session_id: {}\n", sess.session_id));
    out.push_str(&format!("session_title: {}\n", yaml_str(title)));
    out.push_str(&format!(
        "block_start: {}\nblock_end: {}\n",
        fmt_iso_local(start, off),
        fmt_iso_local(end, off)
    ));
    out.push_str(&format!("timezone: \"{}\"\n", fmt_offset(off)));
    out.push_str(&format!("languages_source: [{langs_s}]\n"));
    out.push_str(&format!(
        "language_target: {}\n",
        one_line(&sess.target_lang)
    ));
    out.push_str(&format!(
        "first_seq: {first}\nlast_seq: {last}\nlines: {}\n",
        entries.len()
    ));
    out.push_str(&format!(
        "speaker_labels: {}\n",
        if named { "named" } else { "neutral" }
    ));
    if parts_total > 1 {
        out.push_str(&format!("part: {part_no}\nparts: {parts_total}\n"));
    }
    out.push_str(&format!("final: {final_}\n---\n"));
    let suffix = if parts_total > 1 {
        format!(" [{part_no}/{parts_total}]")
    } else {
        String::new()
    };
    out.push_str(&format!(
        "# {}, {sy:04}-{smo:02}-{sd:02} {sh:02}:{smi:02} - {eh:02}:{emi:02} ({}){suffix}\n\n",
        one_line(title),
        fmt_offset(off)
    ));
    for e in entries {
        out.push_str(&e.text);
        out.push('\n');
    }
    (out, first, last)
}

fn line_entry(
    l: &rlt_store::CaptionLine,
    wall: i64,
    off: i64,
    lb: &Labels,
    sess: &rlt_store::Session,
    speakers: &[(String, i64, Option<String>)],
    names: bool,
) -> Option<Entry> {
    let (_, _, _, h, mi, s) = civil(wall + off);
    let stamp = format!("[{h:02}:{mi:02}:{s:02}]");
    if l.line_type == "gap" {
        let dur = l
            .end_offset_ms
            .map(|e| (e - l.offset_ms).max(0))
            .unwrap_or(0);
        return Some(Entry {
            seq: l.seq,
            wall,
            text: format!("{stamp} ({}, {})\n", lower_first(lb.gap), hms(dur)),
            lang: None,
        });
    }
    let src = one_line(l.source_text.as_deref().unwrap_or(""));
    let tr = one_line(l.translated_text.as_deref().unwrap_or(""));
    if src.is_empty() && tr.is_empty() {
        return None;
    }
    let who = match l
        .speaker_key
        .as_deref()
        .and_then(|k| speakers.iter().find(|(sk, _, _)| sk == k))
    {
        Some((_, ord, name)) => match name.as_deref().map(one_line).filter(|n| !n.is_empty()) {
            Some(n) if names => n,
            _ => format!("{} {}", lb.speaker, ord),
        },
        None if l.source == "mic" => lb.mic.to_string(),
        None => lb.system.to_string(),
    };
    let tgt_lang = l
        .target_lang
        .clone()
        .unwrap_or_else(|| sess.target_lang.clone());
    let pair = match l.source_lang.as_deref().filter(|x| !x.is_empty()) {
        Some(sl) => format!(" ({} -> {})", one_line(sl), one_line(&tgt_lang)),
        None => String::new(),
    };
    let tr_txt = if tr.is_empty() {
        format!("({})", lower_first(lb.not_translated))
    } else {
        tr
    };
    Some(Entry {
        seq: l.seq,
        wall,
        text: format!("{stamp} {who}{pair}\nSRC: {src}\nTGT: {tr_txt}\n"),
        lang: l.source_lang.clone().filter(|x| !x.is_empty()),
    })
}

fn packet_body(p: &RenderedPart) -> String {
    serde_json::json!({
        "schema": PACKET_SCHEMA,
        "y": p.y, "mo": p.mo, "d": p.d, "hm": p.hm, "sid": p.sid,
        "part": p.part_no.to_string(),
        "content": p.content,
    })
    .to_string()
}

/// Than JSON se gui di (de do kich thuoc, test va gui).
pub fn build_body(p: &RenderedPart) -> String {
    packet_body(p)
}

/// Dung lai MOI khoi cua mot phien tu `caption_lines` (chi doc). `existing_splits`: moc tach da luu theo `block_start`
/// de cac phan on dinh khi khoi lon dan. `ended` / `now`: khoi duoc chot (`final`) khi phien da dung hoac da qua gio ket thuc khoi.
pub fn render_session(
    store: &Store,
    session_id: &str,
    cfg: &RenderCfg,
    now_epoch: i64,
    existing_splits: &HashMap<String, Vec<i64>>,
) -> Result<Vec<RenderedPart>> {
    let sess = store
        .get_session(session_id)?
        .ok_or(FeatureError::NotFound("phien"))?;
    let start_epoch =
        parse_iso_utc(&sess.started_at).ok_or(FeatureError::Invalid("session_started_at"))?;
    let lines = store.list_caption_lines(session_id)?;
    let speakers: Vec<(String, i64, Option<String>)> = store
        .list_session_speakers(session_id)?
        .into_iter()
        .map(|x| (x.speaker_key, x.ordinal, x.display_name))
        .collect();
    let lb = if cfg.pt_pt {
        Labels::pt_pt()
    } else {
        Labels::en()
    };
    let minutes = cfg.block_minutes.clamp(1, 120);
    let len = minutes * 60;
    let title: String = if cfg.send_title && !sess.title.trim().is_empty() {
        sess.title.clone()
    } else {
        format!(
            "Phien {}",
            sess.session_id.chars().take(6).collect::<String>()
        )
    };
    let named = cfg.include_names
        && speakers
            .iter()
            .any(|(_, _, n)| n.as_deref().is_some_and(|x| !x.trim().is_empty()));

    // Nhom dong theo khoi (moc dau khoi theo giay Unix); BTreeMap giu thu tu thoi gian.
    let mut blocks: BTreeMap<i64, (i64, Vec<Entry>)> = BTreeMap::new();
    for l in &lines {
        let wall = start_epoch + l.offset_ms.max(0) / 1000;
        let off = offset_at(cfg.utc_offset, wall);
        let bs = (wall + off).div_euclid(len) * len - off;
        if let Some(e) = line_entry(l, wall, off, &lb, &sess, &speakers, cfg.include_names) {
            blocks
                .entry(bs)
                .or_insert_with(|| (off, Vec::new()))
                .1
                .push(e);
        }
    }
    let ended = sess.ended_at.is_some();
    let mut out = Vec::new();
    for (bs, (off, mut entries)) in blocks {
        entries.sort_by_key(|e| (e.wall, e.seq));
        let key = fmt_iso_local(bs, off);
        let final_ = ended || now_epoch >= bs + len;
        let mut splits: Vec<i64> = existing_splits.get(&key).cloned().unwrap_or_default();
        splits.sort_unstable();
        splits.dedup();
        splits.truncate(2);
        // Tach cho den khi phan cuoi vua han muc (toi da 3 phan). Moc tach da co duoc giu nguyen.
        let rendered = loop {
            let mut groups: Vec<Vec<&Entry>> = vec![Vec::new(); splits.len() + 1];
            for e in &entries {
                let idx = splits.iter().filter(|s| e.seq >= **s).count();
                groups[idx].push(e);
            }
            groups.retain(|g| !g.is_empty());
            let total = groups.len();
            let parts: Vec<(String, i64, i64, usize)> = groups
                .iter()
                .enumerate()
                .map(|(i, g)| {
                    let (c, f, l) = render_part(
                        &sess,
                        &title,
                        bs,
                        off,
                        minutes,
                        g,
                        i + 1,
                        total,
                        final_,
                        named,
                    );
                    (c, f, l, g.len())
                })
                .collect();
            let (ly, lmo, ld, lh, lmi, _) = civil(bs + off);
            let overweight = parts.iter().position(|(c, _, _, n)| {
                let probe = RenderedPart {
                    session_id: String::new(),
                    block_start: String::new(),
                    part: "",
                    part_no: 1,
                    content: c.clone(),
                    hash: String::new(),
                    first_seq: 0,
                    last_seq: 0,
                    line_count: *n as i64,
                    final_: false,
                    split_seqs: vec![],
                    y: format!("{ly:04}"),
                    mo: format!("{lmo:02}"),
                    d: format!("{ld:02}"),
                    hm: format!("{lh:02}{lmi:02}"),
                    sid: start_epoch.to_string(),
                };
                packet_body(&probe).len() > SPLIT_LIMIT_BYTES
            });
            match overweight {
                Some(i) if splits.len() < 2 && groups[i].len() >= 2 => {
                    // Phan cuoi qua nang: tach THAM LAM theo kich thuoc (cac phan truoc day va on dinh khi khoi lon dan).
                    // Phan khac qua nang (vd sau 413): tach doi theo so dong. Moc gan theo seq nen khong doi khi them dong.
                    let at = if i + 1 == groups.len() {
                        let budget = SPLIT_LIMIT_BYTES * 92 / 100;
                        let mut acc = 0usize;
                        let mut idx = groups[i].len() / 2;
                        for (k, e) in groups[i].iter().enumerate() {
                            acc += e.text.len();
                            if acc > budget && k >= 1 {
                                idx = k;
                                break;
                            }
                        }
                        idx
                    } else {
                        groups[i].len() / 2
                    };
                    splits.push(groups[i][at.clamp(1, groups[i].len() - 1)].seq);
                    splits.sort_unstable();
                }
                _ => break parts,
            }
        };
        let (y, mo, d, h, mi, _) = civil(bs + off);
        let total = rendered.len().min(3);
        for (i, (content, first, last, count)) in rendered.into_iter().take(3).enumerate() {
            out.push(RenderedPart {
                session_id: sess.session_id.clone(),
                block_start: key.clone(),
                part: PART_SUFFIX[i],
                part_no: i + 1,
                hash: sha256_hex(&content),
                content,
                first_seq: first.max(1),
                last_seq: last.max(first.max(1)),
                line_count: count as i64,
                final_,
                split_seqs: if total > 1 {
                    splits.clone()
                } else {
                    Vec::new()
                },
                y: format!("{y:04}"),
                mo: format!("{mo:02}"),
                d: format!("{d:02}"),
                hm: format!("{h:02}{mi:02}"),
                sid: start_epoch.to_string(),
            });
        }
    }
    Ok(out)
}

/// Khoa chong trung: `<session_id>:<block_start>:<part>:<final>:<gen>:<hash8>`.
pub fn idempotency_key(p: &RenderedPart, gen: i64) -> String {
    format!(
        "{}:{}:{}:{}:{}:{}",
        p.session_id,
        p.block_start,
        p.part_no,
        p.final_,
        gen,
        &p.hash[..8]
    )
}

// ---------------------------------------------------------------- dia chi, client

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EndpointError {
    /// `javis.url_invalid`
    Url,
    /// `javis.hook_invalid`
    Hook,
    /// `javis.insecure_url`: http khong phai may nay / mang noi bo da dong y.
    Insecure,
}

impl EndpointError {
    pub fn code(&self) -> &'static str {
        match self {
            EndpointError::Url => "javis.url_invalid",
            EndpointError::Hook => "javis.hook_invalid",
            EndpointError::Insecure => "javis.insecure_url",
        }
    }
}

/// Phan loai may chu bang IP/ten that (khong so tien to chuoi): (loopback, mang noi bo).
/// Loopback chi gom 127.0.0.0/8, `::1` va ten `localhost`; `127.evil.com` la ten mien thuong.
/// IPv4 viet khong chuan (`0x7f.1`, `127.1`, so thap phan don) bi tu choi o `endpoint_url`.
fn host_class(host: &url::Host<&str>) -> (bool, bool) {
    match host {
        url::Host::Ipv4(a) => (a.is_loopback(), a.is_private() || a.is_link_local()),
        url::Host::Ipv6(a) => (a.is_loopback(), false),
        url::Host::Domain(d) => {
            let d = d.to_ascii_lowercase();
            (d == "localhost", d.ends_with(".local"))
        }
    }
}

/// Phan may chu nhu nguoi dung go (truoc khi crate `url` chuan hoa). Dung de bat IPv4 viet khong chuan.
/// Thong tin dang nhap da bi `endpoint_url` loai truoc do, nen phan quyen chi con `host[:port]`.
fn raw_host(input: &str) -> Option<&str> {
    let rest = &input[input.find("://")? + 3..];
    let auth = rest
        .split(|c| matches!(c, '/' | '\\' | '?' | '#'))
        .next()?;
    Some(auth.rsplit_once(':').map_or(auth, |(h, _)| h))
}

/// Tach `https://host/hooks/wh_xxx` thanh (goc, ma hook); chap nhan ca dia chi goc.
pub fn split_hook_url(input: &str) -> (String, Option<String>) {
    let t = input.trim().trim_end_matches('/');
    match t.rfind("/hooks/") {
        Some(i) => (
            t[..i].to_string(),
            Some(t[i + 7..].trim_matches('/').to_string()),
        ),
        None => (t.to_string(), None),
    }
}

/// Kiem dia chi: https bat buoc, tru may nay (loopback) hoac mang noi bo khi `lan_confirmed` (chu da dong y).
/// Duoc goi o MOI lan gui. Tra URL day du.
pub fn endpoint_url(
    base_url: &str,
    hook_id: &str,
    lan_confirmed: bool,
) -> std::result::Result<String, EndpointError> {
    let u = url::Url::parse(base_url.trim()).map_err(|_| EndpointError::Url)?;
    let host = u.host().ok_or(EndpointError::Url)?;
    if !u.username().is_empty()
        || u.password().is_some()
        || u.query().is_some()
        || u.fragment().is_some()
    {
        return Err(EndpointError::Url);
    }
    match u.scheme() {
        "https" => {}
        "http" => {
            if let url::Host::Ipv4(a) = &host {
                // `http://0x7f.1` duoc crate url doi thanh 127.0.0.1; khong chap nhan dang viet khuat.
                if raw_host(base_url.trim()) != Some(a.to_string().as_str()) {
                    return Err(EndpointError::Insecure);
                }
            }
            let (loop_, lan) = host_class(&host);
            if !(loop_ || (lan && lan_confirmed)) {
                return Err(EndpointError::Insecure);
            }
        }
        _ => return Err(EndpointError::Url),
    }
    if hook_id.is_empty()
        || hook_id.len() > 200
        || !hook_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(EndpointError::Hook);
    }
    let base = u.as_str().trim_end_matches('/');
    Ok(format!("{base}/hooks/{hook_id}"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetKind {
    Timeout,
    Connect,
    Other,
}

/// Ket qua HTTP tho, chua phan loai. KHONG chua than phan hoi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HttpOutcome {
    Status { code: u16, retry_after: Option<u64> },
    Network(NetKind),
}

pub struct HttpRequest<'a> {
    pub url: &'a str,
    pub idem_key: Option<&'a str>,
    pub body: &'a str,
}

pub trait JavisClient: Send + Sync {
    fn post(&self, token: &SecretValue, req: &HttpRequest<'_>) -> HttpOutcome;
}

/// Client that: khong theo chuyen huong, ket noi 10 giay va tong 30 giay (UOC TINH).
pub struct ReqwestClient {
    http: reqwest::blocking::Client,
}

impl ReqwestClient {
    pub fn new() -> Result<Self> {
        let http = reqwest::blocking::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|_| FeatureError::Invalid("javis_http_client"))?;
        Ok(Self { http })
    }
}

impl JavisClient for ReqwestClient {
    fn post(&self, token: &SecretValue, req: &HttpRequest<'_>) -> HttpOutcome {
        // F-03: danh dau gia tri header la nhay cam de reqwest/hyper khong bao gio in no (Debug in "Sensitive").
        let Ok(mut auth) =
            reqwest::header::HeaderValue::from_str(&format!("Bearer {}", token.expose()))
        else {
            return HttpOutcome::Network(NetKind::Other);
        };
        auth.set_sensitive(true);
        let mut b = self
            .http
            .post(req.url)
            .header(reqwest::header::AUTHORIZATION, auth)
            .header("Content-Type", "application/json")
            .body(req.body.to_string());
        if let Some(k) = req.idem_key {
            b = b.header("Idempotency-Key", k);
        }
        match b.send() {
            Ok(resp) => {
                let code = resp.status().as_u16();
                let mut retry_after = resp
                    .headers()
                    .get("retry-after")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.trim().parse::<u64>().ok());
                if code == 429 && retry_after.is_none() {
                    // Than 429 co the mang `retry_after`; doc toi da 4 KiB roi bo, khong ghi log.
                    use std::io::Read;
                    let mut buf = Vec::new();
                    let _ = resp.take(4096).read_to_end(&mut buf);
                    retry_after = serde_json::from_slice::<serde_json::Value>(&buf)
                        .ok()
                        .and_then(|v| v.get("retry_after").and_then(|x| x.as_u64()));
                }
                HttpOutcome::Status { code, retry_after }
            }
            Err(e) => HttpOutcome::Network(if e.is_timeout() {
                NetKind::Timeout
            } else if e.is_connect() {
                NetKind::Connect
            } else {
                NetKind::Other
            }),
        }
    }
}

/// Phan loai phan hoi gui khoi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Delivered {
        status: u16,
    },
    /// 401/403: token sai, khong thu lai.
    Unauthorized {
        status: u16,
    },
    /// 413: qua lon, tach nho hon.
    TooLarge,
    RateLimited {
        retry_after: Option<u64>,
    },
    /// 5xx, 408: thu lai theo lich.
    Server {
        status: u16,
    },
    /// 4xx khac, 3xx: khong thu lai.
    Rejected {
        status: u16,
    },
    /// Mat mang / het gio: cho mang.
    Offline,
}

pub fn classify(o: &HttpOutcome) -> Verdict {
    match o {
        HttpOutcome::Network(_) => Verdict::Offline,
        HttpOutcome::Status { code, retry_after } => match *code {
            200..=299 => Verdict::Delivered { status: *code },
            401 | 403 => Verdict::Unauthorized { status: *code },
            413 => Verdict::TooLarge,
            429 => Verdict::RateLimited {
                retry_after: *retry_after,
            },
            408 | 500..=599 => Verdict::Server { status: *code },
            c => Verdict::Rejected { status: c },
        },
    }
}

/// Lich lui: 5/15/30/60/120 giay, rung +-20% (`unit` trong [0,1)).
pub fn backoff_secs(attempt: i64, unit: f64) -> i64 {
    let i = (attempt.max(1) as usize - 1).min(RETRY_DELAYS_SECS.len() - 1);
    let base = RETRY_DELAYS_SECS[i] as f64;
    let jitter = 1.0 + (unit.clamp(0.0, 1.0) * 0.4 - 0.2);
    (base * jitter).round().max(1.0) as i64
}

// ---------------------------------------------------------------- cau hinh

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JavisSettings {
    pub enabled: bool,
    pub base_url: Option<String>,
    pub hook_id: Option<String>,
    pub brain_label: Option<String>,
    pub interval_sec: i64,
    pub block_minutes: i64,
    pub send_title: bool,
    pub consent_version: Option<String>,
    pub consent_url_hash: Option<String>,
    pub backfill_session_id: Option<String>,
    pub backfill_total: i64,
    pub backfill_done: i64,
    pub pt_pt: bool,
}

pub fn load_settings(store: &Store) -> Result<JavisSettings> {
    Ok(store.conn().query_row(
        "SELECT javis_enabled, javis_base_url, javis_hook_id, javis_brain_label, javis_interval_sec, javis_block_minutes,
                javis_send_title, javis_consent_version, javis_consent_url_hash, javis_backfill_session_id,
                javis_backfill_total, javis_backfill_done, ui_language
         FROM settings WHERE settings_id = 1",
        [],
        |r| {
            Ok(JavisSettings {
                enabled: r.get::<_, i64>(0)? != 0,
                base_url: r.get(1)?,
                hook_id: r.get(2)?,
                brain_label: r.get(3)?,
                interval_sec: r.get(4)?,
                block_minutes: r.get(5)?,
                send_title: r.get::<_, i64>(6)? != 0,
                consent_version: r.get(7)?,
                consent_url_hash: r.get(8)?,
                backfill_session_id: r.get(9)?,
                backfill_total: r.get(10)?,
                backfill_done: r.get(11)?,
                pt_pt: r.get::<_, String>(12)? == "pt-PT",
            })
        },
    )?)
}

/// Bam dich den (dia chi + ma hook): doi mot trong hai thi phai dong y lai (AC-85.1).
pub fn destination_hash(base_url: &str, hook_id: &str) -> String {
    sha256_hex(&format!(
        "{}\n{}",
        base_url.trim().trim_end_matches('/').to_ascii_lowercase(),
        hook_id
    ))
}

impl JavisSettings {
    /// Chu da dong y dung phien ban noi dung va dung dich den hien tai.
    pub fn consent_valid(&self) -> bool {
        match (
            &self.base_url,
            &self.hook_id,
            &self.consent_version,
            &self.consent_url_hash,
        ) {
            (Some(b), Some(h), Some(v), Some(x)) => {
                v == CONSENT_VERSION && *x == destination_hash(b, h)
            }
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ConfigInput {
    pub base_url: Option<String>,
    pub hook_id: Option<String>,
    pub brain_label: Option<String>,
    pub interval_sec: Option<i64>,
    pub block_minutes: Option<i64>,
    pub send_title: Option<bool>,
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveOutcome {
    pub settings: JavisSettings,
    /// Cong tac vua chuyen tu tat sang bat (noi goi dung de dau day bu).
    pub turned_on: bool,
    /// Dia chi doi nen dong y da bi xoa, cong tac bi tat.
    pub consent_cleared: bool,
}

/// Luu cau hinh. Ma loi on dinh (`javis.*`). Bat cong tac can: da co dia chi + ma hook hop le va dong y con hieu luc.
pub fn save_config(store: &Store, input: &ConfigInput) -> std::result::Result<SaveOutcome, String> {
    let cur = load_settings(store).map_err(|_| "javis.storage".to_string())?;
    let mut base = cur.base_url.clone();
    let mut hook = cur.hook_id.clone();
    if let Some(raw) = &input.base_url {
        let (b, h) = split_hook_url(raw);
        base = if b.is_empty() { None } else { Some(b) };
        if let Some(h) = h {
            hook = Some(h);
        }
    }
    if let Some(h) = &input.hook_id {
        hook = if h.trim().is_empty() {
            None
        } else {
            Some(h.trim().to_string())
        };
    }
    if let (Some(b), Some(h)) = (&base, &hook) {
        // http ngoai may nay chi hop le khi da co dong y (xem `endpoint_url`); o buoc luu chi kiem dang.
        endpoint_url(b, h, true).map_err(|e| e.code().to_string())?;
    } else if base.is_some() && url::Url::parse(base.as_deref().unwrap_or("")).is_err() {
        return Err(EndpointError::Url.code().to_string());
    }
    let interval = input.interval_sec.unwrap_or(cur.interval_sec);
    if !(5..=60).contains(&interval) {
        return Err("javis.interval_invalid".into());
    }
    let minutes = input.block_minutes.unwrap_or(cur.block_minutes);
    if ![10, 15, 20, 30, 60].contains(&minutes) {
        return Err("javis.block_invalid".into());
    }
    let label = match &input.brain_label {
        Some(l) => Some(one_line(l))
            .filter(|x| !x.is_empty())
            .map(|x| x.chars().take(200).collect::<String>()),
        None => cur.brain_label.clone(),
    };
    let dest_changed = base != cur.base_url || hook != cur.hook_id;
    let mut enabled = input.enabled.unwrap_or(cur.enabled);
    let mut consent_cleared = false;
    let (mut cv, mut ch) = (cur.consent_version.clone(), cur.consent_url_hash.clone());
    if dest_changed && (cv.is_some() || cur.enabled) {
        cv = None;
        ch = None;
        enabled = false;
        consent_cleared = true;
    }
    if enabled {
        let probe = JavisSettings {
            base_url: base.clone(),
            hook_id: hook.clone(),
            consent_version: cv.clone(),
            consent_url_hash: ch.clone(),
            ..cur.clone()
        };
        if base.is_none() || hook.is_none() {
            return Err("javis.not_configured".into());
        }
        if !probe.consent_valid() {
            return Err("javis.consent_required".into());
        }
    }
    store
        .conn()
        .execute(
            "UPDATE settings SET javis_enabled=?1, javis_base_url=?2, javis_hook_id=?3, javis_brain_label=?4, javis_interval_sec=?5,
                    javis_block_minutes=?6, javis_send_title=?7, javis_consent_version=?8, javis_consent_url_hash=?9,
                    updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
             WHERE settings_id = 1",
            params![
                enabled as i64, base, hook, label, interval, minutes, input.send_title.unwrap_or(cur.send_title) as i64, cv, ch
            ],
        )
        .map_err(|_| "javis.storage".to_string())?;
    let settings = load_settings(store).map_err(|_| "javis.storage".to_string())?;
    Ok(SaveOutcome {
        turned_on: enabled && !cur.enabled,
        consent_cleared,
        settings,
    })
}

/// Chu bam "Dong y": ghi phien ban noi dung va bam dich den hien tai.
pub fn accept_consent(store: &Store) -> std::result::Result<JavisSettings, String> {
    let cur = load_settings(store).map_err(|_| "javis.storage".to_string())?;
    let (Some(b), Some(h)) = (cur.base_url, cur.hook_id) else {
        return Err("javis.not_configured".into());
    };
    store
        .conn()
        .execute(
            "UPDATE settings SET javis_consent_version=?1, javis_consent_url_hash=?2 WHERE settings_id = 1",
            params![CONSENT_VERSION, destination_hash(&b, &h)],
        )
        .map_err(|_| "javis.storage".to_string())?;
    load_settings(store).map_err(|_| "javis.storage".to_string())
}

/// Ngat ket noi: xoa hang doi va moi cot `javis_*` (token xoa o noi goi, vi nam trong Keychain). AC-85.4, M6.
pub fn disconnect(store: &Store) -> Result<()> {
    let c = store.conn();
    // F-06: ghi de trang SQLite da xoa de `base_url`/`hook_id` cu khong con nam trong trang trong cua file.
    c.execute_batch("PRAGMA secure_delete=ON")?;
    c.execute_batch("BEGIN IMMEDIATE")?;
    let r: rusqlite::Result<()> = (|| {
        c.execute("DELETE FROM javis_sync_blocks", [])?;
        c.execute(
            "UPDATE settings SET javis_enabled=0, javis_base_url=NULL, javis_hook_id=NULL, javis_brain_label=NULL,
                    javis_interval_sec=15, javis_block_minutes=30, javis_send_title=1, javis_consent_version=NULL,
                    javis_consent_url_hash=NULL, javis_backfill_session_id=NULL, javis_backfill_total=0,
                    javis_backfill_done=0, javis_backfill_started_at=NULL WHERE settings_id = 1",
            [],
        )?;
        Ok(())
    })();
    match r {
        Ok(()) => c.execute_batch("COMMIT")?,
        Err(e) => {
            let _ = c.execute_batch("ROLLBACK");
            return Err(e.into());
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- hang doi

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub session_id: String,
    pub block_start: String,
    pub part: String,
    pub state: String,
    pub desired_hash: String,
    pub delivered_hash: String,
    pub gen: i64,
    pub first_seq: i64,
    pub last_seq: i64,
    pub line_count: i64,
    pub split_seqs: Vec<i64>,
    pub final_: bool,
    pub attempts: i64,
    pub next_try_at: Option<String>,
    pub last_error_code: Option<String>,
    pub last_http_status: Option<i64>,
    pub delivered_at: Option<String>,
}

fn row_from(r: &rusqlite::Row<'_>) -> rusqlite::Result<Row> {
    let splits: String = r.get("split_seqs")?;
    Ok(Row {
        session_id: r.get("session_id")?,
        block_start: r.get("block_start")?,
        part: r.get("part")?,
        state: r.get("state")?,
        desired_hash: r.get("desired_hash")?,
        delivered_hash: r.get("delivered_hash")?,
        gen: r.get("gen")?,
        first_seq: r.get("first_seq")?,
        last_seq: r.get("last_seq")?,
        line_count: r.get("line_count")?,
        split_seqs: serde_json::from_str(&splits).unwrap_or_default(),
        final_: r.get::<_, i64>("final")? != 0,
        attempts: r.get("attempts")?,
        next_try_at: r.get("next_try_at")?,
        last_error_code: r.get("last_error_code")?,
        last_http_status: r.get("last_http_status")?,
        delivered_at: r.get("delivered_at")?,
    })
}

pub fn list_rows(store: &Store, session_id: Option<&str>) -> Result<Vec<Row>> {
    let mut st = store.conn().prepare(
        "SELECT * FROM javis_sync_blocks WHERE (?1 IS NULL OR session_id = ?1) ORDER BY block_start, part, session_id",
    )?;
    let rows = st.query_map([session_id], row_from)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn get_row(store: &Store, p: &RenderedPart) -> Result<Option<Row>> {
    Ok(store
        .conn()
        .query_row(
            "SELECT * FROM javis_sync_blocks WHERE session_id=?1 AND block_start=?2 AND part=?3",
            params![p.session_id, p.block_start, p.part],
            row_from,
        )
        .optional()?)
}

fn splits_json(v: &[i64]) -> String {
    serde_json::to_string(v).unwrap_or_else(|_| "[]".into())
}

/// Dua khoi da dung vao hang doi: them hang moi, hoac dat lai bẩn khi bam doi (the he `gen` tang).
/// Tra `true` neu co thay doi.
fn upsert_part(store: &Store, p: &RenderedPart, now: i64, interval: i64) -> Result<bool> {
    let now_s = fmt_iso_utc(now);
    match get_row(store, p)? {
        None => {
            store.conn().execute(
                "INSERT INTO javis_sync_blocks (session_id, block_start, part, state, desired_hash, delivered_hash, gen, first_seq,
                    last_seq, line_count, split_seqs, final, attempts, next_try_at, updated_at)
                 VALUES (?1,?2,?3,'dirty',?4,'',1,?5,?6,?7,?8,?9,0,NULL,?10)",
                params![p.session_id, p.block_start, p.part, p.hash, p.first_seq, p.last_seq, p.line_count, splits_json(&p.split_seqs), p.final_ as i64, now_s],
            )?;
            Ok(true)
        }
        Some(r) if r.desired_hash == p.hash && r.final_ == p.final_ => Ok(false),
        Some(r) => {
            // Noi dung doi: the he moi. Hang da giao thanh "bẩn"; lan day tiep cach lan day truoc toi thieu `interval` giay
            // (khoi cuoi `final` day ngay).
            let was_delivered = r.state == "delivered";
            let next: Option<String> = if p.final_ {
                None
            } else if was_delivered {
                let last = r
                    .delivered_at
                    .as_deref()
                    .and_then(parse_iso_utc)
                    .unwrap_or(0);
                Some(fmt_iso_utc((last + interval).max(now)))
            } else {
                r.next_try_at.clone()
            };
            let state = if was_delivered {
                "dirty"
            } else {
                r.state.as_str()
            };
            let attempts = if was_delivered { 0 } else { r.attempts };
            store.conn().execute(
                "UPDATE javis_sync_blocks SET desired_hash=?4, gen=gen+1, first_seq=?5, last_seq=?6, line_count=?7, split_seqs=?8,
                        final=?9, state=?10, attempts=?11, next_try_at=?12, updated_at=?13
                 WHERE session_id=?1 AND block_start=?2 AND part=?3",
                params![p.session_id, p.block_start, p.part, p.hash, p.first_seq, p.last_seq, p.line_count, splits_json(&p.split_seqs), p.final_ as i64, state, attempts, next, now_s],
            )?;
            Ok(true)
        }
    }
}

/// Cat hang doi o 500 khoi chua giao: bo khoi cu nhat dang loi hoac cho mang. Tra so khoi bi bo.
fn enforce_cap(store: &Store) -> Result<usize> {
    let pending: i64 = store.conn().query_row(
        "SELECT count(*) FROM javis_sync_blocks WHERE state <> 'delivered'",
        [],
        |r| r.get(0),
    )?;
    if pending <= MAX_PENDING_BLOCKS {
        return Ok(0);
    }
    let n = store.conn().execute(
        "DELETE FROM javis_sync_blocks WHERE (session_id, block_start, part) IN (
            SELECT session_id, block_start, part FROM javis_sync_blocks WHERE state IN ('failed','waiting_network')
            ORDER BY block_start, part LIMIT ?1)",
        [pending - MAX_PENDING_BLOCKS],
    )?;
    Ok(n)
}

/// Khoi dang bay luc app tat dot ngot quay ve "bẩn" (AC-84.x): chay luc khoi dong.
pub fn reset_inflight(store: &Store) -> Result<usize> {
    Ok(store.conn().execute(
        "UPDATE javis_sync_blocks SET state='dirty', next_try_at=NULL WHERE state='inflight'",
        [],
    )?)
}

/// "Thu lai ngay": khoi loi / cho mang ve "bẩn", lan thu dem lai tu 0.
pub fn retry_now(store: &Store) -> Result<usize> {
    Ok(store.conn().execute(
        "UPDATE javis_sync_blocks SET state='dirty', attempts=0, next_try_at=NULL, last_error_code=NULL, last_http_status=NULL
         WHERE state IN ('failed','waiting_network') OR (state='dirty' AND next_try_at IS NOT NULL)",
        [],
    )?)
}

fn sessions_to_probe(store: &Store, active: &[String]) -> Result<Vec<String>> {
    let mut set: BTreeSet<String> = active.iter().cloned().collect();
    let mut st = store.conn().prepare(
        "SELECT DISTINCT b.session_id FROM javis_sync_blocks b JOIN sessions s USING (session_id)
         WHERE b.state <> 'delivered' OR (b.final = 0 AND s.ended_at IS NOT NULL)",
    )?;
    for r in st.query_map([], |r| r.get::<_, String>(0))? {
        set.insert(r?);
    }
    Ok(set.into_iter().collect())
}

fn existing_splits(store: &Store, session_id: &str) -> Result<HashMap<String, Vec<i64>>> {
    let mut m: HashMap<String, Vec<i64>> = HashMap::new();
    for r in list_rows(store, Some(session_id))? {
        if !r.split_seqs.is_empty() {
            m.entry(r.block_start).or_insert(r.split_seqs);
        }
    }
    Ok(m)
}

/// Mo day bu (AC-80.9): dung va xep MOI khoi tu dau phien dang chay toi gio. Ghi tien do k/n vao `settings`.
/// Chi phien dang chay (`ended_at` rong). Tra tong so khoi.
pub fn begin_backfill(
    store: &Store,
    session_id: &str,
    cfg: &RenderCfg,
    now: i64,
    interval: i64,
) -> Result<i64> {
    let sess = store
        .get_session(session_id)?
        .ok_or(FeatureError::NotFound("phien"))?;
    if sess.ended_at.is_some() {
        return Ok(0);
    }
    let parts = render_session(
        store,
        session_id,
        cfg,
        now,
        &existing_splits(store, session_id)?,
    )?;
    let c = store.conn();
    c.execute_batch("BEGIN IMMEDIATE")?;
    let r: Result<()> = (|| {
        for p in &parts {
            upsert_part(store, p, now, interval)?;
        }
        c.execute(
            "UPDATE settings SET javis_backfill_session_id=?1, javis_backfill_total=?2, javis_backfill_done=0,
                    javis_backfill_started_at=?3 WHERE settings_id = 1",
            params![session_id, parts.len() as i64, fmt_iso_utc(now)],
        )?;
        Ok(())
    })();
    match r {
        Ok(()) => c.execute_batch("COMMIT")?,
        Err(e) => {
            let _ = c.execute_batch("ROLLBACK");
            return Err(e);
        }
    }
    if parts.is_empty() {
        end_backfill(store)?;
    }
    Ok(parts.len() as i64)
}

fn end_backfill(store: &Store) -> Result<()> {
    store.conn().execute(
        "UPDATE settings SET javis_backfill_session_id=NULL, javis_backfill_total=0, javis_backfill_done=0,
                javis_backfill_started_at=NULL WHERE settings_id = 1",
        [],
    )?;
    Ok(())
}

fn update_backfill_progress(store: &Store, s: &JavisSettings) -> Result<()> {
    let Some(sid) = &s.backfill_session_id else {
        return Ok(());
    };
    let (total_rows, delivered): (i64, i64) = store.conn().query_row(
        "SELECT count(*), coalesce(sum(state='delivered'),0) FROM javis_sync_blocks WHERE session_id=?1",
        [sid],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    if delivered >= total_rows {
        return end_backfill(store);
    }
    let total = s.backfill_total.max(total_rows);
    store.conn().execute(
        "UPDATE settings SET javis_backfill_total=?1, javis_backfill_done=?2 WHERE settings_id = 1",
        params![total, delivered.min(total)],
    )?;
    Ok(())
}

// ---------------------------------------------------------------- tong ket trang thai

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusSummary {
    /// `off`, `idle`, `pushing`, `backfill`, `ok`, `waiting_network`, `error`.
    pub state: &'static str,
    pub pending: i64,
    pub failed: i64,
    pub waiting_network: i64,
    pub delivered: i64,
    pub last_delivered_at: Option<String>,
    pub last_error_code: Option<String>,
    pub backfill_done: i64,
    pub backfill_total: i64,
}

pub fn status_summary(store: &Store, auth_error: bool) -> Result<StatusSummary> {
    let s = load_settings(store)?;
    let c = store.conn();
    let count = |st: &str| -> Result<i64> {
        Ok(c.query_row(
            "SELECT count(*) FROM javis_sync_blocks WHERE state=?1",
            [st],
            |r| r.get(0),
        )?)
    };
    let (dirty, inflight, waiting, failed, delivered) = (
        count("dirty")?,
        count("inflight")?,
        count("waiting_network")?,
        count("failed")?,
        count("delivered")?,
    );
    let last_delivered_at: Option<String> =
        c.query_row("SELECT max(delivered_at) FROM javis_sync_blocks", [], |r| {
            r.get(0)
        })?;
    let last_error_code: Option<String> = c
        .query_row(
            "SELECT last_error_code FROM javis_sync_blocks WHERE last_error_code IS NOT NULL ORDER BY updated_at DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .optional()?;
    let state = if !s.enabled {
        "off"
    } else if auth_error || failed > 0 {
        "error"
    } else if s.backfill_session_id.is_some() {
        "backfill"
    } else if waiting > 0 {
        "waiting_network"
    } else if inflight > 0 || dirty > 0 {
        "pushing"
    } else if delivered > 0 {
        "ok"
    } else {
        "idle"
    };
    Ok(StatusSummary {
        state,
        pending: dirty + inflight,
        failed,
        waiting_network: waiting,
        delivered,
        last_delivered_at,
        last_error_code: if auth_error {
            Some("javis.unauthorized".into())
        } else {
            last_error_code
        },
        backfill_done: s.backfill_done,
        backfill_total: s.backfill_total,
    })
}

// ---------------------------------------------------------------- vong day

pub type LogFn = Arc<dyn Fn(&str, &[(&str, String)]) + Send + Sync>;

pub struct Deps<'a> {
    pub store: &'a Store,
    pub client: &'a dyn JavisClient,
    pub secrets: &'a dyn SecretStore,
    pub clock: &'a dyn Clock,
    pub log: &'a LogFn,
}

#[derive(Debug, Clone, Default)]
pub struct RoundOpts {
    /// Phien dang ghi (do pipeline cho biet) + phien vua dung can chot.
    pub active_sessions: Vec<String>,
    /// Cong tac "gui ten nguoi noi" (tai dung cong tac cua Drive).
    pub include_names: bool,
    /// None = mui gio may.
    pub utc_offset: Option<i64>,
    /// Co dung lai noi dung tu `caption_lines` va dua vao hang doi khong (moi `interval_sec` hoac khi duoc danh thuc).
    pub probe: bool,
    /// "Thu lai ngay" / token vua doi: dua khoi loi ve "bẩn" va bo co loi token.
    pub retry_now: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoundReport {
    pub enabled: bool,
    /// So yeu cau da gui (0 hoac 1).
    pub sent: usize,
    pub delivered: usize,
    /// Ma loi on dinh cua vong nay (khong phai than phan hoi).
    pub error_code: Option<String>,
    /// Den han tiep theo (giay Unix), de worker ngu dung luc.
    pub next_due_epoch: Option<i64>,
    /// Con khoi den han ngay sau vong nay (de worker khong ngu dai).
    pub more_due: bool,
    pub auth_error: bool,
    pub dropped: usize,
}

fn due_rows(store: &Store, now_s: &str) -> Result<Vec<Row>> {
    let mut st = store.conn().prepare(
        "SELECT * FROM javis_sync_blocks
         WHERE state IN ('dirty','waiting_network') AND (next_try_at IS NULL OR next_try_at <= ?1)
         ORDER BY block_start, part LIMIT 50",
    )?;
    let rows = st.query_map([now_s], row_from)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn next_due(store: &Store) -> Result<Option<i64>> {
    let v: Option<String> = store.conn().query_row(
        "SELECT min(coalesce(next_try_at, '0000')) FROM javis_sync_blocks WHERE state IN ('dirty','waiting_network')",
        [],
        |r| r.get(0),
    )?;
    Ok(v.map(|s| parse_iso_utc(&s).unwrap_or(0)))
}

fn last4(s: &str) -> String {
    let n = s.chars().count();
    s.chars().skip(n.saturating_sub(4)).collect()
}

/// Cau hinh dung noi dung tu cai dat da luu (worker va nut bat dung chung).
pub fn render_cfg_from(
    s: &JavisSettings,
    include_names: bool,
    utc_offset: Option<i64>,
) -> RenderCfg {
    RenderCfg {
        block_minutes: s.block_minutes,
        send_title: s.send_title,
        include_names,
        pt_pt: s.pt_pt,
        utc_offset,
    }
}

fn render_cfg(s: &JavisSettings, o: &RoundOpts) -> RenderCfg {
    render_cfg_from(s, o.include_names, o.utc_offset)
}

/// MOT vong: dung lai + dua vao hang doi (neu `probe`), roi gui toi da MOT yeu cau cho khoi den han cu nhat.
/// Cong tac tat: khong lam gi va KHONG doc token.
pub fn run_round(d: &Deps<'_>, o: &RoundOpts) -> Result<RoundReport> {
    let settings = load_settings(d.store)?;
    let mut rep = RoundReport {
        enabled: settings.enabled,
        ..Default::default()
    };
    if !settings.enabled {
        return Ok(rep);
    }
    let now = d.clock.now_epoch();
    let now_s = fmt_iso_utc(now);
    let (Some(base), Some(hook)) = (settings.base_url.clone(), settings.hook_id.clone()) else {
        rep.error_code = Some("javis.not_configured".into());
        return Ok(rep);
    };
    if o.retry_now {
        retry_now(d.store)?;
    }
    let mut cache: HashMap<String, Vec<RenderedPart>> = HashMap::new();
    let rcfg = render_cfg(&settings, o);
    if o.probe {
        for sid in sessions_to_probe(d.store, &o.active_sessions)? {
            let parts =
                match render_session(d.store, &sid, &rcfg, now, &existing_splits(d.store, &sid)?) {
                    Ok(p) => p,
                    Err(_) => continue, // phien bi xoa giua chung: hang bi cascade
                };
            let tx = d.store.conn().execute_batch("BEGIN IMMEDIATE");
            if tx.is_err() {
                continue;
            }
            // Chu co the vua Ngat ket noi giua luc dung noi dung: kiem lai trong giao dich ghi.
            let mut ok = load_settings(d.store).is_ok_and(|x| x.enabled);
            for p in &parts {
                if !ok || upsert_part(d.store, p, now, settings.interval_sec).is_err() {
                    ok = false;
                    break;
                }
            }
            let _ = d
                .store
                .conn()
                .execute_batch(if ok { "COMMIT" } else { "ROLLBACK" });
            cache.insert(sid, parts);
        }
        rep.dropped = enforce_cap(d.store)?;
        if rep.dropped > 0 {
            (d.log)(
                "javis.queue_overflow",
                &[("dropped", rep.dropped.to_string())],
            );
        }
    }

    let due = due_rows(d.store, &now_s)?;
    let Some(row) = due.first().cloned() else {
        update_backfill_progress(d.store, &settings)?;
        rep.next_due_epoch = next_due(d.store)?;
        return Ok(rep);
    };
    rep.more_due = due.len() > 1;

    // Dia chi duoc kiem o MOI lan gui: mang noi bo chi di khi chu da dong y (consent con hieu luc).
    let url = match endpoint_url(&base, &hook, settings.consent_valid()) {
        Ok(u) => u,
        Err(e) => {
            rep.error_code = Some(e.code().into());
            mark_failed(d.store, &row, e.code(), None, &now_s)?;
            return Ok(rep);
        }
    };
    let token = match d.secrets.get(SecretKind::JavisToken) {
        Ok(Some(t)) if !t.is_empty() => t,
        _ => {
            rep.error_code = Some("javis.no_token".into());
            rep.auth_error = true;
            return Ok(rep);
        }
    };

    // Noi dung moi nhat cua khoi nay.
    if !cache.contains_key(&row.session_id) {
        if let Ok(p) = render_session(
            d.store,
            &row.session_id,
            &rcfg,
            now,
            &existing_splits(d.store, &row.session_id)?,
        ) {
            cache.insert(row.session_id.clone(), p);
        }
    }
    let part = cache
        .get(&row.session_id)
        .and_then(|v| {
            v.iter()
                .find(|p| p.block_start == row.block_start && p.part == row.part)
        })
        .cloned();
    let Some(part) = part else {
        // Khoi khong con dong nao (vd dong bi xoa): bo hang.
        d.store.conn().execute(
            "DELETE FROM javis_sync_blocks WHERE session_id=?1 AND block_start=?2 AND part=?3",
            params![row.session_id, row.block_start, row.part],
        )?;
        rep.more_due = due.len() > 1;
        return Ok(rep);
    };
    let mut gen = row.gen;
    if part.hash != row.desired_hash || part.final_ != row.final_ {
        upsert_part(d.store, &part, now, 0)?;
        gen += 1;
    }
    if part.hash == row.delivered_hash {
        // Javis da co dung noi dung nay (vd noi dung quay lai ban da giao): khong gui lai.
        mark_delivered(d.store, &part, &now_s, None)?;
        rep.more_due = due.len() > 1;
        return Ok(rep);
    }
    let body = packet_body(&part);
    let key = idempotency_key(&part, gen);
    d.store.conn().execute(
        "UPDATE javis_sync_blocks SET state='inflight', updated_at=?4 WHERE session_id=?1 AND block_start=?2 AND part=?3",
        params![row.session_id, row.block_start, row.part, now_s],
    )?;
    let outcome = d.client.post(
        &token,
        &HttpRequest {
            url: &url,
            idem_key: Some(&key),
            body: &body,
        },
    );
    rep.sent = 1;
    let after = d.clock.now_epoch();
    let after_s = fmt_iso_utc(after);
    let fields = |code: &str| -> Vec<(&'static str, String)> {
        vec![
            ("code", code.to_string()),
            ("hook", last4(&hook)),
            ("part", part.part_no.to_string()),
        ]
    };
    match classify(&outcome) {
        Verdict::Delivered { status } => {
            mark_delivered(d.store, &part, &after_s, Some(status))?;
            rep.delivered = 1;
        }
        Verdict::Unauthorized { status } => {
            mark_failed(d.store, &row, "javis.unauthorized", Some(status), &after_s)?;
            rep.error_code = Some("javis.unauthorized".into());
            rep.auth_error = true;
            (d.log)("javis.unauthorized", &fields("javis.unauthorized"));
        }
        Verdict::TooLarge => {
            let code = split_after_413(d.store, &part, &after_s)?;
            rep.error_code = Some(code.into());
            (d.log)("javis.too_large", &fields(code));
        }
        Verdict::RateLimited { retry_after } => {
            let wait = retry_after.unwrap_or(60).clamp(1, 3600) as i64;
            schedule_retry(
                d.store,
                &row,
                "javis.rate_limited",
                Some(429),
                after,
                Some(wait),
                d.clock.rand_unit(),
            )?;
            rep.error_code = Some("javis.rate_limited".into());
            (d.log)("javis.rate_limited", &fields("javis.rate_limited"));
        }
        Verdict::Server { status } => {
            schedule_retry(
                d.store,
                &row,
                "javis.server_error",
                Some(status),
                after,
                None,
                d.clock.rand_unit(),
            )?;
            rep.error_code = Some("javis.server_error".into());
            (d.log)("javis.server_error", &fields("javis.server_error"));
        }
        Verdict::Rejected { status } => {
            mark_failed(d.store, &row, "javis.rejected", Some(status), &after_s)?;
            rep.error_code = Some("javis.rejected".into());
            (d.log)("javis.rejected", &fields("javis.rejected"));
        }
        Verdict::Offline => {
            d.store.conn().execute(
                "UPDATE javis_sync_blocks SET state='waiting_network', next_try_at=?4, last_error_code='javis.network', updated_at=?5
                 WHERE session_id=?1 AND block_start=?2 AND part=?3",
                params![row.session_id, row.block_start, row.part, fmt_iso_utc(after + NETWORK_RECHECK_SECS), after_s],
            )?;
            rep.error_code = Some("javis.network".into());
            (d.log)("javis.network", &fields("javis.network"));
        }
    }
    update_backfill_progress(d.store, &load_settings(d.store)?)?;
    rep.next_due_epoch = next_due(d.store)?;
    rep.more_due = !due_rows(d.store, &fmt_iso_utc(d.clock.now_epoch()))?.is_empty();
    Ok(rep)
}

fn mark_delivered(store: &Store, p: &RenderedPart, now_s: &str, status: Option<u16>) -> Result<()> {
    store.conn().execute(
        "UPDATE javis_sync_blocks SET state='delivered', desired_hash=?4, delivered_hash=?4, delivered_at=?5, attempts=0,
                next_try_at=NULL, last_error_code=NULL, last_http_status=?6, updated_at=?5
         WHERE session_id=?1 AND block_start=?2 AND part=?3",
        params![p.session_id, p.block_start, p.part, p.hash, now_s, status.map(i64::from)],
    )?;
    Ok(())
}

fn mark_failed(store: &Store, r: &Row, code: &str, status: Option<u16>, now_s: &str) -> Result<()> {
    store.conn().execute(
        "UPDATE javis_sync_blocks SET state='failed', last_error_code=?4, last_http_status=?5, next_try_at=NULL, updated_at=?6
         WHERE session_id=?1 AND block_start=?2 AND part=?3",
        params![r.session_id, r.block_start, r.part, code, status.map(i64::from), now_s],
    )?;
    Ok(())
}

/// Loi tam thoi: lan thu dem len; het `MAX_ATTEMPTS` thi "loi" (cho chu bam "Thu lai ngay").
fn schedule_retry(
    store: &Store,
    r: &Row,
    code: &str,
    status: Option<u16>,
    now: i64,
    fixed_wait: Option<i64>,
    unit: f64,
) -> Result<()> {
    let attempts = r.attempts + 1;
    let now_s = fmt_iso_utc(now);
    if attempts >= MAX_ATTEMPTS {
        store.conn().execute(
            "UPDATE javis_sync_blocks SET state='failed', attempts=?4, last_error_code=?5, last_http_status=?6, next_try_at=NULL, updated_at=?7
             WHERE session_id=?1 AND block_start=?2 AND part=?3",
            params![r.session_id, r.block_start, r.part, attempts, code, status.map(i64::from), now_s],
        )?;
        return Ok(());
    }
    let wait = fixed_wait.unwrap_or_else(|| backoff_secs(attempts, unit));
    store.conn().execute(
        "UPDATE javis_sync_blocks SET state='dirty', attempts=?4, last_error_code=?5, last_http_status=?6, next_try_at=?7, updated_at=?8
         WHERE session_id=?1 AND block_start=?2 AND part=?3",
        params![r.session_id, r.block_start, r.part, attempts, code, status.map(i64::from), fmt_iso_utc(now + wait), now_s],
    )?;
    Ok(())
}

/// 413: them moc tach o giua phan nay (toi da 3 phan). Het cho tach thi "loi" `javis.too_large`.
fn split_after_413(store: &Store, p: &RenderedPart, now_s: &str) -> Result<&'static str> {
    let seqs: Vec<i64> = {
        let mut st = store.conn().prepare("SELECT seq FROM caption_lines WHERE session_id=?1 AND seq BETWEEN ?2 AND ?3 ORDER BY seq")?;
        let v: Vec<i64> = st
            .query_map(params![p.session_id, p.first_seq, p.last_seq], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        v
    };
    let mut splits = p.split_seqs.clone();
    if splits.len() < 2 && seqs.len() >= 2 {
        splits.push(seqs[seqs.len() / 2]);
        splits.sort_unstable();
        store.conn().execute(
            "UPDATE javis_sync_blocks SET split_seqs=?3, state='dirty', attempts=0, next_try_at=NULL, last_error_code='javis.too_large',
                    last_http_status=413, updated_at=?4
             WHERE session_id=?1 AND block_start=?2",
            params![p.session_id, p.block_start, splits_json(&splits), now_s],
        )?;
        return Ok("javis.too_large");
    }
    store.conn().execute(
        "UPDATE javis_sync_blocks SET state='failed', last_error_code='javis.too_large', last_http_status=413, next_try_at=NULL, updated_at=?4
         WHERE session_id=?1 AND block_start=?2 AND part=?3",
        params![p.session_id, p.block_start, p.part, now_s],
    )?;
    Ok("javis.too_large")
}

// ---------------------------------------------------------------- thu ket noi

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestResult {
    pub ok: bool,
    /// `javis.ok`, `javis.unauthorized`, `javis.hook_not_found`, `javis.network`, `javis.server_error`, `javis.url_invalid`...
    pub code: &'static str,
}

/// Goi thu (khong ghi gi len Javis): goi `ping` khong co `schema` nen hook loai bo; chi can biet dia chi va token co duoc nhan.
/// 401/403 = token sai; 404 = khong thay hook; 2xx hoac 400/422 (hook nhan nhung loc bo goi thu) = ket noi duoc.
pub fn test_connection(
    client: &dyn JavisClient,
    token: &SecretValue,
    base_url: &str,
    hook_id: &str,
    lan_confirmed: bool,
) -> TestResult {
    let url = match endpoint_url(base_url, hook_id, lan_confirmed) {
        Ok(u) => u,
        Err(e) => {
            return TestResult {
                ok: false,
                code: e.code(),
            }
        }
    };
    let body = "{\"ping\":true}";
    match client.post(
        token,
        &HttpRequest {
            url: &url,
            idem_key: None,
            body,
        },
    ) {
        HttpOutcome::Network(_) => TestResult {
            ok: false,
            code: "javis.network",
        },
        HttpOutcome::Status { code, .. } => match code {
            200..=299 | 400 | 422 => TestResult {
                ok: true,
                code: "javis.ok",
            },
            401 | 403 => TestResult {
                ok: false,
                code: "javis.unauthorized",
            },
            404 => TestResult {
                ok: false,
                code: "javis.hook_not_found",
            },
            429 => TestResult {
                ok: true,
                code: "javis.ok",
            },
            500..=599 => TestResult {
                ok: false,
                code: "javis.server_error",
            },
            _ => TestResult {
                ok: false,
                code: "javis.rejected",
            },
        },
    }
}

// ---------------------------------------------------------------- thread nen

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wake {
    /// Cong tac bat, dia chi doi, dung phien: xu ly som.
    Poke,
    /// "Thu lai ngay".
    RetryNow,
    Stop,
}

struct Shared {
    flags: Mutex<(bool, bool, bool)>, // (poke, retry_now, stop)
    cv: Condvar,
}

pub struct WorkerHandle {
    shared: Arc<Shared>,
    join: Mutex<Option<std::thread::JoinHandle<()>>>,
}

impl WorkerHandle {
    pub fn wake(&self, w: Wake) {
        let mut f = self.shared.flags.lock().unwrap_or_else(|e| e.into_inner());
        match w {
            Wake::Poke => f.0 = true,
            Wake::RetryNow => {
                f.0 = true;
                f.1 = true;
            }
            Wake::Stop => f.2 = true,
        }
        self.shared.cv.notify_all();
    }
    /// Dung thread va cho no ket thuc (dung trong test va khi thoat app).
    pub fn shutdown(&self) {
        self.wake(Wake::Stop);
        if let Some(j) = self.join.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = j.join();
        }
    }
}

pub struct WorkerConfig {
    pub db_path: PathBuf,
    pub client: Arc<dyn JavisClient>,
    pub secrets: Arc<dyn SecretStore>,
    pub clock: Arc<dyn Clock>,
    pub log: LogFn,
    /// Phien dang ghi (do pipeline cho biet); goi moi vong.
    pub active_sessions: Arc<dyn Fn() -> Vec<String> + Send + Sync>,
    pub include_names: Arc<AtomicBool>,
    /// Goi sau moi vong khi trang thai doi (day su kien `javis://status` ve giao dien; khong kem token/dia chi/noi dung).
    pub on_status: Arc<dyn Fn(&StatusSummary) + Send + Sync>,
    /// None = mui gio may. Test dat co dinh.
    pub utc_offset: Option<i64>,
    /// Cho toi da giay nay khi khong co viec (thuc som khi duoc danh thuc).
    pub idle_secs: u64,
    /// Thread cho nay sau khi panic (30 giay o ban that; test dat nho).
    pub panic_restart_secs: u64,
}

/// Khoi dong thread `javis-sync`. Panic duoc bat, ghi `javis.worker_panic`, thread chay lai sau `panic_restart_secs`.
pub fn spawn_worker(cfg: WorkerConfig) -> Result<WorkerHandle> {
    let shared = Arc::new(Shared {
        flags: Mutex::new((true, false, false)),
        cv: Condvar::new(),
    });
    let sh = shared.clone();
    let join = std::thread::Builder::new()
        .name("javis-sync".into())
        .spawn(move || worker_main(cfg, sh))
        .map_err(FeatureError::Io)?;
    Ok(WorkerHandle {
        shared,
        join: Mutex::new(Some(join)),
    })
}
/// Lay co danh thuc va xoa poke/retry (stop giu nguyen). Neu chua co co nao thi doi toi `secs` giay.
fn take_wake(sh: &Shared, wait_secs: Option<u64>) -> (bool, bool, bool) {
    let mut g = sh.flags.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(secs) = wait_secs {
        if !(g.0 || g.2) {
            let (ng, _) = sh
                .cv
                .wait_timeout(g, Duration::from_secs(secs.max(1)))
                .unwrap_or_else(|e| e.into_inner());
            g = ng;
        }
    }
    let out = *g;
    g.0 = false;
    g.1 = false;
    out
}

fn worker_main(cfg: WorkerConfig, sh: Arc<Shared>) {
    loop {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| worker_loop(&cfg, &sh)));
        match r {
            Ok(()) => return,
            Err(_) => {
                (cfg.log)("javis.worker_panic", &[]);
                // Cho `panic_restart_secs` roi chay lai; Stop cat ngang.
                let g = sh.flags.lock().unwrap_or_else(|e| e.into_inner());
                if g.2 {
                    return;
                }
                let (g, _) = sh
                    .cv
                    .wait_timeout(g, Duration::from_secs(cfg.panic_restart_secs.max(1)))
                    .unwrap_or_else(|e| e.into_inner());
                if g.2 {
                    return;
                }
            }
        }
    }
}

fn worker_loop(cfg: &WorkerConfig, sh: &Shared) {
    let store = match Store::open(&cfg.db_path) {
        Ok(s) => s,
        Err(_) => {
            (cfg.log)("javis.storage", &[]);
            let g = sh.flags.lock().unwrap_or_else(|e| e.into_inner());
            let _ = sh.cv.wait_timeout(g, Duration::from_secs(30));
            return;
        }
    };
    let _ = reset_inflight(&store);
    let mut last_probe: i64 = i64::MIN;
    let mut auth_blocked = false;
    let mut last_status: Option<StatusSummary> = None;
    let mut wait: u64 = 0; // vong dau chay ngay
    loop {
        let (poke, retry, stop) = take_wake(sh, if wait == 0 { None } else { Some(wait) });
        let settings = load_settings(&store).ok();
        let enabled = settings.as_ref().is_some_and(|s| s.enabled);
        let interval = settings
            .as_ref()
            .map(|s| s.interval_sec)
            .unwrap_or(15)
            .max(1);
        let now = cfg.clock.now_epoch();
        if poke || retry {
            // Danh thuc (bat cong tac, doi dia chi, Dung phien, Thu lai): token moi co the da duoc nhap.
            auth_blocked = false;
        }
        let probe = poke || retry || stop || now.saturating_sub(last_probe) >= interval;
        wait = cfg.idle_secs.max(1);
        if enabled && !auth_blocked {
            let opts = RoundOpts {
                active_sessions: (cfg.active_sessions)(),
                include_names: cfg.include_names.load(Ordering::Relaxed),
                utc_offset: cfg.utc_offset,
                probe,
                retry_now: retry,
            };
            let deps = Deps {
                store: &store,
                client: cfg.client.as_ref(),
                secrets: cfg.secrets.as_ref(),
                clock: cfg.clock.as_ref(),
                log: &cfg.log,
            };
            match run_round(&deps, &opts) {
                Ok(rep) => {
                    if probe {
                        last_probe = now;
                    }
                    if rep.auth_error {
                        auth_blocked = true;
                    }
                    wait = if rep.more_due {
                        MIN_GAP_SECS
                    } else {
                        let until = rep
                            .next_due_epoch
                            .map(|t| (t - cfg.clock.now_epoch()).max(1) as u64);
                        until
                            .map_or(interval as u64, |u| u.min(interval as u64))
                            .min(cfg.idle_secs.max(1))
                    };
                }
                Err(_) => {
                    (cfg.log)("javis.storage", &[]);
                    wait = 30;
                }
            }
        }
        if let Ok(sum) = status_summary(&store, auth_blocked) {
            if last_status.as_ref() != Some(&sum) {
                (cfg.on_status)(&sum);
                last_status = Some(sum);
            }
        }
        if stop {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rlt_secrets::InMemorySecretStore;
    use rlt_store::{NewCaptionLine, NewSession, NewSessionSpeaker};
    use std::collections::{HashSet, VecDeque};

    const CANARY: &str = "TOKEN-CANARY-7f3a9c1e5b2d4086";
    const SID: &str = "11111111-2222-4333-8444-555555555555";
    const START: &str = "2099-01-01T10:00:00Z";
    const OFF: i64 = 7200;

    struct FixedClock(Mutex<i64>);
    impl FixedClock {
        fn at(offset_from_start: i64) -> Self {
            Self(Mutex::new(
                parse_iso_utc(START).unwrap() + offset_from_start,
            ))
        }
        fn advance(&self, s: i64) {
            *self.0.lock().unwrap() += s;
        }
    }
    impl Clock for FixedClock {
        fn now_epoch(&self) -> i64 {
            *self.0.lock().unwrap()
        }
    }

    #[derive(Clone, Debug)]
    struct Call {
        url: String,
        key: Option<String>,
        body: String,
    }

    /// May chu Javis gia: chap nhan token dung, nho khoa chong trung 7 ngay, ghi de file theo duong dan hook dung.
    struct Fake {
        token: String,
        script: Mutex<VecDeque<HttpOutcome>>,
        calls: Mutex<Vec<Call>>,
        files: Mutex<BTreeMap<String, String>>,
        keys: Mutex<HashSet<String>>,
        panic_on_call: AtomicBool,
        delay_ms: Mutex<u64>,
    }
    impl Fake {
        fn new() -> Arc<Self> {
            Arc::new(Self {
                token: CANARY.into(),
                script: Mutex::new(VecDeque::new()),
                calls: Mutex::new(vec![]),
                files: Mutex::new(BTreeMap::new()),
                keys: Mutex::new(HashSet::new()),
                panic_on_call: AtomicBool::new(false),
                delay_ms: Mutex::new(0),
            })
        }
        fn script(&self, o: HttpOutcome) {
            self.script.lock().unwrap().push_back(o);
        }
        fn st(code: u16) -> HttpOutcome {
            HttpOutcome::Status {
                code,
                retry_after: None,
            }
        }
        fn n_calls(&self) -> usize {
            self.calls.lock().unwrap().len()
        }
        fn all_src_lines(&self) -> Vec<String> {
            self.files
                .lock()
                .unwrap()
                .values()
                .flat_map(|c| {
                    c.lines()
                        .filter(|l| l.starts_with("SRC: "))
                        .map(String::from)
                        .collect::<Vec<_>>()
                })
                .collect()
        }
    }
    impl JavisClient for Fake {
        fn post(&self, token: &SecretValue, req: &HttpRequest<'_>) -> HttpOutcome {
            let d = *self.delay_ms.lock().unwrap();
            if d > 0 {
                std::thread::sleep(Duration::from_millis(d));
            }
            if self.panic_on_call.load(Ordering::SeqCst) {
                panic!("fake panic");
            }
            self.calls.lock().unwrap().push(Call {
                url: req.url.to_string(),
                key: req.idem_key.map(String::from),
                body: req.body.to_string(),
            });
            if let Some(o) = self.script.lock().unwrap().pop_front() {
                return o;
            }
            if token.expose() != self.token {
                return Self::st(401);
            }
            let v: serde_json::Value = serde_json::from_str(req.body).unwrap();
            if v.get("schema").is_none() {
                return Self::st(400);
            }
            let g = |k: &str| v[k].as_str().unwrap().to_string();
            for k in ["y", "mo", "d", "hm", "sid", "part"] {
                assert!(
                    g(k).chars().all(|c| c.is_ascii_digit()),
                    "truong {k} phai chi la so"
                );
            }
            assert!(v.get("path").is_none(), "app khong duoc gui path");
            assert!(req.body.len() < 256 * 1024);
            let path = format!(
                "{}-{}-{}/{}-{}-{}",
                g("y"),
                g("mo"),
                g("d"),
                g("hm"),
                g("sid"),
                g("part")
            );
            let fresh = self
                .keys
                .lock()
                .unwrap()
                .insert(req.idem_key.unwrap_or("").to_string());
            if fresh {
                self.files.lock().unwrap().insert(path, g("content"));
                Self::st(202)
            } else {
                // S8: cung khoa nhung than khac van bi bo im lang.
                Self::st(200)
            }
        }
    }

    fn logger() -> (LogFn, Arc<Mutex<Vec<String>>>) {
        let lines = Arc::new(Mutex::new(Vec::<String>::new()));
        let l2 = lines.clone();
        let f: LogFn = Arc::new(move |ev: &str, kv: &[(&str, String)]| {
            let mut s = ev.to_string();
            for (k, v) in kv {
                s.push_str(&format!(" {k}={v}"));
            }
            l2.lock().unwrap().push(s);
        });
        (f, lines)
    }

    fn secrets_with_token() -> Arc<InMemorySecretStore> {
        let s = Arc::new(InMemorySecretStore::new());
        s.set(
            SecretKind::JavisToken,
            &SecretValue::new(CANARY.to_string()),
        )
        .unwrap();
        s
    }

    fn new_store() -> Store {
        let st = Store::open_in_memory().unwrap();
        st.create_session(&NewSession::new(SID, "Hop thu nghiem", START, "pt-PT"))
            .unwrap();
        st
    }

    fn add_line(st: &Store, seq: i64, off_s: i64, text: &str, tr: Option<&str>) {
        st.insert_caption_line(&NewCaptionLine::speech(
            SID,
            seq,
            "system",
            off_s * 1000,
            "en",
            text,
            tr,
            "pt-PT",
        ))
        .unwrap();
    }

    fn enable(st: &Store) {
        save_config(
            st,
            &ConfigInput {
                base_url: Some("https://javis.test/hooks/wh_abc123".into()),
                brain_label: Some("EMBA".into()),
                ..Default::default()
            },
        )
        .unwrap();
        accept_consent(st).unwrap();
        save_config(
            st,
            &ConfigInput {
                enabled: Some(true),
                ..Default::default()
            },
        )
        .unwrap();
    }

    fn opts(probe: bool) -> RoundOpts {
        RoundOpts {
            active_sessions: vec![SID.to_string()],
            utc_offset: Some(OFF),
            probe,
            ..Default::default()
        }
    }

    fn round(
        st: &Store,
        fake: &Arc<Fake>,
        sec: &Arc<InMemorySecretStore>,
        clk: &FixedClock,
        log: &LogFn,
        o: &RoundOpts,
    ) -> RoundReport {
        let deps = Deps {
            store: st,
            client: fake.as_ref(),
            secrets: sec.as_ref(),
            clock: clk,
            log,
        };
        run_round(&deps, o).unwrap()
    }

    /// Chay den khi het khoi den han (toi da 60 vong).
    fn pump_all(
        st: &Store,
        fake: &Arc<Fake>,
        sec: &Arc<InMemorySecretStore>,
        clk: &FixedClock,
        log: &LogFn,
    ) -> usize {
        let mut sent = 0;
        for i in 0..60 {
            let r = round(st, fake, sec, clk, log, &opts(i == 0));
            sent += r.sent;
            if r.sent == 0 {
                break;
            }
        }
        sent
    }

    fn fill_session(st: &Store) {
        add_line(st, 1, 0, "cau so 1", Some("frase 1"));
        add_line(st, 2, 60, "cau so 2", Some("frase 2"));
        add_line(st, 3, 40 * 60, "cau so 3", None);
        add_line(st, 4, 70 * 60, "cau so 4", Some("frase 4"));
    }

    #[test]
    fn time_helpers_roundtrip() {
        let e = parse_iso_utc("2099-01-01T10:00:00Z").unwrap();
        assert_eq!(fmt_iso_utc(e), "2099-01-01T10:00:00Z");
        assert_eq!(fmt_iso_local(e, 7200), "2099-01-01T12:00:00+02:00");
        assert_eq!(fmt_iso_local(e, -12600), "2099-01-01T06:30:00-03:30");
        assert_eq!(
            parse_iso_utc("2024-02-29T23:59:59Z")
                .map(fmt_iso_utc)
                .as_deref(),
            Some("2024-02-29T23:59:59Z")
        );
        assert!(parse_iso_utc("rac").is_none());
    }

    #[test]
    fn render_follows_hook_doc_no_status_line() {
        let st = new_store();
        fill_session(&st);
        let cfg = RenderCfg {
            utc_offset: Some(OFF),
            pt_pt: true,
            ..Default::default()
        };
        let now = parse_iso_utc(START).unwrap() + 5 * 60;
        let parts = render_session(&st, SID, &cfg, now, &HashMap::new()).unwrap();
        assert_eq!(parts.len(), 3, "3 khoi: 12:00, 12:30, 13:00");
        let p = &parts[0];
        assert_eq!(
            (p.y.as_str(), p.mo.as_str(), p.d.as_str(), p.hm.as_str()),
            ("2099", "01", "01", "1200")
        );
        assert_eq!(p.sid, parse_iso_utc(START).unwrap().to_string());
        assert_eq!(p.part_no, 1);
        assert!(!p.final_);
        assert!(p
            .content
            .starts_with("---\ntype: source\nsource_kind: live-translate\n"));
        assert!(
            !p.content.contains("\nstatus:"),
            "Q-J1: khong co dong status"
        );
        assert!(!p.content.contains("pushed_at"));
        for needle in [
            &format!("session_id: {SID}\n") as &str,
            "session_title: \"Hop thu nghiem\"\n",
            "block_start: 2099-01-01T12:00:00+02:00\n",
            "block_end: 2099-01-01T12:30:00+02:00\n",
            "timezone: \"+02:00\"\n",
            "languages_source: [en]\n",
            "language_target: pt-PT\n",
            "first_seq: 1\nlast_seq: 2\nlines: 2\n",
            "speaker_labels: neutral\n",
            "final: false\n---\n",
            "# Hop thu nghiem, 2099-01-01 12:00 - 12:30 (+02:00)\n",
            "[12:00:00] Sistema (en -> pt-PT)\nSRC: cau so 1\nTGT: frase 1\n",
            "[12:01:00] Sistema (en -> pt-PT)\nSRC: cau so 2\nTGT: frase 2\n",
        ] {
            assert!(
                p.content.contains(needle),
                "thieu {needle:?} trong\n{}",
                p.content
            );
        }
        assert!(parts[1].content.contains("TGT: (não traduzido)"));
        assert_eq!(parts[1].hm, "1230");
        assert_eq!(parts[2].hm, "1300");
        // khoi 12:00 chi `final` khi da qua 12:30 local; now = 12:05 nen chua
        assert!(!parts[0].final_);
        let later = render_session(
            &st,
            SID,
            &cfg,
            parse_iso_utc(START).unwrap() + 31 * 60,
            &HashMap::new(),
        )
        .unwrap();
        assert!(later[0].final_ && !later[1].final_);
        assert_ne!(parts[0].hash, later[0].hash, "final doi => hash doi");
    }

    #[test]
    fn title_hidden_and_speaker_names_follow_switch() {
        let st = new_store();
        st.insert_session_speaker(&NewSessionSpeaker {
            session_id: SID.into(),
            speaker_key: "mix:0:1".into(),
            stream_tag: "mix".into(),
            stream_epoch: 0,
            soniox_label: "1".into(),
            ordinal: 1,
        })
        .unwrap();
        st.rename_session_speaker(SID, "mix:0:1", Some("Ana Silva"))
            .unwrap();
        st.insert_caption_line(&{
            let mut l =
                NewCaptionLine::speech(SID, 1, "system", 0, "en", "hello", Some("ola"), "pt-PT");
            l.speaker_key = Some("mix:0:1".into());
            l
        })
        .unwrap();
        let now = parse_iso_utc(START).unwrap();
        let neutral = render_session(
            &st,
            SID,
            &RenderCfg {
                utc_offset: Some(OFF),
                send_title: false,
                ..Default::default()
            },
            now,
            &HashMap::new(),
        )
        .unwrap();
        assert!(neutral[0]
            .content
            .contains("session_title: \"Phien 111111\"\n"));
        assert!(neutral[0].content.contains("Speaker 1 (en -> pt-PT)"));
        assert!(neutral[0].content.contains("speaker_labels: neutral"));
        assert!(!neutral[0].content.contains("Ana Silva"));
        let named = render_session(
            &st,
            SID,
            &RenderCfg {
                utc_offset: Some(OFF),
                include_names: true,
                ..Default::default()
            },
            now,
            &HashMap::new(),
        )
        .unwrap();
        assert!(named[0].content.contains("Ana Silva (en -> pt-PT)"));
        assert!(named[0].content.contains("speaker_labels: named"));
    }

    #[test]
    fn gap_line_is_rendered() {
        let st = new_store();
        add_line(&st, 1, 0, "mot", Some("um"));
        let mut gap = NewCaptionLine::speech(SID, 2, "system", 10_000, "en", "", None, "pt-PT");
        gap.line_type = "gap".into();
        gap.end_offset_ms = Some(28_000);
        gap.source_lang = None;
        gap.source_text = None;
        gap.target_lang = None;
        st.insert_caption_line(&gap).unwrap();
        let p = render_session(
            &st,
            SID,
            &RenderCfg {
                utc_offset: Some(OFF),
                ..Default::default()
            },
            parse_iso_utc(START).unwrap(),
            &HashMap::new(),
        )
        .unwrap();
        assert!(
            p[0].content
                .contains("[12:00:10] (connection lost, 00:00:18)\n"),
            "{}",
            p[0].content
        );
    }

    #[test]
    fn big_block_is_split_into_parts_without_losing_or_duplicating_lines() {
        let st = new_store();
        let long = "x".repeat(900);
        for i in 1..=300 {
            add_line(
                &st,
                i,
                i / 2,
                &format!("cau {i} {long}"),
                Some(&format!("frase {i} {long}")),
            );
        }
        let now = parse_iso_utc(START).unwrap() + 3600;
        let parts = render_session(
            &st,
            SID,
            &RenderCfg {
                utc_offset: Some(OFF),
                ..Default::default()
            },
            now,
            &HashMap::new(),
        )
        .unwrap();
        let block: Vec<&RenderedPart> = parts
            .iter()
            .filter(|p| p.block_start.contains("T12:00:00"))
            .collect();
        assert!(
            block.len() >= 2 && block.len() <= 3,
            "so phan = {}",
            block.len()
        );
        let mut seen = HashSet::new();
        let mut total = 0;
        for (i, p) in block.iter().enumerate() {
            assert_eq!(p.part, PART_SUFFIX[i]);
            assert!(
                build_body(p).len() <= SPLIT_LIMIT_BYTES,
                "phan {i} qua lon: {}",
                build_body(p).len()
            );
            assert!(p
                .content
                .contains(&format!("part: {}\nparts: {}\n", i + 1, block.len())));
            for l in p.content.lines().filter(|l| l.starts_with("SRC: ")) {
                assert!(seen.insert(l.to_string()), "dong lap giua cac phan");
                total += 1;
            }
        }
        assert_eq!(total, 300);
        // moc tach on dinh khi ket qua duoc dua lai
        let splits: HashMap<String, Vec<i64>> = block
            .iter()
            .map(|p| (p.block_start.clone(), p.split_seqs.clone()))
            .collect();
        let again = render_session(
            &st,
            SID,
            &RenderCfg {
                utc_offset: Some(OFF),
                ..Default::default()
            },
            now,
            &splits,
        )
        .unwrap();
        assert_eq!(
            parts.iter().map(|p| p.hash.clone()).collect::<Vec<_>>(),
            again.iter().map(|p| p.hash.clone()).collect::<Vec<_>>()
        );
    }

    #[test]
    fn endpoint_loopback_la_ip_that_khong_phai_tien_to_chuoi() {
        // F-1: chi 127.0.0.0/8, ::1 va `localhost` moi duoc http khi chua xac nhan LAN.
        for ok in [
            "http://localhost:7777",
            "http://LOCALHOST",
            "http://127.0.0.1",
            "http://127.0.0.1:7777/",
            "http://127.255.255.254:80",
            "http://[::1]:7777",
        ] {
            assert!(endpoint_url(ok, "wh_abc", false).is_ok(), "{ok}");
        }
        for bad in [
            "http://127.evil.com",
            "http://127.evil.example.com:7777",
            "http://127.0.0.1.evil.com",
            "http://localhost.evil.com",
            "http://0x7f.1",
            "http://0x7f.0.0.1",
            "http://127.1",
            "http://2130706433",
            "http://017700000001",
            "http://[::2]",
            "http://10.evil.com",
            "http://192.168.1.20.evil.com",
        ] {
            assert_eq!(
                endpoint_url(bad, "wh_abc", false),
                Err(EndpointError::Insecure),
                "{bad}"
            );
            // Xac nhan LAN khong mo cua cho cac dia chi gia loopback.
            assert!(endpoint_url(bad, "wh_abc", true).is_err(), "{bad} (lan)");
        }
        // Dia chi co thong tin dang nhap: host that la evil.com, bi tu choi du la http hay https.
        for bad in [
            "http://127.0.0.1@evil.com",
            "http://127.0.0.1:80@evil.com",
            "https://127.0.0.1@evil.com",
            "http://localhost@evil.com",
        ] {
            assert_eq!(
                endpoint_url(bad, "wh_abc", true),
                Err(EndpointError::Url),
                "{bad}"
            );
        }
    }

    #[test]
    fn endpoint_lan_chi_khi_da_xac_nhan() {
        for lan in [
            "http://10.0.0.5:7777",
            "http://172.16.0.1",
            "http://172.31.255.1",
            "http://192.168.1.20:7777",
            "http://169.254.1.1",
            "http://mayban.local:7777",
        ] {
            assert_eq!(
                endpoint_url(lan, "wh_abc", false),
                Err(EndpointError::Insecure),
                "{lan}"
            );
            assert!(endpoint_url(lan, "wh_abc", true).is_ok(), "{lan}");
        }
        for not_lan in ["http://172.32.0.1", "http://172.15.0.1", "http://192.169.1.1", "http://11.0.0.1"] {
            assert_eq!(
                endpoint_url(not_lan, "wh_abc", true),
                Err(EndpointError::Insecure),
                "{not_lan}"
            );
        }
        // https luon hop le, khong can xac nhan.
        assert!(endpoint_url("https://127.evil.com", "wh_abc", false).is_ok());
    }

    #[test]
    fn endpoint_rules() {
        assert!(endpoint_url("https://javis.test", "wh_abc", false).is_ok());
        assert_eq!(
            endpoint_url("http://javis.test", "wh_abc", true),
            Err(EndpointError::Insecure)
        );
        assert_eq!(
            endpoint_url("http://203.0.113.5", "wh_abc", true),
            Err(EndpointError::Insecure)
        );
        assert_eq!(
            endpoint_url("http://192.168.1.20:7777", "wh_abc", false),
            Err(EndpointError::Insecure)
        );
        assert!(endpoint_url("http://192.168.1.20:7777", "wh_abc", true).is_ok());
        assert_eq!(
            endpoint_url("http://localhost:7777", "wh_abc", false).unwrap(),
            "http://localhost:7777/hooks/wh_abc"
        );
        assert_eq!(
            endpoint_url("http://127.0.0.1:7777/", "wh_abc", false).unwrap(),
            "http://127.0.0.1:7777/hooks/wh_abc"
        );
        assert_eq!(
            endpoint_url("ftp://x", "wh_abc", true),
            Err(EndpointError::Url)
        );
        assert_eq!(
            endpoint_url("https://u:p@javis.test", "wh_abc", true),
            Err(EndpointError::Url)
        );
        assert_eq!(
            endpoint_url("https://javis.test", "wh/../x", true),
            Err(EndpointError::Hook)
        );
        assert_eq!(
            endpoint_url("https://javis.test", "", true),
            Err(EndpointError::Hook)
        );
        assert_eq!(
            split_hook_url("https://javis.test/hooks/wh_abc/"),
            ("https://javis.test".to_string(), Some("wh_abc".to_string()))
        );
        assert_eq!(split_hook_url("https://javis.test").1, None);
    }

    #[test]
    fn classify_and_backoff() {
        assert_eq!(classify(&Fake::st(202)), Verdict::Delivered { status: 202 });
        assert_eq!(classify(&Fake::st(200)), Verdict::Delivered { status: 200 });
        assert_eq!(
            classify(&Fake::st(401)),
            Verdict::Unauthorized { status: 401 }
        );
        assert_eq!(classify(&Fake::st(413)), Verdict::TooLarge);
        assert_eq!(classify(&Fake::st(503)), Verdict::Server { status: 503 });
        assert_eq!(classify(&Fake::st(404)), Verdict::Rejected { status: 404 });
        assert_eq!(classify(&Fake::st(302)), Verdict::Rejected { status: 302 });
        assert_eq!(
            classify(&HttpOutcome::Network(NetKind::Timeout)),
            Verdict::Offline
        );
        assert_eq!(
            classify(&HttpOutcome::Status {
                code: 429,
                retry_after: Some(7)
            }),
            Verdict::RateLimited {
                retry_after: Some(7)
            }
        );
        let b: Vec<i64> = (1..=6).map(|a| backoff_secs(a, 0.5)).collect();
        assert_eq!(b, vec![5, 15, 30, 60, 120, 120]);
        assert_eq!(backoff_secs(2, 0.0), 12);
        assert_eq!(backoff_secs(2, 1.0), 18);
    }

    #[test]
    fn happy_path_delivers_each_block_once_and_second_round_is_quiet() {
        let st = new_store();
        fill_session(&st);
        enable(&st);
        let (log, _) = logger();
        let (fake, sec, clk) = (Fake::new(), secrets_with_token(), FixedClock::at(2 * 3600));
        assert_eq!(pump_all(&st, &fake, &sec, &clk, &log), 3);
        assert_eq!(fake.n_calls(), 3);
        let rows = list_rows(&st, Some(SID)).unwrap();
        assert!(rows.iter().all(|r| r.state == "delivered"
            && r.delivered_hash == r.desired_hash
            && r.delivered_at.is_some()));
        // vong tiep theo khong co gi thay doi: khong gui gi
        clk.advance(20);
        assert_eq!(pump_all(&st, &fake, &sec, &clk, &log), 0);
        assert_eq!(fake.n_calls(), 3);
        assert_eq!(fake.all_src_lines().len(), 4);
        // url dung dang
        assert!(fake
            .calls
            .lock()
            .unwrap()
            .iter()
            .all(|c| c.url == "https://javis.test/hooks/wh_abc123"));
    }

    #[test]
    fn new_line_in_delivered_block_resends_with_new_key_and_no_duplicate_lines() {
        let st = new_store();
        add_line(&st, 1, 0, "cau so 1", Some("frase 1"));
        enable(&st);
        let (log, _) = logger();
        let (fake, sec, clk) = (Fake::new(), secrets_with_token(), FixedClock::at(300));
        assert_eq!(pump_all(&st, &fake, &sec, &clk, &log), 1);
        add_line(&st, 2, 100, "cau so 2", Some("frase 2"));
        // chua den han 15 giay ke tu lan day truoc
        clk.advance(5);
        assert_eq!(pump_all(&st, &fake, &sec, &clk, &log), 0);
        clk.advance(15);
        assert_eq!(pump_all(&st, &fake, &sec, &clk, &log), 1);
        let calls = fake.calls.lock().unwrap().clone();
        assert_eq!(calls.len(), 2);
        assert_ne!(calls[0].key, calls[1].key, "noi dung doi => khoa doi (S8)");
        let k0 = calls[0].key.clone().unwrap();
        assert!(
            k0.starts_with(&format!("{SID}:2099-01-01T12:00:00+02:00:1:false:1:")),
            "{k0}"
        );
        let k1 = calls[1].key.clone().unwrap();
        assert!(k1.contains(":false:2:"), "the he tang: {k1}");
        // file tren Javis ghi de, khong lap dong
        assert_eq!(
            fake.all_src_lines(),
            vec!["SRC: cau so 1".to_string(), "SRC: cau so 2".to_string()]
        );
    }

    #[test]
    fn duplicate_200_counts_as_delivered_and_retry_after_crash_does_not_duplicate() {
        let st = new_store();
        add_line(&st, 1, 0, "cau so 1", Some("frase 1"));
        enable(&st);
        let (log, _) = logger();
        let (fake, sec, clk) = (Fake::new(), secrets_with_token(), FixedClock::at(300));
        assert_eq!(pump_all(&st, &fake, &sec, &clk, &log), 1);
        // gia lap app tat giua chung: hang dang bay + chua ghi nhan da giao
        st.conn().execute("UPDATE javis_sync_blocks SET state='inflight', delivered_hash='', delivered_at=NULL", []).unwrap();
        assert_eq!(reset_inflight(&st).unwrap(), 1);
        assert_eq!(list_rows(&st, None).unwrap()[0].state, "dirty");
        clk.advance(1);
        assert_eq!(pump_all(&st, &fake, &sec, &clk, &log), 1);
        let r = &list_rows(&st, None).unwrap()[0];
        assert_eq!(
            (r.state.as_str(), r.last_http_status),
            ("delivered", Some(200))
        );
        assert_eq!(fake.files.lock().unwrap().len(), 1);
        assert_eq!(fake.all_src_lines().len(), 1);
    }

    #[test]
    fn unauthorized_stops_without_retry_until_retry_now() {
        let st = new_store();
        add_line(&st, 1, 0, "a", Some("b"));
        enable(&st);
        let (log, _) = logger();
        let (fake, sec, clk) = (Fake::new(), secrets_with_token(), FixedClock::at(300));
        fake.script(Fake::st(401));
        let r = round(&st, &fake, &sec, &clk, &log, &opts(true));
        assert!(r.auth_error);
        assert_eq!(r.error_code.as_deref(), Some("javis.unauthorized"));
        let row = &list_rows(&st, None).unwrap()[0];
        assert_eq!(
            (row.state.as_str(), row.attempts, row.last_http_status),
            ("failed", 0, Some(401))
        );
        clk.advance(600);
        assert_eq!(
            round(&st, &fake, &sec, &clk, &log, &opts(true)).sent,
            0,
            "401 khong tu thu lai"
        );
        let sum = status_summary(&st, true).unwrap();
        assert_eq!(sum.state, "error");
        assert_eq!(sum.last_error_code.as_deref(), Some("javis.unauthorized"));
        let r = round(
            &st,
            &fake,
            &sec,
            &clk,
            &log,
            &RoundOpts {
                retry_now: true,
                ..opts(true)
            },
        );
        assert_eq!(r.delivered, 1);
        assert_eq!(list_rows(&st, None).unwrap()[0].state, "delivered");
    }

    #[test]
    fn rate_limit_uses_retry_after_then_succeeds() {
        let st = new_store();
        add_line(&st, 1, 0, "a", Some("b"));
        enable(&st);
        let (log, _) = logger();
        let (fake, sec, clk) = (Fake::new(), secrets_with_token(), FixedClock::at(300));
        fake.script(HttpOutcome::Status {
            code: 429,
            retry_after: Some(42),
        });
        let t0 = clk.now_epoch();
        let r = round(&st, &fake, &sec, &clk, &log, &opts(true));
        assert_eq!(r.error_code.as_deref(), Some("javis.rate_limited"));
        let row = &list_rows(&st, None).unwrap()[0];
        assert_eq!(row.attempts, 1);
        assert_eq!(
            parse_iso_utc(row.next_try_at.as_deref().unwrap()).unwrap(),
            t0 + 42
        );
        clk.advance(41);
        assert_eq!(round(&st, &fake, &sec, &clk, &log, &opts(true)).sent, 0);
        clk.advance(1);
        assert_eq!(
            round(&st, &fake, &sec, &clk, &log, &opts(true)).delivered,
            1
        );
    }

    #[test]
    fn server_errors_back_off_then_fail_after_six_attempts_and_retry_now_recovers() {
        let st = new_store();
        add_line(&st, 1, 0, "a", Some("b"));
        enable(&st);
        let (log, _) = logger();
        let (fake, sec, clk) = (Fake::new(), secrets_with_token(), FixedClock::at(300));
        for _ in 0..6 {
            fake.script(Fake::st(503));
        }
        let mut waits = vec![];
        for _ in 0..6 {
            let t = clk.now_epoch();
            let r = round(&st, &fake, &sec, &clk, &log, &opts(true));
            assert_eq!(r.sent, 1);
            let row = list_rows(&st, None).unwrap().remove(0);
            if row.state == "failed" {
                break;
            }
            let nt = parse_iso_utc(row.next_try_at.as_deref().unwrap()).unwrap();
            waits.push(nt - t);
            clk.advance(nt - t);
        }
        // do rung +-20% quanh 5/15/30/60/120 (SystemClock that); o day FixedClock co rand 0.5 => dung moc
        assert_eq!(waits, vec![5, 15, 30, 60, 120]);
        let row = &list_rows(&st, None).unwrap()[0];
        assert_eq!(
            (
                row.state.as_str(),
                row.attempts,
                row.last_error_code.as_deref()
            ),
            ("failed", 6, Some("javis.server_error"))
        );
        clk.advance(3600);
        assert_eq!(
            round(&st, &fake, &sec, &clk, &log, &opts(true)).sent,
            0,
            "het luot thu thi doi bam Thu lai ngay"
        );
        assert_eq!(status_summary(&st, false).unwrap().state, "error");
        let r = round(
            &st,
            &fake,
            &sec,
            &clk,
            &log,
            &RoundOpts {
                retry_now: true,
                ..opts(true)
            },
        );
        assert_eq!(r.delivered, 1);
        assert_eq!(fake.n_calls(), 7);
    }

    #[test]
    fn network_loss_waits_without_counting_attempts() {
        let st = new_store();
        add_line(&st, 1, 0, "a", Some("b"));
        enable(&st);
        let (log, _) = logger();
        let (fake, sec, clk) = (Fake::new(), secrets_with_token(), FixedClock::at(300));
        for _ in 0..10 {
            fake.script(HttpOutcome::Network(NetKind::Connect));
        }
        for _ in 0..8 {
            let r = round(&st, &fake, &sec, &clk, &log, &opts(true));
            assert_eq!(r.error_code.as_deref(), Some("javis.network"));
            clk.advance(NETWORK_RECHECK_SECS);
        }
        let row = &list_rows(&st, None).unwrap()[0];
        assert_eq!((row.state.as_str(), row.attempts), ("waiting_network", 0));
        assert_eq!(status_summary(&st, false).unwrap().state, "waiting_network");
        // mang tro lai
        for _ in 0..2 {
            round(&st, &fake, &sec, &clk, &log, &opts(true));
            clk.advance(NETWORK_RECHECK_SECS);
        }
        let r = round(&st, &fake, &sec, &clk, &log, &opts(true));
        let _ = r;
        assert_eq!(list_rows(&st, None).unwrap()[0].state, "delivered");
        assert_eq!(fake.files.lock().unwrap().len(), 1);
    }

    #[test]
    fn too_large_413_splits_and_resends() {
        let st = new_store();
        for i in 1..=10 {
            add_line(&st, i, i, &format!("cau {i}"), Some(&format!("frase {i}")));
        }
        enable(&st);
        let (log, _) = logger();
        let (fake, sec, clk) = (Fake::new(), secrets_with_token(), FixedClock::at(300));
        fake.script(Fake::st(413));
        let r = round(&st, &fake, &sec, &clk, &log, &opts(true));
        assert_eq!(r.error_code.as_deref(), Some("javis.too_large"));
        assert_eq!(pump_all(&st, &fake, &sec, &clk, &log), 2, "phan 1 + phan 2");
        let files = fake.files.lock().unwrap().clone();
        assert_eq!(files.len(), 2);
        assert_eq!(fake.all_src_lines().len(), 10);
        let uniq: HashSet<String> = fake.all_src_lines().into_iter().collect();
        assert_eq!(uniq.len(), 10);
    }

    #[test]
    fn disabled_toggle_does_nothing_and_never_reads_the_token() {
        struct Boom;
        impl SecretStore for Boom {
            fn set(
                &self,
                _: SecretKind,
                _: &SecretValue,
            ) -> std::result::Result<(), rlt_secrets::SecretError> {
                panic!("khong duoc ghi token")
            }
            fn get(
                &self,
                _: SecretKind,
            ) -> std::result::Result<Option<SecretValue>, rlt_secrets::SecretError> {
                panic!("cong tac tat: khong duoc doc token")
            }
            fn delete(&self, _: SecretKind) -> std::result::Result<(), rlt_secrets::SecretError> {
                Ok(())
            }
        }
        let st = new_store();
        add_line(&st, 1, 0, "a", Some("b"));
        let fake = Fake::new();
        let (log, _) = logger();
        let clk = FixedClock::at(300);
        let deps = Deps {
            store: &st,
            client: fake.as_ref(),
            secrets: &Boom,
            clock: &clk,
            log: &log,
        };
        let r = run_round(&deps, &opts(true)).unwrap();
        assert!(!r.enabled);
        assert_eq!(fake.n_calls(), 0);
        assert!(
            list_rows(&st, None).unwrap().is_empty(),
            "tat => khong dua gi vao hang doi"
        );
        assert!(!load_settings(&st).unwrap().enabled, "mac dinh tat");
        assert_eq!(status_summary(&st, false).unwrap().state, "off");
    }

    #[test]
    fn backfill_pushes_recorded_part_of_running_session_and_tracks_progress() {
        let st = Store::open_in_memory().unwrap();
        // phien da ket thuc khac: khong backfill phien cu
        let old = "99999999-2222-4333-8444-555555555555";
        st.create_session(&NewSession::new(old, "Cu", "2098-01-01T10:00:00Z", "pt-PT"))
            .unwrap();
        st.insert_caption_line(&NewCaptionLine::speech(
            old,
            1,
            "system",
            0,
            "en",
            "cu",
            Some("velho"),
            "pt-PT",
        ))
        .unwrap();
        st.finish_session(old, "stopped", "2098-01-01T11:00:00Z", 3_600_000)
            .unwrap();
        st.create_session(&NewSession::new(SID, "Hop thu nghiem", START, "pt-PT"))
            .unwrap();
        fill_session(&st);
        enable(&st);
        let (log, _) = logger();
        let (fake, sec, clk) = (Fake::new(), secrets_with_token(), FixedClock::at(2 * 3600));
        let cfg = RenderCfg {
            utc_offset: Some(OFF),
            ..Default::default()
        };
        let total = begin_backfill(&st, SID, &cfg, clk.now_epoch(), 15).unwrap();
        assert_eq!(total, 3);
        let s = load_settings(&st).unwrap();
        assert_eq!(
            (
                s.backfill_session_id.as_deref(),
                s.backfill_total,
                s.backfill_done
            ),
            (Some(SID), 3, 0)
        );
        assert_eq!(status_summary(&st, false).unwrap().state, "backfill");
        let r = round(
            &st,
            &fake,
            &sec,
            &clk,
            &log,
            &RoundOpts {
                probe: false,
                ..opts(false)
            },
        );
        assert_eq!(r.sent, 1);
        let s = load_settings(&st).unwrap();
        assert_eq!(s.backfill_done, 1);
        for _ in 0..5 {
            round(
                &st,
                &fake,
                &sec,
                &clk,
                &log,
                &RoundOpts {
                    probe: false,
                    ..opts(false)
                },
            );
        }
        let s = load_settings(&st).unwrap();
        assert!(
            s.backfill_session_id.is_none(),
            "xong day bu thi xoa trang thai"
        );
        assert_eq!(fake.files.lock().unwrap().len(), 3);
        assert_eq!(fake.all_src_lines().len(), 4);
        assert!(
            !fake.all_src_lines().iter().any(|l| l.contains("cu")),
            "khong gui phien cu"
        );
        // phien da ket thuc: backfill tra 0
        assert_eq!(
            begin_backfill(&st, old, &cfg, clk.now_epoch(), 15).unwrap(),
            0
        );
    }

    #[test]
    fn stopping_the_session_sends_final_block_immediately() {
        let st = new_store();
        add_line(&st, 1, 0, "a", Some("b"));
        enable(&st);
        let (log, _) = logger();
        let (fake, sec, clk) = (Fake::new(), secrets_with_token(), FixedClock::at(300));
        pump_all(&st, &fake, &sec, &clk, &log);
        add_line(&st, 2, 120, "c", Some("d"));
        st.finish_session(SID, "stopped", "2099-01-01T10:06:00Z", 360_000)
            .unwrap();
        clk.advance(1); // chua den 15 giay, nhung `final` day ngay
        assert_eq!(pump_all(&st, &fake, &sec, &clk, &log), 1);
        let k = fake
            .calls
            .lock()
            .unwrap()
            .last()
            .unwrap()
            .key
            .clone()
            .unwrap();
        assert!(k.contains(":true:"), "{k}");
        assert!(fake
            .files
            .lock()
            .unwrap()
            .values()
            .next()
            .unwrap()
            .contains("final: true"));
    }

    #[test]
    fn save_config_rules_consent_and_destination_change() {
        let st = new_store();
        let s0 = load_settings(&st).unwrap();
        assert!(!s0.enabled);
        assert_eq!(
            (s0.interval_sec, s0.block_minutes, s0.send_title),
            (15, 30, true)
        );
        // chua cau hinh: khong bat duoc
        assert_eq!(
            save_config(
                &st,
                &ConfigInput {
                    enabled: Some(true),
                    ..Default::default()
                }
            )
            .unwrap_err(),
            "javis.not_configured"
        );
        save_config(
            &st,
            &ConfigInput {
                base_url: Some("https://javis.test/hooks/wh_abc123".into()),
                ..Default::default()
            },
        )
        .unwrap();
        let s = load_settings(&st).unwrap();
        assert_eq!(
            (s.base_url.as_deref(), s.hook_id.as_deref()),
            (Some("https://javis.test"), Some("wh_abc123"))
        );
        // chua dong y: khong bat duoc
        assert_eq!(
            save_config(
                &st,
                &ConfigInput {
                    enabled: Some(true),
                    ..Default::default()
                }
            )
            .unwrap_err(),
            "javis.consent_required"
        );
        accept_consent(&st).unwrap();
        let o = save_config(
            &st,
            &ConfigInput {
                enabled: Some(true),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(o.turned_on && o.settings.enabled && o.settings.consent_valid());
        // doi ma hook => xoa dong y va tat
        let o = save_config(
            &st,
            &ConfigInput {
                hook_id: Some("wh_other".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(o.consent_cleared && !o.settings.enabled && !o.settings.consent_valid());
        // gia tri ngoai khoang
        assert_eq!(
            save_config(
                &st,
                &ConfigInput {
                    interval_sec: Some(2),
                    ..Default::default()
                }
            )
            .unwrap_err(),
            "javis.interval_invalid"
        );
        assert_eq!(
            save_config(
                &st,
                &ConfigInput {
                    block_minutes: Some(25),
                    ..Default::default()
                }
            )
            .unwrap_err(),
            "javis.block_invalid"
        );
        assert_eq!(
            save_config(
                &st,
                &ConfigInput {
                    base_url: Some("not a url".into()),
                    ..Default::default()
                }
            )
            .unwrap_err(),
            "javis.url_invalid"
        );
        assert_eq!(
            save_config(
                &st,
                &ConfigInput {
                    base_url: Some("http://example.com".into()),
                    hook_id: Some("wh_x".into()),
                    ..Default::default()
                }
            )
            .unwrap_err(),
            "javis.insecure_url"
        );
    }

    #[test]
    fn disconnect_deletes_queue_and_javis_settings() {
        let st = new_store();
        fill_session(&st);
        enable(&st);
        let (log, _) = logger();
        let (fake, sec, clk) = (Fake::new(), secrets_with_token(), FixedClock::at(2 * 3600));
        pump_all(&st, &fake, &sec, &clk, &log);
        assert!(!list_rows(&st, None).unwrap().is_empty());
        disconnect(&st).unwrap();
        assert!(list_rows(&st, None).unwrap().is_empty());
        let sd: i64 = st.conn().query_row("PRAGMA secure_delete", [], |r| r.get(0)).unwrap();
        assert_eq!(sd, 1, "F-06: trang da xoa phai bi ghi de");
        let s = load_settings(&st).unwrap();
        assert_eq!(
            s,
            JavisSettings {
                interval_sec: 15,
                block_minutes: 30,
                send_title: true,
                pt_pt: true,
                ..JavisSettings::default()
            }
        );
    }

    #[test]
    fn queue_cap_drops_oldest_failed_blocks() {
        let st = new_store();
        add_line(&st, 1, 0, "a", Some("b"));
        for i in 0..505 {
            st.conn()
                .execute(
                    "INSERT INTO javis_sync_blocks (session_id, block_start, part, state, desired_hash, delivered_hash, gen, first_seq, last_seq, line_count, final, attempts, last_error_code, updated_at)
                     VALUES (?1, ?2, '', 'failed', ?3, '', 1, 1, 1, 1, 1, 6, 'javis.server_error', '2099-01-01T00:00:00Z')",
                    params![SID, format!("2098-01-01T00:00:00+00:00#{i}"), "a".repeat(64)],
                )
                .unwrap();
        }
        assert_eq!(enforce_cap(&st).unwrap(), 5);
        let n: i64 = st
            .conn()
            .query_row("SELECT count(*) FROM javis_sync_blocks", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 500);
    }

    fn all_db_text(st: &Store) -> String {
        let mut out = String::new();
        let tables: Vec<String> = {
            let mut s = st
                .conn()
                .prepare("SELECT name FROM sqlite_master WHERE type='table'")
                .unwrap();
            let v: Vec<String> = s
                .query_map([], |r| r.get(0))
                .unwrap()
                .map(|x| x.unwrap())
                .collect();
            v
        };
        for t in tables {
            if t.starts_with("sqlite_") || t.contains("fts") {
                continue;
            }
            let mut s = st
                .conn()
                .prepare(&format!("SELECT * FROM \"{t}\""))
                .unwrap();
            let n = s.column_count();
            let mut rows = s.query([]).unwrap();
            while let Some(r) = rows.next().unwrap() {
                for i in 0..n {
                    if let Ok(v) = r.get::<_, rusqlite::types::Value>(i) {
                        out.push_str(&format!("{v:?}|"));
                    }
                }
            }
        }
        out
    }

    #[test]
    fn token_canary_never_leaks_over_a_full_cycle() {
        let st = new_store();
        fill_session(&st);
        enable(&st);
        let (log, lines) = logger();
        let (fake, sec, clk) = (Fake::new(), secrets_with_token(), FixedClock::at(2 * 3600));
        let mut reports = String::new();
        // thanh cong, 401, 5xx, het gio (mang), 429
        for o in [
            Fake::st(401),
            Fake::st(503),
            HttpOutcome::Network(NetKind::Timeout),
            HttpOutcome::Status {
                code: 429,
                retry_after: Some(2),
            },
            Fake::st(404),
        ] {
            fake.script(o);
            let r = round(&st, &fake, &sec, &clk, &log, &opts(true));
            reports.push_str(&format!("{r:?}"));
            clk.advance(200);
        }
        let _ = round(
            &st,
            &fake,
            &sec,
            &clk,
            &log,
            &RoundOpts {
                retry_now: true,
                ..opts(true)
            },
        );
        pump_all(&st, &fake, &sec, &clk, &log);
        reports.push_str(&format!(
            "{:?}{:?}",
            status_summary(&st, false).unwrap(),
            load_settings(&st).unwrap()
        ));
        let logs = lines.lock().unwrap().join("\n");
        assert!(!logs.is_empty());
        assert!(
            !logs.contains(CANARY) && !logs.contains("CANARY"),
            "log ro token: {logs}"
        );
        assert!(!all_db_text(&st).contains("CANARY"), "SQLite ro token");
        assert!(!reports.contains("CANARY"));
        assert!(
            !format!("{:?}", sec.get(SecretKind::JavisToken).unwrap()).contains("CANARY"),
            "Debug cua SecretValue phai che"
        );
        // noi dung gui len khong chua token; ma hook chi lo 4 ky tu cuoi trong log
        assert!(fake
            .calls
            .lock()
            .unwrap()
            .iter()
            .all(|c| !c.body.contains("CANARY")));
        assert!(
            !logs.contains("wh_abc123") && logs.contains("hook=c123"),
            "{logs}"
        );
        assert!(
            !logs.contains("javis.test"),
            "log khong chua dia chi: {logs}"
        );
        assert!(!logs.contains("cau so"), "log khong chua noi dung");
    }

    #[test]
    fn test_connection_maps_codes_and_never_writes() {
        let fake = Fake::new();
        let tok = SecretValue::new(CANARY.to_string());
        let r = test_connection(
            fake.as_ref(),
            &tok,
            "https://javis.test",
            "wh_abc123",
            false,
        );
        assert_eq!(
            r,
            TestResult {
                ok: true,
                code: "javis.ok"
            },
            "400 cho goi ping khong co schema = hook nhan va loc"
        );
        assert!(fake.files.lock().unwrap().is_empty());
        assert!(fake.calls.lock().unwrap()[0].key.is_none());
        for (code, ok, c) in [
            (401, false, "javis.unauthorized"),
            (404, false, "javis.hook_not_found"),
            (503, false, "javis.server_error"),
            (202, true, "javis.ok"),
        ] {
            fake.script(Fake::st(code));
            assert_eq!(
                test_connection(
                    fake.as_ref(),
                    &tok,
                    "https://javis.test",
                    "wh_abc123",
                    false
                ),
                TestResult { ok, code: c }
            );
        }
        fake.script(HttpOutcome::Network(NetKind::Other));
        assert_eq!(
            test_connection(
                fake.as_ref(),
                &tok,
                "https://javis.test",
                "wh_abc123",
                false
            )
            .code,
            "javis.network"
        );
        assert_eq!(
            test_connection(
                fake.as_ref(),
                &tok,
                "http://example.com",
                "wh_abc123",
                false
            )
            .code,
            "javis.insecure_url"
        );
    }

    // ---------- thread that ----------

    fn tmp_db(tag: &str) -> PathBuf {
        let n = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("rlt-javis-{tag}-{}-{n}.db", std::process::id()))
    }

    fn wait_for(mut f: impl FnMut() -> bool) -> bool {
        for _ in 0..200 {
            if f() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        false
    }

    fn worker_cfg(
        path: &std::path::Path,
        fake: &Arc<Fake>,
        sec: &Arc<InMemorySecretStore>,
        log: &LogFn,
        clock: Arc<dyn Clock>,
    ) -> WorkerConfig {
        WorkerConfig {
            db_path: path.to_path_buf(),
            client: fake.clone(),
            secrets: sec.clone(),
            clock,
            log: log.clone(),
            active_sessions: Arc::new(|| vec![SID.to_string()]),
            include_names: Arc::new(AtomicBool::new(false)),
            on_status: Arc::new(|_| {}),
            utc_offset: Some(OFF),
            idle_secs: 1,
            panic_restart_secs: 1,
        }
    }

    #[test]
    fn worker_thread_delivers_wakes_on_stop_and_does_not_block_the_pipeline() {
        let path = tmp_db("w");
        let st = Store::open(&path).unwrap();
        st.create_session(&NewSession::new(SID, "Hop", START, "pt-PT"))
            .unwrap();
        add_line(&st, 1, 0, "cau so 1", Some("frase 1"));
        enable(&st);
        let (fake, sec) = (Fake::new(), secrets_with_token());
        *fake.delay_ms.lock().unwrap() = 400; // mot lan goi mang cham
        let (log, _) = logger();
        let statuses = Arc::new(Mutex::new(Vec::<&'static str>::new()));
        let s2 = statuses.clone();
        let mut cfg = worker_cfg(&path, &fake, &sec, &log, Arc::new(FixedClock::at(300)));
        cfg.on_status = Arc::new(move |s| s2.lock().unwrap().push(s.state));
        let h = spawn_worker(cfg).unwrap();
        // trong luc worker dang cho phan hoi cham, pipeline (ket noi chinh) ghi them dong: phai nhanh (AC-80.7 <= 50 ms)
        assert!(wait_for(|| fake.n_calls() == 1), "worker phai bat dau gui");
        let t = std::time::Instant::now();
        add_line(&st, 2, 5, "cau so 2", Some("frase 2"));
        let took = t.elapsed();
        assert!(
            took < Duration::from_millis(50),
            "pipeline bi chan {took:?}"
        );
        assert!(wait_for(|| list_rows(&st, None)
            .unwrap()
            .first()
            .is_some_and(|r| r.state == "delivered")));
        // dung phien -> danh thuc -> day khoi `final` som
        *fake.delay_ms.lock().unwrap() = 0;
        st.finish_session(SID, "stopped", "2099-01-01T10:06:00Z", 360_000)
            .unwrap();
        h.wake(Wake::Stop);
        h.shutdown();
        let row = list_rows(&st, None).unwrap().remove(0);
        assert!(row.final_ && row.state == "delivered", "{row:?}");
        assert_eq!(fake.all_src_lines().len(), 2);
        assert!(statuses
            .lock()
            .unwrap()
            .iter()
            .any(|s| *s == "ok" || *s == "pushing"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn worker_survives_a_panic_logs_it_and_recovers() {
        let path = tmp_db("p");
        let st = Store::open(&path).unwrap();
        st.create_session(&NewSession::new(SID, "Hop", START, "pt-PT"))
            .unwrap();
        add_line(&st, 1, 0, "cau so 1", Some("frase 1"));
        enable(&st);
        let (fake, sec) = (Fake::new(), secrets_with_token());
        fake.panic_on_call.store(true, Ordering::SeqCst);
        let (log, lines) = logger();
        let h = spawn_worker(worker_cfg(
            &path,
            &fake,
            &sec,
            &log,
            Arc::new(FixedClock::at(300)),
        ))
        .unwrap();
        assert!(wait_for(|| lines
            .lock()
            .unwrap()
            .iter()
            .any(|l| l.starts_with("javis.worker_panic"))));
        fake.panic_on_call.store(false, Ordering::SeqCst);
        assert!(
            wait_for(|| list_rows(&st, None)
                .unwrap()
                .first()
                .is_some_and(|r| r.state == "delivered")),
            "sau panic phai tu chay lai (inflight duoc dua ve dirty)"
        );
        h.shutdown();
        let logs = lines.lock().unwrap().join("\n");
        assert!(!logs.contains("CANARY") && !logs.contains("fake panic"));
        assert!(!all_db_text(&st).contains("CANARY"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn save_config_default_input_is_a_noop_and_keeps_toggle_off() {
        let st = new_store();
        let before = load_settings(&st).unwrap();
        assert!(!before.enabled, "cong tac mac dinh phai TAT");
        let out = save_config(&st, &ConfigInput::default()).unwrap();
        assert!(!out.turned_on && !out.consent_cleared);
        assert_eq!(out.settings, before);
        assert_eq!(load_settings(&st).unwrap(), before);
    }
}
