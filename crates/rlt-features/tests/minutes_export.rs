//! N-2 (US-124/125/127): xuat bien ban tu kho that, mo lai file de kiem.
mod common;
use common::*;
use rlt_features::docx::export_docx_opts;
use rlt_features::export::{export_session_opts, ContentMode, ExportFormat};
use rlt_features::minutes::{Action, Block, MinutesDoc, Origin, Point};
use rlt_features::minutes_export::*;
use rlt_features::zipmini::read_stored;
use std::path::PathBuf;

fn doc() -> MinutesDoc {
    let mut d = MinutesDoc::blank();
    d.summary = Block {
        text: "Welcome & pricing <b>".into(),
        origin: Origin::Ai,
        excluded: false,
    };
    d.points = vec![Point {
        id: 1,
        text: "Pricing talk".into(),
        origin: Origin::Ai,
        excluded: false,
        refs: vec!["00:01:05".into()],
    }];
    d.actions = vec![
        // Hop le: "Soniox" co trong dong nguon 00:01:05.
        Action {
            id: 1,
            task: "Check price".into(),
            owner: Some("Soniox".into()),
            owner_origin: Origin::Ai,
            refs: vec!["00:01:05".into()],
            ..Default::default()
        },
        // AI bia: Zed khong co trong dong nguon va han ngay cu the khong co.
        Action {
            id: 2,
            task: "Invented".into(),
            owner: Some("Zed".into()),
            owner_origin: Origin::Ai,
            due: Some("2027-01-01".into()),
            due_origin: Origin::Ai,
            refs: vec!["00:01:05".into(), "09:59:59".into()],
            ..Default::default()
        },
        // Nguoi dung go: giu nguyen du khong co trong ban ghi.
        Action {
            id: 3,
            task: "Mine".into(),
            owner: Some("Carla".into()),
            owner_origin: Origin::User,
            due: Some("31 Dec".into()),
            due_origin: Origin::User,
            ..Default::default()
        },
    ];
    d
}

fn opts(t: Template, lang: MinLang) -> MinOpts {
    MinOpts {
        template: t,
        lang,
        footer: true,
        provider: Some("claude".into()),
        footer_date: "2026-12-06T09:00:00Z".into(),
        translated: false,
        content: ContentMode::Both,
    }
}

fn dir() -> PathBuf {
    std::env::temp_dir()
}

const TEMPLATES: [Template; 4] = [
    Template::Full,
    Template::Brief,
    Template::Actions,
    Template::Cited,
];
const LANGS: [MinLang; 2] = [MinLang::En, MinLang::PtPt];

fn docx_xml(bytes: &[u8]) -> String {
    let f = read_stored(bytes).expect("zip hop le, CRC dung");
    for must in [
        "[Content_Types].xml",
        "_rels/.rels",
        "word/document.xml",
        "word/_rels/document.xml.rels",
    ] {
        assert!(f.iter().any(|(n, _)| n == must), "thieu {must}");
    }
    String::from_utf8(
        f.into_iter()
            .find(|(n, _)| n == "word/document.xml")
            .unwrap()
            .1,
    )
    .unwrap()
}

