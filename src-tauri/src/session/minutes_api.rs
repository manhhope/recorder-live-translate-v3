//! N-2: lop lenh bien ban hop (US-120 den US-127). Khong phu thuoc Tauri; moi ham nhan `&Store`.
//! Loi la ma chuoi on dinh (xem `records::err`). KHONG ham nao ghi noi dung bien ban vao nhat ky (AC-120.8).
//! Bien ban chi nam trong kho cuc bo; Drive va Javis khong goi gi o day (AC-127.3).

use super::records::{err, parse_content, safe_name, Res};
use rlt_features::minutes::{self, DraftIn, MinutesDoc, Origin, SrcLine};
use rlt_features::minutes_export::{self as mx, Attach, MinLang, MinOpts, Template};
use rlt_store::Store;
use serde::{Deserialize, Serialize};
use std::path::Path;

fn lang_of(lang: &str) -> Res<MinLang> {
    MinLang::parse(lang).ok_or_else(|| "minutes_lang_invalid".to_string())
}

fn st<T>(r: rlt_store::Result<T>) -> Res<T> {
    r.map_err(|_| "minutes_storage".to_string())
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MinutesOut {
    pub lang: String,
    pub doc: MinutesDoc,
    /// Co ban AI goc de "Repor versao da IA" (khong co khi soan tay).
    pub has_ai: bool,
    /// Co ban truoc de khoi phuc (AC-120.3).
    pub has_prev: bool,
    pub provider: Option<String>,
    pub updated_at: String,
    /// So muc AI chua duoc nguoi dung dong toi (AC-125.7).
    pub unreviewed: usize,
    /// Nhan nguoi noi da doi sau khi bien ban nay duoc luu (AC-N3-08.5); khong tu tao lai.
    pub speakers_stale: bool,
}

fn out_of(row: rlt_store::MinutesRow) -> Res<MinutesOut> {
    let doc = MinutesDoc::from_json(&row.doc_json).map_err(err)?;
    Ok(MinutesOut {
        lang: row.lang,
        unreviewed: doc.unreviewed_count(),
        doc,
        has_ai: row.ai_json.is_some(),
        has_prev: row.prev_json.is_some(),
        provider: row.provider,
        updated_at: row.updated_at,
        speakers_stale: false,
    })
}

fn need_session(store: &Store, sid: &str) -> Res<()> {
    st(store.get_session(sid))?
        .map(|_| ())
        .ok_or_else(|| "not_found".to_string())
}

pub fn get(store: &Store, sid: &str, lang: &str) -> Res<Option<MinutesOut>> {
    lang_of(lang)?;
    let mut out = st(store.get_minutes(sid, lang))?.map(out_of).transpose()?;
    if let Some(o) = out.as_mut() {
        o.speakers_stale = st(store.minutes_speaker_stale(sid, lang))?;
    }
    Ok(out)
}

pub fn langs(store: &Store, sid: &str) -> Res<Vec<String>> {
    st(store.list_minutes_langs(sid))
}

pub fn sessions(store: &Store) -> Res<Vec<String>> {
    st(store.sessions_with_minutes())
}

fn reload(store: &Store, sid: &str, lang: &str) -> Res<MinutesOut> {
    get(store, sid, lang)?.ok_or_else(|| "not_found".to_string())
}

/// Bien ban rong de soan tay (AC-120.5). Neu da co thi ban cu thanh MOT "ban truoc" (khong ghi de im lang).
pub fn blank(store: &Store, sid: &str, lang: &str) -> Res<MinutesOut> {
    lang_of(lang)?;
    need_session(store, sid)?;
    st(store.put_minutes_draft(sid, lang, &MinutesDoc::blank().to_json(), None, None))?;
    reload(store, sid, lang)
}

/// Tu luu khi sua (AC-121.5). Vuot gioi han thi tu choi, khong cat im lang (AC-121.7).
pub fn save(store: &Store, sid: &str, lang: &str, doc: &MinutesDoc) -> Res<()> {
    lang_of(lang)?;
    doc.validate().map_err(err)?;
    if st(store.save_minutes(sid, lang, &doc.to_json()))? {
        Ok(())
    } else {
        Err("not_found".into())
    }
}

pub fn restore_ai(store: &Store, sid: &str, lang: &str) -> Res<MinutesOut> {
    lang_of(lang)?;
    st(store.restore_minutes_ai(sid, lang))?.ok_or_else(|| "minutes_no_ai".to_string())?;
    reload(store, sid, lang)
}

pub fn restore_prev(store: &Store, sid: &str, lang: &str) -> Res<MinutesOut> {
    lang_of(lang)?;
    st(store.restore_minutes_prev(sid, lang))?.ok_or_else(|| "minutes_no_prev".to_string())?;
    reload(store, sid, lang)
}

pub fn delete(store: &Store, sid: &str, lang: &str) -> Res<bool> {
    lang_of(lang)?;
    st(store.delete_minutes(sid, lang))
}

/// Luu ban nhap AI (da phan tich nghiem) sau khi ap kiem co hoc (AC-120.1, AC-122.2, AC-123.2).
pub fn store_draft(
    store: &Store,
    sid: &str,
    lang: &str,
    draft: &rlt_ai::minutes::MinutesDraft,
    provider: &str,
) -> Res<MinutesOut> {
    lang_of(lang)?;
    need_session(store, sid)?;
    let lines = minutes::load_source_lines(store, sid).map_err(err)?;
    let din = DraftIn {
        summary: draft.summary.clone(),
        points: draft
            .points
            .iter()
            .map(|p| minutes::DraftPoint {
                text: p.text.clone(),
                refs: p.refs.clone(),
            })
            .collect(),
        actions: draft
            .actions
            .iter()
            .map(|a| minutes::DraftAction {
                task: a.task.clone(),
                owner: a.owner.clone(),
                due: a.due.clone(),
                refs: a.refs.clone(),
            })
            .collect(),
    };
    let doc = minutes::build_doc(&din, &lines);
    let json = doc.to_json();
    st(store.put_minutes_draft(sid, lang, &json, Some(&json), Some(provider)))?;
    reload(store, sid, lang)
}

// ---------------------------------------------------------------- dich (AC-126.3)

/// Cac van ban se gui di dich, theo thu tu co dinh: tom tat, ghi chu, y chinh, viec. Chi van ban khong rong.
/// Nguoi, han, moc khong nam trong day.
pub fn texts_to_translate(doc: &MinutesDoc) -> Vec<String> {
    let mut v = Vec::new();
    let mut add = |s: &str| {
        if !s.trim().is_empty() {
            v.push(s.to_string());
        }
    };
    add(&doc.summary.text);
    add(&doc.notes.text);
    doc.points.iter().for_each(|p| add(&p.text));
    doc.actions.iter().for_each(|a| add(&a.task));
    v
}

/// Dat ban dich vao dung cho theo cung thu tu. Chi doi chu; nguoi, han, moc, id, cong tat "bo khoi xuat" giu nguyen.
pub fn apply_translation(doc: &MinutesDoc, texts: &[String]) -> Res<MinutesDoc> {
    if texts.len() != texts_to_translate(doc).len() {
        return Err("minutes_parse".into());
    }
    let mut it = texts.iter();
    let mut d = doc.clone();
    let mut put = |t: &mut String, o: &mut Origin| {
        if !t.trim().is_empty() {
            *t = it.next().cloned().unwrap_or_default();
            *o = Origin::Ai;
        }
    };
    put(&mut d.summary.text, &mut d.summary.origin);
    put(&mut d.notes.text, &mut d.notes.origin);
    d.points
        .iter_mut()
        .for_each(|p| put(&mut p.text, &mut p.origin));
    d.actions
        .iter_mut()
        .for_each(|a| put(&mut a.task, &mut a.origin));
    d.translated = true;
    Ok(d)
}

/// Luu ban dich thanh bien ban ngon ngu thu hai; ban dich la "ban AI goc" cua ngon ngu do.
pub fn store_translation(
    store: &Store,
    sid: &str,
    to_lang: &str,
    doc: &MinutesDoc,
    provider: &str,
) -> Res<MinutesOut> {
    lang_of(to_lang)?;
    doc.validate().map_err(err)?;
    let json = doc.to_json();
    st(store.put_minutes_draft(sid, to_lang, &json, Some(&json), Some(provider)))?;
    reload(store, sid, to_lang)
}

// ---------------------------------------------------------------- nguon

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SourceOut {
    pub clock: String,
    pub source: String,
    pub translation: String,
}

/// Dong nguon cua cac moc (xem nguon, AC-122.x). Moc khong khop dong that thi bo.
pub fn sources(store: &Store, sid: &str, refs: &[String]) -> Res<Vec<SourceOut>> {
    let lines: Vec<SrcLine> = minutes::load_source_lines(store, sid).map_err(err)?;
    Ok(minutes::lines_for_refs(refs, &lines)
        .into_iter()
        .map(|l| SourceOut {
            clock: l.clock.clone(),
            source: l.source.clone(),
            translation: l.translation.clone(),
        })
        .collect())
}

// ---------------------------------------------------------------- xuat

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportArgs {
    pub template: String,
    /// `docx` hoac `md`.
    pub format: String,
    pub footer: bool,
    /// Che do noi dung cua phu luc nguon (T4) va cua ban ghi dinh kem.
    pub content: String,
    pub attach_transcript: bool,
    pub with_speakers: bool,
    /// Ngon ngu cua nhan co dinh trong file (AC-126.1); thieu thi theo ngon ngu cua chinh bien ban. Noi dung khong doi.
    #[serde(default)]
    pub label_lang: Option<String>,
}

fn label_lang(a: &ExportArgs, l: MinLang) -> Res<MinLang> {
    a.label_lang.as_deref().map_or(Ok(l), lang_of)
}

fn min_opts(
    row: &rlt_store::MinutesRow,
    doc: &MinutesDoc,
    a: &ExportArgs,
    lang: MinLang,
) -> Res<MinOpts> {
    Ok(MinOpts {
        template: Template::parse(&a.template)
            .ok_or_else(|| "minutes_template_invalid".to_string())?,
        lang,
        footer: a.footer,
        provider: row.provider.clone(),
        footer_date: row.updated_at.clone(),
        translated: doc.translated,
        content: parse_content(&a.content)?,
    })
}

fn load(store: &Store, sid: &str, lang: &str) -> Res<(rlt_store::MinutesRow, MinutesDoc, MinLang)> {
    let l = lang_of(lang)?;
    let row = st(store.get_minutes(sid, lang))?.ok_or_else(|| "not_found".to_string())?;
    let doc = MinutesDoc::from_json(&row.doc_json).map_err(err)?;
    Ok((row, doc, l))
}

/// Xem truoc chu thuan cua mau da chon (AC-124.5). Khong ghi gi.
pub fn preview(store: &Store, sid: &str, lang: &str, a: &ExportArgs) -> Res<String> {
    let (row, doc, l) = load(store, sid, lang)?;
    mx::preview(
        store,
        sid,
        &doc,
        &min_opts(&row, &doc, a, label_lang(a, l)?)?,
    )
    .map_err(err)
}

/// Ten file goi y: ten phien, nhan, ngay. Tra (ten, byte, so anh docx bi mat).
pub fn export_bytes(
    store: &Store,
    sid: &str,
    lang: &str,
    a: &ExportArgs,
    data_dir: &Path,
) -> Res<(String, Vec<u8>, usize)> {
    let (row, doc, l) = load(store, sid, lang)?;
    let l = label_lang(a, l)?;
    let o = min_opts(&row, &doc, a, l)?;
    let attach = a.attach_transcript.then_some(Attach {
        mode: o.content,
        with_speakers: a.with_speakers,
        data_dir,
    });
    let s = st(store.get_session(sid))?.ok_or_else(|| "not_found".to_string())?;
    let date: String = s.started_at.chars().take(10).collect();
    let stem = format!(
        "{}-{}-{}",
        safe_name(&s.title),
        if l == MinLang::En { "minutes" } else { "ata" },
        date
    );
    match a.format.as_str() {
        "md" => {
            let t = mx::export_markdown(store, sid, &doc, &o, attach.as_ref()).map_err(err)?;
            Ok((format!("{stem}.md"), t.into_bytes(), 0))
        }
        "docx" => {
            let (b, missing) =
                mx::export_docx(store, sid, &doc, &o, attach.as_ref()).map_err(err)?;
            Ok((format!("{stem}.docx"), b, missing))
        }
        _ => Err("format_invalid".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rlt_features::minutes::{Block, Point};
    use rlt_store::{NewCaptionLine, NewSession};

    const SID: &str = "11111111-1111-4111-8111-111111111111";

    fn store() -> Store {
        let s = Store::open_in_memory().unwrap();
        s.create_session(&NewSession::new(
            SID,
            "Weekly",
            "2026-11-14T10:00:00.000Z",
            "pt-PT",
        ))
        .unwrap();
        s.insert_caption_line(&NewCaptionLine::speech(
            SID,
            1,
            "mic",
            65_000,
            "en",
            "Ana will send the report on Friday",
            Some("A Ana envia o relatório na sexta"),
            "pt-PT",
        ))
        .unwrap();
        s.finish_session(SID, "stopped", "2026-11-14T11:00:00.000Z", 3_600_000)
            .unwrap();
        s
    }

    fn draft() -> rlt_ai::minutes::MinutesDraft {
        use rlt_ai::minutes::*;
        MinutesDraft {
            summary: "Sum".into(),
            points: vec![DraftPoint {
                text: "P".into(),
                refs: vec!["00:01:05".into(), "09:09:09".into()],
            }],
            actions: vec![
                DraftAction {
                    task: "Report".into(),
                    owner: Some("Ana".into()),
                    due: Some("Friday".into()),
                    refs: vec!["00:01:05".into()],
                },
                DraftAction {
                    task: "Fake".into(),
                    owner: Some("Zed".into()),
                    due: None,
                    refs: vec!["00:01:05".into()],
                },
            ],
        }
    }

    fn args(t: &str, f: &str) -> ExportArgs {
        ExportArgs {
            template: t.into(),
            format: f.into(),
            footer: true,
            content: "both".into(),
            attach_transcript: false,
            with_speakers: false,
            label_lang: None,
        }
    }

    #[test]
    fn luu_ban_nhap_loc_moc_va_nguoi_bia_roi_doc_lai() {
        let s = store();
        let o = store_draft(&s, SID, "en", &draft(), "claude").unwrap();
        assert_eq!(o.doc.points[0].refs, vec!["00:01:05"], "moc bia bi loai");
        assert_eq!(o.doc.actions[0].owner.as_deref(), Some("Ana"));
        assert_eq!(o.doc.actions[1].owner, None);
        assert!(o.doc.actions[1].unconfirmed());
        assert!(o.has_ai && !o.has_prev);
        assert_eq!(o.unreviewed, 4, "tom tat + 1 y + 2 viec");
        assert!(get(&s, SID, "pt-PT").unwrap().is_none());
    }

    #[test]
    fn tao_lai_giu_mot_ban_truoc_va_khoi_phuc_duoc() {
        let s = store();
        store_draft(&s, SID, "en", &draft(), "claude").unwrap();
        let mut d = get(&s, SID, "en").unwrap().unwrap().doc;
        d.summary = Block {
            text: "Edited".into(),
            origin: Origin::Edited,
            excluded: false,
        };
        save(&s, SID, "en", &d).unwrap();
        let again = store_draft(&s, SID, "en", &draft(), "claude").unwrap();
        assert!(again.has_prev);
        assert_eq!(again.doc.summary.text, "Sum");
        let back = restore_prev(&s, SID, "en").unwrap();
        assert_eq!(back.doc.summary.text, "Edited");
        // Soan tay khong co ban AI goc.
        blank(&s, SID, "pt-PT").unwrap();
        assert_eq!(restore_ai(&s, SID, "pt-PT").unwrap_err(), "minutes_no_ai");
    }

    #[test]
    fn luu_tu_choi_vuot_gioi_han_va_ngon_ngu_sai() {
        let s = store();
        blank(&s, SID, "en").unwrap();
        let mut d = MinutesDoc::blank();
        d.points = (0..201)
            .map(|i| Point {
                id: i,
                ..Default::default()
            })
            .collect();
        assert_eq!(save(&s, SID, "en", &d), Err("minutes_too_many".into()));
        assert_eq!(
            save(&s, SID, "fr", &MinutesDoc::blank()),
            Err("minutes_lang_invalid".into())
        );
        assert_eq!(
            save(&s, SID, "pt-PT", &MinutesDoc::blank()),
            Err("not_found".into())
        );
        assert_eq!(blank(&s, "nope", "en").unwrap_err(), "not_found");
    }

    /// AC-126.3: nguoi, han, moc giong tung byte truoc va sau dich; chi chu doi.
    #[test]
    fn dich_giu_nguyen_nguoi_han_moc() {
        let s = store();
        let before = store_draft(&s, SID, "en", &draft(), "claude").unwrap().doc;
        let texts = texts_to_translate(&before);
        assert_eq!(texts, vec!["Sum", "P", "Report", "Fake"]);
        let tr: Vec<String> = texts.iter().map(|t| format!("PT:{t}")).collect();
        let after = apply_translation(&before, &tr).unwrap();
        assert!(after.translated);
        assert_eq!(after.summary.text, "PT:Sum");
        for (b, a) in before.actions.iter().zip(&after.actions) {
            assert_eq!(
                (&b.owner, &b.due, &b.refs, b.id, b.excluded),
                (&a.owner, &a.due, &a.refs, a.id, a.excluded)
            );
            assert_eq!(
                (
                    &b.removed_owner,
                    &b.removed_due,
                    b.owner_origin,
                    b.due_origin
                ),
                (
                    &a.removed_owner,
                    &a.removed_due,
                    a.owner_origin,
                    a.due_origin
                )
            );
        }
        assert_eq!(before.points[0].refs, after.points[0].refs);
        assert_eq!(
            apply_translation(&before, &tr[..3]),
            Err("minutes_parse".into())
        );
        // Luu thanh bien ban thu hai, khong de ban goc.
        store_translation(&s, SID, "pt-PT", &after, "claude").unwrap();
        assert_eq!(langs(&s, SID).unwrap(), vec!["en", "pt-PT"]);
        assert_eq!(get(&s, SID, "en").unwrap().unwrap().doc.summary.text, "Sum");
    }

    #[test]
    fn nguon_chi_tra_dong_that() {
        let s = store();
        let v = sources(&s, SID, &["00:01:05".into(), "09:09:09".into()]).unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].source, "Ana will send the report on Friday");
    }

    #[test]
    fn xem_truoc_va_xuat_khong_chua_gia_tri_chua_kiem() {
        let s = store();
        store_draft(&s, SID, "en", &draft(), "claude").unwrap();
        let before = get(&s, SID, "en").unwrap().unwrap().updated_at;
        let p = preview(&s, SID, "en", &args("full", "md")).unwrap();
        assert!(p.contains("Ana") && !p.contains("Zed"));
        assert_eq!(
            get(&s, SID, "en").unwrap().unwrap().updated_at,
            before,
            "xem truoc khong ghi"
        );
        let dir = std::env::temp_dir();
        for t in ["full", "brief", "actions", "cited"] {
            for f in ["md", "docx"] {
                let (name, bytes, _) = export_bytes(&s, SID, "en", &args(t, f), &dir).unwrap();
                assert!(
                    name.starts_with("Weekly-minutes-2026-11-14.") && name.ends_with(f),
                    "{name}"
                );
                assert!(!bytes.is_empty());
            }
        }
        let (name, _, _) = export_bytes(&s, SID, "en", &args("full", "md"), &dir).unwrap();
        assert_eq!(name, "Weekly-minutes-2026-11-14.md");
        assert_eq!(
            export_bytes(&s, SID, "en", &args("nope", "md"), &dir),
            Err("minutes_template_invalid".into())
        );
        assert_eq!(
            export_bytes(&s, SID, "en", &args("full", "pdf"), &dir),
            Err("format_invalid".into())
        );
    }

    #[test]
    fn nhan_xuat_doi_theo_ngon_ngu_chon_noi_dung_giu_nguyen() {
        let s = store();
        store_draft(&s, SID, "en", &draft(), "claude").unwrap();
        let mut a = args("full", "md");
        let en = preview(&s, SID, "en", &a).unwrap();
        a.label_lang = Some("pt-PT".into());
        let pt = preview(&s, SID, "en", &a).unwrap();
        assert!(
            en.contains("KEY POINTS") && !en.contains("PONTOS PRINCIPAIS"),
            "{en}"
        );
        assert!(
            pt.contains("PONTOS PRINCIPAIS") && !pt.contains("KEY POINTS"),
            "{pt}"
        );
        assert!(
            pt.contains("Sum") && pt.contains("Ana"),
            "noi dung khong doi"
        );
        let (name, _, _) = export_bytes(&s, SID, "en", &a, &std::env::temp_dir()).unwrap();
        assert_eq!(name, "Weekly-ata-2026-11-14.md");
        a.label_lang = Some("xx".into());
        assert_eq!(
            preview(&s, SID, "en", &a),
            Err("minutes_lang_invalid".into())
        );
    }

    #[test]
    fn xoa_va_danh_sach_phien() {
        let s = store();
        assert!(sessions(&s).unwrap().is_empty());
        blank(&s, SID, "en").unwrap();
        assert_eq!(sessions(&s).unwrap(), vec![SID]);
        assert!(delete(&s, SID, "en").unwrap());
        assert!(!delete(&s, SID, "en").unwrap());
    }
}
