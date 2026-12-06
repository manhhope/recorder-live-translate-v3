//! Parser SSE cua `/chat/stream` (ADR-25 D2 diem 3, AC-104.5, A-13). Ham thuan, nhan tung khoi byte bat ky.
//! Goi: `status`, `response`, `error`. Goi `type` la bi bo; JSON hong bi bo va dem; 3 goi hong lien tiep la loi luong.
//! Mot khoi toi da 1 MiB (chong tran bo nho khi may chu tra sai).

use serde_json::Value;

pub const MAX_BLOCK_BYTES: usize = 1024 * 1024;
pub const MAX_CONSECUTIVE_BAD: u32 = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Packet {
    Status {
        content: String,
    },
    /// `files` va `ctx_path` bi bo qua o day (AC-104.6): khong doc, khong tra ra.
    Response {
        ok: bool,
        text: String,
        session: Option<String>,
        error: Option<String>,
    },
    Error {
        content: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SseError {
    /// Mot khoi vuot 1 MiB.
    TooLarge,
    /// 3 goi hong lien tiep.
    TooManyBad,
}

#[derive(Debug, Default)]
pub struct SseParser {
    buf: Vec<u8>,
    bad_run: u32,
    /// Tong so goi bi bo (hong hoac type la), chi de chan doan.
    pub skipped: u32,
}

impl SseParser {
    pub fn new() -> Self {
        Self::default()
    }

    /// Nhan them byte, tra cac goi da du. Loi la cuoi cung: bo parser sau loi.
    pub fn feed(&mut self, bytes: &[u8]) -> Result<Vec<Packet>, SseError> {
        // CRLF coi nhu LF. CR tho khong the nam trong JSON hop le (da bi escape), nen bo CR la an toan.
        self.buf
            .extend(bytes.iter().copied().filter(|b| *b != b'\r'));
        let mut out = Vec::new();
        while let Some(end) = find_blank_line(&self.buf) {
            let block: Vec<u8> = self.buf.drain(..end + 2).collect();
            if block.len() > MAX_BLOCK_BYTES {
                return Err(SseError::TooLarge);
            }
            self.block(&block[..end], &mut out)?;
        }
        if self.buf.len() > MAX_BLOCK_BYTES {
            return Err(SseError::TooLarge);
        }
        Ok(out)
    }

    /// Het luong: khoi cuoi khong co dong trong van duoc xu ly.
    pub fn finish(&mut self) -> Result<Vec<Packet>, SseError> {
        let rest = std::mem::take(&mut self.buf);
        let mut out = Vec::new();
        if !rest.is_empty() {
            self.block(&rest, &mut out)?;
        }
        Ok(out)
    }

    fn block(&mut self, block: &[u8], out: &mut Vec<Packet>) -> Result<(), SseError> {
        let text = String::from_utf8_lossy(block);
        let mut data: Option<String> = None;
        for line in text.split('\n') {
            if line.starts_with(':') || line.is_empty() {
                continue;
            }
            let (field, value) = line.split_once(':').unwrap_or((line, ""));
            if field == "data" {
                let v = value.strip_prefix(' ').unwrap_or(value);
                match &mut data {
                    Some(d) => {
                        d.push('\n');
                        d.push_str(v);
                    }
                    None => data = Some(v.to_string()),
                }
            }
        }
        let Some(data) = data else { return Ok(()) };
        match serde_json::from_str::<Value>(&data) {
            Err(_) => {
                self.bad_run += 1;
                self.skipped += 1;
                if self.bad_run >= MAX_CONSECUTIVE_BAD {
                    return Err(SseError::TooManyBad);
                }
            }
            Ok(v) => {
                self.bad_run = 0;
                match to_packet(&v) {
                    Some(p) => out.push(p),
                    None => self.skipped += 1,
                }
            }
        }
        Ok(())
    }
}

fn find_blank_line(buf: &[u8]) -> Option<usize> {
    buf.windows(2).position(|w| w == b"\n\n")
}

fn s(v: &Value, k: &str) -> Option<String> {
    v.get(k).and_then(Value::as_str).map(str::to_string)
}

fn to_packet(v: &Value) -> Option<Packet> {
    match v.get("type")?.as_str()? {
        "status" => Some(Packet::Status {
            content: s(v, "content").unwrap_or_default(),
        }),
        "response" => Some(Packet::Response {
            ok: v.get("ok").and_then(Value::as_bool).unwrap_or(false),
            text: s(v, "text").unwrap_or_default(),
            session: s(v, "session"),
            error: s(v, "error"),
        }),
        "error" => Some(Packet::Error {
            content: s(v, "content").unwrap_or_default(),
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed_all(chunks: &[&[u8]]) -> Result<Vec<Packet>, SseError> {
        let mut p = SseParser::new();
        let mut out = Vec::new();
        for c in chunks {
            out.extend(p.feed(c)?);
        }
        out.extend(p.finish()?);
        Ok(out)
    }

    const STATUS: &str = "data: {\"type\":\"status\",\"content\":\"working\"}\n\n";
    const RESP: &str = "data: {\"type\":\"response\",\"ok\":true,\"text\":\"OK\",\"session\":\"cli:rlt-abcd1234\",\"files\":[\"/x\"],\"ctx_path\":\"/y\"}\n\n";

    #[test]
    fn three_status_then_response() {
        let all = format!("{STATUS}{STATUS}{STATUS}{RESP}");
        let got = feed_all(&[all.as_bytes()]).unwrap();
        assert_eq!(got.len(), 4);
        assert_eq!(
            got[0],
            Packet::Status {
                content: "working".into()
            }
        );
        assert_eq!(
            got[3],
            Packet::Response {
                ok: true,
                text: "OK".into(),
                session: Some("cli:rlt-abcd1234".into()),
                error: None
            }
        );
    }

    #[test]
    fn packet_split_across_every_possible_byte_boundary() {
        let all = format!("{STATUS}{RESP}");
        let bytes = all.as_bytes();
        for cut in 1..bytes.len() {
            let got = feed_all(&[&bytes[..cut], &bytes[cut..]]).unwrap();
            assert_eq!(got.len(), 2, "cut at {cut}");
        }
        let got = feed_all(&bytes.iter().map(std::slice::from_ref).collect::<Vec<_>>()).unwrap();
        assert_eq!(got.len(), 2);
    }

    #[test]
    fn crlf_and_comments_and_other_fields() {
        let s = ": keep-alive\r\nevent: message\r\nid: 7\r\ndata: {\"type\":\"status\",\"content\":\"a\"}\r\n\r\n";
        let got = feed_all(&[s.as_bytes()]).unwrap();
        assert_eq!(
            got,
            vec![Packet::Status {
                content: "a".into()
            }]
        );
    }

    #[test]
    fn unknown_type_is_skipped_and_resets_bad_run() {
        let bad = "data: {not json\n\n";
        let unknown = "data: {\"type\":\"foo\",\"x\":1}\n\n";
        let all = format!("{bad}{bad}{unknown}{bad}{bad}{STATUS}");
        let mut p = SseParser::new();
        let got = p.feed(all.as_bytes()).unwrap();
        assert_eq!(
            got,
            vec![Packet::Status {
                content: "working".into()
            }]
        );
        assert_eq!(p.skipped, 5);
    }

    #[test]
    fn one_bad_packet_is_skipped_three_in_a_row_is_a_stream_error() {
        let bad = "data: {oops\n\n";
        assert!(feed_all(&[format!("{bad}{STATUS}").as_bytes()]).is_ok());
        assert_eq!(
            feed_all(&[format!("{bad}{bad}{bad}").as_bytes()]),
            Err(SseError::TooManyBad)
        );
        // hai hong, mot tot, hai hong: khong du 3 lien tiep
        assert!(feed_all(&[format!("{bad}{bad}{STATUS}{bad}{bad}").as_bytes()]).is_ok());
    }

    #[test]
    fn multiple_data_lines_join_with_newline() {
        let s = "data: {\"type\":\"status\",\ndata: \"content\":\"x\"}\n\n";
        assert_eq!(
            feed_all(&[s.as_bytes()]).unwrap(),
            vec![Packet::Status {
                content: "x".into()
            }]
        );
    }

    #[test]
    fn last_block_without_blank_line_is_flushed_on_finish() {
        let s = "data: {\"type\":\"error\",\"content\":\"boom\"}";
        assert_eq!(
            feed_all(&[s.as_bytes()]).unwrap(),
            vec![Packet::Error {
                content: "boom".into()
            }]
        );
    }

    #[test]
    fn ok_false_response_keeps_error_text() {
        let s = "data: {\"type\":\"response\",\"ok\":false,\"error\":\"nope\"}\n\n";
        let got = feed_all(&[s.as_bytes()]).unwrap();
        assert_eq!(
            got,
            vec![Packet::Response {
                ok: false,
                text: String::new(),
                session: None,
                error: Some("nope".into())
            }]
        );
    }

    #[test]
    fn block_over_one_mib_is_an_error() {
        let mut p = SseParser::new();
        let chunk = vec![b'a'; 64 * 1024];
        let mut r = Ok(Vec::new());
        for _ in 0..20 {
            r = p.feed(&chunk);
            if r.is_err() {
                break;
            }
        }
        assert_eq!(r, Err(SseError::TooLarge));
    }

    #[test]
    fn non_object_json_and_missing_type_are_skipped_without_counting_as_bad() {
        let s = "data: 42\n\ndata: [1]\n\ndata: {\"content\":\"x\"}\n\ndata: {\"type\":5}\n\n";
        assert!(feed_all(&[s.as_bytes()]).unwrap().is_empty());
    }

    #[test]
    fn utf8_split_inside_a_character() {
        let s =
            "data: {\"type\":\"status\",\"content\":\"Đang gọi: Bash \u{2699}\"}\n\n".to_string();
        let b = s.as_bytes();
        for cut in 1..b.len() {
            let got = feed_all(&[&b[..cut], &b[cut..]]).unwrap();
            assert_eq!(
                got,
                vec![Packet::Status {
                    content: "Đang gọi: Bash \u{2699}".into()
                }],
                "cut {cut}"
            );
        }
    }
}
