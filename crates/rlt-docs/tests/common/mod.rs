//! Bo dung mau tu tay cho test: zip (docx/pptx) va PDF toi thieu, khong can tep that.
#![allow(dead_code)]

use std::io::Write;

use zip::write::SimpleFileOptions;
use zip::ZipWriter;

pub fn zip_of(entries: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut w = ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, data) in entries {
        w.start_file(
            *name,
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated),
        )
        .unwrap();
        w.write_all(data).unwrap();
    }
    w.finish().unwrap().into_inner()
}

pub const W_NS: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
pub const R_NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
pub const WP_NS: &str = "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing";
pub const A_NS: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
pub const P_NS: &str = "http://schemas.openxmlformats.org/presentationml/2006/main";

pub fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Mot doan `w:p` chi co mot run chu.
pub fn wp(text: &str) -> String {
    format!(
        r#"<w:p><w:r><w:t xml:space="preserve">{}</w:t></w:r></w:p>"#,
        xml_escape(text)
    )
}

pub fn docx_with(body: &str, extra: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let doc = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="{W_NS}" xmlns:r="{R_NS}" xmlns:wp="{WP_NS}" xmlns:a="{A_NS}" xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" xmlns:wps="http://schemas.microsoft.com/office/word/2010/wordprocessingShape"><w:body>{body}</w:body></w:document>"#
    );
    let mut entries: Vec<(&str, Vec<u8>)> = vec![
        ("[Content_Types].xml", br#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"/>"#.to_vec()),
        ("word/document.xml", doc.into_bytes()),
    ];
    entries.extend(extra.iter().map(|(n, d)| (*n, d.clone())));
    zip_of(&entries)
}

pub fn styles_xml() -> Vec<u8> {
    format!(
        r#"<?xml version="1.0"?><w:styles xmlns:w="{W_NS}">
<w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/></w:style>
<w:style w:type="paragraph" w:styleId="Heading2"><w:name w:val="heading 2"/></w:style>
<w:style w:type="paragraph" w:styleId="Title"><w:name w:val="Title"/></w:style>
<w:style w:type="paragraph" w:styleId="MyHead"><w:name w:val="Tieu de rieng"/><w:basedOn w:val="Heading2"/></w:style>
<w:style w:type="paragraph" w:styleId="Outline3"><w:name w:val="Muc ba"/><w:pPr><w:outlineLvl w:val="2"/></w:pPr></w:style>
<w:style w:type="paragraph" w:styleId="ListBullet"><w:name w:val="List Bullet"/><w:pPr><w:numPr><w:numId w:val="7"/></w:numPr></w:pPr></w:style>
</w:styles>"#
    )
    .into_bytes()
}

// ---------------- PPTX ----------------

