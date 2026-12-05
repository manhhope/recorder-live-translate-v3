//! Chuyen doi tai lieu trong TIEN TRINH RIENG co tran bo nho cung va han chot bang cach giet tien trinh (ADR-21 R-D2).
//!
//! Vi sao: thu vien PDF khong huy duoc giua mot trang va moi tep la du lieu khong tin cay; tran byte giai nen va han
//! thoi gian ben trong tien trinh app khong dam bao bo nho. Trong tien trinh rieng:
//! - `CapAlloc` (bo cap phat toan cuc cua helper) dem so byte heap dang giu. Vuot `Limits::max_memory_bytes` thi cap phat
//!   that bai va Rust huy tien trinh (abort); cha thay helper chet kem dau `RLT_DOCS_MEM_CAP` o stderr thanh `doc_too_large`.
//! - Qua han `timeout` + thoi gian ung hon thi cha giet tien trinh (`doc_timeout`), ke ca khi parser ket giua mot trang.
//! - Helper khong ghi dia, khong mang; nhan tep qua stdin, tra markdown qua stdout.
//!
//! Tran dem byte HEAP dang song cua Rust (tat ca thu vien chuyen doi la Rust thuan, khong cap phat ngoai). Mot lan
//! `realloc` cua bo dem lon nhat co the tam thoi giu ca ban cu va moi, nen RSS dinh co the vuot tran toi da ~2 lan bo dem do.
//!
//! Cach dung: tien trinh helper la bat ky tep chay nao goi `run_helper_main()` o dau `main` va khai bao
//! `#[global_allocator] static A: CapAlloc = CapAlloc;` (xem `src/bin/rlt-docs-helper.rs`). App chinh tu chay lai chinh no
//! voi co `--rlt-docs-helper` de khong phai dong goi them tep.

use std::alloc::{GlobalAlloc, Layout, System};
use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};
use std::sync::mpsc;
use std::time::Duration;

use crate::detect::Format;
use crate::error::{DocError, Result};
use crate::limits::Limits;
use crate::{convert, Converted, Warning};

/// Co dong lenh de app chinh chay o che do helper.
pub const HELPER_FLAG: &str = "--rlt-docs-helper";
const MEM_FLAG: &str = "--mem-limit=";
const MARKER: &[u8] = b"RLT_DOCS_MEM_CAP";
const REQUEST_MAGIC: &[u8; 8] = b"RLTDOC01";

static LIMIT: AtomicIsize = AtomicIsize::new(isize::MAX);
static USED: AtomicIsize = AtomicIsize::new(0);

/// Bo cap phat toan cuc co tran. Khi chua dat tran (app chinh luc binh thuong) chi them mot lan doc nguyen tu.
pub struct CapAlloc;

fn over_limit() {
    // tam bo tran de ghi dau hieu ma khong de lan cap phat long nhau (neu co) bi chan lai; sau do khoi phuc tran
    let cap = LIMIT.swap(isize::MAX, Relaxed);
    let _ = std::io::stderr().write_all(b"RLT_DOCS_MEM_CAP\n");
    LIMIT.store(cap, Relaxed);
}

unsafe impl GlobalAlloc for CapAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let cap = LIMIT.load(Relaxed);
        if cap == isize::MAX {
            return System.alloc(layout);
        }
        let size = layout.size() as isize;
        if USED.fetch_add(size, Relaxed) + size > cap {
            USED.fetch_sub(size, Relaxed);
            over_limit();
            return std::ptr::null_mut();
        }
        let p = System.alloc(layout);
        if p.is_null() {
            USED.fetch_sub(size, Relaxed);
        }
        p
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let cap = LIMIT.load(Relaxed);
        if cap == isize::MAX {
            return System.alloc_zeroed(layout);
        }
        let size = layout.size() as isize;
        if USED.fetch_add(size, Relaxed) + size > cap {
            USED.fetch_sub(size, Relaxed);
            over_limit();
            return std::ptr::null_mut();
        }
        let p = System.alloc_zeroed(layout);
        if p.is_null() {
            USED.fetch_sub(size, Relaxed);
        }
        p
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout);
        if LIMIT.load(Relaxed) != isize::MAX {
            USED.fetch_sub(layout.size() as isize, Relaxed);
        }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let cap = LIMIT.load(Relaxed);
        if cap == isize::MAX {
            return System.realloc(ptr, layout, new_size);
        }
        let delta = new_size as isize - layout.size() as isize;
        if delta > 0 && USED.fetch_add(delta, Relaxed) + delta > cap {
            USED.fetch_sub(delta, Relaxed);
            over_limit();
            return std::ptr::null_mut();
        }
        let p = System.realloc(ptr, layout, new_size);
        if p.is_null() {
            if delta > 0 {
                USED.fetch_sub(delta, Relaxed);
            }
        } else if delta < 0 {
            USED.fetch_add(delta, Relaxed);
        }
        p
    }
}

