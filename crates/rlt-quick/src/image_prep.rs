//! Chuan bi anh chup truoc khi gui cho mo hinh co vision (US-42): kiem kich thuoc, thu nho khi qua lon.
//! Anh chi o trong bo nho. PNG duoc giai ma va thu nho (bo loc hop) roi ma hoa lai; JPEG duoc gui nguyen neu
//! du nho, con qua lon thi bao loi (khong co bo giai ma JPEG trong crate nay; lop chup cua app xuat PNG).

use crate::ocr::OcrError;
use std::io::Cursor;

/// Anh vao toi da (byte) truoc khi giai ma: chan anh khong lo.
pub const MAX_INPUT_BYTES: usize = 32 * 1024 * 1024;
/// Anh gui di toi da (byte). Duoi han inline cua ca ba nha cung cap.
pub const MAX_SEND_BYTES: usize = 4 * 1024 * 1024;
/// Canh dai toi da (pixel) cua anh gui di.
pub const MAX_SIDE: u32 = 2048;
/// Tong so diem anh toi da duoc giai ma (chan "bom giai nen").
pub const MAX_PIXELS: u64 = 64_000_000;
/// Khong thu nho qua canh dai nay: chu se khong doc duoc nua.
pub const MIN_SIDE: u32 = 400;
/// Tran so diem anh cho anh dan vao Hoi AI (ADR-22 QD-7, V-9): thap hon `MAX_PIXELS` vi anh dan nam trong RAM va
/// duoc giai ma ngay tren duong dan chat. [GIA DINH ~20 trieu diem, kiem o spike S9]
pub const CHAT_MAX_PIXELS: u64 = 20_000_000;
/// Canh dai cua anh thu nho hien trong khay (diem anh). Nhan hien thi nho hon nhieu (36 den 64 px), de du cho man hinh dpi cao.
pub const THUMB_SIDE: u32 = 160;
/// JPEG goc nho hon nguong nay duoc dung thang lam anh thu nho (khong co bo giai ma JPEG o day).
pub const THUMB_JPEG_MAX_BYTES: usize = 512 * 1024;

#[derive(Clone, PartialEq, Eq)]
pub struct PreparedImage {
    pub mime: &'static str,
    pub bytes: Vec<u8>,
    /// Da bi thu nho/nen lai.
    pub resized: bool,
}

impl std::fmt::Debug for PreparedImage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "PreparedImage({}, {} byte, resized={})",
            self.mime,
            self.bytes.len(),
            self.resized
        )
    }
}

const PNG_MAGIC: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

pub fn prepare(bytes: &[u8]) -> Result<PreparedImage, OcrError> {
    prepare_with(bytes, MAX_PIXELS)
}

/// Anh dan vao Hoi AI: nhu `prepare` nhung voi tran diem anh thap hon, kem kich thuoc va anh thu nho cho khay.
pub fn prepare_chat(bytes: &[u8]) -> Result<ChatImage, OcrError> {
    let prepared = prepare_with(bytes, CHAT_MAX_PIXELS)?;
    let (width, height) = dimensions(&prepared.bytes).ok_or(OcrError::BadImage)?;
    let thumb = thumbnail_data_url(&prepared);
    Ok(ChatImage {
        prepared,
        width,
        height,
        thumb,
    })
}

#[derive(Clone, PartialEq, Eq)]
pub struct ChatImage {
    pub prepared: PreparedImage,
    /// Kich thuoc cua anh SAU khi chuan bi (anh se gui di).
    pub width: u32,
    pub height: u32,
    /// `data:` URL cua anh thu nho (CSP chi cho `data:`, khong `blob:`). `None` neu la JPEG lon khong co bo giai ma.
    pub thumb: Option<String>,
}

impl std::fmt::Debug for ChatImage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "ChatImage({:?}, {}x{})",
            self.prepared, self.width, self.height
        )
    }
}

