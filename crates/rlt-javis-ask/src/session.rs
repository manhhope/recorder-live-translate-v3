//! Khoa phien, danh dau phien va ghep cap phien (ADR-25 D5). Ham thuan: khong goi mang.
//! Muc tieu rieng tu: chi giu MOT id phien da ghep; moi phien khac cua nguoi dung bi bo ngay khi phan tich.

use serde_json::Value;

pub const KEY_LEN: usize = 8;
const ALPHABET: &[u8; 36] = b"abcdefghijklmnopqrstuvwxyz0123456789";
/// Cho phep lech dong ho giua may nguoi dung va may Javis (D5 diem 3).
pub const CLOCK_SKEW_MS: i64 = 5_000;

/// `session_key`: 8 ky tu a-z0-9, lay mau loai bo (khong lech) tu nguon ngau nhien he dieu hanh.
pub fn new_session_key() -> String {
    let mut out = String::with_capacity(KEY_LEN);
    let mut buf = [0u8; 32];
    while out.len() < KEY_LEN {
        getrandom::fill(&mut buf).expect("os rng");
        for b in buf {
            // 252 = 36 * 7: bo gia tri >= 252 de khong lech.
            if b < 252 && out.len() < KEY_LEN {
                out.push(ALPHABET[(b % 36) as usize] as char);
            }
        }
    }
    out
}