/// Dat tran heap (byte) cho tien trinh nay. Goi som, truoc khi doc tep.
pub fn set_memory_cap(bytes: u64) {
    LIMIT.store(isize::try_from(bytes).unwrap_or(isize::MAX), Relaxed);
}

// ---- khung truyen tin (nhi phan, do dai co tien to; khong dung serde de khong them phu thuoc) ----

fn put_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn put_u64(out: &mut Vec<u8>, v: u64) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn put_str(out: &mut Vec<u8>, s: &str) {
    put_u32(out, s.len() as u32);
    out.extend_from_slice(s.as_bytes());
}

struct Cursor<'a> {
    buf: &'a [u8],
}

impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if self.buf.len() < n {
            return None;
        }
        let (head, rest) = self.buf.split_at(n);
        self.buf = rest;
        Some(head)
    }
    fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }
    fn u32(&mut self) -> Option<u32> {
        self.take(4)
            .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
    }
    fn u64(&mut self) -> Option<u64> {
        self.take(8)
            .map(|b| u64::from_le_bytes(b.try_into().unwrap()))
    }
    fn string(&mut self) -> Option<String> {
        let n = self.u32()? as usize;
        String::from_utf8(self.take(n)?.to_vec()).ok()
    }
}

fn encode_limits(out: &mut Vec<u8>, l: &Limits) {
    for v in [
        l.max_file_bytes as u64,
        l.max_pages as u64,
        l.max_md_chars as u64,
        l.max_pdf_decoded_bytes,
        l.timeout.as_millis().min(u64::MAX as u128) as u64,
        l.max_zip_entries as u64,
        l.max_entry_bytes,
        l.max_total_bytes,
        l.max_xml_depth as u64,
        l.max_xml_nodes as u64,
        l.scan_min_total_chars as u64,
        l.scan_min_avg_chars as u64,
        l.max_memory_bytes,
    ] {
        put_u64(out, v);
    }
}

fn decode_limits(c: &mut Cursor) -> Option<Limits> {
    let mut v = [0u64; 13];
    for slot in v.iter_mut() {
        *slot = c.u64()?;
    }
    let size = |n: u64| usize::try_from(n).unwrap_or(usize::MAX);
    Some(Limits {
        max_file_bytes: size(v[0]),
        max_pages: size(v[1]),
        max_md_chars: size(v[2]),
        max_pdf_decoded_bytes: v[3],
        timeout: Duration::from_millis(v[4]),
        max_zip_entries: size(v[5]),
        max_entry_bytes: v[6],
        max_total_bytes: v[7],
        max_xml_depth: size(v[8]),
        max_xml_nodes: size(v[9]),
        scan_min_total_chars: size(v[10]),
        scan_min_avg_chars: size(v[11]),
        max_memory_bytes: v[12],
    })
}

fn encode_reply(r: &Result<Converted>) -> Vec<u8> {
    let mut out = Vec::new();
    match r {
        Ok(c) => {
            out.push(0);
            put_str(&mut out, c.format.as_str());
            put_u64(&mut out, c.page_count.map_or(u64::MAX, |n| n as u64));
            put_u32(&mut out, c.converter_version);
            put_u32(&mut out, c.warnings.len() as u32);
            for w in &c.warnings {
                put_str(&mut out, &w.code());
            }
            put_u64(&mut out, c.markdown.len() as u64);
            out.extend_from_slice(c.markdown.as_bytes());
        }
        Err(e) => {
            out.push(1);
            put_str(&mut out, e.code());
            put_str(&mut out, &e.message());
        }
    }
    out
}

fn decode_reply(buf: &[u8]) -> Option<Result<Converted>> {
    let mut c = Cursor { buf };
    match c.u8()? {
        0 => {
            let format = Format::from_name(&c.string()?)?;
            let page_count = match c.u64()? {
                u64::MAX => None,
                n => Some(usize::try_from(n).ok()?),
            };
            let converter_version = c.u32()?;
            let n = c.u32()? as usize;
            let mut warnings = Vec::new();
            for _ in 0..n {
                warnings.push(Warning::from_code(&c.string()?)?);
            }
            let len = usize::try_from(c.u64()?).ok()?;
            let markdown = String::from_utf8(c.take(len)?.to_vec()).ok()?;
            Some(Ok(Converted {
                format,
                markdown,
                page_count,
                warnings,
                converter_version,
            }))
        }
        1 => {
            let code = c.string()?;
            let message = c.string()?;
            Some(Err(DocError::from_code(&code, message)))
        }
        _ => None,
    }
}