/// Doc kich thuoc tu tieu de PNG (IHDR) hoac doan SOF cua JPEG. Khong giai ma anh.
pub fn dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.starts_with(PNG_MAGIC) {
        let w = u32::from_be_bytes(bytes.get(16..20)?.try_into().ok()?);
        let h = u32::from_be_bytes(bytes.get(20..24)?.try_into().ok()?);
        return (w > 0 && h > 0).then_some((w, h));
    }
    if !bytes.starts_with(&[0xFF, 0xD8]) {
        return None;
    }
    let mut i = 2;
    while i + 4 <= bytes.len() {
        if bytes[i] != 0xFF {
            i += 1;
            continue;
        }
        let m = bytes[i + 1];
        if m == 0xFF || m == 0x00 || m == 0x01 || (0xD0..=0xD8).contains(&m) {
            i += if m == 0xFF { 1 } else { 2 };
            continue;
        }
        let len = usize::from(u16::from_be_bytes([bytes[i + 2], bytes[i + 3]]));
        // SOF0..SOF15 tru DHT (C4), JPG (C8), DAC (CC).
        if (0xC0..=0xCF).contains(&m) && !matches!(m, 0xC4 | 0xC8 | 0xCC) {
            let h = u32::from(u16::from_be_bytes([*bytes.get(i + 5)?, *bytes.get(i + 6)?]));
            let w = u32::from(u16::from_be_bytes([*bytes.get(i + 7)?, *bytes.get(i + 8)?]));
            return (w > 0 && h > 0).then_some((w, h));
        }
        i += 2 + len.max(2);
    }
    None
}

fn thumbnail_data_url(p: &PreparedImage) -> Option<String> {
    if p.mime == "image/jpeg" {
        return (p.bytes.len() <= THUMB_JPEG_MAX_BYTES)
            .then(|| format!("data:image/jpeg;base64,{}", b64(&p.bytes)));
    }
    let mut dec = png::Decoder::new(Cursor::new(&p.bytes));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = dec.read_info().ok()?;
    let (w, h) = (reader.info().width, reader.info().height);
    let mut buf = vec![0; reader.output_buffer_size()];
    let frame = reader.next_frame(&mut buf).ok()?;
    let rgb = to_rgb(&buf[..frame.buffer_size()], w, h, frame.color_type).ok()?;
    let png = encode_png(&scale_to(&rgb, THUMB_SIDE)).ok()?;
    Some(format!("data:image/png;base64,{}", b64(&png)))
}