/// AC-123.7: 4 mau x 2 dinh dang x 2 ngon ngu, khong ra gia tri AI chua qua kiem; gia tri nguoi dung van con.
#[test]
fn khong_xuat_nguoi_han_ai_chua_kiem() {
    let s = store_with_session();
    for t in TEMPLATES {
        for lang in LANGS {
            let o = opts(t, lang);
            let md = export_markdown(&s, SID, &doc(), &o, None).unwrap();
            let (dx, miss) = export_docx(&s, SID, &doc(), &o, None).unwrap();
            let xml = docx_xml(&dx);
            assert_eq!(miss, 0);
            for out in [&md, &xml] {
                assert!(
                    !out.contains("Zed") && !out.contains("2027-01-01"),
                    "{t:?} {lang:?}"
                );
                assert!(!out.contains("09:59:59"), "moc bia khong ra");
            }
            if t != Template::Brief {
                for out in [&md, &xml] {
                    assert!(
                        out.contains("Soniox") && out.contains("Carla") && out.contains("31 Dec"),
                        "{t:?} {lang:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn docx_mo_lai_duoc_va_chu_dac_biet_nguyen_ven() {
    let s = store_with_session();
    let (b, _) = export_docx(&s, SID, &doc(), &opts(Template::Full, MinLang::PtPt), None).unwrap();
    let x = docx_xml(&b);
    assert!(x.contains("Welcome &amp; pricing &lt;b&gt;"), "{x}");
    assert!(x.contains("Reunião semanal") && x.contains("Não indicado na gravação"));
    // Cac the can bang.
    let mut depth = 0i32;
    for t in x.split('<').skip(1) {
        let tag = t.split('>').next().unwrap();
        if tag.starts_with('/') {
            depth -= 1;
        } else if !tag.ends_with('/') && !tag.starts_with('?') {
            depth += 1;
        }
        assert!(depth >= 0);
    }
    assert_eq!(depth, 0);
}

/// AC-125.3: phan ban ghi dinh kem giong tung byte voi xuat US-56 cung tuy chon.
#[test]
fn dinh_kem_ban_ghi_giong_tung_byte() {
    let s = store_with_session();
    let d = dir();
    for lang in LANGS {
        for mode in [
            ContentMode::Both,
            ContentMode::TranslationOnly,
            ContentMode::SourceOnly,
        ] {
            let o = opts(Template::Full, lang);
            let a = Attach {
                mode,
                with_speakers: false,
                data_dir: &d,
            };
            let md = export_markdown(&s, SID, &doc(), &o, Some(&a)).unwrap();
            let plain = export_session_opts(
                &s,
                SID,
                ExportFormat::Markdown,
                &lang.transcript_labels(),
                mode,
                false,
            )
            .unwrap();
            assert!(
                md.ends_with(&plain),
                "ban ghi nam nguyen khoi o cuoi {lang:?} {mode:?}"
            );
            let without = export_markdown(&s, SID, &doc(), &o, None).unwrap();
            assert!(md.starts_with(&without), "bien ban khong doi khi dinh kem");

            let (dx, _) = export_docx(&s, SID, &doc(), &o, Some(&a)).unwrap();
            let (tr, _) =
                export_docx_opts(&s, SID, &lang.transcript_labels(), mode, &d, false).unwrap();
            let body = |b: &[u8]| {
                let x = docx_xml(b);
                let st = x.find("<w:body>").unwrap() + 8;
                let en = x.find("<w:sectPr>").unwrap();
                x[st..en].to_string()
            };
            assert!(
                body(&dx).ends_with(&body(&tr)),
                "phan ban ghi docx giong byte {lang:?} {mode:?}"
            );
        }
    }
}

#[test]
fn xem_truoc_khong_ghi_gi_va_theo_mau() {
    let s = store_with_session();
    let p = preview(&s, SID, &doc(), &opts(Template::Actions, MinLang::En)).unwrap();
    assert!(p.contains("ACTION ITEMS") && p.contains("Check price") && !p.contains("SUMMARY"));
}

#[test]
fn phien_khong_ton_tai_bao_loi() {
    let s = new_store();
    assert!(export_markdown(&s, SID, &doc(), &opts(Template::Full, MinLang::En), None).is_err());
}

/// AC-125.9 (ban do nho): 200 muc xuat nhanh, ghi nhan thoi gian that vao bao cao.
#[test]
fn hai_tram_muc_xuat_duoc() {
    let s = store_with_session();
    let mut d = doc();
    d.points = (1..=200)
        .map(|i| Point {
            id: i,
            text: format!("Point {i}"),
            ..Default::default()
        })
        .collect();
    d.actions = (1..=200)
        .map(|i| Action {
            id: i,
            task: format!("Task {i}"),
            ..Default::default()
        })
        .collect();
    let t = std::time::Instant::now();
    let md = export_markdown(&s, SID, &d, &opts(Template::Cited, MinLang::En), None).unwrap();
    let (dx, _) = export_docx(&s, SID, &d, &opts(Template::Cited, MinLang::En), None).unwrap();
    let el = t.elapsed();
    println!("200 muc, md + docx: {el:?}");
    assert!(md.contains("Point 200") && docx_xml(&dx).contains("Task 200"));
    assert!(el.as_secs() < 3, "{el:?}");
}