// ---- phia helper ----

fn serve(input: &mut impl Read, output: &mut impl Write) -> std::io::Result<()> {
    // phan dau (dinh dang co dinh, nho): doc tung phan, khong cap phat theo so do cha gui khi chua kiem
    let mut head = vec![0u8; REQUEST_MAGIC.len() + 13 * 8 + 4];
    input.read_exact(&mut head)?;
    let mut c = Cursor { buf: &head };
    if c.take(REQUEST_MAGIC.len()) != Some(&REQUEST_MAGIC[..]) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "bad request",
        ));
    }
    let limits = decode_limits(&mut c)
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "bad limits"))?;
    let name_len = c.u32().unwrap_or(0) as usize;
    if name_len > 64 * 1024 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "name too long",
        ));
    }
    let mut name = vec![0u8; name_len];
    input.read_exact(&mut name)?;
    let name = String::from_utf8_lossy(&name).into_owned();
    let mut len = [0u8; 8];
    input.read_exact(&mut len)?;
    let data_len = u64::from_le_bytes(len);

    let result = if data_len > limits.max_file_bytes as u64 {
        Err(DocError::TooLarge(format!(
            "file is {data_len} bytes (limit {})",
            limits.max_file_bytes
        )))
    } else {
        let mut data = Vec::with_capacity(data_len as usize);
        input.take(data_len).read_to_end(&mut data)?;
        if data.len() as u64 != data_len {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "short body",
            ));
        }
        convert(&data, &name, &limits)
    };
    output.write_all(&encode_reply(&result))?;
    output.flush()
}

/// Diem vao cua tien trinh helper. Doc `--mem-limit=<byte>` (bat buoc: thieu thi tu choi chay), xu ly dung MOT yeu cau tu
/// stdin, ghi tra loi ra stdout roi thoat (luong parser con ket cung bi giet theo tien trinh).
pub fn run_helper_main() -> ! {
    let cap =
        std::env::args().find_map(|a| a.strip_prefix(MEM_FLAG).and_then(|v| v.parse::<u64>().ok()));
    let Some(cap) = cap else {
        eprintln!("rlt-docs helper: missing {MEM_FLAG}<bytes>");
        std::process::exit(2);
    };
    set_memory_cap(cap);
    let code = match serve(&mut std::io::stdin().lock(), &mut std::io::stdout().lock()) {
        Ok(()) => 0,
        Err(_) => 3,
    };
    std::process::exit(code)
}

// ---- phia cha ----

/// Cach khoi chay helper: tep chay + doi so truoc (vd `--rlt-docs-helper` khi chay lai chinh app).
#[derive(Debug, Clone)]
pub struct HelperCommand {
    program: PathBuf,
    args: Vec<OsString>,
    kill_grace: Duration,
}

impl HelperCommand {
    pub fn new(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
            kill_grace: Duration::from_secs(5),
        }
    }

    pub fn arg(mut self, a: impl Into<OsString>) -> Self {
        self.args.push(a.into());
        self
    }

    /// Thoi gian cha cho them sau `Limits::timeout` truoc khi giet helper.
    pub fn kill_grace(mut self, d: Duration) -> Self {
        self.kill_grace = d;
        self
    }

    /// Chay lai chinh tep dang chay o che do helper (app chinh goi `run_helper_main` khi thay `HELPER_FLAG`).
    pub fn current_exe() -> std::io::Result<Self> {
        Ok(Self::new(std::env::current_exe()?).arg(HELPER_FLAG))
    }
}