fn b64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (u32::from(c[0]) << 16)
            | (u32::from(*c.get(1).unwrap_or(&0)) << 8)
            | u32::from(*c.get(2).unwrap_or(&0));
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 {
            T[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if c.len() > 2 {
            T[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

fn prepare_with(bytes: &[u8], max_pixels: u64) -> Result<PreparedImage, OcrError> {
    if bytes.is_empty() {
        return Err(OcrError::BadImage);
    }
    if bytes.len() > MAX_INPUT_BYTES {
        return Err(OcrError::ImageTooLarge);
    }
    if bytes.starts_with(PNG_MAGIC) {
        prepare_png(bytes, max_pixels)
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        if bytes.len() <= MAX_SEND_BYTES {
            Ok(PreparedImage {
                mime: "image/jpeg",
                bytes: bytes.to_vec(),
                resized: false,
            })
        } else {
            Err(OcrError::ImageTooLarge)
        }
    } else {
        Err(OcrError::BadImage)
    }
}

struct Rgb {
    w: u32,
    h: u32,
    px: Vec<u8>,
}

fn prepare_png(bytes: &[u8], max_pixels: u64) -> Result<PreparedImage, OcrError> {
    let mut dec = png::Decoder::new(Cursor::new(bytes));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = dec.read_info().map_err(|_| OcrError::BadImage)?;
    let (w, h) = (reader.info().width, reader.info().height);
    if w == 0 || h == 0 {
        return Err(OcrError::BadImage);
    }
    if u64::from(w) * u64::from(h) > max_pixels {
        return Err(OcrError::ImageTooLarge);
    }
    if w.max(h) <= MAX_SIDE && bytes.len() <= MAX_SEND_BYTES {
        // Van giai ma het mot lan de chac chan anh hop le truoc khi gui ra ngoai.
        let mut buf = vec![0; reader.output_buffer_size()];
        reader
            .next_frame(&mut buf)
            .map_err(|_| OcrError::BadImage)?;
        return Ok(PreparedImage {
            mime: "image/png",
            bytes: bytes.to_vec(),
            resized: false,
        });
    }
    let mut buf = vec![0; reader.output_buffer_size()];
    let frame = reader
        .next_frame(&mut buf)
        .map_err(|_| OcrError::BadImage)?;
    let rgb = to_rgb(&buf[..frame.buffer_size()], w, h, frame.color_type)?;

    // Buoc 1: ve canh dai <= MAX_SIDE. Buoc 2: con qua nang thi giam 25% moi vong toi MIN_SIDE.
    let mut target = MAX_SIDE.min(w.max(h));
    loop {
        let scaled = scale_to(&rgb, target);
        let out = encode_png(&scaled)?;
        if out.len() <= MAX_SEND_BYTES {
            return Ok(PreparedImage {
                mime: "image/png",
                bytes: out,
                resized: true,
            });
        }
        let next = target * 3 / 4;
        if next < MIN_SIDE {
            return Err(OcrError::ImageTooLarge);
        }
        target = next;
    }
}

fn to_rgb(buf: &[u8], w: u32, h: u32, ct: png::ColorType) -> Result<Rgb, OcrError> {
    let n = (w as usize) * (h as usize);
    let mut px = Vec::with_capacity(n * 3);
    let over_white =
        |c: u8, a: u8| ((u16::from(c) * u16::from(a) + 255 * (255 - u16::from(a))) / 255) as u8;
    match ct {
        png::ColorType::Rgb if buf.len() >= n * 3 => px.extend_from_slice(&buf[..n * 3]),
        png::ColorType::Rgba if buf.len() >= n * 4 => {
            for p in buf[..n * 4].as_chunks::<4>().0 {
                px.extend([
                    over_white(p[0], p[3]),
                    over_white(p[1], p[3]),
                    over_white(p[2], p[3]),
                ]);
            }
        }
        png::ColorType::Grayscale if buf.len() >= n => {
            for g in &buf[..n] {
                px.extend([*g, *g, *g]);
            }
        }
        png::ColorType::GrayscaleAlpha if buf.len() >= n * 2 => {
            for p in buf[..n * 2].as_chunks::<2>().0 {
                let g = over_white(p[0], p[1]);
                px.extend([g, g, g]);
            }
        }
        _ => return Err(OcrError::BadImage),
    }
    Ok(Rgb { w, h, px })
}

/// Thu nho bang bo loc hop (trung binh vung nguon) sao cho canh dai = `target`. Khong phong to.
fn scale_to(src: &Rgb, target: u32) -> Rgb {
    let long = src.w.max(src.h);
    if target >= long {
        return Rgb {
            w: src.w,
            h: src.h,
            px: src.px.clone(),
        };
    }
    let dw = ((u64::from(src.w) * u64::from(target)) / u64::from(long)).max(1) as u32;
    let dh = ((u64::from(src.h) * u64::from(target)) / u64::from(long)).max(1) as u32;
    let mut px = Vec::with_capacity((dw as usize) * (dh as usize) * 3);
    for y in 0..dh {
        let y0 = (u64::from(y) * u64::from(src.h) / u64::from(dh)) as u32;
        let y1 = ((u64::from(y + 1) * u64::from(src.h) / u64::from(dh)) as u32)
            .max(y0 + 1)
            .min(src.h);
        for x in 0..dw {
            let x0 = (u64::from(x) * u64::from(src.w) / u64::from(dw)) as u32;
            let x1 = ((u64::from(x + 1) * u64::from(src.w) / u64::from(dw)) as u32)
                .max(x0 + 1)
                .min(src.w);
            let mut acc = [0u64; 3];
            for sy in y0..y1 {
                for sx in x0..x1 {
                    let i = ((sy as usize) * (src.w as usize) + sx as usize) * 3;
                    acc[0] += u64::from(src.px[i]);
                    acc[1] += u64::from(src.px[i + 1]);
                    acc[2] += u64::from(src.px[i + 2]);
                }
            }
            let cnt = u64::from(y1 - y0) * u64::from(x1 - x0);
            px.extend(acc.map(|a| (a / cnt) as u8));
        }
    }
    Rgb { w: dw, h: dh, px }
}

fn encode_png(img: &Rgb) -> Result<Vec<u8>, OcrError> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, img.w, img.h);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc.write_header().map_err(|_| OcrError::BadImage)?;
        w.write_image_data(&img.px)
            .map_err(|_| OcrError::BadImage)?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_png(w: u32, h: u32, color: png::ColorType, f: impl Fn(u32, u32) -> Vec<u8>) -> Vec<u8> {
        let mut data = Vec::new();
        for y in 0..h {
            for x in 0..w {
                data.extend(f(x, y));
            }
        }
        let mut out = Vec::new();
        {
            let mut e = png::Encoder::new(&mut out, w, h);
            e.set_color(color);
            e.set_depth(png::BitDepth::Eight);
            e.write_header().unwrap().write_image_data(&data).unwrap();
        }
        out
    }

    fn dims(bytes: &[u8]) -> (u32, u32) {
        let r = png::Decoder::new(Cursor::new(bytes)).read_info().unwrap();
        (r.info().width, r.info().height)
    }

    /// Nhieu ngau nhien (xorshift) de PNG khong nen duoc: ep kich thuoc byte lon.
    fn noise(x: u32, y: u32) -> Vec<u8> {
        let mut s = x.wrapping_mul(2654435761) ^ y.wrapping_mul(40503) ^ 0x9E37_79B9;
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        vec![s as u8, (s >> 8) as u8, (s >> 16) as u8]
    }

    #[test]
    fn anh_nho_di_thang_khong_doi_byte() {
        let p = make_png(100, 50, png::ColorType::Rgb, |_, _| vec![10, 20, 30]);
        let r = prepare(&p).unwrap();
        assert_eq!((r.mime, r.resized), ("image/png", false));
        assert_eq!(r.bytes, p);
    }

    #[test]
    fn anh_rong_thi_thu_nho_ve_canh_dai_toi_da_giu_ti_le() {
        let p = make_png(4096, 1024, png::ColorType::Rgb, |x, _| {
            vec![(x / 16) as u8, 0, 0]
        });
        let r = prepare(&p).unwrap();
        assert!(r.resized);
        assert_eq!(dims(&r.bytes), (2048, 512));
        assert!(r.bytes.len() <= MAX_SEND_BYTES);
    }

    #[test]
    fn anh_rgba_trong_suot_duoc_dat_len_nen_trang() {
        let p = make_png(3000, 10, png::ColorType::Rgba, |_, _| vec![0, 0, 0, 0]);
        let r = prepare(&p).unwrap();
        let mut dec = png::Decoder::new(Cursor::new(&r.bytes));
        dec.set_transformations(png::Transformations::EXPAND);
        let mut rd = dec.read_info().unwrap();
        let mut buf = vec![0; rd.output_buffer_size()];
        rd.next_frame(&mut buf).unwrap();
        assert!(buf.iter().all(|b| *b == 255), "trong suot -> trang");
    }

    #[test]
    fn anh_xam_va_xam_alpha_duoc_doi_sang_rgb() {
        let g = make_png(2500, 4, png::ColorType::Grayscale, |_, _| vec![77]);
        assert_eq!(dims(&prepare(&g).unwrap().bytes).0, 2048);
        let ga = make_png(2500, 4, png::ColorType::GrayscaleAlpha, |_, _| {
            vec![77, 255]
        });
        assert_eq!(dims(&prepare(&ga).unwrap().bytes).0, 2048);
    }

    #[test]
    fn anh_nang_hon_han_byte_duoc_nen_lai_den_khi_vua() {
        // 2000x2000 nhieu: ~12 MB sau ma hoa, canh <= 2048 nen chi qua nang ve byte.
        let p = make_png(2000, 2000, png::ColorType::Rgb, noise);
        assert!(
            p.len() > MAX_SEND_BYTES,
            "dau vao phai nang hon han: {}",
            p.len()
        );
        let r = prepare(&p).unwrap();
        assert!(r.resized);
        assert!(r.bytes.len() <= MAX_SEND_BYTES);
        assert!(dims(&r.bytes).0 < 2000);
    }

    #[test]
    fn dau_vao_hong_hoac_khong_phai_anh_bi_tu_choi() {
        assert_eq!(prepare(&[]), Err(OcrError::BadImage));
        assert_eq!(prepare(b"khong phai anh"), Err(OcrError::BadImage));
        assert_eq!(
            prepare(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3]),
            Err(OcrError::BadImage)
        );
    }

    #[test]
    fn jpeg_nho_di_thang_jpeg_qua_lon_bi_bao_loi() {
        let mut small = vec![0xFF, 0xD8, 0xFF, 0xE0];
        small.extend(vec![0u8; 100]);
        let r = prepare(&small).unwrap();
        assert_eq!((r.mime, r.resized), ("image/jpeg", false));
        let mut big = vec![0xFF, 0xD8, 0xFF, 0xE0];
        big.extend(vec![0u8; MAX_SEND_BYTES + 1]);
        assert_eq!(prepare(&big), Err(OcrError::ImageTooLarge));
    }

    #[test]
    fn qua_gioi_han_dau_vao_hoac_so_diem_anh_bi_chan() {
        let mut huge = PNG_MAGIC.to_vec();
        huge.resize(MAX_INPUT_BYTES + 1, 0);
        assert_eq!(prepare(&huge), Err(OcrError::ImageTooLarge));
        // 20000x20000 diem, du lieu rat nho (mot mau): vuot MAX_PIXELS, phai bi chan truoc khi giai ma.
        let bomb = make_png(20000, 20000, png::ColorType::Grayscale, |_, _| vec![0]);
        assert!(bomb.len() < MAX_INPUT_BYTES);
        assert_eq!(prepare(&bomb), Err(OcrError::ImageTooLarge));
    }

    #[test]
    fn debug_khong_lo_noi_dung_anh() {
        let r = PreparedImage {
            mime: "image/png",
            bytes: vec![1, 2, 3],
            resized: true,
        };
        assert_eq!(
            format!("{r:?}"),
            "PreparedImage(image/png, 3 byte, resized=true)"
        );
    }

    // ---- anh dan vao Hoi AI (ADR-22) ----

    #[test]
    fn chat_cap_thap_hon_chan_anh_5000x5000_nhung_prepare_thuong_van_nhan() {
        // 5000x5000 = 25 trieu diem: qua tran chat (20 trieu) nhung duoi tran OCR (64 trieu).
        let p = make_png(5000, 5000, png::ColorType::Grayscale, |_, _| vec![9]);
        assert_eq!(prepare_chat(&p), Err(OcrError::ImageTooLarge));
        assert!(prepare(&p).is_ok());
    }

    #[test]
    fn chat_anh_nho_tra_kich_thuoc_va_anh_thu_nho_data_url() {
        let p = make_png(300, 200, png::ColorType::Rgb, |x, y| {
            vec![x as u8, y as u8, 7]
        });
        let c = prepare_chat(&p).unwrap();
        assert_eq!((c.width, c.height), (300, 200));
        assert!(!c.prepared.resized);
        let t = c.thumb.unwrap();
        assert!(t.starts_with("data:image/png;base64,"));
    }

    #[test]
    fn chat_anh_lon_duoc_thu_nho_va_thumb_toi_da_160() {
        let p = make_png(3000, 1000, png::ColorType::Rgb, |x, _| {
            vec![(x / 12) as u8, 1, 2]
        });
        let c = prepare_chat(&p).unwrap();
        assert!(c.prepared.resized);
        assert_eq!((c.width, c.height), (2048, 682));
        let t = c.thumb.unwrap();
        let raw = t.strip_prefix("data:image/png;base64,").unwrap();
        assert!(raw.len() < 20_000, "anh thu nho phai nho: {}", raw.len());
    }

    #[test]
    fn chat_jpeg_lon_hon_4mib_bi_tu_choi_va_jpeg_nho_doc_duoc_kich_thuoc() {
        let mut big = vec![0xFF, 0xD8, 0xFF, 0xE0];
        big.extend(vec![0u8; MAX_SEND_BYTES + 1]);
        assert_eq!(prepare_chat(&big), Err(OcrError::ImageTooLarge));
        // JPEG toi thieu: SOI + SOF0 (8x6) co du truong.
        let jpg = vec![
            0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x0B, 0x08, 0x00, 0x06, 0x00, 0x08, 0x01, 0x01, 0x11,
            0x00, 0xFF, 0xD9,
        ];
        let c = prepare_chat(&jpg).unwrap();
        assert_eq!((c.width, c.height, c.prepared.mime), (8, 6, "image/jpeg"));
        assert!(c.thumb.unwrap().starts_with("data:image/jpeg;base64,"));
    }

    #[test]
    fn chat_dau_vao_hong_bi_tu_choi() {
        assert_eq!(prepare_chat(b"khong phai anh"), Err(OcrError::BadImage));
        assert_eq!(dimensions(&[0xFF, 0xD8, 0xFF, 0xE0, 0, 2]), None);
    }

    #[test]
    fn b64_khop_vi_du_chuan() {
        assert_eq!(b64(&[0xff, 0xfe, 0xfd]), "//79");
        assert_eq!(b64(b"Ma"), "TWE=");
        assert_eq!(b64(b"M"), "TQ==");
    }

    /// Spike S9 (ADR-22): thoi gian `prepare_chat` va dinh RAM tren anh man hinh 1920x1080 va 3840x2160.
    /// Chay: `/usr/bin/time -l cargo test -p rlt-quick --release s9_ -- --ignored --nocapture --test-threads=1`.
    #[test]
    #[ignore = "spike S9: do thoi gian/RAM, khong phai kiem tra dung sai"]
    fn s9_do_thoi_gian_prepare_chat() {
        for (w, h) in [(1920u32, 1080u32), (3840, 2160)] {
            // Anh giong man hinh: nen mau lien (nen PNG tot) co chu/nhieu nhe.
            let png = make_png(w, h, png::ColorType::Rgb, |x, y| {
                let n = if (x / 7 + y / 11) % 5 == 0 { 40 } else { 0 };
                vec![
                    (x * 255 / w) as u8,
                    (y * 255 / h) as u8,
                    128u8.saturating_add(n),
                ]
            });
            let t = std::time::Instant::now();
            let c = prepare_chat(&png).expect("prepare_chat");
            let ms = t.elapsed().as_millis();
            println!(
                "S9 {w}x{h}: png vao {} KiB -> ra {}x{} {} KiB, thumb {}, {ms} ms",
                png.len() / 1024,
                c.width,
                c.height,
                c.prepared.bytes.len() / 1024,
                c.thumb.is_some()
            );
        }
    }
}