pub fn is_valid_session_key(key: &str) -> bool {
    key.len() == KEY_LEN
        && key
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

/// Id phien dang hex 32 ky tu (dung trong duong `/sessions/{id}`).
pub fn is_session_id_hex(s: &str) -> bool {
    s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Gia tri gui trong truong `session` cua form: `rlt-<key>`.
pub fn wire_session(key: &str) -> String {
    format!("rlt-{key}")
}

/// Gia tri may chu tra ve trong `response.session`: `cli:rlt-<key>`.
pub fn server_session(key: &str) -> String {
    format!("cli:rlt-{key}")
}

/// Dau danh dau dau tin nhan dau tien cua moi cuoc tro chuyen.
pub fn marker(key: &str) -> String {
    format!("[rlt-{key}]")
}

/// `response.session` co dung la phien cua cuoc tro chuyen nay khong (loc theo khoa, D5 diem 5).
pub fn response_session_matches(session: Option<&str>, key: &str) -> bool {
    session.is_some_and(|s| s == server_session(key))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRow {
    pub id: String,
    pub channel: String,
    pub text: String,
    pub created_ms: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pairing {
    Paired(String),
    NotFound,
    Ambiguous,
}

fn str_of<'a>(v: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter().find_map(|k| v.get(*k).and_then(Value::as_str))
}

/// "2026-12-06T05:39:00.123+02:00" hoac "...Z" thanh mili giay Unix; so thi chap nhan giay hoac mili giay.
pub fn parse_time_ms(v: &Value) -> Option<i64> {
    if let Some(n) = v.as_f64() {
        if !n.is_finite() || n <= 0.0 {
            return None;
        }
        return Some(if n < 100_000_000_000.0 {
            (n * 1000.0) as i64
        } else {
            n as i64
        });
    }
    let s = v.as_str()?.trim();
    let b = s.as_bytes();
    if b.len() < 19
        || b[4] != b'-'
        || b[7] != b'-'
        || !(b[10] == b'T' || b[10] == b' ')
        || b[13] != b':'
        || b[16] != b':'
    {
        return None;
    }
    let num = |a: usize, z: usize| s.get(a..z)?.parse::<i64>().ok();
    let (y, mo, d, h, mi, se) = (
        num(0, 4)?,
        num(5, 7)?,
        num(8, 10)?,
        num(11, 13)?,
        num(14, 16)?,
        num(17, 19)?,
    );
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || se > 60 {
        return None;
    }
    let mut rest = &s[19..];
    let mut ms = 0i64;
    if let Some(r) = rest.strip_prefix('.') {
        let digits: String = r.chars().take_while(char::is_ascii_digit).collect();
        if digits.is_empty() {
            return None;
        }
        let three: String = digits.chars().chain("000".chars()).take(3).collect();
        ms = three.parse().ok()?;
        rest = &r[digits.len()..];
    }
    let offset_min = match rest {
        "" | "Z" | "z" => 0,
        r if (r.starts_with('+') || r.starts_with('-'))
            && r.len() >= 6
            && r.as_bytes()[3] == b':' =>
        {
            let sign = if r.starts_with('-') { -1 } else { 1 };
            let oh: i64 = r.get(1..3)?.parse().ok()?;
            let om: i64 = r.get(4..6)?.parse().ok()?;
            sign * (oh * 60 + om)
        }
        _ => return None,
    };
    // Ngay dan (thuat toan Howard Hinnant).
    let (yy, mm) = if mo <= 2 {
        (y - 1, mo + 9)
    } else {
        (y, mo - 3)
    };
    let era = yy.div_euclid(400);
    let yoe = yy - era * 400;
    let doy = (153 * mm + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(((days * 24 + h) * 60 + mi - offset_min) * 60_000 + se * 1000 + ms)
}

/// Doc danh sach phien tu bat ky dang pho bien: mang goc, hoac doi tuong co `sessions`/`results`/`items`.
/// Chi giu cac truong can cho ghep cap; bo moi truong khac (rieng tu).
pub fn parse_sessions(body: &str) -> Vec<SessionRow> {
    let Ok(v) = serde_json::from_str::<Value>(body) else {
        return Vec::new();
    };
    let arr = match &v {
        Value::Array(a) => a.as_slice(),
        Value::Object(_) => ["sessions", "results", "items", "data"]
            .iter()
            .find_map(|k| v.get(*k).and_then(Value::as_array))
            .map_or(&[][..], Vec::as_slice),
        _ => &[],
    };
    arr.iter()
        .filter_map(|it| {
            let id = str_of(it, &["id", "session_id"])?.to_string();
            let channel = str_of(it, &["channel", "source"]).unwrap_or("").to_string();
            // Tieu de va doan xem truoc deu co the chua dau danh dau.
            let text = [
                str_of(it, &["title", "name"]),
                str_of(it, &["preview", "last_message", "first_message"]),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join("\n");
            let created_ms = ["created_at", "created", "started_at", "updated_at"]
                .iter()
                .find_map(|k| it.get(*k))
                .and_then(parse_time_ms);
            Some(SessionRow {
                id,
                channel,
                text,
                created_ms,
            })
        })
        .collect()
}

fn channel_ok(channel: &str, agent: &str) -> bool {
    if agent.is_empty() {
        channel == "cli"
    } else {
        channel == "cli" || channel.starts_with("cli@")
    }
}

/// Ghep cap theo D5: dung MOT phien co tieu de/xem truoc bat dau bang dau danh dau, kenh `cli` (khong agent)
/// hoac `cli@...` (co agent), tao khong som hon `sent_at_ms - 5 s` (bo qua tieu chi neu thieu hoac khong doc duoc).
pub fn pair_session(rows: &[SessionRow], key: &str, agent: &str, sent_at_ms: i64) -> Pairing {
    let mk = marker(key);
    let mut hits = rows.iter().filter(|r| {
        r.text.lines().any(|l| l.trim_start().starts_with(&mk))
            && channel_ok(&r.channel, agent)
            && r.created_ms.is_none_or(|c| c >= sent_at_ms - CLOCK_SKEW_MS)
            && is_session_id_hex(&r.id)
    });
    match (hits.next(), hits.next()) {
        (Some(r), None) => Pairing::Paired(r.id.clone()),
        (None, _) => Pairing::NotFound,
        _ => Pairing::Ambiguous,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SessionBrain {
    pub brain: Option<String>,
    pub brain_name: Option<String>,
}

/// `GET /sessions/{id}`: `brain`, `brain_name` o goc hoac long trong `session`/`meta`.
pub fn parse_session_brain(body: &str) -> SessionBrain {
    let Ok(v) = serde_json::from_str::<Value>(body) else {
        return SessionBrain::default();
    };
    let pick = |o: &Value| SessionBrain {
        brain: o
            .get("brain")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        brain_name: o
            .get("brain_name")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_string),
    };
    let top = pick(&v);
    if top.brain.is_some() {
        return top;
    }
    for k in ["session", "meta", "data"] {
        if let Some(o) = v.get(k) {
            let n = pick(o);
            if n.brain.is_some() {
                return n;
            }
        }
    }
    top
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID_A: &str = "0123456789abcdef0123456789abcdef";
    const ID_B: &str = "fedcba9876543210fedcba9876543210";

    fn row(id: &str, channel: &str, text: &str, created: Option<i64>) -> SessionRow {
        SessionRow {
            id: id.into(),
            channel: channel.into(),
            text: text.into(),
            created_ms: created,
        }
    }

    #[test]
    fn keys_are_8_chars_a_z0_9_and_unique_enough() {
        let mut seen = std::collections::HashSet::new();
        for _ in 0..500 {
            let k = new_session_key();
            assert!(is_valid_session_key(&k), "{k}");
            seen.insert(k);
        }
        assert!(seen.len() > 495);
    }

    #[test]
    fn key_and_id_validation() {
        assert!(!is_valid_session_key("abc"));
        assert!(!is_valid_session_key("ABCDEFGH"));
        assert!(!is_valid_session_key("abcd-123"));
        assert!(is_session_id_hex(ID_A));
        assert!(!is_session_id_hex("../etc/passwd"));
        assert!(!is_session_id_hex(&ID_A[..31]));
        assert!(!is_session_id_hex(&format!("{}g", &ID_A[..31])));
    }

    #[test]
    fn wire_server_and_marker_forms() {
        assert_eq!(wire_session("ab12cd34"), "rlt-ab12cd34");
        assert_eq!(server_session("ab12cd34"), "cli:rlt-ab12cd34");
        assert_eq!(marker("ab12cd34"), "[rlt-ab12cd34]");
        assert!(response_session_matches(
            Some("cli:rlt-ab12cd34"),
            "ab12cd34"
        ));
        assert!(!response_session_matches(
            Some("cli:rlt-zzzzzzzz"),
            "ab12cd34"
        ));
        assert!(!response_session_matches(None, "ab12cd34"));
    }

    #[test]
    fn time_parsing() {
        use serde_json::json;
        assert_eq!(parse_time_ms(&json!("1970-01-01T00:00:00Z")), Some(0));
        assert_eq!(
            parse_time_ms(&json!("2026-12-06T05:39:00Z")),
            Some(1_796_535_540_000)
        );
        assert_eq!(
            parse_time_ms(&json!(1_796_535_540)),
            Some(1_796_535_540_000)
        );
        assert_eq!(
            parse_time_ms(&json!(1_796_535_540_000i64)),
            Some(1_796_535_540_000)
        );
        assert_eq!(parse_time_ms(&json!("hom qua")), None);
        assert_eq!(parse_time_ms(&json!(null)), None);
    }

    #[test]
    fn time_offset_is_applied() {
        use serde_json::json;
        let z = parse_time_ms(&json!("2026-12-06T05:39:00Z")).unwrap();
        let p = parse_time_ms(&json!("2026-12-06T07:39:00+02:00")).unwrap();
        let m = parse_time_ms(&json!("2026-12-06T00:39:00-05:00")).unwrap();
        assert_eq!(z, p);
        assert_eq!(z, m);
        assert_eq!(
            parse_time_ms(&json!("2026-12-06T05:39:00.5Z")).unwrap(),
            z + 500
        );
    }

    #[test]
    fn parse_sessions_accepts_array_and_wrapped_and_drops_unknown_fields() {
        let a = format!(
            r#"[{{"id":"{ID_A}","channel":"cli","title":"[rlt-aaaa1111] hi","secret_extra":"x"}}]"#
        );
        let w = format!(
            r#"{{"sessions":[{{"id":"{ID_A}","channel":"cli@bot","preview":"[rlt-aaaa1111] hi"}}]}}"#
        );
        assert_eq!(parse_sessions(&a).len(), 1);
        assert_eq!(parse_sessions(&w)[0].channel, "cli@bot");
        assert!(parse_sessions("not json").is_empty());
        assert!(parse_sessions(r#"{"x":1}"#).is_empty());
    }

    #[test]
    fn pairing_single_match_by_marker() {
        let rows = [
            row(ID_A, "cli", "[rlt-aaaa1111] cau hoi", Some(10_000)),
            row(ID_B, "cli", "viec rieng cua toi", Some(10_000)),
        ];
        assert_eq!(
            pair_session(&rows, "aaaa1111", "", 10_000),
            Pairing::Paired(ID_A.into())
        );
        assert_eq!(
            pair_session(&rows, "bbbb2222", "", 10_000),
            Pairing::NotFound
        );
    }

    #[test]
    fn pairing_channel_rules_with_and_without_agent() {
        let with_agent = [row(ID_A, "cli@writer", "[rlt-aaaa1111] x", None)];
        assert_eq!(
            pair_session(&with_agent, "aaaa1111", "writer", 0),
            Pairing::Paired(ID_A.into())
        );
        assert_eq!(
            pair_session(&with_agent, "aaaa1111", "", 0),
            Pairing::NotFound
        );
        let no_agent = [row(ID_A, "cli", "[rlt-aaaa1111] x", None)];
        assert_eq!(
            pair_session(&no_agent, "aaaa1111", "writer", 0),
            Pairing::Paired(ID_A.into())
        );
        let other = [row(ID_A, "telegram", "[rlt-aaaa1111] x", None)];
        assert_eq!(pair_session(&other, "aaaa1111", "", 0), Pairing::NotFound);
    }

    #[test]
    fn pairing_time_window_allows_5s_skew_and_skips_when_missing() {
        let sent = 100_000;
        let ok = [row(ID_A, "cli", "[rlt-aaaa1111]", Some(95_000))];
        let old = [row(ID_A, "cli", "[rlt-aaaa1111]", Some(94_999))];
        let none = [row(ID_A, "cli", "[rlt-aaaa1111]", None)];
        assert_eq!(
            pair_session(&ok, "aaaa1111", "", sent),
            Pairing::Paired(ID_A.into())
        );
        assert_eq!(pair_session(&old, "aaaa1111", "", sent), Pairing::NotFound);
        assert_eq!(
            pair_session(&none, "aaaa1111", "", sent),
            Pairing::Paired(ID_A.into())
        );
    }

    #[test]
    fn pairing_two_matches_is_ambiguous_and_bad_id_is_ignored() {
        let two = [
            row(ID_A, "cli", "[rlt-aaaa1111]", None),
            row(ID_B, "cli", "[rlt-aaaa1111]", None),
        ];
        assert_eq!(pair_session(&two, "aaaa1111", "", 0), Pairing::Ambiguous);
        let bad = [row("../x", "cli", "[rlt-aaaa1111]", None)];
        assert_eq!(pair_session(&bad, "aaaa1111", "", 0), Pairing::NotFound);
    }

    #[test]
    fn marker_must_be_at_line_start_not_quoted_mid_text() {
        let rows = [row(ID_A, "cli", "xin chao [rlt-aaaa1111] giua cau", None)];
        assert_eq!(pair_session(&rows, "aaaa1111", "", 0), Pairing::NotFound);
    }

    #[test]
    fn canary_50_sessions_only_paired_id_is_returned() {
        let mut rows: Vec<SessionRow> = (0..50)
            .map(|i| {
                row(
                    &format!("{i:032x}"),
                    "cli",
                    &format!("CANARY-PHIEN rieng tu {i}"),
                    Some(1),
                )
            })
            .collect();
        rows.push(row(ID_A, "cli", "[rlt-aaaa1111] cau hoi", Some(1)));
        match pair_session(&rows, "aaaa1111", "", 0) {
            Pairing::Paired(id) => assert_eq!(id, ID_A),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn session_brain_top_level_and_nested() {
        let a = parse_session_brain(r#"{"brain":"/b/EMBA","brain_name":"EMBA"}"#);
        assert_eq!(a.brain.as_deref(), Some("/b/EMBA"));
        let n = parse_session_brain(r#"{"session":{"brain":"/b/X","brain_name":"X"}}"#);
        assert_eq!(n.brain_name.as_deref(), Some("X"));
        assert_eq!(parse_session_brain("zzz"), SessionBrain::default());
        assert_eq!(parse_session_brain(r#"{"brain":""}"#).brain, None);
    }
}