/// Chuyen mot tep trong tien trinh helper rieng. Loi hop le cua helper (tep hong, qua lon...) duoc giu nguyen ma;
/// helper chet vi vuot tran bo nho -> `doc_too_large`; qua han -> giet helper, `doc_timeout`; chet kieu khac -> `doc_corrupt`.
pub fn convert_isolated(
    cmd: &HelperCommand,
    bytes: &[u8],
    file_name: &str,
    limits: &Limits,
) -> Result<Converted> {
    if bytes.len() > limits.max_file_bytes {
        return Err(DocError::TooLarge(format!(
            "file is {} bytes (limit {})",
            bytes.len(),
            limits.max_file_bytes
        )));
    }
    let mut request = Vec::with_capacity(REQUEST_MAGIC.len() + 13 * 8 + 12 + file_name.len());
    request.extend_from_slice(REQUEST_MAGIC);
    encode_limits(&mut request, limits);
    put_str(&mut request, file_name);
    put_u64(&mut request, bytes.len() as u64);

    let mut command = Command::new(&cmd.program);
    command
        .args(&cmd.args)
        .arg(format!("{MEM_FLAG}{}", limits.max_memory_bytes))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let mut child = command
        .spawn()
        .map_err(|_| DocError::Corrupt("could not start the converter process".into()))?;
    let mut stdin = child.stdin.take().expect("piped");
    let stdout = child.stdout.take().expect("piped");
    let stderr = child.stderr.take().expect("piped");
    let reply_cap = (limits.max_md_chars as u64)
        .saturating_mul(4)
        .saturating_add(1 << 20);
    let hard = limits.timeout.saturating_add(cmd.kill_grace);

    std::thread::scope(|scope| {
        scope.spawn(move || {
            // helper co the dong stdin som (chet): loi ghi khong quan trong, ket qua lay tu stdout/trang thai
            let _ = stdin
                .write_all(&request)
                .and_then(|_| stdin.write_all(bytes));
        });
        let (tx_out, rx_out) = mpsc::channel();
        scope.spawn(move || {
            let mut buf = Vec::new();
            let _ = stdout.take(reply_cap).read_to_end(&mut buf);
            let _ = tx_out.send(buf);
        });
        let (tx_err, rx_err) = mpsc::channel();
        scope.spawn(move || {
            let mut buf = Vec::new();
            let _ = stderr.take(8 * 1024).read_to_end(&mut buf);
            let _ = tx_err.send(buf);
        });

        let reply = match rx_out.recv_timeout(hard) {
            Ok(buf) => buf,
            Err(_) => {
                // qua han (hoac luong doc chet): giet tien trinh, cac luong doc se gap EOF
                let _ = child.kill();
                let _ = child.wait();
                return Err(DocError::Timeout);
            }
        };
        let status = child.wait();
        let err_text = rx_err.recv().unwrap_or_default();
        if let Some(r) = decode_reply(&reply) {
            return r;
        }
        if err_text.windows(MARKER.len()).any(|w| w == MARKER) {
            return Err(DocError::TooLarge(format!(
                "converter exceeded its {} byte memory limit",
                limits.max_memory_bytes
            )));
        }
        Err(DocError::Corrupt(format!(
            "converter process stopped unexpectedly ({})",
            status
                .map(|s| s.to_string())
                .unwrap_or_else(|_| "unknown".into())
        )))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reply_round_trips() {
        let ok: Result<Converted> = Ok(Converted {
            format: Format::Pdf,
            markdown: "xin chào <!-- p:1 -->".into(),
            page_count: Some(3),
            warnings: vec![Warning::PartsSkipped(2), Warning::TablesFlattened],
            converter_version: 7,
        });
        let back = decode_reply(&encode_reply(&ok)).unwrap().unwrap();
        assert_eq!(
            (
                back.format,
                back.markdown.as_str(),
                back.page_count,
                back.converter_version
            ),
            (Format::Pdf, "xin chào <!-- p:1 -->", Some(3), 7)
        );
        assert_eq!(
            back.warnings,
            vec![Warning::PartsSkipped(2), Warning::TablesFlattened]
        );
        let none: Result<Converted> = Ok(Converted {
            format: Format::Docx,
            markdown: String::new(),
            page_count: None,
            warnings: vec![],
            converter_version: 1,
        });
        assert_eq!(
            decode_reply(&encode_reply(&none))
                .unwrap()
                .unwrap()
                .page_count,
            None
        );
        for e in [
            DocError::Timeout,
            DocError::Encrypted,
            DocError::TooLarge("x".into()),
            DocError::EmptyText("y".into()),
        ] {
            let back = decode_reply(&encode_reply(&Err(e.clone())))
                .unwrap()
                .unwrap_err();
            assert_eq!(back, e);
        }
    }

    #[test]
    fn truncated_reply_is_not_decoded() {
        let ok: Result<Converted> = Ok(Converted {
            format: Format::Pdf,
            markdown: "abc".into(),
            page_count: None,
            warnings: vec![],
            converter_version: 1,
        });
        let mut buf = encode_reply(&ok);
        buf.truncate(buf.len() - 1);
        assert!(decode_reply(&buf).is_none());
        assert!(decode_reply(&[]).is_none());
    }

    #[test]
    fn limits_round_trip() {
        let l = Limits {
            max_pages: 7,
            timeout: Duration::from_millis(1234),
            max_memory_bytes: 99,
            ..Limits::default()
        };
        let mut buf = Vec::new();
        encode_limits(&mut buf, &l);
        let back = decode_limits(&mut Cursor { buf: &buf }).unwrap();
        assert_eq!(
            (
                back.max_pages,
                back.timeout,
                back.max_memory_bytes,
                back.max_xml_nodes
            ),
            (7, Duration::from_millis(1234), 99, l.max_xml_nodes)
        );
    }
}