pub fn a_para(text: &str) -> String {
    format!(r#"<a:p><a:r><a:t>{}</a:t></a:r></a:p>"#, xml_escape(text))
}

/// Hop chu `p:sp`; `ph` la kieu placeholder (title, body, sldNum...), "" neu khong co.
pub fn p_sp(ph: &str, paras: &[String]) -> String {
    let ph_xml = if ph.is_empty() {
        String::new()
    } else {
        format!(r#"<p:ph type="{ph}"/>"#)
    };
    format!(
        r#"<p:sp><p:nvSpPr><p:cNvPr id="2" name="x"/><p:cNvSpPr/><p:nvPr>{ph_xml}</p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/>{}</p:txBody></p:sp>"#,
        paras.concat()
    )
}

pub fn p_table(rows: &[&[&str]]) -> String {
    let mut t = String::from(r#"<p:graphicFrame><a:graphic><a:graphicData><a:tbl>"#);
    for r in rows {
        t.push_str("<a:tr>");
        for c in *r {
            t.push_str(&format!(
                r#"<a:tc><a:txBody><a:bodyPr/>{}</a:txBody></a:tc>"#,
                a_para(c)
            ));
        }
        t.push_str("</a:tr>");
    }
    t.push_str("</a:tbl></a:graphicData></a:graphic></p:graphicFrame>");
    t
}

pub fn slide_xml(show: Option<&str>, shapes: &str) -> Vec<u8> {
    let show_attr = show.map(|s| format!(r#" show="{s}""#)).unwrap_or_default();
    format!(
        r#"<?xml version="1.0"?><p:sld xmlns:a="{A_NS}" xmlns:p="{P_NS}" xmlns:r="{R_NS}"{show_attr}><p:cSld><p:spTree>{shapes}</p:spTree></p:cSld></p:sld>"#
    )
    .into_bytes()
}

pub fn notes_xml(text: &[&str]) -> Vec<u8> {
    let paras: Vec<String> = text.iter().map(|t| a_para(t)).collect();
    let shapes = format!("{}{}", p_sp("sldImg", &[]), p_sp("body", &paras));
    format!(r#"<?xml version="1.0"?><p:notes xmlns:a="{A_NS}" xmlns:p="{P_NS}"><p:cSld><p:spTree>{shapes}</p:spTree></p:cSld></p:notes>"#).into_bytes()
}

pub fn rels_xml(rels: &[(&str, &str, &str)]) -> Vec<u8> {
    let mut s = String::from(
        r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#,
    );
    for (id, ty, target) in rels {
        s.push_str(&format!(r#"<Relationship Id="{id}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/{ty}" Target="{target}"/>"#));
    }
    s.push_str("</Relationships>");
    s.into_bytes()
}

/// `slides`: (ten tep trong ppt/slides/, noi dung); `order`: thu tu trong sldIdLst theo chi so cua `slides`.
pub fn pptx_with(
    slides: &[(&str, Vec<u8>)],
    order: &[usize],
    extra: &[(&str, Vec<u8>)],
) -> Vec<u8> {
    let ids: String = order
        .iter()
        .map(|i| format!(r#"<p:sldId id="{}" r:id="rId{}"/>"#, 256 + i, 10 + i))
        .collect();
    let pres = format!(
        r#"<?xml version="1.0"?><p:presentation xmlns:a="{A_NS}" xmlns:p="{P_NS}" xmlns:r="{R_NS}"><p:sldIdLst>{ids}</p:sldIdLst></p:presentation>"#
    );
    let rel_rows: Vec<(String, String)> = slides
        .iter()
        .enumerate()
        .map(|(i, (name, _))| (format!("rId{}", 10 + i), format!("slides/{name}")))
        .collect();
    let rel_refs: Vec<(&str, &str, &str)> = rel_rows
        .iter()
        .map(|(a, b)| (a.as_str(), "slide", b.as_str()))
        .collect();
    let mut entries: Vec<(String, Vec<u8>)> = vec![
        ("[Content_Types].xml".into(), br#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"/>"#.to_vec()),
        ("ppt/presentation.xml".into(), pres.into_bytes()),
        ("ppt/_rels/presentation.xml.rels".into(), rels_xml(&rel_refs)),
    ];
    for (name, data) in slides {
        entries.push((format!("ppt/slides/{name}"), data.clone()));
    }
    for (n, d) in extra {
        entries.push((n.to_string(), d.clone()));
    }
    let borrowed: Vec<(&str, Vec<u8>)> = entries
        .iter()
        .map(|(n, d)| (n.as_str(), d.clone()))
        .collect();
    zip_of(&borrowed)
}

// ---------------- PDF ----------------

fn utf16_hex(c: char) -> String {
    let mut buf = [0u16; 2];
    c.encode_utf16(&mut buf)
        .iter()
        .map(|u| format!("{u:04X}"))
        .collect()
}

/// PDF toi thieu: moi phan tu cua `pages` la van ban cua mot trang (xuong dong bang `\n`).
/// Font Type0 Identity-H khong nhung font, kem ToUnicode; nho do tieng Viet co dau dung duoc ma khong can tep font.
/// Trang co chuoi rong -> khong co lop chu (gia lap trang quet).
pub fn pdf_of(pages: &[&str]) -> Vec<u8> {
    let mut chars: Vec<char> = Vec::new();
    for p in pages {
        for c in p.chars().filter(|c| *c != '\n') {
            if !chars.contains(&c) {
                chars.push(c);
            }
        }
    }
    let cid = |c: char| chars.iter().position(|x| *x == c).unwrap() + 1;

    let mut cmap = String::from(
        "/CIDInit /ProcSet findresource begin 12 dict begin begincmap\n/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n/CMapName /Adobe-Identity-UCS def /CMapType 2 def\n1 begincodespacerange <0000> <FFFF> endcodespacerange\n",
    );
    for chunk in chars.chunks(100) {
        cmap.push_str(&format!("{} beginbfchar\n", chunk.len()));
        for c in chunk {
            cmap.push_str(&format!("<{:04X}> <{}>\n", cid(*c), utf16_hex(*c)));
        }
        cmap.push_str("endbfchar\n");
    }
    cmap.push_str("endcmap CMapName currentdict /CMap defineresource pop end end\n");

    // doi tuong: 1 Catalog, 2 Pages, 3 Type0, 4 CIDFont, 5 ToUnicode, 6 FontDescriptor, roi (trang, noi dung) tung cap
    let n = pages.len();
    let first_page = 7;
    let kids: String = (0..n)
        .map(|i| format!("{} 0 R ", first_page + 2 * i))
        .collect();
    let mut objs: Vec<Vec<u8>> = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        format!("<< /Type /Pages /Kids [{kids}] /Count {n} >>").into_bytes(),
        b"<< /Type /Font /Subtype /Type0 /BaseFont /Sample /Encoding /Identity-H /DescendantFonts [4 0 R] /ToUnicode 5 0 R >>".to_vec(),
        b"<< /Type /Font /Subtype /CIDFontType2 /BaseFont /Sample /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor 6 0 R /DW 600 >>".to_vec(),
        format!("<< /Length {} >>\nstream\n{}endstream", cmap.len(), cmap).into_bytes(),
        b"<< /Type /FontDescriptor /FontName /Sample /Flags 4 /FontBBox [0 -200 1000 900] /ItalicAngle 0 /Ascent 900 /Descent -200 /CapHeight 700 /StemV 80 >>".to_vec(),
    ];
    for (i, page) in pages.iter().enumerate() {
        let mut content = String::new();
        if !page.is_empty() {
            content.push_str("BT /F1 12 Tf 14 TL 50 760 Td\n");
            for line in page.split('\n') {
                let hex: String = line.chars().map(|c| format!("{:04X}", cid(c))).collect();
                content.push_str(&format!("<{hex}> Tj T*\n"));
            }
            content.push_str("ET\n");
        }
        objs.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",
                first_page + 2 * i + 1
            )
            .into_bytes(),
        );
        objs.push(
            format!(
                "<< /Length {} >>\nstream\n{}endstream",
                content.len(),
                content
            )
            .into_bytes(),
        );
    }
    raw_pdf(&objs)
}

pub fn raw_pdf(objs: &[Vec<u8>]) -> Vec<u8> {
    let mut out: Vec<u8> = b"%PDF-1.5\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets = Vec::new();
    for (i, body) in objs.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for o in &offsets {
        out.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objs.len() + 1
        )
        .as_bytes(),
    );
    out
}

/// Doan van tieng Viet dai (>200 ky tu/trang) de qua nguong "anh quet".
pub fn vi_page(seed: usize) -> String {
    let lines = [
        "Báo cáo tiến độ dự án phần mềm ghi âm và dịch trực tiếp",
        "Nguyễn Thị Hương trình bày kế hoạch, Trần Đức Thắng phụ trách kiểm thử",
        "Tổng ngân sách đã chi là 120.000.000 đồng, còn lại khoảng 35% kế hoạch",
        "Các hạng mục ưu tiên: đồng bộ Drive, hỏi AI về tài liệu, xuất biên bản",
    ];
    let mut v: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    v.push(format!(
        "Trang số {seed}: ghi chú riêng của trang này, đủ dài để không bị coi là ảnh quét."
    ));
    v.join("\n")
}
